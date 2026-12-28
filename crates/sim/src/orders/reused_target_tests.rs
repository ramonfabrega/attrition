use super::*;
use crate::combat::Profile;
use crate::world::World;

/// **An attack whose target's number went to another object is cleared,
/// and `work` returns** (`Unit::work@0060d180:300`–`:340`, item 4662,
/// `docs/RECGAME.md` §14.4). The in-danger mark goes to the object now
/// holding the order's `(whom, ox)`; the target's `uid` against that
/// object's is a mismatch, so the current order keeps its `uid` with `ox`
/// and `whom` −1 and nothing is searched that frame. On the next, `fight`'s
/// `valid_target` refuses the cleared pair and the search takes the foe in
/// reach. Row 88's Trebuchet `1/61` on 2984, its Attack on `2/63` at uid 93
/// after another barge took the number: theirs prints `(−1, −1, 93)` on
/// 2985 and the new order on 2986.
///
/// Made to fail by dropping the uid test: ours searches on the first frame
/// and takes the near foe there.
#[test]
fn an_attack_on_a_reused_number_is_cleared_and_searches_a_frame_later() {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut Sim, who: Player, index: i16, p: Pos| {
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.kind = sim.tables.unit_types[ty].kind;
        sim.add_unit(u)
    };
    let c = 30 * 0x300 + 0x198;
    let me = put(&mut sim, 1, 1, Pos::new(c, c));
    let old = put(&mut sim, 0, 5, Pos::new(c, c + 6 * 0xc0));
    let near = put(&mut sim, 0, 6, Pos::new(c + 3 * 0xc0, c));
    sim.units[old].uid = 93;
    sim.add_attack_order(me, Obj::Unit(old), QueuePos::First, false, true);
    sim.units[old].health = 0;
    // The number goes to a newcomer far off, with its own uid.
    let fresh = put(&mut sim, 0, 5, Pos::new(c - 20 * 0xc0, c));
    sim.units[fresh].uid = 140;
    // Off the review's phase, `(frame + o) % 16 != 0`.
    let frame = 17 - i64::from(sim.units[me].index);
    sim.work(me, frame);
    let Some(Order {
        body: Body::Attack(a),
        ..
    }) = sim.current_order(me).cloned()
    else {
        panic!("the attack stands: {:?}", sim.units[me].orders);
    };
    assert_eq!(
        (a.target, a.cleared_uid),
        (None, Some(93)),
        "ox and whom are cleared and the uid is kept"
    );
    assert_eq!(sim.units[me].combat.target, None);
    assert!(
        sim.units[fresh].in_danger,
        "the object now holding the number is marked"
    );
    let target = sim
        .checksum_units()
        .ranges
        .into_iter()
        .find(|r| r.field == "order.target")
        .map(|r| r.bytes);
    assert_eq!(
        target,
        Some(vec![0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 93, 0])
    );
    sim.work(me, frame + 1);
    assert_eq!(
        sim.units[me].combat.target,
        Some(Obj::Unit(near)),
        "fight refused the cleared pair and searched"
    );
}

