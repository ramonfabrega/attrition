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
    // Asked again past the wait, a listed plane zeroes the clock and is listed
    // once (run1066's 848).
    for _ in 0..16 {
        s.do_launch_deck(c);
    }
    assert_eq!(s.units[c].launch_frames, 0);
    assert_eq!(*s.units[c].launching, p[..]);
    s.units[c].airframe.z = 4;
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
    s.units[c].closed_with_hits = true;
    assert_eq!(s.home_base(p[0]), None, "a Carrier gone is no home");
    s.units[c].closed_with_hits = false;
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
    for &u in &p {
        s.units[u].airframe.pitch = Single::from_i32(3);
        s.units[u].airframe.z = 7;
    }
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
    // Each turned to its event's angle, 0 and 330, plus the Carrier's own.
    let turned = |d| {
        Angle(
            crate::movement::degrees_to_angle(d)
                .0
                .wrapping_add(FACING.0),
        )
    };
    for (&u, d) in p.iter().zip([0, 330]) {
        assert_eq!(s.units[u].movement.heading, turned(d), "{d}");
        let af = &s.units[u].airframe;
        assert_eq!(af.last_z, 7, "the height it had aboard");
        assert_eq!(
            (af.last_pitch, af.pitch),
            (Single::from_i32(3), Single::ZERO)
        );
    }
}

#[test]
fn a_plane_gone_from_the_list_spends_its_event_and_a_refuelling_one_waits() {
    let (mut s, c, p) = deck(2);
    for &u in &p {
        s.add_air_patrol_order(u, Pos::new(9000, 9000), Some(Obj::Unit(c)), true);
    }
    s.units[p[1]].mana_burn = 1;
    for _ in 0..16 {
        s.do_launch_deck(c);
    }
    assert_eq!(
        *s.units[c].launching,
        p[..1],
        "the refuelling one passed over"
    );
    assert_eq!(s.units[p[1]].orders.len(), 1, "its order kept");
    s.units[p[0]].closed_with_hits = true;
    for _ in 1..=30 {
        step(&mut s, c);
    }
    assert!(s.units[c].launching.is_empty(), "the event took it off");
    assert_eq!(s.host_of(p[0]), Some(Obj::Unit(c)), "and put nothing out");
}

#[test]
fn a_carrier_aboard_another_ship_launches_nothing() {
    let (mut s, c, p) = deck(1);
    s.add_air_patrol_order(p[0], Pos::new(9000, 9000), Some(Obj::Unit(c)), true);
    s.units[c].inside_unit = Some(p[0]);
    for _ in 0..16 {
        s.do_launch_deck(c);
    }
    assert_eq!(s.units[c].launch_frames, 0, "no clock");
    assert!(s.units[c].launching.is_empty());
}

#[test]
fn a_carrier_gone_touches_no_other_carrier_s_patrol() {
    let (mut s, c, p) = deck(2);
    let other = put(&mut s, CARRIER, Domain::Sea, Pos::new(2000, 2000));
    s.add_air_patrol_order(p[0], Pos::new(9000, 9100), Some(Obj::Unit(other)), true);
    s.add_air_patrol_order(p[1], Pos::new(9000, 9100), Some(Obj::Unit(c)), true);
    s.units[p[1]].owner = 1;
    let points = |s: &Sim| {
        [0, 1].map(|k| match s.units[p[k]].orders.front().map(|o| &o.body) {
            Some(Body::AirPatrol(q)) => q.points[0],
            other => panic!("{other:?}"),
        })
    };
    let before = points(&s);
    s.close_carrier(c);
    assert_eq!(points(&s), before, "another's home, another's plane");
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
        // The bit gone, the listed plane's order dies and it is off the list.
        if repeat {
            s.units[c].repeat_toggled = !s.units[c].repeat_toggled;
            for _ in 0..16 {
                s.do_launch_deck(c);
            }
            assert!(s.units[c].launching.is_empty());
            assert!(s.units[p[0]].orders.is_empty());
        }
    }
}

