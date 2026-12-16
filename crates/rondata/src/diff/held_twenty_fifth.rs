//! **Parity held out, twenty-fifth** (item 5230; DECISIONS 179 §4, 182 §3,
//! 184 §6): residue 8's rows, the seventh battery's, played again on the
//! Huge map with eight seats, four teams of two, the fifteenth's length and
//! human: the nineteenth's recipe, the row rule's next at the Huge size
//! (`a_battery_s_rows_are_the_row_rule_s`). The seventh battery played these
//! eight lobbies on the small map with three seats; the original has not
//! played any of them at the Huge size with eight. Declared whole, eight
//! rows, before any file: [`TWENTY_FIFTH_ROWS`]. Every row's lobby holds
//! two seats of its own but row 108's melee, three, as the twentieth's row
//! 110 did, and each reaches eight with item 5100's Huge additions; every
//! row builds in this crate's map chain at 90 by 90 and gives the rule a
//! human, so none stands refused. The lobbies' own AI tribes are 8, 13,
//! 16, 11, 17, 5 and 7, 13 and 3, row for row; one row seats a tribe
//! twice, as the twenty-fourth's row 93 did: row 108 two Egyptians
//! (Ramesses II, the lobby's, and Cleopatra, the sixth addition).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The twenty-fifth's rows** (item 5230): residue 8's rows of
/// `lobbies_on_disk`, the rule's eight (four Great Sahara, three East
/// Indies and one Great Lakes by their `MAP_STYLE`),
/// each with [`TWENTY_FIFTH_EIGHTS`] on the page.
pub(crate) const TWENTY_FIFTH_ROWS: [usize; 8] = [8, 28, 48, 68, 88, 108, 128, 148];

/// **The twenty-fifth's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-fourth's: the Huge map (`MAP_SIZE` 5); the six nations item 5100's
/// Huge lobbies add in that seat order; four teams of two by place (0, 1,
/// 0, 1, 2, 3, 2, 3). Row 108's lobby holds three seats and takes the
/// last five ([`TWENTY_FIFTH_OWN`]).
pub(crate) const TWENTY_FIFTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`TWENTY_FIFTH_ROWS`]: two, but row 108's melee three (the human,
/// Pericles and Ramesses II, team 0), which takes the additions after the
/// first ([`Fours::events`]), as the twentieth's row 110 did (item 5145):
/// eight seats either way.
const TWENTY_FIFTH_OWN: [usize; 8] = [2, 2, 2, 2, 2, 3, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`TWENTY_FIFTH_ROWS`]: 90 by 90, the Huge `mapsizes` row, every one; no
/// row is a New World (`MAP_STYLE` 16), whose eleven tenths widened the
/// nineteenth's row 20 to 100 (`docs/START.md` §2, step 1).
const TWENTY_FIFTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The twenty-fifth's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const TWENTY_FIFTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The twenty-fifth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const TWENTY_FIFTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The twenty-fifth's rows, as declared** (item 5230, before any file):
/// each row of [`TWENTY_FIFTH_ROWS`] with [`TWENTY_FIFTH_EIGHTS`] on the page,
/// printed by `RON_HELD_OUT_PRINT=25`. Each is played to
/// [`TWENTY_FIFTH_FRAMES`] with its human of [`TWENTY_FIFTH_HUMANS`]
/// ([`building_orders`](super::held_out::building_orders)) as `run2435`
/// plus its place.
pub(crate) const HELD_OUT_TWENTY_FIFTH: [HeldOut; 8] = [
    HeldOut {
        row: 8,
        capture: "gamelog-run1010-greatsahara-turkish-diff3-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x873afce417665acc,
    },
    HeldOut {
        row: 28,
        capture: "gamelog-run1148-eastindies-russian-modern-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 6; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8ccca10875ee8e24,
    },
    HeldOut {
        row: 48,
        capture: "gamelog-run1249-greatsahara-korean-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x9fd64019317a8610,
    },
    HeldOut {
        row: 68,
        capture: "gamelog-run1315-eastindies-british-classical-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe2682d10ce743f7b,
    },
    HeldOut {
        row: 88,
        capture: "gamelog-run1377-eastindies-mongol-medieval-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 2; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x2a53d0229e1489db,
    },
    HeldOut {
        row: 108,
        capture: "gamelog-run1449-greatsahara-classical-melee-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 1; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 7; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; Pharaoh Ramesses II",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x7da6788b9217ddd1,
    },
    HeldOut {
        row: 128,
        capture: "gamelog-run644-greatlakes-russian-diff2-24k-trace.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xc675ffc64771222c,
    },
    HeldOut {
        row: 148,
        capture: "gamelog-run972-greatsahara-bantu-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe5351ced9fea6726,
    },
];

