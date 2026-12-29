//! **The mouse over the game** (`docs/CLIENT_INPUT.md` §95, §107, §115): who
//! holds it, where a press, a release, a move and a notch go, and the main
//! view's own handlers.

use super::*;

/// **A window the mouse's capture can name** (item 5482,
/// `docs/CLIENT_INPUT.md` §107): the main view's `Console`, the minimap's
/// `WorldMap`, the bar's windows and buttons, and a modal window, which
/// takes the mouse whole while it is open (items 5505 and 5517,
/// §115.4, §115.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MouseWindow {
    Console,
    Minimap,
    /// A window of the bar's or the resources strip (item 5517, §115.8).
    Bar(frame::BarWindow),
    /// A button, by its rectangle: a cell of the bar's, a box of ours', or
    /// one the bar draws and ours does not press (§115.9).
    Button(hud::Rect),
    /// A leader's line of the score list (item 5566, §136).
    Score(crate::frame::score::Spot),
    Modal(Modal),
}

impl App {
    /// **Whether a formation drag stands now**
    /// (`Console::is_dragging_formation@007c62c0`): `dragging` exactly 2,
    /// and [`input::Input::cycles_form`]'s tests of the group and the
    /// stroke. The left press, the wheel and the anchor's keys ask it.
    pub(super) fn dragging_formation(&self) -> Option<(bool, i32)> {
        let dragged = self.right_down.filter(|_| self.dragging == 2)?.dragged;
        let cursor = self.pointer_number();
        self.input
            .cycles_form(dragged, cursor, Some(self.world.runner.sim()))
            .then_some((dragged, cursor))
    }

    /// The original's cursor for what the pointer is over (P22): the
    /// right press's dispatch in its preview, [`cursor::chosen`], under
    /// the same view a press is minted with.
    pub(crate) fn show_pointer(&mut self, el: &ActiveEventLoop) {
        let n = self.pointer_number();
        if let Some((window, _, _)) = &self.window {
            self.pointer.show(el, window, &self.args.install, n);
        }
    }

    /// The cursor's number for what the pointer is over ([`cursor::chosen`]
    /// under the view a press is minted with; `Cursors::set`'s number).
    pub(crate) fn pointer_number(&self) -> i32 {
        #[cfg(test)]
        if let Some(n) = self.pointer_poke {
            return n;
        }
        let asks = self.input.armed() || !self.input.selection.is_empty();
        if !asks || self.page.is_some() {
            cursor::MAIN
        } else {
            let size = self.size();
            let viewer = Some(self.input.player);
            let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
            let view = input::View {
                matrix: self.camera.to_screen_matrix(),
                screen: pinned_screen(),
                size,
                scene: &scene,
                terrain: &terrain,
                sim: Some(self.world.runner.sim()),
                cells: &[],
                bar: false,
            };
            cursor::chosen(&self.input, &view, self.cursor.0, self.cursor.1)
        }
    }

    /// The cursor moved to `at`, in the window's pixels.
    pub(crate) fn on_moved(&mut self, at: (i32, i32)) {
        self.cursor = at;
        self.feel.cursor_inside = true;
        self.input.hover = Some(self.cursor);
        if self.options.open
            && let Some(size) = self.size()
        {
            self.options.slide(size, at.0);
        }
        // A move under a modal window is that window's (items 5505, 5517).
        if self.page.is_none() && self.modal().is_none() {
            let tick = frame::left::graphic_tick(self.now_ms());
            // Only the console's own moves measure a stroke (item 5517): its
            // holder's wherever they are, and with none those over it.
            let win = self.mouse_window(false, at);
            self.ping_moved(win, at);
            let over = win == MouseWindow::Console;
            if over {
                // `select_x2`/`select_y2` (:109-110; item 5585, §134.2).
                self.input.main_at = at;
                self.empty_drops_pick();
            }
            let measures = over && (self.left_down.is_some() || self.right_down.is_some());
            if let Some(right) = self.right_down.as_mut().filter(|_| measures) {
                right.move_right(at);
            }
            // `on_mouse_move@007cef20` measures one `clicking`: the left
            // stroke's while bit 1 stands, under the right threshold when
            // bit 2 does too (§87.3, §95.1 row 31).
            if let Some(left) = &mut self.left_down
                && self.dragging & 1 != 0
                && measures
            {
                left.move_left(at, tick);
            }
        }
        // A move asks `mouse_capture`, then the hit test, which asks the
        // minimap (§115.2); a modal window answers ahead of it.
        if self.page.is_none() {
            self.map_refuses(false, self.cursor);
        }
        if self.minimap_held {
            self.minimap_look(self.cursor);
        } else if self.feel.middle_drag.is_some() && self.page.is_none() && self.modal().is_none() {
            let h = self.size().map_or(1080, |(_, h)| h);
            let ext = self.map_extent();
            self.feel
                .middle_moved(&mut self.camera, self.cursor, h, ext);
        }
    }

