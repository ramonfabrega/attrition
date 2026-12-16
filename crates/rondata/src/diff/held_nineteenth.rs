//! **Parity held out, nineteenth** (item 5126; DECISIONS 179 §4): residue
//! 0's rows, the first battery's, played again on the Huge map with eight
//! seats, four teams of two, the fifteenth's length and human: the
//! eighteenth's recipe, and the row rule's second form (a battery is a
//! residue and a map size). The first battery played these eight lobbies
//! at their own small size with two seats; the original has not played
//! any of them at the Huge size with eight. Declared whole, eight rows,
//! before any file: [`NINETEENTH_ROWS`]. Every row's lobby holds two seats
//! of its own and takes all six of item 5100's Huge additions, and every
//! row builds in this crate's map chain, so none stands refused.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The nineteenth's rows** (item 5126): residue 0's rows of
/// `lobbies_on_disk`, every one of them (four East Indies, one New World,
/// one Great Sahara, two Great Lakes by their `MAP_STYLE`), each with
/// [`NINETEENTH_EIGHTS`] on the page.
pub(crate) const NINETEENTH_ROWS: [usize; 8] = [0, 20, 40, 60, 80, 100, 120, 140];

/// **The nineteenth's additions are the eighteenth's**: the Huge map
/// (`MAP_SIZE` 5); the six nations item 5100's Huge lobbies add in that
/// seat order; four teams of two by place (0, 1, 0, 1, 2, 3, 2, 3). Every
/// row's lobby holds two seats, so every row takes all six.
pub(crate) const NINETEENTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The extent each row builds at**, row for row with
/// [`NINETEENTH_ROWS`]: 90 by 90, the Huge `mapsizes` row, but row 20's
/// New World (`MAP_STYLE` 16), which `Game::init` widens by eleven tenths
/// to 100 (`docs/START.md` §2, step 1).
const NINETEENTH_EXTENTS: [i32; 8] = [90, 100, 90, 90, 90, 90, 90, 90];

/// **The nineteenth's recordings close on frame 24,000**, as the
/// eighteenth's.
pub(crate) const NINETEENTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The nineteenth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const NINETEENTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The nineteenth's rows, as declared** (item 5126, before any file):
/// each row of [`NINETEENTH_ROWS`] with [`NINETEENTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=19`. Each is played to
/// [`NINETEENTH_FRAMES`] with its human of [`NINETEENTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2258`
/// plus its place.
pub(crate) const HELD_OUT_NINETEENTH: [HeldOut; 8] = [
    HeldOut {
        row: 0,
        capture: "gamelog-fuzz-424242-early.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 424242; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player 1",
            "flags 1; tribe 16; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Dangun",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2476503a4958f9a5,
    },
    HeldOut {
        row: 20,
        capture: "gamelog-run1123-newworld-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 16; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa94b46b31239d2a0,
    },
    HeldOut {
        row: 40,
        capture: "gamelog-run1203-eastindies-lakota-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8d2f51b5b40c3b69,
    },
    HeldOut {
        row: 60,
        capture: "gamelog-run1284-greatsahara-greek-gunpowder-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 3; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x05eddb3d5dd77fc0,
    },
    HeldOut {
        row: 80,
        capture: "gamelog-run1349-greatlakes-chinese-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa08762345e7bd4ce,
    },
    HeldOut {
        row: 100,
        capture: "gamelog-run1410-greatlakes-maya-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xdea976e9d1c6fe59,
    },
    HeldOut {
        row: 120,
        capture: "gamelog-run346-islands-toughest-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x2bf76a6ffbf2d51b,
    },
    HeldOut {
        row: 140,
        capture: "gamelog-run915-eastindies-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x101c4b1b3db64f03,
    },
];

