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
pub(super) fn frames(d: &mut Driver, n: i64) {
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

/// Who stands inside, as `eject_cells.py` names them.
const INSIDES: [(&str, Option<i32>); 5] = [
    ("nobody", None),
    ("a Citizen", Some(0x32)),
    ("a Militia", Some(0x42)),
    ("a Scholar", Some(0x34)),
    ("a Hoplite", Some(0x84)),
];

/// The two cells, as the panel lays them.
const WORK: (i32, i32, i32) = (30, 1, 3);
const EJECT: (i32, i32, i32) = (31, 2, 3);

/// **Every building's garrison cells are the original's** (items 5577 and
/// 5650, `docs/CLIENT_INPUT.md` §131.1): the 79 rows of
/// `tools/recomp/eject_cells.py` on run1164's packet
/// (`~/ron-data/eject-cells/run1164.tsv`), the instrument's own way: one
/// building's type written over, and one figure put inside it. The last
/// four are an empty city, another building of the slot's holding somebody,
/// selected or not.
#[test]
fn every_building_lays_the_original_s_garrison_cells() {
    // The cells over a Citizen or a Militia, and over any other.
    let both = (vec![WORK, EJECT], vec![EJECT]);
    let eject = (vec![EJECT], vec![EJECT]);
    let market = (vec![(31, 3, 0)], vec![(31, 3, 0)]);
    let none = (vec![], vec![]);
    let theirs = [
        ("city", None, &both),
        ("farm", Some(0x1a1), &eject),
        ("university", Some(0x1a4), &eject),
        ("oilwell", Some(0x1a5), &eject),
        ("barracks", Some(0x1ab), &eject),
        ("stable", Some(0x1ac), &eject),
        ("market", Some(0x1b4), &market),
        ("tower", Some(0x1b7), &both),
        ("stockade", Some(0x1b9), &both),
        ("fort", Some(0x1bb), &both),
        ("fortress", Some(0x1bd), &both),
        ("redoubt", Some(0x1be), &both),
        ("airbase", Some(0x1bf), &none),
        ("silo", Some(0x208), &none),
        ("redfort", Some(0x216), &both),
    ];
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let city = a_city(&d);
    let village = d.app.world.runner.sim().buildings[city].ty;
    let units = INSIDES.map(|(_, ti)| ti.map(|ti| a_unit(&mut d, ti)));
    let (mut rows, mut wrong) = (0, Vec::new());
    let mut told = |row: String, got: Vec<_>, want: Vec<_>| {
        rows += 1;
        if got != want {
            wrong.push(format!("{row}: {got:?}, not {want:?}"));
        }
    };
    select_building(&mut d, city);
    for (name, ti, (workers, others)) in theirs {
        for ((who, inside), unit) in INSIDES.iter().zip(units) {
            let b = &mut d.app.world.runner.sim_mut_for_a_test().buildings[city];
            b.ty = ti.map_or(village, |ti| {
                usize::try_from(ti - rondata::load::BASE_BUILDTYPES).ok()
            });
            b.garrison = unit.into_iter().collect();
            let want = match inside {
                None => vec![],
                Some(0x32 | 0x42) => workers.clone(),
                Some(_) => others.clone(),
            };
            told(format!("{name}, {who}"), garrison_cells(&d), want);
        }
    }
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.buildings[city].ty = village;
    sim.buildings[city].garrison.clear();
    // The building's own adds, another that holds somebody selected or not.
    let other = another_city(&mut d, city);
    for k in [1, 4] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.buildings[other].garrison = units[k].into_iter().collect();
        let holds = d.app.world.runner.sim().squads_inside(other) != 0;
        for (selected, want) in [(false, vec![]), (true, vec![EJECT])] {
            let got = own_garrison_cells(&d, city, selected && holds);
            let row = format!("city, {} in another, selected {selected}", INSIDES[k].0);
            told(row, got, want);
        }
    }
    assert_eq!(rows, 79, "the instrument's rows");
    assert!(wrong.is_empty(), "{} of {rows}: {wrong:#?}", wrong.len());
}

