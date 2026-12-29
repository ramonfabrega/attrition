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
//! answers 1). **The focus** (item 5475, §108): `set_modal`'s
//! `set_focus(this, default_focus, 0)` with no default focus takes the
//! first shown, enabled child with style `0x10000`, Examine Map; Space
//! clicks the focused button (`Button::on_key_click@00525400`), and Tab and
//! shift Tab walk the enabled buttons (`Window::pass_focus@00a52240`),
//! wrapping at the modal window. Each key is the whole key (item 5492,
//! §111): ctrl Space, ctrl Tab or shift Enter is taken and does nothing.
//! A key the `~` console takes over the window clears the focus
//! (`Window::get_key_window@00a4f5b0` with a capture): Space and Tab then
//! do nothing, Enter and Escape still act. The window over it shut
//! sets it again ([`EndWin::modal_again`], item 5700).
//! **Ours, not the original's**: Game Stats opens no window here and is
//! drawn disabled. Quit's frontend is ours' page. View Playback plays the
//! game just played from frame 0 ([`Act::Playback`], item 5524, §142).
pub mod reason;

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

    /// Whether the original's button is enabled under the profile's
    /// `prefs`, so the focus can rest on it: `update_visibility` enables
    /// View Playback only under [`RECORD_GAMES`]; Game Stats is enabled
    /// but under `semaphore[2] & 0x88`, which ours never sets.
    pub fn focusable(self, prefs: u32) -> bool {
        self != Button::ViewPlayback || prefs & RECORD_GAMES != 0
    }

    /// Whether ours draws the button enabled: the original's set, less
    /// Game Stats, whose window ours has not (F40).
    pub fn drawn_enabled(self, prefs: u32) -> bool {
        self != Button::GameStats && self.focusable(prefs)
    }
}

/// **The profile's `record_games`**, a bit of `player_profile.prefs`
/// (`EndGameWin::update_visibility@0083abb0`): it decides whether View
/// Playback is enabled and in Tab's walk. A new profile has it on
/// ([`rondata::prefs::DEFAULT_PREFS`]).
pub const RECORD_GAMES: u32 = 0x100_0000;

/// A key as the window's routing tells keys apart: Enter and Escape reach
/// `EndGameWin::on_key_click` from any focus, Space the focused button's
/// `on_key_click`, Tab and shift Tab `Window::key_click_event`'s
/// `pass_focus`; every other key is taken and does nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndKey {
    Enter,
    Escape,
    Space,
    Tab,
    ShiftTab,
    Other,
}

impl EndKey {
    /// The key of a whole virtual key ([`crate::wholekey::whole`]), which
    /// is what each handler compares: Tab alone has a second form, shift's
    /// (`Window::key_click_event@00a509d0` :37 to :44, `9` and `0x10009`).
    pub fn of(whole: i32) -> EndKey {
        match whole {
            0x0d => EndKey::Enter,
            0x1b => EndKey::Escape,
            0x20 => EndKey::Space,
            0x09 => EndKey::Tab,
            0x1_0009 => EndKey::ShiftTab,
            _ => EndKey::Other,
        }
    }
}

/// What a press or a key on the window asks of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Examine Map: the window shut, the game on.
    Close,
    /// Quit: the game left for the page.
    Leave,
    /// View Playback: the game just played, from frame 0 (item 5524).
    Playback,
}

/// The window's state over one game.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EndWin {
    /// Shown and counted modal.
    pub open: bool,
    /// `process_end_game` has run on this game: the bit it clears.
    shown: bool,
    /// `Window::focus` while the window is open: the button Space clicks.
    /// `None` once a capture has taken a key ([`EndWin::captured_key`]).
    pub focus: Option<Button>,
    /// What a press went down on, whichever mouse button's, until a release
    /// (§117.4, §162.5): a button, or `Some(None)` the window off them.
    pub held: Option<Option<Button>>,
    /// Which buttons are enabled, so the focus can rest on them, in
    /// [`Button::ALL`]'s order.
    focusable: [bool; 4],
    /// Why the game ended, `exec`'s six fields as the window opened (item
    /// 5679, §161).
    pub reason: Option<reason::Reason>,
}

