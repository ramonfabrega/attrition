//! **Parity held out, fortieth: the human who gives every order, and breaks
//! with their ally, on eight declared lobbies** (item 5594; `docs/RECGAME.md`
//! §239).
//!
//! The rule is the thirty-ninth's ([`held_orders`](super::held_orders), 24
//! kinds) with one order more, an alliance ended by a `declare`, set by each
//! lobby's [`LobbyPage::breaks`]. Each lobby is the sweep's base page on the
//! Huge map with eight seats, on a map and an age no game of the rule has.
//! **Two play `TEAM_STYLE` 2, the assassin's rule**, which no declared game
//! has; what ours lacks of it is `docs/RECGAME.md` §239.3's, and these two
//! are what shows it.
//!
//! **Declared with its mint** (DECISIONS 197 §4, 210 §4), and taken by the
//! pass of 2026-12-24: lobby `k` is row [`BREAK_ROW0`]` + k`, run `run2929`
//! plus `k`. Each file is played back in ours to
//! [`FORTIETH_PREDICTED`], and each kind by the arm it enters
//! ([`FORTIETH_ARMS`]).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
use super::held_thirty_ninth::ORDER_ROW0;

/// One lobby: what it moves off the recipe (the sweep's base row, the Huge
/// map, eight seats), and the round its human ends an alliance in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LobbyPage {
    /// Each a dropdown's entry, as the client's `--set` takes it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order; 8 is none.
    pub(crate) teams: &'static [i32],
    /// The first round the rule may break with the lowest ally in, `None`
    /// under the assassin's rule, whose teams are locked.
    pub(crate) breaks: Option<i32>,
}

/// **The lobbies chosen.** The first two under `TEAM_STYLE` 2, with no team
/// and with pairs; the other six under a style that lets a person change
/// sides, each opening with one ally, two or three.
pub(crate) const FORTIETH_PAGES: [LobbyPage; 8] = [
    // Australian Outback.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 2),
            ("MAP_STYLE", 13),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[8, 8, 8, 8, 8, 8, 8, 8],
        breaks: None,
    },
    // Sea Power.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 2),
            ("MAP_STYLE", 20),
            ("DIFFICULTY", 2),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 2, 3, 0, 1, 2, 3],
        breaks: None,
    },
    // Nile Delta.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 21),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 0, 1, 1, 1, 2, 2],
        breaks: Some(11),
    },
    // East Meets West.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 19),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 1, 2, 2, 1, 0, 3, 3],
        breaks: Some(7),
    },
    // Amazon Rainforest.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 8),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 1, 1, 0, 0],
        breaks: Some(7),
    },
    // Warring States.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 15),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 1, 1, 2, 2, 3, 3, 0],
        breaks: Some(7),
    },
    // Colonial Powers.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 17),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 2, 1, 2, 3, 3],
        breaks: Some(7),
    },
    // Sea Power.
    LobbyPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 20),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 4),
        ],
        teams: &[0, 1, 1, 0, 2, 2, 3, 3],
        breaks: Some(7),
    },
];

/// **A lobby's row is `BREAK_ROW0 + k`**, `k` its place in
/// [`FORTIETH_PAGES`]: the eight after the thirty-ninth's block at
/// [`ORDER_ROW0`]. The row names a game's file (`item5594-row<RRRR>-24000.rcx`;
/// rows 2032's and 2033's are item 5607's), its take's tag and its pin.
pub(crate) const BREAK_ROW0: usize = ORDER_ROW0 + 8;

/// **The fortieth's rows**: [`BREAK_ROW0`] plus each lobby's place.
pub(crate) const FORTIETH_ROWS: [usize; 8] = [2032, 2033, 2034, 2035, 2036, 2037, 2038, 2039];

/// The fortieth battery's label.
pub(crate) const FORTIETH_LABEL: &str = "Parity held out, fortieth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const FORTIETH_EXTENTS: [i32; 8] = [90; 8];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`.
const FORTIETH_SIDES: [(&str, i32); 8] = [
    ("wwwwwww", 1),
    ("wwwawww", 3),
    ("aappppp", 3),
    ("ppppapp", 3),
    ("appppaa", 0),
    ("ppppppa", 2),
    ("pappppp", 4),
    ("ppapppp", 3),
];

