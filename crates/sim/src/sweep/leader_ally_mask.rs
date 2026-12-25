//! The three gates of `LeaderData::ally_mask` (`+0x6929`), under the emulator against the port (item 5623;
//! hand-written on tools/emu/hooks.py).

use crate::leaders::relations::Seat;
use crate::tech::{Kind, TypeDef};
use crate::world::World;
use crate::{Player, Sim, Tuning};

/// `Leader::plan_strategy@006b9620` to its meeting loop's end, `Leader::init@006e3930` to its diplomacy loop's, and
/// `Leader::set_diplo@006ec6a0` whole, run by `tools/emu/sweep_leader_ally_mask.py` over the four corners of
/// `has_preq(ALLY_LOS)` and `reveal_map`: the mask each leaves is [`Sim::census_meet`]'s, [`Sim::init_diplos`]'s and
/// [`Sim::set_diplo`]'s. The preq is the held technology here, its answer there.
#[test]
fn the_emulated_original_agrees_on_every_row() {
    let Some(rows) = super::emu_rows("sweep_leader_ally_mask.py") else {
        return;
    };
    let mut base = Sim::new(Tuning::RON, World::new(2, 2), 4);
    let mut tree = base.tables.tech_tree.clone();
    let math = tree.types.len();
    tree.types.push(TypeDef::new("Mathematics", Kind::Final));
    tree.roles.ally_los_preq = Some(math);
    base.set_tech_tree(tree);
    let lay = |preq: i64, reveal: i64| {
        let mut sim = base.clone();
        sim.ai.lobby.reveal_map = reveal as i32;
        for w in 0..4 {
            sim.tech[w].tech.resize(math + 1, false);
            sim.tech[w].tech[math] = preq >> w & 1 != 0;
            for k in 0..4 {
                sim.leaders.at_war[w][k] = false;
                sim.leaders.allied[w][k] = false;
                sim.leaders.treaties[w][k] = 1;
            }
        }
        sim
    };
    let mask = |sim: &Sim, w: i64| i64::from(sim.ai.ai[w as usize].census.ally_mask);
    let mut n = [0; 3];
    for line in rows.lines().filter(|l| !l.trim().is_empty()) {
        let (args, want) = line.split_once(" -> ").expect("a row");
        let (site, args) = args.split_once(' ').expect("a site");
        let ints = |s: &str| -> Vec<i64> {
            s.split_whitespace()
                .map(|v| v.parse().expect("an int"))
                .collect()
        };
        let (a, want) = (ints(args), ints(want));
        let got = if site == "D" {
            let (p, q) = (a[0] as usize, a[1] as usize);
            let mut sim = lay(a[4], a[5]);
            for (x, y, m) in [(p, q, a[6]), (q, p, a[7])] {
                sim.leaders.at_war[x][y] = a[2] == 0;
                sim.leaders.allied[x][y] = a[2] == 2;
                sim.ai.ai[x].census.ally_mask = m as u32;
            }
            n[2] += 1;
            sim.set_diplo(p as Player, q as Player, a[3] as i32);
            vec![mask(&sim, a[0]), mask(&sim, a[1])]
        } else {
            let (who, mine, theirs, alive) = (a[0] as usize, a[3], a[4], a[5]);
            let mut sim = lay(a[1], a[2]);
            for w in 0..4 {
                sim.leaders.defeated[w] = alive >> w & 1 == 0;
                if w != who {
                    sim.leaders.allied[w][who] = theirs >> w & 1 != 0;
                    sim.leaders.allied[who][w] = site == "C" && mine >> w & 1 != 0;
                }
            }
            if site == "C" {
                n[0] += 1;
                sim.census_ally_mask(who as Player);
                sim.census_meet(who as Player);
            } else {
                n[1] += 1;
                // `is_team`'s answer there is a seat on the leader's team here.
                let seats: Vec<Seat> = (0..4)
                    .map(|w| Seat {
                        who: w as Player,
                        flags: 1,
                        team: if w == who || mine >> w & 1 != 0 { 0 } else { 8 },
                    })
                    .collect();
                sim.init_diplos(who as Player, &seats);
            }
            vec![mask(&sim, a[0])]
        };
        assert_eq!(got, want, "ally_mask — row `{line}`");
    }
    assert_eq!(n, [6144, 6144, 648], "the rows a site");
    eprintln!("LeaderData::ally_mask's three gates: {n:?} rows agree");
}
