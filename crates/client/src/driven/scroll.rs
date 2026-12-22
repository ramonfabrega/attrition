//! **F15: the scroll's keys and its gates, through the window's own door**
//! (item 5384, `docs/CLIENT_INPUT.md` §77). The keypad's 4, 6, 8 and 2 pan
//! as the arrows do and its other digits pan nothing; ctrl holds them off;
//! an open line holds a held key off and never an edge. Which rows the
//! original answers so is `playfeel`'s sweep test; this is the path from
//! an event to the camera.
use super::*;

fn pad(d: &mut Driver, digit: u8, down: bool) {
    d.app.deliver(crate::Delivered::Key {
        key: Key::Character(winit::keyboard::SmolStr::new(digit.to_string())),
        bare: char::from_digit(digit.into(), 10),
        pad: Some(digit),
        down,
    });
}

#[test]
fn the_keypad_pans_and_a_capture_holds_the_keys_and_no_edge() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let at = d.app.camera;
    let mut now = 100;
    let mut present = |d: &mut Driver| {
        now += 100;
        d.tick(now);
    };

    // Each of the keypad's four, held across a present, pans as its arrow.
    for (digit, arrow) in [
        (4, NamedKey::ArrowLeft),
        (6, NamedKey::ArrowRight),
        (8, NamedKey::ArrowUp),
        (2, NamedKey::ArrowDown),
    ] {
        d.app.camera = at;
        d.down(named(arrow));
        present(&mut d);
        d.up(named(arrow));
        let by_arrow = d.app.camera;
        assert_ne!(by_arrow, at, "{arrow:?} did not pan");
        d.app.camera = at;
        pad(&mut d, digit, true);
        present(&mut d);
        pad(&mut d, digit, false);
        assert_eq!(d.app.camera, by_arrow, "keypad {digit} and {arrow:?}");
        d.app.camera = at;
        present(&mut d);
        assert_eq!(d.app.camera, at, "keypad {digit} let go still pans");
    }
    // The keypad's other digits pan nothing.
    for digit in [1, 5, 7] {
        pad(&mut d, digit, true);
        present(&mut d);
        pad(&mut d, digit, false);
        assert_eq!(d.app.camera, at, "keypad {digit} panned");
    }
    // 3 and 9 are the zoom's twins (143, 144; item 5506, §113.4): a press
    // is PageDown's and PageUp's step, held it pans nothing, and with a
    // modifier it is no entry.
    for (digit, page) in [(3, NamedKey::PageDown), (9, NamedKey::PageUp)] {
        d.key(named(page));
        let by_page = d.app.camera;
        assert_ne!(by_page, at, "{page:?} did not zoom");
        d.app.camera = at;
        pad(&mut d, digit, true);
        pad(&mut d, digit, false);
        assert_eq!(d.app.camera, by_page, "keypad {digit} and {page:?}");
        d.app.camera = at;
        d.app.input.mods.shift = true;
        pad(&mut d, digit, true);
        pad(&mut d, digit, false);
        d.app.input.mods.shift = false;
        assert_eq!(d.app.camera, at, "keypad {digit} zoomed under shift");
    }
    // Under ctrl the keypad pans nothing.
    d.app.input.mods.ctrl = true;
    d.app.ctrl = true;
    pad(&mut d, 6, true);
    present(&mut d);
    pad(&mut d, 6, false);
    d.app.input.mods.ctrl = false;
    d.app.ctrl = false;
    assert_eq!(d.app.camera, at, "keypad 6 under ctrl panned");

    // A line opened over a held arrow: the key pans no more, and the
    // pointer on the left edge still scrolls.
    d.down(named(NamedKey::ArrowRight));
    d.app.input.line = Some(String::new());
    present(&mut d);
    assert_eq!(d.app.camera, at, "a held arrow panned under the line");
    d.up(named(NamedKey::ArrowRight));
    d.move_to(0, 540);
    present(&mut d);
    assert_ne!(
        d.app.camera, at,
        "the left edge did not scroll under the line"
    );
    d.app.input.line = None;
    d.move_to(960, 540);

    // The diplomacy screen is modal (item 5399, §77.8): an arrow held
    // under it pans nothing, the left edge still scrolls, and shut, the
    // arrow pans again.
    d.app.camera = at;
    d.down(named(NamedKey::F9));
    d.up(named(NamedKey::F9));
    assert!(d.app.diplomacy.open, "F9 did not open the screen");
    d.down(named(NamedKey::ArrowRight));
    present(&mut d);
    assert_eq!(d.app.camera, at, "a held arrow panned under the screen");
    d.up(named(NamedKey::ArrowRight));
    d.move_to(0, 540);
    present(&mut d);
    assert_ne!(
        d.app.camera, at,
        "the left edge did not scroll under the screen"
    );
    d.move_to(960, 540);
    d.down(named(NamedKey::F9));
    d.up(named(NamedKey::F9));
    assert!(!d.app.diplomacy.open, "F9 did not shut the screen");
    d.app.camera = at;
    d.down(named(NamedKey::ArrowRight));
    present(&mut d);
    d.up(named(NamedKey::ArrowRight));
    assert_ne!(
        d.app.camera, at,
        "the arrow did not pan with the screen shut"
    );

    // No order of the window's. What a keypad digit feeds beside its pan
    // is the top row's digit still (parked 5384a).
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// The modifiers as the window delivers them.
fn mods(d: &mut Driver, ctrl: bool, alt: bool, shift: bool) {
    let mut m = winit::keyboard::ModifiersState::empty();
    m.set(winit::keyboard::ModifiersState::CONTROL, ctrl);
    m.set(winit::keyboard::ModifiersState::ALT, alt);
    m.set(winit::keyboard::ModifiersState::SHIFT, shift);
    d.app.deliver(crate::Delivered::Modifiers(m));
}

