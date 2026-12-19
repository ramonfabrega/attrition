//! **Client playfeel**: smooth RTS camera controls, live drag-selection
//! marquee, ground order confirmation pulses, and visual 15 Hz → display-rate
//! figure interpolation.
//!
//! Everything here is purely visual/input ergonomics inside `crates/client`:
//! it touches nothing in `crates/sim` and stays inactive on `--still`,
//! `--headless`, and `--silhouette` runs so every pinned pixel and clock check
//! stays unchanged.

use crate::frame::slots::{OPTION_BUY, OPTION_DISBAND, OPTION_SELL};
use crate::hud::{self, Cell, GOODS, Names};
use crate::input::Stroke;
use crate::overlay::{self, Painter};
use render::draw::Placed;
use rondata::commands::Command;
use rondata::recgame::Order;
use sim::observe::{ObjId, Scene, TerrainScene};

/// Closest orthographic zoom (`parallel_distance`, ~3.25× closer than default
/// 10,429.4).
pub const ZOOM_MIN_PDIST: f32 = 3_200.0;
/// Widest orthographic zoom (`parallel_distance`, ~2.7× wider than default).
pub const ZOOM_MAX_PDIST: f32 = 28_000.0;
/// Multiplicative zoom factor per mouse-wheel line notch.
pub const ZOOM_WHEEL_FACTOR: f32 = 1.12;
/// Pixel delta corresponding to one wheel line on smooth trackpads.
pub const ZOOM_PIXEL_DIVISOR: f32 = 60.0;
/// Pan speed in world units per second, as a fraction of `parallel_distance`.
pub const PAN_SPEED_FACTOR: f32 = 0.70;
/// Screen-edge scroll margin in physical pixels: the camera's edge width
/// at `+0x2e4` in four runs' packets (`docs/CLIENT_FIDELITY.md` §3). The
/// original holds the pointer inside a full screen; this window does not,
/// so the band is hard to reach (F37).
pub const EDGE_MARGIN_PX: i32 = 2;
/// Upper bound on per-frame `dt` so window stalls never teleport the camera.
pub const MAX_DT_S: f32 = 0.1;

/// Lifetime of a ground order confirmation pulse, in milliseconds.
pub const PING_DURATION_MS: u64 = 450;

/// Maximum per-tick displacement (eight tiles of 192 = 1,536 world units) interpolated
/// between `last` and current positions; larger jumps (teleports, garrison
/// exits, slot reuse) snap cleanly to the current position.
pub const MAX_INTERP_STEP: i32 = 1_536;

/// The host's double-click time, `GetDoubleClickTime` (`docs/CLIENT_INPUT.md`
/// §66.2): the oracle prefix's `DoubleClickSpeed`, Windows' default. A
/// press pairs when it comes strictly sooner than this after the last.
pub const DOUBLE_CLICK_MS: u32 = 500;
/// The host's double-click rectangle, `SM_CXDOUBLECLK` × `SM_CYDOUBLECLK`
/// (§66.2): the prefix's `DoubleClickWidth` and `DoubleClickHeight`. A
/// press pairs when each axis moved strictly less than half of it.
pub const DOUBLE_CLICK_RECT: (i32, i32) = (4, 4);

/// Held directional pan keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeldArrows {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
}

impl HeldArrows {
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

/// What `Camera::check_scroll@008440f0` asks before a held key pans
/// (`docs/CLIENT_INPUT.md` §77): the item-5384 sweep's fields, less shift,
/// which it never reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyScroll {
    /// `keystate[0x11]` is down.
    pub ctrl: bool,
    /// `keystate[0x12]` is down.
    pub alt: bool,
    /// `Window::modal_count` is not 0.
    pub modal: bool,
    /// `Window::key_capture` is a window, and not the console.
    pub captured: bool,
}

impl KeyScroll {
    /// The keys that pan this present: an arrow or the keypad's digit
    /// of its direction, and none under ctrl, alt, a modal window or a
    /// capture.
    pub fn keys(self, arrows: HeldArrows, keypad: HeldArrows) -> HeldArrows {
        if self.ctrl || self.alt || self.modal || self.captured {
            return HeldArrows::default();
        }
        HeldArrows {
            left: arrows.left || keypad.left,
            right: arrows.right || keypad.right,
            up: arrows.up || keypad.up,
            down: arrows.down || keypad.down,
        }
    }

    /// Whether an edge may scroll: the check asks none of these of an
    /// edge, so always. The sweep's 48 edge rows hold it.
    pub fn edges(self) -> bool {
        true
    }
}

/// Interactive camera state: held-key velocity, edge-scroll, middle-mouse pan,
/// and clamped zoom.
#[derive(Clone, Debug)]
pub struct CameraFeel {
    pub arrows: HeldArrows,
    /// The keypad's 4, 6, 8 and 2 held, as left, right, up and down:
    /// `check_scroll` pans on `keystate[0x64]`, `[0x66]`, `[0x68]` and
    /// `[0x62]` as on the arrows.
    pub keypad: HeldArrows,
    /// What holds a held key's pan off (item 5384).
    pub gate: KeyScroll,
    pub middle_drag: Option<(i32, i32)>,
    pub focused: bool,
    pub cursor_inside: bool,
    pub edge_scroll: bool,
    last_ms: Option<u64>,
}

impl Default for CameraFeel {
    fn default() -> Self {
        Self {
            arrows: HeldArrows::default(),
            keypad: HeldArrows::default(),
            gate: KeyScroll::default(),
            middle_drag: None,
            focused: true,
            cursor_inside: false,
            edge_scroll: true,
            last_ms: None,
        }
    }
}

impl CameraFeel {
    /// Reset held inputs when the window loses focus so keys never stick.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.arrows.clear();
            self.keypad.clear();
            self.middle_drag = None;
            self.cursor_inside = false;
        }
    }

    /// Zoom by `lines` scroll notches (positive zooms in, negative zooms out).
    ///
    /// The bounds hold a notch from leaving them, never a camera opened
    /// outside them: `--zoom 4` opens at about 2,607, under
    /// [`ZOOM_MIN_PDIST`], and a notch out from there is one notch, not a
    /// jump to the bound (the reader's fifth finding, `docs/PLAY.md` P11).
    pub fn zoom_lines(camera: &mut render::Camera, lines: f32) {
        if lines == 0.0 || !lines.is_finite() {
            return;
        }
        let now = camera.parallel_distance;
        let next = now * ZOOM_WHEEL_FACTOR.powf(-lines);
        camera.parallel_distance = next.clamp(ZOOM_MIN_PDIST.min(now), ZOOM_MAX_PDIST.max(now));
    }

    /// Zoom by smooth trackpad pixel scroll delta (positive zooms in).
    pub fn zoom_pixels(camera: &mut render::Camera, pixels: f32) {
        Self::zoom_lines(camera, pixels / ZOOM_PIXEL_DIVISOR);
    }

    /// Pan the camera along screen right/down axes (rotated by `dir_angle`)
    /// and clamp to the map's world extent when known.
    pub fn pan(camera: &mut render::Camera, right: f32, down: f32, extent: Option<(i32, i32)>) {
        if right == 0.0 && down == 0.0 {
            return;
        }
        let d = camera.dir_angle.to_radians();
        let (s, c) = d.sin_cos();
        camera.loc_x += right * c + down * s;
        camera.loc_y += -right * s + down * c;
        if let Some(ext) = extent {
            Self::clamp_to_map(camera, ext);
        }
    }

    /// Keep the camera look-at point inside `[0, extent]` as the minimap does.
    pub fn clamp_to_map(camera: &mut render::Camera, extent: (i32, i32)) {
        if extent.0 > 0 {
            camera.loc_x = camera.loc_x.clamp(0.0, extent.0 as f32);
        }
        if extent.1 > 0 {
            camera.loc_y = camera.loc_y.clamp(0.0, extent.1 as f32);
        }
    }

    /// Drag-pan the map while the middle mouse button is held.
    pub fn middle_moved(
        &mut self,
        camera: &mut render::Camera,
        cursor: (i32, i32),
        screen_h: i32,
        extent: Option<(i32, i32)>,
    ) {
        let Some(prev) = self.middle_drag else {
            return;
        };
        self.middle_drag = Some(cursor);
        let h = screen_h.max(1) as f32;
        let dx = (cursor.0 - prev.0) as f32;
        let dy = (cursor.1 - prev.1) as f32;
        // Grab-the-ground feel: dragging cursor right pulls the view left.
        let scale = camera.parallel_distance / h;
        Self::pan(camera, -dx * scale, -dy * scale, extent);
    }

    /// Compute edge-scroll axis `[-1, 1]` from cursor position near window borders.
    pub fn edge_axis(cursor: (i32, i32), screen: (i32, i32)) -> (f32, f32) {
        if screen.0 <= 2 * EDGE_MARGIN_PX || screen.1 <= 2 * EDGE_MARGIN_PX {
            return (0.0, 0.0);
        }
        // The low edge includes coordinate 2 and the high edge begins
        // at size - 2. Each active edge gives a full step.
        let axis = |p, size| {
            if p <= EDGE_MARGIN_PX {
                -1.0
            } else if p >= size - EDGE_MARGIN_PX {
                1.0
            } else {
                0.0
            }
        };
        (axis(cursor.0, screen.0), axis(cursor.1, screen.1))
    }

    /// Integrate continuous held-key and edge-scroll motion for the current present.
    pub fn advance(
        &mut self,
        camera: &mut render::Camera,
        now_ms: u64,
        cursor: (i32, i32),
        screen: (i32, i32),
        allow_edge: bool,
        extent: Option<(i32, i32)>,
    ) {
        let dt_s = match self.last_ms {
            Some(prev) => ((now_ms.saturating_sub(prev)) as f32 / 1000.0).min(MAX_DT_S),
            None => 0.0,
        };
        self.last_ms = Some(now_ms);
        if dt_s <= 0.0 {
            return;
        }
        // Each direction is a separate step with its own bounds check.
        // The edges follow the keys, even along the same axis. See
        // docs/CLIENT_FIDELITY.md for the scope of the comparison.
        let speed = camera.parallel_distance * PAN_SPEED_FACTOR * dt_s;
        let mut step = |x: f32, y: f32| Self::pan(camera, x * speed, y * speed, extent);
        let arrows = self.gate.keys(self.arrows, self.keypad);
        if arrows.left {
            step(-1.0, 0.0);
        }
        if arrows.right {
            step(1.0, 0.0);
        }
        if arrows.up {
            step(0.0, -1.0);
        }
        if arrows.down {
            step(0.0, 1.0);
        }
        if allow_edge && self.edge_scroll && self.focused && self.cursor_inside {
            let (x, y) = Self::edge_axis(cursor, screen);
            step(x, 0.0);
            step(0.0, y);
        }
    }
}

/// Active drag-selection rectangle in physical screen pixels (`x0 <= x1, y0 <= y1`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Marquee {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl Marquee {
    /// The same gesture that will select the box on release.
    pub fn active(down: Option<Stroke>, cursor: (i32, i32)) -> Option<Self> {
        let (ax, ay) = down.filter(|s| s.dragged)?.origin;
        Some(Self {
            x0: ax.min(cursor.0),
            y0: ay.min(cursor.1),
            x1: ax.max(cursor.0),
            y1: ay.max(cursor.1),
        })
    }
}

/// Draw a live 2-pixel drag-selection outline with crisp corner ticks.
pub fn paint_marquee(p: &mut Painter, m: Marquee) {
    let w = (m.x1 - m.x0).max(2);
    let h = (m.y1 - m.y0).max(2);
    let border = 2;
    let col = [0.35, 0.95, 0.45];
    let shadow = [0.05, 0.12, 0.06];
    // 1 px dark outer halo for contrast over desert/snow.
    p.rect(m.x0 - 1, m.y0 - 1, w + 2, border + 2, shadow);
    p.rect(m.x0 - 1, m.y1 - border - 1, w + 2, border + 2, shadow);
    p.rect(m.x0 - 1, m.y0 - 1, border + 2, h + 2, shadow);
    p.rect(m.x1 - border - 1, m.y0 - 1, border + 2, h + 2, shadow);
    // Bright green selection outline.
    p.rect(m.x0, m.y0, w, border, col);
    p.rect(m.x0, m.y1 - border, w, border, col);
    p.rect(m.x0, m.y0, border, h, col);
    p.rect(m.x1 - border, m.y0, border, h, col);
}

/// Visual flavour of a ground order confirmation pulse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PingKind {
    Move,
    Attack,
    Gather,
}

impl PingKind {
    fn colour(self) -> [f32; 3] {
        match self {
            Self::Move => [0.30, 0.95, 0.45],
            Self::Attack => [0.98, 0.28, 0.25],
            Self::Gather => [0.98, 0.85, 0.30],
        }
    }
}

/// A transient ground marker confirming an issued order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OrderPing {
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub started_ms: u64,
    pub kind: PingKind,
}

fn object_pos(scene: &Scene, who: i32, ox: i32) -> Option<(i32, i32, i32)> {
    let target = ObjId {
        who: u8::try_from(who).ok()?,
        o: i16::try_from(ox).ok()?,
    };
    if let Some(u) = scene.units.iter().find(|u| u.id == target) {
        return Some((u.pos.x, u.pos.y, u.z));
    }
    if let Some(b) = scene.buildings.iter().find(|b| b.id == target) {
        return Some((b.pos.x, b.pos.y, b.z));
    }
    None
}

fn terrain_height(t: &TerrainScene, x: i32, y: i32) -> i32 {
    let (w, h) = (t.width * 4, t.height * 4);
    let (tx, ty) = (x / 192, y / 192);
    if tx < 0 || ty < 0 || tx >= w || ty >= h {
        return 0;
    }
    t.tile_z
        .get((ty * w + tx) as usize)
        .copied()
        .unwrap_or(0)
        .max(0)
}

/// Extract a visual ground confirmation ping from a freshly minted order.
pub fn ping_for_order(
    order: &Order,
    scene: &Scene,
    terrain: &TerrainScene,
    now_ms: u64,
) -> Option<OrderPing> {
    let height = |x: i32, y: i32| terrain_height(terrain, x, y);
    for cmd in &order.2 {
        match *cmd {
            Command::MoveTo { to_x, to_y, .. } | Command::MoveNear { to_x, to_y, .. } => {
                return Some(OrderPing {
                    x: to_x,
                    y: to_y,
                    z: height(to_x, to_y),
                    started_ms: now_ms,
                    kind: PingKind::Move,
                });
            }
            Command::AttackGround { to_x, to_y, .. } => {
                return Some(OrderPing {
                    x: to_x,
                    y: to_y,
                    z: height(to_x, to_y),
                    started_ms: now_ms,
                    kind: PingKind::Attack,
                });
            }
            Command::Attack { ox, whom, .. } | Command::SiegeAttack { ox, whom, .. } => {
                if let Some((x, y, z)) = object_pos(scene, whom, ox) {
                    return Some(OrderPing {
                        x,
                        y,
                        z,
                        started_ms: now_ms,
                        kind: PingKind::Attack,
                    });
                }
            }
            // Action 3 names `(o, who)` in `(x, y)` (item 5296, P8): the
            // ping is at the object; an "inside" point has no ground.
            Command::GatherPoint {
                x, y, action: 3, ..
            } => {
                if let Some((x, y, z)) = object_pos(scene, y, x) {
                    return Some(OrderPing {
                        x,
                        y,
                        z,
                        started_ms: now_ms,
                        kind: PingKind::Gather,
                    });
                }
            }
            Command::GatherPoint { x, y, .. } if x >= 0 && y >= 0 => {
                return Some(OrderPing {
                    x,
                    y,
                    z: height(x, y),
                    started_ms: now_ms,
                    kind: PingKind::Gather,
                });
            }
            Command::Gather { ox, .. } => {
                if let Some((x, y, z)) = object_pos(scene, order.1, ox) {
                    return Some(OrderPing {
                        x,
                        y,
                        z,
                        started_ms: now_ms,
                        kind: PingKind::Gather,
                    });
                }
            }
            Command::Follow { ox, whom, .. } | Command::Guard { ox, whom, .. } => {
                if let Some((x, y, z)) = object_pos(scene, whom, ox) {
                    return Some(OrderPing {
                        x,
                        y,
                        z,
                        started_ms: now_ms,
                        kind: PingKind::Move,
                    });
                }
            }
            _ => {}
        }
    }
    None
}

