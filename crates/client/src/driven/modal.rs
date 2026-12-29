//! **A solo game under a modal window** (item 5575, `docs/CLIENT_INPUT.md`
//! §129): which windows stop the clock, what a window's close owes, and
//! whose lines write the chat box's result.
use super::*;

/// The harness game under `--cheat-keys`, a second in, no frame owed.
fn game() -> Option<Driver> {
    let mut d = Driver::game_with(&["--cheat-keys"])?;
    d.tick(0);
    frames_in(&mut d, 1_000);
    Some(d)
}

fn frame(d: &Driver) -> i64 {
    d.app.world.runner.frame()
}

/// The frames `ms` of presents 10 ms apart step.
fn frames_in(d: &mut Driver, ms: u64) -> i64 {
    let (from, at) = (frame(d), d.app.bare.map_or(0, |b| b.ms));
    for k in 1..=ms / 10 {
        d.tick(at + 10 * k);
    }
    frame(d) - from
}

/// A city of the console's own selected, and its rename asked.
fn rename(d: &mut Driver) {
    let scene = d.app.world.runner.scene(Some(d.app.input.player));
    let city = scene
        .buildings
        .iter()
        .find(|b| b.owner == d.app.input.player && b.active && b.in_city)
        .expect("the harness game has a city")
        .id;
    d.app.input.selection = vec![city];
    d.app.input.building = true;
    d.app.input(input::Event::Rename);
    assert!(d.app.input.renaming.is_some(), "no rename box");
}

