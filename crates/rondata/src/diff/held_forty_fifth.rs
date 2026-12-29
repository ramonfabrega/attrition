//! **Parity held out, forty-fifth: a patrol's ninth point, a Spy an `attack`
//! spares, a level typed to its floor and a Disband's two, on eight declared
//! lobbies** (item 5709; `docs/RECGAME.md` §284).
//!
//! No line is an earlier game's; the settings are each an earlier declared
//! battery's. What is new is in the packages: the fortieth's rule
//! ([`held_orders`](super::held_orders)) with one of
//! [`Term`](super::held_gates::Term)'s last five beside it.
//!
//! **Each rule was run in the original first** (DECISIONS 218 §2), and a row
//! stands here because its walk opened the term's gate ([`FORTY_FIFTH_GATES`]),
//! a state the file meets and no act of ours' (217 §2). Every term's watcher is
//! shown every file ([`FORTY_FIFTH_OTHERS`]). What each is expected to part on
//! is §284.4's.
//!
//! **Declared with its mint** (DECISIONS 197 §4), minted again by item 5722
//! (§285: the first eight files carried another lobby's unit levels), and
//! taken by the driver.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::LobbyPage;
use super::held_forty_fourth::GATE_ROW0;
use super::held_gates::Term;
use super::held_orders::Beside;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two ([`FORTY_FIFTH_BESIDE`]).
pub(crate) const FORTY_FIFTH_PAGES: [LobbyPage; 8] = [
    // Amazon Rainforest.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
    // Nile Delta.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 21),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: None,
    },
    // Southwest Mesa.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 2, 3, 3, 0],
        breaks: None,
    },
    // East Meets West.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 19),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 3, 3],
        breaks: None,
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 2, 2, 3, 3, 0],
        breaks: None,
    },
    // Sea Power.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 20),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 6),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
    // Old World.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: None,
    },
    // Colonial Powers, a lost capital a defeat.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 17),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 4),
            ("ELIMINATION", 2),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
];

/// **Each lobby's `(int)seed`**, the batteries' own.
pub(crate) const FORTY_FIFTH_SEEDS: [u32; 8] = [12345; 8];

/// **What each lobby's human sends beside the fortieth's orders**, the term.
pub(super) const FORTY_FIFTH_BESIDE: [Term; 8] = [
    Term::Patrolled { air: false },
    Term::Patrolled { air: true },
    Term::Spared,
    Term::Spared,
    Term::Floored {
        at: 12_202,
        line: "CHEAT military 0 0",
    },
    Term::Floored {
        at: 12_202,
        line: "CHEAT science 0 0",
    },
    Term::Shelved,
    Term::Taken {
        off: 3_630,
        on: 20_430,
    },
];

/// **A lobby's row is `NEXT_ROW0 + k`**, `k` its place in
/// [`FORTY_FIFTH_PAGES`]: the eight after the forty-fourth's block at
/// [`GATE_ROW0`]. The row names a game's file (`item5722-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const NEXT_ROW0: usize = GATE_ROW0 + 8;

/// **The forty-fifth's rows**: [`NEXT_ROW0`] plus each lobby's place.
pub(crate) const FORTY_FIFTH_ROWS: [usize; 8] = [2072, 2073, 2074, 2075, 2076, 2077, 2078, 2079];

/// The forty-fifth battery's label.
pub(crate) const FORTY_FIFTH_LABEL: &str = "Parity held out, forty-fifth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTY_FIFTH_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_FIFTH_SIDES: [(&str, i32); 8] = [
    ("pppappp", 0),
    ("apppppp", 3),
    ("ppppppa", 0),
    ("ppapppp", 3),
    ("ppppppa", 2),
    ("pppappp", 3),
    ("apppppp", 0),
    ("pppappp", 4),
];

/// The forty-fifth's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_FIFTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_FIFTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTY_FIFTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2072
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2073
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2074
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2075
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2076
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2077
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2078
    (-1, 0b0000_0000, 0b0010_0000, -1, 0),  // row 2079
];

/// **Each defeat of [`FORTY_FIFTH_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_FIFTH_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2072
    &[],
    // row 2073
    &[],
    // row 2074
    &[],
    // row 2075
    &[],
    // row 2076
    &[],
    // row 2077
    &[],
    // row 2078
    &[],
    // row 2079
    &[(5, 0, 0)],
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_FIFTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_FIFTH_ARMS: [Arms; 8] = [
    // row 2072
    &[
        (
            "patrol",
            &[
                ("a patrol given", 8),
                ("the air arm", 26),
                ("nobody ordered", 1),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 4),
                ("not formed", 16),
                ("formed", 4),
                ("nobody ordered", 2),
            ],
        ),
        (
            "halt",
            &[
                ("every order dropped", 19),
                ("no order to drop", 5),
                ("nobody ordered", 2),
            ],
        ),
        (
            "attack_ground",
            &[("the ground arm", 16), ("nobody ordered", 17)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 2)]),
        (
            "launch_patrol",
            &[("no plane ready", 27), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 32)]),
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
        ("declare", &[("war", 8), ("refused", 1)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 12)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3), ("no plane ready", 1)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the whole group attacks", 5),
                ("the siege attacks, the rest guards", 4),
            ],
        ),
    ],
    // row 2073
    &[
        ("patrol", &[("a patrol given", 15), ("the air arm", 50)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 15),
                ("not formed", 15),
                ("formed", 5),
            ],
        ),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 27), ("a plane sent", 5)],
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
        ("scramble", &[("a plane sent", 4), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 23), ("no cast stopped", 15)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 20),
                ("the whole group attacks", 7),
            ],
        ),
    ],
    // row 2074
    &[
        ("patrol", &[("a patrol given", 8), ("the air arm", 12)]),
        (
            "form",
            &[("formed, the patrol kept", 8), ("not formed", 12)],
        ),
        ("halt", &[("every order dropped", 20)]),
        (
            "attack_ground",
            &[("the ground arm", 18), ("nobody ordered", 3)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 2)]),
        (
            "launch_patrol",
            &[("a plane sent", 4), ("no plane ready", 17)],
        ),
        ("flight", &[("no plane ready", 21)]),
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
        ("declare", &[("war", 5)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 35), ("nobody sent", 1)]),
        ("eject_all", &[("the garrison sent out", 8)]),
        ("scramble", &[("a plane sent", 2)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 18),
                ("the whole group attacks", 1),
            ],
        ),
    ],
    // row 2075
    &[
        ("patrol", &[("a patrol given", 22), ("the air arm", 5)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 21),
                ("formed", 2),
                ("not formed", 4),
            ],
        ),
        ("halt", &[("every order dropped", 27)]),
        (
            "attack_ground",
            &[
                ("the ground arm", 12),
                ("nobody ordered", 12),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3), ("nobody ordered", 2)]),
        (
            "launch_patrol",
            &[("no plane ready", 16), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 21)]),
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
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 14),
                ("the whole group attacks", 2),
            ],
        ),
    ],
    // row 2076
    &[
        (
            "patrol",
            &[
                ("a patrol given", 31),
                ("the air arm", 1),
                ("nobody ordered", 1),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 24),
                ("formed", 5),
                ("not formed", 2),
                ("nobody ordered", 1),
            ],
        ),
        (
            "halt",
            &[
                ("every order dropped", 29),
                ("nobody ordered", 3),
                ("an order kept", 1),
            ],
        ),
        (
            "attack_ground",
            &[
                ("the ground arm", 22),
                ("nobody ordered", 10),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3), ("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 16), ("a plane sent", 16)],
        ),
        ("flight", &[("no plane ready", 22), ("a plane sent", 10)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 20)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 2)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 11)]),
        (
            "eject_all",
            &[("the garrison sent out", 6), ("nobody inside", 1)],
        ),
        ("scramble", &[("a plane sent", 10), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 33), ("no cast stopped", 5)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 8),
                ("the whole group attacks", 3),
                ("the siege walks up, the rest guards", 1),
                ("nobody ordered", 3),
            ],
        ),
    ],
    // row 2077
    &[
        ("patrol", &[("a patrol given", 34)]),
        ("form", &[("formed, the patrol kept", 34)]),
        ("halt", &[("every order dropped", 34)]),
        ("attack_ground", &[("the ground arm", 8)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4)]),
        ("launch_patrol", &[("no plane ready", 4)]),
        ("flight", &[("no plane ready", 5)]),
        ("treaty", &[("asked", 15)]),
        ("tribute", &[("offered", 3)]),
        ("accept", &[("committed", 7)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 2)]),
        (
            "reject",
            &[
                ("withdrawn, code 0", 2),
                ("refused, code 2", 2),
                ("refused, code 2, no proposal", 7),
            ],
        ),
        ("declare", &[("war", 1), ("refused", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 4), ("an ally's army sent", 5)]),
        ("eject_all", &[("the garrison sent out", 5)]),
        ("scramble", &[("a plane sent", 3)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
    ],
    // row 2078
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
            &[("no plane ready", 29), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 30), ("a plane sent", 2)]),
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
        ("scramble", &[("a plane sent", 5)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 18)],
        ),
    ],
    // row 2079
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 33), ("formed", 2)]),
        (
            "halt",
            &[
                ("no order to drop", 1),
                ("every order dropped", 32),
                ("an order kept", 3),
            ],
        ),
        (
            "attack_ground",
            &[("the ground arm", 17), ("nobody ordered", 14)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 25), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 27), ("a plane sent", 2)]),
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
        ("ping", &[("an ally's army sent", 30), ("nobody sent", 6)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 9),
                ("the siege walks up, the rest guards", 13),
                ("nobody ordered", 7),
            ],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 38)]),
    ],
];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: each shifted click
/// on a patrol of eight points; each `attack` that spares a Spy with an order;
/// the typed line's; each end of a Library's own Disband with another standing;
/// and each press of one in a city taken. As declared. No gate reads whether ours
/// has the rule, so a landing that builds one leaves it open.
#[cfg(test)]
const FORTY_FIFTH_GATES: [&[i32]; 8] = [
    // row 2072
    &[
        2514, 2516, 4914, 4916, 7316, 9716, 12114, 12116, 14516, 19314, 19316, 21716,
    ],
    // row 2073
    &[
        5752, 5753, 6352, 6353, 6952, 6953, 7552, 7553, 8152, 8153, 8752, 8753, 9352, 9353, 9952,
        9953, 10552, 10553, 11152, 11153, 11752, 11753, 12352, 12353, 12952, 12953, 13552, 13553,
        14152, 14153, 14749, 14750, 14751, 14752, 14753, 15352, 15353, 15952, 15953, 16552, 16553,
        17152, 17153, 17752, 17753, 18352, 18353, 18952, 18953, 19552, 19553, 20152, 20153, 20752,
        20753, 21352, 21353, 21952, 21953, 22552, 22553, 23152, 23153,
    ],
    // row 2074
    &[11670, 12270, 12870, 13470, 17070, 17670, 18270],
    // row 2075
    &[7470, 8070, 8670, 9270, 11070, 12270],
    // row 2076
    &[12202],
    // row 2077
    &[12202],
    // row 2078
    &[
        11544, 12097, 12686, 13279, 13828, 14435, 15035, 15638, 16333, 16835, 17354, 17949, 18547,
        19146, 19747, 20344, 20943, 21875, 22676, 23082,
    ],
    // row 2079
    &[10751, 10871, 10991, 11111, 11231],
];

