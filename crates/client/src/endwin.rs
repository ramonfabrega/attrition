//! **The end window over a game** (item 5416, `docs/CLIENT_INPUT.md` §81,
//! `docs/CLIENT_FIDELITY.md` F38).
//!
//! `Game::do_frame@00591ef0` ends each frame by running
//! `Game::process_end_game@00591ce0` while `semaphore[2] & 0x40` is set,
//! the bit `Game::check_victory@005926b0` sets with the game's end
//! ([`sim::Sim::game_over`]); it hides the game menu, the load, options and
//! tip windows and the popup, opens `EndGameWin::exec@0083bcc0`, and clears
//! the bit, so the window opens once. `exec` releases every modal window
//! first (the line and the diplomacy screen among them), lays the
//! `ENDGAMEWIN` element of `Data/interface.xml` out centred and ends
//! `set_modal(2)`: `Window::modal_count` counts it, and
//! `Camera::check_scroll` pans on no key until a button releases it (§77.2).
//!
//! The window's four buttons, the element's `POSITIONING` (`x` 0, `y` 168,
//! `inc_y` 35, each 250 × 32), and what `EndGameWin::on_button_clicked`
//! does with each:
//!
//! - **Examine Map** (`examine_map`): hidden, `release_modal`, closed; the
//!   game stays on screen. `EndGameWin::on_key_click` sends Escape here.
//! - **Game Stats** (`achievements`): `AchieveWin::exec(1)`, the statistics
//!   window, over the end window, which stays.
//! - **View Playback** (`view_playback`): released, closed, and
//!   `CommandManager::issue_quit(play, 1, 0)`. `update_visibility` enables
//!   it only under the profile's `record_games` preference.
//! - **Quit** (`quit`, `quit_ctw` in Conquer the World): released, closed,
//!   and `game->playing = 0`: the game ends for the frontend. Enter is here.
//!
//! Every other key is the window's and does nothing (`on_key_click`
//! answers 1). **Ours, not the original's**: Game Stats and View Playback
//! open no window here, ours having neither the statistics window nor a
//! viewer; both are drawn and disabled. Quit's frontend is ours' page.
use crate::hud::{self, Rect};
use crate::overlay::{self, Painter};

/// `ENDGAMEWIN`'s `width` and `height` in `Data/interface.xml`.
pub const SIZE: (i32, i32) = (248, 308);
/// Its `POSITIONING`: the first button's `y`, and `inc_y`.
pub const BUTTON_Y: i32 = 168;
pub const BUTTON_STEP: i32 = 35;
/// Each `BUTTON`'s `width` and `height`.
pub const BUTTON_SIZE: (i32, i32) = (250, 32);

/// The window's buttons, in the element's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    ExamineMap,
    GameStats,
    ViewPlayback,
    Quit,
}

impl Button {
    pub const ALL: [Button; 4] = [
        Button::ExamineMap,
        Button::GameStats,
        Button::ViewPlayback,
        Button::Quit,
    ];

    /// The `BUTTON`'s `title`.
    pub fn title(self) -> &'static str {
        match self {
            Button::ExamineMap => "Examine Map",
            Button::GameStats => "Game Stats",
            Button::ViewPlayback => "View Playback",
            Button::Quit => "Quit",
        }
    }

    /// Whether a press acts. Ours has no statistics window and no
    /// playback viewer, so those two are drawn and do nothing.
    pub fn enabled(self) -> bool {
        matches!(self, Button::ExamineMap | Button::Quit)
    }
}

/// What a press or a key on the window asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Examine Map: the window shut, the game on.
    Close,
    /// Quit: the game left for the page.
    Leave,
}

/// The window's state over one game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EndWin {
    /// Shown and counted modal.
    pub open: bool,
    /// `process_end_game` has run on this game: the bit it clears.
    shown: bool,
}

impl EndWin {
    /// `Game::do_frame`'s tail: the game over and the window not yet
    /// shown, it opens. True when it opened now, for the caller to shut
    /// every other window, as `process_end_game` and `exec` do.
    pub fn watch(&mut self, game_over: bool) -> bool {
        if game_over && !self.shown {
            self.shown = true;
            self.open = true;
            return true;
        }
        false
    }

    /// A key on the open window (`EndGameWin::on_key_click@0083ac10`):
    /// Enter is Quit's, Escape is Examine Map's, and the rest is taken.
    pub fn key(&mut self, enter: bool, escape: bool) -> Option<Act> {
        if enter {
            self.press(Button::Quit)
        } else if escape {
            self.press(Button::ExamineMap)
        } else {
            None
        }
    }

    /// A button pressed (`EndGameWin::on_button_clicked@0083ac70`).
    pub fn press(&mut self, b: Button) -> Option<Act> {
        if !self.open || !b.enabled() {
            return None;
        }
        self.open = false;
        Some(match b {
            Button::Quit => Act::Leave,
            _ => Act::Close,
        })
    }
}