/// **The nineteenth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_NINETEENTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`NINETEENTH_ROUND_LAST`].
pub(crate) const NINETEENTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 50232, y: 14232 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 53088, y: 11424 },
                },
                square: [
                    sim::Pos { x: 50232, y: 16632 },
                    sim::Pos { x: 52632, y: 16632 },
                    sim::Pos { x: 52632, y: 14232 },
                    sim::Pos { x: 50232, y: 14232 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50592, y: 9888 })),
            Some((417, sim::Pos { x: 52128, y: 12192 })),
            Some((418, sim::Pos { x: 50400, y: 12384 })),
            Some((419, sim::Pos { x: 53664, y: 9888 })),
            Some((420, sim::Pos { x: 52128, y: 11232 })),
            Some((423, sim::Pos { x: 53664, y: 14112 })),
            Some((424, sim::Pos { x: 51744, y: 13728 })),
            Some((425, sim::Pos { x: 52704, y: 10272 })),
            Some((425, sim::Pos { x: 51168, y: 11424 })),
            Some((437, sim::Pos { x: 52704, y: 14496 })),
            Some((437, sim::Pos { x: 55008, y: 11232 })),
            Some((437, sim::Pos { x: 54624, y: 14112 })),
            Some((437, sim::Pos { x: 50784, y: 13344 })),
            Some((438, sim::Pos { x: 51744, y: 10272 })),
            Some((522, sim::Pos { x: 55392, y: 12576 })),
            Some((526, sim::Pos { x: 53664, y: 15072 })),
            Some((527, sim::Pos { x: 54624, y: 10272 })),
            Some((528, sim::Pos { x: 51552, y: 14688 })),
            Some((531, sim::Pos { x: 50592, y: 14880 })),
            Some((531, sim::Pos { x: 56544, y: 11232 })),
            Some((531, sim::Pos { x: 51936, y: 15840 })),
            Some((532, sim::Pos { x: 50208, y: 11424 })),
            Some((533, sim::Pos { x: 52704, y: 9312 })),
            Some((531, sim::Pos { x: 53088, y: 16032 })),
            Some((531, sim::Pos { x: 54816, y: 15648 })),
            Some((532, sim::Pos { x: 56352, y: 12192 })),
            Some((534, sim::Pos { x: 51744, y: 9312 })),
            Some((531, sim::Pos { x: 50976, y: 15840 })),
            Some((534, sim::Pos { x: 57120, y: 13152 })),
            Some((531, sim::Pos { x: 50784, y: 8928 })),
            Some((531, sim::Pos { x: 57312, y: 12192 })),
            Some((531, sim::Pos { x: 55776, y: 15648 })),
            Some((534, sim::Pos { x: 54048, y: 16608 })),
            Some((534, sim::Pos { x: 56928, y: 10272 })),
            Some((534, sim::Pos { x: 52128, y: 16800 })),
            Some((414, sim::Pos { x: 57504, y: 11232 })),
            Some((414, sim::Pos { x: 53088, y: 16992 })),
            Some((414, sim::Pos { x: 55008, y: 16608 })),
            Some((414, sim::Pos { x: 51552, y: 7968 })),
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
                    scout_to: sim::Pos { x: 28920, y: 9624 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 26016, y: 7776 },
                },
                square: [
                    sim::Pos { x: 28920, y: 12024 },
                    sim::Pos { x: 26520, y: 12024 },
                    sim::Pos { x: 26520, y: 9624 },
                    sim::Pos { x: 28920, y: 9624 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 24672, y: 10464 })),
            Some((417, sim::Pos { x: 26592, y: 6816 })),
            Some((418, sim::Pos { x: 25632, y: 6816 })),
            Some((419, sim::Pos { x: 26976, y: 9696 })),
            Some((420, sim::Pos { x: 28128, y: 7776 })),
            Some((423, sim::Pos { x: 25632, y: 8736 })),
            Some((424, sim::Pos { x: 28512, y: 8736 })),
            Some((425, sim::Pos { x: 26976, y: 5856 })),
            Some((425, sim::Pos { x: 25056, y: 7776 })),
            Some((437, sim::Pos { x: 29088, y: 7776 })),
            Some((437, sim::Pos { x: 26016, y: 5856 })),
            Some((437, sim::Pos { x: 25824, y: 9696 })),
            Some((437, sim::Pos { x: 28512, y: 9696 })),
            Some((438, sim::Pos { x: 24672, y: 8736 })),
            Some((522, sim::Pos { x: 28896, y: 6816 })),
            Some((526, sim::Pos { x: 29472, y: 8736 })),
            Some((527, sim::Pos { x: 24096, y: 7776 })),
            Some((528, sim::Pos { x: 30048, y: 7776 })),
            Some((531, sim::Pos { x: 30048, y: 9696 })),
            Some((531, sim::Pos { x: 23520, y: 8928 })),
            Some((531, sim::Pos { x: 30624, y: 8736 })),
            Some((532, sim::Pos { x: 27552, y: 4896 })),
            Some((534, sim::Pos { x: 31008, y: 7776 })),
            Some((531, sim::Pos { x: 25056, y: 11424 })),
            Some((531, sim::Pos { x: 31008, y: 6816 })),
            Some((534, sim::Pos { x: 31008, y: 5856 })),
            Some((534, sim::Pos { x: 31008, y: 9696 })),
            Some((531, sim::Pos { x: 22560, y: 8544 })),
            Some((534, sim::Pos { x: 31584, y: 8736 })),
            Some((531, sim::Pos { x: 25056, y: 12384 })),
            Some((414, sim::Pos { x: 27552, y: 3744 })),
            Some((414, sim::Pos { x: 24672, y: 4320 })),
            Some((414, sim::Pos { x: 31584, y: 10656 })),
            Some((414, sim::Pos { x: 31584, y: 11616 })),
            Some((417, sim::Pos { x: 25824, y: 4896 })),
            Some((417, sim::Pos { x: 30048, y: 6816 })),
            Some((417, sim::Pos { x: 24288, y: 5856 })),
            Some((418, sim::Pos { x: 28896, y: 10656 })),
            Some((418, sim::Pos { x: 23712, y: 9888 })),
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
                    scout_to: sim::Pos { x: 25080, y: 61080 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 25080, y: 58680 },
                    sim::Pos { x: 22680, y: 58680 },
                    sim::Pos { x: 22680, y: 61080 },
                    sim::Pos { x: 25080, y: 61080 },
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
            Some((417, sim::Pos { x: 20640, y: 62880 })),
            Some((418, sim::Pos { x: 20832, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 22752, y: 62304 })),
            Some((423, sim::Pos { x: 23136, y: 61344 })),
            Some((424, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 19680, y: 62880 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((438, sim::Pos { x: 19872, y: 63840 })),
            Some((521, sim::Pos { x: 21984, y: 63264 })),
            Some((526, sim::Pos { x: 19296, y: 60960 })),
            Some((527, sim::Pos { x: 24096, y: 61344 })),
            Some((528, sim::Pos { x: 18720, y: 62304 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((414, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 23520, y: 60384 })),
            Some((417, sim::Pos { x: 24288, y: 63264 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((419, sim::Pos { x: 18912, y: 60000 })),
            Some((420, sim::Pos { x: 22560, y: 59424 })),
            Some((423, sim::Pos { x: 19680, y: 64800 })),
            Some((424, sim::Pos { x: 18336, y: 61344 })),
            Some((427, sim::Pos { x: 22176, y: 64800 })),
            Some((427, sim::Pos { x: 23136, y: 65568 })),
            Some((428, sim::Pos { x: 24864, y: 64224 })),
            Some((430, sim::Pos { x: 23520, y: 58848 })),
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
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 45984, y: 9696 },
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
            Some((417, sim::Pos { x: 48096, y: 10080 })),
            Some((418, sim::Pos { x: 45984, y: 8736 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47520, y: 11232 })),
            Some((423, sim::Pos { x: 48288, y: 9120 })),
            Some((424, sim::Pos { x: 45600, y: 11232 })),
            Some((425, sim::Pos { x: 48480, y: 11040 })),
            Some((437, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 47520, y: 12192 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((438, sim::Pos { x: 45792, y: 12192 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48480, y: 12000 })),
            Some((527, sim::Pos { x: 44640, y: 11040 })),
            Some((528, sim::Pos { x: 49440, y: 11424 })),
            Some((529, sim::Pos { x: 44064, y: 10080 })),
            Some((530, sim::Pos { x: 46944, y: 7008 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((530, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((532, sim::Pos { x: 44832, y: 12192 })),
            Some((533, sim::Pos { x: 47904, y: 7200 })),
            Some((534, sim::Pos { x: 44064, y: 9120 })),
            Some((414, sim::Pos { x: 45600, y: 14688 })),
            Some((415, sim::Pos { x: 48288, y: 14688 })),
            Some((417, sim::Pos { x: 45984, y: 13152 })),
            Some((418, sim::Pos { x: 45984, y: 6816 })),
            Some((419, sim::Pos { x: 44064, y: 8160 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((427, sim::Pos { x: 49440, y: 12384 })),
            Some((427, sim::Pos { x: 48864, y: 7200 })),
            Some((427, sim::Pos { x: 50400, y: 11040 })),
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
                    scout_to: sim::Pos { x: 47928, y: 2712 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 47928, y: 5112 },
                    sim::Pos { x: 50328, y: 5112 },
                    sim::Pos { x: 50328, y: 2712 },
                    sim::Pos { x: 47928, y: 2712 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((415, sim::Pos { x: 48672, y: 6240 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 49056, y: 2592 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50592, y: 2784 })),
            Some((423, sim::Pos { x: 51360, y: 672 })),
            Some((424, sim::Pos { x: 51552, y: 2592 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((437, sim::Pos { x: 49056, y: 3552 })),
            Some((437, sim::Pos { x: 48096, y: 2784 })),
            Some((437, sim::Pos { x: 51168, y: 3744 })),
            Some((438, sim::Pos { x: 52128, y: 3552 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 48096, y: 3744 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47712, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 51744, y: 4704 })),
            Some((534, sim::Pos { x: 47136, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 47712, y: 480 })),
            Some((417, sim::Pos { x: 52320, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 50784, y: 4704 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 52704, y: 4512 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 50784, y: 5664 })),
            Some((419, sim::Pos { x: 53664, y: 4128 })),
            Some((427, sim::Pos { x: 46176, y: 3552 })),
            Some((427, sim::Pos { x: 45792, y: 672 })),
            Some((427, sim::Pos { x: 54432, y: 1248 })),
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
            Some((525, sim::Pos { x: 48288, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((520, sim::Pos { x: 53280, y: 1248 })),
            Some((525, sim::Pos { x: 51168, y: 288 })),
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
                    scout_to: sim::Pos { x: 23544, y: 64152 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 20640, y: 62880 },
                },
                square: [
                    sim::Pos { x: 23544, y: 61752 },
                    sim::Pos { x: 21144, y: 61752 },
                    sim::Pos { x: 21144, y: 64152 },
                    sim::Pos { x: 23544, y: 64152 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21600, y: 60576 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 19680, y: 62880 })),
            Some((425, sim::Pos { x: 21600, y: 64416 })),
            Some((425, sim::Pos { x: 19488, y: 61920 })),
            Some((437, sim::Pos { x: 23328, y: 63456 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((437, sim::Pos { x: 23520, y: 60768 })),
            Some((437, sim::Pos { x: 19680, y: 63840 })),
            Some((438, sim::Pos { x: 24096, y: 62304 })),
            Some((522, sim::Pos { x: 20640, y: 64800 })),
            Some((526, sim::Pos { x: 18720, y: 62880 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((531, sim::Pos { x: 17568, y: 58848 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((532, sim::Pos { x: 18912, y: 60960 })),
            Some((532, sim::Pos { x: 24480, y: 61344 })),
            Some((532, sim::Pos { x: 18528, y: 61920 })),
            Some((534, sim::Pos { x: 18720, y: 63840 })),
            Some((534, sim::Pos { x: 25056, y: 62304 })),
            Some((531, sim::Pos { x: 17760, y: 62880 })),
            Some((534, sim::Pos { x: 25440, y: 61344 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60384 })),
            Some((534, sim::Pos { x: 26016, y: 62304 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22176, y: 65376 })),
            Some((417, sim::Pos { x: 19680, y: 64800 })),
            Some((418, sim::Pos { x: 21600, y: 59616 })),
            Some((418, sim::Pos { x: 18912, y: 60000 })),
            Some((418, sim::Pos { x: 17952, y: 60960 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 17568, y: 61920 })),
            Some((418, sim::Pos { x: 17952, y: 60000 })),
            Some((418, sim::Pos { x: 16992, y: 59808 })),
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

/// **The nineteenth's pins**, row for row with [`NINETEENTH_ROWS`]: item
/// 5126, as found (runs 2258 to 2265, 2026-12-08), each row's score against
/// its run's take to its last state. The `// runNNNN: row R` line over each
/// entry is what `repin_held.py` keys on, by its run (`REPLAYED`): the
/// first battery's table holds the same row numbers. The original closed
/// rows 40, 60, 80 and 100 early (on 15333, 6062, 7260 and 5280); rows 0,
/// 20, 120 and 140 ran to 24,000. **One of eight whole as found**: row 100
/// (Great Lakes) agrees on all twelve lines on every state. Row 80 holds
/// nine lines whole and parts on ammo on 3563, units and leaders on 3578.
/// The other six part between 3585 and 8376: row 0 on units and groups on
/// 3585, row 20 on leaders on 8376, row 40 on ammo on 4134, row 60 on five
/// lines on 5815, row 120 on units and groups on 4852, row 140 on leaders
/// on 5957. Ours' game is over before the original's close on row 40
/// (9671, the original 15333).
pub(crate) const NINETEENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2258: row 0
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                3585, 3668, 24001, 9365, 16090, 3585, 3586, 3664, 3701, 16252, 3651, 3586,
            ],
            first: &[
                ("units", (3585, Some(2358939318), 1327862479)),
                ("builds", (3640, Some(797611493), 4088829913)),
                ("ammo", (8110, Some(1), 51579920)),
                ("deaths", (8523, Some(1), 2801933528)),
                ("groups", (3585, Some(1825702610), 1463485251)),
                ("guys", (3586, Some(4207211516), 180417462)),
                ("leaders", (3598, Some(3182418229), 3269646773)),
                ("cities", (3701, Some(1272668303), 1217880206)),
                ("items", (3824, Some(4072875778), 4075759364)),
                ("goods", (3651, Some(2143485657), 1705180881)),
                ("world", (3586, Some(3192501404), 3186996380)),
            ],
            over: None,
        },
        // Item 5140: 3585 → 4526 (eleven lines whole; leaders part on
        // 4526). Who=3's Scout `3/0`, its rings and region empty on 3584,
        // asks `think_civilian_transport`, whose best cells tie at 8:
        // (38, 25) and (46, 26). The original walks `Regions` by number
        // and keeps the first, (46, 26); ours walked its loader's order
        // (`docs/RECGAME.md` §57). Groups record 194's `ox`, `oy` 29568,
        // 19584 → 35712, 20352, theirs'; groups 1825702610 → 1463485251
        // on 3585, theirs' sum. Item 5171: 4526 → whole, 24,001 of 24,001
        // on every line. `Leader::compute_sites` walks `Regions` by number
        // and a zero-scoring candidate takes the last empty slot: who=3's
        // new site on 4526 is region 3's (43, 18), theirs', where ours'
        // index walk left region 2's (8, 12) (run2355, leaders range 436,
        // record 3; `docs/RECGAME.md` §60); leaders 3661945615 →
        // 1193859897 on 4526, theirs' sum.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2259: row 20
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                8583, 8605, 24001, 17982, 19086, 8603, 8584, 8376, 8701, 22314, 8697, 8585,
            ],
            first: &[
                ("units", (8583, Some(1225491555), 4081287815)),
                ("builds", (8605, Some(1920797312), 2122188924)),
                ("ammo", (8587, Some(1085088368), 3584106978)),
                ("deaths", (8583, Some(889592359), 885201446)),
                ("groups", (8603, Some(3054643907), 3168152252)),
                ("guys", (8584, Some(656102905), 2923189294)),
                ("leaders", (8376, Some(653464053), 1640174066)),
                ("cities", (8701, Some(710705454), 656507181)),
                ("items", (9408, Some(3262778630), 3427010731)),
                ("goods", (8697, Some(164215133), 368949599)),
                ("world", (8585, Some(1419364646), 1312671702)),
            ],
            over: None,
        },
        // Item 5137: 8376 → none, every line 24,001 of 24,001; the census's
        // meeting ors each ally's bit in at its own turn of the loop
        // (`plan_strategy@006b9620:212`–`218`, `docs/RECGAME.md` §38.4).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2260: row 40
    Some(super::held_out::FirstScore {
        last: Some(15333),
        found: super::held_out::Score {
            states: 15334,
            agreed: [
                4476, 4483, 15334, 4416, 4483, 4460, 4477, 4481, 4486, 13534, 4600, 4477,
            ],
            first: &[
                ("units", (4476, Some(1197878210), 1767909904)),
                ("builds", (4483, Some(824335105), 3117177594)),
                ("ammo", (4134, Some(2422455903), 3603414672)),
                ("deaths", (4483, Some(2139509756), 2910540799)),
                ("groups", (4460, Some(3278569108), 3083402792)),
                ("guys", (4477, Some(3345496416), 1961638835)),
                ("leaders", (4481, Some(3600184363), 3745936607)),
                ("cities", (4486, Some(1809249623), 1752102231)),
                ("items", (4636, Some(3892448621), 3915517301)),
                ("goods", (4557, Some(2572363874), 1458645154)),
                ("world", (4477, Some(3042622985), 124698214)),
            ],
            over: Some(9671),
        },
        // Item 5136 (`docs/RECGAME.md` §38.3, `launch::BAY_FLOAT_LANDS`):
        // the Carrack's round at heading 283 leaves from the original's
        // truncated single; ammo 4,416 -> 4,478, the first parting 4134
        // (ammo) -> 4460 (groups). Item 5144 (`docs/RECGAME.md` §40):
        // who=7 army 6's push onto army 2's emptied slot 5 unlinks army 2,
        // so record 453 is army 6's; groups 4,460 -> 5,151 agreeing, the
        // first parting 4460 (groups) -> 4577 (units and groups). Item 5147
        // (`docs/RECGAME.md` §39.1), merged with 5144: army 7/6 closes on
        // 4569 and army 2, unlinked on slot 5, takes record 453 at its
        // normalize; units 4,632 -> 5,140, groups 5,151 -> 5,154 agreeing,
        // the first parting 4577 (units and groups) -> 5138 (units, builds,
        // ammo). Item 5153 (`docs/RECGAME.md` §40.1): who=4's capital counts
        // the Goths' grafted General (`0x39`) inside, not the `0x36` line,
        // so its attack is 90 and it takes `2/28` on 5137; units 5,140 ->
        // 6,721 agreeing, the first parting 5138 (units, builds, ammo) ->
        // 6721 (units). Re-pinned by the driver on the merged tree (161 §2):
        // item 5151's spellcaster rule met 5153's at the merge, units 6,721 ->
        // 9,056 agreeing, the first parting 6721 -> 7286 (units, guys).
        // Item 5159 (`docs/RECGAME.md` §48): a newborn's figures seat
        // `last_angle` at `INITIAL` (5155's build), and a snap writes it
        // on the trackless crew too (row 112 of the eighteenth whole);
        // units and guys 9,056 -> 9,057 agreeing, the first parting 7286
        // (units, guys) -> 8040 (builds). Item 5169 (`docs/RECGAME.md`
        // §56): a building made mid-walk is reached only ahead of the
        // cursor, so who=5's `5/2073`, handed to who=1 as `1/2042` on
        // 8039, keeps the swap's `0x4000` to 8040 (`build_masks` ours
        // 0x1100 -> 0x5100, theirs 0x5100); every line 15,334 of 15,334
        // agreeing, the game whole.
        moved: Some(super::held_out::Score {
            states: 15334,
            agreed: [15334; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2261: row 60
    Some(super::held_out::FirstScore {
        last: Some(6062),
        found: super::held_out::Score {
            states: 6063,
            agreed: [
                5815, 5819, 6063, 5815, 5817, 5822, 5815, 5815, 5815, 6063, 6063, 5816,
            ],
            first: &[
                ("units", (5815, Some(3746579952), 300967629)),
                ("builds", (5819, Some(1836715569), 2859994672)),
                ("ammo", (5815, Some(4173856992), 1498153387)),
                ("deaths", (5817, Some(280463757), 687901070)),
                ("groups", (5822, Some(2544364280), 3304123155)),
                ("guys", (5815, Some(2003120661), 2781950532)),
                ("leaders", (5815, Some(1363187006), 5084480)),
                ("cities", (5815, Some(747338197), 884635870)),
                ("world", (5816, Some(2864462623), 6830972)),
            ],
            over: Some(6062),
        },
        // Item 5135 (the caravan's partner walk goes leader by leader,
        // `docs/RECGAME.md` §38.1): every line 6,063 of 6,063, the game
        // whole; the first parting 5815 (units, ammo, guys, leaders,
        // cities) -> none, and ours' end 6062 -> none.
        moved: Some(super::held_out::Score {
            states: 6063,
            agreed: [6063; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2262: row 80
    Some(super::held_out::FirstScore {
        last: Some(7260),
        found: super::held_out::Score {
            states: 7261,
            agreed: [
                7260, 7261, 7261, 7257, 7261, 7261, 7261, 7260, 7261, 7261, 7261, 7261,
            ],
            first: &[
                ("units", (3578, Some(3244619428), 637662880)),
                ("ammo", (3563, Some(3336263149), 2684377186)),
                ("leaders", (3578, Some(3080007132), 3722325470)),
            ],
            over: None,
        },
        // Item 5134: the Royal Mameluke's two `CHAR_ATTACKWALK` pivot rows
        // (run2283's packet; parked 4559a) take ammo record 6's launch on
        // 3563 to theirs, and every line agrees to the original's close.
        moved: Some(super::held_out::Score {
            states: 7261,
            agreed: [7261; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2263: row 100
    Some(super::held_out::FirstScore {
        last: Some(5280),
        found: super::held_out::Score {
            states: 5281,
            agreed: [5281; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2264: row 120
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                4852, 5037, 24001, 8340, 10544, 4852, 5011, 5037, 5153, 5789, 5334, 5012,
            ],
            first: &[
                ("units", (4852, Some(4136562601), 2622342448)),
                ("builds", (5012, Some(2781370180), 2069452605)),
                ("ammo", (5402, Some(3574795112), 583538280)),
                ("deaths", (5907, Some(1), 2135956088)),
                ("groups", (4852, Some(216074938), 2383415641)),
                ("guys", (5011, Some(2585516879), 4039891780)),
                ("leaders", (5012, Some(2733430816), 2164512792)),
                ("cities", (5153, Some(59282195), 1418433554)),
                ("items", (5789, Some(960172338), 965939510)),
                ("goods", (5334, Some(1223759154), 2429752562)),
                ("world", (5012, Some(2460778845), 2458026333)),
            ],
            over: None,
        },
        // Item 5139: 4852 → 11497 (units, groups, guys and world); the
        // script's idle Citizen is on the map (`is_on_map`, so `6/26`
        // aboard `6/33` is none) and `unit_move_order@009f71a0` moves it in
        // a group of its own (`docs/RECGAME.md` §44); units 4,852 →
        // 11,497 agreeing, walls 24,001, items 5,789 → 23,551.
        // Item 5157: 11497 → 23930 (ten lines whole; units and guys part
        // on 23930). Who=5 army 2 lists nobody on index 0 and counts army
        // 5's `[79, 105, 106]`; its 11496 tick's `Army::do_forming@006f43c0`
        // walks the counted record, claims it (`army` 5 → 2) and moves it
        // to the muster (`docs/RECGAME.md` §45); groups 2402207717 →
        // 1969407993 on 11497, theirs' sum.
        // Item 5167: 23930 → whole, 24,001 of 24,001 on every line.
        // Who=2's `2/113` and `2/122`, pushed by the Trebuchet `2/149` and
        // re-typed TI 84 → 98 by `gain_tech` on 23929, read `guy_flags` 16
        // in theirs, 18 in ours: `Guy::init_real@005db6b0:161` zeroes the
        // push's `0x2` (`docs/RECGAME.md` §54); units 1640348259 →
        // 2702359135 on 23930, theirs' sum.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2265: row 140
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                6433, 6433, 24001, 13090, 11319, 6469, 6433, 5957, 6708, 8397, 6660, 6438,
            ],
            first: &[
                ("units", (6433, Some(3521969329), 1816001702)),
                ("builds", (6433, Some(4175318254), 1702776042)),
                ("ammo", (6442, Some(2171472500), 2996046617)),
                ("deaths", (6666, Some(581504243), 1)),
                ("groups", (6469, Some(3553932979), 3053696643)),
                ("guys", (6433, Some(247199261), 1621358098)),
                ("leaders", (5957, Some(1708855651), 3136491877)),
                ("cities", (6708, Some(2346624917), 2346755989)),
                ("items", (6794, Some(13637038), 7869866)),
                ("goods", (6584, Some(4242478905), 3654227765)),
                ("world", (6438, Some(457949045), 140820258)),
            ],
            over: None,
        },
        // Item 5138: the attrition arms meet the ground's owner (seat 7's
        // Citizen on seat 6's ground, 5956); leaders 5957 -> whole, ten
        // lines whole, units and guys part on 9055. Item 5149: an upgrade
        // seats guy 0 on its point (seat 4's Galley 4/53 to Carrack on
        // 9055, `docs/RECGAME.md` §42); units and guys 23,994 -> 24,001,
        // the game whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The nineteenth's line**: the games whole of those taken, and the
/// games taken, from [`NINETEENTH_SCORES`] alone. Item 5126: (0, 0) ->
/// (1, 8), all eight taken and pinned as found. Item 5135: (1, 8) ->
/// (2, 8), row 60 whole (the caravan's partner walk goes leader by
/// leader, `docs/RECGAME.md` §38.1). Item 5134: (2, 8) -> (3, 8), row 80
/// whole (the Royal Mameluke's walking release, §38.2). Item 5137: (3, 8)
/// -> (4, 8), row 20 whole (the census's meeting reads the ally mask as it
/// grows, §38.4). Item 5149: (4, 8) -> (5, 8), row 140 whole (an
/// upgrade seats the figure on its point, `docs/RECGAME.md` §42). Item
/// 5167: (5, 8) -> (6, 8), row 120 whole (a re-type clears the push's
/// turn, §54). Item 5169: (6, 8) -> (7, 8), row 40 whole (a building made
/// mid-walk is reached only ahead of the cursor, §56). Item 5171: (7, 8)
/// -> (8, 8), row 0 whole (the site sweep walks the regions by number,
/// §60).
pub(crate) const NINETEENTH_LINE: (usize, usize) = (8, 8);

/// **The nineteenth battery** (item 5126; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 0 by
/// run) read it as they read the eighteen. Item 5126 mints every file; row
/// `k` is `run2258 + k`.
pub(crate) const NINETEENTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, nineteenth",
    item: 5126,
    run: 2258,
    runs: &[],
    items: &[],
    table: &HELD_OUT_NINETEENTH,
    scores: &NINETEENTH_SCORES,
    scores_name: "NINETEENTH_SCORES",
    line: NINETEENTH_LINE,
    frames: NINETEENTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`NINETEENTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&NINETEENTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{NINETEENTH_FRAMES}.rcx",
            NINETEENTH.item_of(k),
            NINETEENTH_ROWS[k]
        )
    }

    /// **The nineteenth declaration** (item 5126's first act, before any
    /// file): each row of [`NINETEENTH_ROWS`] with [`NINETEENTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`NINETEENTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`NINETEENTH_HUMANS`]. `RON_HELD_OUT_PRINT=19`
    /// prints both tables as Rust.
    #[test]
    fn the_nineteenth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "19");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in NINETEENTH_ROWS.iter().enumerate() {
            let c = seated_page(&d.roster, &d.lobbies, row, &NINETEENTH_EIGHTS, 2)
                .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                NINETEENTH_EIGHTS.teams.to_vec(),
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
                (NINETEENTH_EXTENTS[k], NINETEENTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, NINETEENTH_ROUND_LAST);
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
            let want = &HELD_OUT_NINETEENTH[k];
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
                Ok(NINETEENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_NINETEENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const NINETEENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 0's eight are the nineteenth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the first
    /// battery's, whose rows these are at another size. Row 160, the ninth
    /// of residue 0 now that `Start:` counts 164, is past the rule's eight
    /// and in neither.
    #[test]
    fn residue_0_s_eight_are_the_nineteenth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 20 * j).collect();
        assert_eq!(NINETEENTH_ROWS.to_vec(), rule);
        const { assert!(crate::diff::START_LOBBIES > 160, "row 160 stands") };
        for (k, h) in HELD_OUT_NINETEENTH.iter().enumerate() {
            assert_eq!(h.row, NINETEENTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::FIRST.table[k].row,
                "the first battery's row {k}"
            );
        }
    }

    /// **The nineteenth's files are minted** (item 5126): opt-in by
    /// `RON_NINETEENTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_NINETEENTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`NINETEENTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_nineteenth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_NINETEENTH_DRAFTS"),
            std::env::var_os("RON_NINETEENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_NINETEENTH_DRAFTS and RON_NINETEENTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in NINETEENTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, NINETEENTH_ROUND_LAST),
                Ok(NINETEENTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &NINETEENTH_HUMANS[k],
                NINETEENTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, NINETEENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The nineteenth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`NINETEENTH_FRAMES`].
    #[test]
    fn the_nineteenth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_NINETEENTH.iter().enumerate() {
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
                    &NINETEENTH_HUMANS[k],
                    NINETEENTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (NINETEENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 0 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_0() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[0]);
    }

    /// Single-row score pin for row 20 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_20() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[1]);
    }

    /// Single-row score pin for row 40 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_40() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[2]);
    }

    /// Single-row score pin for row 60 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_60() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[3]);
    }

    /// Single-row score pin for row 80 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_80() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[4]);
    }

    /// Single-row score pin for row 100 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_100() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[5]);
    }

    /// Single-row score pin for row 120 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_120() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[6]);
    }

    /// Single-row score pin for row 140 (split for parallel gate scheduling).
    #[test]
    fn the_nineteenth_held_out_games_score_as_pinned_row_140() {
        super::super::held_out::tests::games_score_rows_as_pinned(&NINETEENTH, &[7]);
    }

    /// **The nineteenth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_nineteenth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&NINETEENTH);
    }
}