/// Expire finished pings and draw active shrinking diamond markers onto `p`.
pub fn paint_pings(
    p: &mut Painter,
    pings: &mut Vec<OrderPing>,
    now_ms: u64,
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
) {
    pings.retain(|ping| now_ms.saturating_sub(ping.started_ms) < PING_DURATION_MS);
    for ping in pings.iter() {
        let Some((cx, cy)) = project(ping.x, ping.y, ping.z) else {
            continue;
        };
        let elapsed = now_ms.saturating_sub(ping.started_ms) as f32 / PING_DURATION_MS as f32;
        let radius = ((1.0 - elapsed) * 18.0 + 4.0).round() as i32;
        let ry = (radius * 2 / 3).max(3);
        let col = ping.kind.colour();
        let pts = [
            (cx, cy - ry),
            (cx + radius, cy),
            (cx, cy + ry),
            (cx - radius, cy),
        ];
        for k in 0..4 {
            p.line(pts[k], pts[(k + 1) % 4], 2, col);
        }
    }
}

/// Sort key identifying a single figure across adjacent sim ticks.
#[inline]
pub fn figure_key(p: &Placed) -> (u8, i16, u16) {
    (p.who, p.o, p.figure)
}

/// Linearly blend figure `(x, y, z)` and shortest-arc `facing` from `last`
/// (must be sorted by [`figure_key`]) toward `figures` by `alpha_mille`
/// (`0` = previous tick, `1000` = current tick).
///
/// Figures with changed `piece` or jumps exceeding [`MAX_INTERP_STEP`] snap to
/// their current position so teleports and recycled slots never streak.
pub fn blend_placed(figures: &mut [Placed], last: &[Placed], alpha_mille: u16) {
    if alpha_mille >= 1000 || last.is_empty() {
        return;
    }
    let t = i64::from(alpha_mille);
    for f in figures.iter_mut() {
        let key = figure_key(f);
        let Ok(idx) = last.binary_search_by_key(&key, figure_key) else {
            continue;
        };
        let p = &last[idx];
        if p.piece != f.piece {
            continue;
        }
        let dx = i64::from(f.x) - i64::from(p.x);
        let dy = i64::from(f.y) - i64::from(p.y);
        if dx.abs() > i64::from(MAX_INTERP_STEP) || dy.abs() > i64::from(MAX_INTERP_STEP) {
            continue;
        }
        let dz = i64::from(f.z) - i64::from(p.z);
        f.x = (i64::from(p.x) + (dx * t) / 1000) as i32;
        f.y = (i64::from(p.y) + (dy * t) / 1000) as i32;
        f.z = (i64::from(p.z) + (dz * t) / 1000) as i32;
        // Shortest signed angular delta in 2^32 turns.
        let df = i64::from(f.facing.wrapping_sub(p.facing) as i32);
        f.facing = p.facing.wrapping_add(((df * t) / 1000) as i32 as u32);
    }
}

/// Content of a live HUD hover tooltip.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tooltip {
    pub title: String,
    pub cost_line: Option<String>,
    pub affordable: bool,
    pub anchor: hud::Rect,
    /// **The original's help for the button** (`docs/PLAY.md` P23): the
    /// lines `Scene::load_help_key` reads for its type at the help's level
    /// ([`hud::Names::help_at`]), empty for a button with none.
    pub help: Vec<String>,
}

/// The widest a help row is drawn, in characters; a longer line wraps at
/// its words. Ours: the original's help window is not read.
pub const HELP_COLUMNS: usize = 56;

/// A help line cut into rows of at most `cols` characters at its words.
pub fn wrap(line: &str, cols: usize) -> Vec<String> {
    let mut rows = vec![String::new()];
    for w in line.split_whitespace() {
        let last = rows.last_mut().expect("one row at least");
        if !last.is_empty() && last.chars().count() + 1 + w.chars().count() > cols {
            rows.push(w.to_string());
        } else {
            if !last.is_empty() {
                last.push(' ');
            }
            last.push_str(w);
        }
    }
    rows
}

fn option_title(option: i32) -> Option<&'static str> {
    if let Some(label) = hud::page_label(option) {
        return Some(label);
    }
    Some(match option {
        OPTION_DISBAND => "DISBAND",
        OPTION_SELL => "SELL RESOURCE",
        OPTION_BUY => "BUY RESOURCE",
        0x117 => "RENAME CITY",
        0x1c => "ALARM",
        0x1d => "ALL CLEAR",
        0x33 => "GATHER POINT",
        _ => return None,
    })
}

/// Format non-zero resource costs (`[food, timber, wealth, knowledge, metal, oil]`).
pub fn format_cost(cost: [i32; 6]) -> Option<String> {
    let mut parts = Vec::new();
    for (idx, &amount) in cost.iter().enumerate() {
        if amount > 0 {
            parts.push(format!("{} {}", GOODS[idx], amount));
        }
    }
    (!parts.is_empty()).then(|| parts.join("  "))
}

/// Build a hover tooltip when `hover` sits over a HUD bar [`Cell`].
pub fn tooltip_for_hover(
    hover: Option<(i32, i32)>,
    cells: &[Cell],
    names: &Names,
    scene: &Scene,
    sim: &sim::Sim,
    player: sim::Player,
    verbosity: i32,
) -> Option<Tooltip> {
    let (hx, hy) = hover?;
    let cell = cells.iter().find(|c| c.rect.contains(hx, hy))?;
    let mut title = if cell.slot.ty >= 0 {
        names.of_type_index(cell.slot.ty)
    } else {
        option_title(cell.slot.option)?.to_string()
    };
    if cell.slot.disable != 0 {
        title.push_str(" (LOCKED)");
    }
    let mut cost_line = None;
    let mut affordable = true;
    // A tree id, never a unit record: `Sim::price_of` indexes the unit table
    // with what it is given, and a building's or a technology's tree id is
    // past its end (the pass of 2026-12-16; the reader's first finding).
    if cell.slot.ty >= 0
        && let Some(tree_id) = names.tree_id_of_type_index(cell.slot.ty)
        && let Some(price) = sim.type_price(player, tree_id)
    {
        cost_line = format_cost(price);
        if let Some(leader) = scene.leaders.iter().find(|l| l.who == player) {
            affordable = price
                .iter()
                .enumerate()
                .all(|(i, &c)| c <= 0 || leader.bucket[i] >= c);
        }
    }
    let help = if cell.slot.ty >= 0 {
        names.help_at(cell.slot.ty, verbosity)
    } else {
        Vec::new()
    };
    Some(Tooltip {
        title,
        cost_line,
        affordable,
        anchor: cell.rect,
        help,
    })
}

/// Paint a crisp tooltip box above `tip.anchor`, clamped inside `screen`.
pub fn paint_tooltip(p: &mut Painter, tip: &Tooltip, screen: (i32, i32)) {
    let scale = hud::SCALE;
    let cw = overlay::advance(scale);
    let lh = overlay::line_height(scale);
    let help: Vec<String> = tip
        .help
        .iter()
        .flat_map(|l| wrap(l, HELP_COLUMNS))
        .collect();
    let max_chars = tip
        .title
        .chars()
        .count()
        .max(tip.cost_line.as_ref().map_or(0, |s| s.chars().count()))
        .max(help.iter().map(|l| l.chars().count()).max().unwrap_or(0)) as i32;
    let head = if tip.cost_line.is_some() { 2 } else { 1 };
    let rows = head + help.len() as i32;
    let pad = 3 * scale;
    let w = max_chars * cw + 2 * pad;
    let h = rows * lh + 2 * pad;
    let x = tip
        .anchor
        .x
        .clamp(hud::MARGIN, (screen.0 - w - hud::MARGIN).max(hud::MARGIN));
    let y = (tip.anchor.y - h - hud::MARGIN).max(hud::MARGIN);
    p.rect(x, y, w, h, overlay::PANEL);
    p.rect(x, y, w, scale, overlay::INK);
    p.rect(x, y + h - scale, w, scale, overlay::INK);
    p.text(x + pad, y + pad, &tip.title, scale, overlay::INK);
    if let Some(cost) = &tip.cost_line {
        let col = if tip.affordable {
            [0.80, 0.94, 0.72]
        } else {
            [0.98, 0.42, 0.38]
        };
        p.text(x + pad, y + pad + lh, cost, scale, col);
    }
    for (i, line) in help.iter().enumerate() {
        let row = head + i as i32;
        p.text(x + pad, y + pad + row * lh, line, scale, overlay::INK);
    }
}

/// **Where a gather point is drawn** (`docs/PLAY.md` P8, item 5296), from
/// the building it belongs to at `home`. The sim's `GatherPoint` holds
/// `(o, who)` in `pos` under action 3 (`docs/PRODUCTION.md`, "The gather
/// point"; `sim::cities::rally`), so that point is the object it names, at
/// its place in `scene`, and `None` when the scene holds no such object.
/// `(−1, −1)` under any other action is "inside" (`GatherPoint::is_inside
/// @00730400`): the building's own point. Any other point is the ground's,
/// at the terrain's height there.
pub fn gather_point_at(
    p: &sim::cities::rally::GatherPoint,
    home: (i32, i32, i32),
    scene: &Scene,
    terrain: &TerrainScene,
) -> Option<(i32, i32, i32)> {
    if p.action == 3 {
        return object_pos(scene, p.pos.y, p.pos.x);
    }
    if p.pos.x < 0 || p.pos.y < 0 {
        return Some(home);
    }
    Some((p.pos.x, p.pos.y, terrain_height(terrain, p.pos.x, p.pos.y)))
}

/// **The rally lines of the selection's own buildings** (item 5296): each
/// a polyline in world points, from the building through its gather
/// points in order ([`gather_point_at`]). A point naming an object the
/// scene does not hold breaks the line there.
pub fn rally_lines(
    selection: &[ObjId],
    player: sim::Player,
    sim: &sim::Sim,
    scene: &Scene,
    terrain: &TerrainScene,
) -> Vec<Vec<Option<(i32, i32, i32)>>> {
    let mut out = Vec::new();
    for b in &sim.buildings {
        if b.owner != player || b.gather.is_empty() {
            continue;
        }
        let id = ObjId {
            who: b.owner,
            o: b.index,
        };
        if !selection.contains(&id) {
            continue;
        }
        let home = (b.pos.x, b.pos.y, b.z);
        let mut line = vec![Some(home)];
        line.extend(
            b.gather
                .iter()
                .map(|gp| gather_point_at(gp, home, scene, terrain)),
        );
        out.push(line);
    }
    out
}

/// Draw rally-point lines and diamond flags for selected own buildings
/// ([`rally_lines`]).
pub fn paint_rally_points(
    p: &mut Painter,
    selection: &[ObjId],
    player: sim::Player,
    sim: &sim::Sim,
    scene: &Scene,
    terrain: &TerrainScene,
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
) {
    let col = [0.98, 0.85, 0.30];
    for line in rally_lines(selection, player, sim, scene, terrain) {
        let mut prev = line[0].and_then(|(x, y, z)| project(x, y, z));
        for at in &line[1..] {
            let next = at.and_then(|(x, y, z)| project(x, y, z));
            if let (Some(a), Some(c)) = (prev, next) {
                p.line(a, c, 2, col);
            }
            if let Some((cx, cy)) = next {
                let pts = [(cx, cy - 7), (cx + 9, cy), (cx, cy + 7), (cx - 9, cy)];
                for k in 0..4 {
                    p.line(pts[k], pts[(k + 1) % 4], 2, col);
                }
            }
            prev = next;
        }
    }
}

/// What the end of a game says to `player`, and in what colour: nothing
/// while it is live.
pub fn endgame_headline(sim: &sim::Sim, player: sim::Player) -> Option<(&'static str, [f32; 3])> {
    let end = sim.leader_endgame(player);
    let over = sim.game_over() || end.won || end.defeated_by >= 0;
    if !over {
        return None;
    }
    Some(if end.won {
        ("VICTORY", [0.98, 0.85, 0.30])
    } else if end.defeated_by >= 0 {
        ("DEFEAT", [0.98, 0.35, 0.32])
    } else {
        ("GAME OVER", overlay::INK)
    })
}

/// Draw a centred Victory / Defeat banner when the match has ended.
pub fn paint_endgame(p: &mut Painter, sim: &sim::Sim, player: sim::Player, screen: (i32, i32)) {
    let Some((headline, accent)) = endgame_headline(sim, player) else {
        return;
    };
    let sub = format!("{}  -  ESC MENU  Q QUITS", hud::clock(sim.frame));
    let scale = hud::SCALE;
    let cw = overlay::advance(scale);
    let lh = overlay::line_height(scale);
    let w = (headline.len().max(sub.len()) as i32) * cw + 8 * scale;
    let h = 2 * lh + 6 * scale;
    let x = (screen.0 - w) / 2;
    let y = hud::MARGIN + 3 * lh;
    p.rect(x, y, w, h, overlay::PANEL);
    p.rect(x, y, w, 2 * scale, accent);
    p.rect(x, y + h - scale, w, scale, accent);
    let hx = x + (w - headline.len() as i32 * cw) / 2;
    let sx = x + (w - sub.len() as i32 * cw) / 2;
    p.text(hx, y + 2 * scale, headline, scale, accent);
    p.text(sx, y + 3 * scale + lh, &sub, scale, overlay::INK);
}

/// A mouse button as the host's messages name it: its `WM_*BUTTONDOWN`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostButton {
    Left,
    Right,
    Middle,
    /// An extra button, by its `XBUTTON` number.
    Extra(u16),
}

impl HostButton {
    /// The button's own `MK_*` bit in a press's `wParam`; an extra button
    /// beyond the two `MK_XBUTTON`s has none.
    fn mk(self) -> u32 {
        match self {
            HostButton::Left => 0x1,
            HostButton::Right => 0x2,
            HostButton::Middle => 0x10,
            HostButton::Extra(1) => 0x20,
            HostButton::Extra(2) => 0x40,
            HostButton::Extra(_) => 0,
        }
    }
}

/// One button press as the host's double-click test reads it (§66.2): the
/// message, its `wParam` (the `MK_*` state: the buttons held, this one
/// among them, and Shift and Ctrl), its time and its point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostPress {
    pub button: HostButton,
    pub wparam: u32,
    /// The message time, milliseconds, wrapping as the host's does.
    pub time: u32,
    pub pos: (i32, i32),
}

/// `MK_SHIFT` and `MK_CONTROL`.
pub const MK_SHIFT: u32 = 0x4;
pub const MK_CONTROL: u32 = 0x8;

/// Whether `next` is the double of `last` (§66.2, Wine 11.0's
/// `win32u.so` at `a7171`–`a7219`): the same message and the same
/// `wParam`, sooner than [`DOUBLE_CLICK_MS`], and within half of
/// [`DOUBLE_CLICK_RECT`] on each axis. What either press is over plays
/// no part (§66.1).
pub fn host_pairs(last: &HostPress, next: &HostPress) -> bool {
    next.button == last.button
        && next.wparam == last.wparam
        && next.time.wrapping_sub(last.time) < DOUBLE_CLICK_MS
        && (next.pos.0 - last.pos.0).abs() < DOUBLE_CLICK_RECT.0 / 2
        && (next.pos.1 - last.pos.1).abs() < DOUBLE_CLICK_RECT.1 / 2
}

/// The host's double-click recognition, fed every button press and release
/// the window sees (§66.2): the original recognises none itself, and its
/// window class asks the host for them (`CS_DBLCLKS`).
#[derive(Clone, Debug, Default)]
pub struct DoubleClick {
    /// The last press that was not itself a double.
    last: Option<HostPress>,
    /// The `MK_*` bits of the buttons held.
    held: u32,
    /// Whether the last left press was a double, until its release takes it.
    left: bool,
}

impl DoubleClick {
    /// A press of `button` at `time` and `pos`, Shift and Ctrl as given:
    /// true when the host makes it a double (`WM_*BUTTONDBLCLK`). A double
    /// clears the stored press, so a third press starts a new pair; any
    /// other press, of any button, replaces it.
    pub fn down(
        &mut self,
        button: HostButton,
        time: u32,
        pos: (i32, i32),
        shift: bool,
        ctrl: bool,
    ) -> bool {
        self.held |= button.mk();
        let wparam =
            self.held | if shift { MK_SHIFT } else { 0 } | if ctrl { MK_CONTROL } else { 0 };
        let press = HostPress {
            button,
            wparam,
            time,
            pos,
        };
        let double = self.last.is_some_and(|l| host_pairs(&l, &press));
        self.last = (!double).then_some(press);
        if button == HostButton::Left {
            self.left = double;
        }
        double
    }

    /// Whether the left press now being released was a double: the
    /// original acts on it at the press (`Console::on_left_double_click`),
    /// ours at the release that makes it a click (§66.4).
    pub fn take_left(&mut self) -> bool {
        std::mem::take(&mut self.left)
    }

