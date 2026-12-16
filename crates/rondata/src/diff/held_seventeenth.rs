//! **Parity held out, seventeenth** (item 5094; DECISIONS 177 §7): residue
//! 9's rows by the sixteenth's recipe (`held_sixteenth`), the Standard map
//! with four seats, two teams of two, the fifteenth's length and human. It
//! asks whether a second battery off the small map is as whole as the
//! small map became between the eleventh and the fifteenth. Declared whole,
//! eight rows, before any file: [`SEVENTEENTH_ROWS`]. Every row builds in
//! this crate's map chain at 70 by 70, so none stands refused. Row 109's
//! own lobby holds three seats (run1467's melee), so it takes the second
//! added computer alone, as the seventh's `NO_SEAT` row took the team
//! alone: four seats on every row.

use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FOURS, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The seventeenth's rows** (item 5094): residue 9's rows of
/// `lobbies_on_disk`, every one of them, each with [`SEVENTEENTH_FOURS`]
/// on the page.
pub(crate) const SEVENTEENTH_ROWS: [usize; 8] = [9, 29, 49, 69, 89, 109, 129, 149];

/// **The seventeenth's additions**, the sixteenth's: the Standard map;
/// Americans (20) and Indians (21) added; the human and the first added
/// computer team 0, the row's computer and the second team 1.
pub(crate) const SEVENTEENTH_FOURS: Fours = SIXTEENTH_FOURS;

/// Each row's seats as it stands, row for row with [`SEVENTEENTH_ROWS`]:
/// row 109's lobby holds three (the human, Napoleon and Ivan, team 0), so
/// it takes Indians alone ([`Fours::events`]).
pub(crate) const SEVENTEENTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 3, 2, 2];

/// **The seventeenth's recordings close on frame 24,000**, as the
/// sixteenth's and the fifteenth's.
pub(crate) const SEVENTEENTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The seventeenth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const SEVENTEENTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The seventeenth's rows, as declared** (item 5094, before any file):
/// each row of [`SEVENTEENTH_ROWS`] with [`SEVENTEENTH_FOURS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=17`. Each is played to
/// [`SEVENTEENTH_FRAMES`] with its human of [`SEVENTEENTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2190`
/// plus its place.
pub(crate) const HELD_OUT_SEVENTEENTH: [HeldOut; 8] = [
    HeldOut {
        row: 9,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xd145b9ef019b8f9c,
    },
    HeldOut {
        row: 29,
        capture: "gamelog-run1150-greatsahara-american-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 20; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Abraham Lincoln",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x7330c3de4af732f0,
    },
    HeldOut {
        row: 49,
        capture: "gamelog-run1251-eastindies-japanese-ancient-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 15; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Shogun Takauji Ashikaga",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xb09629df6e6d7332,
    },
    HeldOut {
        row: 69,
        capture: "gamelog-run1317-greatlakes-persian-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 23; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Cyrus the Great",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xca3e98956b9ccbec,
    },
    HeldOut {
        row: 89,
        capture: "gamelog-run1379-eastindies-greek-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xb1d273d23839b312,
    },
    HeldOut {
        row: 109,
        capture: "gamelog-run1467-greatsahara-information-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 10; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Napoleon",
            "flags 1; tribe 13; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Tsar Ivan the Terrible",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x8d16335d09e2bed4,
    },
    HeldOut {
        row: 129,
        capture: "gamelog-run645-greatsahara-egyptian-diff4-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 7; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pharaoh Ramesses II",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0x7bf05b6bb07ad478,
    },
    HeldOut {
        row: 149,
        capture: "gamelog-run975-greatlakes-lakota-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 3; PLAYERS 3; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 19; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Sitting Bull",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
        ],
        digest: 0xa2680928bc302eb6,
    },
];

