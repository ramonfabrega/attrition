//! **Parity held out, twenty-ninth** (item 5272; DECISIONS 166 §4, 172 §2,
//! 179 §4, 182 §3, 184 §6, 188 §3 to §5): residue 1's rows, the eleventh
//! battery's, played again on the Huge map with eight seats, four teams of
//! two, to 24,000: the twenty-eighth's recipe (`docs/RECGAME.md` §135), the
//! row rule's next at the Huge size (`a_battery_s_rows_are_the_row_rule_s`),
//! with two changes (DECISIONS 188 §3). **Its human fights from round 1**
//! ([`WAR_FROM_START`](super::held_fought::WAR_FROM_START), one soldier a
//! package), and **its `toggled` kind sends the `ai off` toggle twice**, on
//! `600 r + 2` and again on `600 r + 4`
//! ([`Toggle::Pair`](super::held_out::Toggle::Pair)), so the computers are
//! off for four frames of the game rather than 11,400. The eleventh battery
//! played these eight lobbies on the small map; the original has not played
//! any of them at the Huge size with eight.
//!
//! Every row's human builds, trains and researches by
//! [`building_rule`](super::held_out::building_rule) ([`TWENTY_NINTH_HUMANS`],
//! read off the start) and, from round 1, musters, levies and attack-moves
//! by [`fought_orders`](super::held_fought::fought_orders), computed from
//! our walk of the row's own draft, so a file's war is its row's and is
//! minted from its draft (`docs/RECGAME.md` §145, §151). Declared whole,
//! eight rows, before any file: [`TWENTY_NINTH_ROWS`].

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-ninth's rows** (item 5272): residue 1's rows of
/// `lobbies_on_disk`, the rule's eight, each with
/// [`TWENTY_NINTH_EIGHTS`] on the page.
pub(crate) const TWENTY_NINTH_ROWS: [usize; 8] = [1, 21, 41, 61, 81, 101, 121, 141];

