//! **Parity held out, twenty-seventh** (item 5245; DECISIONS 179 §4, 182 §3,
//! 184 §6): residue 6's rows, the ninth battery's, played again on the
//! Huge map with eight seats, four teams of two, the fifteenth's length and
//! human: the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The ninth battery played these
//! eight lobbies on the small map with three seats; the original has not
//! played any of them at the Huge size with eight. Declared whole, eight
//! rows, before any file: [`TWENTY_SEVENTH_ROWS`]. Every row's lobby holds
//! two seats of its own and reaches eight with item 5100's Huge additions;
//! every row builds in this crate's map chain at 90 by 90 and gives the
//! rule a human, so none stands refused. The lobbies' own AI tribes are
//! 2, 12, 1, 21, 7, 8, 10 and 1, row for row; four rows seat a tribe
//! twice, as the twenty-sixth's row 98 did: row 26 two Germans (Alaric,
//! the lobby's and the third addition's), row 66 two Indians (Queen
//! Chennamma, the lobby's, and Vikramaditya VI, the second addition), row
//! 86 two Egyptians (Ramesses II, the lobby's, and Cleopatra, the sixth
//! addition) and row 126 two French (Napoleon, the lobby's, and Louis
//! XIV, the fourth addition).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-seventh's rows** (item 5245): residue 6's rows of
/// `lobbies_on_disk`, the rule's eight (five East Indies, two Great
/// Sahara and one Great Lakes by their `MAP_STYLE`),
/// each with [`TWENTY_SEVENTH_EIGHTS`] on the page.
pub(crate) const TWENTY_SEVENTH_ROWS: [usize; 8] = [6, 26, 46, 66, 86, 106, 126, 146];

