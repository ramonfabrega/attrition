use super::*;
use crate::ai::ai_load::role;
use crate::combat;
use crate::{Unit, UnitType};

/// A two-player world with an AI leader 1 at war with the human 0.
fn sim() -> Sim {
    let mut s = Sim::new(
        crate::core::tuning::Tuning::RON,
        crate::world::World::new(60, 60),
        2,
    );
    s.cities.nation[0].human = true;
    s.cities.nation[1].human = false;
    s.leaders.at_war[0][1] = true;
    s.leaders.at_war[1][0] = true;
    s
}

/// Every hand-built combatant carries `role::ROLE_MILITARY`, which is what
/// `UnitTypeData::get_stance_type` keys on — for a type loaded from the
/// install `ai_load` derives it from the same facts the original does.
fn fighter(sim: &mut Sim) -> usize {
    let mut t = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    t.cols.role |= role::ROLE_MILITARY;
    sim.add_unit_type(t)
}

/// An air-domain type. Without `unit_flags` bit `f` it is a plane
/// (`UnitData::is_plane`); with it, a helicopter — which is not.
fn flier(sim: &mut Sim, helicopter: bool) -> usize {
    let mut t = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            domain: Domain::Air,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    if helicopter {
        t.cols.unit_flags |= uflags::FLAG_HELICOPTER;
    }
    t.cols.role |= role::ROLE_MILITARY;
    sim.add_unit_type(t)
}

/// **A helicopter measures edge to edge; a plane, centre to centre**
/// (`ObjectData::attack_dist@006488f0`'s first arm is the attacker's
/// `is_plane`, vslot `+0xc0`; `docs/AI.md` §227). run866's Attack
/// Helicopter `1/145` takes the human's `0/2000` on 5135 only because
/// the footprint comes off its distance.
#[test]
fn a_helicopter_measures_attack_distance_edge_to_edge() {
    let mut s = sim();
    let heli = flier(&mut s, true);
    let plane = flier(&mut s, false);
    let foot = fighter(&mut s);
    let h = spawn(&mut s, 0, heli, Pos::new(1920, 1920));
    let p = spawn(&mut s, 0, plane, Pos::new(1920, 1920));
    let t = spawn(&mut s, 1, foot, Pos::new(2880, 1920));
    assert_eq!(
        s.attack_dist(Obj::Unit(p), Obj::Unit(t)),
        960,
        "a plane: centre to centre"
    );
    assert_eq!(
        s.attack_dist(Obj::Unit(h), Obj::Unit(t)),
        960 - 2 * 0x18,
        "a helicopter: each extent off"
    );
}

/// who=0's Airbase and who=1's other building, as chapter seventeen
/// stages them (`docs/GOLDEN.md` §25).
fn airbase_and_target(sim: &mut Sim) -> (usize, usize) {
    let airbase = sim.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Airbase,
        ..crate::cities::build::BuildType::default()
    });
    let base = sim.add_building(0, Pos::new(11616, 13920), 0);
    sim.buildings[base].ty = Some(airbase);
    let target = sim.add_building(1, Pos::new(21120, 16512), 0);
    (base, target)
}

/// **A flight home is one `StrafeOrder` with no target, going home**
/// (`Group::action_flight@006fb260`'s `MOVE_TO` arm →
/// `Unit::add_strafe_order(−1, −1, base, who, 1, QUEUE_NEW, 1)`,
/// `docs/ORDERS.md` §32; run223's blocks 642 and 662).
#[test]
fn a_flight_home_is_one_strafe_with_no_target_going_home() {
    let mut s = sim();
    let t = flier(&mut s, false);
    let u = spawn(&mut s, 0, t, Pos::new(11616, 16224));
    let (base, _) = airbase_and_target(&mut s);
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(base), Flight::Home);
    let o: Vec<Order> = s.units[u].orders.iter().cloned().collect();
    assert_eq!(o.len(), 1, "one order");
    assert_eq!(o[0].index(), index::STRAFE);
    assert!(o[0].has(flag::ACTION), "the action bit");
    let Body::Strafe(sf) = o[0].body else {
        panic!("a strafe")
    };
    assert_eq!(sf.target, None);
    assert_eq!(sf.at, None);
    assert!(sf.returning && sf.mandatory);
    assert_eq!(sf.home, Some(crate::combat::Obj::Building(base)));
    assert_eq!(sf.cruising_alt, 0x640);
}

/// **An aircraft on the ground outside a base takes no strike**: an
/// `ATTACK` flight needs the member "inside" — its `inside_up`, or an
/// air order's home — and `add` placed it outside (run223's block
/// 622, where the original gave the pair nothing).
#[test]
fn an_unbased_aircraft_on_the_ground_takes_no_strike() {
    let mut s = sim();
    let t = flier(&mut s, false);
    let u = spawn(&mut s, 0, t, Pos::new(10104, 16248));
    let (_, target) = airbase_and_target(&mut s);
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(target), Flight::Strike);
    assert!(
        s.units[u].orders.is_empty(),
        "no order: the member is skipped"
    );
}

/// **A strike re-points a flying strafe and adds nothing**: the STRAFE
/// arm writes the target and its point, `returning 0`, and keeps the
/// home (run223's block 665, the order the original then turns into
/// an air patrol over the unseen target's point).
#[test]
fn a_strike_re_points_a_flying_strafe() {
    let mut s = sim();
    let t = flier(&mut s, false);
    let u = spawn(&mut s, 0, t, Pos::new(10104, 16248));
    let (base, target) = airbase_and_target(&mut s);
    let g = group_of(0, &[u]);
    s.group_action_flight(&g, Obj::Building(base), Flight::Home);
    s.group_action_flight(&g, Obj::Building(target), Flight::Strike);
    let o: Vec<Order> = s.units[u].orders.iter().cloned().collect();
    assert_eq!(o.len(), 1, "still one order");
    let Body::Strafe(sf) = o[0].body else {
        panic!("a strafe")
    };
    assert_eq!(sf.target, Some(Obj::Building(target)));
    assert_eq!(sf.at, Some(Pos::new(21120, 16512)));
    assert!(!sf.returning && sf.mandatory);
    assert_eq!(sf.home, Some(crate::combat::Obj::Building(base)));
}

/// A plane on run223's numbers: `MOVES 75`, air domain, its figure
/// seated, pointed where the test wants it. `bomber` puts its type on
/// the `0x130` line.
fn plane(s: &mut Sim, at: Pos, heading: Angle, bomber: bool) -> usize {
    let t = UnitType {
        hits: 100,
        moves: 75,
        turn_speed: crate::movement::degrees_to_angle(10).0,
        kind: crate::territory::attrition::UnitKind {
            domain: Domain::Air,
            ..crate::territory::attrition::UnitKind::default()
        },
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            domain: Domain::Air,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    let ty = s.add_unit_type(t);
    if bomber {
        // After the add, which indexes the leaders' tech bits by it: a
        // hand-built tree holds no `0x130`, and `is` answers the
        // equality alone.
        s.tables.unit_types[ty].tree = Some(0x130);
    }
    let u = spawn(s, 0, ty, at);
    s.units[u].kind = s.tables.unit_types[ty].kind;
    s.units[u].movement.speed = 75;
    s.units[u].movement.turning = crate::turning_of(&s.tables.unit_types[ty]);
    s.units[u].movement.heading = heading;
    s.units[u].movement.facing = heading;
    s.init_guys(u, Some(ty));
    u
}

/// **The Fighter's first frame home is run223's block 642, field for
/// field** (`Unit::do_air_physics@005e86d0`, `docs/ORDERS.md` §33).
/// `check_fuel` aims at the landing point pushed half the distance
/// back along the approach, (11424, 15089); the returning bank wants
/// its double, clamps at 55 and steps 10, and turns twice by the
/// half-degree floor; banked, the plane flies at three quarters, and
/// within `0x600` of its point at half that, 28; the pitch climbs 2 and
/// lifts the figure 2. Made to fail with each arm changed: without the
/// second turn the heading is one floor short, without the halving the
/// step is (48, 27).
#[test]
fn a_fighter_s_first_frame_home_is_run223_s_642() {
    let mut s = sim();
    let (base, _) = airbase_and_target(&mut s);
    let u = plane(&mut s, Pos::new(11640, 16248), Angle(0x5555_5555), false);
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(base), Flight::Home);
    let seed = s.rng.seed;
    // Frame 641: `(0 + 641) & 7 != 0`, no redraw.
    assert_eq!(s.plane_air_physics(u, None, 641), crate::air::Flew::On);
    assert_eq!(s.rng.seed, seed, "no draw off the eighth frame");
    assert_eq!(s.units[u].pos, Pos::new(11664, 16262), "run223's 642");
    assert_eq!(s.units[u].movement.heading, Angle(1_419_725_301));
    assert_eq!(s.units[u].path[0].to, Pos::new(11424, 15089));
    let af = s.units[u].airframe;
    assert_eq!(af.bank.bits(), 0x4120_0000, "bank 10, the guy's sign");
    assert_eq!(af.pitch.bits(), 0x4000_0000, "pitch 2");
    assert_eq!((af.z, af.last_z), (2, 0), "the climb's first step");
}

/// **A flying target under the nose hands the bank its sign** (item 4740,
/// `do_air_physics@005e86d0`'s `local_20`, `docs/ORDERS.md` §34.6). The
/// geometry is run1797's on 3789: a plane at altitude striking a
/// helicopter 104 ahead and 20 to its left. Inside `min_range · 0xc0`,
/// within 90° of the nose, the bank takes `+1` and turns right, away from
/// the target (bank −10). With `min_range` 0 the arm is not entered, and the
/// sign of `des − heading` turns it left (bank +10). It was made to fail by
/// passing 0 for the sign: the first case then banks +10.
#[test]
fn a_plane_on_top_of_a_flying_target_banks_the_plus_way() {
    for (min_range, bank) in [(1, 0xc120_0000u32), (0, 0x4120_0000)] {
        let mut s = sim();
        let (base, _) = airbase_and_target(&mut s);
        let u = plane(&mut s, Pos::new(11640, 16248), Angle(0x3daa_0000), false);
        let ty = s.units[u].ty.expect("the plane's type");
        s.tables.unit_types[ty].combat.min_range = min_range;
        // A range, without which no air target is valid (`valid_target_const`).
        s.tables.unit_types[ty].combat.max_range = 4;
        s.units[u].airframe.z = 2204;
        let heli = flier(&mut s, true);
        let h = spawn(&mut s, 1, heli, Pos::new(11744, 16228));
        s.add_strafe_order(
            u,
            Some(Obj::Unit(h)),
            Some(crate::combat::Obj::Building(base)),
            false,
            crate::orders::QueuePos::New,
            true,
        );
        let to = s.units[h].pos;
        assert!(
            s.valid_target(Obj::Unit(u), Obj::Unit(h)),
            "the plane may take it"
        );
        assert_eq!(s.plane_air_physics(u, Some(to), 641), crate::air::Flew::On);
        assert_eq!(
            s.units[u].airframe.bank.bits(),
            bank,
            "min_range {min_range}: the bank's sign"
        );
        let turned = s.units[u].movement.heading.0.wrapping_sub(0x3daa_0000);
        assert_eq!(
            turned > 0,
            min_range == 1,
            "min_range {min_range}: the way round"
        );
    }
}

/// **The redraw is a non-bomber's, every eighth frame phased by `o`**
/// (`Unit::do_air_physics+0xba`): `(r % 7 + 13) · 100`, and a Bomber
/// holds `0x640` and throws nothing. Made to fail by dropping the
/// bomber test (a draw appears) and by un-phasing the cadence (the
/// Fighter draws on 648 and not on 647).
#[test]
fn only_a_non_bomber_redraws_its_altitude_and_only_on_its_eighth_frame() {
    let mut s = sim();
    let (base, _) = airbase_and_target(&mut s);
    let b = plane(&mut s, Pos::new(13176, 16248), Angle(0x5555_5555), true);
    let f = plane(&mut s, Pos::new(11640, 16248), Angle(0x5555_5555), false);
    assert_eq!((s.units[b].index, s.units[f].index), (0, 1));
    s.group_action_flight(&group_of(0, &[f, b]), Obj::Building(base), Flight::Home);
    let alt = |s: &Sim, u: usize| match s.units[u].orders.front().map(|o| &o.body) {
        Some(Body::Strafe(sf)) => sf.cruising_alt,
        _ => panic!("a strafe"),
    };
    // 648: `(0 + 648) & 7 == 0` is the Bomber's, and it draws nothing.
    let seed = s.rng.seed;
    s.plane_air_physics(b, None, 648);
    assert_eq!(s.rng.seed, seed, "a Bomber throws no redraw");
    assert_eq!(alt(&s, b), 0x640);
    // 648 is not the Fighter's (`o` 1): nothing.
    s.plane_air_physics(f, None, 648);
    assert_eq!(s.rng.seed, seed, "off its eighth frame");
    // 647 is: `(1 + 647) & 7 == 0`.
    let mut probe = s.rng;
    let want = (probe.roll() % 7 + 13) * 100;
    s.plane_air_physics(f, None, 647);
    assert_eq!(s.rng, probe, "one draw");
    assert_eq!(alt(&s, f), want);
}

/// **The landing** (`Unit::land_plane@005e9950`): inside a step and a
/// half of the landing point the plane lands — the strafe home
/// cleared, the plane inside its base, off the map, on the point it
/// reached, its attitude kept. Made to fail by testing the landing
/// against a single step (it flies on).
#[test]
fn a_plane_inside_a_step_and_a_half_of_its_point_lands_in_its_base() {
    let mut s = sim();
    let (base, _) = airbase_and_target(&mut s);
    let at = Pos::new(11424, 13920 + 100);
    let u = plane(&mut s, at, Angle(0), false);
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(base), Flight::Home);
    assert_eq!(s.plane_air_physics(u, None, 721), crate::air::Flew::Done);
    assert!(s.units[u].orders.is_empty(), "the strafe home is gone");
    assert!(s.units[u].path.is_empty());
    assert_eq!(s.units[u].inside, Some(base));
    assert!(!s.units[u].on_map);
    assert_eq!(s.units[u].pos, at, "it keeps its point");
}

/// **End to end: a flight home is flown and lands** — the flight
/// command, then whole frames of `Sim::tick`, through `do_strafe`,
/// the unit loop and the figure. The Fighter comes round from 120°
/// onto the north-bound approach, lands inside its base, spends one
/// redraw on each eighth frame it flew and nothing else, and its
/// figure takes the standing arm on the landing frame alone. Made to
/// fail with the landed plane's figure frame removed from
/// `process_unit` (`stopped` stays false).
#[test]
fn a_flight_home_is_flown_to_its_base_and_lands() {
    let mut s = sim();
    s.trace.trace_phases = true;
    let (base, _) = airbase_and_target(&mut s);
    let u = plane(&mut s, Pos::new(11640, 16248), Angle(0x5555_5555), false);
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(base), Flight::Home);
    let mut flown = 0;
    let mut eighths = 0;
    for _ in 0..400 {
        if s.units[u].inside.is_some() {
            break;
        }
        if (i64::from(s.units[u].index) + s.frame) & 7 == 0 {
            eighths += 1;
        }
        s.trace.phase_marks.clear();
        s.tick();
        flown += 1;
        let draws = s
            .trace
            .phase_marks
            .iter()
            .filter(|(l, _)| l == crate::air::SITE_AIR_ALT)
            .count();
        assert!(draws <= 1, "one redraw a frame at most");
    }
    assert_eq!(s.units[u].inside, Some(base), "landed after {flown} frames");
    assert!(flown > 20, "it flew: {flown} frames");
    assert!(eighths >= 2);
    let g = s.units[u].guys[0];
    assert!(g.stopped, "the landing frame's standing arm");
    assert_eq!(s.units[u].movement.body.last_speed, 0);
    // The inside arm puts `last_z` onto `z` from the next frame on.
    s.tick();
    let af = s.units[u].airframe;
    assert_eq!(af.last_z, af.z);
}

/// A Bomber on run223's numbers (`unitrules.xml`'s `Bomber`): `MOVES
/// 60`, `TURN_SPEED 3`, `RANGE 1-3`, `RECHARGE 30`, on the `0x130`
/// line, its figure seated at `z`, banked `bank` (the guy's sign) and
/// pitched `pitch`, all by their bits.
fn bomber(s: &mut Sim, at: Pos, heading: Angle) -> usize {
    let t = UnitType {
        hits: 300,
        moves: 60,
        turn_speed: crate::movement::degrees_to_angle(3).0,
        kind: crate::territory::attrition::UnitKind {
            domain: Domain::Air,
            ..crate::territory::attrition::UnitKind::default()
        },
        combat: combat::Profile {
            attack: 43,
            uber_size: 1,
            domain: Domain::Air,
            min_range: 1,
            max_range: 3,
            recharge: 30,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    let ty = s.add_unit_type(t);
    s.tables.unit_types[ty].tree = Some(0x130);
    let u = spawn(s, 0, ty, at);
    s.units[u].kind = s.tables.unit_types[ty].kind;
    s.units[u].movement.speed = 60;
    s.units[u].movement.turning = crate::turning_of(&s.tables.unit_types[ty]);
    s.units[u].movement.heading = heading;
    s.units[u].movement.facing = heading;
    s.init_guys(u, Some(ty));
    u
}

/// who=1's building made a target: started, active, a combat profile
/// and run223's Barracks' 1200 hit points.
fn live_barracks(s: &mut Sim, b: usize) {
    let bd = &mut s.buildings[b];
    bd.started = true;
    bd.active = true;
    bd.combat = Some(combat::Profile {
        armor: 1,
        ..combat::Profile::default()
    });
    bd.health = 1200;
}

/// **A strike it may not take is a patrol over the strike's point,
/// flown in the same frame: run223's `0/7`, 665 → 666, field for
/// field** (`Unit::do_strafe@005eab00`, `docs/ORDERS.md` §34). The
/// strike is re-pointed at a target `valid_target` refuses (here: no
/// war; on run223, unseen), so `do_strafe` kills it, adds an
/// `AirPatrolOrder` over `xx/yy` with no action bit, and `work` flies
/// it at once. Within 199 of the ground the patrol's bank wants none,
/// so the 40° it came off the runway with steps to 30; the pitch's
/// rate divides by `0x240 / speed`, 9, and climbs 8 → 10, lifting the
/// figure 12. Made to fail with each arm changed: without `work`'s
/// re-entry the plane stands; without the low-bank arm the heading
/// and the bank part; with the distance as the divisor the pitch
/// holds at 8 and the figure rises 10.
#[test]
fn a_strike_it_may_not_take_is_a_patrol_flown_the_same_frame() {
    let mut s = sim();
    let (base, target) = airbase_and_target(&mut s);
    s.leaders.at_war[0][1] = false;
    s.leaders.at_war[1][0] = false;
    let u = bomber(&mut s, Pos::new(10263, 16330), Angle(1_341_635_061));
    let g = group_of(0, &[u]);
    s.group_action_flight(&g, Obj::Building(base), Flight::Home);
    s.group_action_flight(&g, Obj::Building(target), Flight::Strike);
    {
        let af = &mut s.units[u].airframe;
        af.bank = crate::num::single::Single::from_bits(0x4220_0000);
        af.pitch = crate::num::single::Single::from_bits(0x4100_0000);
        af.z = 24;
    }
    s.work(u, 665);
    let o: Vec<Order> = s.units[u].orders.iter().cloned().collect();
    assert_eq!(o.len(), 1, "the patrol alone");
    assert_eq!(o[0].index(), index::AIR_PATROL);
    assert_eq!(o[0].flags, 0, "no action bit: slot +0x2c is xor eax, eax");
    let Body::AirPatrol(p) = o[0].body.clone() else {
        panic!("an air patrol")
    };
    assert_eq!(p.live(), [Pos::new(21120, 16512)], "the strike's xx/yy");
    assert_eq!(
        (p.home, p.waypoint, p.returning),
        (Some(crate::combat::Obj::Building(base)), 0, false)
    );
    assert_eq!(p.cruising_alt, 0x640);
    assert_eq!(s.units[u].pos, Pos::new(10319, 16351), "run223's 666");
    assert_eq!(s.units[u].movement.heading, Angle(1_315_604_981));
    assert_eq!(s.units[u].path[0].to, Pos::new(21120, 16512));
    let af = s.units[u].airframe;
    assert_eq!(af.bank.bits(), 0x41f0_0000, "bank 40 → 30");
    assert_eq!(af.pitch.bits(), 0x4120_0000, "pitch 8 → 10");
    assert_eq!((af.z, af.last_z), (36, 24));
}

/// **The patrol's search pushes its strike first, and takes no
/// `update_action`** (`Unit::do_air_patrol@005ea620`,
/// `add_strafe_order(…, QUEUE_FIRST, 0)@005e48c0`, `docs/ORDERS.md`
/// §34.5): on the sixteenth frame phased by `o` a Bomber asks
/// `find_new_bomber_target` round the patrol's point, and pushes a
/// strafe with `mandatory 0` and no action bit in front of the patrol;
/// `orders_x/y` keep the point `work` wrote before the step (run223's
/// 777).
/// Made to fail with the generic enqueue's `update_action` put back
/// (`orders_pos` is the new point) and with the phase dropped (the
/// search runs on 783).
#[test]
fn the_patrol_s_search_pushes_its_strike_first_without_update_action() {
    let mut s = sim();
    let (base, target) = airbase_and_target(&mut s);
    live_barracks(&mut s, target);
    let u = bomber(&mut s, Pos::new(18803, 16729), Angle(1_014_693_888));
    s.units[u].airframe.z = 1656;
    s.add_air_patrol_order(
        u,
        Pos::new(21120, 16512),
        Some(crate::combat::Obj::Building(base)),
        false,
    );
    // `o` 0: its sixteenth frames are `frame & 15 == 0`, 784 where
    // run223's `0/8` searched on 776.
    assert_eq!(s.units[u].index, 0);
    s.work(u, 783);
    assert_eq!(s.units[u].orders.len(), 1, "783 is not its sixteenth frame");
    let before = s.units[u].pos;
    s.work(u, 784);
    assert_ne!(s.units[u].pos, before, "it flew first");
    let o: Vec<Order> = s.units[u].orders.iter().cloned().collect();
    assert_eq!(o.len(), 2, "the strike in front of the patrol");
    assert_eq!(o[0].index(), index::STRAFE);
    assert_eq!(o[0].flags, 0, "no action bit");
    let Body::Strafe(sf) = o[0].body else {
        panic!("a strafe")
    };
    assert_eq!(sf.target, Some(Obj::Building(target)));
    assert!(!sf.mandatory && !sf.returning);
    assert_eq!(sf.home, Some(crate::combat::Obj::Building(base)));
    assert_eq!(o[1].index(), index::AIR_PATROL);
    // `work`'s own `update_action` ran before the step, so the point
    // is the frame's first; the push after the step leaves it.
    assert_eq!(
        s.units[u].orders_pos, before,
        "no update_action on QUEUE_FIRST"
    );
    assert_ne!(s.units[u].orders_pos, s.units[u].pos);
}

/// A Bomber up, its tank 500, its strafe on a unit of who=1's over a patrol
/// the unit stands inside the leash of, and who=1's Barracks outside it: the
/// stage of `an_attack_points_a_strafing_plane_and_the_leash_drops_it`.
/// Answers the plane, the unit and the Barracks.
fn strafing_over_a_patrol(s: &mut Sim, mandatory: bool) -> (usize, usize, usize) {
    let (base, far) = airbase_and_target(s);
    live_barracks(s, far);
    // Seen, or `valid_target` refuses it.
    s.buildings[far].ever_seen = 3;
    let u = bomber(s, Pos::new(15000, 16512), Angle::EAST);
    s.units[u].airframe.z = 1632;
    let ty = s.units[u].ty.expect("the plane's type");
    s.tables.unit_types[ty].mana = 500;
    let foot = fighter(s);
    let near = spawn(s, 1, foot, Pos::new(16000, 16512));
    let home = Some(Obj::Building(base));
    s.add_air_patrol_order(u, Pos::new(15500, 16000), home, false);
    s.add_strafe_order(
        u,
        Some(Obj::Unit(near)),
        home,
        mandatory,
        QueuePos::First,
        false,
    );
    assert_eq!(s.units[u].orders.len(), 2, "a strafe over a patrol");
    (u, near, far)
}

fn head_strafe(s: &Sim, u: usize) -> crate::orders::StrafeOrder {
    match s.units[u].orders.front().map(|o| o.body.clone()) {
        Some(Body::Strafe(sf)) => sf,
        o => panic!("a strafe at the head, not {o:?}"),
    }
}

/// **An attack points a strafing plane at its target, and the leash drops
/// it** (`Group::action_attack@00712490:346`-`:368`, item 5673,
/// `docs/RECGAME.md` §271). `ox`, `whom`, the uid and `returning` 0 are
/// written, never `xx`, `yy`, whatever the queue; `do_strafe` then flies at
/// the building's point and drops a strafe not `mandatory` on a target past
/// the patrol's leash. run2992's `0/67` on 15,291: two orders, then one,
/// its path at `4/2023`'s own point.
#[test]
fn an_attack_points_a_strafing_plane_and_the_leash_drops_it() {
    for queue in [QueuePos::New, QueuePos::Last, QueuePos::First] {
        let mut s = sim();
        let (u, near, far) = strafing_over_a_patrol(&mut s, false);
        let was = head_strafe(&s, u);
        assert_eq!(was.target, Some(Obj::Unit(near)));
        s.group_action_attack(&group_of(0, &[u]), Obj::Building(far), true, queue, 0);
        assert_eq!(
            head_strafe(&s, u),
            crate::orders::StrafeOrder {
                target: Some(Obj::Building(far)),
                ..was
            },
            "{queue:?}: the target alone"
        );
        assert_eq!(s.units[u].orders.len(), 2, "{queue:?}: no order added");
        s.work(u, 801);
        assert_eq!(s.units[u].path[0].to, s.buildings[far].pos, "{queue:?}");
        assert_eq!(s.units[u].orders.len(), 1, "{queue:?}: past the leash");
        assert!(matches!(s.units[u].orders[0].body, Body::AirPatrol(_)));
    }
}

/// The controls of `an_attack_points_a_strafing_plane_and_the_leash_drops_it`
/// (runner 5's cells 3, 8, 10, 11 to 13, 16 and 17): no attack, and the strafe
/// stands; a `mandatory` strafe is pointed and stands; a dry plane, a plane
/// in its base and a patrol alone take nothing; a strafe home is turned
/// round, its point left at none.
#[test]
fn an_attack_points_no_dry_landed_or_patrolling_plane() {
    let attack = |s: &mut Sim, u: usize, far: usize| {
        s.group_action_attack(
            &group_of(0, &[u]),
            Obj::Building(far),
            true,
            QueuePos::New,
            0,
        );
    };
    let mut s = sim();
    let (u, _, _) = strafing_over_a_patrol(&mut s, false);
    s.work(u, 801);
    assert_eq!(s.units[u].orders.len(), 2, "no attack: the strafe stands");

    let mut s = sim();
    let (u, _, far) = strafing_over_a_patrol(&mut s, true);
    attack(&mut s, u, far);
    assert_eq!(head_strafe(&s, u).target, Some(Obj::Building(far)));
    assert!(head_strafe(&s, u).mandatory);
    s.work(u, 801);
    assert_eq!(s.units[u].orders.len(), 2, "mandatory: no leash");

    let mut s = sim();
    let (u, near, far) = strafing_over_a_patrol(&mut s, false);
    s.units[u].mana_burn = 500;
    attack(&mut s, u, far);
    assert_eq!(head_strafe(&s, u).target, Some(Obj::Unit(near)), "dry");
    s.units[u].mana_burn = 0;
    s.units[u].on_map = false;
    attack(&mut s, u, far);
    assert_eq!(
        head_strafe(&s, u).target,
        Some(Obj::Unit(near)),
        "in its base"
    );

    s.units[u].on_map = true;
    s.units[u].orders.pop_front();
    let patrol = s.units[u].orders.clone();
    attack(&mut s, u, far);
    assert_eq!(s.units[u].orders, patrol, "a patrol alone");

    let mut s = sim();
    let (base, far) = airbase_and_target(&mut s);
    live_barracks(&mut s, far);
    let u = bomber(&mut s, Pos::new(15000, 16512), Angle::EAST);
    let ty = s.units[u].ty.expect("the plane's type");
    s.tables.unit_types[ty].mana = 500;
    s.group_action_flight(&group_of(0, &[u]), Obj::Building(base), Flight::Home);
    assert!(head_strafe(&s, u).returning && head_strafe(&s, u).at.is_none());
    attack(&mut s, u, far);
    let sf = head_strafe(&s, u);
    assert_eq!(sf.target, Some(Obj::Building(far)));
    assert!(!sf.returning, "turned round");
    assert_eq!(sf.at, None, "`xx`, `yy` stand");
}

/// **An attack that ignores Spies leaves a Spy its craft** (`Group::
/// action_attack@00712490:318`-`:329`, item 5673, `docs/RECGAME.md` §271.2):
/// under `ignore & 1` the Citizen beside it takes the attack and the Spy
/// keeps the order it has; under 0, 2 and 4 both take it.
#[test]
fn an_attack_that_ignores_spies_leaves_a_spy_its_craft() {
    for ignore in [0, 1, 2, 4] {
        let mut s = sim();
        let foot = fighter(&mut s);
        let spy_ty = fighter(&mut s);
        s.tables.unit_types[spy_ty].tree = Some(crate::units::think::scout::SPY);
        let foe = spawn(&mut s, 1, foot, Pos::new(0x4000, 0x1000));
        let citizen = spawn(&mut s, 0, foot, Pos::new(0x1000, 0x1000));
        let spy = spawn(&mut s, 0, spy_ty, Pos::new(0x1000, 0x1400));
        s.add_cast_order(spy, crate::ids::spell::UNPACK_MERCHANT);
        let craft = s.units[spy].orders.clone();
        assert_eq!(craft.len(), 1);
        s.group_action_attack(
            &group_of(0, &[spy, citizen]),
            Obj::Unit(foe),
            true,
            QueuePos::New,
            ignore,
        );
        let attacks = |u: usize| matches!(s.units[u].orders[0].body, Body::Attack(_));
        assert!(attacks(citizen), "ignore {ignore}: the Citizen");
        if ignore == 1 {
            assert_eq!(s.units[spy].orders, craft, "its craft stands");
        } else {
            assert!(attacks(spy), "ignore {ignore}: the Spy too");
        }
    }
}

/// **At the queue's head the halt spares the Spy too, and it takes the
/// leader's copy behind its own** (`Group::action_attack@00712490:172`,
/// `Group::action_halt@0070d0c0:76`, item 5723, `docs/RECGAME.md` §286), run on
/// run1857b's packet: under `ignore` 1 at `queued` 0 a Spy with a craft goes
/// from one order to two, the craft and the leader's walk. Under 0 the craft
/// is lost to the attack, and at `queued` 1 and 2 the Spy is given nothing.
#[test]
fn an_attack_that_ignores_spies_spares_one_its_craft_at_every_queue_place() {
    for queue in [QueuePos::First, QueuePos::Last, QueuePos::New] {
        for ignore in [0, 1] {
            let mut s = sim();
            let foot = fighter(&mut s);
            let spy_ty = fighter(&mut s);
            s.tables.unit_types[spy_ty].tree = Some(crate::units::think::scout::SPY);
            let foe = spawn(&mut s, 1, foot, Pos::new(0x4000, 0x1000));
            let soldier = spawn(&mut s, 0, foot, Pos::new(0x1000, 0x1000));
            let spy = spawn(&mut s, 0, spy_ty, Pos::new(0x1000, 0x1400));
            let mut g = group_of(0, &[soldier, spy]);
            assert!(s.push_group(&mut g, true));
            assert_eq!(s.group_find_leader(&g), Some(soldier));
            let to = Pos::new(0x2000, 0x3000);
            let walk = MoveKind::MoveTo;
            s.group_action_move_to(
                &group_of(0, &[soldier]),
                to,
                QueuePos::New,
                false,
                Angle(0),
                walk,
                true,
            );
            s.add_cast_order(spy, crate::ids::spell::UNPACK_MERCHANT);
            let craft = s.units[spy].orders[0].clone();
            s.group_action_attack(&g, Obj::Unit(foe), true, queue, ignore);
            let kinds = |u: usize| -> Vec<u8> {
                let own = s.units[u].orders.iter();
                own.map(crate::orders::Order::index).collect()
            };
            let at = format!("{queue:?}, ignore {ignore}");
            // The soldier attacks, whatever the Spy does.
            assert!(kinds(soldier).contains(&index::ATTACK), "{at}");
            let kept = s.units[spy].orders.front() == Some(&craft);
            match (queue, ignore) {
                (QueuePos::First, 1) => {
                    assert!(kept, "{at}: the craft stands, not {:?}", kinds(spy));
                    assert_eq!(kinds(spy), [index::CAST_SPELL, index::GROUP_MOVE], "{at}");
                }
                (_, 1) => assert_eq!(kinds(spy), [index::CAST_SPELL], "{at}"),
                (QueuePos::First, _) => {
                    assert_eq!(kinds(spy), [index::ATTACK, index::GROUP_MOVE], "{at}");
                }
                (QueuePos::New, _) => assert_eq!(kinds(spy), [index::ATTACK], "{at}"),
                (QueuePos::Last, _) => {
                    assert_eq!(kinds(spy), [index::CAST_SPELL, index::ATTACK], "{at}");
                }
            }
        }
    }
}

/// **A Bomber releases in range and within 15° of its nose, once, and
/// reloads `recharge() + 1`** (`do_strafe+0x9d0`, `docs/ORDERS.md`
/// §34.3): `CHAR_ATTACK2` on the figure and `recharging 31`, which is
/// run223's `0/8` on 806; reloading, it flies on without a second.
/// Twenty degrees off the nose, it holds its bomb. Made to fail with
/// the angle test dropped (the off-line plane bombs) and with the
/// `+ 1` dropped (`recharging 30`).
#[test]
fn a_bomber_releases_in_range_and_on_its_nose() {
    let mut s = sim();
    let (base, target) = airbase_and_target(&mut s);
    live_barracks(&mut s, target);
    for (anim, len) in [
        (crate::units::anim::WALK, 31),
        (crate::units::anim::SLOG, 31),
        (crate::units::anim::ATTACK2, 30),
    ] {
        s.roster.art.lengths.insert((-1, anim), len);
    }
    let run = |s: &mut Sim, heading: Angle| {
        let u = bomber(s, Pos::new(21120 - 400, 16512), heading);
        s.units[u].airframe.z = 1632;
        s.add_strafe_order(
            u,
            Some(Obj::Building(target)),
            Some(crate::combat::Obj::Building(base)),
            true,
            crate::orders::QueuePos::New,
            false,
        );
        s.work(u, 805);
        u
    };
    let u = run(&mut s, Angle::EAST);
    assert_eq!(s.units[u].guys[0].anim, crate::units::anim::ATTACK2);
    assert_eq!(s.units[u].combat.recharging, 31, "recharge() + 1");
    s.work(u, 806);
    assert_eq!(s.units[u].combat.recharging, 31, "no second release");
    let off = Angle(Angle::EAST.0 + crate::movement::degrees_to_angle(20).0);
    let v = run(&mut s, off);
    assert_eq!(s.units[v].combat.recharging, 0, "20° off: no release");
    assert_ne!(s.units[v].guys[0].anim, crate::units::anim::ATTACK2);
}

/// **A strafe releases its bomb, and the bomb falls** (item 770,
/// `docs/ORDERS.md` §35). The Bomber's release on its first
/// `CHAR_ATTACK2` frame is a round under the strafe's own target; it
/// leaves `node 0`'s bay 19 under the plane's altitude, lands one tile
/// (192) ahead of the bay along the heading with no draw, and takes
/// the fall's 17 frames from 1613 to the ground — run235's `0/8` on
/// 806, `total_time 17`, `sz 1613`, `ex − sx` 191 at 83°. Made to fail
/// with the strafe dropped from the release gate (no round), the
/// ground's height for the plane's (`sz`), the scatter arm kept for a
/// Bomber (the draws) and the fall for the flight (`total_time`).
#[test]
fn a_strafe_releases_a_bomb_that_falls_a_tile_ahead() {
    let mut s = sim();
    let (base, target) = airbase_and_target(&mut s);
    live_barracks(&mut s, target);
    // run223's Barracks is four tiles square: the bomb lands inside.
    if let Some(c) = s.buildings[target].combat.as_mut() {
        c.x_size = 4;
        c.y_size = 4;
    }
    for (anim, len) in [
        (crate::units::anim::WALK, 31),
        (crate::units::anim::SLOG, 31),
        (crate::units::anim::ATTACK2, 30),
    ] {
        s.roster.art.lengths.insert((-1, anim), len);
    }
    let at = Pos::new(21120 - 400, 16512);
    let u = bomber(&mut s, at, Angle::EAST);
    s.units[u].airframe.z = 1632;
    let piece = s.units[u].guys[0].gpiece;
    s.roster.art.releases.insert(
        piece,
        [(
            crate::units::anim::ATTACK2,
            vec![
                (1, 0, false, false, false, false, -1),
                (2, 1, false, false, false, false, -1),
                (5, 0, false, false, false, false, -1),
                (8, 1, false, false, false, false, -1),
                (10, 0, false, false, false, false, -1),
                (13, 1, false, false, false, false, -1),
                (16, 0, false, false, false, false, -1),
                (18, 1, false, false, false, false, -1),
                (21, 0, false, false, false, false, -1),
                (24, 1, false, false, false, false, -1),
            ],
        )]
        .into_iter()
        .collect(),
    );
    s.add_strafe_order(
        u,
        Some(Obj::Building(target)),
        Some(crate::combat::Obj::Building(base)),
        true,
        crate::orders::QueuePos::New,
        false,
    );
    s.work(u, 805);
    assert_eq!(s.units[u].guys[0].anim, crate::units::anim::ATTACK2);
    let seed = s.rng.seed;
    s.guys_inc_time();
    assert_eq!(s.combat.projectiles.len(), 1, "the first event's round");
    assert_eq!(s.rng.seed, seed, "a bomb spends no draw");
    let p = s.combat.projectiles[0];
    assert_eq!(p.target, Some(Obj::Building(target)));
    // From the figure's own point (item 4753, `docs/COMBAT.md` §22.7):
    // `work` has moved the unit and its figure trails it here.
    let from = s.units[u].movement.body.pos;
    assert_ne!(from, s.units[u].pos, "the figure trails the unit");
    assert_eq!(
        p.launch,
        crate::data::launch::launch_point(
            from,
            Angle::EAST,
            piece,
            crate::units::anim::ATTACK2,
            1,
            0
        )
    );
    // The figure's altitude as the release reads it, after `work`'s
    // climb: not the ground's.
    assert_eq!(
        p.sz,
        s.units[u].airframe.z
            + crate::data::launch::release_dz(piece, crate::units::anim::ATTACK2, 1, 0)
                .unwrap_or(0)
    );
    assert!(p.sz > 1500);
    assert_eq!(p.landing, Pos::new(p.launch.x + 192, p.launch.y));
    assert_eq!(p.total_time, combat::fall_time(p.sz, p.ez).max(1));
    assert_eq!(p.total_time, 17);
    assert!(!p.rolling);
    for _ in 0..16 {
        s.process_projectiles(806);
    }
    assert_eq!(s.combat.projectiles.len(), 1, "still falling after 16");
    s.process_projectiles(822);
    assert!(s.combat.projectiles.is_empty(), "down on the seventeenth");
    assert!(
        s.combat
            .hits
            .iter()
            .any(|h| h.target == Obj::Building(target)),
        "and it strikes"
    );
}

/// **A plane lights the fog it flies over** — `Unit::set_new_location`'s
/// half-cell test and `update_seen(param_3 == 0)`, the ring pass,
/// which `do_air_physics`' step reaches like any other
/// (`docs/ORDERS.md` §34.5). It is how run223's pair first see the
/// Barracks between their searches on 760 and 776. Made to fail with
/// the reveal dropped from the plane's step (no new cell).
#[test]
fn a_flying_plane_lights_the_fog_it_crosses() {
    let mut s = sim();
    assert!(s.world.set_fog(vec![0; 60 * 60 * 4]));
    let (base, _) = airbase_and_target(&mut s);
    let mut t = UnitType {
        hits: 300,
        moves: 60,
        los: 16,
        ..UnitType::default()
    };
    t.kind.domain = Domain::Air;
    t.combat.domain = Domain::Air;
    let ty = s.add_unit_type(t);
    let u = spawn(&mut s, 0, ty, Pos::new(10000, 16000));
    s.units[u].kind = s.tables.unit_types[ty].kind;
    s.units[u].movement.speed = 60;
    s.units[u].movement.turning = crate::turning_of(&s.tables.unit_types[ty]);
    s.units[u].movement.heading = Angle::EAST;
    s.init_guys(u, Some(ty));
    s.add_air_patrol_order(
        u,
        Pos::new(30000, 16000),
        Some(crate::combat::Obj::Building(base)),
        false,
    );
    let lit = |s: &Sim| {
        (0..s.world.fog_ys())
            .flat_map(|y| (0..s.world.fog_xs()).map(move |x| (x, y)))
            .filter(|&(x, y)| s.world.seen(x, y).unwrap_or(0) & 1 != 0)
            .count()
    };
    let before = lit(&s);
    for f in 0..20 {
        s.work(u, 801 + f);
    }
    assert!(s.units[u].pos.x > 11000, "it flew east");
    assert!(lit(&s) > before, "the rim it crossed is lit");
}

fn siege_type(sim: &mut Sim) -> usize {
    let mut t = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 40,
            uber_size: 1,
            siege: true,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    t.cols.role |= role::ROLE_MILITARY;
    sim.add_unit_type(t)
}

fn spawn(sim: &mut Sim, who: Player, ty: usize, p: Pos) -> usize {
    let index = i16::try_from(sim.units.len()).unwrap();
    let hits = sim.tables.unit_types[ty].hits;
    let mut u = Unit::new(who, index, p, hits);
    u.ty = Some(ty);
    u.on_map = true;
    u.movement.speed = 25;
    sim.add_unit(u)
}

fn group_of(who: Player, list: &[usize]) -> Group {
    Group {
        who,
        army: None,
        pushed: None,
        scratch: None,
        list: list.to_vec(),
    }
}

/// An armed type in one `type_cat` category, by the mask that puts it
/// there (`docs/GROUPS.md` §6.4, `sim::form::type_cat`).
fn typed(sim: &mut Sim, obj_masks: u32, max_range: i32) -> usize {
    let mut t = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            obj_masks,
            max_range,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    t.cols.role |= role::ROLE_MILITARY;
    sim.add_unit_type(t)
}

/// `find_leader`'s key is `FormData::type_cat` and nothing else
/// (`docs/GROUPS.md` §4.4, listing `0070ccb0`): the **strictly**
/// lowest category wins, so a tie goes to the first, and the first
/// qualifying member leads until something lower turns up.
///
/// The old simulation took the first on-map captain outright, which is
/// only right for a group of one category — and every group in every
/// dump before run31 was exactly that, which is why no diff caught it.
/// run31 is the capture and it agrees:
/// `run31_s_thirty_six_member_table_is_reproduced_from_the_install_s_own_columns`
/// stands its twelve squads up in the harness and `find_leader` names
/// the first **hoplite** captain, member 12 of 36, where the old rule
/// would have named the slinger at member 0.
#[test]
fn find_leader_takes_the_lowest_type_cat_and_ties_to_the_first() {
    use crate::combat::mask;
    use crate::groups::form::{cat, type_cat};
    let mut s = sim();
    let foot = typed(&mut s, mask::FOOT, 0);
    let archer = typed(&mut s, mask::FOOT, 0x600);
    let mounted = typed(&mut s, mask::MOUNTED, 0);
    let mech = typed(&mut s, mask::VEHICLE, 0);
    let human = s.cities.nation[1].human;
    assert_eq!(
        type_cat(&s.tables.unit_types[mech], mech, human),
        cat::FORM_CAT_MECH
    );
    assert_eq!(
        type_cat(&s.tables.unit_types[mounted], mounted, human),
        cat::FORM_CAT_MOUNTED
    );
    assert_eq!(
        type_cat(&s.tables.unit_types[foot], foot, human),
        cat::FORM_CAT_FOOT
    );
    assert_eq!(
        type_cat(&s.tables.unit_types[archer], archer, human),
        cat::FORM_CAT_FOOT_RANGED
    );

    let at = |s: &mut Sim, t: usize, n: i32| spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
    let (a, b, c) = (
        at(&mut s, archer, 0),
        at(&mut s, foot, 1),
        at(&mut s, mounted, 2),
    );
    let d = at(&mut s, mech, 3);
    // Join order is archer, foot, mounted, mech — increasingly early
    // in the category order, so each addition displaces the last.
    assert_eq!(s.group_find_leader(&group_of(1, &[a])), Some(a));
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b])), Some(b));
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b, c])), Some(c));
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b, c, d])), Some(d));
    // And the other way round nothing displaces the first.
    assert_eq!(s.group_find_leader(&group_of(1, &[d, c, b, a])), Some(d));

    // A tie goes to the first: `cat < best` is strict.
    let e = at(&mut s, foot, 4);
    assert_eq!(s.group_find_leader(&group_of(1, &[b, e])), Some(b));
    assert_eq!(s.group_find_leader(&group_of(1, &[e, b])), Some(e));

    // Two passes, and only the first tests `is_on_map`: the mech is
    // the lowest category but garrisoned, so the on-map pass takes the
    // mounted unit and the second pass never runs.
    s.units[d].on_map = false;
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b, c, d])), Some(c));
    // With nobody on the map at all the second pass finds it.
    for u in [a, b, c] {
        s.units[u].on_map = false;
    }
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b, c, d])), Some(d));
    // A dead member is never a leader, in either pass.
    for u in [a, b, c, d] {
        s.units[u].health = 0;
    }
    assert_eq!(s.group_find_leader(&group_of(1, &[a, b, c, d])), None);
}

/// `Group::add`'s two recursions (§4.1): a **captain** drags its figures
/// in behind it, and a **figure** is refused and its captain taken
/// instead. That is why a player's selection of twelve squads is a
/// group of thirty-six, and it is the shape run31 dumps.
#[test]
fn adding_a_captain_takes_its_figures_and_adding_a_figure_takes_its_captain() {
    let mut s = sim();
    let t = fighter(&mut s);
    let squad = |s: &mut Sim, n: i32| {
        let c = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        let f1 = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        let f2 = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        for f in [f1, f2] {
            s.units[f].captain = false;
            s.units[f].o_up = Some(c);
        }
        s.units[c].o_down = Some(f1);
        s.units[f1].o_down = Some(f2);
        (c, f1, f2)
    };
    let (c0, a0, b0) = squad(&mut s, 0);
    let (c1, a1, b1) = squad(&mut s, 1);

    let mut g = Group::stack(1);
    s.group_add(&mut g, c0);
    s.group_add(&mut g, c1);
    assert_eq!(
        g.list,
        vec![c0, a0, b0, c1, a1, b1],
        "each captain followed by its own figures, in `o_down` order"
    );

    // A figure is never a member in its own right: asking for one adds
    // its captain, and with the captain already in, nothing happens.
    let mut h = Group::stack(1);
    s.group_add(&mut h, b1);
    assert_eq!(h.list, vec![c1, a1, b1], "the figure's whole squad");
    let before = h.list.clone();
    s.group_add(&mut h, a1);
    assert_eq!(h.list, before, "and a second ask is a no-op");

    // A dead figure is left out, and its own subordinate with it —
    // `+0x90 >= 0` is tested on the object, not the chain.
    s.units[a0].health = 0;
    let mut k = Group::stack(1);
    s.group_add(&mut k, c0);
    assert_eq!(k.list, vec![c0], "the chain stops at the dead figure");
}

/// `Group::refresh_group_order` (§6.8) — the second writer of `off`,
/// and the one that makes run31's frame 204 different from its frame
/// 328 without a single number of the layout changing.
///
/// The block is slid so that the taking member sits on the origin, over
/// `form_num` entries; `curr` is then re-rotated by **that** member's
/// heading rather than the old leader's.
#[test]
fn a_refresh_re_origins_the_table_onto_the_member_that_took_it_over() {
    let mut st = GroupState {
        form_num: 3,
        off: vec![(0, 0), (-9, 0), (9, -3), (99, 99)],
        ..GroupState::default()
    };
    st.reorigin(1);
    assert_eq!(
        st.off,
        vec![(9, 0), (0, 0), (18, -3), (99, 99)],
        "slid by member 1's own slot, and only over form_num of them"
    );
    // Idempotent on the member it is already origined at.
    let again = st.off.clone();
    st.reorigin(1);
    assert_eq!(st.off, again);
    // A slot past `form_num` is not an origin the walk can reach, but
    // asking for one still slides the block it does reach.
    st.reorigin(2);
    assert_eq!(st.off, vec![(-9, 3), (-18, 3), (0, 0), (99, 99)]);
}

/// §6.3's **tail negation** — `bVar8` at `707e09` and the loop at
/// `707eb8` — which is not the mirror above it and which this crate
/// went without until item 267.
///
/// With the caller supplying the angle (`set_angle`, which is every
/// army call) `compute_form` measures its own `find_angle(dest −
/// group_loc)` against it, and when the two are `90°` or more apart it
/// negates every member's `off_x/off_y` on **both** the `Form` and the
/// group *after* `Form::compute` has written them — leaving `to`
/// alone. So two groups given the same destination and the same angle
/// from opposite sides march to the **same slots** and hold
/// **opposite offsets**, and the offsets are where each follower
/// stands relative to its leader on every later frame
/// (`Group::update_positions` → `curr` → `do_group_move`).
///
/// Angle 0 is north, which is also a fresh unit's heading, so the
/// `facing` toggle above cannot fire and the tail is measured alone.
///
/// Made to fail on purpose twice: with the negation dropped the two
/// offset tables agree, and with `to` negated alongside them the two
/// destination lists no longer do.
#[test]
fn compute_form_negates_the_offsets_when_the_bearing_opposes_the_angle() {
    const DEST: Pos = Pos::new(0x4000, 0x4000);
    let run = |from: Pos| {
        let mut s = sim();
        // A type with a formation footprint — `fighter`'s spacing is
        // zero, and a table of zeroes negates to itself.
        let t = {
            let mut t = UnitType {
                hits: 100,
                combat: combat::Profile {
                    attack: 15,
                    uber_size: 1,
                    x_spacing: 0xc0,
                    y_spacing: 0x180,
                    ..combat::Profile::default()
                },
                ..UnitType::default()
            };
            t.cols.role |= role::ROLE_MILITARY;
            s.add_unit_type(t)
        };
        let slot = s.init_army(1, None);
        let a = spawn(&mut s, 1, t, from);
        let b = spawn(&mut s, 1, t, Pos::new(from.x + 0x100, from.y));
        s.army_add_unit(1, slot, a);
        s.army_add_unit(1, slot, b);
        let g = s.army_group(1, slot);
        s.group_action_move_to(
            &g,
            DEST,
            QueuePos::New,
            true,
            Angle(0),
            MoveKind::AttackTo,
            true,
        );
        let off = s.ai.armies[1].list[slot].group.off.clone();
        let dests: Vec<Pos> = [a, b]
            .iter()
            .map(|&u| match s.current_order(u).expect("a move order").body {
                Body::Move(m) => m.dest,
                _ => unreachable!("a group move is a move"),
            })
            .collect();
        (off, dests)
    };
    // South of the destination: the bearing to it is north, which is
    // the angle, so the tail does not fire.
    let (aligned, aligned_dests) = run(Pos::new(DEST.x, DEST.y + 0x2000));
    // North of it: the bearing is due south, 180° from the angle.
    let (opposed, opposed_dests) = run(Pos::new(DEST.x, DEST.y - 0x2000));

    assert!(
        aligned.iter().any(|&o| o != (0, 0)),
        "a table of zeroes negates to itself and says nothing: {aligned:?}"
    );
    assert_eq!(
        aligned_dests, opposed_dests,
        "the tail leaves the destinations alone"
    );
    assert_eq!(
        opposed,
        aligned
            .iter()
            .map(|&(x, y)| (-x, -y))
            .collect::<Vec<(i32, i32)>>(),
        "the offsets are negated: {aligned:?} against {opposed:?}"
    );
}

/// **A member `compute_dests` skips keeps the record's offset** (item
/// 4425, `docs/GROUPS.md` §6.4). The store into `GroupData +0x4c`/`+0x24c`
/// sits inside the walk's active-and-on-map test, so a member that is off
/// the map at the layout keeps what the last layout wrote; `compute_form`'s
/// tail then negates all `num` entries, the kept one with them. run1221's
/// army 2 (who 1, record 68) laid out 36 on 3832 and 27 on 4088, with
/// three squads inside: the original's slots 0 to 8 at 4287 are 3832's,
/// where this crate wrote the `Form`'s zero.
#[test]
fn a_member_off_the_map_at_a_layout_keeps_its_record_offset() {
    let run = |second: Pos| {
        let mut s = sim();
        let t = {
            let mut t = UnitType {
                hits: 100,
                combat: combat::Profile {
                    attack: 15,
                    uber_size: 1,
                    x_spacing: 0xc0,
                    y_spacing: 0x180,
                    ..combat::Profile::default()
                },
                ..UnitType::default()
            };
            t.cols.role |= role::ROLE_MILITARY;
            s.add_unit_type(t)
        };
        let from = Pos::new(0x4000, 0x6000);
        let slot = s.init_army(1, None);
        let us: Vec<usize> = (0..3)
            .map(|k| spawn(&mut s, 1, t, Pos::new(from.x + 0x100 * k, from.y)))
            .collect();
        for &u in &us {
            s.army_add_unit(1, slot, u);
        }
        let mv = |s: &mut Sim, dest: Pos| {
            let g = s.army_group(1, slot);
            s.group_action_move_to(
                &g,
                dest,
                QueuePos::New,
                true,
                Angle(0),
                MoveKind::AttackTo,
                true,
            );
            s.ai.armies[1].list[slot].group.off.clone()
        };
        // North of the three: the bearing is the angle, no tail.
        let first = mv(&mut s, Pos::new(0x4000, 0x4000));
        s.units[us[2]].on_map = false;
        (first, mv(&mut s, second))
    };
    // Aligned again: the third keeps its entry as it was.
    let (first, aligned) = run(Pos::new(0x4100, 0x4000));
    assert_ne!(
        first[2],
        (0, 0),
        "a zero entry would say nothing: {first:?}"
    );
    assert_eq!(
        aligned[2], first[2],
        "kept, not the Form's zero: {aligned:?}"
    );
    // Opposed (south, 180° from the angle): the tail negates the kept entry.
    let (first, opposed) = run(Pos::new(0x4000, 0x8000));
    assert_eq!(
        opposed[2],
        (-first[2].0, -first[2].1),
        "kept and negated by the tail: {first:?} against {opposed:?}"
    );
}

/// **The group's cap is a one-pass-lagged minimum, not a minimum**
/// (§18), and the lag is the whole of item 515's residue — a
/// `compute_speed`-shaped model walks the original's own raid at 25
/// on frames it walks at 26.
///
/// Made to fail on purpose three ways: with
/// [`Sim::group_leader_report_speed`] writing `speed` from its own
/// argument rather than from the accumulator, the second row is 26
/// and the sixth is 26; with [`Sim::group_report_speed`] dropping
/// its `<` test, the third row is 25 and the fifth is 30; with it
/// writing only `new_speed`, the fourth row is 26.
#[test]
fn the_group_s_cap_lags_one_pass_behind_what_its_members_report() {
    let mut s = sim();
    let t = fighter(&mut s);
    let fast = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let slow = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    s.units[fast].movement.speed = 26;
    s.units[slow].movement.speed = 25;
    let mut g = group_of(1, &[fast, slow]);
    assert!(s.push_group(&mut g, true), "the pair takes a slot");
    let cap = |s: &Sim| s.group_speed_of(fast);

    // A freshly seated group caps nothing until something reports.
    assert_eq!(cap(&s), 0, "zero is `Group::clear`'s, and caps nothing");

    // **A zero cap is a trap, and it is the original's.**
    // `report_speed` only ever *lowers*, so a follower cannot get a
    // group off zero: the first two frames of a march out of a
    // freshly seated group run uncapped whatever the followers say,
    // and it takes the leader's second publication to seed the pair.
    // That is why [`Sim::group_normalize`] priming the group matters
    // at all — without it, Great Lakes' raid walks its first frames
    // at the raider's own 26.
    s.group_leader_report_speed(&g, 26);
    assert_eq!(cap(&s), 0, "the accumulator was empty, so the cap still is");
    s.group_report_speed(&g, 25);
    assert_eq!(
        cap(&s),
        0,
        "25 is not less than 0, so the report is dropped"
    );

    // Frame 2: the leader publishes the accumulator it restarted at
    // its own speed, and only now does the group cap anything.
    s.group_leader_report_speed(&g, 26);
    assert_eq!(cap(&s), 26, "the leader's own pass, one frame late");

    // And now a follower can drive it down, both halves at once.
    s.group_report_speed(&g, 25);
    assert_eq!(cap(&s), 25, "a report lowers");
    s.group_report_speed(&g, 30);
    assert_eq!(cap(&s), 25, "and never raises: 30 is not less than 25");

    // Frame 3: the leader publishes the pass the follower reported
    // into, so the cap **stays** at 25 while the accumulator
    // restarts at 26.
    s.group_leader_report_speed(&g, 26);
    assert_eq!(cap(&s), 25, "the pass the follower reported into");

    // Frame 4, with the follower no longer reporting — it has
    // arrived, or it is fighting rather than marching. **Now** the
    // cap drifts back up, one frame late. This is the row a
    // `compute_speed`-shaped model gets wrong, and it is five frames
    // of Great Lakes' raid.
    s.group_leader_report_speed(&g, 26);
    assert_eq!(cap(&s), 26, "no report, so the leader's own speed again");
}

/// **`Group::normalize`'s tail puts the cap back on its leader**
/// (§18) — the site that primes a group before its first march, and
/// the reason the first frame of Great Lakes' raid is capped rather
/// than running at the raider's own speed.
///
/// The leader is `find_leader`'s, so the **slow** type leads here
/// only because its `type_cat` is lower; made to fail by giving both
/// types the same category, which hands the lead to the first member
/// of the list and the cap to 26.
#[test]
fn normalizing_a_group_puts_its_cap_back_on_its_leader() {
    use crate::combat::mask;
    let mut s = sim();
    // Mounted outranks foot in `type_cat`, so the mounted type
    // leads whichever order the list is in.
    let foot = typed(&mut s, mask::FOOT, 0);
    let horse = typed(&mut s, mask::MOUNTED, 0);
    let fast = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let slow = spawn(&mut s, 1, horse, Pos::new(0x1100, 0x1000));
    s.units[fast].movement.speed = 26;
    s.units[slow].movement.speed = 25;
    let mut g = group_of(1, &[fast, slow]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(
        s.group_find_leader(&g),
        Some(slow),
        "the mounted type leads on `type_cat`, not on list order"
    );
    // Walk the cap up the way a march does, then normalize.
    s.group_leader_report_speed(&g, 26);
    s.group_leader_report_speed(&g, 26);
    assert_eq!(s.group_speed_of(fast), 26);
    s.group_normalize(&mut g);
    assert_eq!(
        s.group_speed_of(fast),
        25,
        "`compute_speed` is the leader's own speed, and it is the slow one"
    );
    assert_eq!(
        s.gstate(&g).map(|st| st.new_speed),
        Some(25),
        "and it writes both halves of the pair"
    );
}

/// **`Groups::process` resets one pool slot a frame, and the slot is
/// the frame mod 64** (§19). This is the writer §18 did not count:
/// Great Lakes' raid is player 1's slot 1, `group 65`, and the frame
/// its cap goes back to the slow squad's 25 is 10241 — `65 mod 64`'s —
/// with nobody in the group able to report.
///
/// Made to fail on purpose three ways: with the cursor one frame late
/// (`frame − 1`) the cap is still 26 after 10241; with the pass
/// removed from nowhere but here, the same; with the reset writing
/// only `speed`, the last row's `new_speed` is 26.
#[test]
fn groups_process_resets_one_pool_slot_a_frame_on_the_frame_mod_64() {
    use crate::combat::mask;
    let mut s = sim();
    let foot = typed(&mut s, mask::FOOT, 0);
    let horse = typed(&mut s, mask::MOUNTED, 0);
    let fast = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let slow = spawn(&mut s, 1, horse, Pos::new(0x1100, 0x1000));
    s.units[fast].movement.speed = 26;
    s.units[slow].movement.speed = 25;
    let mut g = group_of(1, &[fast, slow]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(
        s.pool_group_of(fast),
        65,
        "a player's first push skips `last_group`'s initial slot 0"
    );
    // A march's reports walk the cap up to the leader's own 26 …
    s.group_leader_report_speed(&g, 26);
    s.group_leader_report_speed(&g, 26);
    assert_eq!(s.group_speed_of(fast), 26);
    // … and a pass on any other slot leaves it there.
    s.groups_process(10_240);
    assert_eq!(s.group_speed_of(fast), 26, "10240 is slot 0's frame");
    // 10241 is slot 1's: the cap goes back to `find_leader`'s speed,
    // the slow squad's, both halves.
    s.groups_process(10_241);
    assert_eq!(s.group_speed_of(fast), 25, "10241 is `65 mod 64`'s frame");
    assert_eq!(s.gstate(&g).map(|st| st.new_speed), Some(25));
    // And the next frame for the slot is 64 later.
    s.group_leader_report_speed(&g, 26);
    s.group_leader_report_speed(&g, 26);
    for f in 10_242..10_305 {
        s.groups_process(f);
    }
    assert_eq!(s.group_speed_of(fast), 26, "no reset between");
    s.groups_process(10_305);
    assert_eq!(s.group_speed_of(fast), 25, "and one at 10305");
}

/// **A pushed group's prune takes the per-member arrays with it**
/// (`normalize@00711540`'s inner loop shifts `off`, `curr` and `angles`
/// over the member it drops, item 1776): chapter fifty-three's pool slot
/// 1 on 962 held a member the original had dropped, and its `off`,
/// `curr` and `angle` rows parted one slot out.
///
/// Made to fail with the shift removed: the arrays keep three entries.
#[test]
fn a_pushed_group_s_prune_shifts_its_per_member_arrays() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let mut g = group_of(1, &[a, b, c]);
    assert!(s.push_group(&mut g, true));
    let slot = s.pool_group_of(a);
    let i = s.orders.pushed.len() - 1;
    let st = &mut s.orders.pushed[i].state;
    st.off = vec![(1, 1), (2, 2), (3, 3)];
    st.curr = vec![Pos::new(10, 10), Pos::new(20, 20), Pos::new(30, 30)];
    st.angles = vec![1, 2, 3];
    s.units[b].group_ptr = None;
    s.groups_process(slot);
    let p = &s.orders.pushed[i];
    assert_eq!(p.list, vec![a, c]);
    assert_eq!(p.state.off, vec![(1, 1), (3, 3)]);
    assert_eq!(p.state.curr, vec![Pos::new(10, 10), Pos::new(30, 30)]);
    assert_eq!(p.state.angles, vec![1, 3]);
}

/// **`push_group`'s numbering** (§3.1, §3.2, §19): a group equal to
/// `last_group`'s reuses it, anything else takes the lowest empty slot
/// that is not `last_group` — which is how Great Lakes' scout walks
/// 65 → 64 → 66 across its pushes while one slot is held elsewhere.
///
/// Made to fail on purpose twice: without the `last_group` exclusion
/// the first push is 64; without the equality reuse the second is 64.
#[test]
fn a_push_takes_the_lowest_empty_slot_that_is_not_the_last() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let push = |s: &mut Sim, list: &[usize]| {
        let mut g = group_of(1, list);
        assert!(s.push_group(&mut g, true));
        s.pool_group_of(list[0])
    };
    assert_eq!(push(&mut s, &[a]), 65, "slot 0 is `last_group` at start");
    assert_eq!(push(&mut s, &[a]), 65, "the same group again reuses it");
    assert_eq!(push(&mut s, &[b, c]), 64, "slot 0 is free and not the last");
    assert_eq!(
        push(&mut s, &[a]),
        66,
        "65 is not the last now, but `a` still holds it — and it leaves"
    );
    assert_eq!(push(&mut s, &[b]), 65, "65 emptied when `a` left it");
}

#[test]
fn push_group_refuses_a_singleton_unless_forced() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let mut one = group_of(1, &[a]);
    assert!(
        !s.push_group(&mut one, false),
        "a group of fewer than two takes no slot without force"
    );
    assert!(s.push_group(&mut one, true), "Army::add_unit forces it");
    assert_eq!(one.pushed, Some(0), "and the forced push names its slot");
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    assert!(s.push_group(&mut group_of(1, &[a, b]), false));
}

/// **`get_num` of an empty group zeroes its origin and normalizes
/// nothing; the slot scan calls it on every slot it reaches** (twenty-
/// fourth pass, groups 13 and 14; A9 rows 12 and 15). A slot of one to
/// three members that the scan passes has its speed pair reset to its
/// leader's, and an emptied slot keeps its speed while its `(ox, oy)`
/// goes to zero.
#[test]
fn the_slot_scan_calls_get_num_on_every_slot_it_reaches() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut first = group_of(1, &[a, b]);
    assert!(s.push_group(&mut first, true));
    let slot = first.pushed.expect("seated");
    let pool = s.orders.pushed[slot].state.pool;
    // The slot's record goes stale: the scan must price it again.
    s.orders.pushed[slot].state.speed = 99;
    s.orders.pushed[slot].state.new_speed = 99;
    // Slot 0 is `last_group`, so the walk goes past it to this slot and
    // on to the first open one.
    s.orders.last_group[1] = 0;
    let open = s.open_slot(1);
    assert_ne!(Some(open), pool, "a seated slot of two is not open");
    let leader = s.units[a].movement.speed;
    assert_eq!(
        s.orders.pushed[slot].state.speed, leader,
        "normalized by get_num"
    );
    // An emptied seat: speed stands, origin zeroed, no normalize.
    s.orders.pushed[slot].list.clear();
    s.orders.pushed[slot].state.speed = 7;
    s.orders.pushed[slot].state.o = Pos::new(5, 5);
    let seat = Seat::Pushed(slot);
    assert_eq!(s.seat_get_num(seat), 0);
    assert_eq!(s.orders.pushed[slot].state.o, Pos::new(0, 0));
    assert_eq!(
        s.orders.pushed[slot].state.speed, 7,
        "no normalize on an empty arm"
    );
}

/// **A push zeroes the origin of an emptied last slot** (item 4255,
/// `docs/GROUPS.md` §36.2): `Group::equals_group@00708000` calls vslot
/// `+0x4`, `Group::get_num`, on `last_group`'s record after normalizing it,
/// and an empty record's `num < 1` arm zeroes `ox`/`oy`. The minted game's
/// slot 67, emptied of `1/39..1/41` after its move on 8171, reads 30552/21144
/// on run1597's 8205 and 0/0 on 8206, where player 1 pushes into slot 65.
#[test]
fn a_push_zeroes_the_origin_of_an_emptied_last_slot() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut first = group_of(1, &[a, b]);
    assert!(s.push_group(&mut first, true));
    let slot = first.pushed.expect("seated");
    let pool = s.orders.pushed[slot].state.pool.expect("a pool slot");
    assert_eq!(s.orders.last_group[1], pool, "the push is the last group");
    s.orders.pushed[slot].state.o = Pos::new(30552, 21144);
    // Its members leave it: the record keeps its origin until asked.
    s.orders.pushed[slot].list.clear();
    let c = spawn(&mut s, 1, t, Pos::new(0x2000, 0x1000));
    let d = spawn(&mut s, 1, t, Pos::new(0x2100, 0x1000));
    let mut second = group_of(1, &[c, d]);
    assert!(s.push_group(&mut second, false));
    let at = |s: &Sim| {
        s.orders
            .pushed
            .iter()
            .find(|x| x.who == 1 && x.state.pool == Some(pool))
            .map(|x| x.state.o)
    };
    assert_ne!(
        second.pushed.and_then(|i| s.orders.pushed[i].state.pool),
        Some(pool)
    );
    assert_eq!(
        at(&s),
        Some(Pos::new(0, 0)),
        "equals_group's get_num zeroed it"
    );
}

/// **`Group::add` ORs its new member's role** (item 4258, `docs/GROUPS.md`
/// §3.4): the in-use arm of `Group::add@00714350` ORs the member's type
/// `role` into `+0x34` as it lists it, with no `find_role` — so a seated
/// group of four or more, whose `get_num` does not normalize, still takes
/// the new type's bits. The minted game's army 1/1 (record 64), 18
/// Longbowmen, takes three Hoplites (TI 132) on 9809: theirs reads `role` 0x150c00
/// on 9809 and 0x150c03 on 9810 (run1597).
#[test]
fn a_seated_add_ors_the_member_s_role() {
    let mut s = sim();
    let t = fighter(&mut s);
    let mut pike = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    pike.cols.role |= role::ROLE_MILITARY | role::ROLE_HOPLITE | role::ROLE_MELEE;
    let p = s.add_unit_type(pike);
    let members: Vec<usize> = (0..4)
        .map(|i| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x100 * i, 0x1000)))
        .collect();
    let mut g = group_of(1, &members);
    assert!(s.push_group(&mut g, true));
    let slot = g.pushed.expect("seated");
    let base = s.tables.unit_types[t].cols.role;
    s.orders.pushed[slot].state.role = base;
    let n = spawn(&mut s, 1, p, Pos::new(0x2000, 0x1000));
    s.seat_add(Seat::Pushed(slot), n, false, false);
    assert!(s.orders.pushed[slot].list.contains(&n), "listed");
    assert_eq!(
        s.orders.pushed[slot].state.role,
        base | s.tables.unit_types[p].cols.role,
        "Group::add ORed the new member's role"
    );
}

/// **A `QUEUE_FIRST` move normalizes its record** (item 4231): the arm asks
/// `this` for `get_num_cap` between `set_up_insert` and `action_halt`
/// (`action_move_near@00704990`, `704ebe`), and on a record with an `id`
/// and fewer than four members that is `normalize` whole — so a slot just
/// copied from a cleared one takes its member's `role` and its leader's
/// speed before the move is laid out. The minted game's Scout `1/0`,
/// pushed onto slot 65 by `Unit::get_goody_box` on 2745, reads `role`
/// 0x40110 and `speed`/`new_speed` 34 on run1588's packet.
#[test]
fn a_queue_first_move_normalizes_its_record() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    let slot = g.pushed.expect("seated");
    // As `copy_group` leaves a slot a cleared record held: `role` and
    // `new_speed` the previous occupant's 0, `speed` the stack group's 0.
    let st = &mut s.orders.pushed[slot].state;
    st.role = 0;
    st.speed = 0;
    st.new_speed = 0;
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::First,
        false,
        Angle(0),
        MoveKind::ExploreTo,
        false,
    );
    let st = &s.orders.pushed[slot].state;
    assert_eq!(st.role, s.tables.unit_types[t].cols.role, "find_role ran");
    let leader = s.units[a].movement.speed;
    assert_ne!(leader, 0);
    assert_eq!(
        (st.speed, st.new_speed),
        (leader, leader),
        "the speed tail ran"
    );
}

/// **The cross-region arm re-points its member** (group 15; A9 row 34):
/// a listed member whose `+0x80` named another slot names this group
/// after the arm; an unseated group writes nothing.
#[test]
fn the_cross_region_arm_re_points_a_stale_member() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut g = group_of(1, &[a, b]);
    assert!(s.push_group(&mut g, true));
    let pool = s.gstate(&g).and_then(|st| st.pool).expect("seated");
    s.units[b].group_ptr = Some(pool + 1);
    s.repoint_member(&g, b);
    assert_eq!(s.units[b].group_ptr, Some(pool));
    let loose = group_of(1, &[a]);
    s.units[a].group_ptr = Some(40);
    s.repoint_member(&loose, a);
    assert_eq!(s.units[a].group_ptr, Some(40), "no seat, no id");
}

/// **A pushed slot's own state** (item 1457, `docs/GROUPS.md` §36): a
/// stack group's point is `Group::clear`'s (0, 0), which `copy_group`
/// carries into the slot; and every push opens with `equals_group`'s
/// normalize of the last pushed slot, whose tail sets its speed to its
/// leader's. Made to fail by copying the default's (−1, −1), or by
/// skipping the normalize (the speed stays 0).
#[test]
fn a_pushed_slot_starts_at_the_origin_and_the_next_push_prices_it() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x4000, 0x4000));
    let d = spawn(&mut s, 1, t, Pos::new(0x4100, 0x4000));
    let mut first = group_of(1, &[a, b]);
    assert!(s.push_group(&mut first, true));
    let slot = first.pushed.expect("seated");
    assert_eq!(s.orders.pushed[slot].state.o, Pos::new(0, 0));
    assert_eq!(
        s.orders.pushed[slot].state.speed, 0,
        "a copy carries no speed"
    );
    let mut second = group_of(1, &[c, d]);
    assert!(s.push_group(&mut second, true));
    let leader = s.units[a].movement.speed;
    assert!(leader > 0);
    assert_eq!(
        s.orders.pushed[slot].state.speed, leader,
        "the second push normalized the first slot"
    );
}

/// **A pushed group is still a group the next frame** — the pool
/// slot item 465 gave `push_group`, and the reason Great Lakes'
/// probe can march in formation at all.
///
/// The probe (`docs/ARMY.md` §12) pushes six of the army's raiders
/// out of army 1 on frame 8186 and the dump carries them on
/// `group 65` for the next two thousand blocks. With one slot and no
/// record the scout's next `go_to` overwrote them — eleven times
/// before the word — so `do_group_move` could not run on them and
/// the whole follower arm was dead code on the only capture that
/// reaches it (`docs/ORDERS.md` §16).
///
/// **Made to fail on purpose**: with `pushed` back to one slot the
/// second push takes the first group's seat and `group_of` answers
/// `None` for `a` and `b`.
#[test]
fn a_pushed_group_outlives_the_next_push() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x4000, 0x4000));
    let mut first = group_of(1, &[a, b]);
    assert!(s.push_group(&mut first, true));
    let mut second = group_of(1, &[c]);
    assert!(s.push_group(&mut second, true));
    assert_eq!(
        (first.pushed, second.pushed),
        (Some(0), Some(1)),
        "two live groups take two slots"
    );
    assert_eq!(
        s.group_of(a).map(|g| g.list),
        Some(vec![a, b]),
        "the first group is still the first group's"
    );
    assert_eq!(
        s.group_of(c).map(|g| g.list),
        Some(vec![c]),
        "and the second is its own"
    );
    // `Groups::get_open_slot` (§3.1, §28.4): a slot whose `get_num`
    // is zero is taken before a new one — but never `last_group`, and
    // the dead group's slot is `last_group` until another push moves
    // it. So the third push takes a fresh slot, and the fourth
    // recycles the dead one.
    s.units[c].health = 0;
    let d = spawn(&mut s, 1, t, Pos::new(0x5000, 0x5000));
    let mut third = group_of(1, &[d]);
    assert!(s.push_group(&mut third, true));
    assert_eq!(third.pushed, Some(2), "`last_group` is not recycled");
    let e = spawn(&mut s, 1, t, Pos::new(0x6000, 0x6000));
    let mut fourth = group_of(1, &[e]);
    assert!(s.push_group(&mut fourth, true));
    assert_eq!(fourth.pushed, Some(1), "the dead group's slot is recycled");
    assert_eq!(s.orders.pushed.len(), 3, "and the pool does not grow");
}

/// **A seated group's move is a `GroupMoveOrder`, and an in-danger
/// member's is not** — §6.6 step 6's gate as the original states it
/// (`705f00`-`705f61`), which has no army test in it at all.
///
/// This crate carried one — `g.army.is_some()` — for four months,
/// and it was standing in for the wrong thing: what the original
/// exempts a `Unit::go_to` group by is `unit_masks & 4`, which
/// `go_to_unit@005f78c0` sets over the whole squad one line above
/// the walk. Both halves are asserted here, because dropping the
/// army test without carrying the bit collapses Great Lakes' word to
/// **6994** — the second squad's own walk to the army, which is a
/// `go_to` (`docs/ORDERS.md` §16).
#[test]
fn a_pushed_group_marches_unless_its_member_is_in_danger() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut g = group_of(1, &[a, b]);
    assert!(s.push_group(&mut g, true));
    s.group_action_move_to(
        &g,
        Pos::new(0x8000, 0x8000),
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        false,
    );
    let grouped = |s: &Sim, u: usize| match s.current_order(u).expect("a move").body {
        Body::Move(m) => m.group.is_some(),
        _ => unreachable!("a move is a move"),
    };
    assert!(
        grouped(&s, a) && grouped(&s, b),
        "a seated group of two on a MOVE_TO marches in formation"
    );
    // And the same group with one member marked: only that member
    // falls back to a plain move.
    s.units[a].in_danger = true;
    s.group_action_move_to(
        &g,
        Pos::new(0x2000, 0x8000),
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        false,
    );
    assert_eq!(
        (grouped(&s, a), grouped(&s, b)),
        (false, true),
        "`unit_masks & 4` is a per-member exemption, not the group's"
    );
}

/// **A pushed group takes its members out of the army** — §3.2's
/// third bullet (`docs/ARMY.md` §3.4), which the first reading had
/// right and no implementation carried until item 350.
///
/// Great Lakes is the case: §12's probe pushes two of the army's
/// units, `Group::add` brings both squads, and the original's army
/// issues every later order to the nine that are left. Here the
/// fixture is the same shape at two units — push one of them, and the
/// army is one unit, one captain, one standard once `Army::normalize`
/// has run. **Not before** (item 5235, `docs/RECGAME.md` §114): the
/// kill calls into no `Army`, so the counts are the last normalize's
/// until the next.
#[test]
fn a_pushed_group_takes_its_members_out_of_the_army() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    assert_eq!(
        (
            s.ai.armies[1].list[slot].units.clone(),
            s.ai.armies[1].list[slot].num_captains
        ),
        (vec![a, b], 2),
        "the army's one group holds both"
    );
    // `push_group(force = 1)`, the probe's own call.
    assert!(s.push_group(&mut group_of(1, &[a]), true));
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![b],
        "the pushed member is killed out of the army's group"
    );
    assert_eq!(
        s.ai.armies[1].list[slot].num_units, 2,
        "the kill leaves the army's count"
    );
    s.army_normalize(1, slot);
    assert_eq!(
        (
            s.ai.armies[1].list[slot].num_units,
            s.ai.armies[1].list[slot].num_captains,
            s.ai.armies[1].list[slot].num_standard
        ),
        (1, 1, 1),
        "and `Army::normalize` recounts what is left"
    );
    // A group the army never held leaves it alone.
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    assert!(s.push_group(&mut group_of(1, &[c]), true));
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![b],
        "a non-member's push is not the army's business"
    );
}

/// **A push kills its member off the seat on the index that lists it**
/// (item 5268, `docs/RECGAME.md` §147): `Groups::push_group@0070f9e0`'s
/// second walk calls `Group::kill` on `groups[+0x80]`, the index's one
/// record, and a kill that empties it runs `clear(-1)`. Here a closed
/// army's record sits on its index as a [`Pushed`] orphan listing one
/// member, behind a valid, unlinked army whose own list on that index is
/// empty, the seat [`Sim::pool_seat`] answers first. Row 106's who=5
/// `5/129` (TI 58), alone on record 323, is pushed onto record 322 on
/// 10218: run2469 prints 323 `num` 0, `stamp` 10218, `order_num` 0 on
/// 10219, where ours kept `num` 1 and `order_num` 13.
#[test]
fn a_push_kills_its_member_off_the_orphan_behind_an_empty_army_on_its_index() {
    let mut s = sim();
    let t = fighter(&mut s);
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, c);
    s.army_normalize(1, slot);
    let pool = s.ai.armies[1].list[slot].group.pool.expect("seated");
    assert_eq!(s.units[c].group_ptr, Some(pool));
    // The record moves to its index's orphan seat, listing `c`; the army
    // stays valid on the index, unlinked and listing nobody.
    s.ai.armies[1].list[slot].group.order_num = 13;
    let mut st = s.ai.armies[1].list[slot].group.clone();
    st.unlinked = true;
    let older = st.stamp;
    s.seat_orphan(1, vec![c], st);
    s.ai.armies[1].list[slot].units.clear();
    s.ai.armies[1].list[slot].group.unlinked = true;
    // The army's copy is the newer: at a tie the orphan holds the index
    // (item 5274, `docs/RECGAME.md` §153), and this test is the kill
    // behind the seat that answers first.
    s.ai.armies[1].list[slot].group.stamp = older + 1;
    assert_eq!(
        s.pool_seat(1, pool),
        Some(Seat::Army(1, slot)),
        "the empty army answers the index first"
    );
    s.frame = 10218;
    // The player's last push was elsewhere, so `c` takes an open index.
    s.orders.last_group[1] = 40;
    let mut g = group_of(1, &[c]);
    assert!(s.push_group(&mut g, true));
    let to = s.units[c].group_ptr.expect("pushed");
    assert_ne!(to, pool, "another index");
    let orphan = s
        .orders
        .pushed
        .iter()
        .find(|x| x.who == 1 && x.state.pool == Some(pool))
        .expect("the index's orphan");
    assert!(orphan.list.is_empty(), "the kill takes `c` off the orphan");
    assert_eq!(
        (orphan.state.stamp, orphan.state.order_num),
        (10218, 0),
        "and the emptied record is cleared"
    );
}

/// **A push onto an emptied army's slot is one record, the army's** (item
/// 4746, `docs/RECGAME.md` §14.4): `get_open_slot` hands out the slot of a
/// valid army that has lost every member and not recounted, and
/// `copy_group` writes that slot's one `Group`, whose `army` (`+0x8`)
/// still names the army. So the pusher's next writes — `action_move_near`'s
/// `order_num` and `(ox, oy)` — are the army's record and the record the
/// groups line prints. Row 88's who=2 army 3 (slot 11, record 139) loses
/// its two members on 4362 and the Despot `2/150`'s push and move land
/// there: run1846 prints `order_num` 7 and `(ox, oy)` (38952, 25752) on
/// 4363, where a second copy in a `Pushed` entry left the army's at 6 and
/// (0, 0).
#[test]
fn a_push_onto_an_emptied_army_slot_is_one_record_the_army_s() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    s.army_normalize(1, slot);
    let pool = s.ai.armies[1].list[slot].group.pool.expect("seated");
    s.ai.armies[1].list[slot].group.order_num = 6;
    // Both members die; the army's list empties, its count stands.
    for u in [a, b] {
        s.units[u].health = 0;
    }
    s.ai.armies[1].list[slot].units.clear();
    assert_ne!(s.ai.armies[1].list[slot].num_units, 0, "not recounted");
    // `get_open_slot` takes the first open slot that is not `last_group`:
    // slot 0 is passed by, and the army's emptied slot is next.
    s.orders.last_group[1] = 0;
    assert_eq!(pool, 1, "the army's slot follows slot 0");
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let mut g = group_of(1, &[c]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(s.units[c].group_ptr, Some(pool), "the army's slot");
    assert_eq!(g.army, Some(slot), "the handle is the army's seat");
    assert!(
        !s.orders
            .pushed
            .iter()
            .any(|x| x.who == 1 && x.state.pool == Some(pool)),
        "no second record names the slot"
    );
    assert_eq!(s.ai.armies[1].list[slot].units, vec![c]);
    // The pusher's move: `order_num` and the origin.
    let to = Pos::new(38952, 25752);
    s.bump_order_num(&g);
    s.record_move(
        &g,
        to,
        crate::movement::Angle(0x6e47_0000),
        crate::orders::QueuePos::New,
    );
    let st = &s.ai.armies[1].list[slot].group;
    assert_eq!((st.order_num, st.o), (7, to), "the army's record");
    // And the groups line prints that record: `army`, `order_num`, `ox`, `oy`.
    let line = s.checksum_groups();
    let r = line
        .ranges
        .iter()
        .find(|r| r.record == 64 + i16::from(pool) && r.field == "id..march")
        .expect("the slot's record");
    let word = |off: usize| i32::from_le_bytes(r.bytes[off - 4..off].try_into().unwrap());
    let army = i32::from(s.ai.armies[1].list[slot].army);
    assert_eq!(
        (word(0x8), word(0x2c), word(0x18), word(0x1c)),
        (army, 7, to.x, to.y),
        "the printed record"
    );
}

/// **A cleared record a member joins names its player, and keeps it
/// when a prune empties it again** (item 4988, `docs/RECGAME.md` §18.3):
/// `Group::clear@00713e80` writes `who` (`+0x4a`) 0 and `army` −1,
/// `Group::add@00714350:22` writes `who` back whenever its `get_num` reads
/// 0 and leaves `army`, and `Group::normalize` writes neither. Row 86's
/// who=2 slot 4 (record 132) is emptied of `2/184` and takes `2/182` on
/// 8936; `2/182` is pruned on 8964 and run1958 prints `who` 2, `army` −1,
/// `num` 0 on 8965.
#[test]
fn a_cleared_record_a_member_joins_keeps_its_player_when_pruned_empty() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    let i = g.pushed.expect("a pushed seat");
    let pool = s.orders.pushed[i].state.pool.expect("a slot");
    let seat = Seat::Pushed(i);
    let who_at = |s: &Sim| {
        let line = s.checksum_groups();
        let r = line
            .ranges
            .iter()
            .find(|r| r.record == 64 + i16::from(pool) && r.field == "id..march")
            .expect("the slot's record");
        let army = i32::from_le_bytes(r.bytes[4..8].try_into().unwrap());
        let num = i32::from_le_bytes(r.bytes[8..12].try_into().unwrap());
        (army, num, r.bytes[0x4a - 4])
    };
    // `Group::kill` empties it: `clear(-1)`, `who` 0.
    s.seat_kill(seat, a, false, false);
    assert_eq!(who_at(&s), (-1, 0, 0), "cleared");
    // A member joins through the record's own `Group::add`: `who` 1.
    s.seat_add(seat, b, false, false);
    assert_eq!(who_at(&s), (-1, 1, 1), "joined");
    // It dies and the prune empties the record: `who` stands.
    s.units[b].health = 0;
    s.seat_get_num(seat);
    assert!(s.orders.pushed[i].list.is_empty(), "pruned");
    assert_eq!(who_at(&s), (-1, 0, 1), "pruned, the player stands");
}

/// **A find normalizes the record its unit's `+0x80` names, every member
/// dead** (item 5209, `docs/RECGAME.md` §88): `find_nearby_target+0xbd8`
/// normalizes `groups[+0x80]` with no test on the record, so a unit the
/// record does not list still prunes it. Row 45's `2/22` (TI 133) names
/// who=2 slot 2 (record 130) on 22113, whose one member `2/26` died on
/// 22104; run2402 prints `num` 0, `role` 0 on 22114.
#[test]
fn a_find_normalizes_its_slot_s_record_when_every_member_is_dead() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    let i = g.pushed.expect("a pushed seat");
    let pool = s.orders.pushed[i].state.pool.expect("a slot");
    // `c` names the slot and the record does not list it.
    s.units[c].group_ptr = Some(pool);
    s.orders.pushed[i].state.role = 0x50803;
    s.units[a].health = 0;
    assert_eq!(
        s.seat_of(c),
        None,
        "no seat lists c, none has a live member"
    );
    s.nearby_normalize(c);
    assert!(
        s.orders.pushed[i].list.is_empty(),
        "the dead member is pruned"
    );
    assert_eq!(
        s.orders.pushed[i].state.role, 0,
        "find_role on the empty record"
    );
}

/// **A squad pushed out of an army leaves the army record's `role`**
/// (item 4551, `docs/GROUPS.md` §3.4): `Group::kill@00714110` shifts the
/// list, stamps and runs the speed tail, and calls no `find_role`, so the
/// record keeps the leaving squad's bits until its next normalize. Row
/// 103's who=2 army 1 (record 131) loses an Infantry to a disembark's
/// push on 2556 and reads 0x150d00 on 2557 on run1783.
#[test]
fn a_squad_pushed_out_of_an_army_leaves_the_record_s_role() {
    let mut s = sim();
    let t = fighter(&mut s);
    let mut foot = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    foot.cols.role |= role::ROLE_MILITARY | role::ROLE_FOOT | role::ROLE_INFANTRY;
    let f = s.add_unit_type(foot);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, f, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, slot, u);
    }
    s.army_normalize(1, slot);
    let both = s.tables.unit_types[t].cols.role | s.tables.unit_types[f].cols.role;
    assert_eq!(s.ai.armies[1].list[slot].group.role, both, "find_role");
    assert!(s.push_group(&mut group_of(1, &[c]), true));
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b], "c left");
    assert_eq!(
        s.ai.armies[1].list[slot].group.role, both,
        "Group::kill left the record's role"
    );
    s.army_normalize(1, slot);
    assert_eq!(
        s.ai.armies[1].list[slot].group.role, s.tables.unit_types[t].cols.role,
        "the next normalize re-roles it"
    );
}

/// **A squad an empty army's join takes leaves its old army's `role`**
/// (item 4948, `docs/RECGAME.md` §18.2): `Army::add_unit@006f9f40`'s push
/// arm hands the stack group to `push_group`, whose second walk takes the
/// squad out of the group its `+0x80` names through `Group::kill@00714110`,
/// and no `find_role` runs. Row 46's Phalanx `1/212` (TI 133) leaves
/// who=1's army 2 (record 64) for army 3 on 11412; run1938 reads `role`
/// 0x150d0f on 11413, the Phalanx's `ROLE_HOPLITE` still in it.
#[test]
fn a_squad_an_empty_army_takes_leaves_its_old_army_s_role() {
    let mut s = sim();
    let t = fighter(&mut s);
    let mut foot = UnitType {
        hits: 100,
        combat: combat::Profile {
            attack: 15,
            uber_size: 1,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    foot.cols.role |= role::ROLE_MILITARY | role::ROLE_FOOT | role::ROLE_HOPLITE;
    let f = s.add_unit_type(foot);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, f, Pos::new(0x1200, 0x1000));
    let old = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, old, u);
    }
    s.army_normalize(1, old);
    let both = s.tables.unit_types[t].cols.role | s.tables.unit_types[f].cols.role;
    assert_eq!(s.ai.armies[1].list[old].group.role, both, "find_role");
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, c);
    assert_eq!(s.ai.armies[1].list[old].units, vec![a, b], "c left");
    assert_eq!(s.ai.armies[1].list[new].units, vec![c], "c joined");
    assert_eq!(
        s.ai.armies[1].list[old].group.role, both,
        "Group::kill left the old record's role"
    );
    s.army_normalize(1, old);
    assert_eq!(
        s.ai.armies[1].list[old].group.role, s.tables.unit_types[t].cols.role,
        "the next normalize re-roles it"
    );
}

/// **A member that stays keeps its own slot** (item 1171,
/// `docs/GROUPS.md` §30.3): `Group::kill@00714110` shifts the four
/// offset arrays and the angle byte down with the list, so the
/// formation a follower reads at its new index is still its own.
///
/// Great Sahara's frame 14586 is the case: six members of army group
/// 64 leave for group 68, and `1/52`, listed eighth and now fifth,
/// walked to the fifth *old* slot — `1/47`'s — and stood.
///
/// **Made to fail on purpose**: with `kill_from_named` back to a
/// retain on the list alone, `b` reads `a`'s offset.
#[test]
fn a_member_leaving_an_army_group_takes_its_slot_with_it() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, slot, u);
    }
    let st = &mut s.ai.armies[1].list[slot].group;
    st.off = vec![(1, 1), (2, 2), (3, 3)];
    st.curr = vec![Pos::new(10, 10), Pos::new(20, 20), Pos::new(30, 30)];
    st.angles = vec![1, 2, 3];
    assert!(s.push_group(&mut group_of(1, &[a]), true));
    let st = &s.ai.armies[1].list[slot].group;
    assert_eq!(s.ai.armies[1].list[slot].units, vec![b, c], "`a` left");
    assert_eq!(
        (st.off.clone(), st.curr.clone(), st.angles.clone()),
        (
            vec![(2, 2), (3, 3)],
            vec![Pos::new(20, 20), Pos::new(30, 30)],
            vec![2, 3]
        ),
        "the arrays shift with the list"
    );
    let g = s.group_of(b).expect("`b` is still the army's");
    assert_eq!(
        s.group_slot_point(&g, b, 0),
        Some(Pos::new(0x1100 + 20, 0x1000 + 20)),
        "and `b`, now first, reads its own slot"
    );
}

/// **A member that takes the formation over turns it by its waypoint**
/// (item 1206, `docs/GROUPS.md` §6.8): `refresh_group_order`'s tail is
/// `update_positions` whole (`713b94: call 0x713810`), so when the
/// taking member's move has a waypoint the table points at it, not
/// along the member's heading. Great Sahara's 17493 is the case: `1/51`
/// leaves army group 64, `1/62` takes it over standing, and the dumped
/// `curr` is `find_angle` to `1/62`'s waypoint, 2.5° off its heading.
///
/// **Made to fail on purpose**: with the tail back to a turn by
/// `movement.heading`, the table is the heading's.
#[test]
fn a_member_taking_the_formation_over_turns_it_by_its_waypoint() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    // run457's 17493, `1/62`: heading −615972864, waypoint (−7, −6)
    // off its own square.
    let here = s.units[b].pos;
    let wp = Pos::new(here.x - 7, here.y - 6);
    s.units[b].movement.heading = Angle(-615_972_864);
    for o in &mut s.units[b].orders {
        if let Some(m) = o.move_mut() {
            m.has_waypoint = true;
            m.waypoint = wp;
        }
    }
    let i = g.list.iter().position(|&u| u == b).expect("b is listed");
    s.ai.armies[1].list[slot].group.off = if i == 0 {
        vec![(0, 0), (21, 0)]
    } else {
        vec![(21, 0), (0, 0)]
    };
    assert!(s.group_refresh_order(&g, b));
    let st = &s.ai.armies[1].list[slot].group;
    let theta = find_angle(-7, -6);
    assert_eq!(theta, Angle(-586_678_272), "the bearing run457 dumps");
    assert_eq!(
        st.curr,
        Sim::form_update_positions(&st.off, theta),
        "the table turns by the waypoint's bearing"
    );
    assert_ne!(
        st.curr,
        Sim::form_update_positions(&st.off, Angle(-615_972_864)),
        "and not by the heading"
    );
}

/// **A refresh slides by the taker's own `form_id`, read after the
/// prune** (item 4763, `docs/GROUPS.md` §6.8): `refresh_group_order`
/// reads the current group order's `+0x10` (`713ac0`) and indexes the
/// table `normalize` has just shifted. `do_group_move` wrote that
/// `form_id` from the list before the prune, so a member past a dead one
/// reads its successor's slot; the last member reads the entry the
/// fixed array still holds past the shortened list. Row 93's army 1 on
/// 4645 (run1799): `1/69` leaves, `1/17` takes the block with `form_id`
/// 31, and the table slides by `1/53`'s (18, 15), not `1/17`'s (0, 39).
///
/// **Made to fail on purpose**: with the slot searched in the pruned
/// list, `b` sits at the origin and the slide is its own.
#[test]
fn a_refresh_slides_by_the_taker_s_form_id_after_the_prune() {
    // After the prune the table is `[(0, 0), (9, 24), (18, 24)]`. `us[2]`
    // (`form_id` 2) reads `us[3]`'s (18, 24) where its own slot is (9, 24);
    // `us[3]` (`form_id` 3, past the list) reads the pre-prune entry the
    // array still holds, the same (18, 24), where a bounds miss would
    // leave the table unslid.
    for (taker, want) in [
        (2usize, vec![(-18, -24), (-9, 0), (0, 0)]),
        (3, vec![(-18, -24), (-9, 0), (0, 0)]),
    ] {
        let mut s = sim();
        let t = fighter(&mut s);
        let us: Vec<usize> = (0..4)
            .map(|k| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x200 * k, 0x1000)))
            .collect();
        let slot = s.init_army(1, None);
        for &u in &us {
            s.army_add_unit(1, slot, u);
        }
        let g = s.army_group(1, slot);
        s.group_action_move_to(
            &g,
            Pos::new(0x4000, 0x4000),
            QueuePos::New,
            true,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
        let g = s.army_group(1, slot);
        assert_eq!(g.list, us, "listed in the order they joined");
        // The record's own small numbers, one entry a member, and each
        // member's `form_id` its pre-prune place.
        let st = &mut s.ai.armies[1].list[slot].group;
        st.off = vec![(0, 0), (9, 9), (9, 24), (18, 24)];
        st.form_num = 4;
        for (k, &u) in us.iter().enumerate() {
            for o in &mut s.units[u].orders {
                if let Some(gm) = o.move_mut().and_then(|m| m.group.as_mut()) {
                    gm.form_id = k;
                }
            }
        }
        // `us[1]` dies; `normalize` drops it and shifts the table.
        s.units[us[1]].health = 0;
        assert!(s.group_refresh_order(&g, us[taker]));
        let st = &s.ai.armies[1].list[slot].group;
        assert_eq!(
            st.off, want,
            "taker {taker}: slid by off[{taker}] of the shifted table, not by its own slot"
        );
    }
}

/// **Past a prune of several, every stale entry is the old last one**
/// (item 5039, `docs/RECGAME.md` §24.2.1): `normalize@00711540` drops
/// from the last member to the first, and each drop's copy loop
/// (`a[i] = a[i + 1]` up to `num − 2`) leaves `a[num − 1]` where it was.
/// So after two drops of five, entries 2, 3 and 4 all hold the old
/// entry 4, and a taker whose pre-prune `form_id` is 3 reads it, not
/// its own old entry 3. Row 131's army 0 on 4473 (run2010): three
/// members leave, `1/158` takes the block with `form_id` 110, and theirs
/// slides by the last member `1/155`'s (−6, 11), not `1/158`'s own
/// (−25, −9).
///
/// **Made to fail on purpose**: reading the pre-prune entry at
/// `form_id` slides by (18, 24).
#[test]
fn a_prune_of_several_leaves_the_old_last_entry_past_the_list() {
    for (taker, want) in [
        (3usize, vec![(-27, -30), (-9, -6), (0, 0)]),
        (4, vec![(-27, -30), (-9, -6), (0, 0)]),
    ] {
        let mut s = sim();
        let t = fighter(&mut s);
        let us: Vec<usize> = (0..5)
            .map(|k| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x200 * k, 0x1000)))
            .collect();
        let slot = s.init_army(1, None);
        for &u in &us {
            s.army_add_unit(1, slot, u);
        }
        let g = s.army_group(1, slot);
        s.group_action_move_to(
            &g,
            Pos::new(0x4000, 0x4000),
            QueuePos::New,
            true,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
        let g = s.army_group(1, slot);
        assert_eq!(g.list, us, "listed in the order they joined");
        let st = &mut s.ai.armies[1].list[slot].group;
        st.off = vec![(0, 0), (9, 9), (9, 24), (18, 24), (27, 30)];
        st.form_num = 5;
        for (k, &u) in us.iter().enumerate() {
            for o in &mut s.units[u].orders {
                if let Some(gm) = o.move_mut().and_then(|m| m.group.as_mut()) {
                    gm.form_id = k;
                }
            }
        }
        // `us[1]` and `us[2]` die; `normalize` drops 2, then 1.
        s.units[us[1]].health = 0;
        s.units[us[2]].health = 0;
        assert!(s.group_refresh_order(&g, us[taker]));
        let st = &s.ai.armies[1].list[slot].group;
        assert_eq!(
            st.off, want,
            "taker {taker}: slid by the old last entry the fixed array holds past the list"
        );
    }
}

/// An army of two on land takes **`GroupMoveOrder`s** and a lone one
/// does not (`docs/ORDERS.md` §8.2's gate), and a group with no army
/// takes none at all — this crate's own line, since a player's
/// selection has no persistent group for `do_group_move` to read.
/// **A group move takes the builder's mark off** (item 3710,
/// `Group::action_move_near@00704990`'s `705fe3`, after either arm's
/// order): run1370's Citizen `1/95` left its site for group 80's move
/// between 4001 and 4101 and lost `unit_masks & 0x400`; this crate kept
/// `was_builder` and its idle think on 4841 searched for a build. Both
/// arms: an army's `GroupMoveOrder` and a selection's plain move.
#[test]
fn a_group_move_takes_the_builder_s_mark_off() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    s.units[a].was_builder = true;
    s.units[b].was_builder = true;
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert!(s.current_move(a).expect("a move").group.is_some());
    assert!(
        !s.units[a].was_builder && !s.units[b].was_builder,
        "the grouped arm"
    );

    // The plain arm: a group of one (two take the group order whatever
    // carries the move, items 5291 and 5599).
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1400));
    let plain = group_of(1, &[c]);
    s.units[c].was_builder = true;
    s.group_action_move_to(
        &plain,
        Pos::new(0x5000, 0x5000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert!(s.current_move(c).expect("a move").group.is_none());
    assert!(!s.units[c].was_builder, "the plain arm");
}

#[test]
fn a_move_is_a_group_order_whether_or_not_its_group_has_a_seat() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    let leader = s.group_find_leader(&g).expect("a leader");
    for u in [a, b] {
        let m = s.current_move(u).expect("a move order");
        let gm = m.group.expect("a group order");
        assert_eq!(gm.leader, leader, "every member names one leader");
        // who 1's pool starts at 64 and the army sits in its first push's
        // slot, 1, since slot 0 is `last_group`'s (items 1863, 1926).
        assert_eq!(gm.id, group_move_id(64 + 1, s.frame, 0));
        assert!(!gm.in_group, "`GroupMoveOrder::clear` leaves it 0");
    }
    assert_eq!(
        s.current_move(a).expect("a move").group.expect("g").form_id,
        0
    );
    assert_eq!(
        s.current_move(b).expect("a move").group.expect("g").form_id,
        1
    );

    // Two units with no seat, in a group on the stack: a group order too,
    // under the stack group's id, −1 (item 5599, `docs/RECGAME.md` §240);
    // `do_group_move` makes it the plain move at the head. (The army's own
    // two, moved as a stack group, keep theirs: it reads the member's own
    // seat, item 5291, `docs/RECGAME.md` §156.)
    let e = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1400));
    let f = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1400));
    let plain = group_of(1, &[e, f]);
    s.group_action_move_to(
        &plain,
        Pos::new(0x5000, 0x5000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    for u in [e, f] {
        let gm = s.current_move(u).expect("a move order").group;
        assert_eq!(gm.expect("a group order").id, group_move_id(-1, s.frame, 0));
        s.work(u, s.frame);
        assert_eq!(s.order_type(u), index::MOVE_TO, "ungrouped at the head");
    }
    let seated = group_of(1, &[a, b]);
    s.group_action_move_to(
        &seated,
        Pos::new(0x5000, 0x5000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    for u in [a, b] {
        assert!(
            s.current_move(u).expect("a move order").group.is_some(),
            "a seated member keeps the group order on a stack group"
        );
    }

    // And an army of one: `group.num < 2` is an exemption of the
    // original's own.
    let c = spawn(&mut s, 1, t, Pos::new(0x2000, 0x2000));
    let solo = s.init_army(1, None);
    s.army_add_unit(1, solo, c);
    let one = s.army_group(1, solo);
    s.group_action_move_to(
        &one,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert!(
        s.current_move(c).expect("a move order").group.is_none(),
        "fewer than two is a plain move"
    );
}

/// **A `QUEUE_LAST` move is laid out from where the leader ends up**
/// (`docs/ORDERS.md` §17.2): `Group::action_move_near` asks
/// `GroupData::get_loc_to` for that one queue position and `get_loc`
/// for every other (`00704990:361`–`364`), and the two answers are the
/// whole formation angle when something is queued ahead.
///
/// The scenario is Great Lakes' probe in miniature: a pair standing at
/// the point they are about to be sent to, holding an attack order on a
/// building far to the west. Read from their feet the delta is zero and
/// the block has no bearing; read from the building it points east, and
/// the order carries that bearing.
///
/// **Made to fail on purpose** by asking `group_loc` for both positions
/// — which is what this crate did until item 471 — whereupon the angle
/// is the zero-delta arm's and the two members lay out on an axis.
#[test]
fn a_queued_group_move_takes_its_bearing_from_where_the_leader_ends_up() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].combat.x_spacing = 0xc0;
    s.tables.unit_types[t].combat.y_spacing = 0xc0;
    let here = Pos::new(0x8000, 0x4000);
    let a = spawn(&mut s, 1, t, here);
    let b = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4200));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    let leader = s.group_find_leader(&g).expect("a leader");
    // The thing queued ahead, and it is the probe's: a target far to
    // the west, which is where `get_final_loc` says the pair will be.
    let away = Pos::new(0x1000, 0x6000);
    let prey = spawn(&mut s, 0, t, away);
    s.units[leader].combat.target = Some(crate::combat::Obj::Unit(prey));
    s.group_action_attack(&g, crate::combat::Obj::Unit(prey), true, QueuePos::New, 0);
    // …and the walk home behind it, to the leader's **own** point.
    s.group_action_move_to(
        &g,
        here,
        QueuePos::Last,
        false,
        Angle(0),
        MoveKind::MoveTo,
        false,
    );
    let want = find_angle(here.x - away.x, here.y - away.y);
    let m = s
        .units
        .iter()
        .find_map(|u| u.orders.iter().find(|o| o.move_dest().is_some()))
        .and_then(|o| match o.body {
            Body::Move(m) => Some(m),
            _ => None,
        })
        .expect("a group move on the pair");
    assert_eq!(
        m.angle, want,
        "the formation angle is `find_angle` from the queued target, not \
             from the leader's feet"
    );
    assert_ne!(want, Angle(0), "the scenario has to have a bearing at all");
}

/// **`get_loc_to`'s `(ox, oy)` window is measured from the leader's own
/// position** (`GroupData::get_loc_to@0070c5d0`, `0070c6cc`–`0070c702`,
/// item 1528): the answer is the leader's *final* location, replaced by
/// the group's `(ox, oy)` only when the **unit** stands within `0x180`
/// of it. This crate measured from the final point, so a leader still
/// far from the point it was sent to — within the window of its own
/// destination — read `(ox, oy)` back, and a formation re-issued at
/// `QUEUE_LAST` was laid out from a zero delta where the original's
/// pointed from the leader's destination: run668's frame 15377,
/// whose second charge's layout the original reversed.
///
/// **Made to fail on purpose** by measuring from `unit_final_loc`'s
/// answer, as this crate did: the first assertion reads `(ox, oy)`.
#[test]
fn get_loc_to_measures_its_window_from_the_leader_not_from_its_destination() {
    let mut s = sim();
    let t = fighter(&mut s);
    let far = Pos::new(0x8000, 0x4000);
    let a = spawn(&mut s, 1, t, far);
    let b = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4200));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    let leader = s.group_find_leader(&g).expect("a leader");
    let to = Pos::new(0x4000, 0x4000);
    s.group_action_move_to(
        &g,
        to,
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        false,
    );
    let end = s.unit_final_loc(leader);
    assert_ne!(end, s.units[leader].pos, "the leader has somewhere to go");
    // A point within the window of where the leader is going, and far
    // from where it stands.
    let o = Pos::new(end.x + 100, end.y + 100);
    s.gstate_mut(&g).expect("the army's record").o = o;
    assert_eq!(
        s.group_loc_to(&g),
        Some(end),
        "the leader stands far from (ox, oy): the final location answers"
    );
    // Standing within the window, the leader reads (ox, oy) back.
    s.units[leader].pos = Pos::new(o.x + 10, o.y);
    assert_eq!(s.group_loc_to(&g), Some(o));
}

/// **`finish_insert`'s guard arm** (`Group::finish_insert@0070e620`,
/// case `0xc`, item 1528): a leader's guard order, saved ahead of a
/// `QUEUE_FIRST` halt, is re-issued as a **group** guard on the same
/// unit at `QUEUE_LAST` — every member holds it again at the foot of the
/// stack, behind the new order. This crate stood in for it with a no-op,
/// so an army charged onto a city lost its guard (run668's `1/28`:
/// `[GUARD, GROUP_ATTACK_TO, GROUP_ATTACK_TO]` against ours' two).
///
/// **Made to fail on purpose** by dropping the arm: the stack is the
/// new move alone.
#[test]
fn a_group_queue_first_keeps_the_leader_s_guard_at_the_foot() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let buddy = spawn(&mut s, 1, t, Pos::new(0x1300, 0x1000));
    let slot = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, slot, u);
    }
    let g = s.army_group(1, slot);
    let leader = s.group_find_leader(&g).expect("a leader");
    // The leader guards a unit outside the group, as run668's 1/62
    // guards 1/95, with the action bit a guard order carries.
    s.add_guard_order(leader, buddy, 0, 0, QueuePos::New);
    assert_eq!(s.order_type(leader), index::GUARD);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::First,
        false,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    let stack: Vec<u8> = s.units[leader].orders.iter().map(|o| o.index()).collect();
    assert_eq!(
        stack,
        [index::GROUP_ATTACK_TO, index::GUARD],
        "the new move at the front, the guard behind it"
    );
    // The members that were not guarding anything are given the
    // leader's guard too, at the foot.
    for u in [a, b, c].into_iter().filter(|&u| u != leader) {
        assert_eq!(
            s.units[u].orders.back().map(|o| o.index()),
            Some(index::GUARD),
            "a guard behind the move"
        );
    }
}

/// **`finish_insert` re-issues the guard over the list the move
/// sorted** (item 3517). The original's `this` is the army's own
/// record: the `QUEUE_FIRST` arm's recursive move runs
/// `Form::categorize`'s `Group::sort` on it, and `finish_insert`'s
/// `action_guard` then lays the escort out over the sorted list. An
/// army that lists a squad's follower ahead of the rest — Great
/// Sahara's army 1/0 listed `1/21` second, the tail of `1/19`'s squad —
/// has the squad re-added at the end, and every escort's guard offset
/// is its slot in that order. So the guard comes out as it does for the
/// same army listed in the sorted order to begin with.
///
/// **Made to fail on purpose** by re-issuing over the caller's copy
/// of the list: the squad takes the first slots, and every offset
/// moves.
#[test]
fn a_queue_first_guard_is_laid_out_over_the_sorted_list() {
    let guards = |sorted: bool| {
        let mut s = sim();
        let t = fighter(&mut s);
        s.tables.unit_types[t].combat.x_spacing = 0xc0;
        s.tables.unit_types[t].combat.y_spacing = 0xc0;
        let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
        let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
        let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
        let cap = spawn(&mut s, 1, t, Pos::new(0x1300, 0x1000));
        let sub = spawn(&mut s, 1, t, Pos::new(0x1330, 0x1000));
        let ward = spawn(&mut s, 1, t, Pos::new(0x2000, 0x1000));
        s.units[sub].captain = false;
        s.units[sub].o_up = Some(cap);
        s.units[cap].o_down = Some(sub);
        let slot = s.init_army(1, None);
        for u in [a, b, c, cap, sub] {
            s.army_add_unit(1, slot, u);
        }
        // The follower listed second, its captain not at all: the
        // list `Group::sort` finds a stray in.
        s.ai.armies[1].list[slot].units = if sorted {
            vec![a, b, c, cap, sub]
        } else {
            vec![a, sub, b, c]
        };
        let g = s.army_group(1, slot);
        for &m in &g.list {
            s.add_guard_order(m, ward, 0, 0, QueuePos::New);
        }
        s.group_action_move_to(
            &g,
            Pos::new(0x4000, 0x4000),
            QueuePos::First,
            false,
            Angle(0),
            MoveKind::AttackTo,
            true,
        );
        [a, b, c, cap, sub].map(|u| {
            s.units[u].orders.iter().find_map(|o| match o.body {
                Body::Guard(x) => Some((x.dx, x.dy)),
                _ => None,
            })
        })
    };
    let sorted = guards(true);
    assert!(sorted.iter().all(Option::is_some), "every member guards");
    assert_eq!(
        guards(false),
        sorted,
        "the escort laid out over the list the move sorted"
    );
}

/// **A move to where the group already stands takes the leader's own
/// heading**, not the record's `o_angle` (`docs/ORDERS.md` §17.4).
///
/// `Group::compute_form`'s zero-delta arm has two halves
/// (`707e3d`–`707e6d`) and this crate had neither: with the location
/// different from the group's own `(ox, oy)` — which is every group that
/// has not already been sent to this exact point — the angle is
/// `leader.angle − ((signed char)angles[slot] << 24)`, and only a group
/// standing where it was last sent falls through to `o_angle`.
///
/// **No capture on disk reaches it**: every `QUEUE_NEW` group move in
/// the scored windows has a non-zero delta, so this is a built
/// scenario and the claim is the listing's.
///
/// **Made to fail on purpose** by dropping the first half — which is
/// what this crate did until item 471 — whereupon the angle is nought
/// on a group whose leader is plainly pointing somewhere.
#[test]
fn a_group_sent_to_its_own_feet_lays_out_on_the_leader_s_heading() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].combat.x_spacing = 0xc0;
    s.tables.unit_types[t].combat.y_spacing = 0xc0;
    let here = Pos::new(0x8000, 0x4000);
    let a = spawn(&mut s, 1, t, here);
    let b = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4200));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    let leader = s.group_find_leader(&g).expect("a leader");
    let facing = Angle(0x2000_0000);
    s.units[leader].movement.heading = facing;
    s.group_action_move_to(
        &g,
        s.units[leader].pos,
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        false,
    );
    let m = s.current_move(leader).expect("a move order");
    // The slot byte is nought on a group that has not been laid out,
    // so the arm's whole answer is the heading.
    assert_eq!(
        m.angle, facing,
        "a zero delta takes the leader's own heading less its slot byte"
    );
    assert_ne!(
        m.angle,
        Angle(0),
        "and not the `o_angle` of a group that has never moved"
    );
}

/// **`UnitData::get_final_loc@00608040` climbs from the bottom of the
/// ring** and stops at the first order that names a point — the
/// deepest point on the list (`docs/ORDERS.md` §17.3, overturned by
/// item 2055, `docs/AI.md` §206) — and an order naming none is walked
/// past.
///
/// Three orders on one unit, current first: a think with nothing to
/// say, then an attack, then a move. The answer is the move's
/// destination, because it runs last; put the attack beneath it and the
/// answer is the attack's target.
///
/// ~~Made to fail with a `rev()` on the walk~~ until item 2055: the
/// walk without the `rev()` is the one that fails now, Great Sahara's
/// charge read from the charge's own point rather than the copy beneath.
#[test]
fn get_final_loc_climbs_from_the_bottom_of_the_ring() {
    let mut s = sim();
    let t = fighter(&mut s);
    let u = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4000));
    let prey = spawn(&mut s, 0, t, Pos::new(0x1000, 0x6000));
    assert_eq!(
        s.unit_final_loc(u),
        s.units[u].pos,
        "an empty list answers with the unit's own position"
    );
    let far = Pos::new(0x7000, 0x2000);
    s.add_attack_order(
        u,
        crate::combat::Obj::Unit(prey),
        QueuePos::New,
        true,
        false,
    );
    s.add_move_order(u, far, MoveKind::MoveTo, QueuePos::Last, false);
    // A `Think` in front, which names no point.
    s.units[u].orders.push_front(Order {
        flags: 0,
        body: Body::Think,
    });
    let prey_at = s.units[prey].pos;
    // The adder snaps its destination to the 48-unit cell centre
    // (§4.3), so the order's own `dest` is what `get_final_loc` hands
    // back and `far` is not.
    let snapped = s.units[u]
        .orders
        .iter()
        .find_map(Order::move_dest)
        .expect("the move went on");
    assert_eq!(
        s.unit_final_loc(u),
        snapped,
        "the move is beneath the attack, so its destination is the answer"
    );
    s.units[u].orders.swap(1, 2);
    assert_eq!(
        s.unit_final_loc(u),
        prey_at,
        "with the attack at the bottom, its target is"
    );
    // `flags & 1` alone, and nothing about the map: a dead target is
    // walked past like an order that names nothing.
    s.units[prey].health = 0;
    assert_eq!(
        s.unit_final_loc(u),
        snapped,
        "a dead target is not a point, so the walk climbs on to the move"
    );
}

/// **A guard names its escorted unit's position** (item 2055,
/// `docs/AI.md` §206): a `GuardOrder` is a `TargetOrder`, and
/// `get_final_loc` reads the target object's `+0x10/+0x14`, never the
/// post. run821's packet: Great Sahara's leader, a guard on the MLRS at
/// the bottom of its list, answers the MLRS's point.
#[test]
fn get_final_loc_reads_a_guard_s_target() {
    let mut s = sim();
    let t = fighter(&mut s);
    let u = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4000));
    let ward = spawn(&mut s, 1, t, Pos::new(0x1000, 0x6000));
    s.add_move_order(
        u,
        Pos::new(0x7000, 0x2000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    s.add_guard_order(u, ward, 0, 960, QueuePos::Last);
    assert!(
        matches!(
            s.units[u].orders.back().map(|o| &o.body),
            Some(Body::Guard(_))
        ),
        "the guard is at the bottom"
    );
    // Moved after the order went on, so the post and the unit part.
    s.units[ward].pos = Pos::new(0x1200, 0x6400);
    assert_eq!(s.unit_final_loc(u), s.units[ward].pos);
}

/// **A follow names its leader's position** (item 2131, `docs/GOLDEN.md`
/// §78): `FollowOrder` is a `TargetOrder` too. run827: `0/6`'s squad,
/// following the Chariot `0/9`, is shift-moved on 660, and the queued
/// `GroupMoveOrder`'s angle is the bearing from the Chariot's point.
#[test]
fn get_final_loc_reads_a_follow_s_leader() {
    let mut s = sim();
    let t = fighter(&mut s);
    let u = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4000));
    let leader = spawn(&mut s, 1, t, Pos::new(0x1000, 0x6000));
    s.add_follow_order(u, leader, QueuePos::New);
    assert_eq!(s.unit_final_loc(u), s.units[leader].pos);
}

/// **A cast on an object names its target's position** (item 4831,
/// `docs/RECGAME.md` §7.1): `CastOrder` is a `TargetOrder`, so
/// `get_final_loc` stops at a queued cast at the bottom of the list and
/// reads the target object's point, never the move above it. The 2017
/// sample's Spy `3/135` holds a move and then a queued cast on 17072, and
/// the person's shift-move takes its angle from the cast's target. A cast
/// with no object is walked past.
#[test]
fn get_final_loc_reads_a_cast_s_target() {
    let mut s = sim();
    let t = fighter(&mut s);
    let u = spawn(&mut s, 1, t, Pos::new(0x8000, 0x4000));
    let mark = spawn(&mut s, 2, t, Pos::new(0x1000, 0x6000));
    s.add_move_order(
        u,
        Pos::new(0x7000, 0x2000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    let cast = |target| Order {
        flags: 0,
        body: Body::Cast(crate::orders::CastOrder {
            spell: 629,
            paid: true,
            target,
            at: Pos::new(0, 0),
        }),
    };
    let dest = s.units[u]
        .orders
        .front()
        .and_then(Order::move_dest)
        .expect("the move");
    s.enqueue(u, cast(None), QueuePos::Last);
    assert_eq!(
        s.unit_final_loc(u),
        dest,
        "an untargeted cast is walked past to the move"
    );
    s.enqueue(u, cast(Some(combat::Obj::Unit(mark))), QueuePos::Last);
    assert_eq!(
        s.unit_final_loc(u),
        s.units[mark].pos,
        "a cast on a unit names the unit's point"
    );
}

/// **The follower tracks the leader's current position, not the
/// destination** (§8.3) — and the leader tracks its own path. That
/// difference is the whole mechanic: one `do_move` a frame, not N.
#[test]
fn a_group_move_follower_walks_to_the_leader_s_position_plus_its_slot() {
    let mut s = sim();
    let t = fighter(&mut s);
    // A real `X_SPACING`, so `Form::compute` lays the two out side by
    // side rather than both on the origin — the shipped data never
    // leaves it at zero and a hand-built type would.
    s.tables.unit_types[t].combat.x_spacing = 0xc0;
    s.tables.unit_types[t].combat.y_spacing = 0xc0;
    // The second stands where the Line's slot for it will be — south
    // of the leader, the move going east — so it walks straight to it
    // rather than crossing behind.
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1200));
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    let leader = s.group_find_leader(&g).expect("a leader");
    let follower = if leader == a { b } else { a };
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x1000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    let i = g.list.iter().position(|&u| u == follower).expect("a slot");
    for _ in 0..4 {
        s.tick();
    }
    let want = s
        .group_slot_point(&g, leader, i)
        .expect("the leader's point plus my offset");
    let m = s.current_move(follower).expect("a move order");
    assert!(
        m.group.is_some_and(|x| x.in_group),
        "a follower on its slot is `in_group`"
    );
    assert_eq!(
        m.waypoint, want,
        "the waypoint is the leader's own position plus the rotated slot"
    );
    assert_ne!(
        m.waypoint, m.dest,
        "and it is not the destination the order carries"
    );
}

/// **A follower whose path was emptied walks on to the goal of the path
/// before, not to its order's own point** (item 5627, `docs/RECGAME.md`
/// §250; `Unit::do_group_move@005e79a0`, `5e8034`–`5e80ad`). Row 2037's
/// `3/52` on 8,950: the order's `x, y` is the snapped (54744, 25224), the
/// goal the last path held (54758, 25241), and an empty stack's pop
/// answers the second. An entry with no `FINAL` takes the bit there and
/// keeps its tolerance.
#[test]
fn a_follower_with_an_emptied_path_walks_to_the_goal_of_the_path_before() {
    for (flags, tolerance) in [(crate::orders::path_flag::FINAL, 0), (0, 5)] {
        let mut s = sim();
        let t = fighter(&mut s);
        s.tables.unit_types[t].combat.x_spacing = 0xc0;
        s.tables.unit_types[t].combat.y_spacing = 0xc0;
        let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
        let b = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1200));
        let slot = s.init_army(1, None);
        s.army_add_unit(1, slot, a);
        s.army_add_unit(1, slot, b);
        let g = s.army_group(1, slot);
        let leader = s.group_find_leader(&g).expect("a leader");
        let follower = if leader == a { b } else { a };
        s.group_action_move_to(
            &g,
            Pos::new(0x4000, 0x1000),
            QueuePos::New,
            true,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
        for _ in 0..4 {
            s.tick();
        }
        let dest = s.current_move(follower).expect("a move order").dest;
        let kept = crate::orders::PathData {
            to: Pos::new(dest.x + 14, dest.y + 17),
            tolerance,
            flags,
        };
        // Two entries, so what is read is the bottom and not the last popped.
        let top = crate::orders::PathData {
            to: Pos::new(0x2000, 0x1200),
            tolerance: 9,
            flags: 0,
        };
        s.units[follower].path.set(vec![kept, top]);
        s.units[follower].path.clear();
        s.tick();
        let m = s.current_move(follower).expect("a move order");
        assert!(m.group.is_some_and(|x| x.in_group), "still in formation");
        assert_eq!(m.dest, dest, "the order's own point stands");
        assert_eq!(
            s.units[follower].path.first().copied(),
            Some(crate::orders::PathData {
                flags: crate::orders::path_flag::FINAL,
                ..kept
            }),
            "the goal laid again, from an entry of flags {flags}"
        );
    }
}

/// A squad `cap → mid → tail` whose back-pointers name a pushed slot,
/// joining an army already holding `a` and `b`: Great Lakes 11424's
/// shape (`docs/GROUPS.md` §23).
fn a_squad_joins_a_small_army() -> (Sim, usize, [usize; 5]) {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let cap = spawn(&mut s, 1, t, Pos::new(0x2000, 0x2000));
    let mid = spawn(&mut s, 1, t, Pos::new(0x2030, 0x2000));
    let tail = spawn(&mut s, 1, t, Pos::new(0x2060, 0x2000));
    for (f, up) in [(mid, cap), (tail, mid)] {
        s.units[f].captain = false;
        s.units[f].o_up = Some(up);
        s.units[up].o_down = Some(f);
    }
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    // The squad's `come_out` group: its own slot, which is what its
    // three pointers name when the army's `Group::add` walks them.
    let mut g = Group::stack(1);
    s.group_add(&mut g, cap);
    assert!(s.push_group(&mut g, true));
    s.army_add_unit(1, slot, tail);
    (s, slot, [a, b, cap, mid, tail])
}

/// **`Group::add` normalizes a small group at every step**, so the
/// squad's head and middle are dropped by the recursion that adds the
/// figure after them, and only the tail is left listed — while
/// `Unit::set_group` points all three at the army (`docs/GROUPS.md`
/// §23, `Group::get_num`'s `num < 4` arm). Made to fail on purpose by
/// skipping the per-step `get_num`: the list is then the whole squad.
#[test]
fn a_squad_joining_a_small_seated_group_is_listed_by_its_tail_alone() {
    let (s, slot, [a, b, cap, mid, tail]) = a_squad_joins_a_small_army();
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b, tail]);
    let pool = s.ai.armies[1].list[slot].group.pool;
    for u in [cap, mid, tail] {
        assert_eq!(
            s.units[u].group_ptr, pool,
            "set_group points the squad at the army"
        );
    }
    assert_eq!(s.army_of(tail), Some(slot));
    assert_eq!(
        s.army_of(cap),
        None,
        "named but not listed: `Object::get_army` answers no army"
    );
}

/// **`Group::sort` kills a stray follower and re-adds its squad whole**,
/// at the end of the list and naming nothing: the kill clears the
/// pointer that names this group, and the `const` re-add writes none.
/// The tail is then listed with no group, and its first
/// `do_group_move` ungroups it (`docs/GROUPS.md` §23). Made to fail on
/// purpose by skipping the sort.
#[test]
fn the_sort_re_seats_a_stray_follower_s_squad_and_clears_its_pointer() {
    let (mut s, slot, [a, b, cap, mid, tail]) = a_squad_joins_a_small_army();
    let pool = s.ai.armies[1].list[slot].group.pool;
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b, cap, mid, tail]);
    assert_eq!(s.units[tail].group_ptr, None, "the kill cleared it");
    assert_eq!(s.units[cap].group_ptr, pool, "the re-add wrote nothing");
    assert_eq!(s.units[mid].group_ptr, pool);
    assert_eq!(s.army_of(tail), None);
    // And the army's own normalize then drops it, as the pool's
    // per-frame pass does on the slot's frame.
    s.army_normalize(1, slot);
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b, cap, mid]);
}

/// **A squad whose head died sorts behind its new captain** (item 5046,
/// `docs/RECGAME.md` §24.2.3). `Unit::close` hands the squad to the
/// figure below a dying head and links the dead head behind the tail, so
/// `UnitData::is_captain` (`o_up < 0`) reads it as a follower of the new
/// captain. `Group::sort` finds it after a captain not its own, kills
/// the squad out of the list, normalizes the dead head away and re-adds
/// it with `const`: the add climbs from the dead follower (vslot `+0x18`
/// answers 1 for any unit) to the captain, which comes back at the end
/// with its tail, both naming nothing. Row 131's army 2/2 on 6013:
/// `2/60` dead behind `2/64 → 2/73`. Red with the dead head left a
/// captain (the list stands), and red with the add refusing the dead
/// follower (the squad is lost).
#[test]
fn a_squad_whose_head_died_is_sorted_behind_its_new_captain() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let head = spawn(&mut s, 1, t, Pos::new(0x2000, 0x2000));
    let mid = spawn(&mut s, 1, t, Pos::new(0x2030, 0x2000));
    let tail = spawn(&mut s, 1, t, Pos::new(0x2060, 0x2000));
    for (f, up) in [(mid, head), (tail, mid)] {
        s.units[f].captain = false;
        s.units[f].o_up = Some(up);
        s.units[up].o_down = Some(f);
    }
    let slot = s.init_army(1, None);
    for u in [a, b, c, head] {
        s.army_add_unit(1, slot, u);
    }
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![a, b, c, head, mid, tail]
    );
    let pool = s.ai.armies[1].list[slot].group.pool;
    s.units[head].health = 0;
    s.relink_squad(head);
    assert_eq!(s.units[head].o_up, Some(tail), "the dead head goes behind");
    assert!(s.units[mid].captain, "the figure below heads the squad");
    assert!(!s.units[head].captain, "and the dead head follows it");
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![a, b, c, mid, tail],
        "the dead head pruned, the squad re-added at the end"
    );
    assert_eq!(s.units[mid].group_ptr, None, "the kill cleared it");
    assert_eq!(s.units[tail].group_ptr, None, "and the add wrote none");
    assert_eq!(s.units[a].group_ptr, pool);
}

/// **`finish_insert` lays each copy out over the record as the copy
/// before it left it** (item 5046, `docs/RECGAME.md` §24.2.3). A squad
/// whose head died sits ahead of its captain in an army holding two
/// queued group moves; a `QUEUE_FIRST` attack saves both, and the first
/// copy's layout sorts the record (the dead head pruned, the squad at the
/// end, 5 of 6). The second copy is laid out over those 5, as the
/// original's loop at `0070e620` passes the record to every action. Red
/// with the list held from before the sort: the second copy then takes the
/// record for a stack copy, sorts that alone, and lays out 3.
#[test]
fn a_re_issued_copy_is_laid_out_over_the_record_the_last_one_sorted() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let head = spawn(&mut s, 1, t, Pos::new(0x1300, 0x1000));
    let mid = spawn(&mut s, 1, t, Pos::new(0x1330, 0x1000));
    let tail = spawn(&mut s, 1, t, Pos::new(0x1360, 0x1000));
    let foe = spawn(&mut s, 2, t, Pos::new(0x1600, 0x1400));
    for (f, up) in [(mid, head), (tail, mid)] {
        s.units[f].captain = false;
        s.units[f].o_up = Some(up);
        s.units[up].o_down = Some(f);
    }
    let slot = s.init_army(1, None);
    for u in [a, b, c, head] {
        s.army_add_unit(1, slot, u);
    }
    let g = s.army_group(1, slot);
    for (to, q) in [(0x4000, QueuePos::New), (0x5000, QueuePos::Last)] {
        s.group_action_move_to(
            &g,
            Pos::new(to, to),
            q,
            true,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
    }
    s.units[head].health = 0;
    s.relink_squad(head);
    let g = s.army_group(1, slot);
    assert_eq!(g.list, vec![a, b, c, head, mid, tail], "not yet sorted");
    s.group_action_attack(&g, Obj::Unit(foe), false, QueuePos::First, 0);
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![a, b, c, mid, tail],
        "the first copy's layout sorted the record"
    );
    let g = s.army_group(1, slot);
    assert_eq!(
        s.gstate(&g).map(|st| st.form_num),
        Some(5),
        "the last copy laid out the sorted record"
    );
}

/// `ungroup_move_order` walks **up to the captain and back down every
/// subordinate**, so one member's ungroup is the squad's.
#[test]
fn an_ungroup_converts_the_whole_squad_s_orders_to_plain_moves() {
    let mut s = sim();
    let t = fighter(&mut s);
    let cap = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let sub = spawn(&mut s, 1, t, Pos::new(0x1030, 0x1000));
    let far = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    s.units[sub].captain = false;
    s.units[sub].o_up = Some(cap);
    s.units[cap].o_down = Some(sub);
    let slot = s.init_army(1, None);
    for u in [cap, sub, far] {
        s.army_add_unit(1, slot, u);
    }
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    let id = s
        .current_move(sub)
        .expect("a move")
        .group
        .expect("a group order")
        .id;
    s.ungroup_move_order(sub, id);
    for u in [cap, sub] {
        assert!(
            s.current_move(u).expect("a move").group.is_none(),
            "the captain and its subordinate both ungroup"
        );
    }
    assert!(
        s.current_move(far).expect("a move").group.is_some(),
        "and nobody outside the squad does"
    );
}

/// **The plain move an ungroup makes is put at the *head* of the
/// order list, not left where the group order stood** (item 487,
/// `docs/ORDERS.md` §20).
///
/// `Unit::ungroup_move_order@005fd140`'s `GROUP_MOVE` arm ends with
/// `remove_current` on the order list and then
/// `LinkListBase<UnitOrder *, …>::add@0046d5a0`, which **prepends** —
/// `head_node = new` — so the conversion is also a promotion. The two
/// readings are the same thing for a unit whose group move is already
/// the head order, which is every unit any capture on disk reached
/// until run100's `1/29`: an AI raider carrying an `ATTACK` above its
/// group move, on a farm that died ten frames earlier.
///
/// Made to fail on purpose by restoring the in-place rewrite, which
/// leaves the attack in front and the move buried under it.
#[test]
fn an_ungroup_puts_the_plain_move_at_the_head_of_the_list() {
    let mut s = sim();
    let t = fighter(&mut s);
    let cap = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let sub = spawn(&mut s, 1, t, Pos::new(0x1030, 0x1000));
    let prey = spawn(&mut s, 0, t, Pos::new(0x1400, 0x1000));
    s.units[sub].captain = false;
    s.units[sub].o_up = Some(cap);
    s.units[cap].o_down = Some(sub);
    let slot = s.init_army(1, None);
    for u in [cap, sub] {
        s.army_add_unit(1, slot, u);
    }
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    let id = s
        .current_move(sub)
        .expect("a move")
        .group
        .expect("a group order")
        .id;
    // The attack goes in front of the group move, which is the shape
    // run100's `1/29` is in on block 10240.
    s.add_attack_order(sub, Obj::Unit(prey), QueuePos::First, false, true);
    assert!(
        matches!(
            s.current_order(sub).map(|o| &o.body),
            Some(crate::orders::Body::Attack(_))
        ),
        "the attack is the head order before the ungroup"
    );
    s.ungroup_move_order(sub, id);
    assert_eq!(
        s.units[sub]
            .orders
            .iter()
            .map(crate::orders::Order::index)
            .collect::<Vec<_>>(),
        vec![crate::orders::index::MOVE_TO, crate::orders::index::ATTACK],
        "the ungrouped move is the head order and the attack is under it"
    );
    assert!(
        s.current_move(sub).expect("a move").group.is_none(),
        "and it is a plain move"
    );
}

/// `do_group_move`'s window is a **third** of a turn, not the quarter
/// `reversing` uses (`5e8167`).
#[test]
fn the_group_move_window_is_a_third_of_a_turn() {
    use crate::orders::within_third;
    assert!(within_third(Angle(0), Angle(0)));
    assert!(
        within_third(Angle(0x5555_5554), Angle(0)),
        "a hair under 120°"
    );
    assert!(
        !within_third(Angle(0x5555_5555), Angle(0)),
        "exactly 120° is out"
    );
    // The fold is the original's `not`, not a negate, so the far side
    // is one unit wider: `!(-0x55555555) == 0x55555554`, which passes.
    assert!(
        within_third(Angle(-0x5555_5555), Angle(0)),
        "the `not` fold makes the other side inclusive"
    );
    assert!(
        !within_third(Angle(-0x5555_5556), Angle(0)),
        "and a unit past it is out"
    );
    assert!(!within_third(Angle(0), Angle(i32::MIN)), "dead astern");
}

/// **A formation command makes no order of its own** (`docs/GOLDEN.md`
/// §22, `docs/ORDERS.md` §30). A group that stands takes the byte and
/// re-forms on the spot — a move to the leader's own point, **without**
/// the action bit; a group that walks is halted and the leader's move
/// replayed to the same point, **with** it. Neither holds a
/// `CHANGE_FORM`.
/// `-1` and `-3` step `get_form_option` forward (modulo 5) and back
/// (wrapping below zero to 4); `-2` keeps the leader's own byte and
/// sets the group's `form` to `-2` (`form_view.rs`, swept against the
/// original). `finish_insert`'s fourth argument is dead (parked 3372f).
#[test]
fn action_form_steps_the_buttons_and_minus_two_keeps_the_leaders_byte() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 0, t, Pos::new(0x1200, 0x1000));
    let g = group_of(0, &[a, b]);
    for u in [a, b] {
        s.units[u].form = 1;
    }
    s.group_action_form(&g, -1, 0, QueuePos::New);
    assert_eq!(s.units[a].form, 2, "forward from the majority button");
    s.group_action_form(&g, -3, 0, QueuePos::New);
    assert_eq!(s.units[a].form, 1, "back from it");
    s.units[a].form = 0;
    s.units[b].form = 0;
    s.group_action_form(&g, -3, 0, QueuePos::New);
    assert_eq!(s.units[a].form, 4, "below zero wraps to 4");
    let leader = s.group_find_leader(&g).expect("a leader");
    let other = if leader == a { b } else { a };
    s.units[leader].form = 3;
    s.units[other].form = 1;
    s.group_action_form(&g, -2, 0, QueuePos::New);
    assert_eq!(s.units[a].form, 3);
    assert_eq!(s.units[b].form, 3, "every member takes the leader's byte");
}

#[test]
fn action_form_writes_the_byte_and_moves_the_group_it_does_not_order_a_form() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 0, t, Pos::new(0x1200, 0x1000));
    let g = group_of(0, &[a, b]);

    // Standing: the byte, and one move each at the leader's point.
    s.group_action_form(&g, 2, 0, QueuePos::New);
    let leader = s.group_find_leader(&g).expect("a leader");
    for u in [a, b] {
        assert_eq!(s.units[u].form, 2, "the byte is written");
        assert_eq!(s.units[u].orders.len(), 1, "one move, no FormOrder");
        let o = s.current_order(u).expect("a move order").clone();
        assert_ne!(o.index(), index::CHANGE_FORM);
        assert!(o.move_dest().is_some());
        assert!(
            !o.has(crate::orders::flag::ACTION),
            "no action bit on the spot"
        );
    }
    assert!(
        s.current_order(leader)
            .and_then(Order::move_dest)
            .is_some_and(
                |d| vector_dist(d.x - s.units[leader].pos.x, d.y - s.units[leader].pos.y) < 0x180
            ),
        "the group re-forms round where its leader stands"
    );

    // Walking: an action-bit move, then Line; the move is replayed.
    let to = Pos::new(0x4000, 0x1000);
    s.group_action_move_to(
        &g,
        to,
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    s.group_action_form(&g, 0, 0, QueuePos::New);
    for u in [a, b] {
        assert_eq!(s.units[u].form, 0);
        assert_eq!(s.units[u].orders.len(), 1, "halted, then one replay");
        let o = s.current_order(u).expect("the replayed move").clone();
        assert!(
            o.has(crate::orders::flag::ACTION),
            "the replay keeps the action bit"
        );
        let d = o.move_dest().expect("a move");
        assert!(
            vector_dist(d.x - to.x, d.y - to.y) < 0x400,
            "to the same point"
        );
    }
}

#[test]
fn action_move_to_gives_every_member_the_destination() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let g = group_of(1, &[a, b]);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    for u in [a, b] {
        let o = s.current_order(u).expect("a move order").clone();
        assert_eq!(o.index(), index::GROUP_ATTACK_TO);
        assert!(o.has(crate::orders::flag::ACTION));
    }
}

#[test]
fn a_hurrying_army_stables_its_siege_and_marches_the_rest() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let siege = siege_type(&mut s);
    let city_pos = Pos::new(0x4000, 0x4000);
    let bldg = s.add_building(1, city_pos, 4);
    let c = s.cities.cities.len();
    s.cities.cities.push(crate::cities::city::City {
        alive: true,
        owner: 1,
        race: Some(1),
        founder: 1,
        building: bldg,
        members: Vec::new(),
        reg: None,
        pos: city_pos,
        capital: true,
        founding_capital: true,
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
        pop: 1,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    });
    // Object indices deliberately exceed the type table: stabling
    // must query the types, not index that table by an object id.
    for _ in 0..8 {
        spawn(&mut s, 0, foot, Pos::new(0x800, 0x800));
    }
    let bt = s.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Village,
        ..crate::cities::build::BuildType::default()
    });
    s.buildings[bldg].ty = Some(bt);
    let slot = s.init_army(1, Some(c));
    let f = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let m = spawn(&mut s, 1, siege, Pos::new(0x1100, 0x1000));
    s.army_add_unit(1, slot, f);
    s.army_add_unit(1, slot, m);

    // No hurry: both march.
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        city_pos,
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    // A land formation of two, so both members hold the grouped
    // spelling of the kind (item 237; `docs/ORDERS.md` §1.2).
    assert_eq!(s.order_type(m), index::GROUP_ATTACK_TO);

    // Hurrying, with a city at the destination: the siege is stabled
    // and the footman still marches.
    s.ai.armies[1].list[slot].hurry = 1;
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        city_pos,
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(
        s.order_type(f),
        index::GROUP_ATTACK_TO,
        "the line still marches, and the group is still two"
    );
    assert!(
        !matches!(s.order_type(m), index::ATTACK_TO | index::GROUP_ATTACK_TO),
        "the siege is sent into the city instead, not at it: {}",
        s.order_type(m)
    );
    s.tables.unit_types[siege].garrison.fortify = true;
    s.stable_in_city(m, c, Angle(0));
    assert_eq!(
        s.order_type(m),
        index::GARRISON,
        "the same objects take a garrison order when their types permit it"
    );
}

#[test]
fn a_shooting_siege_unit_is_left_alone_by_a_move_that_is_not_hurrying() {
    let mut s = sim();
    let siege = siege_type(&mut s);
    let slot = s.init_army(1, None);
    let m = spawn(&mut s, 1, siege, Pos::new(0x1000, 0x1000));
    let foe = spawn(&mut s, 0, siege, Pos::new(0x1080, 0x1000));
    s.army_add_unit(1, slot, m);
    s.add_attack_order(m, Obj::Unit(foe), QueuePos::New, true, true);
    assert_eq!(s.order_type(m), index::ATTACK);
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x8000, 0x8000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(
        s.order_type(m),
        index::ATTACK,
        "a siege unit already shooting keeps its order"
    );
}

/// `Group::action_follow@006fd510` (`docs/ORDERS.md` §28): **every**
/// orderable member gets one `FOLLOW` on the leader with the action
/// bit — run204's squad, three orders on `0/11` on block 642 — and a
/// member that is the leader's own captain of the same player gets
/// none.
#[test]
fn a_follow_is_one_follow_order_a_member_and_none_on_the_leader_itself() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 0, t, Pos::new(11640, 10872));
    let b = spawn(&mut s, 0, t, Pos::new(11784, 10872));
    let c = spawn(&mut s, 0, t, Pos::new(11688, 11016));
    let lead = spawn(&mut s, 0, t, Pos::new(11640, 11640));
    let mut g = group_of(0, &[a, b, c, lead]);
    assert!(s.push_group(&mut g, true));
    s.group_action_follow(&g, Some(lead), QueuePos::New);
    for u in [a, b, c] {
        let [o] = &s.units[u].orders.iter().collect::<Vec<_>>()[..] else {
            panic!("one order on {u}: {:?}", s.units[u].orders);
        };
        assert_eq!(o.body, Body::Follow(crate::orders::FollowOrder::new(lead)));
        assert!(o.has(flag::ACTION));
    }
    assert!(s.units[lead].orders.is_empty(), "the leader follows no one");
}

/// `Unit::do_follow@005e65d0`'s standoff, on run204's squad: a hoplite
/// (`los` 6, slower than its leader) 768 from a standing chariot is
/// inside `s + 0xc0` = 1,575 and stands. Once the chariot walks, `k`
/// doubles, the threshold is 653, and the hoplite takes a `MOVE_TO` leg
/// without the action bit to the point 461 short of the leader — block
/// 722's (11640, 11160).
#[test]
fn a_follower_stands_inside_its_standoff_and_walks_when_the_leader_does() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].los = 6;
    let lead = spawn(&mut s, 0, t, Pos::new(11640, 11640));
    let f = spawn(&mut s, 0, t, Pos::new(11640, 10872));
    s.units[lead].movement.speed = 29;
    s.units[f].movement.speed = 23;
    s.add_follow_order(f, lead, QueuePos::New);
    let o = i64::from(s.units[f].index);
    s.work(f, 1 - o);
    assert_eq!(s.units[f].orders.len(), 1, "no leg within the standoff");
    s.add_move_order(
        lead,
        Pos::new(11640, 20000),
        MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    s.work(f, 2 - o);
    let head = s.units[f].orders[0].clone();
    let Body::Move(m) = head.body else {
        panic!("no leg: {:?}", s.units[f].orders);
    };
    assert_eq!((m.kind, m.dest), (MoveKind::MoveTo, Pos::new(11640, 11160)));
    assert!(!head.has(flag::ACTION));
    assert!(matches!(s.units[f].orders[1].body, Body::Follow(_)));
}

/// `Unit::work@0060d180:440`'s sixteen-frame review on a `FOLLOW` (item
/// 4962, `docs/RECGAME.md` §18.3): `Unit::check_target_path@005e22d0`'s
/// type-`0xb` arm (`5e2876`–`5e290f`) measures the leader's place against
/// the head leg's own `(x, y)` (`MoveOrder::get_move_order`, vslot `+0xb8`)
/// and `repath`s past `0x900`, so `do_follow` lays a fresh leg that frame.
/// Row 26's Elite Special Forces `0/0` (TI 77) re-took its leg on 2448
/// toward `1/0`'s new place where ours walked the 2402 one.
#[test]
fn a_follow_leg_the_leader_has_outrun_goes_on_the_sixteen_frame_review() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].los = 6;
    let lead = spawn(&mut s, 0, t, Pos::new(11640, 11640));
    let f = spawn(&mut s, 0, t, Pos::new(11640, 10872));
    s.units[lead].movement.speed = 29;
    s.units[f].movement.speed = 23;
    s.add_follow_order(f, lead, QueuePos::New);
    s.add_move_order(
        lead,
        Pos::new(11640, 30000),
        MoveKind::MoveTo,
        QueuePos::New,
        true,
    );
    let o = i64::from(s.units[f].index);
    s.work(f, 2 - o);
    let leg = |s: &Sim| match s.units[f].orders[0].body {
        Body::Move(m) => m.dest,
        _ => panic!("no leg: {:?}", s.units[f].orders),
    };
    let first = leg(&s);
    assert_eq!(first, Pos::new(11640, 11160));
    // The leader runs on, straight away from the follower: past `0x900`
    // of the leg's end, its back to the follower (the fleeing test).
    let far = Pos::new(11640, 11160 + 0x900 + 0x300);
    s.units[lead].pos = far;
    s.units[lead].movement.heading = crate::movement::find_angle(0, far.y - 10872);
    s.work(f, 15 - o);
    assert_eq!(leg(&s), first, "off the review's phase the leg stands");
    s.work(f, 16 - o);
    assert_ne!(
        leg(&s),
        first,
        "the review drops the leg and do_follow lays a new one"
    );
    assert!(matches!(s.units[f].orders[1].body, Body::Follow(_)));
    assert_eq!(s.units[f].orders.len(), 2);
}

/// `Unit::do_follow@005e65d0`'s container swap (`5e6643`–`5e66fd`; item
/// 4965, `docs/RECGAME.md` §18.3): a leader no longer on the map whose
/// `inside_up` holds names its host by `ObjectData::get_inside@00651a80`,
/// and while the host is active and on the map the order's `ox/whom/uid`
/// take the host and `oxx/whose/uid2` the leader. The follow then runs on
/// the host, facing the host's heading. Row 26's Elite Special Forces
/// `0/0` (TI 77) kept its follow on 2763 when `1/0` rode the Freighter
/// `1/150` (TI 322), and walked toward it, where ours dropped the order.
#[test]
fn a_follow_whose_leader_has_boarded_follows_the_host() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].los = 6;
    let lead = spawn(&mut s, 0, t, Pos::new(17466, 4622));
    let host = spawn(&mut s, 0, t, Pos::new(17729, 3823));
    let f = spawn(&mut s, 0, t, Pos::new(13032, 7235));
    s.units[host].movement.heading = crate::movement::Angle(541917184);
    s.add_follow_order(f, lead, QueuePos::New);
    s.units[lead].on_map = false;
    s.units[lead].inside_unit = Some(host);
    let o = i64::from(s.units[f].index);
    s.work(f, 1 - o);
    let follow = s.units[f]
        .orders
        .iter()
        .find_map(|o| match o.body {
            Body::Follow(x) => Some(x),
            _ => None,
        })
        .expect("the follow stands: its leader rides a host on the map");
    assert_eq!(follow.target, host, "ox/whom/uid take the host");
    let Body::Move(m) = s.units[f].orders[0].body else {
        panic!("no leg toward the host: {:?}", s.units[f].orders);
    };
    assert_eq!(
        m.angle,
        crate::movement::Angle(541917184),
        "facing the host"
    );
}

/// `Unit::do_follow@005e65d0`'s tail (`5e6b5b`): a follow swapped onto a
/// host that has left the map takes its leader back from
/// `oxx/whose/uid2` and runs `Unit::work` (vslot `+0x188`) again, so a
/// leader that has come out is followed on the same frame.
#[test]
fn a_follow_whose_host_has_gone_takes_its_leader_back() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].los = 6;
    let lead = spawn(&mut s, 0, t, Pos::new(17466, 4622));
    let host = spawn(&mut s, 0, t, Pos::new(17729, 3823));
    let f = spawn(&mut s, 0, t, Pos::new(13032, 7235));
    s.add_follow_order(f, lead, QueuePos::New);
    s.units[lead].on_map = false;
    s.units[lead].inside_unit = Some(host);
    let o = i64::from(s.units[f].index);
    s.work(f, 1 - o);
    s.units[f]
        .orders
        .retain(|o| matches!(o.body, Body::Follow(_)));
    // The leader comes out; the host leaves the map.
    s.units[lead].on_map = true;
    s.units[lead].inside_unit = None;
    s.units[host].on_map = false;
    s.work(f, 3 - o);
    let follow = s.units[f]
        .orders
        .iter()
        .find_map(|o| match o.body {
            Body::Follow(x) => Some(x),
            _ => None,
        })
        .expect("the follow stands: its leader is back on the map");
    assert_eq!(follow.target, lead, "ox/whom/uid are the leader again");
    let Body::Move(m) = s.units[f].orders[0].body else {
        panic!("no leg toward the leader: {:?}", s.units[f].orders);
    };
    assert!(
        (m.dest.x - 17466).abs() + (m.dest.y - 4622).abs() < 0x900,
        "the leg is laid toward the leader: {:?}",
        m.dest
    );
}

/// A pushed squad of three and its patrol, as `process_group` and
/// `process_patrol` build it (`docs/ORDERS.md` §27).
fn patrolling_squad() -> (Sim, [usize; 3], Pos) {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 0, t, Pos::new(10872, 7800));
    let b = spawn(&mut s, 0, t, Pos::new(11016, 7800));
    let c = spawn(&mut s, 0, t, Pos::new(10920, 7944));
    let mut g = group_of(0, &[a, b, c]);
    assert!(s.push_group(&mut g, true));
    let to = Pos::new(11136, 11904);
    s.group_action_patrol(&g, to, QueuePos::New);
    (s, [a, b, c], to)
}

fn patrol(s: &Sim, u: usize) -> Vec<crate::orders::PatrolOrder> {
    s.units[u]
        .orders
        .iter()
        .filter_map(|o| match o.body.clone() {
            Body::Patrol(p) => Some(p),
            _ => None,
        })
        .collect()
}

/// `Group::action_patrol@007030c0`: **every** member gets one
/// `GroupPatrolOrder` — no plain `PatrolOrder` exists — from the
/// group's place to the click, both on the 48-unit grid, with one id,
/// one leader and its own index; run184's block 642 has the points.
#[test]
fn a_patrol_is_one_group_patrol_order_a_member_from_the_group_s_place() {
    let (s, [a, b, c], _) = patrolling_squad();
    for (i, u) in [a, b, c].into_iter().enumerate() {
        let p = patrol(&s, u);
        assert_eq!(p.len(), 1, "one patrol on member {i}");
        let p = p[0].clone();
        assert_eq!(s.order_type(u), index::GROUP_PATROL);
        assert_eq!(
            p.live(),
            [Pos::new(10872, 7800), Pos::new(11160, 11928)],
            "the leader's place and the click, snapped"
        );
        assert_eq!((p.waypoint, p.leader, p.form_id), (0, a, i));
        assert_eq!(p.id, patrol(&s, a)[0].id);
    }
}

/// The click a shift adds, off its 48-unit cell's centre, so a raw point
/// and a snapped one are read apart.
const SHIFTED: Pos = Pos::new(12000, 12000);
const SHIFTED_CELL: Pos = Pos::new(12024, 12024);

/// **A patrol under shift appends its point where the leader patrols**
/// (item 5574, `docs/RECGAME.md` §228; `Group::action_patrol@
/// 007030c0:85`-`:95`, `:152`), run on a packet: `NEW` then `LAST` leaves
/// each member one patrol of three points, the third as clicked. The step
/// and the id stand, `order_num` moves, and a leg rebuilds all three.
#[test]
fn a_patrol_under_shift_appends_where_the_leader_patrols() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    let (was, num) = ([a, b, c].map(|u| patrol(&s, u)), s.group_order_num(&g));
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    let first = [Pos::new(10872, 7800), Pos::new(11160, 11928), SHIFTED];
    for (u, was) in [a, b, c].into_iter().zip(was) {
        let p = patrol(&s, u);
        assert_eq!(p.len(), 1, "no second patrol on {u}");
        assert_eq!(p[0].live(), first, "the third point raw");
        assert_eq!((p[0].id, p[0].waypoint), (was[0].id, was[0].waypoint));
    }
    assert_eq!(s.group_order_num(&g), num + 1);
    // The legs walk all three, and the first back again.
    for step in [1, 2, 0] {
        let p = patrol(&s, a)[0].clone();
        s.do_patrol(a, p);
        for u in [a, b, c] {
            let p = patrol(&s, u);
            assert_eq!(p.len(), 1);
            assert_eq!((p[0].live(), p[0].waypoint), (&first[..], step));
            // The leg walked: the patrol is the head again.
            s.kill_current_order(u);
        }
    }
}

/// **A patrol has no cap on its points** (`Group::action_patrol@
/// 007030c0:161`-`:165`, item 5723, `docs/RECGAME.md` §286), run on three
/// packets: the sixth shifted click leaves `num` and `size` 8 and 8, the
/// seventh 9 and 16, the eighth 10 and 16. The legs walk every point and
/// `redo_patrol_order@00706d90` copies all ten, then the first again.
#[test]
fn a_patrol_takes_a_tenth_point() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    let mut all = patrol(&s, a)[0].live().to_vec();
    for (num, size) in [
        (3, 4),
        (4, 4),
        (5, 8),
        (6, 8),
        (7, 8),
        (8, 8),
        (9, 16),
        (10, 16),
    ] {
        let to = Pos::new(SHIFTED.x - 200 * num, SHIFTED.y + 100 * num);
        s.group_action_patrol(&g, to, QueuePos::Last);
        all.push(to);
        for u in [a, b, c] {
            let p = patrol(&s, u);
            assert_eq!(p.len(), 1, "one patrol on {u}");
            assert_eq!(p[0].live(), all, "point {num} of {u}, as clicked");
            assert_eq!(p[0].size, size, "the room at {num}");
        }
    }
    for step in (1..10).chain([0]) {
        let p = patrol(&s, a)[0].clone();
        s.do_patrol(a, p);
        for u in [a, b, c] {
            let p = patrol(&s, u);
            assert_eq!((p.len(), p[0].waypoint), (1, step), "the leg of {u}");
            assert_eq!(p[0].live(), all, "the redone patrol of {u}");
            s.kill_current_order(u);
        }
    }
}

/// **A member that does not patrol takes a new one, queued last** (item
/// 5574), the leader's own appended; the new one's point is snapped.
#[test]
fn a_patrol_under_shift_is_a_new_one_where_the_member_has_none() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    s.close_orders(b);
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    for u in [a, c] {
        assert_eq!(patrol(&s, u).len(), 1);
        assert_eq!(patrol(&s, u)[0].live().last(), Some(&SHIFTED));
    }
    let p = patrol(&s, b);
    assert_eq!(p.len(), 1, "its own");
    assert_eq!((p[0].points.len(), p[0].points[1]), (2, SHIFTED_CELL));
}

/// **Where the leader does not patrol every member takes a new one**, one
/// already patrolling too (item 5574): the leader is asked, not the member.
#[test]
fn a_patrol_under_shift_is_a_new_one_for_all_where_the_leader_has_none() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    s.close_orders(a);
    assert_eq!(s.group_find_leader(&g), Some(a));
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    assert_eq!(patrol(&s, a).len(), 1);
    for u in [b, c] {
        let p = patrol(&s, u);
        assert_eq!(p.len(), 2, "a second patrol on {u}, queued last");
        assert_eq!((p[0].points.len(), p[1].points.len()), (2, 2));
        assert_eq!(p[1].points[1], SHIFTED_CELL);
    }
}

/// **A patrol takes the room its order's last use grew to** (item 5574,
/// `docs/RECGAME.md` §228): the dead order goes back to the pool at the
/// frame's end and not before, last given first out. Row 2054 on 10,301:
/// the group's 25 members patrol anew at size 4 where a new order is at 2.
#[test]
fn a_new_patrol_keeps_the_size_a_dead_one_grew_to() {
    let (mut s, [a, b, c], to) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    let sizes = |s: &Sim| [a, b, c].map(|u| patrol(s, u)[0].size);
    assert_eq!(sizes(&s), [2; 3], "new orders");
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    assert_eq!(sizes(&s), [4; 3], "the third point doubles the room");
    // The dead three wait: the same frame's next patrols are new.
    s.group_action_patrol(&g, to, QueuePos::New);
    assert_eq!(sizes(&s), [2; 3]);
    s.orders.patrols.cycle();
    s.group_action_patrol(&g, to, QueuePos::New);
    assert_eq!(sizes(&s), [4; 3]);
    // Two at 2 dead behind a 4: the last given is on the bottom.
    s.orders.patrols.cycle();
    s.group_action_patrol(&g, to, QueuePos::New);
    s.orders.patrols.cycle();
    for (u, size) in [(a, 4), (b, 2), (c, 2)] {
        let at = s.update_patrol_order(u, None).unwrap();
        if let Body::Patrol(p) = &mut s.units[u].orders[at].body {
            p.size = size;
        }
        s.close_orders(u);
    }
    s.orders.patrols.cycle();
    s.group_action_patrol(&g, to, QueuePos::New);
    assert_eq!(sizes(&s), [4, 2, 2], "first given, first out");
}

/// **A leg's insert takes its copy from the pool ahead of the members'
/// patrols, and gives it back** (item 5574; `copy_order@0072f900`,
/// `Group::finish_insert@0070e620:204`): a copy of three points in a new
/// order grows it from 1 to 3, what is missing and not double.
#[test]
fn a_leg_s_copy_comes_out_of_the_pool_and_goes_back() {
    use crate::orders::patrol_size;
    assert_eq!([patrol_size(1, 2), patrol_size(2, 3)], [2, 4]);
    assert_eq!([patrol_size(1, 3), patrol_size(4, 3)], [3, 4]);
    let (mut s, [a, ..], _) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    let p = patrol(&s, a)[0].clone();
    s.do_patrol(a, p);
    s.orders.patrols.cycle();
    let mut out: Vec<usize> = (0..5).map(|_| s.orders.patrols.get(false)).collect();
    assert_eq!(out.pop(), Some(1), "three patrols and the copy were given");
    assert_eq!(out, [4, 4, 4, 3], "the copy was given last");
}

/// **A leg's copy keeps the room of the order it was handed** (item 5574,
/// `docs/RECGAME.md` §228; the pass of 2026-12-25, evening, reader B's B4):
/// `copy_order@0072f900` asks the pool ahead of its switch, and
/// `make_valid` never shrinks what an order's last use grew to. The test
/// above copies into an empty pool, where a new order's 1 is the answer.
#[test]
fn a_leg_s_copy_keeps_the_room_of_the_order_it_was_handed() {
    let (mut s, [a, b, c], to) = patrolling_squad();
    let g = s.group_of(a).expect("the pushed squad");
    let sizes = |s: &Sim| [a, b, c].map(|u| patrol(s, u)[0].size);
    s.group_action_patrol(&g, SHIFTED, QueuePos::Last);
    s.group_action_patrol(&g, to, QueuePos::New);
    s.orders.patrols.cycle();
    // Three at 4 in the pool: the copy takes the first of them, the members
    // the other two and a new one.
    let p = patrol(&s, a)[0].clone();
    s.do_patrol(a, p);
    assert_eq!(sizes(&s), [4, 4, 2]);
    for u in [a, b, c] {
        s.kill_current_order(u);
    }
    s.orders.patrols.cycle();
    // The members' dead three at 2, then the copy: the next leg's copy and
    // the first two members take the 2s, the last member the copy's.
    let p = patrol(&s, a)[0].clone();
    s.do_patrol(a, p);
    assert_eq!(sizes(&s), [2, 2, 4], "the first leg's copy came back at 4");
}

/// **A Helicopter in a patrolled group is ordered like a ground unit**
/// (item 3967, `docs/GOLDEN.md` §173): `Group::action_patrol@007030c0`
/// hands off to the air patrol on a plane leader or `count(COUNT_DOMAIN,
/// 4)` — vslot `+0xc0`, `is_plane` — and a Helicopter is no plane, so a
/// squad with one and a Helicopter alone each take the land arm, every
/// member a `GroupPatrolOrder`. run1538's `0/6`..`0/9` on 622 and `0/10`
/// on 702.
#[test]
fn a_helicopter_in_a_patrolled_group_takes_the_land_arm() {
    let mut s = sim();
    let t = fighter(&mut s);
    let heli = flier(&mut s, true);
    let h = spawn(&mut s, 0, heli, Pos::new(3192, 7032));
    let a = spawn(&mut s, 0, t, Pos::new(10872, 7800));
    let b = spawn(&mut s, 0, t, Pos::new(11016, 7800));
    let mut g = group_of(0, &[h, a, b]);
    assert!(s.push_group(&mut g, true));
    s.group_action_patrol(&g, Pos::new(3456, 11136), QueuePos::New);
    for u in [h, a, b] {
        assert_eq!(patrol(&s, u).len(), 1, "a patrol on {u}");
        assert_eq!(s.order_type(u), index::GROUP_PATROL);
    }
    let lone = spawn(&mut s, 0, heli, Pos::new(5880, 5880));
    let mut g = group_of(0, &[lone]);
    assert!(s.push_group(&mut g, true));
    s.group_action_patrol(&g, Pos::new(11136, 11904), QueuePos::New);
    assert_eq!(patrol(&s, lone).len(), 1, "the lone Helicopter patrols");
}

/// **A cast that is no pack or unpack is not busy** (item 3988,
/// `docs/GOLDEN.md` §181): `UnitData::is_busy@0060a370` asks the head
/// cast's spell type `is_pack`/`is_unpack` (vslots `+0x50`/`+0x54`), so
/// a lone member mid-Bribe takes the patrol over its cast and one
/// mid-Pack is passed over. run1546's Spy `0/6` on 1115.
#[test]
fn a_lone_member_mid_bribe_takes_the_patrol_and_one_mid_pack_does_not() {
    use crate::orders::spell;
    let mut s = sim();
    let t = fighter(&mut s);
    for (sp, patrols) in [(spell::BRIBE, true), (spell::PACK, false)] {
        let u = spawn(&mut s, 0, t, Pos::new(10872, 7800));
        s.add_cast_order_on(u, sp, None, Pos::new(-1, -1), QueuePos::New, true);
        assert_eq!(s.is_busy(u), !patrols, "spell {sp:#x}");
        let mut g = group_of(0, &[u]);
        assert!(s.push_group(&mut g, true));
        s.group_action_patrol(&g, Pos::new(11136, 11904), QueuePos::New);
        assert_eq!(patrol(&s, u).len(), usize::from(patrols), "spell {sp:#x}");
    }
}

/// `Unit::do_patrol@005f1910` on the leader steps the waypoint and
/// hands the group an attack-move `QUEUE_FIRST`; the group's
/// `QUEUE_FIRST` halts the members and `redo_patrol_order@00706d90`
/// rebuilds each patrol behind the leg with the **leader's** step and
/// `form_id` — run184's squad carries `form_id 0` and `waypoint 1` on
/// all three on 642. A follower's `do_patrol` issues nothing.
#[test]
fn the_leader_s_leg_rebuilds_every_patrol_with_its_step() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    let Some(Body::Patrol(p)) = s.current_order(b).map(|o| o.body.clone()) else {
        panic!("the follower's head is its patrol");
    };
    s.do_patrol(b, p);
    assert_eq!(
        s.order_type(b),
        index::GROUP_PATROL,
        "a follower only idles"
    );
    let Some(Body::Patrol(p)) = s.current_order(a).map(|o| o.body.clone()) else {
        panic!("the leader's head is its patrol");
    };
    s.do_patrol(a, p);
    for u in [a, b, c] {
        assert_eq!(
            s.order_type(u),
            index::GROUP_ATTACK_TO,
            "the leg is at the head"
        );
        let ps = patrol(&s, u);
        assert_eq!(ps.len(), 1, "the patrol is rebuilt once, behind the leg");
        assert_eq!((ps[0].waypoint, ps[0].form_id), (1, 0));
        assert!(s.units[u].orders[1].has(flag::ACTION));
    }
    let Some(Body::Move(m)) = s.current_order(a).map(|o| o.body.clone()) else {
        panic!("a move");
    };
    assert_eq!(m.kind, MoveKind::AttackTo);
    assert!(
        !s.current_order(a).unwrap().has(flag::ACTION),
        "the leg carries no action bit: do_patrol passes action 0"
    );
}

/// `Unit::do_patrol@005f1910`'s arm for a unit in no group (`+0x80 < 0`,
/// item 5590, `docs/RECGAME.md` §236), which is asked **before** the leader:
/// a follower whose group has dropped it steps its own waypoint and lays
/// one bare `ATTACK_TO` at the head, on the point's 48-unit cell and facing
/// the bearing to the point as stored, and nobody else's list moves. The
/// step wraps at the last point.
#[test]
fn a_patroller_in_no_group_lays_its_own_leg() {
    let (mut s, [a, b, c], _) = patrolling_squad();
    s.units[b].group_ptr = None;
    // A point off its cell's centre, so the bearing and the destination
    // are read apart.
    let raw = Pos::new(11140, 11904);
    let first = patrol(&s, b)[0].points[0];
    if let Some(Body::Patrol(p)) = s.units[b].orders.front_mut().map(|o| &mut o.body) {
        p.points[1] = raw;
    }
    let others = [a, c].map(|u| s.units[u].orders.clone());
    for (step, to, dest) in [(1, raw, Pos::new(11160, 11928)), (0, first, first)] {
        let p = patrol(&s, b)[0].clone();
        assert_ne!(p.leader, b, "a follower's patrol");
        s.do_patrol(b, p);
        let here = s.units[b].pos;
        let angle = crate::movement::find_angle(to.x - here.x, to.y - here.y);
        assert_eq!(s.units[b].orders.len(), 2, "one leg over the patrol");
        assert_eq!(s.units[b].orders[0].flags, 0, "no action, no path");
        let Body::Move(m) = s.units[b].orders[0].body else {
            panic!("the leg is a plain move");
        };
        assert_eq!((m.kind, m.dest, m.angle), (MoveKind::AttackTo, dest, angle));
        assert_eq!((m.waypoint, m.last, m.coll), (dest, None, None));
        assert_eq!((m.facing, m.orig, m.pause), (None, None, 0));
        assert_eq!((m.retry, m.timer), (0, 0));
        assert!(m.group.is_none(), "an `ATTACKTOORDER`, no group's");
        assert_eq!(patrol(&s, b)[0].waypoint, step);
        assert_eq!(
            (s.units[b].orders_pos, s.units[b].movement.des_angle),
            (dest, angle),
            "`update_action` walked the new head"
        );
        s.units[b].orders.pop_front();
    }
    assert_eq!([a, c].map(|u| s.units[u].orders.clone()), others);
}

#[test]
fn action_halt_clears_the_orders_and_the_mask_exempts_siege() {
    let mut s = sim();
    let siege = siege_type(&mut s);
    let foot = fighter(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let m = spawn(&mut s, 1, siege, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, m]);
    for u in [a, m] {
        s.add_move_order(
            u,
            Pos::new(0x4000, 0x4000),
            MoveKind::MoveTo,
            QueuePos::New,
            true,
        );
    }
    s.group_action_halt(&g, 4);
    assert!(s.current_order(a).is_none(), "the footman halts");
    assert!(
        s.current_order(m).is_some(),
        "the mask's 4 bit exempts a siege unit"
    );
    s.group_action_halt(&g, 0);
    assert!(s.current_order(m).is_none());
}

/// **`action_halt` skips a member that is dead, off the map or a plane,
/// and the mask's 2 bit exempts a special unit** (item 3379,
/// `0070d0c0`, swept in `sweep::group_action_halt`; the sweep holds the
/// steps, this holds the view over this simulation).
#[test]
fn action_halt_skips_the_dead_the_absent_and_planes_and_the_mask_exempts_specials() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let mut plane = UnitType {
        hits: 100,
        ..UnitType::default()
    };
    plane.combat.domain = Domain::Air;
    let plane = s.add_unit_type(plane);
    let mut scout = UnitType {
        hits: 100,
        ..UnitType::default()
    };
    scout.cols.unit_flags2 |= uflags2::FLAG2_SCOUT;
    let scout = s.add_unit_type(scout);
    let ground = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let dead = spawn(&mut s, 1, foot, Pos::new(0x1100, 0x1000));
    let away = spawn(&mut s, 1, foot, Pos::new(0x1200, 0x1000));
    let flier = spawn(&mut s, 1, plane, Pos::new(0x1300, 0x1000));
    let special = spawn(&mut s, 1, scout, Pos::new(0x1400, 0x1000));
    let all = [ground, dead, away, flier, special];
    for u in all {
        s.add_move_order(
            u,
            Pos::new(0x4000, 0x4000),
            MoveKind::MoveTo,
            QueuePos::New,
            true,
        );
    }
    s.units[dead].health = 0;
    s.units[away].on_map = false;
    let g = group_of(1, &all);
    s.group_action_halt(&g, 2);
    assert!(s.current_order(ground).is_none(), "the footman halts");
    assert!(s.current_order(dead).is_some(), "a dead member is skipped");
    assert!(
        s.current_order(away).is_some(),
        "an absent member is skipped"
    );
    assert!(s.current_order(flier).is_some(), "a plane is skipped");
    assert!(
        s.current_order(special).is_some(),
        "the mask's 2 bit exempts a special unit"
    );
    s.group_action_halt(&g, 0);
    assert!(s.current_order(special).is_none(), "mask 0 halts it");
    assert!(s.current_order(dead).is_some() && s.current_order(away).is_some());
    assert!(s.current_order(flier).is_some());
}

/// **A human's 1, 2 or 5 kills an order it was not given** (item 2165,
/// `docs/GOLDEN.md` §79; `Group::action_stance@0070d440`'s middle arm):
/// a current order without the action bit goes, one with it stays, and a
/// computer's stays whatever it carries.
#[test]
fn a_human_s_stand_ground_kills_an_order_without_the_action_bit() {
    let mut s = sim();
    s.cities.nation[0].human = true;
    s.cities.nation[1].human = false;
    let t = fighter(&mut s);
    let found = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1000));
    let given = spawn(&mut s, 0, t, Pos::new(0x1100, 0x1000));
    let ai = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    for (u, action) in [(found, false), (given, true), (ai, false)] {
        s.add_move_order(
            u,
            Pos::new(0x4000, 0x4000),
            MoveKind::MoveTo,
            QueuePos::New,
            action,
        );
    }
    s.group_action_stance(
        &group_of(0, &[found, given]),
        stance_option(Stance::StandGround),
    );
    s.group_action_stance(&group_of(1, &[ai]), stance_option(Stance::StandGround));
    assert!(s.current_order(found).is_none(), "a found order goes");
    assert!(s.current_order(given).is_some(), "a given one stays");
    assert!(s.current_order(ai).is_some(), "a computer's stays");
    assert_eq!(s.units[found].combat.stance, Stance::StandGround);
}

#[test]
fn action_stance_writes_the_combat_stance_and_cycles_on_a_negative() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, b]);
    assert_eq!(s.group_stance_type(&g), StanceType::Combat);
    s.units[a].combat.mandatory = true;
    s.group_action_stance(&g, stance_option(Stance::Raid));
    assert_eq!(s.units[a].combat.stance, Stance::Raid);
    assert_eq!(s.units[b].combat.stance, Stance::Raid);
    assert!(!s.units[a].combat.mandatory, "3 clears mandatory");
    // −1 steps forward from the leader's current option, 3 → 4.
    s.group_action_stance(&g, -1);
    assert_eq!(s.units[a].combat.stance, Stance::Raze);
    // −2 steps back, 4 → 3.
    s.group_action_stance(&g, -2);
    assert_eq!(s.units[a].combat.stance, Stance::Raid);
    // And it wraps at the six combat options.
    s.group_action_stance(&g, stance_option(Stance::HoldFire));
    s.group_action_stance(&g, -1);
    assert_eq!(s.units[a].combat.stance, Stance::Aggressive);
}

/// **A stance press is a think on the next frame** (item 3962,
/// `docs/AI.md` §406): `action_stance` raises `flags & 0x10` on every
/// member, so an idle member off its one-in-sixteen phase passes
/// `Unit::think`'s gate, and the think's exit drops the bit again.
#[test]
fn a_stance_press_lets_an_idle_member_past_the_think_gate() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, b]);
    for u in [a, b] {
        s.units[u].idle = 6;
    }
    s.group_action_stance(&g, stance_option(Stance::Defensive));
    assert!(
        s.units[a].cant_reach && s.units[b].cant_reach,
        "every member takes the bit"
    );
    // Off phase: `(frame + o) % 16 != 0`.
    let frame = 17 - i64::from(s.units[a].index);
    s.think(a, frame);
    assert!(!s.units[a].cant_reach, "the think ran, and dropped it");
    // Without the press the gate holds, and the bit stays as it was.
    s.units[b].cant_reach = false;
    let frame = 17 - i64::from(s.units[b].index);
    s.think(b, frame);
    assert!(!s.units[b].cant_reach);
}

/// **A defeated seat's unit leaves `think` at `:98` and keeps the bit**
/// (item 3983, `docs/AI.md` §415): `Leader::defeat` sets
/// `leader_flags2 & 2`, the first test past the gate.
#[test]
fn a_defeated_seat_s_unit_keeps_the_bit_through_think() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    s.units[a].idle = 1;
    s.units[a].cant_reach = true;
    s.leaders.defeated[1] = true;
    s.think(a, 17);
    assert!(
        s.units[a].cant_reach,
        "the defeated seat's think returns at :98"
    );
    s.leaders.defeated[1] = false;
    s.think(a, 18);
    assert!(!s.units[a].cant_reach, "a live seat's think drops it");
}

#[test]
fn siege_attack_to_is_an_attack_move_when_the_group_has_no_siege() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, b]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    for u in [a, b] {
        assert_eq!(
            s.order_type(u),
            index::GROUP_ATTACK_TO,
            "no siege, no wagon, no hero: the whole group attack-moves"
        );
    }
}

#[test]
fn siege_attack_to_sends_the_siege_and_leaves_the_escort_behind() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let siege = siege_type(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let m = spawn(&mut s, 1, siege, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, m]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    assert_eq!(s.order_type(m), index::ATTACK_TO, "the siege advances");
    assert_eq!(s.order_type(a), index::GUARD, "and the escort guards it");
    assert!(
        matches!(s.units[a].orders[0].body, Body::Guard(g) if g.target == m),
        "on the anchor: {:?}",
        s.units[a].orders
    );
}

fn wagon_type(sim: &mut Sim) -> usize {
    sim.add_unit_type(UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::SUPPLY_OR_HERO,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..UnitType::default()
    })
}

/// Golden chapter four's 1277 in miniature (`docs/ORDERS.md` §24): an
/// AI army with a Supply Wagon and no siege sends the wagon on, and
/// every other member takes a `GUARD` on it, at the head of its list,
/// with its slot's offset from `compute_form` laid out at the wagon.
#[test]
fn a_siegeless_army_s_wagon_is_the_anchor_and_the_rest_guard_it() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, foot, Pos::new(0x1030, 0x1000));
    let c = spawn(&mut s, 1, foot, Pos::new(0x1060, 0x1000));
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1400, 0x1400));
    let g = group_of(1, &[a, b, c, w]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    assert_eq!(s.order_type(w), index::ATTACK_TO, "the wagon walks in");
    let mut dy = None;
    for u in [a, b, c] {
        let Some(Body::Guard(o)) = s.units[u].orders.front().map(|o| &o.body) else {
            panic!("{u} does not guard: {:?}", s.units[u].orders);
        };
        assert_eq!(o.target, w);
        assert_eq!(o.guard, s.units[w].pos, "the post starts at the target");
        assert_eq!((o.idle, o.retry), (0, 0));
        assert!(s.units[u].orders[0].has(flag::ACTION));
        // One rank, behind the phantom artillery rank reserved for
        // the wagon: every figure shares the rank's depth.
        assert_eq!(*dy.get_or_insert(o.dy), o.dy);
    }
    // A second call rewrites the offsets in place rather than
    // stacking a second guard (`update_guard_order`).
    s.group_action_guard(&g, w, QueuePos::New, true);
    assert_eq!(s.units[a].orders.len(), 1);
}

/// **A hero carrying the supply bit is the supply arm's anchor** (item
/// 3682, `docs/AI.md` §346.2): `UnitData::is_supply@0046ce80` is the
/// raw `unit_flags2 & 0x40`, so The Citizen (TY 356, both `0x40` and
/// `0x20`) at the list's head is taken before a Supply Wagon behind it
/// — run1334's merged army 1/0 kept guarding its Citizen `1/17` when
/// group 67's wagons joined on 4348.
#[test]
fn a_hero_with_the_supply_bit_is_the_anchor_before_a_later_wagon() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let citizen = s.add_unit_type(UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::SUPPLY_OR_HERO | uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..UnitType::default()
    });
    let h = spawn(&mut s, 1, citizen, Pos::new(0x1400, 0x1000));
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1400, 0x1400));
    let g = group_of(1, &[h, a, w]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    assert_eq!(s.order_type(h), index::ATTACK_TO, "the Citizen walks in");
    for u in [a, w] {
        let Some(Body::Guard(o)) = s.units[u].orders.front().map(|o| &o.body) else {
            panic!("{u} does not guard: {:?}", s.units[u].orders);
        };
        assert_eq!(o.target, h, "{u} guards the Citizen");
    }
}

/// **The anchor's sub-group lays out on its own record** (§26, item
/// 736): `action_siege_attack_to@0070d830` builds it on the stack with
/// `Group::clear(-1)`, so its `facing` is 0 whatever the parent's is,
/// and what the layout writes is discarded. Great Lakes' Despot took
/// army 3's `facing 1` onto its `ATTACK_TO` on 15351 where the original
/// carries 0, and that mirror came back into `unit_masks & 2` when the
/// move died.
#[test]
fn the_anchor_s_sub_group_lays_out_on_its_own_cleared_facing() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let slot = s.init_army(1, None);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1400, 0x1000));
    for u in [a, w] {
        s.army_add_unit(1, slot, u);
        s.units[u].movement.set_facing(Angle::NORTH);
    }
    s.ai.armies[1].list[slot].group.facing = true;
    let before = s.ai.armies[1].list[slot].group.clone();
    let g = s.army_group(1, slot);
    s.group_action_siege_attack_to(&g, Pos::new(0x1400, 0x4000), Angle::NORTH);
    assert_eq!(s.order_type(w), index::ATTACK_TO, "the wagon walks in");
    let facing = s.units[w].orders.iter().find_map(|o| match o.body {
        Body::Move(m) => Some(m.facing),
        _ => None,
    });
    assert_eq!(
        facing,
        Some(Some(false)),
        "the stack record's 0, not the army's 1: {:?}",
        s.units[w].orders
    );
    let after = &s.ai.armies[1].list[slot].group;
    assert!(after.facing, "the army's own flag is left alone");
    assert_eq!(
        (after.o, after.o_angle, after.order_num),
        (before.o, before.o_angle, before.order_num),
        "and the sub-group's layout is not written onto the army's record"
    );
}

/// **A member's dying move hands its mirror to the army, not to the
/// stack** (`docs/AI.md` §212, item 2155). The sub-group's layout
/// clears each member's orders first, and `kill_current_order`'s
/// hand-back goes through the unit's `+0x80`, the real group. run820's
/// Supply Wagon `1/205`, its army's leader and its only sub-group
/// member, re-took its march on 4082 facing south of the march's
/// bearing: the dying move handed back 1, and the layout read it off
/// the stack record, so the new `ATTACK_TO` carried 0 where the
/// original's carries 1 — and on 4338 its hand-back cleared the
/// wagon's `unit_masks & 2` there and left it here, which turned the
/// guarding helicopters' posts. Made to fail on purpose by writing the
/// hand-back to the seat's record: `Some(Some(false))`.
#[test]
fn a_member_s_dying_move_hands_its_mirror_to_the_army_not_the_stack() {
    let mut s = sim();
    let wagon = wagon_type(&mut s);
    let slot = s.init_army(1, None);
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1400, 0x1000));
    s.army_add_unit(1, slot, w);
    s.units[w].movement.set_facing(Angle::SOUTH);
    let to = Pos::new(0x1400, 0x4000);
    s.add_move_facing_order(
        w,
        to,
        MoveKind::AttackTo,
        QueuePos::New,
        true,
        Angle::NORTH,
        Some(false),
        false,
    );
    assert!(!s.ai.armies[1].list[slot].group.facing);
    let g = s.army_group(1, slot);
    s.group_action_siege_attack_to(&g, to, Angle::NORTH);
    let facing = s.units[w].orders.iter().find_map(|o| match o.body {
        Body::Move(m) => Some(m.facing),
        _ => None,
    });
    assert_eq!(
        facing,
        Some(Some(true)),
        "the stack's 0 against a leader facing away: {:?}",
        s.units[w].orders
    );
    assert!(
        s.ai.armies[1].list[slot].group.facing,
        "the army's record keeps the dying move's hand-back"
    );
}

/// **A siege unit's slot is copied back into the army's table at its
/// own index** (`action_siege_attack_to@0070d830`, the loop after the
/// sub-group's move; item 1493, `docs/AI.md` §128). The sub-group lays
/// out on its own record; the parent's `off`, `curr` and `angles` at
/// each siege member's *parent* index take that slot, and
/// `Unit::replace_form_id@005fd420` re-points the member's group order
/// at the parent index. Great Sahara at Toughest: `1/141`'s `off` (23,
/// 0) at index 62, past the army's `form_num` 27, which
/// `refresh_group_order` reads. Made to fail on purpose by removing the
/// copy: the tail stays zero and the second bombard's order names its
/// index in the sub-group, 1.
#[test]
fn a_siege_unit_s_slot_is_copied_into_the_army_s_table_at_its_own_index() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let siege = siege_type(&mut s);
    s.tables.unit_types[siege].combat.x_spacing = 0x120;
    s.tables.unit_types[siege].combat.y_spacing = 0x120;
    let slot = s.init_army(1, None);
    let mut all = Vec::new();
    for (i, ty) in [foot, foot, foot, siege, siege].into_iter().enumerate() {
        let u = spawn(&mut s, 1, ty, Pos::new(0x1000 + 0x60 * i as i32, 0x1000));
        s.army_add_unit(1, slot, u);
        all.push(u);
    }
    let g = s.army_group(1, slot);
    s.group_action_siege_attack_to(&g, Pos::new(0x1400, 0x4000), Angle::NORTH);
    let (m1, m2) = (all[3], all[4]);
    let form_id = |u: usize| s.current_move(u).and_then(|m| m.group).map(|gm| gm.form_id);
    assert_eq!(form_id(m1), Some(3), "the leader's index in the army");
    assert_eq!(form_id(m2), Some(4), "and the follower's, not 1");
    let st = &s.ai.armies[1].list[slot].group;
    assert_eq!(
        st.off[3],
        (0, 0),
        "the sub-group's leader sits at its origin"
    );
    assert_ne!(st.off[4], (0, 0), "the second slot: {:?}", st.off);
    assert_ne!(st.curr[4], Pos::new(0, 0), "and its rotated twin");
    // And `update_positions` walks `form_num` slots, so a frame of the
    // leader's rotation leaves the tail's `curr` as the copy made it.
    let before = st.curr[4];
    s.group_update_positions(&g, m1);
    assert_eq!(s.ai.armies[1].list[slot].group.curr[4], before);
}

/// **The anchor's sub-group sorts its own list, not the army's**
/// (`docs/GROUPS.md` §27, East Indies 17402). The army holds a wagon, a
/// fighter and a squad's tail without its captain — the list
/// `Group::sort` re-seats. The siege arm's sub-group is the wagon
/// alone, so its sort is a no-op: the wagon takes a **plain**
/// `ATTACK_TO`, and the army's list is left as it was. Made to fail on
/// purpose by sorting the seat: the army's list comes back re-seated
/// and the wagon walks under a `GROUP_ATTACK_TO` of five.
#[test]
fn the_anchor_s_sub_group_sorts_its_own_list_and_walks_alone() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, foot, Pos::new(0x1100, 0x1000));
    let cap = spawn(&mut s, 1, foot, Pos::new(0x2000, 0x2000));
    let mid = spawn(&mut s, 1, foot, Pos::new(0x2030, 0x2000));
    let tail = spawn(&mut s, 1, foot, Pos::new(0x2060, 0x2000));
    for (f, up) in [(mid, cap), (tail, mid)] {
        s.units[f].captain = false;
        s.units[f].o_up = Some(up);
        s.units[up].o_down = Some(f);
    }
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, w);
    s.army_add_unit(1, slot, b);
    let mut sq = Group::stack(1);
    s.group_add(&mut sq, cap);
    assert!(s.push_group(&mut sq, true));
    s.army_add_unit(1, slot, tail);
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![w, b, tail],
        "the stray tail"
    );
    let g = s.army_group(1, slot);
    s.group_action_siege_attack_to(&g, Pos::new(0x1400, 0x4000), Angle::NORTH);
    let m = s.current_move(w).expect("the wagon walks in");
    assert_eq!(m.kind, MoveKind::AttackTo);
    assert!(
        m.group.is_none(),
        "a sub-group of one lays out a plain move: {:?}",
        m.group
    );
    assert_eq!(
        s.ai.armies[1].list[slot].units,
        vec![w, b, tail],
        "and the army's list is not the one sorted"
    );
}

/// `Unit::do_attack_to_pause@005f22a0` (`docs/ORDERS.md` §24.9),
/// golden chapter four's 1415 in miniature: a Supply Wagon on an
/// attack-move, seated in a group, looks on its own fifteen-frame phase
/// at the group's armed captains within `0x600` of it, and waits
/// fifteen frames when no fewer than half of them are fighting — which
/// **one** near captain that is only walking satisfies, `1 / 2` being
/// 0. Two near and neither fighting do not. Nor does a captain out of
/// reach.
#[test]
fn an_unarmed_attack_mover_waits_on_its_phase_for_a_captain_at_its_heels() {
    let case = |near: &[i32]| -> i32 {
        let mut s = sim();
        let foot = fighter(&mut s);
        let wagon = wagon_type(&mut s);
        let at = Pos::new(0x2000, 0x2000);
        let w = spawn(&mut s, 1, wagon, at);
        let mut list = vec![w];
        for &dx in near {
            let a = spawn(&mut s, 1, foot, Pos::new(at.x + dx, at.y));
            s.add_move_order(
                a,
                Pos::new(0x6000, 0x2000),
                MoveKind::AttackTo,
                QueuePos::New,
                true,
            );
            list.push(a);
        }
        let mut g = group_of(1, &list);
        assert!(s.push_group(&mut g, true));
        s.add_move_order(
            w,
            Pos::new(0x6000, 0x2000),
            MoveKind::AttackTo,
            QueuePos::New,
            true,
        );
        let dest = s.current_move(w).expect("the wagon's attack-move").dest;
        let o = i64::from(s.units[w].index);
        // Off the phase first: nothing looks.
        s.do_attack_to_tail(w, 16 - o, dest);
        assert_eq!(s.current_move(w).unwrap().pause, 0, "off the phase");
        s.do_attack_to_tail(w, 15 - o, dest);
        s.current_move(w).unwrap().pause
    };
    assert_eq!(case(&[0x300]), 15, "one walking captain near: 0 >= 1 / 2");
    assert_eq!(case(&[0x300, -0x300]), 0, "two near, none fighting");
    assert_eq!(case(&[0x700]), 0, "out of reach: 0x700 > 0x600");
}

/// **The pause counts a captain whose slot is open past its hits** (item
/// 5393, `docs/RECGAME.md` §195): `Group::is_attacking_near@00710e40:30`
/// asks a member vslot `+8` (`SubObjectData::is_active`, the slot's bit)
/// and `is_on_map`, and never hit points. Row 29's who 4 `o` 10 (type 63)
/// takes `pause` 15 on 14,286 in run2591 beside `o` 42, open at `myhits`
/// 200 under `damage` 210; this crate skipped the captain on `alive()`.
#[test]
fn an_attack_mover_waits_for_a_captain_whose_slot_is_open_past_its_hits() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let at = Pos::new(0x2000, 0x2000);
    let w = spawn(&mut s, 1, wagon, at);
    let a = spawn(&mut s, 1, foot, Pos::new(at.x + 0x300, at.y));
    s.add_move_order(
        a,
        Pos::new(0x6000, 0x2000),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
    );
    let mut g = group_of(1, &[w, a]);
    assert!(s.push_group(&mut g, true));
    s.add_move_order(
        w,
        Pos::new(0x6000, 0x2000),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
    );
    s.units[a].health = -10;
    s.units[a].open_past_hits = true;
    let dest = s.current_move(w).expect("the wagon's attack-move").dest;
    let o = i64::from(s.units[w].index);
    s.do_attack_to_tail(w, 15 - o, dest);
    assert_eq!(
        s.current_move(w).unwrap().pause,
        15,
        "the open captain is near: 0 >= 1 / 2"
    );
}

/// **`Groups::process` keeps an army's member whose slot is open past its
/// hits** (item 5393, `docs/RECGAME.md` §195): the slot's turn runs
/// `Group::normalize@00711540`, whose prune at `:50` drops on
/// `(+8 & 1) == 0` and reads no hit points. Row 29's group 259 (who 4,
/// army 2) holds `num` 88 on 14,276 in run2591, frame 14,275 being
/// `3 mod 64` as 259 is; this crate dropped `o` 42 on `alive()`.
#[test]
fn groups_process_keeps_an_army_s_member_whose_slot_is_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, slot, u);
    }
    s.army_normalize(1, slot);
    let pool = s.ai.armies[1].list[slot].group.pool.expect("seated");
    // Open past its hits: it stays. Closed: it leaves.
    s.units[b].health = -10;
    s.units[b].open_past_hits = true;
    s.units[c].health = 0;
    s.groups_process(i64::from(pool));
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b]);
}

/// **`pUVar1 == param_1`** (`Unit::do_attack_to@005f2320`, `docs/AI.md`
/// §135): the look runs only while the order it was dispatched for
/// still heads the list. A guard's leg whose `timer` runs out on the
/// look's phase is killed (`do_move@005f7b30:184`), and `work` has the
/// guard lay a **new** leg to the same post. That leg is not the order
/// `do_attack_to` was called for, so the unarmed wagon does not pause
/// on it — French East Indies' President `1/67` on 17243, whose post
/// had not moved. The control, a leg with time left, pauses fifteen.
#[test]
fn a_guard_s_leg_that_timed_out_is_a_new_order_and_takes_no_pause() {
    let pause = |timed_out: bool| -> i32 {
        let mut s = sim();
        let foot = fighter(&mut s);
        let wagon = wagon_type(&mut s);
        let w = spawn(&mut s, 1, wagon, Pos::new(8211, 32341));
        s.units[w].movement.heading = Angle(535_429_120);
        s.add_move_order(
            w,
            Pos::new(20000, 20000),
            MoveKind::AttackTo,
            QueuePos::New,
            true,
        );
        let at = Pos::new(13438, 26412);
        let g = spawn(&mut s, 1, wagon, at);
        let a = spawn(&mut s, 1, foot, Pos::new(at.x + 0x300, at.y));
        s.add_move_order(
            a,
            Pos::new(0x6000, 0x2000),
            MoveKind::AttackTo,
            QueuePos::New,
            true,
        );
        let mut grp = group_of(1, &[g, a]);
        assert!(s.push_group(&mut grp, true));
        s.add_guard_order(g, w, 0, 264, QueuePos::New);
        let o = i64::from(s.units[g].index);
        s.work(g, 1 - o);
        let leg = s.current_move(g).expect("the guard's leg");
        assert_eq!((leg.kind, leg.pause), (MoveKind::AttackTo, 0));
        if timed_out {
            s.units[g].orders[0].move_mut().unwrap().timer = 1;
        }
        // The look's phase.
        s.work(g, 15 - o);
        let m = s.current_move(g).expect("a leg again");
        assert_eq!((m.kind, m.dest), (MoveKind::AttackTo, leg.dest));
        m.pause
    };
    assert_eq!(pause(false), 15, "the same leg: the wagon waits");
    assert_eq!(pause(true), 0, "a new leg to the same post: no look");
}

/// `do_guard`'s reposition: a guard off its post beside a moving
/// target is given an `ATTACK_TO` leg to the post, at the head,
/// without the action bit, stepped the same frame — so its `timer`,
/// thirty frames a world cell of Manhattan distance, reads one less.
///
/// **Every number is run133's** (`docs/ORDERS.md` §24): the three
/// hoplites' and the wagon's block-1276 positions and the wagon's
/// heading, the offsets `action_guard` gave them, and the posts,
/// angle and timers the original printed on block 1277. It is the
/// arithmetic of the post — `sinx`/`cosx` of the target's heading on
/// `dy` and `dx`, the 48-unit snap, the world-cell timer — checked
/// against the original's own answer on the original's own input.
#[test]
fn a_guard_off_its_post_walks_to_it_on_a_timed_leg_the_same_frame() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let w = spawn(&mut s, 1, wagon, Pos::new(8211, 32341));
    s.units[w].movement.heading = Angle(535_429_120);
    s.add_move_order(
        w,
        Pos::new(20000, 20000),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
    );
    let cases = [
        // (block-1276 position, dx, the post, the timer on 1277)
        ((13438, 26412), 0, (8376, 32136), 419),
        ((13430, 26268), 144, (8520, 32232), 389),
        ((13445, 26555), -144, (8280, 32040), 419),
    ];
    for ((x, y), dx, (px, py), timer) in cases {
        let a = spawn(&mut s, 1, foot, Pos::new(x, y));
        s.add_guard_order(a, w, dx, 264, QueuePos::New);
        // A frame off both sixteen-frame phases and the review's.
        let o = i64::from(s.units[a].index);
        s.work(a, 1 - o);
        let post = Pos::new(px, py);
        let head = s.units[a].orders[0].clone();
        let Body::Move(m) = head.body else {
            panic!("no leg: {:?}", s.units[a].orders);
        };
        assert_eq!((m.kind, m.dest), (MoveKind::AttackTo, post), "dx {dx}");
        assert_eq!(m.angle, Angle(535_429_120), "the moving target's heading");
        assert!(!head.has(flag::ACTION));
        assert_eq!(m.timer, timer, "dx {dx}");
        let Body::Guard(g) = s.units[a].orders[1].body else {
            panic!("the guard is not under the leg");
        };
        assert_eq!((g.guard, g.idle, g.retry), (post, 0, 0));
    }
}

/// **The target's own mirror, `unit_masks & 2`** (`docs/GROUPS.md`
/// §25): `do_guard` negates `dx` at `5e5fed` when the guarded unit
/// carries it. **Every number is run196's**: The Despot `1/79` on
/// block 15094 at (42855, 22630), heading −14221312 and `unit_masks`
/// 0x4000A, and the three Longbowmen's `action_guard` offsets. The posts
/// are the ones the original printed on block 15095. `1/78`'s 22392
/// comes from the heading's `sinx` on the negated `dx`. Without the
/// mirror, `1/77` and `1/78` trade posts, which is what this crate
/// printed before item 711.
#[test]
fn a_guard_s_offset_is_mirrored_by_its_target_s_own_flag() {
    let posts = |mirror: bool| {
        let mut s = sim();
        let foot = fighter(&mut s);
        let wagon = wagon_type(&mut s);
        let w = spawn(&mut s, 1, wagon, Pos::new(42855, 22630));
        s.units[w].movement.heading = Angle(-14_221_312);
        s.units[w].movement.mirror = mirror;
        s.add_move_order(
            w,
            Pos::new(39480, 20184),
            MoveKind::AttackTo,
            QueuePos::New,
            true,
        );
        [0, -144, 144].map(|dx| {
            let a = spawn(&mut s, 1, foot, Pos::new(42648, 20472));
            s.add_guard_order(a, w, dx, 264, QueuePos::New);
            let o = i64::from(s.units[a].index);
            s.work(a, 1 - o);
            let Body::Guard(g) = s.units[a].orders[1].body else {
                panic!("no leg: {:?}", s.units[a].orders);
            };
            (g.guard.x, g.guard.y)
        })
    };
    assert_eq!(
        posts(true),
        [(42840, 22344), (42984, 22344), (42696, 22392)],
        "run196's 1/76, 1/77 and 1/78 on block 15095"
    );
    assert_eq!(
        posts(false),
        [(42840, 22344), (42696, 22392), (42984, 22344)],
        "unmirrored, the flanks trade posts"
    );
}

/// `unit_masks & 2`'s two writers (`docs/GROUPS.md` §25), for a unit
/// that leads no group. `Unit::set_angle@00605400` flips it on a turn
/// `reversing` admits (`605424`) and leaves it on a smaller one, in
/// every port of `set_angle`. `Unit::kill_current_order`'s move branch
/// writes the handed-back mirror into it (`5e3087`/`5e308d`). Both
/// writes come **before** the leader test, so a lone unit takes them.
#[test]
fn a_unit_s_own_mirror_flips_on_a_reversing_turn_leader_or_not() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    s.units[a].movement.heading = Angle(0x5555_5555);
    assert!(
        !s.units[a].movement.mirror,
        "born clear, as run192's 0x40000"
    );
    // run192's Despot on 14985: 0x55555555 → −756678656, reversing.
    s.unit_set_angle(a, Angle(-756_678_656));
    assert!(s.units[a].movement.mirror, "a reversing turn sets it");
    s.unit_set_angle(a, Angle(-756_678_656 + 0x1000_0000));
    assert!(s.units[a].movement.mirror, "a smaller one leaves it");
    s.units[a].movement.set_heading(Angle(0x4000_0000));
    assert!(
        !s.units[a].movement.mirror,
        "the ordinary path flips it too"
    );
    s.hand_back_facing(a, true, Angle(0x4000_0000));
    assert!(
        s.units[a].movement.mirror,
        "a dying move hands its mirror back"
    );
    s.hand_back_facing(a, true, Angle(-0x4000_0000));
    assert!(
        !s.units[a].movement.mirror,
        "inverted when the unit has turned"
    );
}

/// On its post beside a target that stands, a guard faces **outward**
/// — `find_angle(post − target)` — and counts `idle`; a dead target
/// ends the order.
#[test]
fn a_guard_on_its_post_faces_out_and_a_dead_target_ends_it() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1000, 0x1000));
    s.units[w].movement.heading = Angle(0);
    // `dy` 264 at heading 0 is 264 south of the target; its cell centre.
    let post = Pos::new(0x1000 / 48 * 48 + 24, (0x1000 - 264) / 48 * 48 + 24);
    let a = spawn(&mut s, 1, foot, post);
    s.add_guard_order(a, w, 0, 264, QueuePos::New);
    let frame = 1; // `o + frame` off both sixteen-frame phases
    s.work(a, frame);
    assert_eq!(s.order_type(a), index::GUARD, "no leg: already on the post");
    let Body::Guard(g) = s.units[a].orders[0].body else {
        unreachable!()
    };
    assert_eq!((g.guard, g.idle), (post, 1));
    assert_eq!(
        s.units[a].movement.heading,
        find_angle(post.x - 0x1000, post.y - 0x1000)
    );
    s.units[w].health = 0;
    s.work(a, frame + 1);
    assert_eq!(s.order_type(a), index::NONE);
}

/// The review's `GUARD` arm (`Unit::work@0060d4a0`): on the
/// sixty-four-frame phase the reposition leg is dropped and `do_guard`
/// issues a fresh one the same frame; off it the leg runs on.
#[test]
fn the_review_drops_a_guard_s_leg_on_the_sixty_four_frame_phase() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x3000, 0x3000));
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1000, 0x1000));
    s.add_move_order(
        w,
        Pos::new(20000, 20000),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
    );
    s.add_guard_order(a, w, 0, 264, QueuePos::New);
    let o = i64::from(s.units[a].index);
    s.work(a, 1 - o);
    let timer = |s: &Sim| match s.units[a].orders[0].body {
        Body::Move(m) => m.timer,
        _ => panic!("no leg"),
    };
    let first = timer(&s);
    s.work(a, 2 - o);
    assert_eq!(timer(&s), first - 1, "off the phase the leg runs on");
    s.work(a, 64 - o);
    assert_eq!(s.units[a].orders.len(), 2, "one leg over the guard");
    assert!(
        timer(&s) > first - 2,
        "on it the leg is re-issued: {}",
        timer(&s)
    );
}

// ------------------------------------------------------------------
// The second reading's corrections (`docs/audit/2026-08-25-groups.md`)
// ------------------------------------------------------------------

#[test]
fn halt_clears_the_group_s_form_and_leaves_every_member_s_own() {
    // `action_halt@0070d0c0:29`: `GroupData.form = −1` is written once,
    // on the **group**, before any member is examined. No unit's `+0xaa`
    // is touched — and `get_form` reads the unit bytes, so writing them
    // would make the group's next move inherit −1 instead of the form
    // the members still carry.
    let mut s = sim();
    let t = fighter(&mut s);
    let slot = s.init_army(1, None);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x4000, 0x4000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(
        s.ai.armies[1].list[slot].group.form, 0,
        "the move settled 0"
    );
    assert_eq!(s.group_get_form(&g), 0, "and wrote it to both members");

    s.group_action_halt(&g, 0);
    assert_eq!(
        s.ai.armies[1].list[slot].group.form, -1,
        "the halt clears the group's own form"
    );
    assert_eq!(
        s.group_get_form(&g),
        0,
        "and leaves every member's +0xaa where it was"
    );
}

#[test]
fn stance_cycles_from_the_modal_option_not_the_leader_s() {
    // `action_stance@0070d440:38` seeds the cycle with
    // `get_stance_option(NULL)` — the modal option over the members —
    // not with the leader's own stance.
    let mut s = sim();
    let t = fighter(&mut s);
    let lead = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let g = group_of(1, &[lead, b, c]);
    s.units[lead].combat.stance = Stance::Raid; // option 3
    s.units[b].combat.stance = Stance::Aggressive; // option 0
    s.units[c].combat.stance = Stance::Aggressive; // option 0
    s.group_action_stance(&g, -1);
    assert_eq!(
        s.units[lead].combat.stance,
        Stance::Defensive,
        "the modal option is 0, so −1 steps to 1 — not to 4 from the leader's 3"
    );
}

#[test]
fn stance_skips_a_plane_but_not_a_helicopter() {
    // `action_stance@0070d440:95`: vslot `+0xc0` is `is_plane`, so a
    // plane never receives a stance. A helicopter carries `unit_flags`
    // bit `f` and is not a plane, so it does.
    let mut s = sim();
    let plane = flier(&mut s, false);
    let heli = flier(&mut s, true);
    let foot = fighter(&mut s);
    let f = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let p = spawn(&mut s, 1, plane, Pos::new(0x1100, 0x1000));
    let h = spawn(&mut s, 1, heli, Pos::new(0x1200, 0x1000));
    let g = group_of(1, &[f, p, h]);
    s.group_action_stance(&g, stance_option(Stance::Raze));
    assert_eq!(s.units[f].combat.stance, Stance::Raze);
    assert_eq!(
        s.units[p].combat.stance,
        Stance::Aggressive,
        "a plane is skipped"
    );
    assert_eq!(
        s.units[h].combat.stance,
        Stance::Raze,
        "a helicopter is not a plane"
    );
}

#[test]
fn a_helicopter_takes_a_group_move_where_a_plane_does_not() {
    // The same `is_plane` split at every action's inner loop
    // (`group_member_orderable`), on a group the helicopter leads: a
    // plane leader returns before the loop (item 4481,
    // `action_move_near@00704990:329`–`345`), so then neither moves.
    let mut s = sim();
    let plane = flier(&mut s, false);
    let heli = flier(&mut s, true);
    let p = spawn(&mut s, 1, plane, Pos::new(0x1000, 0x1000));
    let h = spawn(&mut s, 1, heli, Pos::new(0x1100, 0x1000));
    let move_to = |s: &mut Sim, g: &Group| {
        s.group_action_move_to(
            g,
            Pos::new(0x4000, 0x4000),
            QueuePos::New,
            true,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
    };
    let led_by_plane = group_of(1, &[p, h]);
    assert_eq!(s.group_find_leader(&led_by_plane), Some(p));
    move_to(&mut s, &led_by_plane);
    assert_eq!(s.order_type(p), index::NONE, "a plane leader: no move");
    assert_eq!(s.order_type(h), index::NONE, "not even the helicopter's");
    let led_by_heli = group_of(1, &[h, p]);
    assert_eq!(s.group_find_leader(&led_by_heli), Some(h));
    move_to(&mut s, &led_by_heli);
    assert_eq!(s.order_type(p), index::NONE, "a plane takes no group move");
    assert_eq!(s.order_type(h), index::GROUP_MOVE, "a helicopter does");
}

#[test]
fn attack_keeps_a_lone_shot_and_a_march_into_range_and_re_orders_the_rest() {
    // `action_attack@00712490:390`–`424`: the "already attacking" skip
    // is conditional on two sub-arms. `orderlist.count == 1` keeps it;
    // so does a current *move* order whose destination puts the target
    // in range. Anything else falls through and is re-ordered.
    let mut s = sim();
    let t = fighter(&mut s);
    let foe = spawn(&mut s, 0, t, Pos::new(0x9000, 0x1000));
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1400));
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1800));
    for u in [a, b, c] {
        s.add_attack_order(u, Obj::Unit(foe), QueuePos::New, true, true);
        assert!(!s.is_in_range(Obj::Unit(u), Obj::Unit(foe)));
    }
    // `b` is walking somewhere that leaves the target out of range;
    // `c`'s leg ends beside it. Both are transit moves, so the *action*
    // under them is still the attack.
    s.add_move_order(
        b,
        Pos::new(0x2000, 0x1400),
        MoveKind::MoveTo,
        QueuePos::First,
        false,
    );
    s.add_move_order(
        c,
        Pos::new(0x8fc0, 0x1000),
        MoveKind::MoveTo,
        QueuePos::First,
        false,
    );
    assert_eq!(s.units[b].orders.len(), 2);
    assert_eq!(s.units[c].orders.len(), 2);

    let g = group_of(1, &[a, b, c]);
    s.group_action_attack(&g, Obj::Unit(foe), true, QueuePos::New, 0);
    assert_eq!(
        s.units[a].orders.len(),
        1,
        "a lone out-of-range mandatory attack on the same target is kept"
    );
    assert_eq!(
        s.units[b].orders.len(),
        1,
        "a march that does not reach into range falls through and is replaced"
    );
    assert_eq!(
        s.units[c].orders.len(),
        2,
        "a march that ends in range of the target is kept"
    );
}

#[test]
fn the_siege_anchor_scores_only_members_that_are_on_the_map() {
    // `action_siege_attack_to@0070d830:194` gates every summed member on
    // `is_valid_unit() && is_on_map()`.
    let mut s = sim();
    let siege = siege_type(&mut s);
    let foot = fighter(&mut s);
    let near = spawn(&mut s, 1, siege, Pos::new(0x1000, 0x1000));
    let far = spawn(&mut s, 1, siege, Pos::new(0x8000, 0x1000));
    // A garrisoned crowd out by `far`: off the map, so it must not pull
    // the anchor over to `far`.
    let mut hidden = Vec::new();
    for k in 0..6 {
        let u = spawn(&mut s, 1, foot, Pos::new(0x8000 + k * 0x40, 0x1000));
        s.units[u].on_map = false;
        hidden.push(u);
    }
    let escort = spawn(&mut s, 1, foot, Pos::new(0x1040, 0x1000));
    let mut list = vec![near, far, escort];
    list.extend_from_slice(&hidden);
    let g = group_of(1, &list);
    let sub = group_of(1, &[near, far]);
    assert_eq!(
        s.siege_anchor(&g, &sub),
        Some(near),
        "the off-map members do not count towards the score"
    );
}

#[test]
fn a_hurrying_army_with_no_city_clears_and_marches_its_shooting_siege() {
    // §6.5's clear/order asymmetry: the `QUEUE_NEW` clear gates on
    // `hurry` alone (`70524f`), the order loop on `hurry && a city was
    // found` (`7054c7`). But the order loop re-reads `order_type()`
    // **after** the clear has emptied the list (`Unit::close_orders`
    // kills every order; `UnitData::order_type` returns `NONE` on an
    // empty list), so the "shooting siege" arm no longer matches and
    // the unit takes the move like everyone else. The third pass
    // overturned the second's "issues it nothing"
    // (`docs/audit/2026-08-25-groups.md`, "Third pass — verdicts").
    let mut s = sim();
    let siege = siege_type(&mut s);
    let slot = s.init_army(1, None);
    let m = spawn(&mut s, 1, siege, Pos::new(0x1000, 0x1000));
    let foe = spawn(&mut s, 0, siege, Pos::new(0x1080, 0x1000));
    s.army_add_unit(1, slot, m);
    s.add_attack_order(m, Obj::Unit(foe), QueuePos::New, true, true);
    s.ai.armies[1].list[slot].hurry = 1; // hurrying, and there is no city
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x8000, 0x8000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(
        s.order_type(m),
        index::ATTACK_TO,
        "the clear ran, and then the order loop no longer saw an ATTACK"
    );
    assert_eq!(s.units[m].orders.len(), 1);

    // Any other queue position skips the clear loop, so the unit is
    // still shooting when the order loop looks, and is left alone.
    s.add_attack_order(m, Obj::Unit(foe), QueuePos::New, true, true);
    assert_eq!(s.order_type(m), index::ATTACK);
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x8000, 0x8000),
        QueuePos::Last,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(s.order_type(m), index::ATTACK, "QUEUE_LAST clears nothing");
    assert_eq!(s.units[m].orders.len(), 1, "and appends nothing either");
}

#[test]
fn the_stance_type_is_decided_by_the_military_role_first() {
    // `UnitTypeData::get_stance_type@0061d350`, with the PDB's
    // `StanceTypes` (`STANCE_COMBAT = 0`, `WORKER = 1`, `CASTER = 2`,
    // `PACKER = 3`, `NONE = −1`): `role & MILITARY` → PACKER if
    // `unit_flags2 & 4`, else COMBAT; then the four citizen ids →
    // WORKER; then `(unit_flags2 & 6) == 2` → CASTER; else NONE. The
    // order of the tests is the point — a military caster is COMBAT,
    // a civilian packer is NONE, and "has an attack" decides nothing.
    let mut s = sim();
    let base = |role: u32, flags2: u32, packs: bool, attack: i32| UnitType {
        hits: 100,
        combat: combat::Profile {
            attack,
            packs,
            uber_size: 1,
            ..combat::Profile::default()
        },
        cols: crate::ai::ai_load::UnitCols {
            role,
            unit_flags2: flags2,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..UnitType::default()
    };
    let cases = [
        (
            base(0, 0, false, 15),
            StanceType::None,
            "an attack alone is not military",
        ),
        (
            base(role::ROLE_MILITARY, uflags2::CASTER, false, 15),
            StanceType::Combat,
            "a military caster is combat",
        ),
        (
            base(role::ROLE_MILITARY, 0, true, 15),
            StanceType::Packer,
            "a military packer packs",
        ),
        (
            base(0, 0, true, 0),
            StanceType::None,
            "a civilian packer has no stance",
        ),
        (
            base(role::ROLE_CITIZEN, 0, false, 0),
            StanceType::Worker,
            "a citizen works",
        ),
        (
            base(0, uflags2::CASTER, false, 0),
            StanceType::Caster,
            "a civilian caster casts",
        ),
        (
            base(0, uflags2::CASTER | uflags2::PACKS, true, 0),
            StanceType::None,
            "a caster that packs is neither",
        ),
    ];
    for (ty, want, why) in cases {
        let t = s.add_unit_type(ty);
        let u = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
        assert_eq!(s.unit_stance_type(u), want, "{why}");
    }
}

#[test]
fn action_attack_without_mandatory_lets_each_member_take_what_is_nearest() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let far = spawn(&mut s, 0, t, Pos::new(0x9000, 0x1000));
    let near = spawn(&mut s, 0, t, Pos::new(0x1200, 0x1000));
    let g = group_of(1, &[a]);
    s.group_action_attack(&g, Obj::Unit(far), false, QueuePos::New, 0);
    assert_eq!(
        s.units[a].combat.target,
        Some(Obj::Unit(near)),
        "mandatory 0 retargets to whatever is nearest within the respond range"
    );
    s.group_action_attack(&g, Obj::Unit(far), true, QueuePos::New, 0);
    assert_eq!(
        s.units[a].combat.target,
        Some(Obj::Unit(far)),
        "mandatory 1 keeps the given target"
    );
}

/// **A member sent at a `Build` takes it, with no search** (item 1028,
/// `docs/COMBAT.md` §68.2): `Group::action_attack`'s `mandatory == 0`
/// retarget is under the target's vslot `+0x20` answering 0, so only a
/// unit or a wall target is re-searched; a `Build` is added to every
/// member through `action_attack+0xc44`. run369's packet: the look on
/// Great Lakes 4605 hands the human's city to group 65 and all eighteen
/// members take it, with the human's costlier camps nearer.
///
/// Made to fail by searching a `Build` target again (the word 2 takes
/// the costlier camp beside the member).
#[test]
fn a_group_sent_at_a_build_takes_it_without_a_search() {
    let mut s = sim();
    let t = fighter(&mut s);
    let bt = s.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let put = |s: &mut Sim, at: Pos, cost: i32| {
        let b = s.add_building(0, at, 0);
        s.buildings[b].ty = Some(bt);
        s.buildings[b].hits = 800;
        s.buildings[b].health = 800;
        s.buildings[b].combat = Some(combat::Profile {
            cost,
            ..combat::Profile::default()
        });
        b
    };
    let city = put(&mut s, Pos::new(0x2000, 0x1000), 0);
    let camp = put(&mut s, Pos::new(0x1400, 0x1000), 5000);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let g = group_of(1, &[a]);
    s.group_action_attack(&g, Obj::Building(city), false, QueuePos::New, 0);
    assert_eq!(
        s.units[a].combat.target,
        Some(Obj::Building(city)),
        "a member sent at a Build searched and took the camp {camp} beside it"
    );
}

#[test]
fn a_city_at_zero_health_still_accepts_a_group_order_until_it_closes() {
    let mut s = sim();
    let ty = fighter(&mut s);
    let a = spawn(&mut s, 1, ty, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, ty, Pos::new(0x1200, 0x1000));
    let mut g = group_of(1, &[a, b]);
    assert!(s.push_group(&mut g, true));
    let site = Pos::new(0x3000, 0x3000);
    let city = s.add_building(0, site, 0);
    let ty = s.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Village,
        ..Default::default()
    });
    let building = &mut s.buildings[city];
    building.ty = Some(ty);
    building.active = true;
    building.combat = Some(combat::Profile::default());
    building.hits = 800;
    building.damage = 800;
    building.sync_health();
    assert!(s.capture_eligible(city));

    s.buildings[city].alive = false;
    s.group_action_attack(&g, Obj::Building(city), true, QueuePos::New, 0);
    assert_eq!(s.gstate(&g).unwrap().order_num, 0);
    s.buildings[city].alive = true;
    s.group_action_attack(&g, Obj::Building(city), true, QueuePos::New, 0);
    let state = s.gstate(&g).unwrap();
    assert_eq!((state.o, state.order_num), (site, 1));
}

/// **A raider wants the economy** (item 1028, `docs/COMBAT.md` §68.1):
/// `Object::compare_target`'s RAID arm. For a computer's raider a
/// peasant is worth `+900,000` and anything neither a peasant, a
/// caravan nor a combat unit a tenth; for a human's the peasant is worth
/// `+9,000,000`; an active building is worth `/ 20` of its cost and
/// none of its threat. Great Lakes 4688's `1/24` (stance 3) keeps the
/// citizen `0/3` at 9800 over the scout `0/0` at 15 (run368's packet).
///
/// Made to fail by answering `raiding` false (every assertion), by the
/// AI raider's weight `9,000,000` (the second), and by the building's
/// formula in place of `/ 20` (the last).
#[test]
fn a_raider_weighs_a_peasant_over_a_scout_and_a_building_at_a_twentieth() {
    let mut s = sim();
    let t = fighter(&mut s);
    let citizen = s.add_unit_type(UnitType {
        hits: 50,
        worker: crate::orders::Worker::Citizen,
        combat: combat::Profile {
            cost: 50,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    let scout = s.add_unit_type(UnitType {
        hits: 50,
        combat: combat::Profile {
            cost: 50,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    });
    let bt = s.add_build_type(crate::cities::build::BuildType {
        x_size: 2,
        y_size: 2,
        ..crate::cities::build::BuildType::default()
    });
    let tower = s.add_building(0, Pos::new(0x1800, 0x1000), 0);
    s.buildings[tower].ty = Some(bt);
    s.buildings[tower].hits = 800;
    s.buildings[tower].health = 800;
    s.buildings[tower].combat = Some(combat::Profile {
        cost: 400,
        attack: 40,
        ..combat::Profile::default()
    });
    let ai = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let human = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1400));
    let p = spawn(&mut s, 0, citizen, Pos::new(0x1200, 0x1000));
    let sc = spawn(&mut s, 0, scout, Pos::new(0x1200, 0x1200));
    let foe = spawn(&mut s, 1, citizen, Pos::new(0x1200, 0x1400));
    let value = |s: &Sim, a: usize, o: Obj| s.compare_target(Obj::Unit(a), o, true, false);
    let calm = (
        value(&s, ai, Obj::Unit(p)),
        value(&s, ai, Obj::Unit(sc)),
        value(&s, ai, Obj::Building(tower)),
    );
    s.units[ai].combat.stance = combat::Stance::Raid;
    s.units[human].combat.stance = combat::Stance::Raid;
    let raid = (
        value(&s, ai, Obj::Unit(p)),
        value(&s, ai, Obj::Unit(sc)),
        value(&s, ai, Obj::Building(tower)),
    );
    // Out of reach and not raiding, `/5`: 100,000 + 400 over five.
    assert_eq!(calm, (201, 201, 1600), "the same three, not raiding");
    assert_eq!(
        raid,
        (9004, 15, 15),
        "a computer's raider: 900,000 + 400, 400 / 10 and the floor, 4 × 400 / 20 × 2 and the floor"
    );
    assert_eq!(
        value(&s, human, Obj::Unit(foe)),
        90_004,
        "a human's raider: 9,000,000 + 400"
    );
}

/// **A building's `targeted` count decays** (item 1028, `docs/COMBAT.md`
/// §68.3): `Wall::process@00640450`'s first statement quarters it,
/// signed toward zero, on every frame whose low three bits are the
/// owner's player number, beside `check_ever_seen`. run368's packet
/// holds the human's city at 0 on logger frame 4688, where this crate's
/// count, never decayed, read 31.
///
/// Made to fail by skipping the decay.
#[test]
fn a_building_s_targeted_count_is_quartered_on_its_owner_s_eighth_frame() {
    let mut s = sim();
    let b = s.add_building(0, Pos::new(0x1000, 0x1000), 0);
    s.buildings[b].targeted = 31;
    s.process_building(b, 4681);
    assert_eq!(s.buildings[b].targeted, 31, "4681 is not who 0's frame");
    s.process_building(b, 4688);
    assert_eq!(s.buildings[b].targeted, 7, "4688 & 7 == 0: 31 / 4");
}

/// **An army group's attack-move looks, and hands what it finds to
/// the whole group** (item 1012, `docs/COMBAT.md` §66):
/// `Unit::do_group_attack_to@005e74e0`'s fifteen-frame look, then
/// `find_nearby_target`'s add arm — a `GROUP_ATTACK_TO` member of a
/// group that `is_attacking_to` calls `Group::action_attack(…,
/// QUEUE_FIRST, 4)`, so every member attacks and the attack-move comes
/// back under each. With one member off the attack-move the group is
/// not attacking-to, and the looker takes the find alone.
///
/// Made to fail by skipping the look (the first assertion), and by
/// answering `group_is_attacking_to` true (the last).
#[test]
fn an_army_group_s_look_hands_its_find_to_the_group() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let mut g = Group::stack(1);
    s.group_add(&mut g, a);
    s.group_add(&mut g, b);
    assert!(s.push_group(&mut g, true));
    let g = s.group_of(a).expect("seated");
    s.group_action_move_to(
        &g,
        Pos::new(0x6000, 0x1000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    assert_eq!(s.order_type(a), index::GROUP_ATTACK_TO);
    let foe = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1400));
    let Some(Order {
        body: Body::Move(m),
        ..
    }) = s.current_order(a).cloned()
    else {
        panic!("a group move");
    };
    let id = m.group.expect("a group order").id;
    let frame = 15 * 300 - i64::from(s.units[a].index);
    let mut solo = s.clone();
    s.do_group_attack_to_tail(a, frame, id);
    for u in [a, b] {
        assert_eq!(s.order_type(u), index::ATTACK, "member {u} was not sent");
        assert_eq!(s.units[u].combat.target, Some(Obj::Unit(foe)));
        assert!(
            s.units[u]
                .orders
                .iter()
                .any(|o| o.index() == index::GROUP_ATTACK_TO),
            "member {u}'s attack-move did not come back under its attack"
        );
    }
    // One member walking a plain move: the group is not attacking-to.
    solo.add_move_order(
        b,
        Pos::new(0x1200, 0x3000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    solo.do_group_attack_to_tail(a, frame, id);
    assert_eq!(solo.order_type(a), index::ATTACK);
    assert_eq!(
        solo.order_type(b),
        index::MOVE_TO,
        "the find went to the group though a member was off the attack-move"
    );
}

/// **A follower blocked by an enemy hands it to its group** (item 4767,
/// `docs/GROUPS.md` §6.9): `do_group_move`'s follower tail (`5e8590`–
/// `5e8611`), reached when `move_step` answered 0 under a
/// `GROUP_ATTACK_TO`, calls `Group::action_attack(group, collide_o,
/// collide_who, 0, QUEUE_FIRST, 0)` when the collider is a valid target:
/// every member attacks, and the attack-move comes back under each. A
/// friendly collider is no target, and the tail falls through to the
/// ungroup (`false`), every order left as it was.
///
/// Made to fail by the hand-off answering `false` (the first assertion),
/// and by `kill_current_order` in place of the group's attack (the
/// members' assertions).
#[test]
fn a_blocked_follower_hands_its_enemy_collider_to_the_group() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let mut g = Group::stack(1);
    s.group_add(&mut g, a);
    s.group_add(&mut g, b);
    assert!(s.push_group(&mut g, true));
    let g = s.group_of(a).expect("seated");
    s.group_action_move_to(
        &g,
        Pos::new(0x6000, 0x1000),
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    let Some(Order {
        body: Body::Move(m),
        ..
    }) = s.current_order(a).cloned()
    else {
        panic!("a group move");
    };
    let leader = m.group.expect("a group order").leader;
    let f = if leader == a { b } else { a };
    assert_eq!(s.order_type(f), index::GROUP_ATTACK_TO);
    let foe = spawn(&mut s, 0, t, Pos::new(0x1400, 0x1000));
    let friend = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1100));
    let mut blocked_by_a_friend = s.clone();
    s.units[f].collide = 1;
    s.units[f].collide_o = s.units[foe].index;
    s.units[f].collide_who = 0;
    let g = s.group_of(f).expect("seated");
    assert!(
        s.follower_attack_hand_off(f, &g),
        "the blocked follower did not hand its enemy collider on"
    );
    for u in [a, b] {
        assert_eq!(s.order_type(u), index::ATTACK, "member {u} was not sent");
        assert!(
            s.units[u]
                .orders
                .iter()
                .any(|o| o.index() == index::GROUP_ATTACK_TO),
            "member {u}'s attack-move did not come back under its attack"
        );
    }
    // A friendly collider is no target: the tail falls through.
    let before: Vec<u8> = blocked_by_a_friend.units[f]
        .orders
        .iter()
        .map(|o| o.index())
        .collect();
    blocked_by_a_friend.units[f].collide = 1;
    blocked_by_a_friend.units[f].collide_o = blocked_by_a_friend.units[friend].index;
    blocked_by_a_friend.units[f].collide_who = 1;
    let g = blocked_by_a_friend.group_of(f).expect("seated");
    assert!(!blocked_by_a_friend.follower_attack_hand_off(f, &g));
    let after: Vec<u8> = blocked_by_a_friend.units[f]
        .orders
        .iter()
        .map(|o| o.index())
        .collect();
    assert_eq!(
        before, after,
        "a friendly collider changed the follower's orders"
    );
}

/// **A fresh pool slot is stamped with the frame it was pushed on**,
/// and an equal group pushed again keeps its record's stamp:
/// `Groups::copy_group@006fa690` writes `+0x14 = game->frame`, and
/// `push_group` calls it only on the slot `get_open_slot` hands back
/// (`docs/GOLDEN.md` §23, run215's `stamp 621`).
#[test]
fn a_pushed_group_is_stamped_with_the_frame_it_took_its_slot() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 0, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 0, t, Pos::new(0x1200, 0x1000));
    s.frame = 621;
    let mut g = Group::stack(0);
    s.group_add(&mut g, a);
    s.group_add(&mut g, b);
    assert!(s.push_group(&mut g, true));
    let slot = s.units[a].group_ptr.expect("a slot");
    assert_eq!(s.pool_state(0, slot).map(|st| st.stamp), Some(621));
    s.frame = 701;
    let mut again = Group::stack(0);
    s.group_add(&mut again, a);
    s.group_add(&mut again, b);
    assert!(s.push_group(&mut again, true));
    assert_eq!(
        s.pool_state(0, slot).map(|st| st.stamp),
        Some(621),
        "an equal group is not copied, so its stamp stays"
    );
}

/// `reversing@0092cf20` is inclusive at **both** ends (§6.3): the
/// unsigned compares are `d < 0x40000000` → no and `d < 0xc0000001` →
/// yes, so exactly 90° reverses and so does exactly 270°.
#[test]
fn reversing_takes_both_bounds() {
    assert!(!reversing(Angle(0x3fff_ffff)), "a hair under 90°");
    assert!(reversing(Angle(0x4000_0000)), "exactly 90°");
    assert!(reversing(Angle(-0x4000_0000)), "exactly 270°, i.e. −90°");
    assert!(
        !reversing(Angle(-0x3fff_ffff)),
        "a hair under 270° from the other side"
    );
    assert!(reversing(Angle(i32::MIN)), "dead astern");
}

/// **The mirror flag's three writers, in one march** (§6.3).
///
/// The record's own version of this is
/// `run31_s_three_mirrors_come_out_of_facing_s_three_writers` in
/// `rondata::diff`; this is the same machine driven by the simulation
/// rather than replayed out of a dump, and it is what proves the
/// writers are wired to the places that call them.
#[test]
fn a_group_s_mirror_is_the_last_layout_s_and_not_the_march_s() {
    /// Degrees as the engine's binary angle, exactly.
    fn deg(n: i64) -> Angle {
        Angle((n * (1 << 32) / 360) as i32)
    }
    let mut s = sim();
    let t = fighter(&mut s);
    let slot = s.init_army(1, None);
    let a = spawn(&mut s, 1, t, Pos::new(0x4000, 0x4000));
    let b = spawn(&mut s, 1, t, Pos::new(0x4100, 0x4000));
    s.army_add_unit(1, slot, a);
    s.army_add_unit(1, slot, b);
    let g = s.army_group(1, slot);
    assert_eq!(
        s.group_find_leader(&g),
        Some(a),
        "the first of one category"
    );
    assert!(!s.ai.armies[1].list[slot].group.facing, "Group::clear");
    // Both face north to start. `Unit::init` would leave them on
    // `Angle::INITIAL` — 120°, which is inside the first order's window
    // too, but the march below is written in round numbers from north.
    for u in [a, b] {
        s.units[u].movement.set_facing(Angle::NORTH);
    }

    // A move at 80°. The leader faces north, which is inside the 90°
    // window, so the block is **not** mirrored — and the order carries
    // that answer out with it.
    let first = deg(80);
    let order_facing = |s: &Sim, u: usize| match s.current_order(u).map(|o| &o.body) {
        Some(crate::orders::Body::Move(m)) => m.facing,
        _ => panic!("the unit took a move"),
    };
    s.group_action_move_to(
        &g,
        Pos::new(0x5000, 0x5000),
        QueuePos::New,
        true,
        first,
        MoveKind::MoveTo,
        false,
    );
    assert_eq!(order_facing(&s, a), Some(false), "an unmirrored block");
    assert!(
        !s.ai.armies[1].list[slot].group.facing,
        "and the toggle around Form::compute put the flag back"
    );

    // The march. The leader overshoots to 100° — a 100° `set_angle`,
    // so the group's flag flips — and settles back onto 80°, which is
    // only 20° and flips nothing. The group now reads `facing 1` while
    // its live layout is unmirrored, which is precisely run31's
    // frame 327 and the state that made §6.3 look wrong.
    s.unit_set_angle(a, deg(100));
    assert!(
        s.ai.armies[1].list[slot].group.facing,
        "set_angle toggles the leader's group"
    );
    s.unit_set_angle(a, first);
    s.unit_set_angle(b, deg(-100));
    assert!(
        s.ai.armies[1].list[slot].group.facing,
        "a small turn does not, and a follower's never does"
    );

    // A second `QUEUE_NEW` move, at 150°. Taken at face value the
    // flag would mirror this block; the clear runs first, the leader's
    // dying order hands back the mirror **it** was laid out with, and
    // the answer is the unmirrored one again.
    let g = s.army_group(1, slot);
    s.group_action_move_to(
        &g,
        Pos::new(0x5000, 0x6000),
        QueuePos::New,
        true,
        deg(150),
        MoveKind::MoveTo,
        false,
    );
    assert_eq!(
        order_facing(&s, a),
        Some(false),
        "the hand-back discards the march's flag and restores the \
             last layout's — reading `facing` straight would mirror here"
    );
    assert!(
        !s.ai.armies[1].list[slot].group.facing,
        "and the march's 1 is gone: the hand-back **assigns**, so a \
             record dumped after this click shows the last layout's flag \
             until the leader turns again"
    );
}

/// **A flight home counts the planes homed on the base, flying too**
/// (item 3991, `docs/GOLDEN.md` §184): `Group::action_flight@006fb260`'s
/// `MOVE_TO` gate asks `ObjectData::can_carry@006483c0` of each member,
/// whose room is `num_aircraft_here(0) < 10` — every plane whose home
/// is the base, standing in it or not. Ten planes ordered home together
/// fill it with none inside, so an eleventh is refused, while one of the
/// ten, its own home, is still pointed home. Made to fail with the room
/// counting the garrison (the eleventh takes a strafe).
#[test]
fn a_flight_home_is_refused_by_ten_homed_planes_none_of_them_inside() {
    let mut s = sim();
    let (base, _) = airbase_and_target(&mut s);
    let t = flier(&mut s, false);
    let ten: Vec<usize> = (0..10)
        .map(|i| spawn(&mut s, 0, t, Pos::new(11616 + 96 * i, 16224)))
        .collect();
    s.group_action_flight(&group_of(0, &ten), Obj::Building(base), Flight::Home);
    assert!(
        ten.iter()
            .all(|&u| s.home_base(u) == Some(crate::combat::Obj::Building(base)))
    );
    assert!(s.buildings[base].garrison.is_empty(), "none inside");
    assert_eq!(s.aircraft_homed(base), 10);
    let late = spawn(&mut s, 0, t, Pos::new(10104, 16248));
    s.group_action_flight(
        &group_of(0, &[late, ten[0]]),
        Obj::Building(base),
        Flight::Home,
    );
    assert!(s.units[late].orders.is_empty(), "the eleventh is refused");
    assert!(
        matches!(s.units[ten[0]].orders.front().map(|o| &o.body),
            Some(Body::Strafe(sf)) if sf.home == Some(crate::combat::Obj::Building(base)) && sf.returning),
        "its own home still takes it"
    );
}

/// **A strike on a mixed group splits** (item 3991, `docs/GOLDEN.md`
/// §184; `Group::action_flight@006fb260`, `6fb3f9`..`6fb53f`): the
/// members that are not planes (`UnitData::is_plane`, so a helicopter
/// among them) take `action_attack(o, whom, mandatory 1, QUEUE_NEW)` on
/// the target, and the planes are flown alone — the one inside its base
/// takes its strike. Made to fail with the split dropped (the ground
/// member and the helicopter take nothing).
#[test]
fn a_strike_on_a_mixed_group_sends_the_rest_to_attack() {
    let mut s = sim();
    let (base, _) = airbase_and_target(&mut s);
    let pt = flier(&mut s, false);
    let ht = flier(&mut s, true);
    let ft = fighter(&mut s);
    let foe = spawn(&mut s, 1, ft, Pos::new(15360, 16000));
    let p = spawn(&mut s, 0, pt, Pos::new(11616, 13920));
    s.units[p].on_map = false;
    s.units[p].inside = Some(base);
    s.buildings[base].garrison.push(p);
    let h = spawn(&mut s, 0, ht, Pos::new(14000, 16000));
    let g = spawn(&mut s, 0, ft, Pos::new(14400, 16000));
    s.group_action_flight(&group_of(0, &[p, h, g]), Obj::Unit(foe), Flight::Strike);
    for u in [h, g] {
        let o: Vec<u8> = s.units[u].orders.iter().map(|o| o.index()).collect();
        assert_eq!(o, [index::ATTACK], "{u}: one attack");
        assert_eq!(s.units[u].combat.target, Some(Obj::Unit(foe)));
    }
    assert!(!s.units[p].orders.is_empty(), "the plane takes its strike");
}

/// **A flight writes the group's `form` -1** (item 5574, `docs/RECGAME.md`
/// §228; `Group::action_flight@006fb260:180`), run on a packet at 3 and at
/// 0: a strike of planes alone and a flight home, which has passed its
/// gates. A flight home to a building that takes no plane leaves it.
#[test]
fn a_strike_of_planes_alone_clears_the_form() {
    for form in [3, 0] {
        let mut s = sim();
        let (base, target) = airbase_and_target(&mut s);
        let barn = s.add_building(0, Pos::new(9000, 9000), 0);
        let pt = flier(&mut s, false);
        let us = [11616, 11700].map(|x| spawn(&mut s, 0, pt, Pos::new(x, 13920)));
        let mut g = group_of(0, &us);
        assert!(s.push_group(&mut g, true));
        for (to, kind, want) in [
            (target, Flight::Strike, -1),
            (base, Flight::Home, -1),
            (barn, Flight::Home, form),
        ] {
            s.gstate_mut(&g).unwrap().form = form;
            s.group_action_flight(&g, Obj::Building(to), kind);
            assert_eq!(s.gstate(&g).unwrap().form, want, "{kind:?} on {to}");
        }
    }
}

/// **A strike with a walker in it keeps the group's `form`**, and its two
/// halves carry the group's `id` and `facing` (item 5574; the split stands
/// ahead of the write). Seen on a city at zero health, where the walkers'
/// `action_attack` is a march: each takes a group's move under the pool
/// group's id with a stack copy's `order_num`, 0. The copy's `facing` is
/// written back: the group's own, or 0 where a walker inside a building
/// split the march and cleared the copy.
#[test]
fn a_mixed_strike_keeps_the_form_and_its_halves_carry_the_id() {
    for within in [false, true] {
        let mut s = sim();
        let (base, _) = airbase_and_target(&mut s);
        let village = s.add_build_type(crate::cities::build::BuildType {
            ident: crate::cities::build::Ident::Village,
            ..crate::cities::build::BuildType::default()
        });
        let city = s.add_building(1, Pos::new(21120, 16512), 0);
        let bd = &mut s.buildings[city];
        (bd.ty, bd.active) = (Some(village), true);
        (bd.hits, bd.damage) = (100, 100);
        bd.combat = Some(combat::Profile::default());
        bd.sync_health();
        assert!(s.capture_eligible(city));
        let (pt, ft) = (flier(&mut s, false), fighter(&mut s));
        let plane = spawn(&mut s, 0, pt, Pos::new(11616, 13920));
        let walkers = [14400, 14544].map(|x| spawn(&mut s, 0, ft, Pos::new(x, 16000)));
        if within {
            s.units[walkers[1]].inside = Some(base);
            s.units[walkers[1]].on_map = false;
        }
        let mut g = group_of(0, &[walkers[0], plane, walkers[1]]);
        assert!(s.push_group(&mut g, true));
        let st = s.gstate_mut(&g).unwrap();
        (st.form, st.order_num, st.facing) = (3, 7, true);
        s.group_action_flight(&g, Obj::Building(city), Flight::Strike);
        let st = s.gstate(&g).unwrap();
        assert_eq!((st.form, st.order_num, st.facing), (3, 7, !within));
        if within {
            continue;
        }
        let id = group_move_id(s.group_id(&g), s.frame, 0);
        for w in walkers {
            let ids: Vec<_> = s.units[w]
                .orders
                .iter()
                .filter_map(|o| match o.body {
                    Body::Move(ref m) => m.group.map(|gm| gm.id),
                    _ => None,
                })
                .collect();
            assert_eq!(ids, [id], "{w}: a group's move: {:?}", s.units[w].orders);
        }
    }
}

/// **A building push normalizes `last_group`'s slot** (item 4222):
/// `Groups::push_group`'s `Group::equals_group@00708000` normalizes the last
/// pushed slot before it compares, for a group of buildings as for one of
/// units. The minted game's `queue_up` on 60 pushes the capital while the
/// Scout's slot 1 is `last_group`, and the original's slot reads the Scout's
/// speed from 61 where this crate waited for `Groups::process`' turn on 65
/// (run1580).
///
/// Made to fail with the normalize removed: the slot keeps the speed 0.
#[test]
fn a_building_push_normalizes_the_last_pushed_slot() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    s.units[a].movement.speed = 34;
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    let slot = s.pool_group_of(a);
    let i = s.orders.pushed.len() - 1;
    s.orders.pushed[i].state.speed = 0;
    s.orders.pushed[i].state.new_speed = 0;
    s.push_buildings_group(1, &[0]);
    assert_eq!(
        s.pool_group_of(a),
        slot,
        "the building group took another slot"
    );
    assert_eq!(s.group_speed_of(a), 34);
    assert_eq!(s.orders.pushed[i].state.new_speed, 34);
}

/// **A dead building leaves its group on the next push, and `+0x49`
/// stands** (item 4419, `docs/GROUPS.md` §4.3): `Group::normalize@00711540`,
/// run by `equals_group` on the last pushed slot, drops a member whose
/// object is no longer in use, a building too (`Build`'s vslot `+0x20`
/// answers 1, so only the valid-bit half reaches one). The 2017 sample's
/// slot 193 holds the person's Lookout `3/2008`, deleted on 915, and reads
/// `num` 0 on 927 after 926's push, with its building byte still set.
///
/// Made to fail with the building half of the prune removed: the slot
/// keeps its member.
#[test]
fn a_dead_building_leaves_its_group_on_the_next_push() {
    let mut s = sim();
    let t = fighter(&mut s);
    let b = s.add_building(1, Pos::new(0x2000, 0x2000), 0);
    s.push_buildings_group(1, &[b]);
    let i = s.orders.pushed.len() - 1;
    assert!(s.orders.pushed[i].state.buildings, "copy_group sets +0x49");
    s.buildings[b].alive = false;
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    assert!(
        s.orders.pushed[i].builds.is_empty(),
        "the dead building left"
    );
    assert!(s.orders.pushed[i].state.buildings, "+0x49 stands");
    let j = s.orders.pushed.len() - 1;
    assert_ne!(i, j, "the units took a slot of their own");
    assert!(!s.orders.pushed[j].state.buildings, "a unit push clears it");
}

/// **A building group's member is its number, and a later building that
/// takes the number stays** (item 5306, `docs/RECGAME.md` §163):
/// `Group::normalize@00711540` reads `objects[who][list[i]]` and tests its
/// `+8 & 1`, with no uid. Row 31 of the thirtieth: who 3's Small City
/// `3/2115` (VILLAGE, TI 414) joins slot 2 (record 194) on 10,760 and
/// closes on 10,905, a Farm (TI 417) takes 2115 on 10,935, and run2508's
/// record keeps `num` 1 past the slot's turn on 10,946.
///
/// Made to fail with the rebind removed: the slot empties.
#[test]
fn a_building_group_keeps_a_member_whose_number_a_new_building_took() {
    let mut s = sim();
    let t = fighter(&mut s);
    let b = s.add_building(1, Pos::new(0x2000, 0x2000), 0);
    s.push_buildings_group(1, &[b]);
    let i = s.orders.pushed.len() - 1;
    s.buildings[b].alive = false;
    let nb = s.add_building(1, Pos::new(0x3000, 0x2000), 0);
    s.buildings[nb].index = s.buildings[b].index;
    let other = s.add_building(2, Pos::new(0x4000, 0x2000), 0);
    s.buildings[other].index = s.buildings[b].index;
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(
        s.orders.pushed[i].builds,
        vec![nb],
        "the number names its owner's new building"
    );
}

/// **`Group::action_unitmask(0x100)`** (item 4291, `docs/CLIENT_INPUT.md`
/// §31.1): the first live member's bit decides, a member after one that
/// cleared is cleared too, every member takes the could-not-reach bit, and
/// a mask this crate does not carry does nothing.
#[test]
fn action_unitmask_toggles_on_the_first_member_s_bit() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let g = group_of(1, &[a, b]);
    assert_eq!(s.group_action_unitmask(&g, 0x40000), 0, "not carried");
    assert!(!s.units[a].auto_explore && !s.units[a].cant_reach);
    // The air repeat's bit (item 5499): the same toggle, and nothing else.
    assert_eq!(s.group_action_unitmask(&g, 0x20_0000), 2);
    assert!(s.unit_repeats_air(a) && s.unit_repeats_air(b));
    assert!(s.unit_masks_word(a) & 0x20_0000 != 0 && !s.units[a].cant_reach);
    s.units[b].repeat_toggled = false;
    s.group_action_unitmask(&g, 0x20_0000);
    assert!(!s.unit_repeats_air(a) && !s.unit_repeats_air(b), "mixed");
    assert_eq!(s.group_action_unitmask(&g, 0x100), 2);
    assert!(
        s.units[a].auto_explore && s.units[b].auto_explore,
        "clear: set"
    );
    assert!(s.units[a].cant_reach && s.units[b].cant_reach);
    assert!(s.units[a].orders.is_empty(), "the orders are closed");
    s.group_action_unitmask(&g, 0x100);
    assert!(
        !s.units[a].auto_explore && !s.units[b].auto_explore,
        "set: cleared"
    );
    // A mixed group ends all clear: the first is set, so it clears.
    s.units[a].auto_explore = true;
    s.group_action_unitmask(&g, 0x100);
    assert!(
        !s.units[a].auto_explore && !s.units[b].auto_explore,
        "mixed: clear"
    );
}

/// **A plane-led group's move writes nothing** (item 4481,
/// `docs/CHECKSUM.md` §23.15; `Group::action_move_near@00704990:329`–`345`):
/// past the `QUEUE_FIRST` arm, a group of units whose leader is a plane
/// (`UnitData::is_plane`, vslot `+0xc0`) returns before `form` is written,
/// so the record keeps `push_group`'s `form`, `ox`/`oy`, `o_angle` and
/// `order_num`, and the plane takes no order. The same move on a footman's
/// pushed group writes `form` 0 and bumps `order_num`.
#[test]
fn a_plane_led_group_s_move_to_leaves_its_record_as_pushed() {
    use crate::movement::Angle;
    let mut s = sim();
    let foot = fighter(&mut s);
    let mut plane = UnitType {
        hits: 100,
        ..UnitType::default()
    };
    plane.combat.domain = Domain::Air;
    let plane = s.add_unit_type(plane);
    let jet = spawn(&mut s, 1, plane, Pos::new(0x1000, 0x1000));
    let man = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x2000));
    let to = Pos::new(0x3000, 0x3000);
    let mut flown = group_of(1, &[jet]);
    assert!(s.push_group(&mut flown, true));
    let before = s.gstate(&flown).cloned().expect("a seat");
    s.group_action_move_to(
        &flown,
        to,
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::AttackTo,
        false,
    );
    let after = s.gstate(&flown).expect("a seat");
    assert_eq!(after.form, before.form, "the plane's record keeps its form");
    assert_eq!(after.order_num, before.order_num, "and its order_num");
    assert_eq!(after.o, before.o, "and its origin");
    assert!(
        s.current_order(jet).is_none(),
        "and the plane takes no order"
    );
    let mut walked = group_of(1, &[man]);
    assert!(s.push_group(&mut walked, true));
    let was = s.gstate(&walked).map(|st| st.order_num).expect("a seat");
    s.group_action_move_to(
        &walked,
        to,
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::AttackTo,
        false,
    );
    let st = s.gstate(&walked).expect("a seat");
    assert_eq!(
        (st.form, st.order_num),
        (0, was + 1),
        "the footman's move writes the record"
    );
}

#[test]
fn a_move_separates_a_garrisoned_squad_from_the_walkers() {
    let mut sim = sim();
    let ty = fighter(&mut sim);
    let pos = Pos::new(6000, 6000);
    let walker = spawn(&mut sim, 0, ty, pos);
    let first = spawn(&mut sim, 0, ty, pos);
    let second = spawn(&mut sim, 0, ty, pos);
    let building = sim.add_building(0, pos, 3);
    sim.go_inside(first, building);
    sim.go_inside(second, building);
    let mut g = Group::stack(0);
    for u in [first, walker, second] {
        sim.group_add(&mut g, u);
    }
    assert!(sim.push_group(&mut g, true));
    let old = g.pushed.unwrap();
    let old_pool = sim.orders.pushed[old].state.pool;
    sim.frame = 17;
    let to = Pos::new(7200, 7200);
    sim.group_action_move_to(
        &g,
        to,
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );

    assert!(sim.orders.pushed[old].list.is_empty());
    assert_eq!(sim.orders.pushed[old].state.stamp, 17);
    let field = sim.units[walker].group_ptr.unwrap();
    assert_ne!(Some(field), old_pool);
    assert_eq!(sim.pool_list(0, field), vec![sim.units[walker].index]);
    let last = sim.orders.last_group[0];
    assert_ne!(field, last);
    let (_, hosts) = sim.pool_building_group(0, last).unwrap();
    assert_eq!(hosts, vec![sim.buildings[building].index]);
    for u in [first, second] {
        assert_eq!(sim.units[u].inside, Some(building));
        assert_eq!(sim.units[u].group_ptr, old_pool);
    }
}

#[test]
fn a_boat_represents_its_rider_in_a_mixed_move_but_an_army_keeps_its_group() {
    let mut sim = sim();
    let land = fighter(&mut sim);
    let mut sea_type = sim.tables.unit_types[land].clone();
    sea_type.combat.domain = Domain::Sea;
    sea_type.kind.domain = Domain::Sea;
    let sea = sim.add_unit_type(sea_type);
    let pos = Pos::new(6000, 6000);
    let walker = spawn(&mut sim, 0, land, pos);
    let rider = spawn(&mut sim, 0, land, pos);
    let boat = spawn(&mut sim, 0, sea, pos);
    sim.board(rider, boat);
    let mut army_sim = sim.clone();
    let slot = army_sim.init_army(0, None);
    army_sim.army_add_unit(0, slot, walker);
    army_sim.army_add_unit(0, slot, boat);
    let army = army_sim.army_group(0, slot);
    let before = army_sim.units[walker].group_ptr;
    army_sim.group_action_move_to(
        &army,
        Pos::new(7200, 7200),
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert!(before.is_some());
    assert_eq!(army_sim.units[walker].group_ptr, before);
    assert_eq!(army_sim.units[boat].group_ptr, before);

    let mut g = group_of(0, &[rider, walker, boat]);
    assert!(sim.push_group(&mut g, true));
    sim.group_action_move_to(
        &g,
        Pos::new(7200, 7200),
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    let ship_slot = sim.units[boat].group_ptr.unwrap();
    let foot_slot = sim.units[walker].group_ptr.unwrap();
    assert_ne!(ship_slot, foot_slot);
    assert_eq!(sim.pool_list(0, ship_slot), vec![sim.units[boat].index]);
    assert_eq!(sim.pool_list(0, foot_slot), vec![sim.units[walker].index]);
    assert_eq!(sim.units[rider].inside_unit, Some(boat));
    assert_eq!(sim.orders.last_group[0], ship_slot);
}

/// `action_move_near`'s pass 2 (item 4880, the ledger's A-4): a warship and
/// a loaded transport ordered together fill only pass 1's B, so onto land
/// the split is redone on the transport flag (`+0x2b4 & 0x10`): the
/// transport alone is A, pushed first, and the warship B, pushed last. Onto
/// an ocean tile the group is not split.
#[test]
fn a_transport_and_a_warship_ordered_onto_land_split_on_the_transport_flag() {
    let mut sim = sim();
    let land = fighter(&mut sim);
    let mut sea_type = sim.tables.unit_types[land].clone();
    sea_type.combat.domain = Domain::Sea;
    sea_type.kind.domain = Domain::Sea;
    let warship = sim.add_unit_type(sea_type.clone());
    sea_type.cols.unit_flags |= crate::ai::ai_load::uflags::FLAG_TRANSPORT;
    let transport_type = sim.add_unit_type(sea_type);
    let pos = Pos::new(6000, 6000);
    let rider = spawn(&mut sim, 0, land, pos);
    let ship = spawn(&mut sim, 0, warship, pos);
    let barge = spawn(&mut sim, 0, transport_type, pos);
    sim.board(rider, barge);
    let to = Pos::new(7200, 7200);
    let mut ocean = sim.clone();
    ocean
        .world
        .set_tile_mask(to.tile(), crate::world::tile::SURFACE_OCEAN);

    for (s, onto_land) in [(&mut sim, true), (&mut ocean, false)] {
        let mut g = group_of(0, &[ship, barge]);
        assert!(s.push_group(&mut g, true));
        let parent = s.units[ship].group_ptr;
        s.group_action_move_to(
            &g,
            to,
            QueuePos::New,
            false,
            Angle(0),
            MoveKind::MoveTo,
            true,
        );
        let (ship_slot, barge_slot) = (s.units[ship].group_ptr, s.units[barge].group_ptr);
        if onto_land {
            assert_ne!(ship_slot, barge_slot);
            assert_eq!(
                s.pool_list(0, barge_slot.unwrap()),
                vec![s.units[barge].index]
            );
            assert_eq!(
                s.pool_list(0, ship_slot.unwrap()),
                vec![s.units[ship].index]
            );
            assert_eq!(s.orders.last_group[0], ship_slot.unwrap());
        } else {
            assert_eq!(ship_slot, parent);
            assert_eq!(barge_slot, parent);
        }
    }
}

/// **Each half takes the parent's `facing` behind its own push** (item 5707, `docs/RECGAME.md` §282;
/// `action_move_near@00704990:194`-`:199`): `push_group` kills the half's members out of the parent, and a group killed
/// empty is cleared (`Group::kill@00714110`). So the second half of two that are the whole parent takes 0, row 2069's
/// 18,161, and the second beside a member that neither half holds takes the flag.
#[test]
fn the_second_half_of_a_split_takes_the_facing_of_a_parent_it_has_emptied() {
    let mut sim = sim();
    let land = fighter(&mut sim);
    let mut sea_type = sim.tables.unit_types[land].clone();
    sea_type.combat.domain = Domain::Sea;
    sea_type.kind.domain = Domain::Sea;
    let sea = sim.add_unit_type(sea_type);
    let pos = Pos::new(6000, 6000);
    let walker = spawn(&mut sim, 0, land, pos);
    let rider = spawn(&mut sim, 0, land, pos);
    let boat = spawn(&mut sim, 0, sea, pos);
    sim.board(rider, boat);
    for (flag, other, want) in [
        (true, boat, [true, false]),
        (true, rider, [true, true]),
        (false, boat, [false, false]),
    ] {
        let mut s = sim.clone();
        let mut g = group_of(0, &[walker, other]);
        assert!(s.push_group(&mut g, true));
        s.gstate_mut(&g).unwrap().facing = flag;
        let (to, kind) = (Pos::new(7200, 7200), MoveKind::MoveTo);
        s.group_action_move_to(&g, to, QueuePos::New, false, Angle(0), kind, true);
        let facing = [walker, boat].map(|u| {
            let seat = s.pool_seat(0, s.units[u].group_ptr.unwrap()).unwrap();
            s.seat_parts(seat).1.facing
        });
        assert_eq!(facing, want, "flag {flag}, member {other}");
    }
}

/// Pass 1's B is pushed under the parent's `who`, whatever its first
/// member's owner (listing `704ccd`): a land figure and player 1's boat
/// carrying player 0's rider leave B in player 0's pool.
#[test]
fn the_carriers_half_is_pushed_under_the_parent_s_player() {
    let mut sim = sim();
    let land = fighter(&mut sim);
    let mut sea_type = sim.tables.unit_types[land].clone();
    sea_type.combat.domain = Domain::Sea;
    sea_type.kind.domain = Domain::Sea;
    let sea = sim.add_unit_type(sea_type);
    let pos = Pos::new(6000, 6000);
    let walker = spawn(&mut sim, 0, land, pos);
    let rider = spawn(&mut sim, 0, land, pos);
    let boat = spawn(&mut sim, 1, sea, pos);
    sim.board(rider, boat);
    let last_1 = sim.orders.last_group[1];
    let mut g = group_of(0, &[walker, rider]);
    assert!(sim.push_group(&mut g, true));
    let foot = sim.units[walker].group_ptr;
    sim.group_action_move_to(
        &g,
        Pos::new(7200, 7200),
        QueuePos::New,
        false,
        Angle(0),
        MoveKind::MoveTo,
        true,
    );
    assert_ne!(sim.units[walker].group_ptr, foot);
    assert_ne!(
        sim.orders.last_group[0],
        sim.units[walker].group_ptr.unwrap()
    );
    assert_eq!(sim.orders.last_group[1], last_1);
}

/// A friendly city of `owner` at `pos`, as `city_near` finds it.
fn push_city(s: &mut Sim, owner: Player, pos: Pos) -> usize {
    let bldg = s.add_building(owner, pos, 4);
    let c = s.cities.cities.len();
    s.cities.cities.push(crate::cities::city::City {
        alive: true,
        owner,
        race: Some(owner),
        founder: owner,
        building: bldg,
        members: Vec::new(),
        reg: None,
        pos,
        capital: true,
        founding_capital: true,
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
        pop: 1,
        source: None,
        trade_val: 0,
        traded_with: [0; 8],
    });
    let bt = s.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Village,
        ..crate::cities::build::BuildType::default()
    });
    s.buildings[bldg].ty = Some(bt);
    c
}

#[test]
fn a_hurrying_army_clears_its_stabled_members_before_the_layout() {
    // **A stabled member is cleared ahead of `compute_form`** (item 4874,
    // `docs/GROUPS.md` §6.5): `action_move_near@00704990:395`–`405` clears
    // every orderable member whenever the army hurries (`local_44`), and
    // the stable arm is the order loop's alone. So the leader's dying
    // group move hands its mirror back before the layout reads `facing`
    // (§6.3). Row 88's group 139 on 8941 (run1846): three stabled members
    // laid out mirrored, `off_x` (0, 10, −10), where a clear that skipped
    // them read the march's flag and laid out (0, −10, 10).
    fn deg(n: i64) -> Angle {
        Angle((n * (1 << 32) / 360) as i32)
    }
    let run = |by_hand: bool| -> (Vec<(i32, i32)>, Vec<usize>) {
        let mut s = sim();
        let siege = siege_type(&mut s);
        s.tables.unit_types[siege].combat.x_spacing = 0x100;
        s.tables.unit_types[siege].combat.y_spacing = 0x100;
        let city_pos = Pos::new(0x6000, 0x6000);
        let c = push_city(&mut s, 1, city_pos);
        let slot = s.init_army(1, Some(c));
        let m: Vec<usize> = (0..3)
            .map(|i| spawn(&mut s, 1, siege, Pos::new(0x4000 + 0x100 * i, 0x4000)))
            .collect();
        for &u in &m {
            s.army_add_unit(1, slot, u);
            s.units[u].movement.set_facing(Angle::NORTH);
        }
        // An unmirrored first layout, whose orders carry `facing 0`.
        let g = s.army_group(1, slot);
        s.group_action_move_to(
            &g,
            Pos::new(0x5000, 0x5000),
            QueuePos::New,
            true,
            deg(80),
            MoveKind::MoveTo,
            false,
        );
        // The march: the leader overshoots and settles back, so the
        // record reads `facing 1` over an unmirrored layout.
        let lead = s.group_find_leader(&g).expect("a leader");
        s.unit_set_angle(lead, deg(100));
        s.unit_set_angle(lead, deg(80));
        assert!(s.ai.armies[1].list[slot].group.facing, "the march's flag");
        // Hurrying, to the city: every member is stabled.
        s.ai.armies[1].list[slot].hurry = 1;
        if by_hand {
            for &u in &m {
                s.clear_orders(u);
            }
        }
        let g = s.army_group(1, slot);
        s.group_action_move_to(
            &g,
            city_pos,
            QueuePos::New,
            true,
            deg(150),
            MoveKind::AttackTo,
            true,
        );
        for &u in &m {
            assert!(
                !matches!(s.order_type(u), index::ATTACK_TO | index::GROUP_ATTACK_TO),
                "stabled, not marched"
            );
        }
        (s.ai.armies[1].list[slot].group.off.clone(), m)
    };
    let (moved, _) = run(false);
    let (cleared, _) = run(true);
    assert!(
        moved.iter().filter(|o| o.0 != 0).count() >= 2,
        "followers off the leader's x, so a mirror shows: {moved:?}"
    );
    assert_eq!(
        moved, cleared,
        "the move's own clear hands the mirror back before the layout"
    );
}

/// **A group move's `curr` is turned by the leader's waypoint, not its
/// heading** (item 4899, `docs/RECGAME.md` §7.1): `action_move_near@00704990`
/// calls `update_positions` off the Form's leader at `:897`, after the order
/// loop, and `713844`–`71390f` take `find_angle(waypoint − leader)` when the
/// leader's head order is a move with a waypoint. The 2017 sample's person
/// moves group 199 (leader `3/136`, heading −593231872, waypoint angle
/// −592248832) on 20907, and theirs' `curr_y` of member 6 (`3/150`) is one
/// above the heading's.
///
/// Made to fail with `record_form` handed no angle (the heading).
#[test]
fn a_group_move_s_curr_turns_by_the_leader_s_waypoint() {
    let mut s = sim();
    let t = fighter(&mut s);
    s.tables.unit_types[t].combat.x_spacing = 0x120;
    s.tables.unit_types[t].combat.y_spacing = 0x120;
    let us: Vec<usize> = (0..3)
        .map(|i| spawn(&mut s, 1, t, Pos::new(0x3000 + 0x100 * i, 0x3000)))
        .collect();
    let mut g = group_of(1, &us);
    assert!(s.push_group(&mut g, true));
    let mv = |s: &mut Sim, to: Pos, q: QueuePos| {
        s.group_action_move_to(&g, to, q, false, Angle(0), MoveKind::MoveTo, false);
    };
    mv(&mut s, Pos::new(0x8000, 0x3000), QueuePos::New);
    // Every member walking east, its head move steering on a waypoint
    // at one bearing from itself, whichever leads: the two angles part.
    let (dx, dy) = (0x300, 0x700);
    for &u in &us {
        s.units[u].movement.heading = Angle(0);
        let p = s.units[u].pos;
        let wp = Pos::new(p.x + dx, p.y + dy);
        for o in &mut s.units[u].orders {
            if let Some(m) = o.move_mut() {
                m.has_waypoint = true;
                m.waypoint = wp;
            }
        }
    }
    mv(&mut s, Pos::new(0x8000, 0x6000), QueuePos::Last);
    let st = s.gstate(&g).expect("the pushed record");
    let theta = crate::movement::find_angle(dx, dy);
    assert_ne!(theta, Angle(0));
    assert!(
        st.off.iter().any(|&o| o != (0, 0)),
        "a laid-out block: {:?}",
        st.off
    );
    assert_eq!(
        st.curr,
        Sim::form_update_positions(&st.off, theta),
        "the waypoint's turn"
    );
    assert_ne!(
        st.curr,
        Sim::form_update_positions(&st.off, Angle(0)),
        "not the heading's"
    );
}

/// **A player's move names its own formation** (item 4904,
/// `docs/RECGAME.md` §9.5): `action_move_near@00704990:346`–`357` takes
/// the caller's `form` unless it is 9 or −1 and the caller's `width`
/// unless it is −1. The arms file's Move pick on 6860 sends Citizen `0/1`
/// (`+0xaa` 9) with `form` 0 and `width` 50, and run1888's groups record 3
/// reads `form` 0 on 6861 where the group's own would be 9. Red with the
/// command's `form` dropped for `get_form` (the base's −1 arm on every
/// call): the first case reads 9.
#[test]
fn a_move_s_own_form_and_width_stand_and_only_9_or_minus_1_take_the_group_s() {
    use crate::combat::mask;
    for (form, width, want_form, want_width) in [(0, 30, 0, 30), (9, -1, 9, 50), (-1, -1, 9, 50)] {
        let mut s = sim();
        let ty = typed(&mut s, mask::FOOT, 0);
        let u = spawn(&mut s, 0, ty, Pos::new(0x1000, 0x1000));
        s.units[u].form = 9;
        s.units[u].form_width = 50;
        let mut g = group_of(0, &[u]);
        assert!(s.push_group(&mut g, true));
        s.group_action_move_formed(
            &g,
            Pos::new(0x2000, 0x1000),
            QueuePos::New,
            false,
            Angle(0),
            MoveKind::MoveTo,
            true,
            form,
            width,
            false,
        );
        assert_eq!(
            s.gstate(&g).map(|st| st.form),
            Some(want_form),
            "the record's `form` for a command's {form}"
        );
        assert_eq!(
            s.units[u].form_width, want_width as i8,
            "the member's width for a command's {width}"
        );
    }
}

/// **The repair file's slot 1, one record from the join to the claim**
/// (item 4906, `docs/RECGAME.md` §9.5). who=1's Bowmen are pushed onto a
/// slot and army 1 joins them there; `WOUND_FRAME`'s push takes all three
/// to another slot, which empties the army's group (`clear(-1)`, `army`
/// −1); three more are pushed onto the emptied slot; and `send_here`'s
/// `+8` write links the record again. On run1914 the original's record 65
/// reads `num` 0, `stamp` 6920 on 6921, `stamp` 6993 on 6995 and `army` 1
/// on 7163. Each step is one record: no `Pushed` entry beside the army's,
/// `get_army` (`army_of`) none while the link is −1, the army's after.
#[test]
fn an_army_s_slot_is_one_record_through_a_kill_a_push_and_a_claim() {
    let mut s = sim();
    let t = fighter(&mut s);
    let bow: Vec<usize> = (0..3)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x100 * k, 0x1000)))
        .collect();
    // One squad, as the Bowmen are: the join's stack group is all three,
    // so it is `equals_group` with the slot they were pushed onto.
    for &f in &bow[1..] {
        s.units[f].captain = false;
        s.units[f].o_up = Some(bow[0]);
    }
    s.units[bow[0]].o_down = Some(bow[1]);
    s.units[bow[1]].o_down = Some(bow[2]);
    let slot = s.init_army(1, None);
    // The AI's push, then the army's join of each.
    s.frame = 6079;
    let mut g = group_of(1, &bow);
    assert!(s.push_group(&mut g, true));
    for &u in &bow {
        s.army_add_unit(1, slot, u);
    }
    let pool = s.ai.armies[1].list[slot].group.pool.expect("seated");
    assert_eq!(s.units[bow[0]].group_ptr, Some(pool));
    let seats = |s: &Sim| s.pool_records(1, pool).len();
    assert_eq!(seats(&s), 1, "the join leaves one record on the slot");
    let record = |s: &Sim| {
        let line = s.checksum_groups();
        let r = line
            .ranges
            .iter()
            .find(|r| r.record == 64 + i16::from(pool) && r.field == "id..march")
            .expect("the slot's record")
            .bytes
            .clone();
        let word = |off: usize| i32::from_le_bytes(r[off - 4..off].try_into().unwrap());
        (word(0x8), word(0xc), word(0x14))
    };
    let id = i32::from(s.ai.armies[1].list[slot].army);
    assert_eq!(record(&s).0, id, "linked");
    // `WOUND_FRAME`'s push takes the three elsewhere.
    s.frame = 6920;
    s.orders.last_group[1] = 5;
    let mut g = group_of(1, &bow);
    assert!(s.push_group(&mut g, true));
    assert_ne!(s.units[bow[0]].group_ptr, Some(pool));
    assert_eq!(
        (record(&s).0, record(&s).1, record(&s).2),
        (-1, 0, 6920),
        "the army's record is killed empty and cleared"
    );
    // Three more pushed onto the emptied slot: the army's record.
    let wound = s.orders.last_group[1];
    assert_ne!(wound, pool);
    s.frame = 6993;
    let more: Vec<usize> = (0..3)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x2000 + 0x100 * k, 0x1000)))
        .collect();
    let mut g = group_of(1, &more);
    assert!(s.push_group(&mut g, true));
    assert_eq!(s.units[more[0]].group_ptr, Some(pool), "the emptied slot");
    assert_eq!(seats(&s), 1, "the push writes the army's record");
    assert_eq!(record(&s), (-1, 3, 6993));
    assert_eq!(s.army_of(more[0]), None, "the link is -1: no army");
    // `send_here`'s claim writes the army's id back.
    s.army_claim_record(1, slot);
    assert_eq!(record(&s).0, id, "linked again");
    assert_eq!(s.army_of(more[0]), Some(slot));
}

/// **An equal push onto an army's record is that record, uncopied**
/// (item 5243, `docs/RECGAME.md` §122). `Groups::push_group@0070f9e0`
/// asks `Group::equals_group@00708000` of `last_group`'s record and skips
/// `get_open_slot` and `copy_group` when it answers yes, whoever holds the
/// record. Row 28's who=5 Scout `5/54` is pushed alone onto army 10's
/// emptied slot 13 on 11805 and again by `Unit::target_opportunity`'s
/// move-to arm on 11889; run2456's record 333 reads `stamp` 11805 on
/// 11890. Red with the equal arm's army lookup struck: a second record
/// (a `Pushed` entry) takes the slot, stamped 11889.
#[test]
fn an_equal_push_onto_an_army_s_record_keeps_it_unstamped() {
    let mut s = sim();
    let t = fighter(&mut s);
    let bow: Vec<usize> = (0..2)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x100 * k, 0x1000)))
        .collect();
    let slot = s.init_army(1, None);
    s.frame = 6079;
    let mut g = group_of(1, &bow);
    assert!(s.push_group(&mut g, true));
    for &u in &bow {
        s.army_add_unit(1, slot, u);
    }
    let pool = s.ai.armies[1].list[slot].group.pool.expect("seated");
    // Another push takes the army's two elsewhere and empties its record.
    s.frame = 6920;
    s.orders.last_group[1] = 5;
    let mut g = group_of(1, &bow);
    assert!(s.push_group(&mut g, true));
    assert_ne!(s.units[bow[0]].group_ptr, Some(pool));
    // A lone scout is pushed onto the emptied slot: the army's record.
    let scout = spawn(&mut s, 1, t, Pos::new(0x3000, 0x1000));
    s.frame = 11805;
    let mut g = group_of(1, &[scout]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(s.units[scout].group_ptr, Some(pool), "the emptied slot");
    assert_eq!(s.orders.last_group[1], pool);
    let stamps = |s: &Sim| {
        s.pool_records(1, pool)
            .iter()
            .map(|(st, _)| st.stamp)
            .collect::<Vec<_>>()
    };
    assert_eq!(stamps(&s), vec![11805]);
    // The same scout pushed again: `equals_group` answers yes.
    s.frame = 11889;
    let mut g = group_of(1, &[scout]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(s.units[scout].group_ptr, Some(pool));
    assert_eq!(
        stamps(&s),
        vec![11805],
        "one record on the slot, its stamp the first push's"
    );
    assert_eq!(g.army, Some(slot), "the handle is the army's seat");
    assert_eq!(g.pushed, None);
}

#[test]
fn a_player_s_attack_on_a_garrisoned_unit_is_issued() {
    // Item 4949 (`docs/RECGAME.md` §18.3): `Group::action_attack@00712490`
    // gates on the group's `is_on_map` and `whom >= 0`, and on nothing of
    // the target's place. Row 106's `0/0` attacked the garrisoned `1/0`
    // on 1802, and theirs' 1803 is the attack's (the move before it
    // gone, `dest_angle` and `orders_x/y` toward the target).
    let mut s = sim();
    let t = fighter(&mut s);
    let foe = spawn(&mut s, 0, t, Pos::new(0x9000, 0x1000));
    s.units[foe].on_map = false;
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    s.add_move_order(
        a,
        Pos::new(0x1000, 0x3000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    assert_eq!(s.order_type(a), index::MOVE_TO);
    let g = group_of(1, &[a]);
    s.group_action_attack(&g, Obj::Unit(foe), true, QueuePos::New, 0);
    assert_eq!(
        s.order_type(a),
        index::ATTACK,
        "the attack replaces the move though its target is off the map"
    );
    assert_eq!(s.units[a].orders.len(), 1);
}

#[test]
fn a_copied_attack_on_a_dead_unit_s_slot_is_issued() {
    // Item 5200 (`docs/RECGAME.md` §80): `Group::finish_insert@0070e620`'s
    // case 10 re-issues a copied attack by its `(ox, whom)` alone, and
    // `Group::action_attack@00712490` asks `whom >= 0` and reads the
    // slot's object without asking whether it lives. Row 65's army 4 of
    // who 6 charges on 6582 with `ATTACK 1/46` (uid 323, gone from the
    // dump since 6582) in its leader's queue; theirs' 6583 holds the
    // re-issue on every member and `order_num` one higher.
    let mut s = sim();
    let t = fighter(&mut s);
    let foe = spawn(&mut s, 0, t, Pos::new(0x9000, 0x1000));
    s.units[foe].health = 0;
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    s.add_move_order(
        a,
        Pos::new(0x1000, 0x3000),
        MoveKind::MoveTo,
        QueuePos::New,
        false,
    );
    let g = group_of(1, &[a]);
    s.group_action_attack(&g, Obj::Unit(foe), false, QueuePos::New, 0);
    assert_eq!(
        s.order_type(a),
        index::MOVE_TO,
        "every other caller is held to the live"
    );
    s.group_action_attack_slot(&g, Obj::Unit(foe), false, QueuePos::New, 0);
    assert_eq!(
        s.order_type(a),
        index::ATTACK,
        "case 10's attack is issued though its target is dead"
    );
    assert_eq!(s.units[a].orders.len(), 1);
}

/// **A grouped move order follows the Form's leader, not `find_leader`'s**
/// (item 4992, `docs/RECGAME.md` §18.3). `Group::action_move_near@00704990`
/// hands `add_group_move_order` `list[form+0x34]` as the order's `oxx`
/// (`705f04`–`705f0e`), `Form::categorize`'s pick. On water a land member
/// that may auto-transport is sized as the barge, so a Foot listed before
/// a Horse ties it there and leads, while `find_leader`, keyed on each
/// member's own type, answers the Horse. run1958's group 83 on 9466: the AA
/// Gun `1/88` leads where `find_leader` names the Light Tank `1/145`.
#[test]
fn a_grouped_move_order_follows_the_form_s_leader() {
    let mut s = sim();
    let kind = |s: &mut Sim, masks: u32| {
        let mut t = UnitType {
            hits: 100,
            combat: combat::Profile {
                attack: 15,
                uber_size: 1,
                obj_masks: masks,
                x_spacing: 100,
                y_spacing: 100,
                ..combat::Profile::default()
            },
            ..UnitType::default()
        };
        t.cols.role |= role::ROLE_MILITARY;
        s.add_unit_type(t)
    };
    let horse = kind(&mut s, combat::mask::MOUNTED);
    let foot = kind(&mut s, combat::mask::FOOT);
    let mut b = UnitType {
        hits: 100,
        combat: combat::Profile {
            obj_masks: combat::mask::NAVAL,
            uber_size: 1,
            x_spacing: 300,
            y_spacing: 300,
            domain: crate::territory::attrition::Domain::Sea,
            ..combat::Profile::default()
        },
        ..UnitType::default()
    };
    b.cols.unit_flags |= crate::ai::ai_load::uflags::FLAG_TRANSPORT;
    let b = s.add_unit_type(b);
    s.tables.unit_types[b].tree = Some(crate::ids::ty::TRANSPORTBARGE);
    let f = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let h = spawn(&mut s, 1, horse, Pos::new(0x1200, 0x1000));
    for u in [h, f] {
        s.units[u].auto_transport = true;
    }
    let slot = s.init_army(1, None);
    s.army_add_unit(1, slot, f);
    s.army_add_unit(1, slot, h);
    let g = s.army_group(1, slot);
    assert_eq!(g.list, [f, h], "the Foot is listed first");
    assert_eq!(
        s.group_find_leader(&g),
        Some(h),
        "find_leader keys on the Horse"
    );
    let sea = Pos::new(0x4000, 0x4000);
    s.world
        .set_tile_mask(sea.tile(), crate::world::tile::SURFACE_OCEAN);
    assert!(s.form_dest_is_water(sea));
    s.group_action_move_to(
        &g,
        sea,
        QueuePos::New,
        true,
        Angle(0),
        MoveKind::AttackTo,
        true,
    );
    for u in [h, f] {
        let gm = s
            .current_move(u)
            .and_then(|m| m.group)
            .expect("a grouped move");
        assert_eq!(gm.leader, f, "unit {u} follows the Form's leader");
    }
}

/// **A pool slot two armies list is the linked one's record** (item 5131,
/// `docs/RECGAME.md` §37.2). Army `old`'s group is emptied and unlinked
/// (`Group::kill`'s `clear(-1)`) but still lists its index; army `new`'s
/// push lands on that index. The record is `new`'s: `get_open_slot` finds
/// it held and hands the next push another slot, as row 92's who=5 Special
/// Forces `5/90` takes 337 beside army 4's 334 on 10437 (run2270).
///
/// **Made to fail on purpose**: with `pool_army` answering the first army
/// on the index, `old`'s empty list opens the slot and the push takes it.
#[test]
fn a_slot_two_armies_list_is_the_linked_army_s_record() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1800, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    // `old` emptied and unlinked; `new` on its index, linked.
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.units[b].group_ptr = Some(p);
    assert!(old < new, "the stale army is the first on the index");
    assert_eq!(
        s.pool_army(1, p),
        Some(new),
        "the linked army is the record"
    );
    assert_eq!(s.pool_members(1, p), vec![b]);
    let q = s.pool_slot_for(1, &[c]);
    assert_ne!(q, p, "the held slot is not open");
    assert_eq!(s.units[b].group_ptr, Some(p), "and its member keeps it");
}

/// **A push onto an index a linked army lists unlinks that army** (item
/// 5144, `docs/RECGAME.md` §40). Army `old`'s member died: its list is
/// pruned and its record still names it (`Group::normalize` writes no
/// link). `get_open_slot` hands `new`'s push that emptied index, and
/// `Army::add_group` writes `new`'s number into the one record, so the
/// record is `new`'s and `old` only lists it. Row 40's who=7 army 6 pushes
/// the Supply Wagon `7/93` onto army 2's slot 5 on 4459 (run2301's record
/// 453 on 4460: `army` 6, `num` 1, `stamp` 4459).
///
/// **Made to fail on purpose**: without the unlink, `pool_army` answers
/// `old`, the first army on the index, and the record is its empty one.
#[test]
fn a_push_onto_an_index_a_linked_army_lists_takes_its_record() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let m = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1800, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    // A second push moves `last_group` off `old`'s index.
    let mid = s.init_army(1, None);
    s.army_add_unit(1, mid, m);
    assert_ne!(s.ai.armies[1].list[mid].group.pool, Some(p));
    // `old`'s member is gone and pruned; its record still names it.
    s.ai.armies[1].list[old].units.clear();
    s.units[a].group_ptr = None;
    assert!(!s.ai.armies[1].list[old].group.unlinked);
    let new = s.init_army(1, None);
    assert!(old < new, "the emptied army is the first on the index");
    s.army_add_unit(1, new, b);
    assert_eq!(
        s.ai.armies[1].list[new].group.pool,
        Some(p),
        "the push takes the emptied index"
    );
    assert_eq!(s.pool_army(1, p), Some(new), "the record is new's");
    assert!(
        s.ai.armies[1].list[old].group.unlinked,
        "old lists an index whose record does not name it"
    );
    assert_eq!(s.pool_list(1, p), vec![s.units[b].index]);
}

/// **An unlinked army's join lands in the index's record** (item 5133,
/// `docs/RECGAME.md` §37.3). `Army::add_unit@006f9f40` adds through
/// `Group::add` on `groups[+0x54]`, the one record at the army's first
/// index. Army `old`, emptied and unlinked, still lists the index army
/// `new` holds, so `old`'s join is `new`'s member, as row 92's who=5 army 0
/// puts the captain `5/67` into army 4's record 334 on 10438 (run2270's
/// record 334 on 10439: `[1, 71, 67]`, `num` 3).
///
/// **Made to fail on purpose**: with the add on `old`'s own list, `new`'s
/// record keeps `[b]`.
#[test]
fn an_unlinked_army_s_join_lands_in_the_index_s_record() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1800, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.units[b].group_ptr = Some(p);
    let counted = s.ai.armies[1].list[old].num_units;
    s.army_add_unit(1, old, c);
    assert_eq!(s.ai.armies[1].list[new].units, vec![b, c], "new's record");
    assert_eq!(s.units[c].group_ptr, Some(p), "c names the index");
    assert_eq!(
        s.ai.armies[1].list[old].num_units,
        counted + 1,
        "the count is old's"
    );
    assert_eq!(s.ai.armies[1].list[new].num_units, 1, "new's count stands");
}

/// **An unlinked army's joiner walks to the index's record's first member**
/// (item 5141, `docs/RECGAME.md` §37.4): `Unit::add_to_army@005f7740`
/// normalizes the army it found and sends the joiner `go_to_unit` toward
/// `ArmyData::get_unit(0)`, both of which read the record at the army's
/// index. Row 92's who=5 army 0, unlinked on index 334, reads army 4's
/// `[1, 71]` on 10438, and `5/67` walks to `5/1` (run2270: the squad's
/// record 339, `ox`/`oy` (56232, 23784)).
///
/// **Made to fail on purpose**: answering `old`'s own list, the walk has
/// no target.
#[test]
fn an_unlinked_army_s_joiner_walks_to_the_index_s_first_member() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].num_units = 0;
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.units[b].group_ptr = Some(p);
    assert_eq!(s.army_walk_target(1, old), Some(b), "the index's record");
    // A linked army reads its own list.
    s.ai.armies[1].list[old].group.unlinked = false;
    assert_eq!(s.army_walk_target(1, old), None, "old's own list is empty");
}

/// **An unlinked army defers to the newer record a closed army leaves on
/// its index** (item 5143, `docs/RECGAME.md` §39). `Army::close@006f8ea0`
/// writes the record's `army` −1 and leaves its list and its members'
/// `+0x80`, so the index still holds `new`'s record; `old`, unlinked
/// before `new`'s push took the index, still lists it, and its own state
/// is older. Row 92's who=5 army 4 closes on 10468 with 43 members on 334:
/// run2270's 334 keeps them (`num` 43, `army` −1) and the next push takes
/// 335.
///
/// **Made to fail on purpose**: with `old` answering the index, its empty
/// list reads the slot open, and the push takes it and clears `b`.
#[test]
fn a_closed_army_s_record_holds_the_index_an_unlinked_army_lists() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1800, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.ai.armies[1].list[old].group.stamp = 10;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.ai.armies[1].list[new].group.stamp = 20;
    s.units[b].group_ptr = Some(p);
    s.close_army(1, new);
    assert_eq!(s.pool_army(1, p), None, "old does not answer the index");
    assert_eq!(s.pool_members(1, p), vec![b], "new's record holds it");
    let q = s.pool_slot_for(1, &[c]);
    assert_ne!(q, p, "the held slot is not open");
    assert_eq!(s.units[b].group_ptr, Some(p), "and its member keeps it");
}

/// **An unlinked army's normalize takes the record another army holds on
/// its index** (item 5157, `docs/RECGAME.md` §45). `Army::normalize@006f9b50`
/// counts the record at each listed index whatever its `army` names, so an
/// army that still lists an index another army's push took counts that
/// army's members. Row 120's who=5 army 2 takes army 5's `[79, 105, 106]`
/// on its 11496 tick and marches them; record 320 names army 5 until the
/// march's write, and army 2 after it (run2331). The take is the claim's
/// alone: a normalize moves nothing (row 40's 4478, row 132's 5338).
#[test]
fn an_unlinked_army_s_claim_takes_the_record_another_army_holds() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.ai.armies[1].list[old].group.stamp = 10;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.ai.armies[1].list[new].group.stamp = 20;
    s.units[b].group_ptr = Some(p);
    assert_eq!(
        s.pool_army(1, p),
        Some(new),
        "the linked army holds the index"
    );
    assert_eq!(s.army_of(b), Some(new));
    s.army_normalize_as(1, old, true);
    assert!(
        s.ai.armies[1].list[old].units.is_empty(),
        "a normalize takes nothing"
    );
    s.army_take_held_at_claim(1, old);
    s.army_normalize_as(1, old, true);
    assert_eq!(
        s.ai.armies[1].list[old].units,
        vec![b],
        "old counts the other army's member"
    );
    assert_eq!(s.ai.armies[1].list[old].num_units, 1);
    assert_eq!(
        s.ai.armies[1].list[old].group.stamp, 20,
        "the record is the other army's"
    );
    assert!(s.ai.armies[1].list[new].units.is_empty(), "one copy");
    assert_eq!(s.pool_army(1, p), Some(old), "the taker holds the index");
    assert_eq!(s.pool_members(1, p), vec![b]);
    assert_eq!(
        s.army_of(b),
        Some(new),
        "the record still names the army it came from"
    );
    s.army_claim_record(1, old);
    assert_eq!(
        s.army_of(b),
        Some(old),
        "the claim writes the taker's number"
    );
    s.army_take_held_at_claim(1, new);
    assert_eq!(
        s.ai.armies[1].list[new].units,
        vec![b],
        "the other army takes it back at its own claim"
    );
    assert_eq!(s.army_of(b), Some(old));
}

/// **Two armies listing live members on one index: the unlinked one counts
/// and marches the linked one's record** (item 5258, `docs/RECGAME.md`
/// §137). Row 46's who=6 army 1 takes the squad `6/57` on pool slot 7 on
/// 5509; on 5510 army 0's push of the same squad is equal to the slot's
/// record and takes it, and army 0 grows it to nine. The original keeps
/// one record, so `Army::normalize@006f9b50` counts nine for army 1 as
/// well, and its march on the tick from 5606
/// (`march_to_target@006f4d80:91`) writes its number into the record and
/// orders all nine: run2465's record 391 reads `army` 1, `form_num` 9 on
/// 5607. Ours' army 1 counted and marched its own three.
#[test]
fn row_46_s_second_army_on_a_shared_record_counts_and_marches_it_whole() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let more: Vec<usize> = (0..2)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x1400 + 0x100 * k, 0x1000)))
        .collect();
    let first = s.init_army(1, None);
    s.frame = 5509;
    s.army_add_unit(1, first, a);
    let p = s.ai.armies[1].list[first].group.pool.expect("first's slot");
    let second = s.init_army(1, None);
    s.frame = 5510;
    s.army_add_unit(1, second, a);
    assert_eq!(
        s.ai.armies[1].list[second].group.pool,
        Some(p),
        "the equal push takes the same slot"
    );
    assert!(
        s.ai.armies[1].list[first].group.unlinked,
        "and unlinks the first"
    );
    for &u in &more {
        s.army_add_unit(1, second, u);
    }
    assert_eq!(s.pool_army(1, p), Some(second));
    assert_eq!(
        s.ai.armies[1].list[first].units,
        vec![a],
        "the first's own list"
    );
    // Both lists hold `a` live on `p`: the first counts the record.
    s.army_normalize_as(1, first, true);
    assert_eq!(
        s.ai.armies[1].list[first].num_units, 3,
        "one record per index: the first counts all three"
    );
    // The march's claim writes the first's number and takes them.
    s.ai.armies[1].list[first].hurry = 1;
    s.ai.armies[1].list[first].muster = Pos::new(0x3000, 0x3000).cell();
    let before: Vec<usize> = more.iter().map(|&u| s.units[u].orders.len()).collect();
    s.do_forming(1, first);
    for (k, &u) in more.iter().enumerate() {
        assert_eq!(s.army_of(u), Some(first), "the record names the first");
        assert!(
            s.units[u].orders.len() > before[k],
            "every member is ordered"
        );
    }
    let mut taken = s.ai.armies[1].list[first].units.clone();
    taken.sort_unstable();
    let mut all = vec![a, more[0], more[1]];
    all.sort_unstable();
    assert_eq!(taken, all, "the first holds the record whole");
}

/// **An army that counts another seat's record resets that record's speed**
/// (item 5262, `docs/RECGAME.md` §141). `Army::normalize@006f9b50:34` runs
/// `Group::normalize` on the record at its listed index, and its tail writes
/// `speed = new_speed = UnitData::speed(find_leader)` there. Row 46's who=6
/// army 1 lists nobody on index 7, which army 0 holds; its tick on 6533 resets
/// record 391's pair to 29 before the leader's step (run2465: `speed` 29,
/// `new_speed` 19). Ours wrote the tail on army 1's own empty seat, and the
/// record kept 19.
#[test]
fn an_army_counting_another_seat_s_record_resets_its_speed() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.ai.armies[1].list[new].units = vec![a, b];
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.units[a].group_ptr = Some(p);
    s.units[b].group_ptr = Some(p);
    let leader = s.group_compute_speed(&s.army_group(1, new));
    assert!(leader > 1, "the leader has a speed");
    // The pair as a leader's report leaves it, below the leader's own.
    s.ai.armies[1].list[new].group.speed = leader - 1;
    s.ai.armies[1].list[new].group.new_speed = leader - 1;
    s.army_normalize_as(1, old, true);
    assert_eq!(
        s.ai.armies[1].list[old].num_units, 2,
        "the army counts the held record"
    );
    let st = &s.ai.armies[1].list[new].group;
    assert_eq!(
        (st.speed, st.new_speed),
        (leader, leader),
        "and its normalize resets that record's speed pair"
    );
}

/// **`do_forming` walks the record its army counts** (item 5157,
/// `docs/RECGAME.md` §45). Row 120's who=5 army 2 lists nobody on index 0
/// and army 5's push holds `[79, 105, 106]` there; on its 11496 tick
/// `Army::do_forming@006f43c0` walks the army's one group slot (`+0x96`),
/// writes `+0x8` and moves the three toward army 2's muster cell (run2331:
/// record 320's `army` 5 → 2, `order_num` 25 → 26).
#[test]
fn an_unlinked_army_s_forming_claims_and_moves_the_record_it_counts() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.units[b].group_ptr = Some(p);
    s.ai.armies[1].list[old].hurry = 1;
    s.ai.armies[1].list[old].muster = Pos::new(0x3000, 0x3000).cell();
    let before = s.units[b].orders.len();
    s.do_forming(1, old);
    assert_eq!(s.army_of(b), Some(old), "the forming claims the record");
    assert_eq!(s.ai.armies[1].list[old].units, vec![b]);
    assert!(s.units[b].orders.len() > before, "the member is ordered");
}

/// **An unlinked army's normalize takes the record on its index** (item
/// 5147, `docs/RECGAME.md` §39.1). `Army::normalize@006f9b50` counts the
/// record its group slot names and never asks its `army`. Once the army
/// whose push took the index has closed, the army still listing the index
/// counts that record's members, and its stance reaches them. Row 92's
/// who=5 army 0 (record 334) ticks on 10477, and run2270's 39 members of
/// army 4's closed record read stance 0 where ours kept 1.
///
/// **Made to fail on purpose**: without the take, `old`'s normalize
/// counts its own empty list and the record stays a pushed orphan.
#[test]
fn an_unlinked_army_s_normalize_takes_the_closed_record_on_its_index() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let new = s.init_army(1, None);
    s.army_add_unit(1, new, b);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.ai.armies[1].list[old].group.stamp = 10;
    s.units[a].group_ptr = None;
    s.ai.armies[1].list[new].group.pool = Some(p);
    s.ai.armies[1].list[new].group.unlinked = false;
    s.ai.armies[1].list[new].group.stamp = 20;
    s.units[b].group_ptr = Some(p);
    s.close_army(1, new);
    assert_eq!(
        s.pool_army(1, p),
        None,
        "before the normalize, the record answers"
    );
    s.army_normalize_as(1, old, true);
    assert_eq!(
        s.ai.armies[1].list[old].units,
        vec![b],
        "old counts the record's member"
    );
    assert_eq!(s.ai.armies[1].list[old].num_units, 1);
    assert!(
        s.ai.armies[1].list[old].group.unlinked,
        "the record still names no army"
    );
    assert_eq!(
        s.ai.armies[1].list[old].group.stamp, 20,
        "the record is the closed army's"
    );
    assert_eq!(s.pool_army(1, p), Some(old));
    assert!(
        !s.orders
            .pushed
            .iter()
            .any(|x| x.who == 1 && x.state.pool == Some(p)),
        "one record on the index"
    );
    assert_eq!(s.pool_members(1, p), vec![b]);
    s.units[b].stance = 1;
    let g = s.army_group(1, old);
    s.group_action_stance(&g, 0);
    assert_eq!(s.units[b].stance, 0, "the army's stance reaches the member");
}

/// **A building group on a slot an emptied army still names is open**
/// (item 5321, `docs/RECGAME.md` §172): `Groups::get_open_slot@006fa460`
/// reads the slot's record `+0x49` and asks no army. Row 57 of the
/// thirty-first: who 2 pushes building 2000 onto slot 18 (record 146) on
/// 10979, whose record army 8 held empty and still names; on 10982 the
/// second of three pushes lands there (run2521's record 146 on 10983:
/// `stamp` 10982, `buildings` 0).
///
/// **Made to fail on purpose**: with any valid army on the slot answering
/// "not a building group", the push walks past it.
#[test]
fn a_building_group_on_a_slot_an_emptied_army_names_is_open() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1000));
    let d = spawn(&mut s, 1, t, Pos::new(0x1800, 0x1000));
    let e = spawn(&mut s, 1, t, Pos::new(0x1c00, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    s.ai.armies[1].list[old].units.clear();
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = None;
    // `last_group` leaves `p`, then the building takes the empty record.
    let mut gc = group_of(1, &[c]);
    assert!(s.push_group(&mut gc, true));
    assert_ne!(s.orders.last_group[1], p);
    let b = s.add_building(1, Pos::new(0x2000, 0x2000), 0);
    s.push_buildings_group(1, &[b]);
    assert_eq!(
        s.orders.last_group[1], p,
        "the building took the army's slot"
    );
    assert!(s.ai.armies[1].list[old].valid, "the army still names it");
    // The next push skips `p` as `last_group`; the one after takes it.
    let mut gd = group_of(1, &[d]);
    assert!(s.push_group(&mut gd, true));
    assert_ne!(s.units[d].group_ptr, Some(p));
    let mut ge = group_of(1, &[e]);
    assert!(s.push_group(&mut ge, true));
    assert_eq!(s.units[e].group_ptr, Some(p), "+0x49 opens the slot");
}

/// **Of two armies on one slot, the record is the linked one** (item 5323,
/// `docs/RECGAME.md` §174): the pool index holds one record, and an army
/// whose own push took it (linked) owns it over the unlinked army that still
/// lists the same unit. Row 57's who 2: armies 8 (unlinked) and 9 (pushed on
/// 11910) both list `2/62` on slot 0, record 128; the sea strike's equal push
/// on 11911 and the leader's facing toggle land on army 9's record.
///
/// **Made to fail on purpose**: with the first army on the slot answering
/// (the old `position`/`find`), the push and the seat are army `old`'s.
#[test]
fn of_two_armies_listing_a_unit_on_one_slot_the_linked_one_holds_the_record() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    let new = s.init_army(1, None);
    assert!(new > old, "the linked army sits after the unlinked one");
    let mut st = s.ai.armies[1].list[old].group.clone();
    st.unlinked = false;
    s.ai.armies[1].list[new].group = st;
    s.ai.armies[1].list[new].units = vec![a];
    s.ai.armies[1].list[new].num_units = 1;
    s.ai.armies[1].list[old].group.unlinked = true;
    s.units[a].group_ptr = Some(p);
    s.orders.last_group[1] = p;
    assert_eq!(s.pool_army(1, p), Some(new));
    assert_eq!(
        s.seat_of(a),
        Some(Seat::Army(1, new)),
        "the seat is the record's"
    );
    let mut g = group_of(1, &[a]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(g.army, Some(new), "the equal push is the record's army");
    assert_eq!(s.units[a].group_ptr, Some(p));
}

/// **Of two armies on one slot, the unit's army is the linked one** (item
/// 5328, `docs/RECGAME.md` §176): `Object::get_army@00649d70` reads the
/// `army` of the one record on the unit's `+0x80`, which the linked army's
/// push wrote. Row 57's who 2: armies 8 (unlinked) and 9 (linked) both list
/// `2/62` on record 128, and 62's idle on 11,964 asks `add_to_army`; the
/// original's answers army 9 and adds nothing, and ours, asking army 8's
/// `names` first, answered none and joined it to army 10.
///
/// **Made to fail on purpose**: with the first army listing the unit
/// answering (the old `find`), `army_of` is `None` and the join takes a
/// third army.
#[test]
fn of_two_armies_listing_a_unit_on_one_slot_the_unit_s_army_is_the_linked_one() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let old = s.init_army(1, None);
    s.army_add_unit(1, old, a);
    let p = s.ai.armies[1].list[old].group.pool.expect("old's slot");
    let new = s.init_army(1, None);
    assert!(new > old, "the linked army sits after the unlinked one");
    let mut st = s.ai.armies[1].list[old].group.clone();
    st.unlinked = false;
    s.ai.armies[1].list[new].group = st;
    s.ai.armies[1].list[new].units = vec![a];
    s.ai.armies[1].list[new].num_units = 1;
    s.ai.armies[1].list[old].group.unlinked = true;
    s.ai.armies[1].list[old].group.names = None;
    s.units[a].group_ptr = Some(p);
    assert_eq!(s.pool_army(1, p), Some(new));
    assert_eq!(s.army_of(a), Some(new), "the record's army");
    assert_eq!(
        s.add_to_army(a),
        Some(new),
        "an idle unit in an army joins none"
    );
    assert_eq!(s.units[a].group_ptr, Some(p), "and keeps its record");
}

/// **A group keeps a member whose slot is open, whatever its hits** (item
/// 5382, `docs/RECGAME.md` §194): `Group::get_num@00714700`'s arm for four
/// or more and `Group::normalize@00711540` drop a member whose object's
/// `+8 & 1` is clear, and neither reads hit points. A rescale under the
/// damage leaves the slot open at `health <= 0` ([`crate::Unit::open_past_hits`]).
/// Row 29's who 4 `o` 42 (type 272) falls `myhits` 240 → 200 under `damage`
/// 210 on 14,237 and group 259 holds it at `num` 88 in run2591; this crate
/// dropped it on `alive()`.
#[test]
fn a_group_keeps_a_member_whose_slot_is_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let us: Vec<usize> = (0..5)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x1000 + 0x100 * k, 0x1000)))
        .collect();
    let mut g = group_of(1, &us);
    assert!(s.push_group(&mut g, true));
    let i = g.pushed.expect("a pushed seat");
    let seat = Seat::Pushed(i);
    // Open past its hits: the count's arm for four or more keeps it.
    s.units[us[1]].health = -10;
    s.units[us[1]].open_past_hits = true;
    // Closed: it leaves.
    s.units[us[2]].health = 0;
    assert_eq!(
        s.seat_get_num(seat),
        4,
        "the open member stays, the closed one leaves"
    );
    assert!(s.orders.pushed[i].list.contains(&us[1]));
    assert!(!s.orders.pushed[i].list.contains(&us[2]));
    // `normalize` whole, the arm for fewer than four, keeps it too.
    let a = spawn(&mut s, 1, t, Pos::new(0x2000, 0x2000));
    let b = spawn(&mut s, 1, t, Pos::new(0x2100, 0x2000));
    let mut h = group_of(1, &[a, b]);
    assert!(s.push_group(&mut h, true));
    let j = h.pushed.expect("a pushed seat");
    s.units[b].health = -10;
    s.units[b].open_past_hits = true;
    assert_eq!(
        s.seat_get_num(Seat::Pushed(j)),
        2,
        "normalize keeps the open member"
    );
}

/// **Four more readers of the slot's bit** (item 5398, `docs/RECGAME.md`
/// §195): `Army::normalize@006f9b50`'s `Group::normalize@00711540:50`
/// (`+8 & 1`), `Group::add@00714350` (vslot `+0x18` alone), the formation's
/// member test and every action's orderable test (vslot `+8` and `+0xbc`).
/// Who 4's `o` 42 in run2591, open at `myhits` 200 under `damage` 210, stays
/// in army 2 on 14,317 and takes the army's order there; this crate dropped
/// it on `alive()`. Open past its hits: in. Closed: out.
#[test]
fn a_member_open_past_its_hits_is_normalized_added_laid_out_and_ordered() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let slot = s.init_army(1, None);
    for u in [a, b, c] {
        s.army_add_unit(1, slot, u);
    }
    s.army_normalize(1, slot);
    s.units[b].health = -10;
    s.units[b].open_past_hits = true;
    s.units[c].health = 0;
    assert!(s.form_member_active(b) && !s.form_member_active(c));
    assert!(s.group_member_orderable(b) && !s.group_member_orderable(c));
    let mut g = Group {
        who: 1,
        army: None,
        pushed: None,
        scratch: None,
        list: Vec::new(),
    };
    s.group_add_keeping(&mut g, b, false);
    // `Group::add@00714350` tests no liveness before the append (`:60`-
    // `:79`): the closed captain is listed too (item 5401, the reader's
    // A1), and `normalize` is what drops it.
    s.group_add_keeping(&mut g, c, false);
    assert_eq!(g.list, vec![b, c]);
    s.army_normalize(1, slot);
    assert_eq!(s.ai.armies[1].list[slot].units, vec![a, b]);
}

/// **The group's readers ask the slot's bit** (item 5401, `docs/RECGAME.md`
/// §195.2): `GroupData::find_leader@0070ccb0:28`-`:36` (vslot `+8`, then
/// `+0xe8` and `+0xbc`), `GroupData::is_on_map@0070c450:24`-`:35` (vslot
/// `+8`, then the captain and `+0xbc`), `GroupData::num_valid@0070d7e0:21`
/// (`+8 & 1`), `Group::normalize@00711540:50` (`+8 & 1`) and
/// `Group::find_role@007081f0:16`-`:19` (vslot `+8`). On a unit vslot `+8`
/// is `SubObjectData::is_active@0046cda0`, `flags & 1`. None reads hit
/// points: a captain open past its hits leads, is on the map, counts, stays
/// and gives its role; a closed one does none of them.
#[test]
fn the_group_s_readers_take_a_captain_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    s.units[b].health = -10;
    s.units[b].open_past_hits = true;
    s.units[c].health = 0;
    let open = group_of(1, &[b]);
    assert_eq!(s.group_find_leader(&open), Some(b), "find_leader takes it");
    assert!(s.group_is_on_map(&open), "is_on_map counts it");
    assert_eq!(
        s.group_find_role(&[b]),
        s.tables.unit_types[t].cols.role,
        "find_role ORs its role"
    );
    let closed = group_of(1, &[c]);
    assert_eq!(s.group_find_leader(&closed), None);
    assert!(!s.group_is_on_map(&closed));
    assert_eq!(s.group_find_role(&[c]), 0);
    let mut g = group_of(1, &[a, b, c]);
    assert_eq!(s.group_num_valid(&g), 2, "num_valid counts the open two");
    s.group_normalize(&mut g);
    assert_eq!(g.list, vec![a, b], "normalize keeps the open two");
    // `Groups::process`'s pushed list is the same line of `normalize`.
    let d = spawn(&mut s, 1, t, Pos::new(0x2000, 0x2000));
    let e = spawn(&mut s, 1, t, Pos::new(0x2100, 0x2000));
    let mut h = group_of(1, &[d, e]);
    assert!(s.push_group(&mut h, true));
    let i = h.pushed.expect("a pushed seat");
    s.units[e].health = -10;
    s.units[e].open_past_hits = true;
    let f = i64::from(s.orders.pushed[i].state.pool.expect("a slot"));
    s.groups_process(f);
    assert_eq!(
        s.orders.pushed[i].list,
        vec![d, e],
        "the pass keeps the open member"
    );
}

/// **`Group::add`'s squad walk asks the slot's bit** (item 5401,
/// `docs/RECGAME.md` §195.2): `Group::add@00714350:80`-`:95` asks the
/// member's vslot `+8` after the append, and the next figure's `+8 & 1`
/// before it adds it. A figure open past its hits joins behind its
/// captain, on a local group and on a seat alike; a closed captain is
/// appended (no test before `:60`) and walks no figure, and a closed
/// figure still climbs to its captain (`:25`-`:46` asks vslot `+0x18`,
/// which a unit answers 1).
#[test]
fn a_figure_open_past_its_hits_joins_behind_its_captain() {
    let mut s = sim();
    let t = fighter(&mut s);
    let squad = |s: &mut Sim, n: i32| {
        let c = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        let f1 = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        let f2 = spawn(s, 1, t, Pos::new(0x1000 + n * 0x80, 0x1000));
        for f in [f1, f2] {
            s.units[f].captain = false;
            s.units[f].o_up = Some(c);
        }
        s.units[c].o_down = Some(f1);
        s.units[f1].o_down = Some(f2);
        (c, f1, f2)
    };
    let (c0, a0, b0) = squad(&mut s, 0);
    s.units[a0].health = -10;
    s.units[a0].open_past_hits = true;
    let mut g = Group::stack(1);
    s.group_add(&mut g, c0);
    assert_eq!(g.list, vec![c0, a0, b0], "the open figure walks on");
    // A closed captain is listed, and its figures are not walked.
    let (c1, a1, _) = squad(&mut s, 1);
    s.units[c1].health = 0;
    let mut h = Group::stack(1);
    s.group_add(&mut h, a1);
    assert_eq!(h.list, vec![c1], "the closed figure climbs, the walk stops");
    // The seat's twin, `seat_add`: the role is ORed and the walk taken
    // for an open captain past its hits.
    let (c2, a2, b2) = squad(&mut s, 2);
    let x = spawn(&mut s, 1, t, Pos::new(0x3000, 0x3000));
    let y = spawn(&mut s, 1, t, Pos::new(0x3100, 0x3000));
    let mut p = group_of(1, &[x, y]);
    assert!(s.push_group(&mut p, true));
    let seat = Seat::Pushed(p.pushed.expect("a pushed seat"));
    s.units[c2].health = -10;
    s.units[c2].open_past_hits = true;
    s.units[a2].health = -10;
    s.units[a2].open_past_hits = true;
    s.orders.pushed[p.pushed.unwrap()].state.role = 0;
    s.seat_add(seat, c2, false, true);
    let list = &s.orders.pushed[p.pushed.unwrap()].list;
    assert_eq!(&list[2..], &[c2, a2, b2], "both open, both walked");
    assert_eq!(
        s.orders.pushed[p.pushed.unwrap()].state.role & s.tables.unit_types[t].cols.role,
        s.tables.unit_types[t].cols.role,
        "the open captain's role is ORed"
    );
}

/// **`action_siege_attack_to`'s supply, hero and anchor loops ask the
/// slot's bit** (item 5401, `docs/RECGAME.md` §195.2):
/// `Group::action_siege_attack_to@0070d830:106`, `:139` and `:193` each
/// ask vslot `+8` and `+0xbc`, never hit points. A wagon or a hero open
/// past its hits is the sub-group, and a crowd open past its hits pulls
/// the anchor.
#[test]
fn the_siege_loops_take_a_member_open_past_its_hits() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let wagon = wagon_type(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let w = spawn(&mut s, 1, wagon, Pos::new(0x1400, 0x1400));
    s.units[w].health = -10;
    s.units[w].open_past_hits = true;
    let g = group_of(1, &[a, w]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    assert_eq!(s.order_type(w), index::ATTACK_TO, "the open wagon walks in");
    let Some(Body::Guard(o)) = s.units[a].orders.front().map(|o| &o.body) else {
        panic!("{a} does not guard: {:?}", s.units[a].orders);
    };
    assert_eq!(
        o.target, w,
        "the open wagon is the sub-group the rest guard"
    );
    let hero = s.add_unit_type(UnitType {
        hits: 100,
        cols: crate::ai::ai_load::UnitCols {
            unit_flags2: uflags2::FLAG2_GENERAL,
            ..crate::ai::ai_load::UnitCols::default()
        },
        ..UnitType::default()
    });
    let b = spawn(&mut s, 1, foot, Pos::new(0x2000, 0x2000));
    let h = spawn(&mut s, 1, hero, Pos::new(0x2400, 0x2400));
    s.units[h].health = -10;
    s.units[h].open_past_hits = true;
    let g = group_of(1, &[b, h]);
    s.group_action_siege_attack_to(&g, Pos::new(0x4000, 0x4000), Angle(0));
    assert_eq!(s.order_type(h), index::ATTACK_TO, "the open hero walks in");
    let Some(Body::Guard(o)) = s.units[b].orders.front().map(|o| &o.body) else {
        panic!("{b} does not guard: {:?}", s.units[b].orders);
    };
    assert_eq!(o.target, h, "the open hero is the sub-group the rest guard");
    // The anchor: a crowd by `far`, open past its hits, outweighs the
    // escort by `near`.
    let siege = siege_type(&mut s);
    let near = spawn(&mut s, 1, siege, Pos::new(0x1000, 0x1000));
    let far = spawn(&mut s, 1, siege, Pos::new(0x8000, 0x1000));
    let escort = spawn(&mut s, 1, foot, Pos::new(0x1040, 0x1000));
    let mut list = vec![near, far, escort];
    for k in 0..6 {
        let u = spawn(&mut s, 1, foot, Pos::new(0x8000 + k * 0x40, 0x1000));
        s.units[u].health = -10;
        s.units[u].open_past_hits = true;
        list.push(u);
    }
    let g = group_of(1, &list);
    let sub = group_of(1, &[near, far]);
    assert_eq!(s.siege_anchor(&g, &sub), Some(far), "the open crowd counts");
}

/// **`action_guard` and `get_num_cap` ask the slot's bit** (item 5401,
/// `docs/RECGAME.md` §195.2): `Group::action_guard@006fcd30:70` asks the
/// target's vslot `+8` and `+0xbc`, `:187` each member's, and `:232`
/// `Group::get_num_cap@007145c0`, which counts the captains whose `+8 & 1`
/// is set. A target and an escort open past their hits guard and are
/// guarded; a seat's captain open past its hits is counted.
#[test]
fn a_guard_and_its_captain_count_take_a_unit_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let w = spawn(&mut s, 1, t, Pos::new(0x1400, 0x1400));
    for u in [a, w] {
        s.units[u].health = -10;
        s.units[u].open_past_hits = true;
    }
    let g = group_of(1, &[a]);
    s.group_action_guard(&g, w, QueuePos::New, true);
    let Some(Body::Guard(o)) = s.units[a].orders.front().map(|o| &o.body) else {
        panic!("{a} does not guard: {:?}", s.units[a].orders);
    };
    assert_eq!(o.target, w, "the open escort guards the open target");
    let us: Vec<usize> = (0..4)
        .map(|k| spawn(&mut s, 1, t, Pos::new(0x2000 + 0x100 * k, 0x2000)))
        .collect();
    let mut p = group_of(1, &us);
    assert!(s.push_group(&mut p, true));
    let seat = Seat::Pushed(p.pushed.expect("a pushed seat"));
    s.units[us[1]].health = -10;
    s.units[us[1]].open_past_hits = true;
    s.units[us[2]].health = 0;
    assert_eq!(s.seat_get_num_cap(seat), 3, "the open captain counts");
}

/// **A stack group's add prunes its closed members first** (item 5431,
/// the ledger's A-12; `Group::add@00714350:15`-`:17`, vslot `+4`, which
/// on a stack group is `Group::get_num@00714700:23`-`:59`: an id of −1
/// skips the normalize arm, so every listed member whose slot's bit is
/// clear is dropped, last to first). A closed captain appended by one add
/// is gone at the head of the next; one open past its hits stays.
#[test]
fn a_stack_group_s_add_prunes_its_closed_members_at_its_head() {
    let mut s = sim();
    let t = fighter(&mut s);
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let p = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    s.units[c].health = 0;
    s.units[p].health = -10;
    s.units[p].open_past_hits = true;
    let mut g = Group::stack(1);
    s.group_add(&mut g, c);
    assert_eq!(g.list, vec![c], "no liveness before the append");
    s.group_add(&mut g, p);
    s.group_add(&mut g, b);
    assert_eq!(
        g.list,
        vec![p, b],
        "the closed captain pruned, the open one kept"
    );
}

/// **`push_group` prunes the stack group before it compares** (item
/// 5431, A-12; `Groups::push_group@0070f9e0:36` →
/// `Group::equals_group@00708000:19`-`:20`, `get_num` on both sides): a
/// push of `[closed, open]` equal, once pruned, to the last slot's
/// `[open]` reuses that slot.
#[test]
fn a_push_prunes_its_closed_members_before_the_equal_arm() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let mut first = group_of(1, &[a]);
    assert!(s.push_group(&mut first, true));
    let slot = s.units[a].group_ptr.expect("pushed");
    s.units[c].health = 0;
    let mut again = group_of(1, &[c, a]);
    assert!(s.push_group(&mut again, true));
    assert_eq!(s.units[a].group_ptr, Some(slot), "the last slot is reused");
    assert_eq!(
        again.list,
        vec![a],
        "and the pushed group lost its closed member"
    );
}

/// **A push onto a last record `clear` emptied does not prune** (the
/// pass's reader A, F13; `Group::equals_group@00708000:10` returns on the
/// `who` test before its `:19`–`:20` `get_num`): the last pushed record,
/// emptied (`who` 0, [`GroupState::who_zero`]), answers another player, so
/// player 1's pushed group keeps its closed member into the copy. The
/// companion of `a_push_prunes_its_closed_members_before_the_equal_arm`,
/// where the `who` agrees and the member goes. Made to fail by dropping the
/// `last_record_who` gate in `push_group_slot`.
#[test]
fn a_push_onto_an_emptied_last_record_keeps_its_closed_member() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let c = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    let mut first = group_of(1, &[a]);
    assert!(s.push_group(&mut first, true));
    let i = first.pushed.expect("a pushed seat");
    s.orders.pushed[i].list.clear();
    s.orders.pushed[i].state.emptied(0);
    s.units[c].health = 0;
    let mut again = group_of(1, &[c, b]);
    assert!(s.push_group(&mut again, true));
    assert_eq!(
        again.list,
        vec![c, b],
        "the emptied record's `who` 0 is not player 1's: no prune"
    );
}

/// **A first push copies its closed member** (item 5478, the ledger's
/// A-13, its second row; `Group::equals_group@00708000:10` returns 0 on a
/// `+0x4a` mismatch ahead of its `:19`-`:20` `get_num`). `last_group[3]`
/// starts at the player's slot 0, a record `Groups::clear@00713f20` ran
/// `Group::clear@00713e80` on, whose `:14` writes `who` 0, and no seat of
/// this crate's holds it: who 3's first push of `[closed, open]` prunes
/// nothing, and `copy_group` copies both.
#[test]
fn a_first_push_onto_a_seatless_slot_keeps_its_closed_member() {
    let mut s = Sim::new(
        crate::core::tuning::Tuning::RON,
        crate::world::World::new(60, 60),
        4,
    );
    let t = fighter(&mut s);
    let c = spawn(&mut s, 3, t, Pos::new(0x1000, 0x1000));
    let o = spawn(&mut s, 3, t, Pos::new(0x1100, 0x1000));
    s.units[c].health = 0;
    let last = s.orders.last_group[3];
    assert!(s.pool_seat(3, last).is_none(), "no seat holds the slot");
    let mut g = group_of(3, &[c, o]);
    assert!(s.push_group(&mut g, true));
    assert_eq!(
        g.list,
        vec![c, o],
        "the record's `who` 0 is not 3: no prune"
    );
    let slot = s.units[o].group_ptr.expect("the open member is pointed");
    let seat = s.pool_seat(3, slot).expect("a seat");
    assert_eq!(s.seat_list(seat).clone(), vec![c, o], "both copied");
    assert_eq!(s.units[c].group_ptr, None, "the closed one is not pointed");
}

/// **`push_group`'s member walk kills under the test that points**
/// (item 5478, the ledger's A-13, its first row;
/// `Groups::push_group@0070f9e0:49`-`:58`): one vslot `+8` test per
/// member, and under it the group its `+0x80` names, when not negative and
/// not the slot, is asked to `kill` it (`:53`-`:57`) before `+0x80` is
/// pointed at the slot (`:58`). A member open past its hits, pushed out of
/// the record that lists it, leaves that record: one record lists it, the
/// new one.
#[test]
fn a_push_kills_a_member_open_past_its_hits_out_of_the_record_it_named() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let p = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    s.units[p].health = -10;
    s.units[p].open_past_hits = true;
    let mut first = group_of(1, &[a, p]);
    assert!(s.push_group(&mut first, true));
    let old = s.units[p].group_ptr.expect("pointed at the first slot");
    let mut second = group_of(1, &[p, b]);
    assert!(s.push_group(&mut second, true));
    let new = s.units[p].group_ptr.expect("pointed at the second slot");
    assert_ne!(new, old);
    let was = s.pool_seat(1, old).expect("the first record stands");
    assert_eq!(
        s.seat_list(was).clone(),
        vec![a],
        "the first record no longer lists the member"
    );
    let now = s.pool_seat(1, new).expect("the second record");
    assert_eq!(s.seat_list(now).clone(), vec![p, b]);
}

/// **A group command records and replays a unit open past its hits**
/// (item 5431, A-12; `CommandPackage::process_group@0094a0c0:195`
/// records on the slot's bit, `:144`-`:146` keeps on it and the uid).
#[test]
fn a_group_command_records_and_replays_a_unit_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let p = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    s.units[p].health = -10;
    s.units[p].open_past_hits = true;
    let (oa, op) = (s.units[a].index, s.units[p].index);
    let received = s.process_group_play(1, 3, &[oa, op]);
    assert_eq!(received.len(), 2, "both recorded");
    assert_eq!(s.units[p].play, 3);
    let kept = s.process_group_play_repeat(1, 4, &received);
    assert_eq!(kept, vec![oa, op], "both replayed");
    s.units[p].open_past_hits = false;
    let kept = s.process_group_play_repeat(1, 4, &received);
    assert_eq!(kept, vec![oa], "closed, it is not");
}

/// **`push_group`'s member loop asks the slot's bit** (item 5431, A-12;
/// `Groups::push_group@0070f9e0:49`-`:58`, vslot `+8`): a member open
/// past its hits is pointed at the slot.
#[test]
fn a_push_points_a_member_open_past_its_hits_at_the_slot() {
    let mut s = sim();
    let t = fighter(&mut s);
    let a = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let p = spawn(&mut s, 1, t, Pos::new(0x1100, 0x1000));
    s.units[p].health = -10;
    s.units[p].open_past_hits = true;
    let mut g = group_of(1, &[a, p]);
    assert!(s.push_group(&mut g, true));
    assert!(s.units[a].group_ptr.is_some());
    assert_eq!(s.units[p].group_ptr, s.units[a].group_ptr);
}

/// **`Unit::set_group` walks down the figures open on the slot's bit**
/// (item 5431, A-12; `Unit::set_group@00605220:13`-`:21`), and so does
/// `Army::add_group`'s pointing walk (`push_group:49`-`:58`).
#[test]
fn set_group_points_a_figure_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let f = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    s.units[f].captain = false;
    s.units[f].o_up = Some(c);
    s.units[c].o_down = Some(f);
    s.units[f].health = -10;
    s.units[f].open_past_hits = true;
    s.set_group(c, Some(5));
    assert_eq!(s.units[f].group_ptr, Some(5));
    s.army_add_group_get_num_cap(1, 0, &[c, f], 6);
    assert_eq!(s.units[f].group_ptr, Some(6));
}

/// **`Group::kill` walks down the figures open on the slot's bit** (item
/// 5431, A-12; `Group::kill@00714110:38`-`:43`): killing a captain from a
/// seated group takes its figure open past its hits with it.
#[test]
fn a_seated_kill_takes_a_figure_open_past_its_hits() {
    let mut s = sim();
    let t = fighter(&mut s);
    let c = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let f = spawn(&mut s, 1, t, Pos::new(0x1000, 0x1000));
    let b = spawn(&mut s, 1, t, Pos::new(0x1200, 0x1000));
    s.units[f].captain = false;
    s.units[f].o_up = Some(c);
    s.units[c].o_down = Some(f);
    let mut g = group_of(1, &[c, f, b]);
    assert!(s.push_group(&mut g, true));
    let seat = s.seat_of(c).expect("seated");
    s.units[f].health = -10;
    s.units[f].open_past_hits = true;
    s.seat_kill(seat, c, false, false);
    assert_eq!(s.seat_list(seat).clone(), vec![b]);
}

/// **The split is the original's** (item 5563, run on run1007b's group 65,
/// `docs/RECGAME.md` §214.7): the siege is taken last member first, so the
/// last engine of the list leads the attack and is the one the rest guards.
#[test]
fn a_siege_attack_takes_its_engines_last_first() {
    for (first, last) in [(0, 1), (1, 0)] {
        let mut s = sim();
        let foot = fighter(&mut s);
        let siege = siege_type(&mut s);
        let m = [0x1100, 0x1200].map(|x| spawn(&mut s, 1, siege, Pos::new(x, 0x1000)));
        let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
        let foe = spawn(&mut s, 0, foot, Pos::new(0x2000, 0x1000));
        let mut g = Group::stack(1);
        for u in [m[first], a, m[last]] {
            s.group_add(&mut g, u);
        }
        assert!(s.push_group(&mut g, true));
        s.group_action_siege_attack(&g, Obj::Unit(foe), QueuePos::New);
        assert!(m.iter().all(|&u| s.order_type(u) == index::ATTACK));
        assert!(
            matches!(s.units[a].orders[0].body, Body::Guard(g) if g.target == m[last]),
            "{:?}",
            s.units[a].orders
        );
    }
}

/// **`Group::action_siege_attack@00706ff0`** (item 5530): the siege leaves
/// the group's record and attacks, and the rest guards it; a group with no
/// siege attacks whole.
#[test]
fn a_siege_attack_sends_the_siege_and_the_rest_guards_it() {
    let mut s = sim();
    let foot = fighter(&mut s);
    let siege = siege_type(&mut s);
    let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
    let m = spawn(&mut s, 1, siege, Pos::new(0x1100, 0x1000));
    let foe = spawn(&mut s, 0, foot, Pos::new(0x2000, 0x1000));
    let mut g = Group::stack(1);
    for u in [a, m] {
        s.group_add(&mut g, u);
    }
    assert!(s.push_group(&mut g, true));
    s.group_action_siege_attack(&g, Obj::Unit(foe), QueuePos::New);
    assert_eq!(s.order_type(m), index::ATTACK, "the siege attacks");
    assert!(
        matches!(s.units[a].orders[0].body, Body::Guard(g) if g.target == m),
        "the rest guards it: {:?}",
        s.units[a].orders
    );
    assert_eq!(s.units[m].group_ptr, None, "the siege left the record");
    assert!(s.units[a].group_ptr.is_some(), "the rest did not");

    let b = spawn(&mut s, 1, foot, Pos::new(0x1200, 0x1000));
    let mut g = Group::stack(1);
    s.group_add(&mut g, b);
    assert!(s.push_group(&mut g, true));
    s.group_action_siege_attack(&g, Obj::Unit(foe), QueuePos::New);
    assert_eq!(s.order_type(b), index::ATTACK, "no siege: a plain attack");
    assert!(s.units[b].group_ptr.is_some());
}

/// **The siege of a `siege_attack` on a fallen city walks as a group**
/// (item 5599, `docs/RECGAME.md` §240): `Group::kill` has taken the pieces
/// out of their record, and `action_move_near@00704990` (`705f00`) asks no
/// seat before it lays a `GroupMoveOrder`. The order carries the stack
/// group's id, −1, and `do_group_move@005e79a0`'s first line makes it the
/// plain move once the piece comes to it. One piece is no group of two.
///
/// Made to fail by the gate that asked for a seat: a plain move each.
#[test]
fn a_siege_attack_on_a_fallen_city_moves_its_pieces_as_a_group() {
    for pieces in [2, 1] {
        let mut s = sim();
        let foot = fighter(&mut s);
        let siege = siege_type(&mut s);
        let a = spawn(&mut s, 1, foot, Pos::new(0x1000, 0x1000));
        let m: Vec<usize> = (0..pieces)
            .map(|k| spawn(&mut s, 1, siege, Pos::new(0x1100 + k * 0x100, 0x1000)))
            .collect();
        let site = Pos::new(0x3000, 0x3000);
        let city = s.add_building(0, site, 0);
        let ty = s.add_build_type(crate::cities::build::BuildType {
            ident: crate::cities::build::Ident::Village,
            ..Default::default()
        });
        let building = &mut s.buildings[city];
        building.ty = Some(ty);
        building.active = true;
        building.combat = Some(combat::Profile::default());
        building.hits = 800;
        building.damage = 800;
        building.sync_health();
        assert!(s.capture_eligible(city));
        s.frame = 16_160;

        let mut g = Group::stack(1);
        for u in [vec![a], m.clone()].concat() {
            s.group_add(&mut g, u);
        }
        assert!(s.push_group(&mut g, true));
        s.group_action_siege_attack(&g, Obj::Building(city), QueuePos::New);
        assert!(m.iter().all(|&u| s.units[u].group_ptr.is_none()));
        let moves: Vec<_> = m
            .iter()
            .map(|&u| match s.units[u].orders[0].body.clone() {
                Body::Move(mv) => mv.group.map(|gm| (gm.id, gm.orig)),
                b => panic!("a move: {b:?}"),
            })
            .collect();
        if pieces == 1 {
            assert_eq!(moves, [None], "one piece is no group of two");
            continue;
        }
        assert_eq!(moves, [Some((16_159_900, site)); 2], "a group's move each");
        for &u in &m {
            assert_eq!(s.order_type(u), index::GROUP_MOVE);
            s.work(u, 16_161);
            assert_eq!(s.order_type(u), index::MOVE_TO, "ungrouped at the head");
        }
    }
}

/// **`Group::action_guard`'s sweep** (item 5583, `006fcd30`, the loop at
/// `006fd17c`): under a human leader, a captain that is not of the group
/// and already guards the target is laid out with it, ahead of the
/// members; under a computer it keeps the spot it had. A member that
/// guards the target already keeps its place in the list, and neither
/// another target's guard nor a ship beside a land target is swept.
#[test]
fn a_person_s_guard_lays_out_the_units_already_guarding_the_target() {
    for human in [true, false] {
        let mut s = sim();
        s.cities.nation[1].human = human;
        let foot = fighter(&mut s);
        let at = |s: &mut Sim, x| spawn(s, 1, foot, Pos::new(x, 0x1000));
        let [old, w, other, away, a, b] =
            [0x1000, 0x1100, 0x1200, 0x1300, 0x1400, 0x1500].map(|x| at(&mut s, x));
        let spot = |s: &Sim, u: usize| {
            s.units[u].orders.iter().find_map(|o| match o.body {
                Body::Guard(g) => Some((g.target, g.dx, g.dy)),
                _ => None,
            })
        };
        let sea = {
            let mut t = s.tables.unit_types[foot].clone();
            t.combat.domain = Domain::Sea;
            t.kind.domain = Domain::Sea;
            s.add_unit_type(t)
        };
        let ship = spawn(&mut s, 1, sea, Pos::new(0x1600, 0x1000));
        for (u, t) in [(old, w), (away, other), (b, w), (ship, w)] {
            s.add_guard_order(u, t, 7, 9, QueuePos::New);
        }
        let g = group_of(1, &[a, b]);
        s.group_action_guard(&g, w, QueuePos::New, false);

        // The same layout, asked of a group that lists the three.
        let mut t = s.clone();
        t.group_action_guard(&group_of(1, &[old, a, b]), w, QueuePos::New, false);
        let three = [old, a, b].map(|u| spot(&t, u));
        let got = [old, a, b].map(|u| spot(&s, u));
        if human {
            assert_eq!(got, three, "the guard is laid out first");
            assert_ne!(got[0], Some((w, 7, 9)));
        } else {
            assert_eq!(got[0], Some((w, 7, 9)), "a computer's guard stands");
            assert_ne!(got[1..], three[1..]);
        }
        assert_eq!(spot(&s, away), Some((other, 7, 9)), "another's guard");
        assert_eq!(spot(&s, ship), Some((w, 7, 9)), "the ship's");
    }
}

/// **The sweep filters neither a siege unit nor one off the map** (item
/// 5574, `docs/RECGAME.md` §228; `Group::action_guard@006fcd30`, run on a
/// packet): both are laid out again by a guard that asks for no siege. The
/// members' own loop takes neither.
#[test]
fn a_person_s_guard_sweeps_a_siege_unit_and_one_off_the_map() {
    for aboard in [false, true] {
        let mut s = sim();
        s.cities.nation[1].human = true;
        let foot = fighter(&mut s);
        let siege = {
            let mut t = s.tables.unit_types[foot].clone();
            t.combat.siege = true;
            s.add_unit_type(t)
        };
        let old = spawn(
            &mut s,
            1,
            if aboard { foot } else { siege },
            Pos::new(0x1000, 0x1000),
        );
        let w = spawn(&mut s, 1, foot, Pos::new(0x1100, 0x1000));
        let a = spawn(&mut s, 1, foot, Pos::new(0x1400, 0x1000));
        s.units[old].on_map = !aboard;
        let spot = |s: &Sim, u: usize| {
            s.units[u].orders.iter().find_map(|o| match o.body {
                Body::Guard(g) => Some((g.dx, g.dy)),
                _ => None,
            })
        };
        // A member: filtered, so it takes no guard at all.
        s.group_action_guard(&group_of(1, &[old, a]), w, QueuePos::New, true);
        assert_eq!(spot(&s, old), None, "a member");
        assert!(spot(&s, a).is_some());
        // Not a member and guarding already: swept.
        s.add_guard_order(old, w, 7, 9, QueuePos::New);
        s.group_action_guard(&group_of(1, &[a]), w, QueuePos::New, true);
        assert_ne!(spot(&s, old), Some((7, 9)), "swept and laid out again");
    }
}
