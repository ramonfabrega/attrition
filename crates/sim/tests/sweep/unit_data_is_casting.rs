//! `UnitData::is_casting@0060a530` under the emulator against the port (item 2038; hand-written on tools/emu/hooks.py).

/// `UnitData::is_casting@0060a530`, run by `tools/emu/sweep_unit_data_is_casting.py` under unicorn
/// (tools/emu): the unit's own record's word at `+0x68` answers for two spells only — bit `0x8000` for `0x27c`,
/// bit `0x2000` for `0x27b` — and every other spell is no. The port is `cast.rs`'s `is_casting` itself (item 5740),
/// asked of a unit whose `marching` and `ambushing` stand for the two bits, a cast of the row's spell at its head:
/// the order the port asked until then, and the original never does.
#[test]
fn the_emulated_original_agrees_on_every_row() {
    use crate::orders::QueuePos;
    let Some(rows) = super::emu_rows("sweep_unit_data_is_casting.py") else {
        return;
    };
    let world = crate::world::World::new(4, 4);
    let mut s = crate::Sim::new(crate::Tuning::RON, world, 2);
    let u = s.add_unit(crate::Unit::new(0, 0, crate::Pos::new(768, 768), 20));
    let (mut n, mut yes) = (0, 0);
    for line in rows.lines().filter(|l| !l.trim().is_empty()) {
        let (a, want) = super::row(line);
        let (spell, flags) = (a[2] as i32, a[3] as i32 as u32);
        s.units[u].marching = (flags & 0x8000 != 0).then_some(1);
        s.units[u].ambushing = (flags & 0x2000 != 0).then_some(1);
        s.add_cast_order_at(u, spell, QueuePos::New);
        assert_eq!(
            i64::from(s.is_casting(u, spell)),
            want,
            "is_casting — row `{line}`"
        );
        yes += want;
        n += 1;
    }
    assert!(n >= 200, "only {n} rows");
    assert!(yes >= 20, "only {yes} rows answer yes");
    eprintln!("UnitData::is_casting@0060a530: {n} rows agree, {yes} of them yes");
}
