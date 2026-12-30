//! **Parity held out, forty-fourth: a city closed over a site, a person who
//! leads at peace, Science typed down, a captor an age ahead, on eight declared
//! lobbies** (item 5691; `docs/RECGAME.md` §279).
//!
//! No line is an earlier game's; the settings are each an earlier declared
//! battery's, but `REVEAL_MAP` 0 with a cheat and `ELIMINATION` 2 on the Huge map.
//! What is new is in the packages: the fortieth's rule
//! ([`held_orders`](super::held_orders)) with one of
//! [`Term`](super::held_gates::Term)'s last four beside it, two rows a term.
//!
//! **Each of the four rules was run in the original first** (DECISIONS 217 §3), and
//! a row stands here because its walk opened the term's gate
//! ([`FORTY_FOURTH_GATES`]). DECISIONS 217 §2 asks that it be a state the file
//! meets; two of the four are read off an act of ours' (§279.1: the city's close,
//! the handover). What each is expected to part on is §279.3's.
//!
//! **Declared with its mint** (DECISIONS 197 §4), and taken by the driver.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::LobbyPage;
use super::held_forty_third::OPEN_ROW0;
use super::held_gates::Term;
use super::held_orders::Beside;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two ([`FORTY_FOURTH_BESIDE`]).
pub(crate) const FORTY_FOURTH_PAGES: [LobbyPage; 8] = [
    // Amazon Rainforest.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 3, 3],
        breaks: None,
    },
    // Sea Power.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 20),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 2, 2, 3, 3, 0],
        breaks: None,
    },
    // Southwest Mesa, seed 12340, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 4),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 4),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: None,
    },
    // Amazon Rainforest, seed 12350, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 4),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 3),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 0, 1, 2, 3, 3, 2, 1],
        breaks: None,
    },
    // Old World, with no ally's sight but by Mathematics.
    LobbyPage {
        sets: &[
            ("REVEAL_MAP", 0),
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 2, 3, 3, 2, 1, 0],
        breaks: None,
    },
    // East Meets West.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 19),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
    // Old World, a lost capital a defeat.
    LobbyPage {
        sets: &[
            ("ELIMINATION", 2),
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 4),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
        breaks: None,
    },
    // Colonial Powers, a lost capital a defeat.
    LobbyPage {
        sets: &[
            ("ELIMINATION", 2),
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 17),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 4),
        ],
        teams: &[0, 1, 1, 2, 0, 3, 3, 2],
        breaks: None,
    },
];

/// **Each lobby's `(int)seed`**: the turn on a leading person is asked from
/// `(seed % 10 + 25) * 900` (`Leader::diplomacy@006bc950:1087`), so a seed ending
/// in 0 opens it on 22,500 where the batteries' 12345 opens past the file.
pub(crate) const FORTY_FOURTH_SEEDS: [u32; 8] =
    [12345, 12345, 12340, 12350, 12345, 12345, 12345, 12345];

/// **What each lobby's human sends beside the fortieth's orders**, the term.
pub(super) const FORTY_FOURTH_BESIDE: [Term; 8] = [
    Term::Sited,
    Term::Sited,
    Term::AtPeace {
        off: 3_630,
        on: 20_430,
    },
    Term::AtPeace {
        off: 3_630,
        on: 20_430,
    },
    Term::Typed { at: 12_202 },
    Term::Typed { at: 12_202 },
    Term::Ahead {
        off: 3_630,
        on: 20_430,
    },
    Term::Ahead {
        off: 3_630,
        on: 20_430,
    },
];

/// **A lobby's row is `GATE_ROW0 + k`**, `k` its place in
/// [`FORTY_FOURTH_PAGES`]: the eight after the forty-third's block at
/// [`OPEN_ROW0`]. The row names a game's file (`item5691-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const GATE_ROW0: usize = OPEN_ROW0 + 8;

/// **The forty-fourth's rows**: [`GATE_ROW0`] plus each lobby's place.
pub(crate) const FORTY_FOURTH_ROWS: [usize; 8] = [2064, 2065, 2066, 2067, 2068, 2069, 2070, 2071];

/// The forty-fourth battery's label.
pub(crate) const FORTY_FOURTH_LABEL: &str = "Parity held out, forty-fourth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTY_FOURTH_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_FOURTH_SIDES: [(&str, i32); 8] = [
    ("ppapppp", 0),
    ("ppppppa", 3),
    ("apppppp", 0),
    ("apppppp", 0),
    ("ppppppa", 0),
    ("pppappp", 3),
    ("pappppp", 0),
    ("pppappp", 4),
];

/// The forty-fourth's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_FOURTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_FOURTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTY_FOURTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2064
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2065
    (-1, 0b0000_0000, 0b0100_1000, -1, 0),  // row 2066
    (-1, 0b0000_0000, 0b0001_0000, -1, 0),  // row 2067
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2068
    (-1, 0b0000_0000, 0b0000_0000, -1, -1), // row 2069
    (-1, 0b0000_0000, 0b0100_0000, -1, 2),  // row 2070
    (-1, 0b0000_0000, 0b0000_0100, -1, 0),  // row 2071
];

