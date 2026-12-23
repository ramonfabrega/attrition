//! `Leader::set_diplo@006ec6a0` entering an alliance, under the emulator against the port (item 5549; hand-written
//! on tools/emu/hooks.py from the rig of the pass of 2026-12-22's reader B).

use crate::world::World;
use crate::{Player, Sim, Tuning};

/// `Leader::set_diplo@006ec6a0`, run by `tools/emu/sweep_leader_set_diplo.py` with `Leader::victory@006ec9b0`,
/// `Leader::defeat@006ecb00` and `Game::check_victory@005926b0` real: on every graph of four seats and 4,000 of
/// eight, who has won, who has fallen, each one's `victory_type` and `defeat_type`, and whether the game is over,
/// are [`Sim::set_diplo`]'s. `defeat_by` is stubbed there, so `defeated_by` is not compared.
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_rows("sweep_leader_set_diplo.py") else {
        return;
    };
    let seats = |n: usize| {
        let mut sim = Sim::new(Tuning::RON, World::new(2, 2), n);
        for e in &mut sim.leaders.endgame {
            (e.victory_type, e.defeat_type) = (-9, -9);
        }
        for a in 0..n {
            for b in 0..n {
                sim.leaders.at_war[a][b] = false;
                sim.leaders.allied[a][b] = false;
            }
        }
        sim
    };
    let (four, eight) = (seats(4), seats(8));
    let (mut n, mut ended) = (0, 0);
    for line in rows.lines().filter(|l| !l.trim().is_empty()) {
        let (args, want) = line.split_once(" -> ").expect("a row");
        let ints = |s: &str| -> Vec<i64> {
            s.split_whitespace()
                .map(|v| v.parse().expect("an int"))
                .collect()
        };
        let (a, want) = (ints(args), ints(want));
        let seats = a[0] as usize;
        let mut sim = if seats == 4 { &four } else { &eight }.clone();
        for w in 0..seats {
            sim.leaders.defeated[w] = a[3] >> w & 1 == 0;
            sim.cities.nation[w].human = a[4] >> w & 1 != 0;
            for k in 0..seats {
                sim.leaders.allied[w][k] = a[5 + w] >> k & 1 != 0;
            }
        }
        sim.set_diplo(a[1] as Player, a[2] as Player, 2);
        let mut got = vec![i64::from(sim.game_over())];
        for w in 0..seats {
            let e = &sim.leaders.endgame[w];
            got.push(
                i64::from(e.won)
                    | i64::from(sim.leaders.defeated[w]) << 1
                    | i64::from(e.victory_type + 16) << 2
                    | i64::from(e.defeat_type + 16) << 8,
            );
        }
        assert_eq!(got, want, "set_diplo — row `{line}`");
        n += 1;
        ended += want[0];
    }
    assert_eq!(n, 8608, "the rows");
    assert!(ended > 4000 && ended < n, "{ended} of {n} end the game");
    eprintln!("Leader::set_diplo@006ec6a0: {n} rows agree, {ended} end the game");
}
