//! **Parity held out, forty-third: captains in an ally's capital, a city
//! razed over a site, a person who leads, Entrench off one's ground, on eight
//! declared lobbies** (item 5671; `docs/RECGAME.md` §269).
//!
//! The settings are each an earlier declared battery's but the seed of the
//! first two rows ([`FORTY_THIRD_SEEDS`]); no line is an earlier game's. What is
//! new is in the packages: the fortieth's rule
//! ([`held_orders`](super::held_orders)) with one of
//! [`Term`](super::held_gates::Term)'s four beside it, two rows a term.
//!
//! **Ours was known to be wrong on all four at the declaration**, each a rule the
//! original holds and ours lacked (DECISIONS 214 §2); a row stands here because its
//! walk opened the term's gate ([`FORTY_THIRD_GATES`]). What each was expected to
//! part on is §269.3's. Three of the four are built since: Entrench's refusal (item
//! 5687), the broken alliance (item 5688) and the person who leads (item 5690),
//! whose two rows were at war already: neither enters the war it declares.
//!
//! **Declared with its mint** (DECISIONS 197 §4), and taken by the driver.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::LobbyPage;
use super::held_forty_second::QUEUE_ROW0;
use super::held_gates::Term;
use super::held_orders::Beside;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two ([`FORTY_THIRD_BESIDE`]).
pub(crate) const FORTY_THIRD_PAGES: [LobbyPage; 8] = [
    // Southwest Mesa, seed 12340, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 3),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 2),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 1, 2, 3, 3, 2, 1, 0],
        breaks: None,
    },
    // Amazon Rainforest, seed 12350, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 4),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 3),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 1, 1, 2, 2, 0, 3, 3],
        breaks: None,
    },
    // Old World.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: Some(7),
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: Some(7),
    },
    // Southwest Mesa.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
        breaks: None,
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 2, 3, 3, 0],
        breaks: None,
    },
    // Amazon Rainforest.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 2, 2, 1, 0, 3, 3],
        breaks: None,
    },
];

/// **Each lobby's `(int)seed`**: the turn on a leading person is asked from
/// `(seed % 10 + 25) * 900` (`Leader::diplomacy@006bc950:1087`), so a seed ending
/// in 0 opens it on 22,500 where the batteries' 12345 opens past the file.
pub(crate) const FORTY_THIRD_SEEDS: [u32; 8] =
    [12340, 12350, 12345, 12345, 12345, 12345, 12345, 12345];

/// **What each lobby's human sends beside the fortieth's orders**, the term.
pub(super) const FORTY_THIRD_BESIDE: [Term; 8] = [
    Term::Leads {
        off: 3_630,
        on: 20_430,
    },
    Term::Leads {
        off: 3_630,
        on: 20_430,
    },
    Term::Lodged { breaks: 7 },
    Term::Lodged { breaks: 7 },
    Term::Entrenched,
    Term::Entrenched,
    Term::Razed,
    Term::Razed,
];

/// **A lobby's row is `OPEN_ROW0 + k`**, `k` its place in
/// [`FORTY_THIRD_PAGES`]: the eight after the forty-second's block at
/// [`QUEUE_ROW0`]. The row names a game's file (`item5671-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const OPEN_ROW0: usize = QUEUE_ROW0 + 8;

/// **The forty-third's rows**: [`OPEN_ROW0`] plus each lobby's place.
pub(crate) const FORTY_THIRD_ROWS: [usize; 8] = [2056, 2057, 2058, 2059, 2060, 2061, 2062, 2063];

/// The forty-third battery's label.
pub(crate) const FORTY_THIRD_LABEL: &str = "Parity held out, forty-third";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTY_THIRD_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_THIRD_SIDES: [(&str, i32); 8] = [
    ("ppppppa", 0),
    ("ppppapp", 0),
    ("pppappp", 0),
    ("apppppp", 2),
    ("pappppp", 0),
    ("pppappp", 2),
    ("ppppppa", 2),
    ("ppppapp", 0),
];

/// The forty-third's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_THIRD_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_THIRD_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTY_THIRD_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0010, -1, 0),     // row 2056
    (-1, 0b0000_0000, 0b0000_0100, -1, 0),     // row 2057
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),    // row 2058
    (14_399, 0b0000_0000, 0b0000_0001, -1, 0), // row 2059: 8,825 before item 5688
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),    // row 2060
    (10_415, 0b0000_0000, 0b0000_0001, -1, 0), // row 2061
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),    // row 2062
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),    // row 2063
];

/// **Each defeat of [`FORTY_THIRD_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_THIRD_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2056
    &[(1, 0, 0)],
    // row 2057
    &[(2, 0, 0)],
    // row 2058
    &[],
    // row 2059
    &[(0, 0, 4)],
    // row 2060
    &[],
    // row 2061
    &[(0, 0, 6)],
    // row 2062
    &[],
    // row 2063
    &[],
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_THIRD_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_THIRD_ARMS: [Arms; 8] = [
    // row 2056
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 34), ("formed", 1)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 35)],
        ),
        ("attack_ground", &[("the ground arm", 9)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 13)]),
        (
            "launch_patrol",
            &[("no plane ready", 14), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 18)]),
        ("treaty", &[("asked", 22)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 26)]),
        ("demand_tribute", &[("offered", 4)]),
        ("clear_tributes", &[("the record cleared", 4)]),
        ("clear_all", &[("the record cleared", 4)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 32), ("an ally's army sent", 3)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        ("siege_attack", &[("the siege attacks, the rest guards", 8)]),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
    // row 2057
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 35)],
        ),
        ("attack_ground", &[("the ground arm", 27)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 8)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 28)]),
        ("treaty", &[("asked", 22)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 27)]),
        ("demand_tribute", &[("offered", 4)]),
        ("clear_tributes", &[("the record cleared", 4)]),
        ("clear_all", &[("the record cleared", 4)]),
        ("propose_attack", &[("asked", 9)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 31), ("an ally's army sent", 5)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 12),
                ("the siege walks up, the rest guards", 12),
            ],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
    // row 2058
    &[
        (
            "patrol",
            &[
                ("a patrol given", 10),
                ("the air arm", 12),
                ("nobody ordered", 2),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 9),
                ("not formed", 12),
                ("nobody ordered", 3),
            ],
        ),
        (
            "halt",
            &[("every order dropped", 21), ("nobody ordered", 3)],
        ),
        (
            "attack_ground",
            &[("the ground arm", 19), ("nobody ordered", 6)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 2), ("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 27), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 32)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 19)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 9), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 33), ("no cast stopped", 5)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 10),
                ("the whole group attacks", 3),
            ],
        ),
    ],
    // row 2059
    &[
        ("patrol", &[("a patrol given", 10), ("nobody ordered", 1)]),
        ("form", &[("formed, the patrol kept", 10), ("formed", 1)]),
        (
            "halt",
            &[("every order dropped", 10), ("nobody ordered", 1)],
        ),
        (
            "attack_ground",
            &[("the ground arm", 11), ("nobody ordered", 1)],
        ),
        ("alarm", &[("the bell", 1), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 2)]),
        ("trade", &[("a route given", 1), ("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("a plane sent", 6), ("no plane ready", 2)],
        ),
        ("flight", &[("no plane ready", 6), ("a plane sent", 2)]),
        ("treaty", &[("asked", 10)]),
        ("tribute", &[("offered", 3)]),
        ("accept", &[("committed", 7)]),
        ("demand_tribute", &[("offered", 4)]),
        ("clear_tributes", &[("the record cleared", 4)]),
        ("clear_all", &[("the record cleared", 4)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 3), ("refused, code 2", 3)],
        ),
        ("declare", &[("war", 3), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 14)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("scramble", &[("a plane sent", 2)]),
        (
            "stop_spell",
            &[("a cast stopped", 10), ("no cast stopped", 3)],
        ),
        ("siege_attack", &[("nobody ordered", 1)]),
    ],
    // row 2060
    &[
        ("patrol", &[("a patrol given", 16), ("the air arm", 4)]),
        (
            "form",
            &[("formed, the patrol kept", 16), ("not formed", 4)],
        ),
        ("halt", &[("every order dropped", 20)]),
        (
            "attack_ground",
            &[("the ground arm", 6), ("nobody ordered", 11)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 5), ("nobody ordered", 2)]),
        (
            "launch_patrol",
            &[("no plane ready", 18), ("a plane sent", 2)],
        ),
        ("flight", &[("no plane ready", 20)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 27)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 9)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 9)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 36)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 1), ("no plane ready", 3)]),
        (
            "stop_spell",
            &[("a cast stopped", 33), ("no cast stopped", 5)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 5),
                ("the whole group attacks", 3),
            ],
        ),
    ],
    // row 2061
    &[
        (
            "patrol",
            &[
                ("a patrol given", 1),
                ("the air arm", 3),
                ("nobody ordered", 1),
            ],
        ),
        (
            "form",
            &[("formed", 2), ("not formed", 1), ("nobody ordered", 1)],
        ),
        ("halt", &[("every order dropped", 3), ("nobody ordered", 2)]),
        (
            "attack_ground",
            &[("the ground arm", 2), ("nobody ordered", 1)],
        ),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 5), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 6), ("a plane sent", 4)]),
        ("treaty", &[("asked", 11)]),
        ("tribute", &[("offered", 4)]),
        ("accept", &[("committed", 10)]),
        ("demand_tribute", &[("offered", 4)]),
        ("clear_tributes", &[("the record cleared", 4)]),
        ("clear_all", &[("the record cleared", 4)]),
        ("propose_attack", &[("asked", 3)]),
        (
            "reject",
            &[("withdrawn, code 0", 3), ("refused, code 2", 3)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 16)]),
        ("ping", &[("an ally's army sent", 12)]),
        (
            "eject_all",
            &[("the garrison sent out", 2), ("nobody inside", 1)],
        ),
        ("scramble", &[("a plane sent", 4)]),
        (
            "stop_spell",
            &[("a cast stopped", 13), ("no cast stopped", 3)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 3),
                ("the whole group attacks", 1),
            ],
        ),
    ],
    // row 2062
    &[
        (
            "patrol",
            &[
                ("a patrol given", 17),
                ("nobody ordered", 4),
                ("the air arm", 8),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 13),
                ("formed", 10),
                ("nobody ordered", 5),
                ("not formed", 3),
            ],
        ),
        (
            "halt",
            &[
                ("every order dropped", 70),
                ("no order to drop", 42),
                ("nobody ordered", 32),
                ("an order kept", 14),
            ],
        ),
        (
            "attack_ground",
            &[
                ("the ground arm", 17),
                ("nobody ordered", 6),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 5), ("nobody ordered", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 18), ("a plane sent", 14)],
        ),
        ("flight", &[("no plane ready", 26), ("a plane sent", 6)]),
        ("treaty", &[("asked", 21)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 27)]),
        ("demand_tribute", &[("offered", 3)]),
        ("clear_tributes", &[("the record cleared", 3)]),
        ("clear_all", &[("the record cleared", 3)]),
        ("propose_attack", &[("asked", 9)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 36)]),
        (
            "eject_all",
            &[("the garrison sent out", 7), ("nobody inside", 1)],
        ),
        ("scramble", &[("a plane sent", 8), ("no plane ready", 2)]),
        (
            "stop_spell",
            &[("a cast stopped", 21), ("no cast stopped", 17)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 3),
                ("nobody ordered", 6),
                ("the whole group attacks", 3),
            ],
        ),
    ],
    // row 2063
    &[
        (
            "patrol",
            &[
                ("a patrol given", 21),
                ("nobody ordered", 1),
                ("the air arm", 13),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 21),
                ("nobody ordered", 1),
                ("not formed", 13),
            ],
        ),
        (
            "halt",
            &[
                ("every order dropped", 134),
                ("no order to drop", 278),
                ("nobody ordered", 22),
                ("an order kept", 1),
            ],
        ),
        (
            "attack_ground",
            &[
                ("the ground arm", 31),
                ("nobody ordered", 4),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 27), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 27), ("a plane sent", 4)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 21)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 3)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 9)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 12)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 7), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 18), ("no cast stopped", 20)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 16),
                ("the whole group attacks", 6),
                ("nobody ordered", 1),
            ],
        ),
    ],
];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: the computers'
/// passes over a leading person, the break, the frame an Entrench is laid
/// abroad, the frame a city closes over a site. **As declared** (item 5671),
/// on a tree with none of the four rules built. A rule that refuses a press
/// (item 5687's) closes its term's gate in ours, and the row then stands in
/// [`FORTY_THIRD_REFUSED`]; one that acts on the state the gate reads (item
/// 5688's: the state before the break) leaves it open. The original never opens
/// the gates of 2062 and 2063, nor does ours since item 5689: the Farm is
/// refused (`docs/RECGAME.md` §269.6, §277).
#[cfg(test)]
const FORTY_THIRD_GATES: [&[i32]; 8] = [
    &[23040],                                            // row 2056
    &[23040],                                            // row 2057
    &[4442],                                             // row 2058
    &[4442],                                             // row 2059
    &[7552, 9352, 11152, 12952, 15352],                  // row 2060
    &[5152, 6352, 6952, 8152, 9352, 9952, 10552, 11752], // row 2061
    &[12187, 14475],                                     // row 2062
    &[12200, 14295],                                     // row 2063
];