/// **Each defeat of [`FORTY_FOURTH_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_FOURTH_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2064
    &[],
    // row 2065
    &[],
    // row 2066
    &[(3, 0, 0), (6, 0, 0)],
    // row 2067
    &[(4, 0, 1)],
    // row 2068
    &[],
    // row 2069
    &[],
    // row 2070
    &[(6, 2, 0)],
    // row 2071
    &[(2, 0, 0)],
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_FOURTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_FOURTH_ARMS: [Arms; 8] = [
    // row 2064
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 35)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 6)]),
        (
            "launch_patrol",
            &[("no plane ready", 23), ("a plane sent", 9)],
        ),
        ("flight", &[("no plane ready", 29), ("a plane sent", 3)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 22)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 4)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 4)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 16)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 5)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 18)],
        ),
    ],
    // row 2065
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 11)]),
        (
            "launch_patrol",
            &[("no plane ready", 26), ("a plane sent", 6)],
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
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 6)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 27)],
        ),
    ],
    // row 2066
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 34), ("formed", 1)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 35)],
        ),
        ("attack_ground", &[("the ground arm", 31)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 20)]),
        (
            "launch_patrol",
            &[("no plane ready", 26), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 29)]),
        ("treaty", &[("asked", 27)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 26)]),
        ("demand_tribute", &[("offered", 9)]),
        ("clear_tributes", &[("the record cleared", 9)]),
        ("clear_all", &[("the record cleared", 9)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 32), ("an ally's army sent", 2)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 4)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 16),
                ("the siege walks up, the rest guards", 13),
            ],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
    // row 2067
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 35)],
        ),
        ("attack_ground", &[("the ground arm", 28)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 10)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 28)]),
        ("treaty", &[("asked", 27)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 26)]),
        ("demand_tribute", &[("offered", 9)]),
        ("clear_tributes", &[("the record cleared", 9)]),
        ("clear_all", &[("the record cleared", 9)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 3)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 22), ("nobody sent", 12)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        ("siege_attack", &[("the siege attacks, the rest guards", 2)]),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
    // row 2068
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
            &[("no plane ready", 27), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 32)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 23)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 5)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 22)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 7)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 11),
                ("the siege walks up, the rest guards", 11),
                ("the whole group attacks", 1),
                ("nobody ordered", 1),
            ],
        ),
    ],
    // row 2069
    &[
        ("patrol", &[("a patrol given", 33), ("the air arm", 1)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 32),
                ("formed", 1),
                ("not formed", 1),
            ],
        ),
        ("halt", &[("every order dropped", 34)]),
        (
            "attack_ground",
            &[("the ground arm", 26), ("nobody ordered", 4)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 26), ("a plane sent", 6)],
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
        ("scramble", &[("a plane sent", 7), ("no plane ready", 1)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 10),
                ("the whole group attacks", 3),
            ],
        ),
    ],
    // row 2070
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 34), ("formed", 1)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 35)],
        ),
        ("attack_ground", &[("the ground arm", 31)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 18)]),
        (
            "launch_patrol",
            &[("no plane ready", 25), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 27), ("a plane sent", 2)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 26)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        ("declare", &[("war", 4)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 31), ("nobody sent", 2)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 4)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 13),
                ("the siege walks up, the rest guards", 6),
            ],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
    // row 2071
    &[
        ("patrol", &[("a patrol given", 34)]),
        ("form", &[("formed, the patrol kept", 31), ("formed", 3)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 34)],
        ),
        ("attack_ground", &[("the ground arm", 29)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 8)]),
        (
            "launch_patrol",
            &[("no plane ready", 23), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 25), ("a plane sent", 2)]),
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
        ("ping", &[("an ally's army sent", 34), ("nobody sent", 2)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 37)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 26)],
        ),
        ("cheat_increase_buckets", &[("the purse changed", 39)]),
    ],
];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: the frame a city
/// closes over a site, a computer's pass over a person who leads and is at peace
/// with it, the typed line's, the frame a leader falls to a captor an age ahead.
/// As declared. No gate reads whether ours has the rule, so a landing that builds
/// one leaves it open.
#[cfg(test)]
const FORTY_FOURTH_GATES: [&[i32]; 8] = [
    &[12427, 14492, 18728], // row 2064
    &[14520, 16942, 20815], // row 2065
    &[22912, 23552],        // row 2066
    &[22912],               // row 2067
    &[12202],               // row 2068
    &[12202],               // row 2069
    &[14842],               // row 2070
    &[13679],               // row 2071
];

/// **The frames another term's rule opens on**, by
/// [`Gate`](super::held_gates::Gate)'s `beside`: every watcher is shown every
/// file since item 5709 (`docs/RECGAME.md` §284.1). Row 2066 parted on the first
/// of its own, 10,265, which the declaration's one watcher a row passed over.
/// Behind the war its gate declares, a computer passes over slot 0 at war with it
/// too, on rows 2066 and 2067: the forty-third's rule, built (item 5687), which no
/// pin read until item 5726 took the file's name out of the watcher.
#[cfg(test)]
const FORTY_FOURTH_OTHERS: [&[(i32, super::held_gates::Rule)]; 8] = {
    use super::held_gates::Rule::{Ahead, Leads, Razed};
    [
        &[(12427, Razed), (14492, Razed), (18728, Razed)], // row 2064
        &[(14520, Razed), (16942, Razed)],                 // row 2065
        &[(10265, Ahead), (23424, Leads), (23936, Leads)], // row 2066
        &[(23296, Leads), (23424, Leads), (23936, Leads)], // row 2067
        &[],                                               // row 2068
        &[],                                               // row 2069
        &[],                                               // row 2070
        &[],                                               // row 2071
    ]
};

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_FOURTH_MLRS: [&[i32]; 8] = [
    &[], // row 2064
    &[], // row 2065
    &[], // row 2066
    &[], // row 2067
    &[], // row 2068
    &[], // row 2069
    &[], // row 2070
    &[], // row 2071
];

/// The packages our stream does not act on, by kind, a row: none of the rule's
/// kinds. The typed line of rows 2068 and 2069 is obeyed since item 5707, a
/// `chat` and no kind of [`FORTY_FOURTH_ARMS`]' (`docs/RECGAME.md` §282).
#[cfg(test)]
const FORTY_FOURTH_SKIPS: [&[(&str, usize)]; 8] = [
    // row 2064
    &[],
    // row 2065
    &[],
    // row 2066
    &[],
    // row 2067
    &[],
    // row 2068
    &[],
    // row 2069: on 18,900 and 19,500, units dead by then; the row is whole
    &[("attack_ground", 2)],
    // row 2070
    &[],
    // row 2071
    &[],
];

