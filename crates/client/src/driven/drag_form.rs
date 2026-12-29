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
        // Apart in time: a double would select what is under it as well
        // (item 5733, §66.4).
        d.app.double_click.reset();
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
            !d.app.fed[fed..].iter().any(|e| matches!(
                e,
                Event::Press { .. } | Event::Click { .. } | Event::Drag { .. }
            )),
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
    // let go before it (its release is then the left click's, its 2-D
    // point the midpoint with the right press, item 5455, §95.1 row 24).
    d.app.input.prefs.prefs |= 0x400;
    assert_eq!(stroke(&mut d, ground, true, 1, true), None);
    let fed = d.app.fed.len();
    assert_eq!(stroke(&mut d, ground, true, 1, false), None);
    let (x, y) = ground;
    assert!(
        d.app.fed[fed..].contains(&Event::Click {
            x: x + 40,
            y,
            px: x + 20,
            py: y
        }),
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
        [Event::Click {
            x: x + 41,
            y,
            px: (2 * x + 81) >> 1,
            py: y
        }],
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

/// A right press at `(x, y)` over the selection, dragged 40 pixels past
/// the slop, and held: `dragging` 2 on a counted group.
fn held_right_drag(d: &mut Driver, (x, y): (i32, i32)) {
    d.move_to(x, y);
    d.press(MouseButton::Right);
    for k in 1..=4 {
        d.move_to(x + 10 * k, y);
    }
}

/// **C1: a right press under a held left stroke** (item 5455,
/// `docs/CLIENT_INPUT.md` §95.1 rows 5, 9, 14, 21, 31): over a counted
/// group `Console::down@007cd8f0` ORs 2 into the left's 1, so `dragging`
/// is 3 and `clicking` 1 again. `on_right_up@007cd3c0` issues only from
/// 2, so neither release order moves; the left stroke is measured from
/// its own press under the right threshold, and a right release first
/// leaves the left's release on `dragging` 0, which returns.
#[test]
fn a_right_press_under_a_held_left_issues_nothing() {
    let Some((mut d, _, (x, y))) = game() else {
        return;
    };
    // The right released first: no order, and the left loses its release.
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.move_to(x + 5, y);
    let (fed, n) = (d.app.fed.len(), d.app.minted.len());
    d.press(MouseButton::Right);
    d.release(MouseButton::Right);
    d.release(MouseButton::Left);
    assert_eq!(d.app.minted.len(), n, "{:?}", &d.app.minted[n..]);
    assert_eq!(d.app.fed[fed..], [], "the right first");
    // The left released first: the click (its ray at the cursor, its point
    // the midpoint with its press), then a right release that issues nothing.
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.move_to(x + 5, y);
    let (fed, n) = (d.app.fed.len(), d.app.minted.len());
    d.press(MouseButton::Right);
    d.release(MouseButton::Left);
    d.release(MouseButton::Right);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Click {
            x: x + 5,
            y,
            px: (2 * x + 5) >> 1,
            py: y
        }],
        "the left first"
    );
    assert_eq!(d.app.minted.len(), n, "{:?}", &d.app.minted[n..]);
    // Under the right threshold (6) from the left's press, 20 pixels box.
    d.app.input.selection = vec![own_unit(&d)];
    d.move_to(x, y);
    d.press(MouseButton::Left);
    d.move_to(x + 5, y);
    let (fed, n) = (d.app.fed.len(), d.app.minted.len());
    d.press(MouseButton::Right);
    d.move_to(x + 20, y);
    d.release(MouseButton::Left);
    d.release(MouseButton::Right);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Drag {
            x0: x,
            y0: y,
            x1: x + 20,
            y1: y
        }],
        "the right threshold"
    );
    assert_eq!(d.app.minted.len(), n, "{:?}", &d.app.minted[n..]);
}

/// **C2: a second left press under the same right drag** (item 5455,
/// §95.1 row 7): the first, which did not cycle, left `dragging` 3, and
/// its release wrote 0 (`on_left_up@007cde90` :174, :699). The second is
/// then the left's own from 0: `select_x` its pixel, the left thresholds.
#[test]
fn a_second_left_press_after_one_that_did_not_cycle_is_the_left_s_own() {
    let Some((mut d, _, (x, y))) = game() else {
        return;
    };
    d.app.input.prefs.prefs |= 0x400;
    held_right_drag(&mut d, (x, y));
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Click {
            x: x + 40,
            y,
            px: x + 20,
            py: y
        }],
        "the first, under dragging 3"
    );
    d.move_to(x + 50, y);
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.move_to(x + 51, y);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Click {
            x: x + 51,
            y,
            px: x + 50,
            py: y
        }],
        "the second, the left's own"
    );
    let n = d.app.minted.len();
    d.release(MouseButton::Right);
    assert_eq!(d.app.minted.len(), n, "{:?}", &d.app.minted[n..]);
}