/// **The chase review asks the object now holding the attack's `(whom,
/// ox)`** (`Unit::check_target_path@005e22d0`, item 4732, `docs/RECGAME.md`
/// §12.3). A chase on a target that died is reviewed through the corpse's
/// arms — not active, on the map, out of reach from the walk — and re-aimed:
/// the move goes and `find_attack_pos` issues a new one. Once the number
/// has gone to a newcomer, the review reads the newcomer instead: a live
/// unit standing out of plain reach is a `return 0`, and the move stands
/// untouched. Row 83's Rifleman `2/114` on 3774, chasing the dead Light
/// Tank `1/38` after who=1's Albatross took the number on 3773: theirs
/// keeps its move to (11928, 27000), path and all.
///
/// Made to fail by reviewing the combat target (the corpse) again: the move
/// is replaced by one to a fresh spot.
#[test]
fn the_chase_review_asks_the_object_now_holding_the_number() {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut Sim, who: Player, index: i16, p: Pos| {
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.kind = sim.tables.unit_types[ty].kind;
        sim.add_unit(u)
    };
    let c = 30 * 0x300 + 0x198;
    let walk = Pos::new(c + 2 * 0xc0, c + 2 * 0xc0);
    let stage = |reused: bool| {
        let mut sim = sim.clone();
        let me = put(&mut sim, 1, 1, Pos::new(c, c));
        let old = put(&mut sim, 0, 5, Pos::new(c, c + 12 * 0xc0));
        sim.units[old].uid = 93;
        sim.add_attack_order(me, Obj::Unit(old), QueuePos::First, false, true);
        sim.add_move_order(me, walk, MoveKind::MoveTo, QueuePos::First, false);
        sim.units[old].health = 0;
        if reused {
            let fresh = put(&mut sim, 0, 5, Pos::new(c - 20 * 0xc0, c));
            sim.units[fresh].uid = 140;
        }
        assert!(
            matches!(sim.current_order(me).map(|o| &o.body), Some(Body::Move(_))),
            "a chase leg over the attack: {:?}",
            sim.units[me].orders
        );
        let changed = sim.check_target_path(me);
        let head = match sim.current_order(me).map(|o| &o.body) {
            Some(Body::Move(m)) => Some(m.dest),
            _ => None,
        };
        (changed, head, sim.units[me].orders.len())
    };
    // The corpse's arm 8: `repath`, then `find_attack_pos` — here it finds
    // no spot, which is `return 1` with the legs gone.
    let (changed, head, _) = stage(false);
    assert!(changed, "the corpse's review re-aims");
    assert_ne!(head, Some(walk), "the leg to {walk:?} is gone");
    assert_eq!(
        stage(true),
        (false, Some(walk), 2),
        "the newcomer out of reach: the review returns 0 and the leg stands"
    );
}

/// **The frame the uid test returns on keeps the collision cooldown, the
/// idle count and the stealth blow** (`Unit::work@0060d180:344`, the return,
/// above `:377`–`:386`; item 4802, `docs/RECGAME.md` §14.3). Row 48's Light
/// Horse `1/55` (209, `HORSE`, land) on run1848's 9846: `safe` counts 3, 2,
/// 1 over 9843..9845, its Attack's target `2/183` (uid 400) is gone on 9846,
/// and theirs prints `safe` 1 with `(−1, −1, 400)`. On the next frame, with
/// the pair cleared, the count runs again.
///
/// Made to fail by counting down ahead of the uid test: `safe` reads 1.
#[test]
fn the_frame_a_reused_number_is_cleared_keeps_the_cooldown_and_idle() {
    let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
    sim.leaders.at_war[0][1] = true;
    sim.leaders.at_war[1][0] = true;
    let ty = sim.add_unit_type(crate::UnitType {
        hits: 100,
        combat: Profile {
            attack: 15,
            max_range: 4,
            uber_size: 1,
            ..Profile::default()
        },
        ..crate::UnitType::default()
    });
    let put = |sim: &mut Sim, who: Player, index: i16, p: Pos| {
        let mut u = crate::Unit::new(who, index, p, 100);
        u.ty = Some(ty);
        u.on_map = true;
        u.kind = sim.tables.unit_types[ty].kind;
        sim.add_unit(u)
    };
    let c = 30 * 0x300 + 0x198;
    let me = put(&mut sim, 1, 1, Pos::new(c, c));
    let old = put(&mut sim, 0, 5, Pos::new(c, c + 6 * 0xc0));
    sim.units[old].uid = 400;
    sim.add_attack_order(me, Obj::Unit(old), QueuePos::First, false, true);
    sim.units[old].health = 0;
    let fresh = put(&mut sim, 0, 5, Pos::new(c - 20 * 0xc0, c));
    sim.units[fresh].uid = 449;
    sim.units[me].safe = 2;
    sim.units[me].idle = 7;
    let frame = 17 - i64::from(sim.units[me].index);
    sim.work(me, frame);
    assert_eq!(
        sim.current_order(me)
            .map(|o| &o.body)
            .and_then(|b| match b {
                Body::Attack(a) => Some((a.target, a.cleared_uid)),
                _ => None,
            }),
        Some((None, Some(400))),
        "the uid test cleared the pair and returned"
    );
    assert_eq!(
        (sim.units[me].safe, sim.units[me].idle),
        (2, 7),
        "nothing below the return ran"
    );
    sim.work(me, frame + 1);
    assert_eq!(sim.units[me].safe, 1, "and the next frame counts down");
    assert_eq!(sim.units[me].idle, 0, "and zeroes idle under an order");
}