    /// **`Console::on_mouse_move@007cef20` :183-:207** (run, item 5666,
    /// §153): with a pick armed, nobody alive in the slot's group and the
    /// option not the ping, `Options::reset`: the pick and its page go. A
    /// held ping's `dragging` 4 has returned ahead of it (:111).
    fn empty_drops_pick(&mut self) {
        if self.dragging != 4
            && self.input.armed()
            && self.input.picking != Some(input::OPTION_PING)
            && !self.any_selected_lives()
        {
            self.input.exec_no_option();
            self.input.page = None;
        }
    }

    /// `SelectGroup::get_num@007169f0` not 0: a member's live bit stands
    /// (`+8 & 1`). The dead stay in the list (run, §153.2).
    fn any_selected_lives(&self) -> bool {
        let sim = self.world.runner.sim();
        self.input.selection.iter().any(|id| {
            sim.building_by_o(id.who, id.o).is_some()
                || (sim.units.iter()).any(|u| u.alive() && u.owner == id.who && u.index == id.o)
        })
    }

    /// A mouse button went down or up at the cursor.
    pub(crate) fn on_mouse(&mut self, button: MouseButton, down: bool) {
        if button == MouseButton::Middle {
            self.middle_held = down;
            if !down {
                self.feel.middle_drag = None;
            }
        }
        let stood = self.modal_before();
        self.button(button, down);
        self.modal_opened(stood);
    }

