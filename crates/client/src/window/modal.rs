//! **The windows that open over a game** (`docs/CLIENT_INPUT.md` §115.8):
//! the end window, the menu, ctrl Q's question, the chat box and the
//! diplomacy screen, which of them has the mouse and the keys, and what a
//! press on each does.

use super::*;

/// **`Window::modal`** (item 5517, §115.8): the windows ours opens over a
/// game that end their opening in `Window::set_modal@00a55460`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Modal {
    /// `EndGameWin::exec` (§81).
    End,
    /// `MainMenuBase::exec@0059ac80` (§77.9).
    Menu,
    /// Ctrl Q's question, `Popup` 4 (`BasePop::exec`, §85).
    Quit,
    /// `ChatBox::exec` (§77.8); never ours' `~` line, `ConsoleWin`'s,
    /// which is a key capture alone (item 5445).
    Chat,
    /// `IFaceDiploBase::update_visibility@00801d00` (§77.8).
    Diplomacy,
    /// `OptionsWin::exec@0082a6e0` (item 5735, §162.5).
    Options,
    /// `IFaceTipWin::exec@008281b0` (item 5736, §162.5).
    Tips,
}

/// **A mouse button on a window's own buttons** (items 5497, 5713 and
/// 5734, §117.4, §162.5; run): `Window::internal_capture` is one field,
/// whichever button's press took it. A press holds what is under it, the
/// window itself off its buttons, unless a hold stands, which is given the
/// press and stays. Any button's release ends the hold, and the left one's,
/// over the button that holds, is its click, which is answered. `over` is
/// the window's button under the pointer.
fn clicked<T: Copy + PartialEq>(
    held: &mut Option<Option<T>>,
    over: Option<T>,
    left: bool,
    down: bool,
) -> Option<T> {
    if down {
        held.get_or_insert(over);
        return None;
    }
    let was = held.take();
    over.filter(|_| left && was == Some(over))
}

/// A question's two buttons, `Popup`'s, and so its answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Yes,
    No,
}

/// **A whole key on a question**, whichever `popup_id` it is (items 5669
/// and 5700, `docs/CLIENT_INPUT.md` §156.2, §156.6; run), and the answer it
/// gives: Enter and shift Enter are the yes and Escape the no from any
/// focus (`Popup::on_key_click@007c1960`, `Window::key_click_event
/// @00a509d0`), Space the focused button, and Tab and shift Tab walk the
/// two. With no focus Space and Tab do nothing. Every other key is taken.
fn popup_key(whole: i32, focus: &mut Option<Answer>) -> Option<Answer> {
    match whole {
        0x0d | 0x1000d => Some(Answer::Yes),
        0x1b => Some(Answer::No),
        0x20 => *focus,
        0x09 | 0x10009 => {
            *focus = focus.map(|at| match at {
                Answer::Yes => Answer::No,
                Answer::No => Answer::Yes,
            });
            None
        }
        _ => None,
    }
}

impl App {
    /// **The end window opened** (item 5416, §81): `process_end_game`
    /// hides the game menu and the other windows, and `EndGameWin::exec`
    /// releases every modal window before its own: the chat line, the
    /// rename box, the diplomacy screen and ctrl Q's question. The chat
    /// line's release sends what it holds unless the last line closed with
    /// Escape (item 5480, §109.5, F41: [`input::Input::release`]), issued
    /// as the diplomacy screen's orders are. The `~` console's line stays
    /// (item 5458, §98): it is `ConsoleWin`, a key capture and never
    /// modal, and nothing on the end window's path writes
    /// `Window::key_capture`.
    ///
    /// **Ctrl Q's question, unanswered, is answered yes** (item 5575,
    /// §129.3): `Popup::on_modal_end@007c13f0`'s case 4 closes alone only
    /// under `result` < 0, which Escape writes, and else calls
    /// `issue_quit`, which leaves a solo game at once. So the game goes for
    /// the page, as [`Self::question_key`]'s Enter does.
    ///
    /// **So is a declaration's** (item 5667, §154): cases 0 and 1 issue
    /// `declare`, ahead of the other windows' releases, as
    /// `process_end_game` hides the popup ahead of `EndGameWin::exec`. No
    /// turn takes it, the game being decided (§129.1). And a resignation's,
    /// case 3 of the same function (§154.1; item 5697).
    pub(crate) fn end_opened(&mut self) {
        // Over whatever stood: the last opened.
        self.opened_last(Modal::End);
        let frame = self.world.runner.frame() as i32;
        let (sim, me) = (self.world.runner.sim(), self.input.player);
        // `exec`'s six fields, which the window holds until it opens again.
        self.end.reason = Some(endwin::reason::Reason::of(sim, me));
        if let Some(order) = self.diplomacy.answer(sim, me, frame, true) {
            self.issue_minted(order);
        }
        self.input.menu = false;
        self.options.open = false;
        self.tips.open = false;
        let unanswered = std::mem::take(&mut self.input.quitting);
        self.modal_holds_mouse();
        let viewer = Some(self.input.player);
        let (scene, terrain) = (self.world.runner.scene(viewer), self.world.runner.terrain());
        let view = input::View {
            matrix: self.camera.to_screen_matrix(),
            screen: pinned_screen(),
            size: self.size(),
            scene: &scene,
            terrain: &terrain,
            sim: Some(self.world.runner.sim()),
            cells: &[],
            bar: false,
        };
        // A diplomacy screen's own line is dropped: the screens'
        // `on_modal_end` is the empty function, `ChatBox`'s alone sends
        // (run, item 5552, §122.1).
        let on_a_screen = self.diplomacy.chat_screen() != input::ChatScreen::Shut;
        self.input.chat_screen = input::ChatScreen::Shut;
        let sent = self.input.release(frame, &view);
        if let Some(order) = sent.filter(|_| !on_a_screen) {
            self.issue_minted(order);
        }
        self.diplomacy.close();
        if unanswered {
            self.question_yes();
        }
        self.sync_windows();
    }

