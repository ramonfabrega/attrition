//! **F09 through the window** (item 5418, `docs/CLIENT_INPUT.md` §82.3):
//! a left press while the main view's right drag is held reaches the
//! input layer as [`input::Event::FormPress`], with the stroke's slop and
//! the pointer's number. A press that cycles leaves no left stroke, so its
//! release selects nothing (`Console::on_left_up@007cde90` returns on
//! `dragging` 2), and the right release mints the cycled form. A press
//! that does not cycle leaves `dragging` 3, and the right release mints
//! nothing.
use super::*;
use input::Event;
use rondata::commands::Command;
use sim::observe::ObjId;

/// A started game with one of slot 0's units selected, and bare ground.
fn game() -> Option<(Driver, ObjId, (i32, i32))> {
    let mut d = Driver::game()?;
    let (u, _) = *pairable(&d)
        .first()
        .expect("the opening screen holds slot 0's units");
    let ground = bare_ground(&mut d);
    d.app.input.selection = vec![u];
    d.app.input.building = false;
    Some((d, u, ground))
}

/// A right stroke from `at`, dragged past the slop or not, with `presses`
/// left presses while it is held (each let go before the right, or the
/// last held across it), and what the right release minted: the move's
/// `(set_angle, form, width)`, or nothing.
fn stroke(
    d: &mut Driver,
    (x, y): (i32, i32),
    dragged: bool,
    presses: usize,
    hold_last: bool,
) -> Option<(i32, i8, i8)> {
    d.move_to(x, y);
    d.press(MouseButton::Right);
    if dragged {
        for k in 1..=4 {
            d.move_to(x + 10 * k, y);
        }
    }
    for k in 0..presses {
        d.press(MouseButton::Left);
        if !(hold_last && k + 1 == presses) {
            d.release(MouseButton::Left);
        }
    }
    let n = d.app.minted.len();
    d.release(MouseButton::Right);
    if hold_last && presses > 0 {
        let fed = d.app.fed.len();
        d.release(MouseButton::Left);
        assert_eq!(
            d.app.fed.len(),
            fed,
            "the held left release fed {:?}",
            &d.app.fed[fed..]
        );
    }
    let order = d.app.minted.get(n).map(|o| o.2.clone())?;
    match order[1] {
        Command::MoveTo {
            set_angle,
            form,
            width,
            ..
        } => Some((set_angle, form, width)),
        ref other => panic!("the right release minted {other:?}"),
    }
}

#[test]
fn a_left_press_in_a_right_drag_cycles_the_formation_in_the_window() {
    let Some((mut d, u, ground)) = game() else {
        return;
    };
    // The control: the drag alone mints the press's formation.
    let (angle, f0, w0) = stroke(&mut d, ground, true, 0, false).expect("the drag mints its move");
    assert_eq!(angle, 1);
    // One, two and six presses, each let go; the last held across the
    // right release. The selection stands: no press reached `Press`.
    for (presses, hold) in [(1, false), (2, false), (6, false), (1, true)] {
        let fed = d.app.fed.len();
        let got = stroke(&mut d, ground, true, presses, hold);
        let want = (1, (f0 + presses as i8) % 5, w0);
        assert_eq!(got, Some(want), "{presses} presses, the last held: {hold}");
        assert_eq!(d.app.input.selection, [u], "{presses} presses selected");
        let forms = d.app.fed[fed..]
            .iter()
            .filter(|e| {
                matches!(
                    e,
                    Event::FormPress {
                        dragged: true,
                        cursor: -1
                    }
                )
            })
            .count();
        assert_eq!(forms, presses, "{:?}", &d.app.fed[fed..]);
        assert!(
            !d.app.fed[fed..]
                .iter()
                .any(|e| matches!(e, Event::Press { .. } | Event::Drag { .. })),
            "a cycling press fed the left's event: {:?}",
            &d.app.fed[fed..]
        );
    }
    // Before the slop, the pointer on the ground shows −1: the press
    // cycles, and the right click's move carries the form.
    assert_eq!(
        stroke(&mut d, ground, false, 1, false),
        Some((0, (f0 + 1) % 5, w0))
    );
    // A fresh right stroke starts from the press's formation again.
    assert_eq!(stroke(&mut d, ground, true, 0, false), Some((1, f0, w0)));
    // Under the profile's `prefs & 0x400` no press cycles: `dragging` 3,
    // and the right release mints nothing, the left held across it or
    // let go before it (its release is then the left click's).
    d.app.input.prefs.prefs |= 0x400;
    assert_eq!(stroke(&mut d, ground, true, 1, true), None);
    let fed = d.app.fed.len();
    assert_eq!(stroke(&mut d, ground, true, 1, false), None);
    assert!(
        d.app.fed[fed..]
            .iter()
            .any(|e| matches!(e, Event::Press { .. })),
        "the left release under 0x400 is a click: {:?}",
        &d.app.fed[fed..]
    );
    // Item 5430 (§87.3): under `dragging` 3 the left stroke is measured
    // from the right press under the right threshold (run), so one pixel
    // of move after the right drag's 40 crosses, and the release boxes from
    // the right press (the box's origin a reading of `on_left_up`). The
    // left click under `0x400` emptied the selection, and over an empty
    // one the right press starts no drag (item 5448, §87.3): select again.
    d.app.input.selection = vec![u];
    let (x, y) = ground;
    d.move_to(x, y);
    d.press(MouseButton::Right);
    for k in 1..=4 {
        d.move_to(x + 10 * k, y);
    }
    d.press(MouseButton::Left);
    let fed = d.app.fed.len();
    d.move_to(x + 41, y);
    d.release(MouseButton::Left);
    assert!(
        d.app.fed[fed..]
            .iter()
            .any(|e| matches!(e, Event::Drag { x0, y0, .. } if (*x0, *y0) == (x, y))),
        "the left release under dragging 3 is a box from the right press: {:?}",
        &d.app.fed[fed..]
    );
    d.release(MouseButton::Right);
    d.app.input.prefs.prefs &= !0x400;
    d.app.input.selection = vec![u];
    assert_eq!(
        stroke(&mut d, ground, true, 1, false),
        Some((1, (f0 + 1) % 5, w0))
    );
}

