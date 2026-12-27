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
//! **Ours is known to be wrong on all four**, each a rule the original holds and
//! ours lacks (DECISIONS 214 §2); a row stands here because its walk opens the
//! term's gate ([`FORTY_THIRD_GATES`]). What each is expected to part on is
//! §269.3's.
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
pub(crate) const FORTY_THIRD_SEEDS: [u32; 8] = [
    12340, 12350, 12345, 12345, 12345, 12345, 12345, 12345,
];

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
    ("apppppp", 0),
    ("ppapppp", 1),
    ("pappppp", 3),
    ("aappppp", 3),
    ("ppppapp", 3),
    ("ppppppa", 1),
    ("ppaappa", 0),
    ("appppaa", 0),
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
    (10_657, 0b1100_0000, 0b0011_1111, 1, 5), // row 2056
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2057
    (14_310, 0b1010_0000, 0b0101_1111, 1, 5), // row 2058
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2059
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2060
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2061
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2062
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2063
];

/// **Each defeat of [`FORTY_THIRD_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_THIRD_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2056
    &[
        (0, 5, -1),
        (1, 5, -1),
        (2, 5, -1),
        (3, 5, -1),
        (4, 5, -1),
        (5, 5, -1),
    ],
    // row 2057
    &[],
    // row 2058
    &[
        (0, 5, -1),
        (1, 5, -1),
        (2, 5, -1),
        (3, 5, -1),
        (4, 5, -1),
        (6, 5, -1),
    ],
    // row 2059
    &[],
    // row 2060
    &[],
    // row 2061
    &[],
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
        ("patrol", &[("a patrol given", 14)]),
        ("form", &[("formed, the patrol kept", 14)]),
        ("halt", &[("every order dropped", 14)]),
        ("attack_ground", &[("the ground arm", 15)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("a route given", 1)]),
        ("launch_patrol", &[("no plane ready", 11)]),
        ("flight", &[("no plane ready", 11)]),
        ("treaty", &[("asked", 12)]),
        ("tribute", &[("offered", 4)]),
        ("accept", &[("committed", 10)]),
        ("demand_tribute", &[("offered", 5)]),
        ("clear_tributes", &[("the record cleared", 5)]),
        ("clear_all", &[("the record cleared", 5)]),
        ("propose_attack", &[("asked", 3)]),
        (
            "reject",
            &[("withdrawn, code 0", 3), ("refused, code 2", 3)],
        ),
        ("declare", &[("war", 4)]),
        ("chat_set", &[("a status changed", 17)]),
        ("ping", &[("an ally's army sent", 14)]),
        (
            "eject_all",
            &[("the garrison sent out", 2), ("nobody inside", 1)],
        ),
        ("scramble", &[("no plane ready", 4)]),
        (
            "stop_spell",
            &[("a cast stopped", 1), ("no cast stopped", 15)],
        ),
        (
            "siege_attack",
            &[
                ("the whole group attacks", 2),
                ("the siege attacks, the rest guards", 3),
            ],
        ),
        (
            "move_to at the head",
            &[
                ("a gather given again", 4),
                ("a craft given again", 1),
                ("nothing to copy", 18),
                ("a garrison given again", 12),
                ("nobody ordered", 16),
                ("a follow given again", 4),
            ],
        ),
        (
            "follow at the head",
            &[("nobody ordered", 3), ("the copy behind it", 4)],
        ),
        (
            "guard at the head",
            &[("nobody ordered", 8), ("the copy behind it", 5)],
        ),
    ],
    // row 2057
    // Measured with item 5670 in: past the row's first parting, 18,273.
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 34), ("formed", 1)]),
        ("halt", &[("every order dropped", 35)]),
        (
            "attack_ground",
            &[("the ground arm", 13), ("nobody ordered", 8)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 1)]),
        ("launch_patrol", &[("no plane ready", 31)]),
        ("flight", &[("no plane ready", 32)]),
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
        (
            "eject_all",
            &[("the garrison sent out", 6), ("nobody inside", 1)],
        ),
        ("scramble", &[("no plane ready", 3)]),
        (
            "stop_spell",
            &[("a cast stopped", 14), ("no cast stopped", 24)],
        ),
        (
            "siege_attack",
            &[
                ("the whole group attacks", 1),
                ("the siege attacks, the rest guards", 7),
            ],
        ),
        (
            "move_to at the head",
            &[
                ("a gather given again", 20),
                ("a craft given again", 13),
                ("nothing to copy", 40),
                ("nobody ordered", 16),
                ("a garrison given again", 28),
                ("a follow given again", 8),
                ("the copy lost", 4),
            ],
        ),
        (
            "follow at the head",
            &[
                ("nobody ordered", 9),
                ("the copy lost", 2),
                ("the copy behind it", 7),
            ],
        ),
        (
            "guard at the head",
            &[("nobody ordered", 8), ("the copy behind it", 26)],
        ),
    ],
    // row 2058
    &[
        ("patrol", &[("a patrol given", 20)]),
        ("form", &[("formed, the patrol kept", 16), ("formed", 4)]),
        ("halt", &[("every order dropped", 20)]),
        ("attack_ground", &[("the ground arm", 21)]),
        ("alarm", &[("the bell", 3), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 4)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 16), ("a plane sent", 1)],
        ),
        ("flight", &[("no plane ready", 16), ("a plane sent", 1)]),
        ("treaty", &[("asked", 16)]),
        ("tribute", &[("offered", 5)]),
        ("accept", &[("committed", 15)]),
        ("demand_tribute", &[("offered", 6)]),
        ("clear_tributes", &[("the record cleared", 6)]),
        ("clear_all", &[("the record cleared", 6)]),
        ("propose_attack", &[("asked", 5)]),
        (
            "reject",
            &[("withdrawn, code 0", 5), ("refused, code 2", 5)],
        ),
        ("declare", &[("war", 6)]),
        ("chat_set", &[("a status changed", 23)]),
        ("ping", &[("nobody sent", 3), ("an ally's army sent", 18)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 2)]),
        ("stop_spell", &[("a cast stopped", 23)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 14),
                ("the siege walks up, the rest guards", 1),
            ],
        ),
        ("move_to at the head", &[("the copy behind it", 40)]),
        (
            "attack at the head",
            &[("the copy behind it", 20), ("nothing to copy", 1)],
        ),
        ("swarm_around at the head", &[("the copy behind it", 10)]),
        (
            "trade at the head",
            &[
                ("the copy behind it", 1),
                ("nothing to copy", 2),
                ("a route lost", 1),
            ],
        ),
        ("form at the head", &[("the copy behind it", 21)]),
        ("attack_ground at the head", &[("the copy behind it", 21)]),
    ],
    // row 2059
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 31), ("formed", 4)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 7)]),
        (
            "launch_patrol",
            &[("no plane ready", 30), ("a plane sent", 2)],
        ),
        ("flight", &[("no plane ready", 32)]),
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
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 31)],
        ),
        ("move_to at the head", &[("the copy behind it", 70)]),
        ("attack at the head", &[("the copy behind it", 36)]),
        (
            "swarm_around at the head",
            &[("the copy behind it", 13), ("nothing to copy", 2)],
        ),
        (
            "trade at the head",
            &[
                ("the copy behind it", 1),
                ("nothing to copy", 5),
                ("a route lost", 1),
            ],
        ),
        ("form at the head", &[("the copy behind it", 36)]),
        ("attack_ground at the head", &[("the copy behind it", 36)]),
    ],
    // row 2060
    &[
        ("patrol", &[("a patrol given", 18)]),
        ("form", &[("formed, the patrol kept", 18)]),
        ("halt", &[("an order kept", 5), ("every order dropped", 13)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("treaty", &[("asked", 10)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("declare", &[("war", 1), ("refused", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        (
            "eject_all",
            &[("the garrison sent out", 5), ("nobody inside", 1)],
        ),
        (
            "stop_spell",
            &[("a cast stopped", 13), ("no cast stopped", 25)],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 38)]),
        ("cheat_zero_buckets", &[("the purse changed", 9)]),
    ],
    // row 2061
    &[
        ("patrol", &[("nobody ordered", 4), ("a patrol given", 14)]),
        ("form", &[("formed", 4), ("formed, the patrol kept", 14)]),
        ("halt", &[("every order dropped", 18)]),
        ("attack_ground", &[("nobody ordered", 8)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("treaty", &[("asked", 24)]),
        ("tribute", &[("offered", 7)]),
        ("accept", &[("committed", 15)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 7), ("refused, code 2", 7)],
        ),
        ("declare", &[("war", 3), ("refused", 6)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 5)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        (
            "stop_spell",
            &[("a cast stopped", 31), ("no cast stopped", 7)],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 37)]),
        ("cheat_zero_buckets", &[("the purse changed", 10)]),
    ],
    // row 2062
    &[
        ("patrol", &[("a patrol given", 20), ("the air arm", 15)]),
        (
            "form",
            &[("formed, the patrol kept", 20), ("not formed", 15)],
        ),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 6)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 8)],
        ),
        ("flight", &[("no plane ready", 28), ("a plane sent", 4)]),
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
        ("declare", &[("war", 4)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 36)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 5), ("no plane ready", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 22)],
        ),
        ("speed_up", &[("the window's own", 38)]),
        ("speed_down", &[("the window's own", 38)]),
        ("speed_set", &[("the window's own", 76)]),
        ("spline", &[("the window's own", 38)]),
        ("cheat_view_all", &[("the window's own", 76)]),
        ("attack at the end", &[("queued behind", 33)]),
        (
            "patrol at the end",
            &[("given at once", 8), ("queued behind", 15)],
        ),
        ("attack_ground at the end", &[("queued behind", 33)]),
        ("trade at the end", &[("queued behind", 4)]),
        ("form at the end", &[("queued behind", 33)]),
        (
            "follow at the end",
            &[
                ("queued behind", 26),
                ("nobody ordered", 2),
                ("given at once", 5),
            ],
        ),
        (
            "guard at the end",
            &[("queued behind", 25), ("nobody ordered", 8)],
        ),
    ],
    // row 2063
    &[
        (
            "patrol",
            &[
                ("a patrol given", 20),
                ("the air arm", 5),
                ("nobody ordered", 6),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 20),
                ("not formed", 7),
                ("formed", 4),
            ],
        ),
        ("halt", &[("every order dropped", 31)]),
        (
            "attack_ground",
            &[
                ("the ground arm", 22),
                ("nobody ordered", 7),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 5)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 8)],
        ),
        ("flight", &[("no plane ready", 29), ("a plane sent", 3)]),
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
        ("declare", &[("war", 2)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 36)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 7), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 34), ("no cast stopped", 4)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 5),
                ("the whole group attacks", 4),
            ],
        ),
        ("speed_up", &[("the window's own", 33)]),
        ("speed_down", &[("the window's own", 33)]),
        ("speed_set", &[("the window's own", 66)]),
        ("spline", &[("the window's own", 33)]),
        ("cheat_view_all", &[("the window's own", 66)]),
        (
            "attack at the end",
            &[("queued behind", 25), ("nobody ordered", 7)],
        ),
        (
            "patrol at the end",
            &[
                ("given at once", 7),
                ("queued behind", 4),
                ("nobody ordered", 8),
            ],
        ),
        (
            "attack_ground at the end",
            &[
                ("queued behind", 19),
                ("given at once", 4),
                ("nobody ordered", 7),
            ],
        ),
        ("trade at the end", &[("queued behind", 5)]),
        (
            "form at the end",
            &[("queued behind", 24), ("nobody ordered", 7)],
        ),
        (
            "follow at the end",
            &[("queued behind", 19), ("nobody ordered", 6)],
        ),
        (
            "guard at the end",
            &[("queued behind", 14), ("nobody ordered", 6)],
        ),
    ],
];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: the computers'
/// passes over a leading person, the break, the frame an Entrench is laid
/// abroad, the frame a city closes over a site.
#[cfg(test)]
const FORTY_THIRD_GATES: [&[i32]; 8] = [&[]; 8];

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_THIRD_MLRS: [&[i32]; 8] = [
    &[], // row 2056
    &[], // row 2057
    &[], // row 2058
    &[], // row 2059
    &[], // row 2060
    &[], // row 2061
    &[
        7760, 8360, 8960, 9560, 10160, 10760, 11360, 14960, 15560, 16160, 16760, 17360, 17960,
        18560, 19160, 19760, 20360, 20960, 21560, 22160, 22760, 23360,
    ], // row 2062
    &[], // row 2063
];

