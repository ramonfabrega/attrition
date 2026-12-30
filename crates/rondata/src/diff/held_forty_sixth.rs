//! **Parity held out, forty-sixth: a Recall at a number taken again, a move's
//! `disembark` byte, a `come_out` ashore and the Spanish map bit, on eight
//! declared lobbies** (item 5726; `docs/RECGAME.md` §289).
//!
//! No line is an earlier game's; the settings are each an earlier declared
//! battery's, and two lobbies seat a Spanish computer. What is new is in the
//! packages: the fortieth's rule ([`held_orders`](super::held_orders)) with one of
//! [`Term`](super::held_gates::Term)'s last four beside it, two rows a term.
//!
//! **Each rule was run in the original first** (DECISIONS 220 §2), and a row
//! stands here because its walk opened the term's gate ([`FORTY_SIXTH_GATES`]),
//! a state the file meets and no act of ours' (217 §2). Every term's watcher is
//! shown every file ([`FORTY_SIXTH_OTHERS`]). What each is expected to part on
//! is §289.4's.
//!
//! **Declared with its mint** (DECISIONS 197 §4), and taken by the driver.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::LobbyPage;
use super::held_forty_fifth::NEXT_ROW0;
use super::held_gates::Term;
use super::held_orders::Beside;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two ([`FORTY_SIXTH_BESIDE`]).
pub(crate) const FORTY_SIXTH_PAGES: [LobbyPage; 8] = [
    // Old World.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 6),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 3, 3],
        breaks: None,
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
    // Sea Power.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 20),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 6),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
    // Amazon Rainforest.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
    // East Meets West.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 19),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 2, 2, 1, 0, 3, 3],
        breaks: None,
    },
    // Nile Delta.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 21),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
    // Southwest Mesa.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 6),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
    // Nile Delta.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 21),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
];

/// **Each lobby's `(int)seed`**, the batteries' own.
pub(crate) const FORTY_SIXTH_SEEDS: [u32; 8] = [12345; 8];

/// **The nation moved off the sweep page**, `(seat, tribe)`: 9 is the Spanish.
/// [`LobbyPage`] names none, since no earlier battery moved one.
pub(crate) const FORTY_SIXTH_NATIONS: [Option<(usize, u8)>; 8] = [
    None,
    None,
    None,
    None,
    None,
    None,
    Some((1, 9)),
    Some((1, 9)),
];

/// **What each lobby's human sends beside the fortieth's orders**, the term.
pub(super) const FORTY_SIXTH_BESIDE: [Term; 8] = [
    Term::Rehomed,
    Term::Rehomed,
    Term::Landed,
    Term::Landed,
    Term::Out { citizen: false },
    Term::Out { citizen: true },
    Term::Mapped {
        at: 6_202,
        line: "CHEAT science 3 1",
    },
    Term::Mapped {
        at: 6_202,
        line: "CHEAT science 3 1",
    },
];

/// **A lobby's row is `HOME_ROW0 + k`**, `k` its place in
/// [`FORTY_SIXTH_PAGES`]: the eight after the forty-fifth's block at
/// [`NEXT_ROW0`]. The row names a game's file (`item5726-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const HOME_ROW0: usize = NEXT_ROW0 + 8;

/// **The forty-sixth's rows**: [`HOME_ROW0`] plus each lobby's place.
pub(crate) const FORTY_SIXTH_ROWS: [usize; 8] = [2080, 2081, 2082, 2083, 2084, 2085, 2086, 2087];

/// The forty-sixth battery's label.
pub(crate) const FORTY_SIXTH_LABEL: &str = "Parity held out, forty-sixth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTY_SIXTH_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_SIXTH_SIDES: [(&str, i32); 8] = [
    ("ppapppp", 0),
    ("pppappp", 2),
    ("pppappp", 3),
    ("pppappp", 0),
    ("ppppapp", 3),
    ("pppappp", 3),
    ("pppappp", 0),
    ("pppappp", 3),
];

/// The forty-sixth's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_SIXTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_SIXTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTY_SIXTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2080
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2081
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2082
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2083
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2084
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2085
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2086
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2087
];

/// **Each defeat of [`FORTY_SIXTH_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_SIXTH_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2080
    &[],
    // row 2081
    &[],
    // row 2082
    &[],
    // row 2083
    &[],
    // row 2084
    &[],
    // row 2085
    &[],
    // row 2086
    &[],
    // row 2087
    &[],
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_SIXTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_SIXTH_ARMS: [Arms; 8] = [
    // row 2080
    &[
        ("patrol", &[("a patrol given", 28), ("nobody ordered", 6)]),
        (
            "form",
            &[("formed, the patrol kept", 28), ("nobody ordered", 6)],
        ),
        (
            "halt",
            &[
                ("every order dropped", 23),
                ("an order kept", 5),
                ("nobody ordered", 6),
            ],
        ),
        (
            "attack_ground",
            &[("the ground arm", 13), ("nobody ordered", 11)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 13), ("no city", 2)]),
        ("trade", &[("a route given", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 25), ("a plane sent", 2)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 21)]),
        ("demand_tribute", &[("offered", 10)]),
        (
            "clear_tributes",
            &[("the record cleared", 8), ("the offers cleared", 2)],
        ),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 3)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 2), ("refused", 7)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 13)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 2), ("no plane ready", 2)]),
        ("stop_spell", &[("a cast stopped", 38)]),
    ],
    // row 2081
    &[
        ("patrol", &[("a patrol given", 32), ("the air arm", 3)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 27),
                ("formed", 5),
                ("not formed", 3),
            ],
        ),
        ("halt", &[("every order dropped", 31), ("an order kept", 4)]),
        (
            "attack_ground",
            &[("the ground arm", 22), ("nobody ordered", 14)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 8), ("no city", 1)]),
        ("trade", &[("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 27), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 28)]),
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
        ("scramble", &[("a plane sent", 2), ("no plane ready", 7)]),
        (
            "stop_spell",
            &[("a cast stopped", 26), ("no cast stopped", 12)],
        ),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 19)],
        ),
    ],
    // row 2082
    &[
        ("patrol", &[("a patrol given", 22), ("the air arm", 12)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 20),
                ("formed", 5),
                ("not formed", 9),
            ],
        ),
        (
            "halt",
            &[("every order dropped", 33), ("no order to drop", 1)],
        ),
        (
            "attack_ground",
            &[("the ground arm", 21), ("nobody ordered", 2)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("a plane sent", 2), ("no plane ready", 13)],
        ),
        ("flight", &[("no plane ready", 15)]),
        ("treaty", &[("asked", 23)]),
        ("tribute", &[("offered", 7)]),
        ("accept", &[("committed", 17)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 4)]),
        (
            "reject",
            &[("withdrawn, code 0", 6), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 2), ("refused", 7)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 1), ("an ally's army sent", 16)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 4)]),
        (
            "stop_spell",
            &[("a cast stopped", 23), ("no cast stopped", 15)],
        ),
    ],
    // row 2083
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 33), ("formed", 2)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 8)],
        ),
        ("flight", &[("no plane ready", 24), ("a plane sent", 8)]),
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
        ("scramble", &[("a plane sent", 10)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 19),
                ("the siege walks up, the rest guards", 2),
            ],
        ),
    ],
    // row 2084
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 33), ("an order kept", 2)]),
        (
            "attack_ground",
            &[("the ground arm", 30), ("nobody ordered", 5)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4), ("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 29), ("a plane sent", 3)],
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
        ("scramble", &[("a plane sent", 3), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 21), ("no cast stopped", 17)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 17),
                ("the whole group attacks", 2),
            ],
        ),
    ],
    // row 2085
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 5)]),
        (
            "launch_patrol",
            &[("no plane ready", 29), ("a plane sent", 3)],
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
        ("ping", &[("nobody sent", 2), ("an ally's army sent", 34)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3)]),
        (
            "stop_spell",
            &[("a cast stopped", 23), ("no cast stopped", 15)],
        ),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 27)],
        ),
    ],
    // row 2086
    &[
        ("patrol", &[("a patrol given", 34)]),
        ("form", &[("formed, the patrol kept", 34)]),
        ("halt", &[("every order dropped", 34)]),
        ("attack_ground", &[("the ground arm", 23)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 15), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 20)]),
        ("treaty", &[("asked", 23)]),
        ("tribute", &[("offered", 7)]),
        ("accept", &[("committed", 17)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 4)]),
        (
            "reject",
            &[
                ("withdrawn, code 0", 6),
                ("refused, code 2", 6),
                ("refused, code 2, no proposal", 3),
            ],
        ),
        ("declare", &[("war", 1), ("refused", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 18)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 7), ("no plane ready", 1)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 18)],
        ),
    ],
    // row 2087
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 28), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 31)]),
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
        ("ping", &[("nobody sent", 1), ("an ally's army sent", 35)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 31)],
        ),
    ],
];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: each `recall` at a
/// taken number with a plane of the dead holder's out; each `move_to` whose
/// `disembark` is 1; each `come_out` at a unit already out; and the typed line's.
/// As declared, but for the rows whose walks items 5743 and 5744 made the
/// original's (2080, 2081, 2082, 2084 and 2085): a file's later packages were
/// chosen on ours' walk of the mint, and name planes, units and buildings that are
/// dead or aboard on the true one. No gate reads whether ours has the rule, so a
/// landing that builds one leaves the first open.
#[cfg(test)]
const FORTY_SIXTH_GATES: [&[i32]; 8] = [
    &[5879, 8345, 18479], // row 2080
    &[6039],              // row 2081
    &[
        3064, 3664, 4264, 4864, 5464, 6064, 6664, 7264, 7864, 8464, 9064, 9664, 10264, 10864,
        11153, 11464, 12064, 12664, 13264, 13864, 14464, 15064, 15664, 16264, 16864, 18664, 19264,
        19864, 20464, 21064, 21495, 21664,
    ], // row 2082
    &[
        2464, 3064, 3664, 4264, 4864, 5464, 6064, 6664, 7264, 7864, 8464, 9064, 9664, 10264, 10864,
        11464, 12064, 12664, 13264, 13864, 14464, 15064, 15664, 16264, 16864, 17464, 18064, 18664,
        19264, 19864, 20464, 21064, 21664, 22264, 22864,
    ], // row 2083
    &[
        2464, 3064, 3664, 4264, 4864, 5464, 6064, 6664, 7264, 7864, 8464, 9064, 9664, 10264, 10864,
        11464, 12064,
    ], // row 2084
    &[
        2464, 3064, 3664, 4264, 4864, 5464, 6064, 6664, 7264, 7864, 8464, 9064, 9664, 10264, 10864,
        11464, 12064, 12664, 13264, 13864, 14464,
    ], // row 2085
    &[6802],              // row 2086
    &[6202],              // row 2087
];

