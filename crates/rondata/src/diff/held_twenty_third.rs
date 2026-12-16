//! **Parity held out, twenty-third** (item 5212; DECISIONS 179 §4, 182 §3):
//! residue 3's rows, the fifth battery's, played again on the Huge map
//! with eight seats, four teams of two, the fifteenth's length and human:
//! the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The fifth battery played
//! these eight lobbies on the small map with three seats; the original
//! has not played any of them at the Huge size with eight. Declared
//! whole, eight rows, before any file: [`TWENTY_THIRD_ROWS`]. Every row's
//! lobby holds two seats of its own and reaches eight with item 5100's
//! Huge additions; every row builds in this crate's map chain at 90 by 90
//! and gives the rule a human, so none stands refused. The lobbies' own
//! AI tribes are 12, 11, 18, 18, 9, 14, 11 and 15, row for row; two rows
//! seat a tribe twice, as the twenty-first's rows 5 and 125 did: row 3
//! two Goths (Alaric, the lobby's, and Alaric, the third addition) and
//! row 103 two Chinese (Wu Di, the lobby's, and Shi Huangdi, the fifth).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-third's rows** (item 5212): residue 3's rows of
/// `lobbies_on_disk`, the rule's eight (three Great Sahara, two East
/// Indies, two Great Lakes and one Sea Power by their `MAP_STYLE`),
/// each with [`TWENTY_THIRD_EIGHTS`] on the page.
pub(crate) const TWENTY_THIRD_ROWS: [usize; 8] = [3, 23, 43, 63, 83, 103, 123, 143];

/// **The twenty-third's additions are the eighteenth's**, as the
/// nineteenth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_THIRD_OWN`]).
pub(crate) const TWENTY_THIRD_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_THIRD_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_THIRD_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_THIRD_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_THIRD_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-third's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_THIRD_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-third's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_THIRD_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-third's rows, as declared** (item 5212, before any file):
/// each row of [`TWENTY_THIRD_ROWS`] with [`TWENTY_THIRD_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=23`. Each is played to
/// [`TWENTY_THIRD_FRAMES`] with its human of [`TWENTY_THIRD_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2405`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_THIRD: [HeldOut; 8] = [
    HeldOut {
        row: 3,
        capture: "gamelog-run1000-greatsahara-german-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 12; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xef11af2a09797e0e,
    },
    HeldOut {
        row: 23,
        capture: "gamelog-run1126-atlanticseapower-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5f2ffd1d46c966e7,
    },
    HeldOut {
        row: 43,
        capture: "gamelog-run1227-greatsahara-iroquois-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 18; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Seneca",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x963cbf24aadb6a55,
    },
    HeldOut {
        row: 63,
        capture: "gamelog-run1290-eastindies-iroquois-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 18; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Seneca",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xffb08864fdb8a4d2,
    },
    HeldOut {
        row: 83,
        capture: "gamelog-run1367-greatlakes-spanish-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x684c5ada9a82763c,
    },
    HeldOut {
        row: 103,
        capture: "gamelog-run1430-eastindies-chinese-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 14; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Wu Di",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xf07d244fce1dcf4b,
    },
    HeldOut {
        row: 123,
        capture: "gamelog-run4-gunpowder-nubian-leaders9.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 289",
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
        digest: 0x45c609cffaffa482,
    },
    HeldOut {
        row: 143,
        capture: "gamelog-run960-greatsahara-japanese-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6f492032f4b3c6df,
    },
];

