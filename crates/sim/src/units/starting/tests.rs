use crate::world::World;
use crate::{Cell, Pos, Sim, Tuning};

/// `place_unit`'s cell test refuses each predicate alone, and admits a
/// plain cell of the anchor's region.
#[test]
fn place_unit_s_cell_test_refuses_each_predicate() {
    let mut s = Sim::new(Tuning::RON, World::new(8, 8), 2);
    let anchor = Cell::new(3, 3);
    let c = Cell::new(4, 4);
    // `World::new`'s cells default `down` to 0; a map's empty cell is
    // `-1`, as the map maker and a dump leave it.
    let mut plain = s.world.cell_data(c);
    plain.down = -1;
    s.world.set_cell_data(c, plain);
    assert!(s.place_unit_admits(anchor, c), "a plain cell");
    assert!(!s.place_unit_admits(anchor, Cell::new(8, 4)), "off the map");
    for (flags, land, down) in [
        (0x10, 0, -1),
        (0x20, 0, -1),
        (0x100, 0, -1),
        (0x8000, 0, -1),
        (0, 1, -1),
        (0, 2, -1),
        (0, 0, 0),
    ] {
        let mut d = plain;
        d.flags = flags;
        d.land = land;
        d.down = down;
        s.world.set_cell_data(c, d);
        assert!(
            !s.place_unit_admits(anchor, c),
            "flags {flags:#x} land {land} down {down}"
        );
    }
    // A good's `-2` and a goody's `-3` are no object.
    for down in [-2, -3] {
        let mut d = plain;
        d.down = down;
        s.world.set_cell_data(c, d);
        assert!(s.place_unit_admits(anchor, c), "down {down}");
    }
    s.world.set_cell_data(c, plain);
    for mask in [0x4000u16, 3] {
        s.world.set_tile_mask(Pos::new(18, 18), mask);
        assert!(!s.place_unit_admits(anchor, c), "mask {mask:#x}");
    }
    s.world.set_tile_mask(Pos::new(18, 18), 1);
    assert!(s.place_unit_admits(anchor, c), "mask 1");
    s.add_building(0, Pos::new(4 * 0x300 + 0x180, 4 * 0x300 + 0x180), 8);
    assert!(!s.place_unit_admits(anchor, c), "a building's own cell");
}

/// **A Nomad start places from the start cell** (item 5388, arm d): no
/// city, the anchor the point handed in, the first unit from
/// `circle_radius[8]` and the next from `circle_radius[0x18]`, the leader's
/// live-unit count being the test. Each is the draw the walk makes: the
/// same seed, `Random::get(0, 0xffff) % circle_radius[ring]`, names the
/// cell the unit stands on (the birth draws after it).
#[test]
fn a_nomad_start_places_from_the_start_cell_on_two_rings() {
    use crate::units::think::scout::circle;
    let mut s = Sim::new(Tuning::RON, World::new(64, 64), 2);
    s.ai.lobby.starting_town = 0;
    // `World::new`'s cells default `down` to 0; a map's empty cell is -1.
    for y in 0..64 {
        for x in 0..64 {
            let c = Cell::new(x, y);
            let mut d = s.world.cell_data(c);
            d.down = -1;
            s.world.set_cell_data(c, d);
        }
    }
    // A type with population, as a Citizen is: one the leader counts.
    let ty = s.add_unit_type(crate::UnitType {
        hits: 40,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
        },
        ..crate::UnitType::default()
    });
    let at = Pos::new(32 * 0x300 + 0x180, 32 * 0x300 + 0x180);
    let table = circle::table();
    for ring in [super::NOMAD_RING_FIRST, super::NOMAD_RING] {
        assert_eq!(
            s.ai.ai[0].census.active != 0,
            ring == super::NOMAD_RING,
            "the leader's live units choose the ring"
        );
        let mut twin = s.rng;
        let idx = (twin.get(0, 0xffff) % table.radius[ring]) as usize;
        let want = Cell::new(32 + i32::from(table.x[idx]), 32 + i32::from(table.y[idx]));
        let u = s.place_unit(0, None, ty, at);
        // `Unit::init` snaps the birth point inside the cell.
        assert_eq!(s.units[u].pos.cell(), want, "ring {ring}");
    }
    assert_ne!(
        table.radius[super::NOMAD_RING_FIRST],
        table.radius[super::NOMAD_RING]
    );
}

/// **A Nomad leader's cap is 0 until `calc_pop_cap` runs for it** (item
/// 5388, arm d): `nomad_start` leaves the cap unset, a recompute for
/// another leader's cause leaves it alone, and the leader's own cause
/// computes it. A leader whose Military level a starting tech raised
/// keeps the cap that tech computed.
#[test]
fn a_nomad_leader_s_cap_is_zero_until_its_own_cause() {
    let mut s = Sim::new(Tuning::RON, World::new(8, 8), 2);
    let born = s.roster.muster[0].cap;
    assert!(born > 0, "a leader's cap as this crate builds it");
    s.nomad_start(0, Cell::new(3, 3));
    assert_eq!(s.roster.muster[0].cap, 0);
    s.recompute_pop_caps();
    assert_eq!(s.roster.muster[0].cap, 0, "another leader's recompute");
    assert_eq!(s.roster.muster[1].cap, born, "the other leader's own cap");
    s.roster.muster[0].cap_unset = false;
    s.recompute_pop_caps();
    assert_eq!(s.roster.muster[0].cap, born, "its own cause computes it");
    s.roster.muster[1].military_level = 1;
    s.recompute_pop_caps();
    let raised = s.roster.muster[1].cap;
    s.nomad_start(1, Cell::new(4, 4));
    assert_eq!(s.roster.muster[1].cap, raised, "a Military start keeps it");
}

/// **A Nomad start with no cell to take is born on the start cell**: 500
/// tries, each a draw, every one refused (a world whose cells all hold an
/// object), and the unit stands where `init_unit` put it and
/// `come_out(u, 0)` left it.
#[test]
fn a_nomad_start_with_no_cell_spends_five_hundred_tries() {
    let mut s = Sim::new(Tuning::RON, World::new(64, 64), 2);
    s.ai.lobby.starting_town = 0;
    let unit = crate::UnitType {
        hits: 40,
        price: crate::economy::cost::Price {
            pop: 1,
            ..crate::economy::cost::Price::free()
        },
        ..crate::UnitType::default()
    };
    let ty = s.add_unit_type(unit.clone());
    let at = Pos::new(32 * 0x300 + 0x180, 32 * 0x300 + 0x180);
    let mut twin = s.rng;
    for _ in 0..super::NOMAD_TRIES {
        twin.get(0, 0xffff);
    }
    let before = s.units.len();
    let u = s.place_unit(0, None, ty, at);
    assert_eq!(s.units.len(), before + 1);
    assert!(s.units[u].alive());
    assert_eq!(s.ai.ai[0].census.active, 1);
    // The tries' draws come first; `init_unit` and `come_out` draw after.
    let mut after = Sim::new(Tuning::RON, World::new(64, 64), 2);
    after.ai.lobby.starting_town = 0;
    after.rng = twin;
    let ty = after.add_unit_type(unit);
    let v = after.init_unit(0, ty, at);
    after.come_out_own_point(v);
    assert_eq!(s.rng.seed, after.rng.seed, "500 draws, then the birth");
    assert_eq!(s.units[u].pos, after.units[v].pos);
}