/// **A modal window stops a solo game's clock; the two diplomacy screens do
/// not** (§129.1). `Game::loop@00591570` :34 to :41 steps nothing with
/// `Window::modal` set, but in the options' two diplomacy modes: the rows
/// are `pass-1234/reader-d/loop_modal.py`'s on run1164's packet. A line in
/// a screen is the screen's own box, so the mode stands; the `~` console is
/// a key capture and no modal window. **Red first**: the first five rows
/// stepped 15 frames each.
#[test]
fn a_modal_window_stops_a_solo_game_and_a_diplomacy_screen_does_not() {
    let rows: [(&str, bool); 11] = [
        ("the menu", false),
        ("the chat line", false),
        ("the question", false),
        ("the rename box", false),
        ("the end window", false),
        ("the overview", true),
        ("the negotiation", true),
        ("a line in the overview", true),
        ("a line in the negotiation", true),
        ("the console", true),
        ("none", true),
    ];
    let mut parted = Vec::new();
    for (window, plays) in rows {
        let Some(mut d) = game() else {
            return;
        };
        d.app.input.selection.clear();
        match window {
            "the menu" => d.key(named(NamedKey::F10)),
            "the chat line" => d.key(named(NamedKey::Enter)),
            "the question" => d.ctrl_q(),
            "the rename box" => rename(&mut d),
            "the end window" => d.app.world.runner.sim_mut_for_a_test().resign(0),
            "the overview" => d.key(named(NamedKey::F9)),
            "the negotiation" => d.app.diplomacy.negotiate(1),
            "a line in the overview" => {
                d.key(named(NamedKey::F9));
                d.key(named(NamedKey::Enter));
            }
            "a line in the negotiation" => {
                d.app.diplomacy.negotiate(1);
                d.key(named(NamedKey::Enter));
            }
            "the console" => d.key(ch("~")),
            _ => {}
        }
        if window == "the end window" {
            // The present that sees the game over opens it.
            d.tick(1_001);
            assert!(d.app.end.open);
        }
        let modal = d.app.modal().is_some();
        assert_eq!(modal, !matches!(window, "the console" | "none"), "{window}");
        let stepped = frames_in(&mut d, 1_000);
        // A second at Normal is 14 or 15 frames of 67 ms.
        if (stepped > 0) != plays || plays && !(14..=15).contains(&stepped) {
            parted.push(format!("{window}: {stepped} frames"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {} rows part: {parted:#?}",
        parted.len(),
        rows.len()
    );
}

/// **What a window's close owes** (§129.2, a reading): nothing on a
/// window's path writes `TurnControl::frame_base_time`, so
/// `check_new_frame_solo@00956320` finds the frames of a short window due
/// and steps them, and past `target_frame_time + 2000` rebases and owes
/// none. A pause owes none however short (`process_pause@00956990`).
#[test]
fn a_short_window_s_frames_are_stepped_at_its_close_and_a_long_one_s_are_not() {
    for (open, key, owed) in [
        (1_000, NamedKey::F10, 15..=17),
        (5_000, NamedKey::F10, 0..=2),
        (1_000, NamedKey::Pause, 0..=2),
    ] {
        let Some(mut d) = game() else {
            return;
        };
        d.app.input.selection.clear();
        d.key(named(key));
        assert!(d.app.input.menu || d.app.input.paused, "{key:?}");
        assert_eq!(frames_in(&mut d, open), 0, "{key:?} for {open} ms");
        let shut = if key == NamedKey::F10 {
            NamedKey::Escape
        } else {
            key
        };
        d.key(named(shut));
        assert!(!d.app.input.menu && !d.app.input.paused, "{key:?}");
        // The window's second and these 100 ms are 16.4 frames of 67 ms.
        let stepped = frames_in(&mut d, 100);
        assert!(owed.contains(&stepped), "{key:?} {open} ms: {stepped}");
        // And the pace is the speed's again.
        let after = frames_in(&mut d, 1_000);
        assert!((14..=15).contains(&after), "{key:?} {open} ms: {after}");
    }
}

/// **The end window's release answers ctrl Q's question yes** (§129.3,
/// F38): `Popup::on_modal_end@007c13f0`'s case 4 closes alone under
/// `result` < 0, which Escape writes, and else calls `issue_quit`; `init`
/// leaves 0 (`pass-1234/reader-d/quit_release.py`, run1164's packet, live
/// and decided). **Red first**: the end window stood.
#[test]
fn the_question_the_end_window_releases_quits() {
    for answered_no in [false, true] {
        let Some(mut d) = game() else {
            return;
        };
        d.ctrl_q();
        assert!(d.app.input.quitting, "ctrl Q asked nothing");
        if answered_no {
            d.key(named(NamedKey::Escape));
        }
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(1_100);
        assert!(!d.app.input.quitting);
        assert_eq!(
            (d.app.page.is_some(), d.app.playing, d.app.end.open),
            (!answered_no, answered_no, answered_no),
            "answered no: {answered_no}"
        );
    }
}

/// **Ctrl Q's question and each other window, in the order they opened**
/// (item 5684, `docs/CLIENT_INPUT.md` §81.6): `Window::modal` is the last
/// `Window::set_modal@00a55460` stacked (run since, item 5712). The `~`
/// console alone opens one over another. The chat box, the diplomacy screen
/// and the menu stand under the question or over it. Each step's key, and the modal window after it.
/// **Red first**, 4 of 7: a chat box or a screen over the question left it
/// modal.
#[test]
fn the_question_and_the_windows_beside_it_are_modal_in_the_order_they_opened() {
    use crate::Modal::{Chat, Diplomacy, Menu, Quit};
    let chains: [&[(&str, Option<crate::Modal>)]; 7] = [
        &[("ctrl+q", Some(Quit)), ("f10", Some(Menu))],
        &[("f10", Some(Menu)), ("ctrl+q", Some(Quit))],
        &[("ctrl+q", Some(Quit)), ("f9", Some(Diplomacy))],
        &[("f9", Some(Diplomacy)), ("ctrl+q", Some(Quit))],
        &[
            ("ctrl+q", Some(Quit)),
            ("shift+enter", Some(Chat)),
            // The chat key again shuts the box (§109.7).
            ("shift+enter", Some(Quit)),
        ],
        &[
            ("shift+enter", Some(Chat)),
            ("ctrl+q", Some(Quit)),
            // The box under the question shuts, and the next is over it.
            ("shift+enter", Some(Quit)),
            ("shift+enter", Some(Chat)),
        ],
        // Asked again, the question is the last opened.
        &[
            ("ctrl+q", Some(Quit)),
            ("f9", Some(Diplomacy)),
            ("ctrl+q", Some(Quit)),
            ("escape", Some(Quit)),
            ("escape", Some(Diplomacy)),
        ],
    ];
    let mut parted = Vec::new();
    for chain in chains {
        let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
            return;
        };
        d.tick(0);
        d.app.input.selection.clear();
        super::console::press(&mut d, "~");
        assert!(d.app.input.console);
        let mut said = String::new();
        for &(key, want) in chain {
            match key {
                "f9" => d.key(named(NamedKey::F9)),
                _ => super::console::press(&mut d, key),
            }
            let got = d.app.modal();
            said += &format!("{key}: {got:?} ");
            if got != want {
                parted.push(format!("{said}, for {want:?}"));
                break;
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 7 chains part: {parted:#?}",
        parted.len()
    );
}

/// **`ChatBox::result` is the chat box's alone** (§129.4, F41): the
/// writers are `ChatBox::on_key_click@0093d760` and one site of
/// `Options::exec@007188c0`; `IFaceDiploBase::on_key_click@008017f0` holds
/// none (read). A line shut in a screen by each key, on each result the
/// chat box left, then a chat line held as the game ends: it is sent on 0.
/// **Red first**: the six rows whose two keys differ, none counting as
/// Enter.
#[test]
fn a_diplomacy_screen_s_line_leaves_the_chat_box_s_result() {
    use rondata::commands::Command;
    let mut parted = Vec::new();
    for screen in ["the overview", "the negotiation"] {
        for (chat, theirs) in [
            (None, NamedKey::Escape),
            (None, NamedKey::Enter),
            (Some(NamedKey::Enter), NamedKey::Escape),
            (Some(NamedKey::Escape), NamedKey::Enter),
            (Some(NamedKey::Escape), NamedKey::Escape),
        ] {
            let Some(mut d) = game() else {
                return;
            };
            let line = |d: &mut Driver, close: Option<NamedKey>| {
                for k in [named(NamedKey::Enter), ch("h"), ch("i")] {
                    d.key(k);
                }
                assert_eq!(d.app.input.line.as_deref(), Some("hi"));
                if let Some(k) = close {
                    d.key(named(k));
                    assert!(d.app.input.line.is_none());
                }
            };
            if chat.is_some() {
                line(&mut d, chat);
            }
            match screen {
                "the overview" => d.app.diplomacy.open(),
                _ => d.app.diplomacy.negotiate(1),
            }
            line(&mut d, Some(theirs));
            d.app.diplomacy.close();
            line(&mut d, None);
            (d.app.issued, d.app.minted) = (Vec::new(), Vec::new());
            d.app.world.runner.sim_mut_for_a_test().resign(0);
            d.tick(1_100);
            assert!(d.app.end.open && d.app.input.line.is_none());
            let cmds = d.app.issued.iter().flat_map(|(_, _, cmds)| cmds);
            let sent = cmds.filter(|c| matches!(c, Command::Chat { .. })).count();
            let want = usize::from(chat != Some(NamedKey::Escape));
            if sent != want {
                parted.push(format!("{screen}, {chat:?} then {theirs:?}: {sent}"));
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 10 rows part: {parted:#?}",
        parted.len()
    );
}

/// What a key can move, whole: the windows, the panels, the selection, the
/// orders issued, the armed pick (M's, a move) and the feedback sound's count.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    menu: bool,
    quitting: bool,
    screen: diplomacy::Diplomacy,
    line: Option<String>,
    stats: (u32, bool),
    strip: String,
    bar_closed: bool,
    selection: Vec<sim::observe::ObjId>,
    paused: bool,
    picking: String,
    cmds: Vec<rondata::commands::Command>,
    feedback: usize,
}

fn seen(d: &Driver) -> Seen {
    let i = &d.app.input;
    let orders = d.app.issued.iter().chain(&d.app.minted);
    Seen {
        menu: i.menu,
        quitting: i.quitting,
        screen: d.app.diplomacy.clone(),
        line: i.line.clone(),
        stats: (i.stat_mode, i.stats_hidden),
        strip: format!("{:?}", i.strip),
        bar_closed: i.bar_closed,
        selection: i.selection.clone(),
        paused: i.paused,
        picking: format!("{:?}", i.picking),
        cmds: orders.flat_map(|(_, _, c)| c.clone()).collect(),
        feedback: d.app.feedback,
    }
}

/// A key pressed with its modifiers and its bare key, as `window_event`
/// hands it.
fn press(d: &mut Driver, key: &Key, mods: input::Mods) {
    (d.app.input.mods, d.app.ctrl) = (mods, mods.ctrl);
    d.app.bare_key = match key {
        Key::Character(c) => c.chars().next(),
        _ => None,
    };
    d.key(key.clone());
    d.app.bare_key = None;
    (d.app.input.mods, d.app.ctrl) = (input::Mods::default(), false);
}

/// **Under a diplomacy screen, the game menu or a declaration's question no
/// key reaches the game** (item 5669, `docs/CLIENT_INPUT.md` §156). The
/// rows are the original's own handlers run on run1923b's and run1629's
/// packets (`~/ron-data/modal-keys/`: `b1.tsv`, `b2.tsv`, `more-5669.tsv`
/// and the question's `c-*.tsv`): `Console::on_key_down@007cc210` is
/// entered in none with a window up and in every one with nothing modal.
/// The whole of what a key can move is compared, so a key that does more
/// than its row parts. The keys under nothing are the control: each must
/// act. The last cells are the `~` console's: a key it forwards is the
/// game's whatever is modal (§122.3).
#[test]
fn a_modal_screen_keeps_the_game_s_keys() {
    use rondata::commands::Command;
    const NONE: input::Mods = input::Mods {
        shift: false,
        ctrl: false,
        alt: false,
    };
    const SHIFT: input::Mods = input::Mods {
        shift: true,
        ..NONE
    };
    const CTRL: input::Mods = input::Mods { ctrl: true, ..NONE };
    const ALT: input::Mods = input::Mods { alt: true, ..NONE };
    const ALT_SHIFT: input::Mods = input::Mods { alt: true, ..SHIFT };
    let keys: Vec<(&str, Key, input::Mods)> = vec![
        ("Delete", named(NamedKey::Delete), NONE),
        ("M", ch("m"), NONE),
        ("ctrl Q", ch("q"), CTRL),
        ("F10", named(NamedKey::F10), NONE),
        ("F9", named(NamedKey::F9), NONE),
        ("Escape", named(NamedKey::Escape), NONE),
        ("alt shift 1", ch("1"), ALT_SHIFT),
        ("alt M", ch("m"), ALT),
        ("alt I", ch("i"), ALT),
        ("P", ch("p"), NONE),
        ("Pause", named(NamedKey::Pause), NONE),
        ("Enter", named(NamedKey::Enter), NONE),
        ("shift Enter", named(NamedKey::Enter), SHIFT),
        ("Space", named(NamedKey::Space), NONE),
        ("=", ch("="), NONE),
        ("alt 1", ch("1"), ALT),
    ];
    let windows = [
        "nothing",
        "the overview",
        "the negotiation",
        "the menu",
        "the question",
        "the question over a negotiation",
        "the console over the overview",
        "the console over the menu",
    ];
    let (mut parted, mut rows) = (Vec::new(), 0);
    for window in windows {
        for (name, key, mods) in &keys {
            let Some(mut d) = game() else {
                return;
            };
            let me = d.app.input.player;
            let own = own_unit(&d);
            d.app.input.selection = vec![own];
            d.app.input.building = false;
            let sim = d.app.world.runner.sim_mut_for_a_test();
            sim.leaders.treaties[usize::from(me)][1] |= 1;
            let asked = diplomacy::Confirm { whom: 1, level: 0 };
            let screen = &mut d.app.diplomacy;
            match window {
                "the overview" | "the console over the overview" => screen.open(),
                "the negotiation" => screen.negotiate(1),
                "the menu" | "the console over the menu" => d.app.option_menu(),
                "the question" => {
                    screen.open();
                    screen.confirm = Some(asked);
                }
                "the question over a negotiation" => {
                    screen.negotiate(1);
                    screen.confirm = Some(asked);
                }
                _ => {}
            }
            let console = window.starts_with("the console");
            if console {
                // Forwarded, as `ConsoleWin` declines them (§104).
                if !matches!(
                    *name,
                    "Delete" | "alt I" | "alt M" | "ctrl Q" | "alt shift 1"
                ) {
                    continue;
                }
                d.app.input.line = Some(String::new());
                d.app.input.console = true;
            }
            rows += 1;
            let before = seen(&d);
            press(&mut d, key, *mods);
            let got = seen(&d);
            if window == "nothing" || console {
                // The control. A Citizen's or a soldier's selection has no
                // Space; it walks an empty list of events.
                if got == before && *name != "Space" {
                    parted.push(format!("{window}, {name}: nothing moved"));
                }
                continue;
            }
            let mut want = before.clone();
            let question = window.starts_with("the question");
            match (window, *name) {
                ("the menu", "F10" | "Escape" | "Enter" | "Space") => want.menu = false,
                ("the overview", "F9" | "Escape") | ("the negotiation", "Escape") => {
                    want.screen = diplomacy::Diplomacy::default();
                }
                ("the overview" | "the negotiation", "P" | "Pause") => {
                    let mut c = game().expect("the install");
                    press(&mut c, key, *mods);
                    want.cmds = seen(&c).cmds;
                    want.paused = true;
                    assert_eq!(want.cmds.len(), 1, "a pause is one command");
                }
                // Ours: the screen's own box is a line Enter opens.
                ("the overview" | "the negotiation", "Enter") => want.line = Some(String::new()),
                ("the overview" | "the negotiation", "alt 1") => want.screen.negotiate(1),
                (_, "Enter" | "shift Enter" | "Space") if question => {
                    want.screen.confirm = None;
                    want.cmds = vec![Command::Declare {
                        who: i32::from(me),
                        whom: 1,
                        treaty: 0,
                    }];
                }
                (_, "Escape") if question => want.screen.confirm = None,
                _ => {}
            }
            if got != want {
                parted.push(format!("{window}, {name}: {got:?}\n want {want:?}"));
            }
        }
    }
    // Tab moves the question's focus to its no, and to its yes again.
    for (tabs, yes) in [(1, false), (2, true)] {
        let Some(mut d) = game() else {
            return;
        };
        d.app.diplomacy.open();
        d.app.diplomacy.confirm = Some(diplomacy::Confirm { whom: 1, level: 0 });
        for _ in 0..tabs {
            press(&mut d, &named(NamedKey::Tab), NONE);
        }
        let held = d.app.diplomacy.confirm.is_some();
        press(&mut d, &named(NamedKey::Space), NONE);
        rows += 1;
        let (open, gone) = (d.app.diplomacy.open, d.app.diplomacy.confirm.is_none());
        let sent = seen(&d).cmds.len();
        if (held, open, gone, sent) != (true, true, true, usize::from(yes)) {
            parted.push(format!("{tabs} Tab, Space: {held} {open} {gone} {sent}"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {rows} rows part: {parted:#?}",
        parted.len()
    );
}

/// The game menu as it stands: open, the row with the focus, the question
/// up and which (3 the resignation's, 4 ctrl Q's), and the page.
fn menu_state(d: &Driver) -> (bool, Option<usize>, Option<u8>, bool) {
    let a = &d.app;
    let question = a.input.quitting.then_some(if a.resigning { 3 } else { 4 });
    let focus = a.game_menu.focus.filter(|_| a.input.menu);
    (a.input.menu, focus, question, a.page.is_some())
}

/// **The game menu is the original's seven items, walked and pressed by the
/// keys** (item 5697, `docs/CLIENT_INPUT.md` §162). The rows are
/// `MainMenu::go@00599e20`'s own menu run on run1923b's packet and
/// run1629's (`pass-1241/runner-11/`): `focus_walk.py`'s 98 a keyboard
/// sends, seven positions by fourteen keys, and the 112 of run1629's
/// eight, under the reveal; `menu_acts.py`'s 18, each item
/// by Enter and Space and the questions' answers; and `over_question.py`'s
/// under a menu raised from the `~` console, whose focus the key that
/// hides it clears. **Red first**: 40 of the 98, the walk and the six items
/// that are not the first.
#[test]
fn the_game_menu_is_walked_and_pressed_by_the_keys() {
    use crate::gamemenu::Item;
    use rondata::commands::Command;
    let saves = std::env::temp_dir().join(format!("attrition-5697-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&saves);
    let arg = saves.to_str().expect("a UTF-8 temp path");
    let Some(mut d) = Driver::game_with(&["--cheat-keys", "--saves", arg]) else {
        return;
    };
    d.tick(0);
    frames_in(&mut d, 1_000);
    let none = input::Mods::default();
    let shift = input::Mods {
        shift: true,
        ..none
    };
    let ctrl = input::Mods { ctrl: true, ..none };
    // The walk: a key, and where it takes the focus from a row.
    let keys: [(&str, Key, input::Mods); 14] = [
        ("Tab", named(NamedKey::Tab), none),
        ("shift Tab", named(NamedKey::Tab), shift),
        ("Up", named(NamedKey::ArrowUp), none),
        ("Down", named(NamedKey::ArrowDown), none),
        ("Left", named(NamedKey::ArrowLeft), none),
        ("Right", named(NamedKey::ArrowRight), none),
        ("8", ch("8"), none),
        ("2", ch("2"), none),
        ("Enter", named(NamedKey::Enter), none),
        ("Space", named(NamedKey::Space), none),
        ("shift Enter", named(NamedKey::Enter), shift),
        ("shift Space", named(NamedKey::Space), shift),
        ("Escape", named(NamedKey::Escape), none),
        ("A", ch("a"), none),
    ];
    let mut parted = Vec::new();
    let seven = (0..7).map(|at| (Of::Ordinary, at, 7));
    for (of, at, n) in seven.chain((0..8).map(|at| (Of::Reveal, at, 8))) {
        for (name, key, mods) in &keys {
            menu_in(&mut d, of);
            let items = d.app.game_menu.items.clone();
            assert_eq!(items.len(), n);
            d.app.game_menu.focus = Some(at);
            press(&mut d, key, *mods);
            let (open, focus, ..) = menu_state(&d);
            let got = (open, focus, d.app.menu_pressed.clone());
            let want = match *name {
                "Tab" | "Down" => (true, Some((at + 1) % n), vec![]),
                "shift Tab" | "Up" => (true, Some((at + n - 1) % n), vec![]),
                "Enter" | "Space" => (false, None, vec![items[at]]),
                "Escape" => (false, None, vec![]),
                _ => (true, Some(at), vec![]),
            };
            if got != want {
                parted.push(format!("{of:?} {at}, {name}: {got:?}, for {want:?}"));
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 210 rows part: {parted:#?}",
        parted.len()
    );

    // The acts: what each item does once the menu is gone, reached by the
    // keys alone, and the two questions' answers.
    menu_in(&mut d, Of::Ordinary);
    let items = d.app.game_menu.items.clone();
    let files = || std::fs::read_dir(&saves).map_or(0, Iterator::count);
    let resigned = |d: &Driver| {
        let cmds = d.app.issued.iter().flat_map(|(_, _, c)| c);
        cmds.filter(|c| matches!(c, Command::Resign { play: 0 }))
            .count()
    };
    for by in [NamedKey::Enter, NamedKey::Space] {
        for (at, &item) in items.iter().enumerate() {
            d.app.input.selection.clear();
            (d.app.input.quitting, d.app.input.menu) = (false, false);
            d.app.menu_pressed.clear();
            d.key(named(NamedKey::F10));
            assert_eq!(menu_state(&d), (true, Some(0), None, false), "the opening");
            for _ in 0..at {
                d.key(named(NamedKey::ArrowDown));
            }
            let (had, frame_before) = (files(), frame(&d));
            d.key(named(by));
            let question = match item {
                Item::Resign => Some(3),
                Item::Quit => Some(4),
                _ => None,
            };
            let what = format!("{item:?} by {by:?}");
            assert_eq!(menu_state(&d), (false, None, question, false), "{what}");
            assert_eq!(d.app.menu_pressed, [item], "{what}");
            let saved = usize::from(item == Item::Save);
            assert_eq!(files(), had + saved, "{what}");
            assert_eq!(frame(&d), frame_before, "{what}");
            assert_eq!(resigned(&d), 0, "{what} sent the order unasked");
            if question.is_some() {
                assert!(d.app.modal().is_some() && d.app.window_stops());
                d.key(named(NamedKey::Escape));
                assert_eq!(menu_state(&d), (false, None, None, false), "{what}, no");
                assert_eq!(resigned(&d), 0, "{what}, no");
            }
            if matches!(item, Item::Options | Item::Tips) {
                assert_eq!(modal_name(&d), format!("{item:?}"), "{what}");
                d.key(named(NamedKey::Escape));
                assert_eq!(modal_name(&d), "-", "{what}, shut");
            }
            // The next Load has a frame to go back over.
            if item == Item::Save {
                frames_in(&mut d, 500);
                let later = frame(&d);
                assert!(later > frame_before);
                d.key(named(NamedKey::F10));
                (0..3).for_each(|_| d.key(named(NamedKey::Tab)));
                d.key(named(by));
                assert_eq!(frame(&d), frame_before, "Load Game by {by:?}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&saves);

    // Raised from the `~` console, by each key that hides it: the menu has
    // no focus. Enter closes it and presses nothing, Space, Tab and the
    // arrows do nothing, and one opened anew has its focus again.
    for hide in [named(NamedKey::Escape), ch("~")] {
        for (name, key, mods, closes) in [
            ("A", ch("a"), none, false),
            ("Enter", named(NamedKey::Enter), none, true),
            ("Escape", named(NamedKey::Escape), none, true),
            ("Space", named(NamedKey::Space), none, false),
            ("Tab", named(NamedKey::Tab), none, false),
            ("Down", named(NamedKey::ArrowDown), none, false),
            ("shift Enter", named(NamedKey::Enter), shift, false),
            ("F9", named(NamedKey::F9), none, false),
            ("F10", named(NamedKey::F10), none, true),
            ("ctrl Q", ch("q"), ctrl, false),
        ] {
            (d.app.input.menu, d.app.input.quitting) = (false, false);
            d.app.menu_pressed.clear();
            d.key(ch("~"));
            d.key(named(NamedKey::F10));
            assert!(d.app.input.console && d.app.input.menu);
            d.key(hide.clone());
            assert!(!d.app.input.console && d.app.input.line.is_none());
            let what = format!("from the console by {hide:?}, {name}");
            assert_eq!(menu_state(&d), (true, None, None, false), "{what}");
            press(&mut d, &key, mods);
            assert_eq!(menu_state(&d), (!closes, None, None, false), "{what}");
            press(&mut d, &named(NamedKey::Space), none);
            assert_eq!(d.app.menu_pressed, [], "{what}");
        }
    }
    d.app.input.menu = false;
    d.key(named(NamedKey::F10));
    assert_eq!(menu_state(&d), (true, Some(0), None, false), "opened anew");

    // The last two answers: the resignation's yes is one order and the
    // game's end, and Quit Game's is the page.
    d.key(named(NamedKey::ArrowUp));
    d.key(named(NamedKey::ArrowUp));
    d.key(named(NamedKey::Enter));
    d.key(named(NamedKey::Enter));
    assert_eq!(menu_state(&d), (false, None, None, false));
    assert_eq!(resigned(&d), 1, "the yes is one resign");
    frames_in(&mut d, 500);
    assert!(d.app.world.runner.sim().leaders.defeated[0]);
    assert!(d.app.end.open, "the resignation ended the game");
    let Some(mut d) = game() else {
        return;
    };
    d.app.input.selection.clear();
    d.key(named(NamedKey::F10));
    d.key(named(NamedKey::ArrowUp));
    d.key(named(NamedKey::Enter));
    assert_eq!(menu_state(&d), (false, None, Some(4), false));
    d.key(named(NamedKey::Enter));
    assert!(d.app.page.is_some() && !d.app.playing && !d.app.quit);
    assert_eq!(resigned(&d), 0);
}

/// The open menu's items as a drive's `where` lists them: each one's
/// number, its button's centre, and its words.
fn laid(d: &Driver) -> Vec<(i32, (i32, i32), String)> {
    crate::drive::whereabouts(&d.app)
        .iter()
        .filter_map(|l| {
            let (at, item) = l.strip_prefix("menu button at (")?.split_once("): item ")?;
            let (x, y) = at.split_once(", ")?;
            let (id, words) = item.split_once(' ')?;
            let n = |s: &str| s.parse().expect("a whole number");
            let words = words.trim_end_matches(" (the focus)").to_string();
            Some((n(id), (n(x), n(y)), words))
        })
        .collect()
}

/// A solo game's state, as `MainMenu::go` asks it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    /// Nothing set.
    Ordinary,
    /// A file is playing (`semaphore[0] & 0x10`).
    Playback,
    /// No fog drawn (`& 0x02`).
    Reveal,
    /// Decided (`& 0x40`).
    Decided,
    /// The seat out, seen from another's console, where F10 is the menu's.
    Out,
}

/// The menu opened in `of`. A decided game's F10 is the end window's
/// (§117.2), so its menu is `go`'s, entered as the run entered it.
fn menu_in(d: &mut Driver, of: Of) {
    all_shut(d);
    d.app.world.fog = (of != Of::Reveal).then_some(0);
    let decided = matches!(of, Of::Decided);
    let leaders = &mut d.app.world.runner.sim_mut_for_a_test().leaders;
    leaders.victory_checked = decided;
    leaders.defeated[0] = of == Of::Out;
    d.app.input.player = u8::from(of == Of::Out);
    if decided {
        d.app.menu_go();
    } else {
        d.key(named(NamedKey::F10));
    }
    assert_eq!(menu_state(d), (true, Some(0), None, false), "{of:?}");
}

/// **The game menu's items are its state's** (item 5713,
/// `docs/CLIENT_INPUT.md` §162.6). The rows are `MainMenu::go@00599e20`
/// run whole on run1923b's packet and run1629's with the state's bits
/// poked (`pass-1242/runner-6/r5697c.py`, `states-run1923b.txt`): the five
/// a solo game of v1 stands in. A scenario's, a campaign's, a tutorial's
/// and a network game's are not ours. **Red first**: 4 of the 5, the seven
/// laid in every one.
#[test]
fn the_game_menu_s_items_are_its_state_s() {
    use rondata::commands::Command;
    let states: [(Of, &[i32]); 5] = [
        (Of::Ordinary, &[0, 1, 2, 3, 6, 4, 9]),
        (Of::Reveal, &[0, 1, 2, 3, 5, 6, 4, 9]),
        (Of::Decided, &[0, 1, 2, 3, 5, 6, 9]),
        (Of::Out, &[0, 1, 2, 3, 5, 6, 9]),
        (Of::Playback, &[0, 1, 5, 6, 9]),
    ];
    let saves = std::env::temp_dir().join(format!("attrition-5713s-{}", std::process::id()));
    let arg = saves.to_str().expect("a UTF-8 temp path");
    let Some(mut d) = Driver::game_with(&["--saves", arg]) else {
        return;
    };
    d.tick(0);
    frames_in(&mut d, 1_000);
    let mut parted = Vec::new();
    for (of, want) in states {
        if of == Of::Playback {
            all_shut(&mut d);
            d.app
                .world
                .runner
                .sim_mut_for_a_test()
                .leaders
                .victory_checked = false;
            d.app.view_playback().expect("the game's own file plays");
            assert!(d.app.playing_back());
        }
        menu_in(&mut d, of);
        let items = laid(&d);
        let ids: Vec<i32> = items.iter().map(|&(id, ..)| id).collect();
        if ids != want {
            parted.push(format!("{of:?}: {ids:?}, for {want:?}"));
            continue;
        }
        // The panel is `40 n + 32` high and centred, its rows 40 apart.
        let top = (1080 - (40 * want.len() as i32 + 32)) / 2;
        for (n, (id, (_, y), words)) in items.iter().enumerate() {
            assert_eq!(*y, top + 52 + 40 * n as i32, "{of:?}, item {id}");
            assert_eq!(*id == 5, words == "Game Stats", "{of:?}, item {id}");
        }
        // The walk goes round what is laid, and each row is its own item's.
        for (n, &id) in want.iter().enumerate() {
            for (key, times) in [
                (NamedKey::ArrowDown, n),
                (NamedKey::ArrowUp, want.len() - n),
            ] {
                menu_in(&mut d, of);
                (0..times).for_each(|_| d.key(named(key)));
                assert_eq!(menu_state(&d).1, Some(n), "{of:?}, {key:?}");
                // A load leaves this game for another.
                if id == 3 {
                    continue;
                }
                d.key(named(NamedKey::Enter));
                let pressed: Vec<i32> = d.app.menu_pressed.iter().map(|i| i.id()).collect();
                assert_eq!(pressed, [id], "{of:?}");
                let question = match id {
                    4 => Some(3),
                    9 => Some(4),
                    _ => None,
                };
                assert_eq!(
                    menu_state(&d),
                    (false, None, question, false),
                    "{of:?} {id}"
                );
                // Game Stats' window is not built: nothing stands after it.
                let opens = question.is_some() || matches!(id, 1 | 6);
                assert_eq!(d.app.modal().is_some(), opens, "{of:?} {id}");
            }
        }
        let cmds = d.app.issued.iter().flat_map(|(_, _, c)| c);
        assert_eq!(
            cmds.filter(|c| matches!(c, Command::Resign { .. })).count(),
            0
        );
    }
    let _ = std::fs::remove_dir_all(&saves);
    assert!(
        parted.is_empty(),
        "{} of 5 states part: {parted:#?}",
        parted.len()
    );
}

/// **A menu's item acts as the button lets go over it** (item 5713,
/// `docs/CLIENT_INPUT.md` §162.5). The rows are the window procedure's own
/// handlers on F10's menu (`pass-1242/runner-6/r5697m.py`): 88 on
/// run1923b's packet, the seven items, and 100 on run1629's, the reveal's
/// eight. [`stood`] after each step, and the item that acted. The width of
/// the original's rows is the rig's answer, so only their middle is
/// pressed. **Red first**: 21 of the 88 part by what is left at the end and
/// 24 of the 100, the slides off an item, and 35 and 40 by the step.
#[test]
fn a_menu_s_item_acts_as_the_button_lets_go() {
    use MouseButton::{Left, Right};
    enum Do {
        Move(&'static str),
        Down(MouseButton),
        Up(MouseButton),
        Space,
    }
    use Do::*;
    // Where the pointer is: over the item, two rows on, off the menu, on
    // the title, between the first two rows. `*` is what the item leaves:
    // nothing, or its question. Then who acted: the item, the first, none.
    type Act = (&'static str, &'static [Do], &'static str, char);
    let acts: [Act; 12] = [
        ("press", &[Move("item"), Down(Left), Up(Left)], "RR*", 'i'),
        (
            "move, then press",
            &[Move("item"), Down(Left), Up(Left)],
            "RR*",
            'i',
        ),
        ("move", &[Move("item")], "R", '-'),
        ("move, Space", &[Move("item"), Space], "R.", '0'),
        (
            "press down, let go two rows on",
            &[Move("item"), Down(Left), Move("two on"), Up(Left)],
            "RRRR",
            '-',
        ),
        (
            "press down, let go off the menu",
            &[Move("item"), Down(Left), Move("off"), Up(Left)],
            "RRRR",
            '-',
        ),
        (
            "press down off it, let go here",
            &[Move("off"), Down(Left), Move("item"), Up(Left)],
            "RRRR",
            '-',
        ),
        (
            "press down, off and back, let go",
            &[
                Move("item"),
                Down(Left),
                Move("off"),
                Move("item"),
                Up(Left),
            ],
            "RRRR*",
            'i',
        ),
        (
            "press down, let go off, then Space",
            &[Move("item"), Down(Left), Move("off"), Up(Left), Space],
            "RRRR.",
            '0',
        ),
        (
            "right press",
            &[Move("item"), Down(Right), Up(Right)],
            "RRR",
            '-',
        ),
        (
            "right down, left down and up",
            &[Move("item"), Down(Right), Down(Left), Up(Left), Up(Right)],
            "RRR**",
            'i',
        ),
        (
            "right down here, let go two rows on",
            &[Move("item"), Down(Right), Move("two on"), Up(Right)],
            "RRRR",
            '-',
        ),
    ];
    let off: [Act; 4] = [
        (
            "press off the menu",
            &[Move("off"), Down(Left), Up(Left)],
            "RRR",
            '-',
        ),
        (
            "press on the title",
            &[Move("title"), Down(Left), Up(Left)],
            "RRR",
            '-',
        ),
        (
            "right press off",
            &[Move("off"), Down(Right), Up(Right)],
            "RRR",
            '-',
        ),
        (
            "press between two rows",
            &[Move("between"), Down(Left), Up(Left)],
            "RRR",
            '-',
        ),
    ];
    let saves = std::env::temp_dir().join(format!("attrition-5713-{}", std::process::id()));
    let arg = saves.to_str().expect("a UTF-8 temp path");
    let open = || {
        let mut d = Driver::game_with(&["--saves", arg])?;
        d.tick(0);
        frames_in(&mut d, 1_000);
        Some(d)
    };
    let Some(mut d) = open() else {
        return;
    };
    let mut said = Vec::new();
    for (of, ids, count) in [
        (Of::Ordinary, vec![0, 1, 2, 3, 6, 4, 9], 88),
        (Of::Reveal, vec![0, 1, 2, 3, 5, 6, 4, 9], 100),
    ] {
        menu_in(&mut d, of);
        let items = laid(&d);
        let (mut rows, mut parted, mut ends) = (0, Vec::new(), 0);
        for (n, id) in ids.into_iter().enumerate() {
            for (name, steps, want, who) in acts.iter().chain(off.iter().filter(|_| n == 0)) {
                rows += 1;
                // No file for Load Game: it says so, and this game stands.
                let _ = std::fs::remove_dir_all(&saves);
                menu_in(&mut d, of);
                let fed = d.app.fed.len();
                let Some(&(_, at, _)) = items.get(n).filter(|i| i.0 == id) else {
                    ends += 1;
                    parted.push(format!("{of:?}, {id}, {name}: not laid"));
                    continue;
                };
                let top = items[0].1.1 - 52;
                let mut got = String::new();
                for step in *steps {
                    match step {
                        Move(to) => {
                            let (x, y) = match *to {
                                "item" => at,
                                "two on" => items[(n + 2) % items.len()].1,
                                "off" => (20, 20),
                                "title" => (at.0, top + 10),
                                _ => (at.0, top + 72),
                            };
                            d.move_to(x, y);
                        }
                        Down(b) => d.press(*b),
                        Up(b) => d.release(*b),
                        Space => d.key(named(NamedKey::Space)),
                    }
                    got.push(stood(&d));
                }
                let left = if matches!(id, 4 | 9) { "Y" } else { "." };
                let want = want.replace('*', left);
                let whose = match who {
                    'i' => vec![id],
                    '0' => vec![0],
                    _ => vec![],
                };
                let pressed: Vec<i32> = d.app.menu_pressed.iter().map(|i| i.id()).collect();
                // Nothing of the menu's is an order or reaches the game.
                let sent = d.app.issued.len() + d.app.minted.len() + d.app.fed.len() - fed;
                if (&got, &pressed, sent) != (&want, &whose, 0) {
                    parted.push(format!(
                        "{of:?}, {id}, {name}: {got} {pressed:?} {sent}, for {want} {whose:?}"
                    ));
                }
                let end = |s: &str| s.chars().next_back();
                ends += usize::from(end(&got) != end(&want) || pressed != whose);
                if d.app.page.is_some() {
                    d = open().expect("the install that opened the first");
                }
            }
        }
        assert_eq!(rows, count);
        if !parted.is_empty() {
            let n = parted.len();
            said.push(format!(
                "{n} of {rows} part, {ends} at the end: {parted:#?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&saves);
    assert!(said.is_empty(), "{}", said.join("\n"));
}

/// The game menu's two-button chains, each run on its seven items
/// (`docs/CLIENT_INPUT.md` §162.5): the steps, and who acts at the end, the
/// item `i`, the one two rows on `q` or none `-`. `L`, `R` and `M` a
/// button, `+` down and `-` up; `i` the item, `q` two rows on, `o` off the
/// menu, `t` its title. The first six are `pass-1243/reader-f/twobtn.py`'s,
/// the last eight `item-5734/more.py`'s.
const ORIGINAL_MENU_BUTTONS: [(&str, char); 14] = [
    ("L+i R+i L-i", 'i'),
    ("L+i R+i L-i R-i", 'i'),
    ("R+i L-i", 'i'),
    ("L+i R+q L-i", 'i'),
    ("R+i L+q L-q", '-'),
    ("R+i L+q L-i", 'i'),
    ("L+i M+i L-i", 'i'),
    ("M+i L-i", 'i'),
    ("M+i L+q L-q", '-'),
    ("R+o L+i L-i", '-'),
    ("R+t L+i L-i", '-'),
    ("L+i M-i L-i", '-'),
    ("L+i R-o L-i", '-'),
    ("L+i R+i R-i L-i", '-'),
];

/// The end window's (`pass-1243/reader-f/end_chords.py` on run1164's
/// packet), in `ORIGINAL_END_MOUSE`'s form.
const ORIGINAL_END_BUTTONS: &str = "\
L+x R+x L-x=00x ; L+q R+q L-q=00q ; L+p R+p L-p=00p ; L+x R+o L-x=00x";

/// **A second mouse button takes the hold a button has** (item 5734,
/// `docs/CLIENT_INPUT.md` §117.4, §162.5; F38, F47): the hold is one field,
/// `Window::internal_capture`, whichever button's press took it; a press
/// while it stands leaves it where it is, any release clears it, and the
/// left release acts over what holds. The rows are the original's own
/// handlers run on run1923b's packet, the menu's seven items, and on
/// run1164's, the end window's buttons. **Red first**: 46 of the 46 booked
/// and 35 of the item's 56, all but the chains a release ends.
#[test]
fn a_second_button_takes_the_hold() {
    let Some((end, end_parted)) = super::endwin::end_mouse_rows(ORIGINAL_END_BUTTONS) else {
        return;
    };
    let saves = std::env::temp_dir().join(format!("attrition-5734-{}", std::process::id()));
    let arg = saves.to_str().expect("a UTF-8 temp path");
    let mut d = Driver::game_with(&["--saves", arg]).expect("the install that opened the first");
    d.tick(0);
    frames_in(&mut d, 1_000);
    // The booked chains' rows, then the item's own.
    let (mut rows, mut parted) = ([end, 0], [end_parted, Vec::new()]);
    for n in 0..7 {
        for (at, (chain, who)) in ORIGINAL_MENU_BUTTONS.into_iter().enumerate() {
            let of = usize::from(at >= 6);
            rows[of] += 1;
            // No file for Load Game: it says so, and this game stands.
            let _ = std::fs::remove_dir_all(&saves);
            menu_in(&mut d, Of::Ordinary);
            let items = laid(&d);
            let (item, two_on) = (&items[n], &items[(n + 2) % items.len()]);
            for step in chain.split(' ') {
                let (what, to) = step.split_at(2);
                let (x, y) = match to {
                    "i" => item.1,
                    "q" => two_on.1,
                    "t" => (item.1.0, items[0].1.1 - 42),
                    _ => (20, 20),
                };
                d.move_to(x, y);
                let button = match &what[..1] {
                    "L" => MouseButton::Left,
                    "R" => MouseButton::Right,
                    _ => MouseButton::Middle,
                };
                if what.ends_with('+') {
                    d.press(button);
                } else {
                    d.release(button);
                }
            }
            let theirs = match who {
                'i' => vec![item.0],
                'q' => vec![two_on.0],
                _ => vec![],
            };
            let ours: Vec<i32> = d.app.menu_pressed.iter().map(|i| i.id()).collect();
            if ours != theirs {
                parted[of].push(format!(
                    "{}, {chain}: ours {ours:?}, the original's {theirs:?}",
                    item.0
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&saves);
    assert_eq!(rows, [46, 56]);
    let n = parted.each_ref().map(Vec::len);
    assert_eq!(n, [0, 0], "of {rows:?} rows part: {parted:#?}");
}

/// The key a run's row names, pressed with its modifiers.
fn press_named(d: &mut Driver, name: &str) {
    let (shift, rest) = name.strip_prefix("s-").map_or((false, name), |r| (true, r));
    let (ctrl, rest) = rest.strip_prefix("c-").map_or((false, rest), |r| (true, r));
    let (alt, rest) = rest.strip_prefix("a-").map_or((false, rest), |r| (true, r));
    let key = match rest {
        "Enter" => named(NamedKey::Enter),
        "Escape" => named(NamedKey::Escape),
        "Space" => named(NamedKey::Space),
        "Tab" => named(NamedKey::Tab),
        "F9" => named(NamedKey::F9),
        "F10" => named(NamedKey::F10),
        "Delete" => named(NamedKey::Delete),
        "Pause" => named(NamedKey::Pause),
        "Left" => named(NamedKey::ArrowLeft),
        "Right" => named(NamedKey::ArrowRight),
        "Up" => named(NamedKey::ArrowUp),
        "Down" => named(NamedKey::ArrowDown),
        c => ch(c),
    };
    press(d, &key, input::Mods { shift, ctrl, alt });
}

/// The window that has the keys, a letter: `L` the game left, `M` the menu,
/// `D` the overview, `C` the chat box, the question `Y` with its focus on
/// the yes, `N` on the no and `0` with none, `x` and `s` the end
/// window with its focus on Examine Map or Game Stats and `e` with none,
/// `.` none.
fn top(d: &Driver) -> char {
    use crate::Modal;
    use crate::endwin::Button;
    use crate::window::modal::Answer;
    if d.app.page.is_some() {
        return 'L';
    }
    match d.app.modal() {
        // A line in the screen is ours' form of the screen's own box.
        Some(Modal::Diplomacy | Modal::Chat) if d.app.diplomacy.open => 'D',
        Some(Modal::Diplomacy) => 'D',
        Some(Modal::Chat) => 'C',
        Some(Modal::Menu) => 'M',
        Some(Modal::Options) => 'O',
        Some(Modal::Tips) => 'T',
        Some(Modal::Quit) => match d.app.question_focus {
            Some(Answer::Yes) => 'Y',
            Some(Answer::No) => 'N',
            None => '0',
        },
        Some(Modal::End) => match d.app.end.focus {
            Some(Button::ExamineMap) => 'x',
            Some(Button::GameStats) => 's',
            _ => 'e',
        },
        None => '.',
    }
}

/// Every window shut and the console down, for the next row.
fn all_shut(d: &mut Driver) {
    let i = &mut d.app.input;
    (i.quitting, i.menu, i.console, i.paused) = (false, false, false, false);
    (i.line, i.under) = (None, None);
    i.selection.clear();
    i.building = false;
    d.app.diplomacy = diplomacy::Diplomacy::default();
    (d.app.end.open, d.app.options.open) = (false, false);
    d.app.tips.open = false;
    (d.app.issued, d.app.minted) = (Vec::new(), Vec::new());
    d.app.menu_pressed.clear();
}

/// `quit_over.py`'s chains, and [`top`] after each key: the question raised
/// in a live game, from the `~` console over nothing, and from it over the
/// end window, where the two keys that hide the console answer alike. The
/// run's end window stands on a stub after its act; here it shuts.
const QUESTION_KEYS: [(&str, &str, &str, &str); 35] = [
    ("Enter", "L", "L", "L"),
    ("s-Enter", "L", "L", "L"),
    ("F9", "Y", "0", "0"),
    ("Escape", ".", ".", "x"),
    ("y", "Y", "0", "0"),
    ("n", "Y", "0", "0"),
    ("a-m", "Y", "0", "0"),
    ("a-i", "Y", "0", "0"),
    ("m", "Y", "0", "0"),
    ("F10", "Y", "0", "0"),
    ("Delete", "Y", "0", "0"),
    ("c-q", "Y", "0", "0"),
    ("p", "Y", "0", "0"),
    ("Pause", "Y", "0", "0"),
    ("Space", "L", "0", "0"),
    ("Tab", "N", "0", "0"),
    ("s-Escape", "Y", "0", "0"),
    ("c-Enter", "Y", "0", "0"),
    ("s-Space", "Y", "0", "0"),
    ("Left", "Y", "0", "0"),
    ("Right", "Y", "0", "0"),
    ("Up", "Y", "0", "0"),
    ("Down", "Y", "0", "0"),
    ("Tab Space", "N.", "00", "00"),
    ("Tab Tab Space", "NYL", "000", "000"),
    ("s-Tab Space", "N.", "00", "00"),
    ("Tab Enter", "NL", "0L", "0L"),
    ("Tab s-Enter", "NL", "0L", "0L"),
    ("Tab Escape", "N.", "0.", "0x"),
    ("c-Tab Space", "YL", "00", "00"),
    ("Right Space", "YL", "00", "00"),
    ("Down Space", "YL", "00", "00"),
    ("Escape Space", "..", "..", "x."),
    // Not run in a live game.
    ("Escape Tab Space", "", "", "xss"),
    ("Escape Enter", ".C", ".C", "xL"),
];

/// **Ctrl Q's question answers every key** (item 5700,
/// `docs/CLIENT_INPUT.md` §156.6; F38). The rows are the original's own
/// handlers run on run1923b's packet and run1629's, the two alike
/// (`pass-1241/runner-11/quit_over.py`, 138 rows). **Red first**: 19 rows
/// by the question's answer and the end window's act.
#[test]
fn ctrl_q_s_question_answers_every_key() {
    let (mut parted, mut rows) = (Vec::new(), 0);
    let routes: [(&str, &[&str]); 4] = [
        ("live", &["c-q"]),
        ("live, from ~", &["`", "c-q", "Escape"]),
        ("the end window, by Escape", &["`", "F10", "c-q", "Escape"]),
        ("the end window, by ~", &["`", "F10", "c-q", "`"]),
    ];
    for (at, (route, keys)) in routes.into_iter().enumerate() {
        let mut fresh: Option<Driver> = None;
        for (chain, live, console, end) in QUESTION_KEYS {
            let want = [live, console, end, end][at];
            if want.is_empty() {
                continue;
            }
            rows += 1;
            let mut d = match fresh.take() {
                Some(d) => d,
                None => {
                    let Some(mut d) = game() else {
                        return;
                    };
                    if at > 1 {
                        d.app.world.runner.sim_mut_for_a_test().resign(0);
                        d.tick(1_100);
                        assert!(d.app.end.open);
                    }
                    d
                }
            };
            all_shut(&mut d);
            for key in keys {
                press_named(&mut d, key);
            }
            let up = (d.app.input.quitting, d.app.input.console, d.app.end.open);
            assert_eq!(up, (true, false, at > 1), "{route}: the question");
            let mut got = String::new();
            for key in chain.split(' ') {
                press_named(&mut d, key);
                got.push(top(&d));
            }
            if got != want {
                parted.push(format!("{route}, {chain}: {got}, for {want}"));
            }
            if d.app.page.is_none() {
                fresh = Some(d);
            }
        }
    }
    assert_eq!(rows, 138);
    assert!(
        parted.is_empty(),
        "{} of {rows} rows part: {parted:#?}",
        parted.len()
    );
}

/// `over_question.py`'s chains, and [`top`] after each key with the chat
/// box, the overview and the menu opened over the question: the question's
/// focus as in [`QUESTION_KEYS`].
const OVER_KEYS: [(&str, &str, &str, &str); 16] = [
    ("a", "C", "D", "M"),
    ("Enter", "Y", "D", "Y"),
    ("Escape", "Y", "Y", "Y"),
    ("Space", "C", "D", "M"),
    ("Tab", "C", "D", "M"),
    ("s-Enter", "C", "D", "M"),
    ("F9", "C", "Y", "M"),
    ("F10", "Y", "D", "Y"),
    ("c-q", "C", "D", "M"),
    ("a Enter", "CY", "DD", "MY"),
    ("Enter Enter", "YL", "DD", "YL"),
    ("Escape Escape", "Y.", "Y.", "Y."),
    ("Escape Enter", "YL", "YL", "YL"),
    ("Escape a", "YY", "YY", "YY"),
    ("Escape Space", "YL", "YL", "YL"),
    ("Tab Space", "CC", "DD", "MM"),
];

/// **A window opened over ctrl Q's question has the keys** (item 5700,
/// `docs/CLIENT_INPUT.md` §156.7; F38, F41), and the question stands after
/// it, its focus the yes. The rows are the original's own handlers run on
/// run1923b's packet (`pass-1241/runner-11/over_question.py`): the window
/// that has the keys after each, what the chat box holds, and what it sent.
/// The `~` that hides the console over a chat box types its character
/// there. **Red first**: 64 of 96.
#[test]
fn a_window_over_it_has_the_keys() {
    use rondata::commands::Command;
    let (mut parted, mut rows) = (Vec::new(), 0);
    let mut fresh: Option<Driver> = None;
    for (hide, typed) in [("Escape", ""), ("`", "`")] {
        for (at, open) in ["s-Enter", "F9", "F10"].into_iter().enumerate() {
            for (chain, chat, screen, menu) in OVER_KEYS {
                rows += 1;
                let mut d = match fresh.take() {
                    Some(d) => d,
                    None => {
                        let Some(d) = game() else {
                            return;
                        };
                        d
                    }
                };
                all_shut(&mut d);
                for key in ["`", "c-q", open, hide] {
                    press_named(&mut d, key);
                }
                assert!(d.app.input.quitting && !d.app.input.console);
                // The box's text and what it sends, by the keys.
                let (mut text, mut sends) = (typed.to_string(), Vec::new());
                let want = [chat, screen, menu][at];
                let (mut ours, mut theirs) = (Vec::new(), Vec::new());
                for (key, top_then) in chain.split(' ').zip(want.chars()) {
                    if at == 0 && top_then == 'C' {
                        text += match key {
                            "a" => "a",
                            "Space" => " ",
                            _ => "",
                        };
                        theirs.push((top_then, Some(text.clone())));
                    } else {
                        theirs.push((top_then, None));
                        let sent = std::mem::take(&mut text);
                        if at == 0 && key == "Enter" && !sent.is_empty() {
                            // `issue_chat(text, 1)`: the command's text names
                            // the channel (§117.6).
                            sends.push(format!("<All> {sent}"));
                        }
                    }
                    press_named(&mut d, key);
                    let now = top(&d);
                    let line = d.app.input.line.clone().filter(|_| now == 'C');
                    ours.push((now, line));
                }
                let cmds = d.app.issued.iter().chain(&d.app.minted);
                let sent: Vec<String> = cmds
                    .flat_map(|(_, _, c)| c)
                    .filter_map(|c| match c {
                        Command::Chat { text, .. } => Some(text.clone()),
                        _ => None,
                    })
                    .collect();
                assert_eq!(d.app.menu_pressed, [], "{open}, {chain}");
                if (&ours, &sent) != (&theirs, &sends) {
                    parted.push(format!(
                        "{open} hidden by {hide}, {chain}: {ours:?} {sent:?}, for {theirs:?} {sends:?}"
                    ));
                }
                if d.app.page.is_none() {
                    fresh = Some(d);
                }
            }
        }
    }
    assert_eq!(rows, 96);
    assert!(
        parted.is_empty(),
        "{} of {rows} rows part: {parted:#?}",
        parted.len()
    );
}

/// [`top`], with the menu's focus on Return to Game as `R`: the run's
/// `IFaceButton[RETURN_TO_GAME#0]`. `M` is the menu with none.
fn stood(d: &Driver) -> char {
    match top(d) {
        'M' if d.app.game_menu.focus == Some(0) => 'R',
        // The runs stop short of the loop that opens the Options window, and
        // answer the tips' `exec`.
        'O' | 'T' => '.',
        c => c,
    }
}

/// A run's opening as ours is driven to it: its name, whether the end
/// window stands first, and the keys between the `~` that opens the console
/// and the one that hides it.
type Opening = (&'static str, End, &'static [&'static str]);

/// How the end window comes to stand under an opening.
#[derive(Clone, Copy, PartialEq)]
enum End {
    /// It does not: a live game.
    No,
    /// The game decided, and F10 from the console opens it again.
    Decided,
    /// Opened over a live game, as the runs' own is: there F10 is the
    /// menu's, and in a decided game the end window's.
    Posed,
}

/// **The rows of a run, each opening hidden by Escape and by `~`**: the
/// window that has the keys and its focus after each key, what the chat box
/// sends, and the menu's items pressed. Each column of `chains` is an
/// opening's, its first letter what stands before the first key and an
/// empty cell not compared. Answers the rows and those that part, or `None`
/// with no install.
fn run_rows<const N: usize>(
    openings: [Opening; N],
    chains: &[(&str, [&str; N])],
) -> Option<(usize, Vec<String>)> {
    use rondata::commands::Command;
    let (mut parted, mut rows) = (Vec::new(), 0);
    for (at, (name, end, keys)) in openings.into_iter().enumerate() {
        let mut fresh: Option<Driver> = None;
        for (hide, typed) in [("Escape", ""), ("`", "`")] {
            for (chain, wants) in chains {
                let want = wants[at];
                if want.is_empty() {
                    continue;
                }
                rows += 1;
                let mut d = match fresh.take() {
                    Some(d) => d,
                    None => {
                        let mut d = game()?;
                        if end == End::Decided {
                            d.app.world.runner.sim_mut_for_a_test().resign(0);
                            d.tick(1_100);
                            assert!(d.app.end.open);
                        }
                        d
                    }
                };
                all_shut(&mut d);
                // The console, then the end window, then the rest: the run's
                // order, since the end window takes a `~` pressed over it.
                press_named(&mut d, "`");
                assert!(d.app.input.console, "{name}, {chain}: no console");
                if end == End::Posed {
                    d.app.end.exec(d.app.input.prefs.prefs);
                }
                for key in keys {
                    press_named(&mut d, key);
                }
                let up = (d.app.input.console, d.app.end.open);
                assert_eq!(up, (true, end != End::No), "{name}, {chain}: {hide}");
                press_named(&mut d, hide);
                (d.app.issued, d.app.minted) = (Vec::new(), Vec::new());
                let mut got = String::from(stood(&d));
                // The menu stands, whatever is over it.
                // The stack holds four, the end window one of them (§122.6).
                let held = &keys[..keys.len().min(4 - usize::from(end != End::No))];
                let menu = end != End::Decided && held.contains(&"F10");
                if d.app.input.menu != menu {
                    got.push_str("(menu shut)");
                }
                let mut was = want.chars().next().unwrap_or('.');
                // The `~` that hides the console types in the box that is
                // modal, and in none under another window.
                let mut text = if was == 'C' { typed } else { "" }.to_string();
                let (mut sends, mut items) = (Vec::new(), 0);
                for (key, now) in chain.split(' ').zip(want.chars().skip(1)) {
                    press_named(&mut d, key);
                    got.push(stood(&d));
                    match (was, key) {
                        ('C', "a") => text += "a",
                        ('C', "Space") => text += " ",
                        ('C', "Enter") if !text.is_empty() => {
                            sends.push(format!("<All> {}", std::mem::take(&mut text)));
                        }
                        ('C', _) if now != 'C' => text.clear(),
                        ('R', "Enter" | "Space") => items += 1,
                        _ => {}
                    }
                    was = now;
                }
                let cmds = d.app.issued.iter().chain(&d.app.minted);
                let sent: Vec<String> = cmds
                    .flat_map(|(_, _, c)| c)
                    .filter_map(|c| match c {
                        Command::Chat { text, .. } => Some(text.clone()),
                        _ => None,
                    })
                    .collect();
                let pressed = d.app.menu_pressed.len();
                if (got.as_str(), &sent, pressed) != (want, &sends, items) {
                    parted.push(format!(
                        "{name} hidden by {hide}, {chain}: {got} {sent:?} {pressed}, for {want} {sends:?} {items}"
                    ));
                }
                // Left once, an Enter on the page starts another game.
                if !got.contains('L') {
                    fresh = Some(d);
                }
            }
        }
    }
    Some((rows, parted))
}

/// The run's rows compared, and how many.
fn all_agree(ran: Option<(usize, Vec<String>)>, count: usize) {
    let Some((rows, parted)) = ran else {
        return;
    };
    assert_eq!(rows, count);
    assert!(
        parted.is_empty(),
        "{} of {rows} rows part: {parted:#?}",
        parted.len()
    );
}

/// **A window opened over the end window has the keys** (item 5712,
/// `docs/CLIENT_INPUT.md` §122.6; F38, F41), and its close gives the end
/// window's focus back, on Examine Map. The rows are the original's own
/// handlers run on run1923b's packet (`pass-1242/reader-d/end_over.py`, the
/// chat box and the overview, 48; `under_q.py`, the menu, 24). The run's end
/// window stands on a stub after its act; here it shuts. **Red first**: 72
/// of 72, and Enter in the chat box left the game.
#[test]
fn a_window_over_the_end_window_has_the_keys() {
    let ran = run_rows(
        [
            ("the chat box", End::Decided, &["F10", "s-Enter"]),
            ("the overview", End::Decided, &["F10", "F9"]),
            ("the menu", End::Posed, &["F10"]),
        ],
        &[
            ("a", ["CC", "DD", "MM"]),
            ("Enter", ["Cx", "DD", "Mx"]),
            ("Escape", ["Cx", "Dx", "Mx"]),
            ("Space", ["CC", "DD", "MM"]),
            ("Tab", ["CC", "DD", "MM"]),
            ("F9", ["CC", "Dx", "MM"]),
            ("F10", ["Cx", "DD", "Mx"]),
            ("a Enter", ["CCx", "DDD", "MMx"]),
            ("Escape Space", ["Cx.", "Dx.", "Mx."]),
            ("Escape Enter", ["CxL", "DxL", "MxL"]),
            ("Escape Escape", ["Cx.", "Dx.", "Mx."]),
            ("Enter Enter", ["CxL", "DDD", "MxL"]),
        ],
    );
    all_agree(ran, 72);
}

/// **Ctrl Q's no gives back the menu it was asked over** (item 5712,
/// `docs/CLIENT_INPUT.md` §81.6; F38), the focus on Return to Game. The rows
/// are the original's own handlers run on run1923b's packet
/// (`pass-1242/reader-d/under_q.py`): the question over a standing menu, 24,
/// and over the menu over the end window, 24. The run's `issue_quit` is a
/// stub; here a yes is the page. From the menu's own Quit Game the menu is
/// released first (`MainMenu::on_modal_end@0059a1a0`), and the no is the
/// game's. **Red first**: the 24 over the menu
/// alone, which the asking shut, 8 of them by the window with the keys.
#[test]
fn ctrl_q_s_no_gives_the_menu_back() {
    let ran = run_rows(
        [
            ("over the menu", End::No, &["F10", "c-q"]),
            ("over both", End::Posed, &["F10", "c-q"]),
        ],
        &[
            ("a", ["00", "00"]),
            ("Enter", ["0L", "0L"]),
            ("Escape", ["0R", "0R"]),
            ("Space", ["00", "00"]),
            ("Tab", ["00", "00"]),
            ("F9", ["00", "00"]),
            ("F10", ["00", "00"]),
            ("a Enter", ["00L", "00L"]),
            ("Escape Space", ["0R.", "0Rx"]),
            ("Escape Enter", ["0R.", "0Rx"]),
            ("Escape Escape", ["0R.", "0Rx"]),
            ("Enter Enter", ["0L", "0L"]),
        ],
    );
    all_agree(ran, 48);
    let Some(mut d) = game() else {
        return;
    };
    d.app.input.selection.clear();
    let mut got = String::new();
    for key in ["F10", "Up", "Enter", "Escape"] {
        press_named(&mut d, key);
        got.push(stood(&d));
    }
    assert_eq!(got, "RMY.", "from the menu's own Quit Game");
}

/// **Every other pair stands in the order it opened** (item 5712,
/// `docs/CLIENT_INPUT.md` §122.6): the chat box, the overview and the menu
/// over one another in a live game, and three deep. The rows are the
/// original's own handlers run on run1923b's packet
/// (`item-5712/pairs.py`, 312 rows; its openings that need two boxes, or one
/// menu stacked twice, are not ours'). **Red first**: 114 of 216.
#[test]
fn the_windows_stand_in_the_order_they_opened() {
    let ran = run_rows(
        [
            ("menu, chat", End::No, &["F10", "s-Enter"]),
            ("chat, menu", End::No, &["s-Enter", "F10"]),
            ("menu, overview", End::No, &["F10", "F9"]),
            ("overview, menu", End::No, &["F9", "F10"]),
            ("chat, overview", End::No, &["s-Enter", "F9"]),
            ("menu, chat, question", End::No, &["F10", "s-Enter", "c-q"]),
            ("end, chat, menu", End::Posed, &["s-Enter", "F10"]),
            ("end, chat, question", End::Posed, &["s-Enter", "c-q"]),
            ("end, question, chat", End::Posed, &["c-q", "s-Enter"]),
        ],
        &[
            ("a", ["CC", "MM", "DD", "MM", "DD", "00", "MM", "00", "CC"]),
            (
                "Enter",
                ["CR", "MC", "DD", "MD", "DD", "0L", "MC", "0L", "CY"],
            ),
            (
                "Escape",
                ["CR", "MC", "DR", "MD", "DC", "0C", "MC", "0C", "CY"],
            ),
            (
                "Space",
                ["CC", "MM", "DD", "MM", "DD", "00", "MM", "00", "CC"],
            ),
            (
                "Tab",
                ["CC", "MM", "DD", "MM", "DD", "00", "MM", "00", "CC"],
            ),
            ("F9", ["CC", "MM", "DR", "MM", "DC", "00", "MM", "00", "CC"]),
            (
                "F10",
                ["CR", "MC", "DD", "MD", "DD", "00", "MC", "00", "CY"],
            ),
            (
                "a Enter",
                [
                    "CCR", "MMC", "DDD", "MMD", "DDD", "00L", "MMC", "00L", "CCY",
                ],
            ),
            (
                "Escape Space",
                [
                    "CR.", "MCC", "DR.", "MDD", "DCC", "0CC", "MCC", "0CC", "CYL",
                ],
            ),
            (
                "Escape Enter",
                [
                    "CR.", "MC.", "DR.", "MDD", "DC.", "0CR", "MCx", "0Cx", "CYL",
                ],
            ),
            (
                "Escape Escape",
                [
                    "CR.", "MC.", "DR.", "MD.", "DC.", "0CR", "MCx", "0Cx", "CYx",
                ],
            ),
            (
                "Enter Enter",
                ["CR.", "MC.", "DDD", "MDD", "DDD", "0L", "MCx", "0L", "CYL"],
            ),
        ],
    );
    all_agree(ran, 216);
}

/// **The stack holds four windows, and a fifth opens nothing** (item 5734,
/// `docs/CLIENT_INPUT.md` §122.6; F38): `Window::set_modal@00a55460`
/// refuses it, whichever is asked last over the end window, and the
/// topmost of the four keeps the keys. The rows are the original's own
/// handlers run on run1923b's packet (`pass-1243/reader-f/deep.py`, 72
/// rows, and `item-5734/deep2.py`, those and the `~`'s); four in a live
/// game stand, all of them. **Red first**: 42 of the 48 of a fifth, all but
/// a letter, Space and Enter with the chat box the fifth, whose line ours
/// opens in the screen under it.
#[test]
fn a_fifth_window_does_not_open() {
    let ran = run_rows(
        [
            ("four live", End::No, &["F10", "s-Enter", "F9", "c-q"]),
            (
                "the question fifth",
                End::Posed,
                &["s-Enter", "F9", "F10", "c-q"],
            ),
            (
                "the menu fifth",
                End::Posed,
                &["c-q", "s-Enter", "F9", "F10"],
            ),
            (
                "the chat box fifth",
                End::Posed,
                &["c-q", "F10", "F9", "s-Enter"],
            ),
            (
                "the overview fifth",
                End::Posed,
                &["c-q", "F10", "s-Enter", "F9"],
            ),
        ],
        &[
            ("Escape", ["0D", "MD", "DC", "DR", "CR"]),
            ("Escape Escape", ["0DC", "MDC", "DCY", "DRY", "CRY"]),
            (
                "Escape Escape Escape",
                ["0DCR", "MDCx", "DCYx", "DRYx", "CRYx"],
            ),
            ("Enter", ["0L", "MD", "DD", "DD", "CR"]),
            ("Space", ["00", "MM", "DD", "DD", "CC"]),
            ("a", ["00", "MM", "DD", "DD", "CC"]),
        ],
    );
    all_agree(ran, 60);
}

/// Which window is modal, by its name, or `-`.
fn modal_name(d: &Driver) -> String {
    let of = d.app.modal();
    of.map_or("-".into(), |m| format!("{m:?}"))
}

/// **F11 opens the Options window and the game stands under it** (item
/// 5735, `docs/CLIENT_INPUT.md` §162.5). The rows are
/// `pass-1243/runner-5/opts1.py`'s on run1923b's and run1629's packets: F11
/// alone of 380 keys sets `show_optionswin`, or the menu's Options; an armed
/// pick is dropped; nothing under the menu, ctrl Q's question or the chat
/// line; no frame runs under it, in a solo game or a playback, and one does
/// at the next pass once it shuts. **Red first** on the base, where F11
/// opened nothing; with the opening alone stubbed out, 19 of the 27 rows.
#[test]
fn f11_opens_the_options_and_the_game_stands() {
    let Some(mut d) = game() else {
        return;
    };
    let mut parted: Vec<String> = Vec::new();
    let mut rows = 0;
    let mut row = |what: String, ours: String, want: &str| {
        rows += 1;
        if ours != want {
            parted.push(format!("{what}: {ours}, for {want}"));
        }
    };
    for playback in [false, true] {
        let of = if playback { "a playback" } else { "solo" };
        if playback {
            d.app.view_playback().expect("the game's own file plays");
            assert!(d.app.playing_back());
            frames_in(&mut d, 1_000);
        }
        for shut in [NamedKey::Escape, NamedKey::Enter] {
            all_shut(&mut d);
            d.app.input.garrisoning = true;
            d.key(named(NamedKey::F11));
            row(format!("{of}: F11"), modal_name(&d), "Options");
            row(
                format!("{of}: F11, the pick armed"),
                d.app.input.garrisoning.to_string(),
                "false",
            );
            let ran = frames_in(&mut d, 1_000);
            row(format!("{of}: its frames"), ran.to_string(), "0");
            d.key(named(shut));
            row(format!("{of}: {shut:?}"), modal_name(&d), "-");
            let on = frames_in(&mut d, 1_000) > 0;
            row(format!("{of}: after {shut:?}"), on.to_string(), "true");
        }
        all_shut(&mut d);
        d.key(named(NamedKey::F10));
        d.key(named(NamedKey::ArrowDown));
        d.key(named(NamedKey::Enter));
        row(format!("{of}: the menu's item"), modal_name(&d), "Options");
    }
    // F11 whole and alone.
    let mods = |shift, ctrl, alt| input::Mods { shift, ctrl, alt };
    all_shut(&mut d);
    let letters = ('a'..='z').chain('0'..='9').map(|c| ch(&c.to_string()));
    let functions = [
        NamedKey::F1,
        NamedKey::F2,
        NamedKey::F5,
        NamedKey::F9,
        NamedKey::F10,
        NamedKey::F11,
        NamedKey::F12,
        NamedKey::Tab,
        NamedKey::Space,
        NamedKey::Enter,
        NamedKey::Escape,
    ];
    let keys: Vec<Key> = letters.chain(functions.map(named)).collect();
    let mut opens = Vec::new();
    for n in 0..8 {
        let with = mods(n & 1 != 0, n & 2 != 0, n & 4 != 0);
        for key in &keys {
            // Alt S and alt L write and read a file.
            if n >= 4 && (*key == ch("s") || *key == ch("l")) {
                continue;
            }
            press(&mut d, key, with);
            if modal_name(&d) == "Options" {
                opens.push(format!("{n} {key:?}"));
            }
            all_shut(&mut d);
            d.app.input.selection.clear();
        }
    }
    row(
        "the keys that open it".into(),
        opens.join(", "),
        "0 Named(F11)",
    );
    // Under another window it is that window's.
    for (under, key) in [("Menu", NamedKey::F10), ("Chat", NamedKey::Enter)] {
        d.key(named(key));
        d.key(named(NamedKey::F11));
        row(format!("under {under}"), modal_name(&d), under);
        all_shut(&mut d);
    }
    // A diplomacy screen has the key (`item-5735/f11_modal.py`, both
    // screens, each modal).
    d.key(named(NamedKey::F9));
    d.key(named(NamedKey::F11));
    row("under the overview".into(), modal_name(&d), "Diplomacy");
    all_shut(&mut d);
    d.ctrl_q();
    d.key(named(NamedKey::F11));
    row("under the question".into(), modal_name(&d), "Quit");
    let n = parted.len();
    assert!(parted.is_empty(), "{n} of {rows} rows part: {parted:#?}");
}

/// The middle of the Options window's `spot` on the screen, its tab open.
fn option_at(d: &Driver, spot: optionswin::Spot) -> (i32, i32) {
    let size = d.app.size().expect("the driver has a size");
    let all = d.app.options.spots(size);
    let (_, r) = all.into_iter().find(|s| s.0 == spot).expect("laid");
    (r.x + r.w / 2, r.y + r.h / 2)
}

/// The control's place in the window by its name and id.
fn option(d: &Driver, name: &str, id: i32) -> usize {
    let mut all = d.app.options.controls.iter();
    all.position(|c| c.name == name && c.id == id)
        .unwrap_or_else(|| panic!("{name} {id} is not laid"))
}

/// A control set by the mouse alone, on its own tab: a box clicked, a
/// slider pressed where its caret stands at `value`.
fn set_option(d: &mut Driver, name: &str, id: i32, value: i32) {
    use optionswin::{Kind, Spot};
    let n = option(d, name, id);
    let c = d.app.options.controls[n].clone();
    let (x, y) = option_at(d, Spot::Tab(c.tab));
    d.click(MouseButton::Left, x, y);
    let (mut x, y) = option_at(d, Spot::Control(n));
    if let Kind::Slider { min, max, caret } = c.kind {
        x += caret / 2 - c.at.w / 2 + (c.at.w - caret) * (value - min) / (max - min);
    }
    d.click(MouseButton::Left, x, y);
    assert_eq!(d.app.options.controls[n].value, value, "{name} {id}");
}

/// The window opened on a fresh profile, a tab's controls all off or 0 as
/// the run posed them.
fn options_posed(d: &mut Driver, off: optionswin::Tab) {
    all_shut(d);
    d.app.input.prefs = rondata::prefs::Prefs::FRESH;
    d.app.options.staged = None;
    d.app.options.profile = optionswin::Profile::default();
    d.key(named(NamedKey::F11));
    assert_eq!(modal_name(d), "Options");
    let all = d.app.options.controls.iter_mut();
    all.filter(|c| c.tab == off).for_each(|c| c.value = 0);
}

fn press_option(d: &mut Driver, button: optionswin::Button) {
    let (x, y) = option_at(d, optionswin::Spot::Button(button));
    d.click(MouseButton::Left, x, y);
}

/// The orders the window sent.
fn sent(d: &mut Driver) -> Vec<rondata::commands::Command> {
    let all = std::mem::take(&mut d.app.issued);
    all.into_iter().flat_map(|(_, _, c)| c).collect()
}

/// **OK sends the leader's options** (item 5735, `docs/ORDERS.md` §42.5):
/// the two tabs' 31 controls, each set by the mouse alone over a tab
/// otherwise off, and OK. The columns are `opts2-run1629.txt`'s (the same
/// on run1923b): `peasants`, `peasants_wait`, `buildings`, the mask and its
/// `flags` word in the `0x49`, and the profile's bits, its Game tab's from
/// `0x1e201015` and its Control tab's from `0x1f0e5055`. The speed's order
/// goes first. **Red** with the opening stubbed out, and on all 37 rows with
/// one bit of the mask moved.
#[test]
fn the_options_window_s_ok_sends_the_leader_s_options() {
    use optionswin::{Button, Tab};
    use rondata::commands::{Command, encode};
    type Row = (&'static str, i32, i32, [i32; 3], u8, u32);
    const GAME: [Row; 31] = [
        ("game_speed", -1, 1, [0, 0, 0], 0, 0),
        ("game_speed", -1, 3, [0, 0, 0], 0, 0),
        ("diff_level", -1, 1, [0, 0, 0], 0, 0),
        ("diff_level", -1, 3, [0, 0, 0], 0, 0),
        ("message_detail", -1, 1, [0, 0, 0], 0, 0),
        ("message_detail", -1, 3, [0, 0, 0], 0, 0),
        ("message_duration", -1, 1, [0, 0, 0], 0, 0),
        ("message_duration", -1, 3, [0, 0, 0], 0, 0),
        ("auto_peasants", 3, 1, [3, 0, 0], 0, 0),
        ("auto_peasants", 2, 1, [2, 0, 0], 0, 0),
        ("auto_peasants", 0, 1, [0, 0, 0], 0, 0),
        ("auto_peasants", 1, 1, [1, 0, 0], 0, 0),
        ("auto_peasants_timing", -1, 1, [0, 1, 0], 0, 0),
        ("auto_peasants_timing", -1, 3, [0, 3, 0], 0, 0),
        ("building_stances", 0, 1, [0, 0, 0], 0, 0),
        ("building_stances", 1, 1, [0, 0, 1], 0, 0),
        ("building_stances", 2, 1, [0, 0, 2], 0, 0),
        ("building_stances", 3, 1, [0, 0, 3], 0, 0),
        ("building_stances", 4, 1, [0, 0, 4], 0, 0),
        ("building_stances", 5, 1, [0, 0, 5], 0, 0),
        ("advanced_menu", -1, 1, [0, 0, 0], 0, 0x2),
        ("friend_foe_color", -1, 1, [0, 0, 0], 0, 0x100),
        ("auto_transport", -1, 1, [0, 0, 0], 0x02, 0x4000),
        ("craft_as_group", -1, 1, [0, 0, 0], 0x01, 0x8000),
        ("research_progress_bars", -1, 1, [0, 0, 0], 0, 0x40),
        ("names_on_zoom_out", -1, 1, [0, 0, 0], 0, 0x4_0000),
        ("start_paused", -1, 1, [0, 0, 0], 0, 0x1_0000),
        ("auto_deploy", -1, 1, [0, 0, 0], 0x08, 0x8_0000),
        ("auto_all_clear", -1, 1, [0, 0, 0], 0x20, 0x80_0000),
        ("always_combine", -1, 1, [0, 0, 0], 0, 0x2_0000),
        ("record_games", -1, 1, [0, 0, 0], 0, 0x100_0000),
    ];
    // Under the Control tab's rows the Game tab is as it opened.
    const FRESH: [i32; 3] = [0, 2, 0];
    const CONTROL: [Row; 6] = [
        ("left_click_interface", -1, 1, FRESH, 0x0a, 0x400),
        ("one_click_garrison", -1, 1, FRESH, 0x0a, 0x200),
        ("right_click_execute", -1, 1, FRESH, 0x0a, 0x20),
        ("drag_military", -1, 1, FRESH, 0x0a, 0x20_0000),
        ("scroll_speed", -1, 1, FRESH, 0x0a, 0),
        ("scroll_speed", -1, 3, FRESH, 0x0a, 0),
    ];
    let Some(mut d) = game() else {
        return;
    };
    // The leader's order as the package has it.
    let wire = |[peasants, wait, buildings]: [i32; 3], mask: u8| {
        let flags = if mask & 0x20 != 0 { 0 } else { 2 };
        let words = [
            0,
            peasants,
            wait,
            buildings,
            0x20,
            4,
            flags,
            i32::from(mask),
        ];
        let mut b = vec![0x49];
        b.extend(words.iter().flat_map(|w| w.to_le_bytes()));
        b
    };
    let (mut parted, mut rows) = (Vec::new(), 0);
    let game_tab = GAME.iter().map(|r| (Tab::Game, 0x1e20_1015, r));
    let control = CONTROL.iter().map(|r| (Tab::Control, 0x1f0e_5055, r));
    for (tab, base, &(name, id, value, words, mask, bit)) in game_tab.chain(control) {
        rows += 1;
        options_posed(&mut d, tab);
        let stood = i32::from(d.app.world.speed);
        set_option(&mut d, name, id, value);
        press_option(&mut d, Button::Ok);
        assert_eq!(modal_name(&d), "-", "{name}: OK left the window");
        let cmds = sent(&mut d);
        let took = d.app.world.speed;
        // The next row's package is another turn's.
        assert!(frames_in(&mut d, 500) > 0, "{name}: no turn after OK");
        let speed = match name {
            "game_speed" => value,
            _ if tab == Tab::Game => 0,
            _ => stood,
        };
        let bytes = cmds.get(1).map(|c| encode(std::slice::from_ref(c)));
        let p = d.app.options.profile;
        let of = |n: &str, off: i32| if name == n { value } else { off };
        let (length, scroll, detail) = match tab {
            Tab::Game => (of("message_duration", 0), 6, of("message_detail", 0)),
            _ => (p.message_length, of("scroll_speed", 0), d.app.verbosity),
        };
        let ours = (
            cmds.len() == 2 && cmds[0] == (Command::SpeedSet { speed }),
            i32::from(took) == speed,
            bytes == Some(wire(words, mask)),
            d.app.input.prefs.prefs == base | bit,
            (p.message_length, p.scroll_speed, d.app.verbosity) == (length, scroll, detail),
        );
        if ours != (true, true, true, true, true) {
            parted.push(format!("{name} {id} = {value}: {ours:?} {cmds:x?}"));
        }
    }
    let n = parted.len();
    assert!(parted.is_empty(), "{n} of {rows} rows part: {parted:#?}");

    // The order's own frame writes the leader's record, not the window.
    options_posed(&mut d, Tab::Control);
    set_option(&mut d, "auto_peasants", 3, 1);
    press_option(&mut d, Button::Ok);
    let idle = |d: &Driver| d.app.world.runner.sim().roster.leader_options[0].peasants;
    assert_ne!(idle(&d), 3, "OK wrote the simulation");
    frames_in(&mut d, 1_000);
    assert_eq!(idle(&d), 3, "the order did not reach the leader");

    // It opens on what was sent, Cancel sends nothing and keeps nothing,
    // and Reset sends the profile's defaults with the window still up.
    all_shut(&mut d);
    d.key(named(NamedKey::F11));
    let set = |d: &Driver, id| d.app.options.controls[option(d, "auto_peasants", id)].value;
    assert_eq!((set(&d, 3), set(&d, 0)), (1, 0));
    set_option(&mut d, "auto_peasants", 2, 1);
    press_option(&mut d, Button::Cancel);
    assert_eq!((modal_name(&d), sent(&mut d).len()), ("-".into(), 0));
    d.key(named(NamedKey::F11));
    assert_eq!((set(&d, 3), set(&d, 2)), (1, 0));
    press_option(&mut d, Button::Reset);
    assert_eq!((modal_name(&d), set(&d, 0)), ("Options".into(), 1));
    let fresh = rondata::prefs::Prefs::FRESH;
    assert_eq!(sent(&mut d), [fresh.issue_leader_option(0)]);
    assert_eq!(frames_in(&mut d, 500), 0, "the game went on under Reset");
}

/// **F11: Map Scroll Speed sets the pan** (item 5752, `docs/CLIENT_INPUT.md`
/// §77.11): each of the slider's 13 values set by the mouse and OK pressed, a
/// held arrow then moves the window's camera across a present of 67 ms as
/// `Camera::check_scroll@008440f0` moved run1923b's.
#[test]
fn the_options_window_s_scroll_speed_sets_the_pan() {
    use optionswin::{Button, Tab};
    const AT_67_MS: [f32; 13] = [
        67.197, 101.813, 152.720, 183.264, 203.626, 223.989, 254.533, 305.440, 356.346, 407.253,
        610.879, 814.505, 1018.132,
    ];
    let Some(mut d) = game() else {
        return;
    };
    let mut parted = Vec::new();
    for (value, want) in (0..).zip(AT_67_MS) {
        options_posed(&mut d, Tab::Control);
        set_option(&mut d, "scroll_speed", -1, value);
        press_option(&mut d, Button::Ok);
        assert_eq!(modal_name(&d), "-", "{value}: OK left the window");
        d.move_to(960, 540);
        (d.app.camera.loc_x, d.app.camera.loc_y) = (6_000.0, 6_000.0);
        let now = d.app.bare.as_ref().unwrap().ms;
        d.tick(now + 1);
        d.down(named(NamedKey::ArrowRight));
        d.tick(now + 68);
        d.up(named(NamedKey::ArrowRight));
        let ours = d.app.camera.loc_x - 6_000.0;
        if (ours - want).abs() > 0.003 {
            parted.push((value, want, ours));
        }
    }
    assert!(parted.is_empty(), "{} of 13 part: {parted:?}", parted.len());
}

/// **The two tabs are laid as the install lays them, 31 controls**, and
/// the difficulty's writes nothing (item 5735; DECISIONS 220 §5): the
/// original writes it into the running game with no command, which waits
/// for a word. Set to each of its six and OK pressed, the orders, the
/// profile and the simulation's own difficulty are what they were.
#[test]
fn the_options_window_s_difficulty_is_laid_and_writes_nothing() {
    use optionswin::{Button, Tab};
    let Some(mut d) = game() else {
        return;
    };
    let laid = |d: &Driver, tab| {
        let all = d.app.options.controls.iter();
        all.filter(|c| c.tab == tab).count()
    };
    assert_eq!((laid(&d, Tab::Game), laid(&d, Tab::Control)), (26, 5));
    // The window is centred; three places worked by hand from the layout.
    let corner = |d: &Driver, name: &str, id| {
        let at = d.app.options.controls[option(d, name, id)].at;
        (at.x, at.y)
    };
    assert_eq!(corner(&d, "building_stances", 5), (75, 343));
    assert_eq!(corner(&d, "game_speed", -1), (502, 233));
    assert_eq!(corner(&d, "drag_military", -1), (343, 269));
    let whole = |d: &mut Driver, level: Option<i32>| {
        options_posed(d, Tab::Control);
        if let Some(v) = level {
            set_option(d, "diff_level", -1, v);
        }
        press_option(d, Button::Ok);
        let difficulty = d.app.world.runner.sim().ai.lobby.difficulty;
        let (prefs, profile) = (d.app.input.prefs, d.app.options.profile);
        (sent(d), difficulty, prefs, profile)
    };
    let untouched = whole(&mut d, None);
    for v in 0..=5 {
        assert_eq!(whole(&mut d, Some(v)), untouched, "the slider at {v}");
    }
}

/// **A solo game opens on a tip, and waits under it** (item 5736,
/// `docs/CLIENT_INPUT.md` §162.5; DECISIONS 219 §1). The starts are
/// `pass-1242/runner-6/r5697b.py`'s (`Game::run@00584590`'s five tests on
/// two packets) that a game of ours can have, 6 of its 12: a solo game, a
/// playback and a start revealed, each with the profile's `show_tips` 1 and
/// 0. The other six are a network game's, a campaign's and
/// `semaphore[1] & 8`'s. Show Tips opens it whatever the profile says.
/// **Red first** on the base: nothing opened it.
#[test]
fn a_solo_game_opens_on_a_tip() {
    let mut parted: Vec<String> = Vec::new();
    let mut rows = 0;
    let mut row = |what: String, ours: String, want: &str| {
        rows += 1;
        if ours != want {
            parted.push(format!("{what}: {ours}, for {want}"));
        }
    };
    for start in ["a solo game", "a playback", "a start revealed"] {
        for show in [true, false] {
            let Some(mut d) = Driver::page() else {
                return;
            };
            if start == "a start revealed" {
                d.app.world.fog = None;
            }
            d.app.tips.show = show && start != "a playback";
            d.start();
            if start == "a playback" {
                d.tick(0);
                frames_in(&mut d, 5_000);
                d.app.tips.show = show;
                d.app.view_playback().expect("the game's own file plays");
                assert!(d.app.playing_back());
            }
            let of = format!("{start}, show_tips {}", i32::from(show));
            let (opens, stands) = if show {
                ("Tips", "true")
            } else {
                ("-", "false")
            };
            row(of.clone(), modal_name(&d), opens);
            let at = d.app.bare.map_or(0, |b| b.ms);
            d.tick(at + 1);
            let stood = frames_in(&mut d, 1_000) == 0;
            row(format!("{of}: the game waits"), stood.to_string(), stands);
            d.key(named(NamedKey::Escape));
            if !show {
                // The empty selection's Escape is the menu's.
                all_shut(&mut d);
            }
            row(format!("{of}: shut"), modal_name(&d), "-");
            let on = frames_in(&mut d, 1_000) > 0;
            row(format!("{of}: it goes on"), on.to_string(), "true");
            all_shut(&mut d);
            d.key(named(NamedKey::F10));
            let (x, y) = d.menu_button(gamemenu::Item::Tips);
            d.click(MouseButton::Left, x, y);
            row(format!("{of}: Show Tips"), modal_name(&d), "Tips");
        }
    }
    let n = parted.len();
    assert!(parted.is_empty(), "{n} of {rows} rows part: {parted:#?}");
}

/// The middle of the tips' window's `spot` on the screen.
fn tip_at(d: &Driver, spot: tipwin::Spot) -> (i32, i32) {
    let size = d.app.size().expect("the driver has a size");
    let all = d.app.tips.spots(size);
    let &(_, _, r) = all.iter().find(|s| s.0 == spot).expect("laid");
    (r.x + r.w / 2, r.y + r.h / 2)
}

/// `r5697b.py`'s 26 rows of the tips' window, the same on both packets: the
/// key or the button (`!`, its box unchecked first), `tip_index` before and
/// after, `show_tips` after, and whether the window is shut.
const TIP_KEYS: [(&str, i32, i32, bool, bool); 26] = [
    ("Enter", 0, 1, true, true),
    ("Enter", 5, 6, true, true),
    ("Enter", 76, 0, true, true),
    ("Escape", 0, 1, true, true),
    ("Escape", 5, 6, true, true),
    ("Escape", 76, 0, true, true),
    ("Space", 0, 0, true, false),
    ("Space", 5, 5, true, false),
    ("Space", 76, 76, true, false),
    ("F10", 0, 0, true, false),
    ("F10", 5, 5, true, false),
    ("F10", 76, 76, true, false),
    ("Left", 0, 0, true, false),
    ("Left", 5, 5, true, false),
    ("Left", 76, 76, true, false),
    ("!Enter", 5, 6, false, true),
    ("close", 0, 1, true, true),
    ("close", 5, 6, true, true),
    ("close", 76, 0, true, true),
    ("prevtip", 0, 76, true, false),
    ("prevtip", 5, 4, true, false),
    ("prevtip", 76, 75, true, false),
    ("nexttip", 0, 1, true, false),
    ("nexttip", 5, 6, true, false),
    ("nexttip", 76, 0, true, false),
    ("!close", 5, 6, false, true),
];

/// **The tips' window's keys and buttons** (item 5736, `docs/CLIENT_INPUT.md`
/// §162.5): [`TIP_KEYS`], the box and the buttons by the mouse alone, and
/// nothing of them an order or an event of the game's.
#[test]
fn the_tips_window_s_keys_and_buttons_are_the_original_s() {
    let Some(mut d) = game() else {
        return;
    };
    let mut parted: Vec<String> = Vec::new();
    for (what, from, to, shows, shut) in TIP_KEYS {
        all_shut(&mut d);
        (d.app.tips.show, d.app.tips.index) = (true, from);
        d.app.tips_go();
        assert_eq!(modal_name(&d), "Tips");
        assert_eq!(d.app.tips.count(), 77, "the file's tips");
        let fed = d.app.fed.len();
        let name = what.trim_start_matches('!');
        if name != what {
            let (x, y) = tip_at(&d, tipwin::Spot::Show);
            d.click(MouseButton::Left, x, y);
            assert!(d.app.tips.show, "the box alone writes nothing");
        }
        match name {
            "close" | "prevtip" | "nexttip" => {
                let spot = match name {
                    "close" => tipwin::Spot::Close,
                    "prevtip" => tipwin::Spot::Previous,
                    _ => tipwin::Spot::Next,
                };
                let (x, y) = tip_at(&d, spot);
                d.click(MouseButton::Left, x, y);
            }
            key => press_named(&mut d, key),
        }
        let t = &d.app.tips;
        let sent = d.app.issued.len() + d.app.minted.len() + d.app.fed.len() - fed;
        let ours = (t.index, t.show, !t.open, sent);
        if ours != (to, shows, shut, 0) {
            parted.push(format!(
                "{what} at {from}: {ours:?}, for {:?}",
                (to, shows, shut, 0)
            ));
        }
    }
    let n = parted.len();
    assert!(parted.is_empty(), "{n} of 26 rows part: {parted:#?}");
}

/// How many of `tips_walk_run1629.tsv`'s rows ours parts on: 23 with no
/// focus (item 5751), none since item 5765 built it.
const TIPS_WALK_PARTED: usize = 0;

/// **The tips' window's focus** (item 5751, `docs/CLIENT_INPUT.md` §162.5;
/// run on two packets, the same): 80 rows, each key at each of the four
/// stops, and 29 of the mouse, which moves no focus. A stop is reached by
/// Tab alone, as the run reached it. Each row is `tip_index`, `show_tips`,
/// the box, whether the window is up and, where the row moved it, the focus.
#[test]
fn tab_walks_the_tips_window() {
    use tipwin::Spot;
    let Some(mut d) = game() else {
        return;
    };
    let spot = |name: &str| match name {
        "check" => Spot::Show,
        "prev" => Spot::Previous,
        "next" => Spot::Next,
        "close" => Spot::Close,
        other => panic!("no stop {other}"),
    };
    let stops = ["check", "prev", "next", "close"];
    let (mut parted, mut rows) = (Vec::new(), 0);
    let table = include_str!("../tips_walk_run1629.tsv").lines();
    for line in table.filter(|l| !l.starts_with('#')) {
        rows += 1;
        let f: Vec<&str> = line.split('\t').collect();
        let [from, acts, after, index, show, checked, window] = f[..] else {
            panic!("a row of seven: {line}");
        };
        all_shut(&mut d);
        (d.app.tips.show, d.app.tips.index) = (true, 5);
        d.app.tips_go();
        assert_eq!(modal_name(&d), "Tips");
        let tabs = stops.iter().position(|s| *s == from).expect("a stop");
        for _ in 0..tabs {
            press_named(&mut d, "Tab");
        }
        let close = tip_at(&d, Spot::Close);
        for act in acts.split(" | ") {
            let (what, on) = act.split_once(' ').expect("an act and its place");
            if what == "key" {
                let key = match on {
                    "ctrl Q" => "c-q".to_string(),
                    "pad 8" | "pad 2" => on[4..].to_string(),
                    k => k.replace("shift ", "s-"),
                };
                press_named(&mut d, &key);
                continue;
            }
            // The middle of Close is (420, 375) of the window.
            let (x, y) = match on {
                "off" => (5, 5),
                "tip" => (close.0 - 220, close.1 - 225),
                "ground" => (close.0 - 120, close.1),
                on => tip_at(&d, spot(on)),
            };
            d.move_to(x, y);
            match what {
                "ldown" => d.press(MouseButton::Left),
                "lup" => d.release(MouseButton::Left),
                "rdown" => d.press(MouseButton::Right),
                "rup" => d.release(MouseButton::Right),
                other => panic!("no act {other}"),
            }
        }
        let t = &d.app.tips;
        let ours = (
            t.index.to_string(),
            i32::from(t.show).to_string(),
            // A window that shut has left its box.
            i32::from(t.checked).to_string(),
            if t.open { "up" } else { "shut" },
        );
        let theirs = (index.into(), show.into(), checked.into(), window);
        let stands = t.focus == spot(after);
        if ours != theirs || !stands {
            parted.push(format!("{from}: {acts}: {ours:?} {stands}, for {theirs:?}"));
        }
    }
    let n = parted.len();
    assert_eq!(rows, 109);
    assert_eq!(n, TIPS_WALK_PARTED, "of {rows} rows part: {parted:#?}");
}

/// **The five controls of the tips' window stand in their art** (item 5765,
/// `docs/CLIENT_INPUT.md` §162.5; run on two packets, the same,
/// `pass-1244/runner-6/tipdraw.py`): the ground, the title's box, the
/// text's border, a button and the check, in the ten states the run drew.
/// Each state's pieces are laid here from `tips_draw_run1629.tsv` alone, by
/// a sampler and a blend of the test's own, and every pixel of the window
/// is ours' to two levels.
#[test]
fn the_tips_window_s_controls_stand_in_their_art() {
    use tipwin::Spot;
    let Some(mut d) = game() else {
        return;
    };
    let root = d.app.args.install.clone();
    let xml = std::fs::read_to_string(root.join("Data/interface.xml")).expect("the layout");
    let pages = ["TEX_CIV", "TEX_DIPLO", "TEX_WRAPPER_1"]
        .map(|id| (id, frame::load_page(&root, &xml, id).expect("the page")));
    let rows: Vec<Vec<&str>> = include_str!("../tips_draw_run1629.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect();
    all_shut(&mut d);
    (d.app.tips.show, d.app.tips.index) = (true, 5);
    d.app.tips_go();
    const W: usize = 496;
    const H: usize = 408;
    // Premultiplied, 0 to 255: a state's rows with its place at `(x, y)`.
    let lay = |out: &mut Vec<[f64; 4]>, state: &str, (x, y): (i32, i32)| {
        let mut n = 0;
        for f in rows.iter().filter(|f| f[0] == state) {
            n += 1;
            let v: Vec<i32> = f[2..]
                .iter()
                .map(|v| v.parse().expect("a number"))
                .collect();
            let page = pages.iter().find(|p| p.0 == f[1]).map(|p| &p.1);
            let tint = f64::from(v[8]) / 255.0 * if v[9] == 3 { 2.0 } else { 1.0 };
            for (dy, dx) in (0..v[7]).flat_map(|dy| (0..v[6]).map(move |dx| (dy, dx))) {
                // The texel's four neighbours, off the crop where they fall.
                let along = |at: i32, crop: i32, drawn: i32, from: i32| {
                    let s = (f64::from(at) + 0.5) * f64::from(crop) / f64::from(drawn) - 0.5;
                    (from + s.floor() as i32, s - s.floor())
                };
                let ((u, fu), (w, fw)) = (along(dx, v[2], v[6], v[0]), along(dy, v[3], v[7], v[1]));
                let mut c = [0.0, 0.0, 0.0, 255.0];
                if let Some(page) = page {
                    c = [0.0; 4];
                    for (du, dw) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                        let part = (if du == 0 { 1.0 - fu } else { fu })
                            * (if dw == 0 { 1.0 - fw } else { fw });
                        let at = |v: i32, n: usize| v.clamp(0, n as i32 - 1) as usize;
                        let i = at(w + dw, page.height) * page.width + at(u + du, page.width);
                        for (k, c) in c.iter_mut().enumerate() {
                            *c += part * f64::from(page.rgba[4 * i + k]);
                        }
                    }
                }
                let i = (y + v[5] + dy + 4) as usize * W + (x + v[4] + dx + 8) as usize;
                let a = c[3] / 255.0;
                for k in 0..3 {
                    out[i][k] = (c[k] * tint).min(255.0) * a + out[i][k] * (1.0 - a);
                }
                out[i][3] = c[3] + out[i][3] * (1.0 - a);
            }
        }
        assert!(n > 0, "no rows of {state}");
    };
    // The controls' own corners, the layout's.
    let (check, prev, next, close) = ((10, 325), (10, 360), (115, 360), (370, 360));
    let control = |x: i32, y: i32| {
        let within =
            |l: i32, t: i32, w: i32, h: i32| (l..l + w).contains(&x) && (t..t + h).contains(&y);
        if within(10, 324, 25, 22) {
            "check"
        } else if within(10, 360, 205, 30) && !within(110, 360, 5, 30) || within(370, 360, 100, 30)
        {
            "button"
        } else if within(30, 10, 420, 30) {
            "title"
        } else if within(25, 55, 430, 240) && !within(28, 58, 424, 234) {
            "border"
        } else {
            "ground"
        }
    };
    let button = ["Previous", "Previous under the pointer", "Previous held"];
    let boxes = [
        (
            "the box set, the focus on it (as it opens)",
            true,
            Spot::Show,
        ),
        ("the box clear, the focus on it", false, Spot::Show),
        ("the box set, the focus on Previous", true, Spot::Previous),
        (
            "the box clear, the focus on Previous",
            false,
            Spot::Previous,
        ),
    ];
    let mut parted = std::collections::BTreeMap::<&str, (usize, String)>::new();
    let mut seen = std::collections::BTreeSet::new();
    for (n, (look, (check_state, set, focus))) in button
        .iter()
        .flat_map(|b| boxes.iter().map(move |c| (b, *c)))
        .enumerate()
    {
        let mut theirs = vec![[0.0; 4]; W * H];
        lay(&mut theirs, "the window", (0, 0));
        lay(&mut theirs, look, prev);
        lay(&mut theirs, "Previous", next);
        lay(&mut theirs, "Close", close);
        lay(&mut theirs, check_state, check);
        let tips = &mut d.app.tips;
        (tips.checked, tips.focus) = (set, focus);
        tips.held = (*look == button[2]).then_some(Some(Spot::Previous));
        let pointed = (*look == button[1]).then_some(Spot::Previous);
        let ours = tips.image(None, pointed, false).expect("its art");
        assert_eq!((ours.w, ours.h), (W, H));
        for (i, (a, b)) in ours.rgba.chunks(4).zip(&theirs).enumerate() {
            let (x, y) = ((i % W) as i32 - 8, (i / W) as i32 - 4);
            let name = control(x, y);
            seen.insert(name);
            let alpha = f64::from(a[3]);
            let far = (0..3)
                .map(|k| (f64::from(a[k]) * alpha / 255.0 - b[k]).abs())
                .fold((alpha - b[3]).abs(), f64::max);
            if far > 2.0 {
                let first = || (0, format!("scene {n} at ({x}, {y}): {a:?}, for {b:?}"));
                parted.entry(name).or_insert_with(first).0 += 1;
            }
        }
        // The words: a button's stand on its middle, and 2 off it held.
        let worded = d.app.tips.image(None, pointed, true).expect("its words");
        let moved: Vec<(i32, i32)> = (0..W * H)
            .filter(|i| ours.rgba[4 * i..4 * i + 4] != worded.rgba[4 * i..4 * i + 4])
            .map(|i| ((i % W) as i32 - 8, (i / W) as i32 - 4))
            .collect();
        let of = |(x, y): (i32, i32), w: i32, h: i32| {
            let inside = |p: &&(i32, i32)| (x..x + w).contains(&p.0) && (y..y + h).contains(&p.1);
            let all: Vec<_> = moved.iter().filter(inside).collect();
            let (l, r) = (all.iter().map(|p| p.0).min(), all.iter().map(|p| p.0).max());
            (l.expect("words") - x, x + w - 1 - r.expect("words"))
        };
        let (left, right) = of(prev, 100, 30);
        let held = 2 * i32::from(*look == button[2]);
        // A shadow is one more to the right.
        assert!(
            (left - right - 2 * held).abs() <= 3,
            "{look}: {left} {right}"
        );
        assert!((of(check, 460, 20).0 - 30).abs() <= 2, "the check's words");
        let (left, right) = of((30, 10), 420, 30);
        assert!((left - right).abs() <= 3, "the title: {left} {right}");
    }
    assert_eq!(seen.len(), 5);
    assert!(parted.is_empty(), "of 5 controls: {parted:#?}");
}

/// The letters in each of the 77 tips' first line entry, its marks counted
/// (`pass-1243/runner-5/tips.py`: `IFaceTipWin::load_tip` whole on two
/// packets), and the three bulleted ones of tip 73.
const TIP_LETTERS: [usize; 77] = [
    194, 180, 234, 407, 288, 254, 429, 337, 342, 143, 222, 180, 373, 548, 62, 234, 155, 369, 248,
    155, 294, 279, 297, 253, 399, 200, 93, 112, 94, 234, 208, 235, 438, 279, 372, 366, 240, 134,
    304, 422, 330, 223, 389, 188, 270, 63, 117, 166, 457, 217, 456, 98, 250, 200, 331, 284, 215,
    408, 397, 94, 187, 586, 105, 172, 375, 247, 176, 442, 237, 212, 85, 101, 218, 188, 407, 201,
    252,
];
const TIP_73: [usize; 3] = [58, 91, 83];

/// The advances of `tip_size`'s face at 1280 wide and up, the 33 that 56
/// packets hold (`pass-1243/runner-5/glyphs.txt`).
const TIP_FACE: [(char, i32); 32] = [
    (' ', 4),
    ('(', 7),
    (')', 7),
    (',', 5),
    ('.', 5),
    ('9', 10),
    ('=', 12),
    ('A', 12),
    ('C', 12),
    ('S', 10),
    ('\\', 8),
    ('a', 9),
    ('b', 10),
    ('c', 8),
    ('d', 10),
    ('e', 9),
    ('f', 6),
    ('g', 9),
    ('h', 10),
    ('i', 5),
    ('k', 10),
    ('l', 5),
    ('m', 16),
    ('n', 11),
    ('o', 10),
    ('p', 10),
    ('r', 7),
    ('s', 8),
    ('t', 6),
    ('u', 10),
    ('v', 9),
    ('y', 9),
];

/// The words of tip `n` read straight off the file, a line entry each: the
/// letters without their marks, and whether each is a `[ ]` run's.
fn tip_in_the_file(xml: &str, n: usize) -> Vec<Vec<(char, bool)>> {
    let tips = &xml[xml.find("<TIPS").expect("the section")..];
    let entry = &tips[tips.find(&format!("\"T{n}\"")).expect("the entry")..];
    let from = entry.find("<STRING>").expect("its string") + "<STRING>".len();
    let text = &entry[from..entry.find("</STRING>").expect("its end")];
    let mut lines = Vec::new();
    for line in text.split("<BULLET/>") {
        let line = line.replace("&quot;", "\"").replace("&apos;", "'");
        let line = line.replace("&amp;", "&");
        let mut green = false;
        let mut out = Vec::new();
        for c in line.trim().chars() {
            match c {
                '[' | ']' => green = c == '[',
                '{' | '}' => {}
                c => out.push((if c == '\n' { ' ' } else { c }, green)),
            }
        }
        lines.push(out);
    }
    lines
}

/// **The 77 tips, shown as the original loads them** (item 5736): the count
/// of each one's letters is the run's; the words in the window, turned to by
/// Next, are the file's, in order, its marks not drawn, a `[ ]` run's alone
/// green; each line fits the box in the original's face.
#[test]
fn the_77_tips_are_shown_as_the_original_loads_them() {
    let Some(mut d) = game() else {
        return;
    };
    let install = d.app.args.install.clone();
    let help = rondata::help::Help::load(&install).expect("the help");
    let xml = std::fs::read(install.join("Data/help.xml")).expect("the file");
    let xml = String::from_utf8_lossy(&xml).replace("\r\n", "\n");
    let face = crate::selection::PlateFace::load_face(&install, "georgia.ttf", 18, 17, 21)
        .expect("the face");
    let parts: Vec<_> = (TIP_FACE.iter())
        .filter(|(c, w)| face.advance(*c) != Some(*w))
        .collect();
    assert!(parts.is_empty(), "the face's advances part: {parts:?}");
    all_shut(&mut d);
    (d.app.tips.show, d.app.tips.index) = (true, 0);
    d.app.tips_go();
    let (mut parted, mut tall, mut greens) = (Vec::new(), Vec::new(), 0);
    for (n, first) in TIP_LETTERS.into_iter().enumerate() {
        assert_eq!(d.app.tips.index, n as i32);
        let entry = help.entry(&format!("TIPS/T{n}")).expect("the entry");
        let bulleted = |l: &String| l.strip_prefix("• ").map_or(l.len(), str::len);
        let letters: Vec<usize> = entry.iter().map(bulleted).collect();
        let mut theirs = vec![first];
        theirs.extend(TIP_73.into_iter().filter(|_| n == 73));
        // The lines as shown, joined again at their breaks.
        let mut shown: Vec<Vec<(char, bool)>> = Vec::new();
        for line in &d.app.tips.lines {
            let bullet = line[0].words == "•";
            if bullet || shown.is_empty() {
                shown.push(Vec::new());
            }
            let last = shown.last_mut().expect("one");
            if !last.is_empty() {
                last.push((' ', false));
            }
            for run in line.iter().skip(usize::from(bullet)) {
                last.extend(run.words.chars().map(|c| (c, run.green)));
                let end = run.x + face.text_width(&run.words).expect("its letters");
                assert!(end <= 420, "tip {n}: a line {end} wide");
            }
        }
        let file = tip_in_the_file(&xml, n);
        greens += usize::from(file.iter().flatten().any(|l| l.1));
        // A space has no ink.
        let seen = |all: &[Vec<(char, bool)>]| -> Vec<Vec<(char, bool)>> {
            let ink = |&(c, green): &(char, bool)| (c, green && c != ' ');
            all.iter().map(|l| l.iter().map(ink).collect()).collect()
        };
        if letters != theirs || seen(&shown) != seen(&file) {
            parted.push(format!("tip {n}: {letters:?}, for {theirs:?}"));
        }
        if d.app.tips.lines.len() * 21 > 230 {
            tall.push((n, d.app.tips.lines.len()));
        }
        let (x, y) = tip_at(&d, tipwin::Spot::Next);
        d.click(MouseButton::Left, x, y);
    }
    assert_eq!(
        (d.app.tips.index, greens),
        (0, 4),
        "round, and the green ones"
    );
    println!("taller than the box: {tall:?}");
    // `StringBox::add_fixup@005232f0` measures at the width less its bar's
    // 24 whether the bar is up or not (read; item 5751): ours asks the whole
    // width first.
    let advance = |c| face.advance(c).unwrap_or(0);
    let lines = |n: usize| {
        let entry = help.entry(&format!("TIPS/T{n}")).expect("the entry");
        tipwin::lay(advance, entry, 420 - 24).len()
    };
    let bars: Vec<_> = (0..77)
        .map(|n| (n, lines(n)))
        .filter(|b| b.1 > 10)
        .collect();
    println!("a bar in the original: {bars:?}");
    let n = parted.len();
    assert!(parted.is_empty(), "{n} of 77 tips part: {parted:#?}");
}