/// **Two buildings selected lay what both lay** (item 5650, §131.1): the
/// 91 rows of `eject_cells.py --group`
/// (`~/ron-data/eject-cells/run1164-group.tsv`), the panel's own cells. A
/// pair lays the eject button where either holds somebody, at the first's
/// cell, and Back to Work where each of the two would alone.
#[test]
fn two_buildings_lay_the_garrison_cells_both_lay() {
    const TOWER: i32 = 0x1b7;
    const AIRBASE: i32 = 0x1bf;
    const MARKET: i32 = 0x1b4;
    const CITY: i32 = 0;
    let market = (31, 3, 0);
    // The pair, the eject cell, and whether both could lay Back to Work.
    let pairs = [
        (CITY, CITY, Some(EJECT), true),
        (CITY, TOWER, Some(EJECT), true),
        (TOWER, CITY, Some(EJECT), true),
        (TOWER, TOWER, Some(EJECT), true),
        (0x1bb, 0x1ab, Some(EJECT), false),
        (0x1a1, 0x1a1, Some(EJECT), false),
        (0x1a1, TOWER, Some(EJECT), false),
        (MARKET, MARKET, Some(market), false),
        (MARKET, TOWER, Some(market), false),
        (TOWER, MARKET, Some(EJECT), false),
        (TOWER, AIRBASE, None, false),
        (AIRBASE, TOWER, None, false),
        (0x208, TOWER, None, false),
    ];
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let first = a_city(&d);
    let second = another_city(&mut d, first);
    let village = d.app.world.runner.sim().buildings[first].ty;
    let [c1, c2] = [0; 2].map(|_| a_unit(&mut d, 0x32));
    let [s1, s2] = [0; 2].map(|_| a_unit(&mut d, 0x84));
    let insides = [
        (None, None),
        (Some(c1), None),
        (None, Some(c2)),
        (Some(s1), None),
        (None, Some(s2)),
        (Some(c1), Some(c2)),
        (Some(s1), Some(c2)),
    ];
    select_building(&mut d, first);
    let o = d.app.world.runner.sim().buildings[second].index;
    d.app.input.selection.push(ObjId { who: 0, o });
    let (mut rows, mut wrong) = (0, Vec::new());
    for (one, two, eject, work) in pairs {
        for (x, y) in insides {
            let sim = d.app.world.runner.sim_mut_for_a_test();
            for (b, ti, unit) in [(first, one, x), (second, two, y)] {
                let ty = usize::try_from(ti - rondata::load::BASE_BUILDTYPES).ok();
                sim.buildings[b].ty = ty.or(village);
                sim.buildings[b].garrison = unit.into_iter().collect();
            }
            let mut want = Vec::new();
            if work && (x, y) == (Some(c1), Some(c2)) {
                want.push(WORK);
            }
            want.extend(eject.filter(|_| x.is_some() || y.is_some()));
            let got = garrison_cells(&d);
            rows += 1;
            if got != want {
                wrong.push(format!(
                    "{one:#x} {x:?}, {two:#x} {y:?}: {got:?}, not {want:?}"
                ));
            }
        }
    }
    assert_eq!(rows, 91, "the instrument's rows");
    assert!(wrong.is_empty(), "{} of {rows}: {wrong:#?}", wrong.len());
}

/// One of `eject_cells.py --arms`' own rows: the types selected, what
/// stands inside each and whether it is a decoy, whether each is finished,
/// and the cells.
type Arm = (
    &'static [i32],
    [Option<(i32, bool)>; 2],
    [bool; 2],
    &'static [(i32, i32, i32)],
);

