use super::*;
use crate::combat::Profile;
use crate::world::World;

/// **`change_target`'s squad walk asks the slot's `+8 & 1` alone** (item
/// 5082): `Unit::change_target@005e36c0:39`–`:45` walks `o_down` (`+0x90`)
/// while it is not negative and the member's vslot `+0xa8` answers `+8 & 1`.
/// A member that boarded ahead of its captain (off the map) is walked into
/// and its attack retargeted, and so is every member below it; a closed
/// slot ends the walk.
///
/// Made to fail first: with `active` in the walk, the off-map member and
/// the one below it keep the old target.
#[test]
fn change_target_walks_into_a_squad_member_off_the_map() {
    for closed in [false, true] {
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
        let cap = put(&mut sim, 1, 1, Pos::new(c, c));
        let off = put(&mut sim, 1, 2, Pos::new(c + 0xc0, c));
        let low = put(&mut sim, 1, 3, Pos::new(c + 0x180, c));
        let old = put(&mut sim, 0, 5, Pos::new(c, c + 6 * 0xc0));
        let new = put(&mut sim, 0, 6, Pos::new(c + 3 * 0xc0, c + 6 * 0xc0));
        sim.units[cap].o_down = Some(off);
        sim.units[off].o_down = Some(low);
        for u in [cap, off, low] {
            sim.add_attack_order(u, Obj::Unit(old), QueuePos::First, false, true);
        }
        sim.units[off].on_map = false;
        if closed {
            sim.units[off].health = 0;
        }
        sim.change_target(cap, Obj::Unit(old), Obj::Unit(new));
        let held = |sim: &Sim, u: usize| sim.units[u].combat.target;
        assert_eq!(held(&sim, cap), Some(Obj::Unit(new)), "the captain");
        let want = if closed { old } else { new };
        assert_eq!(
            held(&sim, off),
            Some(Obj::Unit(want)),
            "closed {closed}: off the map"
        );
        assert_eq!(
            held(&sim, low),
            Some(Obj::Unit(want)),
            "closed {closed}: below it"
        );
    }
}
