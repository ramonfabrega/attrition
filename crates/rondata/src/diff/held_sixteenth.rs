//! **Parity held out, sixteenth** (item 5080; DECISIONS 176 §3): residue
//! 7's rows on the Standard map with four seats, two teams of two. Every
//! held-out row before it, and every game on disk, is `MAP_SIZE 2`, 60 by
//! 60, three seats at most. Item 5080 declared row 127 first, before any
//! file; item 5083 declared residue 7's other rows as row 127 was, before
//! any of their files: [`SIXTEENTH_ROWS`]. Rows 7 and 87, Great Lakes, are
//! refused by this crate's map chain on the Standard size
//! (`the_sixteenth_s_great_lakes_rows_are_refused_by_the_troughs`).

use super::held_out::{
    Builds, FIFTEENTH_FRAMES, FIFTEENTH_ROUND_LAST, HeldOut, Kinded, Ordering, Scripted,
};
use crate::lobby::Event;

/// What the sixteenth does on the client's page after a row's own events
/// (`lobby::events_for`): the map size set, two computers added with their
/// nations, and each of the four seats on one of two teams.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Fours {
    /// The `mapsizes` entry (`MAP_SIZE`): 3, "Standard (4-player)", 70.
    pub size: u8,
    /// The two added computers' nations (`PLAYER tribe`).
    pub tribes: [u8; 2],
    /// Each seat's team, by place.
    pub teams: [i32; 4],
}

impl Fours {
    /// The page's events after a lobby of `seats` seats: the size first,
    /// as a person sets it before seating, then the seats, then the teams.
    pub(crate) fn events(&self, seats: usize) -> Vec<Event> {
        let setting = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .expect("MAP_SIZE is a setting");
        let mut e = vec![Event::Set {
            setting,
            value: self.size,
        }];
        for (i, &tribe) in self.tribes.iter().enumerate() {
            e.push(Event::AddSeat);
            e.push(Event::Nation {
                seat: seats + i,
                tribe,
            });
        }
        for (seat, &team) in self.teams.iter().enumerate() {
            e.push(Event::Team { seat, team });
        }
        e
    }
}

/// **The sixteenth's rows** (items 5080, 5083 and 5086): residue 7's rows
/// of `lobbies_on_disk`, each with [`SIXTEENTH_FOURS`] on the page, every
/// one of them. Row 127 was declared first (item 5080); five others as it
/// was, before any of their files (item 5083); rows 7 and 87, Great Lakes,
/// once `move_goody`'s good arm moved their trough's good (item 5086).
pub(crate) const SIXTEENTH_ROWS: [usize; 8] = [7, 27, 47, 67, 87, 107, 127, 147];

/// **The sixteenth's additions**: the Standard map; Americans (20) and
/// Indians (21) added, neither seated on the row; the human and the first
/// added computer team 0, the row's computer and the second team 1.
pub(crate) const SIXTEENTH_FOURS: Fours = Fours {
    size: 3,
    tribes: [20, 21],
    teams: [0, 1, 0, 1],
};

/// The item whose recording each row's is (`item<N>-row<RRR>-24000.rcx`),
/// row for row with [`SIXTEENTH_ROWS`]: rows 7 and 87 item 5086's, row
/// 127's item 5080's, the rest item 5083's.
pub(crate) const SIXTEENTH_ITEMS: [u32; 8] = [5086, 5083, 5083, 5083, 5086, 5083, 5080, 5083];

/// The run the original plays each row as, row for row with
/// [`SIXTEENTH_ROWS`]: row 127 `run2079` (item 5080), five others
/// `run2082` to `run2086` (item 5083), rows 7 and 87 `run2089` and
/// `run2090` (item 5086).
pub(crate) const SIXTEENTH_RUNS: [usize; 8] = [2089, 2082, 2083, 2084, 2090, 2085, 2079, 2086];

/// **The sixteenth's recordings close on frame 24,000**, as the fifteenth's.
pub(crate) const SIXTEENTH_FRAMES: i32 = FIFTEENTH_FRAMES;

/// The sixteenth's last round's frame, the fifteenth's: thirty-nine rounds.
pub(crate) const SIXTEENTH_ROUND_LAST: i32 = FIFTEENTH_ROUND_LAST;

/// **The sixteenth's rows, as declared** (row 127 by item 5080, five by
/// item 5083, rows 7 and 87 by item 5086, each before its file): each row of [`SIXTEENTH_ROWS`]
/// with [`SIXTEENTH_FOURS`] on the page. Each is played to
/// [`SIXTEENTH_FRAMES`] with its human of [`SIXTEENTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as its run of
/// [`SIXTEENTH_RUNS`].
pub(crate) const HELD_OUT_SIXTEENTH: [HeldOut; 8] = [
    HeldOut {
        row: 7,
        capture: "gamelog-run1008-greatlakes-spanish-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Queen Isabella",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x3c7d8d0bf22d511f,
    },
    HeldOut {
        row: 27,
        capture: "gamelog-run1146-greatsahara-aztec-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xeac8401da9282703,
    },
    HeldOut {
        row: 47,
        capture: "gamelog-run1243-greatsahara-german-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 12; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x39fcb37b60b09ee7,
    },
    HeldOut {
        row: 67,
        capture: "gamelog-run1313-eastindies-american-enlightenment-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 4; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 20; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Abraham Lincoln",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x4ba1d1856037d79c,
    },
    HeldOut {
        row: 87,
        capture: "gamelog-run1375-greatlakes-british-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x3c38e8031fe28616,
    },
    HeldOut {
        row: 107,
        capture: "gamelog-run1447-greatsahara-french-information-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x545220661205d946,
    },
    HeldOut {
        row: 127,
        capture: "gamelog-run643-eastindies-german-diff3-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 12; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x16aa5dbfd5308d67,
    },
    HeldOut {
        row: 147,
        capture: "gamelog-run969-eastindies-inca-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x2290b811b180fbb0,
    },
];

