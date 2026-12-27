//! **The bar's left window** (item 4724; `docs/RENDERER.md` §6.11): the
//! stone strip along the top of the bar, the left edge, the bottom edge,
//! the pause button, and the options grid, `<IFACEOPTIONS name="main">`,
//! with its dividers, their feet and the twenty blank slots.
//!
//! The pieces are interface.xml's, cut from the nation's `TEX_CIV` and
//! composed once into one image. `<IFACEMAINBASE>` is the bar's window.
//! Its `left_window` rectangle holds the options grid at the grid's own
//! `left`/`top`. Its `mid_window` holds the minimap's window, so the bar's
//! origin is the minimap window's origin less `mid_window`'s corner.
//!
//! How each piece is drawn was registered on run1814b's photograph at
//! frame 3294, and every opaque pixel of the composition outside the clock
//! box and the five occupied slots equals the photograph's to within two
//! levels:
//! - `bar` is tiled across the left window's width from x 0, at the bar's
//!   top (`IFaceMainBase::on_redraw@00811600`'s `tile_horiz`).
//! - The `IFACERECT`/`IFACETEX` pairs of one name are taken in order, the
//!   n-th rectangle with the n-th texture: the base's `left_tile` and
//!   `left_tile_only` and the grid's `misc_tile` tiled from the rectangle's
//!   corner, and the grid's `misc` drawn at the rectangle's size.
//! - `blank_button` is stretched into each button's 61 × 39 by bilinear
//!   samples at texel centres that read the atlas past the crop's edge,
//!   unclamped. Clamped to the crop, the slots' top and bottom rows part.
//! - The parent's pieces go down first: the grid's feet lie over the base's
//!   bottom edge.

use crate::selection::{Texels, attr};

/// A crop of the atlas: left, top, width, height.
pub type Crop = (usize, usize, usize, usize);

/// A rectangle as `(x0, y0, x1, y1)`, ends exclusive.
pub type Span = (i32, i32, i32, i32);

/// How a piece covers its rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    /// The crop repeated from the rectangle's corner.
    Tile,
    /// The crop stretched to the rectangle, bilinear, unclamped.
    Stretch,
    /// Item 4738: the crop repeated from the rectangle's corner, each tile
    /// mirrored left to right (the bar's right side, [`super::right`]).
    Mirror,
}

/// One piece of the window: a crop of `TEX_CIV`, where, and how.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub crop: Crop,
    pub span: Span,
    pub fill: Fill,
}

/// **The left window laid out**, in the bar's own coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeftLayout {
    /// The composed image's width and height: the left window's width and
    /// the bar's height.
    pub size: (i32, i32),
    /// `mid_window`'s corner in the bar: where the minimap's window sits.
    pub mid_window: (i32, i32),
    /// Item 4727: `timer_area2`, the clock's box, where
    /// `IFaceMainBase::draw_button_row_area@0080f7b0` writes the clock.
    pub clock: Span,
    /// In drawing order.
    pub pieces: Vec<Piece>,
    /// Item 4731: the grid's buttons in the bar, row-major, the slots
    /// [`super::slots::draw`] fills.
    pub slots: Vec<Span>,
    /// Item 5676: [`LeftLayout::pieces`] and [`LeftLayout::slots`] with
    /// `iface_options_building` in the options' place.
    pub building: (Vec<Piece>, Vec<Span>),
    /// Item 5676: that window's two headings ([`HEADINGS`]) in the bar.
    pub headings: [Span; 2],
    /// Item 5517: `IFaceOptions`' own rectangle, `left_window`'s corner
    /// plus `<IFACEOPTIONS name="main">`'s, and the pause button's: what
    /// the mouse's hit test asks.
    pub options: Span,
    /// Item 5538: `left_window` itself, the Library's window's.
    pub left_window: Span,
    pub pause: Span,
}

pub(super) fn num(tag: &str, name: &str) -> Option<i32> {
    attr(tag, name)?.parse().ok()
}

/// One axis of a rectangle: its low end, its high end as an absolute
/// coordinate or counted back from the parent's `extent`, and its size,
/// which interface.xml writes negative to extend back from the high end.
fn axis(
    lo: Option<i32>,
    hi: Option<i32>,
    inv: Option<i32>,
    size: Option<i32>,
    extent: i32,
) -> Option<(i32, i32)> {
    let hi = hi.or(inv.map(|i| extent - i));
    let (a, b) = match (lo, hi, size) {
        (Some(l), Some(h), _) => (l, h),
        (Some(l), None, Some(s)) => (l, l + s),
        (None, Some(h), Some(s)) => (h - s.abs(), h),
        _ => return None,
    };
    Some((a.min(b), a.max(b)))
}

