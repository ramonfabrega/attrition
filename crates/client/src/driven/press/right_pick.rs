//! Item 5645 (`docs/CLIENT_INPUT.md` §147): the right button on the main view
//! with a pick armed or a ping held, each package held to the one the
//! original's own handlers write on run1164's packet
//! (`tools/recomp/right_pick.py`), its objects named as the stage's.
use super::map_pick::{expected_at, mapped, select};
use super::*;
use input::{OPTION_PING as PING, PARADROP, RIGHT_CLICK_EXECUTE as EXECUTE};

/// The run's press point (`PRESS`).
const POINT: (i32, i32) = (24990, 24845);
/// A site's type, any.
const SITE: i32 = 424;

/// What is armed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    None,
    Pick(i32),
    Spell,
    Garrison,
    Site,
}

/// `(the pick, the packet's member, the click's package under `EXECUTE`, the
/// drag's package)`; `None` where the run did not return. With `EXECUTE`
/// clear every click but the first's is empty.
type Row = (Arm, i16, Option<&'static str>, &'static str);

/// `~/ron-data/right-pick/run1164.tsv`'s `pick` rows with the pick's own
/// selection.
fn table() -> Vec<Row> {
    use input::{
        OPTION_AIRSTRIKE as AIR, OPTION_ATTACK_GROUND as GROUND, OPTION_ATTACK_TO as ATTACK,
        OPTION_MOVE_TO as GO, OPTION_PATROL as PATROL, OPTION_REPAIR as REPAIR,
    };
    const GATHER: i32 = frame::slots::OPTION_GATHER;
    const MOVE: &str = "0001015800079e6100000d61000000000000000000000102003200";
    const FACE: &str = "0001015800079e6100000d61000001000000000000400102003200";
    const FACE_1: &str = "0001010100079e6100000d61000001000000000000400102093200";
    const PLANE_PATROL: &str = "0001012d000a9e6100000d61000002";
    vec![
        (Arm::None, 88, Some(MOVE), FACE),
        (
            Arm::Pick(ATTACK),
            88,
            Some("0001015800079e6100000d61000000000000000000000202ffff00"),
            FACE,
        ),
        (Arm::Pick(GO), 88, Some(MOVE), FACE),
        (
            Arm::Pick(PATROL),
            88,
            Some("00010158000a9e6100000d61000002"),
            FACE,
        ),
        (
            Arm::Pick(GROUND),
            88,
            Some("0001015800099e6100000d61000002"),
            FACE,
        ),
        (
            Arm::Pick(AIR),
            88,
            Some("00010158000b9e6100000d61000002000000000000000000000000000000"),
            FACE,
        ),
        (Arm::Pick(AIR), 45, Some(PLANE_PATROL), PLANE_PATROL),
        (
            Arm::Pick(GATHER),
            2022,
            Some("000101e607169e6100000d6100000000000000000000"),
            "",
        ),
        (Arm::Spell, 88, Some(""), FACE),
        (Arm::Pick(REPAIR), 1, Some(""), FACE_1),
        (Arm::Garrison, 88, Some(""), FACE),
        (Arm::Site, 1, None, FACE_1),
        (Arm::Pick(PING), 88, Some("329e6100000d610000"), FACE),
    ]
}

fn arm(s: &mut Stage, arm: Arm) {
    let input = &mut s.d.app.input;
    match arm {
        Arm::None => {}
        Arm::Pick(o @ frame::slots::OPTION_GATHER) => s.d.app.input(input::Event::Pick(o)),
        Arm::Pick(o) => input.picking = Some(o),
        Arm::Spell => input.casting = Some(PARADROP),
        Arm::Garrison => input.garrisoning = true,
        Arm::Site => input.placing = Some(SITE),
    }
}

