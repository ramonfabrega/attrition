//! **The attack copy against the action order's record** (item 5084):
//! where the original reads the action's own target and mandatory byte
//! (`UnitOrder` vslot `+0x3c`/`+0x50`/`+0xb4`/`+0xcc`), this crate read
//! `combat.target`/`combat.mandatory`, a copy that `add_attack_order`
//! rewrites for a `QUEUE_LAST` append behind the head and a front kill
//! clears. Each test stages the order list that parts the two: the head
//! attack on one target with a second, mandatory, appended behind it
//! (the copy names the second), or a head attack whose pair is cleared
//! (`ox` −1) with an attack appended after (the copy names the appended).

use super::*;
use crate::combat::Profile;
use crate::world::World;

pub(crate) struct Stage {
    pub sim: Sim,
    pub me: usize,
    /// The action's target, `0/5`.
    pub a: usize,
    /// The appended target, `0/6`, far off.
    pub b: usize,
}

pub(crate) const C: i32 = 30 * 0x300 + 0x198;

/// Who 1's `1/1` at the map's middle, who 0's `0/5` six tiles south and
/// `0/6` twenty tiles west; the two at war. No orders.
pub(crate) fn stage() -> Stage {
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
    let me = put(&mut sim, 1, 1, Pos::new(C, C));
    let a = put(&mut sim, 0, 5, Pos::new(C, C + 6 * 0xc0));
    let b = put(&mut sim, 0, 6, Pos::new(C - 20 * 0xc0, C));
    sim.units[a].uid = 93;
    sim.units[b].uid = 94;
    Stage { sim, me, a, b }
}

/// `[ATTACK a (action, not mandatory), ATTACK b (QUEUE_LAST, mandatory)]`:
/// the action is `a`'s, the copy `b`'s.
pub(crate) fn appended(s: &mut Stage) {
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.a), QueuePos::First, false, true);
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.b), QueuePos::Last, true, false);
    assert_eq!(s.sim.units[s.me].combat.target, Some(Obj::Unit(s.b)));
    assert!(s.sim.units[s.me].combat.mandatory);
    assert_eq!(
        s.sim.action_attack_target(s.me),
        Some((Some(Obj::Unit(s.a)), false))
    );
}

/// The head attack on `a` with its pair cleared (`Unit::work`'s uid arm,
/// `ox`/`whom` −1), then `ATTACK b` appended `QUEUE_LAST`: the action has
/// no target, the copy names `b`.
pub(crate) fn cleared(s: &mut Stage) {
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.a), QueuePos::First, false, true);
    if let Body::Attack(o) = &mut s.sim.units[s.me].orders[0].body {
        o.target = None;
        o.cleared_uid = Some(93);
    }
    s.sim.units[s.me].combat.target = None;
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.b), QueuePos::Last, false, false);
    assert_eq!(s.sim.units[s.me].combat.target, Some(Obj::Unit(s.b)));
    assert_eq!(s.sim.action_attack_pair(s.me), None);
}

/// **`Unit::work@0060d180:296`–`:313` marks nobody on a cleared pair**:
/// `set_in_danger` runs only when `ox` and `whom` are both non-negative.
/// Made to fail first: with the copy as the fallback, `b` is marked.
#[test]
fn work_marks_no_one_in_danger_on_a_cleared_pair() {
    let mut s = stage();
    cleared(&mut s);
    // Off the review's phase, `(frame + o) % 16 != 0`.
    let frame = 17 - i64::from(s.sim.units[s.me].index);
    s.sim.work(s.me, frame);
    assert!(
        !s.sim.units[s.b].in_danger,
        "the copy's target is not marked"
    );
    assert!(!s.sim.units[s.me].in_danger, "nor the attacker");
    // And the pair standing marks both.
    let mut s = stage();
    appended(&mut s);
    s.sim.work(s.me, frame);
    assert!(s.sim.units[s.a].in_danger, "the action's target is marked");
    assert!(!s.sim.units[s.b].in_danger, "the copy's is not");
}

/// **`Unit::check_target_path@005e22d0:37` returns at once on a cleared
/// pair** (`-1 < ox` fails): nothing is reviewed and the list stands.
/// Made to fail first: reviewing the copy's dead target rewrites the list.
#[test]
fn check_target_path_reviews_nothing_on_a_cleared_pair() {
    let mut s = stage();
    cleared(&mut s);
    s.sim.units[s.b].health = 0;
    let before = s.sim.units[s.me].orders.clone();
    assert!(!s.sim.check_target_path(s.me));
    assert_eq!(s.sim.units[s.me].orders, before, "the list stands");
}