/// **An `IFACERECT` or a `BUTTON` resolved** in a parent `w × h`.
pub fn resolve(tag: &str, (w, h): (i32, i32)) -> Option<Span> {
    let (x0, x1) = axis(
        num(tag, "left"),
        num(tag, "right"),
        num(tag, "right_inverse"),
        num(tag, "width"),
        w,
    )?;
    let (y0, y1) = axis(
        num(tag, "top"),
        num(tag, "bottom"),
        num(tag, "bottom_inverse"),
        num(tag, "height"),
        h,
    )?;
    Some((x0, y0, x1, y1))
}

fn crop_of(tag: &str) -> Option<Crop> {
    (attr(tag, "texture") == Some("TEX_CIV")).then_some(())?;
    let n = |k| num(tag, k).and_then(|v| usize::try_from(v).ok());
    Some((n("left")?, n("top")?, n("width")?, n("height")?))
}

pub(super) fn block<'a>(xml: &'a str, open: &str, close: &str) -> Result<&'a str, String> {
    xml.split(open)
        .nth(1)
        .and_then(|s| s.split(close).next())
        .ok_or(format!("interface.xml: no {open}"))
}

/// The tags of a block, the head first.
pub(super) fn tags(block: &str) -> Vec<&str> {
    block.split('<').collect()
}

/// The `IFACERECT`s and `IFACETEX`s named `name` among `tags`, paired in
/// order, the rectangles resolved in `parent` and moved by `at`.
pub(super) fn pairs(
    tags: &[&str],
    name: &str,
    parent: (i32, i32),
    at: (i32, i32),
    fill: Fill,
) -> Result<Vec<Piece>, String> {
    fn named<'a>(
        tags: &'a [&'a str],
        kind: &'a str,
        name: &'a str,
    ) -> impl Iterator<Item = &'a str> {
        tags.iter()
            .filter(move |t| t.starts_with(kind) && attr(t, "name") == Some(name))
            .copied()
    }
    let rects: Vec<Span> = named(tags, "IFACERECT ", name)
        .map(|t| {
            resolve(t, parent).ok_or(format!("{name}: a rectangle that does not resolve: {t}"))
        })
        .collect::<Result<_, _>>()?;
    let crops: Vec<Crop> = named(tags, "IFACETEX ", name)
        .map(|t| crop_of(t).ok_or(format!("{name}: a texture off TEX_CIV: {t}")))
        .collect::<Result<_, _>>()?;
    if rects.is_empty() || rects.len() != crops.len() {
        return Err(format!(
            "{name}: {} rectangles, {} textures",
            rects.len(),
            crops.len()
        ));
    }
    Ok(rects
        .into_iter()
        .zip(crops)
        .map(|((x0, y0, x1, y1), crop)| Piece {
            crop,
            span: (x0 + at.0, y0 + at.1, x1 + at.0, y1 + at.1),
            fill,
        })
        .collect())
}

fn named_rect(tags: &[&str], name: &str, parent: (i32, i32)) -> Result<Span, String> {
    tags.iter()
        .find(|t| t.starts_with("IFACERECT ") && attr(t, "name") == Some(name))
        .and_then(|t| resolve(t, parent))
        .ok_or(format!("interface.xml: no rectangle {name}"))
}

pub(super) fn named_tex(tags: &[&str], name: &str) -> Result<Crop, String> {
    tags.iter()
        .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some(name))
        .and_then(|t| crop_of(t))
        .ok_or(format!("interface.xml: no texture {name} off TEX_CIV"))
}