    /// [`App::on_mouse`]'s routing: who takes the press or the release.
    fn button(&mut self, button: MouseButton, down: bool) {
        // The host sees every press, whatever takes it (§66.2).
        let host = match button {
            MouseButton::Left => playfeel::HostButton::Left,
            MouseButton::Right => playfeel::HostButton::Right,
            MouseButton::Middle => playfeel::HostButton::Middle,
            MouseButton::Back => playfeel::HostButton::Extra(1),
            MouseButton::Forward => playfeel::HostButton::Extra(2),
            MouseButton::Other(n) => playfeel::HostButton::Extra(n.saturating_add(3)),
        };
        let double = if down {
            let (shift, ctrl) = (self.input.mods.shift, self.input.mods.ctrl);
            let time = self.now_ms() as u32;
            self.double_click.down(host, time, self.cursor, shift, ctrl)
        } else {
            self.double_click.up(host);
            false
        };
        if !down && button == MouseButton::Left {
            self.input.pressed = None;
        }
        if self.page.is_some() {
            if down {
                match button {
                    MouseButton::Left => self.page_click(self.cursor.1, false),
                    MouseButton::Right => self.page_click(self.cursor.1, true),
                    _ => {}
                }
            }
            return;
        }
        let (x, y) = self.cursor;
        // The release of a press that shut its window is that window's too
        // (`docs/PLAY.md` P4): a line that closes the diplomacy screen on
        // its press leaves no click for the game under it.
        if !down && button == MouseButton::Left && std::mem::take(&mut self.screen_press) {
            return;
        }
        // A modal window takes every one, writes no holder and ends no
        // stroke begun before it (items 5505 and 5517, §115.4, §115.8).
        if let Some(modal) = self.modal() {
            let left = button == MouseButton::Left;
            match modal {
                Modal::End => self.end_mouse(left, down, (x, y)),
                Modal::Menu => self.menu_mouse(left, down, (x, y)),
                Modal::Options => self.options_mouse(left, down, (x, y)),
                Modal::Tips => self.tips_mouse(left, down, (x, y)),
                Modal::Diplomacy if left && down => {
                    self.diplomacy_press((x, y));
                    self.screen_press = self.modal() != Some(modal);
                }
                // The question and the chat box have no button of ours'.
                Modal::Diplomacy | Modal::Quit | Modal::Chat => {}
            }
            return;
        }
        // Item 5482 (§107): `Window::get_mouse_window@00a4ede0` names the
        // receiver, and a hit test it runs asks the minimap first.
        self.map_refuses(down, (x, y));
        let win = self.mouse_window(down, (x, y));
        // Every button's press writes `internal_capture` before the
        // handler (`Window::on_l_button_down@00a54e20` and its siblings,
        // the middle's `00a54cb0` and the extras' `00a549e0`), and every
        // release clears it, whoever's it was (item 5505, §115.3).
        let pressed = self.internal_capture;
        self.internal_capture = down.then_some(win);
        match (button, win, down) {
            (MouseButton::Left, MouseWindow::Minimap, true) => self.map_left_down((x, y)),
            (MouseButton::Left, MouseWindow::Minimap, false) => self.map_left_up((x, y)),
            (_, MouseWindow::Button(rect), _) => self.on_button(button, down, rect, pressed),
            // A window of the bar's takes its own and issues nothing.
            (_, MouseWindow::Bar(_), _) => {}
            // A line of the score list's takes every button. A left click,
            // pressed on any line and let go on this one, opens its
            // leader's diplomacy (`on_spot_left_click@007f0cb0`).
            (MouseButton::Left, MouseWindow::Score(of), false) => {
                if matches!(pressed, Some(MouseWindow::Score(_))) {
                    self.score_click(of);
                }
            }
            (MouseButton::Right, MouseWindow::Score(of), false) => {
                if let (frame::score::Spot::Group(slot), Some(MouseWindow::Score(_))) =
                    (of, pressed)
                {
                    self.group_line(slot, true);
                }
            }
            (_, MouseWindow::Score(_), _) => {}
            // `Window::on_l_button_down@00a54e20`: the press's own handler,
            // whatever it did, then the double's.
            (MouseButton::Left, _, true) => {
                self.console_down(false);
                if double {
                    self.console_double();
                }
            }
            (MouseButton::Left, _, false) => self.console_left_up(),
            (MouseButton::Right, MouseWindow::Minimap, true) => self.map_right_down((x, y)),
            (MouseButton::Right, MouseWindow::Minimap, false) => self.map_right_up((x, y)),
            (MouseButton::Right, _, true) => self.console_down(true),
            (MouseButton::Right, _, false) => self.console_right_up(),
            // The pan is ours, on the main view alone.
            (MouseButton::Middle, _, true) => {
                self.feel.middle_drag = (win == MouseWindow::Console).then_some((x, y));
            }
            // A middle release in the window that took its press is a
            // click; the minimap's drops its own capture
            // (`WorldMap::on_middle_click` :32-38).
            (MouseButton::Middle, _, false) => {
                if pressed == Some(win) {
                    if win == MouseWindow::Minimap {
                        self.drop_capture(win);
                    }
                    self.map_click(3);
                }
            }
            // `on_extra_up`: with or without its press.
            (_, _, false) => {
                if let playfeel::HostButton::Extra(n) = host {
                    self.map_click(3 + i32::from(n));
                }
            }
            (_, _, true) => {}
        }
    }

    /// **`Console::map_click@007c3b30`**, a button's code looked up in the
    /// keymap: 1 and 2, the wheel's, are ours' zoom ([`App::on_wheel`]);
    /// what 3, the middle button's, and the extra buttons' look up is not
    /// built (`docs/CLIENT_INPUT.md` §47.5, §115.7).
    fn map_click(&mut self, code: i32) {
        #[cfg(test)]
        self.map_clicks.push(code);
        let _ = code;
    }

    /// **The wheel over the game** (`OnMouseWheel@005493e0`; item 5505,
    /// §115.5), `lines` notches, above 0 away from the person: the window
    /// `get_mouse_window` names takes it, as it does a release's. A modal
    /// window and the minimap do nothing with it. The console's
    /// (`on_mouse_wheel@007ccfa0`) is the middle click with that button
    /// held, the width under a formation drag, and else the zoom.
    pub(super) fn on_wheel(&mut self, lines: f32) {
        let over = self.mouse_window(false, self.cursor);
        if over == MouseWindow::Modal(Modal::Tips) {
            // Ours: a notch, or a turn short of one, is a line.
            return self.tips.scroll(-lines.signum() as i32);
        }
        if over != MouseWindow::Console {
            return;
        }
        if self.middle_held {
            return self.map_click(3);
        }
        if self.dragging_formation().is_none() {
            return playfeel::CameraFeel::zoom_lines(&mut self.camera, lines);
        }
        // `wheel_accum` (:31-47): a turn the other way, or a second's
        // rest, starts it afresh; each whole notch is a step
        // (`mouse_wheel_sensitivity` 1).
        let now = self.now_ms();
        let (stood, last) = self.wheel_accum;
        let goes_on = now.saturating_sub(last) <= 1_000 && stood * lines > 0.0;
        let sum = if goes_on { stood + lines } else { lines };
        let notches = if sum.is_finite() { sum.trunc() } else { 0.0 };
        self.wheel_accum = (sum - notches, now);
        self.input.widen(notches as i32);
    }