/// **The forty-fourth's rows, as declared** (item 5691, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=44`.
pub(crate) const HELD_OUT_FORTY_FOURTH: [HeldOut; 8] = [
    HeldOut {
        row: 2064,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xe77d2933c05d0975,
    },
    HeldOut {
        row: 2065,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x3f9f6ba6535fca9b,
    },
    HeldOut {
        row: 2066,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12340; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x94e64f4b55876fe6,
    },
    HeldOut {
        row: 2067,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12350; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 3; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x91543ab515e1d5c1,
    },
    HeldOut {
        row: 2068,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 0; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf11e1daa0088c1e4,
    },
    HeldOut {
        row: 2069,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0024092dbeb4048a,
    },
    HeldOut {
        row: 2070,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 2; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5294a10bb4d35554,
    },
    HeldOut {
        row: 2071,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 17; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 2; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x032dfb0e5bcb5797,
    },
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_FOURTH_HUMANS: &[Builds] = &[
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 15096, y: 58776 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 12192, y: 56928 },
                },
                square: [
                    sim::Pos { x: 15096, y: 56376 },
                    sim::Pos { x: 12696, y: 56376 },
                    sim::Pos { x: 12696, y: 58776 },
                    sim::Pos { x: 15096, y: 58776 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 16416, y: 53664 })),
            Some((415, sim::Pos { x: 16416, y: 60192 })),
            Some((416, sim::Pos { x: 11808, y: 52320 })),
            Some((417, sim::Pos { x: 12768, y: 55968 })),
            Some((418, sim::Pos { x: 13728, y: 57888 })),
            Some((419, sim::Pos { x: 11616, y: 55776 })),
            Some((420, sim::Pos { x: 12768, y: 58080 })),
            Some((421, sim::Pos { x: 16608, y: 57312 })),
            Some((423, sim::Pos { x: 11808, y: 57888 })),
            Some((423, sim::Pos { x: 11232, y: 56928 })),
            Some((424, sim::Pos { x: 12576, y: 55008 })),
            Some((425, sim::Pos { x: 15264, y: 56928 })),
            Some((426, sim::Pos { x: 13152, y: 59040 })),
            Some((434, sim::Pos { x: 17760, y: 60192 })),
            Some((437, sim::Pos { x: 14112, y: 58848 })),
            Some((437, sim::Pos { x: 15264, y: 55968 })),
            Some((437, sim::Pos { x: 15264, y: 57888 })),
            Some((438, sim::Pos { x: 12192, y: 59040 })),
            Some((525, sim::Pos { x: 14112, y: 55200 })),
            Some((526, sim::Pos { x: 10848, y: 57888 })),
            Some((527, sim::Pos { x: 11616, y: 54816 })),
            Some((528, sim::Pos { x: 13152, y: 60000 })),
            Some((531, sim::Pos { x: 15840, y: 54624 })),
            Some((527, sim::Pos { x: 12576, y: 54048 })),
            Some((520, sim::Pos { x: 11232, y: 58848 })),
            Some((525, sim::Pos { x: 10272, y: 56928 })),
            Some((531, sim::Pos { x: 16416, y: 58656 })),
            Some((531, sim::Pos { x: 16800, y: 55392 })),
            Some((531, sim::Pos { x: 13728, y: 60960 })),
            Some((531, sim::Pos { x: 14688, y: 60960 })),
            Some((531, sim::Pos { x: 17376, y: 58464 })),
            Some((531, sim::Pos { x: 8928, y: 58656 })),
            Some((534, sim::Pos { x: 17760, y: 57312 })),
            Some((534, sim::Pos { x: 15648, y: 52704 })),
            Some((534, sim::Pos { x: 17376, y: 54432 })),
            Some((414, sim::Pos { x: 11616, y: 53472 })),
            Some((414, sim::Pos { x: 15456, y: 53664 })),
            Some((414, sim::Pos { x: 11616, y: 61536 })),
            Some((414, sim::Pos { x: 15648, y: 61152 })),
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
            Some((420, sim::Pos { x: 55968, y: 21600 })),
            Some((421, sim::Pos { x: 54240, y: 16608 })),
            Some((423, sim::Pos { x: 57888, y: 21792 })),
            Some((423, sim::Pos { x: 55008, y: 20640 })),
            Some((424, sim::Pos { x: 56928, y: 17952 })),
            Some((425, sim::Pos { x: 59040, y: 20064 })),
            Some((426, sim::Pos { x: 55968, y: 17952 })),
            Some((437, sim::Pos { x: 59040, y: 21024 })),
            Some((437, sim::Pos { x: 55008, y: 18720 })),
            Some((437, sim::Pos { x: 55008, y: 21600 })),
            Some((437, sim::Pos { x: 58848, y: 21984 })),
            Some((438, sim::Pos { x: 57312, y: 22752 })),
            Some((524, sim::Pos { x: 58080, y: 19296 })),
            Some((526, sim::Pos { x: 54048, y: 20640 })),
            Some((527, sim::Pos { x: 55392, y: 22560 })),
            Some((528, sim::Pos { x: 56928, y: 16992 })),
            Some((529, sim::Pos { x: 60000, y: 20064 })),
            Some((531, sim::Pos { x: 53088, y: 17184 })),
            Some((531, sim::Pos { x: 61536, y: 18720 })),
            Some((531, sim::Pos { x: 58848, y: 15648 })),
            Some((527, sim::Pos { x: 55008, y: 17760 })),
            Some((531, sim::Pos { x: 59808, y: 15648 })),
            Some((531, sim::Pos { x: 60960, y: 16608 })),
            Some((531, sim::Pos { x: 60768, y: 15648 })),
            Some((531, sim::Pos { x: 52512, y: 24480 })),
            Some((531, sim::Pos { x: 61344, y: 24480 })),
            Some((534, sim::Pos { x: 58272, y: 22944 })),
            Some((534, sim::Pos { x: 55968, y: 16992 })),
            Some((534, sim::Pos { x: 60000, y: 21024 })),
            Some((414, sim::Pos { x: 53088, y: 16224 })),
            Some((417, sim::Pos { x: 54048, y: 18720 })),
            Some((417, sim::Pos { x: 54048, y: 21600 })),
            Some((417, sim::Pos { x: 53664, y: 19680 })),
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 55608, y: 54168 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 55200, y: 52896 },
                },
                square: [
                    sim::Pos { x: 55608, y: 51768 },
                    sim::Pos { x: 58008, y: 51768 },
                    sim::Pos { x: 58008, y: 54168 },
                    sim::Pos { x: 55608, y: 54168 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 59424, y: 56352 })),
            Some((415, sim::Pos { x: 59232, y: 49632 })),
            Some((417, sim::Pos { x: 57312, y: 53088 })),
            Some((418, sim::Pos { x: 55200, y: 51936 })),
            Some((419, sim::Pos { x: 56928, y: 51168 })),
            Some((420, sim::Pos { x: 56736, y: 54240 })),
            Some((423, sim::Pos { x: 57696, y: 54048 })),
            Some((424, sim::Pos { x: 54240, y: 53088 })),
            Some((425, sim::Pos { x: 56160, y: 55200 })),
            Some((437, sim::Pos { x: 54240, y: 54048 })),
            Some((424, sim::Pos { x: 55200, y: 55200 })),
            Some((425, sim::Pos { x: 57120, y: 55200 })),
            Some((426, sim::Pos { x: 58656, y: 53088 })),
            Some((437, sim::Pos { x: 58656, y: 54048 })),
            Some((437, sim::Pos { x: 54240, y: 55008 })),
            Some((437, sim::Pos { x: 58080, y: 55008 })),
            Some((437, sim::Pos { x: 53280, y: 53088 })),
            Some((438, sim::Pos { x: 57120, y: 50208 })),
            Some((524, sim::Pos { x: 57504, y: 52128 })),
            Some((527, sim::Pos { x: 53280, y: 54048 })),
            Some((527, sim::Pos { x: 56736, y: 56160 })),
            Some((531, sim::Pos { x: 60192, y: 50592 })),
            Some((531, sim::Pos { x: 60768, y: 51744 })),
            Some((531, sim::Pos { x: 60768, y: 54432 })),
            Some((531, sim::Pos { x: 57504, y: 57696 })),
            Some((534, sim::Pos { x: 57696, y: 56160 })),
            Some((531, sim::Pos { x: 60384, y: 55392 })),
            Some((531, sim::Pos { x: 58464, y: 57312 })),
            Some((531, sim::Pos { x: 58272, y: 48672 })),
            Some((531, sim::Pos { x: 60192, y: 49632 })),
            Some((531, sim::Pos { x: 60384, y: 56352 })),
            Some((531, sim::Pos { x: 59424, y: 57312 })),
            Some((534, sim::Pos { x: 59616, y: 53280 })),
            Some((534, sim::Pos { x: 53280, y: 55008 })),
            Some((534, sim::Pos { x: 59040, y: 55008 })),
            Some((414, sim::Pos { x: 51552, y: 51744 })),
            Some((414, sim::Pos { x: 59232, y: 48672 })),
            Some((414, sim::Pos { x: 60384, y: 57312 })),
            Some((414, sim::Pos { x: 60192, y: 48672 })),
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
                    scout_to: sim::Pos { x: 40248, y: 23448 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 43104, y: 23520 },
                },
                square: [
                    sim::Pos { x: 40248, y: 25848 },
                    sim::Pos { x: 42648, y: 25848 },
                    sim::Pos { x: 42648, y: 23448 },
                    sim::Pos { x: 40248, y: 23448 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 39840, y: 19104 })),
            Some((415, sim::Pos { x: 46368, y: 19104 })),
            Some((416, sim::Pos { x: 46368, y: 25632 })),
            Some((417, sim::Pos { x: 44256, y: 22176 })),
            Some((418, sim::Pos { x: 44064, y: 23520 })),
            Some((419, sim::Pos { x: 43680, y: 19872 })),
            Some((420, sim::Pos { x: 44256, y: 21216 })),
            Some((423, sim::Pos { x: 42144, y: 23904 })),
            Some((423, sim::Pos { x: 45024, y: 23136 })),
            Some((423, sim::Pos { x: 43104, y: 24480 })),
            Some((424, sim::Pos { x: 45216, y: 22176 })),
            Some((425, sim::Pos { x: 40992, y: 22560 })),
            Some((426, sim::Pos { x: 42528, y: 20256 })),
            Some((434, sim::Pos { x: 38496, y: 23136 })),
            Some((437, sim::Pos { x: 41184, y: 23520 })),
            Some((437, sim::Pos { x: 45216, y: 21216 })),
            Some((437, sim::Pos { x: 45024, y: 24096 })),
            Some((438, sim::Pos { x: 42144, y: 24864 })),
            Some((525, sim::Pos { x: 42336, y: 22368 })),
            Some((526, sim::Pos { x: 40032, y: 22368 })),
            Some((527, sim::Pos { x: 41184, y: 24480 })),
            Some((528, sim::Pos { x: 46176, y: 22368 })),
            Some((531, sim::Pos { x: 47712, y: 21024 })),
            Some((527, sim::Pos { x: 40992, y: 20256 })),
            Some((520, sim::Pos { x: 40416, y: 21408 })),
            Some((525, sim::Pos { x: 44064, y: 24480 })),
            Some((527, sim::Pos { x: 45984, y: 23328 })),
            Some((527, sim::Pos { x: 42720, y: 19296 })),
            Some((531, sim::Pos { x: 47712, y: 23712 })),
            Some((531, sim::Pos { x: 41760, y: 26976 })),
            Some((531, sim::Pos { x: 47328, y: 20064 })),
            Some((531, sim::Pos { x: 47328, y: 24672 })),
            Some((532, sim::Pos { x: 40224, y: 23520 })),
            Some((534, sim::Pos { x: 46176, y: 21408 })),
            Some((534, sim::Pos { x: 45600, y: 20256 })),
            Some((414, sim::Pos { x: 41760, y: 17760 })),
            Some((414, sim::Pos { x: 44448, y: 26976 })),
            Some((414, sim::Pos { x: 40224, y: 18144 })),
            Some((414, sim::Pos { x: 45408, y: 26976 })),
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
            Some((417, sim::Pos { x: 60768, y: 28128 })),
            Some((418, sim::Pos { x: 59808, y: 26016 })),
            Some((419, sim::Pos { x: 60384, y: 31584 })),
            Some((420, sim::Pos { x: 61728, y: 25824 })),
            Some((420, sim::Pos { x: 59808, y: 28320 })),
            Some((421, sim::Pos { x: 63456, y: 30432 })),
            Some((423, sim::Pos { x: 61728, y: 28320 })),
            Some((423, sim::Pos { x: 60768, y: 25056 })),
            Some((424, sim::Pos { x: 60768, y: 29088 })),
            Some((425, sim::Pos { x: 59808, y: 25056 })),
            Some((426, sim::Pos { x: 61728, y: 24864 })),
            Some((437, sim::Pos { x: 61920, y: 26784 })),
            Some((437, sim::Pos { x: 58848, y: 27936 })),
            Some((437, sim::Pos { x: 58848, y: 25824 })),
            Some((437, sim::Pos { x: 62688, y: 25824 })),
            Some((438, sim::Pos { x: 59808, y: 29280 })),
            Some((524, sim::Pos { x: 62688, y: 27936 })),
            Some((526, sim::Pos { x: 58848, y: 28896 })),
            Some((527, sim::Pos { x: 58848, y: 24864 })),
            Some((528, sim::Pos { x: 60768, y: 24096 })),
            Some((529, sim::Pos { x: 63840, y: 26976 })),
            Some((530, sim::Pos { x: 60768, y: 30048 })),
            Some((531, sim::Pos { x: 56160, y: 25632 })),
            Some((531, sim::Pos { x: 56544, y: 24672 })),
            Some((527, sim::Pos { x: 62688, y: 24864 })),
            Some((527, sim::Pos { x: 57888, y: 27360 })),
            Some((531, sim::Pos { x: 56544, y: 23712 })),
            Some((531, sim::Pos { x: 57120, y: 22752 })),
            Some((531, sim::Pos { x: 56160, y: 22752 })),
            Some((532, sim::Pos { x: 59808, y: 24096 })),
            Some((532, sim::Pos { x: 63648, y: 26016 })),
            Some((533, sim::Pos { x: 63648, y: 27936 })),
            Some((534, sim::Pos { x: 61728, y: 23904 })),
            Some((414, sim::Pos { x: 62112, y: 31584 })),
            Some((414, sim::Pos { x: 58464, y: 31200 })),
            Some((414, sim::Pos { x: 65376, y: 22368 })),
            Some((417, sim::Pos { x: 57888, y: 28320 })),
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
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 55608, y: 45720 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 56736, y: 44448 },
                },
                square: [
                    sim::Pos { x: 55608, y: 43320 },
                    sim::Pos { x: 58008, y: 43320 },
                    sim::Pos { x: 58008, y: 45720 },
                    sim::Pos { x: 55608, y: 45720 },
                ],
            },
            crew: &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 54240, y: 41568 })),
            Some((415, sim::Pos { x: 53088, y: 43296 })),
            Some((417, sim::Pos { x: 58080, y: 43680 })),
            Some((418, sim::Pos { x: 58848, y: 44832 })),
            Some((419, sim::Pos { x: 58272, y: 47136 })),
            Some((420, sim::Pos { x: 57696, y: 45792 })),
            Some((420, sim::Pos { x: 58656, y: 45792 })),
            Some((421, sim::Pos { x: 53472, y: 47328 })),
            Some((423, sim::Pos { x: 56736, y: 46176 })),
            Some((423, sim::Pos { x: 59040, y: 43296 })),
            Some((424, sim::Pos { x: 55584, y: 45024 })),
            Some((425, sim::Pos { x: 59616, y: 45792 })),
            Some((426, sim::Pos { x: 58272, y: 42336 })),
            Some((434, sim::Pos { x: 53088, y: 40224 })),
            Some((437, sim::Pos { x: 55776, y: 43488 })),
            Some((437, sim::Pos { x: 55776, y: 45984 })),
            Some((437, sim::Pos { x: 57312, y: 47136 })),
            Some((438, sim::Pos { x: 59232, y: 46752 })),
            Some((524, sim::Pos { x: 56736, y: 43104 })),
            Some((526, sim::Pos { x: 59232, y: 42336 })),
            Some((527, sim::Pos { x: 60000, y: 43296 })),
            Some((528, sim::Pos { x: 56352, y: 47136 })),
            Some((529, sim::Pos { x: 57696, y: 40800 })),
            Some((531, sim::Pos { x: 54240, y: 40608 })),
            Some((532, sim::Pos { x: 60576, y: 45792 })),
            Some((534, sim::Pos { x: 55392, y: 46944 })),
            Some((534, sim::Pos { x: 56928, y: 48096 })),
            Some((534, sim::Pos { x: 54240, y: 42720 })),
            Some((417, sim::Pos { x: 54240, y: 44256 })),
            Some((417, sim::Pos { x: 59616, y: 41376 })),
            Some((418, sim::Pos { x: 59808, y: 44640 })),
            Some((418, sim::Pos { x: 54816, y: 45984 })),
            Some((418, sim::Pos { x: 60192, y: 46752 })),
            Some((418, sim::Pos { x: 60960, y: 43680 })),
            Some((418, sim::Pos { x: 60384, y: 42336 })),
            Some((418, sim::Pos { x: 61536, y: 44640 })),
            Some((418, sim::Pos { x: 61536, y: 45600 })),
            Some((418, sim::Pos { x: 54432, y: 46944 })),
            Some((418, sim::Pos { x: 61152, y: 46752 })),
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

