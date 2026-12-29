//! Item 5647 (`docs/CLIENT_INPUT.md` §148): a right click on another
//! leader's unit and building with buildings selected, each held to the
//! package the original's own handler writes on run1164's packet
//! (`tools/recomp/right_press.py`, `~/ron-data/right-press/`
//! `run1164-seat1-buildings-*.tsv`), byte for byte once the packet's objects
//! are named as the stage's.
use super::map_pick::{drawn, mapped, open_sight, select};
use super::six::bytes;
use super::*;
use winit::keyboard::ModifiersState as M;

const VILLAGE: i32 = 0x19e;
const FARM: i32 = 0x1a1;
const UNIVERSITY: i32 = 0x1a4;
const SENATE: i32 = 0x1b6;
const BUNKER: i32 = 0x1ba;
const REDOUBT: i32 = 0x1be;
const SILO: i32 = 0x208;
const AIRBASE: i32 = 0x1bf;
/// The Airbase with nobody inside, and with a plane whose reach (`mana`
/// times its speed) is short of everything; [`AIRBASE`] alone holds one that
/// reaches it all.
const EMPTY: i32 = AIRBASE | 0x1000;
const SHORT: i32 = AIRBASE | 0x2000;
/// A Tower nobody has finished (item 5705).
const SITE: i32 = BUNKER | 0x4000;

/// The packet's Citizen 0/5 and its city 0/2000, and what follows the
/// `group` in a row: `attack` with `QUEUE_NEW`, `QUEUE_LAST` and
/// `QUEUE_FIRST`, and `gather_point` with its `action` and `add_to_end`.
const ATTACK: [&str; 3] = [
    "0405000000000000000000000002000000",
    "0405000000000000000000000001000000",
    "0405000000000000000000000000000000",
];
const ATTACK_CITY: [&str; 3] = [
    "04d0070000000000000000000002000000",
    "04d0070000000000000000000001000000",
    "04d0070000000000000000000000000000",
];
const POINT: [&str; 2] = [
    "16b8200000f87300000000000000000000",
    "16b8200000f87300000000000001000000",
];
const POINT_CITY: [&str; 2] = [
    "1660180000607500000100000000000000",
    "1660180000607500000100000001000000",
];
const POINT_ENEMY_CITY: [&str; 2] = [
    "1660180000607500000200000000000000",
    "1660180000607500000200000001000000",
];
/// The hidden city's ground.
const GROUND: &str = "1660180000607500000000000000000000";

/// An Airbase's own (item 5662, `run1164-seat1-buildings-*.tsv` and
/// `-airfar-*.tsv`), with no key, shift, ctrl, alt, and shift with alt:
/// `flight`, whose words are the target, the three keys and the order
/// `ATTACK`, and `launch_patrol`, its point, its queue and the keys.
const FLIGHT: [&str; 5] = [
    "1c05000000000000000000000000000000000000000a000000",
    "1c05000000000000000100000000000000000000000a000000",
    "1c05000000000000000000000001000000000000000a000000",
    "1c05000000000000000000000000000000010000000a000000",
    "1c05000000000000000100000000000000010000000a000000",
];
const FLIGHT_CITY: [&str; 5] = [
    "1cd0070000000000000000000000000000000000000a000000",
    "1cd0070000000000000100000000000000000000000a000000",
    "1cd0070000000000000000000001000000000000000a000000",
    "1cd0070000000000000000000000000000010000000a000000",
    "1cd0070000000000000100000000000000010000000a000000",
];
const PATROL: [&str; 5] = [
    "0b68100000886e000002000000000000000000000000000000",
    "0b68100000886e000001000000010000000000000000000000",
    "0b68100000886e000002000000000000000100000000000000",
    "0b68100000886e000002000000000000000000000001000000",
    "0b68100000886e000000000000010000000000000001000000",
];

/// What the seat sees of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sight {
    Seen,
    /// Hidden by the fog, under the display reveal.
    Reveal,
    /// Hidden by the fog.
    Fog,
}
use Sight::{Fog, Reveal, Seen};

