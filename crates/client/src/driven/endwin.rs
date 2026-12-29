//! **F38: the end window over a game** (item 5416, `docs/CLIENT_INPUT.md`
//! §81). `Game::do_frame` runs `Game::process_end_game` once the game is
//! over (`semaphore[2] & 0x40`, ours' [`sim::Sim::game_over`]), which opens
//! `EndGameWin::exec`; that ends `set_modal(2)`, so `Camera::check_scroll`
//! pans on no key until a button releases it. The edge still scrolls, as
//! the check asks no modal count of an edge (§77.2).
use super::*;

/// The harness game, its human resigned: `Leader::defeat` runs
/// `Game::check_victory`, which ends a game no seated human lives in.
fn over() -> Option<Driver> {
    let mut d = Driver::game()?;
    d.tick(0);
    d.tick(100);
    assert!(!d.app.world.runner.sim().game_over(), "over at the start");
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    assert!(
        d.app.world.runner.sim().game_over(),
        "the resign ended no game"
    );
    Some(d)
}

/// **Red first**: the game over, a held arrow across a present pans
/// nothing, and the left edge still scrolls.
#[test]
fn the_end_window_holds_the_keys_and_no_edge() {
    let Some(mut d) = over() else {
        return;
    };
    let mut now = 100;
    let mut present = |d: &mut Driver| {
        now += 100;
        d.tick(now);
    };
    present(&mut d);
    let at = d.app.camera;
    d.down(named(NamedKey::ArrowRight));
    present(&mut d);
    d.up(named(NamedKey::ArrowRight));
    assert_eq!(d.app.camera, at, "a held arrow panned under the end window");
    d.move_to(0, 540);
    present(&mut d);
    d.move_to(960, 540);
    assert_ne!(
        d.app.camera, at,
        "the left edge did not scroll under the end window"
    );
}

/// **The end window says why the game ended** (item 5679, §161), over the
/// whole client: the person's resignation is entry 1139 and their rival's
/// 1165, each the install's own sentence; the line is the window's while it
/// is up, and gone with it; and a rival fallen under the open window does
/// not reword it, `exec` having run.
#[test]
fn the_end_window_s_line_is_the_game_s_own_end() {
    use crate::endwin::reason::{ENTRIES, Table};
    let mut said = Vec::new();
    for (who, entry) in [(0, 1139), (1, 1165)] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        d.tick(100);
        assert_eq!(d.app.end_line(), None, "a line on a live game");
        d.app.world.runner.sim_mut_for_a_test().resign(who);
        d.tick(200);
        assert!(d.app.end.open, "slot {who}'s resignation opened no window");
        let table = Table::of(d.app.world.runner.sim());
        assert_eq!(table.players, 2);
        let reason = d.app.end.reason.expect("a reason");
        assert_eq!(reason.entry(table), Some(entry), "slot {who} resigned");
        let line = d.app.end_line().expect("a line").to_string();
        assert_eq!(line, d.app.end_words[entry - ENTRIES.start()]);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.leaders.endgame[1 - usize::from(who)].victory_type = 1;
        sim.leaders.endgame[usize::from(who)].defeat_type = 5;
        d.tick(300);
        assert_eq!(d.app.end_line(), Some(line.as_str()), "reworded");
        d.key(named(NamedKey::Escape));
        assert_eq!(d.app.end_line(), None, "a line with no window");
        said.push(line);
    }
    assert_ne!(said[0], said[1]);
}

/// **A leader out before the end reads the winner's victory** (item 5693,
/// §161.1), over the whole client: three seats from the page under the
/// wonder victory, one resigned while the rest play on, and the last one's
/// wonder, which the frame's own `process_victory` answers. The rival who
/// resigned is asked by F2 on the decided game (a solo game's one road to
/// the row: the person's own end decides it, §161.4); then the person, with
/// a second person seated. **Red first**: both read 1139, resigned.
#[test]
fn a_leader_out_before_a_wonder_s_victory_reads_the_wonder() {
    use crate::endwin::reason::{ENTRIES, Table};
    use rondata::lobby::{Event, SETTINGS};
    let victory = SETTINGS.iter().position(|s| *s == "VICTORY");
    let setting = victory.expect("the setting");
    let mut said = Vec::new();
    for out in [1u8, 0] {
        let Some(mut d) = Driver::page() else {
            return;
        };
        let page = d.app.page.as_mut().expect("the page");
        for e in [Event::AddSeat, Event::Set { setting, value: 1 }] {
            page.press(&e).expect("the page's own keys");
        }
        d.start();
        d.tick(0);
        d.tick(100);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        assert_eq!((sim.leaders.endgame.len(), sim.ai.lobby.victory), (3, 1));
        // The last seat's capital stands for its wonder, unmarked yet.
        let own = |b: &sim::Building| b.owner == 2 && b.alive;
        let b = sim.buildings.iter().position(own).expect("a capital");
        let ty = sim.buildings[b].ty.expect("a type");
        sim.cities.nation[2].human = out == 0;
        sim.resign(out);
        d.tick(200);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        assert!(!sim.game_over(), "slot {out}'s resignation decided it");
        sim.tables.build_types[ty].wonder = true;
        sim.tables.build_types[ty].wonder_val = sim.ai.lobby.wonder_win_points;
        sim.ai.ai[2].census.wonder_mark = 1;
        sim.ai.ai[2].census.wonder_slots = vec![Some(b)];
        d.tick(400);
        let sim = d.app.world.runner.sim();
        let ends = |l| {
            let e = sim.leader_endgame(l);
            (e.won, e.victory_type, e.defeat_type)
        };
        assert!(sim.game_over(), "the wonder won nothing");
        assert_eq!(ends(2), (true, 1, 0), "the wonder's victory");
        assert_eq!((ends(out).2, ends(1 - out).2), (6, 5), "resigned, beaten");
        assert!(d.app.end.open, "the end opened no window");
        for seat in 0..=out {
            if d.app.input.player != seat {
                d.key(named(NamedKey::Escape));
                d.key(named(NamedKey::F2));
                d.key(named(NamedKey::F10));
            }
            assert_eq!((d.app.input.player, d.app.end.open), (seat, true));
            let table = Table::of(d.app.world.runner.sim());
            let entry = d.app.end.reason.expect("a reason").entry(table);
            let line = d.app.end_line().map(str::to_string);
            said.push((out, seat, entry.unwrap_or(0)));
            let word = entry.map(|e| d.app.end_words[e - ENTRIES.start()].clone());
            assert_eq!(line, word, "the install's own sentence");
        }
    }
    let want = [(1, 0, 1180), (1, 1, 1180), (0, 0, 1180)];
    assert_eq!(said, want, "who resigned, the console's leader, the entry");
}

/// The modifiers as the window delivers them.
fn mods(d: &mut Driver, ctrl: bool, alt: bool, shift: bool) {
    let mut m = winit::keyboard::ModifiersState::empty();
    m.set(winit::keyboard::ModifiersState::CONTROL, ctrl);
    m.set(winit::keyboard::ModifiersState::ALT, alt);
    m.set(winit::keyboard::ModifiersState::SHIFT, shift);
    d.app.deliver(crate::Delivered::Modifiers(m));
}

