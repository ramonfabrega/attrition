//! **The strip over the bar and its buttons** (`docs/CLIENT_INPUT.md`
//! §115.9, §124): a button's press and release, the strip's own among them,
//! an area opened or closed, and the open market's sales and purchases
//! (§135).

use super::*;
use frame::resources::Button;

/// `S_COLLAPSE_INTERFACE`'s key in `Data/soundglobals.xml` ([`App::toggle_strip`]).
const COLLAPSE_SOUND: &str = "COLLAPSE_INTERFACE";

impl App {
    /// **`Options::exec@007188c0` with option 314, 315 or 316** (item 5560,
    /// `docs/CLIENT_INPUT.md` §124.5), as the strip's button and the key's
    /// entry both reach it, their `S_FEEDBACK` first: the area opened or
    /// closed, `S_COLLAPSE_INTERFACE`, and the block every option runs,
    /// which clears the armed spot and placement. No order is minted.
    pub(super) fn toggle_strip(&mut self, area: frame::resources::Area) {
        self.play_feedback();
        self.input.strip = area.toggled(self.input.strip);
        self.collapsed();
    }

    /// **Option 317, `OPTION_TOGGLE_IFACE_MAIN`** (item 5562, §124.6), as
    /// `display` and alt I both reach it: `opened` flipped, and all else as
    /// [`Self::toggle_strip`]'s. No order is minted.
    pub(super) fn toggle_bar(&mut self) {
        self.play_feedback();
        self.input.bar_closed = !self.input.bar_closed;
        self.collapsed();
    }

    /// The four options' shared end: the sound, then the common block.
    fn collapsed(&mut self) {
        #[cfg(test)]
        {
            self.collapses += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(COLLAPSE_SOUND);
        }
        self.input.exec_no_option();
    }

    /// **A button's press or release** (item 5517, §115.9), `rect` its own
    /// and `pressed` the `internal_capture` a release found. A clear one's
    /// left or right press takes `mouse_capture`
    /// (`Button::on_left_down`), and its release clicks it when it is still
    /// the last press's window and the pixel is in it
    /// (`Window::on_l_button_up@00a54d40`): never at the leave. A greyed
    /// one returns ahead of the capture, and `get_mouse_window@00a4ede0`
    /// drops an `internal_capture` that is not enabled.
    pub(super) fn on_button(
        &mut self,
        button: MouseButton,
        down: bool,
        rect: hud::Rect,
        pressed: Option<MouseWindow>,
    ) {
        let at = self.cursor;
        let win = MouseWindow::Button(rect);
        let clicks = matches!(button, MouseButton::Left | MouseButton::Right);
        if down {
            let over = rect.contains(at.0, at.1);
            let greyed = self.button_under(at).is_some_and(|b| b.greyed);
            if over && (greyed || self.trade_dark(rect)) {
                self.internal_capture = None;
            } else if clicks {
                self.take_capture(win);
                if button == MouseButton::Left {
                    self.input.pressed = Some(rect);
                }
            }
            return;
        }
        if !clicks {
            return;
        }
        self.drop_capture(win);
        if pressed != Some(win) || !rect.contains(at.0, at.1) || self.trade_dark(rect) {
            return;
        }
        #[cfg(test)]
        self.button_clicks
            .push(if button == MouseButton::Left { 1 } else { 2 });
        // A right click's own effect is a garrison's type's alone (item
        // 5608); no other is built (§115.9), nor is a click on those the
        // bar draws and `hud` lays no event for, but for the strip's (item
        // 5560).
        if button != MouseButton::Left {
            if let Some(ev) = self.button_under(at).and_then(|b| b.right) {
                self.input(ev);
            }
            return;
        }
        if self.button_under(at).is_some() {
            return self.input(input::Event::Press { x: at.0, y: at.1 });
        }
        match self.strip_button(rect) {
            Some(Button::Toggle(area)) => self.toggle_strip(area),
            Some(Button::Trade { good, buy }) => {
                self.play_feedback();
                self.input(input::Event::Trade { good, buy });
            }
            None => {
                let size = self
                    .size()
                    .unwrap_or((pinned_screen().scaled_xs, pinned_screen().scaled_ys));
                if frame::display_button(&self.world, &self.input, size) == Some(rect) {
                    self.toggle_bar();
                } else {
                    self.column_click(rect, size);
                }
            }
        }
    }

    /// **A left click on a button of the queue's column**
    /// (`IFaceMainBase::on_button_clicked@008113a0`; item 5617, §141): the
    /// feedback, then, if the seat sees the building, the building selected
    /// where it is not already, a rival's too, and `OPTION_CENTER`. No order
    /// is minted.
    fn column_click(&mut self, rect: hud::Rect, size: (i32, i32)) {
        let (who, prefs) = (self.input.player, self.input.prefs.prefs);
        let sim = self.world.runner.sim();
        let laid = frame::column::laid(sim, who, prefs, size.0);
        let Some((e, _)) = laid.into_iter().find(|(_, r)| *r == rect) else {
            return;
        };
        self.play_feedback();
        let id = sim::observe::ObjId { who: e.who, o: e.o };
        let scene = self.world.runner.scene(Some(who));
        if !scene.buildings.iter().any(|b| b.id == id && b.seen) {
            return;
        }
        // The option's common block clears what is armed; a group's clear
        // shuts the page too (`Options::reset@0072c040`).
        self.input.exec_no_option();
        if !(self.input.building && self.input.selection.contains(&id)) {
            self.input.page = None;
            self.input.take(vec![id], true);
        }
        // The selection's first, which is `id` where the click made it
        // (`GroupData::get_loc@0070e030`; item 5643, §145.4).
        let first = self.input.selection.first().copied();
        if let Some(first) = first.filter(|_| !self.decided()) {
            self.centre_on_building(first);
        }
    }

    /// The strip's button that stands on `rect`.
    fn strip_button(&self, rect: hud::Rect) -> Option<Button> {
        let strip = frame::strip_buttons(&self.world, &self.input);
        strip.into_iter().find(|b| b.1 == rect).map(|b| b.0)
    }

    /// **A sale's or a purchase's button is dark** (item 5561,
    /// `docs/CLIENT_INPUT.md` §135), as `update_visibility@0081ba60`
    /// disables it: it is hit, and no press or release is a click.
    fn trade_dark(&self, rect: hud::Rect) -> bool {
        let Some(Button::Trade { good, buy }) = self.strip_button(rect) else {
            return false;
        };
        let who = self.input.player;
        let scene = self.world.runner.scene(Some(who));
        !input::strip_trades(&scene, who, good, buy)
    }
}