/// **A site and a decoy inside** (item 5655, §131.1): the 15 rows of
/// `eject_cells.py --arms` (`~/ron-data/eject-cells/run1164-arms.tsv`) on
/// the slot's own buildings. A site adds no way out and so drops the
/// other's, a Market's stands; a decoy is somebody to its own building and
/// nobody to the selection.
#[test]
fn a_site_and_a_decoy_lay_the_original_s_garrison_cells() {
    const TOWER: i32 = 0x1b7;
    const MARKET: i32 = 0x1b4;
    const SOLDIER: Option<(i32, bool)> = Some((0x84, false));
    const DECOY: Option<(i32, bool)> = Some((0x84, true));
    const FALSE_CITIZEN: Option<(i32, bool)> = Some((0x32, true));
    const DONE: [bool; 2] = [true, true];
    let arms: [Arm; 15] = [
        (&[TOWER], [DECOY, None], DONE, &[EJECT]),
        (&[TOWER], [FALSE_CITIZEN, None], DONE, &[WORK, EJECT]),
        (&[TOWER, TOWER], [DECOY, None], DONE, &[]),
        (&[TOWER, TOWER], [None, DECOY], DONE, &[]),
        (&[TOWER, TOWER], [FALSE_CITIZEN, None], DONE, &[]),
        (&[MARKET, TOWER], [DECOY, None], DONE, &[]),
        (&[TOWER, TOWER], [DECOY, SOLDIER], DONE, &[EJECT]),
        (&[TOWER], [SOLDIER, None], [false, true], &[]),
        (&[MARKET], [SOLDIER, None], [false, true], &[(31, 3, 0)]),
        (&[TOWER, TOWER], [SOLDIER, None], [true, false], &[]),
        (&[TOWER, TOWER], [None, SOLDIER], [false, true], &[]),
        (&[0x1ab, 0x1a1], [SOLDIER, None], [true, false], &[]),
        (&[TOWER, MARKET], [SOLDIER, None], [true, false], &[EJECT]),
        (&[MARKET, TOWER], [SOLDIER, None], [true, false], &[]),
        (&[TOWER, TOWER], [SOLDIER, None], [false, false], &[]),
    ];
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let first = a_city(&d);
    let held = [first, another_city(&mut d, first)];
    let mut wrong = Vec::new();
    for (k, (types, insides, finished, want)) in arms.into_iter().enumerate() {
        let units = insides.map(|x| x.map(|(ti, decoy)| (a_unit(&mut d, ti), decoy)));
        let sim = d.app.world.runner.sim_mut_for_a_test();
        for (((&b, ti), unit), done) in held.iter().zip(types).zip(units).zip(finished) {
            if let Some((u, decoy)) = unit {
                sim.units[u].decoy = decoy;
            }
            let b = &mut sim.buildings[b];
            b.ty = Some((ti - rondata::load::BASE_BUILDTYPES) as usize);
            b.garrison = unit.map(|u| u.0).into_iter().collect();
            b.active = done;
        }
        select_building(&mut d, first);
        if types.len() == 2 {
            let o = d.app.world.runner.sim().buildings[held[1]].index;
            d.app.input.selection.push(ObjId { who: 0, o });
        }
        let got = garrison_cells(&d);
        if got != want {
            wrong.push(format!("row {}, {types:x?}: {got:?}, not {want:?}", k + 1));
        }
    }
    assert!(wrong.is_empty(), "{} of 15: {wrong:#?}", wrong.len());
}

