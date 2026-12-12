//! **Parity held out, twenty-first** (item 5178; DECISIONS 179 §4, 182 §3):
//! residue 5's rows, the third battery's, played again on the Huge map
//! with eight seats, four teams of two, the fifteenth's length and human:
//! the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The third battery played
//! these eight lobbies on the small map with two seats; the original has
//! not played any of them at the Huge size with eight. Declared whole,
//! eight rows, before any file: [`TWENTY_FIRST_ROWS`]. Every row's lobby
//! holds two seats of its own and reaches eight with item 5100's Huge
//! additions; every row builds in this crate's map chain at 90 by 90 and
//! gives the rule a human, so none stands refused. Row 5 seats two
//! Americans (Abraham Lincoln and George Washington) and row 125 two
//! French (Napoleon and Louis XIV), as the twentieth's rows 110 and 150
//! seated two French.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-first's rows** (item 5178): residue 5's rows of
/// `lobbies_on_disk`, every one of them (three Great Sahara, two Great
/// Lakes, two East Indies and one Himalayas by their `MAP_STYLE`), each with
/// [`TWENTY_FIRST_EIGHTS`] on the page.
pub(crate) const TWENTY_FIRST_ROWS: [usize; 8] = [5, 25, 45, 65, 85, 105, 125, 145];

/// **The twenty-first's additions are the eighteenth's**, as the
/// nineteenth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_FIRST_OWN`]).
pub(crate) const TWENTY_FIRST_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_FIRST_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_FIRST_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_FIRST_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_FIRST_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-first's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_FIRST_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-first's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_FIRST_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-first's rows, as declared** (item 5178, before any file):
/// each row of [`TWENTY_FIRST_ROWS`] with [`TWENTY_FIRST_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=21`. Each is played to
/// [`TWENTY_FIRST_FRAMES`] with its human of [`TWENTY_FIRST_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2366`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_FIRST: [HeldOut; 8] = [
    HeldOut {
        row: 5,
        capture: "gamelog-run1004-greatlakes-american-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xc174036155de57ad,
    },
    HeldOut {
        row: 25,
        capture: "gamelog-run1128-himalayas-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 9; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x26923fe3c69a27a6,
    },
    HeldOut {
        row: 45,
        capture: "gamelog-run1231-greatsahara-spanish-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Queen Isabella",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2bb8da4a523c439a,
    },
    HeldOut {
        row: 65,
        capture: "gamelog-run1309-greatsahara-inca-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x3fb6c3f5bd047a04,
    },
    HeldOut {
        row: 85,
        capture: "gamelog-run1371-greatlakes-inca-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4e4bc89468d1942c,
    },
    HeldOut {
        row: 105,
        capture: "gamelog-run1443-eastindies-roman-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 6; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Marcus Aurelius",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x0cf61e623e9ef794,
    },
    HeldOut {
        row: 125,
        capture: "gamelog-run595-islands-french-toughest-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x24822eae0464d68e,
    },
    HeldOut {
        row: 145,
        capture: "gamelog-run964-greatsahara-korean-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 16; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Jinheung",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xf890b8c6dc83645f,
    },
];

