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
/// `Window::set_modal@00a55460` stacked (a reading, for these pairs). The
/// `~` console alone opens one over another. The chat box and the diplomacy
/// screen stand under the question or over it; the menu over it alone, ctrl
/// Q shutting ours' menu. Each step's key, and the modal window after it.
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
                "the menu" | "the console over the menu" => d.app.input.menu = true,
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
