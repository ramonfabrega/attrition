//! **Parity held out, eighteenth** (item 5103; DECISIONS 178 §5): residue
//! 12's rows, the last of the row rule, on the Huge map with eight seats,
//! four teams of two, the fifteenth's length and human; Ramon's word of
//! 2026-12-07 ("huge map makes sense / eight seats"). Nothing on disk
//! before it plays more than four seats past state 0. Declared whole, eight
//! rows, before any file: [`EIGHTEENTH_ROWS`]. Every row's lobby holds two
//! seats of its own and takes all six of item 5100's Huge additions, and
//! every row builds in this crate's map chain at 90 by 90, so none stands
//! refused.

use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The eighteenth's rows** (item 5103): residue 12's rows of
/// `lobbies_on_disk`, every one of them (one Nile Delta, three East Indies,
/// two Great Sahara, two Great Lakes), each with [`EIGHTEENTH_EIGHTS`] on
/// the page.
pub(crate) const EIGHTEENTH_ROWS: [usize; 8] = [12, 32, 52, 72, 92, 112, 132, 152];

/// **The eighteenth's additions**: the Huge map (`MAP_SIZE` 5, 90 by 90);
/// the six nations item 5100's Huge lobbies add
/// ([`ADDED_TRIBES`](super::start::by_size::ADDED_TRIBES): Americans,
/// Indians, Germans, French, Chinese, Egyptians), in that seat order; the
/// first four seats on the sixteenth's two teams (the human and the first
/// added computer team 0, the row's computer and the second team 1), and
/// the four after them on teams 2, 3, 2, 3. Every row's lobby holds two
/// seats, so every row takes all six.
pub(crate) const EIGHTEENTH_EIGHTS: Fours = Fours {
    size: 5,
    tribes: &super::start::by_size::ADDED_TRIBES,
    teams: &[0, 1, 0, 1, 2, 3, 2, 3],
};

/// **The eighteenth's recordings close on frame 24,000**, as the
/// seventeenth's and the fifteenth's.
pub(crate) const EIGHTEENTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The eighteenth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const EIGHTEENTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The eighteenth's rows, as declared** (item 5103, before any file):
/// each row of [`EIGHTEENTH_ROWS`] with [`EIGHTEENTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=18`. Each is played to
/// [`EIGHTEENTH_FRAMES`] with its human of [`EIGHTEENTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2205`
/// plus its place.
pub(crate) const HELD_OUT_EIGHTEENTH: [HeldOut; 8] = [
    HeldOut {
        row: 12,
        capture: "gamelog-run1098-niledelta-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0232d3218375afc6,
    },
    HeldOut {
        row: 32,
        capture: "gamelog-run1156-eastindies-british-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x87edb127bdb50c4c,
    },
    HeldOut {
        row: 52,
        capture: "gamelog-run1257-greatsahara-russian-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x3ffac7eec5a5ad26,
    },
    HeldOut {
        row: 72,
        capture: "gamelog-run1333-greatlakes-german-industrial-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6282dcb811f6f90f,
    },
    HeldOut {
        row: 92,
        capture: "gamelog-run1394-eastindies-spanish-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xad16aad10248331b,
    },
    HeldOut {
        row: 112,
        capture: "gamelog-run1490-greatlakes-german-industrial-moderate-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 5; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x1d0e48c966ce4739,
    },
    HeldOut {
        row: 132,
        capture: "gamelog-run774-eastindies-mongol-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x3c1ad57ab3909b91,
    },
    HeldOut {
        row: 152,
        capture: "gamelog-run981-greatsahara-russian-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe5d25175a92d0a50,
    },
];