/// [`mapped`]'s stage and foe, and a pixel of bare ground on the map.
fn staged() -> Option<(Stage, ObjId, (i32, i32))> {
    let (mut s, foe, _) = mapped()?;
    let extent = s.d.app.map_extent().expect("the map's extent");
    let on = |(x, y): (i32, i32)| (0..extent.0).contains(&x) && (0..extent.1).contains(&y);
    let bare = bare_ground_where(&mut s.d, |d, (x, y)| {
        on(ground(&mut d.app, (x, y))) && on(ground(&mut d.app, (x + 120, y)))
    });
    Some((s, foe, bare))
}

/// The ground under a pixel of the main view.
pub(super) fn ground(a: &mut App, at: (i32, i32)) -> (i32, i32) {
    let p = a
        .under_view(|_, v| input::ground_at(v, at.0, at.1))
        .expect("ground");
    (p.x, p.y)
}

/// The run's package at the stage's ground, facing the stage's drag and in
/// the stage's own formation.
fn want(
    s: &mut Stage,
    hex: &str,
    names: &[(i16, i16, i16)],
    from: (i32, i32),
    to: (i32, i32),
) -> Vec<Vec<Command>> {
    let (p, q) = (ground(&mut s.d.app, from), ground(&mut s.d.app, to));
    if hex.starts_with("32") {
        return vec![vec![Command::Ping { x: p.0, y: p.1 }]];
    }
    let mut want = expected_at(hex, names, POINT, p);
    let sel = s.d.app.input.selection.clone();
    let own = s.d.app.under_view(|_, v| v.formation(&sel));
    for c in want.iter_mut().flatten() {
        if let Command::MoveTo {
            set_angle,
            angle,
            form,
            width,
            ..
        } = c
        {
            if *set_angle != 0 {
                *angle = sim::movement::find_angle(q.0 - p.0, q.1 - p.1).0;
            }
            if *width >= 0 {
                (*form, *width) = own;
            }
        }
    }
    want
}

