//! `Guy::move@005d9240` on a crew figure with no track, `Guy::set_anim@005da300` run inside it, under the emulator
//! against the port (item 5488; hand-written on tools/emu/hooks.py).

use crate::movement::Body;
use crate::units::anim::{Follow, Guy};
use crate::world::Pos;

/// `Guy::move@005d9240`'s trackless arm (`:182`–`:187`, `:54`, `:235`–`:236`) and the walk slot
/// `Guy::set_anim@005da300:614`–`:629` picks inside it, run by `tools/emu/sweep_guy_move_trackless.py` under
/// unicorn (tools/emu) (`docs/RECGAME.md` §212). The port is a crew figure whose piece loses its track where it
/// stands ([`crate::Sim::update_gpiece`]) and the unit's next [`crate::Sim::process_movement_on`], read off the
/// guys line: `last_speed`, `avg_speed`, `cur_anim` and the point. Guy 0 stands elsewhere, so its own step is
/// another length, and each row runs twice, guy 0's average the figure's own at the loss and seven above it:
/// the first is the case the figure was handed guy 0's fold in. A row whose average is 0 runs a third time with a
/// standing frame between the loss and the step: it folds zero into zero on both, so the row's answer stands,
/// and the figure is still its own (the ledger's counterexample, a standing crew).
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_rows("sweep_guy_move_trackless.py") else {
        return;
    };
    let mut n = 0;
    for line in rows.lines().filter(|l| !l.trim().is_empty()) {
        let (a, _, tail) = super::tail_row(line);
        let a: Vec<i32> = a.iter().map(|&v| v as i32).collect();
        let (at, des) = (Pos::new(a[0], a[1]), Pos::new(a[2], a[3]));
        let (avg, base, slot) = (a[4], a[5], a[6] as i8);
        let want: Vec<i32> = tail[0]
            .split(' ')
            .take(3)
            .map(|v| v.parse().expect("a number"))
            .collect();
        let parked = at != des;
        let runs = [(avg, false), (avg + 7, false), (avg, true)];
        for (lead_avg, stands) in runs.into_iter().filter(|r| !r.1 || (avg == 0 && parked)) {
            let mut s = crate::Sim::new(crate::Tuning::RON, crate::World::new(60, 60), 2);
            let ty = s.add_unit_type(crate::UnitType {
                hits: 100,
                moves: base,
                ..crate::UnitType::default()
            });
            s.tables.unit_types[ty].combat.crew_size = 1;
            // On its `des` the figure stands on guy 0, which stands too.
            let lead = if parked {
                Pos::new(des.x + 24, des.y - 7)
            } else {
                des
            };
            let mut unit = crate::Unit::new(1, 3, des, 100);
            unit.ty = Some(ty);
            unit.on_map = true;
            let u = s.add_unit(unit);
            s.units[u].guys = vec![Guy::fresh(-1), Guy::fresh(-1)];
            s.units[u].movement.body = Body {
                avg_speed: lead_avg,
                ..Body::at(lead)
            };
            let facing = s.units[u].movement.facing;
            s.units[u].guys[1].anim = slot;
            s.units[u].guys[1].follow = Some(Follow {
                body: Body {
                    avg_speed: avg,
                    ..Body::at(at)
                },
                des: at,
                facing,
                des_angle: facing,
                track: (-96, 144),
            });
            s.update_gpiece(u);
            assert_eq!(s.units[u].guys[1].follow, None, "the piece names no track");
            if stands {
                s.units[u].pos = lead;
                s.process_movement_on(u, &[0, 1]);
                assert!(s.units[u].guys[1].parked.is_some(), "off guy 0's point");
                s.units[u].pos = des;
            }
            s.process_movement_on(u, &[0, 1]);
            let record = s.guy_record(u, 1);
            let word = |k: usize| i32::from_le_bytes(record[k - 8..k - 4].try_into().expect("4"));
            assert_eq!(
                (word(0x80), word(0x84), i32::from(s.units[u].guys[1].anim)),
                (want[0], want[1], want[2]),
                "last_speed, avg_speed, cur_anim — guy 0's average {lead_avg}, a standing frame {stands}, row `{line}`"
            );
            assert_eq!((word(0xc), word(0x10)), (des.x, des.y), "row `{line}`");
        }
        n += 1;
    }
    assert!(n >= 500, "only {n} rows");
    eprintln!("Guy::move@005d9240, no track: {n} rows agree");
}