    /// The question answered yes. Ctrl Q's: the game is left for the page,
    /// and an end window under the question goes with it. The
    /// resignation's: the order of the leader ordered for
    /// (`CommandManager::issue_resign@00941170`), and the game goes on to
    /// its end (item 5697, §162).
    fn question_yes(&mut self) {
        self.input.quitting = false;
        if std::mem::take(&mut self.resigning) {
            let play = i32::from(self.input.play);
            let frame = self.world.runner.frame() as i32;
            let cmds = vec![rondata::commands::Command::Resign { play }];
            return self.issue_minted((frame, play, cmds));
        }
        self.end.open = false;
        self.return_to_lobby();
    }

    /// **`Options::exec@007188c0`'s `OPTION_MENU`** (:312 to :323; item
    /// 5497, §117.2): `EndGameWin::exec` once the game is decided or the
    /// console's leader has the defeated bit, else the game menu. `exec`'s
    /// first test is `Window::modal == &end_game_win`, then out (item 5526,
    /// §119.1): the window open with nothing over it is left as it stands. A
    /// chat box, the diplomacy screen or ctrl Q's question opened over it
    /// from the `~` console is `modal` in its place, and `exec` runs again.
    pub(crate) fn option_menu(&mut self) {
        let defeated = &self.world.runner.sim().leaders.defeated;
        let beaten = defeated.get(usize::from(self.input.player));
        if self.decided() || beaten.copied().unwrap_or(false) {
            self.input.menu = false;
            if self.modal() != Some(Modal::End) {
                self.end.exec(self.input.prefs.prefs);
                self.end_opened();
            }
            return;
        }
        self.menu_go();
    }

    /// **`MainMenu::go@00599e20`**: the game menu laid for the game's state
    /// and opened (item 5713, §162.6), or nothing over four windows
    /// ([`Self::full`]).
    pub(crate) fn menu_go(&mut self) {
        if self.full() {
            return;
        }
        self.read_reveal();
        self.game_menu.open(gamemenu::State {
            playback: self.playing_back(),
            reveal: self.world.fog.is_none(),
            over: self.decided() || self.input.out,
        });
        self.input.menu = true;
        self.opened_last(Modal::Menu);
    }

    /// **Why the game ended**, the open end window's line (item 5679,
    /// §161): `get_type_string` on the fields its `exec` left.
    pub(crate) fn end_line(&self) -> Option<&str> {
        let reason = self.end.reason.filter(|_| self.end.open)?;
        let table = endwin::reason::Table::of(self.world.runner.sim());
        reason.line(table, &self.end_words)
    }

    /// What the end window's button or key asks: Examine Map shuts it,
    /// Quit leaves the game for the page, and View Playback plays the game
    /// just played (item 5524). A game ours has no file of keeps the window,
    /// and says why.
    pub(crate) fn end_act(&mut self, act: endwin::Act) {
        match act {
            endwin::Act::Close => {}
            endwin::Act::Leave => self.return_to_lobby(),
            endwin::Act::Playback => {
                if let Err(e) = self.view_playback() {
                    eprintln!("view playback: {e}");
                    self.end.open = true;
                }
            }
        }
    }

