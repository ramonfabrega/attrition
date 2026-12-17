use super::*;
use crate::ai::ai_load::role;
use crate::world::World;
use crate::{Unit, UnitType};

/// **A leader whose step buys a wait drops its group order** (item 5295,
/// `docs/RECGAME.md` §158): `Unit::do_move@005f7b30`'s retry branch answers
/// 0 (`5f82d4`, `xor eax, eax`), so `do_group_move@005e79a0` takes its
/// gave-up arm: no `leader_report`, and the leader's `GROUP_ATTACK_TO`
/// degrades to a plain `ATTACK_TO` (`5e7c50`). Row 61's group 398, led by
/// `6/179` (TypeIndex 229 `ELITEKNIGHT`, land) with `retry` 5 on 8,408: theirs `ATTACK_TO`,
/// its `orig` the order's own point, the record's `speed` 25 unreported.
///
/// Made to fail first: with the branch answering `Did::Something`, the
/// leader keeps `GROUP_ATTACK_TO` and reports its speed.
#[test]
fn a_leader_whose_step_waits_on_its_retry_drops_the_group_order() {
    let mut s = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    s.cities.nation[1].human = false;
    let mut t = UnitType {
        hits: 100,
        ..UnitType::default()
    };
    t.cols.role |= role::ROLE_MILITARY;
    let ty = s.add_unit_type(t);
    let put = |s: &mut Sim, p: Pos| {
        let index = i16::try_from(s.units.len()).unwrap();
        let mut u = Unit::new(1, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.movement.speed = 25;
        s.add_unit(u)
    };
    let a = put(&mut s, Pos::new(0x1000, 0x1000));
    let b = put(&mut s, Pos::new(0x1100, 0x1000));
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
        MoveKind::AttackTo,
        true,
    );
    let Some(Order {
        body: Body::Move(mo),
        ..
    }) = s.current_order(a).copied()
    else {
        panic!("the member holds no move");
    };
    let leader = mo.group.expect("a grouped move").leader;
    assert_eq!(s.order_type(leader), index::GROUP_ATTACK_TO);

    // The leader's step bought a wait, as `6/179`'s did.
    let Some(Order {
        body: Body::Move(mut mo),
        flags,
    }) = s.current_order(leader).copied()
    else {
        panic!("the leader holds no move");
    };
    mo.retry = 5;
    s.store_move(leader, mo, flags);
    let frame = s.frame;
    s.do_group_move(leader, frame);

    assert_eq!(
        s.order_type(leader),
        index::ATTACK_TO,
        "the waiting leader's group order degrades to a plain one"
    );
    let Some(Order {
        body: Body::Move(after),
        ..
    }) = s.current_order(leader).copied()
    else {
        panic!("the leader's move is gone");
    };
    assert_eq!(after.retry, 4, "the wait still counts down");
    assert!(after.group.is_none(), "and the group record is dropped");
}
