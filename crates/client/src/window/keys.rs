//! **The keys** (`docs/CLIENT_INPUT.md` §70, §104, §121): who takes a key,
//! the console's line, and the game's own keymap.

use super::*;

/// `S_FEEDBACK`'s key in `Data/soundglobals.xml` ([`App::play_feedback`]).
const FEEDBACK_SOUND: &str = "FEEDBACK";

/// `S_PREF_CHANGE`'s key in `Data/soundglobals.xml` ([`App::play_pref_change`]).
const PREF_CHANGE_SOUND: &str = "PREF_CHANGE";

impl App {
    fn key(&mut self, key: &Key) {
        if self.page.is_some() {
            return self.page_key(key);
        }
        // The end window takes every key (item 5416, §81) but the console's:
        // `Window::get_key_window@00a4f5b0` asks `key_capture` ahead of
        // the modal window, and the `~` console's line is `ConsoleWin`'s
        // capture (item 5458, §98).
        let console = self.input.console && self.input.line.is_some();
        if self.end.open && console {
            // A key the capture takes clears `Window::focus` (item 5492,
            // §111).
            self.end.captured_key();
        }
        if console {
            // The game menu's focus too (item 5697, §162.2), and ctrl Q's
            // question's (item 5700, §156.6).
            self.game_menu.focus = None;
            self.question_focus = None;
        }
        // Ctrl Q's question has the keys while it is the modal window: one
        // opened over it from the console has them ahead of it (run, item
        // 5700, §156.7). Under the console a key is the console's, and the
        // game's if forwarded.
        let modal = self.modal().filter(|_| !console);
        if modal == Some(Modal::Quit) {
            return self.question_key(key);
        }
        // A declaration's question is that popup too, ahead of a line open
        // in the screen under it (item 5669, §156.2).
        if self.diplomacy.confirm.is_some() && !console {
            return self.declaration_key(key);
        }
        if modal == Some(Modal::End) {
            // Space and Tab reach the focused button (item 5475, §108),
            // each key compared whole (item 5492, §111).
            let vk = wholekey::virtual_key(key, self.bare_key).unwrap_or(0);
            let k = endwin::EndKey::of(wholekey::whole(vk, self.input.mods));
            if let Some(act) = self.end.key(k) {
                self.end_act(act);
            }
            return;
        }
        // The chat entry line (item 4250, `docs/CLIENT_INPUT.md` §12): open,
        // it takes every typed key, Return sends it and Escape closes it.
        // One with the menu or a screen over it has none (item 5712, §122.6).
        let covered = !matches!(modal, None | Some(Modal::Chat));
        if self.input.line.is_some() && !covered {
            if console {
                return self.console_key(key);
            }
            // `ChatBox::on_key_click@0093d760` compares Enter, Escape and
            // F10 whole, F10 in Escape's arm; every other key is the edit
            // box's (item 5496, §109.7). The rename popup is another window.
            if self.input.renaming.is_none() {
                let (ch, vk) = self.typed(key);
                match vk {
                    0x0d => self.input(input::Event::Enter),
                    0x1b | 0x79 => self.input(input::Event::Escape),
                    // A character's key that sends no `WM_CHAR`.
                    _ if ch == 0 && matches!(key, Key::Character(_)) => {}
                    _ => self.input.edit(ch, vk, &mut self.console_win.clipboard),
                }
                return;
            }
            let ev = match key {
                Key::Named(NamedKey::Enter) => Some(input::Event::Enter),
                Key::Named(NamedKey::Escape) => Some(input::Event::Escape),
                Key::Named(NamedKey::Backspace) => Some(input::Event::Backspace),
                Key::Named(NamedKey::Space) => Some(input::Event::Key(' ')),
                Key::Character(c) => c.chars().next().map(input::Event::Key),
                _ => None,
            };
            if let Some(ev) = ev {
                self.input(ev);
            }
            return;
        }
        self.game_key(key);
    }