/// **The rows whose term's rule is built** (item 5687, `docs/RECGAME.md`
/// §274), each with the frames the original's rule refuses a press on: an
/// Entrench whose group has no General on the seat's or an ally's ground.
/// The gate is held open on no frame there, and the first refusal is the
/// first opening declared.
///
/// **Rows 2062 and 2063** (item 5689, §277): the frames a Farm is pressed on
/// in a city whose Disband stands, each refused, every one ahead of the close
/// it was meant to stand through. No site stands at either file's closes, so
/// their declared term, the ledger's A-20 row, is the forty-fourth's to enter.
#[cfg(test)]
const FORTY_THIRD_REFUSED: [(usize, &[i32]); 4] = [
    (4, &[7552, 7712, 9352, 9512, 11152, 11312, 12952, 13112]), // row 2060
    (5, &[5152, 5312, 6952, 8152]),                             // row 2061
    (6, &[11026]),                                              // row 2062
    (7, &[11039, 13134]),                                       // row 2063
];

/// **The Disbands of the razed rows that meet no city** (item 5689,
/// `docs/RECGAME.md` §277), by row: each was minted on a walk that laid the
/// Farm the original refuses. On 13,274 slot 0 has no building 2014 left; on
/// 19,479 its 2025 is a Forbidden City still a site.
#[cfg(test)]
const FORTY_THIRD_STRAYS: [(usize, &[i32]); 2] = [
    (6, &[13274]), // row 2062
    (7, &[19479]), // row 2063
];

/// **The one turn on slot 0** of each of the two rows whose person leads (item
/// 5690, `docs/RECGAME.md` §278): the frame whose pass sets `agendas[0]`'s
/// 0x20, the computer, and whether the two were at war ahead of it. They were,
/// so neither row enters the war the turn declares at peace; the forty-fourth
/// has that arm (§269.6).
#[cfg(test)]
const FORTY_THIRD_TURN: (i32, usize, bool) = (23040, 6, true);

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_THIRD_MLRS: [&[i32]; 8] = [
    &[], // row 2056
    &[], // row 2057
    &[], // row 2058
    &[], // row 2059
    &[], // row 2060
    &[], // row 2061
    &[], // row 2062
    &[], // row 2063
];

/// The packages our stream does not act on, by kind, a row: the orders of a
/// group that holds nobody ours has left. Rows 2058 and 2059 skip since item
/// 5688 as the original does: each file was minted on a walk that kept the ten
/// inside, and both rows are whole over the packages it no longer acts on.
/// Rows 2062 and 2063 skip since item 5689 for the same reason: minted on a
/// walk that laid the Farm the original refuses, and both whole.
#[cfg(test)]
const FORTY_THIRD_SKIPS: [&[(&str, usize)]; 8] = [
    // row 2056
    &[],
    // row 2057
    &[],
    // row 2058
    &[
        ("patrol", 2),
        ("form", 3),
        ("halt", 3),
        ("attack_ground", 3),
    ],
    // row 2059
    &[
        ("patrol", 1),
        ("halt", 1),
        ("attack_ground", 1),
        ("stop_spell", 3),
    ],
    // row 2060
    &[("attack_ground", 2)],
    // row 2061
    &[("patrol", 1), ("form", 1), ("halt", 2), ("stop_spell", 3)],
    // row 2062
    &[
        ("patrol", 3),
        ("form", 4),
        ("halt", 31),
        ("attack_ground", 6),
        ("trade", 1),
        ("stop_spell", 10),
        ("siege_attack", 3),
    ],
    // row 2063
    &[
        ("patrol", 1),
        ("form", 1),
        ("halt", 6),
        ("attack_ground", 2),
        ("siege_attack", 1),
    ],
];

