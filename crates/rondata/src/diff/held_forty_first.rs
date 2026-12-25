//! **Parity held out, forty-first: no ally's sight, team style 7, a person's
//! orders at difficulty 3 and up, and World Government held, on eight
//! declared lobbies** (item 5622; `docs/RECGAME.md` §248).
//!
//! The rule is the fortieth's ([`held_orders`](super::held_orders), 24 kinds
//! and the break a lobby may set), whole and unchanged. What is new is the
//! lobbies': no declared game before these played `REVEAL_MAP` 0, `TEAM_STYLE`
//! 7, a person's orders at `DIFFICULTY` 3 or more, or a World Government
//! gained to an effect (DECISIONS 213 §4). **Computers research it
//! themselves** from `STARTING_TECHNOLOGY` 8 on `STARTING_RESOURCES` 8, and the
//! building human queues it too, so the rule gives no order for it.
//!
//! **Ours is known to be wrong on some of this**, and what each row is
//! expected to part on is `docs/RECGAME.md` §248.3's.
//!
//! **Declared with its mint** (DECISIONS 197 §4), and taken by a pass: lobby
//! `k` is row [`LIMIT_ROW0`]` + k`, run `run2954` plus `k`. Each file is played
//! back in ours to [`FORTY_FIRST_PREDICTED`], and each kind by the arm it
//! enters ([`FORTY_FIRST_ARMS`]); what World Government does in it is
//! `FORTY_FIRST_GOVERNS`.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_fortieth::BREAK_ROW0;
use super::held_fortieth::LobbyPage;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The lobbies chosen**, each term on two or more: rows 2040 and 2041
/// `REVEAL_MAP` 0, 2042 and 2043 `TEAM_STYLE` 7 without and with a seat on no
/// team, 2044, 2045 and 2047 `DIFFICULTY` 3 to 5, and 2044, 2046 and 2047 a
/// World Government gained. `WONDERWIN` 12 and `POPWIN` 12 are "No Wonder
/// Victory" and "No Territory Victory", read under `VICTORY` 0: they keep a
/// game going past its first holder. `breaks` is set on one lobby alone.
pub(crate) const FORTY_FIRST_PAGES: [LobbyPage; 8] = [
    // New World, at peace beyond the pair.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("REVEAL_MAP", 0),
            ("MAP_STYLE", 16),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
        breaks: None,
    },
    // African Watering Hole, the ally broken with.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("REVEAL_MAP", 0),
            ("MAP_STYLE", 11),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 1, 0, 2, 2, 1],
        breaks: Some(7),
    },
    // East Indies, every seat on a team.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 7),
            ("MAP_STYLE", 18),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 0, 2, 3, 3, 2],
        breaks: None,
    },
    // Mediterranean, seats 4 and 5 on none.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 7),
            ("MAP_STYLE", 12),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 8, 8, 2, 2],
        breaks: None,
    },
    // Warring States, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 3),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 0, 0, 0, 0, 1, 1, 1],
        breaks: None,
    },
    // British Isles.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 22),
            ("DIFFICULTY", 5),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 4),
        ],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
        breaks: None,
    },
    // Colonial Powers, no wonder nor territory victory.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 17),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
            ("WONDERWIN", 12),
            ("POPWIN", 12),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 0, 1],
        breaks: None,
    },
    // Himalayas, the wonder victory on.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 9),
            ("DIFFICULTY", 4),
            ("STARTING_RESOURCES", 8),
            ("STARTING_TECHNOLOGY", 8),
        ],
        teams: &[0, 0, 0, 0, 0, 1, 1, 1],
        breaks: None,
    },
];

/// **A lobby's row is `LIMIT_ROW0 + k`**, `k` its place in
/// [`FORTY_FIRST_PAGES`]: the eight after the fortieth's block at
/// [`BREAK_ROW0`]. The row names a game's file (`item5622-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const LIMIT_ROW0: usize = BREAK_ROW0 + 8;

/// **The forty-first's rows**: [`LIMIT_ROW0`] plus each lobby's place.
pub(crate) const FORTY_FIRST_ROWS: [usize; 8] = [2040, 2041, 2042, 2043, 2044, 2045, 2046, 2047];

/// The forty-first battery's label.
pub(crate) const FORTY_FIRST_LABEL: &str = "Parity held out, forty-first";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90, and
/// New World's 100.
const FORTY_FIRST_EXTENTS: [i32; 8] = [100, 90, 90, 90, 90, 90, 90, 90];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTY_FIRST_SIDES: [(&str, i32); 8] = [
    ("apppppp", 3),
    ("papappp", 0),
    ("wwawwww", 3),
    ("awwwwww", 1),
    ("aaaappp", 2),
    ("aaapppp", 3),
    ("ppappap", 4),
    ("aaaappp", 0),
];

/// The forty-first's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTY_FIRST_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTY_FIRST_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk: item 5623's ally sight took row 2040
/// 12,335 -> 12,334, and row 2041 from no end to 16,060, slots 1, 3 and 7 the
/// winners by the wonder, each the original's own last frame.
pub(crate) const FORTY_FIRST_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (12_334, 0b1100_0000, 0b0011_1111, 1, 5), // row 2040
    (16_060, 0b1000_1010, 0b0111_0101, 1, 5), // row 2041
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2042, 11,957 to item 5631
    (15_373, 0b1100_0000, 0b0011_1111, 1, 5), // row 2043, 12,587 to item 5631
    (-1, 0b0000_0000, 0b0001_0000, -1, 0),    // row 2044
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),   // row 2045
    (-1, 0b0000_0000, 0b0011_0000, -1, 0),    // row 2046, 22,800 to item 5633
    (6_890, 0b0001_1111, 0b1110_0000, 1, 5),  // row 2047
];