/// The fortieth's recordings close on frame 24,000, as the thirty-ninth's.
pub(crate) const FORTIETH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const FORTIETH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk.
pub(crate) const FORTIETH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    // Item 5607: over at 15,162 with three of the assassin's readers built,
    // and not over with the seven.
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (11_188, 0b0011_1000, 0b1100_0111, 1, 5),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (13_335, 0b1100_0000, 0b0011_1111, 1, 5),
    (11_039, 0b1100_0000, 0b0011_1111, 1, 5),
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTIETH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTIETH_ARMS: [Arms; 8] = [
    // row 2032
    // Item 5609: the walk moved with the Modern age's Bombers; the file is the mint's.
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 34), ("formed", 1)]),
        ("halt", &[("every order dropped", 35)]),
        (
            "attack_ground",
            &[("the ground arm", 28), ("nobody ordered", 8)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 29), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 30), ("a plane sent", 2)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 19)]),
        (
            "reject",
            &[("withdrawn, code 0", 10), ("refused, code 2", 10)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 35), ("no cast stopped", 3)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 19),
                ("the whole group attacks", 4),
                ("nobody ordered", 1),
            ],
        ),
    ],
    // row 2033 (item 5610: one patrol of 32 orders nobody on the walk that agrees with run2930, and the form behind it keeps none)
    &[
        ("patrol", &[("a patrol given", 31), ("nobody ordered", 1)]),
        ("form", &[("formed, the patrol kept", 31), ("formed", 3)]),
        (
            "halt",
            &[("every order dropped", 33), ("no order to drop", 1)],
        ),
        ("attack_ground", &[("the ground arm", 30)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 18), ("nobody ordered", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 25), ("a plane sent", 6)],
        ),
        ("flight", &[("no plane ready", 25), ("a plane sent", 6)]),
        ("treaty", &[("asked", 19)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 29)]),
        ("propose_attack", &[("asked", 10)]),
        (
            "reject",
            &[("withdrawn, code 0", 10), ("refused, code 2", 10)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 2), ("an ally's army sent", 36)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 7)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        ("siege_attack", &[("the siege attacks, the rest guards", 7)]),
    ],
    // row 2034
    &[
        ("patrol", &[("a patrol given", 15)]),
        ("form", &[("formed, the patrol kept", 15)]),
        ("halt", &[("every order dropped", 15)]),
        ("attack_ground", &[("the ground arm", 16)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 10), ("a plane sent", 2)],
        ),
        ("flight", &[("no plane ready", 10), ("a plane sent", 1)]),
        ("treaty", &[("asked", 13)]),
        ("tribute", &[("offered", 4)]),
        ("accept", &[("committed", 12)]),
        ("demand_tribute", &[("offered", 5)]),
        ("clear_tributes", &[("the record cleared", 5)]),
        ("clear_all", &[("the record cleared", 5)]),
        ("propose_attack", &[("asked", 4)]),
        (
            "reject",
            &[("withdrawn, code 0", 4), ("refused, code 2", 4)],
        ),
        ("declare", &[("war", 3), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 17)]),
        ("ping", &[("nobody sent", 1), ("an ally's army sent", 14)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 17)]),
        ("siege_attack", &[("the siege attacks, the rest guards", 6)]),
    ],
    // row 2035
    // Item 5599: the walk moved with a move that asks no seat; the file is the mint's.
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 32), ("formed", 3)]),
        ("halt", &[("every order dropped", 35)]),
        (
            "attack_ground",
            &[("the ground arm", 34), ("nobody ordered", 2)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 6), ("nobody ordered", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 26), ("a plane sent", 6)],
        ),
        ("flight", &[("no plane ready", 27), ("a plane sent", 5)]),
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
        (
            "declare",
            &[("war", 8), ("an alliance ended", 1), ("refused", 1)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 5)]),
        ("scramble", &[("a plane sent", 8)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 16),
                ("the siege walks up, the rest guards", 3),
                ("the whole group attacks", 3),
                ("the siege attacks alone", 1),
            ],
        ),
    ],
    // row 2036
    &[
        ("patrol", &[("a patrol given", 29), ("the air arm", 6)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 28),
                ("formed", 2),
                ("not formed", 5),
            ],
        ),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 23)]),
        (
            "launch_patrol",
            &[("no plane ready", 24), ("a plane sent", 8)],
        ),
        ("flight", &[("no plane ready", 31), ("a plane sent", 1)]),
        ("treaty", &[("asked", 28)]),
        ("tribute", &[("offered", 9)]),
        ("accept", &[("committed", 25), ("both records cleared", 1)]),
        ("demand_tribute", &[("offered", 10)]),
        (
            "clear_tributes",
            &[("the record cleared", 9), ("the offers cleared", 1)],
        ),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 8)]),
        (
            "reject",
            &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
        ),
        (
            "declare",
            &[("war", 6), ("an alliance ended", 1), ("refused", 1)],
        ),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 34)]),
        ("eject_all", &[("the garrison sent out", 9)]),
        ("scramble", &[("a plane sent", 8), ("no plane ready", 2)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 20),
                ("the whole group attacks", 3),
                ("the siege walks up, the rest guards", 3),
            ],
        ),
    ],
    // row 2037
    // Item 5609: the walk moved with the Modern age's Bombers; the file is the mint's.
    // Item 5629: the walk is the original's to the close.
    &[
        (
            "patrol",
            &[
                ("a patrol given", 28),
                ("the air arm", 5),
                ("nobody ordered", 2),
            ],
        ),
        (
            "form",
            &[
                ("formed, the patrol kept", 21),
                ("formed", 3),
                ("not formed", 5),
                ("nobody ordered", 2),
            ],
        ),
        (
            "halt",
            &[
                ("every order dropped", 27),
                ("nobody ordered", 3),
                ("an order kept", 2),
                ("no order to drop", 1),
            ],
        ),
        (
            "attack_ground",
            &[
                ("the ground arm", 14),
                ("nobody ordered", 12),
                ("the air arm", 1),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        (
            "launch_patrol",
            &[("no plane ready", 19), ("a plane sent", 13)],
        ),
        ("flight", &[("no plane ready", 26), ("a plane sent", 6)]),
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
        ("declare", &[("war", 3), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 7)]),
        ("scramble", &[("a plane sent", 8), ("no plane ready", 5)]),
        (
            "stop_spell",
            &[("a cast stopped", 36), ("no cast stopped", 2)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 6),
                ("the whole group attacks", 10),
            ],
        ),
    ],
    // row 2038
    &[
        ("patrol", &[("a patrol given", 19)]),
        ("form", &[("formed, the patrol kept", 17), ("formed", 1)]),
        ("halt", &[("every order dropped", 18)]),
        ("attack_ground", &[("the ground arm", 19)]),
        ("alarm", &[("the bell", 3), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 4)]),
        ("trade", &[("a route given", 1)]),
        (
            "launch_patrol",
            &[("no plane ready", 10), ("a plane sent", 5)],
        ),
        ("flight", &[("no plane ready", 11), ("a plane sent", 4)]),
        ("treaty", &[("asked", 15)]),
        ("tribute", &[("offered", 5)]),
        ("accept", &[("committed", 10)]),
        ("demand_tribute", &[("offered", 6)]),
        ("clear_tributes", &[("the record cleared", 6)]),
        ("clear_all", &[("the record cleared", 6)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 4), ("refused, code 2", 4)],
        ),
        ("declare", &[("war", 5), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 21)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 2)]),
        ("scramble", &[("a plane sent", 5)]),
        ("stop_spell", &[("a cast stopped", 21)]),
        (
            "siege_attack",
            &[("the siege attacks, the rest guards", 10)],
        ),
    ],
    // row 2039
    &[
        ("patrol", &[("a patrol given", 15)]),
        ("form", &[("formed, the patrol kept", 14), ("formed", 1)]),
        (
            "halt",
            &[("no order to drop", 1), ("every order dropped", 15)],
        ),
        ("attack_ground", &[("the ground arm", 10)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("a route given", 4)]),
        (
            "launch_patrol",
            &[("no plane ready", 6), ("a plane sent", 2)],
        ),
        ("flight", &[("no plane ready", 8)]),
        ("treaty", &[("asked", 12)]),
        ("tribute", &[("offered", 4)]),
        ("accept", &[("committed", 8)]),
        ("demand_tribute", &[("offered", 5)]),
        ("clear_tributes", &[("the record cleared", 5)]),
        ("clear_all", &[("the record cleared", 5)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 3), ("refused, code 2", 3)],
        ),
        ("declare", &[("war", 4), ("an alliance ended", 1)]),
        ("chat_set", &[("a status changed", 17)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 17)]),
        (
            "siege_attack",
            &[
                ("the siege walks up, the rest guards", 6),
                ("the siege attacks, the rest guards", 3),
            ],
        ),
    ],
];

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTIETH_MLRS: [&[i32]; 8] = [
    &[],                                     // row 2032
    &[],                                     // row 2033
    &[7760, 8360, 8960, 9560, 10160, 10760], // row 2034
    &[
        7760, 8360, 8960, 9560, 10160, 10760, 11360, 11960, 13160, 14960, 15560, 16160, 16760,
        17360, 17960, 18560, 19160, 19760, 21560, 22160, 22760,
    ], // row 2035
    &[],                                     // row 2036
    &[],                                     // row 2037
    &[],                                     // row 2038
    &[],                                     // row 2039
];