/// **The twenty-first's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_FIRST`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_FIRST_ROUND_LAST`].
pub(crate) const TWENTY_FIRST_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 2712 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 5112 },
                    sim::Pos { x: 51096, y: 5112 },
                    sim::Pos { x: 51096, y: 2712 },
                    sim::Pos { x: 48696, y: 2712 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 49056, y: 2208 })),
            Some((418, sim::Pos { x: 50208, y: 2784 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 1632 })),
            Some((423, sim::Pos { x: 51168, y: 2592 })),
            Some((424, sim::Pos { x: 48864, y: 480 })),
            Some((425, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 48672, y: 3168 })),
            Some((437, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 51168, y: 3552 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((438, sim::Pos { x: 48864, y: 4128 })),
            Some((522, sim::Pos { x: 48096, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 51168, y: 4512 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 47904, y: 4128 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 47136, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 49056, y: 5088 })),
            Some((418, sim::Pos { x: 46944, y: 3552 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 480 })),
            Some((418, sim::Pos { x: 49824, y: 6048 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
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
                    scout_to: sim::Pos { x: 59448, y: 24984 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 60768, y: 24480 },
                },
                square: [
                    sim::Pos { x: 59448, y: 27384 },
                    sim::Pos { x: 61848, y: 27384 },
                    sim::Pos { x: 61848, y: 24984 },
                    sim::Pos { x: 59448, y: 24984 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 57696, y: 28896 })),
            Some((417, sim::Pos { x: 59808, y: 25248 })),
            Some((418, sim::Pos { x: 64416, y: 22944 })),
            Some((419, sim::Pos { x: 59424, y: 23712 })),
            Some((420, sim::Pos { x: 61344, y: 26784 })),
            Some((423, sim::Pos { x: 61728, y: 24288 })),
            Some((424, sim::Pos { x: 59424, y: 26784 })),
            Some((425, sim::Pos { x: 60768, y: 23520 })),
            Some((425, sim::Pos { x: 58848, y: 25440 })),
            Some((437, sim::Pos { x: 61920, y: 25248 })),
            Some((437, sim::Pos { x: 62304, y: 26784 })),
            Some((437, sim::Pos { x: 62688, y: 24288 })),
            Some((437, sim::Pos { x: 60768, y: 27744 })),
            Some((438, sim::Pos { x: 61728, y: 23328 })),
            Some((522, sim::Pos { x: 58464, y: 24480 })),
            Some((526, sim::Pos { x: 58464, y: 26400 })),
            Some((527, sim::Pos { x: 61728, y: 27744 })),
            Some((528, sim::Pos { x: 59232, y: 27744 })),
            Some((529, sim::Pos { x: 63840, y: 25440 })),
            Some((531, sim::Pos { x: 63264, y: 29472 })),
            Some((531, sim::Pos { x: 65376, y: 24096 })),
            Some((532, sim::Pos { x: 62688, y: 23328 })),
            Some((533, sim::Pos { x: 57888, y: 25440 })),
            Some((531, sim::Pos { x: 62112, y: 30048 })),
            Some((532, sim::Pos { x: 58464, y: 23520 })),
            Some((532, sim::Pos { x: 63648, y: 24480 })),
            Some((533, sim::Pos { x: 60960, y: 22368 })),
            Some((532, sim::Pos { x: 60768, y: 28704 })),
            Some((534, sim::Pos { x: 58272, y: 27360 })),
            Some((534, sim::Pos { x: 59808, y: 28704 })),
            Some((534, sim::Pos { x: 61728, y: 28704 })),
            Some((534, sim::Pos { x: 58848, y: 28704 })),
            Some((534, sim::Pos { x: 64800, y: 25440 })),
            Some((534, sim::Pos { x: 60768, y: 29664 })),
            Some((414, sim::Pos { x: 65376, y: 27360 })),
            Some((414, sim::Pos { x: 65376, y: 23136 })),
            Some((417, sim::Pos { x: 62688, y: 27744 })),
            Some((417, sim::Pos { x: 61920, y: 22368 })),
            Some((417, sim::Pos { x: 57504, y: 26400 })),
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
                    builder: 10,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47328, y: 11232 })),
            Some((423, sim::Pos { x: 48288, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((438, sim::Pos { x: 48096, y: 8160 })),
            Some((521, sim::Pos { x: 46176, y: 10464 })),
            Some((526, sim::Pos { x: 47904, y: 12192 })),
            Some((527, sim::Pos { x: 49248, y: 11232 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((414, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 45024, y: 12000 })),
            Some((418, sim::Pos { x: 46176, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 49056, y: 8160 })),
            Some((418, sim::Pos { x: 47136, y: 7200 })),
            Some((417, sim::Pos { x: 48864, y: 12192 })),
            Some((418, sim::Pos { x: 46176, y: 6624 })),
            Some((419, sim::Pos { x: 43488, y: 7392 })),
            Some((420, sim::Pos { x: 45984, y: 12768 })),
            Some((423, sim::Pos { x: 46944, y: 13152 })),
            Some((424, sim::Pos { x: 48096, y: 7200 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((427, sim::Pos { x: 50208, y: 11040 })),
            Some((428, sim::Pos { x: 45024, y: 12960 })),
            Some((430, sim::Pos { x: 49056, y: 7200 })),
            Some((439, sim::Pos { x: 49056, y: 10080 })),
            Some((439, sim::Pos { x: 49440, y: 9120 })),
            Some((439, sim::Pos { x: 44064, y: 11040 })),
            Some((439, sim::Pos { x: 44064, y: 12000 })),
            Some((439, sim::Pos { x: 49824, y: 12192 })),
            Some((439, sim::Pos { x: 50016, y: 8160 })),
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
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47328, y: 11232 })),
            Some((423, sim::Pos { x: 48288, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((438, sim::Pos { x: 48096, y: 8160 })),
            Some((522, sim::Pos { x: 46176, y: 10464 })),
            Some((526, sim::Pos { x: 47904, y: 12192 })),
            Some((527, sim::Pos { x: 49248, y: 11232 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((532, sim::Pos { x: 44832, y: 12000 })),
            Some((533, sim::Pos { x: 48864, y: 12192 })),
            Some((534, sim::Pos { x: 44064, y: 9120 })),
            Some((535, sim::Pos { x: 46560, y: 7008 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((415, sim::Pos { x: 44640, y: 14304 })),
            Some((417, sim::Pos { x: 45984, y: 12768 })),
            Some((418, sim::Pos { x: 44064, y: 8160 })),
            Some((419, sim::Pos { x: 45600, y: 6816 })),
            Some((420, sim::Pos { x: 48480, y: 7200 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((427, sim::Pos { x: 50208, y: 11040 })),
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
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((416, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 50016, y: 2784 })),
            Some((418, sim::Pos { x: 49056, y: 2784 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51360, y: 1248 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 50976, y: 2976 })),
            Some((423, sim::Pos { x: 51936, y: 2592 })),
            Some((424, sim::Pos { x: 50208, y: 3936 })),
            Some((425, sim::Pos { x: 48096, y: 2976 })),
            Some((426, sim::Pos { x: 51168, y: 3936 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((437, sim::Pos { x: 48864, y: 3936 })),
            Some((438, sim::Pos { x: 52128, y: 3552 })),
            Some((523, sim::Pos { x: 48288, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((523, sim::Pos { x: 51168, y: 288 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 49824, y: 5856 })),
            Some((418, sim::Pos { x: 50784, y: 5856 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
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
                    scout_to: sim::Pos { x: 22776, y: 62616 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 21408, y: 61344 },
                },
                square: [
                    sim::Pos { x: 22776, y: 60216 },
                    sim::Pos { x: 20376, y: 60216 },
                    sim::Pos { x: 20376, y: 62616 },
                    sim::Pos { x: 22776, y: 62616 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 20640, y: 62880 })),
            Some((418, sim::Pos { x: 19872, y: 61920 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 21600, y: 63456 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 23520, y: 62688 })),
            Some((425, sim::Pos { x: 19680, y: 62880 })),
            Some((426, sim::Pos { x: 21600, y: 64416 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((437, sim::Pos { x: 23520, y: 60768 })),
            Some((437, sim::Pos { x: 19680, y: 63840 })),
            Some((438, sim::Pos { x: 24096, y: 61728 })),
            Some((524, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 18720, y: 62304 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 24480, y: 62688 })),
            Some((527, sim::Pos { x: 18912, y: 61344 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 19680, y: 60384 })),
            Some((524, sim::Pos { x: 24096, y: 63648 })),
            Some((527, sim::Pos { x: 18720, y: 63264 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25440, y: 62304 })),
            Some((531, sim::Pos { x: 17760, y: 63264 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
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
                    scout_to: sim::Pos { x: 25848, y: 62616 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 60216 },
                    sim::Pos { x: 23448, y: 60216 },
                    sim::Pos { x: 23448, y: 62616 },
                    sim::Pos { x: 25848, y: 62616 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21216, y: 60768 })),
            Some((419, sim::Pos { x: 22176, y: 60192 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 19488, y: 62304 })),
            Some((425, sim::Pos { x: 21600, y: 64416 })),
            Some((425, sim::Pos { x: 23712, y: 62688 })),
            Some((437, sim::Pos { x: 19680, y: 61344 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((437, sim::Pos { x: 23136, y: 60768 })),
            Some((437, sim::Pos { x: 24096, y: 61728 })),
            Some((438, sim::Pos { x: 19680, y: 64224 })),
            Some((522, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 18528, y: 62304 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((531, sim::Pos { x: 17568, y: 58848 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((532, sim::Pos { x: 24096, y: 60768 })),
            Some((532, sim::Pos { x: 18720, y: 61344 })),
            Some((532, sim::Pos { x: 18720, y: 63264 })),
            Some((533, sim::Pos { x: 24672, y: 62688 })),
            Some((534, sim::Pos { x: 18720, y: 64224 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((534, sim::Pos { x: 17760, y: 63264 })),
            Some((534, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17568, y: 62304 })),
            Some((417, sim::Pos { x: 19680, y: 60384 })),
            Some((417, sim::Pos { x: 22176, y: 65376 })),
            Some((417, sim::Pos { x: 22752, y: 59232 })),
            Some((418, sim::Pos { x: 21792, y: 59232 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58272 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
            Some((418, sim::Pos { x: 17760, y: 60576 })),
            Some((419, sim::Pos { x: 18720, y: 58464 })),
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
                    scout_to: sim::Pos { x: 46392, y: 9624 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 46392, y: 12024 },
                    sim::Pos { x: 48792, y: 12024 },
                    sim::Pos { x: 48792, y: 9624 },
                    sim::Pos { x: 46392, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 47520, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 46944, y: 11232 })),
            Some((423, sim::Pos { x: 47904, y: 11232 })),
            Some((424, sim::Pos { x: 45984, y: 11424 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((425, sim::Pos { x: 47520, y: 8160 })),
            Some((437, sim::Pos { x: 48480, y: 8928 })),
            Some((437, sim::Pos { x: 45024, y: 9504 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 48864, y: 11232 })),
            Some((438, sim::Pos { x: 47904, y: 12192 })),
            Some((522, sim::Pos { x: 48864, y: 9888 })),
            Some((526, sim::Pos { x: 45024, y: 11424 })),
            Some((527, sim::Pos { x: 45984, y: 12384 })),
            Some((528, sim::Pos { x: 48480, y: 7968 })),
            Some((529, sim::Pos { x: 44064, y: 10080 })),
            Some((530, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 48864, y: 12192 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 45024, y: 12384 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((532, sim::Pos { x: 49824, y: 11232 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 45984, y: 13344 })),
            Some((534, sim::Pos { x: 48480, y: 7008 })),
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
];

/// **The twenty-first's pins**, row for row with [`TWENTY_FIRST_ROWS`]: `None`
/// while a row is untaken (item 5178's declaration). The `// runNNNN: row R`
/// line over each entry is what `repin_held.py` keys on, by its run
/// (`REPLAYED`): the third battery's table holds the same row numbers.
pub(crate) const TWENTY_FIRST_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2366: row 5
    Some(super::held_out::FirstScore {
        last: Some(8502),
        found: super::held_out::Score {
            states: 8503,
            agreed: [
                8503, 8503, 8503, 8503, 8503, 8503, 8503, 8503, 8503, 8503, 8503, 8503,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2367: row 25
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
    // run2368: row 45
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5313, 5333, 24001, 5857, 5355, 5329, 5313, 5329, 5376, 7074, 5599, 5330,
            ],
            first: &[
                ("units", (5313, Some(184379706), 3467863494)),
                ("builds", (5333, Some(2956016812), 4000136578)),
                ("ammo", (5328, Some(3040382258), 1249217622)),
                ("deaths", (5355, Some(964778), 17873067)),
                ("groups", (5329, Some(2237018773), 1815491142)),
                ("guys", (5313, Some(2851346506), 2594706646)),
                ("leaders", (5329, Some(2883128961), 4056944255)),
                ("cities", (5376, Some(1685927355), 1980511676)),
                ("items", (5862, Some(3796774877), 2320379741)),
                ("goods", (5599, Some(2703531906), 3294666636)),
                ("world", (5330, Some(1458901842), 1631786062)),
            ],
            over: None,
        },
        // Item 5196's rule, on the tree with item 5193 merged: 5313 -> 7967
        // (units; world 9708, guys 9707), items whole 24,001 of 24,001. The
        // standing turn reads `guy_flags & 2` whole: a pair of pushes that
        // cancel still takes the body's turn (RECGAME §79). Item 5197's
        // rule: 7967 -> 9707 (units 8,500 -> 9,707 agreeing): a captured
        // city's old centre leaves its city before it closes, so who 6's
        // Town `6/2062`'s arrow on the Light Horse `5/128` on 7966 takes no
        // Obsidian term, 5 not 6 (RECGAME §84).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                9707, 9789, 24001, 9791, 9795, 9807, 9707, 9795, 9833, 24001, 10302, 9709,
            ],
            first: &[
                ("units", (9707, Some(3812852923), 3138684089)),
                ("builds", (9789, Some(2553903699), 398162500)),
                ("ammo", (9791, Some(607230506), 2233506217)),
                ("deaths", (9795, Some(862221671), 371225958)),
                ("groups", (9807, Some(1458702546), 3898277896)),
                ("guys", (9707, Some(2661282500), 2300900135)),
                ("leaders", (9789, Some(914860144), 236497006)),
                ("cities", (9789, Some(331606492), 1560209870)),
                ("goods", (10302, Some(1373219864), 1459072152)),
                ("world", (9708, Some(2842142438), 2844894950)),
            ],
            over: None,
        }),
    }),
    // run2369: row 65
    Some(super::held_out::FirstScore {
        last: Some(14510),
        found: super::held_out::Score {
            states: 14511,
            agreed: [
                6583, 6589, 14511, 6589, 6592, 6583, 6589, 6591, 6589, 7804, 7627, 6591,
            ],
            first: &[
                ("units", (6583, Some(668473630), 165604442)),
                ("builds", (6589, Some(3474054243), 49667225)),
                ("ammo", (6589, Some(4150285266), 2712556689)),
                ("deaths", (6592, Some(1186308187), 1677303900)),
                ("groups", (6583, Some(3404253865), 4257532586)),
                ("guys", (6589, Some(1371826733), 4151863642)),
                ("leaders", (6589, Some(2364132616), 3482307850)),
                ("cities", (6589, Some(3787951977), 2219741069)),
                ("items", (7656, Some(1435775158), 1378103470)),
                ("goods", (7018, Some(66954065), 109880209)),
                ("world", (6591, Some(3416442304), 2347025763)),
            ],
            over: None,
        },
        // Item 5200 (RECGAME §80): 6583 -> 11124 (units; ammo, deaths and
        // guys 11125). A group attack on a dead unit's slot is issued:
        // army 4 of who 6 charges on 6582, `Group::finish_insert@0070e620`
        // re-issues its leader's copied `ATTACK 1/46` (uid 323, dead), and
        // `Group::action_attack@00712490` asks only `whom >= 0`; group 387's
        // `order_num` 51 -> 52 and its 83 members' head `ATTACK`, as theirs.
        // Item 5203 (RECGAME §82): 11124 -> 13677 (units and guys; world
        // 13679), items and goods whole. `do_move@005f7b30`'s captain
        // retarget reads `near` by its number: `4/284` (TI 136) on 11123
        // retargets to the holder of `7/116` (uid 647) where our slot held
        // the dead uid 595, and its chase and attack go as theirs'.
        moved: Some(super::held_out::Score {
            states: 14511,
            agreed: [
                13677, 13693, 14511, 13681, 13776, 13773, 13677, 13699, 13704, 14511, 14511, 13679,
            ],
            first: &[
                ("units", (13677, Some(990309574), 2515529320)),
                ("builds", (13690, Some(49544431), 1072561357)),
                ("ammo", (13681, Some(1403996715), 1971669227)),
                ("deaths", (13776, Some(1869155241), 3053328872)),
                ("groups", (13685, Some(3606301972), 1457769747)),
                ("guys", (13677, Some(156211853), 469408519)),
                ("leaders", (13690, Some(2136071532), 3266108776)),
                ("cities", (13690, Some(1640436246), 1215828478)),
                ("world", (13679, Some(1870112751), 2504960097)),
            ],
            over: Some(14236),
        }),
    }),
    // run2370: row 85
    Some(super::held_out::FirstScore {
        last: Some(13332),
        found: super::held_out::Score {
            states: 13333,
            agreed: [
                2661, 2561, 13333, 2701, 2692, 2675, 2661, 2560, 2678, 8122, 2817, 2666,
            ],
            first: &[
                ("units", (2661, Some(1274584485), 1956552617)),
                ("builds", (2561, Some(2762391901), 3074867546)),
                ("ammo", (2661, Some(788211412), 3148162326)),
                ("deaths", (2692, Some(3083079419), 3507690715)),
                ("groups", (2675, Some(3350356147), 645750983)),
                ("guys", (2661, Some(1375406155), 2663320353)),
                ("leaders", (2560, Some(2269725595), 1900823244)),
                ("cities", (2678, Some(1682422572), 1674951468)),
                ("items", (2910, Some(3257755364), 1261661086)),
                ("goods", (2817, Some(4245837283), 377181672)),
                ("world", (2666, Some(3815768028), 2619801228)),
            ],
            over: Some(9909),
        },
        // Item 5195 (`docs/RECGAME.md` §78): `wonder_value`'s rival quarter
        // reads the live clock, `construct_time(0)`. On 2560 French who 5's
        // Versailles `5/2028` (156,328 of a stored 700,000) with its President
        // near is past the quarter of 526,315, and American who 2's
        // make-list offer of Versailles drops, as theirs: leaders 2560 ->
        // 9451, the first parting units and guys 9328; items whole; ours no
        // longer over on 9909. Item 5201 (`docs/RECGAME.md` §81): who 1's
        // bribe on the tick from 9327 leaves the copy `1/88`'s trackless crew
        // on the unit's angle (1927872512) where guy 0 takes the old figure's
        // (-2029096344), as theirs: units and guys 9328 -> 9441.
        moved: Some(super::held_out::Score {
            states: 13333,
            agreed: [
                9441, 9451, 13333, 9441, 9458, 9449, 9441, 9451, 9457, 13333, 10119, 9446,
            ],
            first: &[
                ("units", (9441, Some(2484896466), 70091466)),
                ("builds", (9451, Some(3656382325), 2500786305)),
                ("ammo", (9441, Some(1409189518), 3614279163)),
                ("deaths", (9458, Some(1803468240), 829468548)),
                ("groups", (9449, Some(763457712), 2883416235)),
                ("guys", (9441, Some(220920388), 2484402748)),
                ("leaders", (9451, Some(2392182525), 1120587408)),
                ("cities", (9455, Some(1499969847), 3164256535)),
                ("goods", (9879, Some(530409157), 864904909)),
                ("world", (9446, Some(1082216736), 1936478124)),
            ],
            over: None,
        }),
    }),
    // run2371: row 105
    Some(super::held_out::FirstScore {
        last: Some(17337),
        found: super::held_out::Score {
            states: 17338,
            agreed: [
                6485, 6501, 17338, 6564, 6532, 6519, 6485, 6491, 6518, 8179, 6832, 6486,
            ],
            first: &[
                ("units", (6485, Some(500588264), 4215561886)),
                ("builds", (6496, Some(3754376827), 1285897865)),
                ("ammo", (6485, Some(1099017473), 3130372914)),
                ("deaths", (6532, Some(2874045567), 1068862855)),
                ("groups", (6514, Some(4112734338), 2633062529)),
                ("guys", (6485, Some(2433652792), 2421201035)),
                ("leaders", (6491, Some(335916409), 2914037111)),
                ("cities", (6496, Some(3341290140), 3457288862)),
                ("items", (7320, Some(883360768), 975635520)),
                ("goods", (6690, Some(2727955779), 1848135011)),
                ("world", (6486, Some(2880744264), 2482350376)),
            ],
            over: Some(16015),
        },
        // Item 5196: 6485 -> 7749 (deaths; units, ammo and guys 7974). Who
        // 4's `4/0` (TI 272, land) is pushed twice after its walk on 6483,
        // 505123840 -> 696011264 -> 505123840: the facing is back on
        // `frame_facing` and `guy_flags & 2` stands (10 on both dumps of
        // 6484), so `Guy::move`'s standing turn is skipped, as theirs.
        // Item 5202: 7749 -> 7974 (deaths 7749 -> 7991; units, builds, ammo
        // and guys 7974). Who 1's Supply Wagon `1/55` (TI 63, land, three
        // trackless figures) dies on 7748 with its `pos` a step ahead of guy
        // 0's body; its two crew records lie on guy 0's point, (60573,
        // 46870), as theirs, not on the `pos`, (60596, 46878).
        moved: Some(super::held_out::Score {
            states: 17338,
            agreed: [
                7974, 7981, 17338, 7976, 7991, 7985, 7974, 7980, 7998, 15712, 8138, 7978,
            ],
            first: &[
                ("units", (7974, Some(719474684), 1429099766)),
                ("builds", (7974, Some(2503348921), 1682051769)),
                ("ammo", (7974, Some(3280849412), 2683029933)),
                ("deaths", (7991, Some(1962889281), 2186235970)),
                ("groups", (7983, Some(2945684980), 1345623541)),
                ("guys", (7974, Some(1051235834), 2137299458)),
                ("leaders", (7980, Some(498589532), 2541870930)),
                ("cities", (7986, Some(90518083), 1391538765)),
                ("items", (10192, Some(1), 975635520)),
                ("goods", (8138, Some(3746912849), 3753335313)),
                ("world", (7978, Some(660203924), 3079203837)),
            ],
            over: None,
        }),
    }),
    // run2372: row 125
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
    // run2373: row 145
    Some(super::held_out::FirstScore {
        last: Some(6876),
        found: super::held_out::Score {
            states: 6877,
            agreed: [
                6877, 6877, 6877, 6877, 6877, 6877, 6877, 6877, 6877, 6877, 6877, 6877,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-first's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_FIRST_SCORES`] alone. Item 5178's declaration:
/// (0, 0); taken and pinned as found (runs 2366 to 2373): (4, 8), rows 5,
/// 25, 125 and 145 whole.
pub(crate) const TWENTY_FIRST_LINE: (usize, usize) = (4, 8);

/// **The twenty-first battery** (item 5178; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 5 by
/// run) read it as they read the twenty. Item 5178 mints every file; row
/// `k` is `run2366 + k`.
pub(crate) const TWENTY_FIRST: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-first",
    item: 5178,
    run: 2366,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_FIRST,
    scores: &TWENTY_FIRST_SCORES,
    scores_name: "TWENTY_FIRST_SCORES",
    line: TWENTY_FIRST_LINE,
    frames: TWENTY_FIRST_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_FIRST`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_FIRST, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_FIRST_FRAMES}.rcx",
            TWENTY_FIRST.item_of(k),
            TWENTY_FIRST_ROWS[k]
        )
    }

    /// **The twenty-first declaration** (item 5178's first act, before any
    /// file): each row of [`TWENTY_FIRST_ROWS`] with [`TWENTY_FIRST_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_FIRST_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_FIRST_HUMANS`]. `RON_HELD_OUT_PRINT=21`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_first_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "21");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_FIRST_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_FIRST_EIGHTS,
                TWENTY_FIRST_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_FIRST_EIGHTS.teams.to_vec(),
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
                (TWENTY_FIRST_EXTENTS[k], TWENTY_FIRST_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_FIRST_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_FIRST[k];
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
                Ok(TWENTY_FIRST_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_FIRST: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_FIRST_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 5's eight are the twenty-first's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the third
    /// battery's, whose rows these are at another size. Residue 5 has no
    /// ninth while `Start:` counts no row 165.
    #[test]
    fn residue_5_s_eight_are_the_twenty_first_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 5 + 20 * j).collect();
        assert_eq!(TWENTY_FIRST_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 165,
                "row 165 stands: a ninth of residue 5"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_FIRST.iter().enumerate() {
            assert_eq!(h.row, TWENTY_FIRST_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::THIRD.table[k].row,
                "the third battery's row {k}"
            );
        }
    }

    /// **The twenty-first's files are minted** (item 5178): opt-in by
    /// `RON_TWENTY_FIRST_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_FIRST_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_FIRST_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_first_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_FIRST_DRAFTS"),
            std::env::var_os("RON_TWENTY_FIRST_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_FIRST_DRAFTS and RON_TWENTY_FIRST_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_FIRST_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_FIRST_ROUND_LAST),
                Ok(TWENTY_FIRST_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_FIRST_HUMANS[k],
                TWENTY_FIRST_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_FIRST_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-first's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_FIRST_FRAMES`].
    #[test]
    fn the_twenty_first_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_FIRST.iter().enumerate() {
            let (Some(rcx), _) = paths(k) else {
                eprintln!("skipping: no {}", file_name(k));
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
            assert_eq!(
                orders,
                super::super::held_out::building_orders(
                    &TWENTY_FIRST_HUMANS[k],
                    TWENTY_FIRST_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_FIRST_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twenty-first's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// Four tests of two rows from the declaration, as the nineteenth's
    /// rows 0 and 20 walked 48,002 states in one (item 5126): two games of
    /// 24,001 states stay under the isolated runner's 1800 s.
    #[test]
    fn the_twenty_first_held_out_games_score_as_pinned_rows_5_and_25() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIRST, &[0, 1]);
    }

    /// The second of [`the_twenty_first_held_out_games_score_as_pinned_rows_5_and_25`]:
    /// rows 45 and 65.
    #[test]
    fn the_twenty_first_held_out_games_score_as_pinned_rows_45_and_65() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIRST, &[2, 3]);
    }

    /// The third of [`the_twenty_first_held_out_games_score_as_pinned_rows_5_and_25`]:
    /// rows 85 and 105.
    #[test]
    fn the_twenty_first_held_out_games_score_as_pinned_rows_85_and_105() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIRST, &[4, 5]);
    }

    /// The last of [`the_twenty_first_held_out_games_score_as_pinned_rows_5_and_25`]:
    /// rows 125 and 145.
    #[test]
    fn the_twenty_first_held_out_games_score_as_pinned_rows_125_and_145() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIRST, &[6, 7]);
    }

    /// **The twenty-first's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_first_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_FIRST);
    }
}