/// The centre of the window's `button` at the driver's size.
pub(super) fn centre(d: &Driver, button: crate::endwin::Button) -> (i32, i32) {
    let size = d.app.size().expect("the driver has a size");
    let (_, r) = crate::endwin::buttons(size)
        .into_iter()
        .find(|(b, _)| *b == button)
        .expect("the window has the button");
    (r.x + r.w / 2, r.y + r.h / 2)
}

/// **The game's end opens the window once, over every other** (§81):
/// the menu, the diplomacy screen and the line open at the end are shut,
/// as `process_end_game` hides the menu and `EndGameWin::exec` releases
/// every modal window; Examine Map shuts it for good, and Escape after it
/// is the menu's again.
#[test]
fn the_game_s_end_opens_the_window_once_over_every_other() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    assert!(!d.app.end.open, "the window opened on a live game");
    d.key(named(NamedKey::F9));
    // Posed: F10 reaches no game under a screen (item 5669, §156).
    d.app.input.menu = true;
    d.app.input.line = Some(String::new());
    assert!(d.app.diplomacy.open && d.app.input.menu);
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    d.tick(200);
    assert!(d.app.end.open, "the game's end opened no window");
    assert!(
        !d.app.input.menu && !d.app.diplomacy.open && d.app.input.line.is_none(),
        "a window stayed open over the end window"
    );
    // Its keys are its own: F10, F9 and a letter open nothing.
    for k in [named(NamedKey::F10), named(NamedKey::F9), ch("h")] {
        d.key(k.clone());
        assert!(
            d.app.end.open && !d.app.input.menu && !d.app.diplomacy.open,
            "{k:?} under the end window"
        );
    }
    d.key(named(NamedKey::Escape));
    assert!(!d.app.end.open, "Escape did not examine the map");
    assert!(d.app.page.is_none(), "Escape left the game");
    d.tick(300);
    d.tick(400);
    assert!(!d.app.end.open, "the window opened twice on one game");
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// **The end window's opening sends the open chat line** (item 5480,
/// `docs/CLIENT_INPUT.md` §109.5, F41), red first on ours' drop: the line
/// typed in the window, the game ended, and `EndGameWin::exec`'s release
/// issues the line's chat as its own Enter would (§109.2's `end / none /
/// hi`). The game is decided by then, so no turn takes it and the file does
/// not carry it, whatever the clock does after Examine Map. A second
/// game's line, its last closed with Escape, sends nothing at the end.
#[test]
fn the_end_window_s_opening_sends_the_open_line() {
    use rondata::commands::Command;
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    d.key(named(NamedKey::Enter));
    for c in ["h", "i"] {
        d.key(ch(c));
    }
    assert_eq!(d.app.input.line.as_deref(), Some("hi"), "the line typed");
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    d.tick(200);
    assert!(d.app.end.open && d.app.input.line.is_none());
    // The frame the window stands on as it opens, the one an input event
    // there would be minted on.
    let frame = d.app.world.runner.frame() as i32;
    let who = i32::from(d.app.input.player);
    let bits = d
        .app
        .world
        .runner
        .scene(Some(d.app.input.player))
        .leaders
        .iter()
        .fold(1 << who, |b, l| b | 1 << l.who);
    let chat = Command::Chat {
        bits,
        taunt: -1,
        taunt_num: 0,
        text: "hi".to_string(),
    };
    assert_eq!(
        d.app.issued,
        vec![(frame, who, vec![chat.clone()])],
        "the end window's release sent the line"
    );
    // The game is decided, so the frame the line waits on never steps (item
    // 5656, §129.1): `CommandManager::process_turn@0093ef10` alone writes a
    // package to the file, and it is behind the same return.
    assert_eq!(d.app.world.runner.frame(), i64::from(frame));
    d.key(named(NamedKey::Escape));
    assert!(!d.app.end.open, "Escape did not examine the map");
    for ms in (210..=1_200).step_by(10) {
        d.tick(ms);
    }
    assert_eq!(d.app.world.runner.frame(), i64::from(frame));
    let path = fresh_path("end-chat");
    let last = d.app.world.runner.frame();
    d.app
        .recording
        .as_ref()
        .expect("every game is recorded")
        .save_to(&path, last)
        .expect("the recording saves");
    let rec = rondata::recgame::read(path.to_str().unwrap()).expect("the file reads back");
    let _ = std::fs::remove_file(&path);
    let chats = |p: &rondata::recgame::Package| {
        let cmds = rondata::commands::decode(&p.data).expect("the package reads back");
        cmds.iter().any(|c| matches!(c, Command::Chat { .. }))
    };
    assert!(!rec.packages.is_empty());
    assert!(
        !rec.packages.iter().any(chats),
        "the file carries a chat no turn took"
    );
    // The line's Escape writes `result` −1: the next line is held.
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    for k in [named(NamedKey::Enter), ch("a"), named(NamedKey::Escape)] {
        d.key(k);
    }
    d.key(named(NamedKey::Enter));
    d.key(ch("h"));
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    d.tick(200);
    assert!(d.app.end.open && d.app.input.line.is_none());
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
    // F10 is Escape's arm in `ChatBox::on_key_click` (§109.6): the line
    // closes, `result` −1, and the end window sends nothing after it.
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    for k in [named(NamedKey::Enter), ch("a"), named(NamedKey::F10)] {
        d.key(k);
    }
    assert!(d.app.input.line.is_none(), "F10 left the line open");
    assert!(!d.app.input.menu, "F10 on the line opened the menu");
    assert_eq!(d.app.input.chat_result, -1);
    d.key(named(NamedKey::Enter));
    d.key(ch("h"));
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    d.tick(200);
    assert!(d.app.end.open && d.app.input.line.is_none());
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// **A line open in a diplomacy screen as the game ends is dropped**
/// (item 5552, `docs/CLIENT_INPUT.md` §122.1, F41; reader C's C4).
/// `EndGameWin::exec@0083bcc0`'s loop (:70 to :74) calls each modal
/// window's `on_modal_end`, and the two screens' is the empty function:
/// `ChatBox`'s alone sends. The rows are `pass-1233/c/screen_end.py`'s on
/// run2821's packet, nothing sent on both screens, and the plain box's
/// (§109.2) beside them, which sends. The same line's own Enter sends on
/// all three. **Red first**: both screens sent `hi`.
#[test]
fn a_line_in_a_diplomacy_screen_is_dropped_as_the_game_ends() {
    use rondata::commands::Command;
    for (screen, by, sent) in [
        ("the overview", "the end", 0),
        ("the negotiation", "the end", 0),
        ("the plain box", "the end", 1),
        ("the overview", "its Enter", 1),
        ("the negotiation", "its Enter", 1),
        ("the plain box", "its Enter", 1),
    ] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        d.tick(100);
        match screen {
            "the overview" => d.app.diplomacy.open(),
            "the negotiation" => d.app.diplomacy.negotiate(1),
            _ => {}
        }
        for k in [named(NamedKey::Enter), ch("h"), ch("i")] {
            d.key(k);
        }
        assert_eq!(d.app.input.line.as_deref(), Some("hi"), "{screen}");
        if by == "its Enter" {
            d.key(named(NamedKey::Enter));
        }
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(200);
        assert!(d.app.end.open && !d.app.diplomacy.open, "{screen}, {by}");
        assert!(
            d.app.input.line.is_none(),
            "{screen}, {by}: the line stands"
        );
        let chats = d.app.minted.iter().chain(&d.app.issued);
        let chats = chats
            .flat_map(|(_, _, cmds)| cmds)
            .filter(|c| matches!(c, Command::Chat { .. }));
        assert_eq!(chats.count(), sent, "{screen}, {by}: {:?}", d.app.issued);
    }
}

