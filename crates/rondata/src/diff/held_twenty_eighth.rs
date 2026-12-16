//! **Parity held out, twenty-eighth** (item 5256; DECISIONS 166 §4, 172 §2,
//! 179 §4, 182 §3, 184 §6, 187 §5, §6): residue 16's rows, the tenth
//! battery's, played again on the Huge map with eight seats, four teams of
//! two, to 24,000: the twenty-seventh's recipe (RECGAME §124), the row
//! rule's next at the Huge size (`a_battery_s_rows_are_the_row_rule_s`).
//! The tenth battery played these eight lobbies on the small map; the
//! original has not played any of them at the Huge size with eight. Every
//! row's lobby holds two seats of its own and reaches eight with item
//! 5100's Huge additions; every row builds in this crate's map chain at 90
//! by 90 and gives the rule a human, so none stands refused. By
//! `MAP_STYLE`: row 16 is African Watering Hole (11), rows 36 and 56 East
//! Indies (18), rows 76, 96 and 116 Great Lakes (14), rows 136 and 156
//! Great Sahara (7). Rows 36, 56, 76 and 96 start in a later age
//! (`STARTING_TECHNOLOGY` 1, 2, 3 and 6), the rest in the first. The
//! lobbies' own AI tribes are 11, 5, 6, 6, 15, 1, 9 and 22, row for row,
//! and none is an addition's: no row seats a tribe twice.
//!
//! **Its human fights** (Ramon, 2026-12-15, on the steer row): the first
//! battery whose human is item 5266's war rule beside the building rule.
//! Every row's human builds, trains and researches by
//! [`building_rule`](super::held_out::building_rule) ([`TWENTY_EIGHTH_HUMANS`],
//! read off the start) and, from round
//! [`FOUGHT_FROM`](super::held_fought::FOUGHT_FROM), musters, levies and
//! attack-moves by [`fought_orders`](super::held_fought::fought_orders),
//! which is computed from our walk of the row's own draft, so a file's war
//! is its row's and is minted from its draft (`docs/RECGAME.md` §135,
//! §145). Declared whole, eight rows, before any file:
//! [`TWENTY_EIGHTH_ROWS`].

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-eighth's rows** (item 5256): residue 16's rows of
/// `lobbies_on_disk`, the rule's eight, each with
/// [`TWENTY_EIGHTH_EIGHTS`] on the page.
pub(crate) const TWENTY_EIGHTH_ROWS: [usize; 8] = [16, 36, 56, 76, 96, 116, 136, 156];

/// **The twenty-eighth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const TWENTY_EIGHTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_EIGHTH_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_EIGHTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_EIGHTH_ROWS`]: the Huge `mapsizes` row, 90 by 90, and a New
/// World (`MAP_STYLE` 16) at eleven tenths of it (`docs/START.md` §2, step
/// 1).
const TWENTY_EIGHTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-eighth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_EIGHTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-eighth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_EIGHTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-eighth's rows, as declared** (item 5256, before any file):
/// each row of [`TWENTY_EIGHTH_ROWS`] with [`TWENTY_EIGHTH_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=28`. Each is played to
/// [`TWENTY_EIGHTH_FRAMES`] by its fighting human as `run2472` plus its
/// place.
pub(crate) const HELD_OUT_TWENTY_EIGHTH: [HeldOut; 8] = [
    HeldOut {
        row: 16,
        capture: "gamelog-run1119-africanwateringhole-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 11; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x53c67f67f65a1aaf,
    },
    HeldOut {
        row: 36,
        capture: "gamelog-run1195-eastindies-greek-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8bbcf3e4a95f4ade,
    },
    HeldOut {
        row: 56,
        capture: "gamelog-run1274-eastindies-roman-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x62a6f5126a3bcffb,
    },
    HeldOut {
        row: 76,
        capture: "gamelog-run1341-greatlakes-roman-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5a5950f6c78ce73d,
    },
    HeldOut {
        row: 96,
        capture: "gamelog-run1402-greatlakes-japanese-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe560b92093022853,
    },
    HeldOut {
        row: 116,
        capture: "gamelog-run1541b-ch126-building-family-cover.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x692537eca3721505,
    },
    HeldOut {
        row: 136,
        capture: "gamelog-run896-greatsahara-spanish-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0c0ef5c73a3ec0c5,
    },
    HeldOut {
        row: 156,
        capture: "gamelog-run990-greatsahara-dutch-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xd6440f6e265fb60c,
    },
];