/// The packages our stream cannot act on, by kind, a row: none at the mint,
/// whose walk is the file's; a rule that moves a walk leaves some.
#[cfg(test)]
const FORTIETH_SKIPS: [&[(&str, usize)]; 8] = [
    &[("attack_ground", 3), ("stop_spell", 1)], // row 2032, item 5609
    &[("patrol", 1)],                           // row 2033, item 5610
    &[],
    &[],
    &[],
    &[
        ("patrol", 2),
        ("form", 2),
        ("halt", 3),
        ("attack_ground", 2),
        ("stop_spell", 1),
    ], // row 2037, item 5629
    &[],
    &[],
];

/// **The fortieth's rows, as declared** (item 5594, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=40`.
pub(crate) const HELD_OUT_FORTIETH: [HeldOut; 8] = [
    HeldOut {
        row: 2032,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 2; MAP_STYLE 13; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 8; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 8; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 8; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 8; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 8; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 8; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 8; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xa92801021b28c5d5,
    },
    HeldOut {
        row: 2033,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 2; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xadf243e9a98503a5,
    },
    HeldOut {
        row: 2034,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 21; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x189eafb48ef2ef33,
    },
    HeldOut {
        row: 2035,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 19; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x67ca890c6e4ec386,
    },
    HeldOut {
        row: 2036,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 8; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x9a5247825b5e2e43,
    },
    HeldOut {
        row: 2037,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x72c14bffe1a51dfd,
    },
    HeldOut {
        row: 2038,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 17; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 2; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 2; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 3; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xec38efa1efd99fc3,
    },
    HeldOut {
        row: 2039,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 20; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 4; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6ed12b8634e24f8b,
    },
];