/// **A guard whose escorted unit's number went to another object loses its
/// head and itself, and `work` returns** (`Unit::work@0060d180:341`–`:352`,
/// `LAB_0060d948`, item 5075, `docs/ORDERS.md` §22.5): the guard
/// `is_targeted` and not `is_attack`, so the mismatch is not the attack's
/// current-order test — `repath` pops the `ATTACK_TO` above it and
/// `kill_current_order(0)` pops the guard. While the dead unit still holds
/// the number its own `uid` matches and nothing fires. Row 81's army 2 on
/// run2059: `[ATTACK_TO, GUARD 1/18]` at uid 721, the Cannon gone on 22976,
/// a new Cannon at `o` 18 on 23013, and theirs' list empty on 23014.
///
/// Made to fail by dropping the guard's arm: both orders stand.
#[test]
fn a_guard_on_a_reused_number_drops_its_attack_to_and_itself() {
    use crate::orders::MoveKind;
    for reused in [false, true] {
        let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
        let ty = sim.add_unit_type(crate::UnitType {
            hits: 100,
            ..crate::UnitType::default()
        });
        let put = |sim: &mut Sim, who: Player, index: i16, p: Pos| {
            let mut u = crate::Unit::new(who, index, p, 100);
            u.ty = Some(ty);
            u.on_map = true;
            u.kind = sim.tables.unit_types[ty].kind;
            sim.add_unit(u)
        };
        let c = 30 * 0x300 + 0x198;
        let me = put(&mut sim, 1, 78, Pos::new(c, c));
        let cannon = put(&mut sim, 1, 18, Pos::new(c + 8 * 0xc0, c));
        sim.units[cannon].uid = 721;
        sim.add_guard_order(me, cannon, -1, -1, QueuePos::New);
        sim.add_move_order(
            me,
            Pos::new(c, c + 12 * 0xc0),
            MoveKind::AttackTo,
            QueuePos::First,
            false,
        );
        let kinds =
            |sim: &Sim| -> Vec<u8> { sim.units[me].orders.iter().map(|o| o.index()).collect() };
        assert_eq!(kinds(&sim), vec![index::ATTACK_TO, index::GUARD]);
        sim.units[cannon].health = 0;
        if reused {
            let fresh = put(&mut sim, 1, 18, Pos::new(c - 20 * 0xc0, c));
            sim.units[fresh].uid = 815;
        }
        // Off the review's phase, `(frame + o) % 16 != 0`.
        let frame = 17 - i64::from(sim.units[me].index);
        sim.work(me, frame);
        if reused {
            assert_eq!(kinds(&sim), Vec::<u8>::new(), "both orders are gone");
        } else {
            assert_eq!(
                kinds(&sim).last().copied(),
                Some(index::GUARD),
                "the dead holder's own uid matches: the guard stands"
            );
        }
    }
}