    /// A release of `button`: it leaves the held state, and nothing else.
    pub fn up(&mut self, button: HostButton) {
        self.held &= !button.mk();
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Collect every own living unit of the same type as `anchor` whose screen
/// projection lies inside `screen`, keeping `anchor` first.
pub fn visible_same_type(
    anchor: ObjId,
    player: sim::Player,
    scene: &Scene,
    screen: (i32, i32),
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
) -> Vec<ObjId> {
    let Some(base) = scene
        .units
        .iter()
        .find(|u| u.id == anchor && u.owner == player && u.health > 0)
    else {
        return Vec::new();
    };
    let Some(ty) = base.ty else {
        return vec![anchor];
    };
    let mut out = vec![anchor];
    for u in &scene.units {
        if u.id == anchor || u.owner != player || u.health <= 0 || u.ty != Some(ty) {
            continue;
        }
        if let Some((px, py)) = project(u.pos.x, u.pos.y, u.z)
            && (0..screen.0).contains(&px)
            && (0..screen.1).contains(&py)
        {
            out.push(u.id);
        }
    }
    // `SelectGroup::add` takes no member past its cap, and a box's selection
    // is cut to it; a group longer than that is one the original cannot mint.
    out.truncate(crate::input::SELECT_CAP);
    out
}

/// **The building cycles, `KEYMAP_OPTION_CYCLE_*`** (item 5309,
/// `docs/CLIENT_INPUT.md` §43): `(key, virtual key, TypeIndex)` of each
/// plain entry, option 101 with its building type as the param
/// (`KeyMap::keymap_options`), in the order of [`crate::play::keys::CYCLE_ENTRIES`]:
/// the city (`_CYCLE_VILLAGE`, 414), the Library (435), the Market (436),
/// the Barracks (427), the Stable (428), the Siege Factory (430), the Dock
/// (432), the Airbase (447), the Silo (520), the Senate (438) and the
/// University (420, item 5313). Each but the Senate has a ctrl twin (option
/// 116) and a shift twin (option 109) keyed with the plain entry as its
/// `dependent`; the Senate's ctrl twin is option 101 again. The
/// University's walk is [`cycle_university`]'s, not [`cycle_buildtype`]'s.
pub const CYCLE_KEYS: [(char, i32, i32); 11] = [
    ('c', 0x43, 0x19e),
    ('l', 0x4c, 0x1b3),
    ('n', 0x4e, 0x1b4),
    ('k', 0x4b, 0x1ab),
    ('s', 0x53, 0x1ac),
    ('o', 0x4f, 0x1ae),
    ('d', 0x44, 0x1b0),
    ('i', 0x49, 0x1bf),
    ('x', 0x58, 0x208),
    ('[', 0xdb, 0x1b6),
    ('u', 0x55, UNIVERSITY),
];

/// **The three types whose cycle asks the city's race** (item 5320,
/// `docs/CLIENT_INPUT.md` §47): `do_cycle_buildtype@0071f440` walks a
/// Library (`0x1b3`), Market (`0x1b4`) or Temple (`0x1b5`) standing in a
/// city only when that city's `race` (`CityData +0x5f`) is the player's,
/// keyed on the cycle's own type (`param_1`). A captured city not yet
/// assimilated keeps its three out of the walk.
pub const LIBRARY_MARKET_TEMPLE: [i32; 3] = [0x1b3, 0x1b4, 0x1b5];

/// The University's TypeIndex, `0x1a4`: `do_cycle_buildtype@0071f440`
/// hands this type to `do_cycle_university@0071ede0` before anything else.
pub const UNIVERSITY: i32 = 0x1a4;

/// The cycle's options: the plain press (101), the ctrl twin (116,
/// `_NOZOOM`) and the shift twin (109, `_ALL`).
pub const OPTION_CYCLE_BUILDTYPE: u16 = 101;
pub const OPTION_CYCLE_NOZOOM: u16 = 116;
pub const OPTION_CYCLE_ALL: u16 = 109;

/// How soon a press must follow the last to be its next level, in
/// milliseconds: `Options::get_cycle_level@00721120`'s `timeGetTime`
/// difference, `< 400`.
pub const CYCLE_LEVEL_MS: u64 = 400;

/// **`Options::get_cycle_level@00721120`**: a press of the same option on
/// the same type under [`CYCLE_LEVEL_MS`] after the last is one level
/// more, any other press level 1. The shift twin never asks it.
#[derive(Clone, Copy, Debug, Default)]
pub struct CycleClock {
    last: Option<(u64, u16, i32)>,
    level: u32,
}

impl CycleClock {
    /// The press's level at `now_ms`, the stamp kept for the next.
    pub fn level(&mut self, now_ms: u64, option: u16, ty: i32) -> u32 {
        let again = self.last.is_some_and(|(at, o, t)| {
            now_ms.saturating_sub(at) < CYCLE_LEVEL_MS && o == option && t == ty
        });
        self.last = Some((now_ms, option, ty));
        self.level = if again { self.level + 1 } else { 1 };
        self.level
    }
}

/// What a cycle press does, from its level (`do_cycle_buildtype`'s
/// `param_4` and `get_cycle_level`): 1 selects the next building of the
/// type, 2 the next with the camera on it, 3 and on, or the shift twin,
/// every one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CycleMode {
    Next,
    NextAndLook,
    Every,
}

impl CycleMode {
    pub fn of_level(level: u32) -> Self {
        match level {
            0 | 1 => Self::Next,
            2 => Self::NextAndLook,
            _ => Self::Every,
        }
    }
}

/// A cycle's new selection, and where the camera goes.
pub type Cycled = (Vec<ObjId>, Option<(f32, f32)>);

/// **`Options::do_cycle_buildtype@0071f440`** for every type but the
/// University's: the new selection, and where the camera goes, or `None`
/// where the original leaves both (a `Next` that finds nothing).
///
/// The walk is `player`'s own buildings by index from [`sim::BUILD_BASE`],
/// starting after the selection's leader when it is one of `player`'s
/// finished buildings (`ObjectData::is_active_build`: active, and
/// `WallData::is_active`), else after index 2000, wrapping round to the
/// leader. It takes a building finished and alive of the type
/// ([`crate::input::is_of_type`]). `Every` clears the selection and adds
/// every one in the walk's order, cut at the group's cap. A Library,
/// Market or Temple in a city is walked only when the city's race is its
/// owner's ([`LIBRARY_MARKET_TEMPLE`]).
pub fn cycle_buildtype(
    scene: &Scene,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
    ty: i32,
    mode: CycleMode,
) -> Option<Cycled> {
    let finished = |b: &&sim::observe::BuildingScene| b.owner == player && b.active && b.health > 0;
    let start = selection
        .first()
        .filter(|id| building && id.who == player)
        .filter(|id| {
            scene
                .buildings
                .iter()
                .filter(finished)
                .any(|b| b.id == **id)
        })
        .map_or(sim::BUILD_BASE, |id| id.o);
    let mut walk: Vec<&sim::observe::BuildingScene> = scene
        .buildings
        .iter()
        .filter(finished)
        .filter(|b| crate::input::is_of_type(b, ty))
        .filter(|b| !LIBRARY_MARKET_TEMPLE.contains(&ty) || !b.in_city || b.city_race_own)
        .collect();
    walk.sort_by_key(|b| b.id.o);
    let after = walk.iter().position(|b| b.id.o > start).unwrap_or(0);
    walk.rotate_left(after);
    if mode == CycleMode::Every {
        let mut every: Vec<ObjId> = walk.iter().map(|b| b.id).collect();
        every.truncate(crate::input::SELECT_CAP);
        return Some((every, None));
    }
    let b = walk.first()?;
    let look = (mode == CycleMode::NextAndLook).then_some((b.pos.x as f32, b.pos.y as f32));
    Some((vec![b.id], look))
}

/// **`Options::do_cycle_university@0071ede0`** (item 5313,
/// `docs/CLIENT_INPUT.md` §45): U's walk. It takes `player`'s own
/// Universities finished and alive (`is_active_build`) that stand in a city
/// (`BuildData +0x72 ≥ 0`); vslot `+0x180`, `WallData::is_neutralized`,
/// answers no for every one. `Every` clears the selection and adds them in
/// index order from [`sim::BUILD_BASE`], cut at the group's cap. Otherwise
/// none clears the selection; else they are sorted by `weight`
/// ([`sim::Sim::university_cycle_weight`], the fewest first) by the
/// original's own exchange sort, which is not stable, and the press takes
/// the one after the selection's leader in that order, wrapping, or the
/// first when the leader is not among them.
pub fn cycle_university(
    scene: &Scene,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
    mode: CycleMode,
    weight: impl Fn(ObjId) -> i32,
) -> Cycled {
    let finished = |b: &&sim::observe::BuildingScene| b.owner == player && b.active && b.health > 0;
    let leader = selection
        .first()
        .filter(|id| building && id.who == player)
        .filter(|id| {
            scene
                .buildings
                .iter()
                .filter(finished)
                .any(|b| b.id == **id)
        })
        .copied();
    let mut walk: Vec<&sim::observe::BuildingScene> = scene
        .buildings
        .iter()
        .filter(finished)
        .filter(|b| b.university && b.in_city)
        .collect();
    walk.sort_by_key(|b| b.id.o);
    if mode == CycleMode::Every {
        let mut every: Vec<ObjId> = walk.iter().map(|b| b.id).collect();
        every.truncate(crate::input::SELECT_CAP);
        return (every, None);
    }
    if walk.is_empty() {
        return (Vec::new(), None);
    }
    let mut list: Vec<(&sim::observe::BuildingScene, i32)> =
        walk.into_iter().map(|b| (b, weight(b.id))).collect();
    // `0x71f100` to `0x71f1d0`: each slot against every later one, the two
    // exchanged when the earlier weighs more.
    for i in 0..list.len() {
        for j in i + 1..list.len() {
            if list[i].1 > list[j].1 {
                list.swap(i, j);
            }
        }
    }
    let at = leader
        .and_then(|l| list.iter().position(|(b, _)| b.id == l))
        .map_or(0, |p| if p + 1 < list.len() { p + 1 } else { 0 });
    let b = list[at].0;
    let look = (mode == CycleMode::NextAndLook).then_some((b.pos.x as f32, b.pos.y as f32));
    (vec![b.id], look)
}

/// One unit cycle's key: an entry of the original's key map whose option
/// `Options::exec@007188c0` sends to `Options::do_cycle_unittype@0071f8a0`
/// (item 5324, `docs/CLIENT_INPUT.md` §49), with the arguments the
/// listing pushes for it. The modifier states `exec` reads with
/// `GetKeyState` (ctrl, shift, alt) are the entry's own bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnitCycle {
    /// The `KEYMAP_OPTION_*` entry.
    pub entry: usize,
    /// Its resolved key: the virtual key with `0x10000` shift, `0x20000`
    /// ctrl and `0x40000` alt.
    pub key: i32,
    /// `keymap_options`' option for the entry (param -1).
    pub option: u16,
    /// The unit type, `param_1`.
    pub ty: i32,
    /// `param_5`: the press asks `get_cycle_level`, and a level-1 press
    /// puts the camera on the pick.
    pub look: bool,
    /// `param_6`: only idle units (`UnitData::order_type` none).
    pub idle: bool,
    /// `param_8`: every one, without asking the level.
    pub every: bool,
}

/// The Citizen (`0x32`), the Scout (`0x45`) and the Spy (`0x3a`), the
/// types `exec` hands `do_cycle_unittype` on these keys.
pub const CITIZEN: i32 = 0x32;
pub const SCOUT: i32 = 0x45;
pub const SPY: i32 = 0x3a;

const fn unit_cycle(
    entry: usize,
    key: i32,
    option: u16,
    ty: i32,
    [look, idle, every]: [bool; 3],
) -> UnitCycle {
    UnitCycle {
        entry,
        key,
        option,
        ty,
        look,
        idle,
        every,
    }
}

/// **The unit cycles** (item 5324): `.` (0xbe), `'` (0xde) and `;`
/// (0xba) with their twins, each as the listing pushes it. The plain `.`
/// (255, item 5298) is here too, its levels now the original's.
pub const UNIT_CYCLES: [UnitCycle; 12] = [
    unit_cycle(255, 0xbe, 95, CITIZEN, [true, true, false]),
    unit_cycle(256, 0x2_00be, 110, CITIZEN, [false, true, false]),
    unit_cycle(257, 0x1_00be, 103, CITIZEN, [true, true, true]),
    unit_cycle(261, 0xde, 96, SCOUT, [true, false, false]),
    unit_cycle(262, 0x2_00de, 111, SCOUT, [false, false, false]),
    unit_cycle(263, 0x1_00de, 104, SCOUT, [true, false, true]),
    unit_cycle(264, 0xba, 99, SPY, [true, false, false]),
    unit_cycle(265, 0x2_00ba, 114, SPY, [false, false, false]),
    unit_cycle(266, 0x1_00ba, 107, SPY, [true, false, true]),
    unit_cycle(270, 0x4_00be, 117, CITIZEN, [true, false, false]),
    unit_cycle(271, 0x5_00be, 118, CITIZEN, [false, false, true]),
    unit_cycle(272, 0x6_00be, 119, CITIZEN, [false, false, false]),
];

/// What a unit cycle's press does: `(every, idle, look)`. `local_14` is
/// 1 for `every`; else, with `look`, the level asked: 2 is 1 (every one,
/// the idle test kept), 3 and on is 2 (every one, the idle test dropped).
/// The camera moves only on a single pick with `look`.
pub fn unit_cycle_mode(c: &UnitCycle, level: impl FnOnce() -> u32) -> (bool, bool, bool) {
    let mode = if c.every {
        1
    } else if c.look {
        match level() {
            0 | 1 => 0,
            2 => 1,
            _ => 2,
        }
    } else {
        0
    };
    (mode > 0, c.idle && mode < 2, c.look && mode == 0)
}

/// **`Options::do_cycle_unittype@0071f8a0`** (item 5324,
/// `docs/CLIENT_INPUT.md` §49): the walk of `player`'s own slots by index,
/// units first, starting after the selection's leader (a unit's own
/// index; a building's puts every unit after it, so the walk wraps to the
/// first; no leader, slot 0, which is then walked last). A unit is taken
/// when alive and on the map, `is(ty, 0)` (`is`, the lineage test on the
/// list's index) and, with `idle`, idle. `every` clears the selection and
/// adds each in the walk's order, cut at the group's cap; otherwise the
/// first is the selection, the camera on it with `look`, or `None` where
/// the original leaves both.
pub fn cycle_unittype(
    sim: &sim::Sim,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
    (every, idle, look): (bool, bool, bool),
    is: impl Fn(usize) -> bool,
) -> Option<Cycled> {
    let start = match selection.first().filter(|id| id.who == player) {
        Some(_) if building => i32::MAX,
        Some(id) => id.o as i32,
        None => 0,
    };
    let mut walk: Vec<(i16, sim::Pos)> = sim
        .units
        .iter()
        .enumerate()
        .filter(|(i, u)| {
            u.owner == player
                && u.health > 0
                && u.on_map
                && u.inside.is_none()
                && is(*i)
                && (!idle || u.orders.is_empty())
        })
        .map(|(_, u)| (u.index, u.pos))
        .collect();
    walk.sort_by_key(|(o, _)| *o);
    let after = walk
        .iter()
        .position(|(o, _)| *o as i32 > start)
        .unwrap_or(0);
    walk.rotate_left(after);
    let id = |o| ObjId { who: player, o };
    if every {
        let mut all: Vec<ObjId> = walk.iter().map(|&(o, _)| id(o)).collect();
        all.truncate(crate::input::SELECT_CAP);
        return Some((all, None));
    }
    let &(o, pos) = walk.first()?;
    Some((vec![id(o)], look.then_some((pos.x as f32, pos.y as f32))))
}

/// One general cycle's key (item 5332, `docs/CLIENT_INPUT.md` §53): an
/// entry whose option `Options::exec@007188c0` sends to
/// `Options::do_cycle_general@00720930`, with the four arguments the
/// listing pushes for it on its own entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneralCycle {
    /// The `KEYMAP_OPTION_*` entry.
    pub entry: usize,
    /// Its resolved key, as [`UnitCycle::key`].
    pub key: i32,
    /// `keymap_options`' option for the entry (param -1).
    pub option: u16,
    /// `param_1`: every hero, the selection cleared first.
    pub every: bool,
    /// `param_3`: the press asks `get_cycle_level` (when not `every`), and
    /// a single pick moves the camera (`param_2`, the zoom, is not ported).
    pub look: bool,
    /// `param_4`: only a government hero (`is_gov_hero`, the Patriot).
    pub patriot: bool,
}