/// **The frames another term's rule opens on**, by
/// [`Gate`](super::held_gates::Gate)'s `beside`, every watcher shown every file.
#[cfg(test)]
const FORTY_FIFTH_OTHERS: [&[(i32, super::held_gates::Rule)]; 8] = {
    use super::held_gates::Rule::{Ahead, Typed};
    [
        &[],               // row 2072
        &[],               // row 2073
        &[],               // row 2074
        &[],               // row 2075
        &[],               // row 2076
        &[(12202, Typed)], // row 2077: Mathematics goes with Written Word
        &[],               // row 2078
        &[(10750, Ahead)], // row 2079
    ]
};

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_FIFTH_MLRS: [&[i32]; 8] = [
    &[], // row 2072
    &[], // row 2073
    &[], // row 2074
    &[], // row 2075
    &[], // row 2076
    &[], // row 2077
    &[], // row 2078
    &[], // row 2079
];

/// **Who each long patrol of a row names**, by its eighth shifted click: groups
/// of soldiers alone, of planes alone, of both, and of nobody alive. The numbers
/// are the mint's walk's, and since item 5723 built the rule others hold some of
/// them by then (`docs/RECGAME.md` §286.4).
#[cfg(test)]
const FORTY_FIFTH_LONG: [[usize; 4]; 8] = [
    [4, 0, 5, 0],   // row 2072
    [0, 17, 13, 0], // row 2073
    [0; 4],
    [0; 4],
    [0; 4],
    [0; 4],
    [0; 4],
    [0; 4],
];

/// The packages our stream does not act on, by kind, a row.
#[cfg(test)]
const FORTY_FIFTH_SKIPS: [&[(&str, usize)]; 8] = [
    // row 2072
    &[
        ("patrol", 1),
        ("form", 1),
        ("halt", 1),
        ("attack_ground", 1),
    ],
    // row 2073
    &[],
    // row 2074
    &[],
    // row 2075
    &[("attack_ground", 5)],
    // row 2076: six selections act on nothing in the changed game; the row is whole
    &[("form", 1), ("halt", 3), ("stop_spell", 2)],
    // row 2077
    &[],
    // row 2078
    &[],
    // row 2079
    &[("attack_ground", 1)],
];

