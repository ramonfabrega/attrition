use super::*;

fn bare() -> Sim {
    Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 2)
}

#[test]
fn a_slot_is_reused_and_the_mark_walks_back_down() {
    let mut sim = bare();
    let a = sim.init_caravan(1, 7).expect("a free slot");
    let b = sim.init_caravan(1, 8).expect("a free slot");
    assert_eq!((a, b), (0, 1));
    assert_eq!(sim.economy.caravans[1].mark, 2);
    sim.close_caravan(1, 0);
    // The mark stays where the higher slot holds it.
    assert_eq!(sim.economy.caravans[1].mark, 2);
    assert_eq!(sim.init_caravan(1, 9), Some(0), "the hole is reused first");
    sim.close_caravan(1, 1);
    sim.close_caravan(1, 0);
    assert_eq!(
        sim.economy.caravans[1].mark, 0,
        "and then it walks back down"
    );
}

#[test]
fn twenty_slots_and_no_more() {
    let mut sim = bare();
    for i in 0..CARAVAN_SLOTS {
        assert_eq!(sim.init_caravan(0, i), Some(i));
    }
    assert_eq!(sim.init_caravan(0, 99), None, "the list is twenty long");
}

fn node(x: i32, y: i32) -> PathData {
    PathData {
        to: Pos::new(x, y),
        tolerance: 0x60,
        flags: 0,
    }
}

/// §7.1: the displacement is the step turned a quarter turn, and the
/// step is measured from where the *search* left the node before.
///
/// Written from run64's own road, whose last three nodes are the
/// straight north run `(38496, 39264)`, `(38496, 39456)`,
/// `(38496, 39648)`: a step of `(0, 192)` puts `+64` on x and nothing
/// on y, twice over, and the second `+64` is off `38496` and not off
/// the `38560` the first one wrote.
#[test]
fn the_offset_is_perpendicular_and_does_not_compound() {
    let mut p = vec![node(38496, 39264), node(38496, 39456), node(38496, 39648)];
    offset_road(&mut p);
    assert_eq!(p[0].to, Pos::new(38496, 39264), "the first node is fixed");
    assert_eq!(p[1].to, Pos::new(38560, 39456));
    assert_eq!(p[2].to, Pos::new(38560, 39648));

    // The other axis, and the sign: a step due **east** displaces
    // south by `−dx/3`, which is negative y.
    let mut q = vec![node(0, 0), node(192, 0)];
    offset_road(&mut q);
    assert_eq!(q[1].to, Pos::new(192, -64));

    // Truncation is toward zero, as the original's two divisions are.
    let mut r = vec![node(0, 0), node(-100, -100)];
    offset_road(&mut r);
    assert_eq!(r[1].to, Pos::new(-100 - 33, -100 + 33));
}

/// A step wider than one tile on either axis is left where it is —
/// which is the arm a sampled water run takes, since the sampling
/// leaves gaps of five tiles.
#[test]
fn a_step_past_one_tile_is_not_displaced() {
    let mut p = vec![node(0, 0), node(0, 0xc0), node(0, 0xc0 + 0xc1)];
    offset_road(&mut p);
    assert_eq!(p[1].to, Pos::new(0x40, 0xc0), "0xc0 exactly is inside");
    assert_eq!(p[2].to, Pos::new(0, 0xc0 + 0xc1), "0xc1 is not");
}