    /// The window holding the mouse for a press or a release
    /// (`get_mouse_window@00a4ede0` :29-60): a press asks
    /// `internal_capture`, then `mouse_capture`; a release (and a move)
    /// `mouse_capture` alone. Each holder of ours accepts every pixel
    /// (§107.1 row 12; the console's, run on run1164's packet).
    pub(super) fn held_window(&self, press: bool) -> Option<MouseWindow> {
        if press {
            self.internal_capture.or(self.mouse_capture)
        } else {
            self.mouse_capture
        }
    }

    /// **The window a press or a release at `(x, y)` reaches** (§107.3):
    /// the open modal window, whose opening dropped both holders (§115.4,
    /// §115.8); else its holder; else [`App::hit_test`]'s.
    pub(crate) fn mouse_window(&self, press: bool, (x, y): (i32, i32)) -> MouseWindow {
        if let Some(modal) = self.modal() {
            return MouseWindow::Modal(modal);
        }
        self.held_window(press)
            .unwrap_or_else(|| self.hit_test((x, y)))
    }

    /// A press's handler takes `mouse_capture` when none stands.
    pub(super) fn take_capture(&mut self, w: MouseWindow) {
        if self.mouse_capture.is_none() {
            self.mouse_capture = Some(w);
        }
    }

    /// A release's handler drops `mouse_capture` when it is its own.
    pub(super) fn drop_capture(&mut self, w: MouseWindow) {
        if self.mouse_capture == Some(w) {
            self.mouse_capture = None;
        }
    }

    /// **`Console::on_left_double_click@007cd1d0`**, `left_click(1, 0)`
    /// (item 5733, `docs/CLIENT_INPUT.md` §66.4): the double selects at its
    /// second press, whatever the press before it did (it cycled a
    /// formation, or opened a ping's line), and the time is kept for the
    /// release.
    fn console_double(&mut self) {
        self.suppress_click = Some(self.now_ms());
        let (x, y) = self.cursor;
        self.input.double = true;
        self.input(input::Event::Press { x, y });
        self.input.double = false;
    }

    /// **`Console::down@007cd8f0`**, the main view's press: it takes the
    /// capture first (:34-37), ahead of the empty selection's return.
    fn console_down(&mut self, right: bool) {
        self.take_capture(MouseWindow::Console);
        // Either button's press clears a double's hold on the release
        // (:63; run, item 5733), but the armed ping's, which has returned.
        if right || !self.ping_opens() {
            self.suppress_click = None;
        }
        if right {
            // Over a counted select group the console's press ORs 2
            // (§95.1 row 5); over an empty one it leaves `dragging` (item
            // 5448, run1164's packet). Under a held left (1 → 3)
            // `clicking` is 1 again, under the right threshold (row 9).
            // `select_x` is written only from 0 (:69-83): under a standing
            // 2, whose release another window took, the anchor stands,
            // and `clicking` is 1 again (:150; item 5482, §107.3).
            let kept = self.right_down.filter(|_| self.dragging & 2 != 0);
            let counted = !self.input.selection.is_empty();
            if counted {
                // `drag_form` off the group, `drag_x` from `dragging` 0
                // (item 5505).
                let (fresh, at) = (self.dragging == 0, self.cursor);
                self.under_view(|input, view| input.right_down(view, at, fresh));
                if self.dragging & 1 != 0
                    && let Some(left) = &mut self.left_down
                {
                    left.rearm_right();
                }
                self.dragging |= 2;
            }
            self.right_down = Some(match kept {
                Some(mut r) => {
                    r.dragged &= !counted;
                    r
                }
                None => input::Stroke::under(
                    self.cursor,
                    frame::left::graphic_tick(self.now_ms()),
                    self.click_drag,
                ),
            });
            return;
        }
        // The armed ping's press (:44-62; item 5592, §138.3).
        if self.ping_view_down(self.cursor) {
            return;
        }
        // Item 5418 (§82): a left press on `dragging` 2 cycles the
        // formation and returns, `dragging` kept, or ORs 1 below (item
        // 5455, §95.1 row 6).
        if let Some((dragged, cursor)) = self.dragging_formation() {
            self.input(input::Event::FormPress { dragged, cursor });
            return;
        }
        // From 0 the press's own stroke; from 2 (a press that did not
        // cycle, §87.3) measured from the right press, whose `select_x`
        // stands. Then `dragging |= 1`.
        let held = self.right_down.filter(|_| self.dragging == 2);
        // A 1 still standing, whose release the diplomacy screen took,
        // keeps `select_x` and `drag_stamp`, written only from 0
        // (:69-87); `clicking` is 1 again (item 5505).
        let stands = self.left_down.filter(|_| self.dragging & 1 != 0);
        self.dragging |= 1;
        if let Some(mut left) = stands {
            left.dragged = false;
            self.left_down = Some(left);
            return;
        }
        self.left_down = Some(input::Stroke::left_press(
            self.cursor,
            frame::left::graphic_tick(self.now_ms()),
            self.click_drag,
            held.as_ref(),
        ));
    }