/// The packages our stream does not act on, by kind, a row: the orders of a
/// group that holds nobody ours has left.
#[cfg(test)]
const FORTY_THIRD_SKIPS: [&[(&str, usize)]; 8] = [
    // row 2056
    &[
        ("launch_patrol", 4),
        ("flight", 4),
        ("scramble", 1),
        ("move_to at the head", 1),
        ("guard at the head", 3),
    ],
    // row 2057
    &[
        ("launch_patrol", 3),
        ("flight", 4),
        ("scramble", 1),
        ("stop_spell", 1),
        ("move_to at the head", 4),
        ("guard at the head", 2),
    ],
    &[],                  // row 2058
    &[],                  // row 2059
    &[("stop_spell", 2)], // row 2060
    &[
        ("patrol", 4),
        ("form", 4),
        ("halt", 3),
        ("attack_ground", 4),
        ("stop_spell", 1),
    ], // row 2061
    &[
        ("speed_up", 38),
        ("speed_down", 38),
        ("speed_set", 76),
        ("spline", 38),
        ("cheat_view_all", 76),
        ("guard at the end", 3),
    ], // row 2062
    &[
        ("patrol", 2),
        ("form", 2),
        ("halt", 2),
        ("attack_ground", 2),
        ("stop_spell", 1),
        ("speed_up", 33),
        ("speed_down", 33),
        ("speed_set", 66),
        ("spline", 33),
        ("cheat_view_all", 66),
        ("attack at the end", 2),
        ("patrol at the end", 2),
        ("attack_ground at the end", 2),
        ("form at the end", 2),
        ("follow at the end", 3),
        ("guard at the end", 4),
    ], // row 2063
];