const WAR: [i32; 2] = [0, 0];
const PEACE: [i32; 2] = [1, 1];
/// Slot 1 has allied the seat, which has not: peace, by `is_ally`.
const ONE_WAY: [i32; 2] = [1, 2];
/// The seat has allied slot 1, which has not.
const ONE_WAY_MINE: [i32; 2] = [2, 1];
const ALLIED: [i32; 2] = [2, 2];

/// `(the selection, diplos, the sight, the keys, on the unit, on the
/// building)`, a package empty where the press sends none.
type Row = (
    &'static [i32],
    [i32; 2],
    Sight,
    M,
    &'static str,
    &'static str,
);

fn table() -> Vec<Row> {
    let mut t: Vec<Row> = Vec::new();
    let no = M::empty();
    let shift_alt = M::SHIFT | M::ALT;
    for sel in [
        &[VILLAGE][..],
        &[BUNKER],
        &[REDOUBT],
        &[BARRACKS, BUNKER],
        &[UNIVERSITY, BUNKER],
    ] {
        t.push((sel, WAR, Seen, no, ATTACK[0], ATTACK_CITY[0]));
        t.push((sel, ALLIED, Seen, no, POINT[0], POINT_CITY[0]));
        if sel[0] == UNIVERSITY {
            continue; // Run with no key, at war and allied alone.
        }
        for (mods, q) in [(M::SHIFT, 1), (M::CONTROL, 0), (M::ALT, 0), (shift_alt, 2)] {
            t.push((sel, WAR, Seen, mods, ATTACK[q], ATTACK_CITY[q]));
        }
        t.push((sel, WAR, Reveal, no, ATTACK[0], ATTACK_CITY[0]));
        t.push((sel, WAR, Fog, no, POINT[0], GROUND));
        t.push((sel, PEACE, Seen, no, "", ""));
        t.push((sel, ONE_WAY, Seen, no, "", ""));
        t.push((sel, ONE_WAY_MINE, Seen, no, "", ""));
        t.push((sel, PEACE, Reveal, no, "", ""));
        t.push((sel, PEACE, Fog, no, POINT[0], GROUND));
        t.push((sel, ALLIED, Seen, M::SHIFT, POINT[1], POINT_CITY[1]));
    }
    // One unfinished attacks as a whole one does (`pass-1241/runner-13/d1.tsv`).
    t.push((&[SITE], WAR, Seen, no, ATTACK[0], ATTACK_CITY[0]));
    for diplo in [PEACE, ONE_WAY, ONE_WAY_MINE] {
        t.push((&[SITE], diplo, Seen, no, "", ""));
    }
    t.push((&[SITE], ALLIED, Seen, no, POINT[0], POINT_CITY[0]));
    // A silo sends the search over the allies alone, so nothing is attacked.
    for sel in [&[BARRACKS][..], &[SILO, BUNKER], &[SENATE]] {
        t.push((sel, WAR, Seen, no, POINT[0], POINT_ENEMY_CITY[0]));
        t.push((sel, ALLIED, Seen, no, POINT[0], POINT_CITY[0]));
        if sel[0] == SENATE {
            continue;
        }
        t.push((sel, PEACE, Seen, no, POINT[0], POINT_CITY[0]));
        t.push((sel, WAR, Reveal, no, POINT[0], POINT_ENEMY_CITY[0]));
        t.push((sel, WAR, Fog, no, POINT[0], GROUND));
        for (mods, end) in [(M::SHIFT, 1), (M::CONTROL, 1), (M::ALT, 0), (shift_alt, 1)] {
            t.push((sel, WAR, Seen, mods, POINT[end], POINT_ENEMY_CITY[end]));
        }
    }
    for sel in [&[FARM][..], &[UNIVERSITY], &[SILO]] {
        for diplo in [WAR, ALLIED] {
            t.push((sel, diplo, Seen, no, "", ""));
        }
    }
    // An Airbase with a plane inside sends it, a Tower beside it or not.
    let keys = [no, M::SHIFT, M::CONTROL, M::ALT, shift_alt];
    for sel in [&[AIRBASE][..], &[AIRBASE, BUNKER], &[EMPTY, AIRBASE]] {
        for (k, mods) in keys.into_iter().enumerate() {
            for diplo in [WAR, ALLIED] {
                t.push((sel, diplo, Seen, mods, FLIGHT[k], FLIGHT_CITY[k]));
            }
            t.push((sel, WAR, Fog, mods, PATROL[k], PATROL[k]));
            t.push((sel, PEACE, Seen, mods, "", ""));
        }
        t.push((sel, WAR, Reveal, no, FLIGHT[0], FLIGHT_CITY[0]));
        t.push((sel, ALLIED, Reveal, no, FLIGHT[0], FLIGHT_CITY[0]));
        t.push((sel, ONE_WAY, Seen, no, "", ""));
        t.push((sel, PEACE, Reveal, no, "", ""));
        t.push((sel, PEACE, Fog, no, PATROL[0], PATROL[0]));
    }
    // Past its planes' reach an enemy gets nothing, an ally's object the same.
    for sel in [&[SHORT][..], &[SHORT, BUNKER]] {
        t.push((sel, WAR, Seen, no, "", ""));
        t.push((sel, WAR, Seen, M::SHIFT, "", ""));
        t.push((sel, WAR, Reveal, no, "", ""));
        t.push((sel, WAR, Fog, no, PATROL[0], PATROL[0]));
        t.push((sel, PEACE, Seen, no, "", ""));
        t.push((sel, ALLIED, Seen, no, FLIGHT[0], FLIGHT_CITY[0]));
    }
    // With nobody inside it takes the gather point.
    for sel in [&[EMPTY][..], &[EMPTY, BUNKER]] {
        t.push((sel, WAR, Seen, no, POINT[0], POINT_ENEMY_CITY[0]));
        t.push((sel, WAR, Fog, no, POINT[0], GROUND));
        t.push((sel, PEACE, Seen, no, POINT[0], POINT_CITY[0]));
        t.push((sel, ALLIED, Seen, no, POINT[0], POINT_CITY[0]));
    }
    t
}