/// **Each defeat of [`FORTY_FIRST_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor (item 5623). **Ours' word**:
/// no take prints a defeat's captor or type, and `FORTY_FIRST_PREDICTED` holds the lowest
/// loser's type alone.
#[cfg(test)]
const FORTY_FIRST_FALLS: [&[(usize, i32, i32)]; 8] = [
    // row 2040
    &[
        (0, 5, -1),
        (1, 5, -1),
        (2, 5, -1),
        (3, 5, -1),
        (4, 5, -1),
        (5, 5, -1),
    ],
    // row 2041
    &[(0, 5, -1), (2, 5, -1), (4, 5, -1), (5, 5, -1), (6, 5, -1)],
    // row 2042, whose six fell on 11,957 to item 5631
    &[],
    // row 2043
    &[
        (0, 5, -1),
        (1, 5, -1),
        (2, 5, -1),
        (3, 5, -1),
        (4, 5, -1),
        (5, 5, -1),
    ],
    // row 2044
    &[(4, 0, 6)],
    // row 2045
    &[],
    // row 2046
    &[(4, 0, 6), (5, 0, 6)],
    // row 2047
    &[(5, 5, -1), (6, 5, -1), (7, 5, -1)],
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_FIRST_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_FIRST_ARMS: [Arms; 8] = [
    // row 2040
    &[
        ("patrol", &[("a patrol given", 17)]),
        ("form", &[("formed, the patrol kept", 17)]),
        ("halt", &[("every order dropped", 17)]),
        ("attack_ground", &[("the ground arm", 18)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("nobody ordered", 1)]),
        ("launch_patrol", &[("no plane ready", 13)]),
        ("flight", &[("no plane ready", 13)]),
        ("treaty", &[("asked", 14)]),
        ("tribute", &[("offered", 5)]),
        ("accept", &[("committed", 13)]),
        ("demand_tribute", &[("offered", 5)]),
        ("clear_tributes", &[("the record cleared", 5)]),
        ("clear_all", &[("the record cleared", 5)]),
        ("propose_attack", &[("asked", 4)]),
        (
            "reject",
            &[("withdrawn, code 0", 4), ("refused, code 2", 4)],
        ),
        ("declare", &[("war", 5)]),
        ("chat_set", &[("a status changed", 19)]),
        ("ping", &[("an ally's army sent", 17)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("no plane ready", 3)]),
        ("stop_spell", &[("a cast stopped", 19)]),
        ("siege_attack", &[("the siege attacks, the rest guards", 8)]),
    ],
    // row 2041
    &[
        ("patrol", &[("a patrol given", 13), ("the air arm", 10)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 13),
                ("not formed", 8),
                ("formed", 2),
            ],
        ),
        ("halt", &[("every order dropped", 23)]),
        (
            "attack_ground",
            &[
                ("the ground arm", 18),
                ("nobody ordered", 4),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 3), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 5)]),
        ("trade", &[("a route given", 5)]),
        (
            "launch_patrol",
            &[("no plane ready", 16), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 17), ("a plane sent", 3)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 6)]),
        ("accept", &[("committed", 18)]),
        ("demand_tribute", &[("offered", 7)]),
        ("clear_tributes", &[("the record cleared", 7)]),
        ("clear_all", &[("the record cleared", 7)]),
        ("propose_attack", &[("asked", 6)]),
        (
            "reject",
            &[("withdrawn, code 0", 6), ("refused, code 2", 6)],
        ),
        ("declare", &[("war", 6), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 26)]),
        ("ping", &[("an ally's army sent", 23)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 2), ("no plane ready", 4)]),
        ("stop_spell", &[("a cast stopped", 25)]),
        (
            "siege_attack",
            &[
                ("the whole group attacks", 2),
                ("the siege attacks, the rest guards", 8),
            ],
        ),
    ],
    // row 2042, to 24,000 (11,957 to item 5631)
    &[
        ("patrol", &[("a patrol given", 18), ("the air arm", 17)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 16),
                ("formed", 3),
                ("not formed", 16),
            ],
        ),
        ("halt", &[("every order dropped", 32), ("an order kept", 3)]),
        (
            "attack_ground",
            &[
                ("the ground arm", 17),
                ("nobody ordered", 17),
                ("the air arm", 2),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 16), ("nobody ordered", 6)]),
        (
            "launch_patrol",
            &[("no plane ready", 29), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 32)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 24)]),
        ("propose_attack", &[("asked", 5)]),
        (
            "reject",
            &[("withdrawn, code 0", 10), ("refused, code 2", 10)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 1), ("an ally's army sent", 18)]),
        ("eject_all", &[("the garrison sent out", 5)]),
        ("scramble", &[("a plane sent", 3), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 34), ("no cast stopped", 4)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 3),
                ("the whole group attacks", 8),
                ("nobody ordered", 14),
            ],
        ),
    ],
    // row 2043, walked again from the original's own start (item 5630): the
    // file's orders keep the places the mint gave them
    &[
        ("patrol", &[("nobody ordered", 3), ("a patrol given", 19)]),
        ("form", &[("formed", 3), ("formed, the patrol kept", 19)]),
        ("halt", &[("every order dropped", 18), ("an order kept", 4)]),
        ("attack_ground", &[("nobody ordered", 23)]),
        ("alarm", &[("the bell", 3), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 4)]),
        ("trade", &[("a route given", 4), ("nobody ordered", 4)]),
        ("launch_patrol", &[("no plane ready", 18)]),
        ("flight", &[("no plane ready", 18)]),
        ("treaty", &[("asked", 12)]),
        ("tribute", &[("offered", 6)]),
        ("accept", &[("committed", 17)]),
        ("propose_attack", &[("asked", 5)]),
        (
            "reject",
            &[("withdrawn, code 0", 6), ("refused, code 2", 6)],
        ),
        ("chat_set", &[("a status changed", 24)]),
        ("ping", &[("an ally's army sent", 19)]),
        (
            "eject_all",
            &[("nobody inside", 1), ("the garrison sent out", 2)],
        ),
        ("scramble", &[("no plane ready", 7)]),
        ("stop_spell", &[("a cast stopped", 24)]),
        ("siege_attack", &[("nobody ordered", 9)]),
    ],
    // row 2044
    &[
        ("patrol", &[("a patrol given", 36)]),
        ("form", &[("formed", 3), ("formed, the patrol kept", 34)]),
        ("halt", &[("every order dropped", 37)]),
        ("attack_ground", &[("the ground arm", 34)]),
        ("alarm", &[("the bell", 6), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 19)]),
        (
            "launch_patrol",
            &[("no plane ready", 11), ("a plane sent", 10)],
        ),
        ("flight", &[("no plane ready", 16), ("a plane sent", 5)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 29)]),
        ("propose_attack", &[("asked", 10)]),
        (
            "reject",
            &[("withdrawn, code 0", 10), ("refused, code 2", 10)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 38)]),
        ("eject_all", &[("the garrison sent out", 5)]),
        ("scramble", &[("a plane sent", 9)]),
        ("stop_spell", &[("a cast stopped", 36)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 22),
                ("the siege walks up, the rest guards", 12),
            ],
        ),
    ],
    // row 2045
    &[
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 9)]),
        ("treaty", &[("asked", 25)]),
        ("tribute", &[("offered", 7)]),
        ("accept", &[("committed", 16), ("refused", 7)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 8), ("refused, code 2", 8)],
        ),
        ("declare", &[("refused", 7)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 29)]),
        ("eject_all", &[("the garrison sent out", 5)]),
        ("stop_spell", &[("a cast stopped", 38)]),
    ],
    // row 2046, to 24,000 (22,800 to item 5633)
    &[
        ("patrol", &[("a patrol given", 7), ("the air arm", 29)]),
        (
            "form",
            &[
                ("formed", 3),
                ("formed, the patrol kept", 7),
                ("not formed", 27),
            ],
        ),
        ("halt", &[("every order dropped", 37)]),
        ("attack_ground", &[("the ground arm", 35)]),
        ("alarm", &[("the bell", 4), ("the all-clear", 3)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 26), ("nobody ordered", 12)]),
        (
            "launch_patrol",
            &[("no plane ready", 29), ("a plane sent", 6)],
        ),
        ("flight", &[("no plane ready", 30), ("a plane sent", 5)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 27)]),
        ("demand_tribute", &[("offered", 1)]),
        ("clear_tributes", &[("the record cleared", 1)]),
        ("clear_all", &[("the record cleared", 1)]),
        ("propose_attack", &[("asked", 9)]),
        (
            "reject",
            &[
                ("withdrawn, code 0", 9),
                ("refused, code 2", 9),
                ("refused, code 2, no proposal", 1),
            ],
        ),
        ("chat_set", &[("a status changed", 37)]),
        ("ping", &[("an ally's army sent", 37)]),
        (
            "eject_all",
            &[("the garrison sent out", 3), ("nobody inside", 3)],
        ),
        ("scramble", &[("a plane sent", 6), ("no plane ready", 2)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 35),
                ("nobody ordered", 1),
            ],
        ),
    ],
    // row 2047
    &[
        ("patrol", &[("a patrol given", 9)]),
        ("form", &[("formed", 1), ("formed, the patrol kept", 9)]),
        ("halt", &[("every order dropped", 10)]),
        ("attack_ground", &[("the ground arm", 8)]),
        ("alarm", &[("the bell", 1), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 2)]),
        ("trade", &[("a route given", 11)]),
        (
            "launch_patrol",
            &[("no plane ready", 4), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 5), ("a plane sent", 3)]),
        ("treaty", &[("asked", 5)]),
        ("tribute", &[("offered", 2)]),
        ("accept", &[("committed", 8)]),
        ("propose_attack", &[("asked", 3)]),
        (
            "reject",
            &[("withdrawn, code 0", 3), ("refused, code 2", 3)],
        ),
        ("chat_set", &[("a status changed", 10)]),
        ("ping", &[("an ally's army sent", 10)]),
        ("scramble", &[("a plane sent", 4)]),
        ("stop_spell", &[("a cast stopped", 10)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 8),
                ("the siege walks up, the rest guards", 1),
            ],
        ),
    ],
];

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_FIRST_MLRS: [&[i32]; 8] = [
    &[], // row 2040
    &[], // row 2041
    &[], // row 2042
    &[], // row 2043
    &[
        1760, 2360, 2960, 3560, 4160, 4760, 5360, 5960, 6560, 7160, 8960, 9560, 10160, 10760,
        11360, 11960, 12560, 13160, 13760, 14360, 14960, 15560, 16160, 16760, 17360, 17960, 18560,
        19160, 19760, 20960, 21560, 22160, 22760, 23360,
    ], // row 2044
    &[], // row 2045
    &[
        1760, 2360, 2960, 3560, 4160, 4760, 5360, 5960, 6560, 7160, 7760, 8360, 8960, 9560, 10160,
        10760, 11360, 11960, 12560, 13160, 13760, 14360, 14960, 15560, 16160, 16760, 17360, 17960,
        18560, 19160, 19760, 20360, 20960, 21560, 22160, 22760,
    ], // row 2046
    &[1760, 2360, 2960, 3560, 4160, 4760, 5360, 5960, 6560], // row 2047
];

