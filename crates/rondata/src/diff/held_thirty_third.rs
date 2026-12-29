//! **Parity held out, thirty-third** (item 5362; DECISIONS 197 §3, §4;
//! `docs/RECGAME.md` §189): a start sweep, then residue 9.
//!
//! The thirty-second parted 3 of 8, the row rule's last sixteen 6 of 16:
//! the same rate. Two of its three partings were on state 0, each on a
//! setting no game had held, and a take of 255 states found each in 40 s
//! (runs 2535, 2536). A game of 24,000 states is not what finds a start
//! that parts. So the thirty-third opens on **every rule lobby no battery
//! has declared at the Huge size, each seated on the Huge map with eight
//! seats and taken to state 254** with no order but the leader's: its line
//! is the lobbies whole there, and each parting is an item.
//!
//! The first act is the lister ([`tests::the_thirty_third_s_sweep_is_every_lobby_not_yet_at_the_huge_size`]):
//! item 5317's table over all 32 batteries, with each setting's parting
//! rate beside its coverage, and each candidate asked of the recipe
//! ([`building_rule`](super::held_out::building_rule)) before it is pinned
//! (items 5317 and 5350 each asked for one). A sweep file holds no human's
//! orders, so a lobby the recipe refuses is swept all the same; the refusal
//! is what residue 9's eight must pass over.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The sweep's rows**: every rule lobby no battery has declared at the
/// Huge size, the thirty-second's eight counted (item 5362's lister), in
/// row order.
pub(crate) const SWEEP_ROWS: [usize; 41] = [
    2, 4, 7, 9, 22, 29, 34, 39, 42, 44, 47, 49, 54, 59, 62, 64, 67, 69, 74, 79, 82, 84, 87, 89, 94,
    99, 102, 104, 107, 109, 119, 122, 124, 127, 129, 134, 139, 144, 147, 149, 154,
];

/// **The sweep's files close on state 254**: 255 states, 0 to 254, the
/// pass's take of rows 19 and 160 (runs 2535, 2536).
#[cfg(test)]
pub(crate) const SWEEP_LAST: i32 = 254;

/// **The sweep's first run**: row `SWEEP_ROWS[k]` is taken as run
/// `sweep_run(k)` (runs 2539 on are item 5362's).
#[cfg(test)]
pub(crate) const SWEEP_RUN0: usize = 2539;

/// **A row retaken under another run**: row 67's first take, run2555,
/// faulted in Wine 965 times before frame 0 and its receipt refused it
/// (parked 5362a); run2580 took it again whole.
#[cfg(test)]
pub(crate) const SWEEP_RETAKEN: [(usize, usize); 1] = [(67, 2580)];

/// Row `k`'s run.
#[cfg(test)]
pub(crate) fn sweep_run(k: usize) -> usize {
    SWEEP_RETAKEN
        .iter()
        .find(|(row, _)| *row == SWEEP_ROWS[k])
        .map_or(SWEEP_RUN0 + k, |(_, run)| *run)
}

/// **Each row's score as found**, row for row with [`SWEEP_ROWS`]: the
/// lines that part, each with its first parting state, or `whole` through
/// state 254; `None` where the row has no take.
#[cfg(test)]
pub(crate) const SWEEP_FOUND: [Option<&str>; 41] = [
    Some("whole"), // row 2, run2539
    Some("whole"), // row 4, run2540
    Some("whole"), // row 7, run2541
    Some("whole"), // row 9, run2542
    Some("whole"), // row 22, run2543 (item 5378: East Meets West's sides under teams)
    Some("whole"), // row 29, run2544
    Some("whole"), // row 34, run2545
    Some("whole"), // row 39, run2546
    Some("whole"), // row 42, run2547
    Some("whole"), // row 44, run2548
    Some("whole"), // row 47, run2549
    Some("whole"), // row 49, run2550
    Some("whole"), // row 54, run2551
    Some("whole"), // row 59, run2552
    Some("whole"), // row 62, run2553
    Some("whole"), // row 64, run2554
    Some("whole"), // row 67, run2580
    Some("whole"), // row 69, run2556
    Some("whole"), // row 74, run2557
    Some("whole"), // row 79, run2558
    Some("whole"), // row 82, run2559
    Some("whole"), // row 84, run2560
    Some("whole"), // row 87, run2561
    Some("whole"), // row 89, run2562
    Some("whole"), // row 94, run2563
    Some("whole"), // row 99, run2564
    Some("whole"), // row 102, run2565
    Some("whole"), // row 104, run2566
    Some("whole"), // row 107, run2567
    Some("whole"), // row 109, run2568
    Some("whole"), // row 119, run2569
    Some("whole"), // row 122, run2570
    Some("whole"), // row 124, run2571
    Some("whole"), // row 127, run2572
    Some("whole"), // row 129, run2573
    Some("whole"), // row 134, run2574
    Some("whole"), // row 139, run2575
    Some("whole"), // row 144, run2576
    Some("whole"), // row 147, run2577
    Some("whole"), // row 149, run2578
    Some("whole"), // row 154, run2579
];

/// **The thirty-third's rows** (item 5377): residue 9's rows of
/// `lobbies_on_disk`, the rule's eight, each with
/// [`THIRTY_THIRD_EIGHTS`] on the page.
pub(crate) const THIRTY_THIRD_ROWS: [usize; 8] = [9, 29, 49, 69, 89, 109, 129, 149];

/// **The thirty-third's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const THIRTY_THIRD_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`THIRTY_THIRD_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats.
const THIRTY_THIRD_OWN: [usize; 8] = [2, 2, 2, 2, 2, 3, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`THIRTY_THIRD_ROWS`]: the Huge `mapsizes` row, 90 by 90, and a New
/// World (`MAP_STYLE` 16) at eleven tenths of it (`docs/START.md` §2, step
/// 1).
const THIRTY_THIRD_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirty-third's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const THIRTY_THIRD_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-third's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_THIRD_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirty-third's rows, as declared** (item 5377, before any file):
/// each row of [`THIRTY_THIRD_ROWS`] with [`THIRTY_THIRD_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=33`. Each is played to
/// [`THIRTY_THIRD_FRAMES`] by its fighting human as `run2582` plus its
/// place.
pub(crate) const HELD_OUT_THIRTY_THIRD: [HeldOut; 8] = [
    HeldOut {
        row: 9,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4cf88b755f6db047,
    },
    HeldOut {
        row: 29,
        capture: "gamelog-run1150-greatsahara-american-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 20; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Abraham Lincoln",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2f9e6b30680650cf,
    },
    HeldOut {
        row: 49,
        capture: "gamelog-run1251-eastindies-japanese-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x7512cec9d69f6d01,
    },
    HeldOut {
        row: 69,
        capture: "gamelog-run1317-greatlakes-persian-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 23; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Cyrus the Great",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xd7c224db9028070b,
    },
    HeldOut {
        row: 89,
        capture: "gamelog-run1379-eastindies-greek-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x862cf33b6061bf91,
    },
    HeldOut {
        row: 109,
        capture: "gamelog-run1467-greatsahara-information-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
            "flags 1; tribe 13; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xd8daa719628f889b,
    },
    HeldOut {
        row: 129,
        capture: "gamelog-run645-greatsahara-egyptian-diff4-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 7; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pharaoh Ramesses II",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x0128a715cdb3947f,
    },
    HeldOut {
        row: 149,
        capture: "gamelog-run975-greatlakes-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xaacb72f2f369e059,
    },
];

