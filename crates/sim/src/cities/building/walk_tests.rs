//! **The building walks by `o` and by chain** (item 5088, 5062's B 4.19,
//! 4.21 to 4.27): each test stages the tie or the overlap where the slot
//! walk this crate took parts from the original's, and asks for the
//! original's answer.

use crate::cities::build::{BuildType, Ident};
use crate::world::{Cell, Pos, Terrain, UNITS_PER_CELL, UNITS_PER_TILE, World};
use crate::*;

/// A sim on dry land, two players at war, and one building type.
fn sim_with(ty: BuildType) -> (Sim, usize) {
    sim_on(60, ty)
}

/// [`sim_with`] on a map `side` cells a side.
fn sim_on(side: i32, ty: BuildType) -> (Sim, usize) {
    let mut world = World::new(side, side);
    world.fill_region(
        Terrain::Land,
        Cell::new(0, 0),
        Cell::new(side - 1, side - 1),
    );
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, world, 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let t = sim.tables.build_types.len();
    sim.tables.build_types.push(ty);
    (sim, t)
}

/// A live, started, finished building of type `t` at `p`.
fn put(sim: &mut Sim, t: usize, who: Player, p: Pos) -> usize {
    let b = sim.add_building(who, p, 8);
    let bd = &mut sim.buildings[b];
    bd.ty = Some(t);
    bd.active = true;
    bd.started = true;
    bd.health = 100;
    b
}

/// Two buildings, the earlier slot given the **later** number: the slot
/// walk and the walk by `(who, o)` meet them in opposite orders.
fn renumber(sim: &mut Sim, early: usize, late: usize) {
    let (a, b) = (sim.buildings[early].index, sim.buildings[late].index);
    sim.buildings[early].index = b;
    sim.buildings[late].index = a;
}

fn tiles(x: i32, y: i32) -> Pos {
    Pos::new(x * UNITS_PER_TILE, y * UNITS_PER_TILE)
}

/// **4.22: the probe's farm ties by number** (`find_building@0065d260`,
/// the exhaustive arm, `<=`): of two farms four tiles off either side, the
/// later `o` wins, which is the earlier slot here. Made to fail by walking
/// the slots: the later slot wins.
#[test]
fn the_probe_s_farm_tie_goes_to_the_later_number() {
    let (mut sim, farm) = sim_with(BuildType {
        ident: Ident::Farm,
        ..BuildType::default()
    });
    let early = put(&mut sim, farm, 0, tiles(44, 40));
    let late = put(&mut sim, farm, 0, tiles(36, 40));
    renumber(&mut sim, early, late);
    assert_eq!(sim.find_probe_farm(tiles(40, 40), 0), Some(early));

    // **And a farm site is no candidate** (item 5616, `docs/RECGAME.md`
    // §275): run2906's leader 7 asked at its unfinished farm 2050 answers
    // 2042, finished, 4 tiles off; 2050 itself once it is finished; and
    // 2023, 5 tiles off, with 2042 unfinished. Made to fail with every
    // farm a candidate: 2050 each time.
    let spot = Pos::new(25_152, 60_288);
    let (mut sim, farm) = sim_on(90, sim.tables.build_types[farm].clone());
    let off = |x: i32| Pos::new(spot.x + x * UNITS_PER_TILE, spot.y);
    let [f2023, f2042, f2050] = [5, -4, 0].map(|x| put(&mut sim, farm, 1, off(x)));
    let ask = |unfinished: &[usize]| {
        let mut s = sim.clone();
        for &b in unfinished {
            s.buildings[b].active = false;
        }
        s.find_probe_farm(spot, 1)
    };
    assert_eq!(ask(&[f2050]), Some(f2042), "the nearest finished");
    assert_eq!(ask(&[]), Some(f2050), "the site, finished");
    assert_eq!(ask(&[f2050, f2042]), Some(f2023), "a farther one");
    assert_eq!(ask(&[f2050, f2042, f2023]), None, "sites alone");
}

/// **4.19: the repair search's list arm ties by number**
/// (`find_any_building@00659ca0:44`–`:93`): a respond range past nine cells
/// takes the exhaustive walk, and of two damaged buildings at one distance
/// the later `o` wins. Made to fail by walking the slots.
#[test]
fn the_repair_list_tie_goes_to_the_later_number() {
    let (mut sim, t) = sim_with(BuildType::default());
    sim.tables.tuning.unit_build_respond_range = 40;
    let citizen = sim.add_unit_type(crate::UnitType {
        hits: 10,
        worker: crate::orders::Worker::Citizen,
        ..crate::UnitType::default()
    });
    let at = Pos::new(0x4000, 0x4000);
    let early = put(&mut sim, t, 1, Pos::new(at.x + 0x600, at.y));
    let late = put(&mut sim, t, 1, Pos::new(at.x - 0x600, at.y));
    renumber(&mut sim, early, late);
    for b in [early, late] {
        sim.buildings[b].damage = 5;
    }
    let mut u = crate::Unit::new(1, 0, at, 10);
    u.ty = Some(citizen);
    u.on_map = true;
    let u = sim.add_unit(u);
    sim.cities.nation[1].human = false;
    sim.ai.lobby.difficulty = 2;
    assert!(sim.find_repair_spot(u));
    let repairs: Vec<usize> = sim.units[u]
        .orders
        .iter()
        .filter_map(|o| match o.body {
            crate::orders::Body::Repair(b) => Some(b),
            _ => None,
        })
        .collect();
    assert_eq!(repairs, vec![early]);
}