/// **Another slot's building holding the console's own units** (item 5655,
/// §131.1): the 85 rows of `eject_cells.py --arms` on slot 1's. An ally's
/// lays Eject All alone at (2, 3) whatever its type, a site's too; one no
/// ally both ways lays what the slot's own would, dark (item 5720:
/// `window5696a.txt`, a press on either sends nothing at war or at peace);
/// two selected and one with none of the console's inside lay nothing.
#[test]
fn another_slot_s_building_lays_the_way_out_of_the_console_s_own() {
    const TOWER: i32 = 0x1b7;
    let own = |ti: i32, citizen: bool| match ti {
        0x1b4 => vec![(31, 3, 0)],
        0x1bf => vec![],
        0x1ab => vec![EJECT],
        _ if citizen => vec![WORK, EJECT],
        _ => vec![EJECT],
    };
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    let units = [0x84, 0x32, 0x84].map(|ti| a_unit(&mut d, ti));
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let theirs = |b: &sim::Building| b.owner == 1 && b.alive && b.city.is_some();
    let one = sim.buildings.iter().position(theirs).expect("slot 1's");
    let (at, village) = (sim.buildings[one].pos, sim.buildings[one].ty);
    let foreign = sim.units.iter().position(|u| u.owner == 1 && u.alive());
    let mut setup = sim.setup();
    let two = setup.init_build(
        1,
        village.unwrap(),
        sim::Pos::new(at.x, at.y + 4_000),
        false,
    );
    setup.activate(two, false, true);
    let ids = [one, two].map(|b| ObjId {
        who: 1,
        o: sim.buildings[b].index,
    });
    let tower = Some((TOWER - rondata::load::BASE_BUILDTYPES) as usize);
    let (mut rows, mut wrong) = (0, Vec::new());
    let mut told = |d: &Driver, row: String, want: Vec<_>| {
        rows += 1;
        let got = garrison_cells(d);
        let allied = &d.app.world.runner.sim().leaders.allied;
        let live = allied[0][1] && allied[1][0];
        let laid = frame::laid_slots(&d.app.world, &d.app.input);
        let mut ours = laid.iter().filter(|s| [30, 31].contains(&s.option));
        if got != want || ours.any(|s| (s.disable == 0) != live) {
            wrong.push(format!("{row}: {got:?}, not {want:?}, live {live}"));
        }
    };
    let ally = |d: &mut Driver, a: bool, b: bool| {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        (sim.leaders.allied[0][1], sim.leaders.allied[1][0]) = (a, b);
    };
    d.app.input.building = true;
    d.app.input.selection = vec![ids[0]];
    for (a, b) in [(true, true), (true, false), (false, true), (false, false)] {
        ally(&mut d, a, b);
        for ti in [0, TOWER, 0x1ab, 0x1b4, 0x1bf] {
            for unit in [Some(units[0]), Some(units[1]), foreign, None] {
                let sim = d.app.world.runner.sim_mut_for_a_test();
                let ty = usize::try_from(ti - rondata::load::BASE_BUILDTYPES).ok();
                sim.buildings[one].ty = ty.or(village);
                sim.buildings[one].garrison = unit.into_iter().collect();
                let want = match unit {
                    None => vec![],
                    _ if unit == foreign => vec![],
                    _ if a && b => vec![EJECT],
                    _ => own(ti, unit == Some(units[1])),
                };
                let inside = unit.map(|u| d.app.world.runner.sim().units[u].owner);
                told(&d, format!("{ti:#x}, allied {a} {b}, {inside:?}'s"), want);
            }
        }
    }
    ally(&mut d, true, true);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    (sim.buildings[one].ty, sim.buildings[two].ty) = (tower, tower);
    sim.buildings[one].garrison = vec![units[0]];
    sim.units[units[0]].decoy = true;
    told(&d, "my decoy".into(), vec![EJECT]);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.units[units[0]].decoy = false;
    sim.buildings[one].active = false;
    told(&d, "a site".into(), vec![EJECT]);
    d.app.world.runner.sim_mut_for_a_test().buildings[one].active = true;
    d.app.input.selection = ids.to_vec();
    for inside in [[true, false], [false, true], [true, true]] {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        for ((b, u), holds) in [one, two].into_iter().zip([units[0], units[2]]).zip(inside) {
            sim.buildings[b].garrison = holds.then_some(u).into_iter().collect();
        }
        told(&d, format!("two, {inside:?}"), vec![]);
    }
    assert_eq!(rows, 85, "the instrument's rows");
    assert!(wrong.is_empty(), "{} of {rows}: {wrong:#?}", wrong.len());
}

