use crate::territory::attrition::Domain;
use crate::{Player, Pos, Sim, Unit, UnitType};

fn sim() -> Sim {
    let mut s = Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 3);
    for who in 0..3 {
        s.cities.nation[who].human = false;
    }
    s
}

fn unit_type(s: &mut Sim, domain: Domain) -> usize {
    let mut t = UnitType {
        hits: 100,
        ..UnitType::default()
    };
    t.combat.domain = domain;
    s.add_unit_type(t)
}

fn spawn(s: &mut Sim, who: Player, ty: usize) -> usize {
    let index = i16::try_from(s.units.iter().filter(|u| u.owner == who).count()).unwrap();
    let mut u = Unit::new(who, index, Pos::new(4000, 4000), 100);
    u.ty = Some(ty);
    u.kind = s.tables.unit_types[ty].kind;
    s.add_unit(u)
}

/// **A defeated leader's units lose the computer-control bit, and a unit it
/// makes after keeps it** (item 5242, `docs/RECGAME.md` §121):
/// `Unit::init@00612100:586` sets `0x40000` off the owner's `leader_flags`
/// and only `Leader::defeat@006ecb00`'s unit walk clears it (`6ecc9b`), on
/// the units live then. Row 103's Transport Freighter `5/7` (TI 322), born
/// on 15897 after its leader's defeat, prints `0x40000` in theirs.
#[test]
fn a_defeat_clears_the_live_units_bit_and_a_later_birth_keeps_it() {
    let mut s = sim();
    let land = unit_type(&mut s, Domain::Land);
    let before = spawn(&mut s, 1, land);
    assert!(s.unit_ai_bit(before));
    s.defeat(1, crate::leaders::endgame::DEFEAT_CONQUEST, Some(2), false);
    assert!(
        !s.unit_ai_bit(before),
        "the walk clears the live unit's bit"
    );
    assert!(s.ai_driven(1), "the leader is still the computer's");
    let after = spawn(&mut s, 1, land);
    assert!(
        s.unit_ai_bit(after),
        "a unit born after the defeat keeps init's bit"
    );
    assert_eq!(
        s.unit_masks_word(after) & 0x40000,
        0x40000,
        "and the dump prints it"
    );
    assert_eq!(s.unit_masks_word(before) & 0x40000, 0);
}

/// **A captor's defeat kills each of the loser's planes, quietly** (item
/// 5242, `docs/RECGAME.md` §121): `Leader::defeat@006ecb00:104`–`:125` takes
/// vslot `+0x158` (`Unit::die(0, −1, 0)`) on every `UnitData::is_plane`, on
/// the captor's path as on the resign's. Row 103's Fighter `5/69` (TI 289,
/// air) is gone with no deaths record on 15898 in theirs.
#[test]
fn a_captor_s_defeat_kills_the_loser_s_planes_and_spares_the_rest() {
    let mut s = sim();
    let air = unit_type(&mut s, Domain::Air);
    let land = unit_type(&mut s, Domain::Land);
    let plane = spawn(&mut s, 1, air);
    let foot = spawn(&mut s, 1, land);
    let theirs = spawn(&mut s, 2, air);
    s.defeat(1, crate::leaders::endgame::DEFEAT_CONQUEST, Some(2), false);
    assert!(!s.units[plane].alive(), "the loser's plane dies");
    assert!(s.units[foot].alive(), "a land unit stands");
    assert!(s.units[theirs].alive(), "the captor's plane flies on");
}