/// **The building human each start gives**, printed with the table.
pub(crate) const FORTIETH_HUMANS: &[Builds] = &[
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 28920, y: 54936 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 24480, y: 55200 },
                },
                square: [
                    sim::Pos { x: 28920, y: 52536 },
                    sim::Pos { x: 26520, y: 52536 },
                    sim::Pos { x: 26520, y: 54936 },
                    sim::Pos { x: 28920, y: 54936 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 21984, y: 52320 })),
            Some((415, sim::Pos { x: 27936, y: 51360 })),
            Some((416, sim::Pos { x: 22944, y: 59424 })),
            Some((417, sim::Pos { x: 26592, y: 55392 })),
            Some((418, sim::Pos { x: 25056, y: 56352 })),
            Some((419, sim::Pos { x: 28704, y: 54048 })),
            Some((420, sim::Pos { x: 26016, y: 56544 })),
            Some((421, sim::Pos { x: 21216, y: 53472 })),
            Some((423, sim::Pos { x: 24288, y: 54240 })),
            Some((423, sim::Pos { x: 26976, y: 54432 })),
            Some((424, sim::Pos { x: 26976, y: 56352 })),
            Some((425, sim::Pos { x: 24096, y: 56736 })),
            Some((426, sim::Pos { x: 25056, y: 57312 })),
            Some((434, sim::Pos { x: 21024, y: 60000 })),
            Some((437, sim::Pos { x: 27552, y: 55392 })),
            Some((437, sim::Pos { x: 25056, y: 53280 })),
            Some((437, sim::Pos { x: 26016, y: 57504 })),
            Some((438, sim::Pos { x: 24096, y: 53280 })),
            Some((525, sim::Pos { x: 23136, y: 55584 })),
            Some((526, sim::Pos { x: 25056, y: 58272 })),
            Some((527, sim::Pos { x: 22560, y: 54624 })),
            Some((528, sim::Pos { x: 28512, y: 55392 })),
            Some((531, sim::Pos { x: 27936, y: 59424 })),
            Some((531, sim::Pos { x: 24096, y: 50784 })),
            Some((531, sim::Pos { x: 26784, y: 50784 })),
            Some((525, sim::Pos { x: 26208, y: 52896 })),
            Some((527, sim::Pos { x: 24096, y: 58080 })),
            Some((527, sim::Pos { x: 26976, y: 58080 })),
            Some((531, sim::Pos { x: 20832, y: 56736 })),
            Some((531, sim::Pos { x: 24096, y: 60000 })),
            Some((531, sim::Pos { x: 21216, y: 57696 })),
            Some((531, sim::Pos { x: 28896, y: 59424 })),
            Some((532, sim::Pos { x: 24864, y: 52320 })),
            Some((533, sim::Pos { x: 26016, y: 58464 })),
            Some((534, sim::Pos { x: 23904, y: 52320 })),
            Some((540, sim::Pos { x: 22176, y: 55584 })),
            Some((414, sim::Pos { x: 30048, y: 56736 })),
            Some((414, sim::Pos { x: 30048, y: 57696 })),
            Some((414, sim::Pos { x: 21984, y: 59232 })),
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
                    scout_to: sim::Pos { x: 55608, y: 56472 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 56160, y: 57312 },
                },
                square: [
                    sim::Pos { x: 55608, y: 54072 },
                    sim::Pos { x: 58008, y: 54072 },
                    sim::Pos { x: 58008, y: 56472 },
                    sim::Pos { x: 55608, y: 56472 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 59232, y: 52704 })),
            Some((415, sim::Pos { x: 60192, y: 58656 })),
            Some((416, sim::Pos { x: 53664, y: 60192 })),
            Some((417, sim::Pos { x: 55200, y: 56928 })),
            Some((418, sim::Pos { x: 57120, y: 57120 })),
            Some((419, sim::Pos { x: 54432, y: 55968 })),
            Some((420, sim::Pos { x: 55200, y: 57888 })),
            Some((421, sim::Pos { x: 53472, y: 51936 })),
            Some((423, sim::Pos { x: 54240, y: 56928 })),
            Some((423, sim::Pos { x: 58272, y: 56160 })),
            Some((424, sim::Pos { x: 56160, y: 58272 })),
            Some((425, sim::Pos { x: 57120, y: 58080 })),
            Some((426, sim::Pos { x: 58272, y: 55200 })),
            Some((434, sim::Pos { x: 60768, y: 51552 })),
            Some((437, sim::Pos { x: 54432, y: 55008 })),
            Some((437, sim::Pos { x: 58080, y: 57312 })),
            Some((437, sim::Pos { x: 55008, y: 54048 })),
            Some((438, sim::Pos { x: 58272, y: 54240 })),
            Some((525, sim::Pos { x: 56160, y: 55392 })),
            Some((526, sim::Pos { x: 55200, y: 58848 })),
            Some((527, sim::Pos { x: 56160, y: 53280 })),
            Some((528, sim::Pos { x: 59232, y: 56160 })),
            Some((529, sim::Pos { x: 56160, y: 59232 })),
            Some((527, sim::Pos { x: 57120, y: 53280 })),
            Some((520, sim::Pos { x: 53280, y: 56928 })),
            Some((525, sim::Pos { x: 56928, y: 54432 })),
            Some((527, sim::Pos { x: 59040, y: 57120 })),
            Some((527, sim::Pos { x: 57120, y: 59040 })),
            Some((531, sim::Pos { x: 58080, y: 53088 })),
            Some((531, sim::Pos { x: 56160, y: 52320 })),
            Some((531, sim::Pos { x: 57120, y: 52320 })),
            Some((531, sim::Pos { x: 56160, y: 60192 })),
            Some((534, sim::Pos { x: 60192, y: 57120 })),
            Some((534, sim::Pos { x: 55200, y: 60192 })),
            Some((534, sim::Pos { x: 58080, y: 52128 })),
            Some((414, sim::Pos { x: 55200, y: 52512 })),
            Some((414, sim::Pos { x: 57120, y: 60000 })),
            Some((414, sim::Pos { x: 51936, y: 57696 })),
            Some((414, sim::Pos { x: 55200, y: 51552 })),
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
                    scout_to: sim::Pos { x: 57144, y: 43416 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 57504, y: 43104 },
                },
                square: [
                    sim::Pos { x: 57144, y: 41016 },
                    sim::Pos { x: 59544, y: 41016 },
                    sim::Pos { x: 59544, y: 43416 },
                    sim::Pos { x: 57144, y: 43416 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 61920, y: 40032 })),
            Some((415, sim::Pos { x: 54432, y: 45600 })),
            Some((416, sim::Pos { x: 55584, y: 39264 })),
            Some((417, sim::Pos { x: 58464, y: 44256 })),
            Some((418, sim::Pos { x: 57504, y: 44064 })),
            Some((419, sim::Pos { x: 57888, y: 45600 })),
            Some((420, sim::Pos { x: 59616, y: 43680 })),
            Some((421, sim::Pos { x: 54240, y: 41184 })),
            Some((423, sim::Pos { x: 57312, y: 42144 })),
            Some((423, sim::Pos { x: 59424, y: 44640 })),
            Some((424, sim::Pos { x: 56544, y: 43104 })),
            Some((425, sim::Pos { x: 60576, y: 43104 })),
            Some((426, sim::Pos { x: 58848, y: 40992 })),
            Some((437, sim::Pos { x: 60384, y: 41952 })),
            Some((437, sim::Pos { x: 56352, y: 42144 })),
            Some((437, sim::Pos { x: 60576, y: 44064 })),
            Some((437, sim::Pos { x: 59808, y: 40992 })),
            Some((438, sim::Pos { x: 58848, y: 45600 })),
            Some((525, sim::Pos { x: 58848, y: 42336 })),
            Some((526, sim::Pos { x: 55584, y: 43104 })),
            Some((527, sim::Pos { x: 56352, y: 41184 })),
            Some((528, sim::Pos { x: 61536, y: 43104 })),
            Some((527, sim::Pos { x: 61344, y: 42144 })),
            Some((447, sim::Pos { x: 58848, y: 40032 })),
            Some((520, sim::Pos { x: 60384, y: 45024 })),
            Some((525, sim::Pos { x: 56928, y: 45024 })),
            Some((531, sim::Pos { x: 60960, y: 40608 })),
            Some((531, sim::Pos { x: 61920, y: 44256 })),
            Some((531, sim::Pos { x: 59808, y: 39648 })),
            Some((531, sim::Pos { x: 54624, y: 42720 })),
            Some((531, sim::Pos { x: 61920, y: 41184 })),
            Some((531, sim::Pos { x: 62304, y: 42144 })),
            Some((534, sim::Pos { x: 62496, y: 43104 })),
            Some((534, sim::Pos { x: 58656, y: 38880 })),
            Some((534, sim::Pos { x: 62304, y: 45216 })),
            Some((414, sim::Pos { x: 62880, y: 44064 })),
            Some((414, sim::Pos { x: 62880, y: 41184 })),
            Some((414, sim::Pos { x: 62880, y: 40224 })),
            Some((414, sim::Pos { x: 54432, y: 46560 })),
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
            Some((526, sim::Pos { x: 43104, y: 25440 })),
            Some((447, sim::Pos { x: 40992, y: 24480 })),
            Some((520, sim::Pos { x: 41184, y: 20448 })),
            Some((525, sim::Pos { x: 40608, y: 21408 })),
            Some((531, sim::Pos { x: 41760, y: 17760 })),
            Some((531, sim::Pos { x: 41760, y: 26976 })),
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
                    scout_to: sim::Pos { x: 60216, y: 25752 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 59808, y: 25824 },
                },
                square: [
                    sim::Pos { x: 60216, y: 28152 },
                    sim::Pos { x: 62616, y: 28152 },
                    sim::Pos { x: 62616, y: 25752 },
                    sim::Pos { x: 60216, y: 25752 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 64032, y: 22176 })),
            Some((415, sim::Pos { x: 57696, y: 28896 })),
            Some((416, sim::Pos { x: 62112, y: 20832 })),
            Some((417, sim::Pos { x: 61344, y: 24480 })),
            Some((418, sim::Pos { x: 58848, y: 25440 })),
            Some((419, sim::Pos { x: 62880, y: 27936 })),
            Some((420, sim::Pos { x: 61920, y: 25440 })),
            Some((423, sim::Pos { x: 61920, y: 26400 })),
            Some((423, sim::Pos { x: 62304, y: 24480 })),
            Some((423, sim::Pos { x: 59424, y: 24096 })),
            Some((424, sim::Pos { x: 59424, y: 26784 })),
            Some((425, sim::Pos { x: 61344, y: 23520 })),
            Some((426, sim::Pos { x: 61536, y: 27360 })),
            Some((437, sim::Pos { x: 60384, y: 23520 })),
            Some((437, sim::Pos { x: 62880, y: 25440 })),
            Some((437, sim::Pos { x: 62880, y: 26400 })),
            Some((437, sim::Pos { x: 62304, y: 23520 })),
            Some((438, sim::Pos { x: 58464, y: 24480 })),
            Some((525, sim::Pos { x: 58464, y: 26400 })),
            Some((526, sim::Pos { x: 59424, y: 23136 })),
            Some((527, sim::Pos { x: 63264, y: 24480 })),
            Some((528, sim::Pos { x: 60768, y: 22560 })),
            Some((529, sim::Pos { x: 63840, y: 25440 })),
            Some((527, sim::Pos { x: 58464, y: 23520 })),
            Some((520, sim::Pos { x: 57888, y: 25440 })),
            Some((525, sim::Pos { x: 59040, y: 27744 })),
            Some((527, sim::Pos { x: 61728, y: 22560 })),
            Some((527, sim::Pos { x: 61728, y: 28320 })),
            Some((531, sim::Pos { x: 65376, y: 24096 })),
            Some((531, sim::Pos { x: 65376, y: 26784 })),
            Some((531, sim::Pos { x: 62112, y: 30048 })),
            Some((531, sim::Pos { x: 63072, y: 21216 })),
            Some((534, sim::Pos { x: 63264, y: 23520 })),
            Some((534, sim::Pos { x: 63840, y: 26400 })),
            Some((534, sim::Pos { x: 58080, y: 27360 })),
            Some((414, sim::Pos { x: 59424, y: 30048 })),
            Some((414, sim::Pos { x: 64992, y: 23136 })),
            Some((414, sim::Pos { x: 58272, y: 29856 })),
            Some((414, sim::Pos { x: 64032, y: 21216 })),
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
                    scout_to: sim::Pos { x: 57912, y: 29592 },
                    capital: 2000,
                    builder: 10,
                    farm_at: sim::Pos { x: 59616, y: 29088 },
                },
                square: [
                    sim::Pos { x: 57912, y: 31992 },
                    sim::Pos { x: 60312, y: 31992 },
                    sim::Pos { x: 60312, y: 29592 },
                    sim::Pos { x: 57912, y: 29592 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13],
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
            Some((420, sim::Pos { x: 57888, y: 28704 })),
            Some((423, sim::Pos { x: 60576, y: 28704 })),
            Some((423, sim::Pos { x: 59616, y: 28128 })),
            Some((423, sim::Pos { x: 57120, y: 30048 })),
            Some((424, sim::Pos { x: 59232, y: 32160 })),
            Some((425, sim::Pos { x: 58656, y: 27744 })),
            Some((426, sim::Pos { x: 60576, y: 27744 })),
            Some((437, sim::Pos { x: 61536, y: 28896 })),
            Some((437, sim::Pos { x: 58272, y: 32544 })),
            Some((437, sim::Pos { x: 56544, y: 31008 })),
            Some((437, sim::Pos { x: 61920, y: 31008 })),
            Some((438, sim::Pos { x: 59616, y: 27168 })),
            Some((525, sim::Pos { x: 60192, y: 30048 })),
            Some((526, sim::Pos { x: 58464, y: 26784 })),
            Some((527, sim::Pos { x: 57504, y: 27168 })),
            Some((531, sim::Pos { x: 63648, y: 31968 })),
            Some((531, sim::Pos { x: 54624, y: 27360 })),
            Some((534, sim::Pos { x: 55584, y: 31008 })),
            Some((520, sim::Pos { x: 61536, y: 27936 })),
            Some((525, sim::Pos { x: 56928, y: 29088 })),
            Some((534, sim::Pos { x: 57696, y: 33504 })),
            Some((534, sim::Pos { x: 56736, y: 34464 })),
            Some((414, sim::Pos { x: 63840, y: 28512 })),
            Some((417, sim::Pos { x: 56544, y: 31968 })),
            Some((417, sim::Pos { x: 61920, y: 31968 })),
            Some((418, sim::Pos { x: 56160, y: 30048 })),
            Some((418, sim::Pos { x: 58656, y: 33504 })),
            Some((418, sim::Pos { x: 62496, y: 28704 })),
            Some((418, sim::Pos { x: 56544, y: 27552 })),
            Some((418, sim::Pos { x: 59424, y: 26208 })),
            Some((418, sim::Pos { x: 62496, y: 27744 })),
            Some((418, sim::Pos { x: 55200, y: 30048 })),
            Some((418, sim::Pos { x: 55584, y: 28320 })),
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
                    scout_to: sim::Pos { x: 7416, y: 36504 },
                    capital: 2000,
                    builder: 9,
                    farm_at: sim::Pos { x: 5088, y: 34464 },
                },
                square: [
                    sim::Pos { x: 7416, y: 34104 },
                    sim::Pos { x: 5016, y: 34104 },
                    sim::Pos { x: 5016, y: 36504 },
                    sim::Pos { x: 7416, y: 36504 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 7968, y: 32160 })),
            Some((415, sim::Pos { x: 1248, y: 38496 })),
            Some((417, sim::Pos { x: 5856, y: 35424 })),
            Some((418, sim::Pos { x: 4128, y: 36576 })),
            Some((419, sim::Pos { x: 3744, y: 34464 })),
            Some((420, sim::Pos { x: 5856, y: 36384 })),
            Some((420, sim::Pos { x: 6048, y: 34464 })),
            Some((421, sim::Pos { x: 8160, y: 36576 })),
            Some((423, sim::Pos { x: 6816, y: 35424 })),
            Some((423, sim::Pos { x: 5664, y: 33504 })),
            Some((424, sim::Pos { x: 4320, y: 37536 })),
            Some((425, sim::Pos { x: 6816, y: 36384 })),
            Some((426, sim::Pos { x: 7008, y: 34464 })),
            Some((434, sim::Pos { x: 8544, y: 39072 })),
            Some((437, sim::Pos { x: 2208, y: 36000 })),
            Some((437, sim::Pos { x: 6624, y: 33504 })),
            Some((437, sim::Pos { x: 2016, y: 35040 })),
            Some((438, sim::Pos { x: 5664, y: 32544 })),
            Some((524, sim::Pos { x: 3168, y: 36576 })),
            Some((526, sim::Pos { x: 4704, y: 38496 })),
            Some((531, sim::Pos { x: 2208, y: 39456 })),
            Some((531, sim::Pos { x: 6048, y: 30816 })),
            Some((531, sim::Pos { x: 7008, y: 31200 })),
            Some((531, sim::Pos { x: 6816, y: 32544 })),
            Some((531, sim::Pos { x: 1248, y: 36576 })),
            Some((531, sim::Pos { x: 1056, y: 35616 })),
            Some((531, sim::Pos { x: 4704, y: 39456 })),
            Some((531, sim::Pos { x: 1248, y: 37536 })),
            Some((531, sim::Pos { x: 3744, y: 39456 })),
            Some((531, sim::Pos { x: 5664, y: 39456 })),
            Some((531, sim::Pos { x: 4896, y: 30816 })),
            Some((531, sim::Pos { x: 9312, y: 36384 })),
            Some((534, sim::Pos { x: 8928, y: 32736 })),
            Some((534, sim::Pos { x: 1248, y: 39456 })),
            Some((534, sim::Pos { x: 7968, y: 31200 })),
            Some((414, sim::Pos { x: 6624, y: 39264 })),
            Some((414, sim::Pos { x: 8928, y: 31776 })),
            Some((417, sim::Pos { x: 3744, y: 38496 })),
            Some((418, sim::Pos { x: 2208, y: 36960 })),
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

