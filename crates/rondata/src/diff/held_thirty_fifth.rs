//! **Parity held out, thirty-fifth** (item 5425; DECISIONS 201 §4;
//! `docs/RECGAME.md` §200): eight of the value sweep's values, each taken
//! to 24,000 by the rule's fighting human.
//!
//! The thirty-fourth's sweep read every value no declared game holds on one
//! base page to state 254, so a value whose effect comes later reads whole
//! there: an end condition, a cap, a rush timer, a nation's powers. The
//! thirty-fifth takes eight of them the whole game. **The candidates are
//! the sweep's values whole as found** ([`VALUE_FOUND`]); the lister takes
//! the eight dimensions with the most values no declared game holds, and
//! from each the one value farthest from every value a declared game holds,
//! ties to the higher. The choice reads no score.
//!
//! **A value's game is the sweep's lobby for that value** (the start
//! sweep's row 9 page, the value set before the Huge size, the eighteenth's
//! six added seats and four teams of two), declared on the thirty-first's
//! recipe as the thirty-fourth's eight: to 24,000, the human building and
//! fighting from round 1, the `ai off` toggle a pair. Every game is on the
//! one base page, so a game's `row` is no lobby's: it is
//! [`VALUE_ROW0`]` + k`, `k` the value's place in [`VALUE_SWEEP`], which
//! no rule lobby's row reaches.
//!
//! [`VALUE_FOUND`]: super::held_thirty_fourth::VALUE_FOUND
//! [`VALUE_SWEEP`]: super::held_thirty_fourth::VALUE_SWEEP

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **A value game's row is `VALUE_ROW0 + k`**, `k` the value's place in
/// [`VALUE_SWEEP`](super::held_thirty_fourth::VALUE_SWEEP): every game of
/// the battery stands on the one base page, and the row is what names a
/// game's file (`item5425-row<RRRR>-24000.rcx`), its take's tag and its pin,
/// and what `held_out`'s row rule test keys on. A rule lobby's row is under
/// [`RULE_LOBBIES`](crate::lobby::RULE_LOBBIES), so no value game is ever
/// read as a lobby's.
pub(crate) const VALUE_ROW0: usize = 1000;

/// **The thirty-fifth's eight, in the order the lister chooses** (item
/// 5425; DECISIONS 201 §4): each a value's place in
/// [`VALUE_SWEEP`](super::held_thirty_fourth::VALUE_SWEEP), one a
/// dimension, the dimensions by their count of values no declared game
/// holds, most first, ties in the lister's dimension order.
pub(crate) const THIRTY_FIFTH_CHOSEN: [usize; 8] = [169, 59, 100, 112, 35, 111, 21, 87];

/// **The thirty-fifth's rows**: [`VALUE_ROW0`] plus each of
/// [`THIRTY_FIFTH_CHOSEN`], in row order.
pub(crate) const THIRTY_FIFTH_ROWS: [usize; 8] = [1021, 1035, 1059, 1087, 1100, 1111, 1112, 1169];

/// The thirty-fifth battery's label, which the lister's [`tests::before`]
/// stops at.
pub(crate) const THIRTY_FIFTH_LABEL: &str = "Parity held out, thirty-fifth";

/// **The thirty-fifth's additions are the eighteenth's**, as the
/// thirty-fourth's and the value sweep's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add, in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const THIRTY_FIFTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The extent each row builds at**, row for row with
/// [`THIRTY_FIFTH_ROWS`]: the Huge `mapsizes` row, 90 by 90.
const THIRTY_FIFTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirty-fifth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const THIRTY_FIFTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-fifth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_FIFTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirty-fifth's rows, as declared** (item 5425, before any file):
/// each value's page with [`THIRTY_FIFTH_EIGHTS`], printed by
/// `RON_HELD_OUT_PRINT=35`. Each is played to [`THIRTY_FIFTH_FRAMES`] by
/// its fighting human as `run2825` plus its place.
pub(crate) const HELD_OUT_THIRTY_FIFTH: [HeldOut; 8] = [
    HeldOut {
        row: 1021,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 11; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x69ae0262a4b04db8,
    },
    HeldOut {
        row: 1035,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 12; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6803ade8d142acb9,
    },
    HeldOut {
        row: 1059,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 5; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x88f1f6132a51cd92,
    },
    HeldOut {
        row: 1087,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 9; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x87e9efab8142e702,
    },
    HeldOut {
        row: 1100,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf259a1dbaf77a833,
    },
    HeldOut {
        row: 1111,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 11; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x206d22ba047ac6d7,
    },
    HeldOut {
        row: 1112,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 0; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x92c0b6d3475b083f,
    },
    HeldOut {
        row: 1169,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 23; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x886ed3e323beda8e,
    },
];