const fn general_cycle(
    entry: usize,
    key: i32,
    option: u16,
    [every, look, patriot]: [bool; 3],
) -> GeneralCycle {
    GeneralCycle {
        entry,
        key,
        option,
        every,
        look,
        patriot,
    }
}

/// **The general cycles** (item 5332): `/` (0xbf) and its twins, options
/// 98, 113 and 106, and the Patriot's `]` (0xdd), options 325 and 326,
/// each `(param_1, param_3, param_4)` as the listing pushes it
/// (`0x71966a`, `0x7195b5`, `0x71950a`, `0x719d20`, `0x719d28`).
pub const GENERAL_CYCLES: [GeneralCycle; 5] = [
    general_cycle(258, 0xbf, 98, [false, true, false]),
    general_cycle(259, 0x2_00bf, 113, [false, false, false]),
    general_cycle(260, 0x1_00bf, 106, [true, true, false]),
    general_cycle(437, 0xdd, 325, [false, true, true]),
    general_cycle(438, 0x2_00dd, 326, [false, false, true]),
];

/// What a general cycle's press does: `(every, look)`. `param_1` is
/// `every`; else, with `look`, the level asked: 2 and on is every hero.
/// The camera moves only on a single pick with `look`.
pub fn general_cycle_mode(c: &GeneralCycle, level: impl FnOnce() -> u32) -> (bool, bool) {
    let every = c.every || (c.look && level() >= 2);
    (every, c.look && !every)
}

/// **`Options::do_cycle_general@00720930`** (item 5332,
/// `docs/CLIENT_INPUT.md` §53). The start is the selection's leader (a
/// building's after every unit; none, slot 0, walked last), and with
/// `every` the selection is cleared first. A hero in the selection (its
/// members in order, alive and on the map) becomes the start; with none
/// and a single pick, a first pass takes only a government hero, a second
/// any. The walk is `player`'s own slots by index, wrapping, alive, on
/// the map and `is_hero`, and, with `patriot` or on that first pass,
/// `is_gov_hero` (`hero` answers the two for a list index). A single pick
/// is the hero, or the group `group` answers for it, the camera on it
/// with `look`; `None` where nothing is found, which leaves both. `every`
/// is each in the walk's order, cut at the group's cap.
#[allow(clippy::too_many_arguments)]
pub fn cycle_general(
    sim: &sim::Sim,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
    (every, look): (bool, bool),
    patriot: bool,
    hero: impl Fn(usize) -> (bool, bool),
    group: impl Fn(usize) -> Option<Vec<usize>>,
) -> Option<Cycled> {
    let taken = |u: &sim::Unit| u.owner == player && u.health > 0 && u.on_map && u.inside.is_none();
    let mut start = match selection.first().filter(|id| id.who == player) {
        Some(_) if building => i32::MAX,
        Some(id) => id.o as i32,
        None => 0,
    };
    // `0x720a1a`: the selection's members, after the clear.
    let held = if every || building {
        None
    } else {
        selection.iter().find_map(|id| {
            sim.units
                .iter()
                .enumerate()
                .find(|(i, u)| id.who == player && u.index == id.o && taken(u) && hero(*i).0)
        })
    };
    if let Some((_, u)) = held {
        start = u.index as i32;
    }
    let passes: &[bool] = if held.is_some() || every {
        &[false]
    } else {
        &[true, false]
    };
    let id = |o| ObjId { who: player, o };
    let mut all = Vec::new();
    for &first in passes {
        let mut walk: Vec<(usize, &sim::Unit)> = sim
            .units
            .iter()
            .enumerate()
            .filter(|(i, u)| {
                let (h, gov) = hero(*i);
                taken(u) && h && (!(patriot || first) || gov)
            })
            .collect();
        walk.sort_by_key(|(_, u)| u.index);
        let after = walk
            .iter()
            .position(|(_, u)| u.index as i32 > start)
            .unwrap_or(0);
        walk.rotate_left(after);
        if every {
            all.extend(walk.iter().map(|(_, u)| id(u.index)));
            continue;
        }
        if let Some(&(i, u)) = walk.first() {
            let picked = group(i).map_or_else(
                || vec![id(u.index)],
                |g| g.iter().map(|&m| id(sim.units[m].index)).collect(),
            );
            return Some((picked, look.then_some((u.pos.x as f32, u.pos.y as f32))));
        }
    }
    if every {
        all.truncate(crate::input::SELECT_CAP);
        return Some((all, None));
    }
    None
}

/// **`GroupsData::find_group_const@007084c0`, then
/// `SelectGroups::select_group@00716120`** for the general cycle's pick
/// (item 5338, `docs/CLIENT_INPUT.md` §57.1): the first of `u`'s owner's
/// pool indices `0..46` whose one record lists `u` (its slot open), as
/// that record's live members in list order; `None` when no record lists
/// it. The record of an index is [`sim::Sim::pool_list`]'s, the one the
/// `GROUPDATA` diff compares, so a stale seat beside the index's record
/// (`docs/GROUPS.md` §28) is not read (5332a). `select_group` copies the
/// record raw; the selection keeps its live members, as every pick here.
pub fn pool_group(sim: &sim::Sim, u: usize) -> Option<Vec<usize>> {
    let unit = sim.units.get(u).filter(|x| x.alive())?;
    let who = unit.owner;
    let list = (0..POOL_GROUPS)
        .map(|s| sim.pool_list(who, s))
        .find(|l| l.contains(&unit.index))?;
    Some(
        list.iter()
            .filter_map(|&o| unit_of(sim, who, o))
            .filter(|&m| sim.units[m].alive())
            .collect(),
    )
}

/// The pool indices a player's own groups take, `0..0x2e`: the bound of
/// `find_group_const`'s walk (`0x2d` the last) and of
/// `do_cycle_military`'s two group walks.
pub const POOL_GROUPS: u8 = 0x2e;

/// The unit `who` holds under object number `o`, if one.
fn unit_of(sim: &sim::Sim, who: sim::Player, o: i16) -> Option<usize> {
    sim.units
        .iter()
        .position(|x| x.owner == who && x.index == o)
}

/// One military cycle's key (item 5338, `docs/CLIENT_INPUT.md` §57): an
/// entry whose option `Options::exec@007188c0` sends to
/// `Options::do_cycle_military@0071fde0`, with the arguments the listing
/// pushes for it (§53.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MilitaryCycle {
    /// The `KEYMAP_OPTION_*` entry.
    pub entry: usize,
    /// Its resolved key, as [`UnitCycle::key`].
    pub key: i32,
    /// `keymap_options`' option for the entry (param -1).
    pub option: u16,
    /// `param_1`: every military unit, the selection cleared first.
    pub every: bool,
    /// `param_3`: the press asks `get_cycle_level` (when not `every`), and
    /// a single pick moves the camera (`param_2`, the zoom, is not ported).
    pub look: bool,
}

/// **The military cycles** (item 5338): `,` (0xbc) and its twins, options
/// 97, 112 and 105, each `(param_1, param_3)` as the listing pushes it
/// (`0x71960a`, `0x719578`, `0x7194c4`; §53.1).
pub const MILITARY_CYCLES: [MilitaryCycle; 3] = [
    MilitaryCycle {
        entry: 252,
        key: 0xbc,
        option: 97,
        every: false,
        look: true,
    },
    MilitaryCycle {
        entry: 253,
        key: 0x2_00bc,
        option: 112,
        every: false,
        look: false,
    },
    MilitaryCycle {
        entry: 254,
        key: 0x1_00bc,
        option: 105,
        every: true,
        look: true,
    },
];

/// What a military cycle's press does: `(every, look)`, as
/// [`general_cycle_mode`]: `param_1`, else with `look` the level asked, 2
/// and on every one (`local_c` 1 or 2, both every).
pub fn military_cycle_mode(c: &MilitaryCycle, level: impl FnOnce() -> u32) -> (bool, bool) {
    let every = c.every || (c.look && level() >= 2);
    (every, c.look && !every)
}

/// What `do_cycle_military` asks of one unit's type (item 5338, §57.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Military {
    /// `GroupData::count`'s `COUNT_MILITARY` arm, less its `is_active`:
    /// an attack (`+0x1e8`) and not `has_objmask(4)` (`CIVILIAN`), or
    /// `is(GENERAL)` or `is(SUPPLYWAGON)`.
    pub counts: bool,
    /// The walk's own type tests: [`Self::counts`], and an air type
    /// (`domain` `+0x218` 2) only when `is(HELICOPTER)`.
    pub walks: bool,
    /// A sea type (`domain` 1): `param_1` adds none.
    pub sea: bool,
}

/// `HELICOPTER` (`0x136`), the one air lineage the walk takes.
const HELICOPTER: usize = 0x136;

/// [`Military`] for unit `i`, off its type's combat profile and the
/// lineage test; a typeless unit is none of the three.
pub fn military_of(sim: &sim::Sim, i: usize) -> Military {
    use sim::territory::attrition::Domain;
    let Some(p) = sim.units[i]
        .ty
        .and_then(|t| sim.tables.unit_types.get(t))
        .map(|t| t.combat)
    else {
        return Military::default();
    };
    let is = |t| sim.unit_cycle_is(i, t);
    let counts = (p.attack != 0 && p.obj_masks & sim::combat::mask::CIVILIAN == 0)
        || is(sim::ids::ty::GENERAL)
        || is(sim::ids::ty::SUPPLYWAGON);
    Military {
        counts,
        walks: counts && (p.domain != Domain::Air || is(HELICOPTER)),
        sea: p.domain == Domain::Sea,
    }
}

/// **`Options::do_cycle_military@0071fde0`** (item 5338,
/// `docs/CLIENT_INPUT.md` §57.2). The leader is the selection's first
/// member when it is `player`'s, else object 0. A unit is walked when
/// `player`'s, alive, on the map, its squad's captain (`is_captain`) and
/// [`Military::walks`]; a single pick takes only one in no group (`+0x80`
/// −1), and `every` adds every one but a sea type. A group is taken when
/// its record (`record`, a pool index's list as object numbers) does not
/// list the leader and its normalized copy (the members alive whose
/// back-pointer names the index) holds one that [`Military::counts`]:
/// that copy is the selection, the camera on its first member.
///
/// The order: with a single pick and a leader in a group, the groups from
/// the leader's on, the units from the first, the groups before it;
/// otherwise the units after the leader (every unit after a building), on
/// a single pick every group, then the units to the leader. `every` is
/// each in that order, cut at the group's cap; a single pick finding
/// nothing is `None`, which leaves the selection and the camera.
pub fn cycle_military(
    sim: &sim::Sim,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
    (every, look): (bool, bool),
    military: impl Fn(usize) -> Military,
    record: impl Fn(u8) -> Vec<i16>,
) -> Option<Cycled> {
    let id = |o| ObjId { who: player, o };
    let at = |i: usize| {
        let p = sim.units[i].pos;
        (p.x as f32, p.y as f32)
    };
    // `local_1c`: the leader, the selection's own, else object 0.
    let leader = selection
        .first()
        .filter(|s| s.who == player)
        .map_or(0, |s| s.o);
    let leader_unit = unit_of(sim, player, leader);
    // `GroupData::member(leader, who, 1)`: the leader's slot open, and
    // listed. A building's slot is open.
    let open = leader_unit.is_none_or(|i| sim.units[i].alive());
    let group = |s: u8| -> Option<Cycled> {
        let list = record(s);
        if open && list.contains(&leader) {
            return None;
        }
        // `Group::normalize` on the copy, its `id` the index's: a member
        // stays alive and naming the index (`Sim::seat_normalize`'s two).
        let kept: Vec<usize> = list
            .iter()
            .filter_map(|&o| unit_of(sim, player, o))
            .filter(|&i| sim.units[i].alive() && sim.units[i].group_ptr == Some(s))
            .collect();
        let first = *kept.first()?;
        if !kept.iter().any(|&i| military(i).counts) {
            return None;
        }
        let mut picked: Vec<ObjId> = kept.iter().map(|&i| id(sim.units[i].index)).collect();
        picked.truncate(crate::input::SELECT_CAP);
        Some((picked, look.then(|| at(first))))
    };
    let mut walk: Vec<usize> = (0..sim.units.len())
        .filter(|&i| {
            let u = &sim.units[i];
            u.owner == player
                && u.alive()
                && u.on_map
                && u.inside.is_none()
                && u.captain
                && military(i).walks
        })
        .collect();
    walk.sort_by_key(|&i| sim.units[i].index);
    let single = |units: &[usize]| {
        units
            .iter()
            .find(|&&i| sim.units[i].group_ptr.is_none())
            .map(|&i| (vec![id(sim.units[i].index)], look.then(|| at(i))))
    };
    // The group half (`0x71ff0d`): a single pick, a unit leading, in a
    // group.
    let led = (!building && !every)
        .then_some(leader_unit)
        .flatten()
        .and_then(|i| sim.units[i].group_ptr);
    if let Some(g) = led {
        return (g..POOL_GROUPS)
            .find_map(group)
            .or_else(|| single(&walk))
            .or_else(|| (0..g).find_map(group));
    }
    // `local_24`: the walk's start, −1 under a building.
    let start = if building { -1 } else { i32::from(leader) };
    let (after, to): (Vec<usize>, Vec<usize>) = walk
        .iter()
        .partition(|&&i| i32::from(sim.units[i].index) > start);
    if every {
        let mut all: Vec<ObjId> = after
            .iter()
            .chain(&to)
            .filter(|&&i| !military(i).sea)
            .map(|&i| id(sim.units[i].index))
            .collect();
        all.truncate(crate::input::SELECT_CAP);
        return Some((all, None));
    }
    single(&after)
        .or_else(|| (0..POOL_GROUPS).find_map(group))
        .or_else(|| single(&to))
}

/// **Home, `KEYMAP_OPTION_ALL_CURRENT`** (220, option 120;
/// `Options::do_all_current@00721190`, item 5299): the selection becomes
/// every one of `player`'s own, alive and on the map (vslot `+0xbc`,
/// `UnitData::is_on_map`: a garrison's units are not in
/// [`Scene::units`]), whose type is a type of a member of the selection,
/// in index order, cut at the group's cap. A selection of buildings
/// (`building`) takes buildings, of units units. An empty selection names
/// no type, and the original's clear leaves it empty.
pub fn all_current(
    scene: &Scene,
    player: sim::Player,
    selection: &[ObjId],
    building: bool,
) -> Vec<ObjId> {
    let mut out: Vec<ObjId> = if building {
        let types: Vec<usize> = scene
            .buildings
            .iter()
            .filter(|b| selection.contains(&b.id) && b.health > 0)
            .filter_map(|b| b.ty)
            .collect();
        scene
            .buildings
            .iter()
            .filter(|b| b.owner == player && b.health > 0)
            .filter(|b| b.ty.is_some_and(|t| types.contains(&t)))
            .map(|b| b.id)
            .collect()
    } else {
        let types: Vec<usize> = scene
            .units
            .iter()
            .filter(|u| selection.contains(&u.id) && u.health > 0)
            .filter_map(|u| u.ty)
            .collect();
        scene
            .units
            .iter()
            .filter(|u| u.owner == player && u.health > 0)
            .filter(|u| u.ty.is_some_and(|t| types.contains(&t)))
            .map(|u| u.id)
            .collect()
    };
    out.sort();
    out.truncate(crate::input::SELECT_CAP);
    out
}

/// Action triggered by clicking a button in the live Escape menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Resume,
    TogglePause,
    Save,
    Load,
    Lobby,
    Quit,
}

/// One clickable row in the Escape menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuButton {
    pub action: MenuAction,
    pub label: &'static str,
    pub rect: hud::Rect,
}

/// Layout of the centred clickable Escape menu.
pub fn escape_menu_buttons(size: (i32, i32), paused: bool) -> [MenuButton; 6] {
    let bw = 360;
    let bh = 40;
    let gap = 10;
    let total_h = 6 * bh + 5 * gap;
    let x = (size.0 - bw) / 2;
    let y0 = (size.1 - total_h) / 2;
    let entries = [
        (MenuAction::Resume, "RESUME  (ESC)"),
        (
            MenuAction::TogglePause,
            if paused {
                "UNPAUSE  (F3)"
            } else {
                "PAUSE  (F3)"
            },
        ),
        (MenuAction::Save, "SAVE GAME"),
        (MenuAction::Load, "LOAD GAME"),
        (MenuAction::Lobby, "RETURN TO LOBBY"),
        (MenuAction::Quit, "QUIT"),
    ];
    let mut out = [MenuButton {
        action: MenuAction::Resume,
        label: "",
        rect: hud::Rect {
            x: 0,
            y: 0,
            w: 0,
            h: 0,
        },
    }; 6];
    for (i, (action, label)) in entries.into_iter().enumerate() {
        out[i] = MenuButton {
            action,
            label,
            rect: hud::Rect {
                x,
                y: y0 + i as i32 * (bh + gap),
                w: bw,
                h: bh,
            },
        };
    }
    out
}

