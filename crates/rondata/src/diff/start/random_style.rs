//! **A random lobby style, built** (item 5386, `docs/MAPGEN.md` §38):
//! [`from_lobby`] walks `init_rules_and_teams`' two draws ahead of
//! `init_starting_resources` — the random age, then `Map::set_map` — and
//! composes the map `World+0x30` names, with `info.map_style` left the
//! lobby's own for the readers that take that one.
//!
//! The original's side of each claim is the survey's takes of 2026-12-18
//! (`sim::mapgen::set_map`'s tests hold the map made on 63 of them); these
//! tests hold what the builder does with the answer.

use super::*;
use crate::testenv::install;

/// The survey's base page (a captured lobby's `GAMEINFO`), two seats on
/// the Small size, seed 12345, with `sets` laid over it.
fn page(sets: &[(&'static str, i64)]) -> Vec<(&'static str, String)> {
    let mut info: Vec<(&'static str, i64)> = vec![
        ("TEAM_STYLE", 1),
        ("MAP_STYLE", 14),
        ("MAP_SIZE", 2),
        ("PLAYERS", 1),
        ("MAX_OBSERVERS", 0),
        ("GAME_SPEED", 2),
        ("GAME_RULES", 1),
        ("DIFFICULTY", 1),
        ("STARTING_TOWN", 2),
        ("STARTING_RESOURCES", 1),
        ("STARTING_RESOURCES2", 1),
        ("TECH_COST", 3),
        ("REVEAL_MAP", 0),
        ("POP_LIMIT", 5),
        ("RUSH_RULES", 0),
        ("CANNON_TIMES", 0),
        ("STARTING_TECHNOLOGY", 0),
        ("STARTING_TECHNOLOGY2", 1),
        ("ENDING_TECHNOLOGY", 7),
        ("ELIMINATION", 1),
        ("VICTORY", 0),
        ("WONDERWIN", 5),
        ("SCORE_GOAL", 4),
        ("POPWIN", 8),
        ("TIME_LIMIT", 1),
        ("CHAIRS", 3),
        ("ECONWIN", 2),
        ("SCENARIO_TYPE", 0),
        ("SCRIPT_TYPE", 0),
        ("MODS", 0),
        ("(int)seed", 12345),
    ];
    for &(k, v) in sets {
        match info.iter_mut().find(|(key, _)| *key == k) {
            Some(row) => row.1 = v,
            None => info.push((k, v)),
        }
    }
    info.into_iter().map(|(k, v)| (k, v.to_string())).collect()
}

fn built(loaded: &Loaded, sets: &[(&'static str, i64)]) -> FromLobby {
    let info = page(sets);
    let info: Vec<(&str, &str)> = info.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let seat = |flags: &'static str, tribe: &'static str, who: &'static str| -> Vec<(&str, &str)> {
        vec![
            ("flags", flags),
            ("tribe", tribe),
            ("who", who),
            ("team", who),
            ("handicap", "0"),
            ("play", who),
            ("pauses", "0"),
            ("diff", "2"),
            ("pop_cap_frame", "0"),
        ]
    };
    let players = vec![seat("7", "4", "0"), seat("1", "0", "1")];
    from_lobby(loaded, &info, &players, Tuning::RON)
}

fn refused(b: &FromLobby) -> Vec<&String> {
    b.notes
        .iter()
        .filter(|n| n.starts_with("the map:") || n.starts_with("the walk stops"))
        .collect()
}

/// **A random style builds the map `set_map` names, whole.** Lobby style
/// 4 (a land map) at seed 12345 turns 16 and 15 down and takes 8, as the
/// original does on twenty takes (s003, s079, …): the start it builds is
/// the start of the same page with style 8 chosen outright, row for row,
/// and the map's own stream is the same at every checkpoint. The lobby's
/// style stays 4 beside it.
#[test]
fn a_random_style_s_start_is_the_start_of_the_map_it_made() {
    let Some(inst) = install() else { return };
    let loaded = crate::load::load(&inst).unwrap();
    let random = built(&loaded, &[("MAP_STYLE", 4)]);
    let chosen = built(&loaded, &[("MAP_STYLE", 8)]);
    assert_eq!(refused(&random), Vec::<&String>::new());
    assert_eq!(random.sim.ai.lobby.map_style, 4);
    assert_eq!(random.sim.ai.lobby.map_made(), 8);
    assert_eq!(random.sim.world.record().map, Some(8));
    assert_eq!(
        random.sim.ai.lobby.map_style_name,
        chosen.sim.ai.lobby.map_style_name
    );
    assert!(!random.checkpoints.is_empty());
    assert_eq!(random.checkpoints, chosen.checkpoints);
    assert_eq!(random.words, chosen.words);
    let (a, b) = (start_block(&random.sim, 2), start_block(&chosen.sim, 2));
    assert!(b.len() > 1000, "{} rows", b.len());
    let parted = compare_start(&a, &b);
    assert!(
        parted.is_empty(),
        "{} part, first {}",
        parted.len(),
        parted[0]
    );
    // The comparison can fail: another land style's start is not this one.
    let other = built(&loaded, &[("MAP_STYLE", 7)]);
    assert!(!compare_start(&start_block(&other.sim, 2), &b).is_empty());
}

/// **The extent reads the lobby's style.** `Game::init` widens the grid
/// when `info.map_style` is 16, and a random style that makes New World
/// leaves `info.map_style` at 2: Small stays 60 a side where New World
/// chosen outright is 66. Lobby 2 at seed 12345 takes 16 on its first
/// draw (s006, s059, …).
#[test]
fn a_random_new_world_is_not_widened() {
    let Some(inst) = install() else { return };
    let loaded = crate::load::load(&inst).unwrap();
    let random = built(&loaded, &[("MAP_STYLE", 2)]);
    assert_eq!(random.sim.world.record().map, Some(16));
    assert_eq!(random.sim.world.width(), 60);
    assert!(!random.checkpoints.is_empty());
    let chosen = built(&loaded, &[("MAP_STYLE", 16)]);
    assert_eq!(chosen.sim.world.width(), 66);
}

/// **The random age is drawn ahead of the style, and both reach the
/// game.** s001's page: lobby style 5, a random age to an ending of 2.
/// The age takes the walk's first draw (7235 % 3 = 2) and the style its
/// second (31442 % 17 + 6 = 15), so the map is Warring States where the
/// same page without the random age makes New World.
#[test]
fn the_random_age_spends_the_draw_before_the_style() {
    let Some(inst) = install() else { return };
    let loaded = crate::load::load(&inst).unwrap();
    let sets = [
        ("MAP_STYLE", 5),
        ("STARTING_TECHNOLOGY", 9),
        ("ENDING_TECHNOLOGY", 2),
    ];
    let aged = built(&loaded, &sets);
    assert_eq!(aged.sim.ai.lobby.starting_technology, 2);
    assert_eq!(aged.sim.ai.lobby.starting_technology2, 1);
    assert_eq!(aged.sim.tables.setup.starting_age, 2);
    assert_eq!(aged.sim.world.record().map, Some(15));
    let plain = built(&loaded, &[("MAP_STYLE", 5), ("ENDING_TECHNOLOGY", 2)]);
    assert_eq!(plain.sim.ai.lobby.starting_technology, 0);
    assert_eq!(plain.sim.world.record().map, Some(16));
    // `GAME_RULES == 0` has put the age back to its default before it is
    // read, so nothing is drawn for it (s181 and s220's shape).
    let standard = built(
        &loaded,
        &[
            ("MAP_STYLE", 5),
            ("STARTING_TECHNOLOGY", 9),
            ("GAME_RULES", 0),
        ],
    );
    assert_eq!(standard.sim.ai.lobby.starting_technology, 0);
    assert_eq!(standard.sim.world.record().map, Some(16));
}

/// **`place_all` reads the lobby's style** (a reading: no take at seed
/// 12345 makes Himalayas). Style 9 chosen outright skips
/// `treeify_mountains`; a random style that makes it leaves
/// `info.map_style` below 6 and treeifies, so the two streams agree up to
/// the groups and part at `map.cpp` 7859.
#[test]
fn a_random_himalayas_treeifies_its_mountains() {
    let Some(inst) = install() else { return };
    let loaded = crate::load::load(&inst).unwrap();
    let seed = (1..100_000u32)
        .find(|&s| sim::mapgen::set_map::set_map(1, 1, &mut sim::combat::Rng::new(s)) == 9)
        .expect("a seed whose land style is Himalayas");
    let random = built(&loaded, &[("MAP_STYLE", 1), ("(int)seed", i64::from(seed))]);
    let chosen = built(&loaded, &[("MAP_STYLE", 9), ("(int)seed", i64::from(seed))]);
    assert_eq!(random.sim.world.record().map, Some(9));
    let at = |b: &FromLobby, line: i64| {
        b.checkpoints
            .iter()
            .find(|c| c.file == "map.cpp" && c.line == line)
            .map(|c| c.seed)
            .expect("the checkpoint")
    };
    assert_eq!(at(&random, 7854), at(&chosen, 7854));
    assert_ne!(at(&random, 7859), at(&chosen, 7859));
}