/// What `tools/recomp/key_window.py` printed on run1164's packet (item
/// 5458, `docs/CLIENT_INPUT.md` §98.2): one code a row, in its order —
/// the states none, the console, the end window, both, each over Escape,
/// Enter, A, `~`, F1, F10 and Right. A code is the window each of
/// `Window::get_key_window@00a4f5b0`'s two asks named (`g` the game's
/// input window, `c` the console, `e` the end window, `0` none: a key
/// with no character asks once) and the key capture after the row.
const ORIGINAL_KEY_WINDOW: &str = "gg0 gg0 gg0 gg0 g00 g00 g00 cc0 ccc ccc cg0 c0c c0c c0c \
     ee0 ee0 ee0 ee0 e00 e00 e00 cc0 ccc ccc ce0 c0c c0c c0c";

/// The keys of [`ORIGINAL_KEY_WINDOW`]'s rows, in its order.
fn key_rows() -> [(&'static str, Key); 7] {
    [
        ("escape", named(NamedKey::Escape)),
        ("enter", named(NamedKey::Enter)),
        ("a", ch("a")),
        ("tilde", ch("~")),
        ("f1", named(NamedKey::F1)),
        ("f10", named(NamedKey::F10)),
        ("right", named(NamedKey::ArrowRight)),
    ]
}

/// **The console's line keeps the keys over the end window** (item 5458,
/// §98; `pass-1227-reader-d.md` D1, D3). `ConsoleWin::show@007d6350` takes
/// `Window::key_capture` and never `set_modal`, and `get_key_window` asks
/// the capture ahead of the modal window, so under the console the end
/// window hears no key until the console shuts. Each of the packet's 28
/// rows is stood in ours and its key delivered: the end window acts
/// (Examine Map or Quit) exactly where the original's row reaches
/// `EndGameWin::on_key_click` with Escape or Enter, and ours' console line
/// is open after exactly where the original's capture is the console.
/// Enter on the console keeps it open on a new line in both (item 5470,
/// §104). What the console forwards to the game (F10, F1 and Right reach
/// `Console::on_key_down`) is F42's. With neither window
/// open the game's own handler takes the key, stubbed in the run, so
/// those seven rows compare only that the end window does not act.
#[test]
fn the_console_s_line_keeps_the_keys_over_the_end_window() {
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    assert!(d.app.end.open);
    let codes: Vec<&str> = ORIGINAL_KEY_WINDOW.split_whitespace().collect();
    assert_eq!(codes.len(), 28, "the pin's rows");
    let mut rows = codes.iter();
    let mut parted = Vec::new();
    for (console, end) in [(false, false), (true, false), (false, true), (true, true)] {
        for (name, key) in key_rows() {
            let code = rows.next().expect("a row a state and key").as_bytes();
            if d.app.page.is_some() {
                d.start();
            }
            d.app.input.menu = false;
            d.app.input.quitting = false;
            d.app.input.renaming = None;
            d.app.input.selection.clear();
            d.app.diplomacy.close();
            d.app.input.line = console.then(String::new);
            d.app.input.console = console;
            d.app.end.open = end;
            d.key(key);
            let row = format!("console {console} end {end} {name}");
            let acted = end && (!d.app.end.open || d.app.page.is_some());
            let reached = code[..2].contains(&b'e') && matches!(name, "escape" | "enter");
            if acted != reached {
                parted.push(format!(
                    "{row}: the end window acted {acted}, the original's {reached}"
                ));
            }
            let captured = d.app.input.line.is_some() && d.app.input.console;
            // A row the game's input window takes first ran the game's
            // handler stubbed (`Console::on_key_down` answered, never
            // run): its capture after is not this question.
            let compared = code[0] != b'g';
            if compared && captured != (code[2] == b'c') {
                parted.push(format!(
                    "{row}: the console's line open after {captured}, the original's capture {}",
                    code[2] as char
                ));
            }
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 28 rows part: {parted:#?}",
        parted.len()
    );
}

/// **The game's end leaves the console's line open** (item 5458, §98):
/// no writer of `key_capture` is on `Game::process_end_game@00591ce0`'s or
/// `EndGameWin::exec@0083bcc0`'s path, and `Window::hide` releases only the
/// hidden window's own capture, so the console outlives the release of
/// the modal stack. The first Escape shuts the console
/// (`ConsoleWin::on_key_click@007d5fb0`, case `0x1b`, its own `hide`), the
/// second examines the map, and the next line is a line, not a console
/// word.
#[test]
fn the_game_s_end_leaves_the_console_s_line_open() {
    let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
        return;
    };
    d.tick(0);
    d.tick(100);
    d.key(ch("~"));
    assert!(
        d.app.input.line.is_some() && d.app.input.console,
        "~ opened no console line"
    );
    d.app.world.runner.sim_mut_for_a_test().resign(0);
    d.tick(200);
    assert!(d.app.end.open, "the game's end opened no window");
    assert!(
        d.app.input.line.is_some() && d.app.input.console,
        "the end window shut the console's line"
    );
    d.key(ch("a"));
    assert_eq!(
        d.app.input.line.as_deref(),
        Some("a"),
        "A was not the console's"
    );
    d.key(named(NamedKey::Escape));
    assert!(d.app.end.open, "the first Escape reached the end window");
    assert!(
        d.app.input.line.is_none() && !d.app.input.console,
        "the first Escape did not shut the console"
    );
    d.key(named(NamedKey::Escape));
    assert!(!d.app.end.open, "the second Escape did not examine the map");
    assert!(d.app.page.is_none(), "Escape left the game");
    d.app.input.selection.clear();
    d.app.input.building = false;
    d.key(named(NamedKey::Enter));
    assert!(
        d.app.input.line.is_some() && !d.app.input.console,
        "the next line opened as the console's"
    );
}

/// **The four buttons, pressed** (`EndGameWin::on_button_clicked`): Game
/// Stats acts on nothing of ours' (F40), the window kept; Examine
/// Map shuts the window and the held arrow pans again; on a second game,
/// Quit and Enter leave the game for the page.
#[test]
fn the_end_window_s_buttons_act_as_the_original_s() {
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    assert!(d.app.end.open);
    let (x, y) = centre(&d, crate::endwin::Button::GameStats);
    d.click(MouseButton::Left, x, y);
    assert!(d.app.end.open, "Game Stats shut the window");
    assert!(d.app.page.is_none(), "Game Stats left the game");
    // A press off its buttons is the window's: no marquee begun.
    d.click(MouseButton::Left, 100, 100);
    assert!(d.app.end.open && d.app.left_down.is_none());
    let (x, y) = centre(&d, crate::endwin::Button::ExamineMap);
    d.click(MouseButton::Left, x, y);
    assert!(!d.app.end.open, "Examine Map did not shut the window");
    assert!(d.app.page.is_none(), "Examine Map left the game");
    let at = d.app.camera;
    d.down(named(NamedKey::ArrowRight));
    d.tick(300);
    d.up(named(NamedKey::ArrowRight));
    assert_ne!(
        d.app.camera, at,
        "the arrow did not pan with the window shut"
    );
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);

    for leave in ["Quit", "Enter"] {
        let Some(mut d) = over() else {
            return;
        };
        d.tick(200);
        assert!(d.app.end.open);
        if leave == "Quit" {
            let (x, y) = centre(&d, crate::endwin::Button::Quit);
            d.click(MouseButton::Left, x, y);
        } else {
            d.key(named(NamedKey::Enter));
        }
        assert!(!d.app.end.open, "{leave} left the window open");
        assert!(d.app.page.is_some(), "{leave} did not leave for the page");
        assert!(!d.app.playing, "{leave} left the game playing");
    }
}

/// **The hold under every modifier** (§77.2's rows for a modal count of
/// one): with the window open, a held arrow pans nothing under each of
/// ctrl, alt and shift, and the left edge scrolls under all eight.
#[test]
fn the_end_window_holds_the_keys_under_every_modifier_and_no_edge() {
    let Some(mut d) = over() else {
        return;
    };
    let mut now = 100;
    let mut present = |d: &mut Driver| {
        now += 100;
        d.tick(now);
    };
    present(&mut d);
    assert!(d.app.end.open);
    let at = d.app.camera;
    let mut parted = Vec::new();
    for ctrl in [false, true] {
        for alt in [false, true] {
            for shift in [false, true] {
                let row = format!("ctrl {ctrl} alt {alt} shift {shift}");
                d.app.camera = at;
                mods(&mut d, ctrl, alt, shift);
                d.down(named(NamedKey::ArrowRight));
                present(&mut d);
                d.up(named(NamedKey::ArrowRight));
                if d.app.camera != at {
                    parted.push(format!("{row}: the key panned"));
                }
                d.app.camera = at;
                d.move_to(0, 540);
                present(&mut d);
                d.move_to(960, 540);
                mods(&mut d, false, false, false);
                if d.app.camera == at {
                    parted.push(format!("{row}: the edge did not scroll"));
                }
            }
        }
    }
    assert!(d.app.end.open, "a state shut the window");
    assert!(
        parted.is_empty(),
        "{} of 8 states part: {parted:#?}",
        parted.len()
    );
}

/// **Space clicks the end window's focused button** (item 5475,
/// `docs/CLIENT_INPUT.md` §108; reader C's C-8). The opening focuses
/// Examine Map, so Space examines the map; on a second game Tab walks to
/// Game Stats, View Playback (enabled in a new profile, item 5492) and
/// Quit, shift Tab walks back, and Space on Quit leaves for the page.
/// Red on the base: Space left the window open.
#[test]
fn space_clicks_the_end_window_s_focused_button() {
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    assert!(d.app.end.open);
    assert_eq!(d.app.end.focus, Some(crate::endwin::Button::ExamineMap));
    d.key(named(NamedKey::Space));
    assert!(!d.app.end.open, "Space did not examine the map");
    assert!(d.app.page.is_none(), "Space left the game");
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    d.key(named(NamedKey::Tab));
    assert_eq!(d.app.end.focus, Some(crate::endwin::Button::GameStats));
    d.key(named(NamedKey::Space));
    assert!(
        d.app.end.open,
        "Game Stats shut the window (F40: ours has none)"
    );
    d.key(named(NamedKey::Tab));
    mods(&mut d, false, false, true);
    d.key(named(NamedKey::Tab));
    mods(&mut d, false, false, false);
    assert_eq!(
        d.app.end.focus,
        Some(crate::endwin::Button::GameStats),
        "shift Tab"
    );
    d.key(named(NamedKey::Tab));
    assert_eq!(d.app.end.focus, Some(crate::endwin::Button::ViewPlayback));
    d.key(named(NamedKey::Space));
    assert!(
        d.app.playing_back() && !d.app.end.open && d.app.page.is_none(),
        "Space on View Playback did not play the game back"
    );
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    for _ in 0..3 {
        d.key(named(NamedKey::Tab));
    }
    assert_eq!(d.app.end.focus, Some(crate::endwin::Button::Quit));
    d.key(named(NamedKey::Space));
    assert!(d.app.page.is_some(), "Space on Quit did not leave the game");
}

/// What `tools/recomp/end_focus.py` printed on run1164's packet for the
/// default profile (Game Stats and View Playback enabled), a code a row:
/// the focus after the opening and after each key, then `=` and the arm
/// (`x` Examine Map, `s` Game Stats, `p` View Playback, `q` Quit, `-` and
/// `0` none). First the fifteen of §108.2's second line, then item 5492's
/// (`docs/CLIENT_INPUT.md` §111.2): thirteen whole keys, and ten with the
/// console's line holding the keys as the window opens.
const ORIGINAL_WHOLE_KEYS: [(bool, &str, &str); 39] = [
    (false, "space", "xx=x"),
    (false, "enter", "xx=q"),
    (false, "escape", "xx=x"),
    (false, "a", "xx=0"),
    (false, "f1 space", "xxx=x"),
    (false, "a space", "xxx=x"),
    (false, "tab space", "xss=s"),
    (false, "tab tab space", "xspp=p"),
    (false, "tab tab tab space", "xspqq=q"),
    (false, "tab tab tab tab space", "xspqxx=x"),
    (false, "shift_tab space", "xqq=q"),
    (false, "shift_tab shift_tab space", "xqpp=p"),
    (false, "tab shift_tab space", "xsxx=x"),
    (false, "tab enter", "xss=q"),
    (false, "tab escape", "xss=x"),
    (false, "shift_space space", "xxx=x"),
    (false, "ctrl_space space", "xxx=x"),
    (false, "alt_space space", "xxx=x"),
    (false, "ctrl_tab space", "xxx=x"),
    (false, "alt_tab space", "xxx=x"),
    (false, "ctrl_shift_tab space", "xxx=x"),
    (false, "tab ctrl_tab space", "xsss=s"),
    (false, "shift_enter space", "xxx=x"),
    (false, "ctrl_enter space", "xxx=x"),
    (false, "alt_enter space", "xxx=x"),
    (false, "shift_escape space", "xxx=x"),
    (false, "ctrl_escape space", "xxx=x"),
    (false, "alt_escape space", "xxx=x"),
    (true, "escape space", "x--=0"),
    (true, "escape tab space", "x---=0"),
    (true, "escape shift_tab space", "x---=0"),
    (true, "escape shift_space", "x--=0"),
    (true, "escape ctrl_tab space", "x---=0"),
    (true, "escape enter", "x--=q"),
    (true, "escape escape", "x--=x"),
    (true, "tilde space", "x--=0"),
    (true, "f1 escape space", "x---=0"),
    (true, "escape f1 tab tab space", "x-----=0"),
    // Item 5526, §119.1: the pass's `endmenu.py`, F10 run through
    // `Options::exec` into `EndGameWin::exec` under the open window.
    (true, "f10 escape space", "x---=0"),
];

/// **A key the console takes clears the end window's focus, and the
/// window's keys are whole keys** (item 5492, `docs/CLIENT_INPUT.md` §111,
/// F38; A-16's two rows). Each of the run's 38 rows through the app's own
/// routing: the game ends, the window opens by its own watch (over the
/// console's line opened by `~` on its rows), each key is delivered with
/// its modifiers, and the focus is read after each. An arm is what the app
/// did: Examine Map shut the window, Quit left for the page, View Playback
/// put the game's playback on the window, and Game Stats leaves it open
/// (F40), so its rows compare the trail and that the window stays.
#[test]
fn the_end_window_s_whole_keys_and_the_console_s_clear_walk_as_the_original_s() {
    use crate::endwin::Button;
    let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let mut now = 100;
    let mut parted = Vec::new();
    for (console, seq, want) in ORIGINAL_WHOLE_KEYS {
        if d.app.page.is_some() {
            d.start();
        }
        if !d.app.world.runner.sim().game_over() {
            d.app.world.runner.sim_mut_for_a_test().resign(0);
        }
        d.app.input.line = None;
        d.app.input.console = false;
        d.app.input.menu = false;
        d.app.diplomacy.close();
        d.app.end = crate::endwin::EndWin::default();
        if console {
            d.key(ch("~"));
            assert!(d.app.input.line.is_some() && d.app.input.console, "{seq}");
        }
        now += 100;
        d.tick(now);
        assert!(d.app.end.open, "{seq}: the game's end opened no window");
        let letter = |d: &Driver| match d.app.end.focus {
            Some(Button::ExamineMap) => 'x',
            Some(Button::GameStats) => 's',
            Some(Button::ViewPlayback) => 'p',
            Some(Button::Quit) => 'q',
            None => '-',
        };
        let mut trail = String::from(letter(&d));
        let mut arm = '0';
        for whole in seq.split_whitespace() {
            let (mut ctrl, mut alt, mut shift) = (false, false, false);
            let mut name = "";
            for part in whole.split('_') {
                match part {
                    "ctrl" => ctrl = true,
                    "alt" => alt = true,
                    "shift" => shift = true,
                    _ => name = part,
                }
            }
            let key = match name {
                "space" => named(NamedKey::Space),
                "enter" => named(NamedKey::Enter),
                "escape" => named(NamedKey::Escape),
                "tab" => named(NamedKey::Tab),
                "f1" => named(NamedKey::F1),
                "f10" => named(NamedKey::F10),
                "tilde" => ch("~"),
                _ => ch(name),
            };
            mods(&mut d, ctrl, alt, shift);
            d.key(key);
            mods(&mut d, false, false, false);
            // The playback is a new game, whose end window has no focus: the
            // press's own is the button it was on, and the row after starts
            // from the page.
            if d.app.playback.is_some() {
                trail.extend(trail.chars().last());
                arm = 'p';
                d.app.return_to_lobby();
                break;
            }
            trail.push(letter(&d));
            if d.app.page.is_some() {
                arm = 'q';
            } else if !d.app.end.open {
                arm = 'x';
            }
            if arm != '0' {
                break;
            }
        }
        let got = format!("{trail}={arm}");
        // Ours opens nothing on Game Stats (F40): the trail is compared.
        let want = want.replace("=s", "=0");
        if got != want {
            parted.push(format!(
                "console {console} {seq}: ours {got}, the original's {want}"
            ));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {} rows part: {parted:#?}",
        parted.len(),
        ORIGINAL_WHOLE_KEYS.len()
    );
}

/// **C7 (item 5497, `docs/CLIENT_INPUT.md` §117.2)**: `Options::exec
/// @007188c0`'s `OPTION_MENU` runs `EndGameWin::exec` in place of
/// `MainMenu::go` once the game is decided or the console's leader has the
/// defeated bit, for F10 and for Escape with nothing selected.
#[test]
fn f10_and_escape_reopen_the_end_window_of_a_decided_game() {
    for (name, key) in [("F10", NamedKey::F10), ("Escape", NamedKey::Escape)] {
        let Some(mut d) = over() else {
            return;
        };
        d.tick(200);
        assert!(d.app.end.open);
        let (x, y) = centre(&d, crate::endwin::Button::ExamineMap);
        d.click(MouseButton::Left, x, y);
        d.tick(300);
        assert!(!d.app.end.open && !d.app.input.menu, "Examine Map");
        d.app.input.selection.clear();
        for round in 0..2 {
            d.down(named(key));
            d.up(named(key));
            assert_eq!(
                (d.app.end.open, d.app.input.menu),
                (true, false),
                "{name} {round}: the end window, the game menu"
            );
            assert_eq!(d.app.end.focus, Some(crate::endwin::Button::ExamineMap));
            d.down(named(NamedKey::Escape));
            d.up(named(NamedKey::Escape));
            assert!(!d.app.end.open);
        }
    }
    // The person defeated while the rest play on; then a live game's menu.
    for (defeated, want) in [(true, (true, false)), (false, (false, true))] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        d.tick(100);
        d.app.world.runner.sim_mut_for_a_test().leaders.defeated[0] = defeated;
        d.down(named(NamedKey::F10));
        d.up(named(NamedKey::F10));
        assert_eq!((d.app.end.open, d.app.input.menu), want, "{defeated}");
    }
}

/// **The end window's title is the console's leader's, the victory's for
/// one neither winner nor beaten** (item 5552, `docs/CLIENT_INPUT.md`
/// §122.2; reader C's C9). `EndGameWin::exec@0083bcc0` writes mode 1 on the
/// leader's `0x40` alone and `on_redraw@0083b160` :110 draws
/// `title_victory` on mode 0; the modes are `pass-1233/c/seat_end.py`'s on
/// run1164's packet. The game decided, the console seated by an F key and
/// F10 opening the window. **Red first**: leader 1 read GAME OVER.
#[test]
fn the_end_window_s_title_is_the_console_s_leader_s() {
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    let title = |d: &Driver| {
        crate::playfeel::endgame_headline(d.app.world.runner.sim(), d.app.input.player).map(|h| h.0)
    };
    for (seat, key, beaten, won, says) in [
        (0, NamedKey::F1, true, false, "DEFEAT"),
        (1, NamedKey::F2, false, true, "VICTORY"),
        (1, NamedKey::F2, true, false, "DEFEAT"),
        (1, NamedKey::F2, false, false, "VICTORY"),
        (0, NamedKey::F1, false, false, "VICTORY"),
    ] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.leaders.defeated[usize::from(seat)] = beaten;
        sim.leaders.endgame[usize::from(seat)].won = won;
        assert!(sim.game_over(), "the game is decided");
        if d.app.end.open {
            d.key(named(NamedKey::Escape));
        }
        d.key(named(key));
        assert_eq!(d.app.input.player, seat, "{key:?}");
        d.key(named(NamedKey::F10));
        assert!(d.app.end.open, "F10 opened no window");
        assert_eq!(title(&d), Some(says), "seat {seat} {beaten} {won}");
        // The line's fields are the console's leader's too (item 5679).
        let mode = d.app.end.reason.expect("a reason").mode;
        let fell = mode == crate::endwin::reason::Mode::Defeat;
        assert_eq!(fell, beaten, "the line's leader, seat {seat}");
    }
}

/// **Ctrl Q's question over the end window has the keys** (item 5552,
/// `docs/CLIENT_INPUT.md` §122.4, F38; reader C's C8). The key's road
/// through the `~` console to `Options::exec@007188c0`'s `OPTION_QUIT` is a
/// run (`pass-1233/c/ctrlq_end.py`, live and decided alike); that the
/// question then has the keys ahead of the window under it is run since
/// (item 5700, §156.6). The chains, a step a row: what stands after it, `c` the console, `q`
/// the question, `e` the end window, `m` the menu, `p` the page. **Red
/// first**: Escape examined the map and left the question up, and F10 did
/// not release it.
#[test]
fn ctrl_q_s_question_has_the_keys_over_the_end_window() {
    let quit = "ctrl+q";
    let chains: [&[(&str, &str)]; 7] = [
        // The question answered no, the end window as it stood; then its own.
        &[
            ("~", "ce"),
            (quit, "cqe"),
            ("escape", "qe"),
            ("escape", "e"),
            ("escape", ""),
        ],
        // `EndGameWin::exec` again, its loop releasing the question: a yes
        // (run, `pass-1234/reader-d/quit_release.py`; item 5575, §129.3).
        // The console's line is ours' flag alone under the page.
        &[("~", "ce"), (quit, "cqe"), ("f10", "cp")],
        // Answered yes.
        &[("~", "ce"), (quit, "cqe"), ("escape", "qe"), ("enter", "p")],
        // Shift Enter is a yes too (run, item 5700, §156.6).
        &[
            ("~", "ce"),
            (quit, "cqe"),
            ("escape", "qe"),
            ("shift+enter", "p"),
        ],
        // No other key is the question's, nor the end window's, nor the game's.
        &[
            ("~", "ce"),
            (quit, "cqe"),
            ("escape", "qe"),
            ("space", "qe"),
            ("tab", "qe"),
            ("f10", "qe"),
            ("a", "qe"),
            ("~", "qe"),
            ("shift+escape", "qe"),
            ("ctrl+enter", "qe"),
            ("escape", "e"),
        ],
        // Asked twice, it is one question.
        &[
            ("~", "ce"),
            (quit, "cqe"),
            (quit, "cqe"),
            ("escape", "qe"),
            ("escape", "e"),
        ],
        // `~` hides the console as Escape does.
        &[("~", "ce"), (quit, "cqe"), ("~", "qe"), ("escape", "e")],
    ];
    let mut parted = Vec::new();
    for chain in chains {
        let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
            return;
        };
        d.tick(0);
        d.tick(100);
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(200);
        // The end window hears no `~`: Examine Map, `~`, and F10 put the
        // console over the window.
        d.key(named(NamedKey::Escape));
        let mut said = String::new();
        for &(key, want) in chain {
            super::console::press(&mut d, key);
            if said.is_empty() {
                super::console::press(&mut d, "f10");
            }
            let i = &d.app.input;
            let stands = [
                (i.console, 'c'),
                (i.quitting, 'q'),
                (d.app.end.open, 'e'),
                (i.menu, 'm'),
                (d.app.page.is_some(), 'p'),
            ];
            let stands: String = stands.iter().filter(|s| s.0).map(|s| s.1).collect();
            said += &format!("{key}: {stands} ");
            if stands != want {
                parted.push(format!("{said}, for {want}"));
                break;
            }
        }
        assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
    }
    assert!(
        parted.is_empty(),
        "{} of 7 chains part: {parted:#?}",
        parted.len()
    );
}