/// Hit-test a click at `(px, py)` against the clickable Escape menu.
pub fn escape_menu_hit(size: (i32, i32), paused: bool, px: i32, py: i32) -> Option<MenuAction> {
    escape_menu_buttons(size, paused)
        .into_iter()
        .find(|b| b.rect.contains(px, py))
        .map(|b| b.action)
}

/// Paint the centred clickable Escape menu with hover highlight.
pub fn paint_escape_menu(
    p: &mut Painter,
    size: (i32, i32),
    paused: bool,
    hover: Option<(i32, i32)>,
) {
    let buttons = escape_menu_buttons(size, paused);
    let pad = 20;
    let box_x = buttons[0].rect.x - pad;
    let box_y = buttons[0].rect.y - pad - overlay::line_height(hud::SCALE) - 8;
    let box_w = buttons[0].rect.w + 2 * pad;
    let last = buttons[buttons.len() - 1].rect;
    let box_h = (last.y + last.h + pad) - box_y;
    p.rect(box_x, box_y, box_w, box_h, overlay::PANEL);
    p.rect(box_x, box_y, box_w, hud::SCALE, overlay::INK);
    p.rect(
        box_x,
        box_y + box_h - hud::SCALE,
        box_w,
        hud::SCALE,
        overlay::INK,
    );
    let title = "GAME MENU";
    let tw = title.len() as i32 * overlay::advance(hud::SCALE);
    p.text(
        box_x + (box_w - tw) / 2,
        box_y + 12,
        title,
        hud::SCALE,
        overlay::INK,
    );
    for b in buttons {
        let hovered = hover.is_some_and(|(hx, hy)| b.rect.contains(hx, hy));
        let bg = if hovered {
            [0.24, 0.28, 0.36]
        } else {
            [0.12, 0.14, 0.18]
        };
        let border = if hovered {
            [0.98, 0.92, 0.55]
        } else {
            [0.45, 0.45, 0.50]
        };
        let r = b.rect;
        p.rect(r.x, r.y, r.w, r.h, bg);
        p.rect(r.x, r.y, r.w, hud::SCALE, border);
        let lw = b.label.len() as i32 * overlay::advance(hud::SCALE);
        let lx = r.x + (r.w - lw) / 2;
        let ly = r.y + (r.h - 7 * hud::SCALE) / 2;
        p.text(lx, ly, b.label, hud::SCALE, overlay::INK);
    }
}

/// `.` at level 1 on a selection of units: the next idle on-map citizen
/// of `player` after the selection's leader, the camera on it. The window
/// runs [`cycle_unittype`] with [`UNIT_CYCLES`]' entry 255 (item 5324);
/// this is that call, for the tests that hold P19's walk.
#[cfg(test)]
pub fn next_idle_citizen(
    sim: &sim::Sim,
    player: sim::Player,
    selection: &[ObjId],
) -> Option<(ObjId, (f32, f32))> {
    let mode = unit_cycle_mode(&UNIT_CYCLES[0], || 1);
    let (ids, look) = cycle_unittype(sim, player, selection, false, mode, |i| {
        sim.units[i].ty == Some(0)
    })?;
    Some((*ids.first()?, look?))
}

