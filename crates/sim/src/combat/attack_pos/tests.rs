use super::*;

/// The octant table of §17.2, read back as a function of where the
/// asker stands. The sides run **anticlockwise from the north-west
/// corner**: odd are corners, even are edge midpoints, and a target
/// at the origin with a 4 × 4 footprint puts the asker's own compass
/// bearing on the side facing it.
///
/// Made to fail on purpose by swapping the `ey < ex` arms: the four
/// diagonals keep their answers and all four axes move, which is why
/// the axes are here as well as the corners.
#[test]
fn the_octant_table_faces_the_asker() {
    let t = Pos::new(10_000, 10_000);
    let (xs, ys) = (4, 4);
    let at = |dx: i32, dy: i32| {
        let from = Pos::new(t.x + dx, t.y + dy);
        let (ex, ey) = (
            (from.x - t.x).abs() - xs * 0x60,
            (from.y - t.y).abs() - ys * 0x60,
        );
        crate::Sim::start_side(from, t, ex, ey)
    };
    // The axes, well outside the footprint: due north is side 2,
    // east 4, south 6, west 8.
    assert_eq!(at(0, -5000), 2, "north");
    assert_eq!(at(5000, 0), 4, "east");
    assert_eq!(at(0, 5000), 6, "south");
    assert_eq!(at(-5000, 0), 8, "west");
    // The diagonals are the corners between them.
    assert_eq!(at(-5000, -5000), 1, "north-west");
    assert_eq!(at(5000, -5000), 3, "north-east");
    assert_eq!(at(5000, 5000), 5, "south-east");
    assert_eq!(at(-5000, 5000), 7, "south-west");
    // Great Lakes' own archers: far east and a little north of the
    // farm, which is the north-east corner.
    assert_eq!(at(34_392, -7_848), 3, "run19's `1/27`");
}

/// The two arms leave the same point in opposite directions, and an
/// edge is entered from the end the arm walks away from (§17.2).
///
/// Made to fail on purpose by giving both arms `arm = 0` in
/// [`crate::Sim::side_base`]: the two arms then start the same edge
/// at the same corner and walk into each other.
#[test]
fn the_two_arms_leave_the_same_edge_at_opposite_ends() {
    let t = Pos::new(10_000, 10_000);
    let (xs, ys) = (384, 384);
    let d = 0x30;
    // Side 2 is the north face. Arm 0 walks the ring anticlockwise
    // and so enters from the east end; arm 1 from the west.
    let a0 = crate::Sim::side_base(2, t, xs, ys, d, 0);
    let a1 = crate::Sim::side_base(2, t, xs, ys, d, 1);
    assert_eq!(a0, Pos::new(t.x + xs, t.y - ys - d));
    assert_eq!(a1, Pos::new(t.x - xs, t.y - ys - d));
    assert_eq!(a0.y, a1.y, "one face, one stand-off");
    // A corner's base point is the corner itself — the arc adds the
    // stand-off — and both arms share it.
    for side in [1, 3, 5, 7] {
        assert_eq!(
            crate::Sim::side_base(side, t, xs, ys, d, 0),
            crate::Sim::side_base(side, t, xs, ys, d, 1),
            "side {side} is a corner"
        );
    }
    assert_eq!(
        crate::Sim::side_base(1, t, xs, ys, d, 0),
        Pos::new(t.x - xs, t.y - ys)
    );
    assert_eq!(
        crate::Sim::side_base(5, t, xs, ys, d, 0),
        Pos::new(t.x + xs, t.y + ys)
    );
}

/// **An edge start is the face's midpoint** (item 1012,
/// `docs/COMBAT.md` §66): the start-side switch at `601e3e` puts both
/// arms on `(t.x + x_size × 0x60 + d, t.y)` for side 4
/// (`601ea0`-`601ef4`), and likewise for 2, 6 and 8; only an arm
/// stepping onto an edge from a corner enters it at an end. Great Lakes
/// 4605's `1/17`, square on the city's east face, stands at (3912,
/// 30840) in run356's block 4606, level with the centre.
///
/// Made to fail by starting an edge at [`crate::Sim::side_base`]'s
/// end: every edge assertion names the corner.
#[test]
fn an_edge_start_is_the_face_s_midpoint() {
    let t = Pos::new(10_000, 10_000);
    let (xs, ys) = (384, 384);
    let d = 0x30;
    let at = |side| crate::Sim::start_base(side, t, xs, ys, d);
    assert_eq!(at(2), Pos::new(t.x, t.y - ys - d), "north");
    assert_eq!(at(4), Pos::new(t.x + xs + d, t.y), "east");
    assert_eq!(at(6), Pos::new(t.x, t.y + ys + d), "south");
    assert_eq!(at(8), Pos::new(t.x - xs - d, t.y), "west");
    for side in [1, 3, 5, 7] {
        assert_eq!(
            at(side),
            crate::Sim::side_base(side, t, xs, ys, d, 0),
            "side {side} is a corner, and starts on it"
        );
    }
}