impl LeftLayout {
    /// The left window of `xml`'s `<IFACEMAINBASE>` and its
    /// `<IFACEOPTIONS name="main">`.
    pub fn parse(xml: &str) -> Result<LeftLayout, String> {
        let base = tags(block(xml, "<IFACEMAINBASE ", "</IFACEMAINBASE>")?);
        // The bar's width is the frame's (`percent_width="1000"`); the left
        // window's pieces are all at its left, so its own width serves.
        let height = num(base[0], "height").ok_or("IFACEMAINBASE: no height")?;
        let left_window = named_rect(&base, "left_window", (0, height))?;
        let (lx0, ly0, lx1, _) = left_window;
        let width = lx1;
        let parent = (width, height);
        let (mx0, my0, _, _) = named_rect(&base, "mid_window", parent)?;
        let mut pieces = Vec::new();
        let bar = named_tex(&base, "bar")?;
        pieces.push(Piece {
            crop: bar,
            span: (0, 0, width, bar.3 as i32),
            fill: Fill::Tile,
        });
        // Item 4727: the clock's box, `time_back` stretched into
        // `timer_area2` (`draw_button_row_area@0080f7b0`'s `add_smooth`).
        let clock = named_rect(&base, "timer_area2", parent)?;
        pieces.push(Piece {
            crop: named_tex(&base, "time_back")?,
            span: clock,
            fill: Fill::Stretch,
        });
        for name in ["left_tile", "left_tile_only"] {
            pieces.extend(pairs(&base, name, parent, (0, 0), Fill::Tile)?);
        }
        // The pause button: its rectangle, its `tex` at that size.
        let at = base
            .iter()
            .position(|t| t.starts_with("BUTTON ") && attr(t, "name") == Some("pause"))
            .ok_or("IFACEMAINBASE: no pause button")?;
        let span = resolve(base[at], parent).ok_or("pause: a rectangle that does not resolve")?;
        let crop = base[at + 1..]
            .iter()
            .take_while(|t| !t.starts_with("/BUTTON"))
            .find(|t| t.starts_with("IFACETEX ") && attr(t, "name") == Some("tex"))
            .and_then(|t| crop_of(t))
            .ok_or("pause: no tex")?;
        let pause = span;
        pieces.push(Piece {
            crop,
            span,
            fill: Fill::Stretch,
        });
        // The options grid, at its own corner in the left window; item 5676,
        // the buildings' in its place.
        let mut windowed = pieces.clone();
        let opts = tags(block(
            xml,
            "<IFACEOPTIONSBUILDINGS name=\"main\"",
            "</IFACEOPTIONSBUILDINGS>",
        )?);
        let (own, building, at) = options(&opts, (lx0, ly0))?;
        windowed.extend(own);
        let heading = |name: &str| {
            let (x0, y0, x1, y1) = named_rect(&opts, name, (at.2 - at.0, at.3 - at.1))?;
            Ok::<_, String>((x0 + at.0, y0 + at.1, x1 + at.0, y1 + at.1))
        };
        let headings = [heading(HEADINGS[0].0)?, heading(HEADINGS[1].0)?];
        let opts = tags(block(
            xml,
            "<IFACEOPTIONS name=\"main\"",
            "</IFACEOPTIONS>",
        )?);
        let (own, slots, options) = options(&opts, (lx0, ly0))?;
        pieces.extend(own);
        Ok(LeftLayout {
            size: (width, height),
            mid_window: (mx0, my0),
            clock,
            pieces,
            slots,
            building: (windowed, building),
            headings,
            left_window,
            options,
            pause,
        })
    }
}

/// **The buildings' window's headings** (item 5676), each its rectangle's
/// name and its line (`loc_str_array +0xa064` and `+0xa078`).
pub const HEADINGS: [(&str, &str); 2] = [("units", "Units"), ("unit_upgrades", "Unit Upgrades")];

/// **An `IFaceOptions`' pieces, its buttons and its rectangle**, its record
/// `opts`, in a left window at `at`, in the order `on_redraw@00815a50`
/// draws them: the dividers, their feet, a heading's two ends and its middle
/// between (`draw_expander@0051c450`), the blank under each button.
fn options(opts: &[&str], at: (i32, i32)) -> Result<(Vec<Piece>, Vec<Span>, Span), String> {
    let head = opts[0];
    let grid = (
        at.0 + num(head, "left").unwrap_or(0),
        at.1 + num(head, "top").unwrap_or(0),
    );
    let size = (
        num(head, "width").ok_or("IFACEOPTIONS: no width")?,
        num(head, "height").ok_or("IFACEOPTIONS: no height")?,
    );
    let moved = |(x0, y0, x1, y1): Span| (x0 + grid.0, y0 + grid.1, x1 + grid.0, y1 + grid.1);
    let mut pieces = pairs(opts, "misc_tile", size, grid, Fill::Tile)?;
    pieces.extend(pairs(opts, "misc", size, grid, Fill::Stretch)?);
    for (name, _) in HEADINGS {
        let Ok(rect) = named_rect(opts, name, size) else {
            continue;
        };
        let (x0, y0, x1, y1) = moved(rect);
        let tex = |end: &str| named_tex(opts, &format!("{name}_{end}"));
        let (left, mid, right) = (tex("left")?, tex("mid")?, tex("right")?);
        let (a, b) = (x0 + left.2 as i32, x1 - right.2 as i32);
        for (crop, span, fill) in [
            (left, (x0, y0, a, y1), Fill::Stretch),
            (right, (b, y0, x1, y1), Fill::Stretch),
            (mid, (a, y0, b, y1), Fill::Tile),
        ] {
            pieces.push(Piece { crop, span, fill });
        }
    }
    let blank = named_tex(opts, "blank_button")?;
    let slots: Vec<Span> = buttons(opts)?.into_iter().map(moved).collect();
    pieces.extend(slots.iter().map(|&span| Piece {
        crop: blank,
        span,
        fill: Fill::Stretch,
    }));
    Ok((pieces, slots, moved((0, 0, size.0, size.1))))
}