/// **The twenty-third's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_THIRD`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_THIRD_ROUND_LAST`].
pub(crate) const TWENTY_THIRD_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 47520, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 48096, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45600, y: 11424 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 9504 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((437, sim::Pos { x: 49056, y: 11040 })),
            Some((438, sim::Pos { x: 48288, y: 12000 })),
            Some((522, sim::Pos { x: 47136, y: 11040 })),
            Some((526, sim::Pos { x: 44640, y: 11424 })),
            Some((527, sim::Pos { x: 45792, y: 12384 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 47712, y: 12960 })),
            Some((533, sim::Pos { x: 49248, y: 12000 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((532, sim::Pos { x: 46752, y: 13152 })),
            Some((534, sim::Pos { x: 44832, y: 12384 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
            Some((414, sim::Pos { x: 51552, y: 8160 })),
            Some((414, sim::Pos { x: 51168, y: 7200 })),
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
                    scout_to: sim::Pos { x: 7416, y: 34200 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 4704, y: 34464 },
                },
                square: [
                    sim::Pos { x: 7416, y: 36600 },
                    sim::Pos { x: 5016, y: 36600 },
                    sim::Pos { x: 5016, y: 34200 },
                    sim::Pos { x: 7416, y: 34200 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 7968, y: 32160 })),
            Some((417, sim::Pos { x: 3744, y: 35040 })),
            Some((418, sim::Pos { x: 5664, y: 35040 })),
            Some((419, sim::Pos { x: 3744, y: 34080 })),
            Some((420, sim::Pos { x: 5664, y: 34080 })),
            Some((423, sim::Pos { x: 2784, y: 35424 })),
            Some((424, sim::Pos { x: 2784, y: 36384 })),
            Some((425, sim::Pos { x: 6624, y: 34272 })),
            Some((425, sim::Pos { x: 4320, y: 37728 })),
            Some((437, sim::Pos { x: 3744, y: 36576 })),
            Some((437, sim::Pos { x: 5664, y: 33120 })),
            Some((437, sim::Pos { x: 7392, y: 36000 })),
            Some((437, sim::Pos { x: 6624, y: 33312 })),
            Some((438, sim::Pos { x: 1824, y: 35424 })),
            Some((522, sim::Pos { x: 5280, y: 36384 })),
            Some((527, sim::Pos { x: 1824, y: 36384 })),
            Some((527, sim::Pos { x: 4704, y: 38688 })),
            Some((531, sim::Pos { x: 1248, y: 38496 })),
            Some((531, sim::Pos { x: 2208, y: 39456 })),
            Some((531, sim::Pos { x: 6048, y: 30816 })),
            Some((531, sim::Pos { x: 7008, y: 31200 })),
            Some((534, sim::Pos { x: 6624, y: 32352 })),
            Some((534, sim::Pos { x: 864, y: 35616 })),
            Some((531, sim::Pos { x: 8928, y: 32736 })),
            Some((531, sim::Pos { x: 1248, y: 39456 })),
            Some((534, sim::Pos { x: 1248, y: 37344 })),
            Some((534, sim::Pos { x: 3744, y: 39456 })),
            Some((531, sim::Pos { x: 5664, y: 39456 })),
            Some((534, sim::Pos { x: 4704, y: 39648 })),
            Some((531, sim::Pos { x: 4896, y: 30816 })),
            Some((531, sim::Pos { x: 9312, y: 36384 })),
            Some((531, sim::Pos { x: 7968, y: 31200 })),
            Some((534, sim::Pos { x: 8928, y: 31776 })),
            Some((414, sim::Pos { x: 6624, y: 39264 })),
            Some((417, sim::Pos { x: 7392, y: 36960 })),
            Some((417, sim::Pos { x: 5280, y: 32160 })),
            Some((418, sim::Pos { x: 2784, y: 34464 })),
            Some((418, sim::Pos { x: 3360, y: 37728 })),
            Some((418, sim::Pos { x: 7584, y: 35040 })),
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
            Some((437, sim::Pos { x: 47328, y: 11232 })),
            Some((437, sim::Pos { x: 48288, y: 11040 })),
            Some((437, sim::Pos { x: 45216, y: 10272 })),
            Some((521, sim::Pos { x: 46176, y: 10464 })),
            Some((414, sim::Pos { x: 43680, y: 13344 })),
            Some((414, sim::Pos { x: 50208, y: 13344 })),
            Some((417, sim::Pos { x: 48480, y: 9120 })),
            Some((418, sim::Pos { x: 46944, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 9312 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((521, sim::Pos { x: 45216, y: 11232 })),
            Some((526, sim::Pos { x: 47904, y: 8160 })),
            Some((527, sim::Pos { x: 47904, y: 12192 })),
            Some((528, sim::Pos { x: 49248, y: 11424 })),
            Some((414, sim::Pos { x: 48288, y: 5472 })),
            Some((417, sim::Pos { x: 45024, y: 8352 })),
            Some((418, sim::Pos { x: 46944, y: 7200 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 44256, y: 10272 })),
            Some((423, sim::Pos { x: 48864, y: 8160 })),
            Some((419, sim::Pos { x: 45984, y: 6816 })),
            Some((418, sim::Pos { x: 47904, y: 7200 })),
            Some((419, sim::Pos { x: 46176, y: 5856 })),
            Some((420, sim::Pos { x: 45984, y: 12768 })),
            Some((423, sim::Pos { x: 44256, y: 11232 })),
            Some((424, sim::Pos { x: 44064, y: 9312 })),
            Some((425, sim::Pos { x: 44832, y: 12192 })),
            Some((427, sim::Pos { x: 48864, y: 12384 })),
            Some((428, sim::Pos { x: 46944, y: 13152 })),
            Some((430, sim::Pos { x: 47904, y: 13152 })),
            Some((437, sim::Pos { x: 50208, y: 11040 })),
            Some((439, sim::Pos { x: 49056, y: 10080 })),
            Some((439, sim::Pos { x: 49440, y: 9120 })),
            Some((439, sim::Pos { x: 48864, y: 7200 })),
            Some((439, sim::Pos { x: 49824, y: 8160 })),
            Some((439, sim::Pos { x: 45024, y: 13152 })),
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
                    scout_to: sim::Pos { x: 25848, y: 61848 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 21984, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 59448 },
                    sim::Pos { x: 23448, y: 59448 },
                    sim::Pos { x: 23448, y: 61848 },
                    sim::Pos { x: 25848, y: 61848 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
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
            Some((420, sim::Pos { x: 20256, y: 63072 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 21984, y: 60384 })),
            Some((425, sim::Pos { x: 23328, y: 63264 })),
            Some((433, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21984, y: 63456 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((438, sim::Pos { x: 19680, y: 61152 })),
            Some((522, sim::Pos { x: 21984, y: 64416 })),
            Some((526, sim::Pos { x: 19296, y: 63072 })),
            Some((527, sim::Pos { x: 23904, y: 61344 })),
            Some((528, sim::Pos { x: 19488, y: 64032 })),
            Some((529, sim::Pos { x: 18720, y: 62112 })),
            Some((530, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 18528, y: 64224 })),
            Some((532, sim::Pos { x: 24288, y: 63264 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 17952, y: 63072 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((532, sim::Pos { x: 18720, y: 61152 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((534, sim::Pos { x: 17760, y: 57888 })),
            Some((414, sim::Pos { x: 17760, y: 62112 })),
            Some((417, sim::Pos { x: 22944, y: 60384 })),
            Some((417, sim::Pos { x: 20448, y: 64992 })),
            Some((417, sim::Pos { x: 23904, y: 60384 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((419, sim::Pos { x: 21600, y: 59424 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 19488, y: 64992 })),
            Some((427, sim::Pos { x: 18720, y: 60192 })),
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
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((416, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 48864, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50592, y: 2784 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 48864, y: 2976 })),
            Some((423, sim::Pos { x: 51552, y: 672 })),
            Some((424, sim::Pos { x: 51552, y: 2592 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((426, sim::Pos { x: 47904, y: 2784 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((437, sim::Pos { x: 51168, y: 3744 })),
            Some((437, sim::Pos { x: 48864, y: 3936 })),
            Some((437, sim::Pos { x: 52512, y: 480 })),
            Some((438, sim::Pos { x: 52128, y: 3552 })),
            Some((523, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 50976, y: 4704 })),
            Some((523, sim::Pos { x: 53088, y: 1440 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((418, sim::Pos { x: 46944, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45984, y: 480 })),
            Some((418, sim::Pos { x: 49824, y: 5856 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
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
                    builder: 13,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 25848, y: 60984 },
                    sim::Pos { x: 23448, y: 60984 },
                    sim::Pos { x: 23448, y: 63384 },
                    sim::Pos { x: 25848, y: 63384 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 21600, y: 60576 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 21600, y: 63456 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 19680, y: 62880 })),
            Some((426, sim::Pos { x: 23712, y: 62304 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 19680, y: 63840 })),
            Some((438, sim::Pos { x: 23904, y: 61344 })),
            Some((524, sim::Pos { x: 22560, y: 59808 })),
            Some((526, sim::Pos { x: 18720, y: 62304 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 24672, y: 62304 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((447, sim::Pos { x: 18912, y: 60960 })),
            Some((520, sim::Pos { x: 18720, y: 63264 })),
            Some((524, sim::Pos { x: 21600, y: 59616 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 17760, y: 63264 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 18912, y: 60000 })),
            Some((418, sim::Pos { x: 22560, y: 58848 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((418, sim::Pos { x: 17952, y: 60384 })),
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
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((417, sim::Pos { x: 49056, y: 2208 })),
            Some((418, sim::Pos { x: 50208, y: 2784 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 1632 })),
            Some((423, sim::Pos { x: 51168, y: 2592 })),
            Some((424, sim::Pos { x: 48864, y: 480 })),
            Some((425, sim::Pos { x: 51552, y: 672 })),
            Some((437, sim::Pos { x: 48864, y: 3168 })),
            Some((424, sim::Pos { x: 50208, y: 3744 })),
            Some((425, sim::Pos { x: 51168, y: 3552 })),
            Some((426, sim::Pos { x: 52128, y: 3168 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((437, sim::Pos { x: 52512, y: 480 })),
            Some((437, sim::Pos { x: 48864, y: 4128 })),
            Some((437, sim::Pos { x: 47904, y: 3744 })),
            Some((438, sim::Pos { x: 46560, y: 1632 })),
            Some((524, sim::Pos { x: 48096, y: 1632 })),
            Some((527, sim::Pos { x: 51168, y: 4512 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 52128, y: 4128 })),
            Some((534, sim::Pos { x: 45600, y: 1632 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 47904, y: 2784 })),
            Some((418, sim::Pos { x: 46752, y: 2592 })),
            Some((418, sim::Pos { x: 49056, y: 5088 })),
            Some((418, sim::Pos { x: 46944, y: 3552 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 52128, y: 5088 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 672 })),
            Some((418, sim::Pos { x: 45792, y: 2592 })),
            Some((418, sim::Pos { x: 49824, y: 6048 })),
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
            Some((2005, 547)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 548)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 549)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 47520, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 48096, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45600, y: 11424 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 9504 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((437, sim::Pos { x: 49056, y: 11040 })),
            Some((438, sim::Pos { x: 48288, y: 12000 })),
            Some((522, sim::Pos { x: 47136, y: 11040 })),
            Some((526, sim::Pos { x: 44640, y: 11424 })),
            Some((527, sim::Pos { x: 45792, y: 12384 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 47712, y: 12960 })),
            Some((533, sim::Pos { x: 49248, y: 12000 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((532, sim::Pos { x: 46752, y: 13152 })),
            Some((534, sim::Pos { x: 44832, y: 12384 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
            Some((414, sim::Pos { x: 51552, y: 8160 })),
            Some((414, sim::Pos { x: 51168, y: 7200 })),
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

/// **The twenty-third's pins**, row for row with [`TWENTY_THIRD_ROWS`]: `None`
/// while a row is untaken (item 5212's declaration); all eight pinned as
/// found by item 5212 (runs 2405 to 2412).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the fifth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_THIRD_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2405: row 3
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2406: row 23
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2407: row 43
    Some(super::held_out::FirstScore {
        last: Some(5104),
        found: super::held_out::Score {
            states: 5105,
            agreed: [
                3393, 3464, 5105, 3447, 3465, 3451, 3395, 3449, 3473, 3869, 3546, 3395,
            ],
            first: &[
                ("units", (3393, Some(4085759424), 3735796188)),
                ("builds", (3458, Some(2075573051), 2206972735)),
                ("ammo", (3447, Some(473782018), 762402573)),
                ("deaths", (3465, Some(3882815245), 3887206158)),
                ("groups", (3393, Some(3191622994), 3084930383)),
                ("guys", (3395, Some(1443078073), 3066012183)),
                ("leaders", (3449, Some(2417436335), 3163104941)),
                ("cities", (3459, Some(408217148), 466806333)),
                ("items", (3869, Some(1447844519), 1126389229)),
                ("goods", (3509, Some(3671825438), 3790052384)),
                ("world", (3395, Some(2708558027), 2256556277)),
            ],
            over: None,
        },
        // Item 5214's rule (RECGAME §94): units and groups 3393, guys and
        // world 3395 and the rest -> whole, the row whole to the original's
        // close (5,105 of 5,105 on every line). On the tick that makes 3393
        // the Solduri `4/73` (TI 153), a follower, looks on its group's
        // attack-move; its captain `4/71` holds the Iroquois Scout `1/16`
        // (TI 79), which stands in a forest, and `valid_target_const`
        // refuses a forest tile's target to a melee asker, so theirs searches
        // and takes `1/18` where ours copied the captain's `1/16`.
        moved: Some(super::held_out::Score {
            states: 5105,
            agreed: [5105; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2408: row 63
    Some(super::held_out::FirstScore {
        last: Some(9829),
        found: super::held_out::Score {
            states: 9830,
            agreed: [
                7275, 7283, 9830, 7275, 7281, 7275, 7275, 7276, 7307, 9819, 7730, 7275,
            ],
            first: &[
                ("units", (7275, Some(3616678158), 582803251)),
                ("builds", (7283, Some(2651318138), 1541859083)),
                ("ammo", (7275, Some(3554682975), 2679908691)),
                ("deaths", (7281, Some(2293106080), 2273445280)),
                ("groups", (7275, Some(799267512), 2856311439)),
                ("guys", (7275, Some(1207628200), 796389938)),
                ("leaders", (7276, Some(2176058429), 2243232831)),
                ("cities", (7305, Some(3982840989), 300307651)),
                ("items", (8023, Some(1), 1114047648)),
                ("goods", (7440, Some(1595947765), 1235499760)),
                ("world", (7275, Some(3848902361), 3598423665)),
            ],
            over: None,
        },
        // Item 5220 (run2415, ranges from 7271): units, groups, guys 7275 ->
        // 9455, 8691, 9485, and nine lines whole. On 7274 the Culverin
        // Mahout 3/109 (TI 264, `unit_flags & 0x400`) runs its first idle
        // search; theirs skips the Man o' War 2/57 (TI 344, domain 1) under
        // `find_nearby_target@00648da0`'s `local_50` (`:328`-`:331`), where
        // ours took it and handed ATTACK to group 194 (RECGAME §95).
        // Item 5222: groups 8691 -> 9455 (9,450 -> 9,455 agreeing). On
        // 8690 who=3 army 1 closes with its record 196 emptied and
        // unlinked; `Army::close@006f8ea0` halts only a record whose
        // `army` names it, so theirs keeps `form` 0 where ours halted it
        // to -1 (RECGAME §98).
        // Item 5225: units, groups, guys 9455, 9455, 9485 -> whole; the
        // row is whole to the original's close (9829). On 9415 who=2 army
        // 5's `do_transporting` search answered 0 with its muster on a
        // damaged, attacked building's cell, (26, 46) + 1;
        // `Army::do_transporting@006f4690:108`-`:122` then puts it on the
        // city's own cell, (26, 48) + 1, and the forming move on 9454 sends
        // group 155 to `oy` 37824 where ours sent 36288 (RECGAME §104).
        moved: Some(super::held_out::Score {
            states: 9830,
            agreed: [9830; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2409: row 83
    Some(super::held_out::FirstScore {
        last: Some(4535),
        found: super::held_out::Score {
            states: 4536,
            agreed: [4536; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2410: row 103
    Some(super::held_out::FirstScore {
        last: Some(21683),
        found: super::held_out::Score {
            states: 21684,
            agreed: [
                6584, 6624, 21684, 6596, 6635, 6595, 6584, 6600, 6661, 7164, 6819, 4415,
            ],
            first: &[
                ("units", (6584, Some(363782520), 1021699074)),
                ("builds", (6603, Some(3365641392), 2798165178)),
                ("ammo", (6595, Some(1686028651), 4257988563)),
                ("deaths", (6599, Some(2210505926), 2093065413)),
                ("groups", (6595, Some(25787019), 1472297902)),
                ("guys", (6584, Some(608706369), 2231967487)),
                ("leaders", (6596, Some(131725113), 992278330)),
                ("cities", (6628, Some(3113743281), 2963796912)),
                ("items", (7164, Some(1316295084), 1322062254)),
                ("goods", (6627, Some(3777118354), 2116173938)),
                ("world", (4415, Some(1687307923), 653149942)),
            ],
            over: Some(16367),
        },
        // Item 5216 (run2416, ranges from 4411): world 4415 -> 6583. On 4414
        // a nuke closes who 2's building 2021, whose top row (y 220) does not
        // block; theirs unblocks the template's 1-bytes alone
        // (`mask_me@006312a0`), so the three tiles above it (56..58, 219),
        // Dock 2023's water apron, keep `BAD_PATH` and cell 4874's `bad` 15,
        // where ours unblocked the open row and read 12 (RECGAME §96).
        // Item 5226 (RECGAME §105): world 6583 -> 12136 (builds and
        // leaders), and ours plays to the take's end (`over` 16367 -> none).
        // A missile's launch runs its whole `Unit::process`, so the dead
        // Nuclear Missile's figure walks to its unit's point: the old 5/84's
        // guy 0 at the Battleship's rebirth into the slot on 6583 is
        // (62691, 28858) both sides, where ours stood (62592, 28800), and
        // the clear reaches column 1313 of block (82, 37) as theirs does.
        // Item 5227 (RECGAME §106): builds and leaders 12136 -> 15424
        // (units and world). Wu Di's assimilation of Major City 1/2036
        // (founder 5) sets it a Town whatever its level: `type` 415 both
        // sides on 12136, where ours kept 416, `gpiece` 56629, and the
        // leader's per-type counts one Town more and one Major City less.
        // Item 5232 (RECGAME §111): units 15424 -> 15898, world still 15424
        // (fog planes). Who 7 falls to who 6 on 15424: a defeated ground
        // owner exempts attrition, so Flamethrower 6/161's `attrition` is 0
        // both sides (ours 12); and `City::close` runs `lost_a_city` before
        // its member walk, so the defeat's hand-overs take their rings and
        // the 14 cells' `ROAD` goes as in theirs (19 ranges -> 3).
        // Item 5234 (RECGAME §113): world 15424 -> 15901. The capture closes
        // who 7's Space Program 7/2003 (TI 542) after its copy 6/2067
        // activates, and the close resyncs the fog: `seen` byte 1009 reads
        // 0xc0 both sides (ours 0x40), byte 1003 0x00 (ours 0x40), 3 ranges
        // -> 0 on 15424.
        // Item 5242 (RECGAME §121): the first parting 15898 -> 15901
        // (leaders alone); units, ammo and guys 15898 -> 16937/16938. Who 5
        // is defeated on 15897, and the captor's defeat now runs the
        // resign's unit walk: Fighter 5/69 dies quietly (gone both sides,
        // no deaths record), and the walk's clear of `0x40000` is the
        // unit's, so Transport Freighter 5/7, born after it, prints
        // `unit_masks` 0x40000 both sides (ours 0x0). 39 ranges -> 0 on
        // 15898. Items whole -> 20332, a regression by consequence: a draw
        // theirs makes on 20332 (call site 0x9377eb) behind the captor's
        // `effective_pop` parting on 15901 (ours 75, theirs 201), which
        // stood hidden behind 15898 before the build.
        // Item 5250 (RECGAME §129): leaders 15901 -> 16116. A defeated
        // leader leaves `plan_strategy`'s territory folds (`leader_flags &
        // 2`): who 4's `min_other_team_terr` reads {0, 2}'s 713 both sides
        // on 15901 (ours 587, the defeated team {5, 7}'s). Items stay on
        // 20332. On 16116 leaders record 5 (defeated who 5) parts on
        // `retargets` (+0x9f4): ours 0, theirs 1.
        // Item 5251 (RECGAME §130): leaders 16116 -> 16944, the row's first
        // parting 16116 -> units 16937. Both sides count one who-5 retarget
        // on 16115 (1 and 1); `Leaders::process_all` zeroes `+0x9f4` only
        // inside `leader_flags & 2`, so record 5 reads 1 both sides on 16116
        // (ours 0). Items 20332 -> 20402 and cities 17002 -> 17042; groups
        // 16965 -> 16961 and goods 18478 -> 17875, both behind units 16937.
        // Item 5257 (RECGAME §136): units 16937 -> 16950. `find_nearby_target`'s
        // siege-city arm tests the unit's `unit_masks & 0x40000` (6499e6):
        // who 5's Howitzer 5/31 (TI 271) holds 0x80001 both sides, so its
        // city find is `mandatory` 0 both sides on 16937 (ours 1). Leaders
        // 16944 -> 17216, groups 16961 -> 17239, goods 17875 -> 18478,
        // world 16941 -> 17212; items 20402 -> whole to 21684.
        // Item 5261 (RECGAME §140): units, builds, ammo, deaths, groups,
        // guys, leaders, cities and goods whole to 21684; world 17212 ->
        // 18653. `find_melee_target`'s idle computer rung tests the unit's
        // `unit_masks & 0x40000` (5ffd79): who 5's Flamethrower 5/59 (TI
        // 131) holds 0xe both sides, so it searches at 0x900, and 4/1586's
        // `targeted` reads 1 both sides on 16950 (ours 2, found at 0x1200).
        // Item 5263 (RECGAME §142): world 18653 -> whole to 21684, the row
        // whole. Citizen 3/172 (TI 50) leaves the Oil Platform 3/2026 (off
        // the builds line by 18652) aboard the new Freighter 3/14 (TI 322);
        // `remove_from_inside`'s
        // `add_to_world` and `insert_inside`'s `remove_from_world` paint and
        // clear its disc round (39182, 60167), so world record 7071's
        // `block.body` byte 0 reads 0x80 both sides on 18653 (ours 0xe0).
        moved: Some(super::held_out::Score {
            states: 21684,
            agreed: [21684; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2411: row 123
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                21480, 21936, 24001, 23990, 23352, 21174, 21914, 21926, 21936, 23526, 23295, 21914,
            ],
            first: &[
                ("units", (2778, Some(2477511383), 2404635350)),
                ("builds", (21936, Some(3297876034), 3622597934)),
                ("ammo", (21933, Some(1), 3835628585)),
                ("deaths", (22203, Some(3612413474), 3594849822)),
                ("groups", (2502, Some(4055046456), 4056095033)),
                ("guys", (21914, Some(3646892893), 2185702267)),
                ("leaders", (21926, Some(2213742973), 3978234300)),
                ("cities", (21936, Some(584420063), 818514658)),
                ("items", (23526, Some(421148050), 418264464)),
                ("goods", (23295, Some(2547801094), 2648726536)),
                ("world", (21914, Some(1679988385), 1749587989)),
            ],
            over: None,
        },
        // Item 5217 (RECGAME §97): groups 2502 -> 21999 and units 2778 ->
        // 21913, the row's first parting 2502 -> 21913 (units). On 2501
        // who 4's script asks tech 558 twice while 557 researches; theirs'
        // `can_queue` -> `could_queue` -> `can_make` refuses it on
        // `type_avail` before `research_tech_with_cost@009ee700` pushes, so
        // `last_group[4]` stays on the train's slot 1, where ours pushed the
        // building `4/2005` again and read slot 0. Item 5221 (RECGAME §99):
        // units 21913 -> 21914, world 21914 -> 21915, the row's first
        // parting 21913 -> 21914 (units, guys). On 21912 who 5's
        // Arquebusiers `5/48` (TI 98, stance 5) takes its army's `ATTACK_TO`
        // and is on duty, so theirs' `find_melee_target` passes its
        // hold-fire refusal (`LAB_005ffba3`) and takes the Citizen `2/20`.
        // Item 5223 (RECGAME §102): whole, every line 24,001 of 24,001
        // (units 21914 -> none, the row's first parting 21914 -> none). On
        // 21914 `5/48`'s `ATTACK` on `2/20` is out of range: theirs pushes
        // the approach `EXPLORE_TO` to (61176, 33288) above it, where ours
        // refused a hold-fire unit's non-mandatory attack, which neither
        // `do_attack@005f1b80` nor `fight@005fd4d0` does.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2412: row 143
    Some(super::held_out::FirstScore {
        last: Some(13508),
        found: super::held_out::Score {
            states: 13509,
            agreed: [13509; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-third's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_THIRD_SCORES`] alone. Item 5212's declaration:
/// (0, 0); its pins as found, all eight taken: (4, 8); item 5214's row 43
/// whole: (5, 8). **Computed since the pass of 2026-12-12** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here, and a
/// battery declared from this file inherits the line.
pub(crate) const TWENTY_THIRD_LINE: (usize, usize) = super::held_out::line_of(&TWENTY_THIRD_SCORES);

/// **The twenty-third battery** (item 5212; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 3 by
/// run) read it as they read the twenty-two. Item 5212 mints every file; row
/// `k` is `run2405 + k`.
pub(crate) const TWENTY_THIRD: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-third",
    item: 5212,
    run: 2405,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_THIRD,
    scores: &TWENTY_THIRD_SCORES,
    scores_name: "TWENTY_THIRD_SCORES",
    line: TWENTY_THIRD_LINE,
    frames: TWENTY_THIRD_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_THIRD`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_THIRD, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_THIRD_FRAMES}.rcx",
            TWENTY_THIRD.item_of(k),
            TWENTY_THIRD_ROWS[k]
        )
    }

    /// **The twenty-third declaration** (item 5212's first act, before any
    /// file): each row of [`TWENTY_THIRD_ROWS`] with [`TWENTY_THIRD_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_THIRD_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_THIRD_HUMANS`]. `RON_HELD_OUT_PRINT=23`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_third_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "23");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_THIRD_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_THIRD_EIGHTS,
                TWENTY_THIRD_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_THIRD_EIGHTS.teams.to_vec(),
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
                (TWENTY_THIRD_EXTENTS[k], TWENTY_THIRD_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_THIRD_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_THIRD[k];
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
                Ok(TWENTY_THIRD_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_THIRD: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_THIRD_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 3's eight are the twenty-third's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the fifth
    /// battery's, whose rows these are at another size. Row 163, the ninth
    /// of residue 3 now that `Start:` counts 164, is past the rule's eight
    /// and in neither, as the nineteenth's row 160.
    #[test]
    fn residue_3_s_eight_are_the_twenty_third_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 3 + 20 * j).collect();
        assert_eq!(TWENTY_THIRD_ROWS.to_vec(), rule);
        const { assert!(crate::diff::START_LOBBIES > 163, "row 163 stands") };
        for (k, h) in HELD_OUT_TWENTY_THIRD.iter().enumerate() {
            assert_eq!(h.row, TWENTY_THIRD_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::FIFTH.table[k].row,
                "the fifth battery's row {k}"
            );
        }
    }

    /// **The twenty-third's files are minted** (item 5212): opt-in by
    /// `RON_TWENTY_THIRD_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_THIRD_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_THIRD_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_third_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_THIRD_DRAFTS"),
            std::env::var_os("RON_TWENTY_THIRD_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_THIRD_DRAFTS and RON_TWENTY_THIRD_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_THIRD_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_THIRD_ROUND_LAST),
                Ok(TWENTY_THIRD_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_THIRD_HUMANS[k],
                TWENTY_THIRD_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_THIRD_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-third's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_THIRD_FRAMES`].
    #[test]
    fn the_twenty_third_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_THIRD.iter().enumerate() {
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
                    &TWENTY_THIRD_HUMANS[k],
                    TWENTY_THIRD_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_THIRD_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 3 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_3() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[0]);
    }

    /// Single-row score pin for row 23 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_23() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[1]);
    }

    /// Single-row score pin for row 43 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_43() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[2]);
    }

    /// Single-row score pin for row 63 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_63() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[3]);
    }

    /// Single-row score pin for row 83 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_83() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[4]);
    }

    /// Single-row score pin for row 103 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_103() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[5]);
    }

    /// Single-row score pin for row 123 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_123() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[6]);
    }

    /// Single-row score pin for row 143 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_third_held_out_games_score_as_pinned_row_143() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_THIRD, &[7]);
    }

    /// **The twenty-third's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_third_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_THIRD);
    }
}