    /// **`ConsoleWin::on_key_click@007d5fb0`** on the `~` console's line
    /// (item 5470, `docs/CLIENT_INPUT.md` §104): the key's character and
    /// its whole virtual key to [`console::ConsoleWin::key`], and its
    /// outcome here. Enter runs the line (`parse_cmd`, ours' words through
    /// [`input::Input::console_line`]) and opens a new empty line, the
    /// console kept; a key the window declines is ours' game key.
    fn console_key(&mut self, key: &Key) {
        let (ch, vk) = self.typed(key);
        // A character's key that sends no `WM_CHAR` (ctrl and a digit) is
        // `on_key_down`'s alone, which declines it: nothing (§104.5).
        if ch == 0 && matches!(key, Key::Character(_)) {
            return;
        }
        let mut line = self.input.line.clone().unwrap_or_default();
        match self.console_win.key(&mut line, ch, vk) {
            console::Outcome::Kept => self.input.line = Some(line),
            console::Outcome::Entered => {
                // The line as typed is still `Input::line`: Enter's event
                // runs it and shuts it, and the window opens the next.
                self.input(input::Event::Enter);
                self.input.line = Some(String::new());
                self.input.console = true;
            }
            console::Outcome::Hide => {
                self.input.hide_console();
                // `~` hides it at the key, and its `WM_CHAR` comes after, to
                // the chat box under it (run, item 5700, §156.7), if no
                // window is over that (run, item 5712, §122.6). A screen has
                // no focus then and takes none.
                let shut = self.input.chat_screen == input::ChatScreen::Shut;
                let chat = shut && self.modal() == Some(Modal::Chat);
                if vk & 0xffff == 0xc0 && chat && self.input.renaming.is_none() {
                    self.input.edit(ch, vk, &mut self.console_win.clipboard);
                }
            }
            console::Outcome::Forward => {
                // `MiscAccess::console->on_key_down`: ours' game keys, as
                // with no line open. The console is a key capture, so its
                // line stands whatever the game key did with the lines, and
                // a line the key opened stands under it (item 5495, §104.5).
                // A chat key over an open box closes it (§109.7).
                if vk & 0xffff == 0x0d && self.input.chat_again() {
                    return;
                }
                let held = self.input.line.take();
                self.input.console = false;
                self.forwarded = true;
                self.game_key(key);
                self.forwarded = false;
                if self.input.console {
                    // `Console::exec_keymap@007c2ce0`'s toggle (entry 4, alt
                    // F1): the window is up, so it hides.
                    self.input.hide_console();
                    return;
                }
                if let Some(opened) = self.input.line.take() {
                    self.input.under = Some((opened, self.input.renaming.take()));
                }
                self.input.line = held;
                self.input.console = true;
            }
        }
    }

    /// The character a key types into an entry line (0 for none), as its
    /// `WM_CHAR`, and its whole virtual key.
    fn typed(&self, key: &Key) -> (u32, i32) {
        let mods = self.input.mods;
        // `~` is shift's character on the `` ` `` key (`VK_OEM_3`), and a
        // press with no bare key beside it names the key all the same.
        let vk = match (key, self.bare_key) {
            (Key::Character(c), None) if c.as_str() == "~" => 0xc0,
            _ => wholekey::virtual_key(key, self.bare_key).unwrap_or(0),
        };
        let vk = wholekey::whole(vk, mods);
        let named = match key {
            Key::Named(NamedKey::Space) => Some(0x20),
            Key::Named(NamedKey::Enter) => Some(0x0d),
            Key::Named(NamedKey::Backspace) => Some(console::back(mods.ctrl)),
            Key::Named(NamedKey::Tab) => Some(0x09),
            Key::Named(NamedKey::Escape) => Some(0x1b),
            Key::Named(_) => Some(0),
            _ => None,
        };
        let text = match key {
            Key::Character(c) => self.bare_key.filter(|_| mods.ctrl).or(c.chars().next()),
            _ => None,
        };
        (console::char_of(named, text, mods.ctrl), vk)
    }

    /// A key of [`input::anchor_step`]'s under a formation drag (item 5505, §115.5):
    /// taken, and the drag's anchor moved. A modal window has the keys
    /// ahead of the console (`Window::get_key_window@00a4f5b0`).
    fn anchor_key(&mut self, key: &Key) -> bool {
        let vk = wholekey::virtual_key(key, self.bare_key);
        let step = vk.and_then(|vk| input::anchor_step(wholekey::whole(vk, self.input.mods)));
        let Some(step) = step else {
            return false;
        };
        if self.modal().is_some() || self.dragging_formation().is_none() {
            return false;
        }
        let from = self.under_view(|input, view| input.nudge(view, step));
        if let (Some(right), Some(from)) = (&mut self.right_down, from) {
            right.origin = from;
        }
        true
    }

    /// Whether the original's lookup finds an entry for a whole key on this
    /// selection ([`input::Input::finds`]).
    pub(crate) fn finds(&mut self, whole: i32) -> bool {
        self.under_view(|input, view| input.finds(whole, view))
    }