/// The window's rectangle, centred on the screen (`Window::center`).
pub fn frame(size: (i32, i32)) -> Rect {
    Rect {
        x: (size.0 - SIZE.0) / 2,
        y: (size.1 - SIZE.1) / 2,
        w: SIZE.0,
        h: SIZE.1,
    }
}

/// Each button's rectangle on the screen.
pub fn buttons(size: (i32, i32)) -> [(Button, Rect); 4] {
    let f = frame(size);
    Button::ALL.map(|b| {
        let k = Button::ALL.iter().position(|&x| x == b).unwrap_or(0) as i32;
        (
            b,
            Rect {
                x: f.x,
                y: f.y + BUTTON_Y + k * BUTTON_STEP,
                w: BUTTON_SIZE.0,
                h: BUTTON_SIZE.1,
            },
        )
    })
}

/// The button under `(x, y)`, enabled or not.
pub fn hit(size: (i32, i32), x: i32, y: i32) -> Option<Button> {
    buttons(size)
        .into_iter()
        .find(|(_, r)| r.contains(x, y))
        .map(|(b, _)| b)
}

/// Draw the window: its title (`title_victory`, `title_defeat`,
/// `title_arma` by `exec`'s mode), the game's time, and the four buttons.
pub fn paint(
    p: &mut Painter,
    sim: &sim::Sim,
    player: sim::Player,
    size: (i32, i32),
    hover: Option<(i32, i32)>,
) {
    let (headline, accent) =
        crate::playfeel::endgame_headline(sim, player).unwrap_or(("GAME OVER", overlay::INK));
    let f = frame(size);
    let s = hud::SCALE;
    let cw = overlay::advance(s);
    p.rect(f.x, f.y, f.w, f.h, overlay::PANEL);
    p.rect(f.x, f.y, f.w, s, accent);
    p.rect(f.x, f.y + f.h - s, f.w, s, accent);
    // `title_*` at (0, 4), 170 wide; `time` at (134, 103).
    p.text(f.x + 8, f.y + 4 + s, headline, s, accent);
    let time = hud::clock(sim.frame);
    p.text(f.x + 134, f.y + 103, &time, s, overlay::INK);
    for (b, r) in buttons(size) {
        let hovered = b.enabled() && hover.is_some_and(|(hx, hy)| r.contains(hx, hy));
        let (bg, ink) = match (b.enabled(), hovered) {
            (false, _) => ([0.08, 0.08, 0.10], [0.40, 0.40, 0.42]),
            (true, true) => ([0.24, 0.28, 0.36], overlay::INK),
            (true, false) => ([0.12, 0.14, 0.18], overlay::INK),
        };
        p.rect(r.x, r.y, r.w, r.h, bg);
        p.rect(r.x, r.y, r.w, s, [0.45, 0.45, 0.50]);
        let label = b.title().to_ascii_uppercase();
        let lw = label.len() as i32 * cw;
        p.text(
            r.x + (r.w - lw) / 2,
            r.y + (r.h - 7 * s) / 2,
            &label,
            s,
            ink,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window opens once on the game's end, and its keys and buttons
    /// act as `on_key_click` and `on_button_clicked` route them.
    #[test]
    fn the_window_opens_once_and_routes_its_keys_and_buttons() {
        let mut w = EndWin::default();
        assert!(!w.watch(false) && !w.open);
        assert!(w.watch(true) && w.open);
        assert_eq!(w.key(false, false), None, "a key acts");
        assert!(w.open);
        assert_eq!(w.press(Button::GameStats), None);
        assert_eq!(w.press(Button::ViewPlayback), None);
        assert!(w.open, "a disabled button shut the window");
        assert_eq!(w.key(false, true), Some(Act::Close), "Escape");
        assert!(!w.open);
        assert!(!w.watch(true), "the window opened twice on one game");
        assert_eq!(w.press(Button::Quit), None, "a shut window acted");
        let mut w = EndWin::default();
        w.watch(true);
        assert_eq!(w.key(true, false), Some(Act::Leave), "Enter");
    }

    /// The layout: centred, the four buttons 35 apart from 168.
    #[test]
    fn the_buttons_stand_where_the_element_puts_them() {
        let size = (1920, 1080);
        let f = frame(size);
        assert_eq!((f.x, f.y), (836, 386));
        let b = buttons(size);
        for (k, (button, r)) in b.iter().enumerate() {
            assert_eq!(*button, Button::ALL[k]);
            assert_eq!(
                (r.x, r.y, r.w, r.h),
                (836, 386 + 168 + 35 * k as i32, 250, 32)
            );
            let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
            assert_eq!(hit(size, cx, cy), Some(*button));
        }
        assert_eq!(hit(size, f.x + 4, f.y + 4), None);
    }
}
