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

/// Slot 0's first city, as an index of the simulation's list.
fn a_city(d: &Driver) -> usize {
    let sim = d.app.world.runner.sim();
    let city = |b: &sim::Building| b.owner == 0 && b.alive && b.city.is_some();
    sim.buildings.iter().position(city).expect("a city")
}

fn select_building(d: &mut Driver, b: usize) {
    let o = d.app.world.runner.sim().buildings[b].index;
    d.app.input.selection = vec![ObjId { who: 0, o }];
    d.app.input.building = true;
}

/// A unit of slot 0's, by its `TypeIndex`, south of its city.
fn a_unit(d: &mut Driver, ti: i32) -> usize {
    let at = d.app.world.runner.sim().buildings[a_city(d)].pos;
    let at = sim::Pos::new(at.x, at.y + 1_500);
    let ty = (ti - rondata::load::BASE_UNITTYPES) as usize;
    d.app.world.runner.sim_mut_for_a_test().init_unit(0, ty, at)
}

/// The panel's garrison cells, `(option, x, y)`.
fn garrison_cells(d: &Driver) -> Vec<(i32, i32, i32)> {
    let size = d.app.size().unwrap();
    let cells = frame::laid_cells(&d.app.world, &d.app.input, size);
    let mut out: Vec<_> = cells
        .iter()
        .filter(|c| c.slot.ty < 0 && [30, 31].contains(&c.slot.option))
        .map(|c| (c.slot.option, c.slot.grid.0, c.slot.grid.1))
        .collect();
    out.sort_unstable();
    out
}

/// **A city's garrison cells are the original's** (item 5577,
/// `docs/CLIENT_INPUT.md` §131.1): the city's five rows of
/// `tools/recomp/eject_cells.py` on run1164's packet.
#[test]
fn a_city_lays_back_to_work_over_a_citizen_inside() {
    let (work, eject) = ((30, 1, 3), (31, 2, 3));
    let theirs = [
        ("nobody", None, vec![]),
        ("a Citizen", Some(0x32), vec![work, eject]),
        ("a Militia", Some(0x42), vec![work, eject]),
        ("a Scholar", Some(0x34), vec![eject]),
        ("a Hoplite", Some(0x84), vec![eject]),
    ];
    let mut wrong = Vec::new();
    for (name, ti, want) in theirs {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        let city = a_city(&d);
        if let Some(ti) = ti {
            let u = a_unit(&mut d, ti);
            let sim = d.app.world.runner.sim_mut_for_a_test();
            sim.go_inside(u, city);
        }
        select_building(&mut d, city);
        let got = garrison_cells(&d);
        if got != want {
            wrong.push(format!("{name}: {got:?}, not {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "{} of 5: {wrong:?}", wrong.len());
}

/// **Back to Work sends the Citizens out to what they did, and them alone**
/// (item 5577, §131.3): a Citizen on a Farm goes in at the city's alarm,
/// a Hoplite stands inside with it, and the cell's press brings the Citizen
/// out with its gather order at the head. The eject button's press beside
/// it empties the city of both.
#[test]
fn back_to_work_pressed_sends_the_citizen_back_to_its_farm() {
    let mut told = Vec::new();
    for option in [30, 31] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        let city = a_city(&d);
        let citizen = a_unit(&mut d, 0x32);
        let hoplite = a_unit(&mut d, 0x84);
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let at = sim.units[citizen].pos;
        let middle = sim.world.width() * sim::world::UNITS_PER_CELL / 2;
        let inward = if at.x > middle { -1 } else { 1 };
        let farm = sim::ids::ty::FARM as i32 - rondata::load::BASE_BUILDTYPES;
        let mut s = sim.setup();
        let spot = sim::Pos::new(at.x + inward * 1_500, at.y + 2_500);
        let farm = s.init_build(0, farm as usize, spot, false);
        s.activate(farm, false, true);
        let group = Command::Group {
            who: 0,
            objects: vec![sim.units[citizen].index],
        };
        let gather = Command::Gather {
            ox: i32::from(sim.buildings[farm].index),
            queued: 2,
        };
        let frame = d.app.world.runner.frame() as i32;
        d.app.issue_minted((frame, 0, vec![group, gather]));
        frames(&mut d, 20);
        // The city's own alarm, by its cell.
        select_building(&mut d, city);
        let (x, y) = cell(&d, frame::slots::OPTION_ALARM);
        d.click(MouseButton::Left, x, y);
        let mut n = 0;
        while d.app.world.runner.sim().units[citizen].inside != Some(city) {
            frames(&mut d, 10);
            n += 1;
            assert!(n < 100, "the Citizen never went in");
        }
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.go_inside(hoplite, city);
        select_building(&mut d, city);
        let sent = d.app.minted.len();
        let (x, y) = cell(&d, option);
        d.click(MouseButton::Left, x, y);
        let last = d.app.minted.get(sent).and_then(|o| o.2.last().cloned());
        let back = matches!(
            last,
            Some(Command::EjectAll {
                back_to_work: 1,
                ..
            })
        );
        assert!(matches!(last, Some(Command::EjectAll { .. })), "{last:?}");
        frames(&mut d, 6);
        let sim = d.app.world.runner.sim();
        let inside = |u: usize| sim.units[u].inside == Some(city);
        let head = sim.units[citizen].orders.iter().map(|o| o.index());
        // 7 is `GATHER` (`docs/ORDERS.md`), behind the walk to it.
        let gathers = head.clone().any(|k| k == 7);
        println!("option {option}: {:?}", head.collect::<Vec<_>>());
        told.push((back, inside(citizen), inside(hoplite), gathers));
    }
    // `(back to work, the Citizen inside, the Hoplite inside, gathers)`.
    assert_eq!(told[0], (true, false, true, true), "Back to Work");
    assert_eq!(told[1].0, false);
    assert_eq!((told[1].1, told[1].2), (false, false), "Eject");
}
