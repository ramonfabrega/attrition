//! **Parity held out, twenty-fourth** (item 5218; DECISIONS 179 §4, 182 §3,
//! 184 §6): residue 13's rows, the sixth battery's, played again on the
//! Huge map with eight seats, four teams of two, the fifteenth's length and
//! human: the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The sixth battery played these
//! eight lobbies on the small map with three seats; the original has not
//! played any of them at the Huge size with eight. Declared whole, eight
//! rows, before any file: [`TWENTY_FOURTH_ROWS`]. Every row's lobby holds
//! two seats of its own and reaches eight with item 5100's Huge additions;
//! every row builds in this crate's map chain at 90 by 90 and gives the
//! rule a human, so none stands refused. The lobbies' own AI tribes are
//! 11, 8, 2, 11, 12, 11, 17 and 6, row for row; one row seats a tribe
//! twice, as the twenty-third's rows 3 and 103 did: row 93 two Goths
//! (Alaric, the lobby's, and Alaric, the third addition).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-fourth's rows** (item 5218): residue 13's rows of
/// `lobbies_on_disk`, the rule's eight (three Great Sahara, three Great
/// Lakes, one Amazon Basin and one East Indies by their `MAP_STYLE`),
/// each with [`TWENTY_FOURTH_EIGHTS`] on the page.
pub(crate) const TWENTY_FOURTH_ROWS: [usize; 8] = [13, 33, 53, 73, 93, 113, 133, 153];

/// **The twenty-fourth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-third's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_FOURTH_OWN`]).
pub(crate) const TWENTY_FOURTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_FOURTH_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_FOURTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_FOURTH_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_FOURTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-fourth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_FOURTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-fourth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_FOURTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-fourth's rows, as declared** (item 5218, before any file):
/// each row of [`TWENTY_FOURTH_ROWS`] with [`TWENTY_FOURTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=24`. Each is played to
/// [`TWENTY_FOURTH_FRAMES`] with its human of [`TWENTY_FOURTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2424`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_FOURTH: [HeldOut; 8] = [
    HeldOut {
        row: 13,
        capture: "gamelog-run1099-amazon-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x7e6e66631ce79cc7,
    },
    HeldOut {
        row: 33,
        capture: "gamelog-run1158-greatsahara-turkish-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 8; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Mehmed II Khan Gazi",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2d4fa7aa0cf44bf5,
    },
    HeldOut {
        row: 53,
        capture: "gamelog-run1259-eastindies-inca-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8f9da8ee7932aaa8,
    },
    HeldOut {
        row: 73,
        capture: "gamelog-run1335-greatsahara-british-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x3ef8f2daf8587fd5,
    },
    HeldOut {
        row: 93,
        capture: "gamelog-run1396-greatlakes-german-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x19f9818e9399e220,
    },
    HeldOut {
        row: 113,
        capture: "gamelog-run1515b-lane2-lobby-leak-cover0-clickfree.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xd2b1afb1075a1c18,
    },
    HeldOut {
        row: 133,
        capture: "gamelog-run831-greatsahara-mongol-alltech-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 17; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Batu Khan",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xc74ed4de1aa68477,
    },
    HeldOut {
        row: 153,
        capture: "gamelog-run983-greatlakes-roman-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf54aded996f69d0b,
    },
];