/// **The twenty-eighth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_TWENTY_EIGHTH`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`TWENTY_EIGHTH_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`TWENTY_EIGHTH_WARS`].
pub(crate) const TWENTY_EIGHTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 44088, y: 11928 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 46752, y: 9120 },
                },
                square: [
                    sim::Pos { x: 44088, y: 14328 },
                    sim::Pos { x: 46488, y: 14328 },
                    sim::Pos { x: 46488, y: 11928 },
                    sim::Pos { x: 44088, y: 11928 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 43680, y: 6816 })),
            Some((417, sim::Pos { x: 45792, y: 9696 })),
            Some((418, sim::Pos { x: 46176, y: 10656 })),
            Some((419, sim::Pos { x: 49440, y: 7968 })),
            Some((420, sim::Pos { x: 48096, y: 10656 })),
            Some((423, sim::Pos { x: 47520, y: 11616 })),
            Some((424, sim::Pos { x: 45792, y: 8736 })),
            Some((425, sim::Pos { x: 46944, y: 8160 })),
            Some((425, sim::Pos { x: 45600, y: 11616 })),
            Some((437, sim::Pos { x: 47904, y: 8352 })),
            Some((437, sim::Pos { x: 44832, y: 9696 })),
            Some((437, sim::Pos { x: 48480, y: 11616 })),
            Some((437, sim::Pos { x: 49056, y: 10656 })),
            Some((438, sim::Pos { x: 45984, y: 7776 })),
            Some((522, sim::Pos { x: 48096, y: 9312 })),
            Some((526, sim::Pos { x: 44832, y: 8736 })),
            Some((527, sim::Pos { x: 46944, y: 12576 })),
            Some((528, sim::Pos { x: 47904, y: 7392 })),
            Some((529, sim::Pos { x: 45984, y: 12768 })),
            Some((530, sim::Pos { x: 46944, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 47904, y: 12576 })),
            Some((533, sim::Pos { x: 49824, y: 9696 })),
            Some((530, sim::Pos { x: 43872, y: 10080 })),
            Some((531, sim::Pos { x: 50976, y: 12576 })),
            Some((532, sim::Pos { x: 45024, y: 7776 })),
            Some((533, sim::Pos { x: 44640, y: 12000 })),
            Some((531, sim::Pos { x: 45600, y: 5472 })),
            Some((532, sim::Pos { x: 44064, y: 11040 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 42336, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((532, sim::Pos { x: 50016, y: 10656 })),
            Some((534, sim::Pos { x: 43872, y: 8928 })),
            Some((534, sim::Pos { x: 45984, y: 6816 })),
            Some((414, sim::Pos { x: 48288, y: 5472 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 44640, y: 5856 })),
            Some((414, sim::Pos { x: 49248, y: 5856 })),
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
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 22944, y: 60384 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((419, sim::Pos { x: 21600, y: 59424 })),
            Some((420, sim::Pos { x: 24288, y: 63264 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((417, sim::Pos { x: 20448, y: 64992 })),
            Some((418, sim::Pos { x: 18720, y: 61344 })),
            Some((419, sim::Pos { x: 18912, y: 60192 })),
            Some((420, sim::Pos { x: 19488, y: 64416 })),
            Some((423, sim::Pos { x: 23904, y: 60384 })),
            Some((424, sim::Pos { x: 24672, y: 62304 })),
            Some((425, sim::Pos { x: 18528, y: 63264 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((428, sim::Pos { x: 24864, y: 61344 })),
            Some((430, sim::Pos { x: 18528, y: 64224 })),
            Some((432, sim::Pos { x: 20448, y: 65952 })),
            Some((439, sim::Pos { x: 21408, y: 64800 })),
            Some((439, sim::Pos { x: 23328, y: 65376 })),
            Some((439, sim::Pos { x: 24672, y: 64224 })),
            Some((439, sim::Pos { x: 25248, y: 63264 })),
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
            Some((415, sim::Pos { x: 17568, y: 58848 })),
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
            Some((529, sim::Pos { x: 18912, y: 61344 })),
            Some((530, sim::Pos { x: 18720, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((414, sim::Pos { x: 25056, y: 61152 })),
            Some((530, sim::Pos { x: 24480, y: 62688 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25440, y: 62304 })),
            Some((414, sim::Pos { x: 25440, y: 63264 })),
            Some((415, sim::Pos { x: 25248, y: 60192 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((419, sim::Pos { x: 18912, y: 60384 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 23328, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((427, sim::Pos { x: 22560, y: 58464 })),
            Some((427, sim::Pos { x: 23712, y: 58848 })),
            Some((428, sim::Pos { x: 17952, y: 60384 })),
            Some((430, sim::Pos { x: 24288, y: 65568 })),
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
                    scout_to: sim::Pos { x: 47160, y: 3480 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 50016, y: 2784 },
                },
                square: [
                    sim::Pos { x: 47160, y: 5880 },
                    sim::Pos { x: 49560, y: 5880 },
                    sim::Pos { x: 49560, y: 3480 },
                    sim::Pos { x: 47160, y: 3480 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((416, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 51168, y: 1440 })),
            Some((418, sim::Pos { x: 49632, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 49056, y: 2976 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 50976, y: 2976 })),
            Some((423, sim::Pos { x: 51360, y: 480 })),
            Some((424, sim::Pos { x: 51936, y: 2592 })),
            Some((425, sim::Pos { x: 50208, y: 3936 })),
            Some((426, sim::Pos { x: 48096, y: 2976 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((437, sim::Pos { x: 48864, y: 3936 })),
            Some((438, sim::Pos { x: 51168, y: 3936 })),
            Some((524, sim::Pos { x: 48480, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((520, sim::Pos { x: 53280, y: 1248 })),
            Some((524, sim::Pos { x: 52128, y: 1632 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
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
                    scout_to: sim::Pos { x: 43320, y: 11160 },
                    capital: 2000,
                    builder: 1,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 43320, y: 13560 },
                    sim::Pos { x: 45720, y: 13560 },
                    sim::Pos { x: 45720, y: 11160 },
                    sim::Pos { x: 43320, y: 11160 },
                ],
            },
            crew: &[2, 3, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 45984, y: 10656 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 48288, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45792, y: 11616 })),
            Some((425, sim::Pos { x: 47520, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 47520, y: 12192 })),
            Some((437, sim::Pos { x: 44832, y: 11040 })),
            Some((438, sim::Pos { x: 48480, y: 8160 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48672, y: 12000 })),
            Some((527, sim::Pos { x: 45792, y: 12576 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 44832, y: 12000 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((532, sim::Pos { x: 49632, y: 11232 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 49632, y: 12192 })),
            Some((534, sim::Pos { x: 44832, y: 12960 })),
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 44856, y: 11928 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 44856, y: 14328 },
                    sim::Pos { x: 47256, y: 14328 },
                    sim::Pos { x: 47256, y: 11928 },
                    sim::Pos { x: 44856, y: 11928 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 47520, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47520, y: 11232 })),
            Some((423, sim::Pos { x: 45792, y: 11424 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 48480, y: 11040 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((437, sim::Pos { x: 47904, y: 12192 })),
            Some((438, sim::Pos { x: 45984, y: 12384 })),
            Some((522, sim::Pos { x: 45216, y: 9120 })),
            Some((526, sim::Pos { x: 44832, y: 11424 })),
            Some((527, sim::Pos { x: 48864, y: 12000 })),
            Some((528, sim::Pos { x: 47520, y: 7200 })),
            Some((529, sim::Pos { x: 43872, y: 10080 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((532, sim::Pos { x: 45024, y: 12384 })),
            Some((533, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 49824, y: 11232 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 45984, y: 13344 })),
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

/// **The war each row's file carries** (item 5256), row for row with
/// [`TWENTY_EIGHTH_ROWS`]: the packages the file holds beyond its building
/// human's, as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_TWENTY_EIGHTH_OUT`, item 5256's drafts of 2026-12-15)
/// and held against each file. Four rows carry none: no round of theirs
/// levied, mustered or marched.
pub(crate) const TWENTY_EIGHTH_WARS: [Option<(usize, u64)>; 8] = [
    // row 16: marches idle on 12,020 to 13,820 and 21,020 to 23,420
    Some((67, 0x6bf535dd750bc780)),
    // row 36: marches idle on 12,020 to 13,220
    Some((81, 0x548fa496524d676a)),
    // row 56: no war; every round sent nothing
    Some((0, 0xcbf29ce484222325)),
    // row 76: no war
    Some((0, 0xcbf29ce484222325)),
    // row 96: no war
    Some((0, 0xcbf29ce484222325)),
    // row 116: one march, on 23,420
    Some((25, 0xdbdb017ae5382450)),
    // row 136: marches from 21,620
    Some((34, 0x21a7efc285b038d0)),
    // row 156: no war
    Some((0, 0xcbf29ce484222325)),
];

/// **The twenty-eighth's pins**, row for row with [`TWENTY_EIGHTH_ROWS`]:
/// `None` while a row is untaken (item 5256's declaration). Row 16 pinned
/// as found by item 5256 (run2472, whole, its 67 war packages included);
/// row 36 pinned as found by item 5273 (run2481, to 24,000, its take with
/// the original's `broken replay` report ignored; `docs/RECGAME.md` §152,
/// where run2473's takes stopped on 22,819, §135); rows 56 to 156 pinned as found by item 5256
/// (runs 2474 to 2479), all whole.
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the tenth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_EIGHTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2472: row 16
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
    // run2481: row 36
    // As found 2026-12-16 on run2481 (item 5273, `docs/RECGAME.md` §152), taken with
    // `RON_IGNORE_BROKEN_REPLAY`: the original's playback arm skipped one null slot
    // on 22,819 (who 0, o 213) where run2473's two takes stopped on its box.
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                10979, 10990, 24001, 10980, 11525, 10979, 10980, 10997, 10983, 23844, 11097, 10980,
            ],
            first: &[
                ("units", (10979, Some(3801746373), 3037665704)),
                ("builds", (10990, Some(2945905375), 339473566)),
                ("ammo", (10980, Some(2708911332), 4009997345)),
                ("deaths", (11006, Some(2648777892), 2687575205)),
                ("groups", (10979, Some(1023885039), 1664963505)),
                ("guys", (10980, Some(2132080954), 2165635902)),
                ("leaders", (10997, Some(1789093893), 2500814725)),
                ("cities", (10983, Some(3226900822), 3890583926)),
                ("items", (13683, Some(929498144), 941032488)),
                ("goods", (11033, Some(4240985033), 1469533161)),
                ("world", (10980, Some(576371508), 647937069)),
            ],
            over: None,
        },
        // Moved by item 5274 (`docs/RECGAME.md` §153): 10979 -> whole. Who=7's
        // index 6 keeps the record army 1's close leaves (stamped as army 0's
        // copy), and a listed joiner that walks is appended to it again.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2474: row 56
    Some(super::held_out::FirstScore {
        last: Some(9218),
        found: super::held_out::Score {
            states: 9219,
            agreed: [9219; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2475: row 76
    Some(super::held_out::FirstScore {
        last: Some(5539),
        found: super::held_out::Score {
            states: 5540,
            agreed: [5540; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2476: row 96
    Some(super::held_out::FirstScore {
        last: Some(3922),
        found: super::held_out::Score {
            states: 3923,
            agreed: [3923; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2477: row 116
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
    // run2478: row 136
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
    // run2479: row 156
    Some(super::held_out::FirstScore {
        last: Some(8787),
        found: super::held_out::Score {
            states: 8788,
            agreed: [8788; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-eighth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_EIGHTH_SCORES`] alone. Item 5256's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const TWENTY_EIGHTH_LINE: (usize, usize) =
    super::held_out::line_of(&TWENTY_EIGHTH_SCORES);

/// **The twenty-eighth battery** (item 5256; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 16 by
/// run) read it as they read the twenty-seven. Item 5256 mints every file;
/// row `k` is `run2472 + k`, row 36 excepted (run2481, item 5273).
pub(crate) const TWENTY_EIGHTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-eighth",
    item: 5256,
    run: 2472,
    // Row 36 is run2481, a take with `RON_IGNORE_BROKEN_REPLAY` (item 5273,
    // `docs/RECGAME.md` §152): run2473's two takes stopped on 22,819 behind
    // the original's `broken replay` box, and run2481 agrees with take 2's
    // sums on every frame to 22,818.
    runs: &[2472, 2481, 2474, 2475, 2476, 2477, 2478, 2479],
    items: &[],
    table: &HELD_OUT_TWENTY_EIGHTH,
    scores: &TWENTY_EIGHTH_SCORES,
    scores_name: "TWENTY_EIGHTH_SCORES",
    line: TWENTY_EIGHTH_LINE,
    frames: TWENTY_EIGHTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_EIGHTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_EIGHTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_EIGHTH_FRAMES}.rcx",
            TWENTY_EIGHTH.item_of(k),
            TWENTY_EIGHTH_ROWS[k]
        )
    }

    /// **The twenty-eighth declaration** (item 5256's first act, before any
    /// file): each row of [`TWENTY_EIGHTH_ROWS`] with [`TWENTY_EIGHTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_EIGHTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_EIGHTH_HUMANS`]. `RON_HELD_OUT_PRINT=28`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_eighth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "28");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_EIGHTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_EIGHTH_EIGHTS,
                TWENTY_EIGHTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_EIGHTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_EIGHTH_EXTENTS[k], TWENTY_EIGHTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_EIGHTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_EIGHTH[k];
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
                Ok(TWENTY_EIGHTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_EIGHTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_EIGHTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 16's eight are the twenty-eighth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the tenth
    /// battery's, whose rows these are at another size. Residue 16 has no
    /// ninth while `Start:` counts no row 176.
    #[test]
    fn residue_16_s_eight_are_the_twenty_eighth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 16 + 20 * j).collect();
        assert_eq!(TWENTY_EIGHTH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 176,
                "row 176 stands: a ninth of residue 16"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_EIGHTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_EIGHTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::TENTH.table[k].row,
                "the tenth battery's row {k}"
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders(
            &TWENTY_EIGHTH_HUMANS[k],
            TWENTY_EIGHTH_ROUND_LAST,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The twenty-eighth's files are minted** (item 5256): opt-in by
    /// `RON_TWENTY_EIGHTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_EIGHTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's, and the war from round
    /// [`FOUGHT_FROM`](super::super::held_fought::FOUGHT_FROM)), closing on
    /// [`TWENTY_EIGHTH_FRAMES`], never over a file. Each row's war prints
    /// as its [`TWENTY_EIGHTH_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_twenty_eighth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_EIGHTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_EIGHTH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_EIGHTH_DRAFTS and RON_TWENTY_EIGHTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_EIGHTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_EIGHTH_ROUND_LAST),
                Ok(TWENTY_EIGHTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &TWENTY_EIGHTH_HUMANS[k],
                TWENTY_EIGHTH_ROUND_LAST,
                super::super::held_fought::WAR_AT_HALF,
                super::super::held_out::Toggle::Once,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: TWENTY_EIGHTH_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_EIGHTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **A war's shape, measured on the drafts** (the pass of 2026-12-15,
    /// DECISIONS 188 §3): opt-in by `RON_WAR_MEASURE=<dir>`, the mint's
    /// drafts. Each row's file is walked once a shape, and what the file
    /// would carry is printed: the war's packages by kind, its marches and
    /// their soldiers, how many of them are sent while the computers' AI is
    /// on (the kinds' `toggled` has it off from its round to the same kind's
    /// second), and the frame our walk ends the game on. Nothing is held:
    /// it is the measure a shape is declared from, and the twenty-eighth's
    /// own files are [`WAR_AT_HALF`](super::super::held_fought::WAR_AT_HALF)'s.
    #[test]
    fn a_war_s_shape_is_measured_on_the_drafts() {
        use super::super::held_fought::{WAR_AT_HALF, WAR_FROM_START, War, fought_walk};
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let every = super::super::held_out::ROUND_EVERY;
        let toggled = super::super::held_out::KINDS
            .iter()
            .position(|k| *k == "toggled")
            .expect("the toggled kind") as i32
            + 1;
        let kinds = super::super::held_out::KINDS.len() as i32;
        let ai_on = |f: i32| f < every * toggled + 2 || f >= every * (toggled + kinds) + 2;
        let shapes = [
            WAR_AT_HALF,
            War { from: 10, levy: 1 },
            War { from: 5, levy: 1 },
            WAR_FROM_START,
            War { from: 1, levy: 3 },
        ];
        for (k, &row) in TWENTY_EIGHTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            for war in shapes {
                let w = fought_walk(
                    &loaded,
                    &rec,
                    &TWENTY_EIGHTH_HUMANS[k],
                    TWENTY_EIGHTH_ROUND_LAST,
                    war,
                    super::super::held_out::Toggle::Once,
                );
                let added = war_of(k, &w.orders);
                let (mut research, mut placed, mut levies) = (0, 0, 0);
                let mut marches: Vec<(i32, usize)> = Vec::new();
                for (f, _, cmds) in &added {
                    match cmds.as_slice() {
                        [Command::Group { objects, .. }, Command::MoveTo { .. }] => {
                            marches.push((*f, objects.len()))
                        }
                        [_, Command::QueueUp { unit, .. }]
                            if *unit == crate::script::ART_OF_WAR =>
                        {
                            research += 1
                        }
                        [_, Command::QueueUp { .. }] => levies += 1,
                        [_, Command::Build { .. }] => placed += 1,
                        other => panic!("row {row}: a war package of no kind: {other:?}"),
                    }
                }
                let live = marches.iter().filter(|&&(f, _)| ai_on(f)).count();
                eprintln!(
                    "WAR row {row} from {} levy {}: packages {} · research {research} · placed {placed} · levies {levies} · marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} · idle {} · over {:?}",
                    war.from,
                    war.levy,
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
    }

    /// **The twenty-eighth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders, its war (slot 0's, from round
    /// [`FOUGHT_FROM`](super::super::held_fought::FOUGHT_FROM), as
    /// [`TWENTY_EIGHTH_WARS`] pins it), and the closing package on
    /// [`TWENTY_EIGHTH_FRAMES`].
    #[test]
    fn the_twenty_eighth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_EIGHTH.iter().enumerate() {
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
            let war = war_of(k, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders(
                    &TWENTY_EIGHTH_HUMANS[k],
                    TWENTY_EIGHTH_ROUND_LAST
                ),
                "row {}: the building human's orders",
                held.row
            );
            let from = super::super::held_out::ROUND_EVERY * super::super::held_fought::FOUGHT_FROM;
            assert!(
                war.iter().all(|(f, p, _)| *f >= from && *p == 0),
                "row {}: the war is slot 0's, from round {}",
                held.row,
                super::super::held_fought::FOUGHT_FROM
            );
            assert_eq!(
                Some((war.len(), super::super::held_fought::war_digest(&war))),
                TWENTY_EIGHTH_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_EIGHTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 16 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_16() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[0]);
    }

    /// Single-row score pin for row 36 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_36() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[1]);
    }

    /// Single-row score pin for row 56 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_56() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[2]);
    }

    /// Single-row score pin for row 76 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_76() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[3]);
    }

    /// Single-row score pin for row 96 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_96() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[4]);
    }

    /// Single-row score pin for row 116 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_116() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[5]);
    }

    /// Single-row score pin for row 136 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_136() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[6]);
    }

    /// Single-row score pin for row 156 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_eighth_held_out_games_score_as_pinned_row_156() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_EIGHTH, &[7]);
    }

    /// **The twenty-eighth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_eighth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_EIGHTH);
    }
}
