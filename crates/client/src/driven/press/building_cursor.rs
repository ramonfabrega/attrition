//! Item 5659 (`docs/CLIENT_INPUT.md` §151): the pointer's cursor over an
//! object with buildings selected, each held to the number the original's own
//! handler gives `Cursors::set` in its preview, `execute_at_cursor(1, 0)`, on
//! run1164's packet (`tools/recomp/right_press.py --cursor`,
//! `~/ron-data/right-press/run1164-seat{0,1}-cursor-*.tsv`).
use super::map_pick::{drawn, mapped};
use super::*;
use winit::keyboard::ModifiersState as M;

const FARM: i32 = 0x1a1;
const UNIVERSITY: i32 = 0x1a4;
const SENATE: i32 = 0x1b6;
const TOWER: i32 = 0x1ba;
const AIRBASE: i32 = 0x1bf;
const SILO: i32 = 0x208;

/// What the rows select.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    City,
    /// One of the slot's own of the type; the Airbase holds a plane.
    Own(i32),
    /// An Airbase with nobody inside.
    Empty,
    /// The Airbase, its plane's reach (`mana` times its speed) short of it.
    Short,
    /// Slot 1's own Tower, and its unit.
    TheirTower,
    TheirUnit,
}
use Pick::{City, Empty, Own, Short, TheirTower, TheirUnit};

/// What the seat sees of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sight {
    Seen,
    /// Hidden by the fog, under the display reveal.
    Reveal,
    /// Hidden by the fog, so the search finds nothing.
    Fog,
}
use Sight::{Fog, Reveal, Seen};

const WAR: [i32; 2] = [0, 0];
const PEACE: [i32; 2] = [1, 1];
/// Slot 1 has allied the seat, which has not: peace, by `is_ally`.
const ONE_WAY: [i32; 2] = [1, 2];
const ALLIED: [i32; 2] = [2, 2];

/// `(the selection, diplos, the sight, the keys, a target near, one far)`,
/// the numbers the tables': 14 `0xe`, 27 `0x1b`, 10 `0xa`, 30 `0x1e`.
type Row = (&'static [Pick], [i32; 2], Sight, M, i32, i32);

fn table() -> Vec<Row> {
    let mut t: Vec<Row> = Vec::new();
    let no = M::empty();
    let mut each = |sel: &'static [Pick], war: (i32, i32), peace, ally| {
        t.push((sel, WAR, Seen, no, war.0, war.1));
        t.push((sel, WAR, Reveal, no, war.0, war.1));
        t.push((sel, WAR, Fog, no, -1, -1));
        for key in [M::CONTROL, M::SHIFT, M::ALT] {
            t.push((sel, WAR, Seen, key, war.0, war.1));
        }
        t.push((sel, PEACE, Seen, no, peace, peace));
        t.push((sel, ONE_WAY, Seen, no, peace, peace));
        t.push((sel, ALLIED, Seen, no, ally, ally));
    };
    for sel in [
        &[City][..],
        &[Own(TOWER)],
        &[Own(UNIVERSITY), Own(TOWER)],
        &[Own(TOWER), Own(FARM)],
    ] {
        each(sel, (14, 27), 27, -1);
    }
    for sel in [
        &[Own(AIRBASE)][..],
        &[Own(AIRBASE), Own(TOWER)],
        &[Own(FARM), Own(AIRBASE)],
        &[Empty, Own(AIRBASE)],
    ] {
        each(sel, (10, 10), 27, 30);
    }
    for sel in [&[Short][..], &[Short, Own(TOWER)]] {
        each(sel, (27, 27), 27, 30);
    }
    for sel in [
        &[Empty][..],
        &[Empty, Own(TOWER)],
        &[Own(SILO)],
        &[Own(SILO), Own(TOWER)],
        &[Own(TOWER), Own(SILO)],
        &[Own(BARRACKS)],
        &[Own(FARM)],
        &[Own(UNIVERSITY)],
        &[Own(SENATE)],
    ] {
        each(sel, (-1, -1), -1, -1);
    }
    // Another slot's selection answers for nothing (`run1164-seat1-cursor-
    // foreign.tsv`).
    t.push((&[TheirTower], WAR, Seen, no, -1, -1));
    t.push((&[TheirUnit], WAR, Seen, no, -1, -1));
    t
}