/// **The thirty-third's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_THIRD`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`THIRTY_THIRD_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`THIRTY_THIRD_WARS`].
pub(crate) const THIRTY_THIRD_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 48672, y: 1440 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 2592 })),
            Some((423, sim::Pos { x: 51360, y: 672 })),
            Some((424, sim::Pos { x: 48672, y: 480 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((425, sim::Pos { x: 51168, y: 3552 })),
            Some((437, sim::Pos { x: 48096, y: 2400 })),
            Some((437, sim::Pos { x: 48864, y: 3552 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((438, sim::Pos { x: 47904, y: 3360 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 51168, y: 4512 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52320, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4512 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 47136, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 46752, y: 480 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
            Some((419, sim::Pos { x: 54624, y: 1824 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((416, sim::Pos { x: 50208, y: 13344 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47328, y: 11232 })),
            Some((421, sim::Pos { x: 43488, y: 12000 })),
            Some((423, sim::Pos { x: 48288, y: 11040 })),
            Some((423, sim::Pos { x: 48480, y: 9120 })),
            Some((424, sim::Pos { x: 45024, y: 10080 })),
            Some((425, sim::Pos { x: 47520, y: 8160 })),
            Some((426, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((437, sim::Pos { x: 47904, y: 12192 })),
            Some((437, sim::Pos { x: 48480, y: 8160 })),
            Some((438, sim::Pos { x: 49248, y: 11232 })),
            Some((524, sim::Pos { x: 46176, y: 10464 })),
            Some((526, sim::Pos { x: 44064, y: 10080 })),
            Some((527, sim::Pos { x: 44832, y: 12000 })),
            Some((528, sim::Pos { x: 47520, y: 7200 })),
            Some((526, sim::Pos { x: 46944, y: 13152 })),
            Some((447, sim::Pos { x: 48864, y: 12192 })),
            Some((520, sim::Pos { x: 46560, y: 7392 })),
            Some((524, sim::Pos { x: 49056, y: 10080 })),
            Some((527, sim::Pos { x: 44064, y: 9120 })),
            Some((527, sim::Pos { x: 45984, y: 12960 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 49824, y: 12192 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25080, y: 61848 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25080, y: 59448 },
                    sim::Pos { x: 22680, y: 59448 },
                    sim::Pos { x: 22680, y: 61848 },
                    sim::Pos { x: 25080, y: 61848 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 21216, y: 60576 })),
            Some((437, sim::Pos { x: 21600, y: 63456 })),
            Some((437, sim::Pos { x: 20640, y: 63648 })),
            Some((437, sim::Pos { x: 23136, y: 61344 })),
            Some((521, sim::Pos { x: 19872, y: 62496 })),
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22176, y: 60384 })),
            Some((418, sim::Pos { x: 19872, y: 61344 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 23328, y: 63264 })),
            Some((521, sim::Pos { x: 23712, y: 62304 })),
            Some((526, sim::Pos { x: 21600, y: 64416 })),
            Some((527, sim::Pos { x: 19488, y: 63456 })),
            Some((528, sim::Pos { x: 20640, y: 64608 })),
            Some((417, sim::Pos { x: 23136, y: 60384 })),
            Some((417, sim::Pos { x: 24096, y: 61344 })),
            Some((418, sim::Pos { x: 19872, y: 60384 })),
            Some((419, sim::Pos { x: 21600, y: 59424 })),
            Some((420, sim::Pos { x: 18912, y: 62304 })),
            Some((423, sim::Pos { x: 18912, y: 61344 })),
            Some((419, sim::Pos { x: 18912, y: 60384 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((419, sim::Pos { x: 18528, y: 59424 })),
            Some((420, sim::Pos { x: 24288, y: 63264 })),
            Some((423, sim::Pos { x: 19680, y: 64416 })),
            Some((424, sim::Pos { x: 24672, y: 62304 })),
            Some((425, sim::Pos { x: 24096, y: 60384 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((428, sim::Pos { x: 18528, y: 63264 })),
            Some((430, sim::Pos { x: 18720, y: 64416 })),
            Some((432, sim::Pos { x: 20064, y: 65568 })),
            Some((439, sim::Pos { x: 23328, y: 65376 })),
            Some((439, sim::Pos { x: 25056, y: 61344 })),
            Some((439, sim::Pos { x: 24672, y: 64224 })),
            Some((439, sim::Pos { x: 17952, y: 62304 })),
            Some((439, sim::Pos { x: 17952, y: 61344 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 544)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 48864, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50592, y: 2784 })),
            Some((423, sim::Pos { x: 48864, y: 2976 })),
            Some((424, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 51552, y: 2592 })),
            Some((437, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((437, sim::Pos { x: 47904, y: 2784 })),
            Some((437, sim::Pos { x: 51168, y: 3744 })),
            Some((438, sim::Pos { x: 48864, y: 3936 })),
            Some((521, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((414, sim::Pos { x: 48672, y: 6240 })),
            Some((414, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((418, sim::Pos { x: 46944, y: 2400 })),
            Some((419, sim::Pos { x: 53088, y: 4320 })),
            Some((437, sim::Pos { x: 50976, y: 4704 })),
            Some((418, sim::Pos { x: 46944, y: 672 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((419, sim::Pos { x: 54624, y: 1824 })),
            Some((427, sim::Pos { x: 46944, y: 3360 })),
            Some((427, sim::Pos { x: 52128, y: 4512 })),
            Some((427, sim::Pos { x: 45984, y: 1632 })),
            Some((427, sim::Pos { x: 45984, y: 672 })),
            Some((427, sim::Pos { x: 45984, y: 2592 })),
            Some((428, sim::Pos { x: 50976, y: 5664 })),
            Some((430, sim::Pos { x: 49632, y: 5856 })),
            Some((439, sim::Pos { x: 53472, y: 288 })),
            Some((439, sim::Pos { x: 47904, y: 4704 })),
            Some((439, sim::Pos { x: 51936, y: 5472 })),
            Some((439, sim::Pos { x: 45984, y: 3552 })),
            Some((439, sim::Pos { x: 54432, y: 864 })),
            Some((439, sim::Pos { x: 53088, y: 5280 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25848, y: 63384 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 21984, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 60984 },
                    sim::Pos { x: 23448, y: 60984 },
                    sim::Pos { x: 23448, y: 63384 },
                    sim::Pos { x: 25848, y: 63384 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61536 })),
            Some((419, sim::Pos { x: 21024, y: 60576 })),
            Some((420, sim::Pos { x: 20448, y: 63072 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 21984, y: 60384 })),
            Some((425, sim::Pos { x: 23328, y: 63264 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 20448, y: 64032 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((438, sim::Pos { x: 19680, y: 61152 })),
            Some((521, sim::Pos { x: 21408, y: 63264 })),
            Some((526, sim::Pos { x: 19488, y: 63456 })),
            Some((527, sim::Pos { x: 23904, y: 61344 })),
            Some((528, sim::Pos { x: 18720, y: 62304 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((414, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22944, y: 60384 })),
            Some((417, sim::Pos { x: 24288, y: 63264 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((419, sim::Pos { x: 21600, y: 59424 })),
            Some((420, sim::Pos { x: 23904, y: 60384 })),
            Some((423, sim::Pos { x: 22560, y: 59424 })),
            Some((424, sim::Pos { x: 18720, y: 61344 })),
            Some((427, sim::Pos { x: 20448, y: 64992 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((428, sim::Pos { x: 18720, y: 60384 })),
            Some((430, sim::Pos { x: 23328, y: 65568 })),
            Some((432, sim::Pos { x: 20448, y: 65952 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 45624, y: 10392 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 45624, y: 12792 },
                    sim::Pos { x: 48024, y: 12792 },
                    sim::Pos { x: 48024, y: 10392 },
                    sim::Pos { x: 45624, y: 10392 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((416, sim::Pos { x: 50208, y: 13344 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 45984, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47520, y: 11232 })),
            Some((421, sim::Pos { x: 43488, y: 12000 })),
            Some((423, sim::Pos { x: 48480, y: 9120 })),
            Some((423, sim::Pos { x: 48480, y: 11040 })),
            Some((424, sim::Pos { x: 47520, y: 8160 })),
            Some((425, sim::Pos { x: 44832, y: 10080 })),
            Some((426, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45216, y: 11232 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45984, y: 12192 })),
            Some((437, sim::Pos { x: 47904, y: 12192 })),
            Some((438, sim::Pos { x: 48480, y: 8160 })),
            Some((525, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48864, y: 12000 })),
            Some((527, sim::Pos { x: 45024, y: 12192 })),
            Some((528, sim::Pos { x: 47520, y: 7200 })),
            Some((526, sim::Pos { x: 43872, y: 10080 })),
            Some((447, sim::Pos { x: 44256, y: 11040 })),
            Some((520, sim::Pos { x: 49440, y: 11040 })),
            Some((525, sim::Pos { x: 46560, y: 7584 })),
            Some((526, sim::Pos { x: 46944, y: 13152 })),
            Some((527, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((534, sim::Pos { x: 45984, y: 13152 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 44856, y: 11160 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 44856, y: 13560 },
                    sim::Pos { x: 47256, y: 13560 },
                    sim::Pos { x: 47256, y: 11160 },
                    sim::Pos { x: 44856, y: 11160 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 46944, y: 11232 })),
            Some((418, sim::Pos { x: 47328, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10464 })),
            Some((423, sim::Pos { x: 45984, y: 11424 })),
            Some((424, sim::Pos { x: 47904, y: 11424 })),
            Some((425, sim::Pos { x: 47520, y: 8352 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((437, sim::Pos { x: 45024, y: 9504 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 49056, y: 11040 })),
            Some((437, sim::Pos { x: 45024, y: 11424 })),
            Some((438, sim::Pos { x: 45984, y: 12384 })),
            Some((522, sim::Pos { x: 45984, y: 9120 })),
            Some((526, sim::Pos { x: 47904, y: 12384 })),
            Some((527, sim::Pos { x: 48480, y: 7968 })),
            Some((528, sim::Pos { x: 48864, y: 12000 })),
            Some((529, sim::Pos { x: 47520, y: 7392 })),
            Some((530, sim::Pos { x: 44064, y: 10080 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 46560, y: 7200 })),
            Some((533, sim::Pos { x: 45024, y: 12384 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((534, sim::Pos { x: 45984, y: 13344 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((534, sim::Pos { x: 47904, y: 13344 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((534, sim::Pos { x: 48480, y: 7008 })),
            Some((534, sim::Pos { x: 49824, y: 12000 })),
            Some((534, sim::Pos { x: 48864, y: 12960 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 49464, y: 2712 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 49464, y: 5112 },
                    sim::Pos { x: 51864, y: 5112 },
                    sim::Pos { x: 51864, y: 2712 },
                    sim::Pos { x: 49464, y: 2712 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 49248, y: 1632 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 48864, y: 672 })),
            Some((423, sim::Pos { x: 51360, y: 2592 })),
            Some((424, sim::Pos { x: 48864, y: 2976 })),
            Some((425, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 47904, y: 2016 })),
            Some((437, sim::Pos { x: 49824, y: 2784 })),
            Some((437, sim::Pos { x: 51360, y: 3552 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((437, sim::Pos { x: 47904, y: 2976 })),
            Some((438, sim::Pos { x: 48864, y: 3936 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 52320, y: 3360 })),
            Some((527, sim::Pos { x: 51168, y: 4512 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 47904, y: 3936 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 52320, y: 4320 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50016, y: 4128 })),
            Some((418, sim::Pos { x: 46944, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45984, y: 480 })),
            Some((418, sim::Pos { x: 53280, y: 4320 })),
            Some((418, sim::Pos { x: 49824, y: 5856 })),
            Some((418, sim::Pos { x: 52896, y: 5280 })),
            Some((418, sim::Pos { x: 54240, y: 4704 })),
        ],
        trains: &[
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
            Some((2006, 61)),
            Some((2006, 59)),
        ],
        researches: &[
            Some((2005, 551)),
            Some((2005, 552)),
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
];

/// **The war each row's file carries** (item 5377), row for row with
/// [`THIRTY_THIRD_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_THIRTY_THIRD_OUT`, item 5377's drafts of 2026-12-18)
/// and held against each file. Every row carries one.
pub(crate) const THIRTY_THIRD_WARS: [Option<(usize, u64)>; 8] = [
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 9
    Some((108, 0x900946ab861cb3ee)), // row 29
    Some((151, 0x76254a11cb9d6306)), // row 49
    Some((153, 0x0393e0aa778fed25)), // row 69
    Some((58, 0xe168972529593977)),  // row 89
    Some((182, 0xddcbb77c3c06ee54)), // row 109
    Some((19, 0xe3a2accd363c1c44)),  // row 129
    Some((128, 0x1124a15695c6d376)), // row 149
];

/// **The thirty-third's pins**, row for row with [`THIRTY_THIRD_ROWS`]:
/// `None` while a row is untaken (item 5377's declaration).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the seventeenth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const THIRTY_THIRD_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2582: row 9
    Some(super::held_out::FirstScore {
        last: Some(17052),
        found: super::held_out::Score {
            states: 17053,
            agreed: [
                17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2583: row 29
    Some(super::held_out::FirstScore {
        last: Some(14871),
        found: super::held_out::Score {
            states: 14872,
            agreed: [
                14241, 14248, 14872, 14241, 14254, 14237, 14241, 14250, 14261, 14872, 14872, 14243,
            ],
            first: &[
                ("units", (14241, Some(2485270571), 2209160820)),
                ("builds", (14248, Some(3450175610), 3289874573)),
                ("ammo", (14241, Some(2892361239), 3301830588)),
                ("deaths", (14254, Some(1283847771), 2081277461)),
                ("groups", (14237, Some(1278327301), 156613226)),
                ("guys", (14241, Some(2446347373), 3889581390)),
                ("leaders", (14247, Some(1169870615), 2226573078)),
                ("cities", (14261, Some(641048781), 2126946586)),
                ("world", (14243, Some(2659075104), 854607035)),
            ],
            over: None,
        },
        // Item 5382 (`docs/RECGAME.md` §194): `Group::get_num`'s arm for four
        // or more and `normalize` drop a member on the slot's `+8 & 1`, not
        // its hits, so who 4's group 259 keeps `o` 42, open at `health` -10
        // after its rescale on 14237, at `num` 88: groups agreeing 14237 ->
        // 14253 (first 14248); the row parts on 14241 (units, ammo, guys).
        // Item 5393 (`docs/RECGAME.md` §195): three more readers of the slot's
        // bit, each on that unit: the collision chain walk (14241, who 4's
        // `o` 122 `collide_o` -1 against 42), `Groups::process`'s prune of an
        // army's list (14276, group 259 `num` 87 against 88) and
        // `is_attacking_near` (14286, who 4's `o` 10 `pause` 0 against 15).
        // The row parts on 14317 (ammo, groups, guys, units); goods lose
        // their whole line, 14872 -> 14860 agreeing, first 14457.
        // Item 5398 (`docs/RECGAME.md` §195): four more readers of the slot's
        // bit, on the same unit: `Army::normalize`'s `Group::normalize`, the
        // formation's and the actions' member tests, `Group::add` and the
        // siege sub-group's two loops. On 14317 group 259 `num` ours 87,
        // original 88, and `o` 42's `flags` ours 0x81 (the attack latch),
        // original 1, `orders.count` 1 against 0: the original keeps it in the
        // army and its order clears it. The row parts on 14318 (groups,
        // units); goods 14860 -> 14864 agreeing, first 14461.
        // Item 5401 (`docs/RECGAME.md` §195.2): twenty more readers of the
        // slot's bit at their addresses, and `Group::add`'s append with no
        // liveness test, its caller's (`process_group`) test in the harness.
        // The row still parts on 14318 (units, groups), ours' sums moved:
        // who 4's `o` 42, idle, now joins its army's group 256 through
        // `Army::add_unit` (num ours 9, original 8); the original's own near
        // search names who 5's `o` 112 (ours who 7's building 2030) and it
        // attacks, in group 259. Goods 14864 -> 14574 agreeing, first 14461.
        // Item 5412 (`docs/RECGAME.md` §195.3): `Object::get_army`'s
        // `GroupData::member(o, who, 1)` asks the slot's bit, so `o` 42 is
        // still its army's and `add_to_army` returns at its head. Groups
        // agreeing 14318 -> 14387 (first 14382); goods 14574 -> 14864
        // agreeing. Units still part on 14318, one range: `o` 42's attack
        // target, ours who 7's building 2030, original who 5's `o` 112, with
        // `near_o` 112 on both: the search's scoring, not its nearest.
        // Item 5434 (`docs/RECGAME.md` §199): the search agrees (item 5426's
        // packet); `Group::target_opportunity@007107d0:51` admits a member on
        // the slot's bit, so `4/43`'s call reaches `o` 42 (health −10, open)
        // and its order goes to who 5's `o` 112. Units 14318 -> 14346
        // agreeing (first 14346); builds 14357 -> 14356, groups 14387 ->
        // 14379 (first 14382 -> 14366), cities 14395 -> 14383 agreeing.
        // Item 5436 (`docs/RECGAME.md` §199), on item 5431's
        // `UnitData::is_corner` gate (the slot's bit): `4/122` slips past
        // `o` 42's corner on 14,345. Units 14346 -> 14573, builds 14356 ->
        // 14622, ammo 14346 -> 14618, deaths 14355 -> 14634, groups 14379 ->
        // 14627 (first 14622), guys 14346 -> 14612, leaders 14347 -> 14621,
        // cities 14383 -> 14630, world 14346 -> 14401 agreeing; goods whole.
        // Item 5440 (`docs/RECGAME.md` §199): `calc_danger@00732d10`'s unit
        // pass asks the slot's bit (vslot `+0x8`), so `o` 42 (open past its
        // hits) weighs 220 at half-cell (19, 39) on the 14,400 rebuild:
        // `danger[v][1774]` viewers 0–3 ours 644 against 754, 5 and 7 ours
        // 1,195 against 1,415. World 14401 -> 14614 agreeing.
        // Item 5444 (`docs/RECGAME.md` §199): `Group::action_move_near`'s
        // tail invert (`0070696f`) asks the slot's bit (vslot `+8`), so
        // `o` 42's five legs of the 14,573 group move are turned over:
        // `path[0]` (25433, 66657) flags 1, `path[4]` (29262, 63592)
        // tolerance 384, as the original's (ours had them goal-last). Units
        // 14573 -> 14612 agreeing; the rest hold.
        // Item 5450 (`docs/RECGAME.md` §199): `SpellType::cast_pack@00670be0`
        // asks the slot's bit (vslot `+8`), so `o` 42 (open at −10) packs on
        // 14,612: `unit_masks` 331,786 -> 856,074, `mylos` 16 -> 4, `gpiece`
        // 222 -> 6558, as the original's. Units 14612 -> 14616, builds 14622
        // -> 14661, ammo 14618 -> 14650, deaths 14634 -> 14656, groups 14627
        // -> 14657, guys 14612 -> 14648, leaders 14621 -> 14651, cities 14630
        // -> 14669 (first 14665), world 14614 -> 14635 (first 14616)
        // agreeing.
        // Item 5451 (`docs/RECGAME.md` §199): `Unit::set_new_location@005f8d20`
        // relinks on `is_on_map` alone and `move_unit`'s caller asks no
        // liveness, so `o` 42 (open at −10) crosses world cell (38, 79) to
        // (38, 80) on 14,616 and heads cell 7238 (`cell` byte 8 0xba ->
        // 0x2a; `4/43`'s `down` 42 -> −1, `4/186`'s `up` −1 -> 42) with its
        // disc. The first parting 14616 (units, world) -> 14618 (units:
        // `4/187`'s `unit_masks` and `order.move.dest`). Every later line
        // falls: builds 14661 -> 14621, ammo 14650 -> 14619, deaths 14656
        // -> 14619, groups 14657 -> 14623, guys 14648 -> 14619, leaders
        // 14651 -> 14626, cities 14669 -> 14631, world 14635 -> 14620
        // agreeing.
        // Item 5452 (`docs/RECGAME.md` §199): `resolve_unit_collision@005f9d30`
        // reads its collider off the raw slot past step 1 (`:257`), so
        // `4/187`, blocked by `o` 42 (open at −10, moving) on 14,618,
        // takes the wait arm: `unit_masks` 262,157 -> 262,221 (`0x40`) and
        // `order.move.dest` 0 -> 1, as the original's. The row is whole:
        // every line agreeing to 14,872.
        moved: Some(super::held_out::Score {
            states: 14872,
            agreed: [14872; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2584: row 49
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2585: row 69
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2586: row 89
    Some(super::held_out::FirstScore {
        last: Some(10070),
        found: super::held_out::Score {
            states: 10071,
            agreed: [
                10071, 10071, 10071, 10071, 10071, 10071, 10071, 10071, 10071, 10071, 10071, 10071,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2587: row 109
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2588: row 129
    Some(super::held_out::FirstScore {
        last: Some(7331),
        found: super::held_out::Score {
            states: 7332,
            agreed: [
                3744, 3753, 7332, 5319, 3859, 3749, 3744, 3745, 3763, 4131, 4431, 3744,
            ],
            first: &[
                ("units", (3744, Some(3894114185), 2997513364)),
                ("builds", (3753, Some(1459329366), 4156069731)),
                ("ammo", (3747, Some(476845206), 3707835402)),
                ("deaths", (3859, Some(1), 834145033)),
                ("groups", (3749, Some(2035922761), 209303370)),
                ("guys", (3744, Some(1851882850), 1082622370)),
                ("leaders", (3745, Some(1369228104), 244564984)),
                ("cities", (3750, Some(2820893561), 1087466182)),
                ("items", (4131, Some(3252977246), 3345251950)),
                ("goods", (4179, Some(992057562), 2287114298)),
                ("world", (3744, Some(2836090472), 956976701)),
            ],
            over: Some(6010),
        },
        // Item 5381 (`docs/RECGAME.md` §193): `come_out`'s enemy-unit arm.
        // who 0's Citizen `o` 16, out onto a point `3/14` holds, takes
        // `add_attack_order(3/14, QUEUE_LAST, 0, 0)` and no move: on 3,744
        // its order is type 10, flags 0 in both (ours held type 1, flags 4,
        // a move to (46152, 10488)). Units, guys and world 3,744 -> 7,332,
        // every other line with them, and ours' end 6,010 -> none: the row
        // whole to the original's close on 7,331.
        moved: Some(super::held_out::Score {
            states: 7332,
            agreed: [7332; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2589: row 149
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The thirty-third's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_THIRD_SCORES`] alone. Item 5377's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const THIRTY_THIRD_LINE: (usize, usize) = super::held_out::line_of(&THIRTY_THIRD_SCORES);

/// **The thirty-third battery** (item 5377; DECISIONS 179 §4, 188 §3), a
/// `Battery` from its declaration, so the fold, the seam walk, the game-end
/// walk, the as-found strata, the open line and `tools/repin_held.py`
/// (residue 9 by run) read it as they read the thirty-two. Item 5377
/// mints every file; row `k` is `run2582 + k`.
pub(crate) const THIRTY_THIRD: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, thirty-third",
    item: 5377,
    run: 2582,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_THIRD,
    scores: &THIRTY_THIRD_SCORES,
    scores_name: "THIRTY_THIRD_SCORES",
    line: THIRTY_THIRD_LINE,
    frames: THIRTY_THIRD_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::{BATTERIES, Battery};
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_second::THIRTY_SECOND_EIGHTS;
    use crate::diff::held_thirty_second::tests::{
        RULES, Setting, at_huge, counts, read_declared, read_on_disk, settings,
    };
    use std::collections::{BTreeMap, BTreeSet};

    /// The last round [`building_rule`](super::super::held_out::building_rule)
    /// plans to, the thirty-second's: the recipe asked of a candidate is the
    /// one its battery would play.
    const ROUND_LAST: i32 = crate::diff::held_thirty_second::THIRTY_SECOND_ROUND_LAST;

    /// **A row's seats as its lobby stands**, before the Huge additions:
    /// the first half of [`seated_page`](super::super::held_sixteenth::seated_page).
    fn own_seats(d: &Desk, row: usize) -> Result<usize, String> {
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[row].block).ok_or("the row's block")?;
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster)?;
        }
        Ok(c.seats.len())
    }

    /// One declared game: its row, whether at the Huge size, whether it
    /// parted as found (taken and scored), and its settings.
    struct Game {
        row: usize,
        huge: bool,
        parted: Option<bool>,
        settings: BTreeSet<Setting>,
    }

    /// **The batteries the sweep's lister counts: those before the
    /// thirty-third** (item 5377's declaration), as the thirty-second's
    /// lister counts those before it. Counted with residue 9's eight, it
    /// would read them as declared at the Huge size and sweep 33 lobbies.
    fn before() -> &'static [&'static Battery] {
        let k = BATTERIES
            .iter()
            .position(|b| b.label == THIRTY_THIRD.label)
            .unwrap_or(BATTERIES.len());
        &BATTERIES[..k]
    }

    /// Every game the 32 batteries before the thirty-third declare, the
    /// thirty-second's eight among them.
    fn games() -> Vec<Game> {
        let mut out = Vec::new();
        for b in before() {
            let b: &Battery = b;
            for (k, h) in b.table.iter().enumerate() {
                let r = read_declared(h.info, h.players);
                out.push(Game {
                    row: h.row,
                    huge: r.info.get("MAP_SIZE").is_some_and(|s| s == "5"),
                    parted: b.scores[k].as_ref().map(|p| !p.found.first.is_empty()),
                    settings: settings(&r),
                });
            }
        }
        out
    }

    /// **The lister** (item 5362's first act; DECISIONS 197 §3): the
    /// coverage table of item 5317's lister over all 32 batteries, each
    /// setting's parting rate beside it, then every candidate (a rule lobby
    /// no battery has declared at the Huge size) seated there with eight
    /// seats and asked of the recipe. Each candidate's line names its own
    /// seats, the settings no Huge game holds, its settings' highest parting
    /// rate, and the recipe's answer.
    ///
    /// The pin is [`SWEEP_ROWS`] (every candidate: the sweep holds no
    /// human's orders, so a refusal does not keep a lobby out of it) and
    /// [`SWEEP_REFUSED`], what residue 9's declaration must pass over.
    #[test]
    fn the_thirty_third_s_sweep_is_every_lobby_not_yet_at_the_huge_size() {
        let games = games();
        assert_eq!(games.len(), 8 * before().len(), "eight a battery");
        assert_eq!(
            before().len(),
            32,
            "the thirty-two declared before the thirty-third"
        );
        let Some(d) = desk() else { return };

        let played_huge: BTreeSet<usize> = games.iter().filter(|g| g.huge).map(|g| g.row).collect();
        let played: BTreeSet<usize> = games.iter().map(|g| g.row).collect();
        let all = counts(games.iter().map(|g| &g.settings));
        let huge = counts(games.iter().filter(|g| g.huge).map(|g| &g.settings));
        let mut parted: BTreeMap<Setting, (usize, usize)> = BTreeMap::new();
        for g in &games {
            if let Some(p) = g.parted {
                for s in &g.settings {
                    let e = parted.entry(s.clone()).or_insert((0, 0));
                    e.0 += usize::from(p);
                    e.1 += 1;
                }
            }
        }
        let candidates: Vec<(usize, BTreeSet<Setting>)> = d
            .lobbies
            .iter()
            .enumerate()
            .filter(|(row, _)| !played_huge.contains(row))
            .map(|(row, l)| (row, at_huge(&read_on_disk(&l.lines))))
            .collect();
        let cand = counts(candidates.iter().map(|(_, s)| s));

        let mut lines = vec![format!(
            "The lister: {} games declared ({} at the Huge size, {} rows), {} rule lobbies, \
             {} never declared, {} candidates not yet at the Huge size",
            games.len(),
            games.iter().filter(|g| g.huge).count(),
            played_huge.len(),
            d.lobbies.len(),
            d.lobbies.len() - played.len(),
            candidates.len()
        )];
        lines.push(String::new());
        lines.push(format!(
            "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>6} | {:>10} |",
            "setting", "value", "games", "huge", "parted/taken", "rate", "candidates"
        ));
        let keys: BTreeSet<&Setting> = all.keys().chain(cand.keys()).collect();
        let mut by_dim: BTreeMap<&str, Vec<&Setting>> = BTreeMap::new();
        for k in &keys {
            by_dim.entry(k.0.as_str()).or_default().push(k);
        }
        let rate = |k: &Setting| -> Option<(usize, usize)> {
            parted.get(k).copied().filter(|&(_, t)| t > 0)
        };
        for (dim, ks) in &by_dim {
            if ks.len() == 1 && RULES.contains(dim) {
                continue;
            }
            for k in ks {
                let (p, t) = rate(k).unwrap_or((0, 0));
                lines.push(format!(
                    "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>5}% | {:>10} |",
                    dim,
                    k.1,
                    all.get(*k).copied().unwrap_or(0),
                    huge.get(*k).copied().unwrap_or(0),
                    format!("{p}/{t}"),
                    (100 * p).checked_div(t).unwrap_or(0),
                    cand.get(*k).copied().unwrap_or(0),
                ));
            }
        }

        // Each candidate, seated and asked of the recipe.
        lines.push(String::new());
        lines.push(
            "The candidates (row, own seats, settings no Huge game holds, its settings' highest \
             parting rate of those taken five times or more, the recipe):"
                .into(),
        );
        let mut rows = Vec::new();
        let mut refused = Vec::new();
        let mut seats_print = Vec::new();
        for (row, s) in &candidates {
            let own = own_seats(&d, *row).unwrap_or_else(|why| panic!("row {row}: {why}"));
            let c = crate::diff::held_sixteenth::seated_page(
                &d.roster,
                &d.lobbies,
                *row,
                &THIRTY_SECOND_EIGHTS,
                own,
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let (b, _) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (90, 90),
                "row {row}: the Huge map's extent"
            );
            let recipe = super::super::held_out::building_rule(&b, ROUND_LAST);
            let new: Vec<String> = s
                .iter()
                .filter(|x| huge.get(*x).copied().unwrap_or(0) == 0)
                .map(|x| format!("{} {}", x.0, x.1))
                .collect();
            let top = s
                .iter()
                .filter(|x| !(RULES.contains(&x.0.as_str()) && by_dim[x.0.as_str()].len() == 1))
                .filter_map(|x| rate(x).filter(|&(_, t)| t >= 5).map(|r| (r, x)))
                .max_by_key(|((p, t), _)| (100 * p / t, *t))
                .map_or("-".to_string(), |((p, t), x)| {
                    format!("{} {} {p}/{t}", x.0, x.1)
                });
            lines.push(format!(
                "row {row:>3} ({}, own {own}): new {} | top {top} | {}",
                d.lobbies[*row].captures[0],
                if new.is_empty() {
                    "-".to_string()
                } else {
                    new.join(", ")
                },
                match &recipe {
                    Ok(_) => "seats a human".to_string(),
                    Err(why) => format!("refused: {why}"),
                }
            ));
            let tribes: Vec<String> = THIRTY_SECOND_EIGHTS
                .tribes
                .iter()
                .skip(own.saturating_sub(2))
                .map(|t| format!("--seat {t}"))
                .collect();
            seats_print.push(format!(
                "SWEEP {row:03} {} {}",
                d.lobbies[*row].captures[0],
                tribes.join(" ")
            ));
            if let Err(why) = recipe {
                refused.push((*row, why));
            }
            rows.push(*row);
        }
        lines.extend(seats_print);
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(rows, SWEEP_ROWS.to_vec(), "the sweep's rows\n{print}");
        let want: Vec<(usize, String)> = SWEEP_REFUSED
            .iter()
            .map(|(r, w)| (*r, w.to_string()))
            .collect();
        assert_eq!(refused, want, "the recipe's refusals\n{print}");
    }

    /// **The lobbies the recipe refuses at the Huge size** (the lister's
    /// print): residue 9's declaration passes over any of its rows here.
    /// Row 22 (East Meets West under teams) stood here on `slot 0 has no
    /// unit 0` while its map was refused; item 5378 composes it, and the
    /// recipe takes it.
    pub(crate) const SWEEP_REFUSED: [(usize, &str); 1] =
        [(119, "no clear Farm site near the capital")];

    /// Row `row`'s sweep file's name under `~/ron-golden/recordings`.
    fn file_name(row: usize) -> String {
        format!("item5362-row{row:03}-start{SWEEP_LAST}.rcx")
    }

    /// **The sweep's files are minted** from the client's idle drafts
    /// (opt-in by `RON_SWEEP_DRAFTS=<dir>` and `RON_SWEEP_OUT=<dir>`; a
    /// draft is `row<NNN>.rcx`, the client's `--record --headless
    /// --page-of <capture> --set MAP_SIZE=5` with the lister's `--seat`s
    /// and four teams of two): each keeps the draft's start and its frame-0
    /// leader package, and closes on [`SWEEP_LAST`] with no order between.
    #[test]
    fn the_sweep_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SWEEP_DRAFTS"),
            std::env::var_os("RON_SWEEP_OUT"),
        ) else {
            eprintln!("skipping: RON_SWEEP_DRAFTS and RON_SWEEP_OUT name nothing");
            return;
        };
        for row in SWEEP_ROWS {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            rec.packages =
                crate::recgame::minted_packages(leader, &[], SWEEP_LAST).expect("the mint");
            let path = std::path::Path::new(&out).join(file_name(row));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// Where row `k`'s file and take sit.
    fn sweep_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let rcx = crate::testenv::experiment(
            &home.join("ron-golden/recordings"),
            &file_name(SWEEP_ROWS[k]),
        );
        let run = home.join(format!("ron-golden/run{}", sweep_run(k)));
        let map = std::fs::read_dir(&run)
            .ok()
            .and_then(|d| {
                d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                    p.file_name()
                        .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
                })
            })
            .unwrap_or_else(|| run.join("map-0"));
        (rcx, crate::testenv::experiment(&map, "rontrace.log"))
    }

    /// A score as [`SWEEP_FOUND`] writes it.
    fn found(score: &crate::checksum::playback::Score) -> String {
        let parts: Vec<String> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|(state, _, _)| format!("{} {state}", l.0)))
            .collect();
        if parts.is_empty() {
            "whole".to_string()
        } else {
            parts.join(", ")
        }
    }

    /// **The sweep scores as found**: each taken row's file against its
    /// run's take, every state to [`SWEEP_LAST`], by
    /// `checksum::playback`'s twelve lines. A take with no pin is red and
    /// prints the pin; a row with no take or file skips and says so.
    /// `RON_SWEEP_ROWS=<row,row>` scores those rows alone.
    #[test]
    fn the_sweep_scores_as_found() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let only: Option<Vec<usize>> = std::env::var("RON_SWEEP_ROWS")
            .ok()
            .map(|v| v.split(',').filter_map(|r| r.trim().parse().ok()).collect());
        let mut wrong = Vec::new();
        for (k, &row) in SWEEP_ROWS.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&row)) {
                continue;
            }
            let (Some(rcx), Some(take)) = sweep_paths(k) else {
                eprintln!(
                    "skipping: row {row} has no file or no run{} take",
                    sweep_run(k)
                );
                continue;
            };
            let score = match crate::checksum::playback::compare_until(
                inst.root(),
                &rcx,
                &take,
                Some(SWEEP_LAST),
            ) {
                Ok(s) => s,
                Err(e) => {
                    wrong.push(format!("row {row} run{}: not scored: {e}", sweep_run(k)));
                    continue;
                }
            };
            let got = found(&score);
            eprintln!(
                "SWEEP row {row} run{}: states {} {got}",
                sweep_run(k),
                score.states
            );
            if score.states != (SWEEP_LAST + 1) as u32 {
                wrong.push(format!("row {row}: {} states, not 255", score.states));
            }
            if SWEEP_FOUND[k] != Some(got.as_str()) {
                wrong.push(format!(
                    "row {row}: SWEEP_FOUND[{k}] = Some({got:?}), pinned {:?}",
                    SWEEP_FOUND[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The sweep's line, from its pins alone**: the rows whole through
    /// state 254 of those taken.
    #[test]
    fn the_sweep_line_reads_as_pinned() {
        let taken = SWEEP_FOUND.iter().flatten().count();
        let whole = SWEEP_FOUND
            .iter()
            .flatten()
            .filter(|f| **f == "whole")
            .count();
        eprintln!(
            "Start sweep: {whole} of {taken} lobbies whole to state {SWEEP_LAST} · {taken} of {} taken",
            SWEEP_ROWS.len()
        );
        assert!(whole <= taken && taken <= SWEEP_ROWS.len());
    }

    /// **The thirty-third's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-third's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_THIRD`].
    fn battery_paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_THIRD, k)
    }

    /// Row `k`'s recording's name.
    fn battery_file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_THIRD_FRAMES}.rcx",
            THIRTY_THIRD.item_of(k),
            THIRTY_THIRD_ROWS[k]
        )
    }

    /// **The thirty-third declaration** (item 5377's first act, before any
    /// file): each row of [`THIRTY_THIRD_ROWS`] with [`THIRTY_THIRD_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`THIRTY_THIRD_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`THIRTY_THIRD_HUMANS`]. `RON_HELD_OUT_PRINT=33`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_third_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "33");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in THIRTY_THIRD_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &THIRTY_THIRD_EIGHTS,
                THIRTY_THIRD_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                THIRTY_THIRD_EIGHTS.teams.to_vec(),
                "row {row}: four teams of two"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 5; "),
                "row {row}: the Huge map: {info}"
            );
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_THIRD_EXTENTS[k], THIRTY_THIRD_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_THIRD_ROUND_LAST);
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    d.lobbies[row].captures[0],
                    players
                        .iter()
                        .map(|p| format!("            {p:?},\n"))
                        .collect::<String>()
                ));
                humans.push(match &got {
                    Ok(h) => format!(
                        "    {},",
                        super::super::held_out::as_rust(&format!("{h:?}"))
                    ),
                    Err(why) => format!("    // row {row} refused: {why}"),
                });
                continue;
            }
            let want = &HELD_OUT_THIRTY_THIRD[k];
            assert_eq!(
                (
                    row,
                    d.lobbies[row].captures[0].as_str(),
                    info.as_str(),
                    players,
                    digest
                ),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby the rule named, seated"
            );
            assert_eq!(
                got,
                Ok(THIRTY_THIRD_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_THIRD: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_THIRD_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 9's eight are the thirty-third's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the seventeenth
    /// battery's (the Standard map's), whose rows these are at another
    /// size. Residue 9 has no ninth: row 169 is past `Start:`'s lobbies.
    ///
    /// **It passes over the lobbies the recipe refuses at the Huge size**
    /// ([`SWEEP_REFUSED`], row 119, and row 22 until item 5378; DECISIONS
    /// 197 §3): none is
    /// residue 9's, so the rule's eight stand whole, and every one of them
    /// was swept whole to state 254 ([`SWEEP_FOUND`]).
    #[test]
    fn residue_9_s_eight_are_the_thirty_third_s_rows() {
        let rule: Vec<usize> = (0..8)
            .map(|j| 9 + 20 * j)
            .filter(|r| SWEEP_REFUSED.iter().all(|(refused, _)| refused != r))
            .collect();
        assert_eq!(THIRTY_THIRD_ROWS.to_vec(), rule);
        for row in THIRTY_THIRD_ROWS {
            let k = SWEEP_ROWS.iter().position(|r| *r == row);
            assert_eq!(
                k.and_then(|k| SWEEP_FOUND[k]),
                Some("whole"),
                "row {row}: swept whole to state {SWEEP_LAST}"
            );
        }
        const { assert!(crate::diff::START_LOBBIES <= 169, "no row 169") };
        for (k, h) in HELD_OUT_THIRTY_THIRD.iter().enumerate() {
            assert_eq!(h.row, THIRTY_THIRD_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_seventeenth::SEVENTEENTH.table[k].row,
                "the seventeenth battery's row {k}"
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_THIRD_HUMANS[k],
            THIRTY_THIRD_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-third's files are minted** (item 5377): opt-in by
    /// `RON_THIRTY_THIRD_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_THIRTY_THIRD_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's with [`TOGGLE`]'s pair, and [`WAR`], from
    /// round 1), closing on
    /// [`THIRTY_THIRD_FRAMES`], never over a file. Each row's war prints
    /// as its [`THIRTY_THIRD_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_thirty_third_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_THIRD_DRAFTS"),
            std::env::var_os("RON_THIRTY_THIRD_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_THIRD_DRAFTS and RON_THIRTY_THIRD_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_THIRD_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_THIRD_ROUND_LAST),
                Ok(THIRTY_THIRD_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_THIRD_HUMANS[k],
                THIRTY_THIRD_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: THIRTY_THIRD_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_THIRD_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirty-third's war, measured on the drafts** (DECISIONS 188 §3,
    /// item 5377's declaration): opt-in by `RON_WAR_MEASURE=<dir>`, the
    /// mint's drafts. Each row's file is walked once, [`WAR`] with
    /// [`TOGGLE`], and printed as the twenty-eighth's
    /// `a_war_s_shape_is_measured_on_the_drafts` prints a shape: the war's
    /// packages by kind, its marches and their soldiers, how many are sent
    /// while the computers' AI is on (read off the file's own toggles), and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_THIRD_WARS`] is the pin.
    #[test]
    fn the_thirty_third_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_THIRD_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_THIRD_HUMANS[k],
                THIRTY_THIRD_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let toggles: Vec<i32> = w
                .orders
                .iter()
                .filter(|(_, _, c)| c.as_slice() == [Command::CheatAiToggle])
                .map(|o| o.0)
                .collect();
            let ai_on = |f: i32| toggles.iter().filter(|&&t| t <= f).count() % 2 == 0;
            let added = war_of(k, &w.orders);
            let (mut research, mut placed, mut levies) = (0, 0, 0);
            let mut marches: Vec<(i32, usize)> = Vec::new();
            for (f, _, cmds) in &added {
                match cmds.as_slice() {
                    [Command::Group { objects, .. }, Command::MoveTo { .. }] => {
                        marches.push((*f, objects.len()))
                    }
                    [_, Command::QueueUp { unit, .. }] if *unit == crate::script::ART_OF_WAR => {
                        research += 1
                    }
                    [_, Command::QueueUp { .. }] => levies += 1,
                    [_, Command::Build { .. }] => placed += 1,
                    other => panic!("row {row}: a war package of no kind: {other:?}"),
                }
            }
            let live = marches.iter().filter(|&&(f, _)| ai_on(f)).count();
            eprintln!(
                "WAR row {row} from {} levy {} toggles {toggles:?}: packages {} · research {research} · placed {placed} · levies {levies} · marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} · idle {} · over {:?}",
                WAR.from,
                WAR.levy,
                added.len(),
                marches.len(),
                live,
                marches.iter().map(|m| m.1).sum::<usize>(),
                marches.iter().map(|m| m.1).max().unwrap_or(0),
                marches.first().map(|m| m.0),
                marches.last().map(|m| m.0),
                w.idle.len(),
                w.over,
            );
        }
    }

    /// **The thirty-third's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders with [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTY_THIRD_WARS`] pins it), and the closing package on
    /// [`THIRTY_THIRD_FRAMES`].
    #[test]
    fn the_thirty_third_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_THIRTY_THIRD.iter().enumerate() {
            let (Some(rcx), _) = battery_paths(k) else {
                eprintln!("skipping: no {}", battery_file_name(k));
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            assert_eq!(
                (
                    rec.options[size],
                    rec.options[crate::recgame::PLAYERS_OPTION]
                ),
                (5, 7),
                "row {}: the Huge map, eight seats",
                held.row
            );
            let active: Vec<_> = rec.slots.iter().filter(|s| s.active()).collect();
            assert_eq!(active.len(), held.players.len(), "row {}: seats", held.row);
            for (slot, row) in active.iter().zip(held.players) {
                let got = [
                    i64::from(slot.flags),
                    i64::from(slot.tribe),
                    i64::from(slot.who),
                    i64::from(slot.team),
                    i64::from(slot.handicap),
                    i64::from(slot.play),
                ];
                let want = ["flags", "tribe", "who", "team", "handicap", "play"]
                    .map(|key| field(row, key));
                assert_eq!(got, want, "row {}: {row}", held.row);
            }
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let war = war_of(k, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders_with(
                    &THIRTY_THIRD_HUMANS[k],
                    THIRTY_THIRD_ROUND_LAST,
                    TOGGLE
                ),
                "row {}: the building human's orders",
                held.row
            );
            let from = super::super::held_out::ROUND_EVERY * WAR.from;
            assert!(
                war.iter().all(|(f, p, _)| *f >= from && *p == 0),
                "row {}: the war is slot 0's, from round {}",
                held.row,
                WAR.from
            );
            assert_eq!(
                Some((war.len(), super::super::held_fought::war_digest(&war))),
                THIRTY_THIRD_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_THIRD_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirty-third's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// One row a test since the pass of 2026-12-17, as the sixteenth to the
    /// twenty-eighth stand (`neon/gate-performance`): the gate schedules a
    /// game a slot, and a row's lane names its own row's test.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_9() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[0]);
    }

    /// Row 29 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_29() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[1]);
    }

    /// Row 49 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_49() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[2]);
    }

    /// Row 69 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_69() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[3]);
    }

    /// Row 89 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_89() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[4]);
    }

    /// Row 109 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_109() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[5]);
    }

    /// Row 129 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_129() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[6]);
    }

    /// Row 149 of [`the_thirty_third_held_out_games_score_as_pinned_row_9`]'s eight.
    #[test]
    fn the_thirty_third_held_out_games_score_as_pinned_row_149() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_THIRD, &[7]);
    }

    /// **The thirty-third's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_third_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_THIRD);
    }

    /// A battery's war pins, one entry a game: `(count, war_digest)`.
    type Wars = [Option<(usize, u64)>; 8];

    /// **Every fighting battery's wars, by its label** (DECISIONS 197 §4):
    /// a battery whose human fights carries a `_WARS` pin, one entry a row,
    /// pinned off its mint's walk.
    const DECLARED_WARS: [(&str, &Wars); 19] = [
        (
            super::super::held_twenty_eighth::TWENTY_EIGHTH.label,
            &super::super::held_twenty_eighth::TWENTY_EIGHTH_WARS,
        ),
        (
            super::super::held_twenty_ninth::TWENTY_NINTH.label,
            &super::super::held_twenty_ninth::TWENTY_NINTH_WARS,
        ),
        (
            super::super::held_thirtieth::THIRTIETH.label,
            &super::super::held_thirtieth::THIRTIETH_WARS,
        ),
        (
            super::super::held_thirty_first::THIRTY_FIRST.label,
            &super::super::held_thirty_first::THIRTY_FIRST_WARS,
        ),
        (
            super::super::held_thirty_second::THIRTY_SECOND.label,
            &super::super::held_thirty_second::THIRTY_SECOND_WARS,
        ),
        (THIRTY_THIRD.label, &THIRTY_THIRD_WARS),
        (
            crate::diff::held_thirty_fourth::THIRTY_FOURTH.label,
            &crate::diff::held_thirty_fourth::THIRTY_FOURTH_WARS,
        ),
        (
            crate::diff::held_thirty_fifth::THIRTY_FIFTH.label,
            &crate::diff::held_thirty_fifth::THIRTY_FIFTH_WARS,
        ),
        (
            crate::diff::held_thirty_sixth::THIRTY_SIXTH.label,
            &crate::diff::held_thirty_sixth::THIRTY_SIXTH_WARS,
        ),
        (
            crate::diff::held_thirty_seventh::THIRTY_SEVENTH.label,
            &crate::diff::held_thirty_seventh::THIRTY_SEVENTH_WARS,
        ),
        (
            crate::diff::held_thirty_eighth::THIRTY_EIGHTH.label,
            &crate::diff::held_thirty_eighth::THIRTY_EIGHTH_WARS,
        ),
        (
            crate::diff::held_thirty_ninth::THIRTY_NINTH.label,
            &crate::diff::held_thirty_ninth::THIRTY_NINTH_WARS,
        ),
        (
            crate::diff::held_fortieth::FORTIETH.label,
            &crate::diff::held_fortieth::FORTIETH_WARS,
        ),
        (
            crate::diff::held_forty_first::FORTY_FIRST.label,
            &crate::diff::held_forty_first::FORTY_FIRST_WARS,
        ),
        (
            crate::diff::held_forty_second::FORTY_SECOND.label,
            &crate::diff::held_forty_second::FORTY_SECOND_WARS,
        ),
        (
            crate::diff::held_forty_third::FORTY_THIRD.label,
            &crate::diff::held_forty_third::FORTY_THIRD_WARS,
        ),
        (
            crate::diff::held_forty_fourth::FORTY_FOURTH.label,
            &crate::diff::held_forty_fourth::FORTY_FOURTH_WARS,
        ),
        (
            crate::diff::held_forty_fifth::FORTY_FIFTH.label,
            &crate::diff::held_forty_fifth::FORTY_FIFTH_WARS,
        ),
        (
            crate::diff::held_forty_sixth::FORTY_SIXTH.label,
            &crate::diff::held_forty_sixth::FORTY_SIXTH_WARS,
        ),
    ];

    /// **A declared battery whose wars read `None` is red** (DECISIONS 197
    /// §4, built by the thirty-third's declaration, item 5377). Item 5350
    /// declared the thirty-second with its wars `None`, item 5355 copied
    /// the minted files into the shared archive before its pin reached the
    /// trunk, and every tree that held the declaration read files on disk
    /// beside `None`. A battery's declaration lands with its mint, so no
    /// row of a declared battery's war is `None`, whether or not its file
    /// is on this machine. The list is every module that declares a war:
    /// a `_WARS` pin under `src/diff` that [`DECLARED_WARS`] does not name
    /// is red too, so a new battery cannot leave its own out.
    #[test]
    fn a_declared_battery_s_wars_read_no_none() {
        for (label, wars) in DECLARED_WARS {
            let none: Vec<usize> = (0..8).filter(|&k| wars[k].is_none()).collect();
            assert!(
                none.is_empty(),
                "{label}: the wars of games {none:?} read None: a battery's declaration lands with \
                 its mint (DECISIONS 197 §4)"
            );
        }
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/src/diff");
        let mut declaring: Vec<String> = std::fs::read_dir(dir)
            .expect("src/diff")
            .filter_map(|e| {
                let p = e.ok()?.path();
                let text = std::fs::read_to_string(&p).ok()?;
                text.lines()
                    .any(|l| {
                        l.starts_with("pub(crate) const ")
                            && l.contains("_WARS: [Option<(usize, u64)>; 8]")
                    })
                    .then(|| p.file_name()?.to_str().map(str::to_string))
                    .flatten()
            })
            .collect();
        declaring.sort();
        assert_eq!(
            declaring.len(),
            DECLARED_WARS.len(),
            "every module that pins a war is listed: {declaring:?}"
        );
    }
}