/// **C4 (item 5526, `docs/CLIENT_INPUT.md` §119.2)**: a decided game, the
/// `~` console up, a chat box opened under it, and F10, which the console
/// forwards to `EndGameWin::exec@0083bcc0`: its loop (:71 to :73) releases
/// the box, the console's line kept (`pass-1232/c/under.py`). The console
/// and the end window shut, no line stands. **Red first**: the box was back.
#[test]
fn the_end_window_f10_opens_releases_the_box_under_the_console() {
    for opener in ["shift", "ctrl", "alt"] {
        let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
            return;
        };
        d.tick(0);
        d.tick(100);
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(200);
        d.key(named(NamedKey::Escape));
        assert!(!d.app.end.open, "Examine Map");
        d.key(ch("~"));
        mods(&mut d, opener == "ctrl", opener == "alt", opener == "shift");
        d.key(named(NamedKey::Enter));
        mods(&mut d, false, false, false);
        assert!(d.app.input.under.is_some(), "{opener} Enter opened no box");
        d.key(named(NamedKey::F10));
        assert!(d.app.end.open && !d.app.input.menu, "{opener}: F10");
        assert!(d.app.input.under.is_none(), "{opener}: the box stands");
        assert!(
            d.app.input.console && d.app.input.line.is_some(),
            "{opener}: the console's line went with the box"
        );
        d.key(named(NamedKey::Escape));
        d.key(named(NamedKey::Escape));
        assert!(!d.app.end.open && !d.app.input.console);
        assert_eq!(d.app.input.line, None, "{opener}: the box is back");
        // Over the open end window the box is `Window::modal`, so F10 runs
        // `exec` again: the box released, the focus the opening's.
        d.key(ch("~"));
        d.key(named(NamedKey::F10));
        mods(&mut d, opener == "ctrl", opener == "alt", opener == "shift");
        d.key(named(NamedKey::Enter));
        mods(&mut d, false, false, false);
        assert!(d.app.end.open && d.app.end.focus.is_none());
        assert!(d.app.input.under.is_some(), "{opener}: no box over it");
        d.key(named(NamedKey::F10));
        assert!(d.app.end.open && d.app.input.under.is_none(), "{opener}");
        assert_eq!(d.app.end.focus, Some(crate::endwin::Button::ExamineMap));
        assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
    }
}