/// **The forty-third's rows, as declared** (item 5671, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=43`.
pub(crate) const HELD_OUT_FORTY_THIRD: [HeldOut; 8] = [
    HeldOut {
        row: 2056,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xb6116c43063a2231,
    },
    HeldOut {
        row: 2057,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xceeceee9b8de9eeb,
    },
    HeldOut {
        row: 2058,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xad2beb9a2961b8ed,
    },
    HeldOut {
        row: 2059,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xaa349a032e3ed177,
    },
    HeldOut {
        row: 2060,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xc9228fa573f2dcef,
    },
    HeldOut {
        row: 2061,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 12; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xd7e8754e54ea1340,
    },
    HeldOut {
        row: 2062,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x34e8c3a6f78afa20,
    },
    HeldOut {
        row: 2063,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 0; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x359488ea6ccf99f9,
    },
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_THIRD_HUMANS: &[Builds] = &[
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
            Some((527, sim::Pos { x: 9120, y: 20256 })),
            Some((520, sim::Pos { x: 11040, y: 20256 })),
            Some((525, sim::Pos { x: 10080, y: 26208 })),
            Some((527, sim::Pos { x: 13152, y: 23712 })),
            Some((531, sim::Pos { x: 14112, y: 20640 })),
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
                    scout_to: sim::Pos { x: 48696, y: 1944 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 4344 },
                    sim::Pos { x: 51096, y: 4344 },
                    sim::Pos { x: 51096, y: 1944 },
                    sim::Pos { x: 48696, y: 1944 },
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
            Some((417, sim::Pos { x: 51168, y: 2208 })),
            Some((418, sim::Pos { x: 48672, y: 1440 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 50592, y: 3168 })),
            Some((421, sim::Pos { x: 45792, y: 4320 })),
            Some((423, sim::Pos { x: 48672, y: 480 })),
            Some((423, sim::Pos { x: 51360, y: 480 })),
            Some((424, sim::Pos { x: 51552, y: 3168 })),
            Some((425, sim::Pos { x: 48096, y: 2784 })),
            Some((426, sim::Pos { x: 48672, y: 3744 })),
            Some((437, sim::Pos { x: 49632, y: 3552 })),
            Some((437, sim::Pos { x: 50592, y: 4128 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((438, sim::Pos { x: 51552, y: 4128 })),
            Some((525, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 47136, y: 2784 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 46752, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 47712, y: 3744 })),
            Some((534, sim::Pos { x: 52512, y: 4128 })),
            Some((525, sim::Pos { x: 47712, y: 1824 })),
            Some((534, sim::Pos { x: 51744, y: 5088 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 48864, y: 4704 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 46752, y: 1632 })),
            Some((418, sim::Pos { x: 46752, y: 672 })),
            Some((418, sim::Pos { x: 50784, y: 5088 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 46176, y: 2592 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53472, y: 4320 })),
            Some((418, sim::Pos { x: 50784, y: 6048 })),
            Some((418, sim::Pos { x: 52896, y: 5280 })),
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
                    scout_to: sim::Pos { x: 55608, y: 23448 },
                    capital: 2000,
                    builder: 8,
                    farm_at: sim::Pos { x: 55968, y: 23712 },
                },
                square: [
                    sim::Pos { x: 55608, y: 25848 },
                    sim::Pos { x: 58008, y: 25848 },
                    sim::Pos { x: 58008, y: 23448 },
                    sim::Pos { x: 55608, y: 23448 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 53472, y: 20832 })),
            Some((415, sim::Pos { x: 60384, y: 26976 })),
            Some((416, sim::Pos { x: 61536, y: 22560 })),
            Some((417, sim::Pos { x: 58080, y: 23904 })),
            Some((418, sim::Pos { x: 55968, y: 22752 })),
            Some((419, sim::Pos { x: 58080, y: 22944 })),
            Some((420, sim::Pos { x: 55008, y: 23904 })),
            Some((421, sim::Pos { x: 61152, y: 28128 })),
            Some((423, sim::Pos { x: 59040, y: 23904 })),
            Some((423, sim::Pos { x: 56928, y: 26016 })),
            Some((424, sim::Pos { x: 55008, y: 22944 })),
            Some((425, sim::Pos { x: 56352, y: 21792 })),
            Some((426, sim::Pos { x: 59040, y: 22944 })),
            Some((437, sim::Pos { x: 55968, y: 26016 })),
            Some((437, sim::Pos { x: 59424, y: 24864 })),
            Some((437, sim::Pos { x: 57888, y: 26400 })),
            Some((437, sim::Pos { x: 55008, y: 21984 })),
            Some((438, sim::Pos { x: 54048, y: 23904 })),
            Some((525, sim::Pos { x: 57312, y: 24864 })),
            Some((526, sim::Pos { x: 60000, y: 23904 })),
            Some((527, sim::Pos { x: 54048, y: 22944 })),
            Some((531, sim::Pos { x: 60384, y: 22752 })),
            Some((531, sim::Pos { x: 58080, y: 27360 })),
            Some((527, sim::Pos { x: 54048, y: 24864 })),
            Some((520, sim::Pos { x: 59424, y: 21984 })),
            Some((525, sim::Pos { x: 55392, y: 24864 })),
            Some((531, sim::Pos { x: 53088, y: 23904 })),
            Some((531, sim::Pos { x: 59040, y: 27168 })),
            Some((531, sim::Pos { x: 53472, y: 21984 })),
            Some((531, sim::Pos { x: 53088, y: 22944 })),
            Some((531, sim::Pos { x: 60960, y: 23904 })),
            Some((531, sim::Pos { x: 60384, y: 21792 })),
            Some((534, sim::Pos { x: 60960, y: 24864 })),
            Some((534, sim::Pos { x: 56928, y: 28320 })),
            Some((534, sim::Pos { x: 60960, y: 25824 })),
            Some((414, sim::Pos { x: 55392, y: 27360 })),
            Some((414, sim::Pos { x: 59040, y: 28128 })),
            Some((414, sim::Pos { x: 52512, y: 21600 })),
            Some((414, sim::Pos { x: 61344, y: 21600 })),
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
                    scout_to: sim::Pos { x: 24312, y: 64152 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 22752, y: 62304 },
                },
                square: [
                    sim::Pos { x: 24312, y: 61752 },
                    sim::Pos { x: 21912, y: 61752 },
                    sim::Pos { x: 21912, y: 64152 },
                    sim::Pos { x: 24312, y: 64152 },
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
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 21600, y: 60576 })),
            Some((419, sim::Pos { x: 19872, y: 60576 })),
            Some((420, sim::Pos { x: 20448, y: 63072 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 22944, y: 61344 })),
            Some((423, sim::Pos { x: 23328, y: 63264 })),
            Some((424, sim::Pos { x: 20640, y: 64032 })),
            Some((425, sim::Pos { x: 19488, y: 62304 })),
            Some((426, sim::Pos { x: 23712, y: 62304 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 19488, y: 63264 })),
            Some((437, sim::Pos { x: 23904, y: 61344 })),
            Some((438, sim::Pos { x: 19680, y: 64224 })),
            Some((525, sim::Pos { x: 22560, y: 59808 })),
            Some((526, sim::Pos { x: 18912, y: 61344 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((528, sim::Pos { x: 18528, y: 62304 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((520, sim::Pos { x: 22368, y: 65376 })),
            Some((525, sim::Pos { x: 21600, y: 59616 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17568, y: 62304 })),
            Some((417, sim::Pos { x: 18912, y: 60384 })),
            Some((418, sim::Pos { x: 22560, y: 58848 })),
            Some((418, sim::Pos { x: 17952, y: 61344 })),
            Some((418, sim::Pos { x: 17952, y: 60384 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
            Some((418, sim::Pos { x: 22368, y: 57888 })),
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
                    scout_to: sim::Pos { x: 42552, y: 23448 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 44256, y: 22368 },
                },
                square: [
                    sim::Pos { x: 42552, y: 25848 },
                    sim::Pos { x: 44952, y: 25848 },
                    sim::Pos { x: 44952, y: 23448 },
                    sim::Pos { x: 42552, y: 23448 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 39840, y: 19104 })),
            Some((415, sim::Pos { x: 46368, y: 19104 })),
            Some((416, sim::Pos { x: 46368, y: 25632 })),
            Some((417, sim::Pos { x: 42912, y: 23520 })),
            Some((418, sim::Pos { x: 45216, y: 22368 })),
            Some((419, sim::Pos { x: 43680, y: 19872 })),
            Some((420, sim::Pos { x: 44256, y: 21408 })),
            Some((423, sim::Pos { x: 44448, y: 23328 })),
            Some((423, sim::Pos { x: 41952, y: 23904 })),
            Some((423, sim::Pos { x: 43104, y: 24480 })),
            Some((424, sim::Pos { x: 40992, y: 22560 })),
            Some((425, sim::Pos { x: 45216, y: 21408 })),
            Some((426, sim::Pos { x: 44064, y: 24480 })),
            Some((434, sim::Pos { x: 38496, y: 23136 })),
            Some((437, sim::Pos { x: 40992, y: 23520 })),
            Some((437, sim::Pos { x: 44640, y: 20448 })),
            Some((437, sim::Pos { x: 45408, y: 23328 })),
            Some((438, sim::Pos { x: 42144, y: 24864 })),
            Some((525, sim::Pos { x: 42336, y: 22368 })),
            Some((526, sim::Pos { x: 45024, y: 24288 })),
            Some((527, sim::Pos { x: 42720, y: 19488 })),
            Some((528, sim::Pos { x: 40032, y: 22368 })),
            Some((529, sim::Pos { x: 43104, y: 25440 })),
            Some((531, sim::Pos { x: 41760, y: 17760 })),
            Some((531, sim::Pos { x: 41760, y: 26976 })),
            Some((525, sim::Pos { x: 41376, y: 20640 })),
            Some((527, sim::Pos { x: 40992, y: 24480 })),
            Some((527, sim::Pos { x: 40224, y: 21408 })),
            Some((531, sim::Pos { x: 44448, y: 26976 })),
            Some((531, sim::Pos { x: 40800, y: 18144 })),
            Some((531, sim::Pos { x: 45408, y: 26592 })),
            Some((531, sim::Pos { x: 47328, y: 24864 })),
            Some((534, sim::Pos { x: 40032, y: 23328 })),
            Some((534, sim::Pos { x: 44064, y: 25440 })),
            Some((534, sim::Pos { x: 45024, y: 25248 })),
            Some((414, sim::Pos { x: 47712, y: 21024 })),
            Some((414, sim::Pos { x: 47520, y: 20064 })),
            Some((414, sim::Pos { x: 39840, y: 18144 })),
            Some((414, sim::Pos { x: 47328, y: 19104 })),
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
                    scout_to: sim::Pos { x: 56376, y: 49560 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 58272, y: 48288 },
                },
                square: [
                    sim::Pos { x: 56376, y: 47160 },
                    sim::Pos { x: 58776, y: 47160 },
                    sim::Pos { x: 58776, y: 49560 },
                    sim::Pos { x: 56376, y: 49560 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 55968, y: 44448 })),
            Some((415, sim::Pos { x: 62496, y: 50976 })),
            Some((416, sim::Pos { x: 61728, y: 43680 })),
            Some((417, sim::Pos { x: 59232, y: 48864 })),
            Some((418, sim::Pos { x: 60384, y: 48864 })),
            Some((419, sim::Pos { x: 55392, y: 47328 })),
            Some((420, sim::Pos { x: 60384, y: 47328 })),
            Some((423, sim::Pos { x: 58272, y: 49248 })),
            Some((423, sim::Pos { x: 60576, y: 46368 })),
            Some((423, sim::Pos { x: 57312, y: 48288 })),
            Some((424, sim::Pos { x: 61344, y: 47712 })),
            Some((425, sim::Pos { x: 59232, y: 49824 })),
            Some((426, sim::Pos { x: 57120, y: 47328 })),
            Some((437, sim::Pos { x: 60192, y: 49824 })),
            Some((437, sim::Pos { x: 59808, y: 45408 })),
            Some((437, sim::Pos { x: 57312, y: 49248 })),
            Some((437, sim::Pos { x: 61536, y: 46752 })),
            Some((438, sim::Pos { x: 60768, y: 45408 })),
            Some((525, sim::Pos { x: 58464, y: 45984 })),
            Some((526, sim::Pos { x: 56352, y: 48288 })),
            Some((527, sim::Pos { x: 58848, y: 44832 })),
            Some((528, sim::Pos { x: 62304, y: 47712 })),
            Some((529, sim::Pos { x: 59232, y: 50784 })),
            Some((531, sim::Pos { x: 57888, y: 43104 })),
            Some((520, sim::Pos { x: 61152, y: 49824 })),
            Some((525, sim::Pos { x: 61344, y: 48672 })),
            Some((531, sim::Pos { x: 60576, y: 43104 })),
            Some((531, sim::Pos { x: 60576, y: 52320 })),
            Some((531, sim::Pos { x: 56928, y: 43488 })),
            Some((531, sim::Pos { x: 55008, y: 45408 })),
            Some((531, sim::Pos { x: 61536, y: 51936 })),
            Some((531, sim::Pos { x: 55008, y: 50784 })),
            Some((534, sim::Pos { x: 61728, y: 45792 })),
            Some((534, sim::Pos { x: 60192, y: 50784 })),
            Some((534, sim::Pos { x: 59808, y: 44448 })),
            Some((414, sim::Pos { x: 63456, y: 50784 })),
            Some((414, sim::Pos { x: 55776, y: 51744 })),
            Some((414, sim::Pos { x: 55008, y: 44448 })),
            Some((414, sim::Pos { x: 62496, y: 51936 })),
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
                    scout_to: sim::Pos { x: 28920, y: 9624 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 24480, y: 9312 },
                },
                square: [
                    sim::Pos { x: 28920, y: 12024 },
                    sim::Pos { x: 26520, y: 12024 },
                    sim::Pos { x: 26520, y: 9624 },
                    sim::Pos { x: 28920, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 28704, y: 12576 })),
            Some((415, sim::Pos { x: 21408, y: 6816 })),
            Some((416, sim::Pos { x: 24096, y: 13920 })),
            Some((417, sim::Pos { x: 25056, y: 8352 })),
            Some((418, sim::Pos { x: 24480, y: 10656 })),
            Some((419, sim::Pos { x: 23520, y: 10464 })),
            Some((420, sim::Pos { x: 26784, y: 9888 })),
            Some((421, sim::Pos { x: 22752, y: 7392 })),
            Some((423, sim::Pos { x: 24096, y: 8352 })),
            Some((423, sim::Pos { x: 23520, y: 9312 })),
            Some((424, sim::Pos { x: 24864, y: 7392 })),
            Some((425, sim::Pos { x: 26784, y: 10848 })),
            Some((426, sim::Pos { x: 27552, y: 8928 })),
            Some((437, sim::Pos { x: 25440, y: 11616 })),
            Some((437, sim::Pos { x: 27744, y: 9888 })),
            Some((437, sim::Pos { x: 23904, y: 7392 })),
            Some((437, sim::Pos { x: 23136, y: 8352 })),
            Some((438, sim::Pos { x: 24480, y: 11616 })),
            Some((525, sim::Pos { x: 26016, y: 7776 })),
            Some((526, sim::Pos { x: 27744, y: 10848 })),
            Some((527, sim::Pos { x: 27744, y: 7968 })),
            Some((528, sim::Pos { x: 26400, y: 12000 })),
            Some((526, sim::Pos { x: 22560, y: 9312 })),
            Some((447, sim::Pos { x: 24864, y: 6432 })),
            Some((520, sim::Pos { x: 22560, y: 10272 })),
            Some((525, sim::Pos { x: 23520, y: 11424 })),
            Some((527, sim::Pos { x: 28512, y: 8928 })),
            Some((527, sim::Pos { x: 25440, y: 12576 })),
            Some((531, sim::Pos { x: 27936, y: 13536 })),
            Some((531, sim::Pos { x: 28896, y: 13536 })),
            Some((534, sim::Pos { x: 27360, y: 11808 })),
            Some((534, sim::Pos { x: 23904, y: 6432 })),
            Some((534, sim::Pos { x: 28704, y: 9888 })),
            Some((534, sim::Pos { x: 28704, y: 7968 })),
            Some((534, sim::Pos { x: 28128, y: 7008 })),
            Some((417, sim::Pos { x: 22176, y: 8352 })),
            Some((417, sim::Pos { x: 24480, y: 12576 })),
            Some((417, sim::Pos { x: 25824, y: 5856 })),
            Some((418, sim::Pos { x: 26400, y: 12960 })),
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
            Some((527, sim::Pos { x: 58848, y: 24864 })),
            Some((520, sim::Pos { x: 62688, y: 24864 })),
            Some((525, sim::Pos { x: 58272, y: 26976 })),
            Some((526, sim::Pos { x: 60768, y: 30048 })),
            Some((527, sim::Pos { x: 59808, y: 24096 })),
            Some((531, sim::Pos { x: 56544, y: 24672 })),
            Some((531, sim::Pos { x: 56544, y: 23712 })),
            Some((531, sim::Pos { x: 57120, y: 22752 })),
            Some((531, sim::Pos { x: 56160, y: 22752 })),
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
    Some((1181, 0xc279c198eff1b787)), // row 2056
    Some((1153, 0x57c0d2a89861a42b)), // row 2057
    Some((1128, 0x7a877e808c9cbd39)), // row 2058
    Some((1138, 0xec329e9204a30820)), // row 2059
    Some((424, 0x83f7a9735f5d6512)),  // row 2060
    Some((530, 0x3bf7bd620d9f21b3)),  // row 2061
    Some((1380, 0xf2c0c75943d90a6a)), // row 2062
    Some((1256, 0x8ab6f19c027a3a25)), // row 2063
];

/// **The forty-third's pins**, row for row with [`FORTY_THIRD_ROWS`], none
/// taken. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_THIRD_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    None, // row 2056
    None, // row 2057
    None, // row 2058
    None, // row 2059
    None, // row 2060
    None, // row 2061
    None, // row 2062
    None, // row 2063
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
    use crate::diff::held_gates::Gate;
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_ninth::tests::IDLE;
    use crate::diff::held_thirty_seventh::tests::eight_at_a_time;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::Choices;
    use crate::recgame::{Order, RecGame};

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
        building_orders_with(
            &FORTY_THIRD_HUMANS[k],
            FORTY_THIRD_ROUND_LAST,
            Toggle::Pair,
        )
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
        let named =
            |k: &usize| only.is_empty() || only.contains(&FORTY_THIRD_ROWS[*k].to_string());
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
    /// the named settings and the teams moved; its slots are the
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
    /// never opens would say nothing of its term.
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
            play(&loaded, &rec, last, |f, s| gate.see(f, s));
            Some(gate.open)
        };
        let mut wrong = Vec::new();
        for (k, open) in eight_at_a_time(&rows, opens).into_iter().enumerate() {
            let Some(open) = open else { continue };
            let row = FORTY_THIRD_ROWS[k];
            for (f, what) in &open {
                println!("OPEN {k} {f}: {what}");
            }
            let at: Vec<i32> = open.iter().map(|o| o.0).collect();
            println!("GATES {k} &{at:?}, // row {row}");
            if at.is_empty() || at != FORTY_THIRD_GATES[k] {
                wrong.push(format!("row {row}: its gate opens on {at:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every order of a term is one a person can send**: a `garrison` in
    /// another's building only while its owner is an ally; a Disband only at a
    /// city with no member (`GroupOut::validate_disband@0070a4a0`), the one seat
    /// of a `queue_up` of it; an Entrench with no target; and the computers off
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
            let mut n = [0; 4];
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
                        [Command::Group { objects, .. }, Command::QueueUp { unit, .. }]
                            if *unit == sim::cities::queue_disband::DISBAND =>
                        {
                            n[2] += 1;
                            let [o] = objects[..] else {
                                panic!("row {row}, {f}: a Disband of {objects:?}");
                            };
                            let b = s.building_by_o(0, o).expect("the city's building");
                            let mut all = s.cities.cities.iter();
                            let c = all.find(|c| c.alive && c.building == b).expect("a city");
                            let live = c.members.iter().filter(|&&m| s.buildings[m].alive);
                            assert_eq!(live.count(), 0, "row {row}, {f}: a member stands");
                        }
                        [_, Command::Spell { spell, ox, whom, .. }]
                            if *spell == sim::orders::spell::ENTRENCH =>
                        {
                            n[3] += 1;
                            assert_eq!((*ox, *whom), (-1, -1), "row {row}, {f}: a target");
                        }
                        _ => {}
                    }
                }
            });
            Some(n)
        };
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some(n) = n else { continue };
            println!("SENT {k} {n:?}: toggles, garrisons, Disbands, Entrenches");
            let own = match FORTY_THIRD_BESIDE[k] {
                Term::Leads { .. } => 0,
                Term::Lodged { .. } => 1,
                Term::Razed => 2,
                Term::Entrenched => 3,
            };
            for (t, &n) in n.iter().enumerate() {
                let row = FORTY_THIRD_ROWS[k];
                assert_eq!(n > 0, t == own, "row {row}: its term's orders alone: {t}, {n}");
            }
        }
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