/// §7.3: the one-off is paid once per (city, leader, partner), and it
/// is `(epoch[2] + 1) · 10` — **Commerce**, `LeaderDataEncrypt +0xf0`
/// — twenty when the payee is not the city's own owner. The Civic
/// level is set to something else on purpose: until item 573 this
/// crate read it, and this test set only it.
///
/// **The bit is the partner's index in its owner's cities** (item 4229,
/// `Unit::do_trade@005ed270:479`'s `BuildData +0x72`): cities 0 and 3 are
/// leader 0's, 1 and 2 leader 1's, so partner city 2 is leader 1's city 1
/// and sets bit 1 — run1585's city 0 `traded_with[1]` 2 on 4030, where the
/// global index made it 4. Made to fail with the global index: `traded_with`
/// reads 8 and 4.
#[test]
fn the_arrival_bonus_is_paid_once_and_doubles_for_a_foreigner() {
    let mut sim = bare();
    sim.cities.cities.push(crate::cities::city::City {
        alive: true,
        owner: 0,
        race: Some(0),
        founder: 0,
        building: 0,
        members: Vec::new(),
        reg: None,
        pos: Pos::new(0, 0),
        capital: false,
        founding_capital: false,
        was_founding_capital: false,
        unassimilated: false,
        no_heal: false,
        attacking: false,
        ever_attacked: false,
        alarm: false,
        no_muster: false,
        was_capital: 0,
        capture_stamp: 0,
        assimilation_timer: 0,
        attack_stamp: 0,
        reduce_stamp: 0,
        raid_stamp: 0,
        scouted: 0,
        capture_strength: 0,
        pop: 0,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    });
    let wealth = crate::economy::Resource::Wealth as usize;
    for l in &mut sim.economy.ledgers {
        l.bucket[wealth] = 0;
    }
    for p in 0..2 {
        sim.tech[p].epoch[crate::tech::Line::Commerce.index()] = 2;
        sim.tech[p].epoch[crate::tech::Line::Civic.index()] = 5;
    }

    for owner in [1, 1, 0] {
        let mut c = sim.cities.cities[0].clone();
        c.owner = owner;
        sim.cities.cities.push(c);
    }

    sim.city_new_caravan(0, 0, 3);
    assert_eq!(
        sim.economy.ledgers[0].bucket[wealth], 30,
        "(2 + 1) × 10, the owner's"
    );
    assert_eq!(
        sim.cities.cities[0].traded_with[0], 2,
        "city 3 is leader 0's 1"
    );
    sim.city_new_caravan(0, 0, 3);
    assert_eq!(
        sim.economy.ledgers[0].bucket[wealth], 30,
        "the bit is already set"
    );
    sim.city_new_caravan(0, 1, 2);
    assert_eq!(
        sim.economy.ledgers[1].bucket[wealth], 60,
        "(2 + 1) × 20 for a leader who does not own the city"
    );
    assert_eq!(
        sim.cities.cities[0].traded_with[1], 2,
        "city 2 is leader 1's 1"
    );
    sim.city_new_caravan(0, 1, 1);
    assert_eq!(
        sim.economy.ledgers[1].bucket[wealth], 120,
        "a different partner pays"
    );
    assert_eq!(
        sim.cities.cities[0].traded_with[1], 3,
        "city 1 is leader 1's 0"
    );
}

/// **The partner loop walks leader by leader** (item 5135,
/// `do_trade@005ed270`, `005ed4c0`..`005ed6c0`): the outer loop steps
/// `leaders.list` from leader 0 and the inner one each leader's own city
/// list, and the first strict maximum is kept. The global city array mixes
/// owners, so on a tie the walk order is the answer. Row 60 of the
/// nineteenth at 5814: who=7's caravan homed on who=7's city 3 had who=7's
/// city 0 (global record 5) and who=5's city 1 (record 13) at one value,
/// and theirs took who=5's.
///
/// Here leader 1's caravan, homed on leader 1's city (global 0), has two
/// partners at one value, leader 1's (global 1) ahead of leader 0's
/// (global 2) in the array; leader 0's is walked first and kept.
#[test]
fn a_tied_partner_goes_to_the_lower_leader_s_city() {
    let mut sim = bare();
    sim.ai.lobby.reveal_map = 2;
    for a in 0..2 {
        for b in 0..2 {
            sim.leaders.allied[a][b] = true;
        }
    }
    let city = |owner: crate::world::Player| crate::cities::city::City {
        alive: true,
        owner,
        race: Some(owner),
        founder: owner,
        building: 0,
        members: Vec::new(),
        reg: None,
        pos: Pos::new(960, 960),
        capital: false,
        founding_capital: false,
        was_founding_capital: false,
        unassimilated: false,
        no_heal: false,
        attacking: false,
        ever_attacked: false,
        alarm: false,
        no_muster: false,
        was_capital: 0,
        capture_stamp: 0,
        assimilation_timer: 0,
        attack_stamp: 0,
        reduce_stamp: 0,
        raid_stamp: 0,
        scouted: 0,
        capture_strength: 0,
        pop: 0,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    };
    for owner in [1, 1, 0] {
        let b = sim.add_building(owner, Pos::new(960, 960), 1);
        sim.cities.cities.push(crate::cities::city::City {
            building: b,
            ..city(owner)
        });
    }
    // Leader 1's partner holds one building more, against leader 0's half
    // again for a foreigner: (1 + 2) and (1 + 1) · 3 / 2.
    let m = sim.add_building(1, Pos::new(960, 960), 1);
    sim.cities.cities[1].members.push(m);
    let u = sim.add_unit(crate::Unit::new(1, 14, Pos::new(960, 960), 10));
    assert_eq!(sim.trade_value(0, 1), 3);
    assert_eq!(sim.trade_value(0, 2), 3, "a tie");
    assert_eq!(
        sim.pick_trade_partner(u, 0),
        Some(2),
        "leader 0's city is walked first"
    );
}