impl EndWin {
    /// `Game::do_frame`'s tail: the game over and the window not yet
    /// shown, it opens. True when it opened now, for the caller to shut
    /// every other window, as `process_end_game` and `exec` do. `prefs` is
    /// the profile's, which `update_visibility` reads as the window opens.
    pub fn watch(&mut self, game_over: bool, prefs: u32) -> bool {
        if game_over && !self.shown {
            self.shown = true;
            self.exec(prefs);
            return true;
        }
        false
    }

    /// `EndGameWin::exec@0083bcc0`, which the menu's option also runs, as
    /// often as it is asked (item 5497, §117.2).
    pub fn exec(&mut self, prefs: u32) {
        self.opened(Button::ALL.map(|b| b.focusable(prefs)));
    }

    /// `set_modal`'s focus (`Window::set_modal@00a55460` :57–59): the
    /// window has no default focus, so `Window::set_focus@00a53ac0` takes
    /// the first enabled button.
    pub fn opened(&mut self, focusable: [bool; 4]) {
        self.open = true;
        self.focusable = focusable;
        self.focus = None;
        self.held = None;
        self.walk(false);
    }

    /// **A key a capture takes while the window is open** (item 5492,
    /// §111): `Window::get_key_window@00a4f5b0` :28 to :34 names the
    /// capture and writes `focus = 0`, the focused button being no
    /// descendant of it. No key sets the focus again: Tab walks only
    /// from a window that has it (`Window::has_focus`).
    pub fn captured_key(&mut self) {
        self.focus = None;
    }

    /// **The window modal again** as ctrl Q's question over it is answered
    /// no (item 5700, §156.6), or a window over it shuts (item 5712, §122.6): `Window::release_modal@00a552c0` sets the
    /// focus, the first enabled button where the window holds none (run).
    pub fn modal_again(&mut self) {
        if self.open && self.focus.is_none() {
            self.walk(false);
        }
    }

    /// Tab's walk (`Window::pass_focus@00a52240`): the next enabled
    /// button after the focus, or before it on shift Tab; past the last,
    /// the end window is the modal window and `set_focus` starts again
    /// from the first (the last, going back).
    fn walk(&mut self, back: bool) {
        let n = Button::ALL.len();
        let at = self
            .focus
            .and_then(|f| Button::ALL.iter().position(|&b| b == f));
        for k in 1..=n {
            let i = match (at, back) {
                (None, false) => k - 1,
                (None, true) => n - k,
                (Some(a), false) => (a + k) % n,
                (Some(a), true) => (a + n - k) % n,
            };
            if self.focusable[i] {
                self.focus = Some(Button::ALL[i]);
                return;
            }
        }
        self.focus = None;
    }

    /// The button whose arm of `EndGameWin::on_button_clicked` a key
    /// reaches, walking the focus first on Tab: Enter is Quit's and Escape
    /// Examine Map's (`EndGameWin::on_key_click@0083ac10`, from any focus,
    /// since the button declines both and they bubble), Space the focused
    /// button's (`Button::on_key_click@00525400` :11 under a modal window).
    pub fn arm(&mut self, k: EndKey) -> Option<Button> {
        if !self.open {
            return None;
        }
        match k {
            EndKey::Enter => Some(Button::Quit),
            EndKey::Escape => Some(Button::ExamineMap),
            EndKey::Space => self.focus,
            EndKey::Tab | EndKey::ShiftTab => {
                if self.focus.is_some() {
                    self.walk(k == EndKey::ShiftTab);
                }
                None
            }
            EndKey::Other => None,
        }
    }

    /// A key on the open window: the arm it reaches, pressed.
    pub fn key(&mut self, k: EndKey) -> Option<Act> {
        self.arm(k).and_then(|b| self.press(b))
    }