/// **The alliance each file ends by an order**, as `(frame, whom)`: the
/// one `declare` with `treaty` 1.
#[cfg(test)]
const FORTIETH_BREAKS: [Option<(i32, i32)>; 8] = [
    None,
    None,
    Some((6842, 1)),
    Some((4442, 5)),
    Some((4442, 1)),
    Some((4442, 7)),
    Some((4442, 2)),
    Some((4442, 3)),
];

/// **The wars of the fortieth**, row for row with [`FORTIETH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTIETH_WARS: [Option<(usize, u64)>; 8] = [
    Some((689, 0xee4627c46f2b247e)), // row 2032
    Some((771, 0xd3d5f8d50fb287d2)), // row 2033
    Some((775, 0x3d544171f70d9014)), // row 2034
    Some((751, 0x0c61376b677d9734)), // row 2035
    Some((849, 0xbd28ff7b1c104e13)), // row 2036
    Some((711, 0x0a2d4db6e3d5e5ec)), // row 2037
    Some((720, 0xce783f9927fb6571)), // row 2038
    Some((711, 0xc14a7047f63daf9c)), // row 2039
];

/// **The fortieth's pins**, row for row with [`FORTIETH_ROWS`]:
/// as found by the pass of 2026-12-24. The `// runNNNN:
/// row R` line over each entry is what `pin_found.py` and `repin_held.py` key
/// on.
pub(crate) const FORTIETH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2929: row 2032
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                9308, 9308, 24001, 9454, 9370, 9367, 9308, 9308, 9379, 11765, 9642, 9308,
            ],
            first: &[
                ("units", (9308, Some(1960916703), 875086081)),
                ("builds", (9308, Some(1255526311), 250137195)),
                ("ammo", (9345, Some(32668616), 3896605470)),
                ("deaths", (9370, Some(1718983735), 1409257127)),
                ("groups", (9367, Some(1223005538), 4014904691)),
                ("guys", (9308, Some(3600684507), 3944692559)),
                ("leaders", (9308, Some(973725649), 2906053821)),
                ("cities", (9360, Some(2641994457), 2478154453)),
                ("items", (11765, Some(953943099), 861668347)),
                ("goods", (9642, Some(3851059143), 1146827)),
                ("world", (9308, Some(57061080), 259501792)),
            ],
            over: None,
        },
        // Item 5621: 16301 -> whole, a Merchant whose pack is killed is drawn unpacked again: `0/94`'s first figure's
        // `gpiece` ours 10923, theirs 4587, to 16308 (docs/RECGAME.md §247).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2930: row 2033
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                21762, 21837, 24001, 21829, 21856, 21848, 21762, 21840, 21909, 24001, 23334, 21807,
            ],
            first: &[
                ("units", (21762, Some(1346011503), 3969417429)),
                ("builds", (21837, Some(2247940604), 2009520228)),
                ("ammo", (21829, Some(3505095349), 1989115906)),
                ("deaths", (21856, Some(424064227), 3554321634)),
                ("groups", (21848, Some(3650608412), 1747508249)),
                ("guys", (21762, Some(605142789), 972799768)),
                ("leaders", (21809, Some(3620819349), 2645119253)),
                ("cities", (21876, Some(386278247), 2732467097)),
                ("goods", (23334, Some(2914893435), 2326642265)),
                ("world", (21770, Some(1481814913), 2090447680)),
            ],
            over: None,
        },
        // Item 5610: 21762 -> whole, a detour is placed by the order's stored offset: the Transport Freighter 2/63's near node `to_y` ours 11412, theirs 11316 (docs/RECGAME.md §246).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2931: row 2034
    Some(super::held_out::FirstScore {
        last: Some(11188),
        found: super::held_out::Score {
            states: 11189,
            agreed: [
                11188, 11189, 11189, 11189, 11189, 11189, 11189, 11189, 11189, 11189, 11189, 11189,
            ],
            first: &[("units", (0, Some(1038197210), 2339283478))],
            over: None,
        },
        // Item 5611: 0 -> whole, a Citizen trained at the setup keeps its birth point: `1/15`'s `orders_y` ours 24888, theirs 23928 (docs/START.md §2.1).
        moved: Some(super::held_out::Score {
            states: 11189,
            agreed: [11189; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2932: row 2035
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
    // run2933: row 2036
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                15441, 15441, 24001, 15700, 15458, 15443, 15441, 15448, 15519, 24001, 20740, 15441,
            ],
            first: &[
                ("units", (15441, Some(735734587), 1106930992)),
                ("builds", (15441, Some(3491997381), 1451140819)),
                ("ammo", (15443, Some(2999755932), 2816779523)),
                ("deaths", (15458, Some(3487286321), 3443573808)),
                ("groups", (15443, Some(3501438799), 823572302)),
                ("guys", (15441, Some(1508295953), 3253323316)),
                ("leaders", (15448, Some(1915920998), 781820521)),
                ("cities", (15448, Some(3169170691), 3309745412)),
                ("goods", (20740, Some(3528472457), 803157961)),
                ("world", (15441, Some(293050570), 3079509828)),
            ],
            over: None,
        },
        // Item 5626: 19881 -> whole, a route begun beside its far city marks that city with its own index: slot 0's city 1
        // `traded_with[0]` ours 1, theirs 3, and 70 wealth (docs/RECGAME.md §251).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2934: row 2037
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                8929, 8929, 24001, 9025, 8929, 8931, 8929, 8929, 8995, 24001, 9062, 8918,
            ],
            first: &[
                ("units", (8929, Some(124777604), 2034289787)),
                ("builds", (8929, Some(733248557), 2576971401)),
                ("ammo", (8929, Some(1766419056), 2058381737)),
                ("deaths", (8929, Some(3125327077), 3310531816)),
                ("groups", (8931, Some(1511066241), 4026403458)),
                ("guys", (8929, Some(703464442), 234700315)),
                ("leaders", (8929, Some(3715098346), 295625710)),
                ("cities", (8995, Some(3712255913), 1537771686)),
                ("goods", (9062, Some(3470836017), 4154245431)),
                ("world", (3181, Some(738804510), 3490399137)),
            ],
            over: None,
        },
        // Item 5609: 3181 stood on `world`; the nine lines that parted from 8929 go on to 8950 and past it
        // (docs/RECGAME.md §245). Item 5612: `world` 3181 -> 12023, and the row parts first on 8950, `units` (§249).
        // Item 5627: `units` 8950 -> 12023, with `groups`, `guys` and `world` (§250). Item 5629: every line to the close (§254).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2935: row 2038
    Some(super::held_out::FirstScore {
        last: Some(13335),
        found: super::held_out::Score {
            states: 13336,
            agreed: [
                13336, 13336, 13336, 13336, 13336, 13336, 13336, 13336, 13336, 13336, 13336, 13336,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2936: row 2039
    Some(super::held_out::FirstScore {
        last: Some(11039),
        found: super::held_out::Score {
            states: 11040,
            agreed: [
                9159, 11040, 11040, 11040, 11040, 10920, 11040, 11040, 11040, 11040, 11040, 9234,
            ],
            first: &[
                ("units", (9159, Some(2412317604), 3967880036)),
                ("groups", (10101, Some(4220841069), 2898129001)),
                ("world", (9234, Some(1612892184), 3035809396)),
            ],
            over: None,
        },
        // Item 5614 (`docs/RECGAME.md` §252): an upgraded Heavy Fireship is no
        // detector, `units` 9,159 and `world` 9,234 to the close. Item 5628 (§253):
        // an `eject_all` writes its group's `form`, `groups` 10,101 to the close.
        moved: Some(super::held_out::Score {
            states: 11040,
            agreed: [11040; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The fortieth's line**: the games whole of those taken, and the games
/// taken, from [`FORTIETH_SCORES`] alone (DECISIONS 184 §4).
pub(crate) const FORTIETH_LINE: (usize, usize) = super::held_out::line_of(&FORTIETH_SCORES);

/// **The fortieth battery**, a `Battery` from its declaration. Row `k` is
/// `run2929 + k`.
pub(crate) const FORTIETH: super::held_out::Battery = super::held_out::Battery {
    label: FORTIETH_LABEL,
    item: 5594,
    run: 2929,
    runs: &[],
    // The assassin's two were minted again after the rule's last reader.
    items: &[5607, 5607],
    table: &HELD_OUT_FORTIETH,
    scores: &FORTIETH_SCORES,
    scores_name: "FORTIETH_SCORES",
    line: FORTIETH_LINE,
    frames: FORTIETH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::commands::Command;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_rows::{Field, Held, Kinds, Skips, unheld};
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
            teams: FORTIETH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = FORTIETH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        page_with(d, 0, &sets, &fours(k))
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = FORTIETH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`FORTIETH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The fortieth declaration** (item 5594, before any file): each row
    /// is [`BREAK_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`FORTIETH_EXTENTS`]' square with [`FORTIETH_SIDES`]; and the
    /// building human is [`FORTIETH_HUMANS`]'. `RON_HELD_OUT_PRINT=40`
    /// prints both tables as Rust.
    #[test]
    fn the_fortieth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| BREAK_ROW0 + k).collect();
        assert_eq!(rows, FORTIETH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != FORTIETH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "40");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in FORTIETH_ROWS.iter().enumerate() {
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
            for &(key, v) in FORTIETH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                *FORTIETH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            let got = building_rule(&b, FORTIETH_ROUND_LAST)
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
                (FORTIETH_EXTENTS[k], FORTIETH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                FORTIETH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let want = &HELD_OUT_FORTIETH[k];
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
                FORTIETH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_FORTIETH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const FORTIETH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(&FORTIETH_HUMANS[k], FORTIETH_ROUND_LAST, Toggle::Pair)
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
            "item{}-row{:03}-{FORTIETH_FRAMES}.rcx",
            FORTIETH.item_of(k),
            FORTIETH_ROWS[k]
        )
    }

    /// **The fortieth's files are minted**: opt-in by
    /// `RON_FORTIETH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTIETH_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`FORTIETH_FRAMES`]. Never over a file.
    #[test]
    fn the_fortieth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_FORTIETH_DRAFTS"),
            std::env::var_os("RON_FORTIETH_OUT"),
        ) else {
            eprintln!("skipping: RON_FORTIETH_DRAFTS and RON_FORTIETH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        // Four at a time, as the walks of a later gate.
        let only = std::env::var("RON_FORTIETH_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTIETH_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTIETH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &FORTIETH_HUMANS[k];
            assert_eq!(
                building_rule(&start, FORTIETH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                FORTIETH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(
                &loaded,
                &rec,
                human,
                FORTIETH_ROUND_LAST,
                FORTIETH_PAGES[k].breaks,
                None,
            )
            .orders;
            orders.retain(|o| o.0 <= FORTIETH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            // What the walk's orders do in ours, ahead of any file.
            let last = FORTIETH_FRAMES;
            let (acts, over) = effects(&inst, &loaded, &rec, &orders, &kinds(), last, false);
            for e in &acts {
                eprintln!(
                    "WALK {k} {} {} skipped {} {:?}",
                    e.kind, e.first, e.skipped, e.arms
                );
            }
            eprintln!("WALK {k} over {over}");
            rec.packages = crate::recgame::minted_packages(leader, &orders, FORTIETH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        };
        rows.chunks(4).for_each(|four| {
            eight_at_a_time(four, mint);
        });
    }

    /// Row `k`'s file; `None` where this machine has none.
    fn file(k: usize) -> Option<RecGame> {
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&FORTIETH, k) else {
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

    /// **The fortieth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`FORTIETH_WARS`] pins it, and the closing one.
    #[test]
    fn the_fortieth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_FORTIETH.iter().enumerate() {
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
                FORTIETH_WARS[k],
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
                Vec::from_iter(FORTIETH_BREAKS[k]),
                "row {row}: the alliance the file ends"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (FORTIETH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **The start permutation is kept in the lobby, and it is the
    /// original's** (item 5606, `docs/RECGAME.md` §243.1): the assassin rows'
    /// lists as §239.3 has them, and five scored rows whose file a packet
    /// was taken on, each held to that packet's own `Game::start_list`
    /// (`tools/recomp/get_target.py --lists`). Row 19's map does not randomise its starts.
    #[test]
    fn a_game_s_start_list_is_kept_and_is_the_original_s() {
        // A battery by its place, a row, its list; the packet's run.
        const KEPT: &[(usize, usize, [usize; 8])] = &[
            (40, 2032, [3, 2, 5, 4, 7, 6, 1, 0]),
            (40, 2033, [5, 4, 7, 6, 1, 0, 3, 2]),
            (13, 57, [3, 2, 5, 4, 7, 6, 1, 0]),   // run2058
            (23, 103, [4, 7, 6, 1, 0, 3, 2, 5]),  // run2423
            (32, 19, [0, 1, 2, 3, 4, 5, 6, 7]),   // run2538
            (33, 29, [1, 0, 3, 2, 5, 4, 7, 6]),   // run2821
            (39, 2024, [1, 0, 3, 2, 5, 4, 7, 6]), // run2906
        ];
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let start = |&(battery, row, theirs): &(usize, usize, [usize; 8])| {
            let b = crate::diff::held_out::BATTERIES[battery - 1];
            let k = b.table.iter().position(|r| r.row == row).expect("the row");
            let (Some(rcx), _) = crate::diff::held_out::tests::paths(b, k) else {
                eprintln!("skipping: no file of battery {battery}'s row {row}");
                return;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            let ours = built.sim.ai.lobby.start_list;
            println!("LIST {battery} {row} {ours:?}");
            assert_eq!(ours, theirs, "battery {battery}, row {row}");
        };
        KEPT.iter().for_each(start);
    }

    /// **A capital is seen by its owner's hunter from state 1** (item 5606,
    /// `docs/RECGAME.md` §243.2): on both assassin rows no capital has the
    /// bit at the start, and all eight have it after frame 0, where
    /// §239.3 left state 1 or 201 open.
    #[test]
    fn the_assassin_s_capitals_are_seen_by_their_hunters_from_state_1() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        for (k, row) in FORTIETH_ROWS.iter().enumerate().take(2) {
            let Some(rec) = file(k) else { continue };
            let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
            let seen = |s: &sim::Sim| -> Vec<bool> {
                (0..8u8)
                    .map(|hunter| {
                        let prey = s.leader_target(hunter);
                        let mut capitals = s
                            .cities
                            .cities
                            .iter()
                            .filter(|c| c.alive && c.capital && c.owner == prey);
                        let b = capitals.next().expect("a capital").building;
                        s.buildings[b].ever_seen >> hunter & 1 == 1
                    })
                    .collect()
            };
            assert_eq!(seen(&built.sim), [false; 8], "row {row}: state 0");
            built.sim.command().tick();
            assert_eq!(seen(&built.sim), [true; 8], "row {row}: state 1");
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`FORTIETH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)).
    #[test]
    fn the_fortieth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end =
            |&k: &usize| crate::diff::game_end::tests::walk(&loaded, &FORTIETH, k, FORTIETH_FRAMES);
        // Four at a time, as the arms' test.
        let fours = rows.chunks(4);
        let ends: Vec<_> = fours.flat_map(|c| eight_at_a_time(c, end)).collect();
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let Some(e) = e else { continue };
            let last = e.over.map_or(-1, |o| o - 1);
            let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
            println!("END {k} {got:?}");
            if got != FORTIETH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    FORTIETH_ROWS[k], FORTIETH_PREDICTED[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`FORTIETH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one of the 24 acts on three files or more, and
    /// the stream delivers each but [`FORTIETH_SKIPS`]. **The original's word on the
    /// 24 is its own coverage of these takes** ([`own_takes_enter`]): each kind
    /// on three of them or more, and 49 handlers between them.
    ///
    /// [`own_takes_enter`]: crate::diff::handlers::own_takes_enter
    #[test]
    fn the_fortieth_s_files_enter_each_kind_by_its_arm() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(FORTIETH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(FORTIETH_FRAMES);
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
            let row = FORTIETH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != FORTIETH_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                let skips = FORTIETH_SKIPS[k].iter().find(|s| s.0 == kind);
                if e.skipped != skips.map_or(0, |s| s.1) {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                if kind == "declare" || FORTIETH_PAGES[k].breaks.is_some() {
                    let ended = |a: &&(&str, usize)| a.0 == "an alliance ended";
                    let n = e.arms.iter().find(ended).map_or(0, |a| a.1);
                    let want = usize::from(kind == "declare" && FORTIETH_PAGES[k].breaks.is_some());
                    if n != want {
                        wrong.push(format!("row {row}: {n} alliances ended by a {kind}"));
                    }
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            if have != FORTIETH_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            if n < 3 {
                wrong.push(format!("{kind} acts on {n} files"));
            }
        }
        wrong.extend(crate::diff::handlers::own_takes_enter(
            &FORTIETH,
            &kinds(),
            3,
            49,
        ));
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The battery as its rows' readers take it; its games' one ask is
    /// [`Held::asks`].
    pub(crate) const HELD: Held = Held {
        battery: &FORTIETH,
        predicted: &FORTIETH_PREDICTED,
        falls: None,
        arms: &FORTIETH_ARMS,
        skips: Skips::Count(&FORTIETH_SKIPS),
        mlrs: &FORTIETH_MLRS,
        kinds: Kinds {
            all: kinds,
            least: 3,
            untaken: &[],
            breaks: Some(|k| FORTIETH_PAGES[k].breaks.is_some()),
        },
        once: &[],
        also: &[],
        gates: unheld,
        orders: unheld,
    };

    /// [`the_fortieth_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_fortieth_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// [`the_fortieth_s_files_enter_each_kind_by_its_arm`], off the walk's rows.
    #[test]
    fn the_fortieth_s_rows_enter_each_kind_by_its_arm() {
        HELD.enter_each_kind();
    }

    /// The handlers the original enters on the eight takes between them
    /// ([`Held::enters`]), **a test of its own**: an arm that is not the pinned ends the
    /// one above before it would be asked.
    #[test]
    fn the_fortieth_s_rows_enter_the_original_s_handlers() {
        HELD.enters(49);
    }

    /// The fields of the ends' and the arms' lines no reader turns red on: an arm's
    /// frame and a skip's, printed by the old test and never held, whom a leader fell
    /// to, which this battery pins no more than it did and the army of the fallen,
    /// which is `game_end`'s.
    const UNREAD: &[Field] = &[
        ("arms", "arm", 1),
        ("arms", "skipped", 1),
        ("end", "fell", 3),
        ("end", "fell", 4),
    ];

    /// [`Held::fields_are_read`] on the two sections this battery reads.
    #[test]
    fn every_field_of_the_fortieth_s_ends_and_arms_is_read() {
        HELD.fields_are_read(&["end", "arms"], UNREAD);
    }

    /// **The fortieth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2032: TEAM_STYLE 2, Australian Outback.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2032() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[0]);
    }

    /// Row 2033 (TEAM_STYLE 2, Sea Power) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2033() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[1]);
    }

    /// Row 2034 (TEAM_STYLE 0, Nile Delta) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2034() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[2]);
    }

    /// Row 2035 (TEAM_STYLE 8, East Meets West) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2035() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[3]);
    }

    /// Row 2036 (TEAM_STYLE 11, Amazon Rainforest) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2036() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[4]);
    }

    /// Row 2037 (TEAM_STYLE 0, Warring States) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2037() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[5]);
    }

    /// Row 2038 (TEAM_STYLE 8, Colonial Powers) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2038() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[6]);
    }

    /// Row 2039 (TEAM_STYLE 11, Sea Power) of [`the_fortieth_held_out_games_score_as_pinned_row_2032`]'s eight.
    #[test]
    fn the_fortieth_held_out_games_score_as_pinned_row_2039() {
        super::super::held_out::tests::games_score_rows_as_pinned(&FORTIETH, &[7]);
    }

    /// **The fortieth's line, from its pins alone.**
    #[test]
    fn the_fortieth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&FORTIETH);
    }
}