/// **`do_move`'s road check** (§10): a waypoint the road was laid on
/// asks only when its tile is no longer road *and* is built on or
/// blocked. Then the route is verified — a built-on tile of the road
/// stack starts `build_road` over, which with no cities empties the
/// stack — and every waypoint of the walk loses the flag. Great Lakes'
/// `1/23` on 14529: (220, 101), placed on by the Barracks and eroded.
///
/// Made to fail once with the surface test inverted: the road tile
/// verified too.
#[test]
fn a_road_waypoint_built_over_verifies_the_route_and_drops_the_flag() {
    use crate::world::tile;
    let mut sim = bare();
    let u = sim.add_unit(crate::Unit::new(1, 0, Pos::new(960, 960), 10));
    let v = sim.init_caravan(1, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    let (road, built, open) = (
        Pos::new(1056, 864),
        Pos::new(1056, 1056),
        Pos::new(1248, 1056),
    );
    let flagged = |p: Pos| PathData {
        to: p,
        tolerance: 0x60,
        flags: path_flag::ROAD_LAID,
    };
    sim.units[u].path = vec![flagged(road), flagged(built)].into();
    sim.economy.caravans[1].slots[v].road = vec![flagged(road), flagged(built)];
    let m = sim.world.tile_mask(road.tile());
    sim.world.set_tile_mask(road.tile(), m | tile::SURFACE_ROAD);
    let m = sim.world.tile_mask(built.tile());
    sim.world.set_tile_mask(built.tile(), m | tile::PLACED);
    // Still a road: nothing asked.
    sim.caravan_road_step(u, road);
    assert!(
        sim.units[u]
            .path
            .iter()
            .all(|p| p.flags & path_flag::ROAD_LAID != 0)
    );
    // Plain ground, nothing on it: nothing asked either.
    sim.caravan_road_step(u, open);
    assert_eq!(sim.economy.caravans[1].slots[v].road.len(), 2);
    // Built over and not road: verified, and the flag is gone.
    sim.caravan_road_step(u, built);
    assert!(
        sim.units[u]
            .path
            .iter()
            .all(|p| p.flags & path_flag::ROAD_LAID == 0),
        "every waypoint loses the flag"
    );
    assert!(
        sim.economy.caravans[1].slots[v].road.is_empty(),
        "the route is planned again"
    );
}
/// **A restart consumes the reset flag** (item 1581, `docs/AI.md`
/// §157): `LAB_0073dbf5` writes `+0x24 = 0` as it throws the parked
/// search away, so the search the restart parks is resumed next frame —
/// Great Sahara's caravan slot 7 from 1817, 3,201 nodes where the
/// original's second frame was its 3,204.
///
/// Made to fail once with the flag left set.
#[test]
fn a_restart_consumes_the_reset_flag() {
    let mut van = Caravan {
        making_road: true,
        reset_road: true,
        ..Caravan::default()
    };
    assert!(!Sim::road_gate(&mut van), "a flagged route starts over");
    assert!(
        !van.reset_road && !van.making_road && van.search.is_none(),
        "and the flag goes with the search it threw away"
    );
    // A route with nothing parked starts over too, flag or none.
    let mut bare = Caravan {
        making_road: true,
        ..Caravan::default()
    };
    assert!(!Sim::road_gate(&mut bare));
    assert!(!bare.making_road);
}

/// **A caravan's path takes the road stack's allocation** (item 4230,
/// `docs/CHECKSUM.md` §24.3): the road stack doubles from 0
/// (`Caravan::Caravan`'s `increment` −1), keeps its high water through a
/// shorter road and through the slot's reuse, and `do_trade`'s
/// `Stack<PathData>::operator=` raises the unit's `size` to it — 64 for a
/// 43-node road, where pushes of 10 make 50. Run1584's caravan `1/14` on
/// 3246: `path.length` 43, `size` 64 theirs.
#[test]
fn a_caravan_s_path_takes_the_road_stack_s_doubled_size() {
    let mut size = 0;
    road_grow(&mut size, 2);
    assert_eq!(size, 2, "a fresh search's two ends");
    road_grow(&mut size, 43);
    assert_eq!(size, 64, "and doubles past them");
    road_grow(&mut size, 5);
    assert_eq!(size, 64, "a shorter road keeps the high water");

    let mut sim = bare();
    let u = sim.add_unit(crate::Unit::new(1, 0, Pos::new(960, 960), 10));
    let v = sim.init_caravan(1, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    sim.economy.caravans[1].slots[v].road_size = 64;
    sim.close_caravan(1, v);
    let v = sim.init_caravan(1, u).expect("the same slot");
    assert_eq!(
        sim.economy.caravans[1].slots[v].road_size, 64,
        "the slot's object is reused, its allocation with it"
    );
    sim.units[u].caravan = Some(v);
    let road: Vec<PathData> = (0..43).map(|i| node(960 + 192 * i, 960)).collect();
    sim.economy.caravans[1].slots[v].road = road;
    assert_eq!(sim.units[u].path.size(), 10);
    sim.trade_walk(u, v, 0, 0);
    assert_eq!(sim.units[u].path.len(), 42, "the copy, its top popped");
    assert_eq!(sim.units[u].path.size(), 64, "the road's size, not 50");
}

/// **A road of one point** (item 5394, `docs/CARAVAN.md` §7.1): the
/// survey's s002 put a caravan on one and this crate read the popped
/// path at 0. `Stack<PathData>::pop@0046d870` returns the slot it left
/// and `peek@0046d890` answers `list[0]` on an empty stack, so the
/// original's goal is the popped point and its next waypoint the same
/// point again: the unit takes a move to it and keeps no path, the
/// region being its own.
#[test]
fn a_road_of_one_point_walks_to_that_point() {
    let mut sim = bare();
    let here = Pos::new(960, 960);
    let u = sim.add_unit(crate::Unit::new(1, 0, here, 10));
    let v = sim.init_caravan(1, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    let end = node(960 + 192, 960);
    sim.economy.caravans[1].slots[v].road = vec![end];
    road_grow(&mut sim.economy.caravans[1].slots[v].road_size, 2);
    let orders = sim.units[u].orders.len();
    sim.trade_walk(u, v, 0, 0);
    assert!(sim.units[u].path.is_empty(), "the one node, popped");
    assert_eq!(sim.units[u].orders.len(), orders + 1, "a move to it");
    assert_eq!(
        sim.economy.caravans[1].slots[v].road,
        vec![end],
        "the road, inverted, is itself"
    );
}

/// **`unit_masks & 0x200`, the caravan has unloaded** (item 4234,
/// `docs/CARAVAN.md` §7): `do_trade:470` sets it on the unload (run1585's
/// `1/14` on 4030, which the minted packets hold), the checksum walks it in
/// `unit_masks`, and every trade order (`add_trade_order:29`) and
/// `end_trade_route:18` clear it.
#[test]
fn a_trade_order_and_a_route_s_end_clear_the_unloaded_bit() {
    let masks = |s: &Sim| {
        let r = s
            .checksum_units()
            .ranges
            .into_iter()
            .find(|r| r.field == "collide_frame..play")
            .unwrap();
        u32::from_le_bytes(r.bytes[0x68 - 0x48..0x6c - 0x48].try_into().unwrap())
    };
    let mut sim = bare();
    let u = sim.add_unit(crate::Unit::new(1, 14, Pos::new(960, 960), 10));
    let clear = masks(&sim);
    assert_eq!(clear & 0x200, 0);
    sim.units[u].trade_unloaded = true;
    assert_eq!(
        masks(&sim),
        clear | 0x200,
        "run1585's 262664 against 262152"
    );
    sim.add_trade_order(u, 0, (None, None), crate::orders::QueuePos::New, false);
    assert!(!sim.units[u].trade_unloaded, "a trade order starts clear");
    sim.units[u].trade_unloaded = true;
    sim.end_trade_route(u);
    assert!(!sim.units[u].trade_unloaded, "a route's end clears it");
}

/// **A dying `TRADE_ROUTE` ends the route in the kill** (item 4463,
/// `kill_current_order@005e2cb0:119`–`120`): run1724's caravan `12`, its
/// home captured on 3887, holds no order and a clear `unit_masks & 0x200`
/// on 3888. The kill itself runs `end_trade_route`, not the next frame's
/// `caravan_work`.
#[test]
fn killing_a_trade_order_ends_the_route_at_once() {
    let mut sim = bare();
    let u = sim.add_unit(crate::Unit::new(1, 14, Pos::new(960, 960), 10));
    sim.add_trade_order(u, 0, (None, None), crate::orders::QueuePos::New, false);
    sim.units[u].trade_unloaded = true;
    sim.kill_current_order(u);
    assert!(sim.units[u].orders.is_empty());
    assert!(
        !sim.units[u].trade_unloaded,
        "end_trade_route ran inside the kill"
    );
}

/// **The leg's region test is `get_tregion`, coastal arm and all** (item
/// 4967, `docs/CARAVAN.md` §7.1, `docs/RECGAME.md` §18.3):
/// `do_trade@005ed270:546`–`556` asks `WorldData::get_tregion@006b52e0` of
/// the popped stack's top and of the unit, and a cell flagged `0x100`
/// answers its `region2`, the sea, on an ocean tile. Row 26's caravan `2/24`
/// (TI 59, `CARA`) on 3000 stood on land beside such a cell, and its leg's
/// next node (13984, 32160) was the sea's: `path[k].flags` 4 theirs, 0
/// ours, which asked the plain region.
#[test]
fn a_leg_whose_next_node_is_a_coastal_cell_s_water_takes_the_transport_bit() {
    use crate::world::{Cell, Terrain, tile};
    let mut w = crate::world::World::new(8, 8);
    let land = w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(6, 7));
    let sea = w.fill_region(Terrain::Sea, Cell::new(7, 0), Cell::new(7, 7));
    let shore = Cell::new(4, 3);
    let mut d = w.cell_data(shore);
    d.flags |= 0x100;
    d.region2 = Some(sea);
    w.set_cell_data(shore, d);
    w.set_tile_field(shore.centre_tile(), tile::SURFACE, tile::SURFACE_OCEAN);
    assert_eq!(w.region_of(shore), Some(land), "a land cell by `region`");
    let mut sim = Sim::new(crate::Tuning::RON, w, 2);
    let at = |c: Cell| {
        let t = c.centre_tile();
        Pos::new(t.x * 192 + 96, t.y * 192 + 96)
    };
    let here = at(Cell::new(2, 3));
    let u = sim.add_unit(crate::Unit::new(1, 0, here, 10));
    let v = sim.init_caravan(1, u).expect("a slot");
    sim.units[u].caravan = Some(v);
    // Bottom the far end, top the node under the unit; the steps are past
    // a tile, so the smoothing leaves them where they are.
    sim.economy.caravans[1].slots[v].road = vec![
        node(at(Cell::new(6, 3)).x, here.y),
        node(at(shore).x, here.y),
        node(here.x, here.y),
    ];
    // The road stack's allocation, as `find_road` leaves it: its two ends,
    // then the road's pushes (`PathData::assign` refuses a source smaller
    // than its nodes).
    let size = &mut sim.economy.caravans[1].slots[v].road_size;
    road_grow(size, 2);
    road_grow(size, 3);
    sim.trade_walk(u, v, 0, 0);
    let top = *sim.units[u].path.last().expect("two nodes left");
    assert_eq!(top.to, at(shore), "the shore's node is next");
    assert_eq!(
        top.flags & path_flag::BOARDS_TRANSPORT,
        path_flag::BOARDS_TRANSPORT,
        "the coastal cell's water is the sea's region"
    );
    assert_eq!(top.tolerance, 0x60, "the tolerance is kept");
}