/// Map a physical screen pixel `py` on the lobby overlay (`scale = 2`)
/// back to a 0-based line index of [`crate::lobby::Page::lines`].
pub fn lobby_line_at(py: i32, line_count: usize, scale: i32) -> Option<usize> {
    let top = 8 + 2 * scale;
    let lh = overlay::line_height(scale);
    if py < top {
        return None;
    }
    let idx = ((py - top) / lh) as usize;
    (idx < line_count).then_some(idx)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_camera() -> render::Camera {
        render::Camera {
            zoom_distance: 1.0,
            camera_scale: 1.0,
            tilt_angle: 60.0,
            dir_angle: 45.0,
            loc_x: 10_000.0,
            loc_y: 10_000.0,
            loc_x_adjust: 0.0,
            loc_y_adjust: 0.0,
            loc_z_adjust: 0.0,
            angle: 45.0,
            near_plane: 1.0,
            far_plane: 2.0,
            view_ratio: 0.5625,
            parallel: true,
            parallel_distance: 10_429.4,
        }
    }

    fn placed_at(who: u8, o: i16, figure: u16, x: i32, y: i32, z: i32, facing: u32) -> Placed {
        Placed {
            who,
            o,
            figure,
            x,
            y,
            z,
            piece: 42,
            slot: 0,
            frame: 0,
            facing,
        }
    }

    #[test]
    fn mouse_wheel_zoom_moves_and_clamps() {
        let mut cam = test_camera();
        let before = cam.parallel_distance;
        CameraFeel::zoom_lines(&mut cam, 2.0);
        assert!(cam.parallel_distance < before, "scroll up zooms in");

        CameraFeel::zoom_lines(&mut cam, 100.0);
        assert_eq!(cam.parallel_distance, ZOOM_MIN_PDIST);

        CameraFeel::zoom_lines(&mut cam, -100.0);
        assert_eq!(cam.parallel_distance, ZOOM_MAX_PDIST);

        let before_px = cam.parallel_distance;
        CameraFeel::zoom_pixels(&mut cam, 120.0);
        assert!(
            cam.parallel_distance < before_px,
            "trackpad pixel scroll zooms in"
        );
    }

    #[test]
    fn held_arrows_and_edge_scroll_pan_smoothly_and_clamp() {
        let mut cam = test_camera();
        let mut feel = CameraFeel::default();
        let extent = Some((20_000, 20_000));

        // Seed clock at t=0.
        feel.advance(&mut cam, 0, (500, 500), (1920, 1080), true, extent);
        assert_eq!((cam.loc_x, cam.loc_y), (10_000.0, 10_000.0));

        // Hold right arrow for 50 ms.
        feel.arrows.right = true;
        feel.advance(&mut cam, 50, (500, 500), (1920, 1080), true, extent);
        assert!(
            cam.loc_x > 10_000.0 && cam.loc_y < 10_000.0,
            "diagonal pan along dir 45"
        );

        // Opposing arrows cancel.
        let mid = (cam.loc_x, cam.loc_y);
        feel.arrows.left = true;
        feel.advance(&mut cam, 100, (500, 500), (1920, 1080), true, extent);
        assert_eq!((cam.loc_x, cam.loc_y), mid);

        // Edge scroll activates only when focused & cursor inside.
        feel.arrows.clear();
        feel.cursor_inside = true;
        feel.advance(&mut cam, 150, (0, 540), (1920, 1080), true, extent);
        assert!(cam.loc_x < mid.0, "left edge scrolls left");

        // Focus loss clears held keys and disables edge scroll.
        feel.arrows.right = true;
        feel.set_focused(false);
        assert_eq!(feel.arrows, HeldArrows::default());
        let frozen = (cam.loc_x, cam.loc_y);
        feel.advance(&mut cam, 200, (0, 540), (1920, 1080), true, extent);
        assert_eq!((cam.loc_x, cam.loc_y), frozen);

        // Map clamp prevents escaping [0, extent].
        CameraFeel::pan(&mut cam, 1_000_000.0, 0.0, extent);
        assert_eq!(cam.loc_x, 20_000.0);
        assert_eq!(cam.loc_y, 0.0);
    }

    #[test]
    fn middle_mouse_drag_pans_camera() {
        let mut cam = test_camera();
        let mut feel = CameraFeel {
            middle_drag: Some((500, 500)),
            ..Default::default()
        };
        feel.middle_moved(&mut cam, (600, 500), 1080, Some((30_000, 30_000)));
        assert!(cam.loc_x < 10_000.0, "dragging right pulls camera left");
        assert_eq!(feel.middle_drag, Some((600, 500)));
    }

    #[test]
    fn marquee_respects_slop_normalizes_and_paints() {
        assert_eq!(Marquee::active(None, (100, 100)), None);
        assert_eq!(
            Marquee::active(Some(Stroke::new((100, 100), 0)), (104, 104)),
            None
        );
        let mut stroke = Stroke::new((200, 150), 0);
        stroke.move_left((100, 50), 0);
        let m = Marquee::active(Some(stroke), (100, 50)).expect("past slop");
        assert_eq!(
            m,
            Marquee {
                x0: 100,
                y0: 50,
                x1: 200,
                y1: 150
            }
        );
        let mut p = Painter::new((1920, 1080));
        paint_marquee(&mut p, m);
        assert_eq!(p.pos.len(), 8 * 6, "4 halo quads + 4 border quads");
    }

    #[test]
    fn order_pings_paint_and_expire() {
        let mut pings = vec![OrderPing {
            x: 1000,
            y: 2000,
            z: 100,
            started_ms: 100,
            kind: PingKind::Attack,
        }];
        let mut p = Painter::new((1920, 1080));
        paint_pings(&mut p, &mut pings, 250, &|_, _, _| Some((400, 300)));
        assert_eq!(pings.len(), 1);
        assert_eq!(p.pos.len(), 4 * 6, "4 diamond edges");

        let mut p2 = Painter::new((1920, 1080));
        paint_pings(&mut p2, &mut pings, 100 + PING_DURATION_MS, &|_, _, _| {
            Some((400, 300))
        });
        assert!(pings.is_empty(), "expired after PING_DURATION_MS");
        assert!(p2.pos.is_empty());
    }

    #[test]
    fn ping_for_order_extracts_move_attack_and_gather_points() {
        let terrain = TerrainScene {
            width: 4,
            height: 4,
            tile_z: vec![50; 16 * 16],
            corners: Vec::new(),
            land: Vec::new(),
            land_sub: Vec::new(),
            flags: Vec::new(),
            region: Vec::new(),
            region2: Vec::new(),
            mountains: Vec::new(),
            tiles: Vec::new(),
            version: 0,
        };
        let scene = Scene::default();

        let mv = (
            12,
            0,
            vec![Command::MoveTo {
                to_x: 384,
                to_y: 576,
                set_angle: 0,
                angle: 0,
                orders: 0,
                queued: 0,
                form: 0,
                width: 0,
                disembark: 0,
            }],
        );
        let p = ping_for_order(&mv, &scene, &terrain, 1000).expect("move ping");
        assert_eq!((p.x, p.y, p.z, p.kind), (384, 576, 50, PingKind::Move));

        let atk = (
            12,
            0,
            vec![Command::AttackGround {
                to_x: 768,
                to_y: 768,
                queued: 0,
            }],
        );
        let p = ping_for_order(&atk, &scene, &terrain, 1000).expect("attack ping");
        assert_eq!((p.x, p.y, p.z, p.kind), (768, 768, 50, PingKind::Attack));

        let gp = (
            12,
            0,
            vec![Command::GatherPoint {
                x: 192,
                y: 384,
                action: 0,
                add_to_end: 0,
            }],
        );
        let p = ping_for_order(&gp, &scene, &terrain, 1000).expect("gather ping");
        assert_eq!((p.x, p.y, p.z, p.kind), (192, 384, 50, PingKind::Gather));
    }

    #[test]
    fn format_cost_omits_zero_goods_and_tooltip_paints_clamped() {
        assert_eq!(format_cost([0; 6]), None);
        assert_eq!(
            format_cost([50, 0, 25, 0, 10, 0]).as_deref(),
            Some("FOOD 50  WEALTH 25  METAL 10")
        );
        let tip = Tooltip {
            title: "HOPLITE".into(),
            cost_line: Some("FOOD 50  METAL 15".into()),
            affordable: false,
            help: Vec::new(),
            anchor: hud::Rect {
                x: 1850,
                y: 950,
                w: 48,
                h: 48,
            },
        };
        let mut p = Painter::new((1920, 1080));
        paint_tooltip(&mut p, &tip, (1920, 1080));
        assert!(!p.pos.is_empty());
        assert!(
            p.pos
                .iter()
                .all(|pt| (-1.0..=1.0).contains(&pt[0]) && (-1.0..=1.0).contains(&pt[1])),
            "tooltip clamped inside viewport"
        );
    }

    /// Two left presses, the second `dt` ms and `(dx, dy)` px after the first.
    fn pair(dt: u32, dx: i32, dy: i32) -> bool {
        let mut dc = DoubleClick::default();
        assert!(!dc.down(HostButton::Left, 1_000, (400, 300), false, false));
        dc.up(HostButton::Left);
        dc.down(
            HostButton::Left,
            1_000 + dt,
            (400 + dx, 300 + dy),
            false,
            false,
        )
    }

    /// §66.2: the host's window and rectangle at their edges, as Wine
    /// 11.0's own block answers them under the oracle prefix
    /// (`tools/emu/wine_dblclk.py`): 499 ms pairs, 500 does not; a
    /// pixel of drift on either axis pairs, two do not.
    #[test]
    fn a_double_click_is_the_hosts_window_and_rectangle() {
        assert!(pair(0, 0, 0));
        assert!(pair(499, 0, 0), "499 ms is a double");
        assert!(!pair(500, 0, 0), "500 ms is two presses");
        assert!(pair(400, 0, 0), "400 ms is a double");
        for d in [-1, 1] {
            assert!(pair(0, d, 0) && pair(0, 0, d) && pair(0, d, d), "{d} px");
        }
        for d in [-2, 2, 5, -8] {
            assert!(!pair(0, d, 0) && !pair(0, 0, d), "{d} px is two presses");
        }
    }

    /// §66.2: what pairs is the message and its `wParam`, never what a
    /// press is over: Shift on one press and not the other, a right press
    /// between, or a third press after a double, each part a pair; the
    /// pair takes no target at all, so a press on the ground and one on a
    /// unit at its pixel are a double (the original then acts on what
    /// the second picks, `Console::left_click`).
    #[test]
    fn a_double_click_pairs_messages_not_targets() {
        let l = HostButton::Left;
        let mut dc = DoubleClick::default();
        // Shift on the second only.
        dc.down(l, 0, (10, 10), false, false);
        dc.up(l);
        assert!(!dc.down(l, 100, (10, 10), true, false), "Shift parts");
        dc.up(l);
        // Shift on both pairs.
        assert!(dc.down(l, 200, (10, 10), true, false), "Shift on both");
        dc.up(l);
        // A third press after a double starts anew, and a fourth pairs it.
        assert!(!dc.down(l, 250, (10, 10), false, false), "a third");
        dc.up(l);
        assert!(dc.down(l, 300, (10, 10), false, false), "a fourth");
        dc.up(l);
        // A right press between parts a pair.
        dc.down(l, 1_000, (10, 10), false, false);
        dc.up(l);
        dc.down(HostButton::Right, 1_050, (10, 10), false, false);
        dc.up(HostButton::Right);
        assert!(
            !dc.down(l, 1_100, (10, 10), false, false),
            "a right press between"
        );
        dc.up(l);
        // A right double pairs as a left one does.
        assert!(dc.down(l, 1_150, (10, 10), false, false));
        dc.up(l);
        dc.down(HostButton::Right, 2_000, (10, 10), false, false);
        dc.up(HostButton::Right);
        assert!(dc.down(HostButton::Right, 2_100, (10, 10), false, false));
        dc.up(HostButton::Right);
        // A right button held through both presses is in both wParams.
        dc.down(HostButton::Right, 3_000, (10, 10), false, false);
        dc.down(l, 3_010, (10, 10), false, false);
        dc.up(l);
        assert!(
            dc.down(l, 3_020, (10, 10), false, false),
            "held right on both"
        );
        dc.up(l);
        dc.up(HostButton::Right);
        assert!(
            !dc.down(l, 3_030, (10, 10), false, false),
            "held right on one"
        );
    }

    /// The oracle host's own decision block, swept: `RON_DBLCLK_TABLE`'s
    /// rows, or `tools/emu/wine_dblclk.py` run on the Wine install
    /// (`RON_WINE_WIN32U`, else Wine Stable's `win32u.so`), or `None`, said,
    /// where neither is here.
    fn wine_rows() -> Option<String> {
        if let Ok(path) = std::env::var("RON_DBLCLK_TABLE") {
            return Some(std::fs::read_to_string(&path).expect("RON_DBLCLK_TABLE"));
        }
        let so = std::env::var("RON_WINE_WIN32U").unwrap_or_else(|_| {
            "/Applications/Wine Stable.app/Contents/Resources/wine/lib/wine/x86_64-unix/win32u.so"
                .into()
        });
        if !std::path::Path::new(&so).exists() {
            eprintln!("skipping: no Wine win32u.so at {so} (set RON_WINE_WIN32U)");
            return None;
        }
        let emu = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/emu");
        let out = match std::process::Command::new("uv")
            .args(["run", "--locked", "--project", emu, "python"])
            .arg(format!("{emu}/wine_dblclk.py"))
            .arg(&so)
            .output()
        {
            Ok(o) => o,
            Err(e) => {
                eprintln!("skipping: uv not runnable ({e})");
                return None;
            }
        };
        assert!(
            out.status.success(),
            "wine_dblclk.py: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        Some(String::from_utf8(out.stdout).expect("utf-8 rows"))
    }

    /// §66.3: ours against the host's own block on every row of its sweep,
    /// every time to a second past the window and every drift to six
    /// pixels each way, and each identity broken alone. 509 of the rows
    /// are doubles under the oracle prefix (500 times and the 3 × 3
    /// square); a prefix with other settings parts here first.
    #[test]
    fn a_double_click_agrees_with_the_hosts_own_block_on_every_row() {
        let Some(rows) = wine_rows() else {
            return;
        };
        let first = HostPress {
            button: HostButton::Left,
            wparam: 0x1,
            time: 1_000_000,
            pos: (400, 300),
        };
        let (mut n, mut doubles) = (0, 0);
        for line in rows
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
        {
            let (args, want) = line.split_once(" -> ").expect("a row");
            let a: Vec<i64> = args.split(' ').map(|w| w.parse().expect("int")).collect();
            let want = want.trim() == "1";
            n += 1;
            doubles += usize::from(want);
            if a[5] == 0 {
                // Another window: ours has one, so no press can be there.
                assert!(!want, "another window's press paired: `{line}`");
                continue;
            }
            let next = HostPress {
                button: if a[3] == 1 {
                    HostButton::Left
                } else {
                    HostButton::Right
                },
                wparam: if a[4] == 1 { 0x1 } else { 0x1 | MK_SHIFT },
                time: first.time + u32::try_from(a[0]).expect("dt"),
                pos: (first.pos.0 + a[1] as i32, first.pos.1 + a[2] as i32),
            };
            assert_eq!(host_pairs(&first, &next), want, "row `{line}`");
        }
        assert_eq!(n, 1_001 + 169 + 3, "the sweep's rows");
        assert_eq!(doubles, 509, "the prefix's doubles");
        eprintln!("double click: {n} rows of Wine 11.0's block agree");
    }

    #[test]
    fn endgame_banner_paints_only_when_game_ended() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 1);
        let mut p = Painter::new((1920, 1080));
        paint_endgame(&mut p, &sim, 0, (1920, 1080));
        assert!(p.pos.is_empty(), "silent while match is live");

        sim.victory(0, 1);
        paint_endgame(&mut p, &sim, 0, (1920, 1080));
        assert!(!p.pos.is_empty(), "victory banner painted once won");
    }

    #[test]
    fn escape_menu_layout_hits_all_four_actions_and_paints() {
        let size = (1920, 1080);
        let buttons = escape_menu_buttons(size, false);
        for b in buttons {
            let cx = b.rect.x + b.rect.w / 2;
            let cy = b.rect.y + b.rect.h / 2;
            assert_eq!(escape_menu_hit(size, false, cx, cy), Some(b.action));
        }
        assert_eq!(escape_menu_hit(size, false, 0, 0), None);
        let mut p = Painter::new(size);
        paint_escape_menu(&mut p, size, true, Some((960, 540)));
        assert!(!p.pos.is_empty());
    }

    #[test]
    fn lobby_line_at_maps_cursor_y_to_line_index() {
        assert_eq!(lobby_line_at(0, 10, 2), None);
        assert_eq!(lobby_line_at(12, 10, 2), Some(0));
        assert_eq!(lobby_line_at(12 + 2 * 18, 10, 2), Some(2));
        assert_eq!(lobby_line_at(12 + 15 * 18, 10, 2), None);
    }

    #[test]
    fn next_idle_citizen_cycles_round_robin_and_skips_busy() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        let u1 = sim.add_unit(sim::Unit::new(0, 10, sim::Pos::new(100, 100), 100));
        sim.units[u1].ty = Some(0);
        let u2 = sim.add_unit(sim::Unit::new(0, 20, sim::Pos::new(200, 200), 100));
        sim.units[u2].ty = Some(0);
        let non_cit = sim.add_unit(sim::Unit::new(0, 15, sim::Pos::new(300, 300), 100));
        sim.units[non_cit].ty = Some(3);

        let first = next_idle_citizen(&sim, 0, &[]).expect("first idle");
        assert_eq!(first.0, ObjId { who: 0, o: 10 });
        let second = next_idle_citizen(&sim, 0, &[first.0]).expect("second idle");
        assert_eq!(second.0, ObjId { who: 0, o: 20 });
        let wrap = next_idle_citizen(&sim, 0, &[second.0]).expect("wraps back");
        assert_eq!(wrap.0, ObjId { who: 0, o: 10 });
    }

    /// **The general cycles walk as `do_cycle_general` does** (item 5332):
    /// the five entries' modes, the Patriot's first pass, a held hero as
    /// the start, the Patriot's filter, the group a pick brings, and every.
    #[test]
    fn the_general_cycles_walk_as_the_original_s() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        let mut unit = |o: i16, at: i32| {
            let u = sim.add_unit(sim::Unit::new(0, o, sim::Pos::new(at, at), 100));
            sim.units[u].ty = Some(0);
            u
        };
        // Generals 10 and 30, a Patriot 20, a soldier 15 in 10's army.
        let g10 = unit(10, 100);
        let p20 = unit(20, 200);
        let g30 = unit(30, 300);
        let s15 = unit(15, 150);
        let hero = |i: usize| (i != s15, i == p20);
        let group = |i: usize| (i == g10).then(|| vec![g10, s15]);
        let id = |o| ObjId { who: 0, o };
        let at = |e: usize| {
            GENERAL_CYCLES
                .iter()
                .find(|c| c.entry == e)
                .copied()
                .unwrap()
        };
        let run = |sel: &[ObjId], e: usize, level: u32| {
            let c = at(e);
            let mode = general_cycle_mode(&c, || level);
            cycle_general(&sim, 0, sel, false, mode, c.patriot, hero, group)
        };
        // `/` with no hero held: the Patriot first, the camera on it.
        assert_eq!(run(&[], 258, 1), Some((vec![id(20)], Some((200.0, 200.0)))));
        // A hero held: the next hero after it, any; 30 wraps to 10, whose
        // army is the selection.
        assert_eq!(run(&[id(20)], 258, 1).unwrap().0, vec![id(30)]);
        assert_eq!(run(&[id(30)], 258, 1).unwrap().0, vec![id(10), id(15)]);
        // The soldier leads and 30 is held: the start is 30, not 15.
        assert_eq!(
            run(&[id(15), id(30)], 258, 1).unwrap().0,
            vec![id(10), id(15)]
        );
        // The soldier held is no hero: the Patriot's pass again.
        assert_eq!(run(&[id(15)], 258, 1).unwrap().0, vec![id(20)]);
        // Ctrl: no camera, no level.
        assert_eq!(
            general_cycle_mode(&at(259), || panic!("no level")),
            (false, false)
        );
        assert_eq!(run(&[id(20)], 259, 1), Some((vec![id(30)], None)));
        // Twice is every hero, from after the leader, the camera still.
        assert_eq!(
            run(&[id(20)], 258, 2),
            Some((vec![id(30), id(10), id(20)], None))
        );
        assert_eq!(
            general_cycle_mode(&at(260), || panic!("no level")),
            (true, false)
        );
        // `]`: only the Patriot, even with a hero held.
        assert_eq!(run(&[id(10)], 437, 1).unwrap().0, vec![id(20)]);
        assert_eq!(run(&[id(10)], 438, 1), Some((vec![id(20)], None)));
        assert_eq!(run(&[], 437, 3), Some((vec![id(20)], None)));
        // With no Patriot, `/`'s second pass takes a general; `]` none.
        let _ = g30;
        let nogov = |i: usize| (i != s15, false);
        let c = at(258);
        assert_eq!(
            cycle_general(&sim, 0, &[], false, (false, true), c.patriot, nogov, group)
                .unwrap()
                .0,
            vec![id(10), id(15)]
        );
        let c = at(438);
        assert_eq!(
            cycle_general(&sim, 0, &[], false, (false, false), c.patriot, nogov, group),
            None
        );
    }

    /// **The military cycle walks as `do_cycle_military` does** (item
    /// 5338, `docs/CLIENT_INPUT.md` §57): the three entries' arguments,
    /// the single pick's no-group test, a sea unit's place, a follower and
    /// a civilian left out, the normalized copy, the leader's group
    /// skipped, the groups after it before the units, those before it
    /// after, and every.
    #[test]
    fn the_military_cycle_walks_as_the_original_s() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        let mut unit = |o: i16, group: Option<u8>| {
            let u = sim.add_unit(sim::Unit::new(0, o, sim::Pos::new(o.into(), o.into()), 100));
            sim.units[u].group_ptr = group;
            u
        };
        // Armed 10, 25 and 35 (a ship) in no group; 20 and 30 in group 3;
        // a citizen 40 in group 5; 45 alone in group 9; a follower 50.
        for (o, g) in [(10, None), (20, Some(3)), (25, None), (30, Some(3))] {
            unit(o, g);
        }
        let ship = unit(35, None);
        let citizen = unit(40, Some(5));
        unit(45, Some(9));
        let follower = unit(50, None);
        sim.units[follower].captain = false;
        let armed = Military {
            counts: true,
            walks: true,
            sea: false,
        };
        let military = |i: usize| match i {
            _ if i == citizen => Military::default(),
            _ if i == ship => Military { sea: true, ..armed },
            _ => armed,
        };
        // 7 lists 25, which names no group: its normalized copy is empty.
        let record = |s: u8| match s {
            3 => vec![20, 30],
            5 => vec![40],
            7 => vec![25],
            9 => vec![45],
            _ => vec![],
        };
        let id = |o| ObjId { who: 0, o };
        let at = |o: i16| Some((o as f32, o as f32));
        let c = |e: usize| *MILITARY_CYCLES.iter().find(|c| c.entry == e).unwrap();
        let run = |sel: &[ObjId], e: usize, level: u32| {
            let mode = military_cycle_mode(&c(e), || level);
            cycle_military(&sim, 0, sel, false, mode, military, record)
        };
        // The keys' arguments.
        assert_eq!(military_cycle_mode(&c(252), || 1), (false, true));
        assert_eq!(military_cycle_mode(&c(252), || 2), (true, false));
        assert_eq!(military_cycle_mode(&c(252), || 3), (true, false));
        assert_eq!(
            military_cycle_mode(&c(253), || panic!("no level")),
            (false, false)
        );
        assert_eq!(
            military_cycle_mode(&c(254), || panic!("no level")),
            (true, false)
        );
        // From 10: 20 is in a group, 25 is in none.
        assert_eq!(run(&[id(10)], 252, 1), Some((vec![id(25)], at(25))));
        // From 25: 30 grouped, the ship 35 taken by a single pick.
        assert_eq!(run(&[id(25)], 252, 1), Some((vec![id(35)], at(35))));
        // From 35: no unit after it (the citizen and the follower are no
        // pick), so the groups: 3's copy, the camera on its first.
        assert_eq!(run(&[id(35)], 252, 1), Some((vec![id(20), id(30)], at(20))));
        // From 20, in group 3: 3 lists it, 5 counts no military, 7's
        // copy is empty, 9 is the next; ctrl, no camera.
        assert_eq!(run(&[id(20)], 253, 1), Some((vec![id(45)], None)));
        // From 45, in 9: no group after it, so the units from the first.
        assert_eq!(run(&[id(45)], 252, 1).unwrap().0, vec![id(10)]);
        // With only the grouped walked, the groups before 9 come last.
        let grouped = |i: usize| {
            if sim.units[i].group_ptr.is_some() {
                military(i)
            } else {
                Military::default()
            }
        };
        assert_eq!(
            cycle_military(&sim, 0, &[id(45)], false, (false, false), grouped, record)
                .unwrap()
                .0,
            vec![id(20), id(30)]
        );
        // A building's selection starts before every unit; another
        // player's leads from object 0.
        let mode = (false, false);
        let from = |sel: &[ObjId], b| cycle_military(&sim, 0, sel, b, mode, military, record);
        assert_eq!(from(&[id(30)], true).unwrap().0, vec![id(10)]);
        assert_eq!(
            from(&[ObjId { who: 1, o: 30 }], false).unwrap().0,
            vec![id(10)]
        );
        // Every, from after 25 and wrapping; the ship left out.
        assert_eq!(
            run(&[id(25)], 254, 1),
            Some((vec![id(30), id(45), id(10), id(20), id(25)], None))
        );
        // Nothing armed: a single pick leaves the selection.
        let none = |_| Military::default();
        assert_eq!(
            cycle_military(&sim, 0, &[], false, (false, true), none, record),
            None
        );
    }

    /// **The unit cycles walk as `do_cycle_unittype` does** (item 5324):
    /// the twelve entries' arguments, the level's three modes, the idle
    /// test, the lineage, the leader's place and the wrap.
    #[test]
    fn the_unit_cycles_walk_as_the_original_s() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        let mut unit = |o: i16, ty: usize, at: i32| {
            let u = sim.add_unit(sim::Unit::new(0, o, sim::Pos::new(at, at), 100));
            sim.units[u].ty = Some(ty);
            u
        };
        // Citizens 10, 20 and 30 (30 busy), a scout 15, and another
        // player's citizen 5.
        unit(10, 0, 100);
        unit(20, 0, 200);
        let busy = unit(30, 0, 300);
        unit(15, 0x13, 150);
        let theirs = sim.add_unit(sim::Unit::new(1, 5, sim::Pos::new(50, 50), 100));
        sim.units[theirs].ty = Some(0);
        sim.units[busy].orders.push_back(sim::orders::Order {
            flags: 0,
            body: sim::orders::Body::Build(0),
        });
        let citizen = |i: usize| sim.units[i].ty == Some(0);
        let id = |o| ObjId { who: 0, o };
        let at = |e: usize| UNIT_CYCLES.iter().find(|c| c.entry == e).copied().unwrap();
        // `.` at level 1: the next idle citizen, the camera on it.
        let dot = unit_cycle_mode(&at(255), || 1);
        assert_eq!(dot, (false, true, true));
        assert_eq!(
            cycle_unittype(&sim, 0, &[], false, dot, citizen),
            Some((vec![id(10)], Some((100.0, 100.0))))
        );
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(10)], false, dot, citizen).map(|c| c.0),
            Some(vec![id(20)]),
        );
        // After 20 the busy 30 is skipped and the walk wraps to 10.
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(20)], false, dot, citizen).map(|c| c.0),
            Some(vec![id(10)]),
            "the busy citizen is skipped"
        );
        // A building leader puts every unit after it.
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(2003)], true, dot, citizen).map(|c| c.0),
            Some(vec![id(10)]),
        );
        // `.` at level 2: every idle citizen, after the leader; level 3,
        // every citizen, busy or not; no camera either way.
        let two = unit_cycle_mode(&at(255), || 2);
        assert_eq!(two, (true, true, false));
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(10)], false, two, citizen),
            Some((vec![id(20), id(10)], None))
        );
        let three = unit_cycle_mode(&at(255), || 3);
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(10)], false, three, citizen).map(|c| c.0),
            Some(vec![id(20), id(30), id(10)]),
            "level 3 drops the idle test"
        );
        // Shift `.` is every idle citizen without asking the level; ctrl
        // `.` the next idle one, the camera left.
        assert_eq!(
            unit_cycle_mode(&at(257), || panic!("shift asks no level")),
            (true, true, false)
        );
        assert_eq!(unit_cycle_mode(&at(256), || 2), (false, true, false));
        // Alt `.` is any citizen, busy too: after 20 comes 30.
        let alt = unit_cycle_mode(&at(270), || 1);
        assert_eq!(alt, (false, false, true));
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(20)], false, alt, citizen).map(|c| c.0),
            Some(vec![id(30)]),
        );
        assert_eq!(unit_cycle_mode(&at(271), || 1), (true, false, false));
        assert_eq!(unit_cycle_mode(&at(272), || 1), (false, false, false));
        // `'`: the scouts, idle or not; a type with none leaves the
        // selection (`Next`) or clears it (`Every`).
        let scout = |i: usize| sim.units[i].ty == Some(0x13);
        let tick = unit_cycle_mode(&at(261), || 1);
        assert_eq!(tick, (false, false, true));
        assert_eq!(
            cycle_unittype(&sim, 0, &[id(10)], false, tick, scout).map(|c| c.0),
            Some(vec![id(15)]),
        );
        assert_eq!(cycle_unittype(&sim, 0, &[], false, tick, |_| false), None);
        assert_eq!(
            cycle_unittype(&sim, 0, &[], false, (true, false, false), |_| false),
            Some((vec![], None))
        );
        assert_eq!(unit_cycle_mode(&at(263), || 1), (true, false, false));
        assert_eq!(unit_cycle_mode(&at(265), || 1), (false, false, false));
        // Slot 0: with no leader the walk starts after it, so it comes
        // last; a building leader puts it first.
        let mut zero = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        for o in [0, 10] {
            let u = zero.add_unit(sim::Unit::new(0, o, sim::Pos::new(10, 10), 100));
            zero.units[u].ty = Some(0);
        }
        let any = |_: usize| true;
        assert_eq!(
            cycle_unittype(&zero, 0, &[], false, dot, any).map(|c| c.0),
            Some(vec![id(10)]),
            "no leader: slot 0 is walked last"
        );
        assert_eq!(
            cycle_unittype(&zero, 0, &[id(2003)], true, dot, any).map(|c| c.0),
            Some(vec![id(0)]),
            "a building leader: the units from the first"
        );
        // The table: the Citizen, Scout and Spy types, and each twin's key
        // its plain entry's with the twin's bit.
        for c in UNIT_CYCLES {
            let plain = UNIT_CYCLES
                .iter()
                .find(|p| p.ty == c.ty && p.key & 0xffff == c.key & 0xffff && p.key >> 16 & 3 == 0);
            assert!(plain.is_some(), "entry {} has a plain entry", c.entry);
        }
    }

    #[test]
    fn blend_placed_interpolates_endpoints_midpoint_facing_and_skips_teleports() {
        let mut last = vec![
            placed_at(0, 1, 0, 1000, 2000, 100, u32::MAX - 99),
            placed_at(0, 2, 0, 1000, 2000, 100, 0),
        ];
        last.sort_by_key(figure_key);

        // Endpoint 0 = previous tick.
        let mut at_zero = vec![
            placed_at(0, 1, 0, 1200, 2400, 120, 101),
            placed_at(0, 2, 0, 10_000, 2000, 100, 0), // teleport > MAX_INTERP_STEP
        ];
        blend_placed(&mut at_zero, &last, 0);
        assert_eq!(
            (at_zero[0].x, at_zero[0].y, at_zero[0].z),
            (1000, 2000, 100)
        );
        assert_eq!(at_zero[0].facing, u32::MAX - 99);
        assert_eq!(at_zero[1].x, 10_000, "teleport snaps to current");

        // Midpoint 500: wraps cleanly across 0/u32::MAX (u32::MAX - 99 = -100; delta = +200 -> +100 -> 0).
        let mut at_half = vec![placed_at(0, 1, 0, 1200, 2400, 120, 100)];
        blend_placed(&mut at_half, &last, 500);
        assert_eq!(
            (at_half[0].x, at_half[0].y, at_half[0].z),
            (1100, 2200, 110)
        );
        assert_eq!(at_half[0].facing, 0);

        // Endpoint 1000 = current tick unchanged.
        let mut at_one = vec![placed_at(0, 1, 0, 1200, 2400, 120, 101)];
        blend_placed(&mut at_one, &last, 1000);
        assert_eq!((at_one[0].x, at_one[0].y, at_one[0].z), (1200, 2400, 120));
        assert_eq!(at_one[0].facing, 101);
    }
    /// **A hover over every type the panels offer prices it and never
    /// panics** (the pass of 2026-12-16, the reader's first finding): the
    /// tooltip took a tree id to `Sim::price_of`, which indexes the unit
    /// table with what it is given, so a building's or a technology's
    /// button ended the client and a unit's showed another unit's price.
    /// Every `TypeIndex` of the three tables is hovered on the harness's
    /// lobby; a unit's line is its own record's price.
    /// **A hover's help is read at the help's level** (item 5400,
    /// `docs/CLIENT_INPUT.md` §80): every `TypeIndex` of the three tables
    /// hovered at each level the help keys set. Low shows no help, as
    /// `Scene::set_help_type@008be140` returns under verbosity 2 before it
    /// reads a line; medium and high show `load_help_key`'s three reads at
    /// that level; and high differs from medium on the types whose third
    /// entry has a high suffix of its own.
    #[test]
    fn a_hover_s_help_is_read_at_the_help_s_level() {
        use rondata::load::{BASE_TECHTYPES, BASE_UNITTYPES};
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../../game"));
        let world = match crate::world::World::open(&root, &crate::world::gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let sim = world.runner.sim();
        let scene = world.runner.scene(Some(0));
        let help = |ti: i32, verbosity: i32| {
            let cell = Cell {
                slot: crate::frame::slots::Slot {
                    option: 0,
                    ty: ti,
                    disable: 0,
                    grid: (0, 0),
                },
                rect: hud::Rect {
                    x: 0,
                    y: 0,
                    w: 8,
                    h: 8,
                },
            };
            tooltip_for_hover(
                Some((1, 1)),
                &[cell],
                &world.names,
                &scene,
                sim,
                0,
                verbosity,
            )
            .expect("a cell under the hover has a tooltip")
            .help
        };
        let medium = hud::help_by_type(&root, 2);
        let high = hud::help_by_type(&root, 3);
        let (mut hovered, mut with_help, mut differ) = (0, 0, 0);
        for ti in BASE_UNITTYPES..BASE_TECHTYPES + 512 {
            if world.names.tree_id_of_type_index(ti).is_none() {
                continue;
            }
            hovered += 1;
            assert_eq!(
                help(ti, 1),
                Vec::<String>::new(),
                "type index {ti:#x} at low"
            );
            let want = medium.get(&ti).cloned().unwrap_or_default();
            assert_eq!(help(ti, 2), want, "type index {ti:#x} at medium");
            let want_high = high.get(&ti).cloned().unwrap_or_default();
            assert_eq!(help(ti, 3), want_high, "type index {ti:#x} at high");
            with_help += usize::from(!want.is_empty());
            differ += usize::from(want != want_high);
        }
        println!("hovered {hovered}: help at medium on {with_help}, high differs on {differ}");
        assert!(with_help > 0, "no type has help at medium");
        assert!(differ > 0, "high reads as medium on every type");
    }

    #[test]
    fn a_hover_prices_every_type_by_its_tree_id() {
        use rondata::load::{BASE_BUILDTYPES, BASE_TECHTYPES, BASE_UNITTYPES};
        let root = std::env::var_os("RON_INSTALL")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from("../../game"));
        let world = match crate::world::World::open(&root, &crate::world::gamelog_dir()) {
            Ok(w) => w,
            Err(e) => {
                println!("skipping: {e}");
                return;
            }
        };
        let sim = world.runner.sim();
        let scene = world.runner.scene(Some(0));
        let hover = |ti: i32| {
            let cell = Cell {
                slot: crate::frame::slots::Slot {
                    option: 0,
                    ty: ti,
                    disable: 0,
                    grid: (0, 0),
                },
                rect: hud::Rect {
                    x: 0,
                    y: 0,
                    w: 8,
                    h: 8,
                },
            };
            tooltip_for_hover(
                Some((1, 1)),
                &[cell],
                &world.names,
                &scene,
                sim,
                0,
                rondata::help::DEFAULT_VERBOSITY,
            )
        };
        let (mut units, mut builds, mut techs) = (0, 0, 0);
        for ti in BASE_UNITTYPES..BASE_TECHTYPES + 512 {
            let Some(tree) = world.names.tree_id_of_type_index(ti) else {
                continue;
            };
            let tip = hover(ti).expect("a cell under the hover has a tooltip");
            let want = sim.type_price(0, tree).and_then(format_cost);
            assert_eq!(tip.cost_line, want, "type index {ti:#x}");
            if ti >= BASE_TECHTYPES {
                techs += 1;
            } else if ti >= BASE_BUILDTYPES {
                builds += 1;
            } else {
                units += 1;
                let record = sim
                    .unit_record(tree)
                    .expect("a unit's tree id has a record");
                assert_eq!(
                    tip.cost_line,
                    format_cost(sim.price_of(0, record)),
                    "unit {ti:#x}"
                );
            }
        }
        assert!(
            units > 100 && builds > 50 && techs > 50,
            "{units} units, {builds} buildings, {techs} technologies hovered"
        );
    }

    /// The rectangles a painter holds, in pixels, with their colours: a
    /// `rect` is six vertices, its first the top-left and its fifth the
    /// bottom-right.
    /// A painted rectangle in pixels, `(x0, y0, x1, y1)`, and its colour.
    type Quad = ((i32, i32, i32, i32), [f32; 3]);

    fn quads(p: &Painter, size: (i32, i32)) -> Vec<Quad> {
        let px = |v: [f32; 3]| {
            (
                ((v[0] + 1.0) / 2.0 * size.0 as f32).round() as i32,
                ((1.0 - v[1]) / 2.0 * size.1 as f32).round() as i32,
            )
        };
        p.pos
            .chunks(6)
            .zip(p.col.chunks(6))
            .map(|(q, c)| {
                let (a, b) = (px(q[0]), px(q[4]));
                ((a.0, a.1, b.0, b.1), c[0])
            })
            .collect()
    }

    /// **P11, a window opened outside the bounds does not jump**: at
    /// `--zoom 4`'s distance, under the near bound, a notch out is one
    /// notch and a notch in stays; past the far bound likewise.
    #[test]
    fn a_camera_outside_the_zoom_bounds_moves_a_notch_and_never_jumps() {
        let mut cam = test_camera();
        cam.parallel_distance = 2_607.0;
        CameraFeel::zoom_lines(&mut cam, -1.0);
        assert_eq!(cam.parallel_distance, 2_607.0 * ZOOM_WHEEL_FACTOR);
        cam.parallel_distance = 2_607.0;
        CameraFeel::zoom_lines(&mut cam, 1.0);
        assert_eq!(cam.parallel_distance, 2_607.0, "no further in");
        cam.parallel_distance = 40_000.0;
        CameraFeel::zoom_lines(&mut cam, 1.0);
        assert_eq!(cam.parallel_distance, 40_000.0 / ZOOM_WHEEL_FACTOR);
        cam.parallel_distance = 40_000.0;
        CameraFeel::zoom_lines(&mut cam, -1.0);
        assert_eq!(cam.parallel_distance, 40_000.0, "no further out");
    }

    /// **P12, a held arrow pans at one rate**: the distance is
    /// `parallel_distance × PAN_SPEED_FACTOR` a second, the same in one
    /// present of 100 ms as in two of 50 ms or four of 25 ms, a full step
    /// per axis on a diagonal, and a stall past [`MAX_DT_S`] no further.
    #[test]
    fn a_held_arrow_pans_at_one_rate_whatever_the_presents() {
        let moved = |steps: &[u64], right: bool, down: bool| {
            let mut cam = test_camera();
            let mut feel = CameraFeel::default();
            feel.arrows.right = right;
            feel.arrows.down = down;
            for &t in steps {
                feel.advance(&mut cam, t, (500, 500), (1920, 1080), false, None);
            }
            let (dx, dy) = (cam.loc_x - 10_000.0, cam.loc_y - 10_000.0);
            (dx * dx + dy * dy).sqrt()
        };
        let want = 10_429.4 * PAN_SPEED_FACTOR * 0.1;
        let close = |a: f32, b: f32| (a - b).abs() < 0.5;
        let one = moved(&[0, 100], true, false);
        assert!(close(one, want), "{one} against {want}");
        assert!(close(moved(&[0, 50, 100], true, false), want));
        assert!(close(moved(&[0, 25, 50, 75, 100], true, false), want));
        assert!(
            close(
                moved(&[0, 100], true, true),
                want * std::f32::consts::SQRT_2
            ),
            "a diagonal"
        );
        assert!(close(moved(&[0, 1_000], true, false), want), "a stall");
    }

    /// **P13, the pointer at each edge scrolls that way**, at full rate on
    /// the outermost pixel, not at all inside the margin, and the camera
    /// stops at the map's edge.
    #[test]
    fn the_pointer_at_each_edge_scrolls_that_way_and_stops_at_the_map() {
        let s = (1920, 1080);
        assert_eq!(CameraFeel::edge_axis((0, 540), s), (-1.0, 0.0));
        assert_eq!(CameraFeel::edge_axis((1919, 540), s), (1.0, 0.0));
        assert_eq!(CameraFeel::edge_axis((960, 0), s), (0.0, -1.0));
        assert_eq!(CameraFeel::edge_axis((960, 1079), s), (0.0, 1.0));
        assert_eq!(CameraFeel::edge_axis((960, 540), s), (0.0, 0.0));
        assert_eq!(CameraFeel::edge_axis((2, 540), s), (-1.0, 0.0));
        assert_eq!(CameraFeel::edge_axis((3, 540), s), (0.0, 0.0));
        assert_eq!(CameraFeel::edge_axis((1919, 1079), s), (1.0, 1.0));
        let mut cam = test_camera();
        cam.dir_angle = 0.0;
        let mut feel = CameraFeel {
            cursor_inside: true,
            ..Default::default()
        };
        feel.advance(&mut cam, 0, (1919, 540), s, true, Some((20_000, 20_000)));
        feel.advance(&mut cam, 100, (1919, 540), s, true, Some((20_000, 20_000)));
        assert!(cam.loc_x > 10_000.0, "the right edge scrolls right");
        for t in 2..400 {
            feel.advance(
                &mut cam,
                t * 100,
                (1919, 540),
                s,
                true,
                Some((20_000, 20_000)),
            );
        }
        assert_eq!(cam.loc_x, 20_000.0, "and stops at the map's edge");
    }

    /// **P14, the dragged box is drawn on its four sides**: the bright
    /// quads stand flush on the box's left, right, top and bottom.
    #[test]
    fn the_dragged_box_is_drawn_on_its_four_sides() {
        let size = (1920, 1080);
        let mut stroke = Stroke::new((200, 150), 0);
        stroke.move_left((500, 400), 0);
        let m = Marquee::active(Some(stroke), (500, 400)).expect("past slop");
        let mut p = Painter::new(size);
        paint_marquee(&mut p, m);
        let bright: Vec<_> = quads(&p, size)
            .into_iter()
            .filter(|(_, c)| c[1] > 0.5)
            .map(|(r, _)| r)
            .collect();
        assert_eq!(
            bright,
            [
                (200, 150, 500, 152),
                (200, 398, 500, 400),
                (200, 150, 202, 400),
                (498, 150, 500, 400)
            ]
        );
    }

    /// **P15, an order's mark stands on the ground where it was given**:
    /// a height per tile, so the row and the column of the height table
    /// cannot be swapped; an attack on a unit marks the unit.
    #[test]
    fn an_order_s_mark_stands_at_its_point_and_height() {
        let (w, h) = (4, 4);
        let terrain = TerrainScene {
            width: w,
            height: h,
            tile_z: (0..16 * 16).collect(),
            corners: Vec::new(),
            land: Vec::new(),
            land_sub: Vec::new(),
            flags: Vec::new(),
            region: Vec::new(),
            region2: Vec::new(),
            mountains: Vec::new(),
            tiles: Vec::new(),
            version: 0,
        };
        let mut world = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 3);
        world.add_unit(sim::Unit::new(2, 7, sim::Pos::new(1_000, 1_500), 100));
        let mut scene = world.observe(None);
        scene.units[0].z = 33;
        let mv = (
            12,
            0,
            vec![Command::MoveTo {
                to_x: 3 * 192 + 5,
                to_y: 5 * 192 + 9,
                set_angle: 0,
                angle: 0,
                orders: 0,
                queued: 0,
                form: 0,
                width: 0,
                disembark: 0,
            }],
        );
        let p = ping_for_order(&mv, &scene, &terrain, 1000).expect("move ping");
        assert_eq!((p.x, p.y, p.z), (3 * 192 + 5, 5 * 192 + 9, 5 * 16 + 3));
        let atk = (
            12,
            0,
            vec![Command::Attack {
                ox: 7,
                whom: 2,
                ignore: 0,
                queued: 0,
            }],
        );
        let p = ping_for_order(&atk, &scene, &terrain, 1000).expect("attack ping");
        assert_eq!(
            (p.x, p.y, p.z, p.kind),
            (1_000, 1_500, 33, PingKind::Attack)
        );
    }

    /// **P16, a recycled slot is not slid**: a figure whose piece changed
    /// between ticks is drawn where it is.
    #[test]
    fn a_figure_whose_piece_changed_is_not_slid() {
        let last = vec![placed_at(0, 1, 0, 1000, 2000, 100, 0)];
        let mut now = vec![placed_at(0, 1, 0, 1100, 2000, 100, 0)];
        now[0].piece = 7;
        blend_placed(&mut now, &last, 500);
        assert_eq!(now[0].x, 1100);
        let mut same = vec![placed_at(0, 1, 0, 1100, 2000, 100, 0)];
        blend_placed(&mut same, &last, 500);
        assert_eq!(same[0].x, 1050);
    }

    /// **P17, the end of a game is said**: nothing while it is live,
    /// VICTORY to the winner, DEFEAT to the defeated, and the banner drawn
    /// in the headline's colour.
    #[test]
    fn the_end_of_a_game_is_said_to_each_side() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        assert_eq!(endgame_headline(&sim, 0), None);
        let mut p = Painter::new((1920, 1080));
        paint_endgame(&mut p, &sim, 0, (1920, 1080));
        assert!(p.pos.is_empty());
        sim.leaders.endgame[1].defeated_by = 0;
        let (said, colour) = endgame_headline(&sim, 1).expect("defeat");
        assert_eq!(said, "DEFEAT");
        paint_endgame(&mut p, &sim, 1, (1920, 1080));
        assert!(p.col.contains(&colour), "drawn in its colour");
        sim.victory(0, 1);
        assert_eq!(endgame_headline(&sim, 0).map(|h| h.0), Some("VICTORY"));
    }

    /// **P19, a busy Citizen is not idle, and C finds the city**: a
    /// Citizen with an order is skipped; `_CYCLE_VILLAGE` (item 5309)
    /// selects the city, not the first building, and its second press puts
    /// the camera on it.
    #[test]
    fn a_busy_citizen_is_skipped_and_c_finds_the_city() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        let busy = sim.add_unit(sim::Unit::new(0, 5, sim::Pos::new(50, 50), 100));
        sim.units[busy].ty = Some(0);
        sim.units[busy].orders.push_back(sim::orders::Order {
            flags: 0,
            body: sim::orders::Body::Build(0),
        });
        let idle = sim.add_unit(sim::Unit::new(0, 10, sim::Pos::new(100, 100), 100));
        sim.units[idle].ty = Some(0);
        assert_eq!(
            next_idle_citizen(&sim, 0, &[]).map(|c| c.0),
            Some(ObjId { who: 0, o: 10 })
        );
        let scene = two_buildings();
        let city = scene.buildings[1].id;
        let mut clock = CycleClock::default();
        let (c, _, ty) = CYCLE_KEYS[0];
        assert_eq!((c, ty), ('c', 0x19e), "C is `_CYCLE_VILLAGE`");
        let mut press = |at: u64| {
            let mode = CycleMode::of_level(clock.level(at, OPTION_CYCLE_BUILDTYPE, ty));
            cycle_buildtype(&scene, 0, &[], false, ty, mode)
        };
        assert_eq!(
            press(10_000),
            Some((vec![city], None)),
            "C selects the city"
        );
        assert_eq!(
            press(10_100),
            Some((vec![city], Some((900.0, 700.0)))),
            "a second C under 400 ms looks at it"
        );
    }

    /// Two finished buildings of player 0's: a Barracks at `(10, 10)` and,
    /// after it by index, a city at `(900, 700)`.
    fn two_buildings() -> Scene {
        let mut bare = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        bare.add_building(0, sim::Pos::new(10, 10), 0);
        bare.add_building(0, sim::Pos::new(900, 700), 0);
        let mut scene = bare.observe(None);
        scene.buildings.sort_by_key(|b| b.id.o);
        for b in &mut scene.buildings {
            (b.health, b.active) = (1, true);
            b.ty = Some((0x1ab - rondata::load::BASE_BUILDTYPES) as usize);
        }
        scene.buildings[1].village = true;
        scene
    }

    /// **L passes over a Library in an unassimilated city** (item 5320,
    /// `docs/CLIENT_INPUT.md` §47): three Libraries of player 0's, the
    /// second in a city whose race is another's. L walks the first and the
    /// third, and `Every` takes those two (from 2001, so 2000 last); the second, once its city is of
    /// its owner's race, or out of every city, is walked again. A Barracks
    /// (K) in the same city is walked: the test is the three types'.
    #[test]
    fn a_library_in_an_unassimilated_city_is_not_cycled() {
        let mut bare = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        for x in [10, 200, 400] {
            bare.add_building(0, sim::Pos::new(x, 10), 0);
        }
        let mut scene = bare.observe(None);
        scene.buildings.sort_by_key(|b| b.id.o);
        let library = CYCLE_KEYS[1].2;
        assert_eq!((CYCLE_KEYS[1].0, library), ('l', 0x1b3));
        for b in &mut scene.buildings {
            (b.health, b.active, b.in_city, b.city_race_own) = (1, true, true, true);
            b.ty = Some((library - rondata::load::BASE_BUILDTYPES) as usize);
        }
        scene.buildings[1].city_race_own = false;
        let ids: Vec<ObjId> = scene.buildings.iter().map(|b| b.id).collect();
        let l = |scene: &Scene, ty: i32, sel: &[ObjId], mode| {
            cycle_buildtype(scene, 0, sel, true, ty, mode).map(|c| c.0)
        };
        assert_eq!(
            l(&scene, library, &[ids[0]], CycleMode::Next),
            Some(vec![ids[2]])
        );
        assert_eq!(
            l(&scene, library, &[ids[2]], CycleMode::Next),
            Some(vec![ids[0]])
        );
        assert_eq!(
            l(&scene, library, &[], CycleMode::Every),
            Some(vec![ids[2], ids[0]]),
            "every one of its own race, 2001 first and 2000 last"
        );
        scene.buildings[1].in_city = false;
        assert_eq!(
            l(&scene, library, &[ids[0]], CycleMode::Next),
            Some(vec![ids[1]]),
            "in no city, it is walked"
        );
        scene.buildings[1].in_city = true;
        let barracks = CYCLE_KEYS[3].2;
        scene.buildings[1].ty = Some((barracks - rondata::load::BASE_BUILDTYPES) as usize);
        assert_eq!(
            l(&scene, barracks, &[], CycleMode::Next),
            Some(vec![ids[1]]),
            "a Barracks is not asked the race"
        );
    }

    /// **U walks as `Options::do_cycle_university@0071ede0` does** (item
    /// 5313, `docs/CLIENT_INPUT.md` §45): the fewest-weighted University
    /// first, by the original's exchange sort (weights 1, 1, 0 by index
    /// order as 0, 1, 1 reversed: 2002, 2001, 2000, where a stable sort
    /// gives 2002, 2000, 2001); after the leader in that order, wrapping;
    /// the first when the leader is no University; one outside a city, or
    /// unfinished, not walked; `Every` in index order; and none clears.
    #[test]
    fn the_university_cycle_walks_as_the_original_s() {
        let mut bare = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 2);
        for x in [10, 200, 400, 600] {
            bare.add_building(0, sim::Pos::new(x, 10), 0);
        }
        let mut scene = bare.observe(None);
        scene.buildings.sort_by_key(|b| b.id.o);
        for b in &mut scene.buildings {
            (b.health, b.active, b.university, b.in_city) = (1, true, true, true);
        }
        let ids: Vec<ObjId> = scene.buildings.iter().map(|b| b.id).collect();
        let (a, b, c, barracks) = (ids[0], ids[1], ids[2], ids[3]);
        assert_eq!((a.o, b.o, c.o, barracks.o), (2000, 2001, 2002, 2003));
        scene.buildings[3].university = false;
        let weights = [1, 1, 0, 9];
        let weight = |id: ObjId| weights[(id.o - 2000) as usize];
        let next = |scene: &Scene, sel: &[ObjId], mode| {
            cycle_university(scene, 0, sel, true, mode, weight)
        };
        assert_eq!(next(&scene, &[], CycleMode::Next), (vec![c], None));
        assert_eq!(next(&scene, &[c], CycleMode::Next).0, vec![b], "not stable");
        assert_eq!(next(&scene, &[b], CycleMode::Next).0, vec![a]);
        assert_eq!(next(&scene, &[a], CycleMode::Next).0, vec![c], "wraps");
        assert_eq!(next(&scene, &[barracks], CycleMode::Next).0, vec![c]);
        assert_eq!(
            next(&scene, &[a], CycleMode::NextAndLook),
            (vec![c], Some((400.0, 10.0))),
            "the second press looks"
        );
        assert_eq!(
            next(&scene, &[b], CycleMode::Every),
            (vec![a, b, c], None),
            "every one, in index order"
        );
        // Out of a city, or unfinished: not walked.
        scene.buildings[2].in_city = false;
        assert_eq!(next(&scene, &[], CycleMode::Next).0, vec![a]);
        scene.buildings[0].active = false;
        assert_eq!(next(&scene, &[], CycleMode::Next).0, vec![b]);
        scene.buildings[1].owner = 1;
        assert_eq!(
            next(&scene, &[barracks], CycleMode::Next),
            (vec![], None),
            "no University clears the selection"
        );
        assert_eq!(CYCLE_KEYS[10], ('u', 0x55, UNIVERSITY));
    }

    /// **The building cycles walk as `Options::do_cycle_buildtype@0071f440`
    /// does** (item 5309, `docs/CLIENT_INPUT.md` §43): after the leader,
    /// wrapping; the first press selects, the second looks, the third and
    /// the shift take every one; a press of another option or past 400 ms
    /// starts again at 1; an unfinished, dead or other player's building is
    /// not walked; and a `Next` that finds nothing leaves the selection.
    #[test]
    fn the_building_cycles_walk_as_the_original_s() {
        let mut scene = two_buildings();
        let (barracks, city) = (scene.buildings[0].id, scene.buildings[1].id);
        let k = 0x1ab;
        let next = |scene: &Scene, sel: &[ObjId], mode| {
            cycle_buildtype(scene, 0, sel, true, k, mode).map(|c| c.0)
        };
        // The city is a Barracks' type too here: the walk starts after
        // the leader and wraps round to it. With nothing selected it
        // starts after index 2000, so 2001 is first and 2000 last.
        scene.buildings[1].village = false;
        assert_eq!((barracks.o, city.o), (2000, 2001));
        assert_eq!(next(&scene, &[], CycleMode::Next), Some(vec![city]));
        assert_eq!(next(&scene, &[barracks], CycleMode::Next), Some(vec![city]));
        assert_eq!(next(&scene, &[city], CycleMode::Next), Some(vec![barracks]));
        assert_eq!(
            next(&scene, &[barracks], CycleMode::Every),
            Some(vec![city, barracks]),
            "every one, in the walk's order"
        );
        // A building of another type is not walked: a Stable is no K's.
        let barracks_ty = scene.buildings[0].ty;
        scene.buildings[0].ty = Some((0x1ac - rondata::load::BASE_BUILDTYPES) as usize);
        assert_eq!(next(&scene, &[city], CycleMode::Next), Some(vec![city]));
        scene.buildings[0].ty = barracks_ty;
        // A selection of units walks from 2000; another player's leader too.
        let other = ObjId { who: 1, o: city.o };
        assert_eq!(next(&scene, &[other], CycleMode::Next), Some(vec![city]));
        // Unfinished, dead, or another's: not walked.
        scene.buildings[0].active = false;
        assert_eq!(next(&scene, &[city], CycleMode::Next), Some(vec![city]));
        scene.buildings[1].health = 0;
        assert_eq!(
            next(&scene, &[], CycleMode::Next),
            None,
            "nothing to select"
        );
        assert_eq!(next(&scene, &[], CycleMode::Every), Some(vec![]));
        scene.buildings[1].health = 1;
        scene.buildings[1].owner = 1;
        assert_eq!(next(&scene, &[], CycleMode::Next), None);
        // The levels.
        let mut clock = CycleClock::default();
        let levels: Vec<u32> = [
            (0, OPTION_CYCLE_BUILDTYPE, k),
            (399, OPTION_CYCLE_BUILDTYPE, k),
            (700, OPTION_CYCLE_BUILDTYPE, k),
            (1_000, OPTION_CYCLE_BUILDTYPE, k),
            (1_100, OPTION_CYCLE_NOZOOM, k),
            (1_200, OPTION_CYCLE_NOZOOM, 0x19e),
            (1_700, OPTION_CYCLE_NOZOOM, 0x19e),
        ]
        .into_iter()
        .map(|(at, o, t)| clock.level(at, o, t))
        .collect();
        assert_eq!(levels, [1, 2, 3, 4, 1, 1, 1]);
        assert_eq!(
            [1, 2, 3, 4].map(CycleMode::of_level),
            [
                CycleMode::Next,
                CycleMode::NextAndLook,
                CycleMode::Every,
                CycleMode::Every
            ]
        );
    }
    /// `tools/recomp/scroll_gate.py`'s pin, run1164's packet (frame
    /// 4528): `Camera::check_scroll@008440f0` entered once a row, the
    /// directions `Camera::scroll_dir` was entered with as one hex digit
    /// (bit 0 direction 1, up; bit 1 direction 2, right; bit 2 direction
    /// 3, down; bit 3 direction 4, left). 768 rows of keys with the
    /// pointer mid screen, then 48 with it on the left edge and no key.
    const ORIGINAL_SCROLL_GATE: &str = concat!(
        "08214821400000ff08214821400000ff0000000000000000000000000000000000000000000000000000000000000000",
        "0000000000000000000000000000000008214821400000ff08214821400000ff00000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000",
        "888888888888888888888888888888888888888888888888",
    );

    /// F15: ours' gate answers as the original's check on every row of
    /// the sweep, the keys' and the edges' (`docs/CLIENT_INPUT.md` §77).
    #[test]
    fn the_scroll_gate_is_the_original_s_on_every_swept_row() {
        let one = |k: usize| HeldArrows {
            left: k == 0,
            right: k == 1,
            up: k == 2,
            down: k == 3,
        };
        let all = HeldArrows {
            left: true,
            right: true,
            up: true,
            down: true,
        };
        let none = HeldArrows::default();
        // The tool's key sets, in its order: none; the arrows `0x25`,
        // `0x27`, `0x26`, `0x28`; the keypad's `0x64`, `0x66`, `0x68`,
        // `0x62`; its `0x61`, `0x63`, `0x65`, `0x67`, `0x69`, which are no
        // key of ours' pan; the four arrows; the keypad's four.
        let mut sets = vec![("-".to_string(), none, none)];
        for (k, vk) in [0x25, 0x27, 0x26, 0x28].into_iter().enumerate() {
            sets.push((format!("{vk:x}"), one(k), none));
        }
        for (k, vk) in [0x64, 0x66, 0x68, 0x62].into_iter().enumerate() {
            sets.push((format!("{vk:x}"), none, one(k)));
        }
        for vk in [0x61, 0x63, 0x65, 0x67, 0x69] {
            sets.push((format!("{vk:x}"), none, none));
        }
        sets.push(("25+27+26+28".to_string(), all, none));
        sets.push(("64+66+68+62".to_string(), none, all));
        let digit = |h: HeldArrows| {
            u32::from(h.up)
                | u32::from(h.right) << 1
                | u32::from(h.down) << 2
                | u32::from(h.left) << 3
        };
        let mut rows = Vec::new();
        for edge in [false, true] {
            for modal in [false, true] {
                for capture in ["null", "console", "other"] {
                    for ctrl in [false, true] {
                        for alt in [false, true] {
                            for shift in [false, true] {
                                let gate = KeyScroll {
                                    ctrl,
                                    alt,
                                    modal,
                                    captured: capture == "other",
                                };
                                let state = format!(
                                    "ctrl {ctrl} alt {alt} shift {shift} modal {modal} capture {capture}"
                                );
                                if edge {
                                    let ours = if gate.edges() { 8 } else { 0 };
                                    rows.push((format!("left edge, {state}"), ours));
                                    continue;
                                }
                                for (name, arrows, keypad) in &sets {
                                    let ours = digit(gate.keys(*arrows, *keypad));
                                    rows.push((format!("keys {name}, {state}"), ours));
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(rows.len(), ORIGINAL_SCROLL_GATE.len(), "the sweep's rows");
        let parted: Vec<String> = rows
            .iter()
            .zip(ORIGINAL_SCROLL_GATE.chars())
            .filter(|((_, ours), theirs)| theirs.to_digit(16) != Some(*ours))
            .map(|((row, ours), theirs)| format!("{row}: the original {theirs}, ours {ours:x}"))
            .collect();
        assert!(
            parted.is_empty(),
            "{} of {} rows part, the first: {:#?}",
            parted.len(),
            rows.len(),
            &parted[..parted.len().min(6)]
        );
    }
}
