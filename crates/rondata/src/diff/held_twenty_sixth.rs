//! **Parity held out, twenty-sixth** (item 5241; DECISIONS 179 §4, 182 §3,
//! 184 §6): residue 18's rows, the eighth battery's, played again on the
//! Huge map with eight seats, four teams of two, the fifteenth's length and
//! human: the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The eighth battery played these
//! eight lobbies on the small map with three seats; the original has not
//! played any of them at the Huge size with eight. Declared whole, eight
//! rows, before any file: [`TWENTY_SIXTH_ROWS`]. Every row's lobby holds
//! two seats of its own and reaches eight with item 5100's Huge additions;
//! every row builds in this crate's map chain at 90 by 90 and gives the
//! rule a human, so none stands refused. The lobbies' own AI tribes are
//! 11, 16, 3, 17, 7, 11, 8 and 18, row for row; one row seats a tribe
//! twice, as the twenty-fifth's row 108 did: row 98 two Egyptians
//! (Ramesses II, the lobby's, and Cleopatra, the sixth addition).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-sixth's rows** (item 5241): residue 18's rows of
/// `lobbies_on_disk`, the rule's eight (three Great Lakes, two Great
/// Sahara, two East Indies and one Australian Outback by their
/// `MAP_STYLE`),
/// each with [`TWENTY_SIXTH_EIGHTS`] on the page.
pub(crate) const TWENTY_SIXTH_ROWS: [usize; 8] = [18, 38, 58, 78, 98, 118, 138, 158];

/// **The twenty-sixth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-fifth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_SIXTH_OWN`]).
pub(crate) const TWENTY_SIXTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_SIXTH_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_SIXTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_SIXTH_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_SIXTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-sixth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_SIXTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-sixth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_SIXTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-sixth's rows, as declared** (item 5241, before any file):
/// each row of [`TWENTY_SIXTH_ROWS`] with [`TWENTY_SIXTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=26`. Each is played to
/// [`TWENTY_SIXTH_FRAMES`] with its human of [`TWENTY_SIXTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2447`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_SIXTH: [HeldOut; 8] = [
    HeldOut {
        row: 18,
        capture: "gamelog-run1121-australianoutback-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 13; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x53366b90c8ad0d7d,
    },
    HeldOut {
        row: 38,
        capture: "gamelog-run1199-eastindies-korean-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xee7607556f0c0717,
    },
    HeldOut {
        row: 58,
        capture: "gamelog-run1280-greatsahara-bantu-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 3; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Shaka",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x1750eadc3f86e668,
    },
    HeldOut {
        row: 78,
        capture: "gamelog-run1345-greatlakes-mongol-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8eed5adb63c0daf6,
    },
    HeldOut {
        row: 98,
        capture: "gamelog-run1406-greatlakes-egyptian-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x9a913d799958c9f8,
    },
    HeldOut {
        row: 118,
        capture: "gamelog-run21-islands-long.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player 1",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xed261d6f6f349e43,
    },
    HeldOut {
        row: 138,
        capture: "gamelog-run898-greatlakes-turkish-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xb84875fb8e13fe6f,
    },
    HeldOut {
        row: 158,
        capture: "gamelog-run994-greatsahara-iroquois-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe9d30d2abc90bacf,
    },
];