/// **The twenty-fourth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_FOURTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_FOURTH_ROUND_LAST`].
pub(crate) const TWENTY_FOURTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 27384, y: 61080 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22176, y: 60000 },
                },
                square: [
                    sim::Pos { x: 27384, y: 58680 },
                    sim::Pos { x: 24984, y: 58680 },
                    sim::Pos { x: 24984, y: 61080 },
                    sim::Pos { x: 27384, y: 61080 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 26400, y: 56736 })),
            Some((417, sim::Pos { x: 23136, y: 61152 })),
            Some((418, sim::Pos { x: 22176, y: 59040 })),
            Some((419, sim::Pos { x: 21216, y: 60000 })),
            Some((420, sim::Pos { x: 24288, y: 60768 })),
            Some((423, sim::Pos { x: 21984, y: 60960 })),
            Some((424, sim::Pos { x: 24096, y: 61728 })),
            Some((425, sim::Pos { x: 22560, y: 58080 })),
            Some((425, sim::Pos { x: 25248, y: 60000 })),
            Some((437, sim::Pos { x: 24288, y: 58272 })),
            Some((437, sim::Pos { x: 22176, y: 61920 })),
            Some((437, sim::Pos { x: 25248, y: 59040 })),
            Some((437, sim::Pos { x: 21024, y: 60960 })),
            Some((438, sim::Pos { x: 25248, y: 60960 })),
            Some((522, sim::Pos { x: 23136, y: 62112 })),
            Some((526, sim::Pos { x: 21600, y: 57696 })),
            Some((527, sim::Pos { x: 23520, y: 57312 })),
            Some((528, sim::Pos { x: 22560, y: 57120 })),
            Some((529, sim::Pos { x: 26208, y: 60000 })),
            Some((531, sim::Pos { x: 19872, y: 63264 })),
            Some((531, sim::Pos { x: 26400, y: 63264 })),
            Some((532, sim::Pos { x: 25248, y: 58080 })),
            Some((533, sim::Pos { x: 22176, y: 62880 })),
            Some((531, sim::Pos { x: 21792, y: 55392 })),
            Some((531, sim::Pos { x: 27744, y: 61344 })),
            Some((534, sim::Pos { x: 24480, y: 57120 })),
            Some((534, sim::Pos { x: 26208, y: 59040 })),
            Some((531, sim::Pos { x: 21792, y: 64608 })),
            Some((534, sim::Pos { x: 26208, y: 60960 })),
            Some((531, sim::Pos { x: 20832, y: 55776 })),
            Some((531, sim::Pos { x: 27360, y: 57696 })),
            Some((531, sim::Pos { x: 27360, y: 62304 })),
            Some((534, sim::Pos { x: 25824, y: 61920 })),
            Some((534, sim::Pos { x: 26208, y: 58080 })),
            Some((534, sim::Pos { x: 21216, y: 63072 })),
            Some((414, sim::Pos { x: 24480, y: 64608 })),
            Some((414, sim::Pos { x: 20832, y: 64224 })),
            Some((414, sim::Pos { x: 25440, y: 64224 })),
            Some((414, sim::Pos { x: 18528, y: 61536 })),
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
                    scout_to: sim::Pos { x: 43320, y: 9624 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 9888 },
                },
                square: [
                    sim::Pos { x: 43320, y: 12024 },
                    sim::Pos { x: 45720, y: 12024 },
                    sim::Pos { x: 45720, y: 9624 },
                    sim::Pos { x: 43320, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 47328, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 8544 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 47520, y: 11232 })),
            Some((424, sim::Pos { x: 48288, y: 9120 })),
            Some((425, sim::Pos { x: 48480, y: 11040 })),
            Some((437, sim::Pos { x: 45792, y: 11424 })),
            Some((437, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 47520, y: 12192 })),
            Some((438, sim::Pos { x: 48096, y: 8160 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48480, y: 12000 })),
            Some((527, sim::Pos { x: 44832, y: 11040 })),
            Some((528, sim::Pos { x: 46560, y: 12768 })),
            Some((529, sim::Pos { x: 45408, y: 12384 })),
            Some((530, sim::Pos { x: 49440, y: 11424 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((530, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 46560, y: 7200 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((534, sim::Pos { x: 47520, y: 13152 })),
            Some((414, sim::Pos { x: 51552, y: 11424 })),
            Some((414, sim::Pos { x: 45600, y: 14688 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((415, sim::Pos { x: 51168, y: 12384 })),
            Some((417, sim::Pos { x: 44448, y: 12000 })),
            Some((418, sim::Pos { x: 44064, y: 8160 })),
            Some((419, sim::Pos { x: 45600, y: 6816 })),
            Some((420, sim::Pos { x: 48480, y: 7200 })),
            Some((427, sim::Pos { x: 48480, y: 12960 })),
            Some((427, sim::Pos { x: 49440, y: 12384 })),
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
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21600, y: 60768 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 19680, y: 62304 })),
            Some((425, sim::Pos { x: 23520, y: 62688 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((438, sim::Pos { x: 23520, y: 60768 })),
            Some((521, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 24096, y: 61728 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 19680, y: 64224 })),
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 18912, y: 61344 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((419, sim::Pos { x: 18912, y: 60384 })),
            Some((420, sim::Pos { x: 18720, y: 62304 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((417, sim::Pos { x: 24480, y: 62688 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((419, sim::Pos { x: 18528, y: 59424 })),
            Some((420, sim::Pos { x: 18720, y: 63264 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 24480, y: 60768 })),
            Some((427, sim::Pos { x: 18720, y: 64224 })),
            Some((427, sim::Pos { x: 25056, y: 61728 })),
            Some((428, sim::Pos { x: 24864, y: 63648 })),
            Some((430, sim::Pos { x: 23328, y: 65568 })),
            Some((432, sim::Pos { x: 20448, y: 65760 })),
            Some((439, sim::Pos { x: 19488, y: 65184 })),
            Some((439, sim::Pos { x: 23520, y: 59040 })),
            Some((439, sim::Pos { x: 17760, y: 62304 })),
            Some((439, sim::Pos { x: 24672, y: 64608 })),
            Some((439, sim::Pos { x: 25440, y: 62688 })),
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
            Some((523, sim::Pos { x: 46176, y: 10464 })),
            Some((526, sim::Pos { x: 44064, y: 10080 })),
            Some((527, sim::Pos { x: 44832, y: 12000 })),
            Some((528, sim::Pos { x: 47520, y: 7200 })),
            Some((526, sim::Pos { x: 46944, y: 13152 })),
            Some((447, sim::Pos { x: 48864, y: 12192 })),
            Some((523, sim::Pos { x: 49056, y: 10080 })),
            Some((527, sim::Pos { x: 46560, y: 7200 })),
            Some((527, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((532, sim::Pos { x: 45984, y: 12960 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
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
            Some((524, sim::Pos { x: 48288, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((520, sim::Pos { x: 53280, y: 1248 })),
            Some((524, sim::Pos { x: 51168, y: 288 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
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
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45984, y: 480 })),
            Some((419, sim::Pos { x: 53664, y: 4128 })),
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
            Some((427, sim::Pos { x: 45024, y: 9120 })),
            Some((429, sim::Pos { x: 45024, y: 11040 })),
            Some((431, sim::Pos { x: 47904, y: 12192 })),
            Some((437, sim::Pos { x: 48480, y: 8160 })),
            Some((437, sim::Pos { x: 49248, y: 11040 })),
            Some((437, sim::Pos { x: 46560, y: 7392 })),
            Some((437, sim::Pos { x: 45024, y: 12000 })),
            Some((438, sim::Pos { x: 48864, y: 12000 })),
            Some((442, sim::Pos { x: 46176, y: 10464 })),
            Some((446, sim::Pos { x: 45984, y: 12768 })),
            Some((447, sim::Pos { x: 44064, y: 9888 })),
            Some((520, sim::Pos { x: 47520, y: 7200 })),
            Some((525, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 46944, y: 13152 })),
            Some((527, sim::Pos { x: 44064, y: 8928 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 49824, y: 12000 })),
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
];

/// **The twenty-fourth's pins**, row for row with [`TWENTY_FOURTH_ROWS`]: `None`
/// while a row is untaken (item 5218's declaration); all eight pinned as
/// found by item 5218 (runs 2424 to 2431).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the sixth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_FOURTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2424: row 13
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
    // run2425: row 33
    Some(super::held_out::FirstScore {
        last: Some(5852),
        found: super::held_out::Score {
            states: 5853,
            agreed: [5853; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2426: row 53
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                9815, 9829, 24001, 9989, 10890, 9689, 9815, 9816, 9850, 23674, 10036, 9815,
            ],
            first: &[
                ("units", (9815, Some(1004784526), 3272714403)),
                ("builds", (9829, Some(4114140272), 1771752895)),
                ("ammo", (9816, Some(1174079832), 820643973)),
                ("deaths", (9824, Some(4081033932), 3860374219)),
                ("groups", (9689, Some(3272890144), 607341395)),
                ("guys", (9815, Some(1085728202), 521923150)),
                ("leaders", (9816, Some(1349607840), 2947834144)),
                ("cities", (9846, Some(2160427869), 1454408574)),
                ("items", (11254, Some(35064294), 4282911190)),
                ("goods", (9927, Some(2183025337), 1032802937)),
                ("world", (9815, Some(1470497638), 1448477542)),
            ],
            over: None,
        },
        // Item 5229: groups 9689 -> 9814 (RECGAME §109; `Army::init` writes
        // no group's `army`). Item 5235: every line 9814 -> 21605 or past,
        // the units first, items whole (`agreed` 23674 -> 24001). On 9812 a
        // push takes who=6's Phalanxes 158, 197, 224 out of army 11's
        // record 419, and `Group::kill` recounts no army: army 11 still
        // counts four on 9813, so `6/43`'s `init_army` takes army 9, not
        // 11 (RECGAME §114). Next: the units line on 21605.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                21605, 21635, 24001, 22087, 21901, 21630, 21607, 21626, 21711, 24001, 22852, 21607,
            ],
            first: &[
                ("units", (21605, Some(1371760133), 105466808)),
                ("builds", (21628, Some(2333535828), 2734288473)),
                ("ammo", (21616, Some(270735232), 1971656162)),
                ("deaths", (21884, Some(597520), 4988433)),
                ("groups", (21620, Some(1817988496), 2832813457)),
                ("guys", (21607, Some(3016165152), 104662925)),
                ("leaders", (21626, Some(1376881170), 3881536017)),
                ("cities", (21711, Some(3513754627), 2969871360)),
                ("goods", (22852, Some(1813141595), 1807374423)),
                ("world", (21607, Some(4170780862), 4184543422)),
            ],
            over: None,
        }),
    }),
    // run2427: row 73
    Some(super::held_out::FirstScore {
        last: Some(5030),
        found: super::held_out::Score {
            states: 5031,
            agreed: [5031; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2428: row 93
    Some(super::held_out::FirstScore {
        last: Some(7474),
        found: super::held_out::Score {
            states: 7475,
            agreed: [7475; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2429: row 113
    Some(super::held_out::FirstScore {
        last: Some(5628),
        found: super::held_out::Score {
            states: 5629,
            agreed: [5629; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2430: row 133
    Some(super::held_out::FirstScore {
        last: Some(20235),
        found: super::held_out::Score {
            states: 20236,
            agreed: [
                7725, 7725, 20236, 7874, 7875, 7881, 7727, 7726, 7726, 12750, 8502, 7727,
            ],
            first: &[
                ("units", (7725, Some(1342319710), 2704480097)),
                ("builds", (7725, Some(4208642173), 689227709)),
                ("ammo", (7874, Some(2446651322), 1106179470)),
                ("deaths", (7875, Some(106633229), 630986768)),
                ("groups", (7881, Some(66826439), 643479905)),
                ("guys", (7727, Some(3597879468), 3106032173)),
                ("leaders", (7726, Some(3708807363), 1944053958)),
                ("cities", (7726, Some(3208458791), 3538956840)),
                ("items", (8542, Some(2321222495), 3425308911)),
                ("goods", (8502, Some(2890577451), 2936714797)),
                ("world", (7727, Some(3124961288), 3176472584)),
            ],
            over: Some(14484),
        },
        // Item 5228: 7725 -> 9803 (units and guys; world 12523, leaders
        // 16772), and ours' game no longer ends on 14484. On 7725 who=3's
        // Citizen `3/2` (TI 50) finishes its SAM site `3/2110` and asks
        // `find_repair_spot`; `SEARCH_FRIENDLY` keeps the searcher's own
        // buildings alone (`Search::valid_search@0067daa0`, `67daca`), so
        // theirs finds none and gathers at the Mine `3/2030` where ours read
        // who=1's damaged `1/2057` as its own Temple `3/2057` (RECGAME §108).
        // Item 5233: 9803 -> 12523 (world; leaders 16772), units and guys
        // whole to 20236. On 9803 who=2's two Fighters (TI 295 -> 301,
        // `2/55` and `2/215`) are upgraded after their step;
        // `Unit::set_type`'s tail seats guy 0 with `Guy::set_new_location(·,
        // 1)`, whose `param_3` writes `last_z = z` (`005d86f0:69`): theirs
        // 1857 and 2285, ours kept 1882 and 2302 (RECGAME §112).
        // Item 5234 (RECGAME §113): world 12523 -> whole. Who 6's Space
        // Program 6/2029 (TI 542) is handed to who 1 as 1/2114 on 12523,
        // and its close resyncs the fog, as row 103's 7/2003 does.
        // Item 5239 (RECGAME §118): leaders 16772 -> whole, the row whole,
        // 20236 of 20236 on every line. Who 5 takes a capital on 16771 under
        // `TEAM_STYLE 1`; `capture_city@00733380:834`-`:880` pays the first
        // capital `CAPITAL_PLUNDER_ASSASSIN x max(1, defeated seats)`, 500
        // of each good but Knowledge, where ours floored a base of 650 at
        // 500 (bucket[0] 13251 theirs, 13401 ours on 16772).
        moved: Some(super::held_out::Score {
            states: 20236,
            agreed: [20236; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2431: row 153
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

/// **The twenty-fourth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_FOURTH_SCORES`] alone. Item 5218's declaration:
/// (0, 0); its pins as found, all eight taken: (6, 8). **Computed from its
/// declaration** (DECISIONS 184 §4): a row's landing writes its own `moved`
/// and nothing here.
pub(crate) const TWENTY_FOURTH_LINE: (usize, usize) =
    super::held_out::line_of(&TWENTY_FOURTH_SCORES);

/// **The twenty-fourth battery** (item 5218; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 13 by
/// run) read it as they read the twenty-three. Item 5218 mints every file;
/// row `k` is `run2424 + k`.
pub(crate) const TWENTY_FOURTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-fourth",
    item: 5218,
    run: 2424,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_FOURTH,
    scores: &TWENTY_FOURTH_SCORES,
    scores_name: "TWENTY_FOURTH_SCORES",
    line: TWENTY_FOURTH_LINE,
    frames: TWENTY_FOURTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_FOURTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_FOURTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_FOURTH_FRAMES}.rcx",
            TWENTY_FOURTH.item_of(k),
            TWENTY_FOURTH_ROWS[k]
        )
    }

    /// **The twenty-fourth declaration** (item 5218's first act, before any
    /// file): each row of [`TWENTY_FOURTH_ROWS`] with [`TWENTY_FOURTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_FOURTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_FOURTH_HUMANS`]. `RON_HELD_OUT_PRINT=24`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_fourth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "24");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_FOURTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_FOURTH_EIGHTS,
                TWENTY_FOURTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_FOURTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_FOURTH_EXTENTS[k], TWENTY_FOURTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_FOURTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_FOURTH[k];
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
                Ok(TWENTY_FOURTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_FOURTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_FOURTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 13's eight are the twenty-fourth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the sixth
    /// battery's, whose rows these are at another size. Residue 13 has no
    /// ninth while `Start:` counts no row 173.
    #[test]
    fn residue_13_s_eight_are_the_twenty_fourth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 13 + 20 * j).collect();
        assert_eq!(TWENTY_FOURTH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 173,
                "row 173 stands: a ninth of residue 13"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_FOURTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_FOURTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::SIXTH.table[k].row,
                "the sixth battery's row {k}"
            );
        }
    }

    /// **The twenty-fourth's files are minted** (item 5218): opt-in by
    /// `RON_TWENTY_FOURTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_FOURTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_FOURTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_fourth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_FOURTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_FOURTH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_FOURTH_DRAFTS and RON_TWENTY_FOURTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_FOURTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_FOURTH_ROUND_LAST),
                Ok(TWENTY_FOURTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_FOURTH_HUMANS[k],
                TWENTY_FOURTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_FOURTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-fourth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_FOURTH_FRAMES`].
    #[test]
    fn the_twenty_fourth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_FOURTH.iter().enumerate() {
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
                    &TWENTY_FOURTH_HUMANS[k],
                    TWENTY_FOURTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_FOURTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twenty-fourth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// Four tests of two rows from the declaration, as the nineteenth's
    /// rows 0 and 20 walked 48,002 states in one (item 5126): two games of
    /// 24,001 states stay under the isolated runner's 1800 s.
    #[test]
    fn the_twenty_fourth_held_out_games_score_as_pinned_rows_13_and_33() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FOURTH, &[0, 1]);
    }

    /// The second of [`the_twenty_fourth_held_out_games_score_as_pinned_rows_13_and_33`]:
    /// rows 43 and 63.
    #[test]
    fn the_twenty_fourth_held_out_games_score_as_pinned_rows_53_and_73() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FOURTH, &[2, 3]);
    }

    /// The third of [`the_twenty_fourth_held_out_games_score_as_pinned_rows_13_and_33`]:
    /// rows 83 and 103.
    #[test]
    fn the_twenty_fourth_held_out_games_score_as_pinned_rows_93_and_113() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FOURTH, &[4, 5]);
    }

    /// The last of [`the_twenty_fourth_held_out_games_score_as_pinned_rows_13_and_33`]:
    /// rows 123 and 143.
    #[test]
    fn the_twenty_fourth_held_out_games_score_as_pinned_rows_133_and_153() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FOURTH, &[6, 7]);
    }

    /// **The twenty-fourth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_fourth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_FOURTH);
    }
}