/// **And the walk begins there** (item 1012): an asker square on a
/// building's east face takes a spot level with the centre, as run356's
/// `1/17` does on block 4606, because both arms leave the face's
/// midpoint and the call's budget ends four candidates later. From the
/// corner end the four candidates are all near the corner.
///
/// Made to fail by starting the ring at [`crate::Sim::side_base`]'s
/// end in [`crate::Sim::find_attack_pos`]: the spot is 504 south.
#[test]
fn a_ring_started_on_an_edge_stands_level_with_the_target() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 70,
        combat: Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let t = Pos::new(20 * 0x300, 20 * 0x300);
    let city = sim.add_building(0, t, 0);
    sim.buildings[city].hits = 1200;
    sim.buildings[city].health = 1200;
    sim.buildings[city].combat = Some(Profile {
        x_size: 7,
        y_size: 7,
        ..Profile::default()
    });
    let mut u = crate::Unit::new(1, 0, Pos::new(t.x + 0x1800, t.y), 70);
    u.ty = Some(ty);
    u.on_map = true;
    let me = sim.add_unit(u);
    let from = sim.units[me].pos;
    let p = sim
        .find_attack_pos(
            me,
            Obj::Building(city),
            from,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT,
        )
        .expect("a spot on the ring");
    assert!(p.x > t.x, "on the east side: {p:?}");
    assert!(
        (p.y - t.y).abs() <= 0x60,
        "the spot is {} from level with the centre: {p:?}",
        p.y - t.y
    );
}

/// **An asker inside its own dead zone walks the ring from a point ahead of
/// it** (item 5591, `docs/COMBAT.md` §17.11): row 2027's Helicopter `5/1278`
/// on 7,555, over the edge of building 2061's footprint (`attack_dist` 0,
/// `min_range` 1). `601694`-`6016ab` moves the approach point `(1 + 1) ×
/// 0xc0 − 0` along the asker's **own heading** (`+0x50`) before the ring
/// measures from it. The heading here is due east, so the point is 384 east
/// and the ring starts on the footprint's east face; measured from the asker
/// itself it starts on the south one.
///
/// Fails without the projection, with the heading's opposite, and with the
/// bearing off the target in its place.
#[test]
fn an_asker_inside_its_dead_zone_walks_the_ring_from_a_point_ahead_of_it() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 70,
        combat: Profile {
            attack: 15,
            min_range: 1,
            max_range: 7,
            uber_size: 1,
            combat_role: true,
            domain: Domain::Air,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    sim.tables.unit_types[ty].cols.unit_flags |= crate::ai::ai_load::uflags::FLAG_HELICOPTER;
    let t = Pos::new(20 * 0x300, 20 * 0x300);
    let city = sim.add_building(0, t, 0);
    sim.buildings[city].hits = 1200;
    sim.buildings[city].health = 1200;
    sim.buildings[city].combat = Some(Profile {
        x_size: 7,
        y_size: 7,
        ..Profile::default()
    });
    // Inside the footprint (672 each way), nearer the south face.
    let mut u = crate::Unit::new(1, 0, Pos::new(t.x + 480, t.y + 600), 70);
    u.ty = Some(ty);
    u.on_map = true;
    let me = sim.add_unit(u);
    let from = sim.units[me].pos;
    assert_eq!(sim.attack_dist(Obj::Unit(me), Obj::Building(city)), 0);
    let mut ask = |heading: Angle| {
        sim.units[me].movement.heading = heading;
        sim.find_attack_pos(
            me,
            Obj::Building(city),
            from,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT,
        )
        .expect("a spot on the ring")
    };
    let stand = 0xc0 + 0x90;
    let east = ask(Angle(0x4000_0000));
    assert!(
        (east.x - (t.x + 672 + stand)).abs() <= 0x30,
        "the east face: {east:?}"
    );
    let south = ask(Angle(i32::MIN));
    assert!(
        (south.y - (t.y + 672 + stand)).abs() <= 0x30,
        "the south face: {south:?}"
    );
}

