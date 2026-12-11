//! **Parity held out, twentieth** (item 5145; DECISIONS 179 §4, 181 §6):
//! residue 10's rows, the second battery's, played again on the Huge map
//! with eight seats, four teams of two, the fifteenth's length and human:
//! the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The second battery played
//! these eight lobbies at their own size with their own seats; the
//! original has not played any of them at the Huge size with eight.
//! Declared whole, eight rows, before any file: [`TWENTIETH_ROWS`].
//! Every row's lobby holds two seats of its own but row 110's melee,
//! three, and each reaches eight with item 5100's Huge additions; every
//! row builds in this crate's map chain at 90 by 90 and gives the rule a
//! human, so none stands refused.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twentieth's rows** (item 5145): residue 10's rows of
/// `lobbies_on_disk`, every one of them (five East Indies, two Great
/// Sahara, one Great Lakes by their `MAP_STYLE`), each with
/// [`TWENTIETH_EIGHTS`] on the page.
pub(crate) const TWENTIETH_ROWS: [usize; 8] = [10, 30, 50, 70, 90, 110, 130, 150];

/// **The twentieth's additions are the eighteenth's**, as the
/// nineteenth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Row 110's lobby holds three seats and takes the
/// last five ([`TWENTIETH_OWN`]).
pub(crate) const TWENTIETH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTIETH_ROWS`]: two, but row 110's melee three, which takes the
/// additions after the first ([`Fours::events`]), as the seventeenth's row
/// 109 did (item 5094): eight seats either way.
const TWENTIETH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 3, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTIETH_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTIETH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twentieth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTIETH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twentieth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTIETH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twentieth's rows, as declared** (item 5145, before any file):
/// each row of [`TWENTIETH_ROWS`] with [`TWENTIETH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=20`. Each is played to
/// [`TWENTIETH_FRAMES`] with its human of [`TWENTIETH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2347`
/// plus its place.
pub(crate) const HELD_OUT_TWENTIETH: [HeldOut; 8] = [
    HeldOut {
        row: 10,
        capture: "gamelog-run1016-lakota-peace-cover.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 10; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x3f46b93d5628fcdb,
    },
    HeldOut {
        row: 30,
        capture: "gamelog-run1152-eastindies-japanese-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x28796b008eed0b58,
    },
    HeldOut {
        row: 50,
        capture: "gamelog-run1253-greatsahara-egyptian-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x65c3dc5f0c50dd67,
    },
    HeldOut {
        row: 70,
        capture: "gamelog-run1328-greatlakes-japanese-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe0da7cfba06182ba,
    },
    HeldOut {
        row: 90,
        capture: "gamelog-run139-eastindies-makelist.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x857c845767549956,
    },
    HeldOut {
        row: 110,
        capture: "gamelog-run1482-eastindies-information-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x65a2ab25b977ee9d,
    },
    HeldOut {
        row: 130,
        capture: "gamelog-run651-eastindies-persian-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0455ad0ef4753780,
    },
    HeldOut {
        row: 150,
        capture: "gamelog-run977-greatsahara-french-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xfad6aecac293a34f,
    },
];

/// **The twentieth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTIETH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTIETH_ROUND_LAST`].
pub(crate) const TWENTIETH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 22776, y: 63384 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 20640, y: 62112 },
                },
                square: [
                    sim::Pos { x: 22776, y: 60984 },
                    sim::Pos { x: 20376, y: 60984 },
                    sim::Pos { x: 20376, y: 63384 },
                    sim::Pos { x: 22776, y: 63384 },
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
            Some((417, sim::Pos { x: 22176, y: 61344 })),
            Some((418, sim::Pos { x: 20832, y: 60768 })),
            Some((419, sim::Pos { x: 21792, y: 60384 })),
            Some((420, sim::Pos { x: 21600, y: 63456 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 23520, y: 62688 })),
            Some((425, sim::Pos { x: 19488, y: 62304 })),
            Some((426, sim::Pos { x: 21600, y: 64416 })),
            Some((427, sim::Pos { x: 19680, y: 63264 })),
            Some((429, sim::Pos { x: 23136, y: 60768 })),
            Some((431, sim::Pos { x: 24096, y: 61728 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 60576 })),
            Some((437, sim::Pos { x: 20640, y: 64800 })),
            Some((437, sim::Pos { x: 19680, y: 64224 })),
            Some((438, sim::Pos { x: 24480, y: 62688 })),
            Some((442, sim::Pos { x: 23136, y: 63648 })),
            Some((446, sim::Pos { x: 24096, y: 60768 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 18720, y: 61344 })),
            Some((525, sim::Pos { x: 24096, y: 63648 })),
            Some((526, sim::Pos { x: 18528, y: 62304 })),
            Some((527, sim::Pos { x: 18720, y: 63264 })),
            Some((534, sim::Pos { x: 18720, y: 64224 })),
            Some((534, sim::Pos { x: 25056, y: 61728 })),
            Some((534, sim::Pos { x: 25056, y: 60768 })),
            Some((534, sim::Pos { x: 25440, y: 62688 })),
            Some((534, sim::Pos { x: 17760, y: 63264 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 17568, y: 62304 })),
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
                    scout_to: sim::Pos { x: 25848, y: 62616 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25848, y: 60216 },
                    sim::Pos { x: 23448, y: 60216 },
                    sim::Pos { x: 23448, y: 62616 },
                    sim::Pos { x: 25848, y: 62616 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20832, y: 61536 })),
            Some((419, sim::Pos { x: 21216, y: 60576 })),
            Some((420, sim::Pos { x: 20256, y: 63072 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23136, y: 61344 })),
            Some((423, sim::Pos { x: 23328, y: 63264 })),
            Some((424, sim::Pos { x: 22176, y: 60384 })),
            Some((425, sim::Pos { x: 19872, y: 61152 })),
            Some((426, sim::Pos { x: 23712, y: 62304 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21984, y: 63456 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 21984, y: 64416 })),
            Some((438, sim::Pos { x: 19296, y: 63072 })),
            Some((523, sim::Pos { x: 19872, y: 64032 })),
            Some((526, sim::Pos { x: 24096, y: 61344 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((528, sim::Pos { x: 18720, y: 62112 })),
            Some((526, sim::Pos { x: 24672, y: 62304 })),
            Some((447, sim::Pos { x: 18912, y: 61152 })),
            Some((523, sim::Pos { x: 21024, y: 64800 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((417, sim::Pos { x: 20064, y: 64992 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((418, sim::Pos { x: 18912, y: 60192 })),
            Some((418, sim::Pos { x: 17952, y: 61152 })),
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
                    scout_to: sim::Pos { x: 46392, y: 11160 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 45984, y: 10656 },
                },
                square: [
                    sim::Pos { x: 46392, y: 13560 },
                    sim::Pos { x: 48792, y: 13560 },
                    sim::Pos { x: 48792, y: 11160 },
                    sim::Pos { x: 46392, y: 11160 },
                ],
            },
            crew: &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 46176, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47712, y: 8928 })),
            Some((423, sim::Pos { x: 48288, y: 11040 })),
            Some((424, sim::Pos { x: 45024, y: 10080 })),
            Some((425, sim::Pos { x: 48672, y: 9120 })),
            Some((437, sim::Pos { x: 45216, y: 9120 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 47136, y: 7968 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((438, sim::Pos { x: 48288, y: 12000 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48096, y: 7968 })),
            Some((527, sim::Pos { x: 45984, y: 12384 })),
            Some((528, sim::Pos { x: 49248, y: 11424 })),
            Some((529, sim::Pos { x: 44256, y: 9120 })),
            Some((530, sim::Pos { x: 44064, y: 10080 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 45024, y: 12000 })),
            Some((530, sim::Pos { x: 46944, y: 7008 })),
            Some((529, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 47904, y: 12960 })),
            Some((534, sim::Pos { x: 47904, y: 7008 })),
            Some((414, sim::Pos { x: 51552, y: 11424 })),
            Some((415, sim::Pos { x: 45600, y: 14688 })),
            Some((417, sim::Pos { x: 49248, y: 12384 })),
            Some((418, sim::Pos { x: 45984, y: 6816 })),
            Some((419, sim::Pos { x: 44064, y: 8160 })),
            Some((427, sim::Pos { x: 50208, y: 11040 })),
            Some((427, sim::Pos { x: 45984, y: 13344 })),
            Some((427, sim::Pos { x: 45024, y: 12960 })),
            Some((427, sim::Pos { x: 49056, y: 7200 })),
            Some((427, sim::Pos { x: 50016, y: 8160 })),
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
                    builder: 11,
                    farm_at: sim::Pos { x: 50016, y: 2784 },
                },
                square: [
                    sim::Pos { x: 47160, y: 5880 },
                    sim::Pos { x: 49560, y: 5880 },
                    sim::Pos { x: 49560, y: 3480 },
                    sim::Pos { x: 47160, y: 3480 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((417, sim::Pos { x: 51168, y: 1440 })),
            Some((418, sim::Pos { x: 49632, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 49056, y: 2976 })),
            Some((423, sim::Pos { x: 50976, y: 2976 })),
            Some((424, sim::Pos { x: 51360, y: 480 })),
            Some((425, sim::Pos { x: 51936, y: 2592 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((437, sim::Pos { x: 50208, y: 3936 })),
            Some((437, sim::Pos { x: 48096, y: 2976 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((438, sim::Pos { x: 48864, y: 3936 })),
            Some((521, sim::Pos { x: 48480, y: 1632 })),
            Some((526, sim::Pos { x: 51168, y: 3936 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((417, sim::Pos { x: 52320, y: 480 })),
            Some((417, sim::Pos { x: 47136, y: 2784 })),
            Some((417, sim::Pos { x: 47904, y: 3936 })),
            Some((417, sim::Pos { x: 46560, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 51744, y: 4896 })),
            Some((419, sim::Pos { x: 53088, y: 4320 })),
            Some((427, sim::Pos { x: 46944, y: 3744 })),
            Some((427, sim::Pos { x: 46176, y: 2592 })),
            Some((427, sim::Pos { x: 49632, y: 5856 })),
            Some((427, sim::Pos { x: 45792, y: 672 })),
            Some((427, sim::Pos { x: 50976, y: 5856 })),
            Some((428, sim::Pos { x: 45600, y: 1632 })),
            Some((430, sim::Pos { x: 54432, y: 1248 })),
            Some((440, sim::Pos { x: 52128, y: 1632 })),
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
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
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
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21216, y: 60768 })),
            Some((419, sim::Pos { x: 22176, y: 60192 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 20640, y: 63648 })),
            Some((423, sim::Pos { x: 19488, y: 62304 })),
            Some((424, sim::Pos { x: 21600, y: 64416 })),
            Some((425, sim::Pos { x: 23712, y: 62688 })),
            Some((426, sim::Pos { x: 23136, y: 60768 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19872, y: 61152 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((437, sim::Pos { x: 20640, y: 64608 })),
            Some((438, sim::Pos { x: 24096, y: 61728 })),
            Some((525, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 19680, y: 64224 })),
            Some((527, sim::Pos { x: 18912, y: 61344 })),
            Some((528, sim::Pos { x: 18528, y: 62304 })),
            Some((527, sim::Pos { x: 24096, y: 60768 })),
            Some((447, sim::Pos { x: 18720, y: 63264 })),
            Some((520, sim::Pos { x: 24672, y: 62688 })),
            Some((525, sim::Pos { x: 19872, y: 60192 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 17760, y: 63264 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17568, y: 62304 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 18912, y: 60384 })),
            Some((418, sim::Pos { x: 21792, y: 59232 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((418, sim::Pos { x: 22368, y: 58272 })),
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
            Some((427, sim::Pos { x: 22560, y: 60384 })),
            Some((429, sim::Pos { x: 23520, y: 60768 })),
            Some((431, sim::Pos { x: 19680, y: 63840 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 24096, y: 61728 })),
            Some((437, sim::Pos { x: 20640, y: 64800 })),
            Some((437, sim::Pos { x: 19680, y: 60384 })),
            Some((438, sim::Pos { x: 18912, y: 61920 })),
            Some((442, sim::Pos { x: 23136, y: 63648 })),
            Some((446, sim::Pos { x: 24480, y: 62688 })),
            Some((447, sim::Pos { x: 18720, y: 62880 })),
            Some((520, sim::Pos { x: 21984, y: 59424 })),
            Some((525, sim::Pos { x: 24096, y: 63648 })),
            Some((534, sim::Pos { x: 24480, y: 60768 })),
            Some((534, sim::Pos { x: 18720, y: 63840 })),
            Some((534, sim::Pos { x: 25056, y: 61728 })),
            Some((534, sim::Pos { x: 17760, y: 62304 })),
            Some((534, sim::Pos { x: 25440, y: 62688 })),
            Some((534, sim::Pos { x: 17760, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60768 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 18720, y: 60960 })),
            Some((418, sim::Pos { x: 18720, y: 60000 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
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
                    scout_to: sim::Pos { x: 46392, y: 9624 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 45984, y: 10656 },
                },
                square: [
                    sim::Pos { x: 46392, y: 12024 },
                    sim::Pos { x: 48792, y: 12024 },
                    sim::Pos { x: 48792, y: 9624 },
                    sim::Pos { x: 46392, y: 9624 },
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
            Some((425, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 45984, y: 9120 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((438, sim::Pos { x: 48672, y: 8544 })),
            Some((522, sim::Pos { x: 47904, y: 12192 })),
            Some((526, sim::Pos { x: 45984, y: 12576 })),
            Some((527, sim::Pos { x: 47328, y: 7392 })),
            Some((528, sim::Pos { x: 45024, y: 12000 })),
            Some((529, sim::Pos { x: 44064, y: 10080 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((532, sim::Pos { x: 48864, y: 12384 })),
            Some((533, sim::Pos { x: 48288, y: 7392 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((534, sim::Pos { x: 45024, y: 12960 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((534, sim::Pos { x: 49248, y: 7392 })),
            Some((534, sim::Pos { x: 45984, y: 13536 })),
            Some((534, sim::Pos { x: 47136, y: 6432 })),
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

/// **The twentieth's pins**, row for row with [`TWENTIETH_ROWS`]: `None`
/// while a row is untaken (item 5145's declaration). The `// runNNNN: row R`
/// line over each entry is what `repin_held.py` keys on, by its run
/// (`REPLAYED`): the second battery's table holds the same row numbers.
pub(crate) const TWENTIETH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2347: row 10
    Some(super::held_out::FirstScore {
        last: Some(10026),
        found: super::held_out::Score {
            states: 10027,
            agreed: [
                3535, 3544, 10027, 4503, 4523, 3583, 3536, 3581, 3658, 7727, 3740, 3537,
            ],
            first: &[
                ("units", (3535, Some(368277522), 1515885612)),
                ("builds", (3541, Some(962083485), 3681106981)),
                ("ammo", (4503, Some(2456857466), 5486633)),
                ("deaths", (4523, Some(2117340933), 1)),
                ("groups", (3583, Some(790298024), 3703307743)),
                ("guys", (3536, Some(1136608268), 167986886)),
                ("leaders", (3548, Some(1536152835), 3338327427)),
                ("cities", (3658, Some(4007466052), 2387023169)),
                ("items", (4237, Some(4009822679), 3963685303)),
                ("goods", (3740, Some(2898876479), 2443270203)),
                ("world", (3537, Some(3290918958), 3506466414)),
            ],
            over: None,
        },
        // Item 5180 (`docs/RECGAME.md` §64): a transport carrying citizens
        // swarms a land site as its passenger; units 3,535 -> 3,994.
        // Item 5185 (§68): a soldier boat whose army has no live target
        // sails to its region's first cell; units 3,994 -> 7,233, the
        // first parting 3994 -> 7233 (units, builds, ammo, guys, leaders,
        // world); items whole (5,691 -> 10,027), goods 4,059 -> 9,630.
        moved: Some(super::held_out::Score {
            states: 10027,
            agreed: [
                7233, 7233, 10027, 7233, 7239, 7234, 7233, 7233, 7246, 10027, 9630, 7233,
            ],
            first: &[
                ("units", (7233, Some(1922632438), 1405754625)),
                ("builds", (7233, Some(1018620341), 2295653801)),
                ("ammo", (7233, Some(1922753301), 1787290599)),
                ("deaths", (7239, Some(3362345476), 4069085702)),
                ("groups", (7234, Some(629653230), 1127202721)),
                ("guys", (7233, Some(1681310972), 3389261344)),
                ("leaders", (7233, Some(3402328566), 2207148631)),
                ("cities", (7246, Some(1786731380), 1853710146)),
                ("goods", (9536, Some(4070664953), 547908349)),
                ("world", (7233, Some(785651303), 531129369)),
            ],
            over: None,
        }),
    }),
    // run2348: row 30
    Some(super::held_out::FirstScore {
        last: Some(13714),
        found: super::held_out::Score {
            states: 13715,
            agreed: [
                4958, 4958, 13715, 5026, 5042, 5033, 4958, 4960, 5046, 6070, 5134, 4958,
            ],
            first: &[
                ("units", (4958, Some(2403961864), 1555795259)),
                ("builds", (4958, Some(712219675), 51486094)),
                ("ammo", (5026, Some(1672644154), 1425835598)),
                ("deaths", (5042, Some(8166569), 2867236908)),
                ("groups", (5028, Some(870800944), 3694092599)),
                ("guys", (4958, Some(840839842), 2160733855)),
                ("leaders", (4960, Some(4155089497), 2990908036)),
                ("cities", (5046, Some(2088628325), 3549491087)),
                ("items", (6070, Some(4073917886), 4258467390)),
                ("goods", (5134, Some(3328522289), 339228593)),
                ("world", (4958, Some(2937229551), 840076953)),
            ],
            over: None,
        },
        // Item 5184 (`docs/RECGAME.md` §66): 4958 -> 6286. An attacked
        // city's nine-cell walk reads the cell's object chain, a body on it
        // included: who 2's Air Defense Gun `2/2049` stands at (14400,
        // 46464) on both sides, refused at (10, 53) for who 4's dead `4/29`.
        moved: Some(super::held_out::Score {
            states: 13715,
            agreed: [
                6686, 6686, 13715, 6686, 6704, 6689, 6686, 6376, 6376, 7236, 7075, 6286,
            ],
            first: &[
                ("units", (6686, Some(2853204165), 1833788936)),
                ("builds", (6686, Some(3652920766), 2712731101)),
                ("ammo", (6686, Some(2556104988), 4049342350)),
                ("deaths", (6704, Some(3653654058), 3708311086)),
                ("groups", (6687, Some(3458406063), 714938010)),
                ("guys", (6686, Some(3583402020), 1353670364)),
                ("leaders", (6376, Some(255479553), 4071575295)),
                ("cities", (6376, Some(286726002), 3895596911)),
                ("items", (7236, Some(1165952196), 1)),
                ("goods", (7000, Some(884885264), 262031112)),
                ("world", (6286, Some(1366358990), 61602720)),
            ],
            over: None,
        }),
    }),
    // run2349: row 50
    Some(super::held_out::FirstScore {
        last: Some(5415),
        found: super::held_out::Score {
            states: 5416,
            agreed: [
                5416, 5416, 5416, 5416, 5416, 5416, 5416, 5416, 5416, 5416, 5416, 5416,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2350: row 70
    Some(super::held_out::FirstScore {
        last: Some(8564),
        found: super::held_out::Score {
            states: 8565,
            agreed: [
                8565, 8565, 8565, 8565, 8565, 8565, 8565, 8565, 8565, 8565, 8565, 8565,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2351: row 90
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
    // run2352: row 110
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                7836, 7836, 24001, 19331, 17585, 7866, 7836, 5080, 7836, 22235, 8414, 7836,
            ],
            first: &[
                ("units", (7836, Some(3877734040), 2770422919)),
                ("builds", (7836, Some(3600061542), 3774115746)),
                ("ammo", (7836, Some(2365721395), 3483440216)),
                ("deaths", (7845, Some(2890542275), 2916756677)),
                ("groups", (7860, Some(2633716017), 494620976)),
                ("guys", (7836, Some(1944857586), 2666736645)),
                ("leaders", (5080, Some(4230963841), 1881760472)),
                ("cities", (7836, Some(4063731859), 4072841366)),
                ("items", (10443, Some(814154704), 837223392)),
                ("goods", (8414, Some(4005186298), 1955285674)),
                ("world", (7836, Some(125827013), 115734208)),
            ],
            over: None,
        },
        // Re-scored at the drain of 2026-12-10 on the merged tree: leaders
        // 5,080 -> 24,001, every line 24,001 of 24,001. The rule is item
        // 5168's, a wonder ramped by every wonder (`Sim::wonder_ramp_count`,
        // read off the eighteenth's row 132): the pass of 2026-12-10,
        // second, scored the row at six trunk commits (DECISIONS 182 §3).
        // Item 5145 pinned on `cb98fe16d`, where it parts on 5080; with item
        // 5140 merged it still does; with 5168 merged it is whole. The drain
        // had named item 5171's region order: the tip with that rule
        // reverted scores whole too.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2353: row 130
    Some(super::held_out::FirstScore {
        last: Some(5787),
        found: super::held_out::Score {
            states: 5788,
            agreed: [
                759, 561, 5788, 1237, 1380, 849, 760, 524, 786, 1372, 898, 761,
            ],
            first: &[
                ("units", (759, Some(848539901), 4203006615)),
                ("builds", (561, Some(1657747521), 4151127763)),
                ("ammo", (1085, Some(3921349652), 3855485949)),
                ("deaths", (1308, Some(2321943890), 1)),
                ("groups", (849, Some(3539689799), 2254332228)),
                ("guys", (760, Some(1263300134), 1814982683)),
                ("leaders", (524, Some(210529183), 2380164003)),
                ("cities", (786, Some(2281597914), 2881907680)),
                ("items", (1372, Some(2222464416), 2268601776)),
                ("goods", (898, Some(3517911300), 4013887752)),
                ("world", (761, Some(494930330), 866781426)),
            ],
            over: Some(5188),
        },
        // Item 5179 (`docs/RECGAME.md` §65): `check_upgrade`'s nested
        // step counted twice, who=2's `pop` 6 → 8 on 524; the first
        // parting 524 → 2549, world.
        moved: Some(super::held_out::Score {
            states: 5788,
            agreed: [
                3532, 3544, 5788, 3533, 3559, 3549, 3533, 3534, 3586, 5120, 3636, 2549,
            ],
            first: &[
                ("units", (3532, Some(4038178896), 2052967013)),
                ("builds", (3540, Some(3306797591), 70629918)),
                ("ammo", (3533, Some(1427252497), 1418273750)),
                ("deaths", (3559, Some(1278172961), 3434507454)),
                ("groups", (3544, Some(3140858795), 1636873147)),
                ("guys", (3533, Some(102863187), 1875743143)),
                ("leaders", (3534, Some(343857825), 1005509357)),
                ("cities", (3556, Some(1656883190), 517146603)),
                ("items", (4304, Some(3898215801), 3932818817)),
                ("goods", (3636, Some(3614787575), 1808549892)),
                ("world", (2549, Some(3536962260), 3185827440)),
            ],
            over: Some(5670),
        }),
    }),
    // run2354: row 150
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

/// **The twentieth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTIETH_SCORES`] alone. Item 5145's declaration:
/// (0, 0); item 5145, all eight taken and pinned as found: (0, 0) -> (4,
/// 8), rows 50, 70, 90 and 150 whole. The drain of 2026-12-10: (4, 8) ->
/// (5, 8), row 110 whole on item 5168's rule (bisected, DECISIONS 182 §3).
pub(crate) const TWENTIETH_LINE: (usize, usize) = (5, 8);

/// **The twentieth battery** (item 5145; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 10 by
/// run) read it as they read the nineteen. Item 5145 mints every file; row
/// `k` is `run2347 + k`.
pub(crate) const TWENTIETH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twentieth",
    item: 5145,
    run: 2347,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTIETH,
    scores: &TWENTIETH_SCORES,
    scores_name: "TWENTIETH_SCORES",
    line: TWENTIETH_LINE,
    frames: TWENTIETH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTIETH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTIETH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTIETH_FRAMES}.rcx",
            TWENTIETH.item_of(k),
            TWENTIETH_ROWS[k]
        )
    }

    /// **The twentieth declaration** (item 5145's first act, before any
    /// file): each row of [`TWENTIETH_ROWS`] with [`TWENTIETH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTIETH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTIETH_HUMANS`]. `RON_HELD_OUT_PRINT=20`
    /// prints both tables as Rust.
    #[test]
    fn the_twentieth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "20");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTIETH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTIETH_EIGHTS,
                TWENTIETH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTIETH_EIGHTS.teams.to_vec(),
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
                (TWENTIETH_EXTENTS[k], TWENTIETH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTIETH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTIETH[k];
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
                Ok(TWENTIETH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTIETH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTIETH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 10's eight are the twentieth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the second
    /// battery's, whose rows these are at another size. Residue 10 has no
    /// ninth while `Start:` counts no row 170.
    #[test]
    fn residue_10_s_eight_are_the_twentieth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 10 + 20 * j).collect();
        assert_eq!(TWENTIETH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 170,
                "row 170 stands: a ninth of residue 10"
            )
        };
        for (k, h) in HELD_OUT_TWENTIETH.iter().enumerate() {
            assert_eq!(h.row, TWENTIETH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::SECOND.table[k].row,
                "the second battery's row {k}"
            );
        }
    }

    /// **The twentieth's files are minted** (item 5145): opt-in by
    /// `RON_TWENTIETH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`, row 110's three-seat melee without `--seat 20`), and `RON_TWENTIETH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTIETH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twentieth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTIETH_DRAFTS"),
            std::env::var_os("RON_TWENTIETH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTIETH_DRAFTS and RON_TWENTIETH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTIETH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTIETH_ROUND_LAST),
                Ok(TWENTIETH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders =
                super::super::held_out::building_orders(&TWENTIETH_HUMANS[k], TWENTIETH_ROUND_LAST);
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTIETH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twentieth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTIETH_FRAMES`].
    #[test]
    fn the_twentieth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTIETH.iter().enumerate() {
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
                super::super::held_out::building_orders(&TWENTIETH_HUMANS[k], TWENTIETH_ROUND_LAST),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTIETH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twentieth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// Four tests of two rows from the declaration, as the twentieth's
    /// rows 0 and 20 walked 48,002 states in one (item 5145): two games of
    /// 24,001 states stay under the isolated runner's 1800 s.
    #[test]
    fn the_twentieth_held_out_games_score_as_pinned_rows_10_and_30() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTIETH, &[0, 1]);
    }

    /// The second of [`the_twentieth_held_out_games_score_as_pinned_rows_10_and_30`]:
    /// rows 50 and 70.
    #[test]
    fn the_twentieth_held_out_games_score_as_pinned_rows_50_and_70() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTIETH, &[2, 3]);
    }

    /// The third of [`the_twentieth_held_out_games_score_as_pinned_rows_10_and_30`]:
    /// rows 90 and 110.
    #[test]
    fn the_twentieth_held_out_games_score_as_pinned_rows_90_and_110() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTIETH, &[4, 5]);
    }

    /// The last of [`the_twentieth_held_out_games_score_as_pinned_rows_10_and_30`]:
    /// rows 130 and 150.
    #[test]
    fn the_twentieth_held_out_games_score_as_pinned_rows_130_and_150() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTIETH, &[6, 7]);
    }

    /// **The twentieth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twentieth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTIETH);
    }

    /// PROBE 5187: row 10 walked to `RON_PROBE_5187` (the last frame); from
    /// 7229 on, every building's queue (`RON_DEBUG_BUILDS`'s line) and who
    /// 7's units of `TypeIndex` 0x163.
    #[test]
    fn probe_5187() {
        let Ok(end) = std::env::var("RON_PROBE_5187") else { return };
        let end: i64 = end.parse().unwrap();
        let Some(inst) = crate::testenv::install() else { return };
        let (Some(rcx), _) = paths(0) else { return };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 10's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let from: i64 = std::env::var("RON_PROBE_5187_FROM").map_or(7229, |v| v.parse().unwrap());
        while built.sim.frame <= end {
            let f = built.sim.frame;
            if f >= from {
                let tt = &built.sim.tables.tech_tree;
                let ai = tt.types.iter().position(|d| d.name == "Artificial Intelligence");
                let held: Vec<bool> = (0..built.sim.tech.len())
                    .map(|w| ai.is_some_and(|a| tt.has_tech(&built.sim.tables.setup, &built.sim.tech[w], a)))
                    .collect();
                eprintln!("  f{f} AI {ai:?} held {held:?}");
                if f < 7229 {
                    stream.apply(f as i32, &mut built);
                    built.sim.command().tick();
                    continue;
                }
                crate::diff::harness::debug_builds(&built, f);
                for (h, u) in built.sim.units.iter().enumerate() {
                    if u.type_index == 0x163 {
                        eprintln!(
                            "  f{f} HERO {}/{} slot{h} ({},{}) alive{} on_map{}",
                            u.owner, u.index, u.pos.x, u.pos.y, u.alive(), u.on_map
                        );
                    }
                }
            }
            stream.apply(f as i32, &mut built);
            built.sim.command().tick();
        }
    }
}