/// The packages our stream cannot act on, by kind, a row: none at the mint,
/// whose walk is the file's; a rule that moves a walk leaves some (item 5623's,
/// on row 2040).
#[cfg(test)]
const FORTY_FIRST_SKIPS: [&[(&str, usize)]; 8] = [
    &[("launch_patrol", 5), ("flight", 5), ("scramble", 2)], // row 2040, item 5623
    &[],
    &[("trade", 2)], // row 2042, item 5631
    &[
        ("patrol", 3),
        ("form", 3),
        ("halt", 3),
        ("attack_ground", 9),
        ("launch_patrol", 18),
        ("flight", 18),
        ("scramble", 7),
        ("siege_attack", 2),
    ], // row 2043, items 5630 and 5631
    &[],
    &[],
    &[("eject_all", 1)], // row 2046, item 5633
    &[],
];

/// **The first orders the rule names on row 2043's start now** (item 5630):
/// the scout's point, the builder and the farm. Its file was minted on the
/// start ours built before team style 7's turns (`docs/START.md` §2.2), seat 0
/// on the fourth start cell and not the fifth, and is not minted again
/// (DECISIONS 214 §3), so [`FORTY_FIRST_HUMANS`] and [`FORTY_FIRST_WARS`] read
/// the file and this reads the rule.
#[cfg(test)]
const ROW_2043_RULED: Scripted = Scripted {
    scout: 0,
    scout_to: sim::Pos { x: 8184, y: 47256 },
    capital: 2000,
    builder: 13,
    farm_at: sim::Pos { x: 6240, y: 44448 },
};

/// **The forty-first's rows, as declared** (item 5622, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=41`.
pub(crate) const HELD_OUT_FORTY_FIRST: [HeldOut; 8] = [
    HeldOut {
        row: 2040,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 16; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 0; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x022628a9d1ca49fa,
    },
    HeldOut {
        row: 2041,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 11; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 0; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x1ef4b428ff5b4538,
    },
    HeldOut {
        row: 2042,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 7; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xdd826182c45d099e,
    },
    HeldOut {
        row: 2043,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 7; MAP_STYLE 12; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 8; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 8; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x0f5dc9869d723c86,
    },
    HeldOut {
        row: 2044,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 8; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xf2624ab001ab78a9,
    },
    HeldOut {
        row: 2045,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 22; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 5; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x5bc8d7857fd693a2,
    },
    HeldOut {
        row: 2046,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 17; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 8; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 12; SCORE_GOAL 4; POPWIN 12; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 0; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x718ba17a053fbcfa,
    },
    HeldOut {
        row: 2047,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 9; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 8; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x905716e2ee4938d6,
    },
];