/// **A group sent at a building at its ceiling finds its leader in range**
/// (item 4803, `docs/RECGAME.md` §7.1): `Group::action_attack@00712490`
/// asks the leader `is_in_range@006486b0` from its own point before any
/// `find_attack_pos`, and that head tests the slot, never the health. The
/// 2017 sample's person sends twenty captains at the city `0/2008`
/// on 15952 with its health 0; the leader `3/107`, a melee type at distance
/// 0, is in range in theirs and the frame spends no ring draw. With the
/// health term the leader walked the ring for four.
#[test]
fn a_group_at_a_building_at_its_ceiling_takes_no_ring_draw() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    sim.trace.trace_phases = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 70,
        combat: Profile {
            attack: 15,
            max_range: 0,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let t = Pos::new(20 * 0x300, 20 * 0x300);
    let b = sim.add_building(0, t, 0);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 0;
    sim.buildings[b].combat = Some(Profile {
        x_size: 7,
        y_size: 7,
        ..Profile::default()
    });
    let target = Obj::Building(b);
    let put = |sim: &mut crate::Sim, index: i16, at: Pos| {
        let mut u = crate::Unit::new(1, index, at, 70);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    // The last point due east a melee type still reaches the face from,
    // measured with a twin parked far off.
    let twin = put(&mut sim, 0, Pos::new(0x600, 0x600));
    let at = (0..0x100)
        .map(|k| Pos::new(t.x + k * 24, t.y))
        .filter(|&p| sim.attack_dist_from(Obj::Unit(twin), p, target) <= 0x66)
        .last()
        .expect("a point in reach of the face");
    let me = put(&mut sim, 1, at);
    assert!(
        !sim.is_in_range(Obj::Unit(me), target),
        "the health term refuses it"
    );
    assert!(
        sim.is_in_range_struck(Obj::Unit(me), target),
        "the slot keeps it"
    );
    let group_draws = |sim: &crate::Sim| {
        sim.trace
            .phase_marks
            .iter()
            .filter(|(s, _)| s == crate::combat::fight::SITE_ATTACK_POS_GROUP)
            .count()
    };
    // What the leader would spend if it asked for a spot: the ring draws.
    let mut asked = sim.clone();
    let _ = asked.find_attack_pos(me, target, at, crate::combat::fight::SITE_ATTACK_POS_GROUP);
    assert!(group_draws(&asked) > 0, "the ring draws from the face");
    let g = crate::groups::group::Group {
        who: 1,
        army: None,
        pushed: None,
        scratch: None,
        list: vec![me],
    };
    sim.group_action_attack(&g, target, true, crate::orders::QueuePos::New, 0);
    assert_eq!(group_draws(&sim), 0, "the leader is in range: no ring draw");
}

/// **The asker cannot ride while it searches** (§17.7, item 2845): a
/// land unit carrying `unit_masks & 0x800000` may stand on water as
/// far as `invalid_loc` is concerned, but `find_attack_pos` clears the
/// bit for the call (`601505`) and OR-s it back on every exit. So the
/// ring refuses the water face it would otherwise stand on, and the
/// bit is still set afterwards. The peace pair's Rocket Artillery
/// `1/63` refuses four water candidates of its bombard ring on 6808
/// (run882's packet, `invalid_loc` answering 2 at `607f28`).
///
/// Made to fail on purpose by keeping the bit through the call: the
/// spot is then on the water east of the target.
#[test]
fn an_asker_s_auto_transport_is_held_clear_while_it_searches() {
    use crate::combat::Profile;
    use crate::world::{World, tile};
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 70,
        combat: Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let t = Pos::new(20 * 0x300, 20 * 0x300);
    let city = sim.add_building(0, t, 0);
    sim.buildings[city].hits = 1200;
    sim.buildings[city].health = 1200;
    sim.buildings[city].combat = Some(Profile {
        x_size: 7,
        y_size: 7,
        ..Profile::default()
    });
    // Everything east of the footprint's face is open sea.
    let face = t.tile().x + 4;
    for y in 0..sim.world.height() * 4 {
        for x in face..sim.world.width() * 4 {
            sim.world
                .set_tile_field(Pos::new(x, y), tile::SURFACE, tile::SURFACE_OCEAN);
        }
    }
    let mut u = crate::Unit::new(1, 0, Pos::new(t.x + 0x1800, t.y), 70);
    u.ty = Some(ty);
    u.on_map = true;
    u.auto_transport = true;
    let me = sim.add_unit(u);
    let from = Pos::new(t.x + 0x900, t.y);
    let p = sim
        .find_attack_pos(
            me,
            Obj::Building(city),
            from,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT,
        )
        .expect("a spot on the ring");
    assert_ne!(
        sim.world.tile_mask(p.tile()) & tile::SURFACE,
        tile::SURFACE_OCEAN,
        "the ring stands on land while the bit is held clear: {p:?}"
    );
    assert!(
        sim.units[me].auto_transport,
        "the bit is OR-ed back on the way out"
    );
}

/// **The golden record's own melee chase** (§19): chapter one's
/// `0/6`, ordered onto `1/6` at the end of frame 616, asks where to
/// stand on 617 and the original's dump answers `(1080, 8280)` —
/// `orders_x`/`orders_y` at block 618, with the five-node path stack
/// beneath it.
///
/// Every number here is the golden dump's: the six positions at block
/// 617, and the three `orders_x`/`orders_y` that decide the ring's
/// rejections — `0/7` seated on its own point, `1/7` walking to
/// `(1320, 7800)` and `1/8` to `(1176, 8088)`, all three from the
/// original's own block 617 (`docs/RUNS.md` run101–run105).
///
/// **It is the rejections that make the answer, not the distance.**
/// `(1080, 8280)` is the *farthest* of the ring's four corners from
/// the asker; six nearer candidates beat it on `vector_dist` and every
/// one of them is inside two unit cells of an ordered destination.
/// Made to fail on purpose by seating `1/7` and `1/8` on their own
/// points instead of their ordered ones — the call then answers
/// `(1080, 7992)`, two rows up the same column.
#[test]
fn chapter_one_s_melee_chase_stands_where_the_golden_dump_puts_it() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    // HOPLITES as the data loads it: `BLOCK_RADIUS 1` (so `+0x248` is
    // 1 and the ring's step is 3), melee, and in its own lineage.
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 120,
        combat: Profile {
            attack: 15,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            hoplites: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut crate::Sim, who: crate::Player, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 120);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    // Block 617's `x_internal`/`y_internal`, in the dump's own order.
    let a6 = put(&mut sim, 0, Pos::new(888, 7800));
    let a7 = put(&mut sim, 0, Pos::new(1032, 7800));
    let a8 = put(&mut sim, 0, Pos::new(936, 7944));
    let b6 = put(&mut sim, 1, Pos::new(1368, 7992));
    let b7 = put(&mut sim, 1, Pos::new(1491, 7973));
    let b8 = put(&mut sim, 1, Pos::new(1388, 8131));
    // And block 617's `orders_x`/`orders_y`.
    sim.units[a6].orders_pos = Pos::new(888, 7800);
    sim.units[a7].orders_pos = Pos::new(1032, 7800);
    sim.units[a8].orders_pos = Pos::new(936, 7944);
    sim.units[b6].orders_pos = Pos::new(1368, 7992);
    sim.units[b7].orders_pos = Pos::new(1320, 7800);
    sim.units[b8].orders_pos = Pos::new(1176, 8088);
    let from = sim.units[a6].pos;
    assert_eq!(
        sim.find_attack_pos(
            a6,
            Obj::Unit(b6),
            from,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT
        ),
        Some(Pos::new(1080, 8280)),
        "the golden dump's own `orders_x`/`orders_y` for `0/6` at block 618"
    );
}