/// **The eighteenth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_EIGHTEENTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`EIGHTEENTH_ROUND_LAST`].
pub(crate) const EIGHTEENTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 54072, y: 25752 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 55968, y: 23520 },
                },
                square: [
                    sim::Pos { x: 54072, y: 28152 },
                    sim::Pos { x: 56472, y: 28152 },
                    sim::Pos { x: 56472, y: 25752 },
                    sim::Pos { x: 54072, y: 25752 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 53472, y: 20832 })),
            Some((417, sim::Pos { x: 58080, y: 23904 })),
            Some((418, sim::Pos { x: 55968, y: 24864 })),
            Some((419, sim::Pos { x: 58080, y: 22944 })),
            Some((420, sim::Pos { x: 55584, y: 22560 })),
            Some((423, sim::Pos { x: 54816, y: 23904 })),
            Some((424, sim::Pos { x: 59040, y: 23904 })),
            Some((425, sim::Pos { x: 56928, y: 26208 })),
            Some((425, sim::Pos { x: 59040, y: 22944 })),
            Some((437, sim::Pos { x: 55776, y: 25824 })),
            Some((437, sim::Pos { x: 54624, y: 22944 })),
            Some((437, sim::Pos { x: 56352, y: 21408 })),
            Some((437, sim::Pos { x: 59424, y: 24864 })),
            Some((438, sim::Pos { x: 57888, y: 26592 })),
            Some((522, sim::Pos { x: 57312, y: 24864 })),
            Some((526, sim::Pos { x: 53856, y: 23904 })),
            Some((527, sim::Pos { x: 54624, y: 21984 })),
            Some((528, sim::Pos { x: 60000, y: 23904 })),
            Some((531, sim::Pos { x: 60960, y: 26400 })),
            Some((531, sim::Pos { x: 61536, y: 22560 })),
            Some((531, sim::Pos { x: 53472, y: 22752 })),
            Some((532, sim::Pos { x: 54048, y: 24864 })),
            Some((534, sim::Pos { x: 60192, y: 22944 })),
            Some((531, sim::Pos { x: 57504, y: 27552 })),
            Some((531, sim::Pos { x: 60192, y: 21984 })),
            Some((534, sim::Pos { x: 58848, y: 27168 })),
            Some((534, sim::Pos { x: 52896, y: 23904 })),
            Some((531, sim::Pos { x: 60960, y: 23904 })),
            Some((534, sim::Pos { x: 53472, y: 21792 })),
            Some((531, sim::Pos { x: 60960, y: 24864 })),
            Some((531, sim::Pos { x: 58464, y: 28128 })),
            Some((531, sim::Pos { x: 56928, y: 28512 })),
            Some((534, sim::Pos { x: 52512, y: 21600 })),
            Some((534, sim::Pos { x: 61536, y: 21600 })),
            Some((534, sim::Pos { x: 52512, y: 20640 })),
            Some((414, sim::Pos { x: 55392, y: 27360 })),
            Some((414, sim::Pos { x: 59808, y: 26976 })),
            Some((414, sim::Pos { x: 53664, y: 19872 })),
            Some((414, sim::Pos { x: 52320, y: 19680 })),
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
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21600, y: 60768 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 23136, y: 61728 })),
            Some((423, sim::Pos { x: 20640, y: 63840 })),
            Some((424, sim::Pos { x: 19680, y: 62304 })),
            Some((425, sim::Pos { x: 23520, y: 62688 })),
            Some((433, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((438, sim::Pos { x: 23520, y: 60768 })),
            Some((522, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 24096, y: 61728 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 19680, y: 64224 })),
            Some((529, sim::Pos { x: 18912, y: 61344 })),
            Some((530, sim::Pos { x: 18720, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((532, sim::Pos { x: 24480, y: 62688 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25440, y: 62304 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((534, sim::Pos { x: 25440, y: 60192 })),
            Some((534, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 18912, y: 60384 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((419, sim::Pos { x: 18528, y: 59424 })),
            Some((427, sim::Pos { x: 23328, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((427, sim::Pos { x: 23712, y: 58848 })),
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
            Some((523, sim::Pos { x: 48288, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((523, sim::Pos { x: 51168, y: 288 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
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
            Some((524, sim::Pos { x: 23136, y: 63648 })),
            Some((526, sim::Pos { x: 18720, y: 62304 })),
            Some((527, sim::Pos { x: 20640, y: 64800 })),
            Some((528, sim::Pos { x: 24480, y: 62688 })),
            Some((527, sim::Pos { x: 18912, y: 61344 })),
            Some((447, sim::Pos { x: 22560, y: 59424 })),
            Some((520, sim::Pos { x: 19680, y: 60384 })),
            Some((524, sim::Pos { x: 24096, y: 63648 })),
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
            Some((523, sim::Pos { x: 48288, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((447, sim::Pos { x: 47904, y: 3936 })),
            Some((523, sim::Pos { x: 51168, y: 288 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 46944, y: 3744 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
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

/// **The eighteenth's pins**, row for row with [`EIGHTEENTH_ROWS`]: item
/// 5103, as found (runs 2205 to 2212, 2026-12-07), each row's score against
/// its run's take to its last state; the `// runNNNN: row R` line over each
/// entry is what `repin_held.py` keys on. The original closed rows 32, 52,
/// 72, 112, 132 and 152 early (on 4679, 4684, 6153, 13013, 11845 and 7516);
/// rows 12 and 92 ran to 24,000. **One of eight whole as found**: row 152
/// agrees on all twelve lines on every state. The three East Indies rows
/// (32, 92, 132) part on units at state 0, item 5101's line, and on every
/// other line but walls later (from 3670, 3503 and 1134); item 5101, merged
/// before item 5103's gate, takes all three off state 0 (each row's
/// `moved`: first parting 3670, 3503 and 1134), none whole. Row 12 (Nile
/// Delta) agrees on every line to 12279 and parts on units on 12280; row 52
/// parts on world on 2637, row 72 on units and leaders on 5254, row 112 on
/// ammo on 8043 (units and leaders on 8090). Ours' game is over before the original's
/// close on rows 72 (6061, the original 6153) and 112 (12544, the original
/// 13013). Item 5112 (`docs/RECGAME.md` §34) gives the Air Defense Gun its
/// launch row: row 112's `moved` parts first on units on 8696 (ammo 8043 →
/// 8698, units and leaders 8090 → 8696 and 8701), ours' end 12544 → 12864.
/// Item 5114 (`docs/RECGAME.md` §36) has a computer's units-only search
/// walk buildings too: row 12's `moved` is whole, 24,001 of 24,001 states
/// on all twelve lines (units 12,280 → 24,001, `6/25`'s `near_o` on 12280).
pub(crate) const EIGHTEENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2205: row 12
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12280, 12292, 24001, 12488, 20099, 12397, 12282, 12293, 12551, 24001, 13042, 12282,
            ],
            first: &[
                ("units", (12280, Some(3577975538), 824742817)),
                ("builds", (12292, Some(3659579507), 2610938470)),
                ("ammo", (12285, Some(550309165), 1)),
                ("deaths", (12360, Some(2102663887), 1853951133)),
                ("groups", (12334, Some(2480807120), 3096386769)),
                ("guys", (12282, Some(609604738), 1938871618)),
                ("leaders", (12283, Some(2716039845), 1735162531)),
                ("cities", (12476, Some(804881389), 731808747)),
                ("goods", (13042, Some(717009598), 4038898398)),
                ("world", (12282, Some(2628370727), 1953153895)),
            ],
            over: None,
        },
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2206: row 32
    Some(super::held_out::FirstScore {
        last: Some(4679),
        found: super::held_out::Score {
            states: 4680,
            agreed: [
                0, 3683, 4680, 3671, 3676, 3673, 3671, 3670, 3691, 3959, 3782, 3681,
            ],
            first: &[
                ("units", (0, Some(649169129), 2281731070)),
                ("builds", (3673, Some(2167868797), 1970474360)),
                ("ammo", (3671, Some(1594334426), 2380373392)),
                ("deaths", (3676, Some(76242583), 144531096)),
                ("groups", (3671, Some(3485112039), 3030161384)),
                ("guys", (3671, Some(4026302530), 1192919106)),
                ("leaders", (3670, Some(3494721409), 465319807)),
                ("cities", (3677, Some(1682892812), 2348214287)),
                ("items", (3959, Some(4193719680), 4199486852)),
                ("goods", (3782, Some(1320886483), 2615943299)),
                ("world", (3681, Some(1548341335), 1545588823)),
            ],
            over: None,
        },
        // Item 5101 (merged at item 5103's gate: a dead herd keeps its
        // number, and `WData.down_who` is a short, the eight-seat rows):
        // units 0 -> 3,670, first parting 0 -> 3670 (units and leaders).
        // Item 5109 (`check_hit` finds the shooter like any unit,
        // `docs/RECGAME.md` §32): every line 4,680 of 4,680, the game whole.
        moved: Some(super::held_out::Score {
            states: 4680,
            agreed: [4680; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2207: row 52
    Some(super::held_out::FirstScore {
        last: Some(4684),
        found: super::held_out::Score {
            states: 4685,
            agreed: [
                3315, 3355, 4685, 3343, 3343, 3345, 3343, 3343, 3361, 3764, 4085, 2637,
            ],
            first: &[
                ("units", (3315, Some(3329311817), 530924625)),
                ("builds", (3352, Some(324207569), 2449081361)),
                ("ammo", (3343, Some(2547964482), 4207663481)),
                ("deaths", (3343, Some(113206629), 3632830753)),
                ("groups", (3345, Some(941062654), 2604889369)),
                ("guys", (3343, Some(2288811808), 3450287613)),
                ("leaders", (3343, Some(4035140653), 4012793071)),
                ("cities", (3361, Some(1320211363), 1727452070)),
                ("items", (3603, Some(3813367308), 3721092612)),
                ("goods", (3559, Some(2571738214), 2701499496)),
                ("world", (2637, Some(2940976891), 3055140636)),
            ],
            over: None,
        },
        // Item 5111 (`docs/RECGAME.md` §33): a city's close re-masks every
        // other city whole; world 2,637 -> 3,343, the first parting 2637
        // (world) -> 3315 (units). Item 5119 (`docs/RECGAME.md` §33.1):
        // the Russian Cossack arm reads `has_tribe_bonus(0xd)` live; units
        // 3,315 -> 4,685, the game whole on all twelve lines.
        moved: Some(super::held_out::Score {
            states: 4685,
            agreed: [4685; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2208: row 72
    Some(super::held_out::FirstScore {
        last: Some(6153),
        found: super::held_out::Score {
            states: 6154,
            agreed: [
                5254, 5260, 6154, 5255, 5258, 5277, 5255, 5254, 5282, 5834, 5742, 5258,
            ],
            first: &[
                ("units", (5254, Some(484536694), 358773072)),
                ("builds", (5260, Some(103890592), 2631155347)),
                ("ammo", (5255, Some(275372648), 2283723314)),
                ("deaths", (5258, Some(2197533798), 2775954537)),
                ("groups", (5275, Some(2191892058), 1278123503)),
                ("guys", (5255, Some(498234691), 3093197841)),
                ("leaders", (5254, Some(118177947), 3216195737)),
                ("cities", (5262, Some(150999898), 420746075)),
                ("items", (5834, Some(2323064655), 2253858631)),
                ("goods", (5742, Some(3542048695), 2388615079)),
                ("world", (5258, Some(1273470552), 2570624579)),
            ],
            over: Some(6061),
        },
        // Item 5109 (`check_hit` finds the shooter like any unit,
        // `docs/RECGAME.md` §32): units 5,254 -> 5,611, first parting 5254
        // -> 5611 (units and groups); items whole; ours' end 6061 -> 6138.
        // Item 5121 (the muster's enemy search keeps the last of a tie,
        // `docs/RECGAME.md` §32.2): every line 6,154 of 6,154, whole; first
        // parting 5611 (units and groups) -> none; ours' end 6138 -> none.
        moved: Some(super::held_out::Score {
            states: 6154,
            agreed: [6154; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2209: row 92
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                0, 8727, 24001, 8897, 8786, 6979, 8757, 8756, 8796, 14855, 8879, 4211,
            ],
            first: &[
                ("units", (0, Some(984888535), 2617450476)),
                ("builds", (8727, Some(364489780), 149531120)),
                ("ammo", (8757, Some(2061775125), 1873486246)),
                ("deaths", (8786, Some(626096012), 528316299)),
                ("groups", (6979, Some(305559799), 2888464810)),
                ("guys", (8757, Some(3457123278), 1034917260)),
                ("leaders", (8631, Some(2521170127), 3699441960)),
                ("cities", (8796, Some(4100719093), 3687842290)),
                ("items", (11090, Some(13504072), 59641432)),
                ("goods", (8879, Some(3718663461), 808799541)),
                ("world", (3503, Some(135158862), 2534497391)),
            ],
            over: None,
        },
        // Item 5101 (merged at item 5103's gate): units 0 -> 7,030; the
        // first parting 0 -> 3503 (world). Item 5111 (`docs/RECGAME.md`
        // §33), a city's close re-masking every other city whole: world
        // 4,211 -> 8,788, the first parting 3503 (world) -> 6979 (groups).
        // Item 5120 (§37), a building pushed again onto an army's emptied
        // slot equals its record: groups 6,979 -> 8,787, units 7,030 ->
        // 8,726, the first parting 6979 (groups) -> 8631 (leaders).
        // Item 5129 (§37.1), the Armageddon count shutting who=7's nuke on
        // 8630 (1 + 58 against 60): leaders 8,756 -> 10,447, units 8,726 ->
        // 10,438, groups 8,787 -> 10,438, builds 8,727 -> 10,473, world
        // 8,788 -> 10,440, the first parting 8631 (leaders) -> 8801 (builds).
        // Item 5128's dock arm (§35.4), merged at item 5129's gate: builds
        // 10,473 -> 10,476, its first 8801 -> 10456; the row's first parting
        // 8801 (builds) -> 10438 (units, groups).
        // Item 5131 (§37.2), a pool slot two armies list is the linked
        // army's record: units and groups 10,438 -> 10,439, leaders 10,447
        // -> 10,449, world 10,440 -> 10,439; the first parting 10438 (units,
        // groups) -> 10439 (units, groups, guys, world).
        // Item 5133 (§37.3), an unlinked army's join lands in the index's
        // record: the first parting stays 10439; past it builds 10,460 ->
        // 10,464, ammo 10,608 -> 10,563, deaths 11,274 -> 10,446, cities
        // 10,503 -> 10,476, items 23,997 -> 23,992, goods 10,865 -> 11,054.
        // Item 5141 (§37.4), an unlinked army's joiner walks to the index's
        // record's first member: units, groups and guys 10,439 -> 10,469,
        // world 10,439 -> 10,474, builds 10,464 -> 10,477, ammo 10,563 ->
        // 10,531, deaths 10,446 -> 10,492, leaders 10,449 -> 10,478, cities
        // 10,476 -> 10,501, goods 11,054 -> 10,785; the first parting 10439
        // -> 10469 (units, groups, guys, world).
        // Item 5143 (§39), an unlinked army defers to a closed army's newer
        // record on its index: units, groups and guys 10,469 -> 10,477,
        // world 10,474 -> 10,480, builds 10,477 -> 10,480, ammo 10,531 ->
        // 10,538, deaths 10,492 -> 10,707, leaders 10,478 -> 10,485, cities
        // 10,501 -> 10,503, items 23,992 -> 23,993, goods 10,785 -> 10,924;
        // the first parting 10469 -> 10477 (ammo, groups, guys, units).
        // Item 5147 (§39.1), an unlinked army's normalize takes the closed
        // record on its index: units 10,477 -> 11,257, groups 10,477 ->
        // 11,570, guys 10,477 -> 11,489, world 10,480 -> 11,525, builds
        // 10,480 -> 11,539, ammo 10,538 -> 11,602, deaths 10,707 -> 11,705,
        // leaders 10,485 -> 11,526, cities 10,503 -> 11,566, items 23,993 ->
        // 24,001 (whole), goods 10,924 -> 11,681; the first parting 10477
        // -> 10983 (units).
        // Item 5152 (`docs/COMBAT.md` §7.4), only a Flamethrower's blow
        // breaks a trench: units and guys 11,257 and 11,489 -> 15,733,
        // builds 11,539 -> 15,741, ammo 11,602 -> 15,923, deaths 11,705 ->
        // 16,132, groups 11,570 -> 15,778, leaders 11,526 -> 13,756, cities
        // 11,566 -> 15,749, goods 11,681 -> 18,009, world 11,525 -> 14,184;
        // the first parting 10983 -> 12621 (world).
        // Item 5156 (`docs/VISION.md` §6), a newborn is counted before its
        // disc: who=1's first CEO `1/4` lights radius 5 on 12621; world
        // 14,184 -> 14,197; the first parting 12621 (world) -> 13756
        // (leaders, world).
        // Item 5160 (`docs/RECGAME.md` §47), an assimilation's fix sees the
        // Town it makes: who=6's city 27 projects as a Town on 13756; leaders
        // 13,756 -> 13,776, world 14,197 -> 15,740, ammo 15,923 -> 15,980;
        // past the units' 15,733, deaths 16,132 -> 15,821 and items 24,001
        // (whole) -> 23,959, named falls; the first parting 13756 -> 13776
        // (leaders).
        // Item 5163 (`docs/RECGAME.md` §50), the Town keeps the Village's
        // pop: `set_type` writes no `LeaderData::pop`, so who=6's census on
        // 13775 reads 17, not 19; leaders 13,776 -> 15,741, items 23,959 ->
        // 24,001 (whole); the first parting 13776 -> 15733 (builds, guys,
        // units).
        // Item 5166 (§53), a raiding siege ship's `× 5000` is a dock's
        // alone: who=4's Battleship `4/79` weighs who=5's Auto Plant
        // `5/2018` at 5530 and keeps the Citizen `5/5` it ties on 15732;
        // units, guys, ammo, deaths, groups, leaders, cities, goods and
        // world whole (24,001), builds 15,741 -> 23,123; the first parting
        // 15733 -> 21792 (builds). Item 5170 (`docs/RECGAME.md` §58):
        // `kill_at_tile` takes a double-placed tile's sites in the chain's
        // order, head first, so who=4's Village `4/2044` keeps the `up_who`
        // 3 that `3/2002` left it on 21791 (ours took `3/2002` first and
        // left 2); builds 23,123 -> 24,001, every line 24,001 of 24,001,
        // the game whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2210: row 112
    Some(super::held_out::FirstScore {
        last: Some(13013),
        found: super::held_out::Score {
            states: 13014,
            agreed: [
                8627, 8697, 13014, 8588, 8711, 8717, 8697, 8698, 8719, 9839, 8998, 8697,
            ],
            first: &[
                ("units", (8090, Some(1536088209), 3969702114)),
                ("builds", (8697, Some(898843019), 472137675)),
                ("ammo", (8043, Some(1895796068), 1785237222)),
                ("deaths", (8711, Some(275683653), 3681920817)),
                ("groups", (8710, Some(1029274345), 2838002387)),
                ("guys", (8697, Some(2877113490), 2982166922)),
                ("leaders", (8090, Some(3938761805), 3684154447)),
                ("cities", (8715, Some(3703161768), 3461137054)),
                ("items", (9839, Some(1045824682), 1040057510)),
                ("goods", (8998, Some(1839491347), 646342803)),
                ("world", (8697, Some(2638625207), 3721345286)),
            ],
            over: Some(12544),
        },
        // Item 5112: the first parting 8043 (ammo) -> 8696 (units), the Air
        // Defense Gun's launch row. Item 5116: 8696 -> 8772 (units), the
        // sortie's air-defense search on `circle_radius[3]` cells; ours is
        // no longer over before the original's close on 13013. Item 5123:
        // 8772 -> 8890 (units, leaders), the collision scan's whole chain,
        // a wreck in its place (units agreeing 8,887 -> 8,890). Item 5127:
        // 8890 -> whole (13,014 of 13,014 on all twelve lines), a bribed
        // decoy's closed slot is no decoy, so its round in flight strikes.
        moved: Some(super::held_out::Score {
            states: 13014,
            agreed: [13014; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2211: row 132
    Some(super::held_out::FirstScore {
        last: Some(11845),
        found: super::held_out::Score {
            states: 11846,
            agreed: [
                0, 3109, 11846, 3465, 3476, 3475, 3465, 1775, 3512, 8930, 3546, 3465,
            ],
            first: &[
                ("units", (0, Some(3947756331), 1286334016)),
                ("builds", (3109, Some(1830627663), 1491151215)),
                ("ammo", (3465, Some(4202046580), 2137793033)),
                ("deaths", (3476, Some(163191632), 187243345)),
                ("groups", (3472, Some(725749458), 2045578946)),
                ("guys", (3465, Some(567117219), 1945737259)),
                ("leaders", (1134, Some(4220342679), 4236595607)),
                ("cities", (3512, Some(2088264976), 3259589849)),
                ("items", (3590, Some(1590432382), 1567363702)),
                ("goods", (3546, Some(3785376456), 269959890)),
                ("world", (3465, Some(4029890903), 1013794515)),
            ],
            over: None,
        },
        // Item 5101 (merged at item 5103's gate): units 0 -> 3,465; the
        // first parting 0 -> 1134 (leaders). Item 5113: leaders 1,775 ->
        // 3,465, the first parting 1134 -> 3109 (builds); `update_all_seen`
        // walks seat by seat and object number (`docs/RECGAME.md` §35), so
        // records 5 and 7 take `new_rares` 62, 67, 49 on 1134 as theirs.
        // Item 5118: builds 3,109 -> 3,464, the first parting 3109 -> 3153
        // (builds); `Wall::process`'s territory reveal (`docs/RECGAME.md`
        // §35.1) gives seat 1's city 2044 on seat 5's land `ever_seen` 234.
        // Item 5128: builds 3,464 -> 3,465, the first parting 3153 -> 3465
        // (units, builds, ammo, guys, world); `do_damage`'s dock arm
        // (`docs/COMBAT.md` §7.5, `docs/RECGAME.md` §35.4) gives seat 5's
        // Shipyard 2028, struck by the dead Mig 1/117's crash round,
        // `build_masks` 0x5030 on 3153.
        // Item 5132: units 3,465 -> 4,327, the first parting 3465 -> 3831
        // (ammo); `come_out`'s Oil Platform arm (`docs/RECGAME.md` §35.6)
        // puts seat 6's Citizen 36 aboard a new Freighter 247 on 3465.
        // Item 5142: ammo 4,213 -> 4,337, the first parting 3831 -> 4328
        // (units, guys, world); piece 280's `float_lands` (`docs/RECGAME.md`
        // §35.7) put seat 4's Missile Cruiser 140's node-3 missile at
        // launch_x 51207 on 3831, the original's float, not the exact 51208.
        // Item 5146: units 4,328 -> 4,873, the first parting 4328 -> 4873
        // (units), ours' game no longer over on 11773; `set_type`'s
        // `set_new_location` (`docs/RECGAME.md` §35.8) seats re-typed
        // Senator 153's guy 0 on seat 4's unit point, (13674, 26949), on 4328.
        // Item 5151: units 4,873 -> 5,336, the first parting 4873 -> 5322
        // (units); `Unit::think`'s human spellcaster turn and `do_cast`'s
        // reveal (`docs/RECGAME.md` §43) give the human's Elite Special
        // Forces 0/0 a Counterintelligence cast on 3/122 on 4872, and light
        // its half-cell (62, 164) into seat 3's fog on 4873. Re-pinned by
        // the driver on the merged tree (161 §2): item 5152's trench rule met
        // 5151's at the merge and moved the first parting 5322 -> 5339.
        // Item 5158: units 5,339 -> 7,383, the first parting 5339 -> 6405
        // (leaders); an army that lists none of its pool slot's members
        // counts and stances the record another seat holds
        // (`docs/RECGAME.md` §46): seat 6's army 7 shares army 10's group on
        // 5338, recounts 3 standard, is released and spends find_target's
        // 11 draws.
        // Item 5168: leaders 6,406 -> 7,684, the first parting 6405 -> 7684
        // (leaders), units 7,383 -> 7,745; `get_cost`'s space-race arm asks
        // `has_unbuilt_wonder`, which answers a held wonder first
        // (`docs/RECGAME.md` §55): seat 5's Supercollider repair is priced
        // 2720, a count of 8, where 2240 charged on other ticks from 6404.
        // Item 5172: leaders 7,684 -> 7,749, the first parting 7684 -> 7745
        // (units and groups, where they stood); items 11,824 -> 9,293 and
        // goods 8,306 -> 8,233, both past 7745. `has_preq(VIRTUAL_REALITY_BONUS)`
        // (`docs/RECGAME.md` §61): seat 5's Global Prosperity lifts every
        // cap to 999 and a quarter on all but knowledge from 7684.
        // Item 5173: units, builds, ammo, deaths, groups, guys, cities,
        // items, goods and world whole (11,846 of 11,846), leaders 7,749 ->
        // 11,116; the first parting 7745 -> 11116 (leaders). `get_army`'s
        // `GroupData::member(o, who, 1)` refuses a dead number
        // (`docs/RECGAME.md` §63): the dead MLRS 3/199's rocket lands on city
        // 5/2078 on the tick from 7744 and army 3/5 does not charge.
        // Item 5183: leaders 11,116 -> 11,846, the row whole (11,846 of
        // 11,846 on every line; first parting 11116 -> none). The Statue of
        // Liberty's `gain_tech` block (`docs/RECGAME.md` §67): seat 3's
        // Global Prosperity on 11116 hands the Advanced Fighter and the
        // Stealth Bomber, `discovered` 45 -> 47.
        moved: Some(super::held_out::Score {
            states: 11846,
            agreed: [11846; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2212: row 152
    Some(super::held_out::FirstScore {
        last: Some(7516),
        found: super::held_out::Score {
            states: 7517,
            agreed: [
                7517, 7517, 7517, 7517, 7517, 7517, 7517, 7517, 7517, 7517, 7517, 7517,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The eighteenth's line**: the games whole of those taken, and the
/// games taken, from [`EIGHTEENTH_SCORES`] alone. Item 5103: (0, 0) ->
/// (1, 8), all eight taken and pinned as found. Item 5109: (1, 8) ->
/// (2, 8), row 32 whole (`check_hit` finds the shooter, `docs/RECGAME.md`
/// §32). Item 5119: (2, 8) -> (3, 8), row 52 whole (the Russian Cossack
/// arm read live, `docs/RECGAME.md` §33.1). Item 5121: (3, 8) -> (4, 8),
/// row 72 whole (the muster's enemy search keeps the last of a tie,
/// `docs/RECGAME.md` §32.2). Item 5114: (4, 8) -> (5, 8), row 12 whole (a
/// computer's units-only search walks buildings too, `docs/RECGAME.md`
/// §36). Item 5127: (5, 8) -> (6, 8), row 112 whole (a bribed decoy's
/// closed slot is no decoy, `docs/RECGAME.md` §34.4). Item 5170: (6, 8)
/// -> (7, 8), row 92 whole (a double-placed tile's sites are killed in
/// the chain's order, `docs/RECGAME.md` §58). Item 5183: (7, 8) -> (8, 8),
/// row 132 whole (the Statue of Liberty's free upgrades in `gain_tech`,
/// `docs/RECGAME.md` §67).
pub(crate) const EIGHTEENTH_LINE: (usize, usize) = (8, 8);

/// **The eighteenth battery** (item 5103; DECISIONS 178 §5), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 12)
/// read it as they read the seventeen. Item 5103 mints every file; row `k`
/// is `run2205 + k`.
pub(crate) const EIGHTEENTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, eighteenth",
    item: 5103,
    run: 2205,
    runs: &[],
    items: &[],
    table: &HELD_OUT_EIGHTEENTH,
    scores: &EIGHTEENTH_SCORES,
    scores_name: "EIGHTEENTH_SCORES",
    line: EIGHTEENTH_LINE,
    frames: EIGHTEENTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`EIGHTEENTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&EIGHTEENTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{EIGHTEENTH_FRAMES}.rcx",
            EIGHTEENTH.item_of(k),
            EIGHTEENTH_ROWS[k]
        )
    }

    /// **The eighteenth declaration** (item 5103's first act, before any
    /// file): each row of [`EIGHTEENTH_ROWS`] with [`EIGHTEENTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is 90 by 90; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`EIGHTEENTH_HUMANS`]. `RON_HELD_OUT_PRINT=18`
    /// prints both tables as Rust.
    #[test]
    fn the_eighteenth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "18");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in EIGHTEENTH_ROWS.iter().enumerate() {
            let c = seated_page(&d.roster, &d.lobbies, row, &EIGHTEENTH_EIGHTS, 2)
                .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                EIGHTEENTH_EIGHTS.teams.to_vec(),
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
                (90, 90),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, EIGHTEENTH_ROUND_LAST);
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
            let want = &HELD_OUT_EIGHTEENTH[k];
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
                Ok(EIGHTEENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_EIGHTEENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const EIGHTEENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 12 is the eighteenth's rows, whole**: every row of
    /// `lobbies_on_disk` congruent to 12 modulo 20 is on the list, once, in
    /// row order, and the table is row for row with it.
    #[test]
    fn residue_12_is_the_eighteenth_s_rows() {
        let residue: Vec<usize> = (0..crate::diff::START_LOBBIES)
            .filter(|r| r % 20 == 12)
            .collect();
        assert_eq!(EIGHTEENTH_ROWS.to_vec(), residue);
        for (k, h) in HELD_OUT_EIGHTEENTH.iter().enumerate() {
            assert_eq!(h.row, EIGHTEENTH_ROWS[k], "table row {k}");
        }
    }

    /// **The eighteenth's files are minted** (item 5103): opt-in by
    /// `RON_EIGHTEENTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_EIGHTEENTH_OUT=<dir>`. The start built
    /// from each draft's header must give the rule the row's human; the
    /// packages are minted again with its orders to one round before
    /// [`EIGHTEENTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_eighteenth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_EIGHTEENTH_DRAFTS"),
            std::env::var_os("RON_EIGHTEENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_EIGHTEENTH_DRAFTS and RON_EIGHTEENTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in EIGHTEENTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, EIGHTEENTH_ROUND_LAST),
                Ok(EIGHTEENTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &EIGHTEENTH_HUMANS[k],
                EIGHTEENTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, EIGHTEENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The eighteenth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`EIGHTEENTH_FRAMES`].
    #[test]
    fn the_eighteenth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_EIGHTEENTH.iter().enumerate() {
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
                    &EIGHTEENTH_HUMANS[k],
                    EIGHTEENTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (EIGHTEENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 12 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_12() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[0]);
    }

    /// Single-row score pin for row 32 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_32() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[1]);
    }

    /// Single-row score pin for row 52 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_52() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[2]);
    }

    /// Single-row score pin for row 72 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_72() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[3]);
    }

    /// Single-row score pin for row 92 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_92() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[4]);
    }

    /// Single-row score pin for row 112 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_112() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[5]);
    }

    /// Single-row score pin for row 132 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_132() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[6]);
    }

    /// Single-row score pin for row 152 (split for parallel gate scheduling).
    #[test]
    fn the_eighteenth_held_out_games_score_as_pinned_row_152() {
        super::super::held_out::tests::games_score_rows_as_pinned(&EIGHTEENTH, &[7]);
    }

    /// **Row 72's Greyhound finds itself when its target has gone** (item
    /// 5109, `docs/RECGAME.md` §32). On 5253 who=2's Greyhound `2/52` (TI
    /// 217) fires point blank at who=5's Marine Riflemen `5/206`, which
    /// `2/20`'s round kills first in the same tick. `check_hit@00678d90`
    /// hands `find_unit` no object to leave out, so the nearest unit to the
    /// landing is `2/52` itself, and `do_damage@00678060:98`–`:100`
    /// punctures the ground. Ours left the shooter out and struck who=2's
    /// own Marine Riflemen `2/88` (TI 120): run2225's units record 88 on
    /// 5254 reads `damage` 1, `damage_frame` 5213, `damage_o` 64,
    /// `damage_who` 5 in theirs, where ours read 11, 5253, 52 and 2.
    #[test]
    fn row_72_s_greyhound_finds_itself_when_its_target_has_gone_on_5253() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(3) else {
            eprintln!("skipping: row 72's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 72's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < 5254 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        assert!(
            built.sim.unit_by_o(5, 206).is_none(),
            "5/206 has died on 5253"
        );
        let u = built.sim.unit_by_o(2, 88).expect("2/88 stands on 5254");
        let unit = &built.sim.units[u];
        let c = &unit.combat;
        assert_eq!(
            (
                unit.health,
                unit.damage_frac,
                c.damage_frame,
                c.damage_o,
                c.damage_who
            ),
            (164, 0, 5213, 64, 5),
            "2/88 on 5254, theirs' units record 88"
        );
    }

    /// **Row 72's muster keeps the last of a tie** (item 5121,
    /// `docs/RECGAME.md` §32.2). On the 5611 tick who=5's armies 2 and 4
    /// form on `5/2024`, and `Army::find_muster_spot@006f5cc0` musters at
    /// the cell of the enemy combat unit `find_unit` finds nearest the
    /// damaged element `5/2037`. who=2's Marine Riflemen `2/19` (cell
    /// (80, 50)) and `2/151` (cell (80, 49)) tie at `vector_dist` 1932, and
    /// `ObjectsData::find_unit@0065ca80` compares `<=`, so the last in walk
    /// order wins. Run2238's groups records 320 and 328 on 5611 read `ox`,
    /// `oy` (61939, 38170), cell (80, 49)'s centre plus 192 along the
    /// muster angle; ours read (61961, 38920) off (80, 50).
    #[test]
    fn row_72_s_muster_keeps_the_last_of_a_tied_enemy_on_5611() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(3) else {
            eprintln!("skipping: row 72's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 72's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < 5611 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let groups = built.sim.checksum_groups();
        let field = |record: i16, off: usize| {
            let r = groups
                .ranges
                .iter()
                .find(|r| r.record == record && r.field == "id..march")
                .expect("the group's record");
            i32::from_le_bytes(r.bytes[off..off + 4].try_into().unwrap())
        };
        // `ox`, `oy`, `o_dist` at `+0x18`, `+0x1c`, `+0x20`: bytes 0x14,
        // 0x18 and 0x1c of the walked `+0x4..` record.
        assert_eq!(
            (field(320, 0x14), field(320, 0x18)),
            (61939, 38170),
            "group 320's order point on 5611, theirs' (run2238)"
        );
        assert_eq!(
            (field(328, 0x14), field(328, 0x18), field(328, 0x1c)),
            (61939, 38170, 216),
            "group 328's order point and o_dist on 5611, theirs' (run2238)"
        );
    }

    /// **The eighteenth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_eighteenth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&EIGHTEENTH);
    }

    /// **Row 112's Airbase sees the Air Defense Gun three cells off**
    /// (item 5116, `docs/RECGAME.md` §34.1). On 8695, `(8695 + 2025) % 32
    /// == 0`, who=2's Airbase `2/2025` runs the computer's sortie. who=1's
    /// Air Defense Gun `1/2097` (21888, 19776) was finished since the
    /// phase before, 14 tiles from who=1's wonder `1/2041` (19968, 21504)
    /// and three cells (768 units) off it. `find_building@0065d260`'s
    /// circle arm walks `circle_radius[3]` cells, so the original skips the
    /// wonder (172 by the ×10 arm, out of reach) and sends the ten Biplanes
    /// to who=2's own Metropolis `2/2012` (166, 8,456 off, in reach). On
    /// 8696 each holds one `AIRPATROL` order to (63840, 30048); on 8697
    /// `2/63` is out of the base. Every units, builds, guys and world range
    /// on 8696 and 8697 against run2236's.
    #[test]
    fn row_112_s_airbase_skips_a_wonder_an_air_defense_gun_three_cells_off_guards_on_run2236() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(5) else {
            eprintln!("skipping: row 112's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run2236/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run2236's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 112's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 8696..=8697 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (1, "builds"), (6, "guys"), (11, "world")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
            // The Biplane by name, the lines aligned: who=2's unit record
            // 63, one order on 8696.
            let units = lines[0].as_ref().expect("units");
            let theirs: Vec<_> = all.iter().filter(|r| r.line == 0).collect();
            if state == 8696 {
                let k = units
                    .ranges
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.record == 63 && r.field == "who..y_internal")
                    .find(|(k, _)| theirs[*k].bytes[0] == 2)
                    .map(|(k, _)| k)
                    .expect("2/63");
                let j = (k..units.ranges.len())
                    .find(|&j| units.ranges[j].field == "orders.count")
                    .expect("2/63's orders");
                assert_eq!(
                    &theirs[j].bytes[..],
                    &[1, 0, 0, 0],
                    "2/63's orders on {state}"
                );
            }
        }
        // The gun and the wonder by name, on ours.
        let gun = built.sim.building_by_o(1, 2097).expect("1/2097");
        let (g, w) = (
            &built.sim.buildings[gun],
            &built.sim.buildings[built.sim.building_by_o(1, 2041).expect("1/2041")],
        );
        assert!(g.alive && g.active, "1/2097 stands finished");
        assert_eq!(
            (g.pos.x, g.pos.y, w.pos.x, w.pos.y),
            (21888, 19776, 19968, 21504)
        );
    }

    /// **Row 112's 8772 (item 5123, `docs/RECGAME.md` §34.2): the A7V
    /// `4/75` (TI 242, land) is refused its step on 8771 at (29666, 68156)
    /// and names the first hard collider on world cell (38, 88)'s whole
    /// chain.** The wreck `4/56` (a second A7V, dead, its disc kept) stands on
    /// that chain above `4/49` (attacking, its corner
    /// 7 against `will` 5), so the original names 56; the units' chain with
    /// the wrecks walked after it named 49. Every units, builds, guys and
    /// world range on 8771 and 8772 against run2236's, and `4/75`'s
    /// `collide_o`/`collide_who` by name.
    #[test]
    fn row_112_s_a7v_names_the_wreck_above_its_neighbour_on_the_whole_chain_on_run2236() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(5) else {
            eprintln!("skipping: row 112's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run2236/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run2236's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 112's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 8771..=8772 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (1, "builds"), (6, "guys"), (11, "world")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
        // The three by name, on ours, on 8772.
        let a7v = built.sim.unit_by_o(4, 75).expect("4/75");
        let wreck = built
            .sim
            .units
            .iter()
            .rposition(|u| u.owner == 4 && u.index == 56)
            .expect("4/56");
        let next = built.sim.unit_by_o(4, 49).expect("4/49");
        let ty = |u: usize| built.sim.units[u].ty;
        assert_eq!(ty(a7v), ty(wreck), "4/56 is an A7V too");
        assert_ne!(ty(next), ty(a7v));
        assert!(!built.sim.units[wreck].alive(), "4/56 is a wreck");
        let u = &built.sim.units[a7v];
        assert_eq!(
            (u.collide_o, u.collide_who, u.collide_frame),
            (56, 4, 8442),
            "4/75 names the wreck on 8772"
        );
    }

    /// **Row 112's 8890 (item 5127, `docs/RECGAME.md` §34.4): a bribed
    /// decoy's round in flight is a real blow.** On 8889 who=5 bribes
    /// who=2's decoy Light Tank `2/130` (run2266's packet:
    /// `SpellType::cast_bribe+0x385` calls `Unit::swap_team`, whose
    /// `Unit::close+0xbe5` writes the old slot's `unit_masks` 0x51005 →
    /// 0x51004). Its round, slot 13, lands on `5/122` in the same tick's
    /// `Objects::inc_time`, and `Object::do_damage`'s decoy head reads the
    /// closed slot's bit clear: 12 dealt, `damage_frame` 8889,
    /// `damage_o` 130. Every units and leaders range on 8889 and 8890
    /// against run2236's, and the three fields by name.
    #[test]
    fn row_112_s_bribed_decoy_s_round_strikes_5_122_on_run2236() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        let (Some(rcx), _) = paths(5) else {
            eprintln!("skipping: row 112's recording is missing");
            return;
        };
        let Some(ranges) =
            crate::testenv::experiment(&home.join("ron-golden/run2236/map-14"), "rontrace.ranges")
        else {
            eprintln!("skipping: run2236's ranges record is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 112's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
        let rules = inst.rules().expect("rules");
        let tribes = inst.tribe_defs(&rules).expect("tribes");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        let mut record = crate::trace::ranges::Record::open(&ranges).expect("the record opens");
        for state in 8889..=8890 {
            while built.sim.frame < state {
                stream.apply(built.sim.frame as i32, &mut built);
                built.sim.command().tick();
            }
            let set = record.first_of(state - 1).expect("the state's set").clone();
            let all = record.ranges(&set).expect("the set's ranges");
            let lines = crate::checksum::state::ranges(&built.sim, &look, &tribes);
            for (li, name) in [(0u8, "units"), (7, "leaders")] {
                let ours = lines[usize::from(li)].as_ref().expect(name);
                let theirs: Vec<_> = all.iter().filter(|r| r.line == li).collect();
                assert_eq!(ours.ranges.len(), theirs.len(), "{name}' ranges on {state}");
                for (k, (a, b)) in ours.ranges.iter().zip(&theirs).enumerate() {
                    assert_eq!(
                        a.bytes, b.bytes,
                        "{name} range {k} on {state}, record {} {}",
                        a.record, a.field
                    );
                }
            }
        }
        let sim = &built.sim;
        let old = sim
            .units
            .iter()
            .rposition(|u| u.owner == 2 && u.index == 130)
            .expect("2/130");
        assert!(!sim.units[old].alive(), "2/130 is closed by the bribe");
        assert!(!sim.units[old].decoy, "a closed slot is no decoy");
        let aa = sim.unit_by_o(5, 122).expect("5/122");
        let c = &sim.units[aa].combat;
        assert_eq!(
            (c.damage_frame, c.damage_o, c.damage_who),
            (8889, 130, 2),
            "5/122's overkill record names the bribed decoy's round"
        );
    }

    /// **Row 132's struck city is struck by a dead Mig's crash on 3152**
    /// (item 5124, `docs/RECGAME.md` §35.3). On 3153 seat 5's Small City
    /// `5/2028` reads `build_masks` `0x5030` in run2246's builds range
    /// 8939, ours `0x1030` (`eject_pending`, `0x4000`). The blow is the
    /// crash round of who=1's Mig `1/117` (`TypeIndex` 299, `MIG`, shot
    /// down on 3134), which comes down on (66156, 25363) on 3152 and
    /// takes 2 of 5,304 off the city. run2246's ammo line agrees on 3152,
    /// the round's `owner` and `o` with it, so theirs' blow is the same
    /// round. The attacker is no Flamethrower (`0x83`), so
    /// `do_damage@0064a480:953`'s arm cannot set the bit.
    ///
    /// **And `5/2028` is no city: it is seat 5's Shipyard** (item 5128,
    /// run2268's packet at logger frame 3152: the object's `+0x18` is
    /// `TypeIndex` 434, `SHIPYARD`, `is_list` DOCK, ANCHORAGE, SHIPYARD).
    /// `step4.py --watch` over tick 3152 names the writer: `take_damage`
    /// stores `0x1030`, then `eject_contents(1, -1, 0, 1)` from
    /// `do_damage+0x1c8c` stores `0x5030` — `:1136`'s arm, the target
    /// `is(DOCK)` and the attacker's `domain` air
    /// ([`sim::Sim::dock_struck_from_the_air`]). A mutation that drops the
    /// arm turns the last assertion red.
    #[test]
    fn row_132_s_shipyard_5_2028_defers_its_ejection_under_the_mig_1_117_s_crash_on_3152() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < 3152 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let round = built
            .sim
            .combat
            .projectiles
            .iter()
            .find(|p| p.crash.is_some() && p.landing.x == 66156 && p.landing.y == 25363)
            .copied()
            .expect("the crash round in flight on 3152");
        let sim::combat::Obj::Unit(u) = round.shooter else {
            panic!("the crash round's shooter is a unit");
        };
        let mig = &built.sim.units[u];
        let ti = mig.ty.map(|t| built.sim.tables.unit_types[t].type_index);
        assert_eq!(
            (mig.owner, mig.index, mig.alive(), ti),
            (1, 117, false, Some(299)),
            "the round's shooter is the dead Mig 1/117"
        );
        let b = built
            .sim
            .building_by_o(5, 2028)
            .expect("5/2028 stands on 3152");
        assert_eq!(built.sim.buildings[b].damage, 0, "5/2028 whole on 3152");
        let ty = built.sim.buildings[b].ty.expect("5/2028 has a type");
        let types = &built.sim.tables.build_types;
        assert_eq!(
            (
                sim::cities::build::is(types, ty, sim::cities::build::Ident::Dock),
                sim::cities::build::is(types, ty, sim::cities::build::Ident::Village),
            ),
            (true, false),
            "5/2028 is of the Dock's line (theirs' Shipyard, 434), no city"
        );
        assert!(
            !built.sim.buildings[b].eject_pending,
            "5/2028 holds no ejection on 3152"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.tick();
        assert!(
            !built
                .sim
                .combat
                .projectiles
                .iter()
                .any(|p| p.slot == round.slot && p.crash.is_some()),
            "the crash round has come down on 3152"
        );
        let bd = &built.sim.buildings[b];
        assert_eq!(
            (bd.damage, bd.construct_hits),
            (2, 5304),
            "5/2028 on 3153: struck for 2, far from `hits(0)`"
        );
        assert!(
            bd.eject_pending,
            "5/2028 on 3153: `build_masks` 0x5030 in run2246, the dock's \
             ejection deferred by an air attacker's blow"
        );
    }

    /// **Row 132's Citizen leaves its Oil Platform aboard a new Freighter
    /// on 3464** (item 5132, `docs/RECGAME.md` §35.6). On tick 3464
    /// `Group::action_alarm` ejects seat 6's Citizens from ten of its
    /// buildings; the Oil Platform `6/2031` (`TypeIndex` 422) holds the
    /// Citizen `6/36` (50, land). `Unit::come_out@00617c10`'s `617e35`
    /// arm births `current_upgrade(TRANSPORTBARGE)` at the platform —
    /// seat 6's Transport Freighter (322) — gives it the Citizen's
    /// damage (`same_damage`), sweeps it out onto the sea ring, and puts
    /// the Citizen aboard. run2246 on 3465: `6/247` at (34200, 8136),
    /// `damage` 118, `inside_down` 36; `6/36` `inside_up` 247. A mutation
    /// that refuses the arm keeps `6/36` inside and turns this red.
    #[test]
    fn row_132_s_citizen_6_36_leaves_the_oil_platform_aboard_a_new_freighter_on_3464() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < 3464 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let c = built.sim.unit_by_o(6, 36).expect("6/36 on 3464");
        let p = built.sim.building_by_o(6, 2031).expect("6/2031 on 3464");
        let types = &built.sim.tables.build_types;
        let pty = built.sim.buildings[p].ty.expect("6/2031 has a type");
        assert!(
            sim::cities::build::is(types, pty, sim::cities::build::Ident::OilPlatform),
            "6/2031 is an Oil Platform"
        );
        assert_eq!(built.sim.units[c].type_index, 50, "6/36 is a Citizen");
        assert_eq!(
            built.sim.units[c].inside,
            Some(p),
            "6/36 inside 6/2031 on 3464"
        );
        assert!(built.sim.unit_by_o(6, 247).is_none(), "no 6/247 on 3464");
        stream.apply(built.sim.frame as i32, &mut built);
        built.tick();
        let boat = built.sim.unit_by_o(6, 247).expect("6/247 born on 3464");
        let b = &built.sim.units[boat];
        assert_eq!(
            (b.type_index, b.pos.x, b.pos.y, b.max_health - b.health),
            (322, 34200, 8136, 118),
            "6/247 is a Transport Freighter on the platform's sea ring, \
             as damaged as its Citizen"
        );
        assert_eq!(b.inside, None, "6/247 is out of the platform");
        assert_eq!(
            (built.sim.units[c].inside, built.sim.units[c].inside_unit),
            (None, Some(boat)),
            "6/36 aboard 6/247 on 3465"
        );
        assert!(
            built.sim.buildings[p].garrison.is_empty(),
            "6/2031 holds no one on 3465"
        );
        // `remove_from_inside`'s `add_to_world` on the Citizen's old point,
        // then `insert_inside`'s `remove_from_world`: the stale words.
        let head = built.sim.unit_by_o(6, 135).expect("6/135 on 3465");
        assert_eq!(
            (
                built.sim.units[c].chain.down_who,
                built.sim.units[head].chain.up_who
            ),
            (6, 6),
            "6/36's down_who and 6/135's up_who on 3465, run2246's units ranges \
             23478 and 26233"
        );
    }

    /// **Row 132's Missile Cruiser round leaves where the original's float
    /// lands** (item 5142, `docs/RECGAME.md` §35.7). On 3831 seat 4's
    /// Missile Cruiser `4/140` (`TypeIndex` 330, sea; piece 280) fires two
    /// missiles at `5/78` on `CHAR_ATTACK`'s frame 14: launch cells 2 and
    /// 3, the aft turrets at 70° (`turret_angles[2]` 846200832), the hull
    /// at 211° (`angle` 370933760). Cell 3 at `(211, 70)` is one of piece
    /// 280's 92 `float_lands`: the exact form's (187, −316) off the figure's
    /// (51021, 21203) is the original's (186, −316). run2246 on 3831: ammo
    /// records 61 at (51195, 20953) and 64 at (51207, 20887). A mutation
    /// that empties piece 280's lists turns this red at 51208.
    #[test]
    fn row_132_s_missile_cruiser_4_140_launches_from_the_float_s_cell_on_3831() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame <= 3830 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let ship = built.sim.unit_by_o(4, 140).expect("4/140 on 3831");
        assert_eq!(
            built.sim.units[ship].type_index, 330,
            "4/140 is a Missile Cruiser"
        );
        let mut launches: Vec<_> = built
            .sim
            .combat
            .projectiles
            .iter()
            .filter(|p| p.shooter == sim::combat::Obj::Unit(ship) && p.cur_time == 1)
            .map(|p| (p.launch.x, p.launch.y, p.sz))
            .collect();
        launches.sort_unstable();
        assert_eq!(
            launches,
            vec![(51195, 20953, 100), (51207, 20887, 101)],
            "4/140's two missiles of 3831, run2246's ammo records 61 and 64"
        );
    }

    /// **Row 132's Senator, re-typed The President, stands on its point**
    /// (item 5146, `docs/RECGAME.md` §35.8). On 4328 seat 4's Senate
    /// finishes Democracy and `senate_gov_hero` re-types The Senator
    /// `4/153` (`TypeIndex` 353, land, three figures) into The President
    /// (355) on the frame it stepped to (13674, 26949). `Unit::set_type`'s
    /// `Guy::set_new_location(guy 0, x, y, 1)` puts the figure on the
    /// unit's point; it had trailed at (13656, 26904). run2246 on 4328:
    /// units range 17627 and guys range 4640, the figure at (13674, 26949,
    /// z 26).
    #[test]
    fn row_132_s_senator_4_153_re_typed_the_president_stands_on_its_point_on_4328() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame <= 4327 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let hero = built.sim.unit_by_o(4, 153).expect("4/153 on 4328");
        let unit = &built.sim.units[hero];
        assert_eq!(unit.type_index, 355, "4/153 is The President on 4328");
        assert_eq!(
            (
                (unit.pos.x, unit.pos.y),
                (unit.movement.body.pos.x, unit.movement.body.pos.y)
            ),
            ((13674, 26949), (13674, 26949)),
            "4/153's point and its figure's on 4328, run2246's units range 17627"
        );
    }

    /// **Row 132 from 4873: a human's special unit takes
    /// `think_spellcaster`'s turn** (item 5151, `docs/RECGAME.md` §43).
    /// The human's Elite Special Forces `0/0` (`TypeIndex` 77, land) stands
    /// idle at (24168, 63336) on 4872. `Unit::think@005f6e40:208`–`219`
    /// runs `think_spellcaster`'s human arm, which casts Counterintelligence
    /// (`0x277`) on seat 3's `3/122` (uid 344). run2246 on 4873: units
    /// ranges 12 to 16, theirs alone (`OrderList::walk_data`,
    /// `CastOrder::walk_data`, the cast's target `122`, who 3, uid 344).
    /// On 4874 `Unit::do_cast@005ebfe0:543`–`557` gives seat 3 the
    /// caster's `visible` bit, and since seat 3 does not see the half-cell,
    /// `update_local_seen` lights it: world range 8125, `seen` at (62, 164)
    /// `0x09`, theirs.
    #[test]
    fn row_132_s_elite_special_forces_0_0_casts_counterintelligence_on_3_122_on_4872() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame <= 4872 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let caster = built.sim.unit_by_o(0, 0).expect("0/0 on 4873");
        assert_eq!(
            built.sim.units[caster].type_index, 77,
            "0/0 is Elite Special Forces"
        );
        let foe = built.sim.unit_by_o(3, 122).expect("3/122 on 4873");
        match built.sim.units[caster].orders.front().map(|o| &o.body) {
            Some(sim::orders::Body::Cast(c)) => {
                assert_eq!(c.spell, sim::ids::spell::COUNTERINTEL, "0/0's head cast");
                assert_eq!(c.target, Some(sim::combat::Obj::Unit(foe)), "its target");
            }
            other => panic!(
                "0/0's head order on 4873 is a cast, run2246's units range 12, got {other:?}"
            ),
        }
        stream.apply(built.sim.frame as i32, &mut built);
        built.tick();
        assert_eq!(
            (
                built.sim.units[caster].visible & 8,
                built.sim.world.seen(62, 164).unwrap_or(0) & 8
            ),
            (8, 8),
            "0/0 visible to seat 3, and its half-cell lit in seat 3's fog on 4874, run2246's world range 8125"
        );
    }
    /// **Row 132 from 5339: an army that lists nobody counts and stances
    /// the record it shares** (item 5158, `docs/RECGAME.md` §46). On 5338
    /// who=6's armies 7 and 10 both name one pool slot (the original's
    /// group 415); army 10's list holds the nine members, army 7's none.
    /// `Army::process` ticks army 7 (`(5338 + (7 + 12) × 2) % 256 == 0`):
    /// `Army::set_stance(1)` stances the record's members defensive, and
    /// `Army::normalize` counts them, `num_standard` 3, so
    /// `release_mustering` lets the army go and `do_transporting`'s
    /// `find_target` draws, and closes it. run2332's packet at 5338,
    /// emulated: `normalize+0x10b` writes 3, `do_mustering+0x76` writes
    /// `0x40`, `Army::close` writes 0. run2246 on 5339: units range 35199,
    /// record 156 (`6/156`), `stance` 1.
    #[test]
    fn row_132_s_army_6_7_counts_and_stances_army_6_10_s_shared_group_on_5338() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame <= 5337 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let (seven, ten) = (
            &built.sim.ai.armies[6].list[7],
            &built.sim.ai.armies[6].list[10],
        );
        assert!(
            seven.valid && seven.units.is_empty(),
            "army 6/7 lists nobody on 5338"
        );
        assert_eq!(
            seven.group.pool, ten.group.pool,
            "6/7 and 6/10 share a pool slot"
        );
        let member = built.sim.unit_by_o(6, 156).expect("6/156 on 5338");
        assert!(ten.units.contains(&member), "6/156 is army 6/10's");
        stream.apply(built.sim.frame as i32, &mut built);
        built.tick();
        let seven = &built.sim.ai.armies[6].list[7];
        assert_eq!(
            (seven.valid, seven.num_standard),
            (false, 3),
            "army 6/7 counted the shared record's three standard and closed in find_target on 5338"
        );
        assert_eq!(
            built.sim.units[member].combat.stance,
            sim::combat::Stance::Defensive,
            "6/156 stanced defensive by army 6/7 on 5338, run2246's units range 35199"
        );
    }

    /// **Row 132's who=5 takes Global Prosperity's bonus on 7684** (item
    /// 5172, `docs/RECGAME.md` §61). `VIRTUAL_REALITY_BONUS` (`0x2b7`,
    /// `TECHBONUSES` row 11, `preq0` Global Prosperity) is asked by
    /// `Leader::calc_resource_caps@006ce900`, which then writes 999 to
    /// every slot, and by `LeaderData::calc_resource_bonuses@006db030`,
    /// which scales every good but knowledge by `GLOBAL_PROSPERITY` (25 %).
    /// run2246's leaders record 5 (who=5) on 7684, in sixteenths: every
    /// `resource_cap` 15984, and `resources` 7360 → 9200, 7520 → 9400,
    /// 10518 → 13147, 5200, 2400 → 3000 and 7724 → 9655. On 7683 both
    /// sides read the caps 8800, 9600, 8800, 15984, 8800, 8800. who=5's
    /// purchase is the tick from 7682 on both (food 343 → 10), and
    /// `Leader::gather`'s caps at the head of the next tick ask the bonus.
    #[test]
    fn row_132_s_who_5_takes_global_prosperity_s_caps_and_rates_on_7684() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        // The dump's state N is ours after tick N − 1.
        while built.sim.frame <= 7682 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        assert_eq!(
            built.sim.economy.ledgers[5].cap,
            [8800, 9600, 8800, 15984, 8800, 8800],
            "who=5's caps on 7683, both sides"
        );
        stream.apply(built.sim.frame as i32, &mut built);
        built.tick();
        let l = &built.sim.economy.ledgers[5];
        assert_eq!(
            l.cap, [15984; 6],
            "who=5's caps on 7684, run2246's leaders record 5"
        );
        assert_eq!(
            l.rate,
            [9200, 9400, 13147, 5200, 3000, 9655],
            "who=5's rates on 7684, GLOBAL_PROSPERITY on every good but knowledge"
        );
        assert_eq!(
            l.bucket[..3],
            [12, 7517, 8528],
            "who=5's food, timber and wealth on 7684, each one past ours' old walk"
        );
    }

    /// **Row 132's army 3/5 does not charge for its dead MLRS** (item 5173,
    /// `docs/RECGAME.md` §63). The MLRS `3/199` (`TypeIndex` 273) dies on
    /// 7742; its rocket lands on city `5/2078` on the tick from 7744, and
    /// `Object::do_damage`'s siege-charge arm asks `get_army` of the dead
    /// shooter, whose `GroupData::member(o, who, 1)` refuses the slot.
    /// run2246 on 7745: groups record 195 (who=3, army 5) `num` 12, `form`
    /// −1, `order_num` 161, its list `[118 184 160 195 199 168 218 149 151
    /// 182 183 51]`; `3/51` (`MECHINFANTRY`, `TypeIndex` 104) keeps its leg
    /// to (49464, 37752) over its `GUARD` on 3/199. Ours charged: `num` 11,
    /// `form` 0, `order_num` 168, 199 normalized out.
    #[test]
    fn row_132_s_army_3_5_does_not_charge_for_its_dead_mlrs_on_7745() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let (Some(rcx), _) = paths(6) else {
            eprintln!("skipping: row 132's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 132's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        // The dump's state N is ours after tick N − 1: this reads 7745.
        while built.sim.frame <= 7744 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.tick();
        }
        let sim = &built.sim;
        let g = sim.army_group(3, 5);
        let list: Vec<i16> = g.list.iter().map(|&u| sim.units[u].index).collect();
        assert_eq!(
            list,
            [118, 184, 160, 195, 199, 168, 218, 149, 151, 182, 183, 51],
            "groups record 195 on 7745, run2246: the dead 3/199 still listed"
        );
        let m = sim.unit_by_o(3, 51).expect("3/51 lives");
        assert_eq!(
            sim.order_type(m),
            sim::orders::index::ATTACK_TO,
            "3/51's head on 7745 is its leg, not a charge"
        );
        assert_eq!(
            (
                sim.units[m].orders.len(),
                sim.units[m].orders.back().map(|o| o.index())
            ),
            (7, Some(12)),
            "3/51 holds its legs over its GUARD on 3/199 on 7745, run2246"
        );
    }
}
