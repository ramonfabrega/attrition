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
    /// minimap's quad; the bar's windows; and the console, which has what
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
        frame::bar_windows(&self.world, &self.input, screen)
            .into_iter()
            .find(|(_, r)| r.contains(at.0, at.1))
            .map_or(MouseWindow::Console, |(w, _)| MouseWindow::Bar(w))
    }

    /// **The hit test asks the minimap's `check_mouse_accept@008c7cb0`**
    /// (run, item 5494, §115.2), which writes `moving_cam` 0 for a pixel
    /// off its quad (:118); the walk reaches it only inside the minimap
    /// window's rect, the quad's bounding box, so a pixel of the main view
    /// leaves the follow standing.
    pub(super) fn map_refuses(&mut self, (x, y): (i32, i32)) {
        let Some(size) = self.size() else {
            return;
        };
        let quad = minimap::quad(size);
        let inside = |p: i32, corner: fn(&(i32, i32)) -> i32| {
            quad.iter().any(|c| corner(c) <= p) && quad.iter().any(|c| p < corner(c))
        };
        if self.modal().is_none()
            && inside(x, |c| c.0)
            && inside(y, |c| c.1)
            && !self.on_minimap((x, y))
        {
            self.minimap_held = false;
        }
    }
}
