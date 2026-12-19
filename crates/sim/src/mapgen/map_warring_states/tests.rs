use super::*;

/// A Warring States style on a Small map: the allowance is the map size's
/// nominal count (2 for Tiny and Small, `docs/MAPGEN.md` §18.2).
fn style(allow: i32) -> LakeStyle {
    LakeStyle {
        avoid_center: 0,
        avoid_continent: 8,
        avoid_edge: [2; 4],
        base_edge: 0,
        standard: 60,
        start_land: 6,
        overage_allowance: allow,
    }
}

/// `MapFairness`'s teams past the allowance (§18.2, `00698b60`'s
/// map-size switch): seat `i` is team `i / max((p+1)/a, p/a)`; at or under
/// the allowance, the identity.
#[test]
fn past_the_allowance_the_fairness_groups_seats() {
    assert_eq!(fairness_teams(2, 2), [0, 1]);
    assert_eq!(fairness_teams(5, 8), [0, 1, 2, 3, 4]);
    assert_eq!(fairness_teams(3, 2), [0, 0, 1]);
    assert_eq!(fairness_teams(4, 2), [0, 0, 1, 1]);
    assert_eq!(fairness_teams(5, 4), [0, 1, 2, 3, 4]);
    assert_eq!(fairness_teams(7, 3), [0, 0, 1, 1, 2, 2, 3]);
    assert_eq!(fairness_teams(8, 3), [0, 0, 0, 1, 1, 1, 2, 2]);
    assert_eq!(fairness_teams(8, 2), [0, 0, 0, 0, 1, 1, 1, 1]);
}

/// The seats' shift (0x69907c): 1 past the allowance whatever the walk's
/// length, else 1 only with fewer than two regions a nation.
#[test]
fn past_the_allowance_the_seats_shift() {
    assert_eq!(seat_shift(14, 2, 2), 0);
    assert_eq!(seat_shift(3, 2, 2), 1);
    assert_eq!(seat_shift(14, 3, 2), 1);
    assert_eq!(seat_shift(14, 3, 3), 0);
    assert_eq!(seat_shift(5, 3, 8), 1);
}

/// Past the allowance the mask runs to its end: every live seat takes a
/// start, the islands asked for are at least the nations, and the stream
/// is the same twice. Before item 5388 the port refused here.
#[test]
fn past_the_allowance_the_mask_seats_every_nation() {
    for (players, allow, seed) in [(3, 2, 12345u32), (4, 2, 7), (5, 4, 0xdead_beef), (3, 2, 99)] {
        let mut teams = [None; 8];
        for t in teams.iter_mut().take(players as usize) {
            *t = Some(8);
        }
        let run = || {
            let mut grid = MapGrid::new(60, 60);
            let mut d = Draws::new(seed);
            let m =
                warring_states_make_continents(&mut grid, players, &teams, style(allow), &mut d);
            (m, d.log, grid.starts[0].list.clone())
        };
        let (m, log, starts) = run();
        let m = m.unwrap_or_else(|e| panic!("{players} on {allow}, seed {seed}: {e:?}"));
        assert_eq!(starts.len(), players as usize);
        assert!(m.islands >= players, "{m:?}");
        assert_eq!(m.islands & 1, 0);
        assert_eq!(run().1, log);
    }
}