/// **A right button on the main view with a pick armed**
/// (`Console::on_right_up@007cd3c0`, `right_click@007c4e70` :32-:41; run).
/// A click drops the pick and its page and orders nothing; under the
/// profile's `right_click_execute` it gives the pick's own order. A drag
/// asks no pick: its order goes and the pick stands. With nothing selected
/// neither orders anything, and the move that brings the pointer there has
/// dropped every pick but the ping (item 5666, §153).
#[test]
fn a_right_button_on_the_main_view_under_a_pick() {
    let Some((mut s, foe, bare)) = staged() else {
        return;
    };
    let fresh = s.d.app.input.prefs.prefs;
    assert_eq!(fresh & EXECUTE, 0, "the fresh profile");
    let to = (bare.0 + 120, bare.1);
    let (mut wrong, mut cells) = (Vec::new(), 0);
    for (what, member, executed, dragged) in table() {
        for execute in [false, true] {
            for drag in [false, true] {
                for selected in [true, false] {
                    let hex = match (selected, drag, execute, what) {
                        (false, ..) => Some(""),
                        (_, true, ..) => Some(dragged),
                        (_, _, false, w) if w != Arm::None => Some(""),
                        _ => executed,
                    };
                    let Some(hex) = hex else {
                        continue;
                    };
                    let names = select(&mut s, member, foe);
                    s.d.app.input.prefs.prefs = fresh | if execute { EXECUTE } else { 0 };
                    // Gather's arm asks for its building.
                    arm(&mut s, what);
                    if !selected {
                        s.d.app.input.selection.clear();
                    }
                    s.d.app.input.page = (member == 1).then_some(0);
                    s.d.move_to(bare.0, bare.1);
                    let n = s.d.app.minted.len();
                    let want = want(&mut s, hex, &names, bare, to);
                    s.d.press(MouseButton::Right);
                    if drag {
                        s.d.move_to(to.0, to.1);
                    }
                    s.d.release(MouseButton::Right);
                    let a = &s.d.app;
                    let got: Vec<_> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
                    // The garrison pick looks for a building, and stands
                    // where it finds none.
                    let stands = match (what, selected) {
                        (Arm::None, _) => false,
                        (_, false) => what == Arm::Pick(PING),
                        _ => drag || (execute && what == Arm::Garrison),
                    };
                    let page = member == 1 && selected && drag;
                    let left = (a.input.armed(), a.input.page.is_some());
                    cells += 1;
                    if got != want || left != (stands, page) {
                        wrong.push(format!(
                            "{what:?} {member} execute {execute} drag {drag} selected {selected}: \
                             {got:?} (armed, page) {left:?}, not {want:?} {:?}",
                            (stands, page)
                        ));
                    }
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    // 13 rows by 8, and the site's one click the run did not return from.
    assert_eq!(cells, 13 * 8 - 1);
}

/// A step under the held ping.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Step {
    Left,
    Right,
    LeftUp,
    RightUp,
    /// Insert, the pick armed only now.
    Arm,
    /// Past the right button's slop.
    Moved,
    Escape,
}

/// **A held ping and the right button** (run, the table's `ping` rows):
/// `(the steps, whether the `ping` goes with a selection and with none, the
/// pick after)`. The right press ORs 2 into `dragging` 4 over a selection,
/// so the hold no longer sends by itself, but the left's release still
/// finds the pick armed. The right's release orders nothing and ends the
/// hold, the pick standing.
#[test]
fn a_right_press_under_a_ping_held_on_the_main_view() {
    use Step::{Arm as Insert, Escape, Left, LeftUp, Moved, Right, RightUp};
    let Some((mut s, foe, bare)) = staged() else {
        return;
    };
    type Hold = (&'static [Step], [bool; 2], bool);
    let rows: [Hold; 10] = [
        (&[Left, LeftUp], [true, true], false),
        (&[Left, Right, RightUp, LeftUp], [false, false], true),
        (&[Left, Right, LeftUp, RightUp], [true, true], false),
        (&[Left, Right, Moved, LeftUp, RightUp], [true, true], false),
        (&[Left, Right, Moved, RightUp, LeftUp], [false, false], true),
        (
            &[Left, Right, Escape, LeftUp, RightUp],
            [false, true],
            false,
        ),
        (
            &[Left, Right, Escape, RightUp, LeftUp],
            [false, false],
            false,
        ),
        (&[Right, Left, LeftUp, RightUp], [true, true], false),
        (&[Right, Left, RightUp, LeftUp], [false, false], true),
        (&[Left, Insert, LeftUp], [true, true], false),
    ];
    let mut wrong = Vec::new();
    for (steps, sent, armed) in rows {
        for (selected, sent) in [true, false].into_iter().zip(sent) {
            select(&mut s, 88, foe);
            if !selected {
                s.d.app.input.selection.clear();
            }
            s.d.app.input.picking = (!steps.contains(&Insert)).then_some(PING);
            s.d.move_to(bare.0, bare.1);
            let n = s.d.app.minted.len();
            let mut at = bare;
            for step in steps {
                match step {
                    Left => s.d.press(MouseButton::Left),
                    Right => s.d.press(MouseButton::Right),
                    LeftUp => s.d.release(MouseButton::Left),
                    RightUp => s.d.release(MouseButton::Right),
                    Moved => {
                        at = (bare.0 + 12, bare.1);
                        s.d.move_to(at.0, at.1);
                    }
                    Insert => s.d.app.input.picking = Some(PING),
                    // Its effect on the pick alone: with nothing selected
                    // the key is the menu's.
                    Escape => s.d.app.input.exec_no_option(),
                }
            }
            let (x, y) = ground(&mut s.d.app, at);
            let want = if sent {
                vec![vec![Command::Ping { x, y }]]
            } else {
                vec![]
            };
            let a = &s.d.app;
            let got: Vec<_> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
            let left = (a.input.armed(), a.dragging);
            if got != want || left != (armed, 0) {
                wrong.push(format!(
                    "{steps:?} selected {selected}: {got:?} (armed, dragging) {left:?}, \
                     not {want:?} {armed}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of 20:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A move over the main view with a pick armed**
/// (`Console::on_mouse_move@007cef20` :183-:207; run, the instrument's `move`
/// rows, item 5666, §153). With nothing selected every pick but the ping goes
/// and its page with it, whatever button is down; `dragging` 4 has returned
/// ahead of the test. With a selection every one stands.
#[test]
fn a_move_with_nothing_selected_drops_every_pick_but_the_ping() {
    let Some((mut s, foe, bare)) = staged() else {
        return;
    };
    let (mut wrong, mut cells) = (Vec::new(), 0);
    for (what, member, ..) in table() {
        for dragging in 0..5 {
            for selected in [true, false] {
                select(&mut s, member, foe);
                s.d.move_to(bare.0, bare.1);
                arm(&mut s, what);
                if !selected {
                    s.d.app.input.selection.clear();
                }
                s.d.app.input.page = Some(0);
                s.d.app.dragging = dragging;
                let n = s.d.app.minted.len();
                s.d.move_to(bare.0 + 1, bare.1);
                let a = &s.d.app;
                let stands =
                    selected || dragging == 4 || matches!(what, Arm::None | Arm::Pick(PING));
                let want = (stands && what != Arm::None, stands, dragging, n);
                let got = (
                    a.input.armed(),
                    a.input.page.is_some(),
                    a.dragging,
                    a.minted.len(),
                );
                cells += 1;
                if got != want {
                    wrong.push(format!(
                        "{what:?} dragging {dragging} selected {selected}: \
                         (armed, page, dragging, orders) {got:?}, not {want:?}"
                    ));
                }
                s.d.app.dragging = 0;
                s.d.app.input.exec_no_option();
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!(cells, 13 * 5 * 2);
}

/// **The last member dies under an armed pick** (the instrument's `dead`
/// rows, item 5666, §153.2): how a person comes to hold a pick over nothing.
/// `SelectGroup::get_num@007169f0` counts the live members, so the pick
/// stands until the pointer moves over the main view and goes then, the dead
/// one still in the list. The ping stands, and so does a pick with a live
/// member left.
#[test]
fn a_pick_over_a_dead_selection_goes_at_the_next_move() {
    let Some((mut s, foe, bare)) = staged() else {
        return;
    };
    const GATHER: i32 = frame::slots::OPTION_GATHER;
    let attack = Arm::Pick(input::OPTION_ATTACK_TO);
    // The pick, the member that dies, a live one beside it, the pick after.
    // The dead stay dead, so a row's own dies in it.
    let rows = [
        (attack, 1, Some(45), true),
        (attack, 45, None, false),
        (attack, 88, None, false),
        (Arm::Spell, 88, None, false),
        (Arm::Garrison, 88, None, false),
        (Arm::Pick(PING), 88, None, true),
        (Arm::Pick(GATHER), 2022, None, false),
    ];
    let mut wrong = Vec::new();
    for (what, member, beside, stands) in rows {
        let live = beside.map(|b| {
            select(&mut s, b, foe);
            s.d.app.input.selection[0]
        });
        select(&mut s, member, foe);
        s.d.app.input.selection.extend(live);
        arm(&mut s, what);
        s.d.app.input.page = Some(0);
        let dies = s.d.app.input.selection[0];
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        if let Some(b) = sim.building_by_o(dies.who, dies.o) {
            sim.die_building(b);
        } else if let Some(u) =
            (sim.units.iter()).position(|u| u.alive() && u.owner == dies.who && u.index == dies.o)
        {
            sim.cheat_die_unit(u);
        }
        let held = s.d.app.input.selection.clone();
        let state = |a: &App| (a.input.armed(), a.input.page.is_some());
        let frame = s.d.app.world.runner.frame();
        step_past(&mut s.d, frame);
        let before = state(&s.d.app);
        s.d.move_to(bare.0, bare.1);
        s.d.move_to(bare.0 + 1, bare.1);
        let got = (before, state(&s.d.app), s.d.app.input.selection == held);
        let want = ((true, true), (stands, stands), true);
        if got != want {
            wrong.push(format!(
                "{what:?} {member} beside {beside:?}: (before the move, after, kept) {got:?}, \
                 not {want:?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of 7:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
