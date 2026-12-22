//! The Carrier's arms no game on disk reaches (item 5515): two planes at once,
//! a landing, and a Carrier gone under its planes' patrols. The one-plane
//! launch is run1066's (`rondata::diff::coverage_pair`).

use super::*;
use crate::orders::{Body, QueuePos};
use crate::territory::attrition::{Domain, UnitKind};
use crate::{Unit, UnitType};

const CARRIER: crate::tech::TypeId = 0x15f;
const FIGHTERBOMBER: crate::tech::TypeId = 0x134;
/// 120°, the one facing the deck node is backed at.
const FACING: Angle = Angle(0x5555_5555);

fn put(s: &mut Sim, line: crate::tech::TypeId, domain: Domain, at: Pos) -> usize {
    let kind = UnitKind {
        domain,
        ..UnitKind::default()
    };
    let ty = s.add_unit_type(UnitType {
        hits: 100,
        moves: 75,
        mana: 450,
        kind,
        combat: crate::combat::Profile {
            uber_size: 1,
            domain,
            ..Default::default()
        },
        ..UnitType::default()
    });
    s.tables.unit_types[ty].tree = Some(line);
    let index = i16::try_from(s.units.len()).unwrap();
    let mut u = Unit::new(0, index, at, 100);
    u.ty = Some(ty);
    u.on_map = true;
    let u = s.add_unit(u);
    s.units[u].kind = kind;
    s.units[u].movement.speed = 75;
    s.init_guys(u, Some(ty));
    u
}

/// A Carrier at (6000, 6000) facing 120°, with `n` Fighter-Bombers aboard and
/// the install's two launches on its piece.
fn deck(n: usize) -> (Sim, usize, Vec<usize>) {
    let mut s = Sim::new(
        crate::core::tuning::Tuning::RON,
        crate::world::World::new(128, 128),
        2,
    );
    let c = put(&mut s, CARRIER, Domain::Sea, Pos::new(6000, 6000));
    s.units[c].movement.heading = FACING;
    s.units[c].movement.facing = FACING;
    s.units[c].guys[0].gpiece = 301;
    let slots = [(LAUNCH_ONE, 50), (LAUNCH_ONE + 1, 60)];
    s.roster
        .art
        .insert_piece_lengths(301, slots.into_iter().collect());
    // The Carrier's rows in `unit_graphics.xml`, in the file's order.
    let rows = [
        (LAUNCH_ONE, vec![(30, 1, 0)]),
        (LAUNCH_ONE + 1, vec![(39, 0, 330), (30, 1, 0)]),
    ];
    s.roster
        .art
        .plane_releases
        .insert(301, rows.into_iter().collect());
    let planes = (0..n)
        .map(|_| {
            let p = put(&mut s, FIGHTERBOMBER, Domain::Air, Pos::new(6000, 6000));
            s.board(p, c);
            p
        })
        .collect();
    (s, c, planes)
}

/// One frame of the figure's clock, then its events.
fn step(s: &mut Sim, c: usize) {
    let g = &mut s.units[c].guys[0];
    g.last_time = g.cur_time as i32;
    g.cur_time += 1;
    s.deck_events(c);
}

#[test]
fn one_plane_leaves_on_the_thirtieth_frame_and_the_clock_ends_after_the_animation() {
    let (mut s, c, p) = deck(1);
    s.add_air_patrol_order(p[0], Pos::new(9000, 9000), Some(Obj::Unit(c)), true);
    for k in 1..=16 {
        s.do_launch_deck(c);
        assert_eq!(s.units[c].launching.len(), usize::from(k == 16), "call {k}");
    }
    assert_eq!(s.units[c].launch_frames, 0);
    for k in 1..=29u32 {
        step(&mut s, c);
        assert_eq!(s.units[c].combat.trench_angle.0 as u32, ONE_PLANE | k);
        assert_eq!(s.host_of(p[0]), Some(Obj::Unit(c)), "aboard on {k}");
    }
    step(&mut s, c);
    assert_eq!(s.host_of(p[0]), None, "out on 30");
    assert_eq!(s.units[p[0]].pos, Pos::new(6256, 6158), "run1066's vector");
    assert_eq!(s.units[p[0]].airframe.z - s.units[c].airframe.z, 135);
    assert!(s.units[c].launching.is_empty());
    assert_eq!(s.home_base(p[0]), Some(Obj::Unit(c)), "homed in the air");
    assert_eq!(s.num_aircraft_here(c), 1);
    for _ in 31..=50 {
        step(&mut s, c);
        assert_ne!(s.units[c].combat.trench_angle.0, 0);
    }
    step(&mut s, c);
    assert_eq!(s.units[c].combat.trench_angle.0, 0, "past the animation");
}