/// **The frames another term's rule opens on**, by
/// [`Gate`](super::held_gates::Gate)'s `beside`, every watcher shown every file.
#[cfg(test)]
const FORTY_SIXTH_OTHERS: [&[(i32, super::held_gates::Rule)]; 8] = {
    use super::held_gates::Rule::Homed;
    [
        &[(5879, Homed), (8345, Homed), (18479, Homed)], // row 2080
        &[(6039, Homed), (6039, Homed)],                 // row 2081
        &[],                                             // row 2082
        &[],                                             // row 2083
        &[],                                             // row 2084
        &[],                                             // row 2085
        &[],                                             // row 2086
        &[],                                             // row 2087
    ]
};

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_SIXTH_MLRS: [&[i32]; 8] = [
    &[], // row 2080
    &[], // row 2081
    &[], // row 2082
    &[], // row 2083
    &[], // row 2084
    &[], // row 2085
    &[], // row 2086
    &[], // row 2087
];

/// The packages our stream does not act on, by kind, a row.
#[cfg(test)]
const FORTY_SIXTH_SKIPS: [&[(&str, usize)]; 8] = [
    // row 2080
    &[
        ("patrol", 6),
        ("form", 6),
        ("halt", 6),
        ("attack_ground", 11),
        ("recall", 2),
        ("launch_patrol", 6),
        ("flight", 5),
        ("scramble", 1),
    ],
    // row 2081
    &[
        ("attack_ground", 1),
        ("recall", 1),
        ("launch_patrol", 1),
        ("flight", 1),
        ("stop_spell", 1),
    ],
    // row 2082
    &[("stop_spell", 2)],
    // row 2083
    &[],
    // row 2084
    &[],
    // row 2085
    &[("stop_spell", 13)],
    // row 2086
    &[],
    // row 2087
    &[],
];