    /// A mouse button on the open end window ([`clicked`]).
    pub(super) fn end_mouse(&mut self, left: bool, down: bool, at: (i32, i32)) {
        let over = self.size().and_then(|size| endwin::hit(size, at.0, at.1));
        if let Some(b) = clicked(&mut self.end.held, over, left, down)
            && let Some(act) = self.end.press(b)
        {
            self.end_act(act);
        }
    }

    /// A mouse button on the open game menu ([`clicked`]; item 5713,
    /// §162.5, run): the item acts as the left button lets go over it. The
    /// pointer moves no focus.
    pub(super) fn menu_mouse(&mut self, left: bool, down: bool, at: (i32, i32)) {
        let over = self.size().and_then(|size| self.game_menu.hit(size, at));
        if let Some(item) = clicked(&mut self.game_menu.held, over, left, down) {
            self.menu_item(item);
        }
    }

    /// The question asked ([`Self::ask`]) takes every key while it is the
    /// modal window ([`popup_key`]; item 5700, §156.6). Its yes takes an end
    /// window under it with the game. Its no gives the window under it its
    /// focus back ([`Self::modal_opened`]).
    pub(super) fn question_key(&mut self, key: &Key) {
        let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
        let whole = wholekey::whole(vk, self.input.mods);
        match popup_key(whole, &mut self.question_focus) {
            Some(Answer::Yes) => self.question_yes(),
            Some(Answer::No) => (self.input.quitting, self.resigning) = (false, false),
            None => {}
        }
    }

    /// **A key under a declaration's question** (item 5669, §156.2; run):
    /// [`popup_key`]'s, its focus [`diplomacy::Diplomacy::on_no`].
    pub(super) fn declaration_key(&mut self, key: &Key) {
        let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
        let on = if self.diplomacy.on_no {
            Answer::No
        } else {
            Answer::Yes
        };
        let mut focus = Some(on);
        let answer = popup_key(wholekey::whole(vk, self.input.mods), &mut focus);
        self.diplomacy.on_no = focus == Some(Answer::No);
        let Some(answer) = answer else {
            return;
        };
        let yes = answer == Answer::Yes;
        let frame = self.world.runner.frame() as i32;
        let (sim, me) = (self.world.runner.sim(), self.input.player);
        if let Some(order) = self.diplomacy.answer(sim, me, frame, yes) {
            self.issue_minted(order);
        }
    }

    /// **A key under a diplomacy screen or the game menu** (item 5669,
    /// §156.1; run), whether one of the two took it: each takes every key,
    /// compared whole, and acts on a few. A key the `~` console forwards is
    /// the game's ([`Self::modal_with_keys`]).
    pub(super) fn modal_key(&mut self, key: &Key) -> bool {
        let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
        let whole = wholekey::whole(vk, self.input.mods);
        match self.modal_with_keys() {
            // `MainMenuBase::on_key_click@0059a670` and its button's (item
            // 5697, §162.2): Escape and F10 close it, Enter and Space press
            // the focused row, and Enter with no focus closes it alone.
            Some(Modal::Menu) => match whole {
                0x1b | 0x79 => self.input.menu = false,
                0x09 | 0x28 => self.game_menu.walk(false),
                0x10009 | 0x26 => self.game_menu.walk(true),
                0x0d | 0x20 => match self.game_menu.focused() {
                    Some(item) => self.menu_item(item),
                    None if whole == 0x0d => self.input.menu = false,
                    None => {}
                },
                _ => {}
            },
            // `IFaceDiploBase::on_key_click@008017f0`.
            Some(Modal::Diplomacy) => match whole {
                0x1b => self.diplomacy.close(),
                // F9 is bound in the overview's mode alone.
                0x78 if self.diplomacy.whom.is_none() => self.diplomacy.close(),
                0x13 | 0x50 => self.input(input::Event::Pause),
                // Ours: the screen's own chat box is a line Enter opens.
                0x0d => self.input(input::Event::Enter),
                _ => {
                    self.nation_key(key);
                }
            },
            // `OptionsWin::on_key_click@0082a1a0` (read), each whole.
            Some(Modal::Options) => match whole {
                0x0d => self.options_button(optionswin::Button::Ok),
                0x1b => self.options_button(optionswin::Button::Cancel),
                _ => {}
            },
            // `IFaceTipWin::on_key_click@008284d0` and the focus's own
            // (items 5736 and 5765, §162.5; run): Enter and Escape are
            // Close wherever the focus stands, Tab walks it, Space presses
            // what it stands on.
            Some(Modal::Tips) => match whole {
                0x0d | 0x1b => self.tips.press(tipwin::Spot::Close),
                0x09 => self.tips.walk(false),
                0x10009 => self.tips.walk(true),
                0x20 => self.tips.press(self.tips.focus),
                _ => {}
            },
            _ => return false,
        }
        true
    }