/// **`Search::valid_filter@0067dbb0`'s `FILTER_TARGET` arm compares the
/// action's `(ox, whom)` with the site's**: a building the copy names
/// behind the head is not targeted, and one the action names is.
#[test]
fn a_building_is_targeted_by_the_action_s_pair_alone() {
    for head_on_site in [false, true] {
        let mut s = stage();
        let site = s.sim.add_building(0, Pos::new(C + 0xc0 * 8, C), 0);
        s.sim.buildings[site].index = 40;
        let (first, last) = if head_on_site {
            (Obj::Building(site), Obj::Unit(s.a))
        } else {
            (Obj::Unit(s.a), Obj::Building(site))
        };
        s.sim
            .add_attack_order(s.me, first, QueuePos::First, false, true);
        s.sim
            .add_attack_order(s.me, last, QueuePos::Last, true, false);
        assert_eq!(s.sim.units[s.me].combat.target, Some(last));
        assert_eq!(
            s.sim.action_targets_building(s.me, site),
            head_on_site,
            "the head names the site: {head_on_site}"
        );
    }
}

/// **`Unit::add_move_facing_order@005e55c0:34`–`:42` keeps the current
/// order's target** under a `QUEUE_NEW` attack-move: `get_order`'s
/// vslot `+0xcc` pair, re-attacked `QUEUE_FIRST`. The appended target is
/// not the one kept.
#[test]
fn an_attack_move_keeps_the_head_attack_s_target() {
    let mut s = stage();
    appended(&mut s);
    s.sim.add_move_facing_order(
        s.me,
        Pos::new(C + 10 * 0xc0, C),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
        crate::movement::Angle(0),
        None,
        false,
    );
    assert_eq!(
        s.sim.units[s.me].combat.target,
        Some(Obj::Unit(s.a)),
        "the head's target re-attacked: {:?}",
        s.sim.units[s.me].orders
    );
    // A cleared head keeps nothing, whatever the copy says.
    let mut s = stage();
    cleared(&mut s);
    s.sim.add_move_facing_order(
        s.me,
        Pos::new(C + 10 * 0xc0, C),
        MoveKind::AttackTo,
        QueuePos::New,
        true,
        crate::movement::Angle(0),
        None,
        false,
    );
    assert!(
        !s.sim.units[s.me]
            .orders
            .iter()
            .any(|o| matches!(o.body, Body::Attack(_))),
        "no attack kept: {:?}",
        s.sim.units[s.me].orders
    );
}

/// `[MOVE (transit), ATTACK a (action, mandatory `head`), ATTACK b
/// (QUEUE_LAST, mandatory `!head`)]`, with `a` moved east of `me` to where
/// it stands in reach with no margin and out of it with the `0x90` one.
fn chase_past_the_margin(head: bool) -> Stage {
    let mut s = stage();
    let me = Obj::Unit(s.me);
    let at = s.sim.units[s.me].pos;
    let mut x = at.x + 2 * 0xc0;
    loop {
        s.sim.units[s.a].pos = Pos::new(x, at.y);
        if !s.sim.is_in_range_at_margin(me, at, Obj::Unit(s.a), true) {
            break;
        }
        x += 8;
    }
    assert!(
        s.sim.is_in_range_at_margin(me, at, Obj::Unit(s.a), false),
        "a spot in reach without the margin and out of it with"
    );
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.a), QueuePos::First, head, true);
    s.sim
        .add_attack_order(s.me, Obj::Unit(s.b), QueuePos::Last, !head, false);
    s.sim.add_move_order(
        s.me,
        Pos::new(at.x - 10 * 0xc0, at.y),
        MoveKind::MoveTo,
        QueuePos::First,
        false,
    );
    assert_eq!(s.sim.units[s.me].combat.mandatory, !head);
    s
}

/// **`Unit::do_move@005f7b30:196`–`:218` takes the kill's margin off the
/// action's record**, the same record the target came from: a target in
/// plain reach and out of reach less `0x90` ends a mandatory action's walk
/// and not a free one's, whatever an attack queued behind it says.
#[test]
fn the_chase_s_kill_margin_is_the_action_s_mandatory_byte() {
    for head in [false, true] {
        let mut s = chase_past_the_margin(head);
        let frame = 17 - i64::from(s.sim.units[s.me].index);
        s.sim.work(s.me, frame);
        let walking = s.sim.units[s.me].orders.iter().any(Order::is_move);
        assert_eq!(walking, !head, "a mandatory head {head}: the walk ends");
    }
}