/// **The forty-third's rows, as declared** (item 5671, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=43`.
pub(crate) const HELD_OUT_FORTY_THIRD: [HeldOut; 8] = [
    HeldOut {
        row: 2056,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 2; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12340; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 2; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 3; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 3; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x56efef3e5be8e329,
    },
    HeldOut {
        row: 2057,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12350; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x8e8f4f28cc4a9c8b,
    },
    HeldOut {
        row: 2058,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4db0e6b2023ffc0b,
    },
    HeldOut {
        row: 2059,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x92102a814a58cb7d,
    },
    HeldOut {
        row: 2060,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xeb37af6cdd511338,
    },
    HeldOut {
        row: 2061,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 2; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 3; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4fc1235db8028abb,
    },
    HeldOut {
        row: 2062,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xe0ac86e3711f8dc4,
    },
    HeldOut {
        row: 2063,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 2; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x36fdb98d5aee733c,
    },
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_THIRD_HUMANS: &[Builds] = &[
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 56376, y: 21144 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 55968, y: 20640 },
                },
                square: [
                    sim::Pos { x: 56376, y: 23544 },
                    sim::Pos { x: 58776, y: 23544 },
                    sim::Pos { x: 58776, y: 21144 },
                    sim::Pos { x: 56376, y: 21144 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 60000, y: 16608 })),
            Some((415, sim::Pos { x: 60960, y: 17568 })),
            Some((417, sim::Pos { x: 56928, y: 21216 })),
            Some((419, sim::Pos { x: 54624, y: 19680 })),
            Some((419, sim::Pos { x: 56352, y: 22560 })),
            Some((420, sim::Pos { x: 58080, y: 20832 })),
            Some((423, sim::Pos { x: 55968, y: 21600 })),
            Some((424, sim::Pos { x: 57888, y: 21792 })),
            Some((425, sim::Pos { x: 55008, y: 20640 })),
            Some((437, sim::Pos { x: 57312, y: 18336 })),
            Some((437, sim::Pos { x: 56352, y: 18144 })),
            Some((437, sim::Pos { x: 59040, y: 20064 })),
            Some((437, sim::Pos { x: 59040, y: 21024 })),
            Some((437, sim::Pos { x: 55008, y: 18720 })),
            Some((437, sim::Pos { x: 55008, y: 21600 })),
            Some((437, sim::Pos { x: 57312, y: 17376 })),
            Some((437, sim::Pos { x: 58848, y: 21984 })),
            Some((438, sim::Pos { x: 57312, y: 22752 })),
            Some((524, sim::Pos { x: 58080, y: 19296 })),
            Some((526, sim::Pos { x: 55392, y: 17760 })),
            Some((527, sim::Pos { x: 55392, y: 22560 })),
            Some((528, sim::Pos { x: 56352, y: 17184 })),
            Some((529, sim::Pos { x: 54048, y: 20640 })),
            Some((530, sim::Pos { x: 60000, y: 20064 })),
            Some((531, sim::Pos { x: 53088, y: 17184 })),
            Some((534, sim::Pos { x: 58272, y: 22944 })),
            Some((534, sim::Pos { x: 60000, y: 21024 })),
            Some((531, sim::Pos { x: 61536, y: 18720 })),
            Some((531, sim::Pos { x: 58848, y: 15648 })),
            Some((531, sim::Pos { x: 59808, y: 15648 })),
            Some((531, sim::Pos { x: 60960, y: 16608 })),
            Some((531, sim::Pos { x: 60768, y: 15648 })),
            Some((534, sim::Pos { x: 54048, y: 21600 })),
            Some((534, sim::Pos { x: 54432, y: 17760 })),
            Some((534, sim::Pos { x: 55392, y: 16800 })),
            Some((414, sim::Pos { x: 53088, y: 16224 })),
            Some((414, sim::Pos { x: 53280, y: 24672 })),
            Some((414, sim::Pos { x: 60576, y: 24672 })),
            Some((414, sim::Pos { x: 61536, y: 23904 })),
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
            Some((2005, 546)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 547)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 548)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 549)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 58680, y: 34968 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 60576, y: 33120 },
                },
                square: [
                    sim::Pos { x: 58680, y: 32568 },
                    sim::Pos { x: 61080, y: 32568 },
                    sim::Pos { x: 61080, y: 34968 },
                    sim::Pos { x: 58680, y: 34968 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 64800, y: 29856 })),
            Some((415, sim::Pos { x: 58272, y: 36384 })),
            Some((417, sim::Pos { x: 61152, y: 34272 })),
            Some((418, sim::Pos { x: 60384, y: 32160 })),
            Some((419, sim::Pos { x: 59616, y: 33120 })),
            Some((420, sim::Pos { x: 62880, y: 32544 })),
            Some((423, sim::Pos { x: 60192, y: 34080 })),
            Some((424, sim::Pos { x: 62880, y: 31584 })),
            Some((425, sim::Pos { x: 61536, y: 31008 })),
            Some((437, sim::Pos { x: 63456, y: 33504 })),
            Some((424, sim::Pos { x: 60960, y: 35232 })),
            Some((425, sim::Pos { x: 60576, y: 31008 })),
            Some((426, sim::Pos { x: 59424, y: 32160 })),
            Some((437, sim::Pos { x: 63840, y: 32544 })),
            Some((437, sim::Pos { x: 60000, y: 35040 })),
            Some((437, sim::Pos { x: 63648, y: 34464 })),
            Some((437, sim::Pos { x: 62496, y: 30624 })),
            Some((438, sim::Pos { x: 59616, y: 31200 })),
            Some((524, sim::Pos { x: 62112, y: 35040 })),
            Some((526, sim::Pos { x: 63840, y: 31584 })),
            Some((527, sim::Pos { x: 64416, y: 33504 })),
            Some((528, sim::Pos { x: 61536, y: 30048 })),
            Some((531, sim::Pos { x: 64608, y: 36576 })),
            Some((531, sim::Pos { x: 60192, y: 28512 })),
            Some((531, sim::Pos { x: 62880, y: 28512 })),
            Some((532, sim::Pos { x: 60960, y: 36192 })),
            Some((531, sim::Pos { x: 66144, y: 31776 })),
            Some((531, sim::Pos { x: 66144, y: 34464 })),
            Some((531, sim::Pos { x: 60192, y: 37728 })),
            Some((531, sim::Pos { x: 63840, y: 28896 })),
            Some((531, sim::Pos { x: 65760, y: 30816 })),
            Some((531, sim::Pos { x: 65760, y: 35424 })),
            Some((534, sim::Pos { x: 63456, y: 30624 })),
            Some((534, sim::Pos { x: 60576, y: 30048 })),
            Some((534, sim::Pos { x: 60000, y: 36000 })),
            Some((414, sim::Pos { x: 58080, y: 30048 })),
            Some((414, sim::Pos { x: 62880, y: 37728 })),
            Some((414, sim::Pos { x: 59232, y: 37344 })),
            Some((414, sim::Pos { x: 63840, y: 37536 })),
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
            Some((2005, 547)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 548)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 549)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 57912, y: 25752 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 60768, y: 26016 },
                },
                square: [
                    sim::Pos { x: 57912, y: 28152 },
                    sim::Pos { x: 60312, y: 28152 },
                    sim::Pos { x: 60312, y: 25752 },
                    sim::Pos { x: 57912, y: 25752 },
                ],
            },
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 57504, y: 23712 })),
            Some((415, sim::Pos { x: 57504, y: 30240 })),
            Some((416, sim::Pos { x: 56160, y: 25632 })),
            Some((417, sim::Pos { x: 60768, y: 28128 })),
            Some((418, sim::Pos { x: 59808, y: 26016 })),
            Some((419, sim::Pos { x: 60384, y: 31584 })),
            Some((420, sim::Pos { x: 61728, y: 25824 })),
            Some((421, sim::Pos { x: 63456, y: 30432 })),
            Some((423, sim::Pos { x: 59808, y: 28320 })),
            Some((423, sim::Pos { x: 61728, y: 28320 })),
            Some((424, sim::Pos { x: 60768, y: 25056 })),
            Some((425, sim::Pos { x: 60768, y: 29088 })),
            Some((426, sim::Pos { x: 59808, y: 25056 })),
            Some((437, sim::Pos { x: 61920, y: 26784 })),
            Some((437, sim::Pos { x: 58848, y: 27936 })),
            Some((437, sim::Pos { x: 58848, y: 25824 })),
            Some((437, sim::Pos { x: 62688, y: 25824 })),
            Some((438, sim::Pos { x: 61728, y: 24864 })),
            Some((525, sim::Pos { x: 62688, y: 27936 })),
            Some((526, sim::Pos { x: 59808, y: 29280 })),
            Some((527, sim::Pos { x: 58848, y: 28896 })),
            Some((528, sim::Pos { x: 60768, y: 24096 })),
            Some((529, sim::Pos { x: 63840, y: 26976 })),
            Some((530, sim::Pos { x: 60768, y: 30048 })),
            Some((531, sim::Pos { x: 56544, y: 24672 })),
            Some((525, sim::Pos { x: 58272, y: 26976 })),
            Some((527, sim::Pos { x: 58848, y: 24864 })),
            Some((527, sim::Pos { x: 62688, y: 24864 })),
            Some((531, sim::Pos { x: 56544, y: 23712 })),
            Some((531, sim::Pos { x: 57120, y: 22752 })),
            Some((531, sim::Pos { x: 56160, y: 22752 })),
            Some((532, sim::Pos { x: 59808, y: 24096 })),
            Some((532, sim::Pos { x: 63648, y: 26016 })),
            Some((533, sim::Pos { x: 57888, y: 27936 })),
            Some((534, sim::Pos { x: 61728, y: 23904 })),
            Some((540, sim::Pos { x: 63648, y: 27936 })),
            Some((414, sim::Pos { x: 62112, y: 31584 })),
            Some((414, sim::Pos { x: 58464, y: 31200 })),
            Some((414, sim::Pos { x: 65376, y: 22368 })),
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
            Some((2005, 549)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 46392, y: 21912 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 47712, y: 19104 },
                },
                square: [
                    sim::Pos { x: 46392, y: 24312 },
                    sim::Pos { x: 48792, y: 24312 },
                    sim::Pos { x: 48792, y: 21912 },
                    sim::Pos { x: 46392, y: 21912 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 49056, y: 15456 })),
            Some((415, sim::Pos { x: 46368, y: 24672 })),
            Some((416, sim::Pos { x: 50016, y: 15648 })),
            Some((417, sim::Pos { x: 47520, y: 21216 })),
            Some((418, sim::Pos { x: 46752, y: 18912 })),
            Some((419, sim::Pos { x: 49248, y: 19680 })),
            Some((420, sim::Pos { x: 48672, y: 18720 })),
            Some((423, sim::Pos { x: 46560, y: 21408 })),
            Some((423, sim::Pos { x: 47712, y: 18144 })),
            Some((423, sim::Pos { x: 47712, y: 22176 })),
            Some((424, sim::Pos { x: 46752, y: 17952 })),
            Some((425, sim::Pos { x: 49824, y: 21024 })),
            Some((426, sim::Pos { x: 48672, y: 22176 })),
            Some((437, sim::Pos { x: 45792, y: 18720 })),
            Some((437, sim::Pos { x: 48672, y: 17760 })),
            Some((437, sim::Pos { x: 46752, y: 22368 })),
            Some((437, sim::Pos { x: 49632, y: 21984 })),
            Some((438, sim::Pos { x: 45792, y: 17760 })),
            Some((525, sim::Pos { x: 46176, y: 19872 })),
            Some((527, sim::Pos { x: 48096, y: 23136 })),
            Some((527, sim::Pos { x: 45792, y: 22560 })),
            Some((531, sim::Pos { x: 44832, y: 15456 })),
            Some((531, sim::Pos { x: 51168, y: 15456 })),
            Some((534, sim::Pos { x: 48672, y: 16800 })),
            Some((520, sim::Pos { x: 50784, y: 21024 })),
            Some((525, sim::Pos { x: 45600, y: 20832 })),
            Some((534, sim::Pos { x: 44832, y: 23328 })),
            Some((534, sim::Pos { x: 45024, y: 24288 })),
            Some((534, sim::Pos { x: 43872, y: 23328 })),
            Some((534, sim::Pos { x: 44064, y: 24288 })),
            Some((417, sim::Pos { x: 49632, y: 17376 })),
            Some((417, sim::Pos { x: 47712, y: 16608 })),
            Some((418, sim::Pos { x: 46752, y: 16800 })),
            Some((418, sim::Pos { x: 45792, y: 16800 })),
            Some((418, sim::Pos { x: 45984, y: 23520 })),
            Some((418, sim::Pos { x: 47712, y: 24096 })),
            Some((418, sim::Pos { x: 46752, y: 15840 })),
            Some((418, sim::Pos { x: 44832, y: 16800 })),
            Some((418, sim::Pos { x: 51360, y: 22560 })),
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
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 12792, y: 24984 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 10464, y: 22176 },
                },
                square: [
                    sim::Pos { x: 12792, y: 27384 },
                    sim::Pos { x: 10392, y: 27384 },
                    sim::Pos { x: 10392, y: 24984 },
                    sim::Pos { x: 12792, y: 24984 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 6816, y: 26400 })),
            Some((415, sim::Pos { x: 13152, y: 19680 })),
            Some((416, sim::Pos { x: 7584, y: 19104 })),
            Some((417, sim::Pos { x: 9120, y: 23712 })),
            Some((418, sim::Pos { x: 8544, y: 22752 })),
            Some((419, sim::Pos { x: 13152, y: 22752 })),
            Some((420, sim::Pos { x: 10080, y: 24288 })),
            Some((423, sim::Pos { x: 9120, y: 24672 })),
            Some((423, sim::Pos { x: 11040, y: 24672 })),
            Some((423, sim::Pos { x: 8160, y: 23712 })),
            Some((424, sim::Pos { x: 10080, y: 21024 })),
            Some((425, sim::Pos { x: 12192, y: 23136 })),
            Some((426, sim::Pos { x: 10080, y: 25248 })),
            Some((437, sim::Pos { x: 9120, y: 21216 })),
            Some((437, sim::Pos { x: 12192, y: 24096 })),
            Some((437, sim::Pos { x: 8160, y: 24672 })),
            Some((437, sim::Pos { x: 9120, y: 25632 })),
            Some((438, sim::Pos { x: 11040, y: 25632 })),
            Some((525, sim::Pos { x: 11040, y: 21216 })),
            Some((526, sim::Pos { x: 12000, y: 25056 })),
            Some((527, sim::Pos { x: 8160, y: 21024 })),
            Some((528, sim::Pos { x: 7200, y: 23712 })),
            Some((529, sim::Pos { x: 10080, y: 20064 })),
            Some((530, sim::Pos { x: 10080, y: 26208 })),
            Some((531, sim::Pos { x: 14112, y: 20640 })),
            Some((525, sim::Pos { x: 9120, y: 20256 })),
            Some((527, sim::Pos { x: 11040, y: 20256 })),
            Some((527, sim::Pos { x: 13152, y: 23712 })),
            Some((531, sim::Pos { x: 8736, y: 18528 })),
            Some((531, sim::Pos { x: 11424, y: 18528 })),
            Some((531, sim::Pos { x: 5472, y: 21792 })),
            Some((531, sim::Pos { x: 7776, y: 27360 })),
            Some((534, sim::Pos { x: 8160, y: 25632 })),
            Some((534, sim::Pos { x: 7200, y: 24672 })),
            Some((534, sim::Pos { x: 13152, y: 24672 })),
            Some((414, sim::Pos { x: 5472, y: 24480 })),
            Some((414, sim::Pos { x: 5856, y: 25440 })),
            Some((414, sim::Pos { x: 12384, y: 18720 })),
            Some((414, sim::Pos { x: 5664, y: 20832 })),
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
            Some((2005, 549)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 46392, y: 21144 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 47328, y: 19104 },
                },
                square: [
                    sim::Pos { x: 46392, y: 23544 },
                    sim::Pos { x: 48792, y: 23544 },
                    sim::Pos { x: 48792, y: 21144 },
                    sim::Pos { x: 46392, y: 21144 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 16032 })),
            Some((415, sim::Pos { x: 46176, y: 15456 })),
            Some((416, sim::Pos { x: 46176, y: 24672 })),
            Some((417, sim::Pos { x: 48864, y: 20064 })),
            Some((418, sim::Pos { x: 46368, y: 19296 })),
            Some((419, sim::Pos { x: 45984, y: 20832 })),
            Some((420, sim::Pos { x: 47712, y: 21216 })),
            Some((421, sim::Pos { x: 49632, y: 23520 })),
            Some((423, sim::Pos { x: 48864, y: 21024 })),
            Some((423, sim::Pos { x: 46752, y: 21792 })),
            Some((424, sim::Pos { x: 47136, y: 18144 })),
            Some((425, sim::Pos { x: 49824, y: 20064 })),
            Some((426, sim::Pos { x: 47712, y: 22176 })),
            Some((437, sim::Pos { x: 48672, y: 21984 })),
            Some((437, sim::Pos { x: 49824, y: 21024 })),
            Some((437, sim::Pos { x: 46176, y: 18144 })),
            Some((437, sim::Pos { x: 48096, y: 17568 })),
            Some((438, sim::Pos { x: 49632, y: 21984 })),
            Some((525, sim::Pos { x: 49440, y: 19104 })),
            Some((526, sim::Pos { x: 47712, y: 23136 })),
            Some((527, sim::Pos { x: 48672, y: 22944 })),
            Some((528, sim::Pos { x: 50784, y: 20640 })),
            Some((534, sim::Pos { x: 45024, y: 17184 })),
            Some((534, sim::Pos { x: 48480, y: 24096 })),
            Some((534, sim::Pos { x: 45024, y: 23328 })),
            Some((525, sim::Pos { x: 46752, y: 22752 })),
            Some((534, sim::Pos { x: 44064, y: 23328 })),
            Some((534, sim::Pos { x: 45024, y: 24288 })),
            Some((534, sim::Pos { x: 44064, y: 24288 })),
            Some((534, sim::Pos { x: 43104, y: 24288 })),
            Some((417, sim::Pos { x: 45216, y: 18144 })),
            Some((417, sim::Pos { x: 47712, y: 16608 })),
            Some((417, sim::Pos { x: 51168, y: 21600 })),
            Some((418, sim::Pos { x: 45792, y: 22368 })),
            Some((418, sim::Pos { x: 45984, y: 17184 })),
            Some((418, sim::Pos { x: 50592, y: 22560 })),
            Some((418, sim::Pos { x: 44256, y: 18144 })),
            Some((418, sim::Pos { x: 45984, y: 23712 })),
            Some((418, sim::Pos { x: 47520, y: 24096 })),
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
            Some((2005, 549)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 47160, y: 20376 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 48288, y: 19104 },
                },
                square: [
                    sim::Pos { x: 47160, y: 22776 },
                    sim::Pos { x: 49560, y: 22776 },
                    sim::Pos { x: 49560, y: 20376 },
                    sim::Pos { x: 47160, y: 20376 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 49248, y: 15456 })),
            Some((415, sim::Pos { x: 46176, y: 24672 })),
            Some((416, sim::Pos { x: 45024, y: 15456 })),
            Some((417, sim::Pos { x: 48864, y: 20064 })),
            Some((418, sim::Pos { x: 48096, y: 21024 })),
            Some((419, sim::Pos { x: 46176, y: 20448 })),
            Some((420, sim::Pos { x: 49248, y: 19104 })),
            Some((421, sim::Pos { x: 44256, y: 16608 })),
            Some((423, sim::Pos { x: 46368, y: 18720 })),
            Some((423, sim::Pos { x: 47712, y: 21984 })),
            Some((424, sim::Pos { x: 48288, y: 18144 })),
            Some((425, sim::Pos { x: 49824, y: 20064 })),
            Some((426, sim::Pos { x: 47328, y: 17952 })),
            Some((437, sim::Pos { x: 46752, y: 21984 })),
            Some((437, sim::Pos { x: 48672, y: 21984 })),
            Some((437, sim::Pos { x: 49632, y: 21792 })),
            Some((437, sim::Pos { x: 46368, y: 17760 })),
            Some((438, sim::Pos { x: 48672, y: 22944 })),
            Some((525, sim::Pos { x: 47136, y: 21024 })),
            Some((527, sim::Pos { x: 50784, y: 20064 })),
            Some((527, sim::Pos { x: 50592, y: 21984 })),
            Some((534, sim::Pos { x: 45792, y: 23520 })),
            Some((534, sim::Pos { x: 44832, y: 23328 })),
            Some((534, sim::Pos { x: 43872, y: 23328 })),
            Some((534, sim::Pos { x: 44832, y: 24288 })),
            Some((525, sim::Pos { x: 45408, y: 18336 })),
            Some((534, sim::Pos { x: 43872, y: 24288 })),
            Some((417, sim::Pos { x: 49632, y: 22752 })),
            Some((417, sim::Pos { x: 51168, y: 21024 })),
            Some((418, sim::Pos { x: 47712, y: 22944 })),
            Some((418, sim::Pos { x: 48288, y: 17184 })),
            Some((418, sim::Pos { x: 46752, y: 22944 })),
            Some((418, sim::Pos { x: 47328, y: 16992 })),
            Some((418, sim::Pos { x: 46368, y: 16800 })),
            Some((418, sim::Pos { x: 45408, y: 17376 })),
            Some((418, sim::Pos { x: 44448, y: 18336 })),
            Some((418, sim::Pos { x: 49248, y: 16608 })),
            Some((418, sim::Pos { x: 47712, y: 23904 })),
            Some((418, sim::Pos { x: 48672, y: 23904 })),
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
            Some((2005, 549)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 550)),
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
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 59448, y: 48024 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 61152, y: 46944 },
                },
                square: [
                    sim::Pos { x: 59448, y: 45624 },
                    sim::Pos { x: 61848, y: 45624 },
                    sim::Pos { x: 61848, y: 48024 },
                    sim::Pos { x: 59448, y: 48024 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 56736, y: 43680 })),
            Some((415, sim::Pos { x: 63264, y: 43680 })),
            Some((416, sim::Pos { x: 61344, y: 42336 })),
            Some((417, sim::Pos { x: 60000, y: 48096 })),
            Some((418, sim::Pos { x: 59424, y: 44256 })),
            Some((419, sim::Pos { x: 62496, y: 47520 })),
            Some((420, sim::Pos { x: 61152, y: 47904 })),
            Some((421, sim::Pos { x: 63456, y: 51168 })),
            Some((423, sim::Pos { x: 58848, y: 45600 })),
            Some((423, sim::Pos { x: 61536, y: 45984 })),
            Some((424, sim::Pos { x: 58080, y: 46560 })),
            Some((425, sim::Pos { x: 60384, y: 44832 })),
            Some((426, sim::Pos { x: 60960, y: 48864 })),
            Some((437, sim::Pos { x: 59040, y: 48096 })),
            Some((437, sim::Pos { x: 61344, y: 45024 })),
            Some((437, sim::Pos { x: 58080, y: 48288 })),
            Some((437, sim::Pos { x: 57888, y: 45600 })),
            Some((438, sim::Pos { x: 62496, y: 46560 })),
            Some((525, sim::Pos { x: 60000, y: 49056 })),
            Some((526, sim::Pos { x: 61920, y: 48864 })),
            Some((527, sim::Pos { x: 58464, y: 44640 })),
            Some((528, sim::Pos { x: 62496, y: 45600 })),
            Some((529, sim::Pos { x: 56928, y: 46944 })),
            Some((527, sim::Pos { x: 57120, y: 47904 })),
            Some((520, sim::Pos { x: 58080, y: 49248 })),
            Some((525, sim::Pos { x: 60960, y: 49824 })),
            Some((527, sim::Pos { x: 60384, y: 43872 })),
            Some((531, sim::Pos { x: 64608, y: 45600 })),
            Some((531, sim::Pos { x: 55392, y: 48288 })),
            Some((531, sim::Pos { x: 61344, y: 51552 })),
            Some((531, sim::Pos { x: 62304, y: 42720 })),
            Some((531, sim::Pos { x: 64224, y: 44640 })),
            Some((534, sim::Pos { x: 61344, y: 44064 })),
            Some((534, sim::Pos { x: 56928, y: 45984 })),
            Some((534, sim::Pos { x: 62304, y: 44640 })),
            Some((414, sim::Pos { x: 62304, y: 51168 })),
            Some((414, sim::Pos { x: 63264, y: 42720 })),
            Some((414, sim::Pos { x: 64224, y: 43680 })),
            Some((414, sim::Pos { x: 56544, y: 42720 })),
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
            Some((2005, 550)),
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
        ],
    },
];