/// What `tools/recomp/end_focus.py`'s mouse rows printed on run1164's packet
/// (item 5497, `docs/CLIENT_INPUT.md` §117.4): a chain, and the arm each step
/// ran (`0` none). `x` Examine Map, `s` Game Stats, `p` View Playback, `q`
/// Quit, `o` the map, `w` the window off its buttons.
const ORIGINAL_END_MOUSE: &str = "\
L+x L-x=0x ; L+q L-q=0q ; L+p L-p=0p ; L+x L-o=00 ; L+x ~o L-o=000 ;
L+x ~w L-w=000 ; L+x ~o ~x L-x=000x ; L+x ~q L-q=000 ; L+x L-q=00 ;
L+w L-x=00 ; L+w ~x L-x=000 ; L+o ~x L-x=000 ; L+x R+o R-o L-x=0000 ;
L+s L-s=0s ; ~x L-x=00";

/// **C15 (item 5497, §117.4)**: a button of the end window acts at the
/// release over the button the press went down on, and at no other.
#[test]
fn the_end_window_s_buttons_act_on_the_release() {
    let Some((rows, parted)) = end_mouse_rows(ORIGINAL_END_MOUSE) else {
        return;
    };
    assert_eq!((rows, parted), (15, Vec::new()));
}

/// The chains of a table in [`ORIGINAL_END_MOUSE`]'s form typed into ours:
/// how many, and those that part. `None` with no install.
pub(super) fn end_mouse_rows(table: &str) -> Option<(usize, Vec<String>)> {
    use crate::endwin::{Button, EndWin};
    let mut d = over()?;
    let (mut rows, mut parted) = (0, Vec::new());
    d.tick(200);
    let opened: EndWin = d.app.end;
    let size = d.app.size().unwrap();
    let f = crate::endwin::frame(size);
    for row in table.split(';') {
        rows += 1;
        let (chain, theirs) = row.trim().split_once('=').unwrap();
        d.app.end = opened;
        let mut ours = String::new();
        for step in chain.split(' ') {
            let (what, at) = step.split_at(step.len() - 1);
            let button = match at {
                "x" => Some(Button::ExamineMap),
                "s" => Some(Button::GameStats),
                "p" => Some(Button::ViewPlayback),
                "q" => Some(Button::Quit),
                _ => None,
            };
            let (x, y) = match (at, button) {
                (_, Some(b)) => centre(&d, b),
                ("w", _) => (f.x + 10, f.y + 10),
                _ => (20, 20),
            };
            d.move_to(x, y);
            let before = d.app.end.open;
            match what {
                "L+" => d.press(MouseButton::Left),
                "L-" => d.release(MouseButton::Left),
                "R+" => d.press(MouseButton::Right),
                "R-" => d.release(MouseButton::Right),
                _ => {}
            }
            // Quit leaves for the page; the row wants the game's screen.
            let left = d.app.page.take().is_some();
            let viewed = d.app.playback.is_some();
            ours.push(match (before && !d.app.end.open, left) {
                (_, true) => 'q',
                (true, _) if viewed => 'p',
                (true, _) => 'x',
                _ => '0',
            });
        }
        // Ours' Game Stats opens nothing (F40).
        let theirs = theirs.replace('s', "0");
        if ours != theirs {
            parted.push(format!("{chain}: ours {ours}, the original's {theirs}"));
        }
        // Quit and View Playback each closed the game's recording: the row
        // after is on a game of its own.
        if d.app.recording.is_none() {
            d = over().expect("the first game opened");
            d.tick(200);
        }
    }
    Some((rows, parted))
}