/// **`Unit::do_move@005f7b30:224` gates the captain's retarget on the
/// action's byte** (`+0x1c`): a captain whose free action stands out of
/// reach less the margin turns on its `near` in plain reach, even with a
/// mandatory attack queued behind it; a mandatory action does not.
#[test]
fn a_captain_retargets_off_the_action_s_mandatory_byte() {
    for head in [false, true] {
        let mut s = chase_past_the_margin(head);
        if head {
            // A mandatory head ends its walk at the kill; keep it out of
            // reach altogether so the retarget is the question.
            let at = s.sim.units[s.me].pos;
            s.sim.units[s.a].pos = Pos::new(at.x + 12 * 0xc0, at.y);
        }
        s.sim.units[s.me].captain = true;
        // `retarget_admits`: a combat-role candidate.
        let ty = s.sim.units[s.a].ty.expect("typed");
        s.sim.tables.unit_types[ty].combat.combat_role = true;
        let at = s.sim.units[s.me].pos;
        let near = s.sim.units.len();
        let mut n = crate::Unit::new(0, 7, Pos::new(at.x, at.y + 2 * 0xc0), 100);
        n.ty = s.sim.units[s.a].ty;
        n.kind = s.sim.units[s.a].kind;
        n.on_map = true;
        n.uid = 95;
        s.sim.add_unit(n);
        s.sim.units[s.me].near = Some(Obj::Unit(near));
        let frame = 17 - i64::from(s.sim.units[s.me].index);
        s.sim.work(s.me, frame);
        let want = if head { s.a } else { near };
        assert_eq!(
            s.sim.action_attack_target(s.me).and_then(|(t, _)| t),
            Some(Obj::Unit(want)),
            "a mandatory head {head}: {:?}",
            s.sim.units[s.me].orders
        );
    }
}

/// **`Group::action_attack@00712490:374`–`:384` reads the action's record**
/// (`get_action`'s type 10, then `update_action`'s vslot `+0x50`: `+8`,
/// `+0xc` and byte `+0x1c`): a member whose head attack is on `a` answers
/// `a`'s key, not mandatory, with a mandatory attack on `b` queued behind;
/// a cleared pair answers none.
#[test]
fn the_group_attack_reads_the_member_s_action_record() {
    use crate::groups::attack_view::{AttackView, SimAttack, obj_key};
    let mut s = stage();
    appended(&mut s);
    let g = crate::groups::group::Group::stack(1);
    let (ka, wa) = obj_key(&s.sim, Obj::Unit(s.a));
    let mut v = SimAttack {
        builds: &[],
        sim: &mut s.sim,
        g: &g,
        target: Obj::Unit(s.a),
        insert: None,
    };
    assert_eq!(v.update_action_rec(s.me), (ka, wa, 0));
    let mut s = stage();
    cleared(&mut s);
    let mut v = SimAttack {
        builds: &[],
        sim: &mut s.sim,
        g: &g,
        target: Obj::Unit(s.b),
        insert: None,
    };
    assert_eq!(v.update_action_rec(s.me), (-2, -2, 0));
}

/// **`Unit::do_group_move@005e79a0:58`–`:80` measures the action's own
/// target** (`update_action`'s vslot `+0x50`, `objects[whom][ox]`'s
/// position): the leader's distance is to the head attack's `a`, six
/// tiles off, not to the queued `b`, twenty.
#[test]
fn the_group_move_measures_the_action_s_target() {
    use crate::orders::group_move::{GroupMoveView, SimGroupMove};
    let mut s = stage();
    appended(&mut s);
    let here = s.sim.units[s.me].pos;
    let pa = s.sim.units[s.a].pos;
    let want = crate::world::vector_dist(pa.x - here.x, pa.y - here.y);
    let gm = GroupMove {
        leader: s.me,
        id: 1,
        form_id: 0,
        group_angle: crate::movement::Angle(0),
        in_group: true,
        orig: here,
    };
    let mut v = SimGroupMove::new(&mut s.sim, s.me, 0, None, gm);
    v.update_action();
    assert_eq!(v.action_target_dist(), want);
    assert!(want < 0x900, "inside the kill's reach");
}