/// **The wars of the forty-fourth**, row for row with [`FORTY_FOURTH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_FOURTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((925, 0x4bc7f291c1e0bd8b)), // row 2064
    Some((988, 0x1aa7dfc2600f93db)), // row 2065
    Some((847, 0x93518f3eeb8fbe3c)), // row 2066
    Some((795, 0xe1bc47cbcf7d4093)), // row 2067
    Some((791, 0x9ff6adfbe8c7ad24)), // row 2068
    Some((809, 0xec6fd1bbaaa8ada3)), // row 2069
    Some((839, 0x10b327f2c0a1668f)), // row 2070
    Some((816, 0x5ef6b6d692d81b4c)), // row 2071
];

/// **The forty-fourth's pins**, row for row with [`FORTY_FOURTH_ROWS`]: none is
/// taken yet. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_FOURTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run3008: row 2064
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 13798, 24001, 24001, 24001, 24001,
            ],
            first: &[("leaders", (12427, Some(471651197), 3840136060))],
            over: None,
        },
        // Item 5708: 12,427 -> 18,729 -> whole. The close takes the Farm's site
        // out of `num_queued`, and the price reads the word; on 18,729 a finished
        // Farm left in no city stops paying, food 704 -> 544 (run3025).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3009: row 2065
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 17023, 24001, 24001, 24001, 24001,
            ],
            first: &[("leaders", (14520, Some(1811158020), 887231491))],
            over: None,
        },
        // Item 5708: 14,520 -> whole, over its three gates.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3010: row 2066
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 10265, 24001, 24001, 24001, 24001, 24001, 10265, 24001, 24001, 24001, 23589,
            ],
            first: &[
                ("builds", (10265, Some(994233852), 722980351)),
                ("leaders", (10265, Some(3896953434), 3896691290)),
                ("world", (23589, Some(3347703393), 725674328)),
            ],
            over: None,
        },
        // Item 5706 (`docs/RECGAME.md` §281): a trainer handed to a captor an
        // age ahead is made again as the captor's newest,
        // (10,265 → 23,589), and a Merchant killed as it packs leaves its square
        // blocked (`world`, 23,589 → whole).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3011: row 2067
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
    // run3012: row 2068
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12203, 12203, 24001, 17782, 12309, 12280, 12258, 12203, 12265, 24001, 21256, 12209,
            ],
            first: &[
                ("units", (12203, Some(4199472740), 866573912)),
                ("builds", (12203, Some(1086568129), 4125144727)),
                ("ammo", (12258, Some(2494831778), 3339458899)),
                ("deaths", (12285, Some(2315577004), 3514811578)),
                ("groups", (12280, Some(3542917986), 791585757)),
                ("guys", (12258, Some(4154828775), 395544483)),
                ("leaders", (12203, Some(1304793954), 2268827142)),
                ("cities", (12203, Some(2041360403), 464171015)),
                ("goods", (13154, Some(1503575878), 1500692293)),
                ("world", (12209, Some(9108866), 951713131)),
            ],
            over: None,
        },
        // Item 5707 (`docs/RECGAME.md` §282): the typed line is obeyed, and a
        // technology lost writes the ally byte and owes the border pass.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3013: row 2069
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                12203, 12203, 24001, 15445, 15212, 15186, 15186, 12203, 15299, 24001, 13000, 12211,
            ],
            first: &[
                ("units", (12203, Some(2143976171), 1379957471)),
                ("builds", (12203, Some(3089497492), 988740970)),
                ("ammo", (15186, Some(292122762), 3142086638)),
                ("deaths", (15212, Some(1134566775), 1143217531)),
                ("groups", (15186, Some(2857196436), 2183224413)),
                ("guys", (15186, Some(1911491895), 1367124802)),
                ("leaders", (12203, Some(2453387691), 1525265457)),
                ("cities", (15201, Some(2634265562), 2487923673)),
                ("goods", (12249, Some(2762806583), 2745505078)),
                ("world", (12211, Some(1000981500), 3904357371)),
            ],
            over: None,
        },
        // Item 5707 (§282): the same, to 18,161; then the second half of a
        // split takes the facing of a parent it has emptied.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3014: row 2070
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 14842, 24001, 24001, 24001, 24001, 24001, 14842, 24001, 24001, 24001, 24001,
            ],
            first: &[
                ("builds", (14842, Some(1154918349), 3675301852)),
                ("leaders", (14842, Some(3607927078), 3606616358)),
            ],
            over: None,
        },
        // Item 5706 (`docs/RECGAME.md` §281): a trainer handed to a captor an
        // age ahead is made again as the captor's newest.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run3015: row 2071
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 13679, 24001, 24001, 24001, 24001, 24001, 13679, 24001, 24001, 24001, 24001,
            ],
            first: &[
                ("builds", (13679, Some(1625722234), 3618803084)),
                ("leaders", (13679, Some(1116173456), 1114600592)),
            ],
            over: None,
        },
        // Item 5706 (`docs/RECGAME.md` §281): a trainer handed to a captor an
        // age ahead is made again as the captor's newest.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// The battery's line, off its pins.