/// **The wars of the forty-third**, row for row with [`FORTY_THIRD_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_THIRD_WARS: [Option<(usize, u64)>; 8] = [
    Some((725, 0x894b9331bafb29ed)),  // row 2056
    Some((793, 0x4597e2c10936926f)),  // row 2057
    Some((692, 0xfaf1ce53adc649a9)),  // row 2058
    Some((245, 0xa6398a2db0b4587f)),  // row 2059
    Some((670, 0x79662d47d40467ef)),  // row 2060
    Some((438, 0x87d31f6fdc99a184)),  // row 2061
    Some((893, 0xba175f00d6297032)),  // row 2062
    Some((1176, 0x99180a5434999d02)), // row 2063
];

/// **The forty-third's pins**, row for row with [`FORTY_THIRD_ROWS`], as found
/// on 2026-12-27 (`docs/RECGAME.md` §269.6). The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_THIRD_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2995: row 2056
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                23041, 23075, 24001, 23069, 23261, 23113, 23041, 23041, 23107, 23223, 23113, 23048,
            ],
            first: &[
                ("units", (23041, Some(586121290), 3547562317)),
                ("builds", (23061, Some(3634419335), 4162770576)),
                ("ammo", (23047, Some(839652632), 1436030514)),
                ("deaths", (23261, Some(3129387915), 132310659)),
                ("groups", (23113, Some(3328137627), 2451202070)),
                ("guys", (23041, Some(800780548), 1877995874)),
                ("leaders", (23041, Some(2183758524), 3028714245)),
                ("cities", (23061, Some(2405286415), 2970468895)),
                ("items", (23223, Some(1606891321), 1588148024)),
                ("goods", (23113, Some(794497047), 3747287191)),
                ("world", (23048, Some(3582356735), 3056299095)),
            ],
            over: None,
        },
        // Item 5690 (`docs/RECGAME.md` §278): 23,041 -> 23,113. Seat 6 turns
        // on the person who leads. Item 5699 (§280): 23,113 -> whole. It asks 7
        // for an alliance against them.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2996: row 2057
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                23041, 23076, 24001, 23394, 23050, 23100, 23041, 23041, 23476, 24001, 23404, 23045,
            ],
            first: &[
                ("units", (23041, Some(3884722423), 3407620379)),
                ("builds", (23076, Some(2421532840), 743024808)),
                ("ammo", (23195, Some(3576761417), 1)),
                ("deaths", (23050, Some(1143674890), 1139283977)),
                ("groups", (23100, Some(1696000824), 500034135)),
                ("guys", (23041, Some(3047993916), 2660676192)),
                ("leaders", (23041, Some(693926940), 3053485116)),
                ("cities", (23476, Some(3338062778), 3196832696)),
                ("goods", (23404, Some(4161289650), 470302002)),
                ("world", (23045, Some(3981008020), 3799211156)),
            ],
            over: None,
        },
        // Item 5690 (`docs/RECGAME.md` §278): 23,041 -> whole. Seat 6 turns on
        // the person who leads.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2997: row 2058
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                4443, 4443, 24001, 15337, 5736, 4443, 4443, 4443, 4558, 15187, 4720, 4443,
            ],
            first: &[
                ("units", (4443, Some(1467164441), 768873574)),
                ("builds", (4443, Some(2229138345), 768799650)),
                ("ammo", (4459, Some(3776187494), 2968128473)),
                ("deaths", (4635, Some(1), 67186975)),
                ("groups", (4443, Some(2464656196), 2171251296)),
                ("guys", (4443, Some(764259100), 3931673303)),
                ("leaders", (4443, Some(873999377), 361376781)),
                ("cities", (4558, Some(4003697711), 1107334444)),
                ("items", (4651, Some(3076994532), 2569483716)),
                ("goods", (4720, Some(2507846825), 1677374601)),
                ("world", (4443, Some(3733011810), 894452859)),
            ],
            over: None,
        },
        // Item 5688 (`docs/RECGAME.md` §276): 4,443 -> whole. The alliance's
        // end puts slot 0's ten out of slot 4's capital.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2998: row 2059
    Some(super::held_out::FirstScore {
        last: Some(14399),
        found: super::held_out::Score {
            states: 14400,
            agreed: [
                3218, 4443, 14400, 4462, 4460, 4443, 4443, 4443, 4483, 10506, 4515, 4443,
            ],
            first: &[
                ("units", (3218, Some(1904106061), 609507917)),
                ("builds", (4443, Some(2442756804), 2754051847)),
                ("ammo", (4453, Some(4016508170), 3611888557)),
                ("deaths", (4460, Some(612157479), 178112422)),
                ("groups", (4443, Some(175533203), 3450432094)),
                ("guys", (4443, Some(1070840760), 3019818408)),
                ("leaders", (4443, Some(2116771776), 1535991740)),
                ("cities", (4483, Some(2235928793), 2084409558)),
                ("items", (4526, Some(920336257), 1220229009)),
                ("goods", (4507, Some(2858063967), 2872481889)),
                ("world", (4443, Some(3005899662), 376400590)),
            ],
            over: Some(8826),
        },
        // Item 5688 (`docs/RECGAME.md` §276): 3,218 -> 4,443 by the two inside
        // `who` bytes, stored; whole by the ejection, on 4,443.
        moved: Some(super::held_out::Score {
            states: 14400,
            agreed: [14400; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2999: row 2060
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                7553, 7559, 24001, 15701, 8373, 7575, 7553, 7558, 8140, 9180, 8561, 7554,
            ],
            first: &[
                ("units", (7553, Some(2029494043), 1589947458)),
                ("builds", (7559, Some(2747561575), 3291509928)),
                ("ammo", (7941, Some(152833447), 1)),
                ("deaths", (7972, Some(736790455), 3721816229)),
                ("groups", (7553, Some(4111699318), 1269009781)),
                ("guys", (7553, Some(895843530), 4021254571)),
                ("leaders", (7558, Some(3544327833), 4247661122)),
                ("cities", (7601, Some(1753325688), 1889312889)),
                ("items", (9180, Some(3195940407), 3057528359)),
                ("goods", (8114, Some(3159027643), 1056567307)),
                ("world", (7554, Some(2877427718), 2871922694)),
            ],
            over: None,
        },
        // Item 5687: whole, 7,553 -> no parting, all 24,001 states: an Entrench
        // pressed on a General abroad is refused.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3000: row 2061
    Some(super::held_out::FirstScore {
        last: Some(10415),
        found: super::held_out::Score {
            states: 10416,
            agreed: [
                5153, 5161, 10416, 5379, 5216, 5161, 5153, 5158, 5226, 9441, 5323, 5153,
            ],
            first: &[
                ("units", (5153, Some(1466996580), 2717097084)),
                ("builds", (5161, Some(200958466), 3226886171)),
                ("ammo", (5164, Some(1011354116), 1262095063)),
                ("deaths", (5216, Some(4134040067), 3849217212)),
                ("groups", (5161, Some(3933050146), 977704086)),
                ("guys", (5153, Some(3218438011), 674657645)),
                ("leaders", (5158, Some(2504759071), 2948960397)),
                ("cities", (5226, Some(3073084412), 3086584829)),
                ("items", (5187, Some(2389843902), 1836195710)),
                ("goods", (5323, Some(1774424773), 4222915253)),
                ("world", (5153, Some(3564288193), 3561535681)),
            ],
            over: None,
        },
        // Item 5687: whole, 5,153 -> no parting, to the close: the same (run3005).
        moved: Some(super::held_out::Score {
            states: 10416,
            agreed: [10416; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3001: row 2062
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                11027, 11027, 24001, 11044, 11074, 11027, 11027, 10987, 11053, 24001, 11691, 11027,
            ],
            first: &[
                ("units", (11027, Some(1957881366), 2253701941)),
                ("builds", (11027, Some(1076977611), 3198237721)),
                ("ammo", (11030, Some(2338607251), 2898284729)),
                ("deaths", (11074, Some(3476572522), 3335470015)),
                ("groups", (11027, Some(1774593506), 3354404321)),
                ("guys", (11027, Some(3864164527), 1004107825)),
                ("leaders", (10987, Some(1772897855), 2664973888)),
                ("cities", (11052, Some(4112622046), 151560710)),
                ("goods", (11251, Some(1282784304), 2574629952)),
                ("world", (11027, Some(1699044929), 808081240)),
            ],
            over: None,
        },
        // Item 5689: whole, 10,987 -> 11,027 -> no parting: a queued Disband is
        // counted, then its city refuses the Farm.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3002: row 2063
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                11040, 11040, 24001, 14942, 11166, 11040, 11040, 11000, 11201, 16369, 12109, 11040,
            ],
            first: &[
                ("units", (11040, Some(1757230102), 590876684)),
                ("builds", (11040, Some(1909376478), 3850674682)),
                ("ammo", (11041, Some(944864844), 1463056255)),
                ("deaths", (11063, Some(477535796), 2786369182)),
                ("groups", (11040, Some(4191603201), 1210436096)),
                ("guys", (11040, Some(4257152518), 2282159659)),
                ("leaders", (11000, Some(433185714), 1316086707)),
                ("cities", (11201, Some(2284891532), 2550050190)),
                ("items", (11462, Some(3395620750), 3118796622)),
                ("goods", (11631, Some(1515664602), 1482503385)),
                ("world", (11040, Some(3593848702), 2487271568)),
            ],
            over: None,
        },
        // Item 5689: whole, 11,000 -> 11,040 -> no parting: a queued Disband is
        // counted, then its city refuses the Farm.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// The battery's line, off its pins.
pub(crate) const FORTY_THIRD_LINE: (usize, usize) = super::held_out::line_of(&FORTY_THIRD_SCORES);

/// **The forty-third battery**, a `Battery` from its declaration. Row `k` is
/// `run2995 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
pub(crate) const FORTY_THIRD: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_THIRD_LABEL,
    item: 5671,
    run: 2995,
    runs: &[],
    items: &[],
    table: &HELD_OUT_FORTY_THIRD,
    scores: &FORTY_THIRD_SCORES,
    scores_name: "FORTY_THIRD_SCORES",
    line: FORTY_THIRD_LINE,
    frames: FORTY_THIRD_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_gates::{Gate, refuses_entrench, refuses_razed_farm, sent_on};
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_rows::{Field, Held, Kinds, Skips, openings, packages};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_ninth::tests::IDLE;
    use crate::diff::held_thirty_seventh::tests::eight_at_a_time;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::Choices;
    use crate::recgame::{Order, RecGame};
    use crate::walk::reader::{Row, number};

    /// The rule's 24 kinds in its order, and the purse's.
    fn kinds() -> Vec<&'static str> {
        let new = KINDS.into_iter().chain(SIX);
        new.chain(["cheat_increase_buckets"]).collect()
    }

    /// Lobby `k`'s additions: the eighteenth's size (Huge) and six nations,
    /// and its own teams.
    fn fours(k: usize) -> Fours {
        Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: FORTY_THIRD_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_THIRD_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        let mut c = page_with(d, 0, &sets, &fours(k))?;
        c.seed = FORTY_THIRD_SEEDS[k];
        Ok(c)
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_THIRD_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_THIRD_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-third declaration** (item 5671, before any file): each row
    /// is [`OPEN_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_THIRD_EXTENTS`]' square with [`FORTY_THIRD_SIDES`]; and the
    /// building human is [`FORTY_THIRD_HUMANS`]'. `RON_HELD_OUT_PRINT=43`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_third_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| OPEN_ROW0 + k).collect();
        assert_eq!(rows, FORTY_THIRD_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_THIRD_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "43");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_THIRD_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            want.seed = FORTY_THIRD_SEEDS[k];
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in FORTY_THIRD_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
                assert!(
                    format!("; {info}").contains(&format!("; {key} {v}; ")),
                    "row {row}: {key} {v}: {info}"
                );
            }
            assert!(
                earlier().all(|h| h.info != info),
                "row {row}: an earlier declared game's settings"
            );
            assert!(
                !lines.contains(&(info.clone(), players.clone())),
                "row {row}: another lobby's twin"
            );
            lines.push((info.clone(), players.clone()));
            let (b, notes) = built(&d, &c);
            assert_eq!(
                b.sim.leaders.team[..8],
                *FORTY_THIRD_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_THIRD_ROUND_LAST)
                .unwrap_or_else(|why| panic!("row {row}: {why}"));
            let capture = d.lobbies[VALUE_BASE_ROW].captures[0].as_str();
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {capture:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    players
                        .iter()
                        .map(|p| format!("            {p:?},\n"))
                        .collect::<String>()
                ));
                humans.push(format!(
                    "    {},",
                    crate::diff::held_out::as_rust(&format!("{got:?}"))
                ));
                println!(
                    "START {k} {} ({:?}, {}), notes {notes:?}",
                    b.sim.world.width(),
                    sides(&b.sim),
                    b.sim.world.sea_map()
                );
                continue;
            }
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (FORTY_THIRD_EXTENTS[k], FORTY_THIRD_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_THIRD_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_THIRD[k];
            assert_eq!(
                (row, capture, info.as_str(), players, digest),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the lobby, seated"
            );
            assert_eq!(
                Some(&got),
                FORTY_THIRD_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_THIRD: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_THIRD_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTY_THIRD_HUMANS[k], FORTY_THIRD_ROUND_LAST, Toggle::Pair)
    }

    /// The packages of `orders` beyond the building human's.
    fn war_of(k: usize, orders: &[Order]) -> Vec<Order> {
        let base = building_part(k);
        let war = orders.iter().filter(|o| !base.contains(o));
        war.cloned().collect()
    }

    /// Row `k`'s recording's name.
    fn battery_file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{FORTY_THIRD_FRAMES}.rcx",
            FORTY_THIRD.item_of(k),
            FORTY_THIRD_ROWS[k]
        )
    }

    /// **The forty-third's files are minted**: opt-in by
    /// `RON_FORTY_THIRD_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTY_THIRD_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_THIRD_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_third_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_THIRD_DRAFTS"),
            std::env::var_os("RON_FORTY_THIRD_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_THIRD_DRAFTS and RON_FORTY_THIRD_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let only = std::env::var("RON_FORTY_THIRD_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_THIRD_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_THIRD_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_THIRD_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_THIRD_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_THIRD_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_THIRD_ROUND_LAST,
                FORTY_THIRD_PAGES[k].breaks,
                Some(Beside::Opens(FORTY_THIRD_BESIDE[k])),
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_THIRD_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_THIRD_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?} first on {:?}",
                    e.kind, e.first, e.skipped, e.arms, e.firsts
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_THIRD_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        };
        // Side by side: a lane's own run, by the leave its driver gives.
        eight_at_a_time(&rows, mint);
    }

    /// Row `k`'s file; `None` where this machine has none.
    fn file(k: usize) -> Option<RecGame> {
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_THIRD, k) else {
            eprintln!("skipping: no {}", battery_file_name(k));
            return None;
        };
        Some(crate::recgame::read(&rcx.to_string_lossy()).expect("the file"))
    }

    /// `rec`'s packages between its frame-0 order and its close.
    fn orders_in(rec: &RecGame) -> Vec<Order> {
        rec.packages[1..rec.packages.len() - 1]
            .iter()
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect()
    }

    /// **The forty-third's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its seed and its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_THIRD_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_third_s_files_carry_the_declared_lobby_and_orders() {
        const KEYS: [&str; 6] = ["flags", "tribe", "who", "team", "handicap", "play"];
        let slots = |rec: &RecGame| -> Vec<[i64; 6]> {
            let active = rec.slots.iter().filter(|s| s.active());
            active
                .map(|s| {
                    [
                        i64::from(s.flags),
                        i64::from(s.tribe),
                        i64::from(s.who),
                        i64::from(s.team),
                        i64::from(s.handicap),
                        i64::from(s.play),
                    ]
                })
                .collect()
        };
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        let recordings = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        for (k, held) in HELD_OUT_FORTY_THIRD.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            let declared = held.players.iter();
            let want: Vec<[i64; 6]> = declared.map(|p| KEYS.map(|key| field(p, key))).collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            assert_eq!(
                rec.seed, FORTY_THIRD_SEEDS[k],
                "row {row}: the declared seed"
            );
            let name = format!("item5383-v{SWEEP_PLACE:03}-start254.rcx");
            let sweep = crate::testenv::experiment(&recordings, &name)
                .unwrap_or_else(|| panic!("row {row}: no {name}"));
            let sweep = crate::recgame::read(&sweep.to_string_lossy()).expect("the sweep file");
            let mut options = sweep.options;
            for (key, v) in moved(k) {
                options[key] = v;
            }
            let mut seats = slots(&sweep);
            for (seat, team) in seats.iter_mut().zip(fours(k).teams) {
                seat[3] = i64::from(*team);
            }
            assert_eq!(
                (&rec.options, slots(&rec)),
                (&options, seats),
                "row {row}: {name}'s page with only the named settings and the teams moved"
            );
            let orders = orders_in(&rec);
            let war = war_of(k, &orders);
            let mut rest = orders.clone();
            rest.retain(|o| !war.contains(o));
            assert_eq!(
                rest,
                building_part(k),
                "row {row}: the building human's orders"
            );
            assert!(
                war.iter().all(|o| o.1 == 0),
                "row {row}: the war is slot 0's"
            );
            assert_eq!(
                Some((war.len(), war_digest(&war))),
                FORTY_THIRD_WARS[k],
                "row {row}: the war the mint walked"
            );
            let declares: Vec<(i32, i32, i32)> = war
                .iter()
                .flat_map(|o| o.2.iter().map(move |c| (o.0, c)))
                .filter_map(|(f, c)| match *c {
                    Command::Declare { whom, treaty, .. } => Some((f, whom, treaty)),
                    _ => None,
                })
                .collect();
            let breaks: Vec<i32> = declares.iter().filter(|d| d.2 == 1).map(|d| d.0).collect();
            let want = matches!(FORTY_THIRD_BESIDE[k], Term::Lodged { .. });
            assert_eq!(
                breaks.len(),
                usize::from(want),
                "row {row}: the alliances ended by an order: {breaks:?}"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTY_THIRD_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_THIRD_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)), and each leader that falls
    /// does as [`FORTY_THIRD_FALLS`] says.
    #[test]
    fn the_forty_third_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_THIRD, k, FORTY_THIRD_FRAMES)
        };
        // Four at a time, as the arms' test.
        let fours = rows.chunks(4);
        let ends: Vec<_> = fours.flat_map(|c| eight_at_a_time(c, end)).collect();
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let Some(e) = e else { continue };
            let last = e.over.map_or(-1, |o| o - 1);
            let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
            println!("END {k} {got:?}");
            if got != FORTY_THIRD_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_THIRD_ROWS[k], FORTY_THIRD_PREDICTED[k]
                ));
            }
            println!("FALLS {k} &{:?},", e.fell);
            if e.fell != FORTY_THIRD_FALLS[k] {
                wrong.push(format!(
                    "row {}: fell {:?}, not {:?}",
                    FORTY_THIRD_ROWS[k], e.fell, FORTY_THIRD_FALLS[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_THIRD_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one acts on two files or more, and
    /// the stream delivers each but [`FORTY_THIRD_SKIPS`].
    #[test]
    fn the_forty_third_s_files_enter_each_kind_by_its_arm() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_THIRD_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_THIRD_FRAMES);
            let mut orders = orders_in(&rec);
            orders.retain(|o| o.0 <= last);
            Some(effects(&inst, &loaded, &rec, &orders, &kinds(), last, false).0)
        };
        // Four at a time: the heaviest walks of the module.
        let got: Vec<_> = rows
            .chunks(4)
            .flat_map(|four| eight_at_a_time(four, arms))
            .collect();
        if got.iter().any(Option::is_none) {
            return;
        }
        let got: Vec<_> = got.into_iter().flatten().collect();
        let (mut wrong, mut acts) = (Vec::new(), std::collections::BTreeMap::new());
        for (k, effects) in got.iter().enumerate() {
            let row = FORTY_THIRD_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            let mut skipped: Vec<(&str, usize)> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_THIRD_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                if e.skipped > 0 {
                    skipped.push((kind, e.skipped));
                }
                println!("FIRSTS {k} {kind} {:?} {:?}", e.arms, e.firsts);
                let skips = FORTY_THIRD_SKIPS[k].iter().find(|s| s.0 == kind);
                if e.skipped != skips.map_or(0, |s| s.1) {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            println!("SKIPS {k} &{skipped:?}, // row {row}");
            if have != FORTY_THIRD_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            if n < 2 {
                wrong.push(format!("{kind} acts on {n} files"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// Row `k`'s file played in ours to `last`, `each` shown every frame's state
    /// ahead of its packages.
    fn play(
        loaded: &crate::load::Loaded,
        rec: &RecGame,
        last: i32,
        mut each: impl FnMut(i32, &sim::Sim),
    ) {
        let mut built = crate::checksum::playback::recording_start(loaded, rec);
        built.sim.trace.trace_phases = false;
        let mut stream = crate::input::Stream::pump(rec);
        for frame in 0..=last {
            each(frame, &built.sim);
            stream.apply(frame, &mut built);
            built.sim.command().tick();
        }
    }

    /// **Each row opens its gate before ours' end**: the state the original's
    /// rule asks for stands, by [`Gate`], on the frames of
    /// [`FORTY_THIRD_GATES`], read off the file played back. A row whose gate
    /// never opens would say nothing of its term. **Where ours has the rule**
    /// the gate opens on no frame, and what is held in its place is the press
    /// the rule refuses, on the frames of [`FORTY_THIRD_REFUSED`], the first
    /// of them the first opening declared. A leading person's gate is a pass's
    /// own state, so it opens with the rule built too, and the turns it takes
    /// are held beside it ([`FORTY_THIRD_TURN`]).
    #[test]
    fn the_forty_third_s_files_open_their_gates() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let opens = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_THIRD_PREDICTED[k].0).filter(|&e| e >= 0);
            let mut gate = Gate::of(FORTY_THIRD_BESIDE[k]);
            let last = last.unwrap_or(FORTY_THIRD_FRAMES);
            let sent = orders_in(&rec);
            let mut presses = sent.clone();
            presses.retain(|o| matches!(o.2[..], [_, Command::Spell { spell, .. }] if spell == sim::orders::spell::ENTRENCH)
                || matches!(o.2[..], [_, Command::Build { .. }]));
            let refuses =
                |s: &sim::Sim, o: &Order| refuses_entrench(s, &o.2) || refuses_razed_farm(s, &o.2);
            let mut refused = Vec::new();
            let (mut turns, mut was) = (Vec::new(), [(false, false); 8]);
            play(&loaded, &rec, last, |f, s| {
                gate.see(f, s, sent_on(&sent, f));
                for (me, was) in was.iter_mut().enumerate().skip(1) {
                    let now = s.leaders.agendas[me][0] & 0x20 != 0;
                    if now && !was.0 {
                        turns.push((f - 1, me, was.1));
                    }
                    *was = (now, s.is_enemy(me as u8, 0));
                }
                let at = presses.iter().filter(|o| o.0 == f);
                refused.extend(at.filter(|o| refuses(s, o)).map(|o| o.0));
            });
            Some((gate.open, refused, turns))
        };
        let mut wrong = Vec::new();
        for (k, open) in eight_at_a_time(&rows, opens).into_iter().enumerate() {
            let Some((open, refused, turns)) = open else {
                continue;
            };
            let row = FORTY_THIRD_ROWS[k];
            for (f, what) in &open {
                println!("OPEN {k} {f}: {what}");
            }
            let at: Vec<i32> = open.iter().map(|o| o.0).collect();
            println!("GATES {k} &{at:?}, // row {row}");
            println!("REFUSED {k} &{refused:?}, // row {row}");
            println!("TURNS {k} &{turns:?}, // row {row}");
            let leads = matches!(FORTY_THIRD_BESIDE[k], Term::Leads { .. });
            if leads && turns != [FORTY_THIRD_TURN] {
                wrong.push(format!("row {row}: its turns are {turns:?}"));
            }
            let declared = FORTY_THIRD_GATES[k];
            assert!(!declared.is_empty(), "row {row}: no gate declared");
            let Some((_, want)) = FORTY_THIRD_REFUSED.iter().find(|b| b.0 == k) else {
                if at != declared {
                    wrong.push(format!("row {row}: its gate opens on {at:?}"));
                }
                continue;
            };
            if !at.is_empty() {
                wrong.push(format!(
                    "row {row}: its rule is built, and it opens on {at:?}"
                ));
            }
            // A Farm is refused ahead of the close declared; an Entrench is
            // the opening itself.
            let ahead = match FORTY_THIRD_BESIDE[k] {
                Term::Razed => refused.first() < declared.first(),
                _ => refused.first() == declared.first(),
            };
            if refused != *want || !ahead {
                wrong.push(format!("row {row}: it is refused on {refused:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every order of a term is one a person can send**: a `garrison` in
    /// another's building only while its owner is an ally; a Disband only at a
    /// city with no member (`GroupOut::validate_disband@0070a4a0`), the one seat
    /// of a `queue_up` of it, [`FORTY_THIRD_STRAYS`] apart; an Entrench with no target; and the computers off
    /// from [`Term::Leads`]' one frame to its other. The terms keep to their rows.
    #[test]
    fn the_forty_third_s_files_hold_only_what_a_person_can_send() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let sent = |&k: &usize| {
            let row = FORTY_THIRD_ROWS[k];
            let rec = file(k)?;
            let base = building_part(k);
            let mut orders = orders_in(&rec);
            orders.retain(|o| !base.contains(o));
            let last = Some(FORTY_THIRD_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_THIRD_FRAMES);
            let (mut n, mut strays) = ([0; 4], Vec::new());
            play(&loaded, &rec, last, |f, s| {
                for (_, _, cmds) in orders.iter().filter(|o| o.0 == f) {
                    match cmds.as_slice() {
                        [Command::CheatAiToggle] => {
                            n[0] += 1;
                            let Term::Leads { off, on } = FORTY_THIRD_BESIDE[k] else {
                                panic!("row {row}, {f}: the computers toggled");
                            };
                            assert!(f == off || f == on, "row {row}, {f}: a toggle");
                        }
                        [_, Command::Garrison { whom, .. }] => {
                            n[1] += 1;
                            assert_ne!(*whom, 0, "row {row}, {f}: a garrison at home");
                            assert!(s.is_ally(0, *whom as u8), "row {row}, {f}: no ally's");
                        }
                        [
                            Command::Group { objects, .. },
                            Command::QueueUp { unit, .. },
                        ] if *unit == sim::cities::queue_disband::DISBAND => {
                            n[2] += 1;
                            let [o] = objects[..] else {
                                panic!("row {row}, {f}: a Disband of {objects:?}");
                            };
                            let mut all = s.cities.cities.iter();
                            let head = s.building_by_o(0, o);
                            let Some(c) = all.find(|c| c.alive && Some(c.building) == head) else {
                                strays.push(f);
                                continue;
                            };
                            let live = c.members.iter().filter(|&&m| s.buildings[m].alive);
                            assert_eq!(live.count(), 0, "row {row}, {f}: a member stands");
                        }
                        [
                            _,
                            Command::Spell {
                                spell, ox, whom, ..
                            },
                        ] if *spell == sim::orders::spell::ENTRENCH => {
                            n[3] += 1;
                            assert_eq!((*ox, *whom), (-1, -1), "row {row}, {f}: a target");
                        }
                        _ => {}
                    }
                }
            });
            Some((n, strays))
        };
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some((n, strays)) = n else { continue };
            println!("SENT {k} {n:?}: toggles, garrisons, Disbands, Entrenches; strays {strays:?}");
            let want = FORTY_THIRD_STRAYS.iter().find(|x| x.0 == k);
            assert_eq!(strays, want.map_or(&[][..], |x| x.1), "row {k}: strays");
            let own = match FORTY_THIRD_BESIDE[k] {
                Term::Leads { .. } => 0,
                Term::Lodged { .. } => 1,
                Term::Razed => 2,
                Term::Entrenched => 3,
                other => panic!("{other:?} is the forty-fourth's"),
            };
            for (t, &n) in n.iter().enumerate() {
                let row = FORTY_THIRD_ROWS[k];
                assert_eq!(
                    n > 0,
                    t == own,
                    "row {row}: its term's orders alone: {t}, {n}"
                );
            }
        }
    }

    /// The battery as its rows' readers take it (item 5773). Its games' one ask is
    /// [`Held::asks`]'.
    pub(crate) const HELD: Held = Held {
        battery: &FORTY_THIRD,
        predicted: &FORTY_THIRD_PREDICTED,
        falls: Some(&FORTY_THIRD_FALLS),
        arms: &FORTY_THIRD_ARMS,
        skips: Skips::Count(&FORTY_THIRD_SKIPS),
        mlrs: &FORTY_THIRD_MLRS,
        kinds: Kinds::LATER,
        once: &[],
        also: &["raze", "garrison", "turn", "press"],
        gates: judge_gates,
        orders: judge_orders,
    };

    /// [`the_forty_third_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_forty_third_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// [`the_forty_third_s_files_enter_each_kind_by_its_arm`], off the walk's rows.
    #[test]
    fn the_forty_third_s_rows_enter_each_kind_by_its_arm() {
        HELD.enter_each_kind();
    }

    /// The row holds every opening, turn and press, each with its frame; which of
    /// them a row answers for is said here.
    fn judge_gates(k: usize, r: &Row) -> Vec<String> {
        let mut wrong = HELD.bounded(k, r, "gates");
        let term = FORTY_THIRD_BESIDE[k];
        let turns = r.all("gates", "turn");
        let (f, me, war) = FORTY_THIRD_TURN;
        let with = if war { "at war" } else { "at peace" };
        let turn = [f.to_string(), me.to_string(), with.to_owned()];
        if matches!(term, Term::Leads { .. }) && turns != [turn] {
            wrong.push(format!("its turns are {turns:?}"));
        }
        let declared = FORTY_THIRD_GATES[k];
        assert!(!declared.is_empty(), "row {k}: no gate declared");
        // The openings of the other rules are in the row, and no pin has them.
        let (at, _) = openings(r, term.rule());
        let Some((_, want)) = FORTY_THIRD_REFUSED.iter().find(|b| b.0 == k) else {
            if at != declared {
                wrong.push(format!("its gate opens on {at:?}"));
            }
            return wrong;
        };
        if !at.is_empty() {
            wrong.push(format!("its rule is built, and it opens on {at:?}"));
        }
        let orders = orders_in(&file(k).expect("a row has its file"));
        let mut refused: Vec<i32> = Vec::new();
        for l in packages(r, ("gates", "press"), &orders, &[], &mut wrong) {
            match l[2..] {
                ["Entrench" | "Farm", "refused"] => refused.push(number(l[0])),
                ["Entrench" | "Farm", "taken"] => {}
                _ => wrong.push(format!("a press: {l:?}")),
            }
        }
        // A Farm is refused ahead of the close declared; an Entrench is the
        // opening itself.
        let ahead = match term {
            Term::Razed => refused.first() < declared.first(),
            _ => refused.first() == declared.first(),
        };
        if refused != *want || !ahead {
            wrong.push(format!("it is refused on {refused:?}"));
        }
        wrong
    }

    /// [`the_forty_third_s_files_open_their_gates`], off the walk's rows.
    #[test]
    fn the_forty_third_s_rows_open_their_gates() {
        HELD.judged(judge_gates);
    }

    fn judge_orders(k: usize, r: &Row) -> Vec<String> {
        let mut wrong = HELD.bounded(k, r, "orders");
        let term = FORTY_THIRD_BESIDE[k];
        let rec = file(k).expect("a row has its file");
        let (orders, base) = (orders_in(&rec), building_part(k));
        let mut of = |word| packages(r, ("orders", word), &orders, &base, &mut wrong);
        let [toggles, garrisons, razes] = ["toggle", "garrison", "raze"].map(&mut of);
        for l in &toggles {
            let f: i32 = number(l[0]);
            if !matches!(term, Term::Leads { off, on } if f == off || f == on) {
                wrong.push(format!("{f}: the computers toggled"));
            }
        }
        for l in &garrisons {
            if l[2] != "an ally's" {
                wrong.push(format!("{}: a garrison in {}", l[0], l[2]));
            }
        }
        let mut strays: Vec<i32> = Vec::new();
        for l in &razes {
            match l[2..] {
                ["no building" | "no city's building"] => strays.push(number(l[0])),
                // A person is shown the Disband of a city with no member.
                ["a city" | "a capital", "0", _, _] => {}
                _ => wrong.push(format!("a Disband: {l:?}")),
            }
        }
        let want = FORTY_THIRD_STRAYS.iter().find(|x| x.0 == k);
        if strays != want.map_or(&[][..], |x| x.1) {
            wrong.push(format!("the Disbands that meet no city: {strays:?}"));
        }
        // An Entrench's target is the file's own word, and asks no walk.
        let mut entrenches = 0;
        for o in orders.iter().filter(|o| o.0 <= HELD.last(k)) {
            let (ox, whom) = match o.2[..] {
                [
                    _,
                    Command::Spell {
                        spell, ox, whom, ..
                    },
                ] if spell == sim::orders::spell::ENTRENCH && !base.contains(o) => (ox, whom),
                _ => continue,
            };
            entrenches += 1;
            if (ox, whom) != (-1, -1) {
                wrong.push(format!("{}: an Entrench at a target", o.0));
            }
        }
        let own = match term {
            Term::Leads { .. } => 0,
            Term::Lodged { .. } => 1,
            Term::Razed => 2,
            Term::Entrenched => 3,
            other => panic!("{other:?} is the forty-fourth's"),
        };
        let n = [toggles.len(), garrisons.len(), razes.len(), entrenches];
        for (t, &n) in n.iter().enumerate() {
            if (n > 0) != (t == own) {
                wrong.push(format!("its term's orders alone: {t}, {n}"));
            }
        }
        wrong
    }

    /// [`the_forty_third_s_files_hold_only_what_a_person_can_send`], off the walk's
    /// rows: **what a person can send**, where the forty-fourth's and the
    /// forty-fifth's ask what the original takes.
    #[test]
    fn the_forty_third_s_rows_hold_only_what_a_person_can_send() {
        HELD.judged(judge_orders);
    }

    /// The fields of a row no reader of the forty-third's turns red on: the
    /// forty-fifth's four, the building human's one plain Disband, and what the
    /// window and the package's own tests say of a razed city, which the
    /// forty-fourth's asks.
    const UNREAD: &[Field] = &[
        ("arms", "arm", 1),
        ("arms", "skipped", 1),
        ("end", "fell", 4),
        ("gates", "open", 3),
        ("orders", "disband", 1),
        ("orders", "disband", 2),
        ("orders", "disband", 3),
        ("orders", "raze", 5),
        ("orders", "raze", 6),
    ];

    /// [`Held::every_field_is_read`].
    #[test]
    fn every_field_of_the_forty_third_s_rows_is_read() {
        HELD.every_field_is_read(UNREAD);
    }

    /// **The forty-third's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2056: the person leads,
    /// Southwest Mesa.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2056() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[0]);
    }

    /// Row 2057 (the person leads, Amazon Rainforest) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2057() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[1]);
    }

    /// Row 2058 (captains in the ally's capital, Old World) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2058() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[2]);
    }

    /// Row 2059 (captains in the ally's capital, Warring States) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2059() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[3]);
    }

    /// Row 2060 (Entrench abroad, Southwest Mesa) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2060() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[4]);
    }

    /// Row 2061 (Entrench abroad, Warring States) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2061() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[5]);
    }

    /// Row 2062 (the razed city, Warring States) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2062() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[6]);
    }

    /// Row 2063 (the razed city, Amazon Rainforest) of
    /// [`the_forty_third_held_out_games_score_as_pinned_row_2056`]'s eight.
    #[test]
    fn the_forty_third_held_out_games_score_as_pinned_row_2063() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_THIRD, &[7]);
    }

    /// **The forty-third's line, from its pins alone.**
    #[test]
    fn the_forty_third_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_THIRD);
    }
}