/// **The thirty-fifth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_FIFTH`].
pub(crate) const THIRTY_FIFTH_HUMANS: [Builds; 8] = [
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
                    scout_to: sim::Pos { x: 49464, y: 2712 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 49056, y: 1632 },
                },
                square: [
                    sim::Pos { x: 49464, y: 5112 },
                    sim::Pos { x: 51864, y: 5112 },
                    sim::Pos { x: 51864, y: 2712 },
                    sim::Pos { x: 49464, y: 2712 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 49632, y: 672 })),
            Some((418, sim::Pos { x: 48672, y: 672 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 1632 })),
            Some((423, sim::Pos { x: 51168, y: 2592 })),
            Some((424, sim::Pos { x: 51360, y: 672 })),
            Some((425, sim::Pos { x: 48096, y: 1824 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 48096, y: 2784 })),
            Some((436, sim::Pos { x: 51168, y: 3552 })),
            Some((436, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 48864, y: 3744 })),
            Some((438, sim::Pos { x: 52128, y: 3552 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((532, sim::Pos { x: 51168, y: 4512 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 47712, y: 480 })),
            Some((417, sim::Pos { x: 52320, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
        ],
        trains: &[
            None, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None, None, None, None, None, None, None,
            None, None, None, None, None, None, None, None, None, None, None,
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

/// **The war each row's file carries** (item 5425), row for row with
/// [`THIRTY_FIFTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (item 5425's drafts of 2026-12-20) and held against each
/// file. Rows 1021, 1100, 1111 and 1112 walk one war: our walk reads none
/// of their four values before its last march. Row 1059 (`RUSH_RULES` 5)
/// marches never; its war is levies, the research and the placements.
pub(crate) const THIRTY_FIFTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 1021
    Some((109, 0xa624e78896e58d3e)), // row 1035
    Some((102, 0xd74ab8aed69573a2)), // row 1059
    Some((68, 0x36d5b02cc0a44773)),  // row 1087
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 1100
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 1111
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 1112
    Some((101, 0x03be6ba5a4690a3a)), // row 1169
];

/// **The thirty-fifth's pins**, row for row with [`THIRTY_FIFTH_ROWS`]:
/// `None` while a row is untaken (item 5425's declaration). The
/// `// runNNNN: row R` line over each entry is what `pin_found.py` and
/// `repin_held.py` key on.
pub(crate) const THIRTY_FIFTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2825: row 1021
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
    // run2826: row 1035
    Some(super::held_out::FirstScore {
        last: Some(10322),
        found: super::held_out::Score {
            states: 10323,
            agreed: [
                10323, 10323, 10323, 10323, 10323, 10323, 10323, 10323, 10323, 10323, 10323, 10323,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2827: row 1059
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                20558, 20182, 24001, 21532, 20914, 20603, 20558, 7719, 20676, 24001, 21018, 20544,
            ],
            first: &[
                ("units", (20558, Some(3383556239), 3704288683)),
                ("builds", (7719, Some(2464117545), 3479588063)),
                ("ammo", (20889, Some(1), 837421557)),
                ("deaths", (20914, Some(3092712934), 1)),
                ("groups", (20559, Some(1893939678), 675232223)),
                ("guys", (20558, Some(176238632), 238104435)),
                ("leaders", (7719, Some(549953954), 790143591)),
                ("cities", (20676, Some(3504749207), 3627039384)),
                ("goods", (21018, Some(2317381801), 1509978265)),
                ("world", (7719, Some(1476467765), 2834896191)),
            ],
            over: None,
        },
        // Item 5460 (`docs/RECGAME.md` §203): while the rush rules bar war
        // a building on a rival's land is taken on the 16-frame step, and
        // seat 5's ghost `5/2026` is disbanded on 7,718 as in the original.
        // The first parting 7719 (builds, leaders, world) -> 20876 (groups,
        // guys, leaders, units).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                20876, 20884, 24001, 21532, 20914, 20876, 20876, 20876, 20877, 24001, 20927, 20877,
            ],
            first: &[
                ("units", (20876, Some(2297844678), 2589038155)),
                ("builds", (20884, Some(414284317), 876705913)),
                ("ammo", (20889, Some(1), 837421557)),
                ("deaths", (20914, Some(3092712934), 1)),
                ("groups", (20876, Some(2314166087), 2666371003)),
                ("guys", (20876, Some(2633436218), 1477839801)),
                ("leaders", (20876, Some(2229048854), 2904196115)),
                ("cities", (20877, Some(1767520936), 3640539850)),
                ("goods", (20927, Some(1792569525), 1146646677)),
                ("world", (20877, Some(4015502940), 433758541)),
            ],
            over: None,
        }),
    }),
    // run2828: row 1087
    Some(super::held_out::FirstScore {
        last: Some(14512),
        found: super::held_out::Score {
            states: 14513,
            agreed: [
                14513, 14513, 14513, 14513, 14513, 14513, 14513, 14513, 14513, 14513, 14513, 14513,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2829: row 1100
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
    // run2830: row 1111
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
    // run2831: row 1112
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
    // run2832: row 1169
    Some(super::held_out::FirstScore {
        last: Some(18594),
        found: super::held_out::Score {
            states: 18595,
            agreed: [
                18410, 18420, 18595, 18415, 18422, 18410, 18410, 18424, 18595, 18595, 18595, 18410,
            ],
            first: &[
                ("units", (18410, Some(286098850), 887856941)),
                ("builds", (18419, Some(3970042455), 3427797588)),
                ("ammo", (18415, Some(1556794000), 2188167712)),
                ("deaths", (18422, Some(948577120), 762323807)),
                ("groups", (18410, Some(3248971547), 2365346146)),
                ("guys", (18410, Some(3573613352), 155118354)),
                ("leaders", (18422, Some(1542590716), 353767678)),
                ("world", (18410, Some(2385161989), 130133858)),
            ],
            over: None,
        },
        // Item 5464 (`docs/RECGAME.md` §204): a bribe's copy of a closed
        // figure is a closed slot with hits left. On 18,410 who 5 bribes
        // who 2's Elite Javelineers `2/42` into Arquebusiers; the copies of
        // its two closed figures, `5/111` and `5/112` (uids 276, 277), read
        // 22 hits of 132 and were open and written in ours, closed and
        // never written in the original. Units, groups, guys and world
        // 18,410 -> none, and the four later lines with them: the row
        // whole to its close on 18,594.
        moved: Some(super::held_out::Score {
            states: 18595,
            agreed: [18595; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The thirty-fifth's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_FIFTH_SCORES`] alone. **Computed from its
/// declaration** (DECISIONS 184 §4).
pub(crate) const THIRTY_FIFTH_LINE: (usize, usize) = super::held_out::line_of(&THIRTY_FIFTH_SCORES);

/// **The thirty-fifth battery** (item 5425; DECISIONS 201 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` read it as they
/// read the thirty-four. Row `k` is `run2825 + k`.
pub(crate) const THIRTY_FIFTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_FIFTH_LABEL,
    item: 5425,
    run: 2825,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_FIFTH,
    scores: &THIRTY_FIFTH_SCORES,
    scores_name: "THIRTY_FIFTH_SCORES",
    line: THIRTY_FIFTH_LINE,
    frames: THIRTY_FIFTH_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fourth::{
        VALUE_BASE_OWN, VALUE_BASE_ROW, VALUE_FOUND, VALUE_HUMAN0, VALUE_SWEEP,
    };
    use crate::diff::held_thirty_second::tests::{RULES, Setting, counts, read_declared, settings};
    use std::collections::BTreeSet;

    /// **The batteries the thirty-fifth's lister counts: the 34 before
    /// it**, as each lister before counts those before its own battery.
    pub(crate) fn before() -> &'static [&'static crate::diff::held_out::Battery] {
        let k = BATTERIES
            .iter()
            .position(|b| b.label == THIRTY_FIFTH_LABEL)
            .unwrap_or(BATTERIES.len());
        &BATTERIES[..k]
    }

    /// **A value the recipe refuses** (`(k, why)`): it gives way to its
    /// dimension's next. None has.
    const VALUE_REFUSED: [(usize, &str); 0] = [];

    /// One of the lister's dimensions: its name in [`settings`]' terms,
    /// its key in [`VALUE_SWEEP`]'s, and its values' range on the page.
    struct Dim {
        name: &'static str,
        key: &'static str,
        values: std::ops::Range<usize>,
    }

    /// **The lister's dimensions** (item 5317's, the value sweep's): the
    /// map, both ages, the difficulty, the 22 rules keys, then a computer's
    /// nation and the human's. Each over the entries the install's
    /// `rules.xml` offers, the end age's bytes being its entry plus one
    /// (`Choices::entry`), or the install's nations; a key the page offers
    /// no entry for is no dimension.
    fn dims(d: &Desk) -> Vec<Dim> {
        let mut out = Vec::new();
        let named = [
            ("map", "MAP_STYLE"),
            ("start age", "STARTING_TECHNOLOGY"),
            ("end age", "ENDING_TECHNOLOGY"),
            ("difficulty", "DIFFICULTY"),
        ];
        for (name, key) in named.into_iter().chain(RULES.iter().map(|k| (*k, *k))) {
            let Some(setting) = crate::lobby::SETTINGS.iter().position(|s| *s == key) else {
                continue;
            };
            let n = d.roster.entries(setting);
            if n == 0 {
                continue;
            }
            let lo = usize::from(name == "end age");
            out.push(Dim {
                name,
                key,
                values: lo..n + lo,
            });
        }
        let nations = d.roster.nations.len();
        for name in ["computer", "human"] {
            out.push(Dim {
                name,
                key: name,
                values: 0..nations,
            });
        }
        out
    }

    /// `v`'s distance from the nearest of `held`.
    fn distance(v: usize, held: &[usize]) -> usize {
        held.iter()
            .map(|h| v.abs_diff(*h))
            .min()
            .unwrap_or(usize::MAX)
    }

    /// **The lister** (item 5425's first act; DECISIONS 201 §4), as the
    /// item states it. Over the 272 games the 34 batteries before this one
    /// declare: each dimension's values no game holds are counted, and the
    /// eight dimensions with the most are taken, most first, ties in
    /// [`dims`]' order; the eighth must count more than the ninth, or the
    /// rule names no eight. From each, the candidate is a value of the
    /// sweep whole as found ([`VALUE_FOUND`] `whole`), no game holding it,
    /// not [`VALUE_REFUSED`]; the pick is the one farthest from every value
    /// a game holds (its distance to the nearest), ties to the higher.
    /// The print names each dimension's count, its held values, the value
    /// farthest among all it does not hold, and the pick with its `k`, so a
    /// value that gave way says why.
    #[test]
    fn the_thirty_fifth_s_eight_are_the_values_farthest_from_every_held_one() {
        let mut games: Vec<BTreeSet<Setting>> = Vec::new();
        for b in before() {
            for h in b.table {
                games.push(settings(&read_declared(h.info, h.players)));
            }
        }
        assert_eq!(
            before().len(),
            34,
            "the thirty-four before the thirty-fifth"
        );
        assert_eq!(games.len(), 272, "eight a battery");
        let all = counts(games.iter());
        let Some(d) = desk() else { return };
        let holds = |name: &str, v: usize| {
            all.get(&(name.to_string(), v.to_string()))
                .copied()
                .unwrap_or(0)
                > 0
        };
        let mut ranked: Vec<(usize, usize, Dim)> = dims(&d)
            .into_iter()
            .enumerate()
            .map(|(i, dim)| {
                let unheld = dim.values.clone().filter(|v| !holds(dim.name, *v)).count();
                (unheld, i, dim)
            })
            .collect();
        ranked.sort_by_key(|(n, i, _)| (std::cmp::Reverse(*n), *i));
        let mut lines = vec![format!(
            "The thirty-fifth's lister: {} games over {} batteries; the dimensions by their values no game holds: {}",
            games.len(),
            before().len(),
            ranked
                .iter()
                .map(|(n, _, dim)| format!("{} {n}", dim.name))
                .collect::<Vec<_>>()
                .join(", ")
        )];
        assert!(
            ranked[7].0 > ranked[8].0,
            "the eighth dimension counts more than the ninth\n{}",
            lines.join("\n")
        );
        let mut chosen = Vec::new();
        for (n, (count, _, dim)) in ranked.iter().take(8).enumerate() {
            let held: Vec<usize> = dim.values.clone().filter(|v| holds(dim.name, *v)).collect();
            let far = dim
                .values
                .clone()
                .filter(|v| !holds(dim.name, *v))
                .max_by_key(|v| (distance(*v, &held), *v))
                .expect("a value no game holds");
            let pick = VALUE_SWEEP
                .iter()
                .enumerate()
                .filter(|(k, (key, v))| {
                    *key == dim.key
                        && VALUE_FOUND[*k] == Some("whole")
                        && !holds(dim.name, usize::from(*v))
                        && VALUE_REFUSED.iter().all(|(r, _)| r != k)
                })
                .max_by_key(|(_, (_, v))| (distance(usize::from(*v), &held), *v))
                .map(|(k, (_, v))| (k, usize::from(*v)))
                .unwrap_or_else(|| panic!("{}: no candidate", dim.name));
            let gave_way = if pick.1 == far {
                String::new()
            } else {
                let k = VALUE_SWEEP
                    .iter()
                    .position(|(key, v)| *key == dim.key && usize::from(*v) == far);
                format!(
                    " ({far} gives way: {})",
                    match k {
                        Some(k) => VALUE_FOUND[k].unwrap_or("untaken").to_string(),
                        None => "not swept".to_string(),
                    }
                )
            };
            lines.push(format!(
                "{}. {} ({count} no game holds; held {held:?}): farthest {far}, picked {} at distance {}{gave_way} = value {:03}, row {}",
                n + 1,
                dim.name,
                pick.1,
                distance(pick.1, &held),
                pick.0,
                VALUE_ROW0 + pick.0,
            ));
            chosen.push(pick.0);
        }
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(
            chosen,
            THIRTY_FIFTH_CHOSEN.to_vec(),
            "the eight the lister chooses\n{print}"
        );
        let mut rows: Vec<usize> = chosen.iter().map(|k| VALUE_ROW0 + k).collect();
        rows.sort_unstable();
        assert_eq!(rows, THIRTY_FIFTH_ROWS.to_vec(), "the rows, in row order");
        assert!(
            rows.iter().all(|r| *r >= crate::lobby::RULE_LOBBIES),
            "a value game's row is no rule lobby's"
        );
    }

    /// Value `k` of the row `row`.
    fn value_of(row: usize) -> usize {
        row - VALUE_ROW0
    }

    /// **Value `k`'s page, as the client builds it** for the sweep's draft
    /// and this battery's (`crates/client/src/main.rs`, `--page-of`): the
    /// base row's events, then each `--set` (the value's before the Huge
    /// size, since a `GAME_RULES` preset rewrites the page's later rows),
    /// the `--seat` additions, a human value's `--nation 0=<v>`, and the
    /// `--team`s last.
    fn value_page(d: &Desk, k: usize) -> Result<crate::lobby::Choices, String> {
        use crate::lobby::Event;
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[VALUE_BASE_ROW].block)
            .ok_or("the base row's block")?;
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster)?;
        }
        if c.seats.len() != VALUE_BASE_OWN {
            return Err(format!("{} seats on the base page", c.seats.len()));
        }
        let (key, v) = VALUE_SWEEP[k];
        let mut events = Vec::new();
        if k < VALUE_HUMAN0 {
            assert_ne!(
                key, "computer",
                "value {k}: no computer dimension is the lister's"
            );
            let setting = crate::lobby::SETTINGS
                .iter()
                .position(|s| *s == key)
                .ok_or_else(|| format!("{key} is no setting"))?;
            let value = if key == "ENDING_TECHNOLOGY" { v - 1 } else { v };
            events.push(Event::Set { setting, value });
        }
        let fours = THIRTY_FIFTH_EIGHTS.events(c.seats.len());
        let teams = fours
            .iter()
            .position(|e| matches!(e, Event::Team { .. }))
            .unwrap_or(fours.len());
        events.extend(fours[..teams].iter().cloned());
        if k >= VALUE_HUMAN0 {
            events.push(Event::Nation { seat: 0, tribe: v });
        }
        events.extend(fours[teams..].iter().cloned());
        for e in events {
            c.apply(&e, &d.roster)
                .map_err(|why| format!("{e:?}: {why}"))?;
        }
        Ok(c)
    }

    /// **The thirty-fifth declaration** (item 5425's first act, before any
    /// file): each value of [`THIRTY_FIFTH_ROWS`] on its page
    /// ([`value_page`]) holds `MAP_SIZE` 5, eight seats on four teams of
    /// two and its value; the start this crate builds from that block is
    /// [`THIRTY_FIFTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`THIRTY_FIFTH_HUMANS`]. `RON_HELD_OUT_PRINT=35`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_fifth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "35");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (i, &row) in THIRTY_FIFTH_ROWS.iter().enumerate() {
            let k = value_of(row);
            let (key, v) = VALUE_SWEEP[k];
            let c = value_page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                THIRTY_FIFTH_EIGHTS.teams.to_vec(),
                "row {row}: four teams of two"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 5; "),
                "row {row}: the Huge map: {info}"
            );
            let holds = if k >= VALUE_HUMAN0 {
                players[0].starts_with(&format!("flags 7; tribe {v}; "))
            } else {
                info.contains(&format!("; {key} {v}; "))
            };
            assert!(holds, "row {row}: {key} {v}: {info} {players:?}");
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_FIFTH_EXTENTS[i], THIRTY_FIFTH_EXTENTS[i]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_FIFTH_ROUND_LAST);
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    d.lobbies[VALUE_BASE_ROW].captures[0],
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
            let want = &HELD_OUT_THIRTY_FIFTH[i];
            assert_eq!(
                (
                    row,
                    d.lobbies[VALUE_BASE_ROW].captures[0].as_str(),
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
                "row {row}: the value's page, seated"
            );
            assert_eq!(
                got,
                Ok(THIRTY_FIFTH_HUMANS[i]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_FIFTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_FIFTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **The thirty-fifth's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package, as the thirty-fourth's.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-fifth's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `i`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_FIFTH`].
    fn battery_paths(i: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_FIFTH, i)
    }

    /// Row `i`'s recording's name.
    fn battery_file_name(i: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_FIFTH_FRAMES}.rcx",
            THIRTY_FIFTH.item_of(i),
            THIRTY_FIFTH_ROWS[i]
        )
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(i: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_FIFTH_HUMANS[i],
            THIRTY_FIFTH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-fifth's files are minted** (item 5425): opt-in by
    /// `RON_THIRTY_FIFTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row
    /// to mint, the client's idle recording of the value's page (the value
    /// lister's line for it, `client --record --headless --page-of <base
    /// capture> [--set <value>] --set MAP_SIZE=5 --seat 20 --seat 21 --seat
    /// 12 --seat 10 --seat 14 --seat 7 [--nation 0=<value>] --team 0=0
    /// --team 1=1 --team 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2
    /// --team 7=3 --frame 1`), and `RON_THIRTY_FIFTH_OUT=<dir>`. The start
    /// built from each draft's header must give the rule the row's human;
    /// the packages are minted again with its fighting orders, [`WAR`] with
    /// [`TOGGLE`] walked on the draft, closing on [`THIRTY_FIFTH_FRAMES`],
    /// never over a file. Each row's war prints as its
    /// [`THIRTY_FIFTH_WARS`] entry.
    #[test]
    fn the_thirty_fifth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_FIFTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_FIFTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_FIFTH_DRAFTS and RON_THIRTY_FIFTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (i, &row) in THIRTY_FIFTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_FIFTH_ROUND_LAST),
                Ok(THIRTY_FIFTH_HUMANS[i]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_FIFTH_HUMANS[i],
                THIRTY_FIFTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(i, &orders);
            eprintln!(
                "row {row}: THIRTY_FIFTH_WARS[{i}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_FIFTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(i));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirty-fifth's war, measured on the drafts** (DECISIONS 188
    /// §3): opt-in by `RON_WAR_MEASURE=<dir>`, the mint's drafts, printed as
    /// the thirty-fourth's: the war's packages by kind, its marches and
    /// their soldiers, how many are sent while the computers' AI is on, and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_FIFTH_WARS`] is the pin.
    #[test]
    fn the_thirty_fifth_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (i, &row) in THIRTY_FIFTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_FIFTH_HUMANS[i],
                THIRTY_FIFTH_ROUND_LAST,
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
            let added = war_of(i, &w.orders);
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
                "WAR row {row} from {} levy {} toggles {toggles:?}: packages {} \u{b7} research {research} \u{b7} placed {placed} \u{b7} levies {levies} \u{b7} marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} \u{b7} idle {} \u{b7} over {:?}",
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

    /// **The thirty-fifth's files carry the declared lobby and orders**:
    /// each file's option bytes and active slots are its value's sweep
    /// file's (`item5383-v<KKK>-start254.rcx`, whole to state 254 as
    /// found), an independent mint of the same page, with `MAP_SIZE` 5 and
    /// `PLAYERS` 7; its slots are the declaration's rows slot for slot; its
    /// packages the frame-0 order, the row's building human's orders with
    /// [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTY_FIFTH_WARS`] pins it), and the closing package on
    /// [`THIRTY_FIFTH_FRAMES`].
    #[test]
    fn the_thirty_fifth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        let slots = |rec: &crate::recgame::RecGame| -> Vec<[i64; 6]> {
            rec.slots
                .iter()
                .filter(|s| s.active())
                .map(|slot| {
                    [
                        i64::from(slot.flags),
                        i64::from(slot.tribe),
                        i64::from(slot.who),
                        i64::from(slot.team),
                        i64::from(slot.handicap),
                        i64::from(slot.play),
                    ]
                })
                .collect()
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        for (i, held) in HELD_OUT_THIRTY_FIFTH.iter().enumerate() {
            let (Some(rcx), _) = battery_paths(i) else {
                eprintln!("skipping: no {}", battery_file_name(i));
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
            let want: Vec<[i64; 6]> = held
                .players
                .iter()
                .map(|row| {
                    ["flags", "tribe", "who", "team", "handicap", "play"].map(|key| field(row, key))
                })
                .collect();
            assert_eq!(slots(&rec), want, "row {}: the declared seats", held.row);
            let k = value_of(held.row);
            let sweep = crate::testenv::experiment(
                &home.join("ron-golden/recordings"),
                &format!("item5383-v{k:03}-start254.rcx"),
            )
            .unwrap_or_else(|| panic!("row {}: value {k}'s sweep file", held.row));
            let sweep = crate::recgame::read(&sweep.to_string_lossy()).expect("the sweep file");
            assert_eq!(
                (&rec.options, slots(&rec)),
                (&sweep.options, slots(&sweep)),
                "row {}: value {k}'s page, as the sweep minted it",
                held.row
            );
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let war = war_of(i, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders_with(
                    &THIRTY_FIFTH_HUMANS[i],
                    THIRTY_FIFTH_ROUND_LAST,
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
                THIRTY_FIFTH_WARS[i],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_FIFTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirty-fifth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's. One row a
    /// test, as the thirty-fourth's. Row 1021: GAME_RULES 11.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1021() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[0]);
    }

    /// Row 1035 (STARTING_RESOURCES 12) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1035() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[1]);
    }

    /// Row 1059 (RUSH_RULES 5) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1059() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[2]);
    }

    /// Row 1087 (VICTORY 9) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1087() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[3]);
    }

    /// Row 1100 (WONDERWIN 12) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1100() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[4]);
    }

    /// Row 1111 (SCORE_GOAL 11) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1111() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[5]);
    }

    /// Row 1112 (POPWIN 0) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1112() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[6]);
    }

    /// Row 1169 (the human's nation 23) of [`the_thirty_fifth_held_out_games_score_as_pinned_row_1021`]'s eight.
    #[test]
    fn the_thirty_fifth_held_out_games_score_as_pinned_row_1169() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_FIFTH, &[7]);
    }

    /// **The thirty-fifth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_fifth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_FIFTH);
    }
}
