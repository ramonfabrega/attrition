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
        t.push((sel, PEACE, Reveal, no, "", ""));
        t.push((sel, PEACE, Fog, no, POINT[0], GROUND));
        t.push((sel, ALLIED, Seen, M::SHIFT, POINT[1], POINT_CITY[1]));
    }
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
            Command::GatherPoint { x, y, .. } => (*x, *y) = (at.x, at.y),
            c => panic!("{c:?} is not in the run"),
        }
    }
    vec![cmds]
}

/// A ground point is where ours' click met the ground, within a pixel's
/// ground of the target's; every other field, and a building's own point,
/// is the run's.
fn same(got: &[Vec<Command>], want: &[Vec<Command>]) -> bool {
    let mut got = got.to_vec();
    if let (Some(g), Some(w)) = (got.first_mut(), want.first()) {
        for (g, w) in g.iter_mut().zip(w) {
            if let (
                Command::GatherPoint {
                    x, y, action: 0, ..
                },
                Command::GatherPoint { x: wx, y: wy, .. },
            ) = (g, w)
                && (*x - wx).abs() <= 48
                && (*y - wy).abs() <= 48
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
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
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
            let seen = u8::from(sight == Seen);
            let u = sim.unit_by_o(1, foe.o).expect("the foe");
            sim.units[u].visible = sim.units[u].visible & !1 | seen;
            sim.buildings[b].visible = sim.buildings[b].visible & !1 | seen;
            for (a, b, level) in [(0, 1, diplo[0]), (1, 0, diplo[1])] {
                sim.leaders.at_war[a][b] = level == 0;
                sim.leaders.allied[a][b] = level == 2;
            }
            let slots = [s.plain, second];
            let members: Vec<i16> = sel
                .iter()
                .zip(slots)
                .map(|(&ty, slot)| {
                    let slot = if ty == VILLAGE { s.capital } else { slot };
                    if ty != VILLAGE {
                        sim.buildings[slot].ty = Some((ty - BUILD0) as usize);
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