/// The grid's buttons: the outer `POSITIONING`'s `x`, `y` and `inc_y`, each
/// inner one a row at `inc_x`, at its own `y` where it writes one (the
/// buildings' window), each `BUTTON` its `width` × `height`.
fn buttons(tags: &[&str]) -> Result<Vec<Span>, String> {
    let outer = tags
        .iter()
        .position(|t| t.starts_with("POSITIONING "))
        .ok_or("IFACEOPTIONS: no POSITIONING")?;
    let o = tags[outer];
    let (x, mut y) = (num(o, "x").unwrap_or(0), num(o, "y").unwrap_or(0));
    let inc_y = num(o, "inc_y").unwrap_or(0);
    let mut out = Vec::new();
    let mut row: Option<(i32, i32)> = None;
    for t in &tags[outer + 1..] {
        if t.starts_with("POSITIONING ") {
            row = Some((x, num(t, "inc_x").ok_or("POSITIONING: no inc_x")?));
            y = num(t, "y").unwrap_or(y);
        } else if t.starts_with("BUTTON ") {
            let (bx, inc_x) = row.as_mut().ok_or("a BUTTON outside a row")?;
            let w = num(t, "width").ok_or("BUTTON: no width")?;
            let h = num(t, "height").ok_or("BUTTON: no height")?;
            out.push((*bx, y, *bx + w, y + h));
            *bx += *inc_x;
        } else if t.starts_with("/POSITIONING") {
            if row.take().is_some() {
                y += inc_y;
            } else {
                break;
            }
        }
    }
    Ok(out)
}

/// The atlas's texel at `(u, v)`, held to the atlas.
fn texel(atlas: &render::tga::Image, u: i64, v: i64) -> [i64; 4] {
    let u = u.clamp(0, atlas.width as i64 - 1) as usize;
    let v = v.clamp(0, atlas.height as i64 - 1) as usize;
    let i = (v * atlas.width + u) * 4;
    [0, 1, 2, 3].map(|c| i64::from(atlas.rgba[i + c]))
}

/// **A bilinear sample of `crop` stretched to `dw × dh`**, at destination
/// pixel `(x, y)`: the sample point `l + (x + ½)·sw/dw − ½`, read from the
/// atlas past the crop's edge. Exact in integers, rounded half up.
pub fn stretched(
    atlas: &render::tga::Image,
    crop: Crop,
    (dw, dh): (i64, i64),
    (x, y): (i64, i64),
) -> [u8; 4] {
    let (l, t, sw, sh) = (crop.0 as i64, crop.1 as i64, crop.2 as i64, crop.3 as i64);
    // In units of 1 / (2·dw): the sample point less the crop's corner.
    let su = (2 * x + 1) * sw - dw;
    let sv = (2 * y + 1) * sh - dh;
    let (du, dv) = (2 * dw, 2 * dh);
    let (u0, fu) = (su.div_euclid(du), su.rem_euclid(du));
    let (v0, fv) = (sv.div_euclid(dv), sv.rem_euclid(dv));
    let mut acc = [0i64; 4];
    for (dy, wy) in [(0, dv - fv), (1, fv)] {
        for (dx, wx) in [(0, du - fu), (1, fu)] {
            if wx * wy == 0 {
                continue;
            }
            let c = texel(atlas, l + u0 + dx, t + v0 + dy);
            for k in 0..4 {
                acc[k] += c[k] * wx * wy;
            }
        }
    }
    let d = du * dv;
    acc.map(|a| ((a + d / 2) / d) as u8)
}

