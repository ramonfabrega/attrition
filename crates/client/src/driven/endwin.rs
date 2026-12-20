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

/// **The console's line, open at the game's end, is shut whole** (item
/// 5428, §85; `pass-1226-reader-d.md` D3). `EndGameWin::exec` releases
/// the chat box before its own window opens. Ours shut the line and left
/// its console flag set, so after Examine Map the first Escape only
/// cleared the flag and opened no menu, and the next line ran as a console
/// word. Ours drops the open line; what the original sends of it is
/// §85.3's. For the `~` console's line this is ours, not the original's
/// (item 5445, reader D's D3): `ConsoleWin` is a key capture, never
/// modal, and by the reading survives the end window (F38's cell).
#[test]
fn the_end_window_shuts_the_console_s_line_whole() {
    let Some(mut d) = Driver::game() else {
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
    assert!(d.app.input.line.is_none(), "the line stayed open");
    d.key(named(NamedKey::Escape));
    assert!(!d.app.end.open, "Escape did not examine the map");
    assert!(
        !d.app.input.console && d.app.input.renaming.is_none(),
        "the end window left the console's line set"
    );
    // The first Escape after Examine Map is the menu's.
    d.app.input.selection.clear();
    d.app.input.building = false;
    d.key(named(NamedKey::Escape));
    assert!(
        d.app.input.menu,
        "the first Escape after Examine Map opened no menu"
    );
    d.key(named(NamedKey::Escape));
    // And the next line is a line, not a console word.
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