    /// A button pressed (`EndGameWin::on_button_clicked@0083ac70`).
    pub fn press(&mut self, b: Button) -> Option<Act> {
        if !self.open {
            return None;
        }
        let act = match b {
            Button::ExamineMap => Act::Close,
            Button::Quit => Act::Leave,
            // `focusable`'s third is View Playback's, in `ALL`'s order.
            Button::ViewPlayback if self.focusable[2] => Act::Playback,
            Button::ViewPlayback | Button::GameStats => return None,
        };
        self.open = false;
        Some(act)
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
/// `title_arma` by `exec`'s mode), `why` the game ended in its face
/// ([`reason`]), the game's time, and the four buttons, enabled as the
/// profile's `prefs` have them.
pub fn paint(
    p: &mut Painter,
    sim: &sim::Sim,
    player: sim::Player,
    size: (i32, i32),
    hover: Option<(i32, i32)>,
    prefs: u32,
    why: Option<(&crate::selection::PlateFace, &str)>,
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
    if let Some((face, line)) = why {
        reason::paint(p, (f.x, f.y), face, line);
    }
    let time = hud::clock(sim.frame);
    p.text(f.x + 134, f.y + 103, &time, s, overlay::INK);
    for (b, r) in buttons(size) {
        let enabled = b.drawn_enabled(prefs);
        let hovered = enabled && hover.is_some_and(|(hx, hy)| r.contains(hx, hy));
        let (bg, ink) = match (enabled, hovered) {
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
    use rondata::prefs::DEFAULT_PREFS;

    /// The window opens once on the game's end, and its keys and buttons
    /// act as `on_key_click` and `on_button_clicked` route them.
    #[test]
    fn the_window_opens_once_and_routes_its_keys_and_buttons() {
        let mut w = EndWin::default();
        assert!(!w.watch(false, DEFAULT_PREFS) && !w.open);
        assert!(w.watch(true, DEFAULT_PREFS) && w.open);
        assert_eq!(w.key(EndKey::Other), None, "a key acts");
        assert!(w.open);
        assert_eq!(w.press(Button::GameStats), None);
        assert!(w.open, "a button with no window of ours shut the window");
        assert_eq!(w.key(EndKey::Escape), Some(Act::Close), "Escape");
        assert!(!w.open);
        assert!(
            !w.watch(true, DEFAULT_PREFS),
            "the window opened twice on one game"
        );
        assert_eq!(w.press(Button::Quit), None, "a shut window acted");
        let mut w = EndWin::default();
        w.watch(true, DEFAULT_PREFS);
        assert_eq!(w.key(EndKey::Enter), Some(Act::Leave), "Enter");
    }

    /// What `tools/recomp/end_focus.py` printed on run1164's packet (item
    /// 5475, `docs/CLIENT_INPUT.md` §108.2): `Window::set_modal(2)` run
    /// whole on the end window, then each row's keys through
    /// `get_key_window`, `on_key` and `on_char`. One code a row: the
    /// focused button after the opening and after each key (`x` Examine
    /// Map, `s` Game Stats, `p` View Playback, `q` Quit), then `=` and the
    /// arm of `EndGameWin::on_button_clicked` reached (`0` none). The rows
    /// are [`END_FOCUS_SEQUENCES`] under each of [`END_FOCUS_ENABLED`].
    const ORIGINAL_END_FOCUS: &str = "xx=x xx=q xx=x xx=0 xxx=x xxx=x xss=s xsqq=q xsqxx=x \
        xsqxss=s xqq=q xqss=s xsxx=x xss=q xss=x \
        xx=x xx=q xx=x xx=0 xxx=x xxx=x xss=s xspp=p xspqq=q xspqxx=x xqq=q xqpp=p xsxx=x \
        xss=q xss=x \
        xx=x xx=q xx=x xx=0 xxx=x xxx=x xqq=q xqxx=x xqxqq=q xqxqxx=x xqq=q xqxx=x xqxx=x \
        xqq=q xqq=x";

    /// The run's key sequences, in its order (`end_focus.py`'s `SEQUENCES`).
    const END_FOCUS_SEQUENCES: [&str; 15] = [
        "space",
        "enter",
        "escape",
        "a",
        "f1 space",
        "a space",
        "tab space",
        "tab tab space",
        "tab tab tab space",
        "tab tab tab tab space",
        "shift_tab space",
        "shift_tab shift_tab space",
        "tab shift_tab space",
        "tab enter",
        "tab escape",
    ];

    /// The run's enabled sets (Game Stats, View Playback): `record_games`
    /// off, on, and Game Stats off under `semaphore[2] & 0x88`.
    const END_FOCUS_ENABLED: [(bool, bool); 3] = [(true, false), (true, true), (false, false)];

    fn letter(b: Option<Button>) -> char {
        match b {
            Some(Button::ExamineMap) => 'x',
            Some(Button::GameStats) => 's',
            Some(Button::ViewPlayback) => 'p',
            Some(Button::Quit) => 'q',
            None => '-',
        }
    }

    /// **The end window's focus and Space on its button** (item 5475,
    /// F38; reader C's C-8). Each of the run's 45 rows stood in ours: the
    /// focus the opening sets, the focus after each key, and the arm the
    /// key reaches. Seen red on ours as found (no focus, Space reaching no
    /// arm, Tab walking nothing): 45 of 45 rows part.
    #[test]
    fn the_focus_and_space_walk_as_the_original_s() {
        let codes: Vec<&str> = ORIGINAL_END_FOCUS.split_whitespace().collect();
        assert_eq!(codes.len(), 45, "the pin's rows");
        let mut rows = codes.iter();
        let mut parted = Vec::new();
        for (stats, playback) in END_FOCUS_ENABLED {
            for seq in END_FOCUS_SEQUENCES {
                let want = rows.next().expect("a row");
                let mut w = EndWin::default();
                w.opened([true, stats, playback, true]);
                let mut trail = String::from(letter(w.focus));
                let mut arm = None;
                for key in seq.split_whitespace() {
                    let k = match key {
                        "space" => EndKey::Space,
                        "enter" => EndKey::Enter,
                        "escape" => EndKey::Escape,
                        "tab" => EndKey::Tab,
                        "shift_tab" => EndKey::ShiftTab,
                        _ => EndKey::Other,
                    };
                    arm = w.arm(k);
                    trail.push(letter(w.focus));
                    if arm.is_some() {
                        break;
                    }
                }
                let got = format!("{trail}={}", arm.map_or('0', |b| letter(Some(b))));
                if got != *want {
                    parted.push(format!(
                        "{stats}/{playback} {seq}: ours {got}, the original's {want}"
                    ));
                }
            }
        }
        assert!(
            parted.is_empty(),
            "{} of 45 rows part: {parted:#?}",
            parted.len()
        );
    }

    /// The new profile's enabled set is the run's second, `record_games`
    /// on: Tab stops at View Playback and Space there is its press.
    /// With the bit clear it is the first: Tab skips the button.
    #[test]
    fn tab_stops_at_view_playback_as_the_profile_has_it() {
        let mut w = EndWin::default();
        assert!(w.watch(true, DEFAULT_PREFS));
        assert_eq!(w.key(EndKey::Tab), None);
        assert_eq!(w.key(EndKey::Tab), None);
        assert_eq!(w.focus, Some(Button::ViewPlayback));
        assert_eq!(w.key(EndKey::Space), Some(Act::Playback));
        assert!(!w.open, "View Playback left the window open");
        let mut w = EndWin::default();
        assert!(w.watch(true, DEFAULT_PREFS & !RECORD_GAMES));
        assert_eq!(w.press(Button::ViewPlayback), None, "a disabled button");
        assert_eq!(w.focus, Some(Button::ExamineMap));
        assert_eq!(w.key(EndKey::Tab), None);
        assert_eq!(w.focus, Some(Button::GameStats));
        assert_eq!(
            w.key(EndKey::Space),
            None,
            "Game Stats is F40's: ours has no window"
        );
        assert!(w.open);
        assert_eq!(w.key(EndKey::Tab), None);
        assert_eq!(w.focus, Some(Button::Quit));
        assert_eq!(w.key(EndKey::Space), Some(Act::Leave));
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