    /// The keys with no entry line open: the game's (`Console::on_key_down`).
    pub(crate) fn game_key(&mut self, key: &Key) {
        // A modal window has the keys ahead of the game (item 5669, §156).
        if self.modal_key(key) {
            return;
        }
        // Ahead of the keymap (`Console::on_key_down@007cc210` :89).
        if self.anchor_key(key) {
            return;
        }
        // The whole key first (item 5366, `docs/CLIENT_INPUT.md` §70): the
        // original's entries that do nothing in a retail game take their
        // key before any arm below reads the logical key without its
        // modifiers (ctrl alt P is entry 21's, not the pause).
        // The acting arms built (item 5369, §71): alt Up and alt Down step
        // the hilite index, Space and shift Space walk the message
        // window's events. A stopped viewer's Space starts it (ours).
        if let Some(vk) = wholekey::virtual_key(key, self.bare_key) {
            match wholekey::action(wholekey::whole(vk, self.input.mods)) {
                // Option −1's two (item 5472, §106): the console under
                // ours' `cheat_keys`, nothing at 0, the retail default.
                wholekey::Action::Nothing(e) if wholekey::CONSOLE.contains(&e) => {
                    if self.args.cheat_keys {
                        self.input(input::Event::Console);
                    }
                    return;
                }
                wholekey::Action::Nothing(_) => return,
                wholekey::Action::Hilite { up } => {
                    let selection = self.input.selection.clone();
                    self.input.hilite.step(&selection, up);
                    return;
                }
                wholekey::Action::Event { forward } => {
                    if !self.playing && forward {
                        self.playing = true;
                    } else {
                        self.next_event(forward);
                    }
                    return;
                }
                // The windows (item 5376, §75): ctrl alt S owes the next
                // frame's shot; alt S and alt L are the menu's SAVE GAME
                // and LOAD GAME; a screen v1 cuts takes its key and does
                // nothing.
                wholekey::Action::Screenshot => {
                    self.shot_owed = !self.shot_owed;
                    return;
                }
                wholekey::Action::Save => {
                    if let Err(e) = self.save_game() {
                        eprintln!("save: {e}");
                    }
                    return;
                }
                wholekey::Action::Load => {
                    if let Err(e) = self.load_game() {
                        eprintln!("load: {e}");
                    }
                    return;
                }
                wholekey::Action::Cut(_) => return,
                // The default arm (item 5397, §76.6): the feedback sound,
                // then `Options::exec` with option −1, which clears the
                // armed spot and placement and mints nothing.
                wholekey::Action::Default(_) => {
                    self.input.exec_no_option();
                    self.play_feedback();
                    return;
                }
                // The help keys (item 5400, §80): the default arm's
                // feedback, then `Options::exec` with option 126: its
                // common block clears the armed spot and placement, and
                // its arm sets the help's level and plays the preference
                // sound. No order.
                wholekey::Action::Help { option, object, .. } => {
                    self.input.exec_no_option();
                    self.play_feedback();
                    self.verbosity = wholekey::help_level(self.verbosity, option, object);
                    self.play_pref_change();
                    return;
                }
                // `OPTION_FORWARD2` and `OPTION_DOWN` (item 5411, §80.6):
                // the default arm's feedback, then the selection's step.
                // Ctrl Up is kind −3 (item 5427, §84.1): on a building or
                // on nothing `lookup` finds no entry, and the press does
                // nothing at all, the armed pick kept.
                wholekey::Action::Advance { back, kind } => {
                    if kind == wholekey::UNITS && !self.input.units_selected() {
                        return;
                    }
                    self.play_feedback();
                    self.input(input::Event::Advance { back });
                    return;
                }
                // The strip's three (item 5560, §124.5): alt M, R and E.
                wholekey::Action::Strip(area) => return self.toggle_strip(area),
                // `display`'s, alt I (item 5562, §124.6).
                wholekey::Action::Bar => return self.toggle_bar(),
                // The score list's ten (item 5589, §137.1).
                wholekey::Action::Stats(page) => {
                    let kept = self.input.stat_mode;
                    return self.set_stats(page.unwrap_or(kept), page.is_none());
                }
                // F12 and shift F12 (item 5620, §137.1).
                wholekey::Action::StatStep { forward } => {
                    let (page, hidden) = (self.input.stat_mode, self.input.stats_hidden);
                    let (page, hidden) = wholekey::stat_step(page, hidden, forward);
                    return self.set_stats(page, hidden);
                }
                wholekey::Action::Window => {}
            }
        }
        // The hot keys (items 4270 and 5509, `docs/CLIENT_INPUT.md` §22,
        // §116): `0`..`9` and F1..F8, plain, shift, ctrl and both.
        if self.nation_key(key) || self.hot_key(key) {
            return;
        }
        // A key the map holds no entry for is `exec_keymap(KEYMAP_NONE)`:
        // nothing (items 5526 and 5551, §121). The arms below match a named key or
        // a character, without its modifiers.
        if wholekey::virtual_key(key, self.bare_key)
            .is_some_and(|vk| !self.finds(wholekey::whole(vk, self.input.mods)))
        {
            return;
        }
        // `\` (entry 190, item 5564, §128.1), whole key and all: shift makes
        // the character `|`, and ctrl may make it a control character.
        if wholekey::virtual_key(key, self.bare_key)
            .is_some_and(|vk| wholekey::stops_spell(wholekey::whole(vk, self.input.mods)))
        {
            self.play_feedback();
            return self.input(input::Event::StopSpell);
        }
        // Insert, the ping's arm (entry 101; item 5592, §138.2).
        if wholekey::virtual_key(key, self.bare_key)
            .is_some_and(|vk| wholekey::whole(vk, self.input.mods) == wholekey::PING.1)
        {
            self.play_feedback();
            return self.input(input::Event::ArmPing);
        }
        if self.ctrl {
            // Ctrl Q is `KEYMAP_OPTION_QUIT` (106, option 88): the
            // original asks (`Popup` 4) before `issue_quit` leaves the
            // game (`Options::exec@007188c0`). Item 5298, P6.
            if let Key::Character(c) = key
                && c.eq_ignore_ascii_case("q")
            {
                return self.ask(false);
            }
        }
        // The diplomacy screen (item 5333, `docs/CLIENT_INPUT.md` §54): F9
        // is `KEYMAP_OPTION_DIPLO` (entry 100, option 163), the screen
        // opened. With it open the key gets here from the `~` console
        // alone, and the negotiation's mode binds it to nothing (`lookup`
        // answers −1 on mode 20, item 5669, §156.1).
        if matches!(key, Key::Named(NamedKey::F9)) {
            // An option's, whose common block empties the line (§155.4).
            self.input.feedback.clear();
            if !self.diplomacy.open {
                // Over four windows it does not open (item 5734, §122.6).
                if !self.full() {
                    self.diplomacy.open();
                }
            } else if self.diplomacy.whom.is_none() {
                self.diplomacy.close();
            }
            return;
        }
        // The form keys (item 5354, `docs/CLIENT_INPUT.md` §65): alt on a
        // letter, which a platform may hand over composed (alt F as `ƒ`)
        // or as a dead key (alt N); the map's key is the bare one, so the
        // layer takes it before any arm below reads the composed key. Alt Z
        // is a citizen's alarm (393, item 5506, §113.4).
        if self.input.mods.alt
            && !self.input.mods.ctrl
            && let Some(b) = self.bare_key
            && (input::form_row(b, self.input.mods.shift).is_some()
                || input::panel_alt_key(b, self.input.mods.shift))
        {
            return self.input(input::Event::Key(b));
        }
        match key {
            // The chat box, a fifth window, does not open (item 5734, §122.6):
            // one that stands took its key above.
            Key::Named(NamedKey::Enter) if self.full() => {}
            Key::Named(NamedKey::Enter) => self.input(input::Event::Enter),
            // The pause key (item 4252, `docs/CLIENT_INPUT.md` §13): an
            // order, not the viewer's Space. F3 is a hot key (§116.4).
            Key::Named(NamedKey::Pause) => self.input(input::Event::Pause),
            // Escape cancels, or opens the menu (item 4696, §40). Q quits
            // nothing: the original binds it to no quit, only to a
            // selection's entries (`OPTION_INFINITE` on a building, item
            // 4868); its quit is ctrl Q, above (item 5298, P6).
            Key::Named(NamedKey::Escape) => {
                let was = self.input.menu;
                self.input(input::Event::Escape);
                if self.input.menu && !was {
                    self.option_menu();
                }
            }
            // F10 is `KEYMAP_OPTION_MENU` (86, option 89). Ctrl F10 is
            // another entry, the objectives' (88, option 93), not built.
            Key::Named(NamedKey::F10) if !self.input.mods.ctrl => self.option_menu(),
            // F11 whole is entry 87's option 90 (item 5735, §162.5; run,
            // one key of 380).
            Key::Named(NamedKey::F11) if self.input.mods == input::Mods::default() => {
                self.input.exec_no_option();
                self.options_go();
            }
            // P is `KEYMAP_OPTION_PAUSE2` (90): option 153, the Pause key's
            // own `issue_toggle_pause`.
            Key::Character(c) if c.as_str() == "p" => self.input(input::Event::Pause),
            // PageDown and PageUp are `KEYMAP_OPTION_ZOOM_IN` (141) and
            // `_ZOOM_OUT` (142): options 148 and 149, a step of the camera.
            Key::Named(NamedKey::PageDown) => {
                playfeel::CameraFeel::zoom_lines(&mut self.camera, 1.0);
            }
            Key::Named(NamedKey::PageUp) => {
                playfeel::CameraFeel::zoom_lines(&mut self.camera, -1.0);
            }
            // Delete is the keymap's `OPTION_DISBAND` (item 4868).
            Key::Named(NamedKey::Delete) => self.input(input::Event::Key(input::DELETE)),
            // Arrow keys are driven continuously in `RedrawRequested` via `self.feel.arrows`.
            Key::Named(
                NamedKey::ArrowLeft
                | NamedKey::ArrowRight
                | NamedKey::ArrowUp
                | NamedKey::ArrowDown,
            ) => {}
            // `=` and `-` (and the keypad's `+` and `-`) are the original's
            // speed keys, `KEYMAP_OPTION_FASTER`/`_FASTER2` (93, 94) and
            // `_SLOWER`/`_SLOWER2` (91, 92): an order each (item 5299,
            // parked 5298a). The zoom keeps PageDown, PageUp and the wheel.
            Key::Character(c) if c.as_str() == "+" || c.as_str() == "=" => {
                self.input(input::Event::SpeedUp)
            }
            Key::Character(c) if c.as_str() == "-" => self.input(input::Event::SpeedDown),
            // `.`, `'` and `;` with their twins are the unit cycles
            // (items 5298 and 5324, `docs/CLIENT_INPUT.md` §49).
            Key::Character(_) if self.unit_cycle() => {}
            // `/` and `]` with their twins are the general cycles (items
            // 5332 and 5335, `docs/CLIENT_INPUT.md` §53, §55).
            Key::Character(_) if self.general_cycle() => {}
            // `,` with its twins is the military cycle (item 5338,
            // `docs/CLIENT_INPUT.md` §57).
            Key::Character(_) if self.military_cycle() => {}
            // Home is `KEYMAP_OPTION_ALL_CURRENT` (220, option 120):
            // `Options::do_all_current@00721190` selects every one of the
            // player's own on the map of a type the selection holds (item
            // 5299, parked 5298b). The camera does not move. On an empty
            // selection it selects nothing, as the original's (DECISIONS
            // 191 §4, item 5309): the city is C's, `_CYCLE_VILLAGE`.
            Key::Named(NamedKey::Home) => {
                let scene = self.world.runner.scene(Some(self.input.player));
                self.input.selection = playfeel::all_current(
                    &scene,
                    self.input.player,
                    &self.input.selection,
                    self.input.building,
                );
            }
            // The console (item 4283, `docs/CLIENT_INPUT.md` §28) on a `~`
            // with no bare key (the whole key above takes one with it):
            // only under ours' `cheat_keys` (item 5472, §106), and nothing
            // at 0, as the original's `SYSTEM_TOGGLE_DEBUG_CONSOLE`.
            Key::Character(c) if c.as_str() == "~" || c.as_str() == "`" => {
                if self.args.cheat_keys {
                    self.input(input::Event::Console)
                }
            }
            // The building cycles (item 5309, `docs/CLIENT_INPUT.md` §43):
            // `KEYMAP_OPTION_CYCLE_*` win in every selection in the panel's
            // standard mode (§41.1).
            // With a citizen's build page open, the cycles' keys are the
            // page's buildings (mode 1, item 5351, §63): `lookup` walks
            // the page's entries first.
            Key::Character(c)
                if !c
                    .chars()
                    .next()
                    .is_some_and(|k| self.input.page_key(k).is_some())
                    && self.cycle(c.as_str()) => {}
            // With ctrl held, the bare key (item 5347): a ctrl `_UPGRADE`
            // research entry is ctrl on the plain letter's key, and a
            // platform may hand ctrl G over as a control character.
            Key::Character(c) => {
                let k = match self.bare_key {
                    Some(b) if self.input.mods.ctrl => Some(b),
                    _ => c.chars().next(),
                };
                if let Some(k) = k {
                    self.input(input::Event::Key(k));
                }
            }
            _ => {}
        }
    }

