//! **Parity held out, twenty-second** (item 5198; DECISIONS 179 §4, 182 §3):
//! residue 15's rows, the fourth battery's, played again on the Huge map
//! with eight seats, four teams of two, the fifteenth's length and human:
//! the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The fourth battery played
//! these eight lobbies on the small map with two seats; the original has
//! not played any of them at the Huge size with eight. Declared whole,
//! eight rows, before any file: [`TWENTY_SECOND_ROWS`]. Every row's lobby
//! holds two seats of its own and reaches eight with item 5100's Huge
//! additions; every row builds in this crate's map chain at 90 by 90 and
//! gives the rule a human, so none stands refused. No row seats a tribe
//! twice: the lobbies' own AI tribes (11, 6, 22, 13, 13, 19, 0 and 19, row
//! for row) are none of the six additions' (20, 21, 12, 10, 14 and 7).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-second's rows** (item 5198): residue 15's rows of
/// `lobbies_on_disk`, every one of them (three Great Sahara, two East
/// Indies, two Southwest Mesa and one Great Lakes by their `MAP_STYLE`),
/// each with [`TWENTY_SECOND_EIGHTS`] on the page.
pub(crate) const TWENTY_SECOND_ROWS: [usize; 8] = [15, 35, 55, 75, 95, 115, 135, 155];

/// **The twenty-second's additions are the eighteenth's**, as the
/// nineteenth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_SECOND_OWN`]).
pub(crate) const TWENTY_SECOND_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_SECOND_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_SECOND_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_SECOND_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_SECOND_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-second's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_SECOND_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-second's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_SECOND_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-second's rows, as declared** (item 5198, before any file):
/// each row of [`TWENTY_SECOND_ROWS`] with [`TWENTY_SECOND_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=22`. Each is played to
/// [`TWENTY_SECOND_FRAMES`] with its human of [`TWENTY_SECOND_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2394`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_SECOND: [HeldOut; 8] = [
    HeldOut {
        row: 15,
        capture: "gamelog-run1118-southwestmesa-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xfaa6bedbc990544e,
    },
    HeldOut {
        row: 35,
        capture: "gamelog-run1193-greatsahara-roman-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x4b52162d5e6f2b0f,
    },
    HeldOut {
        row: 55,
        capture: "gamelog-run1272-eastindies-dutch-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xbe8d3bf4ac101445,
    },
    HeldOut {
        row: 75,
        capture: "gamelog-run1339-greatlakes-russian-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4d1ba9ffef051162,
    },
    HeldOut {
        row: 95,
        capture: "gamelog-run1400-eastindies-russian-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 13; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xc0e186d887881325,
    },
    HeldOut {
        row: 115,
        capture: "gamelog-run1525b-southwestmesa-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa36bdc00391dd845,
    },
    HeldOut {
        row: 135,
        capture: "gamelog-run895-greatsahara-aztec-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x84e56c945c26cead,
    },
    HeldOut {
        row: 155,
        capture: "gamelog-run988-greatsahara-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe551c822c0f442e3,
    },
];

