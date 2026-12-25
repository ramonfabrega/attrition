//! **The minimap's mouse** (`WorldMap`; `docs/CLIENT_INPUT.md` §107, §120,
//! §127): the hit on its quad, the point under a pixel, the camera's follow
//! and the four handlers of its two buttons.

use super::*;

impl App {
    /// Whether pixel `(x, y)` is the minimap's to the mouse: its own corner
    /// on the quad, no half added, as `WorldMap::check_mouse_accept@008c7cb0`
    /// asks it (item 5550, `docs/CLIENT_INPUT.md` §120). The hit alone: the
    /// point an order takes is [`Self::minimap_point`]'s.
    pub(crate) fn on_minimap(&self, (x, y): (i32, i32)) -> bool {
        self.world.minimap.as_ref().is_some_and(|back| {
            self.size().is_some_and(|size| {
                let x = x - self.map_shift(size);
                minimap::on_quad(size, back.extent, x, y)
            })
        })
    }

    /// [`frame::bar_shift`]: how far right a closed bar moves the map.
    pub(super) fn map_shift(&self, size: (i32, i32)) -> i32 {
        frame::bar_shift(&self.world, &self.input, size)
    }

    /// The world point under pixel `(x, y)` through the minimap's camera,
    /// on the map or off it; `None` with no minimap drawn (item 5557,
    /// `docs/CLIENT_INPUT.md` §127).
    pub(crate) fn minimap_at(&self, (x, y): (i32, i32)) -> Option<(i32, i32)> {
        let back = self.world.minimap.as_ref()?;
        let size = self.size()?;
        let x = x - self.map_shift(size);
        Some(minimap::to_world(size, back.extent, x, y))
    }

    /// The point an order takes: [`Self::minimap_at`]'s, `None` off the map,
    /// the bound of `WorldMap::on_right_up@008c7050` :65-67.
    pub(crate) fn minimap_point(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (w, h) = self.map_extent()?;
        self.minimap_at((x, y))
            .filter(|p| (0..w).contains(&p.0) && (0..h).contains(&p.1))
    }

    /// The camera's look-at to the minimap's point under `at`, held to
    /// `[0, cells · 768]` each way as `update_world_map@008d2ba0` holds it.
    pub(crate) fn minimap_look(&mut self, at: (i32, i32)) {
        let (Some((x, y)), Some((w, h))) = (self.minimap_at(at), self.map_extent()) else {
            return;
        };
        self.camera.loc_x = x.clamp(0, w) as f32;
        self.camera.loc_y = y.clamp(0, h) as f32;
    }

    /// The map's world extent `(width, height)`, when known from the minimap.
    pub(crate) fn map_extent(&self) -> Option<(i32, i32)> {
        self.world.minimap.as_ref().map(|b| b.extent)
    }

    /// **`WorldMap::on_left_down@008c79b0`** :54-60: `moving_cam` 1, the
    /// capture taken when none stands, the camera to the press's point
    /// at once (item 4581; `update_world_map@008d2ba0` follows it).
    ///
    /// With a pick armed that the map takes (:29-51; item 5585, §134) it
    /// gives the pick's order at the point instead: no camera, no capture,
    /// and nothing at all off the map, where the pick stands. The ping's
    /// press opens its line first (:16-27; item 5592, §138.3).
    pub(super) fn map_left_down(&mut self, at: (i32, i32)) {
        if self.ping_map_down(at) {
            return;
        }
        if self.input.map_takes_pick() {
            if let Some((x, y)) = self.minimap_point(at.0, at.1) {
                self.input(input::Event::MapPick { x, y });
            }
            return;
        }
        self.minimap_held = true;
        self.take_capture(MouseWindow::Minimap);
        self.minimap_look(at);
    }

    /// **`WorldMap::on_left_up@008c7b40`** :18-29: under `moving_cam`, 0
    /// and the capture dropped; then the armed ping's order (§138.3).
    pub(crate) fn map_left_up(&mut self, at: (i32, i32)) {
        if std::mem::take(&mut self.minimap_held) {
            self.drop_capture(MouseWindow::Minimap);
        }
        self.ping_map_up(at);
    }

    /// **`WorldMap::on_right_down@008c7000`**: the capture taken when none
    /// stands, the press's pixel kept as `down_x`/`down_y`, and `dragging`
    /// 1: a ping held under the left is let go, its pick still armed (item
    /// 5640, `docs/CLIENT_INPUT.md` §146.2).
    pub(super) fn map_right_down(&mut self, at: (i32, i32)) {
        self.ping_map_lost();
        self.take_capture(MouseWindow::Minimap);
        self.map_down = Some(at);
    }

    /// **`WorldMap::on_right_up@008c7050`**: the capture dropped, then the
    /// order at the release's map point, none off the map (item 5413,
    /// §77.10); the trader's search at the press's, `down_x`/`down_y`,
    /// which is its last right press wherever the pointer was, and which
    /// no bound holds to the map (item 5557, §127). None yet searches at
    /// −1/−1 (ours, §107.4).
    /// Nothing once the game is decided: it asks `can_activate` (item
    /// 5505, §115.4).
    pub(crate) fn map_right_up(&mut self, (x, y): (i32, i32)) {
        self.drop_capture(MouseWindow::Minimap);
        if self.decided() {
            return;
        }
        let Some((mx, my)) = self.minimap_point(x, y) else {
            return;
        };
        let (x0, y0) = self
            .map_down
            .and_then(|at| self.minimap_at(at))
            .unwrap_or((-1, -1));
        self.input(input::Event::MapRightPress {
            x0,
            y0,
            x: mx,
            y: my,
        });
    }
}