#[test]
fn a_building_selection_s_cursor_over_an_object_is_the_original_s() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let capital = s.d.app.world.runner.sim().buildings[s.capital].pos;
    let plane = s.placed[&PLANE];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let plane = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    // Everything stands by the capital: the near targets a few tiles from the
    // city and the Tower both, the far ones forty.
    let near = [(700, 900), (-900, 900)];
    let far = [(8_000, 900), (8_000, 2_900)];
    let mut setup = sim.setup();
    let mut own = BTreeMap::new();
    let kinds = [TOWER, FARM, UNIVERSITY, SENATE, AIRBASE, SILO, BARRACKS];
    let mut stand = |who: u8, ty: i32, dx: i32, dy: i32| {
        let at = sim::Pos::new(capital.x + dx, capital.y + dy);
        let b = setup.init_build(who, (ty - BUILD0) as usize, at, false);
        setup.activate(b, false, true);
        b
    };
    for (i, ty) in kinds.into_iter().enumerate() {
        own.insert(ty, stand(0, ty, -500 * i as i32, -600));
    }
    let empty = stand(0, AIRBASE, 600, -900);
    let (their_tower, target) = (stand(1, TOWER, 9_000, 9_000), stand(1, BARRACKS, 0, 0));
    // What stands sees nothing, and no technology shows the slot's own land,
    // so a target is seen by its own bit alone.
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.world.clear_seen();
    sim.tech[0].tech.fill(false);
    let id = |s: &Stage, b: usize| {
        let b = &s.d.app.world.runner.sim().buildings[b];
        ObjId {
            who: b.owner,
            o: b.index,
        }
    };
    let plane_ty = s.d.app.world.runner.sim().units[plane].ty.expect("typed");
    let mana = s.d.app.world.runner.sim().tables.unit_types[plane_ty].mana;
    let mut wrong = Vec::new();
    let (mut cells, rows) = (0, table());
    for &(sel, diplo, sight, keys, on_near, on_far) in &rows {
        for (spots, want) in [(near, on_near), (far, on_far)] {
            for (spot, unit) in spots.into_iter().zip([true, false]) {
                let at = sim::Pos::new(capital.x + spot.0, capital.y + spot.1);
                let selection = Vec::from_iter(sel.iter().map(|p| match *p {
                    City => id(&s, s.capital),
                    Own(ty) => id(&s, own[&ty]),
                    Short => id(&s, own[&AIRBASE]),
                    Empty => id(&s, empty),
                    TheirTower => id(&s, their_tower),
                    TheirUnit => foe,
                }));
                let a = &mut s.d.app;
                let sim = a.world.runner.sim_mut_for_a_test();
                let f = sim.unit_by_o(1, foe.o).expect("the foe");
                // The one asked about stands at the spot, the other far off.
                let away = sim::Pos::new(capital.x - 9_000, capital.y);
                sim.units[f].pos = if unit { at } else { away };
                sim.buildings[target].pos = if unit { away } else { at };
                sim.buildings[target].z = sim.world.object_z(sim.buildings[target].pos.tile());
                let seen = u8::from(sight == Seen);
                sim.units[f].visible = sim.units[f].visible & !1 | seen;
                sim.buildings[target].ever_seen = 0;
                let v = &mut sim.buildings[target].visible;
                *v = *v & !1 | seen;
                for (a, b, level) in [(0, 1, diplo[0]), (1, 0, diplo[1])] {
                    sim.leaders.at_war[a][b] = level == 0;
                    sim.leaders.allied[a][b] = level == 2;
                }
                sim.buildings[own[&AIRBASE]].garrison = vec![plane];
                sim.tables.unit_types[plane_ty].mana = if sel.contains(&Short) { 1 } else { mana };
                a.input.building = sel != [TheirUnit];
                a.input.selection = selection;
                a.input.picking = None;
                a.world.fog = (sight != Reveal).then_some(0);
                a.read_reveal();
                let scene = a.world.runner.scene(Some(0));
                let shown = if unit {
                    scene.units.iter().any(|u| u.id == foe && u.seen)
                } else {
                    let o = scene.buildings.iter().find(|b| b.pos == at);
                    o.is_some_and(|b| b.seen)
                };
                assert_eq!(shown, sight == Seen, "the target's sight");
                assert_eq!(a.input.eyes().all, sight == Reveal);
                (a.camera.loc_x, a.camera.loc_y) = (at.x as f32, at.y as f32);
                let (x, y) = drawn(a, at);
                assert!((0..1920).contains(&x) && (0..1080).contains(&y), "{x},{y}");
                a.deliver(Delivered::Modifiers(keys));
                s.d.move_to(x, y);
                let got = s.d.app.pointer_number();
                s.d.app.deliver(Delivered::Modifiers(M::empty()));
                cells += 1;
                if got != want {
                    wrong.push(format!(
                        "{sel:x?} on the {} at {spot:?}, {diplo:?}, {sight:?}, {keys:?}: {got}, not {want}",
                        if unit { "unit" } else { "building" }
                    ));
                }
            }
        }
    }
    // A unit of the slot's own (`run1164-seat1-cursor-own*.tsv`).
    let citizen = s.placed[&CITIZEN];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.leaders.allied[0][1] = false;
    let u = sim.unit_by_o(0, citizen.o).expect("the stage's Citizen");
    let at = sim::Pos::new(capital.x + 8_000, capital.y + 900);
    sim.units[u].pos = at;
    for (b, want) in [(own[&AIRBASE], 30), (empty, -1), (own[&TOWER], -1)] {
        s.d.app.input.selection = vec![id(&s, b)];
        s.d.app.input.building = true;
        let a = &mut s.d.app;
        (a.camera.loc_x, a.camera.loc_y) = (at.x as f32, at.y as f32);
        let (x, y) = drawn(a, at);
        s.d.move_to(x, y);
        let got = s.d.app.pointer_number();
        cells += 1;
        if got != want {
            wrong.push(format!("building {b} on one's own: {got}, not {want}"));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(cells, 4 * rows.len() + 3);
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