/// **The twenty-second's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_SECOND`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_SECOND_ROUND_LAST`].
pub(crate) const TWENTY_SECOND_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 12792, y: 24984 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 10464, y: 22176 },
                },
                square: [
                    sim::Pos { x: 12792, y: 27384 },
                    sim::Pos { x: 10392, y: 27384 },
                    sim::Pos { x: 10392, y: 24984 },
                    sim::Pos { x: 12792, y: 24984 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 6816, y: 26400 })),
            Some((417, sim::Pos { x: 9120, y: 23712 })),
            Some((418, sim::Pos { x: 8544, y: 22752 })),
            Some((419, sim::Pos { x: 13152, y: 22752 })),
            Some((420, sim::Pos { x: 10080, y: 24288 })),
            Some((423, sim::Pos { x: 9120, y: 24672 })),
            Some((424, sim::Pos { x: 11040, y: 24672 })),
            Some((425, sim::Pos { x: 8160, y: 23712 })),
            Some((425, sim::Pos { x: 10080, y: 21024 })),
            Some((437, sim::Pos { x: 12192, y: 23136 })),
            Some((437, sim::Pos { x: 10080, y: 25248 })),
            Some((437, sim::Pos { x: 9120, y: 21216 })),
            Some((437, sim::Pos { x: 12192, y: 24096 })),
            Some((438, sim::Pos { x: 8160, y: 24672 })),
            Some((522, sim::Pos { x: 11040, y: 21216 })),
            Some((526, sim::Pos { x: 9120, y: 25632 })),
            Some((527, sim::Pos { x: 11040, y: 25632 })),
            Some((528, sim::Pos { x: 12000, y: 25056 })),
            Some((529, sim::Pos { x: 7200, y: 23712 })),
            Some((530, sim::Pos { x: 10080, y: 20064 })),
            Some((531, sim::Pos { x: 13152, y: 19680 })),
            Some((532, sim::Pos { x: 8160, y: 21024 })),
            Some((533, sim::Pos { x: 9120, y: 20256 })),
            Some((530, sim::Pos { x: 10080, y: 26208 })),
            Some((531, sim::Pos { x: 7584, y: 19104 })),
            Some((532, sim::Pos { x: 11040, y: 20256 })),
            Some((533, sim::Pos { x: 13152, y: 23712 })),
            Some((531, sim::Pos { x: 14112, y: 20640 })),
            Some((534, sim::Pos { x: 8160, y: 25632 })),
            Some((531, sim::Pos { x: 8736, y: 18528 })),
            Some((531, sim::Pos { x: 11424, y: 18528 })),
            Some((531, sim::Pos { x: 5472, y: 21792 })),
            Some((534, sim::Pos { x: 7200, y: 24672 })),
            Some((534, sim::Pos { x: 13152, y: 24672 })),
            Some((534, sim::Pos { x: 12000, y: 26016 })),
            Some((414, sim::Pos { x: 5472, y: 24480 })),
            Some((414, sim::Pos { x: 5856, y: 25440 })),
            Some((414, sim::Pos { x: 7776, y: 27360 })),
            Some((414, sim::Pos { x: 12384, y: 18720 })),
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
                    scout_to: sim::Pos { x: 25848, y: 61848 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 21984, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 59448 },
                    sim::Pos { x: 23448, y: 59448 },
                    sim::Pos { x: 23448, y: 61848 },
                    sim::Pos { x: 25848, y: 61848 },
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
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 20256, y: 62880 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 20256, y: 63840 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((438, sim::Pos { x: 21984, y: 64608 })),
            Some((521, sim::Pos { x: 19680, y: 60960 })),
            Some((526, sim::Pos { x: 19296, y: 62880 })),
            Some((527, sim::Pos { x: 23904, y: 61344 })),
            Some((528, sim::Pos { x: 19296, y: 63840 })),
            Some((529, sim::Pos { x: 18720, y: 61920 })),
            Some((530, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((414, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 23520, y: 60384 })),
            Some((417, sim::Pos { x: 20448, y: 64800 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((419, sim::Pos { x: 18720, y: 60576 })),
            Some((420, sim::Pos { x: 24288, y: 63264 })),
            Some((423, sim::Pos { x: 22560, y: 59424 })),
            Some((427, sim::Pos { x: 19488, y: 64800 })),
            Some((427, sim::Pos { x: 22560, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((428, sim::Pos { x: 23520, y: 65568 })),
            Some((430, sim::Pos { x: 18336, y: 64416 })),
            Some((432, sim::Pos { x: 20448, y: 65760 })),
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
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 51744, y: 4704 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46944, y: 2400 })),
            Some((418, sim::Pos { x: 50784, y: 4704 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 52704, y: 4512 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((419, sim::Pos { x: 53664, y: 4128 })),
            Some((427, sim::Pos { x: 45984, y: 2592 })),
            Some((427, sim::Pos { x: 45984, y: 480 })),
            Some((427, sim::Pos { x: 49632, y: 5856 })),
            Some((427, sim::Pos { x: 54432, y: 1248 })),
            Some((427, sim::Pos { x: 45984, y: 3552 })),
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
            Some((525, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 18720, y: 62304 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 24480, y: 62688 })),
            Some((527, sim::Pos { x: 18912, y: 61344 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 19680, y: 60384 })),
            Some((525, sim::Pos { x: 24096, y: 63648 })),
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
                    scout_to: sim::Pos { x: 12792, y: 24984 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 10464, y: 22176 },
                },
                square: [
                    sim::Pos { x: 12792, y: 27384 },
                    sim::Pos { x: 10392, y: 27384 },
                    sim::Pos { x: 10392, y: 24984 },
                    sim::Pos { x: 12792, y: 24984 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 6816, y: 26400 })),
            Some((417, sim::Pos { x: 9120, y: 23712 })),
            Some((418, sim::Pos { x: 8544, y: 22752 })),
            Some((419, sim::Pos { x: 13152, y: 22752 })),
            Some((420, sim::Pos { x: 10080, y: 24288 })),
            Some((423, sim::Pos { x: 9120, y: 24672 })),
            Some((424, sim::Pos { x: 11040, y: 24672 })),
            Some((425, sim::Pos { x: 8160, y: 23712 })),
            Some((425, sim::Pos { x: 10080, y: 21024 })),
            Some((437, sim::Pos { x: 12192, y: 23136 })),
            Some((437, sim::Pos { x: 10080, y: 25248 })),
            Some((437, sim::Pos { x: 9120, y: 21216 })),
            Some((437, sim::Pos { x: 12192, y: 24096 })),
            Some((438, sim::Pos { x: 8160, y: 24672 })),
            Some((522, sim::Pos { x: 11040, y: 21216 })),
            Some((526, sim::Pos { x: 9120, y: 25632 })),
            Some((527, sim::Pos { x: 11040, y: 25632 })),
            Some((528, sim::Pos { x: 12000, y: 25056 })),
            Some((529, sim::Pos { x: 7200, y: 23712 })),
            Some((530, sim::Pos { x: 10080, y: 20064 })),
            Some((531, sim::Pos { x: 13152, y: 19680 })),
            Some((532, sim::Pos { x: 8160, y: 21024 })),
            Some((533, sim::Pos { x: 9120, y: 20256 })),
            Some((530, sim::Pos { x: 10080, y: 26208 })),
            Some((531, sim::Pos { x: 7584, y: 19104 })),
            Some((532, sim::Pos { x: 11040, y: 20256 })),
            Some((533, sim::Pos { x: 13152, y: 23712 })),
            Some((531, sim::Pos { x: 14112, y: 20640 })),
            Some((534, sim::Pos { x: 8160, y: 25632 })),
            Some((531, sim::Pos { x: 8736, y: 18528 })),
            Some((531, sim::Pos { x: 11424, y: 18528 })),
            Some((531, sim::Pos { x: 5472, y: 21792 })),
            Some((534, sim::Pos { x: 7200, y: 24672 })),
            Some((534, sim::Pos { x: 13152, y: 24672 })),
            Some((534, sim::Pos { x: 12000, y: 26016 })),
            Some((414, sim::Pos { x: 5472, y: 24480 })),
            Some((414, sim::Pos { x: 5856, y: 25440 })),
            Some((414, sim::Pos { x: 7776, y: 27360 })),
            Some((414, sim::Pos { x: 12384, y: 18720 })),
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
                    scout_to: sim::Pos { x: 46392, y: 9624 },
                    capital: 2000,
                    builder: 1,
                    farm_at: sim::Pos { x: 48096, y: 10080 },
                },
                square: [
                    sim::Pos { x: 46392, y: 12024 },
                    sim::Pos { x: 48792, y: 12024 },
                    sim::Pos { x: 48792, y: 9624 },
                    sim::Pos { x: 46392, y: 9624 },
                ],
            },
            crew: &[2, 3, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 47328, y: 11232 })),
            Some((418, sim::Pos { x: 47520, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48288, y: 11040 })),
            Some((423, sim::Pos { x: 48480, y: 9120 })),
            Some((424, sim::Pos { x: 47712, y: 8160 })),
            Some((425, sim::Pos { x: 44832, y: 10080 })),
            Some((425, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45984, y: 8928 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((437, sim::Pos { x: 45984, y: 12192 })),
            Some((438, sim::Pos { x: 47904, y: 12192 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48672, y: 8160 })),
            Some((527, sim::Pos { x: 49248, y: 11232 })),
            Some((528, sim::Pos { x: 47520, y: 7200 })),
            Some((529, sim::Pos { x: 43872, y: 10080 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 44832, y: 12000 })),
            Some((533, sim::Pos { x: 48864, y: 12192 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((532, sim::Pos { x: 46560, y: 7200 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((534, sim::Pos { x: 45984, y: 13152 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 45024, y: 12960 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
            Some((414, sim::Pos { x: 51552, y: 8160 })),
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

/// **The twenty-second's pins**, row for row with [`TWENTY_SECOND_ROWS`]: `None`
/// while a row is untaken (item 5198's declaration); all eight pinned as
/// found by item 5198 (runs 2394 to 2401). The `// runNNNN: row R`
/// line over each entry is what `repin_held.py` keys on, by its run
/// (`REPLAYED`): the fourth battery's table holds the same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_SECOND_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2394: row 15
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
    // run2395: row 35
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
    // run2396: row 55
    Some(super::held_out::FirstScore {
        last: Some(5188),
        found: super::held_out::Score {
            states: 5189,
            agreed: [5189; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2397: row 75
    Some(super::held_out::FirstScore {
        last: Some(4219),
        found: super::held_out::Score {
            states: 4220,
            agreed: [4220; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2398: row 95
    Some(super::held_out::FirstScore {
        last: Some(4336),
        found: super::held_out::Score {
            states: 4337,
            agreed: [
                4334, 4337, 4337, 4337, 4173, 4337, 4335, 3421, 4337, 4337, 4337, 4335,
            ],
            first: &[
                ("units", (4171, Some(1990299594), 351178252)),
                ("deaths", (4173, Some(2410103672), 4007281500)),
                ("guys", (4172, Some(1096737355), 2997543546)),
                ("leaders", (3421, Some(2268440802), 2570823651)),
                ("world", (4172, Some(1732534367), 1688494175)),
            ],
            over: None,
        },
        // Item 5210's rule (RECGAME §90): leaders 3421 -> whole (3,421 ->
        // 4,337 agreeing), first parting 3421 -> 4171 (units). The French
        // take the Russian capital on 3421, and a Russian victim steals no
        // capital's plunder (`capture_city@00733380:478`): the original pays
        // who 5 500 of each good but Knowledge, where ours paid who 1.
        moved: Some(super::held_out::Score {
            states: 4337,
            agreed: [
                4334, 4337, 4337, 4337, 4173, 4337, 4335, 4337, 4337, 4337, 4337, 4335,
            ],
            first: &[
                ("units", (4171, Some(1990299594), 351178252)),
                ("deaths", (4173, Some(2410103672), 4007281500)),
                ("guys", (4172, Some(1096737355), 2997543546)),
                ("world", (4172, Some(1732534367), 1688494175)),
            ],
            over: None,
        }),
    }),
    // run2399: row 115
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                6280, 6354, 24001, 18936, 14947, 6393, 6281, 6351, 6401, 7135, 6485, 6348,
            ],
            first: &[
                ("units", (3988, Some(397424978), 1453668675)),
                ("builds", (6353, Some(572661339), 3066371169)),
                ("ammo", (7028, Some(982125845), 1)),
                ("deaths", (7817, Some(1823545664), 1)),
                ("groups", (6393, Some(1225627875), 342137323)),
                ("guys", (3988, Some(2389319477), 1190338342)),
                ("leaders", (6351, Some(399590526), 3938141448)),
                ("cities", (6401, Some(2475720461), 2594602766)),
                ("items", (7135, Some(550070708), 769223100)),
                ("goods", (6485, Some(514581373), 226222965)),
                ("world", (6348, Some(1695841505), 4012604620)),
            ],
            over: None,
        },
        moved: None,
    }),
    // run2400: row 135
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
    // run2401: row 155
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
];

/// **The twenty-second's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_SECOND_SCORES`] alone. Item 5198's declaration:
/// (0, 0); its pins as found, all eight taken: (6, 8).
pub(crate) const TWENTY_SECOND_LINE: (usize, usize) = (6, 8);

/// **The twenty-second battery** (item 5198; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 15 by
/// run) read it as they read the twenty-one. Item 5198 mints every file; row
/// `k` is `run2394 + k`.
pub(crate) const TWENTY_SECOND: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-second",
    item: 5198,
    run: 2394,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_SECOND,
    scores: &TWENTY_SECOND_SCORES,
    scores_name: "TWENTY_SECOND_SCORES",
    line: TWENTY_SECOND_LINE,
    frames: TWENTY_SECOND_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_SECOND`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_SECOND, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_SECOND_FRAMES}.rcx",
            TWENTY_SECOND.item_of(k),
            TWENTY_SECOND_ROWS[k]
        )
    }

    /// **The twenty-second declaration** (item 5198's first act, before any
    /// file): each row of [`TWENTY_SECOND_ROWS`] with [`TWENTY_SECOND_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_SECOND_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_SECOND_HUMANS`]. `RON_HELD_OUT_PRINT=22`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_second_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "22");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_SECOND_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_SECOND_EIGHTS,
                TWENTY_SECOND_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_SECOND_EIGHTS.teams.to_vec(),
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
                (TWENTY_SECOND_EXTENTS[k], TWENTY_SECOND_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_SECOND_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_SECOND[k];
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
                Ok(TWENTY_SECOND_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_SECOND: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_SECOND_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 15's eight are the twenty-second's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the third
    /// battery's, whose rows these are at another size. Residue 15 has no
    /// ninth while `Start:` counts no row 175.
    #[test]
    fn residue_15_s_eight_are_the_twenty_second_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 15 + 20 * j).collect();
        assert_eq!(TWENTY_SECOND_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 175,
                "row 175 stands: a ninth of residue 15"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_SECOND.iter().enumerate() {
            assert_eq!(h.row, TWENTY_SECOND_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::FOURTH.table[k].row,
                "the fourth battery's row {k}"
            );
        }
    }

    /// **The twenty-second's files are minted** (item 5198): opt-in by
    /// `RON_TWENTY_SECOND_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_SECOND_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_SECOND_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_second_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_SECOND_DRAFTS"),
            std::env::var_os("RON_TWENTY_SECOND_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_SECOND_DRAFTS and RON_TWENTY_SECOND_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_SECOND_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_SECOND_ROUND_LAST),
                Ok(TWENTY_SECOND_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_SECOND_HUMANS[k],
                TWENTY_SECOND_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_SECOND_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-second's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_SECOND_FRAMES`].
    #[test]
    fn the_twenty_second_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_SECOND.iter().enumerate() {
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
                    &TWENTY_SECOND_HUMANS[k],
                    TWENTY_SECOND_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_SECOND_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twenty-second's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// Four tests of two rows from the declaration, as the nineteenth's
    /// rows 0 and 20 walked 48,002 states in one (item 5126): two games of
    /// 24,001 states stay under the isolated runner's 1800 s.
    #[test]
    fn the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SECOND, &[0, 1]);
    }

    /// The second of [`the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35`]:
    /// rows 55 and 75.
    #[test]
    fn the_twenty_second_held_out_games_score_as_pinned_rows_55_and_75() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SECOND, &[2, 3]);
    }

    /// The third of [`the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35`]:
    /// rows 95 and 115.
    #[test]
    fn the_twenty_second_held_out_games_score_as_pinned_rows_95_and_115() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SECOND, &[4, 5]);
    }

    /// The last of [`the_twenty_second_held_out_games_score_as_pinned_rows_15_and_35`]:
    /// rows 135 and 155.
    #[test]
    fn the_twenty_second_held_out_games_score_as_pinned_rows_135_and_155() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SECOND, &[6, 7]);
    }

    /// **The twenty-second's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_second_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_SECOND);
    }

    /// PROBE 5213: row 95 walked to `RON_PROBE_5213`'s frame under `RON_DEBUG_UNIT`.
    #[test]
    fn probe_5213_row_95() {
        let Ok(to) = std::env::var("RON_PROBE_5213") else { return };
        let to: i64 = to.parse().expect("a frame");
        let Some(inst) = crate::testenv::install() else { return };
        let (Some(rcx), _) = paths(4) else { return };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 95's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < to {
            crate::diff::harness::debug_watch(&built, built.sim.frame);
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        crate::diff::harness::debug_watch(&built, built.sim.frame);
        for s in [679usize, 49, 1075, 1331, 904, 1274, 1461, 603, 846, 45] {
            let u = &built.sim.units[s];
            eprintln!("PROBE5213 slot {s} = {}/{} TI {} alive {} hp {} pos {:?} orders {:?}", u.owner, u.index, u.type_index, u.alive(), u.health, u.pos, u.orders.iter().map(|o| o.index()).collect::<Vec<_>>());
        }
    }
}