/// **The sixteenth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_SIXTEENTH`]: §9's orders, the square, the kinds' objects, and
/// a building, a train and a research a round to [`SIXTEENTH_ROUND_LAST`].
pub(crate) const SIXTEENTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 34104, y: 50328 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 35424, y: 50592 },
                },
                square: [
                    sim::Pos { x: 34104, y: 47928 },
                    sim::Pos { x: 36504, y: 47928 },
                    sim::Pos { x: 36504, y: 50328 },
                    sim::Pos { x: 34104, y: 50328 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 32160, y: 48288 })),
            Some((417, sim::Pos { x: 36576, y: 52128 })),
            Some((418, sim::Pos { x: 34656, y: 51552 })),
            Some((419, sim::Pos { x: 38496, y: 50400 })),
            Some((420, sim::Pos { x: 36384, y: 50400 })),
            Some((423, sim::Pos { x: 34464, y: 50208 })),
            Some((424, sim::Pos { x: 34080, y: 52512 })),
            Some((425, sim::Pos { x: 35424, y: 49632 })),
            Some((425, sim::Pos { x: 36768, y: 53088 })),
            Some((437, sim::Pos { x: 35040, y: 53472 })),
            Some((437, sim::Pos { x: 33504, y: 50400 })),
            Some((437, sim::Pos { x: 33120, y: 51744 })),
            Some((437, sim::Pos { x: 36384, y: 49440 })),
            Some((438, sim::Pos { x: 34464, y: 49248 })),
            Some((522, sim::Pos { x: 34080, y: 53472 })),
            Some((526, sim::Pos { x: 33120, y: 52704 })),
            Some((527, sim::Pos { x: 37728, y: 52704 })),
            Some((531, sim::Pos { x: 30816, y: 50208 })),
            Some((531, sim::Pos { x: 30816, y: 52896 })),
            Some((531, sim::Pos { x: 33120, y: 47328 })),
            Some((531, sim::Pos { x: 37728, y: 47328 })),
            Some((532, sim::Pos { x: 33504, y: 49440 })),
            Some((534, sim::Pos { x: 32160, y: 52512 })),
            Some((531, sim::Pos { x: 31200, y: 49248 })),
            Some((531, sim::Pos { x: 39456, y: 48096 })),
            Some((534, sim::Pos { x: 32544, y: 49632 })),
            Some((534, sim::Pos { x: 33888, y: 48288 })),
            Some((531, sim::Pos { x: 32160, y: 47328 })),
            Some((534, sim::Pos { x: 39264, y: 53088 })),
            Some((531, sim::Pos { x: 31200, y: 48288 })),
            Some((531, sim::Pos { x: 38688, y: 47136 })),
            Some((531, sim::Pos { x: 31200, y: 47328 })),
            Some((534, sim::Pos { x: 31200, y: 51552 })),
            Some((534, sim::Pos { x: 39648, y: 47136 })),
            Some((414, sim::Pos { x: 36768, y: 46944 })),
            Some((417, sim::Pos { x: 37344, y: 49632 })),
            Some((417, sim::Pos { x: 36576, y: 48480 })),
            Some((417, sim::Pos { x: 35040, y: 48288 })),
            Some((417, sim::Pos { x: 38880, y: 51552 })),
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
                    scout_to: sim::Pos { x: 24312, y: 6552 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 21216, y: 7008 },
                },
                square: [
                    sim::Pos { x: 24312, y: 8952 },
                    sim::Pos { x: 21912, y: 8952 },
                    sim::Pos { x: 21912, y: 6552 },
                    sim::Pos { x: 24312, y: 6552 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 16800, y: 3744 })),
            Some((415, sim::Pos { x: 16800, y: 10272 })),
            Some((416, sim::Pos { x: 23328, y: 10272 })),
            Some((417, sim::Pos { x: 20448, y: 8160 })),
            Some((418, sim::Pos { x: 19296, y: 6048 })),
            Some((420, sim::Pos { x: 20832, y: 5856 })),
            Some((420, sim::Pos { x: 21792, y: 6048 })),
            Some((421, sim::Pos { x: 17376, y: 8160 })),
            Some((423, sim::Pos { x: 20064, y: 4896 })),
            Some((423, sim::Pos { x: 20064, y: 9120 })),
            Some((424, sim::Pos { x: 17952, y: 7200 })),
            Some((425, sim::Pos { x: 21408, y: 8736 })),
            Some((426, sim::Pos { x: 18912, y: 5088 })),
            Some((427, sim::Pos { x: 22176, y: 7008 })),
            Some((429, sim::Pos { x: 21024, y: 4896 })),
            Some((431, sim::Pos { x: 19104, y: 9120 })),
            Some((437, sim::Pos { x: 21984, y: 5088 })),
            Some((437, sim::Pos { x: 17952, y: 5088 })),
            Some((437, sim::Pos { x: 22752, y: 6048 })),
            Some((437, sim::Pos { x: 18144, y: 9120 })),
            Some((438, sim::Pos { x: 21024, y: 9696 })),
            Some((442, sim::Pos { x: 18336, y: 8160 })),
            Some((446, sim::Pos { x: 19104, y: 4128 })),
            Some((447, sim::Pos { x: 20064, y: 3936 })),
            Some((520, sim::Pos { x: 20064, y: 10080 })),
            Some((525, sim::Pos { x: 17568, y: 6048 })),
            Some((531, sim::Pos { x: 24096, y: 4512 })),
            Some((531, sim::Pos { x: 18720, y: 2400 })),
            Some((531, sim::Pos { x: 21408, y: 2400 })),
            Some((531, sim::Pos { x: 15456, y: 5664 })),
            Some((531, sim::Pos { x: 24672, y: 5664 })),
            Some((531, sim::Pos { x: 15456, y: 8352 })),
            Some((534, sim::Pos { x: 21024, y: 3936 })),
            Some((534, sim::Pos { x: 19104, y: 10080 })),
            Some((534, sim::Pos { x: 18144, y: 4128 })),
            Some((414, sim::Pos { x: 24672, y: 8352 })),
            Some((414, sim::Pos { x: 18720, y: 11616 })),
            Some((414, sim::Pos { x: 21408, y: 11616 })),
            Some((414, sim::Pos { x: 17760, y: 2784 })),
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
                    scout_to: sim::Pos { x: 23544, y: 8088 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 20064, y: 6048 },
                },
                square: [
                    sim::Pos { x: 23544, y: 10488 },
                    sim::Pos { x: 21144, y: 10488 },
                    sim::Pos { x: 21144, y: 8088 },
                    sim::Pos { x: 23544, y: 8088 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 16800, y: 3744 })),
            Some((417, sim::Pos { x: 20064, y: 8160 })),
            Some((418, sim::Pos { x: 19104, y: 6240 })),
            Some((437, sim::Pos { x: 21216, y: 7584 })),
            Some((437, sim::Pos { x: 21024, y: 6048 })),
            Some((437, sim::Pos { x: 19104, y: 8544 })),
            Some((521, sim::Pos { x: 18336, y: 7200 })),
            Some((414, sim::Pos { x: 16800, y: 10272 })),
            Some((414, sim::Pos { x: 23328, y: 10272 })),
            Some((417, sim::Pos { x: 21024, y: 8544 })),
            Some((418, sim::Pos { x: 19104, y: 5280 })),
            Some((437, sim::Pos { x: 20064, y: 5088 })),
            Some((437, sim::Pos { x: 20064, y: 9120 })),
            Some((521, sim::Pos { x: 21024, y: 5088 })),
            Some((526, sim::Pos { x: 19104, y: 9504 })),
            Some((527, sim::Pos { x: 21024, y: 9504 })),
            Some((528, sim::Pos { x: 19104, y: 4320 })),
            Some((414, sim::Pos { x: 24096, y: 4512 })),
            Some((417, sim::Pos { x: 18144, y: 8160 })),
            Some((418, sim::Pos { x: 18144, y: 5280 })),
            Some((420, sim::Pos { x: 17376, y: 7200 })),
            Some((420, sim::Pos { x: 22752, y: 6432 })),
            Some((423, sim::Pos { x: 21984, y: 4896 })),
            Some((420, sim::Pos { x: 18144, y: 9120 })),
            Some((418, sim::Pos { x: 17184, y: 6048 })),
            Some((420, sim::Pos { x: 20064, y: 4128 })),
            Some((420, sim::Pos { x: 21024, y: 4128 })),
            Some((423, sim::Pos { x: 20064, y: 10080 })),
            Some((424, sim::Pos { x: 18144, y: 4320 })),
            Some((427, sim::Pos { x: 21984, y: 8736 })),
            Some((427, sim::Pos { x: 22944, y: 5472 })),
            Some((428, sim::Pos { x: 21984, y: 9696 })),
            Some((430, sim::Pos { x: 17184, y: 5088 })),
            Some((439, sim::Pos { x: 22176, y: 7392 })),
            Some((439, sim::Pos { x: 23136, y: 8736 })),
            Some((439, sim::Pos { x: 19104, y: 10464 })),
            Some((439, sim::Pos { x: 21024, y: 10464 })),
            Some((439, sim::Pos { x: 21984, y: 3936 })),
            Some((439, sim::Pos { x: 18144, y: 10080 })),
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
                    scout_to: sim::Pos { x: 47928, y: 18840 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 48480, y: 18336 },
                },
                square: [
                    sim::Pos { x: 47928, y: 21240 },
                    sim::Pos { x: 50328, y: 21240 },
                    sim::Pos { x: 50328, y: 18840 },
                    sim::Pos { x: 47928, y: 18840 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 22560 })),
            Some((415, sim::Pos { x: 49824, y: 23904 })),
            Some((417, sim::Pos { x: 47520, y: 19872 })),
            Some((418, sim::Pos { x: 47520, y: 17760 })),
            Some((419, sim::Pos { x: 48480, y: 17376 })),
            Some((420, sim::Pos { x: 48480, y: 20448 })),
            Some((423, sim::Pos { x: 49440, y: 17952 })),
            Some((424, sim::Pos { x: 49440, y: 20640 })),
            Some((425, sim::Pos { x: 47520, y: 20832 })),
            Some((433, sim::Pos { x: 51360, y: 20256 })),
            Some((437, sim::Pos { x: 50400, y: 18912 })),
            Some((437, sim::Pos { x: 46560, y: 19680 })),
            Some((437, sim::Pos { x: 48480, y: 21408 })),
            Some((438, sim::Pos { x: 50400, y: 17952 })),
            Some((522, sim::Pos { x: 50400, y: 19872 })),
            Some((526, sim::Pos { x: 49440, y: 16992 })),
            Some((527, sim::Pos { x: 49440, y: 21600 })),
            Some((528, sim::Pos { x: 47520, y: 21792 })),
            Some((529, sim::Pos { x: 48480, y: 22368 })),
            Some((531, sim::Pos { x: 47328, y: 22752 })),
            Some((531, sim::Pos { x: 49632, y: 22752 })),
            Some((532, sim::Pos { x: 45792, y: 17952 })),
            Some((531, sim::Pos { x: 44640, y: 18912 })),
            Some((531, sim::Pos { x: 46368, y: 22560 })),
            Some((531, sim::Pos { x: 48672, y: 23328 })),
            Some((531, sim::Pos { x: 50784, y: 23712 })),
            Some((534, sim::Pos { x: 45792, y: 23520 })),
            Some((534, sim::Pos { x: 44832, y: 23520 })),
            Some((414, sim::Pos { x: 43872, y: 23904 })),
            Some((417, sim::Pos { x: 50400, y: 20832 })),
            Some((417, sim::Pos { x: 51360, y: 18912 })),
            Some((417, sim::Pos { x: 45600, y: 19680 })),
            Some((417, sim::Pos { x: 50400, y: 16992 })),
            Some((417, sim::Pos { x: 46560, y: 21600 })),
            Some((418, sim::Pos { x: 48480, y: 16416 })),
            Some((419, sim::Pos { x: 45984, y: 16992 })),
            Some((427, sim::Pos { x: 49440, y: 16032 })),
            Some((427, sim::Pos { x: 50400, y: 16032 })),
            Some((427, sim::Pos { x: 50592, y: 22752 })),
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
                    scout_to: sim::Pos { x: 34104, y: 53400 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 36000, y: 50592 },
                },
                square: [
                    sim::Pos { x: 34104, y: 51000 },
                    sim::Pos { x: 36504, y: 51000 },
                    sim::Pos { x: 36504, y: 53400 },
                    sim::Pos { x: 34104, y: 53400 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 32160, y: 48288 })),
            Some((415, sim::Pos { x: 36768, y: 46944 })),
            Some((417, sim::Pos { x: 36576, y: 51552 })),
            Some((418, sim::Pos { x: 34656, y: 51552 })),
            Some((419, sim::Pos { x: 38496, y: 50400 })),
            Some((420, sim::Pos { x: 34080, y: 52512 })),
            Some((423, sim::Pos { x: 36960, y: 50592 })),
            Some((424, sim::Pos { x: 36960, y: 52512 })),
            Some((425, sim::Pos { x: 35424, y: 49632 })),
            Some((437, sim::Pos { x: 36384, y: 49632 })),
            Some((437, sim::Pos { x: 33504, y: 50400 })),
            Some((437, sim::Pos { x: 34272, y: 53472 })),
            Some((437, sim::Pos { x: 33120, y: 51744 })),
            Some((438, sim::Pos { x: 33120, y: 52704 })),
            Some((521, sim::Pos { x: 35424, y: 53472 })),
            Some((526, sim::Pos { x: 37920, y: 52896 })),
            Some((527, sim::Pos { x: 34848, y: 48672 })),
            Some((531, sim::Pos { x: 30816, y: 50208 })),
            Some((531, sim::Pos { x: 30816, y: 52896 })),
            Some((531, sim::Pos { x: 33120, y: 47328 })),
            Some((531, sim::Pos { x: 37728, y: 47328 })),
            Some((414, sim::Pos { x: 31200, y: 49248 })),
            Some((531, sim::Pos { x: 39456, y: 48096 })),
            Some((531, sim::Pos { x: 32160, y: 47328 })),
            Some((531, sim::Pos { x: 31200, y: 48288 })),
            Some((531, sim::Pos { x: 38688, y: 47136 })),
            Some((414, sim::Pos { x: 31200, y: 47328 })),
            Some((415, sim::Pos { x: 39648, y: 47136 })),
            Some((417, sim::Pos { x: 36960, y: 53472 })),
            Some((418, sim::Pos { x: 32544, y: 50592 })),
            Some((419, sim::Pos { x: 39072, y: 51360 })),
            Some((420, sim::Pos { x: 33312, y: 49440 })),
            Some((423, sim::Pos { x: 36576, y: 48672 })),
            Some((424, sim::Pos { x: 32160, y: 51744 })),
            Some((427, sim::Pos { x: 37344, y: 49632 })),
            Some((427, sim::Pos { x: 33888, y: 48480 })),
            Some((428, sim::Pos { x: 32160, y: 52704 })),
            Some((430, sim::Pos { x: 38880, y: 52320 })),
            Some((440, sim::Pos { x: 37920, y: 51360 })),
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
                    scout_to: sim::Pos { x: 23544, y: 8088 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 20064, y: 6048 },
                },
                square: [
                    sim::Pos { x: 23544, y: 10488 },
                    sim::Pos { x: 21144, y: 10488 },
                    sim::Pos { x: 21144, y: 8088 },
                    sim::Pos { x: 23544, y: 8088 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 16800, y: 3744 })),
            Some((415, sim::Pos { x: 16800, y: 10272 })),
            Some((416, sim::Pos { x: 23328, y: 10272 })),
            Some((417, sim::Pos { x: 20064, y: 8160 })),
            Some((418, sim::Pos { x: 19104, y: 6240 })),
            Some((420, sim::Pos { x: 21024, y: 5856 })),
            Some((420, sim::Pos { x: 21024, y: 8160 })),
            Some((421, sim::Pos { x: 17376, y: 8160 })),
            Some((423, sim::Pos { x: 19104, y: 8544 })),
            Some((423, sim::Pos { x: 20064, y: 5088 })),
            Some((424, sim::Pos { x: 19104, y: 5280 })),
            Some((425, sim::Pos { x: 20064, y: 9120 })),
            Some((426, sim::Pos { x: 17952, y: 7200 })),
            Some((437, sim::Pos { x: 21024, y: 4896 })),
            Some((437, sim::Pos { x: 21024, y: 9120 })),
            Some((437, sim::Pos { x: 21984, y: 8736 })),
            Some((437, sim::Pos { x: 19104, y: 9504 })),
            Some((438, sim::Pos { x: 22752, y: 6432 })),
            Some((525, sim::Pos { x: 21984, y: 7392 })),
            Some((526, sim::Pos { x: 19104, y: 4320 })),
            Some((527, sim::Pos { x: 18144, y: 4896 })),
            Some((528, sim::Pos { x: 20064, y: 4128 })),
            Some((526, sim::Pos { x: 20064, y: 10080 })),
            Some((447, sim::Pos { x: 18144, y: 9120 })),
            Some((520, sim::Pos { x: 21984, y: 5088 })),
            Some((525, sim::Pos { x: 17568, y: 6048 })),
            Some((531, sim::Pos { x: 24096, y: 4512 })),
            Some((531, sim::Pos { x: 18720, y: 2400 })),
            Some((531, sim::Pos { x: 21408, y: 2400 })),
            Some((531, sim::Pos { x: 15456, y: 5664 })),
            Some((531, sim::Pos { x: 24672, y: 5664 })),
            Some((531, sim::Pos { x: 15456, y: 8352 })),
            Some((534, sim::Pos { x: 21024, y: 3936 })),
            Some((534, sim::Pos { x: 21024, y: 10080 })),
            Some((534, sim::Pos { x: 23136, y: 5472 })),
            Some((414, sim::Pos { x: 24672, y: 8352 })),
            Some((414, sim::Pos { x: 18720, y: 11616 })),
            Some((414, sim::Pos { x: 21408, y: 11616 })),
            Some((414, sim::Pos { x: 17760, y: 2784 })),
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
                    scout_to: sim::Pos { x: 45624, y: 18072 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 48480, y: 18336 },
                },
                square: [
                    sim::Pos { x: 45624, y: 20472 },
                    sim::Pos { x: 48024, y: 20472 },
                    sim::Pos { x: 48024, y: 18072 },
                    sim::Pos { x: 45624, y: 18072 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 22560 })),
            Some((417, sim::Pos { x: 47520, y: 19296 })),
            Some((418, sim::Pos { x: 47520, y: 18336 })),
            Some((419, sim::Pos { x: 48480, y: 17376 })),
            Some((420, sim::Pos { x: 49440, y: 17952 })),
            Some((423, sim::Pos { x: 47136, y: 20256 })),
            Some((424, sim::Pos { x: 49824, y: 20640 })),
            Some((425, sim::Pos { x: 48864, y: 21408 })),
            Some((425, sim::Pos { x: 50592, y: 18720 })),
            Some((437, sim::Pos { x: 46560, y: 18144 })),
            Some((437, sim::Pos { x: 47328, y: 21216 })),
            Some((437, sim::Pos { x: 46176, y: 19680 })),
            Some((437, sim::Pos { x: 50784, y: 19680 })),
            Some((438, sim::Pos { x: 50400, y: 17760 })),
            Some((522, sim::Pos { x: 49440, y: 16992 })),
            Some((526, sim::Pos { x: 49824, y: 21792 })),
            Some((527, sim::Pos { x: 48480, y: 22368 })),
            Some((531, sim::Pos { x: 49824, y: 23904 })),
            Some((531, sim::Pos { x: 50784, y: 23712 })),
            Some((531, sim::Pos { x: 45792, y: 23520 })),
            Some((531, sim::Pos { x: 47328, y: 22752 })),
            Some((534, sim::Pos { x: 49440, y: 22752 })),
            Some((534, sim::Pos { x: 44640, y: 18912 })),
            Some((531, sim::Pos { x: 46368, y: 22560 })),
            Some((531, sim::Pos { x: 48672, y: 23712 })),
            Some((534, sim::Pos { x: 44832, y: 23520 })),
            Some((414, sim::Pos { x: 43872, y: 23904 })),
            Some((417, sim::Pos { x: 45600, y: 18144 })),
            Some((417, sim::Pos { x: 50400, y: 16800 })),
            Some((417, sim::Pos { x: 48864, y: 16032 })),
            Some((418, sim::Pos { x: 46176, y: 17184 })),
            Some((418, sim::Pos { x: 49824, y: 15840 })),
            Some((418, sim::Pos { x: 48480, y: 15072 })),
            Some((418, sim::Pos { x: 47712, y: 23712 })),
            Some((418, sim::Pos { x: 50016, y: 14880 })),
            Some((418, sim::Pos { x: 46752, y: 23712 })),
            Some((419, sim::Pos { x: 45216, y: 16800 })),
            Some((419, sim::Pos { x: 44448, y: 21408 })),
            Some((419, sim::Pos { x: 45024, y: 15840 })),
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
                    scout_to: sim::Pos { x: 45624, y: 18072 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 48480, y: 18336 },
                },
                square: [
                    sim::Pos { x: 45624, y: 20472 },
                    sim::Pos { x: 48024, y: 20472 },
                    sim::Pos { x: 48024, y: 18072 },
                    sim::Pos { x: 45624, y: 18072 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 22560 })),
            Some((417, sim::Pos { x: 47520, y: 19296 })),
            Some((418, sim::Pos { x: 47520, y: 18336 })),
            Some((419, sim::Pos { x: 48480, y: 17376 })),
            Some((420, sim::Pos { x: 49440, y: 17952 })),
            Some((423, sim::Pos { x: 47136, y: 20256 })),
            Some((424, sim::Pos { x: 49824, y: 20640 })),
            Some((425, sim::Pos { x: 48864, y: 21408 })),
            Some((425, sim::Pos { x: 50592, y: 18720 })),
            Some((437, sim::Pos { x: 46560, y: 18144 })),
            Some((437, sim::Pos { x: 47328, y: 21216 })),
            Some((437, sim::Pos { x: 46176, y: 19680 })),
            Some((437, sim::Pos { x: 50784, y: 19680 })),
            Some((438, sim::Pos { x: 50400, y: 17760 })),
            Some((522, sim::Pos { x: 49440, y: 16992 })),
            Some((526, sim::Pos { x: 49824, y: 21792 })),
            Some((527, sim::Pos { x: 48480, y: 22368 })),
            Some((531, sim::Pos { x: 49824, y: 23904 })),
            Some((531, sim::Pos { x: 50784, y: 23712 })),
            Some((531, sim::Pos { x: 45792, y: 23520 })),
            Some((531, sim::Pos { x: 47328, y: 22752 })),
            Some((534, sim::Pos { x: 49440, y: 22752 })),
            Some((534, sim::Pos { x: 44640, y: 18912 })),
            Some((531, sim::Pos { x: 46368, y: 22560 })),
            Some((531, sim::Pos { x: 48672, y: 23712 })),
            Some((534, sim::Pos { x: 44832, y: 23520 })),
            Some((414, sim::Pos { x: 43872, y: 23904 })),
            Some((417, sim::Pos { x: 45600, y: 18144 })),
            Some((417, sim::Pos { x: 50400, y: 16800 })),
            Some((417, sim::Pos { x: 48864, y: 16032 })),
            Some((418, sim::Pos { x: 46176, y: 17184 })),
            Some((418, sim::Pos { x: 49824, y: 15840 })),
            Some((418, sim::Pos { x: 48480, y: 15072 })),
            Some((418, sim::Pos { x: 47712, y: 23712 })),
            Some((418, sim::Pos { x: 50016, y: 14880 })),
            Some((418, sim::Pos { x: 46752, y: 23712 })),
            Some((419, sim::Pos { x: 45216, y: 16800 })),
            Some((419, sim::Pos { x: 44448, y: 21408 })),
            Some((419, sim::Pos { x: 45024, y: 15840 })),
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

