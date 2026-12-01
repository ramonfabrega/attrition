use super::*;

/// A one-site view: a list of tiles, every tile blocked and gatherable
/// unless listed in `shut`, the held tile gatherable per `held_ok`.
struct Mock {
    tiles: Vec<(i32, i32)>,
    shut: Vec<(i32, i32)>,
    held_ok: bool,
    wood: bool,
    draws: u32,
    flags: u32,
}

impl GatherTileView for Mock {
    fn site_recharge_flag(&mut self) -> bool {
        true
    }
    fn site_recharge_bump(&mut self) {}
    fn site_recharge_flag_set(&mut self) {}
    fn clear_group(&mut self) {}
    fn mark_leader(&mut self) {}
    fn stand(&mut self) {}
    fn order_tile_gatherable(&mut self, _tx: i32, _ty: i32) -> bool {
        self.held_ok
    }
    fn list_tile_gatherable(&mut self, x: i32, y: i32) -> bool {
        !self.shut.contains(&(x, y))
    }
    fn site_enter(&mut self) {}
    fn unit_type_index(&mut self) -> i32 {
        0
    }
    fn doober(&mut self) -> i32 {
        -1
    }
    fn remove_doober(&mut self, _id: i32) {}
    fn tiles_len(&mut self) -> i32 {
        self.tiles.len() as i32
    }
    fn site_mtn(&mut self) -> i32 {
        -1
    }
    fn mtn_tiny(&mut self) -> i32 {
        0
    }
    fn tile_at(&mut self, i: i32) -> (i32, i32) {
        self.tiles[i as usize]
    }
    fn tile_mask(&mut self, _x: i32, _y: i32) -> u16 {
        MASK_BLOCKED
    }
    fn building_tile(&mut self) -> (i32, i32) {
        (0, 0)
    }
    fn remove_tile(&mut self, x: i32, y: i32) {
        self.tiles.retain(|&t| t != (x, y));
    }
    fn push_tile(&mut self, x: i32, y: i32) {
        self.tiles.push((x, y));
    }
    fn rnd(&mut self) -> i32 {
        self.draws += 1;
        7
    }
    fn site_is_woodcutter(&mut self) -> bool {
        self.wood
    }
    fn or_unit_flags(&mut self, bits: u32) {
        self.flags |= bits;
    }
}

fn order(tx: i32, ty: i32) -> TileOrder {
    TileOrder {
        tx,
        ty,
        wait: -1,
        goto_build: true,
        dist_mod: 10,
        been_there: true,
    }
}

#[test]
fn a_stale_held_tile_stays_when_nothing_replaces_it() {
    let mut v = Mock {
        tiles: vec![(5, 5)],
        shut: vec![(5, 5)],
        held_ok: false,
        wood: true,
        draws: 0,
        flags: 0,
    };
    let mut o = order(3, 4);
    gather_tile_steps(&mut v, &mut o);
    assert_eq!(
        (o.tx, o.ty),
        (3, 4),
        "the held tile is written by a pick only"
    );
    assert_eq!(v.draws, 0, "no wait is rolled");
    assert!(o.goto_build && o.wait == -1);
}

#[test]
fn the_nearest_open_tile_moves_to_the_end_and_a_miner_never_counts_down() {
    let mut v = Mock {
        tiles: vec![(9, 9), (2, 2), (1, 1)],
        shut: vec![(1, 1)],
        held_ok: false,
        wood: false,
        draws: 0,
        flags: 0,
    };
    let mut o = order(-1, -1);
    gather_tile_steps(&mut v, &mut o);
    assert_eq!((o.tx, o.ty), (2, 2));
    assert_eq!(v.tiles, vec![(9, 9), (1, 1), (2, 2)]);
    assert_eq!(
        (o.wait, o.goto_build, v.flags),
        (MINER_WAIT, false, FLAG_TO_ORE)
    );
    assert_eq!(v.draws, 1);
}

#[test]
fn a_held_tile_that_is_still_open_is_kept_and_the_wait_rolled() {
    let mut v = Mock {
        tiles: vec![(9, 9)],
        shut: vec![],
        held_ok: true,
        wood: true,
        draws: 0,
        flags: 0,
    };
    let mut o = order(3, 4);
    gather_tile_steps(&mut v, &mut o);
    assert_eq!((o.tx, o.ty, o.wait), (3, 4, 407));
    assert_eq!(v.flags, FLAG_TO_WOOD);
}

/// **The weight's cap asks the list's range, never the camp's type**
/// (item 4912, `docs/ORDERS.md` §6.4): `5f0540` reads `MiningList::mtn`
/// (`(char)(site+0xb4) >= 0`), which only a range-fed list sets; a Mine
/// whose list a cliff filled keeps `mtn` −1 and scans at the order's own
/// `dist_mod`. On the Mesa game's state 13232 the Lakota Citizen `1/38`
/// at the cliff-fed Mine `1/2016` picks (159, 131) at weight 10, where a
/// cap of 3 picks (160, 131).
#[test]
fn a_cliff_fed_mine_scans_at_the_order_s_own_weight() {
    use crate::cities::build::{BuildType, Ident};
    use crate::core::tuning::Tuning;
    use crate::world::{Terrain, World};
    let mut w = World::new(16, 16);
    w.fill_region(
        Terrain::Land,
        crate::world::Cell::new(0, 0),
        crate::world::Cell::new(15, 15),
    );
    let mut sim = Sim::new(Tuning::RON, w, 2);
    let ty = sim.add_build_type(BuildType {
        ident: Ident::Mine,
        x_size: 2,
        y_size: 2,
        ..BuildType::default()
    });
    let b = sim.add_building(1, Pos::new(3000, 3000), 0);
    sim.buildings[b].ty = Some(ty);
    sim.buildings[b].mtn = -1;
    sim.buildings[b].cliff = 10;
    let mut v = SimGatherTile {
        sim: &mut sim,
        u: 0,
        b,
    };
    assert_eq!(v.site_mtn(), -1, "a cliff's list holds no range");
    v.sim.buildings[b].mtn = 2;
    v.sim.buildings[b].cliff = -1;
    assert_eq!(v.site_mtn(), 2, "a range's list answers its range");
}