/// **The golden record's own *ranged* chase** (§32.2): chapter two's
/// slinger `0/9`, ordered onto the hoplite `1/8` at the end of frame
/// 621, asks where to stand and run112's dump answers
/// `(1608, 8184)` — `orders_x`/`orders_y` at block 622, with a
/// six-node path stack beneath it.
///
/// Every number is the dump's: `0/9` at `(888, 8376)` and `1/8` at
/// `(2472, 7944)` are block 622's `x_internal`/`y_internal`, and the
/// answer is that block's `MOVEORDER x`/`y`. The target carries no
/// order at all there (`STACK<TYPE> length 0`), which is what keeps
/// the call off the flanking branch (`Sim::chase_lead`).
///
/// The whole chain is pinned by one point: `stand` is 1008, the band
/// is `[912, 1104]` by `0x60`, the bearing is `find_angle(from −
/// target)` and the first candidate of the **inner** ring is the
/// answer.
///
/// Made to fail on purpose by sweeping from `spot` instead of
/// `spot − 0xc0` — one ring out on the same bearing, and the call
/// then answers `(1416, 8232)`.
#[test]
fn chapter_two_s_ranged_chase_stands_where_the_golden_dump_puts_it() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let mut kind = |max_range: i32, hits: i32| {
        sim.add_unit_type(crate::UnitType {
            hits,
            combat: Profile {
                attack: 15,
                max_range,
                uber_size: 1,
                block_radius: 48,
                big_radius: 48,
                combat_role: true,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let slinger = kind(6, 85);
    let hoplite = kind(0, 120);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos, hits: i32| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, hits);
        u.ty = Some(ty);
        u.on_map = true;
        let h = sim.add_unit(u);
        sim.units[h].orders_pos = p;
        h
    };
    let a9 = put(&mut sim, 0, slinger, Pos::new(888, 8376), 85);
    let b8 = put(&mut sim, 1, hoplite, Pos::new(2472, 7944), 120);
    // The stand-off the band is built on, stated so a change to §17.3
    // fails here rather than silently moving the ring.
    assert_eq!(
        sim.attack_dist(Obj::Unit(a9), Obj::Unit(b8)),
        1468,
        "block 622's own geometry"
    );
    let from = sim.units[a9].pos;
    assert_eq!(
        sim.find_attack_pos(
            a9,
            Obj::Unit(b8),
            from,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT
        ),
        Some(Pos::new(1608, 8184)),
        "run112's own `orders_x`/`orders_y` for `0/9` at block 622"
    );
    // **The far arm takes the same road and a wider stand-off.** Past
    // `(range + 8) × 0xc0` the answer is unconditional — no `is_in_
    // range` test — so a chaser this far out still gets a ring point
    // and not the target's seat, which is what the whole of §32.2
    // exists to stop.
    let far = put(&mut sim, 0, slinger, Pos::new(888, 16_000), 85);
    let p = sim
        .find_attack_pos(
            far,
            Obj::Unit(b8),
            sim.units[far].pos,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT,
        )
        .expect("the far arm sweeps rather than falling through");
    assert_ne!(
        p, sim.units[b8].pos,
        "a chaser must never be sent to the target's own seat"
    );
    assert!(
        !sim.is_in_range_at(Obj::Unit(far), p, Obj::Unit(b8)),
        "the far arm's spot is accepted without the range test (`local_2c`)"
    );
}

/// The ring itself, read back as the seventeen quarter-tile centres
/// `find_open_slots` walks — the south-west corner first, then north
/// up the west side, east along the north, south down the east and
/// west along the south, closing on the corner it started from.
///
/// Made to fail on purpose by walking the ring the other way round —
/// the wrap is not symmetric, and the reversed table answers thirteen
/// slots along the south, east and north sides and never the west.
#[test]
fn the_open_slot_ring_walks_four_sides_and_closes() {
    use crate::combat::Profile;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 120,
        combat: Profile {
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            hoplites: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut crate::Sim, who: crate::Player, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 120);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    // The asker stands far away so nothing it carries rejects a slot.
    let asker = put(&mut sim, 0, Pos::new(20_000, 20_000));
    let target = put(&mut sim, 1, Pos::new(1368, 7992));
    sim.units[asker].orders_pos = sim.units[asker].pos;
    sim.units[target].orders_pos = sim.units[target].pos;
    let got = sim.find_open_slots(asker, target);
    let cell = |x: i32, y: i32| Pos::new(x * 0x30 + 0x18, y * 0x30 + 0x18);
    // `1/6` sits in unit cell (28, 166); `r` is 1 + 1 + 4 and the step
    // is 2 × 1 + 1.
    let want: Vec<Pos> = [
        (22, 172),
        (22, 169),
        (22, 166),
        (22, 163),
        (22, 160),
        (25, 160),
        (28, 160),
        (31, 160),
        (34, 160),
        (34, 163),
        (34, 166),
        (34, 169),
        (34, 172),
        (31, 172),
        (28, 172),
        (25, 172),
        (22, 172),
    ]
    .iter()
    .map(|&(x, y)| cell(x, y))
    .collect();
    assert_eq!(got, want, "the ring, corner to corner and back");
}

/// `wrap_side` closes the ring both ways — arm 0 only decrements and
/// arm 1 only increments, so each needs one of them.
#[test]
fn the_ring_closes_both_ways() {
    assert_eq!(wrap_side(0), 8);
    assert_eq!(wrap_side(9), 1);
    for s in 1..=8 {
        assert_eq!(wrap_side(s), s);
    }
}

/// **The unit tail's `return 0`** (item 3520, `602b9f`–`602c1e`):
/// once the sweep has found nothing for a unit target, the call
/// refuses unless the asker's attack is mandatory and the target stands
/// `melee_far` or more off. run1166's packet takes `601604`'s 0 for the
/// Cruiser `1/25`'s non-mandatory attack on the fleeing citizen `0/5`.
#[test]
fn a_unit_target_with_no_spot_is_refused_unless_the_attack_is_mandatory_and_far() {
    use crate::combat::Profile;
    use crate::orders::QueuePos;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 85,
        combat: Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut crate::Sim, who: crate::Player, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 85);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    let me = put(&mut sim, 0, Pos::new(888, 8376));
    let near = put(&mut sim, 1, Pos::new(2472, 7944));
    let far = put(&mut sim, 1, Pos::new(4800, 8376));
    // `melee_far(6)` is 1920: `near` stands 1642 off, `far` 3912.
    for (t, mandatory, refused) in [
        (near, false, true),
        (far, false, true),
        (near, true, true),
        (far, true, false),
    ] {
        sim.units[me].orders.clear();
        sim.add_attack_order(me, Obj::Unit(t), QueuePos::New, mandatory, false);
        sim.units[me].combat.mandatory = mandatory;
        assert_eq!(
            sim.attack_pos_refused(me, Obj::Unit(t)),
            refused,
            "target {t}, mandatory {mandatory}"
        );
    }

    // The last order is mandatory and far. Flood the target cell and
    // every search ring around it. The retry must still search as a
    // land unit even after find_attack_pos restores auto-transport.
    let t = sim.units[far].pos.tile();
    for y in t.y - 6..=t.y + 6 {
        for x in t.x - 6..=t.x + 6 {
            sim.world
                .set_tile_field(Pos::new(x, y), tile::SURFACE, tile::SURFACE_OCEAN);
        }
    }
    sim.units[me].auto_transport = true;
    assert!(sim.attack_pos_refused(me, Obj::Unit(far)));
    assert!(sim.units[me].auto_transport);
}