/// **The twenty-fifth's humans**, as [`building_rule`](super::held_out::building_rule)
/// reads each off the start this crate builds from its row of
/// [`HELD_OUT_TWENTY_FIFTH`]: §9's orders, the square, the kinds' objects,
/// and a building, a train and a research a round to
/// [`TWENTY_FIFTH_ROUND_LAST`].
pub(crate) const TWENTY_FIFTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 45624, y: 8856 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 45984, y: 10464 },
                },
                square: [
                    sim::Pos { x: 45624, y: 11256 },
                    sim::Pos { x: 48024, y: 11256 },
                    sim::Pos { x: 48024, y: 8856 },
                    sim::Pos { x: 45624, y: 8856 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 47520, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 9120 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 48096, y: 11040 })),
            Some((424, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45600, y: 11424 })),
            Some((425, sim::Pos { x: 45024, y: 10464 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 9504 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((437, sim::Pos { x: 49056, y: 11040 })),
            Some((438, sim::Pos { x: 48288, y: 12000 })),
            Some((522, sim::Pos { x: 47136, y: 11040 })),
            Some((526, sim::Pos { x: 44640, y: 11424 })),
            Some((527, sim::Pos { x: 45792, y: 12384 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 47712, y: 12960 })),
            Some((533, sim::Pos { x: 49248, y: 12000 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((532, sim::Pos { x: 46752, y: 13152 })),
            Some((534, sim::Pos { x: 44832, y: 12384 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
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
                    scout_to: sim::Pos { x: 44856, y: 11160 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 44856, y: 13560 },
                    sim::Pos { x: 47256, y: 13560 },
                    sim::Pos { x: 47256, y: 11160 },
                    sim::Pos { x: 44856, y: 11160 },
                ],
            },
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 45984, y: 10656 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 46944, y: 11232 })),
            Some((423, sim::Pos { x: 47904, y: 11232 })),
            Some((424, sim::Pos { x: 45984, y: 11616 })),
            Some((425, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 48480, y: 8928 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((438, sim::Pos { x: 45024, y: 11040 })),
            Some((521, sim::Pos { x: 48864, y: 10080 })),
            Some((526, sim::Pos { x: 47904, y: 12192 })),
            Some((527, sim::Pos { x: 48096, y: 7968 })),
            Some((528, sim::Pos { x: 48864, y: 11808 })),
            Some((414, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 45984, y: 12576 })),
            Some((418, sim::Pos { x: 46176, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 45024, y: 12000 })),
            Some((418, sim::Pos { x: 47136, y: 7200 })),
            Some((417, sim::Pos { x: 44064, y: 10080 })),
            Some((418, sim::Pos { x: 46176, y: 6624 })),
            Some((419, sim::Pos { x: 43488, y: 7392 })),
            Some((420, sim::Pos { x: 49056, y: 7968 })),
            Some((423, sim::Pos { x: 49824, y: 11040 })),
            Some((424, sim::Pos { x: 46944, y: 13152 })),
            Some((425, sim::Pos { x: 48096, y: 7008 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((428, sim::Pos { x: 48864, y: 12768 })),
            Some((430, sim::Pos { x: 49824, y: 12000 })),
            Some((439, sim::Pos { x: 49440, y: 9120 })),
            Some((439, sim::Pos { x: 44064, y: 11040 })),
            Some((439, sim::Pos { x: 44064, y: 12000 })),
            Some((439, sim::Pos { x: 45024, y: 12960 })),
            Some((439, sim::Pos { x: 45984, y: 13536 })),
            Some((439, sim::Pos { x: 50016, y: 8160 })),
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
            Some((414, sim::Pos { x: 17568, y: 58848 })),
            Some((417, sim::Pos { x: 18912, y: 61344 })),
            Some((418, sim::Pos { x: 21600, y: 59808 })),
            Some((419, sim::Pos { x: 18912, y: 60384 })),
            Some((420, sim::Pos { x: 18720, y: 62304 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((417, sim::Pos { x: 24480, y: 62688 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((419, sim::Pos { x: 18528, y: 59424 })),
            Some((420, sim::Pos { x: 18720, y: 63264 })),
            Some((427, sim::Pos { x: 22368, y: 65376 })),
            Some((427, sim::Pos { x: 24480, y: 60768 })),
            Some((427, sim::Pos { x: 18720, y: 64224 })),
            Some((427, sim::Pos { x: 25056, y: 61728 })),
            Some((428, sim::Pos { x: 24864, y: 63648 })),
            Some((430, sim::Pos { x: 23328, y: 65568 })),
            Some((432, sim::Pos { x: 20448, y: 65760 })),
            Some((439, sim::Pos { x: 19488, y: 65184 })),
            Some((439, sim::Pos { x: 23520, y: 59040 })),
            Some((439, sim::Pos { x: 17760, y: 62304 })),
            Some((439, sim::Pos { x: 24672, y: 64608 })),
            Some((439, sim::Pos { x: 25440, y: 62688 })),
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
                    farm_at: sim::Pos { x: 21984, y: 61344 },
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
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 20256, y: 62880 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((424, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 20256, y: 63840 })),
            Some((432, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 22560, y: 60384 })),
            Some((438, sim::Pos { x: 21984, y: 64608 })),
            Some((521, sim::Pos { x: 19680, y: 60960 })),
            Some((526, sim::Pos { x: 19296, y: 62880 })),
            Some((527, sim::Pos { x: 23904, y: 61344 })),
            Some((528, sim::Pos { x: 19296, y: 63840 })),
            Some((529, sim::Pos { x: 18720, y: 61920 })),
            Some((530, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((414, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 23520, y: 60384 })),
            Some((417, sim::Pos { x: 20448, y: 64800 })),
            Some((418, sim::Pos { x: 21600, y: 59424 })),
            Some((419, sim::Pos { x: 18720, y: 60576 })),
            Some((420, sim::Pos { x: 24288, y: 63264 })),
            Some((423, sim::Pos { x: 22560, y: 59424 })),
            Some((427, sim::Pos { x: 19488, y: 64800 })),
            Some((427, sim::Pos { x: 22560, y: 65568 })),
            Some((427, sim::Pos { x: 24864, y: 64224 })),
            Some((428, sim::Pos { x: 23520, y: 65568 })),
            Some((430, sim::Pos { x: 18336, y: 64416 })),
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
            Some((521, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 48480, y: 12000 })),
            Some((527, sim::Pos { x: 44640, y: 11040 })),
            Some((528, sim::Pos { x: 49440, y: 11424 })),
            Some((414, sim::Pos { x: 43680, y: 13344 })),
            Some((417, sim::Pos { x: 49248, y: 8928 })),
            Some((418, sim::Pos { x: 46944, y: 7584 })),
            Some((419, sim::Pos { x: 44064, y: 8352 })),
            Some((420, sim::Pos { x: 44064, y: 10080 })),
            Some((418, sim::Pos { x: 47904, y: 7200 })),
            Some((417, sim::Pos { x: 49056, y: 7968 })),
            Some((418, sim::Pos { x: 45984, y: 6816 })),
            Some((419, sim::Pos { x: 46176, y: 5856 })),
            Some((420, sim::Pos { x: 44832, y: 12192 })),
            Some((423, sim::Pos { x: 46944, y: 13152 })),
            Some((424, sim::Pos { x: 45984, y: 13152 })),
            Some((427, sim::Pos { x: 47904, y: 13152 })),
            Some((427, sim::Pos { x: 49440, y: 12384 })),
            Some((428, sim::Pos { x: 50400, y: 11040 })),
            Some((430, sim::Pos { x: 48864, y: 7008 })),
            Some((439, sim::Pos { x: 45024, y: 13152 })),
            Some((439, sim::Pos { x: 50208, y: 8352 })),
            Some((439, sim::Pos { x: 48864, y: 13344 })),
            Some((439, sim::Pos { x: 43104, y: 10080 })),
            Some((439, sim::Pos { x: 50784, y: 10080 })),
            Some((439, sim::Pos { x: 47136, y: 6240 })),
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

/// **The twenty-fifth's pins**, row for row with [`TWENTY_FIFTH_ROWS`]: `None`
/// while a row is untaken (item 5230's declaration); all eight pinned as
/// found by item 5230 (runs 2435 to 2442).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the seventh battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const TWENTY_FIFTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2435: row 8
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
    // run2436: row 28
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5402, 5436, 24001, 5454, 5588, 5427, 5403, 5431, 5465, 6206, 5573, 5415,
            ],
            first: &[
                ("units", (5402, Some(362359608), 1744516323)),
                ("builds", (5436, Some(2323382066), 1329267613)),
                ("ammo", (5427, Some(1606447347), 3357438118)),
                ("deaths", (5427, Some(3397164508), 3117522395)),
                ("groups", (5404, Some(1098418055), 3362752308)),
                ("guys", (5403, Some(3932644862), 3401869034)),
                ("leaders", (5431, Some(2803159090), 1185533896)),
                ("cities", (5437, Some(1349451418), 3717070214)),
                ("items", (6206, Some(3993177494), 4016246174)),
                ("goods", (5509, Some(1516583517), 1758804577)),
                ("world", (5410, Some(355364944), 929787900)),
            ],
            over: None,
        },
        // Item 5240 (`docs/RECGAME.md` §119): a builder whose site died is
        // handed a gather on it. Who 0's Citizen `0/4` takes `GATHER` on its
        // dead Oil Well `0/2012` on 5402, so units 5402, guys 5403, world
        // 5410 and the rest -> whole; groups 5404 -> 11890, past run2446's
        // ranges (to 11626). Item 5243 (`docs/RECGAME.md` §122): an equal
        // push onto an army's record is that record, uncopied. Who 5's
        // Flamethrower `5/54`, pushed again onto army 10's slot 13 on 11889,
        // keeps record 333's `stamp` 11805 (ours read 11889), so groups
        // 11890 (agreeing 13481) -> whole: all twelve lines to 24,001.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2437: row 48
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
    // run2438: row 68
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
    // run2439: row 88
    Some(super::held_out::FirstScore {
        last: Some(6157),
        found: super::held_out::Score {
            states: 6158,
            agreed: [6158; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2440: row 108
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
    // run2441: row 128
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
    // run2442: row 148
    Some(super::held_out::FirstScore {
        last: Some(6480),
        found: super::held_out::Score {
            states: 6481,
            agreed: [6481; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The twenty-fifth's line**: the games whole of those taken, and the
/// games taken, from [`TWENTY_FIFTH_SCORES`] alone. Item 5230's declaration:
/// (0, 0); its pins as found, all eight taken: (7, 8). **Computed from its declaration** (DECISIONS 184 §4): a row's
/// landing writes its own `moved` and nothing here.
pub(crate) const TWENTY_FIFTH_LINE: (usize, usize) = super::held_out::line_of(&TWENTY_FIFTH_SCORES);

/// **The twenty-fifth battery** (item 5230; DECISIONS 179 §4), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` (residue 8 by
/// run) read it as they read the twenty-four. Item 5230 mints every file;
/// row `k` is `run2435 + k`.
pub(crate) const TWENTY_FIFTH: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, twenty-fifth",
    item: 5230,
    run: 2435,
    runs: &[],
    items: &[],
    table: &HELD_OUT_TWENTY_FIFTH,
    scores: &TWENTY_FIFTH_SCORES,
    scores_name: "TWENTY_FIFTH_SCORES",
    line: TWENTY_FIFTH_LINE,
    frames: TWENTY_FIFTH_FRAMES,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`TWENTY_FIFTH`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&TWENTY_FIFTH, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{TWENTY_FIFTH_FRAMES}.rcx",
            TWENTY_FIFTH.item_of(k),
            TWENTY_FIFTH_ROWS[k]
        )
    }

    /// **The twenty-fifth declaration** (item 5230's first act, before any
    /// file): each row of [`TWENTY_FIFTH_ROWS`] with [`TWENTY_FIFTH_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`TWENTY_FIFTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`TWENTY_FIFTH_HUMANS`]. `RON_HELD_OUT_PRINT=25`
    /// prints both tables as Rust.
    #[test]
    fn the_twenty_fifth_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "25");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in TWENTY_FIFTH_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &TWENTY_FIFTH_EIGHTS,
                TWENTY_FIFTH_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                TWENTY_FIFTH_EIGHTS.teams.to_vec(),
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
                (TWENTY_FIFTH_EXTENTS[k], TWENTY_FIFTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, TWENTY_FIFTH_ROUND_LAST);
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
            let want = &HELD_OUT_TWENTY_FIFTH[k];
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
                Ok(TWENTY_FIFTH_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_TWENTY_FIFTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const TWENTY_FIFTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **Residue 8's eight are the twenty-fifth's rows**: the rule's
    /// `residue + 20 j` for `j` below eight (`a_battery_s_rows_are_the_row_rule_s`),
    /// in row order, the table row for row with them and with the seventh
    /// battery's, whose rows these are at another size. Residue 8 has no
    /// ninth while `Start:` counts no row 168.
    #[test]
    fn residue_8_s_eight_are_the_twenty_fifth_s_rows() {
        let rule: Vec<usize> = (0..8).map(|j| 8 + 20 * j).collect();
        assert_eq!(TWENTY_FIFTH_ROWS.to_vec(), rule);
        const {
            assert!(
                crate::diff::START_LOBBIES <= 168,
                "row 168 stands: a ninth of residue 8"
            )
        };
        for (k, h) in HELD_OUT_TWENTY_FIFTH.iter().enumerate() {
            assert_eq!(h.row, TWENTY_FIFTH_ROWS[k], "table row {k}");
            assert_eq!(
                h.row,
                super::super::held_out::SEVENTH.table[k].row,
                "the seventh battery's row {k}"
            );
        }
    }

    /// **The twenty-fifth's files are minted** (item 5230): opt-in by
    /// `RON_TWENTY_FIFTH_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`, row 108's three-seat melee without `--seat 20`), and
    /// `RON_TWENTY_FIFTH_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its orders to one round before
    /// [`TWENTY_FIFTH_FRAMES`], closing there, never over a file.
    #[test]
    fn the_twenty_fifth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_TWENTY_FIFTH_DRAFTS"),
            std::env::var_os("RON_TWENTY_FIFTH_OUT"),
        ) else {
            eprintln!("skipping: RON_TWENTY_FIFTH_DRAFTS and RON_TWENTY_FIFTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in TWENTY_FIFTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, TWENTY_FIFTH_ROUND_LAST),
                Ok(TWENTY_FIFTH_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = super::super::held_out::building_orders(
                &TWENTY_FIFTH_HUMANS[k],
                TWENTY_FIFTH_ROUND_LAST,
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, TWENTY_FIFTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The twenty-fifth's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's human's orders, and
    /// the closing package on [`TWENTY_FIFTH_FRAMES`].
    #[test]
    fn the_twenty_fifth_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_TWENTY_FIFTH.iter().enumerate() {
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
                    &TWENTY_FIFTH_HUMANS[k],
                    TWENTY_FIFTH_ROUND_LAST
                ),
                "row {}: the orders",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (TWENTY_FIFTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// Single-row score pin for row 8 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_8() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[0]);
    }

    /// Single-row score pin for row 28 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_28() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[1]);
    }

    /// Single-row score pin for row 48 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_48() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[2]);
    }

    /// Single-row score pin for row 68 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_68() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[3]);
    }

    /// Single-row score pin for row 88 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_88() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[4]);
    }

    /// Single-row score pin for row 108 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_108() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[5]);
    }

    /// Single-row score pin for row 128 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_128() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[6]);
    }

    /// Single-row score pin for row 148 (split for parallel gate scheduling).
    #[test]
    fn the_twenty_fifth_held_out_games_score_as_pinned_row_148() {
        super::super::held_out::tests::games_score_rows_as_pinned(&TWENTY_FIFTH, &[7]);
    }

    /// **The twenty-fifth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_twenty_fifth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&TWENTY_FIFTH);
    }
}