/// **The sixteenth's pins**, row for row with [`SIXTEENTH_ROWS`], each
/// pinned once from its take as found. Rows 7 and 87 (runs 2089 and
/// 2090, item 5086, 2026-12-06): Great Lakes, each closed early by the
/// original (on 6376 and 6749), whole as found, every line on all 6,377
/// and 6,750 states, state 0 included. Row 127 (run2079, 2026-12-06): the
/// original closed the game on 14885 (`ended_early`), so 14,886 states; the
/// start holds on state 0 and ten lines are whole; leaders 14,837 and world
/// 14,880, each first parting on state 384. Row 27 (run2082) moved whole
/// with item 5089: leaders 4,099 -> 4,292 of 4,292. Rows 127 and 147 moved
/// whole with item 5090, and row 67's leaders and world 411 -> 5080 and
/// 5021. Row 107 moved with item 5091: eleven lines whole, its first
/// parting 3532 (units) -> 4414 (leaders).
pub(crate) const SIXTEENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    Some(super::held_out::FirstScore {
        last: Some(6376),
        found: super::held_out::Score {
            states: 6377,
            agreed: [
                6377, 6377, 6377, 6377, 6377, 6377, 6377, 6377, 6377, 6377, 6377, 6377,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    Some(super::held_out::FirstScore {
        last: Some(4291),
        found: super::held_out::Score {
            states: 4292,
            agreed: [
                4292, 4292, 4292, 4292, 4292, 4292, 4292, 4099, 4292, 4292, 4292, 4292,
            ],
            first: &[("leaders", (2759, Some(3065464404), 1905477334))],
            over: None,
        },
        // Moved by item 5089 (run2091, state 2759, leaders range 311,
        // record 2, who=2's `make_list[k]`, a Citizen offer at city 16:
        // `val` ours 15105, theirs 5035; `create_units` reads
        // `reg_gatherers[0]`, −1, as the `ushort` 65535): leaders 4,099 ->
        // 4,292, whole; the game is whole.
        moved: Some(super::held_out::Score {
            states: 4292,
            agreed: [4292; 12],
            first: &[],
            over: None,
        }),
    }),
    Some(super::held_out::FirstScore {
        last: Some(4631),
        found: super::held_out::Score {
            states: 4632,
            agreed: [
                4632, 4632, 4632, 4632, 4632, 4632, 4632, 4632, 4632, 4632, 4632, 4632,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    Some(super::held_out::FirstScore {
        last: Some(6070),
        found: super::held_out::Score {
            states: 6071,
            agreed: [
                5020, 5025, 6071, 5048, 5080, 5022, 5021, 4953, 5111, 5978, 5274, 5007,
            ],
            first: &[
                ("units", (5020, Some(1909811445), 1216835964)),
                ("builds", (5025, Some(3832191691), 3293289229)),
                ("ammo", (5048, Some(3264826552), 4189342757)),
                ("deaths", (5080, Some(2069476941), 2049291848)),
                ("groups", (5022, Some(911849750), 2917710103)),
                ("guys", (5021, Some(459139219), 1755570635)),
                ("leaders", (411, Some(3713299253), 2084598440)),
                ("cities", (5111, Some(2882106483), 4050220147)),
                ("items", (5534, Some(2938439451), 2949973791)),
                ("goods", (5214, Some(4170201001), 239548333)),
                ("world", (411, Some(3907879790), 1010273869)),
            ],
            over: Some(5961),
        },
        // Moved by item 5090 (the land regions walked by the original's
        // number): leaders 4,953 -> 5,080 and world 5,007 -> 5,021, each
        // first parting 411 -> 5080 and 5021; units' 5020 is the first.
        moved: Some(super::held_out::Score {
            states: 6071,
            agreed: [
                5020, 5025, 6071, 5048, 5080, 5022, 5021, 5080, 5111, 5978, 5274, 5021,
            ],
            first: &[
                ("units", (5020, Some(1909811445), 1216835964)),
                ("builds", (5025, Some(3832191691), 3293289229)),
                ("ammo", (5048, Some(3264826552), 4189342757)),
                ("deaths", (5080, Some(2069476941), 2049291848)),
                ("groups", (5022, Some(911849750), 2917710103)),
                ("guys", (5021, Some(459139219), 1755570635)),
                ("leaders", (5080, Some(3153618400), 4271400418)),
                ("cities", (5111, Some(2882106483), 4050220147)),
                ("items", (5534, Some(2938439451), 2949973791)),
                ("goods", (5214, Some(4170201001), 239548333)),
                ("world", (5021, Some(809177168), 2550469060)),
            ],
            over: Some(5961),
        }),
    }),
    Some(super::held_out::FirstScore {
        last: Some(6749),
        found: super::held_out::Score {
            states: 6750,
            agreed: [
                6750, 6750, 6750, 6750, 6750, 6750, 6750, 6750, 6750, 6750, 6750, 6750,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    Some(super::held_out::FirstScore {
        last: Some(7160),
        found: super::held_out::Score {
            states: 7161,
            agreed: [
                3532, 3870, 7161, 4382, 4158, 4140, 3542, 3723, 4161, 4498, 4147, 3546,
            ],
            first: &[
                ("units", (3532, Some(381369064), 725891833)),
                ("builds", (3588, Some(3239719711), 1869820290)),
                ("ammo", (3731, Some(555909909), 3091694337)),
                ("deaths", (4158, Some(2199601009), 2292465522)),
                ("groups", (4092, Some(1300603230), 2892865887)),
                ("guys", (3542, Some(2515263608), 3478577266)),
                ("leaders", (3723, Some(1458499396), 1357442847)),
                ("cities", (4161, Some(2674876875), 2775015886)),
                ("items", (4427, Some(1595749185), 1618817859)),
                ("goods", (4076, Some(1038030244), 915477919)),
                ("world", (3546, Some(1413019983), 367655247)),
            ],
            over: Some(6249),
        },
        // Moved by item 5091 (a re-homing plane passes over an unfinished
        // base): eleven lines whole on 7,161 states, units 3,532 -> 7,161;
        // leaders 3,723 -> 4,414, first parting 3532 -> 4414 (leaders);
        // ours' end 6249 -> none.
        moved: Some(super::held_out::Score {
            states: 7161,
            agreed: [
                7161, 7161, 7161, 7161, 7161, 7161, 7161, 4414, 7161, 7161, 7161, 7161,
            ],
            first: &[("leaders", (4414, Some(1073538001), 3908363221))],
            over: None,
        }),
    }),
    Some(super::held_out::FirstScore {
        last: Some(14885),
        found: super::held_out::Score {
            states: 14886,
            agreed: [
                14886, 14886, 14886, 14886, 14886, 14886, 14886, 14837, 14886, 14886, 14886, 14880,
            ],
            first: &[
                ("leaders", (384, Some(3095086625), 4245439894)),
                ("world", (384, Some(2950465754), 986026937)),
            ],
            over: None,
        },
        // Moved by item 5090 (run2092, state 384: the original's region 1
        // ends first and raises every seated leader's 0x2000000; region 3's
        // eleven cells take `who` 2 on 385, not 384): leaders 14,837 and
        // world 14,880 -> 14,886, whole; the game is whole.
        moved: Some(super::held_out::Score {
            states: 14886,
            agreed: [14886; 12],
            first: &[],
            over: None,
        }),
    }),
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                23993, 24001, 24001, 24001, 24001, 24001, 24001, 23838, 24001, 24001, 24001, 23987,
            ],
            first: &[
                ("units", (22160, Some(1715740366), 2020482768)),
                ("leaders", (384, Some(2664580333), 3814933602)),
                ("world", (384, Some(2950465754), 986026937)),
            ],
            over: None,
        },
        // Moved by item 5090 (row 127's leaf on the same map and seed, the
        // world's sums the same on 384): units 23,993, leaders 23,838 and
        // world 23,987 -> 24,001, whole; the game is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The sixteenth's line**: the games whole of those taken, and the games
/// taken, from [`SIXTEENTH_SCORES`] alone.
/// Item 5089: (3, 8) -> (4, 8), row 27 whole. Item 5090: (4, 8) -> (6, 8),
/// rows 127 and 147 whole.
pub(crate) const SIXTEENTH_LINE: (usize, usize) = (6, 8);

/// **The sixteenth is spent, and folds into the headline** (the pass of
/// 2026-12-06, second; DECISIONS 177 §2): the item whose landing built the
/// first leaf read off one of its rows, with all eight pinned as found,
/// which is where every battery has folded (entries 150 §1, 170 §3). The
/// drain left it off `Parity:` because it stands outside
/// `held_out::BATTERIES`, whose guard holds `SPENT`; its own guard is
/// `the_sixteenth_folds_at_its_first_leaf`. `None` is a battery no leaf was
/// built off, which adds nothing.
pub(crate) const SIXTEENTH_SPENT: Option<u32> = Some(5089);

/// `(whole now, declared)` for the headline (`sample::parity_line`):
/// [`SIXTEENTH_LINE`] once the battery is spent, nothing before.
pub(crate) fn folded_line() -> (usize, usize) {
    match SIXTEENTH_SPENT {
        Some(_) => SIXTEENTH_LINE,
        None => (0, 0),
    }
}

/// Where row `k`'s file and take sit: `item<N>-row<RRR>-24000.rcx` under
/// `~/ron-golden/recordings/`, and its run's `map-*/rontrace.log`, each
/// asked of the fixture audit.
fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
    let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let rcx = crate::testenv::experiment(&home.join("ron-golden/recordings"), &file_name(k));
    let run = home.join(format!("ron-golden/run{}", SIXTEENTH_RUNS[k]));
    let map = std::fs::read_dir(&run)
        .ok()
        .and_then(|d| {
            d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
            })
        })
        .unwrap_or_else(|| run.join("map-0"));
    (rcx, crate::testenv::experiment(&map, "rontrace.log"))
}

/// Row `k`'s recording's name.
fn file_name(k: usize) -> String {
    format!(
        "item{}-row{:03}-{SIXTEENTH_FRAMES}.rcx",
        SIXTEENTH_ITEMS[k], SIXTEENTH_ROWS[k]
    )
}

/// The row's block on the page after [`SIXTEENTH_FOURS`].
fn seated_page(
    roster: &crate::lobby::Roster,
    lobbies: &[crate::lobby::OnDisk],
    row: usize,
    fours: &Fours,
) -> Result<crate::lobby::Choices, String> {
    let lobby = crate::lobby::Lobby::parse(&lobbies[row].block).ok_or("the row's block")?;
    let mut c = crate::lobby::Choices::blank();
    for e in crate::lobby::events_for(&lobby, roster) {
        c.apply(&e, roster)?;
    }
    let partings = c.lobby().partings(&lobby);
    if !partings.is_empty() {
        return Err(format!("the page parts from the row: {partings:?}"));
    }
    if c.seats.len() != 2 {
        return Err(format!("{} seats as it stands, not two", c.seats.len()));
    }
    for e in fours.events(c.seats.len()) {
        c.apply(&e, roster).map_err(|why| format!("{e:?}: {why}"))?;
    }
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_out::tests::{in_flight, unfiled_here};

    struct Desk {
        roster: crate::lobby::Roster,
        lobbies: Vec<crate::lobby::OnDisk>,
        loaded: crate::load::Loaded,
    }

    fn desk() -> Option<Desk> {
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return None;
        };
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return None;
        };
        let roster = crate::lobby::Roster::read(inst.root()).expect("the roster");
        let lobbies = crate::lobby::lobbies_on_disk(&dir, crate::corpus::Ledger::of_tree())
            .expect("the logs");
        assert_eq!(
            lobbies.len(),
            crate::diff::START_LOBBIES,
            "the rows are of 161"
        );
        let loaded = crate::load::load(&inst).unwrap();
        Some(Desk {
            roster,
            lobbies,
            loaded,
        })
    }

    fn built(d: &Desk, c: &crate::lobby::Choices) -> (crate::diff::Built, Vec<String>) {
        let page = c.lobby();
        let (info, players) = page.borrowed();
        let start = crate::diff::from_lobby(&d.loaded, &info, &players, sim::Tuning::RON);
        let notes = start.notes.clone();
        (crate::diff::built_from_lobby(&d.loaded, start).0, notes)
    }

    /// **The sixteenth declaration** (item 5080's first act for row 127,
    /// item 5083's for five others, item 5086's for rows 7 and 87, each
    /// before any of its files):
    /// each row of [`SIXTEENTH_ROWS`] with [`SIXTEENTH_FOURS`] on the page
    /// holds `MAP_SIZE 3` and four seats on two teams of two; the start
    /// this crate builds from that block is 70 by 70; and the building
    /// human [`building_rule`](super::super::held_out::building_rule) reads
    /// off it is the row's of [`SIXTEENTH_HUMANS`]. `RON_HELD_OUT_PRINT=16`
    /// prints both tables as Rust.
    #[test]
    fn the_sixteenth_rows_are_the_rule_s_on_the_standard_map_with_four_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "16");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in SIXTEENTH_ROWS.iter().enumerate() {
            let c = seated_page(&d.roster, &d.lobbies, row, &SIXTEENTH_FOURS).expect("the page");
            assert_eq!(c.seats.len(), 4, "row {row}: four seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                SIXTEENTH_FOURS.teams.to_vec(),
                "row {row}: two teams of two"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 3; "),
                "row {row}: the Standard map: {info}"
            );
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (70, 70),
                "row {row}: the Standard map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, SIXTEENTH_ROUND_LAST);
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
            let want = &HELD_OUT_SIXTEENTH[k];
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
                Ok(SIXTEENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_SIXTEENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const SIXTEENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 7 is the sixteenth's rows, whole** (item 5086: none
    /// refused since `move_goody`'s good arm took Great Lakes' trough):
    /// every row of `lobbies_on_disk` congruent to 7 modulo 20 is on the
    /// list, once, in row order.
    #[test]
    fn residue_7_is_the_sixteenth_s_rows() {
        let all = SIXTEENTH_ROWS.to_vec();
        let residue: Vec<usize> = (0..crate::diff::START_LOBBIES)
            .filter(|r| r % 20 == 7)
            .collect();
        assert_eq!(all, residue);
        assert!(SIXTEENTH_ROWS.is_sorted(), "row order");
        for (k, h) in HELD_OUT_SIXTEENTH.iter().enumerate() {
            assert_eq!(h.row, SIXTEENTH_ROWS[k], "table row {k}");
        }
    }

    /// **The sixteenth's files are minted** (items 5080 and 5083): opt-in
    /// by `RON_SIXTEENTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=3 --seat 20 --seat 21
    /// --team 0=0 --team 1=1 --team 2=0 --team 3=1 --frame 1`), and
    /// `RON_SIXTEENTH_OUT=<dir>`. The start built from each draft's header
    /// must give the rule the row's human; the packages are minted again
    /// with its orders to one round before [`SIXTEENTH_FRAMES`], closing
    /// there, never over a file.
    #[test]
    fn the_sixteenth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SIXTEENTH_DRAFTS"),
            std::env::var_os("RON_SIXTEENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_SIXTEENTH_DRAFTS and RON_SIXTEENTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in SIXTEENTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, SIXTEENTH_ROUND_LAST),
                Ok(SIXTEENTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders =
                super::super::held_out::building_orders(&SIXTEENTH_HUMANS[k], SIXTEENTH_ROUND_LAST);
            rec.packages = crate::recgame::minted_packages(leader, &orders, SIXTEENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The sixteenth's files carry the declared lobby and orders** (items
    /// 5080 and 5083): `MAP_SIZE` 3 and `PLAYERS` 3 (the seats less one) in
    /// each file's option bytes, its four active slots the declaration's
    /// rows slot for slot, its packages the frame-0 order, the row's human's
    /// orders, and the closing package on [`SIXTEENTH_FRAMES`].
    #[test]
    fn the_sixteenth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_SIXTEENTH.iter().enumerate() {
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
                (3, 3),
                "row {}: the Standard map, four seats",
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
                super::super::held_out::building_orders(&SIXTEENTH_HUMANS[k], SIXTEENTH_ROUND_LAST),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (SIXTEENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// The last state of a take the original closed early, off its run's
    /// `receipt.json` (`ended_early`, `last_frame`): an unpinned take is
    /// scored to its own close, never past its last checksum set.
    fn closed_on(take: &std::path::Path) -> Option<i32> {
        let run = take.parent()?.parent()?;
        let text = std::fs::read_to_string(run.join("receipt.json")).ok()?;
        let v: serde_json::Value = serde_json::from_str(&text).ok()?;
        let r = v.as_array().and_then(|a| a.last()).unwrap_or(&v);
        if r.get("ended_early")?.as_bool()? {
            i32::try_from(r.get("last_frame")?.as_i64()?).ok()
        } else {
            None
        }
    }

    /// **The sixteenth's games score as pinned** (items 5080 and 5083):
    /// each row's file against its run's take, every state to the pin's
    /// last, held by [`held_verdict`](super::super::held_out::held_verdict).
    /// A take with no pin is red, unless it is in flight or another tree's.
    #[test]
    fn the_sixteenth_held_out_games_score_as_pinned() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let mut wrong: Vec<String> = Vec::new();
        for (k, &row) in SIXTEENTH_ROWS.iter().enumerate() {
            let run = SIXTEENTH_RUNS[k];
            let (Some(rcx), Some(take)) = paths(k) else {
                eprintln!("skipping: row {row} has no file or no run{run} take");
                continue;
            };
            let pin = &SIXTEENTH_SCORES[k];
            if pin.is_none() && in_flight(&take) {
                eprintln!("skipping: row {row} run{run} has no receipt and no pin, in flight");
                continue;
            }
            if pin.is_none() && unfiled_here(crate::corpus::Ledger::of_tree(), run) {
                eprintln!(
                    "skipping: row {row} run{run} has no pin and no section in this tree's \
                     docs/RUNS.md, another tree's take"
                );
                continue;
            }
            let until = pin.as_ref().map_or_else(|| closed_on(&take), |p| p.last);
            let score =
                match crate::checksum::playback::compare_until(inst.root(), &rcx, &take, until) {
                    Ok(s) => s,
                    Err(e) => {
                        wrong.push(format!("row {row} run{run}: not scored: {e}"));
                        continue;
                    }
                };
            let first: Vec<super::super::held_out::First> = crate::checksum::CHECKSUM_LINES
                .iter()
                .zip(&score.first)
                .filter_map(|(l, f)| f.map(|f| (l.0, f)))
                .collect();
            eprintln!(
                "HELD OUT row {row} run{run}: states {} agreed {:?} first {first:?} over {:?}",
                score.states, score.agreed, score.over
            );
            for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
                if let Some(d) = d {
                    eprintln!("  {}: {d}", line.0);
                }
            }
            let Some(pin) = pin else {
                wrong.push(format!(
                    "row {row}: run{run} is taken and SIXTEENTH_SCORES[{k}] is unpinned"
                ));
                continue;
            };
            let want = pin.moved.unwrap_or(pin.found);
            let got = (score.states, score.agreed, first, score.over);
            let (fails, drift) = super::super::held_out::held_verdict(&want, &got);
            for d in &drift {
                eprintln!("HELD OUT DRIFT row {row} run{run}: {d} (printed, not held)");
            }
            wrong.extend(
                fails
                    .into_iter()
                    .map(|f| format!("row {row} run{run}: {f}")),
            );
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// **The sixteenth's line, from its pins alone** (item 5083): the
    /// games whole now of those taken, and the games taken.
    #[test]
    fn the_sixteenth_held_out_line_reads_as_pinned() {
        let taken = SIXTEENTH_SCORES.iter().flatten().count();
        let whole = SIXTEENTH_SCORES
            .iter()
            .flatten()
            .map(|p| p.moved.unwrap_or(p.found))
            .filter(|s| s.first.is_empty() && s.agreed.iter().all(|&a| a == s.states))
            .count();
        assert_eq!((whole, taken), SIXTEENTH_LINE, "N whole, T taken");
    }

    /// **The sixteenth folds at its first leaf, with every row pinned**
    /// (the pass of 2026-12-06, second; DECISIONS 177 §2, on entries 150 §1
    /// and 170 §3). A row's `moved` column is a leaf a landing built off
    /// it. Held both ways: spent with a row untaken or no leaf built is
    /// red, and so is a leaf built on eight pins with the battery left off
    /// the headline, which is how the drain of 2026-12-06 read 128 of 128
    /// with two of these eight parted.
    #[test]
    fn the_sixteenth_folds_at_its_first_leaf() {
        let taken = SIXTEENTH_SCORES.iter().all(Option::is_some);
        let leaf = SIXTEENTH_SCORES.iter().flatten().any(|p| p.moved.is_some());
        assert_eq!(
            SIXTEENTH_SPENT.is_some(),
            taken && leaf,
            "SIXTEENTH_SPENT names the first leaf's item when all eight rows are pinned as found \
             and a leaf was built off one (every row taken: {taken}; a leaf built: {leaf})"
        );
        assert_eq!(
            folded_line(),
            if SIXTEENTH_SPENT.is_some() {
                SIXTEENTH_LINE
            } else {
                (0, 0)
            },
            "the headline takes the pinned line, or nothing"
        );
    }

    /// The queue's line for the sixteenth, from its pins alone: the games
    /// whole now, the games taken, the games whole as found, and each
    /// row's first parting now, in [`SIXTEENTH_ROWS`]' order.
    fn sixteenth_line() -> String {
        let whole = |s: &super::super::held_out::Score| {
            s.first.is_empty() && s.agreed.iter().all(|&a| a == s.states)
        };
        let found = SIXTEENTH_SCORES
            .iter()
            .flatten()
            .filter(|p| whole(&p.found))
            .count();
        let now: Vec<String> = SIXTEENTH_SCORES
            .iter()
            .map(|p| match p {
                None => "untaken".to_string(),
                Some(p) => {
                    let s = p.moved.unwrap_or(p.found);
                    s.first
                        .iter()
                        .map(|(_, (state, _, _))| *state)
                        .min()
                        .map_or_else(|| "whole".to_string(), |f| f.to_string())
                }
            })
            .collect();
        format!(
            "Parity held out, sixteenth: {} of {} whole \u{b7} {} taken \u{b7} {found} of {} as found \u{b7} \
             first partings {} now",
            SIXTEENTH_LINE.0,
            SIXTEENTH_ROWS.len(),
            SIXTEENTH_LINE.1,
            SIXTEENTH_ROWS.len(),
            now.join(" ")
        )
    }

    /// **The handoff carries the sixteenth's line** (the pass of
    /// 2026-12-06, second): the battery stands outside
    /// `held_out::BATTERIES`, so no guard of that table reads the queue for
    /// it, and its count stood in an item's prose. A worker re-pins the
    /// scores; the driver writes this line at the booking.
    #[test]
    fn the_handoff_s_sixteenth_line_is_the_pinned_scores() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/QUEUE.md");
        let q = std::fs::read_to_string(path).expect("docs/QUEUE.md");
        let want = sixteenth_line();
        let line = q
            .lines()
            .find(|l| l.starts_with("Parity held out, sixteenth:"));
        assert_eq!(
            line.map(str::trim_end),
            Some(want.as_str()),
            "docs/QUEUE.md's handoff carries `{want}` (`diff::held_sixteenth::SIXTEENTH_SCORES`), \
             under the `Parity held out, closed:` line"
        );
    }
}
