//! **An order the window mints reaches the game** (item 5490,
//! `docs/CLIENT_INPUT.md` §110, P30): each drive presses the window's own
//! button or key and reads the simulation after the turn, not the order
//! minted.
use super::*;
use rondata::commands::Command;
use sim::observe::ObjId;

/// A Catapult of slot 0's beside its first unit, selected alone.
fn a_catapult(d: &mut Driver) -> ObjId {
    let at = d.app.world.runner.scene(Some(0)).units[0].pos;
    let ty = sim::ids::ty::CATAPULT as i32 - rondata::load::BASE_UNITTYPES;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let i = sim.init_unit(0, ty as usize, at);
    let id = ObjId {
        who: 0,
        o: sim.units[i].index,
    };
    select(d, id);
    id
}

fn select(d: &mut Driver, id: ObjId) {
    d.app.input.selection = vec![id];
    d.app.input.building = false;
}

fn pos(d: &Driver, id: ObjId) -> sim::Pos {
    let u = record_unit(d, id);
    d.app.world.runner.sim().units[u].pos
}

/// `n` frames of the walk, by the window's clock.
fn frames(d: &mut Driver, n: i64) {
    let to = d.app.world.runner.frame() + n;
    step_past(d, to - 1);
}

/// The centre of the panel's cell for a typeless `option`.
fn cell(d: &Driver, option: i32) -> (i32, i32) {
    let size = d.app.size().unwrap();
    let cells = frame::laid_cells(&d.app.world, &d.app.input, size);
    let c = cells
        .iter()
        .find(|c| c.slot.ty < 0 && c.slot.option == option)
        .unwrap_or_else(|| panic!("the panel lays no option {option}"));
    (c.rect.x + c.rect.w / 2, c.rect.y + c.rect.h / 2)
}

/// **The first act**: a unit walks, the panel's HALT is clicked, and it
/// stands. The control is the same walk with no click.
#[test]
fn a_halt_pressed_stops_the_unit_that_walks() {
    let mut walked = Vec::new();
    for halt in [false, true] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        let id = a_catapult(&mut d);
        let from = pos(&d, id);
        let to = sim::Pos::new(from.x + 6_000, from.y);
        let group = Command::Group {
            who: 0,
            objects: vec![id.o],
        };
        let frame = d.app.world.runner.frame() as i32;
        let walk = Command::MoveTo {
            to_x: to.x,
            to_y: to.y,
            set_angle: 0,
            angle: 0,
            orders: 1,
            queued: 2,
            form: 0,
            width: -1,
            disembark: 0,
        };
        d.app.issue_minted((frame, 0, vec![group, walk]));
        frames(&mut d, 40);
        let before = pos(&d, id);
        assert_ne!(before, from, "the unit never walked");
        if halt {
            let n = d.app.minted.len();
            let (x, y) = cell(&d, input::OPTION_HALT);
            d.click(MouseButton::Left, x, y);
            let last = d.app.minted.get(n).and_then(|o| o.2.last().cloned());
            assert_eq!(last, Some(Command::Halt), "the button minted no halt");
        }
        frames(&mut d, 2);
        let stood = pos(&d, id);
        frames(&mut d, 40);
        let after = pos(&d, id);
        println!("halt {halt}: {from:?} {before:?} {stood:?} {after:?}");
        walked.push(after != stood);
    }
    assert_eq!(walked, [true, false], "(no halt, halt): walks on");
}

/// **A halt clears the exploring** (`Group::action_halt@0070d0c0`'s last
/// write to a member, `unit_masks & ~0x100`): a Scout under AUTO EXPLORE,
/// halted by the panel, takes no order of its own after.
#[test]
fn a_halt_pressed_ends_a_scout_s_exploring() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let at = d.app.world.runner.scene(Some(0)).units[0].pos;
    let ty = sim::ids::ty::SCOUT as i32 - rondata::load::BASE_UNITTYPES;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let i = sim.init_unit(0, ty as usize, at);
    sim.units[i].auto_explore = false;
    let id = ObjId {
        who: 0,
        o: sim.units[i].index,
    };
    select(&mut d, id);
    let (x, y) = cell(&d, input::OPTION_AUTO_EXPLORE);
    d.click(MouseButton::Left, x, y);
    frames(&mut d, 60);
    let u = record_unit(&d, id);
    assert!(d.app.world.runner.sim().units[u].auto_explore);
    let explored = pos(&d, id);
    assert_ne!(explored, at, "the Scout never explored");
    select(&mut d, id);
    let (x, y) = cell(&d, input::OPTION_HALT);
    d.click(MouseButton::Left, x, y);
    frames(&mut d, 2);
    let stood = pos(&d, id);
    frames(&mut d, 60);
    println!("scout {at:?} {explored:?} {stood:?} {:?}", pos(&d, id));
    assert!(
        !d.app.world.runner.sim().units[u].auto_explore,
        "still marked"
    );
    assert_eq!(pos(&d, id), stood, "the halted Scout explores on");
}

/// **A resignation issued defeats its leader** on the next frame stepped,
/// and no other. No key or button mints it yet.
#[test]
fn a_resign_issued_defeats_the_leader() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let before = d.app.world.runner.sim().leaders.defeated.clone();
    assert!(!before[0]);
    let frame = d.app.world.runner.frame() as i32;
    d.app
        .issue_minted((frame, 0, vec![Command::Resign { play: 0 }]));
    // One frame: the end window it opens steps no other (item 5575, §129.1).
    frames(&mut d, 1);
    let after = &d.app.world.runner.sim().leaders.defeated;
    assert!(after[0], "the resignation was dropped");
    assert_eq!(after[1..], before[1..], "another leader fell");
}