    /// **`IFaceTipWin::exec`** (item 5736, §162.5): a solo game's start's,
    /// or the menu's Show Tips'.
    pub(crate) fn tips_go(&mut self) {
        if self.full() || self.tips.open {
            return;
        }
        self.tips.exec(&self.args.install);
        self.opened_last(Modal::Tips);
    }

    /// A mouse button on the open tips' window ([`clicked`]).
    pub(super) fn tips_mouse(&mut self, left: bool, down: bool, at: (i32, i32)) {
        let over = self.size().and_then(|size| self.tips.hit(size, at));
        if let Some(spot) = clicked(&mut self.tips.held, over, left, down) {
            self.tips.press(spot);
        }
    }

    /// **`OptionsWin::exec@0082a6e0`** (item 5735, §162.5): F11's or the
    /// menu's Options. The next loop opens it ahead of its frame (run), so
    /// here it opens at once and no frame runs between; over four windows
    /// it does not open ([`Self::full`]).
    pub(crate) fn options_go(&mut self) {
        if self.full() || self.options.open {
            return;
        }
        self.with_options(|w, game| w.exec(game));
        self.opened_last(Modal::Options);
    }

    /// The window beside the running game's words it reads and writes. A
    /// playback's speed is the watcher's.
    fn with_options<T>(
        &mut self,
        act: impl FnOnce(&mut optionswin::OptionsWin, &mut optionswin::Game) -> T,
    ) -> T {
        let speed = if self.playing_back() {
            self.playback_speed
        } else {
            self.world.speed
        };
        let mut game = optionswin::Game {
            speed: i32::from(speed),
            difficulty: self.world.runner.sim().ai.lobby.difficulty,
            who: i32::from(self.input.player),
            prefs: &mut self.input.prefs,
            verbosity: &mut self.verbosity,
        };
        act(&mut self.options, &mut game)
    }

    /// **OK, Cancel or Reset Defaults** (`on_button_clicked@0082a250`): the
    /// first two shut the window, the first after its save (run). The
    /// orders go in one package in the order `do_save` makes them. A
    /// playback plays its file's packages alone: there the speed is the
    /// watcher's, set at once, and the leader's options reach nothing.
    fn options_button(&mut self, button: optionswin::Button) {
        let cmds = match button {
            optionswin::Button::Ok => self.with_options(|w, game| w.save(game)),
            optionswin::Button::Reset => self.with_options(|w, game| w.reset(game)),
            optionswin::Button::Cancel => Vec::new(),
        };
        if button != optionswin::Button::Reset {
            (self.options.open, self.options.held) = (false, None);
        }
        if cmds.is_empty() {
            return;
        }
        if self.playing_back() {
            return self.take_watch_speed(&cmds);
        }
        self.take_speed(&cmds);
        let (frame, play) = (self.world.runner.frame() as i32, self.input.play);
        self.issue_minted((frame, i32::from(play), cmds));
    }

    /// A mouse button on the open Options window: a slider takes the left
    /// press and follows it, and the rest act as it lets go over them
    /// ([`clicked`]).
    pub(super) fn options_mouse(&mut self, left: bool, down: bool, at: (i32, i32)) {
        use optionswin::Spot;
        let Some(size) = self.size() else {
            return;
        };
        let over = self.options.hit(size, at);
        let hit = clicked(&mut self.options.held, over, left, down);
        if down && left {
            self.options.slide(size, at.0);
        }
        match hit {
            Some(Spot::Button(b)) => self.options_button(b),
            Some(Spot::Tab(tab)) => {
                if !self.options.turn(tab) {
                    println!("OPTIONS tab {tab:?}: not built");
                }
            }
            Some(Spot::Control(n)) if self.options.controls[n].kind == optionswin::Kind::Check => {
                self.options.check(n);
            }
            _ => {}
        }
    }