/// **The building human each file's start gave**, printed with the table: what
/// the rule names on each start still, but on row 2043's
/// (`ROW_2043_RULED`).
pub(crate) const FORTY_FIRST_HUMANS: &[Builds] = &[
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 10488, y: 48792 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 6048, y: 50016 },
                },
                square: [
                    sim::Pos { x: 10488, y: 46392 },
                    sim::Pos { x: 8088, y: 46392 },
                    sim::Pos { x: 8088, y: 48792 },
                    sim::Pos { x: 10488, y: 48792 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 10272, y: 46752 })),
            Some((415, sim::Pos { x: 10272, y: 53280 })),
            Some((416, sim::Pos { x: 11616, y: 48672 })),
            Some((417, sim::Pos { x: 6624, y: 49056 })),
            Some((418, sim::Pos { x: 5664, y: 49056 })),
            Some((419, sim::Pos { x: 6816, y: 50976 })),
            Some((420, sim::Pos { x: 5856, y: 50976 })),
            Some((421, sim::Pos { x: 10464, y: 48864 })),
            Some((423, sim::Pos { x: 8160, y: 48864 })),
            Some((423, sim::Pos { x: 5088, y: 50016 })),
            Some((424, sim::Pos { x: 6432, y: 48096 })),
            Some((425, sim::Pos { x: 7392, y: 47904 })),
            Some((426, sim::Pos { x: 9312, y: 50016 })),
            Some((434, sim::Pos { x: 3744, y: 53472 })),
            Some((437, sim::Pos { x: 9120, y: 49056 })),
            Some((437, sim::Pos { x: 4896, y: 50976 })),
            Some((437, sim::Pos { x: 5472, y: 48096 })),
            Some((438, sim::Pos { x: 8352, y: 47904 })),
            Some((525, sim::Pos { x: 7968, y: 50592 })),
            Some((526, sim::Pos { x: 6432, y: 47136 })),
            Some((527, sim::Pos { x: 9696, y: 50976 })),
            Some((531, sim::Pos { x: 9312, y: 47328 })),
            Some((531, sim::Pos { x: 5472, y: 46560 })),
            Some((531, sim::Pos { x: 10272, y: 47712 })),
            Some((531, sim::Pos { x: 11616, y: 50016 })),
            Some((525, sim::Pos { x: 5664, y: 51936 })),
            Some((527, sim::Pos { x: 7392, y: 46944 })),
            Some((527, sim::Pos { x: 3936, y: 50592 })),
            Some((531, sim::Pos { x: 11232, y: 47712 })),
            Some((531, sim::Pos { x: 11232, y: 53280 })),
            Some((531, sim::Pos { x: 11040, y: 54240 })),
            Some((414, sim::Pos { x: 6432, y: 46176 })),
            Some((414, sim::Pos { x: 9312, y: 53280 })),
            Some((414, sim::Pos { x: 2976, y: 50016 })),
            Some((414, sim::Pos { x: 4512, y: 46560 })),
            Some((414, sim::Pos { x: 11616, y: 50976 })),
            Some((414, sim::Pos { x: 11616, y: 51936 })),
            Some((414, sim::Pos { x: 10080, y: 45792 })),
            Some((417, sim::Pos { x: 4320, y: 51936 })),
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
                    scout_to: sim::Pos { x: 57144, y: 26520 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 61920, y: 25440 },
                },
                square: [
                    sim::Pos { x: 57144, y: 28920 },
                    sim::Pos { x: 59544, y: 28920 },
                    sim::Pos { x: 59544, y: 26520 },
                    sim::Pos { x: 57144, y: 26520 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 57504, y: 22176 })),
            Some((415, sim::Pos { x: 64032, y: 28704 })),
            Some((416, sim::Pos { x: 63840, y: 21984 })),
            Some((417, sim::Pos { x: 60768, y: 26592 })),
            Some((418, sim::Pos { x: 59808, y: 26592 })),
            Some((419, sim::Pos { x: 59424, y: 28704 })),
            Some((420, sim::Pos { x: 61920, y: 26400 })),
            Some((423, sim::Pos { x: 62112, y: 24480 })),
            Some((423, sim::Pos { x: 59424, y: 24096 })),
            Some((423, sim::Pos { x: 58656, y: 25440 })),
            Some((424, sim::Pos { x: 62880, y: 25440 })),
            Some((425, sim::Pos { x: 60768, y: 27552 })),
            Some((426, sim::Pos { x: 61728, y: 27360 })),
            Some((437, sim::Pos { x: 60384, y: 23712 })),
            Some((437, sim::Pos { x: 61920, y: 23520 })),
            Some((437, sim::Pos { x: 62880, y: 26400 })),
            Some((437, sim::Pos { x: 59808, y: 27552 })),
            Some((438, sim::Pos { x: 58464, y: 24480 })),
            Some((525, sim::Pos { x: 63072, y: 24480 })),
            Some((526, sim::Pos { x: 59424, y: 23136 })),
            Some((527, sim::Pos { x: 62688, y: 27360 })),
            Some((528, sim::Pos { x: 60768, y: 22368 })),
            Some((529, sim::Pos { x: 57696, y: 25440 })),
            Some((527, sim::Pos { x: 62880, y: 23520 })),
            Some((520, sim::Pos { x: 58080, y: 26400 })),
            Some((525, sim::Pos { x: 58464, y: 23520 })),
            Some((526, sim::Pos { x: 63840, y: 25440 })),
            Some((527, sim::Pos { x: 61728, y: 22560 })),
            Some((528, sim::Pos { x: 60768, y: 28512 })),
            Some((531, sim::Pos { x: 59424, y: 20832 })),
            Some((531, sim::Pos { x: 56160, y: 24096 })),
            Some((531, sim::Pos { x: 56160, y: 26784 })),
            Some((532, sim::Pos { x: 61728, y: 28320 })),
            Some((534, sim::Pos { x: 63840, y: 26400 })),
            Some((534, sim::Pos { x: 59808, y: 22176 })),
            Some((414, sim::Pos { x: 65376, y: 26784 })),
            Some((414, sim::Pos { x: 58464, y: 21216 })),
            Some((414, sim::Pos { x: 56544, y: 23136 })),
            Some((414, sim::Pos { x: 56544, y: 27744 })),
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
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((525, sim::Pos { x: 21600, y: 59616 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((414, sim::Pos { x: 17568, y: 62304 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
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
                    scout_to: sim::Pos { x: 23544, y: 66456 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 20448, y: 65760 },
                },
                square: [
                    sim::Pos { x: 23544, y: 64056 },
                    sim::Pos { x: 21144, y: 64056 },
                    sim::Pos { x: 21144, y: 66456 },
                    sim::Pos { x: 23544, y: 66456 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 16800, y: 67872 })),
            Some((415, sim::Pos { x: 23136, y: 61152 })),
            Some((416, sim::Pos { x: 23712, y: 67680 })),
            Some((417, sim::Pos { x: 21408, y: 65376 })),
            Some((418, sim::Pos { x: 19296, y: 64608 })),
            Some((419, sim::Pos { x: 18720, y: 62112 })),
            Some((420, sim::Pos { x: 18720, y: 65568 })),
            Some((421, sim::Pos { x: 21984, y: 68064 })),
            Some((423, sim::Pos { x: 18720, y: 63264 })),
            Some((423, sim::Pos { x: 22176, y: 64416 })),
            Some((424, sim::Pos { x: 21408, y: 66336 })),
            Some((425, sim::Pos { x: 22368, y: 65376 })),
            Some((426, sim::Pos { x: 17760, y: 65568 })),
            Some((437, sim::Pos { x: 20448, y: 62688 })),
            Some((437, sim::Pos { x: 19488, y: 66528 })),
            Some((437, sim::Pos { x: 18528, y: 66528 })),
            Some((437, sim::Pos { x: 17760, y: 63456 })),
            Some((438, sim::Pos { x: 17376, y: 64608 })),
            Some((525, sim::Pos { x: 21024, y: 63840 })),
            Some((526, sim::Pos { x: 20064, y: 61536 })),
            Some((527, sim::Pos { x: 22368, y: 66336 })),
            Some((531, sim::Pos { x: 21408, y: 60000 })),
            Some((531, sim::Pos { x: 15648, y: 62688 })),
            Some((527, sim::Pos { x: 22752, y: 63456 })),
            Some((520, sim::Pos { x: 21024, y: 67296 })),
            Some((525, sim::Pos { x: 21408, y: 62112 })),
            Some((527, sim::Pos { x: 23136, y: 64416 })),
            Some((531, sim::Pos { x: 22368, y: 60192 })),
            Some((531, sim::Pos { x: 15840, y: 67680 })),
            Some((531, sim::Pos { x: 23328, y: 60192 })),
            Some((531, sim::Pos { x: 24288, y: 60000 })),
            Some((534, sim::Pos { x: 17568, y: 66528 })),
            Some((534, sim::Pos { x: 23328, y: 65376 })),
            Some((534, sim::Pos { x: 21024, y: 61152 })),
            Some((534, sim::Pos { x: 16608, y: 63456 })),
            Some((417, sim::Pos { x: 17760, y: 62496 })),
            Some((417, sim::Pos { x: 16800, y: 65568 })),
            Some((418, sim::Pos { x: 22368, y: 62496 })),
            Some((418, sim::Pos { x: 16416, y: 64608 })),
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
                    scout_to: sim::Pos { x: 58680, y: 18840 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 58848, y: 16800 },
                },
                square: [
                    sim::Pos { x: 58680, y: 21240 },
                    sim::Pos { x: 61080, y: 21240 },
                    sim::Pos { x: 61080, y: 18840 },
                    sim::Pos { x: 58680, y: 18840 },
                ],
            },
            crew: &[1, 2, 3, 4, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 61728, y: 13728 })),
            Some((415, sim::Pos { x: 54624, y: 16032 })),
            Some((417, sim::Pos { x: 57888, y: 17376 })),
            Some((417, sim::Pos { x: 58272, y: 18912 })),
            Some((418, sim::Pos { x: 61152, y: 17760 })),
            Some((419, sim::Pos { x: 59232, y: 19680 })),
            Some((420, sim::Pos { x: 60192, y: 19104 })),
            Some((421, sim::Pos { x: 55776, y: 16608 })),
            Some((423, sim::Pos { x: 58848, y: 15840 })),
            Some((423, sim::Pos { x: 57312, y: 18336 })),
            Some((424, sim::Pos { x: 61344, y: 18720 })),
            Some((425, sim::Pos { x: 56928, y: 17376 })),
            Some((426, sim::Pos { x: 60192, y: 20064 })),
            Some((427, sim::Pos { x: 57312, y: 16416 })),
            Some((429, sim::Pos { x: 61152, y: 19680 })),
            Some((431, sim::Pos { x: 59808, y: 15072 })),
            Some((434, sim::Pos { x: 55584, y: 14304 })),
            Some((437, sim::Pos { x: 56928, y: 19296 })),
            Some((437, sim::Pos { x: 62112, y: 17760 })),
            Some((437, sim::Pos { x: 59232, y: 20640 })),
            Some((438, sim::Pos { x: 58848, y: 14880 })),
            Some((442, sim::Pos { x: 57888, y: 15264 })),
            Some((446, sim::Pos { x: 56352, y: 18336 })),
            Some((447, sim::Pos { x: 62496, y: 16800 })),
            Some((520, sim::Pos { x: 60768, y: 15072 })),
            Some((525, sim::Pos { x: 61536, y: 16032 })),
            Some((526, sim::Pos { x: 55968, y: 19296 })),
            Some((534, sim::Pos { x: 63072, y: 17760 })),
            Some((534, sim::Pos { x: 63072, y: 18720 })),
            Some((534, sim::Pos { x: 63456, y: 16800 })),
            Some((417, sim::Pos { x: 60192, y: 21024 })),
            Some((418, sim::Pos { x: 56928, y: 15264 })),
            Some((418, sim::Pos { x: 61152, y: 20640 })),
            Some((418, sim::Pos { x: 61728, y: 15072 })),
            Some((418, sim::Pos { x: 59808, y: 14112 })),
            Some((418, sim::Pos { x: 57888, y: 14304 })),
            Some((418, sim::Pos { x: 62496, y: 19680 })),
            Some((418, sim::Pos { x: 55392, y: 17760 })),
            Some((418, sim::Pos { x: 58848, y: 13920 })),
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
                    scout_to: sim::Pos { x: 18936, y: 61080 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 16032, y: 59808 },
                },
                square: [
                    sim::Pos { x: 18936, y: 58680 },
                    sim::Pos { x: 16536, y: 58680 },
                    sim::Pos { x: 16536, y: 61080 },
                    sim::Pos { x: 18936, y: 61080 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 20256, y: 55968 })),
            Some((415, sim::Pos { x: 13728, y: 62496 })),
            Some((417, sim::Pos { x: 16992, y: 60384 })),
            Some((418, sim::Pos { x: 17376, y: 58464 })),
            Some((419, sim::Pos { x: 20832, y: 58848 })),
            Some((420, sim::Pos { x: 17952, y: 60576 })),
            Some((420, sim::Pos { x: 15648, y: 58080 })),
            Some((423, sim::Pos { x: 16032, y: 60768 })),
            Some((423, sim::Pos { x: 17568, y: 57504 })),
            Some((423, sim::Pos { x: 15072, y: 59424 })),
            Some((424, sim::Pos { x: 16608, y: 57120 })),
            Some((425, sim::Pos { x: 15072, y: 60384 })),
            Some((426, sim::Pos { x: 18912, y: 60576 })),
            Some((434, sim::Pos { x: 15264, y: 56544 })),
            Some((437, sim::Pos { x: 18528, y: 57312 })),
            Some((437, sim::Pos { x: 16608, y: 61728 })),
            Some((437, sim::Pos { x: 17568, y: 56544 })),
            Some((438, sim::Pos { x: 15648, y: 61728 })),
            Some((524, sim::Pos { x: 18336, y: 59232 })),
            Some((527, sim::Pos { x: 14112, y: 60384 })),
            Some((527, sim::Pos { x: 20064, y: 60000 })),
            Some((531, sim::Pos { x: 20256, y: 62496 })),
            Some((531, sim::Pos { x: 21600, y: 60576 })),
            Some((531, sim::Pos { x: 12768, y: 61536 })),
            Some((531, sim::Pos { x: 21216, y: 61536 })),
            Some((531, sim::Pos { x: 14688, y: 63456 })),
            Some((531, sim::Pos { x: 20256, y: 55008 })),
            Some((531, sim::Pos { x: 12768, y: 62496 })),
            Some((531, sim::Pos { x: 21216, y: 62496 })),
            Some((534, sim::Pos { x: 19872, y: 60960 })),
            Some((534, sim::Pos { x: 18912, y: 56352 })),
            Some((534, sim::Pos { x: 14112, y: 61344 })),
            Some((534, sim::Pos { x: 15840, y: 62880 })),
            Some((414, sim::Pos { x: 20064, y: 63456 })),
            Some((417, sim::Pos { x: 14304, y: 58080 })),
            Some((417, sim::Pos { x: 18912, y: 61536 })),
            Some((417, sim::Pos { x: 19488, y: 57312 })),
            Some((418, sim::Pos { x: 19296, y: 59040 })),
            Some((418, sim::Pos { x: 14304, y: 57120 })),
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
                    scout_to: sim::Pos { x: 55608, y: 30360 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 59808, y: 29088 },
                },
                square: [
                    sim::Pos { x: 55608, y: 32760 },
                    sim::Pos { x: 58008, y: 32760 },
                    sim::Pos { x: 58008, y: 30360 },
                    sim::Pos { x: 55608, y: 30360 },
                ],
            },
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 56160, y: 33504 })),
            Some((415, sim::Pos { x: 55200, y: 32544 })),
            Some((416, sim::Pos { x: 54624, y: 31392 })),
            Some((417, sim::Pos { x: 59232, y: 31200 })),
            Some((418, sim::Pos { x: 58272, y: 30432 })),
            Some((419, sim::Pos { x: 60576, y: 31776 })),
            Some((420, sim::Pos { x: 58080, y: 28704 })),
            Some((423, sim::Pos { x: 59232, y: 28128 })),
            Some((423, sim::Pos { x: 60768, y: 28704 })),
            Some((423, sim::Pos { x: 57120, y: 30048 })),
            Some((424, sim::Pos { x: 59232, y: 32160 })),
            Some((425, sim::Pos { x: 57120, y: 29088 })),
            Some((426, sim::Pos { x: 58272, y: 27744 })),
            Some((427, sim::Pos { x: 60192, y: 27744 })),
            Some((429, sim::Pos { x: 58272, y: 32544 })),
            Some((431, sim::Pos { x: 56544, y: 31008 })),
            Some((437, sim::Pos { x: 59232, y: 27168 })),
            Some((437, sim::Pos { x: 61152, y: 27744 })),
            Some((437, sim::Pos { x: 62112, y: 31008 })),
            Some((437, sim::Pos { x: 57312, y: 32544 })),
            Some((438, sim::Pos { x: 58272, y: 26784 })),
            Some((442, sim::Pos { x: 61728, y: 29088 })),
            Some((446, sim::Pos { x: 55584, y: 30624 })),
            Some((447, sim::Pos { x: 56352, y: 31968 })),
            Some((520, sim::Pos { x: 57312, y: 27360 })),
            Some((525, sim::Pos { x: 60192, y: 32736 })),
            Some((526, sim::Pos { x: 59232, y: 26208 })),
            Some((527, sim::Pos { x: 58272, y: 33504 })),
            Some((531, sim::Pos { x: 63648, y: 31968 })),
            Some((531, sim::Pos { x: 54624, y: 27360 })),
            Some((534, sim::Pos { x: 57312, y: 33504 })),
            Some((534, sim::Pos { x: 56736, y: 34464 })),
            Some((534, sim::Pos { x: 55008, y: 26400 })),
            Some((414, sim::Pos { x: 63840, y: 28512 })),
            Some((417, sim::Pos { x: 60192, y: 26784 })),
            Some((418, sim::Pos { x: 56160, y: 29664 })),
            Some((418, sim::Pos { x: 62112, y: 28128 })),
            Some((418, sim::Pos { x: 55968, y: 28320 })),
            Some((418, sim::Pos { x: 56352, y: 27360 })),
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
                    scout_to: sim::Pos { x: 57912, y: 45720 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 60000, y: 45984 },
                },
                square: [
                    sim::Pos { x: 57912, y: 43320 },
                    sim::Pos { x: 60312, y: 43320 },
                    sim::Pos { x: 60312, y: 45720 },
                    sim::Pos { x: 57912, y: 45720 },
                ],
            },
            crew: &[1, 2, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 56736, y: 50208 })),
            Some((415, sim::Pos { x: 62496, y: 50976 })),
            Some((416, sim::Pos { x: 64608, y: 48288 })),
            Some((417, sim::Pos { x: 59040, y: 47328 })),
            Some((418, sim::Pos { x: 63648, y: 50208 })),
            Some((419, sim::Pos { x: 59616, y: 45024 })),
            Some((420, sim::Pos { x: 61152, y: 46944 })),
            Some((423, sim::Pos { x: 60960, y: 45792 })),
            Some((423, sim::Pos { x: 61344, y: 47904 })),
            Some((423, sim::Pos { x: 58656, y: 48288 })),
            Some((424, sim::Pos { x: 62112, y: 46944 })),
            Some((425, sim::Pos { x: 61920, y: 45984 })),
            Some((426, sim::Pos { x: 60576, y: 44832 })),
            Some((427, sim::Pos { x: 59616, y: 48864 })),
            Some((429, sim::Pos { x: 58080, y: 45984 })),
            Some((431, sim::Pos { x: 58656, y: 45024 })),
            Some((437, sim::Pos { x: 61344, y: 48864 })),
            Some((437, sim::Pos { x: 57696, y: 47520 })),
            Some((437, sim::Pos { x: 62304, y: 47904 })),
            Some((437, sim::Pos { x: 61536, y: 44832 })),
            Some((438, sim::Pos { x: 57696, y: 48480 })),
            Some((442, sim::Pos { x: 60000, y: 49824 })),
            Some((446, sim::Pos { x: 57120, y: 46560 })),
            Some((447, sim::Pos { x: 62304, y: 48864 })),
            Some((520, sim::Pos { x: 57696, y: 45024 })),
            Some((525, sim::Pos { x: 62880, y: 45984 })),
            Some((526, sim::Pos { x: 63072, y: 46944 })),
            Some((527, sim::Pos { x: 60960, y: 49824 })),
            Some((531, sim::Pos { x: 61344, y: 51552 })),
            Some((531, sim::Pos { x: 57312, y: 51168 })),
            Some((531, sim::Pos { x: 55392, y: 43488 })),
            Some((534, sim::Pos { x: 62496, y: 45024 })),
            Some((534, sim::Pos { x: 56736, y: 47520 })),
            Some((534, sim::Pos { x: 63264, y: 47904 })),
            Some((534, sim::Pos { x: 61536, y: 43872 })),
            Some((414, sim::Pos { x: 55392, y: 42528 })),
            Some((417, sim::Pos { x: 58080, y: 49440 })),
            Some((418, sim::Pos { x: 64224, y: 44448 })),
            Some((418, sim::Pos { x: 63456, y: 51168 })),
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
];