/// **The seventeenth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_SEVENTEENTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`SEVENTEENTH_ROUND_LAST`].
pub(crate) const SEVENTEENTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 33336, y: 50328 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 35424, y: 50592 },
                },
                square: [
                    sim::Pos { x: 33336, y: 47928 },
                    sim::Pos { x: 35736, y: 47928 },
                    sim::Pos { x: 35736, y: 50328 },
                    sim::Pos { x: 33336, y: 50328 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 32160, y: 48288 })),
            Some((417, sim::Pos { x: 34464, y: 50400 })),
            Some((418, sim::Pos { x: 34656, y: 51552 })),
            Some((419, sim::Pos { x: 38496, y: 50400 })),
            Some((420, sim::Pos { x: 36384, y: 50208 })),
            Some((423, sim::Pos { x: 34080, y: 52512 })),
            Some((424, sim::Pos { x: 35424, y: 49632 })),
            Some((425, sim::Pos { x: 37536, y: 50976 })),
            Some((425, sim::Pos { x: 33120, y: 51744 })),
            Some((437, sim::Pos { x: 35040, y: 53472 })),
            Some((437, sim::Pos { x: 33504, y: 50400 })),
            Some((437, sim::Pos { x: 34464, y: 49440 })),
            Some((437, sim::Pos { x: 37536, y: 52512 })),
            Some((438, sim::Pos { x: 37344, y: 50016 })),
            Some((522, sim::Pos { x: 36000, y: 53472 })),
            Some((526, sim::Pos { x: 36384, y: 49248 })),
            Some((527, sim::Pos { x: 33120, y: 52704 })),
            Some((531, sim::Pos { x: 30816, y: 50208 })),
            Some((531, sim::Pos { x: 30816, y: 52896 })),
            Some((531, sim::Pos { x: 33120, y: 47328 })),
            Some((531, sim::Pos { x: 37728, y: 47328 })),
            Some((532, sim::Pos { x: 33504, y: 49440 })),
            Some((533, sim::Pos { x: 34848, y: 48480 })),
            Some((531, sim::Pos { x: 31200, y: 49248 })),
            Some((531, sim::Pos { x: 39456, y: 48096 })),
            Some((534, sim::Pos { x: 32160, y: 52512 })),
            Some((534, sim::Pos { x: 33888, y: 48480 })),
            Some((531, sim::Pos { x: 32160, y: 47328 })),
            Some((534, sim::Pos { x: 32544, y: 49632 })),
            Some((531, sim::Pos { x: 31200, y: 48288 })),
            Some((531, sim::Pos { x: 38688, y: 47136 })),
            Some((531, sim::Pos { x: 31200, y: 47328 })),
            Some((534, sim::Pos { x: 39264, y: 53088 })),
            Some((534, sim::Pos { x: 31200, y: 51552 })),
            Some((534, sim::Pos { x: 39648, y: 47136 })),
            Some((414, sim::Pos { x: 36768, y: 46944 })),
            Some((417, sim::Pos { x: 34080, y: 53472 })),
            Some((417, sim::Pos { x: 36960, y: 53472 })),
            Some((417, sim::Pos { x: 37344, y: 49056 })),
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
            Some((524, sim::Pos { x: 21984, y: 7392 })),
            Some((526, sim::Pos { x: 19104, y: 4320 })),
            Some((527, sim::Pos { x: 18144, y: 4896 })),
            Some((528, sim::Pos { x: 20064, y: 4128 })),
            Some((526, sim::Pos { x: 20064, y: 10080 })),
            Some((447, sim::Pos { x: 18144, y: 9120 })),
            Some((520, sim::Pos { x: 21984, y: 5088 })),
            Some((524, sim::Pos { x: 17568, y: 6048 })),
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
            Some((417, sim::Pos { x: 47520, y: 19872 })),
            Some((418, sim::Pos { x: 47520, y: 17760 })),
            Some((437, sim::Pos { x: 48480, y: 20448 })),
            Some((437, sim::Pos { x: 49440, y: 18144 })),
            Some((437, sim::Pos { x: 49440, y: 20640 })),
            Some((521, sim::Pos { x: 50208, y: 19104 })),
            Some((414, sim::Pos { x: 49824, y: 23904 })),
            Some((414, sim::Pos { x: 50784, y: 23520 })),
            Some((417, sim::Pos { x: 47520, y: 20832 })),
            Some((418, sim::Pos { x: 48480, y: 17376 })),
            Some((432, sim::Pos { x: 51360, y: 20256 })),
            Some((437, sim::Pos { x: 46560, y: 19680 })),
            Some((521, sim::Pos { x: 50400, y: 20064 })),
            Some((526, sim::Pos { x: 48480, y: 21408 })),
            Some((527, sim::Pos { x: 49440, y: 17184 })),
            Some((528, sim::Pos { x: 49440, y: 21600 })),
            Some((414, sim::Pos { x: 46560, y: 22368 })),
            Some((417, sim::Pos { x: 50400, y: 18144 })),
            Some((418, sim::Pos { x: 46176, y: 18336 })),
            Some((419, sim::Pos { x: 46560, y: 17376 })),
            Some((420, sim::Pos { x: 47520, y: 21792 })),
            Some((423, sim::Pos { x: 48480, y: 22368 })),
            Some((419, sim::Pos { x: 48480, y: 16416 })),
            Some((418, sim::Pos { x: 49440, y: 16224 })),
            Some((419, sim::Pos { x: 45600, y: 17184 })),
            Some((427, sim::Pos { x: 50400, y: 21024 })),
            Some((427, sim::Pos { x: 51168, y: 19104 })),
            Some((427, sim::Pos { x: 50400, y: 17184 })),
            Some((427, sim::Pos { x: 45600, y: 19680 })),
            Some((427, sim::Pos { x: 49440, y: 22560 })),
            Some((428, sim::Pos { x: 45216, y: 18144 })),
            Some((430, sim::Pos { x: 47520, y: 22752 })),
            Some((432, sim::Pos { x: 51360, y: 17760 })),
            Some((439, sim::Pos { x: 46560, y: 21408 })),
            Some((439, sim::Pos { x: 50400, y: 21984 })),
            Some((439, sim::Pos { x: 50400, y: 16224 })),
            Some((439, sim::Pos { x: 45600, y: 21600 })),
            Some((439, sim::Pos { x: 48480, y: 15456 })),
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
            Some((414, sim::Pos { x: 36768, y: 46944 })),
            Some((414, sim::Pos { x: 30816, y: 50208 })),
            Some((417, sim::Pos { x: 36960, y: 53472 })),
            Some((418, sim::Pos { x: 32544, y: 50592 })),
            Some((419, sim::Pos { x: 39072, y: 51360 })),
            Some((420, sim::Pos { x: 33312, y: 49440 })),
            Some((418, sim::Pos { x: 32160, y: 51552 })),
            Some((417, sim::Pos { x: 37344, y: 49632 })),
            Some((418, sim::Pos { x: 32160, y: 52512 })),
            Some((419, sim::Pos { x: 39264, y: 49440 })),
            Some((420, sim::Pos { x: 36576, y: 48672 })),
            Some((427, sim::Pos { x: 33888, y: 48480 })),
            Some((427, sim::Pos { x: 38880, y: 52320 })),
            Some((427, sim::Pos { x: 32352, y: 49632 })),
            Some((427, sim::Pos { x: 32160, y: 53472 })),
            Some((428, sim::Pos { x: 38880, y: 53280 })),
            Some((430, sim::Pos { x: 37536, y: 48096 })),
            Some((439, sim::Pos { x: 37920, y: 51360 })),
            Some((439, sim::Pos { x: 33312, y: 53664 })),
            Some((439, sim::Pos { x: 34464, y: 47520 })),
            Some((439, sim::Pos { x: 31200, y: 51552 })),
            Some((439, sim::Pos { x: 31200, y: 52512 })),
            Some((439, sim::Pos { x: 38496, y: 48480 })),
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
            Some((432, sim::Pos { x: 51360, y: 20256 })),
            Some((437, sim::Pos { x: 50400, y: 18912 })),
            Some((437, sim::Pos { x: 46560, y: 19680 })),
            Some((437, sim::Pos { x: 48480, y: 21408 })),
            Some((438, sim::Pos { x: 50400, y: 17952 })),
            Some((521, sim::Pos { x: 50400, y: 19872 })),
            Some((526, sim::Pos { x: 49440, y: 16992 })),
            Some((527, sim::Pos { x: 49440, y: 21600 })),
            Some((528, sim::Pos { x: 47520, y: 21792 })),
            Some((529, sim::Pos { x: 48480, y: 22368 })),
            Some((531, sim::Pos { x: 47328, y: 22752 })),
            Some((531, sim::Pos { x: 49632, y: 22752 })),
            Some((414, sim::Pos { x: 46368, y: 22368 })),
            Some((531, sim::Pos { x: 44640, y: 18912 })),
            Some((531, sim::Pos { x: 48672, y: 23328 })),
            Some((531, sim::Pos { x: 50784, y: 23712 })),
            Some((531, sim::Pos { x: 45792, y: 23520 })),
            Some((414, sim::Pos { x: 44832, y: 23520 })),
            Some((415, sim::Pos { x: 43872, y: 23904 })),
            Some((417, sim::Pos { x: 50400, y: 20832 })),
            Some((418, sim::Pos { x: 46176, y: 18336 })),
            Some((419, sim::Pos { x: 46560, y: 17376 })),
            Some((420, sim::Pos { x: 48672, y: 16032 })),
            Some((427, sim::Pos { x: 51360, y: 18912 })),
            Some((427, sim::Pos { x: 45600, y: 19680 })),
            Some((427, sim::Pos { x: 50400, y: 16992 })),
            Some((427, sim::Pos { x: 49632, y: 16032 })),
            Some((428, sim::Pos { x: 45600, y: 17376 })),
            Some((430, sim::Pos { x: 50592, y: 22752 })),
            Some((432, sim::Pos { x: 51360, y: 17760 })),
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
                    scout_to: sim::Pos { x: 23544, y: 8088 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 20064, y: 6048 },
                },
                square: [
                    sim::Pos { x: 23544, y: 10488 },
                    sim::Pos { x: 21144, y: 10488 },
                    sim::Pos { x: 21144, y: 8088 },
                    sim::Pos { x: 23544, y: 8088 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 16800, y: 3744 })),
            Some((417, sim::Pos { x: 20064, y: 8160 })),
            Some((418, sim::Pos { x: 19104, y: 6240 })),
            Some((420, sim::Pos { x: 21024, y: 5856 })),
            Some((420, sim::Pos { x: 21024, y: 8160 })),
            Some((423, sim::Pos { x: 19104, y: 8544 })),
            Some((424, sim::Pos { x: 20064, y: 5088 })),
            Some((425, sim::Pos { x: 19104, y: 5280 })),
            Some((425, sim::Pos { x: 20064, y: 9120 })),
            Some((437, sim::Pos { x: 18144, y: 7200 })),
            Some((437, sim::Pos { x: 18144, y: 8160 })),
            Some((437, sim::Pos { x: 21024, y: 4896 })),
            Some((437, sim::Pos { x: 21024, y: 9120 })),
            Some((438, sim::Pos { x: 19104, y: 9504 })),
            Some((522, sim::Pos { x: 21984, y: 7392 })),
            Some((526, sim::Pos { x: 19104, y: 4320 })),
            Some((527, sim::Pos { x: 18144, y: 4896 })),
            Some((528, sim::Pos { x: 20064, y: 4128 })),
            Some((529, sim::Pos { x: 20064, y: 10080 })),
            Some((531, sim::Pos { x: 16800, y: 10272 })),
            Some((531, sim::Pos { x: 23328, y: 10272 })),
            Some((532, sim::Pos { x: 21984, y: 4896 })),
            Some((533, sim::Pos { x: 22944, y: 6432 })),
            Some((531, sim::Pos { x: 24096, y: 4512 })),
            Some((531, sim::Pos { x: 18720, y: 2400 })),
            Some((534, sim::Pos { x: 21024, y: 3936 })),
            Some((534, sim::Pos { x: 21024, y: 10080 })),
            Some((531, sim::Pos { x: 21408, y: 2400 })),
            Some((534, sim::Pos { x: 23136, y: 5472 })),
            Some((531, sim::Pos { x: 15456, y: 5664 })),
            Some((531, sim::Pos { x: 24672, y: 5664 })),
            Some((531, sim::Pos { x: 15456, y: 8352 })),
            Some((534, sim::Pos { x: 19104, y: 10464 })),
            Some((534, sim::Pos { x: 18144, y: 3936 })),
            Some((534, sim::Pos { x: 18144, y: 10080 })),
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
                    scout_to: sim::Pos { x: 32568, y: 53400 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 35424, y: 50592 },
                },
                square: [
                    sim::Pos { x: 32568, y: 51000 },
                    sim::Pos { x: 34968, y: 51000 },
                    sim::Pos { x: 34968, y: 53400 },
                    sim::Pos { x: 32568, y: 53400 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 4,
        },
        places: &[
            Some((414, sim::Pos { x: 32160, y: 48288 })),
            Some((417, sim::Pos { x: 36384, y: 50592 })),
            Some((418, sim::Pos { x: 34656, y: 51552 })),
            Some((419, sim::Pos { x: 38496, y: 50400 })),
            Some((420, sim::Pos { x: 36000, y: 52896 })),
            Some((423, sim::Pos { x: 34464, y: 50208 })),
            Some((424, sim::Pos { x: 35424, y: 49632 })),
            Some((425, sim::Pos { x: 36960, y: 52896 })),
            Some((425, sim::Pos { x: 33312, y: 51744 })),
            Some((437, sim::Pos { x: 36384, y: 49632 })),
            Some((437, sim::Pos { x: 33504, y: 50400 })),
            Some((437, sim::Pos { x: 37344, y: 50400 })),
            Some((437, sim::Pos { x: 33504, y: 52704 })),
            Some((438, sim::Pos { x: 34464, y: 49248 })),
            Some((522, sim::Pos { x: 34464, y: 53472 })),
            Some((526, sim::Pos { x: 37920, y: 52896 })),
            Some((527, sim::Pos { x: 33504, y: 49440 })),
            Some((531, sim::Pos { x: 30816, y: 50208 })),
            Some((531, sim::Pos { x: 30816, y: 52896 })),
            Some((531, sim::Pos { x: 33120, y: 47328 })),
            Some((531, sim::Pos { x: 37728, y: 47328 })),
            Some((532, sim::Pos { x: 32352, y: 51936 })),
            Some((534, sim::Pos { x: 32544, y: 52896 })),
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
            Some((417, sim::Pos { x: 37344, y: 49440 })),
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
];

/// **The seventeenth's pins, as found** (item 5094, runs 2190 to 2197,
/// 2026-12-06), each row's score against its run's take to its last
/// state; the `// runNNNN: row R` line over each entry is what
/// `repin_held.py` keys on. The original closed rows 9, 29, 49, 89, 109
/// and 149 early (on 7225, 9609, 6274, 6343, 9657 and 12799); rows 69 and
/// 129 ran to 24,000. **Six of eight whole as found**: rows 9, 49, 69, 89,
/// 129 and 149 agree on all twelve lines on every state, state 0 included.
/// Row 29 parts on units and guys on 6701 (9,607 of 9,610 each). Row 109,
/// whose own lobby seats three, parts on units, builds and leaders on 2551
/// and on every line but walls after. Ours' game is over before the
/// original's close on none of the eight.
pub(crate) const SEVENTEENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2190: row 9
    Some(super::held_out::FirstScore {
        last: Some(7225),
        found: super::held_out::Score {
            states: 7226,
            agreed: [
                7226, 7226, 7226, 7226, 7226, 7226, 7226, 7226, 7226, 7226, 7226, 7226,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2191: row 29
    Some(super::held_out::FirstScore {
        last: Some(9609),
        found: super::held_out::Score {
            states: 9610,
            agreed: [
                9607, 9610, 9610, 9610, 9610, 9610, 9607, 9610, 9610, 9610, 9610, 9610,
            ],
            first: &[
                ("units", (6701, Some(1249608092), 2035516494)),
                ("guys", (6701, Some(1244715552), 688905157)),
            ],
            over: None,
        },
        // Moved by item 5104 (run2198, state 6701, units range 11173,
        // record 98, who 3's Citizen `3/98`: `z` ours 83, theirs 143; a
        // nuke's crater refreshes no stored height, so the six Citizens in
        // it keep 143 until their next `set_new_location`): units and guys
        // 9,607 -> 9,610, first parting 6701 -> none; the game is whole.
        moved: Some(super::held_out::Score {
            states: 9610,
            agreed: [9610; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2192: row 49
    Some(super::held_out::FirstScore {
        last: Some(6274),
        found: super::held_out::Score {
            states: 6275,
            agreed: [
                6275, 6275, 6275, 6275, 6275, 6275, 6275, 6275, 6275, 6275, 6275, 6275,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2193: row 69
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
    // run2194: row 89
    Some(super::held_out::FirstScore {
        last: Some(6343),
        found: super::held_out::Score {
            states: 6344,
            agreed: [
                6344, 6344, 6344, 6344, 6344, 6344, 6344, 6344, 6344, 6344, 6344, 6344,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2195: row 109
    Some(super::held_out::FirstScore {
        last: Some(9657),
        found: super::held_out::Score {
            states: 9658,
            agreed: [
                2551, 2551, 9658, 9376, 6868, 2610, 2553, 2551, 2576, 3499, 3122, 2554,
            ],
            first: &[
                ("units", (2551, Some(2238867990), 1607688648)),
                ("builds", (2551, Some(2719239891), 1586188438)),
                ("ammo", (3041, Some(1325795805), 1)),
                ("deaths", (3077, Some(2936802849), 1)),
                ("groups", (2610, Some(1369980594), 2459516535)),
                ("guys", (2553, Some(3996201888), 2446799719)),
                ("leaders", (2551, Some(1817215640), 450200218)),
                ("cities", (2576, Some(719535230), 909262048)),
                ("items", (2865, Some(2834776916), 2875147094)),
                ("goods", (3114, Some(1243027184), 1365579509)),
                ("world", (2554, Some(3776630883), 2650263567)),
            ],
            over: None,
        },
        // Moved by item 5106 (run2199, state 2551, units record `1/59`,
        // Napoleon's Citizen: `order.type` ours 7 gather on Farm `1/2002`,
        // theirs 6 build on Space Program `1/2026`; `Wall::process`'s site
        // recruiter measures Ivan's rival `2/2035` on its live clock, 902,255
        // with the President near, not the stored 1,200,000): eleven lines
        // whole on 9,658 states, units 2,551 -> 9,658; leaders 2,551 ->
        // 5,977, first parting 2551 -> 5977 (leaders). Moved by item 5108
        // (run2215, state 5977, leaders record 1, Napoleon's `bucket[2]`
        // wealth ours 6411 theirs 6461, `bucket[5]` oil ours 10066 theirs
        // 9966: `market_speculation` sells a hundred oil at `SUPER_SELL` 50
        // under his held Supercollider, the clamp `calc_market_prices` did
        // not carry): twelve lines whole on 9,658 states, leaders 5,977 ->
        // 9,658, first parting 5977 -> none.
        moved: Some(super::held_out::Score {
            states: 9658,
            agreed: [9658; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2196: row 129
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
    // run2197: row 149
    Some(super::held_out::FirstScore {
        last: Some(12799),
        found: super::held_out::Score {
            states: 12800,
            agreed: [
                12800, 12800, 12800, 12800, 12800, 12800, 12800, 12800, 12800, 12800, 12800, 12800,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The seventeenth's line**: the games whole of those taken, and the
/// games taken, from [`SEVENTEENTH_SCORES`] alone. Item 5094: (0, 0) ->
/// (6, 8), all eight taken and pinned as found. Item 5104: (6, 8) -> (7,
/// 8), row 29 whole (a nuke's crater holds the heights it moves). Item
/// 5108: (7, 8) -> (8, 8), row 109 whole (a held Supercollider's market
/// clamp).
pub(crate) const SEVENTEENTH_LINE: (usize, usize) = (8, 8);

/// **The seventeenth battery** (item 5094; DECISIONS 177 §7), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 9)
/// read it as they read the sixteen. Item 5094 mints every file; row `k`
/// is `run2190 + k`.
pub(crate) const SEVENTEENTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, seventeenth",
    item: 5094,
    run: 2190,
    runs: &[],
    items: &[],
    table: &HELD_OUT_SEVENTEENTH,
    scores: &SEVENTEENTH_SCORES,
    scores_name: "SEVENTEENTH_SCORES",
    line: SEVENTEENTH_LINE,
    frames: SEVENTEENTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`SEVENTEENTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&SEVENTEENTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{SEVENTEENTH_FRAMES}.rcx",
            SEVENTEENTH.item_of(k),
            SEVENTEENTH_ROWS[k]
        )
    }

    /// **The seventeenth declaration** (item 5094's first act, before any
    /// file): each row of [`SEVENTEENTH_ROWS`] with [`SEVENTEENTH_FOURS`]
    /// on the page, from its [`SEVENTEENTH_OWN`] seats, holds `MAP_SIZE 3`
    /// and four seats on two teams of two; the start this crate builds from
    /// that block is 70 by 70; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`SEVENTEENTH_HUMANS`]. `RON_HELD_OUT_PRINT=17`
    /// prints both tables as Rust.
    #[test]
    fn the_seventeenth_rows_are_the_rule_s_on_the_standard_map_with_four_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "17");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in SEVENTEENTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &SEVENTEENTH_FOURS,
                SEVENTEENTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 4, "row {row}: four seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                SEVENTEENTH_FOURS.teams.to_vec(),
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
            let got = super::super::held_out::building_rule(&b, SEVENTEENTH_ROUND_LAST);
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
            let want = &HELD_OUT_SEVENTEENTH[k];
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
                Ok(SEVENTEENTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_SEVENTEENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const SEVENTEENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 9 is the seventeenth's rows, whole**: every row of
    /// `lobbies_on_disk` congruent to 9 modulo 20 is on the list, once, in
    /// row order, and the table is row for row with it.
    #[test]
    fn residue_9_is_the_seventeenth_s_rows() {
        let residue: Vec<usize> = (0..crate::diff::START_LOBBIES)
            .filter(|r| r % 20 == 9)
            .collect();
        assert_eq!(SEVENTEENTH_ROWS.to_vec(), residue);
        for (k, h) in HELD_OUT_SEVENTEENTH.iter().enumerate() {
            assert_eq!(h.row, SEVENTEENTH_ROWS[k], "table row {k}");
        }
    }

    /// **The seventeenth's files are minted** (item 5094): opt-in by
    /// `RON_SEVENTEENTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=3 --seat 20 --seat 21
    /// --team 0=0 --team 1=1 --team 2=0 --team 3=1 --frame 1`; row 109
    /// `--seat 21` alone), and `RON_SEVENTEENTH_OUT=<dir>`. The start built
    /// from each draft's header must give the rule the row's human; the
    /// packages are minted again with its orders to one round before
    /// [`SEVENTEENTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_seventeenth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_SEVENTEENTH_DRAFTS"),
            std::env::var_os("RON_SEVENTEENTH_OUT"),
        ) else {
            eprintln!("skipping: RON_SEVENTEENTH_DRAFTS and RON_SEVENTEENTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in SEVENTEENTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, SEVENTEENTH_ROUND_LAST),
                Ok(SEVENTEENTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &SEVENTEENTH_HUMANS[k],
                SEVENTEENTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, SEVENTEENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The seventeenth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 3 and `PLAYERS` 3 (the seats less one) in each file's
    /// option bytes, its four active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`SEVENTEENTH_FRAMES`].
    #[test]
    fn the_seventeenth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_SEVENTEENTH.iter().enumerate() {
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
                super::super::held_out::building_orders(
                    &SEVENTEENTH_HUMANS[k],
                    SEVENTEENTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (SEVENTEENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 9 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_9() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[0]);
    }

    /// Single-row score pin for row 29 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_29() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[1]);
    }

    /// Single-row score pin for row 49 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_49() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[2]);
    }

    /// Single-row score pin for row 69 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_69() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[3]);
    }

    /// Single-row score pin for row 89 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_89() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[4]);
    }

    /// Single-row score pin for row 109 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_109() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[5]);
    }

    /// Single-row score pin for row 129 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_129() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[6]);
    }

    /// Single-row score pin for row 149 (split for parallel gate scheduling).
    #[test]
    fn the_seventeenth_held_out_games_score_as_pinned_row_149() {
        super::super::held_out::tests::games_score_rows_as_pinned(&SEVENTEENTH, &[7]);
    }

    /// **Row 29's crater holds the heights it moves** (item 5104,
    /// `docs/RECGAME.md` §29): on the tick to 6701 a nuke lands among six
    /// of who=3's Citizens (TI 50, `PEASANTS`) round (36300, 49900), and
    /// `Nuke::add_nuke@0092ba30`'s tail, `TerrainOut::terraform_for_nuke@00869ca0`,
    /// lowers the ground under them and refreshes no stored height. Theirs
    /// reads `3/98`'s `z` 143 on 6701 where the crater's ground reads 83,
    /// and its figure's `z` and `last_z` 143; each is written again at the
    /// unit's next `set_new_location`. As found ours read the ground live
    /// and parted units and guys on 6701 to 6703 (run2198, eighteen ranges
    /// on 6701); both sums are theirs now.
    #[test]
    fn row_29_s_citizens_keep_their_height_over_a_nuke_s_crater_on_run2198() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let k = SEVENTEENTH_ROWS
            .iter()
            .position(|&r| r == 29)
            .expect("row 29");
        let (Some(rcx), _) = paths(k) else {
            eprintln!("skipping: row 29's recording is missing");
            return;
        };
        let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("row 29's file");
        let loaded = crate::load::load(&inst).expect("the install loads");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = crate::input::Stream::pump(&rec);
        while built.sim.frame < 6700 {
            stream.apply(built.sim.frame as i32, &mut built);
            built.sim.command().tick();
        }
        let blasts = built.sim.combat.nukes.blasts.len();
        stream.apply(built.sim.frame as i32, &mut built);
        built.sim.command().tick();
        assert_eq!(
            built.sim.combat.nukes.blasts.len(),
            blasts + 1,
            "a nuke lands on the tick to 6701"
        );
        let u = built
            .sim
            .units
            .iter()
            .position(|u| u.owner == 3 && u.index == 98 && u.alive())
            .expect("3/98 stands on 6701");
        assert_eq!(built.sim.units[u].z_held, Some(143), "3/98's `z` held");
        assert_eq!(
            built.sim.units[u].guys[0].z_held.map(|(_, z)| z),
            Some(143),
            "its figure's `z` held"
        );
        assert_eq!(
            built.sim.units[u].guys[0].last_z_held,
            Some(143),
            "its figure's `last_z` held"
        );
        assert_eq!(
            built.sim.checksum_units().adler(),
            2_035_516_494,
            "theirs' units sum on 6701"
        );
        assert_eq!(
            built.sim.checksum_guys().adler(),
            688_905_157,
            "theirs' guys sum on 6701"
        );
    }

    /// **The seventeenth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_seventeenth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&SEVENTEENTH);
    }
}
