//! `set_map` and the random age against the original's own answers: the
//! survey's takes of 2026-12-18 (`~/ron-survey/1223`), every game of a
//! random lobby style that was taken, read off each take's trace
//! (`docs/MAPGEN.md` §38.2).

use super::*;

type Take = (&'static str, i32, i32, i32, i32, i32, i32, u32);

/// One take: its id, the lobby's `MAP_STYLE` and `TEAM_STYLE`,
/// `STARTING_TECHNOLOGY` and `ENDING_TECHNOLOGY` as `init_rules_and_teams`
/// reads them at 0x589c91, the age the original's `GAMEINFO` prints after
/// the start, the style of the `make_continents` its trace enters, and the
/// draws its trace holds under `Map::set_map`. Every take's seed is 12345.
const TAKES: [Take; 63] = [
    ("s001", 5, 1, 9, 2, 2, 15, 1),
    ("s003", 4, 1, 8, 7, 8, 8, 3),
    ("s004", 0, 11, 7, 3, 7, 15, 2),
    ("s005", 5, 1, 5, 7, 5, 16, 1),
    ("s006", 2, 1, 3, 7, 3, 16, 1),
    ("s008", 3, 1, 1, 6, 1, 15, 2),
    ("s026", 5, 4, 1, 1, 1, 16, 1),
    ("s035", 4, 1, 7, 2, 7, 8, 3),
    ("s039", 1, 1, 9, 7, 3, 8, 2),
    ("s044", 2, 11, 7, 0, 7, 16, 1),
    ("s045", 0, 1, 4, 7, 4, 15, 2),
    ("s055", 3, 10, 7, 6, 7, 15, 2),
    ("s057", 4, 1, 9, 7, 3, 8, 2),
    ("s059", 2, 1, 4, 7, 4, 16, 1),
    ("s064", 0, 7, 3, 7, 3, 15, 2),
    ("s069", 1, 10, 6, 3, 6, 8, 3),
    ("s071", 5, 1, 8, 7, 8, 16, 1),
    ("s072", 2, 1, 8, 6, 8, 16, 1),
    ("s079", 1, 1, 4, 7, 4, 8, 3),
    ("s081", 0, 1, 0, 4, 0, 15, 2),
    ("s087", 3, 11, 1, 4, 1, 15, 2),
    ("s088", 4, 1, 0, 1, 0, 8, 3),
    ("s103", 0, 10, 5, 7, 5, 15, 2),
    ("s108", 4, 1, 0, 6, 0, 8, 3),
    ("s111", 2, 1, 1, 7, 1, 16, 1),
    ("s112", 3, 1, 1, 7, 1, 15, 2),
    ("s126", 1, 1, 4, 7, 4, 8, 3),
    ("s131", 4, 7, 2, 5, 2, 8, 3),
    ("s132", 3, 0, 2, 3, 2, 15, 2),
    ("s134", 5, 1, 9, 7, 3, 15, 1),
    ("s135", 2, 2, 7, 2, 7, 16, 1),
    ("s136", 0, 1, 8, 7, 8, 15, 2),
    ("s141", 0, 1, 6, 7, 6, 15, 2),
    ("s144", 1, 1, 6, 7, 6, 8, 3),
    ("s150", 4, 12, 5, 6, 5, 8, 3),
    ("s156", 2, 1, 8, 7, 8, 16, 1),
    ("s160", 5, 1, 1, 5, 1, 16, 1),
    ("s162", 3, 5, 0, 1, 0, 15, 2),
    ("s168", 0, 9, 8, 0, 8, 15, 2),
    ("s171", 1, 7, 6, 4, 6, 8, 3),
    ("s174", 4, 2, 8, 5, 8, 8, 3),
    ("s175", 2, 1, 9, 7, 3, 15, 1),
    ("s180", 5, 1, 6, 7, 6, 16, 1),
    ("s181", 3, 1, 0, 7, 0, 15, 2),
    ("s188", 0, 1, 6, 1, 6, 15, 2),
    ("s190", 1, 8, 5, 1, 5, 8, 3),
    ("s197", 4, 1, 6, 3, 6, 8, 3),
    ("s200", 2, 1, 2, 5, 2, 16, 1),
    ("s202", 3, 10, 3, 3, 3, 15, 2),
    ("s206", 5, 7, 7, 4, 7, 16, 1),
    ("s210", 3, 1, 0, 4, 0, 15, 2),
    ("s220", 2, 12, 0, 7, 0, 16, 1),
    ("s222", 0, 9, 0, 6, 0, 15, 2),
    ("s225", 5, 4, 4, 1, 4, 16, 1),
    ("s227", 4, 1, 1, 2, 1, 8, 3),
    ("s233", 1, 1, 7, 3, 7, 8, 3),
    ("s236", 4, 9, 3, 0, 3, 8, 3),
    ("s238", 5, 1, 4, 1, 4, 16, 1),
    ("s245", 0, 1, 9, 7, 3, 15, 1),
    ("s252", 3, 1, 1, 7, 1, 15, 2),
    ("s253", 2, 2, 4, 7, 4, 16, 1),
    ("s258", 4, 1, 7, 7, 7, 8, 3),
    ("s264", 3, 2, 4, 4, 4, 8, 3),
];

fn after(draws: u32) -> Rng {
    let mut rng = Rng::new(12345);
    for _ in 0..draws {
        rng.get(0, 0xffff);
    }
    rng
}

/// The map made, the age and the draws spent, take by take.
#[test]
fn every_take_of_a_random_style_names_the_map_this_makes() {
    for (id, lobby, team_style, start, ending, age, made, draws) in TAKES {
        let m = first_walk(12345, start, 1, ending, lobby, team_style);
        assert_eq!(m.map, made, "{id}: World+0x30");
        assert_eq!(m.age, age, "{id}: info.starting_technology");
        assert_eq!(m.lobby, lobby, "{id}: info.map_style is the lobby's");
        let aged = u32::from(start == 9 && ending != 0);
        assert_eq!(m.rng, after(aged + draws), "{id}: the stream after set_map");
    }
    // The table holds each arm: the three lobby classes, a random age
    // ahead of the style, and team style 2 turning 15 down.
    for class in 0..3 {
        assert!(TAKES.iter().any(|t| t.1 % 3 == class));
    }
    assert!(TAKES.iter().any(|t| t.3 == 9));
    assert!(TAKES.iter().any(|t| t.2 == 2 && t.1 % 3 == 0 && t.6 != 15));
}

/// A concrete style is left and draws nothing; so is a style below 0
/// (0x6a1395: `jge` past 5, `ja` past an unsigned 5).
#[test]
fn a_concrete_style_draws_nothing() {
    for style in (6..=26).chain([-1]) {
        let mut rng = Rng::new(12345);
        assert_eq!(set_map(style, 2, &mut rng), style);
        assert_eq!(rng, Rng::new(12345));
    }
}

/// Each arm's whole answer set, over every low word the stream can hold.
#[test]
fn each_arm_makes_exactly_its_own_styles() {
    let land = [6, 7, 8, 9, 10, 11, 13, 14];
    let water = [12, 15, 16, 18, 19, 20, 21, 22];
    for style in 0..6 {
        for team_style in [0, 2] {
            let mut seen = std::collections::BTreeSet::new();
            for seed in 0..0x1_0000u32 {
                seen.insert(set_map(style, team_style, &mut Rng::new(seed)));
            }
            let mut want: Vec<i32> = match style % 3 {
                0 => land
                    .iter()
                    .chain(&water)
                    .copied()
                    .filter(|&s| s != 16)
                    .collect(),
                1 => land.to_vec(),
                _ => water.to_vec(),
            };
            if team_style == 2 {
                want.retain(|&s| s != 15);
            }
            want.sort_unstable();
            assert_eq!(
                seen.into_iter().collect::<Vec<_>>(),
                want,
                "{style} {team_style}"
            );
        }
    }
}

/// The age's arithmetic at the listing: no draw at `ending` 0, and the
/// defenders held to `age - 1` and to 0 from below. Reading only: every
/// random-age take holds the base page's defenders (1) under an age of 2
/// or 3, which the clamp leaves.
#[test]
fn the_random_age_and_the_defenders_clamp() {
    let mut rng = Rng::new(12345);
    assert_eq!(random_age(9, 3, 0, &mut rng), (0, 0));
    assert_eq!(rng, Rng::new(12345));
    // 7235 % 8 = 3: defenders 5 fall to 2, defenders 1 stay.
    assert_eq!(random_age(9, 5, 7, &mut Rng::new(12345)), (3, 2));
    assert_eq!(random_age(9, 1, 7, &mut Rng::new(12345)), (3, 1));
    // 7235 % 5 = 0: an Ancient start has no defenders' age below it.
    assert_eq!(random_age(9, 2, 4, &mut Rng::new(12345)), (0, 0));
    // Not random: nothing moves and nothing is drawn.
    assert_eq!(random_age(4, 6, 7, &mut rng), (4, 6));
    assert_eq!(rng, Rng::new(12345));
}