/// **The twenty-ninth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const TWENTY_NINTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_NINTH_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats.
const TWENTY_NINTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 3, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_NINTH_ROWS`]: the Huge `mapsizes` row, 90 by 90, and a New
/// World (`MAP_STYLE` 16) at eleven tenths of it (`docs/START.md` §2, step
/// 1).
const TWENTY_NINTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-ninth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_NINTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-ninth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_NINTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-ninth's rows, as declared** (item 5272, before any file):
/// each row of [`TWENTY_NINTH_ROWS`] with [`TWENTY_NINTH_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=29`. Each is played to
/// [`TWENTY_NINTH_FRAMES`] by its fighting human as `run2482` plus its
/// place.
pub(crate) const HELD_OUT_TWENTY_NINTH: [HeldOut; 8] = [
    HeldOut {
        row: 1,
        capture: "gamelog-run1-fulldump.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 0; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 289",
        players: &[
            "flags 7; tribe 11; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x22fdbad807c655a6,
    },
    HeldOut {
        row: 21,
        capture: "gamelog-run1124-colonialpowers-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 17; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x78ba4ae658b2f879,
    },
    HeldOut {
        row: 41,
        capture: "gamelog-run1205-eastindies-bantu-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6f2e17bd1ba650f5,
    },
    HeldOut {
        row: 61,
        capture: "gamelog-run1286-eastindies-spanish-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x9407a5b1942db278,
    },
    HeldOut {
        row: 81,
        capture: "gamelog-run1363-greatlakes-lakota-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xcc48c693ee697d09,
    },
    HeldOut {
        row: 101,
        capture: "gamelog-run1412-greatsahara-gunpowder-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 2; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x1d7bd43baac16a80,
    },
    HeldOut {
        row: 121,
        capture: "gamelog-run347-greatlakes-toughest-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0d4ada5c3f645137,
    },
    HeldOut {
        row: 141,
        capture: "gamelog-run955-eastindies-american-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x7a64ca37b1bd4174,
    },
];

/// **The twenty-ninth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_TWENTY_NINTH`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`TWENTY_NINTH_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`TWENTY_NINTH_WARS`].
pub(crate) const TWENTY_NINTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 49824, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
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
            Some((418, sim::Pos { x: 50016, y: 2784 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 1632 })),
            Some((423, sim::Pos { x: 51168, y: 2592 })),
            Some((424, sim::Pos { x: 48864, y: 480 })),
            Some((425, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 49056, y: 3168 })),
            Some((437, sim::Pos { x: 50208, y: 3744 })),
            Some((436, sim::Pos { x: 51168, y: 3552 })),
            Some((436, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 48096, y: 2976 })),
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
            Some((417, sim::Pos { x: 47904, y: 480 })),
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 54072, y: 45720 },
                    capital: 2000,
                    builder: 2,
                    farm_at: sim::Pos { x: 57696, y: 43680 },
                },
                square: [
                    sim::Pos { x: 54072, y: 43320 },
                    sim::Pos { x: 56472, y: 43320 },
                    sim::Pos { x: 56472, y: 45720 },
                    sim::Pos { x: 54072, y: 45720 },
                ],
            },
            crew: &[1, 3, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 54240, y: 41568 })),
            Some((417, sim::Pos { x: 57696, y: 45792 })),
            Some((418, sim::Pos { x: 58848, y: 44640 })),
            Some((419, sim::Pos { x: 58272, y: 47136 })),
            Some((420, sim::Pos { x: 56736, y: 43488 })),
            Some((423, sim::Pos { x: 58656, y: 43488 })),
            Some((424, sim::Pos { x: 58656, y: 45984 })),
            Some((425, sim::Pos { x: 56736, y: 46176 })),
            Some((425, sim::Pos { x: 57696, y: 42720 })),
            Some((437, sim::Pos { x: 55776, y: 44832 })),
            Some((437, sim::Pos { x: 59616, y: 43680 })),
            Some((437, sim::Pos { x: 55776, y: 43488 })),
            Some((437, sim::Pos { x: 55776, y: 45792 })),
            Some((438, sim::Pos { x: 58656, y: 42528 })),
            Some((522, sim::Pos { x: 59616, y: 45792 })),
            Some((526, sim::Pos { x: 57312, y: 47136 })),
            Some((527, sim::Pos { x: 59616, y: 42720 })),
            Some((528, sim::Pos { x: 56352, y: 47136 })),
            Some((532, sim::Pos { x: 60576, y: 45792 })),
            Some((534, sim::Pos { x: 55392, y: 46944 })),
            Some((531, sim::Pos { x: 54240, y: 40608 })),
            Some((534, sim::Pos { x: 56928, y: 48096 })),
            Some((533, sim::Pos { x: 57696, y: 40992 })),
            Some((534, sim::Pos { x: 54240, y: 42720 })),
            Some((534, sim::Pos { x: 53280, y: 43488 })),
            Some((414, sim::Pos { x: 53280, y: 42528 })),
            Some((417, sim::Pos { x: 59232, y: 46944 })),
            Some((417, sim::Pos { x: 60576, y: 43488 })),
            Some((417, sim::Pos { x: 59616, y: 41760 })),
            Some((417, sim::Pos { x: 54240, y: 44256 })),
            Some((418, sim::Pos { x: 54816, y: 45408 })),
            Some((418, sim::Pos { x: 60192, y: 46752 })),
            Some((418, sim::Pos { x: 60576, y: 42528 })),
            Some((418, sim::Pos { x: 54432, y: 46368 })),
            Some((418, sim::Pos { x: 61536, y: 44640 })),
            Some((418, sim::Pos { x: 61536, y: 43680 })),
            Some((418, sim::Pos { x: 61536, y: 45600 })),
            Some((418, sim::Pos { x: 61152, y: 46752 })),
            Some((418, sim::Pos { x: 53664, y: 45216 })),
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
                    scout_to: sim::Pos { x: 22776, y: 63384 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 22776, y: 60984 },
                    sim::Pos { x: 20376, y: 60984 },
                    sim::Pos { x: 20376, y: 63384 },
                    sim::Pos { x: 22776, y: 63384 },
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
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 20832, y: 61536 })),
            Some((419, sim::Pos { x: 21216, y: 60576 })),
            Some((420, sim::Pos { x: 20448, y: 63072 })),
            Some((423, sim::Pos { x: 23136, y: 61728 })),
            Some((424, sim::Pos { x: 20640, y: 64032 })),
            Some((425, sim::Pos { x: 22176, y: 60384 })),
            Some((433, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 62112 })),
            Some((437, sim::Pos { x: 19872, y: 61152 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((438, sim::Pos { x: 23136, y: 60768 })),
            Some((522, sim::Pos { x: 19488, y: 63072 })),
            Some((526, sim::Pos { x: 19680, y: 64032 })),
            Some((527, sim::Pos { x: 24096, y: 61728 })),
            Some((528, sim::Pos { x: 18720, y: 62112 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((532, sim::Pos { x: 18912, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 25248, y: 62304 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((532, sim::Pos { x: 24096, y: 60768 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 26208, y: 62304 })),
            Some((417, sim::Pos { x: 24288, y: 63456 })),
            Some((417, sim::Pos { x: 20448, y: 64992 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((418, sim::Pos { x: 19872, y: 60192 })),
            Some((419, sim::Pos { x: 21600, y: 59424 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 18720, y: 60192 })),
            Some((427, sim::Pos { x: 23328, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64416 })),
            Some((427, sim::Pos { x: 22560, y: 58464 })),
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
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 50208, y: 2784 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 2592 })),
            Some((423, sim::Pos { x: 48672, y: 2784 })),
            Some((424, sim::Pos { x: 51552, y: 672 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 48864, y: 480 })),
            Some((437, sim::Pos { x: 51168, y: 3552 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 47904, y: 480 })),
            Some((438, sim::Pos { x: 48864, y: 3744 })),
            Some((522, sim::Pos { x: 48480, y: 1440 })),
            Some((526, sim::Pos { x: 47712, y: 3168 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((532, sim::Pos { x: 51168, y: 4512 })),
            Some((534, sim::Pos { x: 47904, y: 4128 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52512, y: 480 })),
            Some((417, sim::Pos { x: 46944, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 2592 })),
            Some((418, sim::Pos { x: 46752, y: 3552 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((419, sim::Pos { x: 54624, y: 1824 })),
            Some((427, sim::Pos { x: 45984, y: 672 })),
            Some((427, sim::Pos { x: 45792, y: 2592 })),
            Some((427, sim::Pos { x: 54432, y: 864 })),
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
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((415, sim::Pos { x: 51168, y: 12384 })),
            Some((417, sim::Pos { x: 45984, y: 12768 })),
            Some((418, sim::Pos { x: 46176, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8160 })),
            Some((420, sim::Pos { x: 48480, y: 7200 })),
            Some((423, sim::Pos { x: 46560, y: 6624 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((427, sim::Pos { x: 50208, y: 11040 })),
            Some((427, sim::Pos { x: 45024, y: 12960 })),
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
];

/// **The war each row's file carries** (item 5272), row for row with
/// [`TWENTY_NINTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_TWENTY_NINTH_OUT`, item 5272's drafts of 2026-12-16)
/// and held against each file. Every row carries one.
pub(crate) const TWENTY_NINTH_WARS: [Option<(usize, u64)>; 8] = [
    // row 1: marches idle on 620 to 2,420
    Some((157, 0x020ed619f76aee75)),
    // row 21: marches idle on 620 to 4,220 and 18,620 to 23,420
    Some((128, 0xe2c31f2b9aadf328)),
    // row 41: marches idle on 620 to 1,820 and 11,420 to 14,420
    Some((152, 0x39bfa9fc46cc6663)),
    // row 61: marches idle on 620 to 1,820 and from 10,220; over on 9,905
    Some((59, 0x19c31cf27a910a35)),
    // row 81: marches idle on 620 to 1,820 and from 6,020; over on 5,396
    Some((21, 0xc87d1ecef8fe5ba1)),
    // row 101: marches idle on 620 to 1,820
    Some((150, 0xd4d0b912f26390f5)),
    // row 121: marches idle on 620 to 4,220 and from 12,020; over on 12,167
    Some((60, 0x99758426476b6701)),
    // row 141: marches idle on 620 to 4,220
    Some((137, 0x85e2f4c4e71996de)),
];

/// **The twenty-ninth's pins**, row for row with [`TWENTY_NINTH_ROWS`]:
/// `None` while a row is untaken (item 5272's declaration).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the eleventh battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_NINTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2482: row 1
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
    // run2483: row 21
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12003, 12013, 24001, 12177, 12183, 12016, 12003, 12026, 12048, 12290, 12175, 12003,
            ],
            first: &[
                ("units", (12003, Some(791130661), 1581955872)),
                ("builds", (12011, Some(3346467513), 3434744000)),
                ("ammo", (12004, Some(377646710), 1964207780)),
                ("deaths", (12126, Some(607247507), 1189203494)),
                ("groups", (12003, Some(2846087864), 303487700)),
                ("guys", (12003, Some(713945453), 1202975041)),
                ("leaders", (12026, Some(1965809884), 994370062)),
                ("cities", (12046, Some(2106302122), 659398114)),
                ("items", (12290, Some(53102950), 145377642)),
                ("goods", (12175, Some(4062652117), 33957593)),
                ("world", (12003, Some(2045409566), 822311006)),
            ],
            over: None,
        },
        // Item 5291 (`docs/RECGAME.md` §156): a stack group's member that sits
        // in a pool record takes `action_move_near`'s `GroupMoveOrder`, so the
        // Slingers `0/1`, `0/21`, `0/50` that `action_gather` sends on 12,002
        // walk a GROUP_MOVE; 12,003 -> 13,956, leaders first.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                13958, 13978, 24001, 13998, 14223, 13968, 13958, 13956, 13994, 14259, 14151, 13961,
            ],
            first: &[
                ("units", (13958, Some(433328390), 1926173286)),
                ("builds", (13964, Some(2442046610), 1143516298)),
                ("ammo", (13961, Some(190995190), 323378215)),
                ("deaths", (14029, Some(3129333198), 3061044685)),
                ("groups", (13968, Some(2314747290), 3221372183)),
                ("guys", (13958, Some(214597519), 27623249)),
                ("leaders", (13956, Some(3160065252), 2564540343)),
                ("cities", (13994, Some(2853677485), 1699588510)),
                ("items", (14129, Some(3574545498), 3436133450)),
                ("goods", (14151, Some(2633312673), 211102033)),
                ("world", (13961, Some(1239790391), 4279546343)),
            ],
            over: None,
        }),
    }),
    // run2484: row 41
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
    // run2485: row 61
    Some(super::held_out::FirstScore {
        last: Some(10189),
        found: super::held_out::Score {
            states: 10190,
            agreed: [
                8408, 8436, 10190, 8432, 8343, 8410, 8431, 8433, 8436, 10190, 8738, 8433,
            ],
            first: &[
                ("units", (8408, Some(1379241928), 1915456856)),
                ("builds", (8436, Some(2680930150), 3820732494)),
                ("ammo", (8432, Some(617808812), 1176044537)),
                ("deaths", (7377, Some(2510114595), 4022423458)),
                ("groups", (8408, Some(3089267584), 2192472953)),
                ("guys", (8431, Some(1243393732), 4258966254)),
                ("leaders", (8433, Some(1586768352), 3769576752)),
                ("cities", (8436, Some(1726638591), 2732288255)),
                ("goods", (8738, Some(2802598642), 1560101490)),
                ("world", (8433, Some(419137538), 2648015534)),
            ],
            over: Some(9905),
        },
        // Moved by item 5289 (`docs/RECGAME.md` §154): deaths 7377 -> 8431.
        // The Fire Ship `5/15`'s ram leaves guy 0's point, so the Transport
        // Galleon `4/150`'s death record reads its impact at 289, as theirs.
        moved: Some(super::held_out::Score {
            states: 10190,
            agreed: [
                8408, 8436, 10190, 8432, 8431, 8410, 8431, 8433, 8436, 10190, 8738, 8433,
            ],
            first: &[
                ("units", (8408, Some(1379241928), 1915456856)),
                ("builds", (8436, Some(2680930150), 3820732494)),
                ("ammo", (8432, Some(617808812), 1176044537)),
                ("deaths", (8431, Some(1308351650), 1381555363)),
                ("groups", (8408, Some(3089267584), 2192472953)),
                ("guys", (8431, Some(1243393732), 4258966254)),
                ("leaders", (8433, Some(1586768352), 3769576752)),
                ("cities", (8436, Some(1726638591), 2732288255)),
                ("goods", (8738, Some(2802598642), 1560101490)),
                ("world", (8433, Some(419137538), 2648015534)),
            ],
            over: Some(9905),
        }),
    }),
    // run2486: row 81
    Some(super::held_out::FirstScore {
        last: Some(5395),
        found: super::held_out::Score {
            states: 5396,
            agreed: [5396; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2487: row 101
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12628, 12628, 24001, 13314, 12874, 12655, 12628, 12628, 12628, 12922, 12915, 12628,
            ],
            first: &[
                ("units", (12628, Some(2405457314), 2653170002)),
                ("builds", (12628, Some(1622530572), 4221088120)),
                ("ammo", (12629, Some(3807130488), 3658691330)),
                ("deaths", (12874, Some(357115871), 366421984)),
                ("groups", (12655, Some(1221087767), 1341805133)),
                ("guys", (12628, Some(3336531076), 2846780661)),
                ("leaders", (12628, Some(669473409), 2949995025)),
                ("cities", (12628, Some(3505364961), 3509100514)),
                ("items", (12922, Some(4190122026), 3913297930)),
                ("goods", (12915, Some(4220234459), 1218095867)),
                ("world", (12628, Some(1135106506), 4006363722)),
            ],
            over: None,
        },
        // Item 5290 (`docs/RECGAME.md` §155): an unbuilt Forbidden City is no
        // city to `get_total_cities` or `max_human_cities`, so who 7's human cap
        // holds on 12,627 and no Small City is founded; 12,628 -> 19,584, builds
        // first, the rest from 20,213; items whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                20213, 19584, 24001, 20246, 20238, 20213, 20213, 20233, 20276, 24001, 20529, 20213,
            ],
            first: &[
                ("units", (20213, Some(3033000977), 3054830642)),
                ("builds", (19584, Some(3181524411), 209663371)),
                ("ammo", (20217, Some(3930114632), 3450259962)),
                ("deaths", (20238, Some(1169719278), 4056117970)),
                ("groups", (20213, Some(1378727568), 1737012245)),
                ("guys", (20213, Some(1360933657), 4185604404)),
                ("leaders", (20233, Some(1312602650), 2390668876)),
                ("cities", (20276, Some(2921398651), 3004563836)),
                ("goods", (20478, Some(3607148291), 2453714659)),
                ("world", (20213, Some(607765460), 3782460414)),
            ],
            over: None,
        }),
    }),
    // run2488: row 121
    Some(super::held_out::FirstScore {
        last: Some(12166),
        found: super::held_out::Score {
            states: 12167,
            agreed: [12167; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2489: row 141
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

/// **The twenty-ninth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_NINTH_SCORES`] alone. Item 5272's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const TWENTY_NINTH_LINE: (usize, usize) = super::held_out::line_of(&TWENTY_NINTH_SCORES);