/// **The forty-fifth's rows, as declared** (item 5709, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=45`.
pub(crate) const HELD_OUT_FORTY_FIFTH: [HeldOut; 8] = [
    HeldOut {
        row: 2072,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xcd94cae3c091f7f6,
    },
    HeldOut {
        row: 2073,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xefe9a7b097531602,
    },
    HeldOut {
        row: 2074,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x86a1cd09d2d16551,
    },
    HeldOut {
        row: 2075,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x673dce5a8804b329,
    },
    HeldOut {
        row: 2076,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xee6d816ddeb6f063,
    },
    HeldOut {
        row: 2077,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 6; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf16bd172fb019c5d,
    },
    HeldOut {
        row: 2078,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x62625bfa7fd5a96d,
    },
    HeldOut {
        row: 2079,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 17; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 2; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x68757f4d5b1de829,
    },
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_FIFTH_HUMANS: &[Builds] = &[
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 24312, y: 61080 },
                    capital: 2000,
                    builder: 8,
                    farm_at: sim::Pos { x: 23136, y: 61152 },
                },
                square: [
                    sim::Pos { x: 24312, y: 58680 },
                    sim::Pos { x: 21912, y: 58680 },
                    sim::Pos { x: 21912, y: 61080 },
                    sim::Pos { x: 24312, y: 61080 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 26400, y: 56736 })),
            Some((415, sim::Pos { x: 19872, y: 63264 })),
            Some((416, sim::Pos { x: 26400, y: 63264 })),
            Some((417, sim::Pos { x: 22176, y: 60768 })),
            Some((418, sim::Pos { x: 22176, y: 59232 })),
            Some((419, sim::Pos { x: 21216, y: 60000 })),
            Some((420, sim::Pos { x: 24288, y: 60576 })),
            Some((421, sim::Pos { x: 20448, y: 61920 })),
            Some((423, sim::Pos { x: 24096, y: 61536 })),
            Some((423, sim::Pos { x: 22176, y: 61728 })),
            Some((424, sim::Pos { x: 23136, y: 57888 })),
            Some((425, sim::Pos { x: 25248, y: 60000 })),
            Some((426, sim::Pos { x: 21216, y: 60960 })),
            Some((437, sim::Pos { x: 21984, y: 58272 })),
            Some((437, sim::Pos { x: 24096, y: 58080 })),
            Some((437, sim::Pos { x: 25248, y: 59040 })),
            Some((437, sim::Pos { x: 25248, y: 60960 })),
            Some((438, sim::Pos { x: 22752, y: 62688 })),
            Some((525, sim::Pos { x: 25056, y: 58080 })),
            Some((526, sim::Pos { x: 22176, y: 57312 })),
            Some((527, sim::Pos { x: 21792, y: 62688 })),
            Some((528, sim::Pos { x: 23136, y: 56928 })),
            Some((529, sim::Pos { x: 26208, y: 60000 })),
            Some((531, sim::Pos { x: 21792, y: 55392 })),
            Some((531, sim::Pos { x: 27744, y: 61344 })),
            Some((525, sim::Pos { x: 25056, y: 61920 })),
            Some((527, sim::Pos { x: 24096, y: 57120 })),
            Some((531, sim::Pos { x: 21792, y: 64608 })),
            Some((531, sim::Pos { x: 20832, y: 55776 })),
            Some((531, sim::Pos { x: 27360, y: 57696 })),
            Some((531, sim::Pos { x: 27360, y: 62304 })),
            Some((531, sim::Pos { x: 20832, y: 64224 })),
            Some((534, sim::Pos { x: 26208, y: 59040 })),
            Some((534, sim::Pos { x: 26208, y: 60960 })),
            Some((534, sim::Pos { x: 25056, y: 57120 })),
            Some((414, sim::Pos { x: 24480, y: 64608 })),
            Some((414, sim::Pos { x: 25440, y: 64224 })),
            Some((414, sim::Pos { x: 18528, y: 61536 })),
            Some((414, sim::Pos { x: 18912, y: 62880 })),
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
                    scout_to: sim::Pos { x: 25080, y: 14232 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 23136, y: 11424 },
                },
                square: [
                    sim::Pos { x: 25080, y: 16632 },
                    sim::Pos { x: 22680, y: 16632 },
                    sim::Pos { x: 22680, y: 14232 },
                    sim::Pos { x: 25080, y: 14232 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 26400, y: 9120 })),
            Some((415, sim::Pos { x: 26400, y: 15648 })),
            Some((416, sim::Pos { x: 19680, y: 9312 })),
            Some((417, sim::Pos { x: 23136, y: 13536 })),
            Some((418, sim::Pos { x: 24288, y: 11424 })),
            Some((419, sim::Pos { x: 21408, y: 12192 })),
            Some((420, sim::Pos { x: 22176, y: 13728 })),
            Some((421, sim::Pos { x: 24288, y: 15840 })),
            Some((423, sim::Pos { x: 24096, y: 13920 })),
            Some((423, sim::Pos { x: 23136, y: 10464 })),
            Some((424, sim::Pos { x: 23136, y: 14496 })),
            Some((425, sim::Pos { x: 24096, y: 10464 })),
            Some((426, sim::Pos { x: 21216, y: 13728 })),
            Some((437, sim::Pos { x: 25248, y: 11232 })),
            Some((437, sim::Pos { x: 25056, y: 13920 })),
            Some((437, sim::Pos { x: 22176, y: 14688 })),
            Some((437, sim::Pos { x: 24096, y: 14880 })),
            Some((438, sim::Pos { x: 25056, y: 10272 })),
            Some((525, sim::Pos { x: 21600, y: 11232 })),
            Some((526, sim::Pos { x: 23712, y: 9504 })),
            Some((527, sim::Pos { x: 21216, y: 14688 })),
            Some((531, sim::Pos { x: 25440, y: 15072 })),
            Some((531, sim::Pos { x: 26016, y: 10272 })),
            Some((527, sim::Pos { x: 26016, y: 13536 })),
            Some((520, sim::Pos { x: 21216, y: 10272 })),
            Some((525, sim::Pos { x: 25056, y: 12384 })),
            Some((531, sim::Pos { x: 25056, y: 9312 })),
            Some((531, sim::Pos { x: 21984, y: 15840 })),
            Some((531, sim::Pos { x: 26400, y: 14496 })),
            Some((531, sim::Pos { x: 21024, y: 15648 })),
            Some((531, sim::Pos { x: 24096, y: 8544 })),
            Some((531, sim::Pos { x: 27168, y: 11232 })),
            Some((534, sim::Pos { x: 25440, y: 16032 })),
            Some((534, sim::Pos { x: 26976, y: 10272 })),
            Some((534, sim::Pos { x: 25056, y: 8352 })),
            Some((414, sim::Pos { x: 27360, y: 13920 })),
            Some((414, sim::Pos { x: 21216, y: 8160 })),
            Some((414, sim::Pos { x: 20064, y: 16032 })),
            Some((414, sim::Pos { x: 27360, y: 14880 })),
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
                    scout_to: sim::Pos { x: 41784, y: 24216 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 44256, y: 22368 },
                },
                square: [
                    sim::Pos { x: 41784, y: 26616 },
                    sim::Pos { x: 44184, y: 26616 },
                    sim::Pos { x: 44184, y: 24216 },
                    sim::Pos { x: 41784, y: 24216 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 39840, y: 19104 })),
            Some((415, sim::Pos { x: 46368, y: 19104 })),
            Some((416, sim::Pos { x: 47136, y: 24864 })),
            Some((417, sim::Pos { x: 43104, y: 23520 })),
            Some((418, sim::Pos { x: 43104, y: 21600 })),
            Some((419, sim::Pos { x: 43680, y: 19872 })),
            Some((420, sim::Pos { x: 44256, y: 23328 })),
            Some((423, sim::Pos { x: 44448, y: 21408 })),
            Some((423, sim::Pos { x: 42144, y: 23904 })),
            Some((423, sim::Pos { x: 45216, y: 22368 })),
            Some((424, sim::Pos { x: 43104, y: 24480 })),
            Some((425, sim::Pos { x: 40992, y: 22560 })),
            Some((426, sim::Pos { x: 45216, y: 23328 })),
            Some((434, sim::Pos { x: 38496, y: 23136 })),
            Some((437, sim::Pos { x: 44064, y: 24288 })),
            Some((437, sim::Pos { x: 41184, y: 23520 })),
            Some((437, sim::Pos { x: 44640, y: 20448 })),
            Some((438, sim::Pos { x: 45408, y: 21408 })),
            Some((525, sim::Pos { x: 42144, y: 21600 })),
            Some((526, sim::Pos { x: 42144, y: 24864 })),
            Some((527, sim::Pos { x: 41184, y: 24480 })),
            Some((528, sim::Pos { x: 40032, y: 22368 })),
            Some((529, sim::Pos { x: 46176, y: 22368 })),
            Some((530, sim::Pos { x: 43104, y: 25440 })),
            Some((531, sim::Pos { x: 40608, y: 26400 })),
            Some((525, sim::Pos { x: 42336, y: 20640 })),
            Some((527, sim::Pos { x: 42720, y: 19488 })),
            Some((527, sim::Pos { x: 40992, y: 20256 })),
            Some((531, sim::Pos { x: 41760, y: 17760 })),
            Some((531, sim::Pos { x: 47712, y: 23712 })),
            Some((531, sim::Pos { x: 41760, y: 26976 })),
            Some((531, sim::Pos { x: 40800, y: 18144 })),
            Some((532, sim::Pos { x: 40224, y: 21408 })),
            Some((533, sim::Pos { x: 40224, y: 23520 })),
            Some((534, sim::Pos { x: 45600, y: 20448 })),
            Some((414, sim::Pos { x: 44448, y: 26976 })),
            Some((414, sim::Pos { x: 47328, y: 19872 })),
            Some((414, sim::Pos { x: 46176, y: 26208 })),
            Some((414, sim::Pos { x: 47136, y: 25824 })),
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
            Some((520, sim::Pos { x: 48288, y: 17184 })),
            Some((525, sim::Pos { x: 45408, y: 18336 })),
            Some((534, sim::Pos { x: 44832, y: 24288 })),
            Some((534, sim::Pos { x: 43872, y: 24288 })),
            Some((417, sim::Pos { x: 49632, y: 22752 })),
            Some((417, sim::Pos { x: 51168, y: 21024 })),
            Some((418, sim::Pos { x: 47712, y: 22944 })),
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
                    scout_to: sim::Pos { x: 54072, y: 58008 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 56160, y: 57312 },
                },
                square: [
                    sim::Pos { x: 54072, y: 55608 },
                    sim::Pos { x: 56472, y: 55608 },
                    sim::Pos { x: 56472, y: 58008 },
                    sim::Pos { x: 54072, y: 58008 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 59232, y: 52704 })),
            Some((415, sim::Pos { x: 60192, y: 58656 })),
            Some((416, sim::Pos { x: 53664, y: 60192 })),
            Some((417, sim::Pos { x: 57312, y: 56928 })),
            Some((418, sim::Pos { x: 55200, y: 57120 })),
            Some((419, sim::Pos { x: 54432, y: 55392 })),
            Some((420, sim::Pos { x: 57120, y: 57888 })),
            Some((421, sim::Pos { x: 53472, y: 51936 })),
            Some((423, sim::Pos { x: 56160, y: 58272 })),
            Some((423, sim::Pos { x: 57120, y: 54240 })),
            Some((424, sim::Pos { x: 55200, y: 58080 })),
            Some((425, sim::Pos { x: 54048, y: 56736 })),
            Some((426, sim::Pos { x: 58272, y: 56928 })),
            Some((434, sim::Pos { x: 60768, y: 51552 })),
            Some((437, sim::Pos { x: 55008, y: 54240 })),
            Some((437, sim::Pos { x: 58464, y: 55968 })),
            Some((437, sim::Pos { x: 58272, y: 55008 })),
            Some((438, sim::Pos { x: 58080, y: 54048 })),
            Some((525, sim::Pos { x: 56160, y: 55392 })),
            Some((526, sim::Pos { x: 56160, y: 53088 })),
            Some((527, sim::Pos { x: 57120, y: 58848 })),
            Some((528, sim::Pos { x: 56160, y: 59232 })),
            Some((531, sim::Pos { x: 58080, y: 53088 })),
            Some((527, sim::Pos { x: 55200, y: 53280 })),
            Some((520, sim::Pos { x: 57120, y: 53280 })),
            Some((525, sim::Pos { x: 53664, y: 57696 })),
            Some((527, sim::Pos { x: 55200, y: 59040 })),
            Some((527, sim::Pos { x: 59232, y: 56928 })),
            Some((531, sim::Pos { x: 57120, y: 52320 })),
            Some((531, sim::Pos { x: 56160, y: 52128 })),
            Some((531, sim::Pos { x: 56160, y: 60192 })),
            Some((531, sim::Pos { x: 60192, y: 57120 })),
            Some((532, sim::Pos { x: 59424, y: 55968 })),
            Some((534, sim::Pos { x: 55200, y: 60192 })),
            Some((534, sim::Pos { x: 58080, y: 52128 })),
            Some((414, sim::Pos { x: 55200, y: 52320 })),
            Some((414, sim::Pos { x: 57120, y: 60000 })),
            Some((414, sim::Pos { x: 51936, y: 57696 })),
            Some((414, sim::Pos { x: 51936, y: 58656 })),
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 56376, y: 44952 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 57696, y: 43680 },
                },
                square: [
                    sim::Pos { x: 56376, y: 42552 },
                    sim::Pos { x: 58776, y: 42552 },
                    sim::Pos { x: 58776, y: 44952 },
                    sim::Pos { x: 56376, y: 44952 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 54240, y: 41568 })),
            Some((415, sim::Pos { x: 53088, y: 43296 })),
            Some((417, sim::Pos { x: 57696, y: 45792 })),
            Some((418, sim::Pos { x: 58848, y: 45024 })),
            Some((419, sim::Pos { x: 58272, y: 47136 })),
            Some((420, sim::Pos { x: 56736, y: 43296 })),
            Some((420, sim::Pos { x: 56736, y: 45984 })),
            Some((421, sim::Pos { x: 53472, y: 47328 })),
            Some((423, sim::Pos { x: 58656, y: 45984 })),
            Some((423, sim::Pos { x: 57696, y: 42720 })),
            Some((424, sim::Pos { x: 55584, y: 45024 })),
            Some((425, sim::Pos { x: 58656, y: 42528 })),
            Some((426, sim::Pos { x: 59808, y: 45600 })),
            Some((437, sim::Pos { x: 55776, y: 43488 })),
            Some((437, sim::Pos { x: 57312, y: 46944 })),
            Some((437, sim::Pos { x: 55776, y: 45984 })),
            Some((437, sim::Pos { x: 56352, y: 46944 })),
            Some((438, sim::Pos { x: 59616, y: 42336 })),
            Some((524, sim::Pos { x: 59616, y: 44064 })),
            Some((527, sim::Pos { x: 59616, y: 46560 })),
            Some((527, sim::Pos { x: 57696, y: 40992 })),
            Some((531, sim::Pos { x: 54240, y: 40608 })),
            Some((534, sim::Pos { x: 55392, y: 46944 })),
            Some((534, sim::Pos { x: 56928, y: 47904 })),
            Some((534, sim::Pos { x: 54240, y: 42720 })),
            Some((417, sim::Pos { x: 60576, y: 43488 })),
            Some((417, sim::Pos { x: 60768, y: 45792 })),
            Some((417, sim::Pos { x: 54240, y: 44256 })),
            Some((417, sim::Pos { x: 59616, y: 41376 })),
            Some((418, sim::Pos { x: 54816, y: 45984 })),
            Some((418, sim::Pos { x: 60576, y: 42528 })),
            Some((418, sim::Pos { x: 60576, y: 46752 })),
            Some((418, sim::Pos { x: 61536, y: 44640 })),
            Some((418, sim::Pos { x: 61536, y: 43680 })),
            Some((418, sim::Pos { x: 54432, y: 46944 })),
            Some((418, sim::Pos { x: 53664, y: 45216 })),
            Some((418, sim::Pos { x: 56736, y: 40608 })),
            Some((418, sim::Pos { x: 61728, y: 45600 })),
            Some((418, sim::Pos { x: 61536, y: 46752 })),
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
            Some((2005, 548)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 549)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 550)),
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
        ],
    },
];