/// **The garrison's cells pressed send the order of every building
/// selected** (item 5650, §131.2): the `group` and `eject_all`, and what it
/// empties. A Tower's, a Market's, and two buildings' at once.
#[test]
fn the_garrison_cells_pressed_empty_every_building_selected() {
    // The types, the option pressed, and the squads left inside of a
    // Citizen in each building and a Hoplite in the first.
    let cases: [(&[i32], i32, i32); 5] = [
        (&[0x1b7], 30, 1),
        (&[0x1b7], 31, 0),
        (&[0x1b4], 31, 0),
        (&[0x1b7, 0x1b7], 30, 1),
        (&[0x1b7, 0x1b7], 31, 0),
    ];
    for (types, option, left) in cases {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.tick(0);
        let at = d.app.world.runner.sim().buildings[a_city(&d)].pos;
        let mut held = Vec::new();
        for (k, ti) in types.iter().enumerate() {
            let spot = sim::Pos::new(at.x + 2_000 * k as i32, at.y + 4_000);
            let ty = (ti - rondata::load::BASE_BUILDTYPES) as usize;
            let mut s = d.app.world.runner.sim_mut_for_a_test().setup();
            let b = s.init_build(0, ty, spot, false);
            s.activate(b, false, true);
            held.push(b);
        }
        for (k, &b) in held.iter().enumerate() {
            for ti in [0x84, 0x32].into_iter().skip(k) {
                let u = a_unit(&mut d, ti);
                d.app.world.runner.sim_mut_for_a_test().go_inside(u, b);
            }
        }
        let inside = |d: &Driver| -> i32 {
            let sim = d.app.world.runner.sim();
            held.iter().map(|&b| sim.squads_inside(b)).sum()
        };
        assert_eq!(
            inside(&d),
            types.len() as i32 + 1,
            "{types:x?}: the garrison"
        );
        let objects: Vec<_> = held
            .iter()
            .map(|&b| d.app.world.runner.sim().buildings[b].index)
            .collect();
        select_building(&mut d, held[0]);
        d.app.input.selection = objects.iter().map(|&o| ObjId { who: 0, o }).collect();
        let sent = d.app.minted.len();
        let (x, y) = cell(&d, option);
        d.click(MouseButton::Left, x, y);
        let want = vec![
            Command::Group { who: 0, objects },
            Command::EjectAll {
                back_to_work: i32::from(option == 30),
                who: -1,
                eject_o: -1,
                eject_who: -1,
            },
        ];
        let got = d.app.minted.get(sent).map(|o| o.2.clone());
        assert_eq!(got, Some(want), "{types:x?}, option {option}");
        frames(&mut d, 6);
        assert_eq!(inside(&d), left, "{types:x?}, option {option}: left");
    }
}

/// Another finished city of slot 0's, south of its first.
fn another_city(d: &mut Driver, first: usize) -> usize {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let (at, ty) = (sim.buildings[first].pos, sim.buildings[first].ty);
    let mut s = sim.setup();
    let b = s.init_build(0, ty.unwrap(), sim::Pos::new(at.x, at.y + 4_000), false);
    s.activate(b, false, true);
    b
}

/// The garrison cells building `b` itself adds, where another of the
/// selection holds somebody (`held`) or none does.
fn own_garrison_cells(d: &Driver, b: usize, held: bool) -> Vec<(i32, i32, i32)> {
    let adds = frame::slots::garrison(d.app.world.runner.sim(), b, held);
    let cell = |s: &frame::slots::Slot| (s.option, s.grid.0, s.grid.1);
    adds.iter().map(cell).collect()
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
    assert_eq!(told[1], (false, false, false, false), "Eject");
}