/// **A building whose ring holds no spot is refused unless the attack
/// is mandatory and far** (`Unit::find_attack_pos@00601280`, `6027af`
/// into `602ba2`, the unit tail's block; item 4815, `docs/COMBAT.md`
/// §17.9). A land archer against a building whose whole ring is open
/// sea: the walk finds no clear candidate and makes no draw. A plain
/// attack is refused (`602be5`), a mandatory one inside [`melee_far`]
/// too (`602c1e`); a mandatory one from further off is not, and takes
/// the tail's spot: the tail's own sweep finds nothing on the sea, so the
/// target's cell with the asker's offset (`602c89`, item 4876). Row 48's
/// Phalanx `2/219` on 10437 (run1854's packet) is the case: it dropped
/// its captain's Capital where ours walked at it. With the building's own
/// tile flooded too, the land asker's snapped spot is ocean and the
/// mandatory far attack is refused as well (`602d23`–`602d59`).
///
/// Made to fail first with the building arm reading the guard alone:
/// the plain attack was not refused.
#[test]
fn a_building_whose_ring_holds_no_spot_is_refused_unless_mandatory_and_far() {
    use crate::combat::Profile;
    use crate::orders::QueuePos;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 85,
        combat: Profile {
            attack: 15,
            max_range: 6,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let t = Pos::new(20 * 0x300, 20 * 0x300);
    let b = sim.add_building(1, t, 0);
    sim.buildings[b].hits = 1200;
    sim.buildings[b].health = 1200;
    sim.buildings[b].combat = Some(Profile {
        x_size: 3,
        y_size: 3,
        ..Profile::default()
    });
    let c = t.tile();
    for y in c.y - 16..=c.y + 16 {
        for x in c.x - 16..=c.x + 16 {
            if (x, y) != (c.x, c.y) {
                sim.world
                    .set_tile_field(Pos::new(x, y), tile::SURFACE, tile::SURFACE_OCEAN);
            }
        }
    }
    let put = |sim: &mut crate::Sim, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(0, index, p, 85);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    // `melee_far(6)` is 1920: one asker 1800 off, one 4000.
    let near = put(&mut sim, Pos::new(t.x + 1800, t.y));
    let far = put(&mut sim, Pos::new(t.x + 4000, t.y));
    for (me, mandatory, refused) in [
        (near, false, true),
        (far, false, true),
        (near, true, true),
        (far, true, false),
    ] {
        sim.units[me].orders.clear();
        sim.add_attack_order(me, Obj::Building(b), QueuePos::New, mandatory, false);
        sim.units[me].combat.mandatory = mandatory;
        let seed = sim.rng.seed;
        let here = sim.units[me].pos;
        let spot = sim.find_attack_pos(
            me,
            Obj::Building(b),
            here,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT,
        );
        assert_eq!(sim.rng.seed, seed, "asker {me}: no candidate, no draw");
        if refused {
            assert_eq!(spot, None, "asker {me}: the ring holds no spot");
            assert!(
                sim.attack_pos_refused(me, Obj::Building(b)),
                "asker {me}, mandatory {mandatory}"
            );
        } else {
            // 4000 off: the asker's offset in its cell is 4000 % 768 = 160.
            assert_eq!(
                spot,
                Some(Pos::new(t.x + 160, t.y)),
                "asker {me}: the tail's snapped cell"
            );
        }
    }
    sim.world
        .set_tile_field(c, tile::SURFACE, tile::SURFACE_OCEAN);
    let here = sim.units[far].pos;
    assert_eq!(
        sim.find_attack_pos(
            far,
            Obj::Building(b),
            here,
            crate::combat::fight::SITE_ATTACK_POS_FIGHT
        ),
        None,
        "the snapped cell is ocean"
    );
    assert!(sim.attack_pos_refused(far, Obj::Building(b)));
}

/// **A land asker on an `ATTACK` sweeps only its own region against a
/// sea target** (`Unit::find_attack_pos@00601280:123`–`:143`, `local_3c`;
/// `find_nearby_spot@0061de70:125`–`:141`; item 4741, `docs/COMBAT.md`
/// §17.8). Two regions meet at cell column 30 (x 23,040). An archer in
/// the west one attacking a ship well inside the east one finds no spot
/// at all — the ring lies wholly across the line — where the same ship
/// asked for by a land target's attacker, or by an asker with no
/// `ATTACK` at its head, is answered. A ship by the line is answered on
/// the asker's own side. Row 53's Archers `2/68` on 3935 are the case
/// (run1847: `diff::held_out`'s
/// `row_53_s_archers_drop_the_dromon_off_their_shore_on_run1847_s_ranges`).
#[test]
fn a_land_asker_sweeps_only_its_own_region_for_a_sea_target() {
    use crate::combat::Profile;
    use crate::orders::{AttackOrder, Body, Order};
    use crate::territory::attrition::Domain;
    use crate::world::{Cell, Terrain, World};
    let mut world = World::new(60, 60);
    let west = world.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(29, 59));
    let east = world.fill_region(Terrain::Land, Cell::new(30, 0), Cell::new(59, 59));
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, world, 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let kind = |sim: &mut crate::Sim, domain: Domain| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 10,
                uber_size: 1,
                block_radius: 48,
                big_radius: 48,
                combat_role: true,
                domain,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let archer = kind(&mut sim, Domain::Land);
    let dromon = kind(&mut sim, Domain::Sea);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    let a = put(&mut sim, 0, archer, Pos::new(21_000, 20_000));
    let far_ship = put(&mut sim, 1, dromon, Pos::new(25_000, 20_000));
    let near_ship = put(&mut sim, 1, dromon, Pos::new(23_400, 20_000));
    let far_soldier = put(&mut sim, 1, archer, Pos::new(25_000, 20_200));
    let attack = |sim: &mut crate::Sim, t: usize| {
        let target = (sim.units[t].index, sim.units[t].owner, 0);
        sim.units[a].orders.clear();
        sim.units[a].orders.push_back(Order {
            flags: 0,
            body: Body::Attack(AttackOrder {
                target: Some(target),
                mandatory: false,
                defensive: false,
                def: None,
                in_range: false,
                ever_in_range: false,
                new_ord: true,
                cleared_uid: None,
            }),
        });
    };
    let from = sim.units[a].pos;
    let region_at = |sim: &crate::Sim, p: Pos| sim.world.tregion_alt(p.tile());
    assert_eq!(region_at(&sim, from), Some(west));
    // The ship deep in the east: the asker's region is handed down, and
    // nothing on the ring is in it.
    attack(&mut sim, far_ship);
    assert_eq!(sim.attack_pos_region(a, Obj::Unit(far_ship)), Some(west));
    assert_eq!(
        sim.chase_spot(a, Obj::Unit(far_ship), from, 1000, true, false),
        None,
        "no spot across the line for a land asker's sea target"
    );
    // The ship by the line: the ring's west arc is the asker's.
    attack(&mut sim, near_ship);
    let p = sim
        .chase_spot(a, Obj::Unit(near_ship), from, 1000, true, false)
        .expect("a spot on the asker's side");
    assert_eq!(
        region_at(&sim, p),
        Some(west),
        "{p:?} is on the asker's side"
    );
    // A land target: no region, the east ring answers.
    attack(&mut sim, far_soldier);
    assert_eq!(sim.attack_pos_region(a, Obj::Unit(far_soldier)), None);
    let p = sim
        .chase_spot(a, Obj::Unit(far_soldier), from, 1000, true, false)
        .expect("a land target's ring is open");
    assert_eq!(region_at(&sim, p), Some(east));
    // No `ATTACK` at the head: no region, the far ship's ring answers.
    sim.units[a].orders.clear();
    assert_eq!(sim.attack_pos_region(a, Obj::Unit(far_ship)), None);
    assert!(
        sim.chase_spot(a, Obj::Unit(far_ship), from, 1000, true, false)
            .is_some(),
        "an asker with no attack order sweeps every region"
    );
}