    /// **`SoundGlobal::play(S_FEEDBACK)`** (item 5397, §76.6): the
    /// global sound 0x25, which `soundglobals.xml` keys by the name the
    /// executable gives that slot, `FEEDBACK`
    /// (`dynamic_initializer_for_'sound_global_cat_names'@00410fc0`).
    pub(super) fn play_feedback(&mut self) {
        #[cfg(test)]
        {
            self.feedback += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(FEEDBACK_SOUND);
        }
    }

    /// **`Options::exec@007188c0`'s options 123, 124 and 135 to 144**
    /// (items 5589 and 5620, `docs/CLIENT_INPUT.md` §137.1), `exec_keymap`'s
    /// feedback first: the score list on `page`, shown or hidden, and
    /// `S_PREF_CHANGE`. The common block clears the armed spot and
    /// placement. No order is minted.
    fn set_stats(&mut self, page: u32, hidden: bool) {
        self.play_feedback();
        self.input.exec_no_option();
        self.input.stat_mode = page;
        self.input.stats_hidden = hidden;
        self.play_pref_change();
    }

    /// **`SoundGlobal::play(S_PREF_CHANGE)`** (item 5400, §80): the global
    /// sound 0x60, `PREF_CHANGE` by the same table.
    fn play_pref_change(&mut self) {
        #[cfg(test)]
        {
            self.pref_changes += 1;
        }
        if let Some(a) = &mut self.audio {
            a.play_key(PREF_CHANGE_SOUND);
        }
    }