/// The run's package on the stage: its `group` the selection, its target the
/// stage's, its point where the target stands.
fn wanted(hex: &str, members: &[i16], target: ObjId, at: sim::Pos) -> Vec<Vec<Command>> {
    if hex.is_empty() {
        return vec![];
    }
    let mut cmds = rondata::commands::decode(&bytes(&format!("000100d007{hex}"))).expect("a run's");
    for c in &mut cmds {
        match c {
            Command::Group { who, objects } => (*who, *objects) = (0, members.to_vec()),
            Command::Attack { ox, whom, .. } => (*ox, *whom) = (target.o.into(), 1),
            Command::Flight { ox, whom, .. } => (*ox, *whom) = (target.o.into(), 1),
            Command::LaunchPatrol { to_x, to_y, .. } => (*to_x, *to_y) = (at.x, at.y),
            Command::GatherPoint { x, y, .. } => (*x, *y) = (at.x, at.y),
            c => panic!("{c:?} is not in the run"),
        }
    }
    vec![cmds]
}

/// The ground point a command carries.
fn ground(c: &mut Command) -> Option<(&mut i32, &mut i32)> {
    match c {
        Command::GatherPoint {
            x, y, action: 0, ..
        } => Some((x, y)),
        Command::LaunchPatrol { to_x, to_y, .. } => Some((to_x, to_y)),
        _ => None,
    }
}

/// A ground point is where ours' click met the ground, within a pixel's
/// ground of the target's; every other field, and a building's own point,
/// is the run's.
fn same(got: &[Vec<Command>], want: &[Vec<Command>]) -> bool {
    let mut got = got.to_vec();
    if let (Some(g), Some(w)) = (got.first_mut(), want.first()) {
        for (g, w) in g.iter_mut().zip(w) {
            let mut w = w.clone();
            if let (Some((x, y)), Some((wx, wy))) = (ground(g), ground(&mut w))
                && (*x - *wx).abs() <= 48
                && (*y - *wy).abs() <= 48
            {
                (*x, *y) = (*wx, *wy);
            }
        }
    }
    got.len() == want.len()
        && got
            .iter()
            .zip(want)
            .all(|(a, b)| rondata::commands::encode(a) == rondata::commands::encode(b))
}