/// **A boat asks for its first passenger** (`Unit::find_attack_pos@
/// 00601280:63`–`:69`; item 4872, `docs/COMBAT.md` §17.10): a sea asker
/// carrying a passenger answers the passenger's spot and refusal, with
/// the caller's `from`. Row 88's Transport Barge `1/237` (TI 320, sea)
/// chasing the Citizen `2/251` (TI 50, land) on 7235 is the diff: theirs'
/// `check_target_path` pushes the passenger's (21336, 9672) and plans it.
///
/// Three arms: the sea boat with a rider takes the rider's answer; the
/// same boat empty takes its own; a land carrier with the same rider
/// takes its own. Made to fail on purpose by answering `None` from
/// [`crate::Sim::attack_pos_delegate`] (the first arm asks the boat's
/// own sweep) and by dropping its domain gate (the third arm takes the
/// rider's).
#[test]
fn a_boat_asks_for_its_first_passenger_s_spot() {
    use crate::combat::Profile;
    use crate::territory::attrition::Domain;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let mut kind = |max_range: i32, big_radius: i32, domain: Domain| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 15,
                max_range,
                uber_size: 1,
                block_radius: big_radius,
                big_radius,
                combat_role: true,
                domain,
                ..Profile::default()
            },
            kind: crate::territory::attrition::UnitKind {
                domain,
                ..Default::default()
            },
            ..crate::UnitType::default()
        })
    };
    let slinger = kind(6, 48, Domain::Land);
    let hoplite = kind(0, 48, Domain::Land);
    let barge = kind(1, 192, Domain::Sea);
    let wagon = kind(1, 192, Domain::Land);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.kind = sim.tables.unit_types[ty].kind;
        let h = sim.add_unit(u);
        sim.units[h].orders_pos = p;
        h
    };
    let foe = put(&mut sim, 1, hoplite, Pos::new(2472, 7944));
    let at = Pos::new(888, 16_000);
    let boat = put(&mut sim, 0, barge, at);
    let rider = put(&mut sim, 0, slinger, at);
    sim.units[rider].on_map = false;
    sim.units[rider].inside_unit = Some(boat);
    let ask = |s: &mut crate::Sim, u: usize| {
        s.find_attack_pos(
            u,
            Obj::Unit(foe),
            at,
            crate::combat::fight::SITE_ATTACK_POS_REVIEW,
        )
    };
    let theirs = ask(&mut sim.clone(), rider).expect("the rider's far sweep finds a spot");
    assert_eq!(
        ask(&mut sim.clone(), boat),
        Some(theirs),
        "the boat answers its passenger's spot"
    );
    assert_eq!(
        sim.clone().attack_pos_refused(boat, Obj::Unit(foe)),
        sim.clone().attack_pos_refused(rider, Obj::Unit(foe)),
        "and its passenger's refusal"
    );
    let mut empty = sim.clone();
    empty.units[rider].inside_unit = None;
    assert_ne!(
        ask(&mut empty, boat),
        Some(theirs),
        "an empty boat asks its own sweep"
    );
    let mut cart = sim.clone();
    cart.units[boat].ty = Some(wagon);
    cart.units[boat].kind = cart.tables.unit_types[wagon].kind;
    assert_ne!(
        ask(&mut cart, boat),
        Some(theirs),
        "a land carrier asks its own sweep"
    );
}