/// **C6: another slot's selection, and a selection wholly off the map, do
/// not cycle** (item 5455, §95.1 row 12): `is_dragging_formation@007c62c0`
/// asks `Group::can_activate@00708290(1, −1)`, which answers 0 for a group
/// whose `who` byte is not the console's (listing `708331`) and for one
/// with no member on the map or of the air. The press leaves `dragging`
/// 3, and its release is the click.
#[test]
fn another_slot_s_selection_does_not_cycle_the_formation() {
    let Some((mut d, u, (x, y))) = game() else {
        return;
    };
    let unmoved = |d: &mut Driver| {
        held_right_drag(d, (x, y));
        let fed = d.app.fed.len();
        d.press(MouseButton::Left);
        d.release(MouseButton::Left);
        let left = d.app.fed[fed..].to_vec();
        let n = d.app.minted.len();
        d.release(MouseButton::Right);
        (left, d.app.minted.len() - n)
    };
    let click = [Event::Click {
        x: x + 40,
        y,
        px: x + 20,
        py: y,
    }];
    d.app.input.selection = vec![ObjId { who: 1, o: u.o }];
    d.app.input.group_who = 1;
    assert_eq!(unmoved(&mut d), (click.to_vec(), 0), "another slot's");
    // Wholly off the map, and not of the air.
    d.app.input.selection = vec![u];
    d.app.input.group_who = 0;
    let at = {
        let sim = d.app.world.runner.sim();
        let k = sim
            .units
            .iter()
            .rposition(|v| v.owner == u.who && v.index == u.o)
            .expect("the unit");
        assert!(!sim.unit_is_air(k));
        k
    };
    d.app.world.runner.sim_mut_for_a_test().units[at].on_map = false;
    assert_eq!(unmoved(&mut d), (click.to_vec(), 0), "off the map");
    d.app.world.runner.sim_mut_for_a_test().units[at].on_map = true;
    // The control: the slot's own, on the map, cycles.
    d.app.input.selection = vec![u];
    let (left, minted) = unmoved(&mut d);
    assert!(
        matches!(left[..], [Event::FormPress { .. }]) && minted == 1,
        "the control cycled: {left:?}, {minted} minted"
    );
}

/// **C7: an unmoved left click under `dragging` 3** (item 5455, §95.1 row
/// 24): `select_x` stood at the right press, so `left_click@007c3bc0`'s
/// 2-D point is the midpoint of the right press and the cursor, its ray
/// at the cursor.
#[test]
fn an_unmoved_click_under_dragging_3_picks_at_the_midpoint() {
    let Some((mut d, _, (x, y))) = game() else {
        return;
    };
    d.app.input.prefs.prefs |= 0x400;
    held_right_drag(&mut d, (x, y));
    d.move_to(x + 120, y + 30);
    // A move under `dragging` 2 is the right stroke's alone.
    let fed = d.app.fed.len();
    d.press(MouseButton::Left);
    d.release(MouseButton::Left);
    assert_eq!(
        d.app.fed[fed..],
        [Event::Click {
            x: x + 120,
            y: y + 30,
            px: x + 60,
            py: y + 15
        }],
        "the click under dragging 3"
    );
    d.release(MouseButton::Right);
}