/// **The forty-sixth's rows, as declared** (item 5726, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=46`.
pub(crate) const HELD_OUT_FORTY_SIXTH: [HeldOut; 8] = [
    HeldOut {
        row: 2080,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 6; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xbd29d9bdcee2396e,
    },
    HeldOut {
        row: 2081,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0e38e38786755a94,
    },
    HeldOut {
        row: 2082,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 6; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x24cf1858ecd826f0,
    },
    HeldOut {
        row: 2083,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe0088ef78e07f09e,
    },
    HeldOut {
        row: 2084,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xa46c7799b0d4e510,
    },
    HeldOut {
        row: 2085,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xc0dd5c48446ae90f,
    },
    HeldOut {
        row: 2086,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 6; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Philip II",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x090dbb50c2a55857,
    },
    HeldOut {
        row: 2087,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 9; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; King Philip II",
            "flags 1; tribe 20; who 2; team 2; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 3; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x060a9aaa0ecf0757,
    },
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_SIXTH_HUMANS: &[Builds] = &[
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
            crew: &[1, 2, 4, 5],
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 44088, y: 19608 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 46752, y: 20064 },
                },
                square: [
                    sim::Pos { x: 44088, y: 22008 },
                    sim::Pos { x: 46488, y: 22008 },
                    sim::Pos { x: 46488, y: 19608 },
                    sim::Pos { x: 44088, y: 19608 },
                ],
            },
            crew: &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 16032 })),
            Some((415, sim::Pos { x: 46368, y: 15456 })),
            Some((416, sim::Pos { x: 49056, y: 15456 })),
            Some((417, sim::Pos { x: 48864, y: 20064 })),
            Some((418, sim::Pos { x: 46752, y: 19104 })),
            Some((419, sim::Pos { x: 46176, y: 21216 })),
            Some((420, sim::Pos { x: 49056, y: 19104 })),
            Some((421, sim::Pos { x: 47328, y: 23520 })),
            Some((423, sim::Pos { x: 49056, y: 21024 })),
            Some((423, sim::Pos { x: 47328, y: 21984 })),
            Some((424, sim::Pos { x: 47136, y: 18144 })),
            Some((425, sim::Pos { x: 49824, y: 20064 })),
            Some((426, sim::Pos { x: 48096, y: 17952 })),
            Some((437, sim::Pos { x: 45792, y: 18720 })),
            Some((437, sim::Pos { x: 49056, y: 21984 })),
            Some((437, sim::Pos { x: 50016, y: 19104 })),
            Some((437, sim::Pos { x: 50016, y: 21024 })),
            Some((438, sim::Pos { x: 46368, y: 22176 })),
            Some((525, sim::Pos { x: 49056, y: 18144 })),
            Some((526, sim::Pos { x: 50784, y: 20064 })),
            Some((527, sim::Pos { x: 50016, y: 21984 })),
            Some((531, sim::Pos { x: 46368, y: 24672 })),
            Some((531, sim::Pos { x: 50016, y: 15840 })),
            Some((527, sim::Pos { x: 48096, y: 16992 })),
            Some((520, sim::Pos { x: 45792, y: 17760 })),
            Some((525, sim::Pos { x: 48288, y: 22944 })),
            Some((527, sim::Pos { x: 50976, y: 19104 })),
            Some((527, sim::Pos { x: 50976, y: 21024 })),
            Some((532, sim::Pos { x: 50976, y: 21984 })),
            Some((534, sim::Pos { x: 47712, y: 15840 })),
            Some((534, sim::Pos { x: 47520, y: 24672 })),
            Some((417, sim::Pos { x: 50400, y: 18144 })),
            Some((417, sim::Pos { x: 45408, y: 22560 })),
            Some((418, sim::Pos { x: 49056, y: 17184 })),
            Some((418, sim::Pos { x: 47136, y: 16800 })),
            Some((418, sim::Pos { x: 44832, y: 18336 })),
            Some((418, sim::Pos { x: 46176, y: 16800 })),
            Some((418, sim::Pos { x: 50016, y: 17184 })),
            Some((418, sim::Pos { x: 44832, y: 17376 })),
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
                    scout_to: sim::Pos { x: 54840, y: 56472 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 55200, y: 56160 },
                },
                square: [
                    sim::Pos { x: 54840, y: 54072 },
                    sim::Pos { x: 57240, y: 54072 },
                    sim::Pos { x: 57240, y: 56472 },
                    sim::Pos { x: 54840, y: 56472 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 59232, y: 52704 })),
            Some((415, sim::Pos { x: 60192, y: 58656 })),
            Some((416, sim::Pos { x: 53664, y: 60192 })),
            Some((417, sim::Pos { x: 56544, y: 57312 })),
            Some((418, sim::Pos { x: 57504, y: 56544 })),
            Some((419, sim::Pos { x: 54624, y: 55008 })),
            Some((420, sim::Pos { x: 54240, y: 56160 })),
            Some((421, sim::Pos { x: 53472, y: 51936 })),
            Some((423, sim::Pos { x: 56160, y: 58272 })),
            Some((423, sim::Pos { x: 58272, y: 55584 })),
            Some((424, sim::Pos { x: 57120, y: 54048 })),
            Some((425, sim::Pos { x: 54048, y: 57120 })),
            Some((426, sim::Pos { x: 57120, y: 58272 })),
            Some((434, sim::Pos { x: 60768, y: 51552 })),
            Some((437, sim::Pos { x: 58464, y: 56544 })),
            Some((437, sim::Pos { x: 55008, y: 54048 })),
            Some((437, sim::Pos { x: 58272, y: 54624 })),
            Some((438, sim::Pos { x: 55200, y: 59040 })),
            Some((525, sim::Pos { x: 56160, y: 55392 })),
            Some((526, sim::Pos { x: 56160, y: 53088 })),
            Some((527, sim::Pos { x: 56160, y: 59232 })),
            Some((531, sim::Pos { x: 58656, y: 53664 })),
            Some((531, sim::Pos { x: 57312, y: 52704 })),
            Some((527, sim::Pos { x: 59232, y: 55584 })),
            Some((520, sim::Pos { x: 55200, y: 53088 })),
            Some((525, sim::Pos { x: 58080, y: 57504 })),
            Some((531, sim::Pos { x: 56160, y: 52128 })),
            Some((531, sim::Pos { x: 56160, y: 60192 })),
            Some((531, sim::Pos { x: 58272, y: 52704 })),
            Some((531, sim::Pos { x: 60192, y: 57120 })),
            Some((531, sim::Pos { x: 55200, y: 60192 })),
            Some((531, sim::Pos { x: 57120, y: 51744 })),
            Some((534, sim::Pos { x: 51936, y: 58272 })),
            Some((534, sim::Pos { x: 58080, y: 51744 })),
            Some((534, sim::Pos { x: 51936, y: 59232 })),
            Some((414, sim::Pos { x: 57120, y: 60000 })),
            Some((414, sim::Pos { x: 55200, y: 52128 })),
            Some((414, sim::Pos { x: 59040, y: 51744 })),
            Some((414, sim::Pos { x: 60192, y: 52704 })),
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
                    scout_to: sim::Pos { x: 26616, y: 59544 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 23712, y: 59040 },
                },
                square: [
                    sim::Pos { x: 26616, y: 57144 },
                    sim::Pos { x: 24216, y: 57144 },
                    sim::Pos { x: 24216, y: 59544 },
                    sim::Pos { x: 26616, y: 59544 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 26400, y: 56736 })),
            Some((415, sim::Pos { x: 19872, y: 63264 })),
            Some((416, sim::Pos { x: 26400, y: 63264 })),
            Some((417, sim::Pos { x: 24288, y: 60000 })),
            Some((418, sim::Pos { x: 22368, y: 59232 })),
            Some((419, sim::Pos { x: 21408, y: 60000 })),
            Some((420, sim::Pos { x: 21984, y: 60960 })),
            Some((421, sim::Pos { x: 20448, y: 61920 })),
            Some((423, sim::Pos { x: 24288, y: 60960 })),
            Some((423, sim::Pos { x: 24672, y: 59040 })),
            Some((424, sim::Pos { x: 23136, y: 58080 })),
            Some((425, sim::Pos { x: 21984, y: 58272 })),
            Some((426, sim::Pos { x: 25248, y: 60000 })),
            Some((437, sim::Pos { x: 24096, y: 58080 })),
            Some((437, sim::Pos { x: 21984, y: 61920 })),
            Some((437, sim::Pos { x: 21024, y: 60960 })),
            Some((437, sim::Pos { x: 25248, y: 60960 })),
            Some((438, sim::Pos { x: 25632, y: 59040 })),
            Some((525, sim::Pos { x: 24288, y: 61920 })),
            Some((526, sim::Pos { x: 25056, y: 58080 })),
            Some((527, sim::Pos { x: 22176, y: 57312 })),
            Some((528, sim::Pos { x: 23136, y: 57120 })),
            Some((529, sim::Pos { x: 26208, y: 60000 })),
            Some((527, sim::Pos { x: 24096, y: 57120 })),
            Some((520, sim::Pos { x: 25248, y: 61920 })),
            Some((525, sim::Pos { x: 22944, y: 62688 })),
            Some((531, sim::Pos { x: 21792, y: 55392 })),
            Some((531, sim::Pos { x: 27744, y: 61344 })),
            Some((531, sim::Pos { x: 21792, y: 64608 })),
            Some((531, sim::Pos { x: 20832, y: 55776 })),
            Some((531, sim::Pos { x: 27360, y: 57696 })),
            Some((531, sim::Pos { x: 27360, y: 62304 })),
            Some((534, sim::Pos { x: 26208, y: 60960 })),
            Some((534, sim::Pos { x: 21600, y: 62880 })),
            Some((534, sim::Pos { x: 25056, y: 57120 })),
            Some((414, sim::Pos { x: 24480, y: 64608 })),
            Some((414, sim::Pos { x: 20832, y: 64224 })),
            Some((414, sim::Pos { x: 25440, y: 64224 })),
            Some((414, sim::Pos { x: 18528, y: 61536 })),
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
                    builder: 12,
                    farm_at: sim::Pos { x: 44256, y: 22368 },
                },
                square: [
                    sim::Pos { x: 42552, y: 25848 },
                    sim::Pos { x: 44952, y: 25848 },
                    sim::Pos { x: 44952, y: 23448 },
                    sim::Pos { x: 42552, y: 23448 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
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
                    scout_to: sim::Pos { x: 14328, y: 47256 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 12000, y: 45216 },
                },
                square: [
                    sim::Pos { x: 14328, y: 44856 },
                    sim::Pos { x: 11928, y: 44856 },
                    sim::Pos { x: 11928, y: 47256 },
                    sim::Pos { x: 14328, y: 47256 },
                ],
            },
            crew: &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 15648, y: 43680 })),
            Some((415, sim::Pos { x: 15648, y: 48672 })),
            Some((416, sim::Pos { x: 14112, y: 50208 })),
            Some((417, sim::Pos { x: 10656, y: 46752 })),
            Some((418, sim::Pos { x: 12192, y: 47136 })),
            Some((419, sim::Pos { x: 10656, y: 44640 })),
            Some((420, sim::Pos { x: 11232, y: 47712 })),
            Some((421, sim::Pos { x: 8160, y: 48864 })),
            Some((423, sim::Pos { x: 11616, y: 44256 })),
            Some((423, sim::Pos { x: 9696, y: 46752 })),
            Some((424, sim::Pos { x: 12192, y: 48096 })),
            Some((425, sim::Pos { x: 10272, y: 47712 })),
            Some((426, sim::Pos { x: 13728, y: 45792 })),
            Some((437, sim::Pos { x: 13920, y: 46752 })),
            Some((437, sim::Pos { x: 11232, y: 48672 })),
            Some((437, sim::Pos { x: 9312, y: 47712 })),
            Some((437, sim::Pos { x: 10272, y: 48672 })),
            Some((438, sim::Pos { x: 11616, y: 43296 })),
            Some((525, sim::Pos { x: 12960, y: 44832 })),
            Some((526, sim::Pos { x: 8736, y: 46752 })),
            Some((527, sim::Pos { x: 12192, y: 49056 })),
            Some((531, sim::Pos { x: 9312, y: 48864 })),
            Some((531, sim::Pos { x: 12768, y: 42720 })),
            Some((531, sim::Pos { x: 10464, y: 49632 })),
            Some((531, sim::Pos { x: 15264, y: 46176 })),
            Some((525, sim::Pos { x: 13920, y: 44832 })),
            Some((527, sim::Pos { x: 13152, y: 48864 })),
            Some((531, sim::Pos { x: 8160, y: 47712 })),
            Some((531, sim::Pos { x: 11616, y: 50016 })),
            Some((531, sim::Pos { x: 12576, y: 50016 })),
            Some((531, sim::Pos { x: 15648, y: 45216 })),
            Some((531, sim::Pos { x: 15648, y: 47136 })),
            Some((534, sim::Pos { x: 7200, y: 47136 })),
            Some((534, sim::Pos { x: 13728, y: 41952 })),
            Some((534, sim::Pos { x: 14688, y: 41952 })),
            Some((414, sim::Pos { x: 11616, y: 42336 })),
            Some((414, sim::Pos { x: 15648, y: 42720 })),
            Some((414, sim::Pos { x: 15072, y: 50400 })),
            Some((414, sim::Pos { x: 16032, y: 50400 })),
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
                    scout_to: sim::Pos { x: 12792, y: 24984 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 10464, y: 22176 },
                },
                square: [
                    sim::Pos { x: 12792, y: 27384 },
                    sim::Pos { x: 10392, y: 27384 },
                    sim::Pos { x: 10392, y: 24984 },
                    sim::Pos { x: 12792, y: 24984 },
                ],
            },
            crew: &[1, 2, 4, 5],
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
                    scout_to: sim::Pos { x: 12792, y: 46488 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 12192, y: 45216 },
                },
                square: [
                    sim::Pos { x: 12792, y: 44088 },
                    sim::Pos { x: 10392, y: 44088 },
                    sim::Pos { x: 10392, y: 46488 },
                    sim::Pos { x: 12792, y: 46488 },
                ],
            },
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 15648, y: 43680 })),
            Some((415, sim::Pos { x: 15648, y: 48672 })),
            Some((416, sim::Pos { x: 14112, y: 50208 })),
            Some((417, sim::Pos { x: 10656, y: 46752 })),
            Some((418, sim::Pos { x: 12192, y: 47136 })),
            Some((419, sim::Pos { x: 10080, y: 45216 })),
            Some((420, sim::Pos { x: 11232, y: 47712 })),
            Some((421, sim::Pos { x: 8160, y: 48864 })),
            Some((423, sim::Pos { x: 11616, y: 44256 })),
            Some((423, sim::Pos { x: 9696, y: 46368 })),
            Some((424, sim::Pos { x: 12192, y: 48096 })),
            Some((425, sim::Pos { x: 10272, y: 47712 })),
            Some((426, sim::Pos { x: 13728, y: 45792 })),
            Some((437, sim::Pos { x: 13920, y: 46752 })),
            Some((437, sim::Pos { x: 11232, y: 48672 })),
            Some((437, sim::Pos { x: 9312, y: 47328 })),
            Some((437, sim::Pos { x: 10272, y: 48672 })),
            Some((438, sim::Pos { x: 11616, y: 43296 })),
            Some((525, sim::Pos { x: 13920, y: 44832 })),
            Some((526, sim::Pos { x: 12192, y: 49056 })),
            Some((527, sim::Pos { x: 12576, y: 43296 })),
            Some((531, sim::Pos { x: 9312, y: 48864 })),
            Some((531, sim::Pos { x: 8160, y: 47328 })),
            Some((531, sim::Pos { x: 10464, y: 49632 })),
            Some((531, sim::Pos { x: 15264, y: 46176 })),
            Some((525, sim::Pos { x: 13152, y: 48480 })),
            Some((531, sim::Pos { x: 11616, y: 50016 })),
            Some((531, sim::Pos { x: 12576, y: 50016 })),
            Some((531, sim::Pos { x: 15648, y: 45216 })),
            Some((531, sim::Pos { x: 15648, y: 47136 })),
            Some((531, sim::Pos { x: 7200, y: 47136 })),
            Some((531, sim::Pos { x: 13344, y: 41952 })),
            Some((534, sim::Pos { x: 14304, y: 41952 })),
            Some((534, sim::Pos { x: 15648, y: 42720 })),
            Some((534, sim::Pos { x: 15072, y: 50592 })),
            Some((414, sim::Pos { x: 11616, y: 42336 })),
            Some((414, sim::Pos { x: 16032, y: 50400 })),
            Some((417, sim::Pos { x: 13536, y: 43488 })),
            Some((418, sim::Pos { x: 10656, y: 43104 })),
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
];