/// **The alliance each file ends by an order**, as `(frame, whom)`: the
/// one `declare` with `treaty` 1.
#[cfg(test)]
const FORTY_FIRST_BREAKS: [Option<(i32, i32)>; 8] =
    [None, Some((4442, 2)), None, None, None, None, None, None];

/// A row's place, the states it gains World Governments on as `(state, who)`,
/// and its defeats the same.
type Held = (usize, &'static [(i32, usize)], &'static [(i32, usize)]);

/// **World Government gained to an effect in ours** (`docs/RECGAME.md`
/// §248.2): on row 2044 a capital the gainer already holds is its owner's defeat,
/// on row 2046 each capital lost to a holder is, and on row 2047 the gainer's
/// side wins the wonder race on the next tick. A prediction, re-pinned where a
/// rule moves the walk: item 5633's Statue of Liberty took row 2046 from five
/// defeats to two.
#[cfg(test)]
const FORTY_FIRST_GOVERNS: [Held; 3] = [
    (
        4,
        &[(5128, 6), (8053, 7), (10674, 5), (21214, 3)],
        &[(5128, 4)],
    ),
    (
        6,
        &[
            (2767, 6),
            (7724, 0),
            (10230, 1),
            (10230, 2),
            (10230, 3),
            (10230, 4),
            (10230, 7),
        ],
        &[(3700, 5), (17106, 4)],
    ),
    (7, &[(6890, 1)], &[(6891, 5), (6891, 6), (6891, 7)]),
];