/// What `tools/recomp/end_focus.py`'s question rows printed on run1164's
/// packet (item 5684, `docs/CLIENT_INPUT.md` §81.6), as
/// [`ORIGINAL_END_MOUSE`]'s: `?` opens ctrl Q's question, `!` answers it no,
/// and `k` is a point on it.
const ORIGINAL_QUESTION_MOUSE: &str = "\
? L+x L-x=00 ; ? L+q L-q=00 ; ? L+p L-p=00 ; ? L+k L-x=00 ; L+x ? L-x=00 ;
L+x ? L-k=00 ; ? L+x ! L-x=00 ; ? L+k ! L-x=00 ; L+x ? ! L-x=00 ;
L+x ? L-x ! L+o L-x=0000 ; L+x ? L-x ! L+x L-x=000x ;
? L+x L-x ! L+x L-x=000x ; ? L+q L-q ! L+q L-q=000q";

/// **A press under ctrl Q's question over the end window does nothing**
/// (item 5684, F38; the ledger's A-24): the question takes the press and
/// the release, and its opening drops a press the end window held. The
/// original's popup is poked, so the rows say nothing of the keys. **Red
/// first**: 10 of 13, each button acting under the question, and a press
/// it held acting at the release after it.
#[test]
fn a_question_over_the_end_window_takes_the_press() {
    use crate::endwin::Button;
    let mut parted = Vec::new();
    for row in ORIGINAL_QUESTION_MOUSE.split(';') {
        let (chain, theirs) = row.trim().split_once('=').unwrap();
        let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
            return;
        };
        d.tick(0);
        d.tick(100);
        d.app.world.runner.sim_mut_for_a_test().resign(0);
        d.tick(200);
        // Ctrl Q reaches the game from the console alone: Examine Map, `~`,
        // and F10 open the end window again under it.
        d.key(named(NamedKey::Escape));
        super::console::press(&mut d, "~");
        super::console::press(&mut d, "f10");
        assert!(d.app.end.open && d.app.input.console);
        let size = d.app.size().unwrap();
        let mut ours = String::new();
        for step in chain.split(' ') {
            match step {
                "?" => {
                    super::console::press(&mut d, "ctrl+q");
                    super::console::press(&mut d, "escape");
                    assert!(d.app.input.quitting && !d.app.input.console);
                    continue;
                }
                "!" => {
                    super::console::press(&mut d, "escape");
                    assert!(!d.app.input.quitting);
                    continue;
                }
                _ => {}
            }
            let (x, y) = match &step[2..] {
                "x" => centre(&d, Button::ExamineMap),
                "p" => centre(&d, Button::ViewPlayback),
                "q" => centre(&d, Button::Quit),
                "k" => {
                    let asked = d.app.game_menu.words.question(false, d.app.question_focus);
                    let r = crate::hud::notice_rect(size, &asked);
                    (r.x + r.w / 2, r.y + r.h / 2)
                }
                _ => (20, 20),
            };
            d.move_to(x, y);
            let before = d.app.end.open;
            match &step[..2] {
                "L+" => d.press(MouseButton::Left),
                _ => d.release(MouseButton::Left),
            }
            let left = d.app.page.is_some();
            ours.push(match (before && !d.app.end.open, left) {
                (_, true) => 'q',
                (true, _) if d.app.playback.is_some() => 'p',
                (true, _) => 'x',
                _ => '0',
            });
            if left || d.app.playback.is_some() {
                break;
            }
        }
        if ours != theirs {
            parted.push(format!("{chain}: ours {ours}, the original's {theirs}"));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of 13 chains part: {parted:#?}",
        parted.len()
    );
}

/// **A declaration asked and not answered is declared as the game ends**
/// (item 5667, `docs/CLIENT_INPUT.md` §154, F38; the ledger's A-20).
/// `Game::process_end_game@00591ce0` hides the popup ahead of the end
/// window, the hide releases it, and `Popup::on_modal_end@007c13f0` issues
/// `declare` with the popup's own leader and level unless `result` is under
/// 0, which no key here wrote. Each row is `popup_release.py`'s on run1164's
/// packet: the pair's relation, the purse and either leader's defeat are not
/// asked again, by the release or by the person's own yes. A no issues
/// nothing, and a yes is not issued twice. **Red first**: the release
/// dropped every question, and the yes asked the relation and the purse.
#[test]
fn a_declaration_unanswered_as_the_game_ends_is_declared() {
    use diplomacy::{Act, Click, Diplomacy};
    use rondata::commands::Command;
    let rows = [
        // (the level asked, under the question, the answer, who falls).
        (0, "", "none", "me"),
        (0, "", "none", "they"),
        (1, "", "none", "me"),
        (1, "", "none", "they"),
        (0, "war", "none", "they"),
        (0, "poor", "none", "they"),
        (1, "war", "none", "they"),
        (0, "", "yes", "they"),
        (1, "", "yes", "they"),
        (0, "war", "yes", "they"),
        (0, "poor", "yes", "they"),
        (1, "peace", "yes", "they"),
        (0, "", "no", "me"),
        (1, "", "no", "they"),
    ];
    let mut parted = Vec::new();
    for (level, under, answer, falls) in rows {
        let name = format!("level {level}, {under:?} under it, {answer}, {falls} fall");
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        d.tick(100);
        let me = d.app.input.player;
        let others = Diplomacy::others(d.app.world.runner.sim(), me);
        let whom = others[0];
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.set_diplo(me, whom, if level == 1 { 2 } else { 1 });
        sim.ai.lobby.team_style = 0;
        sim.ai.lobby.rush_rules = 0;
        sim.economy.ledgers[usize::from(me)].bucket = [50_000; 6];
        d.key(named(NamedKey::F9));
        super::press_line(&mut d, Act::Do(whom, Click::Declare));
        let asked = d.app.diplomacy.confirm.expect("the question is asked");
        assert_eq!((asked.whom, asked.level), (whom, level), "{name}");
        let sim = d.app.world.runner.sim_mut_for_a_test();
        match under {
            "war" => sim.set_diplo(me, whom, 0),
            "peace" => sim.set_diplo(me, whom, 1),
            "poor" => {
                sim.economy.ledgers[usize::from(me)].bucket = [0; 6];
                assert!(!sim.afford_dow(me, whom, level), "{name}: nothing is owed");
            }
            _ => {}
        }
        match answer {
            "yes" => super::press_line(&mut d, Act::Yes),
            "no" => super::press_line(&mut d, Act::No),
            _ => {}
        }
        let sim = d.app.world.runner.sim_mut_for_a_test();
        match falls {
            "me" => sim.resign(me),
            _ => others.iter().for_each(|&o| sim.resign(o)),
        }
        assert!(sim.game_over(), "{name}: the game goes on");
        let frame = d.app.world.runner.frame();
        d.tick(200);
        assert!(d.app.end.open && !d.app.diplomacy.open, "{name}");
        // A decided game steps no frame (§129.1): no turn takes the order.
        assert_eq!(d.app.world.runner.frame(), frame, "{name}");
        let declare = Command::Declare {
            who: i32::from(me),
            whom: i32::from(whom),
            treaty: level,
        };
        let want = match answer {
            "no" => vec![],
            _ => vec![(frame as i32, i32::from(me), vec![declare])],
        };
        if d.app.issued != want {
            parted.push(format!("{name}: {:?}", d.app.issued));
        }
    }
    assert!(
        parted.is_empty(),
        "{} of {} rows part: {parted:#?}",
        parted.len(),
        rows.len()
    );
}

/// **Closing the window steps no decided game** (item 5681,
/// `docs/CLIENT_INPUT.md` §154.3): the `declare` a question unanswered at
/// the end issues waits on a frame no turn steps, so the close leaves the
/// game on that frame and its kept file closes there without the order; so
/// does View Playback, on the file it plays. In a game still going the
/// order pending at the close is stepped, and the file carries it. **Red
/// first**: the settle asked for a pending order alone, stepped the decided
/// game once and wrote the `declare` to its file.
#[test]
fn closing_the_window_steps_no_decided_game() {
    use diplomacy::{Act, Click, Diplomacy};
    use rondata::commands::Command;
    let mut parted = Vec::new();
    // (whether the game is decided, whether View Playback closes it).
    for (decided, viewed) in [(true, false), (true, true), (false, false)] {
        let name = format!("decided {decided}, viewed {viewed}");
        let dir = std::env::temp_dir().join(format!(
            "attrition-5681-{decided}-{viewed}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        let Some(mut d) = Driver::page_with(&["--kept", dir.to_str().unwrap()]) else {
            return;
        };
        d.start();
        d.tick(0);
        d.tick(100);
        let me = d.app.input.player;
        let whom = Diplomacy::others(d.app.world.runner.sim(), me)[0];
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.set_diplo(me, whom, 1);
        sim.ai.lobby.team_style = 0;
        sim.ai.lobby.rush_rules = 0;
        sim.economy.ledgers[usize::from(me)].bucket = [50_000; 6];
        d.key(named(NamedKey::F9));
        super::press_line(&mut d, Act::Do(whom, Click::Declare));
        if decided {
            d.app.world.runner.sim_mut_for_a_test().resign(me);
            d.tick(200);
            assert!(d.app.end.open && d.app.decided(), "{name}");
        } else {
            super::press_line(&mut d, Act::Yes);
            assert!(!d.app.decided(), "{name}");
        }
        let frame = d.app.world.runner.frame();
        let declare = Command::Declare {
            who: i32::from(me),
            whom: i32::from(whom),
            treaty: 0,
        };
        let recording = d.app.recording.as_ref().expect("the game is recorded");
        assert!(recording.pending(frame), "{name}: the order waits");
        assert_eq!(
            d.app.issued.last(),
            Some(&(frame as i32, i32::from(me), vec![declare.clone()])),
            "{name}"
        );
        if viewed {
            d.app.view_playback().expect("the game plays back");
            let last = d.app.playback.as_ref().expect("a playback").last;
            if last != frame {
                parted.push(format!("{name}: plays to {last}, not {frame}"));
            }
        } else {
            let _ = d.app.close_recording();
            let now = d.app.world.runner.frame();
            if now != frame + i64::from(!decided) {
                parted.push(format!("{name}: closed on {now}, ended on {frame}"));
            }
        }
        let files: Vec<_> = std::fs::read_dir(&dir)
            .expect("the kept directory")
            .map(|e| e.expect("an entry").path())
            .collect();
        assert_eq!(files.len(), 1, "{name}: {files:?}");
        let file = rondata::recgame::read(files[0].to_str().unwrap()).expect("it reads back");
        let last = i64::from(file.packages.last().expect("a closing package").frame);
        if last != frame + i64::from(!decided) {
            parted.push(format!("{name}: the file closes on {last}, not {frame}"));
        }
        let carried = file
            .packages
            .iter()
            .any(|p| rondata::commands::decode(&p.data).is_ok_and(|c| c.contains(&declare)));
        if carried == decided {
            parted.push(format!("{name}: the file carries the declare: {carried}"));
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
    assert!(parted.is_empty(), "{parted:#?}");
}