    /// **A press on the diplomacy screen** (item 5333, `docs/CLIENT_INPUT.md`
    /// §54): the line under `(x, y)` of the panel drawn, and its button's
    /// act, with the press's shift and alt; nothing off the panel or with
    /// the screen shut. In ours it acts at the press.
    pub(super) fn diplomacy_press(&mut self, at: (i32, i32)) {
        if !self.diplomacy.open {
            return;
        }
        let Some(size) = self.size() else {
            return;
        };
        let me = self.input.player;
        let frame = self.world.runner.frame() as i32;
        let sim = self.world.runner.sim();
        let drawn = self.diplomacy.drawn(sim, me, &diplomacy::name);
        let labels: Vec<String> = drawn.iter().map(|(l, _)| l.clone()).collect();
        let Some(row) = overlay::line_at(&labels, DIPLOMACY_SCALE, diplomacy::origin(size), at)
        else {
            return;
        };
        let mods = diplomacy::Mods {
            shift: self.input.mods.shift,
            alt: self.input.mods.alt,
        };
        let order = drawn[row]
            .1
            .and_then(|act| self.diplomacy.act(sim, me, frame, act, mods));
        if let Some(order) = order {
            self.issue_minted(order);
        }
    }

    /// The diplomacy screen's lines as drawn, empty while it is shut.
    pub(crate) fn diplomacy_lines(&self) -> Vec<String> {
        let sim = self.world.runner.sim();
        self.diplomacy
            .drawn(sim, self.input.player, &diplomacy::name)
            .into_iter()
            .map(|(l, _)| l)
            .collect()
    }

    /// **`Window::modal`**: the modal window over the game, the last
    /// opened, which every press, release, move and notch is given ahead
    /// of the holders and the hit test (`get_mouse_window@00a4ede0`; item
    /// 5517, §115.8).
    ///
    /// **The windows stand in the order they opened** (item 5712, §122.6;
    /// run, every pair of the five the `~` console can open over one
    /// another): [`App::windows`], and over them one opened since it was
    /// last brought up to date.
    pub(crate) fn modal(&self) -> Option<Modal> {
        let mut since = Self::WINDOWS.into_iter();
        since
            .find(|&m| self.stands(m) && !self.windows.contains(&m))
            .or_else(|| {
                let mut last = self.windows.iter().rev().copied();
                last.find(|&m| self.stands(m))
            })
    }

    /// The windows, the topmost first of two that opened at one key.
    const WINDOWS: [Modal; 7] = [
        Modal::End,
        Modal::Tips,
        Modal::Options,
        Modal::Menu,
        Modal::Chat,
        Modal::Diplomacy,
        Modal::Quit,
    ];

    /// [`App::windows`] brought up to date: those shut are dropped, so one
    /// that opens again is the last, and those opened since go over the rest.
    fn sync_windows(&mut self) {
        let mut windows = std::mem::take(&mut self.windows);
        windows.retain(|&m| self.stands(m));
        for m in Self::WINDOWS.into_iter().rev() {
            if self.stands(m) && !windows.contains(&m) {
                windows.push(m);
            }
        }
        self.windows = windows;
    }

    /// The modal window ahead of a key or a press, for
    /// [`Self::modal_opened`] after it: one that opened since the last is
    /// under what this one opens.
    pub(super) fn modal_before(&mut self) -> Option<Modal> {
        self.sync_windows();
        self.modal()
    }

    /// A window opened, or opened again where it stood under another: over
    /// every one that stands.
    fn opened_last(&mut self, window: Modal) {
        self.sync_windows();
        self.windows.retain(|&m| m != window);
        self.windows.push(window);
    }

    /// **Whether the stack holds its four** (item 5734, §122.6; run):
    /// `Window::set_modal@00a55460` :29 then refuses the next, one that
    /// stands already too, and it opens nothing. A declaration's question,
    /// the one `Popup`, is a window of the four.
    pub(super) fn full(&self) -> bool {
        let stand = Self::WINDOWS.into_iter().filter(|&m| self.stands(m));
        stand.count() + usize::from(self.diplomacy.confirm.is_some()) >= 4
    }

    /// Whether a window is open, modal or under another.
    fn stands(&self, window: Modal) -> bool {
        match window {
            Modal::End => self.end.open,
            Modal::Menu => self.input.menu,
            Modal::Quit => self.input.quitting,
            Modal::Chat => {
                self.input.under.is_some() || (self.input.line.is_some() && !self.input.console)
            }
            Modal::Diplomacy => self.diplomacy.open,
            Modal::Options => self.options.open,
            Modal::Tips => self.tips.open,
        }
    }

