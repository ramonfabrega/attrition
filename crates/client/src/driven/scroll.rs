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
    for digit in [1, 3, 5, 7, 9] {
        pad(&mut d, digit, true);
        present(&mut d);
        pad(&mut d, digit, false);
        assert_eq!(d.app.camera, at, "keypad {digit} panned");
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