#[test]
fn a_building_selection_that_attacks_answers_a_right_click_on_an_enemy_with_attack() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let plane = s.placed[&PLANE];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let plane = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    let plane_ty = sim.units[plane].ty.expect("typed");
    let mana = sim.tables.unit_types[plane_ty].mana;
    let at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
    // Slot 1's building, and a second of slot 0's, clear of what stands there.
    let beside = sim::Pos::new(at.x, at.y + 1500);
    let b = sim.add_building(1, beside, 0);
    sim.buildings[b].active = true;
    let building = ObjId {
        who: 1,
        o: sim.buildings[b].index,
    };
    let second = sim.add_building(0, sim.buildings[s.plain].pos, 0);
    sim.buildings[second].active = true;
    let mut wrong = Vec::new();
    let rows = table();
    for &(sel, diplo, sight, mods, on_unit, on_building) in &rows {
        for (id, pos, hex) in [(foe, at, on_unit), (building, beside, on_building)] {
            select(&mut s, 2022, foe);
            open_sight(&mut s, foe);
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            // A target is seen by its own bit alone (§151): no sight stands
            // on the ground, and no technology shows the slot's own land.
            sim.world.clear_seen();
            sim.tech[0].tech.fill(false);
            let seen = u8::from(sight == Seen);
            let u = sim.unit_by_o(1, foe.o).expect("the foe");
            sim.units[u].visible = sim.units[u].visible & !1 | seen;
            sim.buildings[b].visible = sim.buildings[b].visible & !1 | seen;
            for (a, b, level) in [(0, 1, diplo[0]), (1, 0, diplo[1])] {
                sim.leaders.at_war[a][b] = level == 0;
                sim.leaders.allied[a][b] = level == 2;
            }
            // The stage's Airbase stands farther from the foe than its
            // plane flies: the long reach is ten of its own.
            let mana = if sel.contains(&SHORT) { 1 } else { 10 * mana };
            sim.tables.unit_types[plane_ty].mana = mana;
            let slots = [s.plain, second];
            let members: Vec<i16> = sel
                .iter()
                .zip(slots)
                .map(|(&ty, slot)| {
                    let slot = if ty == VILLAGE { s.capital } else { slot };
                    if ty != VILLAGE {
                        let b = &mut sim.buildings[slot];
                        b.ty = Some(((ty & 0xfff) - BUILD0) as usize);
                        b.active = ty != SITE;
                        b.garrison.clear();
                        if ty == AIRBASE || ty == SHORT {
                            b.garrison.push(plane);
                        }
                    }
                    sim.buildings[slot].index
                })
                .collect();
            let a = &mut s.d.app;
            a.input.selection = members.iter().map(|&o| ObjId { who: 0, o }).collect();
            a.input.building = true;
            // The window reads the reveal off it ahead of each event.
            a.world.fog = (sight != Reveal).then_some(0);
            a.read_reveal();
            let (scene, eyes) = (a.world.runner.scene(Some(0)), a.input.eyes());
            let shown = scene.units.iter().any(|u| u.id == foe && u.seen);
            assert_eq!(shown, sight == Seen, "the foe's sight");
            let shown = scene.buildings.iter().any(|b| b.id == building && b.seen);
            assert_eq!(shown, sight == Seen, "the building's sight");
            assert_eq!(eyes.all, sight == Reveal);
            let (x, y) = drawn(a, pos);
            a.deliver(Delivered::Modifiers(mods));
            let n = a.minted.len();
            s.d.click(MouseButton::Right, x, y);
            s.d.app.deliver(Delivered::Modifiers(M::empty()));
            let got: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
            let want = wanted(hex, &members, id, pos);
            // At peace a press that orders nothing says why, a plane's
            // (item 5685, §155.4) and a building's own attack (item 5705);
            // and at war past its planes' reach, another line (item 5729).
            use crate::frame::feedback::{NoWar, Said};
            let sim = s.d.app.world.runner.sim();
            let peace = !sim.is_enemy(0, 1) && !sim.is_ally(0, 1);
            let far = sim.is_enemy(0, 1) && sel.contains(&SHORT);
            let line = if far {
                Said::NoReach
            } else {
                Said::NoWar(NoWar::Declare)
            };
            let told = super::allied::told_of(&mut s, &line);
            if told != ((peace || far) && hex.is_empty()) {
                wrong.push(format!(
                    "{sel:x?} on {id:?}, {diplo:?}, {sight:?}: told {told}"
                ));
            }
            if !same(&got, &want) {
                wrong.push(format!(
                    "{sel:x?} on {id:?}, {diplo:?}, {sight:?}, {mods:?}: {got:?}, not {want:?}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        2 * rows.len(),
        wrong.join("\n")
    );
}

/// **An unfinished building takes a gather point where a whole one does**
/// (item 5705, `docs/CLIENT_INPUT.md` §148.4): `COUNT_GATHER_POINT` asks no
/// `is_active`. Run on the ground: four cities the packets hold unfinished
/// and fourteen others of nine types, which send nothing (`pass-1241/runner-13/
/// d2.py`), and one building of each of run1164's twenty types with its
/// finished bit cleared, each answering as it does whole (`item-5705/
/// sites.tsv`; the Airbase there holds planes, and is not posed here).
/// The type, and whether the point is sent.
const SITES: [(i32, bool); 25] = [
    (VILLAGE, true),
    (0x1a0, true),
    (SENATE, true),
    (BUNKER, true),
    (REDOUBT, true),
    (BARRACKS, true),
    (0x1ad, true),
    (0x1af, true),
    (0x1b4, true),
    (FARM, false),
    (0x1a2, false),
    (0x1a3, false),
    (UNIVERSITY, false),
    (0x1a5, false),
    (0x1a7, false),
    (0x1a8, false),
    (0x1a9, false),
    (0x1b3, false),
    (0x1b5, false),
    (SILO, false),
    (0x209, false),
    (0x20f, false),
    (0x214, false),
    (0x219, false),
    (0x21b, false),
];

#[test]
fn an_unfinished_city_takes_a_gather_point() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let mut wrong = Vec::new();
    for active in [true, false] {
        for (ty, takes) in SITES {
            select(&mut s, 2022, foe);
            open_sight(&mut s, foe);
            // The stage's capital stands for a city, its Tower for the rest.
            let slot = if (VILLAGE..=0x1a0).contains(&ty) {
                s.capital
            } else {
                s.plain
            };
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            let b = &mut sim.buildings[slot];
            (b.ty, b.active) = (Some((ty - BUILD0) as usize), active);
            b.garrison.clear();
            let o = b.index;
            let at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
            let at = sim::Pos::new(at.x, at.y + 1500);
            let a = &mut s.d.app;
            a.input.selection = vec![ObjId { who: 0, o }];
            a.input.building = true;
            let (x, y) = drawn(a, at);
            let n = a.minted.len();
            s.d.click(MouseButton::Right, x, y);
            let got: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
            let hex = if takes { GROUND } else { "" };
            let want = wanted(hex, &[o], foe, at);
            let told = super::allied::told(&mut s);
            if told || !same(&got, &want) {
                wrong.push(format!("{ty:#x}, finished {active}: {got:?}, told {told}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        2 * SITES.len(),
        wrong.join("\n")
    );
}

/// The right click and the pointer's cursor of an Airbase with a plane
/// inside, over the seat's own (`run1164-seat1-own-press.tsv`, and
/// `-named-*.tsv`, whose search is answered by the rig: no pixel of the
/// packet names a building of the seat's own). The full Airbase and an
/// ally's are the test below.
#[test]
fn an_airbase_s_right_click_on_one_s_own_flies_there() {
    let wrong = own_flights(|name| ![FULL, ALLY].contains(&name));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Over one's own full Airbase, and an ally's, the cursor is `0x2b`** (item
/// 5678, `docs/CLIENT_INPUT.md` §160), the press as at any object of one's own.
/// Run: `right_press.py --cursor --who 1 --case air:1:2022 --name
/// 1/2025:carry --own --only 2025 --answer 0x645330:10`, 43 three sights of
/// three (`~/Library/Caches/attrition/pass-1240/reader-d/full.tsv`; the
/// ally's `allybase.tsv` and `allybasecursor.tsv`).
#[test]
fn an_airbase_s_cursor_over_one_s_own_full_airbase_is_its_own() {
    let wrong = own_flights(|name| [FULL, ALLY].contains(&name));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const FULL: &str = "a full Airbase";
const ALLY: &str = "an ally's Airbase";

/// The cases of the two tests above that `asked` names, and what of them
/// parts.
fn own_flights(asked: impl Fn(&str) -> bool) -> Vec<String> {
    let Some((mut s, foe, _)) = mapped() else {
        return Vec::new();
    };
    let citizen = s.placed[&CITIZEN];
    let plane = s.placed[&PLANE];
    select(&mut s, 2022, foe);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let plane = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    let plane_ty = sim.units[plane].ty.expect("typed");
    let at = sim.buildings[s.plain].pos;
    sim.set_diplo(0, 1, 2);
    sim.set_diplo(1, 0, 2);
    let mut stand_of = |who: u8, dx: i32, ty: i32| {
        let b = sim.add_building(who, sim::Pos::new(at.x + dx, at.y), 0);
        sim.buildings[b].active = true;
        sim.buildings[b].ty = Some((ty - BUILD0) as usize);
        b
    };
    let ally = stand_of(1, 9000, AIRBASE);
    let mut stand = |dx, ty| stand_of(0, dx, ty);
    let (room, full, tower, silo, base) = (
        stand(1500, AIRBASE),
        stand(3000, AIRBASE),
        stand(4500, BUNKER),
        stand(6000, SILO),
        stand(7500, AIRBASE),
    );
    sim.buildings[base].garrison = vec![plane];
    for _ in 0..10 {
        let u = sim.init_unit(0, plane_ty, at);
        sim.units[u].on_map = false;
        sim.units[u].inside = Some(full);
        sim.buildings[full].garrison.push(u);
    }
    let c = sim.unit_by_o(0, citizen.o).expect("the stage's Citizen");
    sim.units[c].pos = sim::Pos::new(at.x - 1500, at.y);
    let id = |sim: &sim::Sim, b: usize| ObjId {
        who: sim.buildings[b].owner,
        o: sim.buildings[b].index,
    };
    let (me, there) = (id(sim, base), sim.units[c].pos);
    let mut cases = vec![("the Citizen", citizen, there, 10, 30)];
    for (name, b, order, cursor) in [
        ("itself", base, 10, 30),
        ("a Tower", tower, 10, 30),
        ("an Airbase with room", room, 1, 11),
        (FULL, full, 10, 43),
        (ALLY, ally, 10, 43),
        ("an empty silo", silo, 1, 11),
    ] {
        cases.push((name, id(sim, b), sim.buildings[b].pos, order, cursor));
    }
    cases.retain(|c| asked(c.0));
    assert!(!cases.is_empty());
    let mut wrong = Vec::new();
    for (name, target, pos, orders, cursor) in cases {
        let a = &mut s.d.app;
        a.input.selection = vec![me];
        // A group sent twice goes out empty the second time.
        a.input.sent = Default::default();
        a.input.building = true;
        (a.camera.loc_x, a.camera.loc_y) = (pos.x as f32, pos.y as f32);
        let (x, y) = drawn(a, pos);
        s.d.move_to(x, y);
        let shown = s.d.app.pointer_number();
        let n = s.d.app.minted.len();
        s.d.click(MouseButton::Right, x, y);
        let got: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
        let want = vec![vec![
            Command::Group {
                who: 0,
                objects: vec![me.o],
            },
            Command::Flight {
                ox: target.o.into(),
                whom: target.who.into(),
                shift: 0,
                ctrl: 0,
                alt: 0,
                orders,
            },
        ]];
        if !same(&got, &want) || shown != cursor {
            wrong.push(format!(
                "{name}: {got:?}, cursor {shown}; not {want:?}, {cursor}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    wrong
}
