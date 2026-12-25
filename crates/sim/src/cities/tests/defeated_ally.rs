//! What a defeated ally still counts for in the cities' rules (item 5548,
//! `docs/RECGAME.md` §217): the seat's bit (`leader_flags & 1`) outlives a
//! defeat, the in-play bit (`& 2`) does not, and each walk asks one of them.
//! Every expected value is the original's own, run by reader A of the pass
//! of 2026-12-22 (`docs/audit/2026-11-28-readings-1128.md`, A-18).

use super::*;

/// [`world_sim`] with three seats, who 1 and who 2 allied both ways.
fn three_seats() -> (Sim, Types) {
    let mut w = World::new(16, 16);
    w.fill_region(Terrain::Land, Cell::new(0, 0), Cell::new(15, 15));
    let mut sim = Sim::new(Tuning::RON, w, 3);
    for l in &mut sim.economy.ledgers {
        l.bucket = [10_000; economy::RESOURCES];
    }
    sim.declare_war(0, 1);
    sim.declare_war(0, 2);
    sim.set_diplo(1, 2, 2);
    let t = install_types(&mut sim);
    (sim, t)
}

/// **A defeated ally's wonders count in a wonder's price**, standing and
/// unbuilt alike: `LeaderData::get_team_wonders@006da2d0:22` and
/// `get_team_unbuilt_wonders@006da3a0:24` ask the ally's `leader_flags & 1`.
/// An ally with one wonder live, defeated and unseated gives 1, 1 and 0.
#[test]
fn a_defeated_ally_s_wonder_counts_in_a_wonder_s_price() {
    for built in [true, false] {
        let (mut sim, t) = three_seats();
        sim.ai.lobby.team_style = 1;
        let mut w = bt(Ident::Temple, None, "jam", 4, 4, 420, 1200, 0);
        w.ident = Ident::default();
        w.wonder = true;
        let wonder = sim.add_build_type(w);
        let _ = city_at(&mut sim, &t, 2, 32, 32);
        let b = sim.place_building(2, wonder, tile_pos(32, 25)).unwrap();
        if built {
            finish(&mut sim, b);
            sim.note_wonders();
        }
        let live = sim.wonder_ramp_count(1, wonder);
        sim.leaders.defeated[2] = true;
        let defeated = sim.wonder_ramp_count(1, wonder);
        // A slot past the table is what this crate has for an unseated one.
        sim.territory.players.truncate(2);
        let unseated = sim.wonder_ramp_count(1, wonder);
        assert_eq!((live, defeated, unseated), (1, 1, 0), "built {built}");
    }
}

/// **A taken city's hand-over asks whether the captor is in play, never the
/// founder or the race it goes to** (`Leader::defeat_by@006d1c80:95`,
/// `:114`): the loser 0's city, founded by the captor 1's ally 2 or of its
/// race, goes to 2 with 2 defeated, and stays with 1 once 1 itself is.
#[test]
fn a_fallen_leader_s_city_asks_the_captor_s_bit_for_its_allied_founder() {
    for by_race in [false, true] {
        for (out, taker) in [(None, 2), (Some(2), 2), (Some(1), 1)] {
            let (mut sim, t) = three_seats();
            let (b, c) = city_at(&mut sim, &t, 0, 32, 32);
            let pos = sim.buildings[b].pos;
            if by_race {
                sim.cities.cities[c].race = Some(2);
            } else {
                sim.cities.cities[c].founder = 2;
            }
            if let Some(w) = out {
                sim.leaders.defeated[w] = true;
            }
            sim.frame = 2000;
            sim.defeat(0, crate::leaders::endgame::DEFEAT_CONQUEST, Some(1), false);
            let held: Vec<Player> = sim
                .cities
                .cities
                .iter()
                .filter(|c| c.alive && c.pos == pos)
                .map(|c| c.owner)
                .collect();
            assert_eq!(held, [taker], "race {by_race}, {out:?} defeated");
        }
    }
}
