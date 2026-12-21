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

/// The modifiers as the window delivers them.
fn mods(d: &mut Driver, ctrl: bool, alt: bool, shift: bool) {
    let mut m = winit::keyboard::ModifiersState::empty();
    m.set(winit::keyboard::ModifiersState::CONTROL, ctrl);
    m.set(winit::keyboard::ModifiersState::ALT, alt);
    m.set(winit::keyboard::ModifiersState::SHIFT, shift);
    d.app.deliver(crate::Delivered::Modifiers(m));
}

/// The centre of the window's `button` at the driver's size.
fn centre(d: &Driver, button: crate::endwin::Button) -> (i32, i32) {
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
    d.key(named(NamedKey::F10));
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
    d.open_menu();
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// **The end window's opening sends the open chat line** (item 5480,
/// `docs/CLIENT_INPUT.md` §109.5, F41), red first on ours' drop: the line
/// typed in the window, the game ended, and `EndGameWin::exec`'s release
/// issues the line's chat as its own Enter would (§109.2's `end / none /
/// hi`); the file read back carries it in the frame's package. A second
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
    // The file: the recording saves the frames stepped, so its frame
    // steps first, as the diplomacy screen's drive does.
    super::step_past(&mut d, i64::from(frame));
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
    let carried: Vec<rondata::recgame::Order> = rec
        .packages
        .iter()
        .filter_map(|p| {
            let cmds = rondata::commands::decode(&p.data).ok()?;
            cmds.iter()
                .any(|c| matches!(c, Command::Chat { .. }))
                .then_some((p.frame, p.play, cmds))
        })
        .collect();
    assert_eq!(
        carried,
        vec![(frame, who, vec![chat])],
        "the file carries the release's chat in its frame's package"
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
/// Enter on the console is F42's (the original's console stays open on a
/// new line; ours' line runs the word and shuts), and so is what the
/// console forwards to the game (F10, F1 and Right reach
/// `Console::on_key_down`; ours' line drops them). With neither window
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
            let compared = code[0] != b'g' && !(console && name == "enter");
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
/// Stats and View Playback are drawn and act on nothing of ours'; Examine
/// Map shuts the window and the held arrow pans again; on a second game,
/// Quit and Enter leave the game for the page.
#[test]
fn the_end_window_s_buttons_act_as_the_original_s() {
    let Some(mut d) = over() else {
        return;
    };
    d.tick(200);
    assert!(d.app.end.open);
    for b in [
        crate::endwin::Button::GameStats,
        crate::endwin::Button::ViewPlayback,
    ] {
        let (x, y) = centre(&d, b);
        d.click(MouseButton::Left, x, y);
        assert!(d.app.end.open, "{b:?} shut the window");
        assert!(d.app.page.is_none(), "{b:?} left the game");
    }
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
/// Examine Map, so Space examines the map; on a second game Tab, Tab walks
/// to Quit past Game Stats (View Playback is not enabled, `RECORD_GAMES`),
/// shift Tab and Tab walk back and forth, and Space leaves for the page.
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
    assert_eq!(d.app.end.focus, Some(crate::endwin::Button::Quit));
    d.key(named(NamedKey::Space));
    assert!(d.app.page.is_some(), "Space on Quit did not leave the game");
}