/// **A follow and a targeted cast on a reused number take the guard's arm**
/// (`Unit::work@0060d180:318`–`:352`, `LAB_0060d948`; item 5088, 5062's
/// B 3.1 and 3.4, `docs/ORDERS.md` §22.5). Read off the PE: `FollowOrder`'s
/// and `CastOrder`'s `UnitOrder` vtables answer `is_targeted` (`+0x20`) 1
/// and `is_attack` (`+0x18`) 0, and neither is the strafe's type, so on the
/// uid mismatch `repath` pops the `ATTACK_TO` above the action and
/// `kill_current_order(0)` pops the action itself, and `work` returns. While
/// the dead object still holds the number its own `uid` matches and both
/// stand.
///
/// Made to fail by dropping the `Follow` or the `Cast` arm of the test:
/// that action and the move over it stand.
#[test]
fn a_follow_or_a_cast_on_a_reused_number_drops_its_attack_to_and_itself() {
    use crate::orders::{CastOrder, MoveKind};
    for cast in [false, true] {
        for reused in [false, true] {
            let mut sim = Sim::new(crate::core::tuning::Tuning::RON, World::new(60, 60), 2);
            let ty = sim.add_unit_type(crate::UnitType {
                hits: 100,
                ..crate::UnitType::default()
            });
            let put = |sim: &mut Sim, who: Player, index: i16, p: Pos| {
                let mut u = crate::Unit::new(who, index, p, 100);
                u.ty = Some(ty);
                u.on_map = true;
                u.kind = sim.tables.unit_types[ty].kind;
                sim.add_unit(u)
            };
            let c = 30 * 0x300 + 0x198;
            let me = put(&mut sim, 1, 78, Pos::new(c, c));
            let them = put(&mut sim, 0, 18, Pos::new(c + 8 * 0xc0, c));
            sim.units[them].uid = 721;
            let action = if cast {
                let at = sim.units[them].pos;
                sim.enqueue(
                    me,
                    Order {
                        flags: 0,
                        body: Body::Cast(CastOrder {
                            spell: 0x100,
                            paid: false,
                            target: Some(Obj::Unit(them)),
                            at,
                        }),
                    },
                    QueuePos::New,
                );
                index::CAST_SPELL
            } else {
                sim.add_follow_order(me, them, QueuePos::New);
                index::FOLLOW
            };
            sim.add_move_order(
                me,
                Pos::new(c, c + 12 * 0xc0),
                MoveKind::AttackTo,
                QueuePos::First,
                false,
            );
            let kinds =
                |sim: &Sim| -> Vec<u8> { sim.units[me].orders.iter().map(|o| o.index()).collect() };
            assert_eq!(kinds(&sim), vec![index::ATTACK_TO, action]);
            sim.units[them].health = 0;
            if reused {
                let fresh = put(&mut sim, 0, 18, Pos::new(c - 20 * 0xc0, c));
                sim.units[fresh].uid = 815;
            }
            // Off the review's phase, `(frame + o) % 16 != 0`.
            let frame = 17 - i64::from(sim.units[me].index);
            sim.work(me, frame);
            if reused {
                assert_eq!(
                    kinds(&sim),
                    Vec::<u8>::new(),
                    "cast {cast}: both orders are gone"
                );
            } else {
                assert_eq!(
                    kinds(&sim).last().copied(),
                    Some(action),
                    "cast {cast}: the dead holder's own uid matches: the action stands"
                );
            }
        }
    }
}

/// **A cast's target is asked the slot's bit on its path check** (item
/// 5454, `docs/RECGAME.md` §201; the ledger's A-13):
/// `Unit::check_target_path@005e22d0:54`–`:55` kills the cast's order on
/// `(obj + 8 & 1) == 0` ahead of `SpellTypeData::is_valid_target`, and
/// `:65`–`:69` asks the target's vslot `+8` before the moving-target
/// repath. A target open past its hits passes both: the order stands and
/// nothing is repathed. A closed target's order is killed.
///
/// Made to fail with `Unit::alive` back on `health > 0`.
#[test]
fn a_cast_on_a_target_open_past_its_hits_keeps_its_order_through_the_path_check() {
    use crate::orders::attack::{CheckTargetView, SimCheckTarget, check_target_path_steps};
    let review = |open: bool| {
        let mut s = crate::orders::action_copy_tests::stage();
        // An untargeted craft: `is_valid_target` answers yes, so the
        // slot's bit is the whole test.
        s.sim.orders.spells = vec![crate::orders::SpellType::default()];
        s.sim.units[s.a].health = -3;
        s.sim.units[s.a].open_past_hits = open;
        let mut v = SimCheckTarget {
            s: &mut s.sim,
            u: s.me,
            ty: 0xe,
            target: Some(Obj::Unit(s.a)),
            spell: crate::orders::spell::FIRST,
        };
        assert_eq!(v.cast_target_valid(), open, "the cast's target test");
        assert_eq!(v.target_is_unit(), open, "the target's vslot +8");
        check_target_path_steps(&mut v)
    };
    assert!(!review(true), "open past its hits: the order stands");
    assert!(review(false), "a closed target's order is killed");
}