/// **The twenty-ninth battery** (item 5272; DECISIONS 179 §4, 188 §3), a
/// `Battery` from its declaration, so the fold, the seam walk, the game-end
/// walk, the as-found strata, the open line and `tools/repin_held.py`
/// (residue 1 by run) read it as they read the twenty-eight. Item 5272
/// mints every file; row `k` is `run2482 + k`.
pub(crate) const TWENTY_NINTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-ninth",
    item: 5272,
    run: 2482,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_NINTH,
    scores: &TWENTY_NINTH_SCORES,
    scores_name: "TWENTY_NINTH_SCORES",
    line: TWENTY_NINTH_LINE,
    frames: TWENTY_NINTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// **The twenty-ninth's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The twenty-ninth's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_NINTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_NINTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_NINTH_FRAMES}.rcx",
            TWENTY_NINTH.item_of(k),
            TWENTY_NINTH_ROWS[k]
        )
    }

    /// **The twenty-ninth declaration** (item 5272's first act, before any
    /// file): each row of [`TWENTY_NINTH_ROWS`] with [`TWENTY_NINTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_NINTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_NINTH_HUMANS`]. `RON_HELD_OUT_PRINT=29`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_ninth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "29");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_NINTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_NINTH_EIGHTS,
                TWENTY_NINTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_NINTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_NINTH_EXTENTS[k], TWENTY_NINTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_NINTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_NINTH[k];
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
                Ok(TWENTY_NINTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_NINTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_NINTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 1's eight are the twenty-ninth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the eleventh
    /// battery's, whose rows these are at another size. Row 161, the ninth
    /// of residue 1 now that `Start:` counts 164, is past the rule's eight
    /// and in neither.
    #[test]
    fn residue_1_s_eight_are_the_twenty_ninth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 1 + 20 * j).collect();
        assert_eq!(TWENTY_NINTH_ROWS.to_vec(), rule);
        const { assert!(crate::diff::START_LOBBIES > 161, "row 161 stands") };
        for (k, h) in HELD_OUT_TWENTY_NINTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_NINTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::ELEVENTH.table[k].row,
                "the eleventh battery's row {k}"
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &TWENTY_NINTH_HUMANS[k],
            TWENTY_NINTH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The toggle pair adds one package a `toggled` round and moves
    /// nothing else** (item 5272; DECISIONS 188 §3). On every human of the
    /// twenty-eighth and the twenty-ninth, [`Toggle::Pair`]'s orders are
    /// [`Toggle::Once`]'s with the `ai off` toggle again on `600 r + 4` of
    /// each `toggled` round (17 and 36), and nothing else. And `Once` is
    /// what every battery before keeps byte for byte: the digest of the
    /// twenty-eighth's eight humans' orders under it is pinned
    /// ([`ONCE_DIGEST`]), as it stood before the parameter.
    ///
    /// [`Toggle::Pair`]: super::super::held_out::Toggle::Pair
    /// [`Toggle::Once`]: super::super::held_out::Toggle::Once
    #[test]
    fn the_toggle_pair_adds_the_second_toggle_alone() {
        use super::super::held_out::{Toggle, building_orders, building_orders_with};
        use crate::commands::Command;
        let every = super::super::held_out::ROUND_EVERY;
        let round = super::super::held_out::KINDS
            .iter()
            .position(|k| *k == "toggled")
            .expect("the toggled kind") as i32
            + 1;
        let kinds = super::super::held_out::KINDS.len() as i32;
        let second: Vec<crate::recgame::Order> = [round, round + kinds]
            .iter()
            .map(|r| (every * r + 4, 0, vec![Command::CheatAiToggle]))
            .collect();
        let twenty_eighth = &super::super::held_twenty_eighth::TWENTY_EIGHTH_HUMANS;
        let mut once_all = Vec::new();
        for h in twenty_eighth.iter().chain(TWENTY_NINTH_HUMANS.iter()) {
            let once = building_orders_with(h, TWENTY_NINTH_ROUND_LAST, Toggle::Once);
            assert_eq!(
                once,
                building_orders(h, TWENTY_NINTH_ROUND_LAST),
                "Once is the default"
            );
            let pair = building_orders_with(h, TWENTY_NINTH_ROUND_LAST, Toggle::Pair);
            let mut added = pair.clone();
            for o in &once {
                let at = added
                    .iter()
                    .position(|p| p == o)
                    .expect("every Once package in Pair");
                added.remove(at);
            }
            assert_eq!(added, second, "the pair's second toggles, and nothing else");
            let mut kept = pair.clone();
            kept.retain(|o| !second.contains(o));
            assert_eq!(kept, once, "Pair less its second toggles is Once, in order");
        }
        for h in twenty_eighth {
            once_all.extend(building_orders(h, TWENTY_NINTH_ROUND_LAST));
        }
        assert_eq!(
            super::super::held_fought::war_digest(&once_all),
            ONCE_DIGEST,
            "the twenty-eighth's humans' orders under Once"
        );
    }

    /// FNV-1a ([`war_digest`](super::super::held_fought::war_digest)) over
    /// the twenty-eighth's eight humans' [`building_orders`] to 23,400, on the
    /// base before [`Toggle`](super::super::held_out::Toggle) (item 5272).
    ///
    /// [`building_orders`]: super::super::held_out::building_orders
    const ONCE_DIGEST: u64 = 0x19242695f18099de;

    /// **The twenty-ninth's files are minted** (item 5272): opt-in by
    /// `RON_TWENTY_NINTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_TWENTY_NINTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's with [`TOGGLE`]'s pair, and [`WAR`], from
    /// round 1), closing on
    /// [`TWENTY_NINTH_FRAMES`], never over a file. Each row's war prints
    /// as its [`TWENTY_NINTH_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_twenty_ninth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_NINTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_NINTH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_NINTH_DRAFTS and RON_TWENTY_NINTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_NINTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_NINTH_ROUND_LAST),
                Ok(TWENTY_NINTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &TWENTY_NINTH_HUMANS[k],
                TWENTY_NINTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: TWENTY_NINTH_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_NINTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-ninth's war, measured on the drafts** (DECISIONS 188 §3,
    /// item 5272's declaration): opt-in by `RON_WAR_MEASURE=<dir>`, the
    /// mint's drafts. Each row's file is walked once, [`WAR`] with
    /// [`TOGGLE`], and printed as the twenty-eighth's
    /// `a_war_s_shape_is_measured_on_the_drafts` prints a shape: the war's
    /// packages by kind, its marches and their soldiers, how many are sent
    /// while the computers' AI is on (read off the file's own toggles), and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`TWENTY_NINTH_WARS`] is the pin.
    #[test]
    fn the_twenty_ninth_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_NINTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &TWENTY_NINTH_HUMANS[k],
                TWENTY_NINTH_ROUND_LAST,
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

    /// **The twenty-ninth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders with [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`TWENTY_NINTH_WARS`] pins it), and the closing package on
    /// [`TWENTY_NINTH_FRAMES`].
    #[test]
    fn the_twenty_ninth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_NINTH.iter().enumerate() {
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
                    &TWENTY_NINTH_HUMANS[k],
                    TWENTY_NINTH_ROUND_LAST,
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
                TWENTY_NINTH_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_NINTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The twenty-ninth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// One row a test since the pass of 2026-12-16, as the sixteenth to the
    /// twenty-eighth stand (`neon/gate-performance`): the gate schedules a
    /// game a slot, and a row's lane names its own row's test.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_1() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[0]);
    }

    /// Row 21 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_21() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[1]);
    }

    /// Row 41 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_41() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[2]);
    }

    /// Row 61 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_61() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[3]);
    }

    /// Row 81 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_81() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[4]);
    }

    /// Row 101 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_101() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[5]);
    }

    /// Row 121 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_121() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[6]);
    }

    /// Row 141 of [`the_twenty_ninth_held_out_games_score_as_pinned_row_1`]'s eight.
    #[test]
    fn the_twenty_ninth_held_out_games_score_as_pinned_row_141() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_NINTH, &[7]);
    }

    /// **The twenty-ninth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_ninth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_NINTH);
    }
}