#[test]
fn a_patrol_off_a_carrier_is_relative_until_the_carrier_goes() {
    let (mut s, c, p) = deck(1);
    let at = |s: &Sim| match s.units[p[0]].orders.front().map(|o| o.body.clone()) {
        Some(Body::AirPatrol(q)) => q.points[0],
        other => panic!("{other:?}"),
    };
    s.add_air_patrol_order(p[0], Pos::new(9000, 9100), Some(Obj::Unit(c)), true);
    assert_eq!(at(&s), Pos::new(3000, 3100));
    let Some(Body::AirPatrol(q)) = s.units[p[0]].orders.front().map(|o| o.body.clone()) else {
        unreachable!()
    };
    assert_eq!(s.patrol_last(p[0], &q), Pos::new(9000, 9100));
    // Clamped into the world while the home is open, and raw once it is not.
    let mut far = q.clone();
    far.points[0] = Pos::new(200_000, 3100);
    let edge = s.restrict_pos(Pos::new(206_000, 9100));
    assert_ne!(edge, Pos::new(206_000, 9100));
    assert_eq!(s.patrol_last(p[0], &far), edge);
    s.units[c].closed_with_hits = true;
    assert_eq!(s.patrol_last(p[0], &q), Pos::new(3000, 3100));
    s.units[c].closed_with_hits = false;
    s.close_carrier(c);
    assert_eq!(at(&s), Pos::new(9000, 9100), "its own point given back");
}