/// **The wars of the forty-sixth**, row for row with [`FORTY_SIXTH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_SIXTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((746, 0x775d82c66f570410)), // row 2080
    Some((818, 0x7024af2bf79b7072)), // row 2081
    Some((726, 0x45819755d4fa0604)), // row 2082
    Some((803, 0x77486bbd08f617f1)), // row 2083
    Some((855, 0x66ddeeb9e7676fed)), // row 2084
    Some((864, 0x12a3558740e3b098)), // row 2085
    Some((716, 0x5ac60a180e7162d6)), // row 2086
    Some((831, 0xf98e36c1b8508fd8)), // row 2087
];

/// **The forty-sixth's pins**, row for row with [`FORTY_SIXTH_ROWS`]: none is
/// taken yet. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_SIXTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run3055: row 2080
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5880, 5901, 24001, 8359, 6003, 5898, 5880, 5880, 5959, 12343, 6182, 5880,
            ],
            first: &[
                ("units", (5880, Some(3672989261), 2626624052)),
                ("builds", (5890, Some(1219359375), 150926473)),
                ("ammo", (5880, Some(1), 3855620102)),
                ("deaths", (5941, Some(3152154115), 1)),
                ("groups", (5898, Some(3214317704), 3682441384)),
                ("guys", (5880, Some(1877580408), 3331948509)),
                ("leaders", (5880, Some(1324390346), 2113247302)),
                ("cities", (5956, Some(952015104), 969709825)),
                ("items", (6257, Some(3838526504), 3930801196)),
                ("goods", (6011, Some(2270213700), 1739634228)),
                ("world", (5880, Some(1169416924), 3449480354)),
            ],
            over: None,
        },
        // Item 5743: a plane's home is a number, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3056: row 2081
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                6040, 6050, 24001, 6041, 6086, 6059, 6040, 6040, 6058, 18543, 6173, 6040,
            ],
            first: &[
                ("units", (6040, Some(931314371), 3315016290)),
                ("builds", (6040, Some(1195120466), 2311853872)),
                ("ammo", (6040, Some(3711408472), 3080831782)),
                ("deaths", (6086, Some(888453448), 2009443371)),
                ("groups", (6059, Some(3123048761), 3041193989)),
                ("guys", (6040, Some(3217528815), 3951653396)),
                ("leaders", (6040, Some(1875661896), 4045296832)),
                ("cities", (6058, Some(2931198664), 2083163030)),
                ("items", (6463, Some(3073706131), 3070822545)),
                ("goods", (6173, Some(2027402057), 1470542761)),
                ("world", (6040, Some(478269062), 87543426)),
            ],
            over: None,
        },
        // Item 5743: a plane's home is a number, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3057: row 2082
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                10650, 12618, 24001, 15910, 14409, 12612, 12486, 12589, 12983, 24001, 13842, 12490,
            ],
            first: &[
                ("units", (3065, Some(2010862145), 843404033)),
                ("builds", (12618, Some(3204339391), 2281658045)),
                ("ammo", (12625, Some(775294209), 558631990)),
                ("deaths", (12673, Some(826698699), 129461153)),
                ("groups", (12612, Some(543868387), 629781128)),
                ("guys", (12486, Some(3513458449), 3464306534)),
                ("leaders", (12589, Some(398663346), 2733186739)),
                ("cities", (12973, Some(193893866), 1100977649)),
                ("goods", (12845, Some(4143757451), 4223056012)),
                ("world", (12490, Some(819960653), 2300418893)),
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
    // run3058: row 2083
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                22741, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[("units", (2465, Some(477227698), 2864704338))],
            over: None,
        },
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3059: row 2084
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                2465, 2603, 24001, 14971, 6449, 2501, 2465, 2549, 2821, 15060, 2624, 2465,
            ],
            first: &[
                ("units", (2465, Some(1991263138), 3605546102)),
                ("builds", (2547, Some(3872420478), 2394517658)),
                ("ammo", (4446, Some(1022496213), 1)),
                ("deaths", (3920, Some(2546482349), 892353626)),
                ("groups", (2501, Some(2529252834), 3123467797)),
                ("guys", (2465, Some(82948097), 3362828469)),
                ("leaders", (2539, Some(1310558296), 2398980183)),
                ("cities", (2658, Some(4106915452), 3777925114)),
                ("items", (2791, Some(2623481937), 2600413263)),
                ("goods", (2585, Some(1083433254), 1244913974)),
                ("world", (2465, Some(2842993728), 3897599061)),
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
    // run3060: row 2085
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                2465, 2783, 24001, 5402, 4549, 2775, 2465, 2663, 3049, 20213, 2913, 2465,
            ],
            first: &[
                ("units", (2465, Some(1576856466), 306638162)),
                ("builds", (2783, Some(2608685703), 2435210782)),
                ("ammo", (4413, Some(1), 455019673)),
                ("deaths", (4549, Some(1), 2374767140)),
                ("groups", (2775, Some(946252720), 3347622567)),
                ("guys", (2465, Some(1866234997), 1382251925)),
                ("leaders", (2663, Some(3100079933), 3701503807)),
                ("cities", (3049, Some(2988935269), 3815213189)),
                ("items", (2984, Some(529799833), 4212004409)),
                ("goods", (2913, Some(1523226937), 1468438839)),
                ("world", (2465, Some(3845616588), 1283814255)),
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
    // run3061: row 2086
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 6803, 24001, 24001, 24001, 24001,
            ],
            first: &[("leaders", (6803, Some(1910736847), 1672841151))],
            over: None,
        },
        // Item 5745: a technology lost takes the Spaniard's map bit; whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3072: row 2087 (run3062 the take `found` scored; item 5745)
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                18982, 18986, 24001, 20085, 19474, 19063, 18982, 11228, 19440, 23219, 20124, 18982,
            ],
            first: &[
                ("units", (18982, Some(2488618728), 1242511281)),
                ("builds", (18986, Some(496110692), 1235880552)),
                ("ammo", (19508, Some(1245555480), 1178643131)),
                ("deaths", (19185, Some(1705990743), 1734957656)),
                ("groups", (19063, Some(360977965), 986584622)),
                ("guys", (18982, Some(2064873431), 256473099)),
                ("leaders", (6203, Some(1684794189), 1402858301)),
                ("cities", (19171, Some(1263119606), 4038765782)),
                ("items", (23219, Some(943326331), 941884538)),
                ("goods", (20124, Some(1072673747), 2410656739)),
                ("world", (18982, Some(4236602342), 2773838822)),
            ],
            over: None,
        },
        // Item 5745 (`docs/RECGAME.md` §192): the same bit, back with the
        // next city on 13,958. Past it 18,982 was the original against
        // itself: run3072, a third take on run3062's own line, agrees with
        // run3071 on every frame they share and parts from run3062 on frame
        // 18,981 (units 2488618728 against 1242511281). Scored against
        // run3072, every line whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// The battery's line, off its pins.