/// **The wars of the forty-fifth**, row for row with [`FORTY_FIFTH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_FIFTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((800, 0x432c51aab09b5d14)),  // row 2072
    Some((1130, 0xce3fccf4a0304252)), // row 2073
    Some((693, 0xac52dcfb03d520b5)),  // row 2074
    Some((754, 0xa36fb41bd38ec8d5)),  // row 2075
    Some((746, 0xc73c2e08b33bb3bf)),  // row 2076
    Some((603, 0xe21fbd682b4e93db)),  // row 2077
    Some((861, 0x0a21026da59e533c)),  // row 2078
    Some((840, 0x7640fdf9865f3576)),  // row 2079
];

/// **The forty-fifth's pins**, row for row with [`FORTY_FIFTH_ROWS`]. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_FIFTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run3038: row 2072
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                2515, 2678, 24001, 7698, 3237, 2631, 2631, 2633, 2836, 7796, 3224, 2631,
            ],
            first: &[
                ("units", (2515, Some(1306102286), 2079825048)),
                ("builds", (2672, Some(2755085584), 4141105944)),
                ("ammo", (2986, Some(1), 1701776884)),
                ("deaths", (3053, Some(1), 3117552438)),
                ("groups", (2631, Some(2091573110), 113630927)),
                ("guys", (2631, Some(874498215), 4292658096)),
                ("leaders", (2633, Some(909303405), 647422489)),
                ("cities", (2836, Some(3561394405), 3567227112)),
                ("items", (2824, Some(251165047), 470317439)),
                ("goods", (3085, Some(2605785956), 2928747396)),
                ("world", (2631, Some(2971227320), 922834146)),
            ],
            over: None,
        },
        // Item 5723: a patrol takes a ninth point, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3039: row 2073
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                5753, 6181, 24001, 10399, 6440, 6337, 5874, 6276, 6389, 11641, 6512, 5946,
            ],
            first: &[
                ("units", (5753, Some(1875150705), 1656785251)),
                ("builds", (5888, Some(1379006313), 3089758504)),
                ("ammo", (6394, Some(866454670), 1)),
                ("deaths", (6440, Some(376406208), 1622904335)),
                ("groups", (6309, Some(2846947471), 2543319182)),
                ("guys", (5874, Some(2390029146), 3964596895)),
                ("leaders", (6276, Some(2495825275), 2641053030)),
                ("cities", (6389, Some(3030425572), 1471127556)),
                ("items", (11641, Some(875693067), 878576653)),
                ("goods", (6512, Some(1940173724), 1891152794)),
                ("world", (5881, Some(1109681512), 1093034899)),
            ],
            over: None,
        },
        // Item 5723: a plane's patrol takes a ninth point, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3040: row 2074
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                11671, 11690, 24001, 18540, 12125, 11671, 11671, 11676, 11718, 20078, 11989, 11673,
            ],
            first: &[
                ("units", (11671, Some(1757599592), 4162094641)),
                ("builds", (11679, Some(322536070), 3452601419)),
                ("ammo", (11681, Some(1910836096), 1)),
                ("deaths", (11720, Some(3104116777), 1)),
                ("groups", (11671, Some(3522880769), 2381966948)),
                ("guys", (11671, Some(487414514), 2151111483)),
                ("leaders", (11676, Some(2073068294), 410026714)),
                ("cities", (11718, Some(4079919477), 4157186450)),
                ("items", (12686, Some(3999666325), 4034269341)),
                ("goods", (11989, Some(481293061), 1404039973)),
                ("world", (11671, Some(880494757), 1371817963)),
            ],
            over: None,
        },
        // Item 5723: the Spy keeps its march, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3041: row 2075
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                7471, 7484, 24001, 14617, 11069, 7472, 7472, 7476, 7831, 24001, 7549, 7472,
            ],
            first: &[
                ("units", (7471, Some(821719116), 2519959899)),
                ("builds", (7484, Some(859442773), 1166348734)),
                ("ammo", (7746, Some(1), 3102674161)),
                ("deaths", (7782, Some(1), 3092647450)),
                ("groups", (7472, Some(4253852149), 2472059543)),
                ("guys", (7472, Some(2577014453), 3735233858)),
                ("leaders", (7476, Some(165073230), 2376323315)),
                ("cities", (7829, Some(3850999620), 3915356012)),
                ("goods", (7549, Some(79881782), 4143179318)),
                ("world", (7472, Some(549874525), 2953341768)),
            ],
            over: None,
        },
        // Item 5723: the Spy keeps its march, and the row is whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3042: row 2076
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12249, 12203, 24001, 12249, 12255, 12249, 12249, 12203, 12295, 24001, 12557, 12249,
            ],
            first: &[
                ("units", (12249, Some(3035692335), 4210709701)),
                ("builds", (12203, Some(1500398556), 2494448449)),
                ("ammo", (12249, Some(869456246), 4104902085)),
                ("deaths", (12255, Some(124238916), 119848003)),
                ("groups", (12249, Some(545047452), 3963929493)),
                ("guys", (12249, Some(3495766405), 441143145)),
                ("leaders", (12203, Some(2263902418), 1679649023)),
                ("cities", (12270, Some(1865457089), 1850121663)),
                ("goods", (12557, Some(912769702), 36160134)),
                ("world", (12249, Some(1488795406), 3485613102)),
            ],
            over: None,
        },
        // Item 5724: a level lost leaves the population cap where it stood (§287); 12,203 -> whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3043: row 2077
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12203, 12221, 24001, 24001, 23345, 12273, 12204, 12203, 12251, 24001, 13597, 12208,
            ],
            first: &[
                ("units", (12203, Some(137375115), 1218706494)),
                ("builds", (12221, Some(1005050779), 1060624882)),
                ("deaths", (22203, Some(3606580883), 1)),
                ("groups", (12273, Some(1476419673), 1444314774)),
                ("guys", (12204, Some(2386486782), 3276269332)),
                ("leaders", (12203, Some(1294153370), 1095775891)),
                ("cities", (12251, Some(1509988352), 1476958207)),
                ("goods", (12712, Some(2538843158), 2262018998)),
                ("world", (12208, Some(832612333), 3336218419)),
            ],
            over: None,
        },
        // Item 5724: a technology lost ends in `check_transport` (§287); 12,203 -> whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3044: row 2078
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 11544, 24001, 24001, 24001, 24001,
            ],
            first: &[("leaders", (11544, Some(1249299073), 2120796802))],
            over: None,
        },
        // Item 5725: a closed Library's Disband is not unqueued.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3045: row 2079
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                10827, 10827, 24001, 16458, 10885, 10862, 10827, 10827, 10893, 23214, 11058, 10827,
            ],
            first: &[
                ("units", (10827, Some(3936976513), 172981915)),
                ("builds", (10827, Some(1082651336), 56499249)),
                ("ammo", (10830, Some(30613285), 1042554069)),
                ("deaths", (10885, Some(4254443379), 111588981)),
                ("groups", (10859, Some(559645257), 3507454535)),
                ("guys", (10827, Some(395515127), 3018855697)),
                ("leaders", (10827, Some(2929114047), 3675700388)),
                ("cities", (10831, Some(2700973646), 2165479021)),
                ("items", (11219, Some(874316879), 880084051)),
                ("goods", (11058, Some(1117529474), 771499386)),
                ("world", (10827, Some(3474151644), 3632420308)),
            ],
            over: None,
        },
        // Item 5725: 5/4 twice in a taken city (10,870), the Farm's workers lose
        // their orders as it goes (22,160), and a re-typed figure its turn mark.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// The battery's line, off its pins.