pub(crate) const FORTY_FOURTH_LINE: (usize, usize) = super::held_out::line_of(&FORTY_FOURTH_SCORES);

/// **The forty-fourth battery**, a `Battery` from its declaration. Row `k` is
/// `run3008 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
pub(crate) const FORTY_FOURTH: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_FOURTH_LABEL,
    item: 5691,
    run: 3008,
    runs: &[],
    items: &[],
    table: &HELD_OUT_FORTY_FOURTH,
    scores: &FORTY_FOURTH_SCORES,
    scores_name: "FORTY_FOURTH_SCORES",
    line: FORTY_FOURTH_LINE,
    frames: FORTY_FOURTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_gates::{Gate, Rule, TYPED, sent_on};
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_rows::{Field, Held, Kinds, Skips, packages};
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
            teams: FORTY_FOURTH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_FOURTH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        let mut c = page_with(d, 0, &sets, &fours(k))?;
        c.seed = FORTY_FOURTH_SEEDS[k];
        Ok(c)
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_FOURTH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_FOURTH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-fourth declaration** (item 5691, before any file): each row
    /// is [`GATE_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_FOURTH_EXTENTS`]' square with [`FORTY_FOURTH_SIDES`]; and the
    /// building human is [`FORTY_FOURTH_HUMANS`]'. `RON_HELD_OUT_PRINT=44`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_fourth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| GATE_ROW0 + k).collect();
        assert_eq!(rows, FORTY_FOURTH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_FOURTH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "44");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_FOURTH_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            want.seed = FORTY_FOURTH_SEEDS[k];
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in FORTY_FOURTH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                *FORTY_FOURTH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_FOURTH_ROUND_LAST)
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
                (FORTY_FOURTH_EXTENTS[k], FORTY_FOURTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_FOURTH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_FOURTH[k];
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
                FORTY_FOURTH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_FOURTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_FOURTH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(
            &FORTY_FOURTH_HUMANS[k],
            FORTY_FOURTH_ROUND_LAST,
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
            "item{}-row{:03}-{FORTY_FOURTH_FRAMES}.rcx",
            FORTY_FOURTH.item_of(k),
            FORTY_FOURTH_ROWS[k]
        )
    }

    /// **The forty-fourth's files are minted**: opt-in by
    /// `RON_FORTY_FOURTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTY_FOURTH_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_FOURTH_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_fourth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_FOURTH_DRAFTS"),
            std::env::var_os("RON_FORTY_FOURTH_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_FOURTH_DRAFTS and RON_FORTY_FOURTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let only = std::env::var("RON_FORTY_FOURTH_ROWS").unwrap_or_default();
        let named =
            |k: &usize| only.is_empty() || only.contains(&FORTY_FOURTH_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_FOURTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_FOURTH_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_FOURTH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_FOURTH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_FOURTH_ROUND_LAST,
                FORTY_FOURTH_PAGES[k].breaks,
                Some(Beside::Opens(FORTY_FOURTH_BESIDE[k])),
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_FOURTH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_FOURTH_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?} first on {:?}",
                    e.kind, e.first, e.skipped, e.arms, e.firsts
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_FOURTH_FRAMES)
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
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_FOURTH, k) else {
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

    /// **The forty-fourth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its seed and its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_FOURTH_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_fourth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTY_FOURTH.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            let declared = held.players.iter();
            let want: Vec<[i64; 6]> = declared.map(|p| KEYS.map(|key| field(p, key))).collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            assert_eq!(
                rec.seed, FORTY_FOURTH_SEEDS[k],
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
                FORTY_FOURTH_WARS[k],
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
            let want = matches!(FORTY_FOURTH_BESIDE[k], Term::Lodged { .. });
            assert_eq!(
                breaks.len(),
                usize::from(want),
                "row {row}: the alliances ended by an order: {breaks:?}"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTY_FOURTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_FOURTH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)), and each leader that falls
    /// does as [`FORTY_FOURTH_FALLS`] says.
    #[test]
    fn the_forty_fourth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_FOURTH, k, FORTY_FOURTH_FRAMES)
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
            if got != FORTY_FOURTH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_FOURTH_ROWS[k], FORTY_FOURTH_PREDICTED[k]
                ));
            }
            println!("FALLS {k} &{:?},", e.fell);
            if e.fell != FORTY_FOURTH_FALLS[k] {
                wrong.push(format!(
                    "row {}: fell {:?}, not {:?}",
                    FORTY_FOURTH_ROWS[k], e.fell, FORTY_FOURTH_FALLS[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_FOURTH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one acts on two files or more, and
    /// the stream delivers each but [`FORTY_FOURTH_SKIPS`].
    #[test]
    fn the_forty_fourth_s_files_enter_each_kind_by_its_arm() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FOURTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FOURTH_FRAMES);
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
            let row = FORTY_FOURTH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            let mut skipped: Vec<(&str, usize)> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_FOURTH_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                if e.skipped > 0 {
                    skipped.push((kind, e.skipped));
                }
                println!("FIRSTS {k} {kind} {:?} {:?}", e.arms, e.firsts);
                let skips = FORTY_FOURTH_SKIPS[k].iter().find(|s| s.0 == kind);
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
            if have != FORTY_FOURTH_ARMS[k] {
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
    /// [`FORTY_FOURTH_GATES`], read off the file played back. A row whose gate
    /// never opens would say nothing of its term.
    #[test]
    fn the_forty_fourth_s_files_open_their_gates() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let opens = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FOURTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FOURTH_FRAMES);
            let mut gate = Gate::of(FORTY_FOURTH_BESIDE[k]);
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
            let row = FORTY_FOURTH_ROWS[k];
            for (f, what) in &open {
                println!("OPEN {k} {f}: {what}");
            }
            for (f, whose, what) in &beside {
                println!("BESIDE {k} {f} {whose:?}: {what}");
            }
            let others: Vec<(i32, Rule)> = beside.iter().map(|b| (b.0, b.1)).collect();
            println!("OTHERS {k} &{others:?}, // row {row}");
            if others != FORTY_FOURTH_OTHERS[k] {
                wrong.push(format!(
                    "row {row}: another term's gate opens on {others:?}"
                ));
            }
            let at: Vec<i32> = open.iter().map(|o| o.0).collect();
            println!("GATES {k} &{at:?}, // row {row}");
            if at.is_empty() || at != FORTY_FOURTH_GATES[k] {
                wrong.push(format!("row {row}: its gate opens on {at:?}"));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Every order of a term is one the original takes**: a Disband at one
    /// finished city that is no capital, which the package's own tests pass
    /// (`Group::action_queue_up@006fdbb0`), with a site in it the close takes out;
    /// the computers off from the term's one frame to its other; and the cheat's
    /// line, once. The terms keep to their rows. **The window refuses that Disband**
    /// (`GroupOut::validate_disband@0070a4a0`): the site it counts is the term.
    #[test]
    fn the_forty_fourth_s_files_hold_only_what_the_original_takes() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let sent = |&k: &usize| {
            let row = FORTY_FOURTH_ROWS[k];
            let term = FORTY_FOURTH_BESIDE[k];
            let rec = file(k)?;
            let base = building_part(k);
            let mut orders = orders_in(&rec);
            orders.retain(|o| !base.contains(o));
            let last = Some(FORTY_FOURTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FOURTH_FRAMES);
            let mut n = [0; 3];
            play(&loaded, &rec, last, |f, s| {
                for (_, _, cmds) in orders.iter().filter(|o| o.0 == f) {
                    match cmds.as_slice() {
                        [Command::CheatAiToggle] => {
                            n[1] += 1;
                            let (Term::AtPeace { off, on } | Term::Ahead { off, on }) = term else {
                                panic!("row {row}, {f}: the computers toggled");
                            };
                            assert!(f == off || f == on, "row {row}, {f}: a toggle");
                        }
                        [Command::Chat { text, bits, .. }] if text.starts_with("CHEAT") => {
                            n[2] += 1;
                            assert_eq!((text.as_str(), *bits), (TYPED, 1), "row {row}, {f}");
                            assert_eq!(term, Term::Typed { at: f }, "row {row}: the line's frame");
                        }
                        [
                            Command::Group { objects, .. },
                            Command::QueueUp { unit, .. },
                        ] if *unit == sim::cities::queue_disband::DISBAND => {
                            n[0] += 1;
                            let [o] = objects[..] else {
                                panic!("row {row}, {f}: a Disband of {objects:?}");
                            };
                            let b = s.building_by_o(0, o).expect("the city's building");
                            assert!(s.building_is_city(b), "row {row}, {f}: no city");
                            assert!(s.city_disband_refused(b), "row {row}, {f}: no member");
                            let mut all = s.cities.cities.iter();
                            let c = all.find(|c| c.alive && c.building == b).expect("a city");
                            assert!(!c.capital, "row {row}, {f}: the capital");
                            assert!(!s.disband_refused(&[b]), "row {row}, {f}: refused");
                        }
                        _ => {}
                    }
                }
            });
            Some(n)
        };
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some(n) = n else { continue };
            println!("SENT {k} {n:?}: Disbands, toggles, lines");
            let own = match FORTY_FOURTH_BESIDE[k] {
                Term::Sited => 0,
                Term::AtPeace { .. } | Term::Ahead { .. } => 1,
                Term::Typed { .. } => 2,
                other => panic!("{other:?} is the forty-third's"),
            };
            for (t, &n) in n.iter().enumerate() {
                let row = FORTY_FOURTH_ROWS[k];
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
        battery: &FORTY_FOURTH,
        predicted: &FORTY_FOURTH_PREDICTED,
        falls: Some(&FORTY_FOURTH_FALLS),
        arms: &FORTY_FOURTH_ARMS,
        skips: Skips::Count(&FORTY_FOURTH_SKIPS),
        mlrs: &FORTY_FOURTH_MLRS,
        kinds: Kinds::LATER,
        once: &[],
        also: &["raze"],
        gates: judge_gates,
        orders: judge_orders,
    };

    /// [`the_forty_fourth_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_forty_fourth_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// [`the_forty_fourth_s_files_enter_each_kind_by_its_arm`], off the walk's rows.
    #[test]
    fn the_forty_fourth_s_rows_enter_each_kind_by_its_arm() {
        HELD.enter_each_kind();
    }

    fn judge_gates(k: usize, r: &Row) -> Vec<String> {
        let own = FORTY_FOURTH_BESIDE[k].rule();
        HELD.opens((k, r), own, FORTY_FOURTH_GATES[k], FORTY_FOURTH_OTHERS[k])
    }

    /// [`the_forty_fourth_s_files_open_their_gates`], off the walk's rows: the
    /// row's own rule's openings and every other's.
    #[test]
    fn the_forty_fourth_s_rows_open_their_gates() {
        HELD.judged(judge_gates);
    }

    fn judge_orders(k: usize, r: &Row) -> Vec<String> {
        let mut wrong = HELD.bounded(k, r, "orders");
        let term = FORTY_FOURTH_BESIDE[k];
        let rec = file(k).expect("a row has its file");
        let (orders, base) = (orders_in(&rec), building_part(k));
        let mut of = |word| packages(r, ("orders", word), &orders, &base, &mut wrong);
        let [razes, toggles, typed] = ["raze", "toggle", "typed"].map(&mut of);
        for l in &razes {
            // The window refuses it for the site it counts, and the package's own
            // tests do not.
            if !matches!(l[2..], ["a city", _, "refused", "taken"]) {
                wrong.push(format!("a Disband: {l:?}"));
            }
        }
        for l in &toggles {
            let f: i32 = number(l[0]);
            let ok = matches!(term, Term::AtPeace { off, on } | Term::Ahead { off, on }
                if f == off || f == on);
            if !ok {
                wrong.push(format!("{f}: the computers toggled"));
            }
        }
        for l in &typed {
            let at = Term::Typed { at: number(l[0]) };
            if l[2..] != ["1", TYPED] || term != at {
                wrong.push(format!("a line typed: {l:?}"));
            }
        }
        let own = match term {
            Term::Sited => 0,
            Term::AtPeace { .. } | Term::Ahead { .. } => 1,
            Term::Typed { .. } => 2,
            other => panic!("{other:?} is the forty-third's"),
        };
        let n = [razes.len(), toggles.len(), typed.len()];
        for (t, &n) in n.iter().enumerate() {
            if (n > 0) != (t == own) {
                wrong.push(format!("its term's orders alone: {t}, {n}"));
            }
        }
        wrong
    }

    /// [`the_forty_fourth_s_files_hold_only_what_the_original_takes`], off the
    /// walk's rows.
    #[test]
    fn the_forty_fourth_s_rows_hold_only_what_the_original_takes() {
        HELD.judged(judge_orders);
    }

    /// The fields of a row no reader of the forty-fourth's turns red on: the
    /// forty-fifth's four, the building human's one plain Disband, and how many
    /// members live in a razed city, which the forty-third's asks.
    const UNREAD: &[Field] = &[
        ("arms", "arm", 1),
        ("arms", "skipped", 1),
        ("end", "fell", 4),
        ("gates", "open", 3),
        ("orders", "disband", 1),
        ("orders", "disband", 2),
        ("orders", "disband", 3),
        ("orders", "raze", 4),
    ];

    /// [`Held::every_field_is_read`].
    #[test]
    fn every_field_of_the_forty_fourth_s_rows_is_read() {
        HELD.every_field_is_read(UNREAD);
    }

    /// **The forty-fourth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2064: a site in a closing city, Amazon Rainforest.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2064() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[0]);
    }

    /// Row 2065 (a site in a closing city, Sea Power) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2065() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[1]);
    }

    /// Row 2066 (the person leads at peace, Southwest Mesa) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2066() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[2]);
    }

    /// Row 2067 (the person leads at peace, Amazon Rainforest) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2067() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[3]);
    }

    /// Row 2068 (Science typed down, Old World, `REVEAL_MAP` 0) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2068() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[4]);
    }

    /// Row 2069 (Science typed down, East Meets West) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2069() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[5]);
    }

    /// Row 2070 (the captor an age ahead, Old World) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2070() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[6]);
    }

    /// Row 2071 (the captor an age ahead, Colonial Powers) of
    /// [`the_forty_fourth_held_out_games_score_as_pinned_row_2064`]'s eight.
    #[test]
    fn the_forty_fourth_held_out_games_score_as_pinned_row_2071() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FOURTH, &[7]);
    }

    /// **The forty-fourth's line, from its pins alone.**
    #[test]
    fn the_forty_fourth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_FOURTH);
    }
}