/// **The twenty-sixth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_SIXTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_SIXTH_ROUND_LAST`].
pub(crate) const TWENTY_SIXTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 44088, y: 15000 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 43680, y: 15264 },
                },
                square: [
                    sim::Pos { x: 44088, y: 17400 },
                    sim::Pos { x: 46488, y: 17400 },
                    sim::Pos { x: 46488, y: 15000 },
                    sim::Pos { x: 44088, y: 15000 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 47904, y: 17952 })),
            Some((417, sim::Pos { x: 44640, y: 15840 })),
            Some((418, sim::Pos { x: 45216, y: 13920 })),
            Some((420, sim::Pos { x: 45600, y: 15840 })),
            Some((420, sim::Pos { x: 43488, y: 13536 })),
            Some((423, sim::Pos { x: 43680, y: 16224 })),
            Some((424, sim::Pos { x: 45408, y: 12960 })),
            Some((425, sim::Pos { x: 42720, y: 15264 })),
            Some((425, sim::Pos { x: 44640, y: 16800 })),
            Some((437, sim::Pos { x: 46368, y: 13536 })),
            Some((437, sim::Pos { x: 42528, y: 14304 })),
            Some((437, sim::Pos { x: 46752, y: 15072 })),
            Some((437, sim::Pos { x: 45600, y: 16800 })),
            Some((438, sim::Pos { x: 46560, y: 16032 })),
            Some((522, sim::Pos { x: 42720, y: 16224 })),
            Some((526, sim::Pos { x: 45216, y: 12000 })),
            Some((527, sim::Pos { x: 43680, y: 17184 })),
            Some((528, sim::Pos { x: 41760, y: 15264 })),
            Some((531, sim::Pos { x: 47712, y: 11232 })),
            Some((531, sim::Pos { x: 41184, y: 11616 })),
            Some((531, sim::Pos { x: 43296, y: 10080 })),
            Some((532, sim::Pos { x: 46368, y: 12576 })),
            Some((533, sim::Pos { x: 44256, y: 11808 })),
            Some((531, sim::Pos { x: 45984, y: 10080 })),
            Some((531, sim::Pos { x: 40032, y: 13344 })),
            Some((532, sim::Pos { x: 46560, y: 16992 })),
            Some((533, sim::Pos { x: 41568, y: 14304 })),
            Some((531, sim::Pos { x: 40032, y: 16032 })),
            Some((532, sim::Pos { x: 47712, y: 15072 })),
            Some((531, sim::Pos { x: 45984, y: 19296 })),
            Some((531, sim::Pos { x: 42336, y: 10464 })),
            Some((531, sim::Pos { x: 46944, y: 18912 })),
            Some((532, sim::Pos { x: 45024, y: 17760 })),
            Some((534, sim::Pos { x: 47520, y: 16032 })),
            Some((534, sim::Pos { x: 41760, y: 16224 })),
            Some((414, sim::Pos { x: 49248, y: 13344 })),
            Some((414, sim::Pos { x: 48672, y: 12000 })),
            Some((414, sim::Pos { x: 41184, y: 18144 })),
            Some((414, sim::Pos { x: 46944, y: 10272 })),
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
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((437, sim::Pos { x: 20448, y: 62880 })),
            Some((437, sim::Pos { x: 22944, y: 61344 })),
            Some((437, sim::Pos { x: 20448, y: 63840 })),
            Some((521, sim::Pos { x: 23136, y: 63264 })),
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 21792, y: 60384 })),
            Some((418, sim::Pos { x: 19680, y: 61728 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((521, sim::Pos { x: 21792, y: 64224 })),
            Some((526, sim::Pos { x: 19488, y: 63264 })),
            Some((527, sim::Pos { x: 23904, y: 61344 })),
            Some((528, sim::Pos { x: 19296, y: 60768 })),
            Some((417, sim::Pos { x: 22752, y: 60384 })),
            Some((417, sim::Pos { x: 24096, y: 63264 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((419, sim::Pos { x: 18336, y: 60576 })),
            Some((420, sim::Pos { x: 20256, y: 64800 })),
            Some((423, sim::Pos { x: 23712, y: 60384 })),
            Some((419, sim::Pos { x: 18528, y: 59616 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((419, sim::Pos { x: 22368, y: 58080 })),
            Some((420, sim::Pos { x: 18720, y: 62304 })),
            Some((423, sim::Pos { x: 19296, y: 64224 })),
            Some((424, sim::Pos { x: 24672, y: 62304 })),
            Some((425, sim::Pos { x: 18528, y: 63264 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((428, sim::Pos { x: 24864, y: 61344 })),
            Some((430, sim::Pos { x: 25056, y: 63264 })),
            Some((432, sim::Pos { x: 20448, y: 65760 })),
            Some((439, sim::Pos { x: 23328, y: 65376 })),
            Some((439, sim::Pos { x: 24672, y: 60384 })),
            Some((439, sim::Pos { x: 24672, y: 64224 })),
            Some((439, sim::Pos { x: 19296, y: 65184 })),
            Some((439, sim::Pos { x: 23520, y: 59040 })),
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
            Some((521, sim::Pos { x: 46176, y: 10464 })),
            Some((526, sim::Pos { x: 47904, y: 12192 })),
            Some((527, sim::Pos { x: 49248, y: 11232 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((414, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((415, sim::Pos { x: 44640, y: 14304 })),
            Some((417, sim::Pos { x: 45024, y: 12000 })),
            Some((418, sim::Pos { x: 46176, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 49056, y: 8160 })),
            Some((423, sim::Pos { x: 48864, y: 12192 })),
            Some((424, sim::Pos { x: 45984, y: 12768 })),
            Some((425, sim::Pos { x: 48480, y: 7200 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((428, sim::Pos { x: 50208, y: 11040 })),
            Some((430, sim::Pos { x: 45024, y: 12960 })),
            Some((437, sim::Pos { x: 46560, y: 6624 })),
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
                    scout_to: sim::Pos { x: 47160, y: 408 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 47160, y: 2808 },
                    sim::Pos { x: 49560, y: 2808 },
                    sim::Pos { x: 49560, y: 408 },
                    sim::Pos { x: 47160, y: 408 },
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
            Some((417, sim::Pos { x: 49824, y: 2784 })),
            Some((418, sim::Pos { x: 48672, y: 1440 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 48864, y: 2784 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 48672, y: 480 })),
            Some((423, sim::Pos { x: 51360, y: 480 })),
            Some((424, sim::Pos { x: 51360, y: 2976 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((426, sim::Pos { x: 47904, y: 2400 })),
            Some((437, sim::Pos { x: 48864, y: 3744 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((437, sim::Pos { x: 51168, y: 3936 })),
            Some((438, sim::Pos { x: 47904, y: 3360 })),
            Some((524, sim::Pos { x: 51936, y: 1632 })),
            Some((527, sim::Pos { x: 52320, y: 3360 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 46944, y: 2976 })),
            Some((520, sim::Pos { x: 48864, y: 4704 })),
            Some((524, sim::Pos { x: 53088, y: 1440 })),
            Some((534, sim::Pos { x: 52128, y: 4320 })),
            Some((534, sim::Pos { x: 46944, y: 3936 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 50784, y: 5856 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 52896, y: 5280 })),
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
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 21984, y: 61344 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61536 })),
            Some((419, sim::Pos { x: 21024, y: 60576 })),
            Some((420, sim::Pos { x: 20256, y: 63072 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 21984, y: 60384 })),
            Some((425, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 21984, y: 63456 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 19680, y: 61152 })),
            Some((437, sim::Pos { x: 22944, y: 60384 })),
            Some((438, sim::Pos { x: 19296, y: 63072 })),
            Some((522, sim::Pos { x: 21984, y: 64416 })),
            Some((526, sim::Pos { x: 23904, y: 61344 })),
            Some((527, sim::Pos { x: 19488, y: 64032 })),
            Some((528, sim::Pos { x: 18720, y: 62112 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 17568, y: 58848 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((532, sim::Pos { x: 24288, y: 63264 })),
            Some((533, sim::Pos { x: 18720, y: 61152 })),
            Some((534, sim::Pos { x: 18336, y: 63072 })),
            Some((531, sim::Pos { x: 18528, y: 64224 })),
            Some((534, sim::Pos { x: 24864, y: 61344 })),
            Some((534, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60384 })),
            Some((414, sim::Pos { x: 17760, y: 62112 })),
            Some((417, sim::Pos { x: 21024, y: 65184 })),
            Some((417, sim::Pos { x: 23904, y: 60384 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22176, y: 65376 })),
            Some((417, sim::Pos { x: 19680, y: 64992 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 18912, y: 60192 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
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
                    scout_to: sim::Pos { x: 44856, y: 11160 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 45984, y: 10656 },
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
            Some((418, sim::Pos { x: 47520, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47904, y: 11232 })),
            Some((423, sim::Pos { x: 48480, y: 9504 })),
            Some((424, sim::Pos { x: 45984, y: 11616 })),
            Some((425, sim::Pos { x: 47712, y: 8352 })),
            Some((425, sim::Pos { x: 45024, y: 10656 })),
            Some((437, sim::Pos { x: 45984, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 9696 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 48672, y: 8544 })),
            Some((438, sim::Pos { x: 47904, y: 12192 })),
            Some((522, sim::Pos { x: 45024, y: 11616 })),
            Some((526, sim::Pos { x: 45984, y: 12576 })),
            Some((527, sim::Pos { x: 47328, y: 7392 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 48864, y: 12192 })),
            Some((533, sim::Pos { x: 48288, y: 7392 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((533, sim::Pos { x: 49824, y: 11232 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((534, sim::Pos { x: 45024, y: 12576 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 49248, y: 7392 })),
            Some((534, sim::Pos { x: 45984, y: 13536 })),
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

/// **The twenty-sixth's pins**, row for row with [`TWENTY_SIXTH_ROWS`]: `None`
/// while a row is untaken (item 5241's declaration); all eight pinned as
/// found by item 5241 (runs 2447 to 2454).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the eighth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_SIXTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2447: row 18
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
    // run2448: row 38
    Some(super::held_out::FirstScore {
        last: Some(9172),
        found: super::held_out::Score {
            states: 9173,
            agreed: [9173; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2449: row 58
    Some(super::held_out::FirstScore {
        last: Some(13502),
        found: super::held_out::Score {
            states: 13503,
            agreed: [13503; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2450: row 78
    Some(super::held_out::FirstScore {
        last: Some(6829),
        found: super::held_out::Score {
            states: 6830,
            agreed: [6830; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2451: row 98
    Some(super::held_out::FirstScore {
        last: Some(10975),
        found: super::held_out::Score {
            states: 10976,
            agreed: [
                9155, 9158, 10976, 9155, 9155, 9181, 9155, 9155, 9170, 9821, 10104, 9155,
            ],
            first: &[
                ("units", (9155, Some(2096928038), 292853469)),
                ("builds", (9158, Some(1187914612), 1376592775)),
                ("ammo", (9155, Some(1250886714), 596307533)),
                ("deaths", (9155, Some(1642258199), 3290427580)),
                ("groups", (9174, Some(2809802425), 212089529)),
                ("guys", (9155, Some(2987806867), 4250488947)),
                ("leaders", (9155, Some(216106190), 2043118728)),
                ("cities", (9170, Some(1088587715), 939755456)),
                ("items", (9821, Some(3473282532), 3458864610)),
                ("goods", (10041, Some(4293551688), 553215576)),
                ("world", (9155, Some(3308255941), 3017407172)),
            ],
            over: None,
        },
        // Item 5247 (`docs/RECGAME.md` §126): a swap's copy born past its
        // hits is an open slot. On the tick from 9154, who 5's bribe of who
        // 2's AA Battery `2/66` (6 of 180) makes the copy `5/39` at -24 of
        // 150. Its figure runs its clock (`Objects::inc_time`'s `flags & 1`,
        // one `set_anim` draw), and slot 10's round on `2/66`'s point finds
        // it (`check_hit`'s `find_unit`) and kills it: deaths record 25,
        // `cur_anim` 18. Units, ammo, deaths, guys, leaders and world 9155,
        // builds 9158, cities 9170, groups 9174, goods 10041 and items 9821
        // -> whole: all twelve lines to 10,976, the game's own close.
        moved: Some(super::held_out::Score {
            states: 10976,
            agreed: [10976; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2452: row 118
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
    // run2453: row 138
    Some(super::held_out::FirstScore {
        last: Some(7956),
        found: super::held_out::Score {
            states: 7957,
            agreed: [7957; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2454: row 158
    Some(super::held_out::FirstScore {
        last: Some(20102),
        found: super::held_out::Score {
            states: 20103,
            agreed: [20103; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-sixth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_SIXTH_SCORES`] alone. Item 5241's declaration:
/// (0, 0). **Computed from its declaration** (DECISIONS 184 §4): a row's
/// landing writes its own `moved` and nothing here.
pub(crate) const TWENTY_SIXTH_LINE: (usize, usize) = super::held_out::line_of(&TWENTY_SIXTH_SCORES);

/// **The twenty-sixth battery** (item 5241; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 18 by
/// run) read it as they read the twenty-five. Item 5241 mints every file;
/// row `k` is `run2447 + k`.
pub(crate) const TWENTY_SIXTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-sixth",
    item: 5241,
    run: 2447,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_SIXTH,
    scores: &TWENTY_SIXTH_SCORES,
    scores_name: "TWENTY_SIXTH_SCORES",
    line: TWENTY_SIXTH_LINE,
    frames: TWENTY_SIXTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_SIXTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_SIXTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_SIXTH_FRAMES}.rcx",
            TWENTY_SIXTH.item_of(k),
            TWENTY_SIXTH_ROWS[k]
        )
    }

    /// **The twenty-sixth declaration** (item 5241's first act, before any
    /// file): each row of [`TWENTY_SIXTH_ROWS`] with [`TWENTY_SIXTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_SIXTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_SIXTH_HUMANS`]. `RON_HELD_OUT_PRINT=26`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_sixth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "26");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_SIXTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_SIXTH_EIGHTS,
                TWENTY_SIXTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_SIXTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_SIXTH_EXTENTS[k], TWENTY_SIXTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_SIXTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_SIXTH[k];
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
                Ok(TWENTY_SIXTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_SIXTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_SIXTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 18's eight are the twenty-sixth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the eighth
    /// battery's, whose rows these are at another size. Residue 18 has no
    /// ninth while `Start:` counts no row 178.
    #[test]
    fn residue_18_s_eight_are_the_twenty_sixth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 18 + 20 * j).collect();
        assert_eq!(TWENTY_SIXTH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 178,
                "row 178 stands: a ninth of residue 18"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_SIXTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_SIXTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::EIGHTH.table[k].row,
                "the eighth battery's row {k}"
            );
        }
    }

    /// **The twenty-sixth's files are minted** (item 5241): opt-in by
    /// `RON_TWENTY_SIXTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and
    /// `RON_TWENTY_SIXTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_SIXTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_sixth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_SIXTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_SIXTH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_SIXTH_DRAFTS and RON_TWENTY_SIXTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_SIXTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_SIXTH_ROUND_LAST),
                Ok(TWENTY_SIXTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_SIXTH_HUMANS[k],
                TWENTY_SIXTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_SIXTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-sixth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_SIXTH_FRAMES`].
    #[test]
    fn the_twenty_sixth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_SIXTH.iter().enumerate() {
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
                    &TWENTY_SIXTH_HUMANS[k],
                    TWENTY_SIXTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_SIXTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 18 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_18() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[0]);
    }

    /// Single-row score pin for row 38 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_38() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[1]);
    }

    /// Single-row score pin for row 58 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_58() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[2]);
    }

    /// Single-row score pin for row 78 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_78() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[3]);
    }

    /// Single-row score pin for row 98 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_98() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[4]);
    }

    /// Single-row score pin for row 118 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_118() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[5]);
    }

    /// Single-row score pin for row 138 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_138() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[6]);
    }

    /// Single-row score pin for row 158 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_sixth_held_out_games_score_as_pinned_row_158() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SIXTH, &[7]);
    }

    /// **The twenty-sixth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_sixth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_SIXTH);
    }
}