/// **A right press over an empty selection** (item 5448,
/// `docs/CLIENT_INPUT.md` §87.3): `Console::down@007cd8f0` runs a right
/// press's body only on a counted select group, so on run1164's packet it
/// leaves `dragging` 0 and `select_x`/`drag_x` as they stood. A left press
/// under it is then the left's own (`dragging` 1, `select_x` its pixel,
/// `drag_x` its ground point): measured from itself under the left
/// thresholds, boxed from itself, and cleared by the right release
/// (`on_right_up` on `dragging` 1 writes 0), which issues nothing.
/// **Seen red** on the base: the box ran from the right press.
#[test]
fn a_right_press_over_an_empty_selection_starts_no_drag() {
    let Some((mut d, u, ground)) = game() else {
        return;
    };
    let (x, y) = ground;
    let held_right = |d: &mut Driver| {
        d.app.input.selection.clear();
        d.move_to(x, y);
        d.press(MouseButton::Right);
        for k in 1..=4 {
            d.move_to(x + 10 * k, y);
        }
    };
    // The left stroke from its own pixel: one pixel of move does not cross
    // the left thresholds, and its release is the click at its press.
    held_right(&mut d);
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.move_to(x + 41, y);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Press { x: x + 40, y }],
        "the left stroke under an idle right press"
    );
    let n = d.app.minted.len();
    d.release(MouseButton::Right);
    assert_eq!(d.app.fed.len(), fed + 1, "{:?}", &d.app.fed[fed..]);
    assert_eq!(d.app.minted.len(), n);
    // Crossed (past the high threshold, 64), the box runs from the left
    // press, not the right's.
    held_right(&mut d);
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.move_to(x + 40, y + 100);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Drag {
            x0: x + 40,
            y0: y,
            x1: x + 40,
            y1: y + 100
        }],
        "the box under an idle right press"
    );
    d.release(MouseButton::Right);
    assert_eq!(d.app.fed.len(), fed + 1, "{:?}", &d.app.fed[fed..]);
    // Held across the right release, the left loses its release.
    held_right(&mut d);
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.release(MouseButton::Right);
    d.release(MouseButton::Left);
    assert_eq!(d.app.fed.len(), fed, "{:?}", &d.app.fed[fed..]);
    // A left click that selects under it, and the right release still
    // issues nothing (`on_right_up` on `dragging` 0, a counted group:
    // nothing, run).
    let (_, at) = *pairable(&d)
        .iter()
        .find(|(o, _)| *o == u)
        .expect("the unit is on screen");
    d.app.input.selection.clear();
    d.move_to(x, y);
    d.press(MouseButton::Right);
    d.move_to(at.0, at.1);
    d.press(MouseButton::Left);
    d.release(MouseButton::Left);
    assert!(
        d.app.input.selection.contains(&u),
        "the left click selected {:?}",
        d.app.input.selection
    );
    let n = d.app.minted.len();
    d.move_to(at.0 + 80, at.1);
    d.release(MouseButton::Right);
    assert_eq!(d.app.minted.len(), n, "{:?}", &d.app.minted[n..]);
    // The control: over a counted group the same right press still drags.
    d.app.input.selection = vec![u];
    assert_eq!(stroke(&mut d, ground, true, 0, false).map(|m| m.0), Some(1));
}