/// `src` over `dst`, straight alpha. `oa` is floored, so white over a thin
/// colour comes to 256, which wrapped to 0 until item 5566.
pub(super) fn over(dst: &mut [u8], src: [u8; 4]) {
    let a = u32::from(src[3]);
    if a == 0 {
        return;
    }
    let da = u32::from(dst[3]);
    let oa = a + da * (255 - a) / 255;
    for c in 0..3 {
        let s = u32::from(src[c]) * a;
        let d = u32::from(dst[c]) * da * (255 - a) / 255;
        dst[c] = ((s + d + oa / 2) / oa).min(255) as u8;
    }
    dst[3] = oa as u8;
}

impl LeftLayout {
    /// **The window composed** from `atlas`, the pieces in order.
    pub fn compose(&self, atlas: &render::tga::Image) -> Result<Texels, String> {
        compose(self.size, &self.pieces, atlas)
    }
}

/// **`pieces` composed** from `atlas` into a `size` image, in order
/// (item 4737: the banner's too).
pub(super) fn compose(
    size: (i32, i32),
    pieces: &[Piece],
    atlas: &render::tga::Image,
) -> Result<Texels, String> {
    let (w, h) = (size.0.max(0) as usize, size.1.max(0) as usize);
    let mut out = Texels {
        w,
        h,
        rgba: vec![0u8; w * h * 4],
    };
    paint(&mut out, pieces, atlas)?;
    Ok(out)
}

/// **`pieces` painted over `out`** from `atlas`, in order (item 4739: the
/// population box paints from two atlases into one image).
pub(super) fn paint(
    out: &mut Texels,
    pieces: &[Piece],
    atlas: &render::tga::Image,
) -> Result<(), String> {
    {
        let size = (out.w as i32, out.h as i32);
        let w = out.w;
        let rgba = &mut out.rgba;
        for p in pieces {
            let (l, t, cw, ch) = p.crop;
            if l + cw > atlas.width || t + ch > atlas.height || cw == 0 || ch == 0 {
                return Err(format!("a crop off the atlas: {:?}", p.crop));
            }
            let (x0, y0, x1, y1) = p.span;
            let (sw, sh) = (i64::from(x1 - x0), i64::from(y1 - y0));
            for y in y0.max(0)..y1.min(size.1) {
                for x in x0.max(0)..x1.min(size.0) {
                    let (u, v) = (i64::from(x - x0), i64::from(y - y0));
                    let c = match p.fill {
                        Fill::Tile | Fill::Mirror => {
                            let col = if p.fill == Fill::Mirror {
                                cw - 1 - (u as usize) % cw
                            } else {
                                (u as usize) % cw
                            };
                            let i = ((t + (v as usize) % ch) * atlas.width + l + col) * 4;
                            [
                                atlas.rgba[i],
                                atlas.rgba[i + 1],
                                atlas.rgba[i + 2],
                                atlas.rgba[i + 3],
                            ]
                        }
                        Fill::Stretch => stretched(atlas, p.crop, (sw, sh), (u, v)),
                    };
                    let i = (y as usize * w + x as usize) * 4;
                    over(&mut rgba[i..i + 4], c);
                }
            }
        }
        Ok(())
    }
}

/// **The clock's line** (item 4727): `draw_button_row_area@0080f7b0`'s
/// `msg`, the game speed's name, `: ` and `say_timer` of the clock's
/// seconds ([`crate::hud::clock`]).
///
/// Item 4943: `pause` is the standing pause's `graphic_tick`
/// (`turn_control`'s semaphore bit 0): the name is then [`PAUSED`]
/// (`loc_str_array +0x9d1c`) for the speed's, and the line is empty on
/// the blink's off half, `graphic_tick & 8`, where the box is drawn and
/// nothing is written in it (`msg.curr_len` 0).
pub fn clock_line(speed: &str, frame: i64, pause: Option<i64>) -> String {
    match pause {
        Some(tick) if tick & 8 != 0 => String::new(),
        Some(_) => format!("{PAUSED}: {}", crate::hud::clock(frame)),
        None => format!("{speed}: {}", crate::hud::clock(frame)),
    }
}

/// The paused clock's name (item 4943): `loc_str_array +0x9d1c`,
/// `translated_strings.xml`'s 2011th, as `": "` at `+0x9d44` is its
/// 2013th ([`super::banner`]).
pub const PAUSED: &str = "PAUSED";

/// **The game's `graphic_tick` at a wall-clock instant** (item 4943):
/// `Game::loop_render@005917e0` adds one for each `0x42` ms of
/// `timeGetTime` since the last, paused or not; `ms` is counted from the
/// clock's start.
pub fn graphic_tick(ms: u64) -> i64 {
    i64::try_from(ms / 0x42).unwrap_or(i64::MAX)
}