    /// A question asked, or asked again: over every window that stands
    /// (item 5684, §81.6), the menu too (item 5712): its own Quit Game and
    /// Resign Game shut it ahead of the asking ([`Self::menu_item`]). The
    /// one `Popup` is ctrl Q's and the menu's Quit Game's, or `resigning`,
    /// its Resign Game's (item 5697, §162). Over four it is not asked
    /// ([`Self::full`]).
    pub(super) fn ask(&mut self, resigning: bool) {
        if self.full() {
            return;
        }
        self.input.quitting = true;
        self.resigning = resigning;
        // `Window::set_modal`'s `set_focus`, the first button's.
        self.question_focus = Some(Answer::Yes);
        self.opened_last(Modal::Quit);
    }

    /// **Whether a modal window stops the game's steps** (item 5575,
    /// §129.1): `Game::loop@00591570` :34 to :41 steps nothing in a solo
    /// game while `Window::modal` is set, but in `Options::mode`'s two
    /// diplomacy modes. The mode is asked, not which window is modal, so a
    /// screen that is up plays on whatever stands over it.
    pub(crate) fn window_stops(&self) -> bool {
        self.modal().is_some() && !self.diplomacy.open
    }

    /// The modal window that has the keys: [`Self::modal`], and none for a
    /// key the `~` console hands to the game. `Window::get_key_window
    /// @00a4f5b0` asks the key capture ahead of the modal window, and
    /// `Console::on_key_down@007cc210` asks for no modal window (run, item
    /// 5552, §122.3).
    pub(crate) fn modal_with_keys(&self) -> Option<Modal> {
        self.modal().filter(|_| !self.forwarded)
    }

    /// **A modal window opened since `stood`** (items 5505 and 5517): each
    /// ends its opening with `set_modal`, which drops the mouse's holders
    /// and leaves `dragging`; the menu's alone writes `moving_cam` 0 first
    /// (`MainMenuBase::exec@0059ac80` :24-26, a reading; the diplomacy
    /// screen's and the chat box's leave it, §115.4, §115.8). The middle
    /// button's pan is ours, and stops.
    ///
    /// **Or modal again, as the one over it shut** (items 5700 and 5712,
    /// §156.7, §122.6; run): `Window::release_modal@00a552c0` ends in
    /// `set_focus` on it, its first button's: the question's yes, the
    /// menu's Return to Game, the end window's Examine Map.
    pub(super) fn modal_opened(&mut self, stood: Option<Modal>) {
        self.sync_windows();
        let now = self.modal();
        if now.is_none() || now == stood {
            return;
        }
        match now {
            Some(Modal::Quit) => self.question_focus = Some(Answer::Yes),
            Some(Modal::Menu) => {
                self.game_menu.focus = Some(0);
                self.minimap_held = false;
            }
            Some(Modal::End) => self.end.modal_again(),
            _ => {}
        }
        self.modal_holds_mouse();
        self.feel.middle_drag = None;
    }

    /// **An item of the game menu pressed** (item 5697, §162): the menu
    /// closes, then the item acts (`MainMenu::on_modal_end@0059a1a0`).
    /// Game Stats opens a window ours has not built, and says so.
    fn menu_item(&mut self, item: gamemenu::Item) {
        use gamemenu::Item;
        #[cfg(test)]
        self.menu_pressed.push(item);
        self.input.menu = false;
        match item {
            Item::Return => {}
            Item::Options => self.options_go(),
            Item::Tips => self.tips_go(),
            Item::Stats => {
                println!("MENU item {}: its window is not built", item.id());
            }
            Item::Save => {
                if let Err(e) = self.save_game() {
                    eprintln!("save: {e}");
                }
            }
            Item::Load => {
                if let Err(e) = self.load_game() {
                    eprintln!("load: {e}");
                }
            }
            Item::Resign => self.ask(true),
            Item::Quit => self.ask(false),
        }
    }

    /// A modal window opened over ours ([`Modal`]):
    /// `Window::set_modal@00a55460` :47-49 drops any other holder, and
    /// the modal window's own presses and releases write
    /// `internal_capture` (§107.1 row 10, a reading). The end window's held
    /// button is such a holder, and a question over it drops it (item 5684,
    /// §81.6, run); the menu's held item is another.
    fn modal_holds_mouse(&mut self) {
        self.mouse_capture = None;
        self.internal_capture = None;
        self.input.pressed = None;
        self.end.held = None;
        self.game_menu.held = None;
        self.options.held = None;
        self.tips.held = None;
    }
}
