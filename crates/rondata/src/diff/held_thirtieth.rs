//! **Parity held out, thirtieth** (item 5288; DECISIONS 166 §4, 172 §2,
//! 179 §4, 182 §3, 184 §6, 188 §3 to §5, 189 §1): residue 11's rows, the
//! twelfth battery's, played again on the Huge map with eight seats, four
//! teams of two, to 24,000: the twenty-ninth's recipe (`docs/RECGAME.md`
//! §151), the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). **Its human fights from round 1**
//! ([`WAR_FROM_START`](super::held_fought::WAR_FROM_START), one soldier a
//! package), and **its `toggled` kind sends the `ai off` toggle twice**, on
//! `600 r + 2` and again on `600 r + 4`
//! ([`Toggle::Pair`](super::held_out::Toggle::Pair)), so the computers are
//! off for four frames of the game rather than 11,400. The twelfth battery
//! played these eight lobbies on the small map; the original has not played
//! any of them at the Huge size with eight.
//!
//! Every row's human builds, trains and researches by
//! [`building_rule`](super::held_out::building_rule) ([`THIRTIETH_HUMANS`],
//! read off the start) and, from round 1, musters, levies and attack-moves
//! by [`fought_orders`](super::held_fought::fought_orders), computed from
//! our walk of the row's own draft, so a file's war is its row's and is
//! minted from its draft (`docs/RECGAME.md` §145, §151, §157). Declared whole,
//! eight rows, before any file: [`THIRTIETH_ROWS`].

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The thirtieth's rows** (item 5288): residue 11's rows of
/// `lobbies_on_disk`, the rule's eight, each with
/// [`THIRTIETH_EIGHTS`] on the page.
pub(crate) const THIRTIETH_ROWS: [usize; 8] = [11, 31, 51, 71, 91, 111, 131, 151];

/// **The thirtieth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const THIRTIETH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`THIRTIETH_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats.
const THIRTIETH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`THIRTIETH_ROWS`]: the Huge `mapsizes` row, 90 by 90, and a New
/// World (`MAP_STYLE` 16) at eleven tenths of it (`docs/START.md` §2, step
/// 1).
const THIRTIETH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirtieth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const THIRTIETH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirtieth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTIETH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirtieth's rows, as declared** (item 5288, before any file):
/// each row of [`THIRTIETH_ROWS`] with [`THIRTIETH_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=30`. Each is played to
/// [`THIRTIETH_FRAMES`] by its fighting human as `run2493` plus its
/// place.
pub(crate) const HELD_OUT_THIRTIETH: [HeldOut; 8] = [
    HeldOut {
        row: 11,
        capture: "gamelog-run1025-chapter64-stance-cover1-clickfree.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x08a5d91482be6a8a,
    },
    HeldOut {
        row: 31,
        capture: "gamelog-run1154-greatsahara-chinese-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0e4e42325f63acf4,
    },
    HeldOut {
        row: 51,
        capture: "gamelog-run1255-eastindies-aztec-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x28318de0b18dbe52,
    },
    HeldOut {
        row: 71,
        capture: "gamelog-run1330-greatlakes-korean-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x41927c380bf80830,
    },
    HeldOut {
        row: 91,
        capture: "gamelog-run1392-greatlakes-french-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xd5d1eadec8b4944c,
    },
    HeldOut {
        row: 111,
        capture: "gamelog-run1488-greatlakes-spanish-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x913bc031401f6af6,
    },
    HeldOut {
        row: 131,
        capture: "gamelog-run675-greatsahara-persian-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe17a107671381906,
    },
    HeldOut {
        row: 151,
        capture: "gamelog-run979-greatlakes-persian-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf07686b140b0b895,
    },
];