/// **F15: the game menu is modal** (item 5408, `docs/CLIENT_INPUT.md`
/// §77.9). `MainMenuBase::exec@0059ac80` ends `set_modal(3)`, which counts
/// the menu in `Window::modal_count`, and `Camera::check_scroll` then pans
/// on no key; it asks no modal count of an edge. The menu opened by F10
/// and by Escape: a held arrow and a held keypad 6 pan nothing across a
/// present, the left edge scrolls, and shut, the arrow pans again.
#[test]
fn the_game_menu_holds_the_keys_and_no_edge() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let at = d.app.camera;
    let mut now = 100;
    let mut present = |d: &mut Driver| {
        now += 100;
        d.tick(now);
    };
    for by in ["F10", "Escape"] {
        d.app.camera = at;
        if by == "F10" {
            d.key(named(NamedKey::F10));
        } else {
            d.open_menu();
        }
        assert!(d.app.input.menu, "{by} did not open the menu");
        d.down(named(NamedKey::ArrowRight));
        present(&mut d);
        d.up(named(NamedKey::ArrowRight));
        assert_eq!(
            d.app.camera, at,
            "a held arrow panned under the menu ({by})"
        );
        pad(&mut d, 6, true);
        present(&mut d);
        pad(&mut d, 6, false);
        assert_eq!(d.app.camera, at, "keypad 6 panned under the menu ({by})");
        d.move_to(0, 540);
        present(&mut d);
        assert_ne!(
            d.app.camera, at,
            "the left edge did not scroll under the menu ({by})"
        );
        d.move_to(960, 540);
        d.key(named(NamedKey::Escape));
        assert!(!d.app.input.menu, "Escape did not shut the menu ({by})");
        d.app.camera = at;
        d.down(named(NamedKey::ArrowRight));
        present(&mut d);
        d.up(named(NamedKey::ArrowRight));
        assert_ne!(
            d.app.camera, at,
            "the arrow did not pan with the menu shut ({by})"
        );
    }
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// **F15's gate on every window of ours, through the door** (item 5408,
/// §77.9; `pass-1225-reader-c.md` F2). Each of ours' windows over a game
/// (none, the line, the diplomacy screen, the menu, and the two popups,
/// ctrl Q's question and the rename box, the original's `Popup` 4 and 6,
/// item 5428, §85) under each of ctrl,
/// alt and shift: a held arrow pans across a present only with no window
/// and ctrl and alt up, as `Camera::check_scroll` answers its swept rows
/// (§77.2); the left edge scrolls under every one, as its 48 edge rows do.
/// The sweep test's edge rows read `KeyScroll::edges`; these read the
/// present's own edge path.
#[test]
fn every_window_of_ours_holds_the_keys_as_the_original_s_and_no_edge() {
    let Some(mut d) = Driver::game_with(&["--cheat-keys"]) else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let at = d.app.camera;
    let mut now = 100;
    let mut present = |d: &mut Driver| {
        now += 100;
        d.tick(now);
    };
    let mut parted = Vec::new();
    let windows = [
        "none",
        "line",
        "console",
        "diplomacy",
        "menu",
        "quit",
        "rename",
    ];
    for window in windows {
        match window {
            "line" => d.key(named(NamedKey::Enter)),
            // Ours' console line, `~` (item 5445, reader D's D1): it
            // stands for `ConsoleWin`, which `ConsoleWin::show`
            // makes the key capture and never `set_modal`s.
            "console" => d.key(ch("`")),
            "diplomacy" => d.key(named(NamedKey::F9)),
            "menu" => d.key(named(NamedKey::F10)),
            "quit" => {
                d.app.ctrl = true;
                d.key(ch("q"));
                d.app.ctrl = false;
            }
            "rename" => {
                // Option `0x117` on a city's own building, as the bar's
                // cell or its key sends it.
                let scene = d.app.world.runner.scene(Some(d.app.input.player));
                let city = scene
                    .buildings
                    .iter()
                    .find(|b| b.owner == d.app.input.player && b.active && b.in_city)
                    .expect("the harness game has a city")
                    .id;
                d.app.input.selection = vec![city];
                d.app.input.building = true;
                d.app.input(crate::input::Event::Rename);
            }
            _ => {}
        }
        let open = (
            d.app.input.line.is_some(),
            d.app.diplomacy.open,
            d.app.input.menu,
            d.app.input.quitting,
            d.app.input.renaming.is_some(),
        );
        assert_eq!(
            open,
            (
                matches!(window, "line" | "rename" | "console"),
                window == "diplomacy",
                window == "menu",
                window == "quit",
                window == "rename"
            ),
            "{window} did not open alone"
        );
        for ctrl in [false, true] {
            for alt in [false, true] {
                for shift in [false, true] {
                    let row = format!("{window} ctrl {ctrl} alt {alt} shift {shift}");
                    d.app.camera = at;
                    mods(&mut d, ctrl, alt, shift);
                    d.down(named(NamedKey::ArrowRight));
                    present(&mut d);
                    d.up(named(NamedKey::ArrowRight));
                    mods(&mut d, false, false, false);
                    let panned = d.app.camera != at;
                    if panned != (window == "none" && !ctrl && !alt) {
                        parted.push(format!("{row}: the key panned {panned}"));
                    }
                    d.app.camera = at;
                    mods(&mut d, ctrl, alt, shift);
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
        // The gate's two window terms as the present filed them: the
        // chat box's line is modal and the capture (`ChatBox::exec`'s
        // `set_modal(2)`), the console's the capture alone (D1).
        let gate = d.app.feel.gate;
        let want = match window {
            "none" => (false, false),
            "line" | "rename" => (true, true),
            "console" => (false, true),
            _ => (true, false),
        };
        assert_eq!(
            (gate.modal, gate.captured),
            want,
            "{window}'s modal and capture"
        );
        match window {
            "line" | "console" | "menu" | "quit" | "rename" => d.key(named(NamedKey::Escape)),
            "diplomacy" => d.key(named(NamedKey::F9)),
            _ => {}
        }
        assert!(
            d.app.input.line.is_none()
                && !d.app.diplomacy.open
                && !d.app.input.menu
                && !d.app.input.quitting
                && d.app.input.renaming.is_none(),
            "{window} did not shut"
        );
        assert!(
            d.app.page.is_none() && d.app.playing,
            "{window} left the game"
        );
    }
    assert!(
        parted.is_empty(),
        "{} of {} states part: {parted:#?}",
        parted.len(),
        windows.len() * 8
    );
    assert!(d.app.issued.is_empty(), "issued {:?}", d.app.issued);
}

/// **A stroke whose release a modal window took holds no edge off** (item
/// 5517, §115.8): the original leaves `dragging` 1 when the menu takes the
/// left's release, and `Camera::check_scroll@008440f0` scrolls at an edge
/// whatever it is. **Seen red** with `left_down.is_none()` back in `tick`.
#[test]
fn a_stroke_the_menu_ate_holds_no_edge_off() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.move_to(500, 500);
    d.press(MouseButton::Left);
    d.key(named(NamedKey::F10));
    assert!(d.app.input.menu, "F10 did not open the menu");
    d.release(MouseButton::Left);
    d.key(named(NamedKey::Escape));
    assert!(!d.app.input.menu, "Escape left the menu open");
    assert_eq!(d.app.dragging, 1, "the menu's release ended the stroke");
    let (_, h) = d.app.size().expect("the driver has a size");
    d.move_to(0, h as i32 / 2);
    d.tick(100);
    let at = d.app.camera;
    d.tick(200);
    assert_ne!(d.app.camera, at, "the edge did not scroll");
}