/// **A Carrier is a number to its planes too** (item 5743, `docs/RECGAME.md`
/// §290; read, not run): one sunk with a plane out, and the next Carrier born
/// on its number is the home of the plane's patrol, its points and its close.
#[test]
fn a_carrier_born_on_a_sunk_one_s_number_holds_its_planes() {
    let (mut s, old, _) = deck(0);
    let p = [put(
        &mut s,
        FIGHTERBOMBER,
        Domain::Air,
        Pos::new(5990, 6000),
    )];
    s.add_air_patrol_order(p[0], Pos::new(9000, 9100), Some(Obj::Unit(old)), true);
    let first = |s: &Sim| match s.units[p[0]].orders.front().map(|o| o.body.clone()) {
        Some(Body::AirPatrol(q)) => q,
        other => panic!("{other:?}"),
    };
    let q = first(&s);
    assert_eq!(q.points[0], Pos::new(3000, 3100), "relative to its home");
    s.units[old].closed_with_hits = true;
    assert_eq!(s.home_base(p[0]), None, "sunk");
    let new = put(&mut s, CARRIER, Domain::Sea, Pos::new(2000, 2000));
    s.units[new].index = s.units[old].index;
    assert_eq!(s.home_base(p[0]), Some(Obj::Unit(new)));
    assert_eq!(s.num_aircraft_here(new), 1);
    assert_eq!(s.patrol_last(p[0], &q), Pos::new(5000, 5100));
    // A patrol laid on the old home's pair is relative to the new one.
    s.add_air_patrol_order(p[0], Pos::new(9000, 9100), Some(Obj::Unit(old)), true);
    assert_eq!(first(&s).points[0], Pos::new(7000, 7100));
    // So is a point added behind it.
    let mut g = crate::groups::group::Group::stack(0);
    g.list.push(p[0]);
    s.group_action_air_patrol(&g, Pos::new(9000, 9400), QueuePos::Last);
    assert_eq!(first(&s).points[1], Pos::new(7000, 7400));
    s.close_carrier(new);
    assert_eq!(first(&s).points[0], Pos::new(9000, 9100), "given back");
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

#[test]
fn an_idle_deck_s_clock_stands_at_the_wait() {
    let (mut s, c, _) = deck(1);
    for _ in 0..20 {
        s.do_launch_deck(c);
    }
    let wait = crate::air::FRAMES_BETWEEN_LAUNCHES;
    assert_eq!(s.units[c].launch_frames, wait, "no order, no plane");
    assert!(s.units[c].launching.is_empty());
}

#[test]
fn a_wrap_of_the_figure_s_clock_on_the_event_s_frame_fires_nothing() {
    let (mut s, c, p) = deck(1);
    s.units[c].launching.push(p[0]);
    for k in 1..=50 {
        if k == 30 {
            let g = &mut s.units[c].guys[0];
            g.last_time = g.cur_time as i32;
            g.cur_time = 0;
            s.deck_events(c);
        } else {
            step(&mut s, c);
        }
    }
    assert_eq!(s.host_of(p[0]), Some(Obj::Unit(c)), "the event was passed");
    assert_eq!(
        *s.units[c].launching,
        p[..],
        "and it waits for the next run"
    );
}

#[test]
fn an_entrenched_unit_s_angle_is_no_deck_clock() {
    let (mut s, _, _) = deck(0);
    let man = put(&mut s, 0x32, Domain::Land, Pos::new(3000, 3000));
    s.units[man].combat.trench_angle = Angle(0x4000_0123);
    s.deck_events(man);
    assert_eq!(s.units[man].combat.trench_angle, Angle(0x4000_0123));
}

#[test]
fn a_strike_whose_target_dies_is_dropped_before_it_is_listed_and_not_after() {
    for listed in [false, true] {
        let (mut s, c, p) = deck(1);
        let foe = put(&mut s, 0x32, Domain::Land, Pos::new(9000, 9000));
        s.units[foe].owner = 1;
        let (foe_o, home) = (Some(Obj::Unit(foe)), Some(Obj::Unit(c)));
        s.add_strafe_order(p[0], foe_o, home, true, QueuePos::New, true);
        if listed {
            s.units[c].launching.push(p[0]);
        }
        // A strike with a point left flies to it; this one has none.
        if let Some(Body::Strafe(q)) = s.units[p[0]].orders.front_mut().map(|o| &mut o.body) {
            q.at = None;
        }
        s.units[foe].health = 0;
        for _ in 0..16 {
            s.do_launch_deck(c);
        }
        assert_eq!(s.units[p[0]].orders.len(), usize::from(listed));
        assert_eq!(s.units[c].launching.len(), usize::from(listed));
    }
}

#[test]
fn a_plane_put_out_sees_from_the_deck_s_node() {
    let (mut s, c, p) = deck(1);
    assert!(s.world.set_fog(vec![0; 256 * 256]));
    s.units[p[0]].mylos = 6;
    s.units[c].launching.push(p[0]);
    // The node just over a half-cell's border from the spot the plane comes
    // out on: inside one half-cell the move lights nothing.
    s.set_new_location(c, Pos::new(5896, 6000), true);
    let node = Pos::new(6152, 6158);
    let far = Pos::new(node.x + 2 * crate::vision::UNITS_PER_FOG, node.y);
    assert!(!s.world_sees(far, 0));
    for _ in 1..=30 {
        step(&mut s, c);
    }
    assert_eq!(s.units[p[0]].pos, node);
    assert!(s.world_sees(far, 0), "its disc is round the node");
}

/// **A Carrier's recall** (item 5586, `Group::action_recall@006fa7e0:87`–`:215`,
/// `OPTION_CARRIER_RECALL`): the leader is no plane, so the group's `form`
/// becomes −1, a plane out on a patrol from the Carrier takes one strafe home
/// to it, and a plane aboard loses its orders and its place in `launching`. A
/// plane of another Carrier keeps its patrol.
#[test]
fn a_carrier_s_recall_calls_its_own_planes_home() {
    let (mut s, c, p) = deck(3);
    let other = put(&mut s, CARRIER, Domain::Sea, Pos::new(12000, 6000));
    let far = put(&mut s, FIGHTERBOMBER, Domain::Air, Pos::new(9000, 6000));
    let to = Pos::new(9000, 9000);
    s.rider_come_out(p[0], c, FACING);
    for (u, home) in [(p[0], c), (p[1], c), (far, other)] {
        s.add_air_patrol_order(u, to, Some(Obj::Unit(home)), true);
    }
    s.units[c].launching.push(p[1]);
    let mut g = crate::groups::group::Group::stack(0);
    s.group_add(&mut g, c);
    assert!(s.push_group(&mut g, true));
    s.gstate_mut(&g).expect("seated").form = 0;
    s.group_action_recall(&g);
    assert_eq!(s.gstate_mut(&g).expect("seated").form, -1);
    let a = s.current_air(p[0]).expect("a strafe home");
    assert_eq!((a.home, a.returning), (Some(Obj::Unit(c)), true));
    assert!(matches!(s.units[p[0]].orders[0].body, Body::Strafe(f) if f.target.is_none()));
    assert_eq!(s.units[p[0]].orders.len(), 1);
    assert!(s.units[p[1]].orders.is_empty(), "aboard: cleared");
    assert!(s.units[c].launching.is_empty());
    assert!(matches!(s.units[far].orders[0].body, Body::AirPatrol(_)));
}