/// **The thirtieth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTIETH`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`THIRTIETH_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`THIRTIETH_WARS`].
pub(crate) const THIRTIETH_HUMANS: [Builds; 8] = [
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
                    scout_to: sim::Pos { x: 45624, y: 11928 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 9888 },
                },
                square: [
                    sim::Pos { x: 45624, y: 14328 },
                    sim::Pos { x: 48024, y: 14328 },
                    sim::Pos { x: 48024, y: 11928 },
                    sim::Pos { x: 45624, y: 11928 },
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
            Some((416, sim::Pos { x: 50208, y: 13344 })),
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 47904, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47712, y: 11232 })),
            Some((421, sim::Pos { x: 43488, y: 12000 })),
            Some((423, sim::Pos { x: 45792, y: 11424 })),
            Some((423, sim::Pos { x: 45024, y: 10080 })),
            Some((424, sim::Pos { x: 48672, y: 11040 })),
            Some((425, sim::Pos { x: 46944, y: 12192 })),
            Some((426, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 48864, y: 9120 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((437, sim::Pos { x: 44832, y: 11040 })),
            Some((437, sim::Pos { x: 47904, y: 12192 })),
            Some((438, sim::Pos { x: 45984, y: 12384 })),
            Some((523, sim::Pos { x: 45984, y: 8928 })),
            Some((526, sim::Pos { x: 48864, y: 12000 })),
            Some((527, sim::Pos { x: 49056, y: 8160 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((526, sim::Pos { x: 46944, y: 7008 })),
            Some((447, sim::Pos { x: 44832, y: 12000 })),
            Some((523, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 46944, y: 13152 })),
            Some((527, sim::Pos { x: 47904, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((533, sim::Pos { x: 49824, y: 11232 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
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
                    scout_to: sim::Pos { x: 25080, y: 61080 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25080, y: 58680 },
                    sim::Pos { x: 22680, y: 58680 },
                    sim::Pos { x: 22680, y: 61080 },
                    sim::Pos { x: 25080, y: 61080 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 21216, y: 60768 })),
            Some((437, sim::Pos { x: 23136, y: 61344 })),
            Some((437, sim::Pos { x: 19680, y: 62304 })),
            Some((437, sim::Pos { x: 19872, y: 61344 })),
            Some((521, sim::Pos { x: 20832, y: 62688 })),
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22176, y: 60384 })),
            Some((418, sim::Pos { x: 19872, y: 60384 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 23328, y: 63264 })),
            Some((521, sim::Pos { x: 21984, y: 63264 })),
            Some((526, sim::Pos { x: 23712, y: 62304 })),
            Some((527, sim::Pos { x: 19488, y: 63264 })),
            Some((528, sim::Pos { x: 24096, y: 61344 })),
            Some((417, sim::Pos { x: 20448, y: 64224 })),
            Some((417, sim::Pos { x: 21600, y: 64608 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((419, sim::Pos { x: 18912, y: 60768 })),
            Some((420, sim::Pos { x: 23136, y: 60384 })),
            Some((423, sim::Pos { x: 24288, y: 63264 })),
            Some((419, sim::Pos { x: 18720, y: 59808 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((419, sim::Pos { x: 22368, y: 58080 })),
            Some((420, sim::Pos { x: 19488, y: 64224 })),
            Some((423, sim::Pos { x: 18720, y: 62304 })),
            Some((424, sim::Pos { x: 24672, y: 62304 })),
            Some((425, sim::Pos { x: 24096, y: 60384 })),
            Some((427, sim::Pos { x: 18528, y: 63264 })),
            Some((428, sim::Pos { x: 22560, y: 65376 })),
            Some((430, sim::Pos { x: 25056, y: 61344 })),
            Some((432, sim::Pos { x: 20064, y: 65568 })),
            Some((439, sim::Pos { x: 18528, y: 64224 })),
            Some((439, sim::Pos { x: 24672, y: 64224 })),
            Some((439, sim::Pos { x: 23520, y: 65376 })),
            Some((439, sim::Pos { x: 17952, y: 61344 })),
            Some((439, sim::Pos { x: 25248, y: 63264 })),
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
                    scout_to: sim::Pos { x: 48696, y: 2712 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 49056, y: 2208 },
                },
                square: [
                    sim::Pos { x: 48696, y: 5112 },
                    sim::Pos { x: 51096, y: 5112 },
                    sim::Pos { x: 51096, y: 2712 },
                    sim::Pos { x: 48696, y: 2712 },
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
            Some((417, sim::Pos { x: 50016, y: 2784 })),
            Some((418, sim::Pos { x: 49056, y: 864 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50976, y: 2976 })),
            Some((423, sim::Pos { x: 49056, y: 3168 })),
            Some((424, sim::Pos { x: 48096, y: 1824 })),
            Some((425, sim::Pos { x: 51936, y: 2592 })),
            Some((437, sim::Pos { x: 50592, y: 480 })),
            Some((437, sim::Pos { x: 51552, y: 480 })),
            Some((437, sim::Pos { x: 48096, y: 480 })),
            Some((437, sim::Pos { x: 48096, y: 2784 })),
            Some((438, sim::Pos { x: 50208, y: 3936 })),
            Some((521, sim::Pos { x: 51168, y: 3936 })),
            Some((527, sim::Pos { x: 48672, y: 4128 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 47136, y: 480 })),
            Some((417, sim::Pos { x: 47136, y: 2784 })),
            Some((417, sim::Pos { x: 47712, y: 3744 })),
            Some((417, sim::Pos { x: 46560, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50784, y: 4896 })),
            Some((418, sim::Pos { x: 49056, y: 5088 })),
            Some((418, sim::Pos { x: 51744, y: 4896 })),
            Some((419, sim::Pos { x: 53088, y: 4320 })),
            Some((427, sim::Pos { x: 46752, y: 3744 })),
            Some((427, sim::Pos { x: 46176, y: 672 })),
            Some((427, sim::Pos { x: 46176, y: 2592 })),
            Some((427, sim::Pos { x: 50976, y: 5856 })),
            Some((427, sim::Pos { x: 45600, y: 1632 })),
            Some((428, sim::Pos { x: 54432, y: 1248 })),
            Some((430, sim::Pos { x: 49632, y: 6048 })),
            Some((440, sim::Pos { x: 53472, y: 288 })),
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
                    scout_to: sim::Pos { x: 48696, y: 3480 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 5880 },
                    sim::Pos { x: 51096, y: 5880 },
                    sim::Pos { x: 51096, y: 3480 },
                    sim::Pos { x: 48696, y: 3480 },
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
            Some((417, sim::Pos { x: 50016, y: 2784 })),
            Some((418, sim::Pos { x: 49248, y: 1632 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 48864, y: 672 })),
            Some((423, sim::Pos { x: 50976, y: 2784 })),
            Some((424, sim::Pos { x: 49056, y: 2976 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 51552, y: 480 })),
            Some((437, sim::Pos { x: 48096, y: 1824 })),
            Some((437, sim::Pos { x: 48096, y: 2784 })),
            Some((437, sim::Pos { x: 51936, y: 2784 })),
            Some((438, sim::Pos { x: 51168, y: 3744 })),
            Some((521, sim::Pos { x: 47904, y: 672 })),
            Some((526, sim::Pos { x: 48480, y: 3936 })),
            Some((527, sim::Pos { x: 52128, y: 3744 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 47136, y: 2784 })),
            Some((417, sim::Pos { x: 47520, y: 3744 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 51168, y: 4704 })),
            Some((417, sim::Pos { x: 46560, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 52128, y: 4896 })),
            Some((419, sim::Pos { x: 53088, y: 4320 })),
            Some((427, sim::Pos { x: 46176, y: 2592 })),
            Some((427, sim::Pos { x: 46560, y: 3744 })),
            Some((427, sim::Pos { x: 45984, y: 672 })),
            Some((427, sim::Pos { x: 50976, y: 5664 })),
            Some((427, sim::Pos { x: 49632, y: 5856 })),
            Some((428, sim::Pos { x: 45600, y: 1632 })),
            Some((430, sim::Pos { x: 54432, y: 1248 })),
            Some((440, sim::Pos { x: 53472, y: 288 })),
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
            Some((525, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 47904, y: 3744 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 50976, y: 4704 })),
            Some((520, sim::Pos { x: 46944, y: 2592 })),
            Some((525, sim::Pos { x: 53088, y: 1440 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3552 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 49056, y: 4896 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((418, sim::Pos { x: 45984, y: 672 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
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

/// **The war each row's file carries** (item 5288), row for row with
/// [`THIRTIETH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_THIRTIETH_OUT`, item 5288's drafts of 2026-12-16)
/// and held against each file. Every row carries one; rows 31 and 111 march
/// on after our walk is over (on 12,136 and 17,183).
pub(crate) const THIRTIETH_WARS: [Option<(usize, u64)>; 8] = [
    // row 11: marches idle on 620 to 4,820
    Some((133, 0x8486f0ef5bc569d4)),
    // row 31: marches idle on 620 to 1,820 and from 13,220 but 16,820; over on 12,136
    Some((133, 0x2440f716fd1d5576)),
    // row 51: marches idle on 620 to 1,820 and 12,020 to 14,420
    Some((152, 0x68fcd88d0cab2c67)),
    // row 71: marches idle on 620 to 1,820 and from 7,820 but 9,020; over on 9,068
    Some((47, 0xc1de5a7b67046c20)),
    // row 91: marches idle on 620 to 1,820 and from 9,620; over on 9,223
    Some((55, 0x3912756aebad72ac)),
    // row 111: marches idle on 620 to 1,820, 4,820, and from 22,220; over on 17,183
    Some((175, 0x169700a7ca5dc374)),
    // row 131: marches idle on 620 and 1,220
    Some((187, 0xcbf62307571a7f31)),
    // row 151: marches idle on 620 to 4,220, 10,820 to 12,020, 15,020 to 16,220 and from 21,620
    Some((127, 0x755020ee30668ffe)),
];

/// **The thirtieth's pins**, row for row with [`THIRTIETH_ROWS`]:
/// `None` while a row is untaken (item 5288's declaration).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the twelfth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const THIRTIETH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2493: row 11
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
    // run2494: row 31
    Some(super::held_out::FirstScore {
        last: Some(12135),
        found: super::held_out::Score {
            states: 12136,
            agreed: [
                5786, 5786, 12136, 5786, 5805, 5810, 5786, 5785, 5786, 7054, 6019, 5786,
            ],
            first: &[
                ("units", (5786, Some(1517280215), 240971170)),
                ("builds", (5786, Some(1790320106), 2114142472)),
                ("ammo", (5786, Some(1122826431), 3546609607)),
                ("deaths", (5805, Some(574309738), 3527168822)),
                ("groups", (5803, Some(2095240236), 1261032300)),
                ("guys", (5786, Some(789959794), 2426065725)),
                ("leaders", (5785, Some(2829843072), 1388509030)),
                ("cities", (5786, Some(2572179483), 1746360344)),
                ("items", (5938, Some(784541433), 876816129)),
                ("goods", (6019, Some(865445315), 496346555)),
                ("world", (5786, Some(3352122827), 2690015678)),
            ],
            over: None,
        },
        // Item 5301: 5785 (leaders) -> 8840 (builds). `City::count_gather_slots`
        // writes `open[g] += max - num_gatherers` unclamped, so city 4's Mine
        // (`gather_max` 3, four at work) reads −1 open and `create_buildings`'
        // Smelter `nfilled` 4: who=1's `make_list` slot 3 on 5785 is type 425,
        // val 38400 (16 · 2400) in both, where ours' clamp gave 21600 (9 · 2400)
        // and never displaced the expired 23809 (`docs/RECGAME.md` §160);
        // leaders 2829843072 → 1388509030 on 5785, theirs' sum.
        // Re-pinned by the driver at the booking of 5301, 5299 and 5305: on
        // the merged tree (item 5294's under-attack marks beside 5301's
        // unclamp) 8840 (builds) -> 10947 (groups), every other line whole
        // to 12136 (`gate-book-5299-5301-5305.log`).
        // Item 5306: 10947 (groups) -> whole. `Group::normalize@00711540`
        // reads a member as `objects[who][list[i]]`, by number: who=3's Small
        // City 3/2115 (TI 414) joined slot 2 (record 194) on 10760 and closed
        // on 10905, and a Farm (TI 417) took 2115 on 10935, so the slot's turn
        // on 10946 keeps it.
        // Record 194's `num` on 10947 is 1 in both, `list[0]` 2115, where
        // ours' index prune read 0 (`docs/RECGAME.md` §163); groups
        // 2411068392 → 2228681780 on 10947, theirs' sum.
        moved: Some(super::held_out::Score {
            states: 12136,
            agreed: [12136; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2495: row 51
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
    // run2496: row 71
    Some(super::held_out::FirstScore {
        last: Some(9067),
        found: super::held_out::Score {
            states: 9068,
            agreed: [
                9068, 9068, 9068, 9068, 9068, 9068, 9068, 9068, 9068, 9068, 9068, 9068,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2497: row 91
    Some(super::held_out::FirstScore {
        last: Some(9222),
        found: super::held_out::Score {
            states: 9223,
            agreed: [
                9223, 9223, 9223, 9223, 9223, 9223, 9223, 9223, 9223, 9223, 9223, 9223,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2498: row 111
    Some(super::held_out::FirstScore {
        last: Some(17787),
        found: super::held_out::Score {
            states: 17788,
            agreed: [
                3415, 3435, 17788, 3415, 3415, 3423, 3415, 3420, 3437, 4677, 3450, 3415,
            ],
            first: &[
                ("units", (3415, Some(3271378563), 656343385)),
                ("builds", (3434, Some(1528197108), 993685446)),
                ("ammo", (3415, Some(3694619329), 731078266)),
                ("deaths", (3415, Some(2977829380), 1618288489)),
                ("groups", (3423, Some(3415830559), 210137082)),
                ("guys", (3415, Some(3384992074), 3273315514)),
                ("leaders", (3415, Some(757065256), 73852584)),
                ("cities", (3437, Some(4139636161), 2366231989)),
                ("items", (4223, Some(826551342), 988032062)),
                ("goods", (3450, Some(1308647448), 1484546074)),
                ("world", (3415, Some(638894629), 3074408976)),
            ],
            over: Some(17183),
        },
        // Moved by item 5303 (`docs/RECGAME.md` §164): `get_job_time`'s
        // Spanish arm halves the Sniper's 60 to 30, so the Spanish Elite
        // Special Forces `1/1` kills `0/36` on frame 3414 as theirs does;
        // units, ammo, deaths, guys, leaders and world 3415 -> 4554, items
        // 4223 -> 5842, ours' over 17183 -> 11514. Moved again by item
        // 5311 (`docs/RECGAME.md` §169): a nuke's struck list is the number
        // `(who, o)`, so blast 3 passes over uid 263 in `6/92`'s slot on
        // 4553 as theirs does; every line 4554 -> 16311..16314, goods 4981
        // -> 16867, items whole (17788), ours' over 11514 -> none.
        moved: Some(super::held_out::Score {
            states: 17788,
            agreed: [
                16311, 16312, 17788, 16313, 16313, 16311, 16312, 16314, 16311, 17788, 17081, 16312,
            ],
            first: &[
                ("units", (16311, Some(1233049205), 2136261464)),
                ("builds", (16312, Some(1126501560), 4037348537)),
                ("ammo", (16313, Some(3132768491), 2546678025)),
                ("deaths", (16313, Some(2784095341), 2755128428)),
                ("groups", (16311, Some(2724536206), 2726568135)),
                ("guys", (16312, Some(2689885126), 1728603071)),
                ("leaders", (16313, Some(1407533480), 2110669232)),
                ("cities", (16311, Some(220696265), 72912521)),
                ("goods", (16867, Some(1411872947), 624326899)),
                ("world", (16312, Some(220300904), 691831920)),
            ],
            over: None,
        }),
    }),
    // run2499: row 131
    Some(super::held_out::FirstScore {
        last: Some(9535),
        found: super::held_out::Score {
            states: 9536,
            agreed: [
                4661, 4661, 9536, 4662, 4683, 4690, 4661, 3766, 4703, 5160, 4733, 4661,
            ],
            first: &[
                ("units", (4661, Some(1658634952), 4026108388)),
                ("builds", (4661, Some(2542647165), 2175842439)),
                ("ammo", (4662, Some(611979505), 1140789652)),
                ("deaths", (4683, Some(1283094268), 1336637181)),
                ("groups", (4686, Some(1975470995), 2938129301)),
                ("guys", (4661, Some(675386287), 1182700101)),
                ("leaders", (3766, Some(810030384), 2495943940)),
                ("cities", (4684, Some(3531515530), 975021722)),
                ("items", (5055, Some(2606893992), 2519207635)),
                ("goods", (4733, Some(4143229175), 3724847348)),
                ("world", (4661, Some(3512079118), 2921730934)),
            ],
            over: None,
        },
        // Item 5302 (`docs/RECGAME.md` §161): a Persian loser whose second
        // capital stands takes the plain plunder arm, unmarked, so who 6's
        // capture of who 1's capital on 3765 pays 225 to one good, not 500
        // to five, and leaves `leader_flags & 0x400000` clear; 3766 -> whole,
        // every line to the original's close on 9535.
        moved: Some(super::held_out::Score {
            states: 9536,
            agreed: [9536; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2500: row 151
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

/// **The thirtieth's line**: the games whole of those taken, and the
/// games taken, from [`THIRTIETH_SCORES`] alone. Item 5288's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const THIRTIETH_LINE: (usize, usize) = super::held_out::line_of(&THIRTIETH_SCORES);

/// **The thirtieth battery** (item 5288; DECISIONS 179 §4, 188 §3), a
/// `Battery` from its declaration, so the fold, the seam walk, the game-end
/// walk, the as-found strata, the open line and `tools/repin_held.py`
/// (residue 11 by run) read it as they read the twenty-nine. Item 5288
/// mints every file; row `k` is `run2493 + k`.
pub(crate) const THIRTIETH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, thirtieth",
    item: 5288,
    run: 2493,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTIETH,
    scores: &THIRTIETH_SCORES,
    scores_name: "THIRTIETH_SCORES",
    line: THIRTIETH_LINE,
    frames: THIRTIETH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// **The thirtieth's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirtieth's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTIETH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTIETH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTIETH_FRAMES}.rcx",
            THIRTIETH.item_of(k),
            THIRTIETH_ROWS[k]
        )
    }

    /// **The thirtieth declaration** (item 5288's first act, before any
    /// file): each row of [`THIRTIETH_ROWS`] with [`THIRTIETH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`THIRTIETH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`THIRTIETH_HUMANS`]. `RON_HELD_OUT_PRINT=30`
    /// prints both tables as Rust.
    #[test]
    fn the_thirtieth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "30");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in THIRTIETH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &THIRTIETH_EIGHTS,
                THIRTIETH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                THIRTIETH_EIGHTS.teams.to_vec(),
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
                (THIRTIETH_EXTENTS[k], THIRTIETH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTIETH_ROUND_LAST);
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
            let want = &HELD_OUT_THIRTIETH[k];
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
                Ok(THIRTIETH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTIETH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTIETH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 11's eight are the thirtieth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the twelfth
    /// battery's, whose rows these are at another size. Residue 11 has no
    /// ninth: row 171 is past `Start:`'s lobbies.
    #[test]
    fn residue_11_s_eight_are_the_thirtieth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 11 + 20 * j).collect();
        assert_eq!(THIRTIETH_ROWS.to_vec(), rule);
        const { assert!(crate::diff::START_LOBBIES <= 171, "no row 171") };
        for (k, h) in HELD_OUT_THIRTIETH.iter().enumerate() {
            assert_eq!(h.row, THIRTIETH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::TWELFTH.table[k].row,
                "the twelfth battery's row {k}"
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTIETH_HUMANS[k],
            THIRTIETH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirtieth's files are minted** (item 5288): opt-in by
    /// `RON_THIRTIETH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_THIRTIETH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's with [`TOGGLE`]'s pair, and [`WAR`], from
    /// round 1), closing on
    /// [`THIRTIETH_FRAMES`], never over a file. Each row's war prints
    /// as its [`THIRTIETH_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_thirtieth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTIETH_DRAFTS"),
            std::env::var_os("RON_THIRTIETH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTIETH_DRAFTS and RON_THIRTIETH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTIETH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTIETH_ROUND_LAST),
                Ok(THIRTIETH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTIETH_HUMANS[k],
                THIRTIETH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: THIRTIETH_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTIETH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirtieth's war, measured on the drafts** (DECISIONS 188 §3,
    /// item 5288's declaration): opt-in by `RON_WAR_MEASURE=<dir>`, the
    /// mint's drafts. Each row's file is walked once, [`WAR`] with
    /// [`TOGGLE`], and printed as the twenty-eighth's
    /// `a_war_s_shape_is_measured_on_the_drafts` prints a shape: the war's
    /// packages by kind, its marches and their soldiers, how many are sent
    /// while the computers' AI is on (read off the file's own toggles), and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTIETH_WARS`] is the pin.
    #[test]
    fn the_thirtieth_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTIETH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTIETH_HUMANS[k],
                THIRTIETH_ROUND_LAST,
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

    /// **The thirtieth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders with [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTIETH_WARS`] pins it), and the closing package on
    /// [`THIRTIETH_FRAMES`].
    #[test]
    fn the_thirtieth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_THIRTIETH.iter().enumerate() {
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
                super::super::held_out::building_orders_with(
                    &THIRTIETH_HUMANS[k],
                    THIRTIETH_ROUND_LAST,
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
                THIRTIETH_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTIETH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirtieth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// One row a test since the pass of 2026-12-16, as the sixteenth to the
    /// twenty-eighth stand (`neon/gate-performance`): the gate schedules a
    /// game a slot, and a row's lane names its own row's test.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_11() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[0]);
    }

    /// Row 31 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_31() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[1]);
    }

    /// Row 51 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_51() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[2]);
    }

    /// Row 71 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_71() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[3]);
    }

    /// Row 91 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_91() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[4]);
    }

    /// **A walk from a recording's start is the same game with the phase
    /// trace on and off** (the pass of 2026-12-17, at the settlement of
    /// `neon/lab-1217`). `recording_start` hands every walk over untraced
    /// since that branch, where some 250 callers ticked traced before, and
    /// the flag is not only a recorder: `guys_inc_time` collects every unit
    /// of a seat when it is set and the open, crewed ones when it is not.
    /// The two were equal by one reader's reading of that filter and by no
    /// test. Row 111's game, a war from round 1 on the Huge map, walked
    /// twice from one file, the twelve lines' sums equal on every state to
    /// 6,000.
    #[test]
    fn a_recording_walks_the_same_states_traced_and_untraced() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = super::super::held_out::tests::paths(&THIRTIETH, 5) else {
            eprintln!("skipping: row 111 has no file");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().unwrap();
        let tribes = inst.tribe_defs(&rules).unwrap();
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 111's file");
        let mut plain = crate::checksum::playback::recording_start(&loaded, &rec);
        assert!(
            !plain.sim.trace.trace_phases,
            "a recording's start hands its walk over untraced"
        );
        let mut traced = crate::checksum::playback::recording_start(&loaded, &rec);
        traced.sim.trace.trace_phases = true;
        let mut orders = (
            crate::input::Stream::pump(&rec),
            crate::input::Stream::pump(&rec),
        );
        for frame in 0..=6000 {
            assert_eq!(
                crate::checksum::state::adlers(&plain.sim, &look, &tribes),
                crate::checksum::state::adlers(&traced.sim, &look, &tribes),
                "state {frame}: untraced, traced"
            );
            orders.0.apply(frame, &mut plain);
            plain.sim.command().tick();
            orders.1.apply(frame, &mut traced);
            traced.sim.command().tick();
        }
    }

    /// Row 111 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_111() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[5]);
    }

    /// Row 131 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_131() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[6]);
    }

    /// Row 151 of [`the_thirtieth_held_out_games_score_as_pinned_row_11`]'s eight.
    #[test]
    fn the_thirtieth_held_out_games_score_as_pinned_row_151() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTIETH, &[7]);
    }

    /// **The thirtieth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirtieth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTIETH);
    }
}