pub(crate) const FORTY_SIXTH_LINE: (usize, usize) = super::held_out::line_of(&FORTY_SIXTH_SCORES);

/// **The forty-sixth battery**, a `Battery` from its declaration. Row `k` is
/// `run3055 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
pub(crate) const FORTY_SIXTH: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_SIXTH_LABEL,
    item: 5726,
    run: 3055,
    runs: &[3055, 3056, 3057, 3058, 3059, 3060, 3061, 3072],
    items: &[],
    table: &HELD_OUT_FORTY_SIXTH,
    scores: &FORTY_SIXTH_SCORES,
    scores_name: "FORTY_SIXTH_SCORES",
    line: FORTY_SIXTH_LINE,
    frames: FORTY_SIXTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_gates::{Gate, Rule, sent_on};
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_rows::{Field, Held, Kinds, Skips, packages};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_ninth::tests::IDLE;
    use crate::diff::held_thirty_seventh::tests::eight_at_a_time;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::{Choices, Event};
    use crate::recgame::{Order, RecGame};
    use crate::rules_section::lent_from_install;
    use crate::walk::reader::{Row, number};
    use sim::cities::build::Ident;

    /// The rule's 24 kinds in its order.
    fn kinds() -> Vec<&'static str> {
        KINDS.into_iter().chain(SIX).collect()
    }

    /// Lobby `k`'s additions: the eighteenth's size (Huge) and six nations,
    /// and its own teams.
    fn fours(k: usize) -> Fours {
        Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: FORTY_SIXTH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_SIXTH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        let mut c = page_with(d, 0, &sets, &fours(k))?;
        if let Some((seat, tribe)) = FORTY_SIXTH_NATIONS[k] {
            c.apply(&Event::Nation { seat, tribe }, &d.roster)?;
        }
        c.seed = FORTY_SIXTH_SEEDS[k];
        Ok(c)
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_SIXTH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_SIXTH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-sixth declaration** (item 5726, before any file): each row
    /// is [`HOME_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings, the teams and [`FORTY_SIXTH_NATIONS`] moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_SIXTH_EXTENTS`]' square with [`FORTY_SIXTH_SIDES`]; and the
    /// building human is [`FORTY_SIXTH_HUMANS`]'. `RON_HELD_OUT_PRINT=46`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_sixth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| HOME_ROW0 + k).collect();
        assert_eq!(rows, FORTY_SIXTH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_SIXTH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "46");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_SIXTH_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            want.seed = FORTY_SIXTH_SEEDS[k];
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            if let Some((seat, tribe)) = FORTY_SIXTH_NATIONS[k] {
                assert!(!want.seats[seat].human && usize::from(tribe) == sim::ids::tribe::SPANISH);
                want.seats[seat].tribe = tribe;
                // A computer takes its nation's first leader's name.
                want.seats[seat].name = c.seats[seat].name.clone();
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in FORTY_SIXTH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                *FORTY_SIXTH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_SIXTH_ROUND_LAST)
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
                (FORTY_SIXTH_EXTENTS[k], FORTY_SIXTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_SIXTH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_SIXTH[k];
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
                FORTY_SIXTH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_SIXTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_SIXTH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTY_SIXTH_HUMANS[k], FORTY_SIXTH_ROUND_LAST, Toggle::Pair)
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
            "item{}-row{:03}-{FORTY_SIXTH_FRAMES}.rcx",
            FORTY_SIXTH.item_of(k),
            FORTY_SIXTH_ROWS[k]
        )
    }

    /// **The forty-sixth's files are minted**: opt-in by
    /// `RON_FORTY_SIXTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// and `RON_FORTY_SIXTH_OUT=<dir>`. A draft is [`SWEEP_PLACE`]'s sweep file
    /// dealt the row's settings, teams and seed, its rules section built again
    /// in that lobby (`held_orders`' `a_draft_opens_its_gate`: `RON_GATE_DRAFT`,
    /// `RON_GATE_DEAL`, `RON_GATE_OUT`). **A draft that carries another lobby's
    /// rules is refused** (item 5722, `docs/RECGAME.md` §285). The start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_SIXTH_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_sixth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_SIXTH_DRAFTS"),
            std::env::var_os("RON_FORTY_SIXTH_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_SIXTH_DRAFTS and RON_FORTY_SIXTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let only = std::env::var("RON_FORTY_SIXTH_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_SIXTH_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_SIXTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let raw = crate::recgame::decompress(&draft.to_string_lossy()).expect("the draft");
            let mut rec = crate::recgame::parse(&raw, "the draft").expect("the draft");
            crate::rules_section::of_its_lobby(&inst, &loaded, &rec)
                .unwrap_or_else(|why| panic!("row {row}: the draft carries {why}"));
            assert_eq!(
                FORTY_SIXTH.header_parts(k, &raw, &mut |s| lent_from_install(&inst, &loaded, s)),
                Vec::<String>::new(),
                "row {row}: the draft's header is its page's"
            );
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_SIXTH_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_SIXTH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_SIXTH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_SIXTH_ROUND_LAST,
                FORTY_SIXTH_PAGES[k].breaks,
                Some(Beside::Opens(FORTY_SIXTH_BESIDE[k])),
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_SIXTH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_SIXTH_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?} first on {:?}",
                    e.kind, e.first, e.skipped, e.arms, e.firsts
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_SIXTH_FRAMES)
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
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_SIXTH, k) else {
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

    /// **The forty-sixth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings, the teams and [`FORTY_SIXTH_NATIONS`] moved; its seed and its slots are the
    /// declaration's; its header is held by `held_orders`'
    /// `a_held_file_s_unit_levels_are_its_lobby_s`, as every battery's is; its
    /// packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_SIXTH_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_sixth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTY_SIXTH.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            let declared = held.players.iter();
            let want: Vec<[i64; 6]> = declared.map(|p| KEYS.map(|key| field(p, key))).collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            assert_eq!(
                rec.seed, FORTY_SIXTH_SEEDS[k],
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
            if let Some((seat, tribe)) = FORTY_SIXTH_NATIONS[k] {
                seats[seat][1] = i64::from(tribe);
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
                FORTY_SIXTH_WARS[k],
                "row {row}: the war the mint walked"
            );
            let breaks = war.iter().flat_map(|o| &o.2);
            let breaks = breaks.filter(|c| matches!(c, Command::Declare { treaty: 1, .. }));
            assert_eq!(
                breaks.count(),
                0,
                "row {row}: an alliance ended by an order"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTY_SIXTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_SIXTH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)), and each leader that falls
    /// does as [`FORTY_SIXTH_FALLS`] says.
    #[test]
    fn the_forty_sixth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_SIXTH, k, FORTY_SIXTH_FRAMES)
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
            if got != FORTY_SIXTH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_SIXTH_ROWS[k], FORTY_SIXTH_PREDICTED[k]
                ));
            }
            println!("FALLS {k} &{:?},", e.fell);
            if e.fell != FORTY_SIXTH_FALLS[k] {
                wrong.push(format!(
                    "row {}: fell {:?}, not {:?}",
                    FORTY_SIXTH_ROWS[k], e.fell, FORTY_SIXTH_FALLS[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_SIXTH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one acts on two files or more, and
    /// the stream delivers each but [`FORTY_SIXTH_SKIPS`].
    #[test]
    fn the_forty_sixth_s_files_enter_each_kind_by_its_arm() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_SIXTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_SIXTH_FRAMES);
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
            let row = FORTY_SIXTH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            let mut skipped: Vec<(&str, usize)> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_SIXTH_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                if e.skipped > 0 {
                    skipped.push((kind, e.skipped));
                }
                println!("FIRSTS {k} {kind} {:?} {:?}", e.arms, e.firsts);
                let skips = FORTY_SIXTH_SKIPS[k].iter().find(|s| s.0 == kind);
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
            if have != FORTY_SIXTH_ARMS[k] {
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
    /// [`FORTY_SIXTH_GATES`], read off the file played back. A row whose gate
    /// never opens would say nothing of its term.
    #[test]
    fn the_forty_sixth_s_files_open_their_gates() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let opens = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_SIXTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_SIXTH_FRAMES);
            let mut gate = Gate::of(FORTY_SIXTH_BESIDE[k]);
            let sent = orders_in(&rec);
            play(&loaded, &rec, last, |f, s| {
                gate.see(f, s, sent_on(&sent, f))
            });
            Some((gate.open, gate.beside))
        };
        let mut wrong = Vec::new();
        for (k, open) in eight_at_a_time(&rows, opens).into_iter().enumerate() {
            let Some((open, beside)) = open else {
                continue;
            };
            let row = FORTY_SIXTH_ROWS[k];
            for (f, what) in &open {
                println!("OPEN {k} {f}: {what}");
            }
            for (f, whose, what) in &beside {
                println!("BESIDE {k} {f} {whose:?}: {what}");
            }
            let others: Vec<(i32, Rule)> = beside.iter().map(|b| (b.0, b.1)).collect();
            println!("OTHERS {k} &{others:?}, // row {row}");
            if others != FORTY_SIXTH_OTHERS[k] {
                wrong.push(format!(
                    "row {row}: another term's gate opens on {others:?}"
                ));
            }
            let at: Vec<i32> = open.iter().map(|o| o.0).collect();
            println!("GATES {k} &{at:?}, // row {row}");
            if at.is_empty() || at != FORTY_SIXTH_GATES[k] {
                wrong.push(format!("row {row}: its gate opens on {at:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every order of a term is one the original takes, and a term keeps to its
    /// row.** A Disband is at slot 0's one Airbase, finished and not refused
    /// (`Sim::disband_refused`), and a `recall` of the term's names one live
    /// building; a `move_to` with `disembark` 1 names units of slot 0's on the map
    /// alone; a `come_out` carries the `uid` of a live unit ashore, no plane and no
    /// rider; the line is typed once, at the Spanish computer's seat.
    ///
    /// Asked to the state the row first parted on, as found: the packages past it
    /// were chosen on ours' walk of the mint, which was not the original's, and the
    /// row whole on its take says what the original made of them (items 5743, 5744).
    #[test]
    fn the_forty_sixth_s_files_hold_only_what_the_original_takes() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let sent = |&k: &usize| {
            let row = FORTY_SIXTH_ROWS[k];
            let term = FORTY_SIXTH_BESIDE[k];
            let rec = file(k)?;
            let base = building_part(k);
            let mut orders = orders_in(&rec);
            orders.retain(|o| !base.contains(o));
            let last = Some(FORTY_SIXTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_SIXTH_FRAMES);
            let found = FORTY_SIXTH_SCORES[k].as_ref();
            let parted = found.and_then(|s| s.found.first.iter().map(|l| l.1.0).min());
            let last = parted.map_or(last, |p| last.min(p));
            let mut n = [0; 4];
            play(&loaded, &rec, last, |f, s| {
                for (_, _, cmds) in orders.iter().filter(|o| o.0 == f) {
                    let unit = |o: i16| {
                        let mut all = s.units.iter().enumerate();
                        all.find(|(_, u)| u.owner == 0 && u.alive() && u.index == o)
                            .map(|(k, _)| k)
                    };
                    match cmds.as_slice() {
                        [Command::Group { objects, .. }, Command::Disband { all: 0 }] => {
                            n[0] += 1;
                            let [o] = objects[..] else {
                                panic!("row {row}, {f}: a Disband of {objects:?}");
                            };
                            let b = s.building_by_o(0, o).expect("the building");
                            let airbase = |b: &sim::cities::building::Building| {
                                b.ty.is_some_and(|t| {
                                    s.tables.build_types[t].ident == Ident::Airbase
                                })
                            };
                            let own = s.buildings.iter().filter(|b| b.owner == 0 && b.alive);
                            assert!(airbase(&s.buildings[b]), "row {row}, {f}: no Airbase");
                            assert_eq!(own.filter(|b| airbase(b)).count(), 1, "row {row}, {f}");
                            assert!(s.buildings[b].active, "row {row}, {f}: a site");
                            assert!(!s.disband_refused(&[b]), "row {row}, {f}: refused");
                        }
                        [
                            Command::Group { objects, .. },
                            Command::MoveTo { disembark: 1, .. },
                        ] => {
                            n[1] += 1;
                            let out = |&o: &i16| unit(o).is_some_and(|k| s.units[k].on_map);
                            assert!(!objects.is_empty(), "row {row}, {f}: nobody");
                            assert!(objects.iter().all(out), "row {row}, {f}: {objects:?}");
                        }
                        [Command::ComeOut { who, o, uid }] => {
                            let (who, o, uid) = (*who, *o, *uid);
                            n[2] += 1;
                            assert_eq!(who, 0, "row {row}, {f}: another's");
                            let k = unit(o as i16).expect("a live unit");
                            let u = &s.units[k];
                            assert_eq!(u.uid as i16, uid, "row {row}, {f}: the uid");
                            let out = u.on_map && u.inside.is_none() && u.inside_unit.is_none();
                            let ashore = !s.world.is_ocean(u.pos.cell()) && !s.is_plane(k);
                            assert!(out && ashore, "row {row}, {f}: {o} is not ashore");
                        }
                        [Command::Chat { text, bits, .. }] if text.starts_with("CHEAT") => {
                            n[3] += 1;
                            let Term::Mapped { at, line } = term else {
                                panic!("row {row}, {f}: {text}");
                            };
                            assert_eq!((text.as_str(), *bits), (line, 1), "row {row}, {f}");
                            assert!(f >= at, "row {row}, {f}: ahead of {at}");
                        }
                        _ => {}
                    }
                }
            });
            Some(n)
        };
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some(n) = n else { continue };
            println!("SENT {k} {n:?}: Disbands, flagged moves, come_outs, lines");
            let own = match FORTY_SIXTH_BESIDE[k] {
                Term::Rehomed => 0,
                Term::Landed => 1,
                Term::Out { .. } => 2,
                Term::Mapped { .. } => 3,
                other => panic!("{other:?} is an earlier battery's"),
            };
            let row = FORTY_SIXTH_ROWS[k];
            for (t, &n) in n.iter().enumerate() {
                assert_eq!(
                    n > 0,
                    own == t,
                    "row {row}: its term's orders alone: {t}, {n}"
                );
            }
            assert!(own != 3 || n[3] == 1, "row {row}: the line once");
        }
    }

    /// The battery as its rows' readers take it; its games' one ask is
    /// [`Held::asks`].
    pub(crate) const HELD: Held = Held {
        battery: &FORTY_SIXTH,
        predicted: &FORTY_SIXTH_PREDICTED,
        falls: Some(&FORTY_SIXTH_FALLS),
        arms: &FORTY_SIXTH_ARMS,
        skips: Skips::Count(&FORTY_SIXTH_SKIPS),
        mlrs: &FORTY_SIXTH_MLRS,
        // The rule's 24: no row fills the purse.
        kinds: Kinds {
            all: kinds,
            least: 2,
            untaken: &[],
            breaks: None,
        },
        once: &[],
        also: &["airbase", "landed", "come_out"],
        gates: judge_gates,
        orders: judge_orders,
    };

    /// [`the_forty_sixth_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_forty_sixth_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// [`the_forty_sixth_s_files_enter_each_kind_by_its_arm`], off the walk's rows.
    #[test]
    fn the_forty_sixth_s_rows_enter_each_kind_by_its_arm() {
        HELD.enter_each_kind();
    }

    /// The handlers the original enters on the eight takes between them, each ahead
    /// of its take's parting.
    const FORTY_SIXTH_HANDLERS: usize = 50;

    /// **The handlers the original enters on the eight takes ahead of the state each
    /// row parts on** (`handlers::takes_enter`), a test of its own: an arm that is not
    /// the pinned ends the one above before it would be asked.
    #[test]
    fn the_forty_sixth_s_rows_enter_the_original_s_handlers() {
        HELD.enters(FORTY_SIXTH_HANDLERS);
    }

    fn judge_gates(k: usize, r: &Row) -> Vec<String> {
        let own = FORTY_SIXTH_BESIDE[k].rule();
        HELD.opens((k, r), own, FORTY_SIXTH_GATES[k], FORTY_SIXTH_OTHERS[k])
    }

    /// [`the_forty_sixth_s_files_open_their_gates`], off the walk's rows: the row
    /// holds every rule's openings, and the term says which are its own.
    #[test]
    fn the_forty_sixth_s_rows_open_their_gates() {
        HELD.judged(judge_gates);
    }

    /// The four shapes of a term's orders, by the rows' words.
    const SHAPES: [&str; 4] = ["airbase", "landed", "come_out", "typed"];

    /// Whether the original takes the package of a line of shape `word`, by what it
    /// found in ours.
    fn takes(term: Term, word: &str, l: &[&str]) -> bool {
        match word {
            "airbase" => l[2..] == ["Airbase", "1", "finished", "taken"],
            "landed" => l[2] != "0" && l[2] == l[3],
            "come_out" => l[2..] == ["0", "its uid", "ashore"],
            _ => matches!(term, Term::Mapped { at, line }
                if l[2..] == ["1", line] && number::<i32>(l[0]) >= at),
        }
    }

    /// **The last frame the orders' predicates are asked on**: the state the row first
    /// parted on as found. **It is not the rider's bound** ([`Held::last`]), to which
    /// the row holds each line of the file and [`Held::whole`] asks for it: the
    /// packages past the parting were chosen on ours' walk of the mint, which was not
    /// the original's, and need not be ones it takes ([`FORTY_SIXTH_PAST`]).
    fn asked_to(k: usize) -> i32 {
        let found = FORTY_SIXTH_SCORES[k].as_ref();
        let parted = found.and_then(|s| s.found.first.iter().map(|l| l.1.0).min());
        parted.map_or(HELD.last(k), |p| p.min(HELD.last(k)))
    }

    /// Row `k`'s lines of each of [`SHAPES`], the building human's left out by the
    /// file.
    fn shapes<'r>(k: usize, r: &'r Row, wrong: &mut Vec<String>) -> [Vec<Vec<&'r str>>; 4] {
        let rec = file(k).expect("a row has its file");
        let base = building_part(k);
        let orders = orders_in(&rec);
        wrong.extend(HELD.whole(k, r, &orders));
        SHAPES.map(|word| packages(r, ("orders", word), &orders, &base, wrong))
    }

    fn judge_orders(k: usize, r: &Row) -> Vec<String> {
        let mut wrong = HELD.bounded(k, r, "orders");
        let term = FORTY_SIXTH_BESIDE[k];
        let own = match term {
            Term::Rehomed => 0,
            Term::Landed => 1,
            Term::Out { .. } => 2,
            Term::Mapped { .. } => 3,
            other => panic!("{other:?} is an earlier battery's"),
        };
        let mut shapes = shapes(k, r, &mut wrong);
        for (t, (lines, word)) in shapes.iter_mut().zip(SHAPES).enumerate() {
            lines.retain(|l| number::<i32>(l[0]) <= asked_to(k));
            let refused = lines.iter().filter(|l| !takes(term, word, l));
            wrong.extend(refused.map(|l| format!("{word}: not the original's to take: {l:?}")));
            let n = lines.len();
            if (n > 0) != (own == t) || (t == 3 && n > 1) {
                wrong.push(format!("its term's orders alone: {t}, {n}"));
            }
        }
        wrong
    }

    /// [`the_forty_sixth_s_files_hold_only_what_the_original_takes`], off the walk's
    /// rows: each line of the file is in the row to our close, and the predicates are
    /// asked up to the parting as found alone ([`asked_to`]).
    #[test]
    fn the_forty_sixth_s_rows_hold_only_what_the_original_takes() {
        HELD.judged(judge_orders);
    }

    /// **Where the two horizons differ**: of each row's lines of its term's shape, those
    /// up to the parting as found, those past it, and those of the last the original
    /// would not take.
    const FORTY_SIXTH_PAST: [(usize, usize, usize); 8] = [
        (1, 7, 3),   // row 2080, asked to 5880
        (1, 1, 0),   // row 2081, to 6040
        (1, 35, 4),  // row 2082, to 3065
        (1, 34, 0),  // row 2083, to 2465
        (1, 34, 18), // row 2084, to 2465
        (1, 34, 14), // row 2085, to 2465
        (1, 0, 0),   // row 2086, to 6803
        (1, 0, 0),   // row 2087, to 6203
    ];

    /// **The predicates' horizon is the parting as found and the lines' is our close**
    /// ([`FORTY_SIXTH_PAST`]).
    #[test]
    fn the_forty_sixth_s_rows_hold_the_orders_past_the_parting() {
        HELD.judged(|k, r| {
            let mut wrong = Vec::new();
            let term = FORTY_SIXTH_BESIDE[k];
            let mut got = (0, 0, 0);
            for (lines, word) in shapes(k, r, &mut wrong).iter().zip(SHAPES) {
                for l in lines {
                    if number::<i32>(l[0]) <= asked_to(k) {
                        got.0 += 1;
                    } else {
                        got.1 += 1;
                        got.2 += usize::from(!takes(term, word, l));
                    }
                }
            }
            println!("PAST {k} {got:?}, asked to {}", asked_to(k));
            if got != FORTY_SIXTH_PAST[k] {
                wrong.push(format!("{got:?} up to the parting, past it and not taken"));
            }
            wrong
        });
    }

    /// The fields of a row no reader of the forty-sixth's turns red on, by section,
    /// word and place: an arm's frame, a skip's and a gate's own words, which the old
    /// tests printed and never held.
    const UNREAD: &[Field] = &[
        ("arms", "arm", 1),
        ("arms", "skipped", 1),
        ("gates", "open", 3),
    ];

    /// **Each field of a row is seen red in a reader by another value in it**, on
    /// some line of some game's, or is named in [`UNREAD`]. No walk.
    #[test]
    fn every_field_of_the_forty_sixth_s_rows_is_read() {
        HELD.every_field_is_read(UNREAD);
    }

    /// **The eight games' scores off the walk's rows**, each against its pin by the
    /// scorer's own verdict (`held_out::held_verdict`).
    #[test]
    fn the_forty_sixth_s_rows_score_as_pinned() {
        HELD.judged(|k, r| HELD.sums(k, r));
    }

    /// **The forty-sixth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2080: a Recall at a number taken again, Old World.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2080() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[0]);
    }

    /// Row 2081 (a Recall at a number taken again, Warring States) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2081() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[1]);
    }

    /// Row 2082 (a move's `disembark` byte, Sea Power) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2082() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[2]);
    }

    /// Row 2083 (a move's `disembark` byte, Amazon Rainforest) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2083() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[3]);
    }

    /// Row 2084 (a soldier's `come_out` ashore, East Meets West) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2084() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[4]);
    }

    /// Row 2085 (a Citizen's `come_out` ashore, Nile Delta) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2085() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[5]);
    }

    /// Row 2086 (the Spanish map bit, Southwest Mesa) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2086() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[6]);
    }

    /// Row 2087 (the Spanish map bit, Nile Delta) of
    /// [`the_forty_sixth_held_out_games_score_as_pinned_row_2080`]'s eight.
    #[test]
    fn the_forty_sixth_held_out_games_score_as_pinned_row_2087() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_SIXTH, &[7]);
    }

    /// **The forty-sixth's line, from its pins alone.**
    #[test]
    fn the_forty_sixth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_SIXTH);
    }
}
