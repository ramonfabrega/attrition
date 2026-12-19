use super::*;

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

/// Step 4's target (0x695722): `S` alone only past the allowance of the
/// nations and with `S` at its floor 0x78.
#[test]
fn past_the_allowance_at_the_floor_an_island_grows_to_one_share() {
    assert!(grows_alone(3, 2, 0x78));
    assert!(!grows_alone(3, 2, 0x79));
    assert!(!grows_alone(2, 2, 0x78));
    assert!(!grows_alone(8, 8, 0x78));
    assert!(grows_alone(9, 8, 0x78));
}

/// Past the allowance the mask runs to its end: every seat takes a
/// distinct start, and the stream is the same twice. Before items 5387 and
/// 5388 the port refused here.
#[test]
fn past_the_allowance_the_mask_seats_every_nation() {
    for (players, allow, seed) in [(3, 2, 12345u32), (4, 2, 7), (6, 4, 0xdead_beef), (5, 3, 99)] {
        let run = || {
            let mut grid = MapGrid::new(60, 60);
            let mut d = Draws::new(seed);
            let m = british_isles_make_continents(&mut grid, players, style(allow), &mut d);
            (m, d.log, grid.starts[0].list.clone())
        };
        let (m, log, starts) = run();
        let m = match m {
            Ok(m) => m,
            Err(Unported::LoneIslandShort | Unported::NoStart) => continue,
            Err(e) => panic!("{players} on {allow}, seed {seed}: {e:?}"),
        };
        assert_eq!(starts.len(), players as usize);
        let mut order = m.order.clone();
        order.sort_unstable();
        assert_eq!(order, (0..players).collect::<Vec<_>>());
        assert_eq!(run().1, log);
    }
}

/// A search that finds no cell after a start was found appends that start
/// again (0x6959cd, the out-parameters as the last call left them): small
/// islands past the allowance, at `S`'s floor, run out of room.
#[test]
fn a_search_that_finds_nothing_appends_the_last_start_again() {
    let mut held = 0;
    for seed in 0..64u32 {
        for (players, allow) in [(6, 2), (8, 2), (7, 3)] {
            let mut grid = MapGrid::new(48, 48);
            let mut d = Draws::new(seed);
            let Ok(m) = british_isles_make_continents(&mut grid, players, style(allow), &mut d)
            else {
                continue;
            };
            assert_eq!(m.found.len(), players as usize);
            for k in 1..m.found.len() {
                if m.found[..k].contains(&m.found[k]) {
                    assert_eq!(m.found[k], m.found[k - 1], "seed {seed}: {m:?}");
                    held += 1;
                }
            }
        }
    }
    assert!(held > 0, "no lobby ran out of room");
}
