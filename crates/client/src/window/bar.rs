//! **The bar's hit test** (`docs/CLIENT_INPUT.md` §115.8): what a pixel is
//! over, a button, the minimap, a window of the bar's or the main view.

use super::*;

impl App {
    /// The button `hud` lays at a pixel ([`hud::button_at`]), under the
    /// view [`App::input`] hands a press.
    pub(super) fn button_under(&self, at: (i32, i32)) -> Option<hud::Under> {
        let size = self.size();
        let screen = size.unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let cells = frame::laid_cells(&self.world, &self.input, screen);
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size,
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &cells,
            bar: frame::bar_laid(&self.world, self.input.player),
        };
        hud::button_at(&self.input, screen, &view, at)
    }

    /// **The hit test** (`Window::get_mouse_window@00a4ede0`'s walk; item
    /// 5517, §115.8): the buttons, which lie over the windows; the
    /// minimap's quad; the bar's windows; the score list's lines (item
    /// 5566, §136); and the console, which has what
    /// they leave.
    pub(crate) fn hit_test(&self, at: (i32, i32)) -> MouseWindow {
        if let Some(b) = self.button_under(at) {
            return MouseWindow::Button(b.rect);
        }
        let screen = self
            .size()
            .unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
        let buttons = frame::drawn_buttons(&self.world, &self.input, screen);
        if let Some(r) = buttons.into_iter().find(|r| r.contains(at.0, at.1)) {
            return MouseWindow::Button(r);
        }
        if self.on_minimap(at) {
            return MouseWindow::Minimap;
        }
        // Closed, its window takes what is under the map's own quad laid at
        // the window's corner (item 5562, §124.6).
        if frame::closed_minimap_takes(&self.world, &self.input, screen, at) == Some(true) {
            return MouseWindow::Bar(frame::BarWindow::MiniMap);
        }
        frame::bar_windows(&self.world, &self.input, screen)
            .into_iter()
            .find(|(_, r)| r.contains(at.0, at.1))
            .map(|(w, _)| MouseWindow::Bar(w))
            .or_else(|| self.score_line(at, screen).map(MouseWindow::Score))
            .unwrap_or(MouseWindow::Console)
    }

    /// What the line of the score list under a pixel is of
    /// (`StatWin::check_mouse_accept@007f0e40`; item 5566, §136): nothing
    /// else of its window takes the mouse.
    fn score_line(&self, (x, y): (i32, i32), size: (i32, i32)) -> Option<frame::score::Spot> {
        // Laid only for a pixel of the window: a line's text is measured.
        let (left, top) = frame::tally::origin(size);
        if x < left || !(top..size.1 - frame::tally::BOTTOM_MARGIN).contains(&y) {
            return None;
        }
        let spots = frame::score_spots(&self.world, &self.input, size);
        let hit = spots.into_iter().find(|(_, r)| r.contains(x, y));
        hit.map(|(of, _)| of)
    }

    /// **The hit test asks the minimap's `check_mouse_accept@008c7cb0`**
    /// (run, item 5494, §115.2), which writes `moving_cam` 0 for a pixel
    /// off its quad (:118); the walk reaches it only inside the minimap
    /// window's rect, so a pixel of the main view
    /// leaves the follow standing.
    ///
    /// **Under a closed bar** (item 5562, §124.6) the holder is asked its
    /// quad too (:16-:25), wherever the pixel is, and the minimap's own
    /// window hands its coordinates to the same test, so both can end the
    /// follow. The holder keeps the mouse either way.
    pub(super) fn map_refuses(&mut self, press: bool, (x, y): (i32, i32)) {
        let Some(size) = self.size() else {
            return;
        };
        if self.modal().is_some() {
            return;
        }
        let shift = self.map_shift(size);
        if let Some(holder) = self.held_window(press) {
            let accepts =
                |b: &minimap::Background| minimap::quad_accepts(size, b.extent, x - shift, y);
            if holder == MouseWindow::Minimap
                && self.input.bar_closed
                && !self.world.minimap.as_ref().is_some_and(accepts)
            {
                self.minimap_held = false;
            }
            return;
        }
        if self.on_minimap((x, y)) {
            return;
        }
        let ((left, top), (w, h)) = (minimap::origin(size), minimap::WINDOW);
        let own = (left..left + w).contains(&(x - shift)) && (top..top + h).contains(&y);
        let window = frame::closed_minimap_takes(&self.world, &self.input, size, (x, y));
        if own || window == Some(false) {
            self.minimap_held = false;
        }
    }
}