/// The clock's face: `fonts`' lookup 27, `clock_size`, `Data\Fonts\arialbd.ttf`
/// at 12, `mAscent` 11 and `mFontHeight` 14 on run1814b's packet.
pub const CLOCK_FACE: (&str, i32, i32, i32) = ("arialbd.ttf", 12, 11, 14);

/// **The clock written** into the window `win` (the composed left window,
/// `w` wide): `Buffer::write_cent_l@0050f850` centres `line` in `rect`,
/// its pen at `x0 + (w − text_width) / 2` and `y0 + (h − text_height) / 2`
/// (both truncated), and each glyph's cell is laid at the pen and the pen
/// moved by its advance. The shadow, black, goes down first, one pixel
/// right and one down; then the text, white.
pub fn write_clock(win: &mut Texels, face: &crate::selection::PlateFace, rect: Span, line: &str) {
    write_cent(win, face, rect, line, true);
}

/// **The panel's faces** (item 4752), each `(file, ppem, mAscent,
/// mFontHeight)` as [`CLOCK_FACE`]: `FontFamily::get@00522810` picks the
/// font list's entry of the size asked in the style asked
/// (`def_style` 1, bold, where it is −1), so `get(fonts, 10, -1)` is
/// `arialbd.ttf` at 10 and `get(fonts, 10, 0)` `arial.ttf` at 10. Arial's
/// ascent and descent round to 9 and 2 at 10 pixels an em.
pub const PANEL_FACES: [(&str, i32, i32, i32); 2] =
    [("arialbd.ttf", 10, 9, 11), ("arial.ttf", 10, 9, 11)];

/// **`write_cent_l`** with or without its black shadow, one pixel right and
/// one down ([`write_clock`]).
pub fn write_cent(
    win: &mut Texels,
    face: &crate::selection::PlateFace,
    rect: Span,
    line: &str,
    shadow: bool,
) {
    write_cent_ink(win, face, rect, line, [255, 255, 255], shadow);
}

/// **`write_cent_l`** in `ink`, with or without the black shadow (item
/// 4745: the caption's `0xffd4d4d4` over `COLOR_NONE`).
pub fn write_cent_ink(
    win: &mut Texels,
    face: &crate::selection::PlateFace,
    rect: Span,
    line: &str,
    ink: [u8; 3],
    shadow: bool,
) {
    let (x0, y0, x1, y1) = rect;
    let Some(tw) = face.text_width(line) else {
        return;
    };
    let px = x0 + (x1 - x0 - tw) / 2;
    let py = y0 + (y1 - y0 - face.height()) / 2;
    write_l_ink(win, face, (px, py), line, ink, shadow.then_some((1, 1)));
}

/// **`write_l`**: `line` with its pen at `(px, py)`, the cell's top, each
/// glyph's cell laid at the pen and the pen moved by its advance; the
/// black shadow first at `shadow`'s offset, where there is one, then
/// `ink` (item 4975).
pub fn write_l_ink(
    win: &mut Texels,
    face: &crate::selection::PlateFace,
    (px, py): (i32, i32),
    line: &str,
    ink: [u8; 3],
    shadow: Option<(i32, i32)>,
) {
    let cells: Vec<(i32, crate::selection::GlyphCell)> = line
        .chars()
        .scan(px, |x, c| {
            let at = *x;
            *x += face.advance(c).unwrap_or(0);
            Some(face.cell(c).map(|cell| (at, cell)))
        })
        .flatten()
        .collect();
    let h = face.height();
    let inks: Vec<([u8; 3], (i32, i32))> = shadow
        .map(|d| ([0, 0, 0], d))
        .into_iter()
        .chain([(ink, (0, 0))])
        .collect();
    for &(ink, (dx, dy)) in &inks {
        for (at, cell) in &cells {
            for v in 0..h {
                for u in 0..cell.w as i32 {
                    let a = cell.cover[(v * cell.w as i32 + u) as usize];
                    let (x, y) = (at + u + dx, py + v + dy);
                    if a == 0 || !(0..win.w as i32).contains(&x) || !(0..win.h as i32).contains(&y)
                    {
                        continue;
                    }
                    let i = (y as usize * win.w + x as usize) * 4;
                    over(&mut win.rgba[i..i + 4], [ink[0], ink[1], ink[2], a]);
                }
            }
        }
    }
}