/// **The wars of the forty-first**, row for row with [`FORTY_FIRST_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_FIRST_WARS: [Option<(usize, u64)>; 8] = [
    Some((785, 0x69b0b04602f766d5)), // row 2040
    Some((825, 0xb21176e15ab2e354)), // row 2041
    Some((755, 0xe11a18e7af2cdd0d)), // row 2042
    Some((751, 0x03854c6363ff53e2)), // row 2043
    Some((748, 0xb7c0bbe7aaf579aa)), // row 2044
    Some((412, 0xdc1d0ef8026808ae)), // row 2045
    Some((842, 0x1fd35a40fe09c7f4)), // row 2046
    Some((648, 0x72a60a7d412b7670)), // row 2047
];

/// **The forty-first's pins**, row for row with [`FORTY_FIRST_ROWS`]:
/// as found by the pass of 2026-12-24. The `// runNNNN:
/// row R` line over each entry is what `pin_found.py` and `repin_held.py` key
/// on.
pub(crate) const FORTY_FIRST_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2954: row 2040
    Some(super::held_out::FirstScore {
        last: Some(12334),
        found: super::held_out::Score {
            states: 12335,
            agreed: [
                1804, 1644, 12335, 5951, 4923, 1914, 1804, 1601, 1933, 3944, 1621, 1801,
            ],
            first: &[
                ("units", (1804, Some(1728912048), 2918291452)),
                ("builds", (1644, Some(3397610362), 2286447484)),
                ("ammo", (2105, Some(1239353854), 1)),
                ("deaths", (2188, Some(1603210966), 1)),
                ("groups", (1914, Some(2583259170), 2421057492)),
                ("guys", (1804, Some(1779923808), 1197112463)),
                ("leaders", (1601, Some(2156397040), 3474457074)),
                ("cities", (1908, Some(1773831273), 1590461542)),
                ("items", (1965, Some(312995962), 820506754)),
                ("goods", (1621, Some(2658968424), 2736825193)),
                ("world", (1801, Some(443406197), 1111611382)),
            ],
            over: None,
        },
        // Item 5623: whole, 1,601 -> no parting, 12,335 states: the person's `ally_mask`
        // 3 at the census of 1,600, ours 1 (run2962; `docs/LEADERS.md` §10.2).
        moved: Some(super::held_out::Score {
            states: 12335,
            agreed: [12335; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2955: row 2041
    Some(super::held_out::FirstScore {
        last: Some(16060),
        found: super::held_out::Score {
            states: 16061,
            agreed: [
                2003, 1640, 16061, 4664, 3196, 2003, 2004, 1601, 2311, 2498, 2051, 1683,
            ],
            first: &[
                ("units", (2003, Some(186355570), 459121060)),
                ("builds", (1640, Some(2635107937), 698846837)),
                ("ammo", (3000, Some(1371476653), 2293044237)),
                ("deaths", (3196, Some(4270591951), 261820495)),
                ("groups", (2003, Some(2232973704), 3824122166)),
                ("guys", (2004, Some(3255623059), 1707335223)),
                ("leaders", (1601, Some(1761656079), 1956756771)),
                ("cities", (2311, Some(3195307893), 3745810302)),
                ("items", (2228, Some(3931272011), 3746722603)),
                ("goods", (2051, Some(1630595318), 2922441014)),
                ("world", (1683, Some(3296321649), 1517412529)),
            ],
            over: None,
        },
        // Item 5623: 1,601 -> 13,081, `units`, `ammo` and `guys`, the same gate; ours is
        // over on the original's tick, 16,061.
        moved: Some(super::held_out::Score {
            states: 16061,
            agreed: [
                13081, 13088, 16061, 13544, 13526, 13089, 13081, 13088, 13088, 16061, 15578, 13083,
            ],
            first: &[
                ("units", (13081, Some(6887052), 3335797210)),
                ("builds", (13088, Some(2309793262), 3657147998)),
                ("ammo", (13081, Some(3090774462), 4212039293)),
                ("deaths", (13526, Some(1878600168), 745814353)),
                ("groups", (13089, Some(1448746464), 2163875107)),
                ("guys", (13081, Some(2088929162), 2032961974)),
                ("leaders", (13088, Some(1289170562), 3486854585)),
                ("cities", (13088, Some(1791538466), 1900852525)),
                ("goods", (15578, Some(1670772978), 1519384797)),
                ("world", (13083, Some(2492043842), 2486538818)),
            ],
            over: None,
        }),
    }),
    // run2956: row 2042
    // Item 5631 (2026-12-25): under team style 7 a pair with no team-8 seat takes
    // style 1's arm and the tail. `units` 1,297 -> 11,959, with `cities`.
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                1297, 1308, 24001, 3764, 2288, 1313, 1297, 1297, 1311, 1980, 1498, 1298,
            ],
            first: &[
                ("units", (1297, Some(3582575721), 2763368895)),
                ("builds", (1308, Some(2879516156), 1241116950)),
                ("ammo", (1889, Some(493227320), 1)),
                ("deaths", (2244, Some(1926237895), 1)),
                ("groups", (1313, Some(701527180), 418280587)),
                ("guys", (1297, Some(3756031855), 1945468784)),
                ("leaders", (1297, Some(1244047907), 2185603620)),
                ("cities", (1311, Some(3779355864), 3922617563)),
                ("items", (1728, Some(180691165), 457515293)),
                ("goods", (1498, Some(3519874305), 2961900792)),
                ("world", (1298, Some(2072919094), 2083929142)),
            ],
            over: Some(11958),
        },
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                11959, 11978, 24001, 12853, 11975, 11998, 11960, 11972, 11959, 14216, 13339, 11963,
            ],
            first: &[
                ("units", (11959, Some(2440728938), 3696197613)),
                ("builds", (11965, Some(2019885348), 3260089361)),
                ("ammo", (11960, Some(1229809376), 3434570962)),
                ("deaths", (11975, Some(2053114401), 1081412188)),
                ("groups", (11960, Some(1074165909), 2634578068)),
                ("guys", (11960, Some(1622084101), 2195983416)),
                ("leaders", (11967, Some(3228238156), 1058275663)),
                ("cities", (11959, Some(2813041637), 1325046756)),
                ("items", (14216, Some(1033307240), 1125581992)),
                ("goods", (13339, Some(3035315502), 3816439150)),
                ("world", (11963, Some(3169241463), 488556547)),
            ],
            over: None,
        }),
    }),
    // run2957: row 2043
    // Item 5630 (2026-12-24): the empires' order under team style 7 with a
    // team-8 seat. State 0 whole, `units` and `leaders` 0 -> 1,433. Item 5631:
    // its teams' own pairs take style 1's arm, past the parting: `ammo` 2,417 ->
    // 2,425, `deaths` 2,528 -> 2,508, and ours' end leaves the take's length.
    Some(super::held_out::FirstScore {
        last: Some(15066),
        found: super::held_out::Score {
            states: 15067,
            agreed: [0, 0, 15067, 5058, 2197, 1, 0, 0, 0, 373, 0, 0],
            first: &[
                ("units", (0, Some(4166011824), 3907390299)),
                ("builds", (0, Some(3679870575), 1868585919)),
                ("ammo", (2165, Some(1116277276), 1)),
                ("deaths", (2197, Some(2934581141), 1)),
                ("groups", (1, Some(946467154), 2283598255)),
                ("guys", (0, Some(4276556789), 3272075609)),
                ("leaders", (0, Some(1002952418), 1867765956)),
                ("cities", (0, Some(275196089), 1713318073)),
                ("items", (122, Some(1831968262), 1866571274)),
                ("goods", (0, Some(2822807063), 2184093201)),
                ("world", (0, Some(820094021), 2164892146)),
            ],
            over: Some(12142),
        },
        moved: Some(super::held_out::Score {
            states: 15067,
            agreed: [
                1433, 1458, 15067, 4339, 2508, 1441, 1441, 1433, 1486, 4110, 1826, 1441,
            ],
            first: &[
                ("units", (1433, Some(3466173092), 3880098448)),
                ("builds", (1458, Some(3805073562), 576802743)),
                ("ammo", (2425, Some(2836925235), 1)),
                ("deaths", (2508, Some(4259188525), 1)),
                ("groups", (1441, Some(1625509662), 2876198687)),
                ("guys", (1441, Some(1995832248), 3546610392)),
                ("leaders", (1433, Some(3560964676), 1246823666)),
                ("cities", (1486, Some(924345623), 1016882458)),
                ("items", (1449, Some(3277281167), 3484899231)),
                ("goods", (1745, Some(2523701689), 3308036545)),
                ("world", (1441, Some(3513853367), 3092981175)),
            ],
            over: None,
        }),
    }),
    // run2958: row 2044
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                23953, 24001, 24001, 24001, 24001, 24001, 23953, 24001, 24001, 24001, 24001, 24001,
            ],
            first: &[
                ("units", (23936, Some(2696545317), 1511588895)),
                ("guys", (23936, Some(3156743193), 416486419)),
            ],
            over: None,
        },
        // Item 5634: whole, `units` and `guys` 23,936 -> no parting: a bribed
        // figure's copy takes the old figure's stored `z`, 48 for ours' 51
        // (run2965; `docs/RECGAME.md` §258).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2959: row 2045
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                22363, 22376, 24001, 22363, 22386, 22366, 22363, 22363, 22451, 24001, 23738, 22364,
            ],
            first: &[
                ("units", (22363, Some(1928779936), 434483226)),
                ("builds", (22373, Some(4005511579), 3664396699)),
                ("ammo", (22363, Some(23419283), 2451200302)),
                ("deaths", (22386, Some(2886772192), 145986872)),
                ("groups", (22366, Some(2891114548), 808380455)),
                ("guys", (22363, Some(319536735), 4196832002)),
                ("leaders", (22363, Some(2270028375), 2500978141)),
                ("cities", (22451, Some(2572445770), 4220021005)),
                ("goods", (23047, Some(75017196), 154315757)),
                ("world", (22363, Some(3011333384), 1766345988)),
            ],
            over: None,
        },
        // Item 5633: 22,363 -> 22,557 (`leaders`, who 2's `make_list[5]`): a
        // finished Statue of Liberty gives its owner's open land upgrades,
        // who 3's Light Tank and Commando (run2966; `docs/RECGAME.md` §257).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                22561, 22561, 24001, 22562, 22596, 22578, 22561, 22557, 22660, 24001, 23047, 22561,
            ],
            first: &[
                ("units", (22561, Some(2584087533), 902827373)),
                ("builds", (22561, Some(1265967267), 2672567215)),
                ("ammo", (22562, Some(3211380304), 1409074894)),
                ("deaths", (22596, Some(3156055580), 2773320944)),
                ("groups", (22578, Some(1671712933), 4261632886)),
                ("guys", (22561, Some(1364464540), 2940147719)),
                ("leaders", (22557, Some(856558400), 3937733159)),
                ("cities", (22660, Some(2418567473), 1654024436)),
                ("goods", (23047, Some(75017196), 154315757)),
                ("world", (22561, Some(1753760887), 1341145947)),
            ],
            over: None,
        }),
    }),
    // run2960: row 2046
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                4418, 4418, 24001, 4424, 4443, 4424, 4418, 4418, 4437, 7085, 4548, 4423,
            ],
            first: &[
                ("units", (4418, Some(2765980270), 419630957)),
                ("builds", (4418, Some(322689906), 4235581646)),
                ("ammo", (4419, Some(4021087417), 2402806624)),
                ("deaths", (4443, Some(2783787073), 2886481986)),
                ("groups", (4424, Some(1894005209), 2804103584)),
                ("guys", (4418, Some(2611544503), 898312215)),
                ("leaders", (4418, Some(2555653962), 1992108615)),
                ("cities", (4421, Some(3357312149), 223052963)),
                ("items", (4587, Some(96774426), 76589336)),
                ("goods", (4526, Some(2915053565), 2969841663)),
                ("world", (4423, Some(3586296033), 3422127887)),
            ],
            over: Some(22801),
        },
        // Item 5633, the same rule: 4,418 -> 21,681, `cities` alone, eleven
        // lines whole, and ours no longer ends on 22,801 (run2967;
        // `docs/RECGAME.md` §257).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 22983, 24001, 24001, 24001,
            ],
            first: &[("cities", (21681, Some(2241245565), 4022579582))],
            over: None,
        }),
    }),
    // run2961: row 2047
    Some(super::held_out::FirstScore {
        last: Some(6890),
        found: super::held_out::Score {
            states: 6891,
            agreed: [
                6891, 6891, 6891, 6891, 6891, 6891, 6891, 6891, 6891, 6891, 6891, 6891,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The forty-first's line**: the games whole of those taken, and the games
/// taken, from [`FORTY_FIRST_SCORES`] alone (DECISIONS 184 §4).
pub(crate) const FORTY_FIRST_LINE: (usize, usize) = super::held_out::line_of(&FORTY_FIRST_SCORES);

/// **The forty-first battery**, a `Battery` from its declaration. Row `k` is
/// `run2954 + k`, each reserved until a pass takes it (DECISIONS 191 §1).
pub(crate) const FORTY_FIRST: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_FIRST_LABEL,
    item: 5622,
    run: 2954,
    runs: &[],
    items: &[],
    table: &HELD_OUT_FORTY_FIRST,
    scores: &FORTY_FIRST_SCORES,
    scores_name: "FORTY_FIRST_SCORES",
    line: FORTY_FIRST_LINE,
    frames: FORTY_FIRST_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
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

    /// The rule's 24 kinds, in its order.
    fn kinds() -> Vec<&'static str> {
        KINDS.into_iter().chain(SIX).collect()
    }

    /// Lobby `k`'s additions: the eighteenth's size (Huge) and six nations,
    /// and its own teams.
    fn fours(k: usize) -> Fours {
        Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: FORTY_FIRST_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTY_FIRST_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        page_with(d, 0, &sets, &fours(k))
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTY_FIRST_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTY_FIRST_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The forty-first declaration** (item 5622, before any file): each row
    /// is [`LIMIT_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTY_FIRST_EXTENTS`]' square with [`FORTY_FIRST_SIDES`]; and the
    /// building human is [`FORTY_FIRST_HUMANS`]', row 2043's first orders
    /// [`ROW_2043_RULED`]. `RON_HELD_OUT_PRINT=41`
    /// prints both tables as Rust.
    #[test]
    fn the_forty_first_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| LIMIT_ROW0 + k).collect();
        assert_eq!(rows, FORTY_FIRST_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTY_FIRST_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "41");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTY_FIRST_ROWS.iter().enumerate() {
            let c = page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, SWEEP_PLACE)
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in moved(k) {
                want.settings[key] = v;
            }
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for &(key, v) in FORTY_FIRST_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                *FORTY_FIRST_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTY_FIRST_ROUND_LAST)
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
                (FORTY_FIRST_EXTENTS[k], FORTY_FIRST_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTY_FIRST_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTY_FIRST[k];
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
            if row == 2043 {
                let first = &got.kinded.ordering.first;
                assert_eq!(*first, ROW_2043_RULED, "row {row}: its first orders now");
                let minted = &FORTY_FIRST_HUMANS[k].kinded.ordering.first;
                assert_ne!(first, minted, "row {row}: the file's start is the rule's");
                continue;
            }
            assert_eq!(
                Some(&got),
                FORTY_FIRST_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTY_FIRST: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTY_FIRST_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTY_FIRST_HUMANS[k], FORTY_FIRST_ROUND_LAST, Toggle::Pair)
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
            "item{}-row{:03}-{FORTY_FIRST_FRAMES}.rcx",
            FORTY_FIRST.item_of(k),
            FORTY_FIRST_ROWS[k]
        )
    }

    /// **The forty-first's files are minted**: opt-in by
    /// `RON_FORTY_FIRST_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTY_FIRST_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTY_FIRST_FRAMES`]. Never over a file.
    #[test]
    fn the_forty_first_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTY_FIRST_DRAFTS"),
            std::env::var_os("RON_FORTY_FIRST_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTY_FIRST_DRAFTS and RON_FORTY_FIRST_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let only = std::env::var("RON_FORTY_FIRST_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_FIRST_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_FIRST_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTY_FIRST_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTY_FIRST_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTY_FIRST_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTY_FIRST_ROUND_LAST,
                FORTY_FIRST_PAGES[k].breaks,
            )
            .orders;
            orders.retain(|o| o.0 <= FORTY_FIRST_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTY_FIRST_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?}",
                    e.kind, e.first, e.skipped, e.arms
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTY_FIRST_FRAMES)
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
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTY_FIRST, k) else {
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

    /// **The forty-first's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`FORTY_FIRST_WARS`] pins it, and the closing one.
    #[test]
    fn the_forty_first_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTY_FIRST.iter().enumerate() {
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
                FORTY_FIRST_WARS[k],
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
            println!("DECLARES {k} {declares:?}");
            let ended: Vec<(i32, i32)> = declares
                .iter()
                .filter(|d| d.2 == 1)
                .map(|d| (d.0, d.1))
                .collect();
            assert_eq!(
                ended,
                Vec::from_iter(FORTY_FIRST_BREAKS[k]),
                "row {row}: the alliance the file ends"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTY_FIRST_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTY_FIRST_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)), and each leader that falls
    /// does as [`FORTY_FIRST_FALLS`] says.
    #[test]
    fn the_forty_first_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &FORTY_FIRST, k, FORTY_FIRST_FRAMES)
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
            if got != FORTY_FIRST_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTY_FIRST_ROWS[k], FORTY_FIRST_PREDICTED[k]
                ));
            }
            println!("FALLS {k} &{:?},", e.fell);
            if e.fell != FORTY_FIRST_FALLS[k] {
                wrong.push(format!(
                    "row {}: fell {:?}, not {:?}",
                    FORTY_FIRST_ROWS[k], e.fell, FORTY_FIRST_FALLS[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **World Government is held to an effect on three of the eight**
    /// ([`FORTY_FIRST_GOVERNS`]): each file played back in ours, the states
    /// each leader gains it on and each is defeated on, to our close. Nothing
    /// orders it but the building human's own list and the computers.
    #[test]
    fn the_forty_first_s_world_governments_are_gained_to_an_effect() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let play = |held: &Held| {
            let rec = file(held.0)?;
            let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
            built.sim.trace.trace_phases = false;
            let mut stream = crate::input::Stream::pump(&rec);
            let gg = built.sim.tables.tech_tree.roles.global_government_preq;
            let gg = gg.expect("World Government's role");
            let (mut gained, mut lost) = (Vec::new(), Vec::new());
            for frame in 0..FORTY_FIRST_FRAMES {
                stream.apply(frame, &mut built);
                built.sim.command().tick();
                let s = &built.sim;
                for p in 0..8 {
                    let tree = &s.tables.tech_tree;
                    let known = |v: &[(i32, usize)]| v.iter().any(|x| x.1 == p);
                    if !known(&gained) && tree.has_tech(&s.tables.setup, &s.tech[p], gg) {
                        gained.push((frame + 1, p));
                    }
                    if !known(&lost) && s.leaders.defeated[p] {
                        lost.push((frame + 1, p));
                    }
                }
                if s.game_over() {
                    break;
                }
            }
            Some((gained, lost))
        };
        let mut wrong = Vec::new();
        for (held, got) in FORTY_FIRST_GOVERNS
            .iter()
            .zip(eight_at_a_time(&FORTY_FIRST_GOVERNS, play))
        {
            let Some((gained, lost)) = got else { continue };
            println!("GOVERNS ({}, &{gained:?}, &{lost:?}),", held.0);
            if (gained.as_slice(), lost.as_slice()) != (held.1, held.2) {
                wrong.push(format!("row {}", FORTY_FIRST_ROWS[held.0]));
            }
        }
        assert!(wrong.is_empty(), "not as pinned: {}", wrong.join(", "));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTY_FIRST_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one of the 24 acts on two files or more, and
    /// the stream delivers each but [`FORTY_FIRST_SKIPS`]. **The handlers' count is
    /// here**: the ones a scored game enters
    /// ([`ENTERED`](crate::diff::handlers::ENTERED)), that with these files' own,
    /// and the original's 83. The first two are one number: the rule's kinds are
    /// the fortieth's, and what is new is the settings they are given under.
    #[test]
    fn the_forty_first_s_files_enter_each_kind_by_its_arm() {
        use crate::diff::handlers::{ENTERED, NEVER};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTY_FIRST_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTY_FIRST_FRAMES);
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
            let row = FORTY_FIRST_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTY_FIRST_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                let skips = FORTY_FIRST_SKIPS[k].iter().find(|s| s.0 == kind);
                if e.skipped != skips.map_or(0, |s| s.1) {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                if kind == "declare" || FORTY_FIRST_PAGES[k].breaks.is_some() {
                    let ended = |a: &&(&str, usize)| a.0 == "an alliance ended";
                    let n = e.arms.iter().find(ended).map_or(0, |a| a.1);
                    let want =
                        usize::from(kind == "declare" && FORTY_FIRST_PAGES[k].breaks.is_some());
                    if n != want {
                        wrong.push(format!("row {row}: {n} alliances ended by a {kind}"));
                    }
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            if have != FORTY_FIRST_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            if n < 2 {
                wrong.push(format!("{kind} acts on {n} files"));
            }
        }
        let mut entered: std::collections::BTreeSet<String> =
            ENTERED.iter().map(|e| e.0.to_string()).collect();
        let scored = entered.len();
        entered.extend(acts.keys().map(|k| format!("process_{k}")));
        let known = |h: &String| NEVER.contains(&h.as_str()) || ENTERED.iter().any(|e| e.0 == h);
        if let Some(h) = entered.iter().find(|h| !known(h)) {
            wrong.push(format!("{h} is no handler of the original's"));
        }
        let of = (scored, entered.len(), ENTERED.len() + NEVER.len());
        println!("HANDLERS {of:?}");
        if of != (56, 56, 83) {
            wrong.push(format!("the handlers entered: {of:?}"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The forty-first's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2040: REVEAL_MAP 0, New World.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2040() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[0]);
    }

    /// Row 2041 (REVEAL_MAP 0, African Watering Hole) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2041() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[1]);
    }

    /// Row 2042 (TEAM_STYLE 7, East Indies) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2042() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[2]);
    }

    /// Row 2043 (TEAM_STYLE 7, Mediterranean) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2043() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[3]);
    }

    /// Row 2044 (DIFFICULTY 3 and World Government, Warring States) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2044() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[4]);
    }

    /// Row 2045 (DIFFICULTY 5, British Isles) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2045() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[5]);
    }

    /// Row 2046 (World Government, Colonial Powers) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2046() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[6]);
    }

    /// Row 2047 (DIFFICULTY 4 and World Government, Himalayas) of
    /// [`the_forty_first_held_out_games_score_as_pinned_row_2040`]'s eight.
    #[test]
    fn the_forty_first_held_out_games_score_as_pinned_row_2047() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTY_FIRST, &[7]);
    }

    /// **The forty-first's line, from its pins alone.**
    #[test]
    fn the_forty_first_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTY_FIRST);
    }
}