/// **The mandatory-far fallback's domain tail, for every pair** (`Unit::
/// find_attack_pos@00601280`, `602d7e`–`602dc2`; item 4876, the ledger's
/// A-2): a mandatory `ATTACK` at least [`melee_far`] off runs the tail's
/// sweep for any asker, and then a **sea** asker returns 0, a **land**
/// asker against a **sea** target returns 0, and the rest return 1.
/// run1166's packet is the case under the emulator: the Cruiser `1/25`
/// (TI 329, sea), its attack poked mandatory, against the citizens `0/10`
/// and `0/0` returns 0 at `601611` after `602d8a` reads sea.
///
/// Made to fail first on the base, which ran the tail for land on land
/// alone and answered every other pair by the distance gate: the sea
/// asker and the land asker on the ship were not refused.
#[test]
fn a_mandatory_far_attack_is_refused_for_a_sea_asker_and_a_land_asker_on_a_ship() {
    use crate::combat::Profile;
    use crate::orders::QueuePos;
    use crate::territory::attrition::Domain;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let kind = |sim: &mut crate::Sim, domain: Domain| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 10,
                max_range: 6,
                uber_size: 1,
                block_radius: 48,
                big_radius: 48,
                circle_radius: 1,
                combat_role: true,
                domain,
                ..Profile::default()
            },
            ..crate::UnitType::default()
        })
    };
    let land = kind(&mut sim, Domain::Land);
    let sea = kind(&mut sim, Domain::Sea);
    let air = kind(&mut sim, Domain::Air);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    // `melee_far(6)` is 1920; every target stands 6000 off its asker.
    let soldier = put(&mut sim, 1, land, Pos::new(30_000, 20_000));
    let ship = put(&mut sim, 1, sea, Pos::new(30_000, 30_000));
    let cruiser = put(&mut sim, 0, sea, Pos::new(24_000, 20_000));
    let archer = put(&mut sim, 0, land, Pos::new(24_000, 30_000));
    let plane = put(&mut sim, 0, air, Pos::new(36_000, 20_000));
    let footman = put(&mut sim, 0, land, Pos::new(36_000, 30_000));
    for (me, t, mandatory, refused) in [
        (cruiser, soldier, true, true),
        (archer, ship, true, true),
        (plane, soldier, true, false),
        (footman, soldier, true, false),
        (cruiser, soldier, false, true),
        (plane, soldier, false, true),
    ] {
        sim.units[me].orders.clear();
        sim.add_attack_order(me, Obj::Unit(t), QueuePos::New, mandatory, false);
        assert_eq!(
            sim.attack_pos_refused(me, Obj::Unit(t)),
            refused,
            "asker {me}, target {t}, mandatory {mandatory}"
        );
    }
}