    /// **`MessageWin::next_event@007e9190`** (entries 108 and 109, item
    /// 5369, §71): the events the sim told this console, walked; the
    /// camera on the place found (ours: put there, not panned).
    fn next_event(&mut self, forward: bool) {
        let alerts = self.world.runner.sim().observe_alerts(0);
        let events = event_walk::events(&alerts, self.input.player);
        let told = alerts.iter().filter(|a| a.tells(self.input.player)).count();
        self.events.sync(told);
        if let Some((x, y)) = self.events.step(&events, forward) {
            self.camera.loc_x = x as f32;
            self.camera.loc_y = y as f32;
            if let Some(ext) = self.map_extent() {
                playfeel::CameraFeel::clamp_to_map(&mut self.camera, ext);
            }
        }
    }

    /// The map's key for a bare virtual key with the held modifiers:
    /// `0x10000` shift, `0x20000` ctrl, `0x40000` alt, as `KeyMap::lookup`
    /// matches the whole key.
    pub(super) fn map_key(&self, vk: i32) -> i32 {
        wholekey::whole(vk, self.input.mods)
    }

    /// A key went down or up (item 5292: the window's and the driver's
    /// one path).
    pub(crate) fn on_key(&mut self, key: &Key, down: bool) {
        // A held arrow pans; the console, the chat line and the page take
        // its press, never its release (`docs/PLAY.md` P5): an arrow let go
        // under them stops.
        let arrow = match key {
            Key::Named(NamedKey::ArrowLeft) => Some(&mut self.feel.arrows.left),
            Key::Named(NamedKey::ArrowRight) => Some(&mut self.feel.arrows.right),
            Key::Named(NamedKey::ArrowUp) => Some(&mut self.feel.arrows.up),
            Key::Named(NamedKey::ArrowDown) => Some(&mut self.feel.arrows.down),
            _ => None,
        };
        if let Some(held) = arrow
            && (!down || (self.page.is_none() && self.input.line.is_none()))
        {
            *held = down;
        }
        if down {
            let stood = self.modal_before();
            self.key(key);
            self.modal_opened(stood);
        }
    }

    /// A keypad digit went down or up: 4, 6, 8 and 2 are held as the
    /// arrows are (`Camera::check_scroll@008440f0` reads `keystate[0x64]`,
    /// `[0x66]`, `[0x68]` and `[0x62]` beside them; item 5384), under the
    /// arrows' own rule of who takes a press. The key's state, not its
    /// message: that is the digit's ([`wholekey::folded`]).
    pub(super) fn hold_pad(&mut self, digit: u8, down: bool) {
        let held = match digit {
            4 => &mut self.feel.keypad.left,
            6 => &mut self.feel.keypad.right,
            8 => &mut self.feel.keypad.up,
            2 => &mut self.feel.keypad.down,
            _ => return,
        };
        if !down || (self.page.is_none() && self.input.line.is_none()) {
            *held = down;
        }
    }
}