    /// **`Console::on_left_up@007cde90`**: the capture dropped at the head
    /// (:90-102); the selection on the release, a click or a box.
    fn console_left_up(&mut self) {
        self.drop_capture(MouseWindow::Console);
        // A double's release sooner than half its time (:126 to :136; run,
        // item 5733, §66.4), ahead of the ping's, the pick's and the box:
        // the stroke ends, the feedback line clears and nothing more. After
        // the return on 2, which leaves the hold as it is.
        if self.dragging != 2
            && let Some(at) = self.suppress_click.take()
            && self.now_ms().saturating_sub(at) < playfeel::HALF_DOUBLE_CLICK_MS
        {
            self.input.feedback.clear();
            self.dragging = 0;
            self.left_down = None;
            return;
        }
        let (x, y) = self.cursor;
        if self.ping_view_up((x, y)) {
            self.dragging = 0;
            self.left_down = None;
            return;
        }
        // Under a ping's hold (6: the right's 2 on the ping's 4) the right
        // press's `clicking` is the only one (item 5645, §147.3).
        let held = self.right_down.filter(|_| self.dragging & 4 != 0);
        let stroke = self.left_down.take().or(held);
        // `on_left_up` returns on 2 (a press that cycled) and on 0 (the
        // right release cleared it), and writes 0 on every other path
        // (§95.1 rows 19, 21, 24, 27).
        if matches!(self.dragging, 0 | 2) {
            return;
        }
        self.dragging = 0;
        let stroke = stroke.unwrap_or_else(|| input::Stroke::new(self.cursor, 0));
        // An armed pick needs the release and press even for one pixel (§38).
        let dragged = stroke.dragged;
        let (sx, sy) = stroke.box_origin();
        self.input(if dragged {
            input::Event::Drag {
                x0: sx,
                y0: sy,
                x1: x,
                y1: y,
            }
        } else if self.input.armed() && self.cursor != stroke.origin {
            let (x0, y0) = stroke.origin;
            input::Event::Drag {
                x0,
                y0,
                x1: x,
                y1: y,
            }
        } else if (sx, sy) == (x, y) {
            input::Event::Press { x, y }
        } else {
            // `left_click@007c3bc0` :141-144: the ray at the cursor, the
            // 2-D point the midpoint with `select_x` (§95.1 row 24).
            input::Event::Click {
                x,
                y,
                px: (sx + x) >> 1,
                py: (sy + y) >> 1,
            }
        });
    }

    /// **`Console::on_right_up@007cd3c0`**: the capture dropped at the
    /// head (:41-52); it issues only from 2 and writes 0 on every path
    /// (§95.1 rows 14, 18): a left stroke still held then loses its
    /// release (`on_left_up` on 0).
    fn console_right_up(&mut self) {
        self.drop_capture(MouseWindow::Console);
        let (x, y) = self.cursor;
        let stroke = self
            .right_down
            .take()
            .unwrap_or_else(|| input::Stroke::new(self.cursor, 0));
        let (x0, y0) = stroke.origin;
        // Nor once the game is decided (`semaphore[0] & 0x40`; item 5505,
        // §115.4).
        let issues = self.dragging == 2 && !self.decided();
        self.dragging = 0;
        self.left_down = None;
        if !issues {
            self.input.right_spent();
            return;
        }
        self.input(if stroke.dragged {
            input::Event::RightDrag {
                x0,
                y0,
                x1: x,
                y1: y,
            }
        } else {
            input::Event::RightPress { x, y }
        });
    }
}