/// **F09's arm: a cycled right drag let go on a line of the score list
/// orders nothing** (item 5566, `docs/CLIENT_INPUT.md` §125.2's four rows,
/// run on run2886): the left release dropped the capture, so the hit test
/// names the line, whose window does nothing with a right release, and
/// `dragging` stays 2. A plain drag's release is the console's, which holds
/// the mouse wherever it is.
#[test]
fn a_cycled_drag_let_go_on_a_score_line_orders_nothing() {
    // A game a row, as the original's are a packet a row: an order after the
    // first says its group in two bytes less.
    let run = |cycled: bool, drag: bool, on_line: bool| {
        let (mut d, _, ground) = game()?;
        assert_eq!(d.app.input.stat_mode, 0, "a fresh profile's page");
        let size = d.app.size().expect("a size");
        let lines = crate::frame::score_spots(&d.app.world, &d.app.input, size);
        let (of, r) = *lines.last().expect("a line");
        let (x, y) = match on_line {
            true => (r.x + r.w / 2, r.y + r.h / 2),
            false => (ground.0 + 60, ground.1),
        };
        let n = d.app.minted.len();
        if drag {
            held_right_drag(&mut d, ground);
            if cycled {
                d.press(MouseButton::Left);
                d.release(MouseButton::Left);
            }
            d.move_to(x, y);
        } else {
            d.move_to(x, y);
            d.press(MouseButton::Right);
        }
        let to = d.app.mouse_window(false, (x, y));
        d.release(MouseButton::Right);
        let console = to == crate::MouseWindow::Console;
        assert!(console || to == crate::MouseWindow::Score(of), "{to:?}");
        let sent = d.app.minted[n..].iter();
        let bytes: usize = sent.map(|o| rondata::commands::encode(&o.2).len()).sum();
        Some((console, d.app.dragging, bytes))
    };
    // Cycled, a drag, let go on a line: the console's, `dragging`, bytes.
    let rows = [
        ((false, false, true), (false, 0, 0)),
        ((false, true, true), (true, 0, 27)),
        ((true, true, true), (false, 2, 0)),
        ((true, true, false), (true, 0, 27)),
    ];
    for ((cycled, drag, on_line), want) in rows {
        let Some(got) = run(cycled, drag, on_line) else {
            return;
        };
        let row = (cycled, drag, on_line);
        assert_eq!(got, want, "cycled, a drag, on a line: {row:?}");
    }
}

/// **A left click on a line opens its leader's diplomacy** (item 5566,
/// `StatWin::on_spot_left_click@007f0cb0`): another leader's, once met.
#[test]
fn a_left_click_on_a_score_line_opens_that_leader_s_diplomacy() {
    let Some((mut d, _, ground)) = game() else {
        return;
    };
    let size = d.app.size().expect("a size");
    let me = d.app.input.player;
    let lines = crate::frame::score_spots(&d.app.world, &d.app.input, size);
    let of = |who: usize| {
        let spot = crate::frame::score::Spot::Leader(who);
        let (_, r) = lines.iter().find(|l| l.0 == spot).expect("its line");
        (r.x + r.w / 2, r.y + r.h / 2)
    };
    let (own, other) = (usize::from(me), usize::from(me == 0));
    // The rows: whether met, the press, the release, whom it opens.
    let rows = [
        (true, of(own), of(own), None),
        (false, of(other), of(other), None),
        (true, ground, of(other), None),
        (true, of(own), of(other), Some(other as u8)),
        (true, of(other), of(other), Some(other as u8)),
    ];
    for (k, (met, press, release, want)) in rows.into_iter().enumerate() {
        d.app.diplomacy.close();
        let treaties = &mut d.app.world.runner.sim_mut_for_a_test().leaders.treaties;
        let word = &mut treaties[own][other];
        *word = *word & !1 | i32::from(met);
        d.move_to(press.0, press.1);
        d.press(MouseButton::Left);
        d.move_to(release.0, release.1);
        d.release(MouseButton::Left);
        assert_eq!(d.app.diplomacy.whom, want, "row {k}");
    }
    // The diplomacy page's line does the same, and a beaten leader's opens
    // nothing on either (item 5601).
    let click = |d: &mut Driver, page: u32| {
        d.app.diplomacy.close();
        d.app.input.stat_mode = page;
        let lines = crate::frame::score_spots(&d.app.world, &d.app.input, size);
        let spot = crate::frame::score::Spot::Leader(other);
        let (_, r) = lines.iter().find(|l| l.0 == spot).expect("its line");
        d.move_to(r.x + r.w / 2, r.y + r.h / 2);
        d.press(MouseButton::Left);
        d.release(MouseButton::Left);
        d.app.diplomacy.whom
    };
    for page in [crate::frame::pages::DIPLOMACY, 0] {
        assert_eq!(click(&mut d, page), Some(other as u8), "page {page}");
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.leaders.defeated[other] = true;
        assert_eq!(click(&mut d, page), None, "beaten, page {page}");
        d.app.world.runner.sim_mut_for_a_test().leaders.defeated[other] = false;
    }
}