/// The index of a cell offset in the circle table.
fn circle_index(dx: i32, dy: i32) -> usize {
    let c = crate::ai::ai_place::circle();
    (0..c.radius[2])
        .find(|&i| c.x[i] == dx && c.y[i] == dy)
        .expect("in ring 2")
}

/// **4.21: the farm-type tie goes to the later cell of the circle**
/// (`get_nearest_farm_type@008d73a0` → `find_any_building`'s circle arm,
/// `<=`): two started farms, one cell east and one west at one distance,
/// the earlier slot in the earlier cell. Made to fail by walking the
/// slots with `<`: the earlier slot's wheat answers.
#[test]
fn the_nearest_farm_type_tie_goes_to_the_later_circle_cell() {
    let (mut sim, farm) = sim_with(BuildType {
        ident: Ident::Farm,
        ..BuildType::default()
    });
    let c = 10 * UNITS_PER_CELL + UNITS_PER_CELL / 2;
    let (first, second) = if circle_index(1, 0) < circle_index(-1, 0) {
        (1, -1)
    } else {
        (-1, 1)
    };
    let me = put(&mut sim, farm, 0, Pos::new(c, c));
    let wheat = put(&mut sim, farm, 0, Pos::new(c + first * UNITS_PER_CELL, c));
    let pasture = put(&mut sim, farm, 1, Pos::new(c + second * UNITS_PER_CELL, c));
    for (b, ty) in [(me, 0), (wheat, 0), (pasture, 1)] {
        sim.buildings[b].farm.valid = true;
        sim.buildings[b].farm.farm_type = ty;
    }
    assert_eq!(sim.nearest_farm_type(me), Some(1));
}

/// Two buildings of type `t` in one cell at one tile distance from tile
/// `(40, 42)`, the older first.
fn twins_in_a_cell(sim: &mut Sim, t: usize, who: Player) -> (usize, usize) {
    let old = put(sim, t, who, tiles(49, 41));
    let new = put(sim, t, who, tiles(49, 43));
    assert_eq!(sim.buildings[old].pos.cell(), sim.buildings[new].pos.cell());
    (old, new)
}

/// **4.23: two docks in one cell tie to the older** (`find_building@0065d260:130`
/// –`:160`): the chain is walked from its head, the newest, and `<=` keeps
/// the last. Made to fail by walking the cell by slot: the newer wins.
#[test]
fn the_sea_branch_s_dock_tie_in_a_cell_goes_to_the_older() {
    let (mut sim, dock) = sim_with(BuildType {
        ident: Ident::Dock,
        ..BuildType::default()
    });
    let (old, _) = twins_in_a_cell(&mut sim, dock, 0);
    assert_eq!(sim.find_dock_near(0, tiles(40, 42)), Some(old));
}

/// **4.25: two enemy combat buildings in one cell tie to the older**
/// (the same arm, `SEARCH_ENEMY`, `FILTER_COMBAT`). Made to fail by
/// walking the cell by slot.
#[test]
fn the_muster_s_enemy_building_tie_in_a_cell_goes_to_the_older() {
    let (mut sim, tower) = sim_with(BuildType {
        attack: 10,
        ..BuildType::default()
    });
    let (old, _) = twins_in_a_cell(&mut sim, tower, 1);
    assert_eq!(
        sim.find_enemy_combat_building(0, tiles(40, 42), 0x1200),
        Some(old)
    );
}

/// Two sites of type `t` placed over one tile, the older first.
fn placed_twice(sim: &mut Sim, t: usize, who: Player) -> (usize, usize, Pos) {
    let old = put(sim, t, who, tiles(40, 40));
    let new = put(sim, t, who, tiles(40, 40));
    for b in [old, new] {
        sim.buildings[b].started = false;
        sim.buildings[b].active = false;
    }
    let tile = sim.buildings[old].pos.tile();
    assert!(sim.covers_tile(old, tile) && sim.covers_tile(new, tile));
    (old, new, tile)
}

fn square() -> BuildType {
    BuildType {
        x_size: 2,
        y_size: 2,
        ..BuildType::default()
    }
}

/// **4.24, 4.26, 4.27: a tile placed twice answers the newest site**
/// (`find_building_placed_at@00658c80`, `find_any_building_at@00659180`:
/// the nine cells' chains from the head, the first covering object). Made
/// to fail by answering the lowest slot, at each of the three.
#[test]
fn a_tile_placed_twice_answers_the_newest_site() {
    let (mut sim, t) = sim_with(square());
    let (_, new, tile) = placed_twice(&mut sim, t, 0);
    assert_eq!(
        sim.find_building_placed_at(0, tile, None),
        Some(new),
        "4.24"
    );
    assert_eq!(sim.find_any_building_at(tile, 0), Some(new), "4.26");
    assert_eq!(sim.building_at_tile(tile), Some(new), "4.27");
}