pub(crate) const FORTY_FIFTH_LINE: (usize, usize) = super::held_out::line_of(&FORTY_FIFTH_SCORES);

/// **The forty-fifth battery**, a `Battery` from its declaration. Row `k` is
/// `run3038 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
/// The files are item 5722's; item 5709's eight and their takes, run3026 to
/// run3037, are no row's (`docs/RECGAME.md` §285).
pub(crate) const FORTY_FIFTH: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_FIFTH_LABEL,
    item: 5722,
    run: 3038,
    runs: &[],
    items: &[],
    table: &HELD_OUT_FORTY_FIFTH,
    scores: &FORTY_FIFTH_SCORES,
    scores_name: "FORTY_FIFTH_SCORES",
    line: FORTY_FIFTH_LINE,
    frames: FORTY_FIFTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_gates::{Gate, Rule, sent_on};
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
    use crate::rules_section::lent_from_install;
    use crate::walk::reader::{self, Row, number};
    use sim::cities::build::Ident;

    /// The rule's 24 kinds in its order, and the purse's.
    fn kinds() -> Vec<&'static str> {
        reader::kinds()
    }

    /// Lobby `k`'s additions: the eighteenth's size (Huge) and six nations,
    /// and its own teams.
    fn fours(k: usize) -> Fours {
        Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: FORTY_FIFTH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_FIFTH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        let mut c = page_with(d, 0, &sets, &fours(k))?;
        c.seed = FORTY_FIFTH_SEEDS[k];
        Ok(c)
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_FIFTH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_FIFTH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-fifth declaration** (item 5709, before any file): each row
    /// is [`NEXT_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_FIFTH_EXTENTS`]' square with [`FORTY_FIFTH_SIDES`]; and the
    /// building human is [`FORTY_FIFTH_HUMANS`]'. `RON_HELD_OUT_PRINT=45`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_fifth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| NEXT_ROW0 + k).collect();
        assert_eq!(rows, FORTY_FIFTH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_FIFTH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "45");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_FIFTH_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            want.seed = FORTY_FIFTH_SEEDS[k];
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in FORTY_FIFTH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                *FORTY_FIFTH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_FIFTH_ROUND_LAST)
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
                (FORTY_FIFTH_EXTENTS[k], FORTY_FIFTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_FIFTH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_FIFTH[k];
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
                FORTY_FIFTH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_FIFTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_FIFTH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTY_FIFTH_HUMANS[k], FORTY_FIFTH_ROUND_LAST, Toggle::Pair)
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
            "item{}-row{:03}-{FORTY_FIFTH_FRAMES}.rcx",
            FORTY_FIFTH.item_of(k),
            FORTY_FIFTH_ROWS[k]
        )
    }

    /// **The forty-fifth's files are minted**: opt-in by
    /// `RON_FORTY_FIFTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// and `RON_FORTY_FIFTH_OUT=<dir>`. A draft is [`SWEEP_PLACE`]'s sweep file
    /// dealt the row's settings, teams and seed, its rules section built again
    /// in that lobby (`held_orders`' `a_draft_opens_its_gate`: `RON_GATE_DRAFT`,
    /// `RON_GATE_DEAL`, `RON_GATE_OUT`). **A draft that carries another lobby's
    /// rules is refused** (item 5722, `docs/RECGAME.md` §285): item 5709's
    /// carried an Ancient game's unit levels, and its eight files were thrown
    /// out with their takes. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_FIFTH_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_fifth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_FIFTH_DRAFTS"),
            std::env::var_os("RON_FORTY_FIFTH_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_FIFTH_DRAFTS and RON_FORTY_FIFTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let only = std::env::var("RON_FORTY_FIFTH_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_FIFTH_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_FIFTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let raw = crate::recgame::decompress(&draft.to_string_lossy()).expect("the draft");
            let mut rec = crate::recgame::parse(&raw, "the draft").expect("the draft");
            crate::rules_section::of_its_lobby(&inst, &loaded, &rec)
                .unwrap_or_else(|why| panic!("row {row}: the draft carries {why}"));
            assert_eq!(
                FORTY_FIFTH.header_parts(k, &raw, &mut |s| lent_from_install(&inst, &loaded, s)),
                Vec::<String>::new(),
                "row {row}: the draft's header is its page's"
            );
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_FIFTH_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_FIFTH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_FIFTH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_FIFTH_ROUND_LAST,
                FORTY_FIFTH_PAGES[k].breaks,
                Some(Beside::Opens(FORTY_FIFTH_BESIDE[k])),
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_FIFTH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_FIFTH_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?} first on {:?}",
                    e.kind, e.first, e.skipped, e.arms, e.firsts
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_FIFTH_FRAMES)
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
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_FIFTH, k) else {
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

    /// **The forty-fifth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its seed and its slots are the
    /// declaration's; its header is held by `held_orders`'
    /// `a_held_file_s_unit_levels_are_its_lobby_s`, as every battery's is; its
    /// packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_FIFTH_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_fifth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTY_FIFTH.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            let declared = held.players.iter();
            let want: Vec<[i64; 6]> = declared.map(|p| KEYS.map(|key| field(p, key))).collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            assert_eq!(
                rec.seed, FORTY_FIFTH_SEEDS[k],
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
                FORTY_FIFTH_WARS[k],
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
                (FORTY_FIFTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_FIFTH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)), and each leader that falls
    /// does as [`FORTY_FIFTH_FALLS`] says.
    #[test]
    fn the_forty_fifth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_FIFTH, k, FORTY_FIFTH_FRAMES)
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
            if got != FORTY_FIFTH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_FIFTH_ROWS[k], FORTY_FIFTH_PREDICTED[k]
                ));
            }
            println!("FALLS {k} &{:?},", e.fell);
            if e.fell != FORTY_FIFTH_FALLS[k] {
                wrong.push(format!(
                    "row {}: fell {:?}, not {:?}",
                    FORTY_FIFTH_ROWS[k], e.fell, FORTY_FIFTH_FALLS[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_FIFTH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one acts on two files or more, the purse on one, and
    /// the stream delivers each but [`FORTY_FIFTH_SKIPS`].
    #[test]
    fn the_forty_fifth_s_files_enter_each_kind_by_its_arm() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FIFTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FIFTH_FRAMES);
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
            let row = FORTY_FIFTH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            let mut skipped: Vec<(&str, usize)> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_FIFTH_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                if e.skipped > 0 {
                    skipped.push((kind, e.skipped));
                }
                println!("FIRSTS {k} {kind} {:?} {:?}", e.arms, e.firsts);
                let skips = FORTY_FIFTH_SKIPS[k].iter().find(|s| s.0 == kind);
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
            if have != FORTY_FIFTH_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            // The purse is [`Term::Taken`]'s, one row's.
            let least = 2 - usize::from(kind == "cheat_increase_buckets");
            if n < least {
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
    /// [`FORTY_FIFTH_GATES`], read off the file played back. A row whose gate
    /// never opens would say nothing of its term.
    #[test]
    fn the_forty_fifth_s_files_open_their_gates() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let opens = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FIFTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FIFTH_FRAMES);
            let mut gate = Gate::of(FORTY_FIFTH_BESIDE[k]);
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
            let row = FORTY_FIFTH_ROWS[k];
            for (f, what) in &open {
                println!("OPEN {k} {f}: {what}");
            }
            for (f, whose, what) in &beside {
                println!("BESIDE {k} {f} {whose:?}: {what}");
            }
            let others: Vec<(i32, Rule)> = beside.iter().map(|b| (b.0, b.1)).collect();
            println!("OTHERS {k} &{others:?}, // row {row}");
            if others != FORTY_FIFTH_OTHERS[k] {
                wrong.push(format!(
                    "row {row}: another term's gate opens on {others:?}"
                ));
            }
            let at: Vec<i32> = open.iter().map(|o| o.0).collect();
            println!("GATES {k} &{at:?}, // row {row}");
            if at.is_empty() || at != FORTY_FIFTH_GATES[k] {
                wrong.push(format!("row {row}: its gate opens on {at:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every order of a term is one the original takes, and a term keeps to its
    /// row.** A long patrol is a round of eight shifted clicks and more, whomever it
    /// names ([`FORTY_FIFTH_LONG`]); the attack that spares Spies stands at the
    /// queue's head, on a live enemy, and names two numbers, a Spy's and a captain's in the first round; a line is typed
    /// once; a Disband is at one finished Library in a second city of slot 0's own,
    /// or at one Farm in a city taken and not yet assimilated, by the package's own
    /// tests (`Sim::disband_refused`); the computers go off and on on the term's two
    /// frames.
    #[test]
    fn the_forty_fifth_s_files_hold_only_what_the_original_takes() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let sent = |&k: &usize| {
            let row = FORTY_FIFTH_ROWS[k];
            let term = FORTY_FIFTH_BESIDE[k];
            let rec = file(k)?;
            let base = building_part(k);
            let mut orders = orders_in(&rec);
            orders.retain(|o| !base.contains(o));
            let last = Some(FORTY_FIFTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FIFTH_FRAMES);
            let (mut n, mut long) = ([0; 6], [0; 4]);
            let mut clicks = (0, 0);
            play(&loaded, &rec, last, |f, s| {
                for (_, _, cmds) in orders.iter().filter(|o| o.0 == f) {
                    let ident = |b: usize| {
                        let ty = s.buildings[b].ty.expect("a type");
                        s.tables.build_types[ty].ident
                    };
                    let unit = |o: i16| {
                        let mut all = s.units.iter().enumerate();
                        all.find(|(_, u)| u.owner == 0 && u.alive() && u.index == o)
                            .map(|(k, _)| k)
                    };
                    match cmds.as_slice() {
                        [
                            Command::Group { objects, .. },
                            Command::Patrol { queued: 1, .. },
                        ] => {
                            let round = f / crate::diff::held_out::ROUND_EVERY;
                            clicks = match clicks.0 == round {
                                true => (round, clicks.1 + 1),
                                false => (round, 1),
                            };
                            if clicks.1 == 8 {
                                let live = objects.iter().filter_map(|&o| unit(o));
                                let planes: Vec<bool> = live.map(|k| s.is_plane(k)).collect();
                                let kind = match (planes.contains(&false), planes.contains(&true)) {
                                    (true, false) => 0,
                                    (false, true) => 1,
                                    (true, true) => 2,
                                    (false, false) => 3,
                                };
                                long[kind] += 1;
                                n[0] += 1;
                            }
                        }
                        [
                            Command::Group { objects, .. },
                            Command::Attack {
                                ox,
                                whom,
                                ignore: 1,
                                queued,
                            },
                        ] => {
                            n[1] += 1;
                            assert_eq!(*queued, 0, "row {row}, {f}: not at the head");
                            let who = u8::try_from(*whom).expect("a leader");
                            assert!(s.is_enemy(0, who), "row {row}, {f}: {whom} no enemy");
                            let at = s.building_by_o(who, *ox as i16);
                            assert!(at.is_some(), "row {row}, {f}: no building {whom}/{ox}");
                            assert_eq!(objects.len(), 2, "row {row}, {f}: {objects:?}");
                        }
                        [Command::Chat { text, bits, .. }] if text.starts_with("CHEAT") => {
                            n[2] += 1;
                            let Term::Floored { at, line } = term else {
                                panic!("row {row}, {f}: {text}");
                            };
                            assert_eq!((text.as_str(), *bits), (line, 1), "row {row}, {f}");
                            assert!(f >= at, "row {row}, {f}: ahead of {at}");
                        }
                        [Command::Group { objects, .. }, Command::Disband { all: 0 }] => {
                            let [o] = objects[..] else {
                                panic!("row {row}, {f}: a Disband of {objects:?}");
                            };
                            let b = s.building_by_o(0, o).expect("the building");
                            assert!(s.buildings[b].active, "row {row}, {f}: a site");
                            assert!(!s.disband_refused(&[b]), "row {row}, {f}: refused");
                            let c = &s.cities.cities[s.buildings[b].city.expect("a city")];
                            match ident(b) {
                                Ident::Library => {
                                    n[3] += 1;
                                    let own = c.owner == 0 && c.race == Some(0) && !c.capital;
                                    assert!(own, "row {row}, {f}: no second city of 0's own");
                                }
                                Ident::Farm => {
                                    n[4] += 1;
                                    assert!(s.building_unassimilated(b), "row {row}, {f}: its own");
                                }
                                other => panic!("row {row}, {f}: a Disband of a {other:?}"),
                            }
                        }
                        [Command::CheatAiToggle] => {
                            n[5] += 1;
                            let Term::Taken { off, on } = term else {
                                panic!("row {row}, {f}: the computers toggled");
                            };
                            assert!(f == off || f == on, "row {row}, {f}: a toggle");
                        }
                        _ => {}
                    }
                }
            });
            Some((n, long))
        };
        let mut wrong = Vec::new();
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some((n, long)) = n else { continue };
            println!("SENT {k} {n:?}: long patrols, spared, lines, Libraries, Farms, toggles");
            println!(
                "LONG {k} {long:?}, // row {}: foot, air, both, nobody",
                FORTY_FIFTH_ROWS[k]
            );
            if long != FORTY_FIFTH_LONG[k] {
                wrong.push(format!(
                    "row {}: long patrols {long:?}",
                    FORTY_FIFTH_ROWS[k]
                ));
            }
            let own: &[usize] = match FORTY_FIFTH_BESIDE[k] {
                Term::Patrolled { .. } => &[0],
                Term::Spared => &[1],
                Term::Floored { .. } => &[2],
                Term::Shelved => &[3],
                Term::Taken { .. } => &[4, 5],
                other => panic!("{other:?} is an earlier battery's"),
            };
            for (t, &n) in n.iter().enumerate() {
                let row = FORTY_FIFTH_ROWS[k];
                assert_eq!(
                    n > 0,
                    own.contains(&t),
                    "row {row}: its term's orders alone: {t}, {n}"
                );
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **A file pumped whole and a file laid a package at a time are one stream**:
    /// `held_orders::effects` cuts the file to its frame-0 order and pushes the
    /// rest, and every other walk pumps it. A stream is taken by frame and in
    /// order, so with the same commands of the same players it is one walk.
    #[test]
    fn the_forty_fifth_s_files_are_one_stream_pumped_or_laid() {
        for rec in (0..8).filter_map(file) {
            let whole = crate::input::Stream::pump(&rec);
            let mut head = rec.clone();
            head.packages.truncate(1);
            let mut laid = crate::input::Stream::pump(&head);
            orders_in(&rec).iter().for_each(|o| laid.push(o));
            assert!(whole.len() > 100, "{} commands", whole.len());
            assert_eq!(laid.held(), whole.held());
        }
    }

    /// What the walk is asked of each of the eight this machine has a file of: one ask
    /// a game for every reader, `game_end`'s too, so one row.
    pub(crate) fn asks() -> Vec<(usize, crate::walk::Ask)> {
        let to = |k: usize| Some(FORTY_FIFTH_PREDICTED[k].0).filter(|&f| f >= 0);
        let ask = |k| Some((k, reader::ask(&FORTY_FIFTH, k, to(k), &kinds())?));
        (0..8).filter_map(ask).collect()
    }

    /// The eight games' rows (`rondata::walk`, item 5767), each beside its place;
    /// a game this machine has no file of is left out, as the walks' tests do.
    /// **A game with no row is red**, by `wrong`.
    fn walked(wrong: &mut Vec<String>) -> Vec<(usize, Row)> {
        if crate::testenv::install().is_none() {
            return Vec::new();
        }
        let (places, asks): (Vec<usize>, Vec<_>) = asks().into_iter().unzip();
        let mut out = Vec::new();
        for (k, row) in places.into_iter().zip(reader::rows(&asks)) {
            match row {
                Ok(row) => out.push((k, row)),
                Err(why) => wrong.push(format!("{why}, of row {}", FORTY_FIFTH_ROWS[k])),
            }
        }
        out
    }

    /// What a reader says of one game's row, against row `k`'s pins.
    type Judge = fn(usize, &Row) -> Vec<String>;

    /// `judge` on every game's row.
    fn judged(judge: Judge) {
        let mut wrong = Vec::new();
        for (k, r) in walked(&mut wrong) {
            let row = FORTY_FIFTH_ROWS[k];
            let faults = judge(k, &r).into_iter();
            wrong.extend(faults.map(|why| format!("row {row}: {why}")));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The first state past the frames the arms', the gates' and the orders' tests
    /// ask of row `k`.
    fn asked_to(k: usize) -> i32 {
        match FORTY_FIFTH_PREDICTED[k].0 {
            -1 => FORTY_FIFTH_FRAMES + 1,
            last => last + 1,
        }
    }

    fn judge_end(k: usize, r: &Row) -> Vec<String> {
        let mut wrong = Vec::new();
        let e = r.ended();
        let last = e.over.map_or(-1, |o| o - 1);
        // The end's walk goes 64 frames past the close looking for ours'.
        wrong.extend(r.bounded("end", e.over.unwrap_or(FORTY_FIFTH_FRAMES + 65)));
        let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
        let want = FORTY_FIFTH_PREDICTED[k];
        if got != want {
            wrong.push(format!("{got:?}, not {want:?}"));
        }
        if e.fell != FORTY_FIFTH_FALLS[k] {
            let want = FORTY_FIFTH_FALLS[k];
            wrong.push(format!("fell {:?}, not {want:?}", e.fell));
        }
        wrong
    }

    /// [`the_forty_fifth_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_forty_fifth_s_rows_end_as_predicted() {
        judged(judge_end);
    }

    /// Row `r`'s arms by kind, in the kinds' order, each arm with its count.
    fn arms_of(r: &Row) -> Vec<(&'static str, Vec<(&str, usize)>)> {
        let mut out: Vec<(&'static str, Vec<(&str, usize)>)> = Vec::new();
        let given = r.all("arms", "arm");
        for kind in kinds() {
            let mut arms: Vec<(&str, usize)> = Vec::new();
            for l in given.iter().filter(|l| l[1] == kind) {
                match arms.iter_mut().find(|a| a.0 == l[2]) {
                    Some(a) => a.1 += 1,
                    None => arms.push((l[2], 1)),
                }
            }
            if !arms.is_empty() {
                out.push((kind, arms));
            }
        }
        out
    }

    fn judge_arms(k: usize, r: &Row) -> Vec<String> {
        let mut wrong: Vec<String> = r.bounded("arms", asked_to(k)).into_iter().collect();
        let mlrs = r.all("arms", "mlrs");
        let mlrs: Vec<i32> = mlrs.iter().map(|l| number(l[0])).collect();
        if mlrs != FORTY_FIFTH_MLRS[k] {
            wrong.push(format!("the MLRS packages are {mlrs:?}"));
        }
        let skips = r.all("arms", "skipped");
        for kind in kinds() {
            let skipped = skips.iter().filter(|l| l[1] == kind).count();
            let want = FORTY_FIFTH_SKIPS[k].iter().find(|s| s.0 == kind);
            if skipped != want.map_or(0, |s| s.1) {
                wrong.push(format!("the stream skips {skipped} {kind}"));
            }
        }
        let have = arms_of(r);
        let want = FORTY_FIFTH_ARMS[k].iter().map(|a| (a.0, a.1.to_vec()));
        let want: Vec<_> = want.collect();
        if have != want {
            let other = have.iter().find(|a| !want.contains(a));
            wrong.push(format!("its arms are not the pinned: {other:?}"));
        }
        wrong
    }

    /// [`the_forty_fifth_s_files_enter_each_kind_by_its_arm`], off the walk's rows.
    #[test]
    fn the_forty_fifth_s_rows_enter_each_kind_by_its_arm() {
        judged(judge_arms);
        let rows = walked(&mut Vec::new());
        for kind in kinds().into_iter().filter(|_| rows.len() == 8) {
            let acts = |r: &Row| {
                let arms = arms_of(r).into_iter().find(|a| a.0 == kind);
                arms.is_some_and(|a| a.1.iter().any(|a| !IDLE.contains(&a.0)))
            };
            let n = rows.iter().filter(|(_, r)| acts(r)).count();
            // The purse is [`Term::Taken`]'s, one row's.
            let least = 2 - usize::from(kind == "cheat_increase_buckets");
            assert!(n >= least, "{kind} acts on {n} files");
        }
    }

    fn judge_gates(k: usize, r: &Row) -> Vec<String> {
        let mut wrong: Vec<String> = r.bounded("gates", asked_to(k)).into_iter().collect();
        let own = format!("{:?}", FORTY_FIFTH_BESIDE[k].rule());
        let open = r.all("gates", "open");
        let (own, others): (Vec<_>, Vec<_>) = open.iter().partition(|l| l[1] == own);
        let others = others.iter().map(|l| (number(l[0]), l[1].to_owned()));
        let others: Vec<(i32, String)> = others.collect();
        let want = FORTY_FIFTH_OTHERS[k].iter();
        let want: Vec<(i32, String)> = want.map(|o| (o.0, format!("{:?}", o.1))).collect();
        if others != want {
            wrong.push(format!("another term's gate opens on {others:?}"));
        }
        let at: Vec<i32> = own.iter().map(|l| number(l[0])).collect();
        if at.is_empty() || at != FORTY_FIFTH_GATES[k] {
            wrong.push(format!("its gate opens on {at:?}"));
        }
        wrong
    }

    /// [`the_forty_fifth_s_files_open_their_gates`], off the walk's rows: the row
    /// holds every rule's openings, and the term says which are its own.
    #[test]
    fn the_forty_fifth_s_rows_open_their_gates() {
        judged(judge_gates);
    }

    fn judge_orders(k: usize, r: &Row) -> Vec<String> {
        const WORDS: [&str; 5] = ["patrol", "spared", "typed", "disband", "toggle"];
        const WHOM: [&str; 4] = ["foot", "air", "both", "nobody"];
        let mut wrong: Vec<String> = r.bounded("orders", asked_to(k)).into_iter().collect();
        let term = FORTY_FIFTH_BESIDE[k];
        let rec = file(k).expect("a row has its file");
        let base = building_part(k);
        // A package's place in the file; the frame-0 order is the first. A line
        // whose frame is not its package's names another.
        let orders = orders_in(&rec);
        let mut of = |word: &str| -> Vec<Vec<&str>> {
            let mut war = Vec::new();
            for l in r.all("orders", word) {
                let sent = number::<usize>(l[1]).checked_sub(1);
                match sent.and_then(|p| orders.get(p)) {
                    Some(o) if o.0 == number::<i32>(l[0]) => {
                        if !base.contains(o) {
                            war.push(l);
                        }
                    }
                    _ => wrong.push(format!("{word}: no such package: {l:?}")),
                }
            }
            war
        };
        let [patrols, spared, typed, disbands, toggles] = WORDS.map(&mut of);
        let (mut n, mut long) = ([0; 6], [0; 4]);
        let mut clicks = (0, 0);
        for l in &patrols {
            let round = number::<i32>(l[0]) / crate::diff::held_out::ROUND_EVERY;
            clicks = match clicks.0 == round {
                true => (round, clicks.1 + 1),
                false => (round, 1),
            };
            let Some(whom) = WHOM.iter().position(|w| *w == l[2]) else {
                wrong.push(format!("a patrol of {}", l[2]));
                continue;
            };
            if clicks.1 == 8 {
                long[whom] += 1;
                n[0] += 1;
            }
        }
        for l in &spared {
            n[1] += 1;
            if l[2..] != ["0", "2", "an enemy's building"] {
                wrong.push(format!("an attack that spares Spies: {l:?}"));
            }
        }
        for l in &typed {
            n[2] += 1;
            let ok = matches!(term, Term::Floored { at, line }
                if l[2..] == ["1", line] && number::<i32>(l[0]) >= at);
            if !ok {
                wrong.push(format!("a line typed: {l:?}"));
            }
        }
        for l in &disbands {
            match l[2] {
                "Library in a second city of its own" => n[3] += 1,
                "Farm in a city not yet assimilated" => n[4] += 1,
                other => wrong.push(format!("{}: a Disband: {other}", l[0])),
            }
        }
        for l in &toggles {
            n[5] += 1;
            let f: i32 = number(l[0]);
            if !matches!(term, Term::Taken { off, on } if f == off || f == on) {
                wrong.push(format!("{f}: the computers toggled"));
            }
        }
        if long != FORTY_FIFTH_LONG[k] {
            wrong.push(format!("long patrols {long:?}"));
        }
        let own: &[usize] = match term {
            Term::Patrolled { .. } => &[0],
            Term::Spared => &[1],
            Term::Floored { .. } => &[2],
            Term::Shelved => &[3],
            Term::Taken { .. } => &[4, 5],
            other => panic!("{other:?} is an earlier battery's"),
        };
        for (t, &n) in n.iter().enumerate() {
            if (n > 0) != own.contains(&t) {
                wrong.push(format!("its term's orders alone: {t}, {n}"));
            }
        }
        wrong
    }

    /// [`the_forty_fifth_s_files_hold_only_what_the_original_takes`], off the walk's
    /// rows: each line names its package by its place in the file, so the building
    /// human's own are left out by the file.
    #[test]
    fn the_forty_fifth_s_rows_hold_only_what_the_original_takes() {
        judged(judge_orders);
    }

    fn judge_sums(k: usize, r: &Row) -> Vec<String> {
        let score = match r.score() {
            Ok(score) => score,
            Err(why) => return vec![why],
        };
        let Some(pin) = &FORTY_FIFTH_SCORES[k] else {
            return vec!["it is taken and unpinned".to_owned()];
        };
        let last = pin.last.unwrap_or(FORTY_FIFTH_FRAMES);
        let mut wrong: Vec<String> = r.bounded("sums", last).into_iter().collect();
        let want = pin.moved.unwrap_or(pin.found);
        let (fails, drift) = crate::diff::held_out::held_verdict(&want, &score);
        for d in &drift {
            eprintln!("HELD OUT DRIFT {k}: {d} (printed, not held)");
        }
        if !fails.is_empty() {
            wrong.push(format!("{}; got {score:?}", fails.join("; ")));
        }
        wrong
    }

    /// **The handlers the original enters on the eight takes ahead of the state each
    /// row parts on** (`handlers::takes_enter`): the digest is the original's, the
    /// parting the walk's. The pins' own partings give the same.
    #[test]
    fn the_forty_fifth_s_rows_enter_the_original_s_handlers() {
        use crate::diff::handlers::{own_takes_enter, takes_enter};
        let mut wrong = Vec::new();
        let rows = walked(&mut wrong);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        if rows.len() < 8 {
            return;
        }
        let parting = |(k, r): &(usize, Row)| {
            let score = r.score().expect("a score");
            let first = score.2.iter().map(|f| f.1.0).min();
            (format!("run{}", FORTY_FIFTH.run_of(*k)), first)
        };
        let bounds: Vec<(String, Option<i32>)> = rows.iter().map(parting).collect();
        // The purse is one row's.
        let faults = |least: usize, kinds: &[&str]| {
            let mut all = takes_enter(&bounds, kinds, least, FORTY_FIFTH_HANDLERS);
            all.extend(own_takes_enter(
                &FORTY_FIFTH,
                kinds,
                least,
                FORTY_FIFTH_HANDLERS,
            ));
            all
        };
        let two: Vec<&str> = KINDS.into_iter().chain(SIX).collect();
        let mut wrong = faults(2, &two);
        wrong.extend(faults(1, &["cheat_increase_buckets"]));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The eight games' scores off the walk's rows**, each against its pin by the
    /// scorer's own verdict (`held_out::held_verdict`).
    #[test]
    fn the_forty_fifth_s_rows_score_as_pinned() {
        judged(judge_sums);
    }

    /// The handlers the original enters on the eight takes between them, each ahead
    /// of its take's parting.
    const FORTY_FIFTH_HANDLERS: usize = 50;

    /// The fields of a row no reader of the forty-fifth's turns red on, by section,
    /// word and place: the frames of the arms and of the skips, which the old tests
    /// printed and never held, a gate's own words, printed too, and the army of the
    /// fallen, which is `game_end`'s.
    const UNREAD: &[(&str, &str, usize)] = &[
        ("arms", "arm", 1),
        ("arms", "skipped", 1),
        ("end", "fell", 4),
        ("gates", "open", 3),
    ];

    /// **Each field of a row is seen red in a reader by another value in it**, on
    /// some line of some game's, or is named in [`UNREAD`]. No walk.
    #[test]
    fn every_field_of_the_forty_fifth_s_rows_is_read() {
        let all: [Judge; 5] = [judge_sums, judge_end, judge_arms, judge_gates, judge_orders];
        let mut wrong = Vec::new();
        let rows = walked(&mut wrong);
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
        let mut read = std::collections::BTreeMap::new();
        for (k, r) in &rows {
            for (at, field, other) in r.perturbed() {
                let red = read.entry((at.0, at.1, field)).or_insert(false);
                *red = *red || all.iter().any(|judge| !judge(*k, &other).is_empty());
            }
        }
        let unread = read.iter().filter(|(_, red)| !**red);
        let unread: Vec<_> = unread
            .map(|((s, w, n), _)| (s.as_str(), w.as_str(), *n))
            .collect();
        println!("READ {read:?}");
        assert!(rows.is_empty() || unread == UNREAD, "{unread:?}");
    }

    /// **The forty-fifth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2072: a soldier's ninth point, Amazon Rainforest.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2072() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[0]);
    }

    /// Row 2073 (a plane's ninth point, Nile Delta) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2073() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[1]);
    }

    /// Row 2074 (a Spy spared, Southwest Mesa) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2074() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[2]);
    }

    /// Row 2075 (a Spy spared, East Meets West) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2075() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[3]);
    }

    /// Row 2076 (Military typed to its floor, Warring States) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2076() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[4]);
    }

    /// Row 2077 (Science typed to its floor, Sea Power) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2077() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[5]);
    }

    /// Row 2078 (a Library's own Disband, Old World) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2078() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[6]);
    }

    /// Row 2079 (a Disband in a city just taken, Colonial Powers) of
    /// [`the_forty_fifth_held_out_games_score_as_pinned_row_2072`]'s eight.
    #[test]
    fn the_forty_fifth_held_out_games_score_as_pinned_row_2079() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIFTH, &[7]);
    }

    /// **The forty-fifth's line, from its pins alone.**
    #[test]
    fn the_forty_fifth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_FIFTH);
    }
}