#[test]
fn two_planes_leave_on_the_two_launch_s_own_events() {
    let (mut s, c, p) = deck(2);
    for &u in &p {
        s.add_air_patrol_order(u, Pos::new(9000, 9000), Some(Obj::Unit(c)), true);
    }
    for _ in 0..16 {
        s.do_launch_deck(c);
    }
    assert_eq!(*s.units[c].launching, p[..], "both on one call");
    let mut out = Vec::new();
    for k in 1..=60 {
        step(&mut s, c);
        out.push((k, p.iter().filter(|&&u| s.host_of(u).is_none()).count()));
        if k == 1 {
            assert_eq!(s.units[c].combat.trench_angle.0 as u32, RUNNING | 1);
        }
    }
    let first = |n| out.iter().find(|r| r.1 == n).map(|r| r.0);
    assert_eq!((first(1), first(2)), (Some(30), Some(39)));
}

#[test]
fn an_order_without_the_action_bit_goes_up_only_under_the_carrier_s_repeat() {
    for repeat in [true, false] {
        let (mut s, c, p) = deck(1);
        // `Unit::init` sets a Carrier's bit; the toggle clears it.
        s.units[c].repeat_toggled = s.unit_repeats_air(c) != repeat;
        s.add_air_patrol_order(p[0], Pos::new(9000, 9000), Some(Obj::Unit(c)), false);
        for _ in 0..16 {
            s.do_launch_deck(c);
        }
        assert_eq!(s.units[c].launching.len(), usize::from(repeat));
        assert_eq!(s.units[p[0]].orders.len(), usize::from(repeat));
    }
}

#[test]
fn a_patrol_off_a_carrier_is_relative_until_the_carrier_goes() {
    let (mut s, c, p) = deck(1);
    let at = |s: &Sim| match s.units[p[0]].orders.front().map(|o| o.body) {
        Some(Body::AirPatrol(q)) => q.points[0],
        other => panic!("{other:?}"),
    };
    s.add_air_patrol_order(p[0], Pos::new(9000, 9100), Some(Obj::Unit(c)), true);
    assert_eq!(at(&s), Pos::new(3000, 3100));
    let Some(Body::AirPatrol(q)) = s.units[p[0]].orders.front().map(|o| o.body) else {
        unreachable!()
    };
    assert_eq!(s.patrol_last(p[0], &q), Pos::new(9000, 9100));
    s.close_carrier(c);
    assert_eq!(at(&s), Pos::new(9000, 9100), "its own point given back");
}

#[test]
fn a_fighter_bomber_lands_on_a_carrier_and_on_no_airbase() {
    let (mut s, c, p) = deck(1);
    let ty = s.add_build_type(crate::cities::build::BuildType {
        ident: crate::cities::build::Ident::Airbase,
        flags: crate::cities::build::flags::TRAINS,
        ..Default::default()
    });
    let base = s.add_building(0, Pos::new(3072, 3072), 0);
    s.buildings[base].ty = Some(ty);
    s.buildings[base].started = true;
    s.buildings[base].active = true;
    let far = put(&mut s, FIGHTERBOMBER, Domain::Air, Pos::new(5990, 6000));
    assert!(!s.base_can_carry(base, far), "can_carry's is(0x134)");
    assert!(s.carrier_can_carry(c, far));
    // Homed nowhere, a flight home finds the Carrier and lands on it.
    s.add_strafe_order(far, None, None, true, QueuePos::New, true);
    s.plane_air_physics(far, None, 1);
    assert_eq!(s.host_of(far), Some(Obj::Unit(c)));
    // A full deck takes no other, and keeps the plane already homed there.
    let limit = s.tables.tuning.max_aircraft_per_carrier;
    s.units[c].num_queued = limit as i16;
    let late = put(&mut s, FIGHTERBOMBER, Domain::Air, Pos::new(5990, 6000));
    assert!(!s.carrier_can_carry(c, late));
    assert!(s.carrier_can_carry(c, p[0]));
}