/// **The twenty-seventh's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-sixth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Every row's lobby holds two seats and takes all
/// six ([`TWENTY_SEVENTH_OWN`]).
pub(crate) const TWENTY_SEVENTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_SEVENTH_ROWS`]: two, every one, so each takes all six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_SEVENTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_SEVENTH_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_SEVENTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-seventh's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_SEVENTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-seventh's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_SEVENTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-seventh's rows, as declared** (item 5245, before any file):
/// each row of [`TWENTY_SEVENTH_ROWS`] with [`TWENTY_SEVENTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=27`. Each is played to
/// [`TWENTY_SEVENTH_FRAMES`] with its human of [`TWENTY_SEVENTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2457`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_SEVENTH: [HeldOut; 8] = [
    HeldOut {
        row: 6,
        capture: "gamelog-run1006-greatsahara-inca-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa8ff7766ecb4b669,
    },
    HeldOut {
        row: 26,
        capture: "gamelog-run1144-eastindies-german-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x083f13b2810047c8,
    },
    HeldOut {
        row: 46,
        capture: "gamelog-run1233-eastindies-maya-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 1; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Ahmok",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xf7dccaccb013012a,
    },
    HeldOut {
        row: 66,
        capture: "gamelog-run1311-eastindies-indian-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 21; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Queen Chennamma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xa6c8ed567143bd0b,
    },
    HeldOut {
        row: 86,
        capture: "gamelog-run1373-eastindies-egyptian-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa9a8d825c5d55b2a,
    },
    HeldOut {
        row: 106,
        capture: "gamelog-run1445-eastindies-turkish-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x20e1ec1947f6d398,
    },
    HeldOut {
        row: 126,
        capture: "gamelog-run597-lakes-french-toughest-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x67c79380e504d49a,
    },
    HeldOut {
        row: 146,
        capture: "gamelog-run966-greatsahara-maya-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 1; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Ahmok",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x9e1f951b23dded57,
    },
];

/// **The twenty-seventh's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_SEVENTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_SEVENTH_ROUND_LAST`].
pub(crate) const TWENTY_SEVENTH_HUMANS: [Builds; 8] = [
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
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
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60576 })),
            Some((420, sim::Pos { x: 20640, y: 63840 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23328, y: 62880 })),
            Some((423, sim::Pos { x: 23520, y: 61920 })),
            Some((424, sim::Pos { x: 19680, y: 62880 })),
            Some((425, sim::Pos { x: 21600, y: 64416 })),
            Some((426, sim::Pos { x: 22560, y: 60384 })),
            Some((427, sim::Pos { x: 19680, y: 61920 })),
            Some((429, sim::Pos { x: 19680, y: 60960 })),
            Some((431, sim::Pos { x: 23520, y: 60960 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 63840 })),
            Some((437, sim::Pos { x: 20640, y: 64800 })),
            Some((437, sim::Pos { x: 24288, y: 62880 })),
            Some((438, sim::Pos { x: 18720, y: 62304 })),
            Some((442, sim::Pos { x: 21600, y: 59616 })),
            Some((446, sim::Pos { x: 24480, y: 61920 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 18720, y: 61344 })),
            Some((525, sim::Pos { x: 18720, y: 63264 })),
            Some((534, sim::Pos { x: 24480, y: 60960 })),
            Some((534, sim::Pos { x: 18720, y: 64224 })),
            Some((534, sim::Pos { x: 17760, y: 62304 })),
            Some((534, sim::Pos { x: 25440, y: 62304 })),
            Some((534, sim::Pos { x: 25440, y: 61344 })),
            Some((534, sim::Pos { x: 17760, y: 63264 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60384 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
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
            Some((437, sim::Pos { x: 23136, y: 61920 })),
            Some((437, sim::Pos { x: 19872, y: 61920 })),
            Some((437, sim::Pos { x: 20640, y: 63840 })),
            Some((521, sim::Pos { x: 23136, y: 63264 })),
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 19680, y: 62880 })),
            Some((418, sim::Pos { x: 22560, y: 60384 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((521, sim::Pos { x: 19872, y: 60960 })),
            Some((526, sim::Pos { x: 23520, y: 60960 })),
            Some((527, sim::Pos { x: 19680, y: 63840 })),
            Some((528, sim::Pos { x: 24096, y: 62304 })),
            Some((417, sim::Pos { x: 24096, y: 63264 })),
            Some((417, sim::Pos { x: 20640, y: 64800 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((419, sim::Pos { x: 18912, y: 60768 })),
            Some((420, sim::Pos { x: 18912, y: 61920 })),
            Some((423, sim::Pos { x: 18720, y: 62880 })),
            Some((419, sim::Pos { x: 22368, y: 58848 })),
            Some((418, sim::Pos { x: 17952, y: 61920 })),
            Some((419, sim::Pos { x: 18720, y: 59808 })),
            Some((420, sim::Pos { x: 24480, y: 61344 })),
            Some((423, sim::Pos { x: 19680, y: 64800 })),
            Some((424, sim::Pos { x: 18720, y: 63840 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 25056, y: 62304 })),
            Some((428, sim::Pos { x: 24480, y: 60384 })),
            Some((430, sim::Pos { x: 25056, y: 63264 })),
            Some((432, sim::Pos { x: 20448, y: 65760 })),
            Some((439, sim::Pos { x: 23328, y: 65376 })),
            Some((439, sim::Pos { x: 24672, y: 64224 })),
            Some((439, sim::Pos { x: 23328, y: 59040 })),
            Some((439, sim::Pos { x: 18720, y: 64800 })),
            Some((439, sim::Pos { x: 17760, y: 62880 })),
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
                    scout_to: sim::Pos { x: 24312, y: 64152 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 21600, y: 61344 },
                },
                square: [
                    sim::Pos { x: 24312, y: 61752 },
                    sim::Pos { x: 21912, y: 61752 },
                    sim::Pos { x: 21912, y: 64152 },
                    sim::Pos { x: 24312, y: 64152 },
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
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 20064, y: 61920 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 22752, y: 61728 })),
            Some((423, sim::Pos { x: 22560, y: 60768 })),
            Some((424, sim::Pos { x: 20640, y: 63840 })),
            Some((425, sim::Pos { x: 23712, y: 62304 })),
            Some((433, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 62880 })),
            Some((437, sim::Pos { x: 23328, y: 63456 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((438, sim::Pos { x: 23712, y: 61344 })),
            Some((522, sim::Pos { x: 19872, y: 60768 })),
            Some((526, sim::Pos { x: 19680, y: 64224 })),
            Some((527, sim::Pos { x: 22560, y: 59808 })),
            Some((528, sim::Pos { x: 18720, y: 62496 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((532, sim::Pos { x: 20640, y: 64800 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((532, sim::Pos { x: 24288, y: 63264 })),
            Some((533, sim::Pos { x: 18720, y: 61536 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 23520, y: 60384 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 18912, y: 60576 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 22560, y: 58848 })),
            Some((419, sim::Pos { x: 18528, y: 59616 })),
            Some((427, sim::Pos { x: 23328, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((427, sim::Pos { x: 23520, y: 58848 })),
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
                    builder: 11,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 59448 },
                    sim::Pos { x: 23448, y: 59448 },
                    sim::Pos { x: 23448, y: 61848 },
                    sim::Pos { x: 25848, y: 61848 },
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
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 21216, y: 60768 })),
            Some((419, sim::Pos { x: 22176, y: 60192 })),
            Some((420, sim::Pos { x: 23136, y: 61344 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 19680, y: 62304 })),
            Some((423, sim::Pos { x: 23328, y: 63264 })),
            Some((424, sim::Pos { x: 23712, y: 62304 })),
            Some((425, sim::Pos { x: 21600, y: 64416 })),
            Some((426, sim::Pos { x: 19680, y: 61344 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19872, y: 63264 })),
            Some((437, sim::Pos { x: 20640, y: 64224 })),
            Some((437, sim::Pos { x: 24096, y: 61344 })),
            Some((438, sim::Pos { x: 19680, y: 64224 })),
            Some((523, sim::Pos { x: 20832, y: 62688 })),
            Some((526, sim::Pos { x: 18912, y: 63264 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((528, sim::Pos { x: 18720, y: 62304 })),
            Some((526, sim::Pos { x: 24672, y: 62304 })),
            Some((447, sim::Pos { x: 18720, y: 61344 })),
            Some((523, sim::Pos { x: 22176, y: 63264 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 17952, y: 63264 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((417, sim::Pos { x: 19680, y: 60384 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 21792, y: 59232 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58272 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
            Some((418, sim::Pos { x: 17760, y: 60576 })),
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
                    builder: 12,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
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
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60576 })),
            Some((420, sim::Pos { x: 20640, y: 63840 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23328, y: 62880 })),
            Some((423, sim::Pos { x: 23520, y: 61920 })),
            Some((424, sim::Pos { x: 19680, y: 62880 })),
            Some((425, sim::Pos { x: 21600, y: 64416 })),
            Some((426, sim::Pos { x: 22560, y: 60384 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 19680, y: 60960 })),
            Some((437, sim::Pos { x: 23520, y: 60960 })),
            Some((438, sim::Pos { x: 19680, y: 63840 })),
            Some((525, sim::Pos { x: 20640, y: 64800 })),
            Some((526, sim::Pos { x: 24288, y: 62880 })),
            Some((527, sim::Pos { x: 18720, y: 62304 })),
            Some((528, sim::Pos { x: 24480, y: 61920 })),
            Some((527, sim::Pos { x: 18720, y: 61344 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 18720, y: 63264 })),
            Some((525, sim::Pos { x: 21600, y: 59616 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 60960 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25440, y: 62304 })),
            Some((531, sim::Pos { x: 17760, y: 63264 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((414, sim::Pos { x: 25248, y: 60000 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
            Some((418, sim::Pos { x: 17760, y: 60576 })),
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
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 48864, y: 1440 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 2592 })),
            Some((423, sim::Pos { x: 48864, y: 480 })),
            Some((424, sim::Pos { x: 48672, y: 2784 })),
            Some((425, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 50400, y: 3744 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 51360, y: 3552 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((437, sim::Pos { x: 48864, y: 3744 })),
            Some((438, sim::Pos { x: 47712, y: 2784 })),
            Some((522, sim::Pos { x: 47904, y: 1632 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((527, sim::Pos { x: 52320, y: 3552 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 51744, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50784, y: 4704 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 2592 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 52704, y: 4512 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((418, sim::Pos { x: 45984, y: 672 })),
            Some((418, sim::Pos { x: 45792, y: 2592 })),
            Some((418, sim::Pos { x: 53664, y: 4320 })),
            Some((418, sim::Pos { x: 52896, y: 5472 })),
            Some((418, sim::Pos { x: 53856, y: 5280 })),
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

/// **The twenty-seventh's pins**, row for row with [`TWENTY_SEVENTH_ROWS`]: `None`
/// while a row is untaken (item 5245's declaration); all eight pinned as
/// found by item 5245 (runs 2457 to 2464).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the ninth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_SEVENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2457: row 6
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
    // run2458: row 26
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5611, 5626, 24001, 5611, 5628, 5611, 5611, 5620, 5660, 6311, 6401, 5611,
            ],
            first: &[
                ("units", (5611, Some(1311697489), 2014461242)),
                ("builds", (5619, Some(172200090), 3996095054)),
                ("ammo", (5611, Some(3782309589), 3393878371)),
                ("deaths", (5628, Some(2093483514), 3509197627)),
                ("groups", (5611, Some(2223412800), 3445855809)),
                ("guys", (5611, Some(1466037798), 393346473)),
                ("leaders", (5611, Some(2625203336), 1589275793)),
                ("cities", (5630, Some(2608491053), 879913489)),
                ("items", (6311, Some(776209271), 3336374204)),
                ("goods", (6180, Some(1003902980), 1534482440)),
                ("world", (5611, Some(1930750946), 36366586)),
            ],
            over: None,
        },
        // Moved by item 5259 (`docs/RECGAME.md` §138: `Army::engagement`
        // re-issues its seed's slot though the unit is dead; who 5's group
        // 356 takes `ATTACK 1/92` on tick 5610): units, ammo, groups, guys,
        // leaders and world 5611, builds 5619, deaths 5628, cities 5630,
        // items 6311 and goods 6180 -> world 5744, the rest 7773 or later.
        // Items 5259 and 5260 together, re-pinned by item 5262 on the merged
        // tree (`docs/RECGAME.md` §141): world 5744 -> 7776 (7,586 -> 7,776
        // agreeing); the first parting 7773 (units, builds, ammo, guys).
        // Item 5264 (`docs/RECGAME.md` §143: `compare_target`'s range test
        // is the slot's, never the health's; the Cruiser `3/209` keeps its
        // site `2/2076` on tick 7772): units and guys 7773 -> 8026, world
        // 8027, builds 8033, the rest 8101 or later; items whole.
        // Item 5269 (`docs/RECGAME.md` §148: the chase review takes its
        // action by `update_action` on the phase, before the leader test;
        // `2/7` keeps its leg to (9336, 22248) on tick 8025): units and
        // guys 8026 -> 22775 and 22776, builds 8033 -> 22747 (the first
        // parting), the rest 22776 or later; the two whole lines stand.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                22775, 22747, 24001, 22776, 22793, 22781, 22776, 22781, 22849, 24001, 23397, 22776,
            ],
            first: &[
                ("units", (22775, Some(2100508731), 2341943352)),
                ("builds", (22747, Some(282035883), 2156431868)),
                ("ammo", (22776, Some(3002906192), 3833250823)),
                ("deaths", (22793, Some(1929789130), 371666607)),
                ("groups", (22781, Some(38355936), 8798962)),
                ("guys", (22776, Some(2419295004), 2630778612)),
                ("leaders", (22781, Some(1372749180), 3059121034)),
                ("cities", (22849, Some(685491916), 2748237571)),
                ("goods", (23258, Some(577660254), 2373805534)),
                ("world", (22776, Some(704070934), 2656189462)),
            ],
            over: None,
        }),
    }),
    // run2459: row 46
    Some(super::held_out::FirstScore {
        last: Some(7434),
        found: super::held_out::Score {
            states: 7435,
            agreed: [
                5607, 5625, 7435, 5611, 5615, 5607, 5607, 5625, 5615, 7110, 5685, 5607,
            ],
            first: &[
                ("units", (5607, Some(282931158), 3111169489)),
                ("builds", (5619, Some(2882934449), 1107564640)),
                ("ammo", (5611, Some(2041474781), 2063954046)),
                ("deaths", (5615, Some(3975808040), 4270195753)),
                ("groups", (5607, Some(4184084477), 327106341)),
                ("guys", (5607, Some(2448855373), 860460998)),
                ("leaders", (5617, Some(3654450920), 4292574960)),
                ("cities", (5615, Some(32124843), 231485323)),
                ("items", (5764, Some(356650642), 172101202)),
                ("goods", (5685, Some(1752246107), 2709596003)),
                ("world", (5607, Some(1019354995), 2058428431)),
            ],
            over: None,
        },
        // Item 5258 (`docs/RECGAME.md` §137): two armies listing live
        // members on one index count and march the linked one's record.
        // who=6's army 1 lists the squad `6/57` on pool slot 7 (record 391)
        // beside army 0's nine; on the tick from 5606 it marches all nine,
        // and record 391 reads `army` 1, `form_num` 9 on 5607 as theirs.
        // Builds, ammo, deaths, guys, leaders, cities, items, goods and world
        // -> whole to 7,435, the original's close; units 5607 -> 7301 and
        // groups 5607 -> 6533 (record 391's `speed` 19 against 29).
        // Item 5260 (RECGAME §139): `Army::normalize` on the record its index
        // names resets that pair; units 7301 and groups 6533 -> whole, every
        // line agreeing on all 7,435 states.
        moved: Some(super::held_out::Score {
            states: 7435,
            agreed: [7435; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2460: row 66
    Some(super::held_out::FirstScore {
        last: Some(6916),
        found: super::held_out::Score {
            states: 6917,
            agreed: [6917; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2461: row 86
    Some(super::held_out::FirstScore {
        last: Some(11481),
        found: super::held_out::Score {
            states: 11482,
            agreed: [
                6337, 6412, 11482, 6397, 6411, 4585, 6397, 6401, 6479, 8086, 6582, 6400,
            ],
            first: &[
                ("units", (4585, Some(2854629649), 1597321461)),
                ("builds", (6409, Some(3875397583), 3957186511)),
                ("ammo", (6397, Some(4019344275), 3856422942)),
                ("deaths", (6411, Some(3892866784), 2940432093)),
                ("groups", (4585, Some(350572274), 2486652629)),
                ("guys", (6397, Some(1246200521), 68584208)),
                ("leaders", (6401, Some(102542482), 286960888)),
                ("cities", (6479, Some(1643253509), 1534136068)),
                ("items", (7112, Some(3936880974), 4033547682)),
                ("goods", (6582, Some(129254660), 273433870)),
                ("world", (6400, Some(2324695447), 643958855)),
            ],
            over: Some(9741),
        },
        // Item 5253 (RECGAME §132): `find_unit`'s `0x200` region gate on the
        // muster's two unit searches moves units and groups 4585 -> 6397.
        // Item 5260 (RECGAME §139): an army that lists nobody on a shared
        // index walks (`use_generals`) and normalizes the record its index
        // names; ten lines whole, groups 6397 -> 7391, world 6400 -> 7294,
        // and ours is no longer over on 9741.
        // Items 5259 and 5260 together, re-pinned by item 5262 on the merged
        // tree (`docs/RECGAME.md` §141): world 7294 -> whole (10,820 ->
        // 11,482); eleven lines whole, the first parting groups on 7391.
        // Item 5265 (RECGAME §144): `Army::send_here` claims the record its
        // index holds when the army's own list is empty, and the close of
        // who=7's army 3 then writes record 455's `army` -1; groups 7391 ->
        // whole (11,478 -> 11,482), every line whole to the original's close.
        moved: Some(super::held_out::Score {
            states: 11482,
            agreed: [11482; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2462: row 106
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5529, 5562, 24001, 5529, 5530, 5533, 5529, 5531, 5585, 5839, 5630, 5536,
            ],
            first: &[
                ("units", (5529, Some(2312830807), 3872063574)),
                ("builds", (5544, Some(864921463), 3628116313)),
                ("ammo", (5529, Some(1700157932), 3396422321)),
                ("deaths", (5530, Some(1469289624), 1130665111)),
                ("groups", (5533, Some(2767776727), 1903225834)),
                ("guys", (5529, Some(2468642993), 1886290082)),
                ("leaders", (5531, Some(2604829345), 851675369)),
                ("cities", (5584, Some(1867958576), 1999096113)),
                ("items", (5839, Some(1517490536), 1471353184)),
                ("goods", (5630, Some(3671539466), 4138680078)),
                ("world", (5536, Some(414191290), 2260799546)),
            ],
            over: None,
        },
        // Item 5255 (`docs/RECGAME.md` §134): a plane's altitude redraw is
        // `do_air_physics`'s first act, ahead of `check_fuel`. On tick 5528
        // who=3's `3/56`, out of fuel with no base, draws (theirs' 40th game
        // draw) and then dies; ours killed it first and ran one draw early.
        // Groups 5533 -> 10219 (record 323 kept in ours); units 5529 -> 10409.
        // Item 5268 (`docs/RECGAME.md` §147): `push_group`'s kill takes the
        // member off the seat on its index that lists it. On 10218 who=5's
        // `5/129` (TI 58), alone on record 323, is pushed onto 322; ours'
        // kill asked army 1's empty seat on index 3 and kept 323 `num` 1.
        // Groups 10219 -> 10410.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                10409, 10409, 24001, 10753, 10945, 10410, 10409, 10409, 10439, 23965, 10667, 10409,
            ],
            first: &[
                ("units", (10409, Some(2180352583), 3221260501)),
                ("builds", (10409, Some(2962459978), 3671877968)),
                ("ammo", (10409, Some(2347113757), 2934842783)),
                ("deaths", (10416, Some(1338746096), 1064019183)),
                ("groups", (10410, Some(1969380226), 2317638421)),
                ("guys", (10409, Some(3800876335), 3997877500)),
                ("leaders", (10409, Some(1455206867), 2805183030)),
                ("cities", (10433, Some(3689089324), 2178484514)),
                ("items", (12479, Some(1165952196), 1177486540)),
                ("goods", (10454, Some(712726701), 2699843677)),
                ("world", (10409, Some(2351721228), 1317756621)),
            ],
            over: None,
        }),
    }),
    // run2463: row 126
    Some(super::held_out::FirstScore {
        last: Some(11933),
        found: super::held_out::Score {
            states: 11934,
            agreed: [11934; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2464: row 146
    Some(super::held_out::FirstScore {
        last: Some(10958),
        found: super::held_out::Score {
            states: 10959,
            agreed: [10959; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-seventh's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_SEVENTH_SCORES`] alone. Item 5245's declaration:
/// (0, 0). **Computed from its declaration** (DECISIONS 184 §4): a row's
/// landing writes its own `moved` and nothing here.
pub(crate) const TWENTY_SEVENTH_LINE: (usize, usize) =
    super::held_out::line_of(&TWENTY_SEVENTH_SCORES);

/// **The twenty-seventh battery** (item 5245; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 6 by
/// run) read it as they read the twenty-six. Item 5245 mints every file;
/// row `k` is `run2457 + k`.
pub(crate) const TWENTY_SEVENTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-seventh",
    item: 5245,
    run: 2457,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_SEVENTH,
    scores: &TWENTY_SEVENTH_SCORES,
    scores_name: "TWENTY_SEVENTH_SCORES",
    line: TWENTY_SEVENTH_LINE,
    frames: TWENTY_SEVENTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_SEVENTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_SEVENTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_SEVENTH_FRAMES}.rcx",
            TWENTY_SEVENTH.item_of(k),
            TWENTY_SEVENTH_ROWS[k]
        )
    }

    /// **The twenty-seventh declaration** (item 5245's first act, before any
    /// file): each row of [`TWENTY_SEVENTH_ROWS`] with [`TWENTY_SEVENTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_SEVENTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_SEVENTH_HUMANS`]. `RON_HELD_OUT_PRINT=27`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_seventh_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "27");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_SEVENTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_SEVENTH_EIGHTS,
                TWENTY_SEVENTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_SEVENTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_SEVENTH_EXTENTS[k], TWENTY_SEVENTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_SEVENTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_SEVENTH[k];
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
                Ok(TWENTY_SEVENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_SEVENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_SEVENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 6's eight are the twenty-seventh's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the ninth
    /// battery's, whose rows these are at another size. Residue 6 has no
    /// ninth while `Start:` counts no row 166.
    #[test]
    fn residue_6_s_eight_are_the_twenty_seventh_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 6 + 20 * j).collect();
        assert_eq!(TWENTY_SEVENTH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 166,
                "row 166 stands: a ninth of residue 6"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_SEVENTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_SEVENTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::NINTH.table[k].row,
                "the ninth battery's row {k}"
            );
        }
    }

    /// **The twenty-seventh's files are minted** (item 5245): opt-in by
    /// `RON_TWENTY_SEVENTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and
    /// `RON_TWENTY_SEVENTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_SEVENTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_seventh_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_SEVENTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_SEVENTH_OUT"),
        ) else {
            eprintln!(
                "skipping: RON_TWENTY_SEVENTH_DRAFTS and RON_TWENTY_SEVENTH_OUT name nothing"
            );
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_SEVENTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_SEVENTH_ROUND_LAST),
                Ok(TWENTY_SEVENTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_SEVENTH_HUMANS[k],
                TWENTY_SEVENTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_SEVENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-seventh's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_SEVENTH_FRAMES`].
    #[test]
    fn the_twenty_seventh_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_SEVENTH.iter().enumerate() {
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
                    &TWENTY_SEVENTH_HUMANS[k],
                    TWENTY_SEVENTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_SEVENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twenty-seventh's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// Four tests of two rows from the declaration, as the nineteenth's
    /// rows 0 and 20 walked 48,002 states in one (item 5126): two games of
    /// 24,001 states stay under the isolated runner's 1800 s.
    #[test]
    fn the_twenty_seventh_held_out_games_score_as_pinned_rows_6_and_26() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SEVENTH, &[0, 1]);
    }

    /// The second of [`the_twenty_seventh_held_out_games_score_as_pinned_rows_6_and_26`]:
    /// rows 46 and 66.
    #[test]
    fn the_twenty_seventh_held_out_games_score_as_pinned_rows_46_and_66() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SEVENTH, &[2, 3]);
    }

    /// The third of [`the_twenty_seventh_held_out_games_score_as_pinned_rows_6_and_26`]:
    /// rows 86 and 106.
    #[test]
    fn the_twenty_seventh_held_out_games_score_as_pinned_rows_86_and_106() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SEVENTH, &[4, 5]);
    }

    /// The last of [`the_twenty_seventh_held_out_games_score_as_pinned_rows_6_and_26`]:
    /// rows 126 and 146.
    #[test]
    fn the_twenty_seventh_held_out_games_score_as_pinned_rows_126_and_146() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_SEVENTH, &[6, 7]);
    }

    /// **The twenty-seventh's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_seventh_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_SEVENTH);
    }
}