/// **The melee no-slot arm's two exits** (`Unit::find_attack_pos@
/// 00601280`, `601833`–`601938`; item 4876, the ledger's A-2): a melee
/// asker against a still unit with no open slot —
///
/// - mandatory and at least [`melee_far`] off, takes the target's cell
///   and returns 1 through `601907`, which jumps past the `0x800000`
///   restore: the asker's `auto_transport` stays **cleared**;
/// - mandatory and nearer, clears the current `ATTACK`'s `mandatory`
///   byte at `601930` and returns 0, the bit restored.
///
/// run1166's packet is the case under the emulator, the Cruiser `1/25`
/// with its type's `0x400` cleared and `find_melee_pos` answering 0:
/// `unit_masks` `0x85100c` → `0x5100c` against `0/0` past `melee_far`,
/// and the mandatory byte 1 → 0 with `melee_far` stretched past it.
///
/// Made to fail first on the base: the bit was OR-ed back on the first,
/// and the byte stood on the second.
#[test]
fn a_melee_asker_with_no_slot_keeps_its_bit_cleared_far_and_drops_mandatory_near() {
    use crate::combat::Profile;
    use crate::orders::{Body, QueuePos};
    use crate::world::{World, tile};
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 10,
            uber_size: 1,
            block_radius: 48,
            big_radius: 48,
            combat_role: true,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut crate::Sim, who: crate::Player, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    let t_at = Pos::new(20 * 0x300 + 0x60, 20 * 0x300 + 0x60);
    let t = put(&mut sim, 1, t_at);
    // Open sea round the target's own tile: no slot is open while the
    // asker's `auto_transport` is held clear.
    let c = t_at.tile();
    for y in c.y - 4..=c.y + 4 {
        for x in c.x - 4..=c.x + 4 {
            if (x, y) != (c.x, c.y) {
                sim.world
                    .set_tile_field(Pos::new(x, y), tile::SURFACE, tile::SURFACE_OCEAN);
            }
        }
    }
    // `melee_far(0)` is 0x600 = 1536, and so is `(0 + 8) × 0xc0`: one
    // asker 1600 off (far), one 1400 off (near).
    let far = put(&mut sim, 0, Pos::new(t_at.x + 1600, t_at.y));
    let near = put(&mut sim, 0, Pos::new(t_at.x + 1400, t_at.y));
    for me in [far, near] {
        sim.add_attack_order(me, Obj::Unit(t), QueuePos::New, true, false);
        assert!(sim.find_open_slots(me, t).is_empty(), "asker {me}: no slot");
        sim.units[me].auto_transport = true;
    }
    let site = crate::combat::fight::SITE_ATTACK_POS_FIGHT;
    let mandatory = |sim: &crate::Sim, me: usize| match sim.current_order(me).map(|o| &o.body) {
        Some(Body::Attack(a)) => a.mandatory,
        _ => panic!("asker {me}: no attack at the head"),
    };

    let here = sim.units[far].pos;
    let spot = sim.find_attack_pos(far, Obj::Unit(t), here, site);
    // The target's cell with the asker's offset: (0x3c60 + 1600) % 768
    // is 160, and its y offset is the target's own 0x60.
    assert_eq!(
        spot,
        Some(Pos::new(20 * 0x300 + 160, 20 * 0x300 + 0x60)),
        "far: the target's cell"
    );
    assert!(
        !sim.units[far].auto_transport,
        "far: 601907 leaves the bit cleared"
    );
    assert!(mandatory(&sim, far), "far: the order keeps its mandatory");

    let here = sim.units[near].pos;
    assert_eq!(sim.find_attack_pos(near, Obj::Unit(t), here, site), None);
    assert!(
        !mandatory(&sim, near),
        "near: 601930 clears the order's byte"
    );
    assert!(!sim.units[near].combat.mandatory, "near: and the mirror");
    assert!(sim.units[near].auto_transport, "near: the bit restored");
    assert!(sim.attack_pos_refused(near, Obj::Unit(t)));
}

/// **Melee is `role & 0x400`, not `max_range == 0`** (`Unit::
/// find_attack_pos@00601280`, `601628`–`601635`; item 4876, the ledger's
/// A-2, parked 4791a): an armed civilian whose role word has no ranged
/// bit takes the melee arm whatever its reach, and against a still unit
/// the whole call is `find_melee_pos`. run1166's packet is the case
/// under the emulator: `0/0` (TI 75, `max_range` 7, role `0x40110`)
/// against the still citizen `0/4` enters `find_melee_pos` and returns 1
/// at the slot (7272, 8856).
///
/// Made to fail first on the base, which read `max_range != 0` as ranged
/// and swept a stand-off ring: the spot was not the melee slot.
#[test]
fn an_armed_civilian_with_no_ranged_bit_takes_the_melee_slot() {
    use crate::ai::ai_load::UnitCols;
    use crate::combat::Profile;
    use crate::orders::QueuePos;
    use crate::world::World;
    let mut sim = crate::Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let kind = |sim: &mut crate::Sim, role: u32| {
        sim.add_unit_type(crate::UnitType {
            hits: 100,
            combat: Profile {
                attack: 10,
                max_range: 7,
                uber_size: 1,
                block_radius: 48,
                big_radius: 48,
                combat_role: true,
                ..Profile::default()
            },
            cols: UnitCols {
                role,
                ..UnitCols::default()
            },
            ..crate::UnitType::default()
        })
    };
    let civilian = kind(&mut sim, 0x40110);
    let ranged = kind(&mut sim, 0x40510);
    let put = |sim: &mut crate::Sim, who: crate::Player, ty: usize, p: Pos| {
        let index = i16::try_from(sim.units.len()).unwrap();
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        sim.add_unit(u)
    };
    let t = put(&mut sim, 1, civilian, Pos::new(20_000, 20_000));
    let site = crate::combat::fight::SITE_ATTACK_POS_FIGHT;
    // `from` past the reach, so the first return does not answer.
    let from = Pos::new(26_000, 20_000);
    for (ty, melee) in [(civilian, true), (ranged, false)] {
        let me = put(&mut sim, 0, ty, Pos::new(20_864, 20_000));
        sim.add_attack_order(me, Obj::Unit(t), QueuePos::New, false, false);
        let here = sim.units[me].pos;
        let slot = sim.find_melee_pos(me, t, here).expect("an open slot");
        let spot = sim.find_attack_pos(me, Obj::Unit(t), from, site);
        assert_eq!(
            spot == Some(slot),
            melee,
            "type {ty}: {spot:?} against the slot {slot:?}"
        );
        sim.units[me].on_map = false;
        sim.units[me].pos = Pos::new(1_000, 1_000);
    }
}
