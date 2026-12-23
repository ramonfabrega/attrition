//! **Parity held out, thirty-ninth: the human who gives every order, on
//! eight declared lobbies** (item 5531; `docs/RECGAME.md` §223).
//!
//! The rule is [`held_orders`](super::held_orders)' whole, 24 kinds, which was
//! read on one draft's lobby alone. Each lobby here is the sweep's base page
//! on the Huge map with eight seats, moved to a `TEAM_STYLE` that lets a
//! person change sides (0, 8 or 11), with a map, an age and teams of its own.
//! The three styles are one game in ours, so 8 and 11 differ from 0 by the
//! row's map, age and teams alone: what they part in the original is the
//! takes' to say. **Taken and pinned as found by the pass of 2026-12-23**,
//! none whole ([`THIRTY_NINTH_SCORES`]).
//!
//! **Declared with its mint** (DECISIONS 197 §4): lobby `k` is row
//! [`ORDER_ROW0`]` + k`, run `run2890` plus `k`, each reserved until the pass
//! takes it (DECISIONS 210 §4). Each file is played back in ours to
//! [`THIRTY_NINTH_PREDICTED`], and each kind by the arm it enters
//! ([`THIRTY_NINTH_ARMS`]).

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
use super::held_thirty_eighth::PAGE_ROW0;

/// One lobby: what it moves off the recipe (the sweep's base row, the Huge
/// map, eight seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OrderPage {
    /// Each a dropdown's entry, as the client's `--set` takes it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order.
    pub(crate) teams: &'static [i32],
}

/// **The lobbies chosen.** Three ages with an Airbase in reach, three seas
/// (`sea_map` 3: rows 2025, 2029 and 2031), each start with an ally and
/// nobody at war. Each walked by the rule in ours before the mint.
pub(crate) const THIRTY_NINTH_PAGES: [OrderPage; 8] = [
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 14),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 18),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 9),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 12),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 0, 0, 1, 1, 0],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 2),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 22),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 3),
        ],
        teams: &[0, 1, 0, 1, 0, 1, 0, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 16),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 0, 1, 1, 0, 0, 1, 1],
    },
];

/// **A lobby's row is `ORDER_ROW0 + k`**, `k` its place in
/// [`THIRTY_NINTH_PAGES`]: the eight after the thirty-eighth's block at
/// [`PAGE_ROW0`]. The row names a game's file (`item5531-row<RRRR>-24000.rcx`),
/// its take's tag and its pin.
pub(crate) const ORDER_ROW0: usize = PAGE_ROW0 + 8;

/// **The thirty-ninth's rows**: [`ORDER_ROW0`] plus each lobby's place.
pub(crate) const THIRTY_NINTH_ROWS: [usize; 8] = [2024, 2025, 2026, 2027, 2028, 2029, 2030, 2031];

/// The thirty-ninth battery's label.
pub(crate) const THIRTY_NINTH_LABEL: &str = "Parity held out, thirty-ninth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90, and
/// the New World's own, 100 by 100.
const THIRTY_NINTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 100];

/// **The sides slot 0 opens on**, slots 1 to 7: `a` an ally, `p` at peace,
/// `w` at war; and the start's `sea_map`, 3 on a sea.
const THIRTY_NINTH_SIDES: [(&str, i32); 8] = [
    ("apppppp", 1),
    ("pappppp", 3),
    ("aaapppp", 0),
    ("ppaappa", 1),
    ("apppppp", 0),
    ("pappppp", 3),
    ("papapap", 0),
    ("appaapp", 3),
];

/// The thirty-ninth's recordings close on frame 24,000, as the thirty-eighth's.
pub(crate) const THIRTY_NINTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame, the sixteenth's.
pub(crate) const THIRTY_NINTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **How ours ends each minted file**: the last frame (−1: not over on
/// 24,000), the winners' and losers' slot masks, the lowest winner's
/// `victory_type` and the lowest loser's `defeat_type`. A prediction,
/// re-pinned where a rule moves the walk: row 2030's lost seats 5 and 7 until item 5571, and loses
/// none now; the walk parts from the original on 19,881.
pub(crate) const THIRTY_NINTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (10_893, 0b0101_0000, 0b1010_1111, 1, 5),
    (10_380, 0b1111_0000, 0b0000_1111, 1, 5),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
    (-1, 0b0000_0000, 0b0000_0000, -1, -1),
];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`THIRTY_NINTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const THIRTY_NINTH_ARMS: [Arms; 8] = [
    // row 2024
    // Item 5570: the walk moved with piece 4234's walk rounds; past the row's parting a
    // package can name a unit our walk no longer holds.
    // Item 5571: the walk moved with the peace's gift.
    // Item 5584: a trade the original refuses is refused.
    // Item 5583: a person's guard lays out the target's old guards too.
    &[
        ("patrol", &[("a patrol given", 21), ("the air arm", 14)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 20),
                ("formed", 4),
                ("not formed", 11),
            ],
        ),
        ("halt", &[("every order dropped", 33), ("an order kept", 2)]),
        (
            "attack_ground",
            &[("the ground arm", 33), ("nobody ordered", 3)],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 4), ("nobody ordered", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 26), ("a plane sent", 6)],
        ),
        ("flight", &[("no plane ready", 27), ("a plane sent", 5)]),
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
        ("eject_all", &[("the garrison sent out", 4)]),
        ("scramble", &[("a plane sent", 7), ("no plane ready", 1)]),
        (
            "stop_spell",
            &[("a cast stopped", 18), ("no cast stopped", 20)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 13),
                ("the siege walks up, the rest guards", 8),
                ("the whole group attacks", 4),
            ],
        ),
    ],
    // row 2025
    // Item 5570: the walk moved with piece 4234's walk rounds; past the row's parting a
    // package can name a unit our walk no longer holds.
    // Item 5572: and again with the doubled blow, on 7,828.
    &[
        ("patrol", &[("a patrol given", 14)]),
        ("form", &[("formed, the patrol kept", 13), ("formed", 1)]),
        ("halt", &[("every order dropped", 14)]),
        ("attack_ground", &[("the ground arm", 15)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("a route given", 3)]),
        (
            "launch_patrol",
            &[("no plane ready", 8), ("a plane sent", 3)],
        ),
        ("flight", &[("no plane ready", 9), ("a plane sent", 2)]),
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
        ("ping", &[("an ally's army sent", 15)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 3)]),
        ("stop_spell", &[("a cast stopped", 17)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 3),
                ("the whole group attacks", 3),
            ],
        ),
    ],
    // row 2026
    // Item 5570: the walk moved with piece 4234's walk rounds; past the row's parting a
    // package can name a unit our walk no longer holds.
    // Item 5583: a person's guard lays out the target's old guards too.
    &[
        ("patrol", &[("a patrol given", 8), ("the air arm", 6)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 8),
                ("not formed", 5),
                ("formed", 1),
            ],
        ),
        ("halt", &[("every order dropped", 13)]),
        ("attack_ground", &[("the ground arm", 14)]),
        ("alarm", &[("the bell", 2), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 3)]),
        ("trade", &[("a route given", 6)]),
        (
            "launch_patrol",
            &[("no plane ready", 6), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 8), ("a plane sent", 2)]),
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
        ("declare", &[("war", 2)]),
        ("chat_set", &[("a status changed", 16)]),
        ("ping", &[("an ally's army sent", 14)]),
        ("eject_all", &[("the garrison sent out", 3)]),
        ("scramble", &[("a plane sent", 2), ("no plane ready", 1)]),
        ("stop_spell", &[("a cast stopped", 16)]),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 4),
                ("the whole group attacks", 1),
            ],
        ),
    ],
    // row 2027
    // Item 5570: the walk moved with piece 4234's walk rounds; past the row's parting a
    // package can name a unit our walk no longer holds.
    // Item 5584: a trade the original refuses is refused.
    &[
        ("patrol", &[("a patrol given", 24), ("the air arm", 11)]),
        (
            "form",
            &[
                ("formed, the patrol kept", 24),
                ("not formed", 9),
                ("formed", 2),
            ],
        ),
        ("halt", &[("every order dropped", 35)]),
        (
            "attack_ground",
            &[
                ("the ground arm", 28),
                ("nobody ordered", 5),
                ("the air arm", 3),
            ],
        ),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 26)]),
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
        ("declare", &[("war", 6)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 36)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("scramble", &[("a plane sent", 3), ("no plane ready", 2)]),
        (
            "stop_spell",
            &[("a cast stopped", 37), ("no cast stopped", 1)],
        ),
        (
            "siege_attack",
            &[
                ("the siege attacks, the rest guards", 14),
                ("the whole group attacks", 1),
            ],
        ),
    ],
    // row 2028
    // Item 5570: the walk moved with piece 4234's walk rounds; past the row's parting a
    // package can name a unit our walk no longer holds.
    // Item 5572: the walk moved with the doubled blow, past the row's parting.
    &[
        ("patrol", &[("a patrol given", 34), ("nobody ordered", 1)]),
        ("form", &[("formed, the patrol kept", 34)]),
        ("halt", &[("every order dropped", 34)]),
        (
            "attack_ground",
            &[("the ground arm", 27), ("nobody ordered", 8)],
        ),
        ("alarm", &[("the bell", 6), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 11)]),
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
        ("eject_all", &[("the garrison sent out", 8)]),
        (
            "stop_spell",
            &[("a cast stopped", 29), ("no cast stopped", 9)],
        ),
    ],
    // row 2029
    // Item 5568: the walk moved past 6919, and three packages with it.
    // Item 5572: the walk moved with the doubled blow, past the row's parting.
    // Item 5583: a person's guard lays out the target's old guards too.
    &[
        ("patrol", &[("a patrol given", 35)]),
        ("form", &[("formed, the patrol kept", 35)]),
        ("halt", &[("every order dropped", 35)]),
        ("attack_ground", &[("the ground arm", 36)]),
        ("alarm", &[("the bell", 6), ("the all-clear", 1)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 11)]),
        (
            "launch_patrol",
            &[("no plane ready", 28), ("a plane sent", 4)],
        ),
        ("flight", &[("no plane ready", 31), ("a plane sent", 1)]),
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
        (
            "eject_all",
            &[("the garrison sent out", 3), ("nobody inside", 1)],
        ),
        ("scramble", &[("a plane sent", 7)]),
        ("stop_spell", &[("a cast stopped", 38)]),
        (
            "siege_attack",
            &[
                ("the siege walks up, the rest guards", 5),
                ("the siege attacks, the rest guards", 20),
            ],
        ),
    ],
    // row 2030
    // Item 5571: the walk moved with the peace's gift.
    // Item 5584: a trade the original refuses is refused.
    &[
        ("patrol", &[("a patrol given", 23)]),
        ("form", &[("formed, the patrol kept", 23)]),
        ("halt", &[("every order dropped", 24)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("trade", &[("a route given", 8)]),
        ("treaty", &[("asked", 24)]),
        ("tribute", &[("offered", 7)]),
        ("accept", &[("committed", 17), ("refused", 4)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 7)]),
        (
            "reject",
            &[
                ("withdrawn, code 0", 7),
                ("refused, code 2", 7),
                ("refused, code 2, no proposal", 1),
            ],
        ),
        ("declare", &[("refused", 8)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("nobody sent", 3), ("an ally's army sent", 24)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        ("stop_spell", &[("a cast stopped", 38)]),
    ],
    // row 2031
    &[
        ("patrol", &[("a patrol given", 28)]),
        ("form", &[("formed, the patrol kept", 28)]),
        ("halt", &[("every order dropped", 28)]),
        ("attack_ground", &[("nobody ordered", 4)]),
        ("alarm", &[("the bell", 5), ("the all-clear", 2)]),
        ("recall", &[("the rally cleared", 7)]),
        ("treaty", &[("asked", 12)]),
        ("tribute", &[("offered", 1)]),
        ("accept", &[("committed", 2), ("refused", 1)]),
        ("demand_tribute", &[("offered", 10)]),
        ("clear_tributes", &[("the record cleared", 10)]),
        ("clear_all", &[("the record cleared", 10)]),
        ("propose_attack", &[("asked", 1)]),
        (
            "reject",
            &[("withdrawn, code 0", 1), ("refused, code 2", 1)],
        ),
        ("declare", &[("refused", 9)]),
        ("chat_set", &[("a status changed", 38)]),
        ("ping", &[("an ally's army sent", 4)]),
        ("eject_all", &[("the garrison sent out", 6)]),
        (
            "stop_spell",
            &[("a cast stopped", 30), ("no cast stopped", 8)],
        ),
    ],
];

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row:
/// in ours it walks where the other engines attack, and what the original's
/// callee does with it is not read (parked 5563a). The takes answer it here.
pub(crate) const THIRTY_NINTH_MLRS: [&[i32]; 8] = [
    &[
        7760, 8360, 8960, 9560, 10160, 10760, 11360, 11960, 12560, 16160, 16760, 17360, 17960,
        18560, 19160, 19760, 20360, 20960, 21560, 22160, 22760,
    ], // row 2024
    &[7760, 8360, 8960, 9560], // row 2025
    &[7760, 8360, 8960, 9560], // row 2026
    &[],                       // row 2027
    &[],                       // row 2028
    &[],                       // row 2029
    &[],                       // row 2030
    &[],                       // row 2031
];

/// The packages our stream cannot act on, by kind, a row (item 5570). The
/// files were minted off our walks of 2026-12-22, and their orders name
/// units by number; a rule that moves a walk leaves a late package naming
/// units our walk no longer holds ("the selection acted on nothing"). Row
/// 2028's eight stand past its parting on 5,848 (item 5572 moved both walks),
/// and row 2029's five on 19,682 to 22,082, past its units' on 17,961 (item
/// 5588). Row
/// 2024's one, on 14,700, is the original's too: every line agrees for 460
/// states after it (item 5571), and so are row 2031's two, whose row is
/// whole (item 5573). Any other
/// skip on a state the walk shares with the original is a defect of ours.
#[cfg(test)]
const THIRTY_NINTH_SKIPS: [&[(&str, usize)]; 8] = [
    &[("attack_ground", 1), ("stop_spell", 1)], // row 2024
    &[],                                        // row 2025
    &[],                                        // row 2026
    &[],                                        // row 2027
    &[("patrol", 1), ("stop_spell", 7)],        // row 2028
    &[],                                        // row 2029
    &[],                                        // row 2030
    &[("stop_spell", 2)],                       // row 2031
];

/// **The thirty-ninth's rows, as declared** (item 5531, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=39`.
pub(crate) const HELD_OUT_THIRTY_NINTH: [HeldOut; 8] = [
    HeldOut {
        row: 2024,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xc8b78c519e5cc455,
    },
    HeldOut {
        row: 2025,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xfcfdd77a9346dd61,
    },
    HeldOut {
        row: 2026,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 9; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 7; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5a88a62bf0d09da6,
    },
    HeldOut {
        row: 2027,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 12; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5089306fe23482d9,
    },
    HeldOut {
        row: 2028,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 8; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xbeb19c7e3c0467b4,
    },
    HeldOut {
        row: 2029,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 22; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 6; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x6f3f90637952776e,
    },
    HeldOut {
        row: 2030,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 3; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 0; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x51caa890b533070c,
    },
    HeldOut {
        row: 2031,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 11; MAP_STYLE 16; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 5; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 1; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x2e017d7e337e8586,
    },
];

/// **The building human each start gives**, printed with the table.
pub(crate) const THIRTY_NINTH_HUMANS: &[Builds] = &[
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25848, y: 3480 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 22368, y: 3552 },
                },
                square: [
                    sim::Pos { x: 25848, y: 5880 },
                    sim::Pos { x: 23448, y: 5880 },
                    sim::Pos { x: 23448, y: 3480 },
                    sim::Pos { x: 25848, y: 3480 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 18912, y: 5472 })),
            Some((415, sim::Pos { x: 17760, y: 3744 })),
            Some((416, sim::Pos { x: 21024, y: 7008 })),
            Some((417, sim::Pos { x: 23520, y: 2976 })),
            Some((418, sim::Pos { x: 21408, y: 3552 })),
            Some((419, sim::Pos { x: 24672, y: 2016 })),
            Some((420, sim::Pos { x: 23328, y: 3936 })),
            Some((421, sim::Pos { x: 18144, y: 1248 })),
            Some((423, sim::Pos { x: 21024, y: 1056 })),
            Some((423, sim::Pos { x: 22368, y: 480 })),
            Some((424, sim::Pos { x: 22368, y: 4512 })),
            Some((425, sim::Pos { x: 24480, y: 2976 })),
            Some((426, sim::Pos { x: 20256, y: 3360 })),
            Some((437, sim::Pos { x: 23328, y: 480 })),
            Some((437, sim::Pos { x: 24480, y: 1056 })),
            Some((437, sim::Pos { x: 23328, y: 4896 })),
            Some((437, sim::Pos { x: 20448, y: 4320 })),
            Some((438, sim::Pos { x: 24864, y: 3936 })),
            Some((525, sim::Pos { x: 21600, y: 2208 })),
            Some((531, sim::Pos { x: 23712, y: 7008 })),
            Some((531, sim::Pos { x: 19680, y: 6432 })),
            Some((531, sim::Pos { x: 17952, y: 4704 })),
            Some((531, sim::Pos { x: 26400, y: 5664 })),
            Some((447, sim::Pos { x: 19296, y: 3744 })),
            Some((520, sim::Pos { x: 19680, y: 1248 })),
            Some((525, sim::Pos { x: 20640, y: 2400 })),
            Some((531, sim::Pos { x: 18720, y: 6432 })),
            Some((531, sim::Pos { x: 17760, y: 5664 })),
            Some((531, sim::Pos { x: 26400, y: 6624 })),
            Some((531, sim::Pos { x: 17760, y: 6624 })),
            Some((534, sim::Pos { x: 22368, y: 7008 })),
            Some((414, sim::Pos { x: 24672, y: 7008 })),
            Some((417, sim::Pos { x: 25440, y: 1056 })),
            Some((417, sim::Pos { x: 18912, y: 2400 })),
            Some((417, sim::Pos { x: 22752, y: 5856 })),
            Some((418, sim::Pos { x: 21408, y: 4512 })),
            Some((418, sim::Pos { x: 20640, y: 5472 })),
            Some((418, sim::Pos { x: 24288, y: 5472 })),
            Some((418, sim::Pos { x: 25824, y: 3552 })),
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
                    scout_to: sim::Pos { x: 24312, y: 61080 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 22176, y: 61344 },
                },
                square: [
                    sim::Pos { x: 24312, y: 58680 },
                    sim::Pos { x: 21912, y: 58680 },
                    sim::Pos { x: 21912, y: 61080 },
                    sim::Pos { x: 24312, y: 61080 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((415, sim::Pos { x: 17568, y: 58848 })),
            Some((416, sim::Pos { x: 17760, y: 57888 })),
            Some((417, sim::Pos { x: 22752, y: 62304 })),
            Some((418, sim::Pos { x: 20832, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60384 })),
            Some((420, sim::Pos { x: 20256, y: 62880 })),
            Some((421, sim::Pos { x: 23520, y: 59616 })),
            Some((423, sim::Pos { x: 23136, y: 61344 })),
            Some((423, sim::Pos { x: 23328, y: 63264 })),
            Some((424, sim::Pos { x: 20256, y: 63840 })),
            Some((425, sim::Pos { x: 23712, y: 62304 })),
            Some((426, sim::Pos { x: 22560, y: 60384 })),
            Some((434, sim::Pos { x: 21408, y: 65760 })),
            Some((437, sim::Pos { x: 19680, y: 61920 })),
            Some((437, sim::Pos { x: 19872, y: 60960 })),
            Some((437, sim::Pos { x: 19296, y: 62880 })),
            Some((438, sim::Pos { x: 24096, y: 61344 })),
            Some((525, sim::Pos { x: 21984, y: 64224 })),
            Some((526, sim::Pos { x: 19296, y: 63840 })),
            Some((527, sim::Pos { x: 20448, y: 64800 })),
            Some((528, sim::Pos { x: 18720, y: 61920 })),
            Some((526, sim::Pos { x: 24672, y: 62304 })),
            Some((447, sim::Pos { x: 18912, y: 60960 })),
            Some((520, sim::Pos { x: 24288, y: 63264 })),
            Some((525, sim::Pos { x: 21600, y: 59424 })),
            Some((531, sim::Pos { x: 25056, y: 61152 })),
            Some((531, sim::Pos { x: 18144, y: 63456 })),
            Some((531, sim::Pos { x: 17760, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60192 })),
            Some((417, sim::Pos { x: 22368, y: 65376 })),
            Some((417, sim::Pos { x: 19488, y: 64800 })),
            Some((418, sim::Pos { x: 22560, y: 59424 })),
            Some((418, sim::Pos { x: 18912, y: 60000 })),
            Some((418, sim::Pos { x: 17952, y: 60960 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 17952, y: 60000 })),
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
                    scout_to: sim::Pos { x: 60216, y: 24984 },
                    capital: 2000,
                    builder: 11,
                    farm_at: sim::Pos { x: 59808, y: 25440 },
                },
                square: [
                    sim::Pos { x: 60216, y: 27384 },
                    sim::Pos { x: 62616, y: 27384 },
                    sim::Pos { x: 62616, y: 24984 },
                    sim::Pos { x: 60216, y: 24984 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 57696, y: 28896 })),
            Some((415, sim::Pos { x: 63264, y: 29472 })),
            Some((416, sim::Pos { x: 65376, y: 24096 })),
            Some((417, sim::Pos { x: 61344, y: 24480 })),
            Some((418, sim::Pos { x: 64416, y: 22944 })),
            Some((419, sim::Pos { x: 59424, y: 23712 })),
            Some((420, sim::Pos { x: 60768, y: 26592 })),
            Some((423, sim::Pos { x: 59616, y: 26400 })),
            Some((423, sim::Pos { x: 61728, y: 26976 })),
            Some((423, sim::Pos { x: 62304, y: 24288 })),
            Some((424, sim::Pos { x: 58848, y: 25440 })),
            Some((425, sim::Pos { x: 61344, y: 23520 })),
            Some((426, sim::Pos { x: 60768, y: 27552 })),
            Some((437, sim::Pos { x: 62880, y: 25248 })),
            Some((437, sim::Pos { x: 59808, y: 27360 })),
            Some((437, sim::Pos { x: 58656, y: 26400 })),
            Some((437, sim::Pos { x: 63072, y: 26208 })),
            Some((438, sim::Pos { x: 58464, y: 24480 })),
            Some((525, sim::Pos { x: 60384, y: 22944 })),
            Some((526, sim::Pos { x: 62304, y: 23328 })),
            Some((527, sim::Pos { x: 61728, y: 27936 })),
            Some((528, sim::Pos { x: 58848, y: 27360 })),
            Some((526, sim::Pos { x: 63264, y: 24288 })),
            Some((447, sim::Pos { x: 57888, y: 25440 })),
            Some((520, sim::Pos { x: 62688, y: 27168 })),
            Some((525, sim::Pos { x: 61344, y: 22560 })),
            Some((526, sim::Pos { x: 60768, y: 28512 })),
            Some((527, sim::Pos { x: 58464, y: 23520 })),
            Some((531, sim::Pos { x: 62112, y: 30048 })),
            Some((532, sim::Pos { x: 59808, y: 28320 })),
            Some((532, sim::Pos { x: 63840, y: 25248 })),
            Some((534, sim::Pos { x: 63264, y: 23328 })),
            Some((534, sim::Pos { x: 57696, y: 26784 })),
            Some((534, sim::Pos { x: 58848, y: 28320 })),
            Some((534, sim::Pos { x: 61728, y: 28896 })),
            Some((414, sim::Pos { x: 65376, y: 27360 })),
            Some((414, sim::Pos { x: 65376, y: 23136 })),
            Some((417, sim::Pos { x: 62688, y: 28128 })),
            Some((418, sim::Pos { x: 64416, y: 28704 })),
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
                    scout_to: sim::Pos { x: 57912, y: 47256 },
                    capital: 2000,
                    builder: 13,
                    farm_at: sim::Pos { x: 59808, y: 46752 },
                },
                square: [
                    sim::Pos { x: 57912, y: 44856 },
                    sim::Pos { x: 60312, y: 44856 },
                    sim::Pos { x: 60312, y: 47256 },
                    sim::Pos { x: 57912, y: 47256 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 55968, y: 44448 })),
            Some((415, sim::Pos { x: 62496, y: 50976 })),
            Some((416, sim::Pos { x: 61728, y: 43680 })),
            Some((417, sim::Pos { x: 58272, y: 48288 })),
            Some((418, sim::Pos { x: 58272, y: 46944 })),
            Some((419, sim::Pos { x: 55392, y: 47328 })),
            Some((420, sim::Pos { x: 59232, y: 48864 })),
            Some((423, sim::Pos { x: 60768, y: 47136 })),
            Some((423, sim::Pos { x: 58272, y: 49248 })),
            Some((423, sim::Pos { x: 57312, y: 47712 })),
            Some((424, sim::Pos { x: 59808, y: 45792 })),
            Some((425, sim::Pos { x: 59232, y: 49824 })),
            Some((426, sim::Pos { x: 58848, y: 45600 })),
            Some((437, sim::Pos { x: 61344, y: 48096 })),
            Some((437, sim::Pos { x: 57312, y: 48672 })),
            Some((437, sim::Pos { x: 60768, y: 46176 })),
            Some((437, sim::Pos { x: 60192, y: 49824 })),
            Some((438, sim::Pos { x: 61728, y: 47136 })),
            Some((525, sim::Pos { x: 61152, y: 49440 })),
            Some((526, sim::Pos { x: 56352, y: 47712 })),
            Some((527, sim::Pos { x: 60768, y: 45216 })),
            Some((528, sim::Pos { x: 59808, y: 44832 })),
            Some((529, sim::Pos { x: 59232, y: 50784 })),
            Some((527, sim::Pos { x: 61728, y: 46176 })),
            Some((520, sim::Pos { x: 57312, y: 49632 })),
            Some((525, sim::Pos { x: 56736, y: 46752 })),
            Some((527, sim::Pos { x: 56352, y: 48672 })),
            Some((527, sim::Pos { x: 58848, y: 44640 })),
            Some((531, sim::Pos { x: 57888, y: 43104 })),
            Some((531, sim::Pos { x: 60576, y: 43104 })),
            Some((531, sim::Pos { x: 60576, y: 52320 })),
            Some((531, sim::Pos { x: 56928, y: 43488 })),
            Some((534, sim::Pos { x: 60192, y: 50784 })),
            Some((534, sim::Pos { x: 62688, y: 47328 })),
            Some((534, sim::Pos { x: 61728, y: 45216 })),
            Some((414, sim::Pos { x: 55008, y: 45408 })),
            Some((414, sim::Pos { x: 61536, y: 51936 })),
            Some((414, sim::Pos { x: 55008, y: 50592 })),
            Some((414, sim::Pos { x: 55776, y: 51552 })),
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
                    scout_to: sim::Pos { x: 20472, y: 59544 },
                    capital: 2000,
                    builder: 12,
                    farm_at: sim::Pos { x: 16032, y: 59616 },
                },
                square: [
                    sim::Pos { x: 20472, y: 57144 },
                    sim::Pos { x: 18072, y: 57144 },
                    sim::Pos { x: 18072, y: 59544 },
                    sim::Pos { x: 20472, y: 59544 },
                ],
            },
            crew: &[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 20256, y: 55968 })),
            Some((415, sim::Pos { x: 13728, y: 62496 })),
            Some((416, sim::Pos { x: 20256, y: 62496 })),
            Some((417, sim::Pos { x: 16992, y: 60384 })),
            Some((418, sim::Pos { x: 17952, y: 59232 })),
            Some((419, sim::Pos { x: 20832, y: 58848 })),
            Some((420, sim::Pos { x: 18144, y: 60192 })),
            Some((423, sim::Pos { x: 16032, y: 60576 })),
            Some((423, sim::Pos { x: 15648, y: 57888 })),
            Some((423, sim::Pos { x: 15072, y: 59616 })),
            Some((424, sim::Pos { x: 19104, y: 59424 })),
            Some((425, sim::Pos { x: 17952, y: 61152 })),
            Some((426, sim::Pos { x: 15072, y: 60576 })),
            Some((434, sim::Pos { x: 15264, y: 56544 })),
            Some((437, sim::Pos { x: 16608, y: 61536 })),
            Some((437, sim::Pos { x: 18336, y: 57312 })),
            Some((437, sim::Pos { x: 19104, y: 60384 })),
            Some((438, sim::Pos { x: 15648, y: 61536 })),
            Some((525, sim::Pos { x: 18144, y: 58272 })),
            Some((527, sim::Pos { x: 19104, y: 61344 })),
            Some((527, sim::Pos { x: 14112, y: 60384 })),
            Some((531, sim::Pos { x: 21600, y: 60576 })),
            Some((531, sim::Pos { x: 12768, y: 61536 })),
            Some((527, sim::Pos { x: 20064, y: 59808 })),
            Some((520, sim::Pos { x: 16992, y: 56544 })),
            Some((525, sim::Pos { x: 19488, y: 58464 })),
            Some((531, sim::Pos { x: 21216, y: 61536 })),
            Some((531, sim::Pos { x: 14688, y: 63456 })),
            Some((531, sim::Pos { x: 20256, y: 55008 })),
            Some((531, sim::Pos { x: 12768, y: 62496 })),
            Some((531, sim::Pos { x: 21216, y: 62496 })),
            Some((534, sim::Pos { x: 20064, y: 60768 })),
            Some((534, sim::Pos { x: 18912, y: 56352 })),
            Some((534, sim::Pos { x: 14112, y: 61344 })),
            Some((534, sim::Pos { x: 15840, y: 62880 })),
            Some((414, sim::Pos { x: 20064, y: 63456 })),
            Some((417, sim::Pos { x: 14304, y: 58080 })),
            Some((417, sim::Pos { x: 19296, y: 57312 })),
            Some((417, sim::Pos { x: 17952, y: 56352 })),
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
            crew: &[1, 2, 4, 5],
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
            Some((423, sim::Pos { x: 59808, y: 28320 })),
            Some((424, sim::Pos { x: 61728, y: 28320 })),
            Some((425, sim::Pos { x: 60768, y: 25056 })),
            Some((437, sim::Pos { x: 61920, y: 26784 })),
            Some((424, sim::Pos { x: 60768, y: 29088 })),
            Some((425, sim::Pos { x: 59808, y: 25056 })),
            Some((426, sim::Pos { x: 61728, y: 24864 })),
            Some((437, sim::Pos { x: 58848, y: 27936 })),
            Some((437, sim::Pos { x: 58848, y: 25824 })),
            Some((437, sim::Pos { x: 62688, y: 25824 })),
            Some((437, sim::Pos { x: 62688, y: 28128 })),
            Some((438, sim::Pos { x: 59808, y: 29280 })),
            Some((524, sim::Pos { x: 58272, y: 26976 })),
            Some((526, sim::Pos { x: 58848, y: 28896 })),
            Some((527, sim::Pos { x: 58848, y: 24864 })),
            Some((528, sim::Pos { x: 60768, y: 24096 })),
            Some((529, sim::Pos { x: 63840, y: 26976 })),
            Some((530, sim::Pos { x: 60768, y: 30048 })),
            Some((531, sim::Pos { x: 56160, y: 25632 })),
            Some((532, sim::Pos { x: 62688, y: 24864 })),
            Some((531, sim::Pos { x: 56544, y: 24672 })),
            Some((527, sim::Pos { x: 59808, y: 24096 })),
            Some((531, sim::Pos { x: 56544, y: 23712 })),
            Some((531, sim::Pos { x: 57120, y: 22752 })),
            Some((531, sim::Pos { x: 56160, y: 22752 })),
            Some((532, sim::Pos { x: 63648, y: 26016 })),
            Some((532, sim::Pos { x: 57888, y: 27936 })),
            Some((533, sim::Pos { x: 63648, y: 27936 })),
            Some((534, sim::Pos { x: 61728, y: 23904 })),
            Some((414, sim::Pos { x: 62112, y: 31584 })),
            Some((414, sim::Pos { x: 58464, y: 31200 })),
            Some((414, sim::Pos { x: 65376, y: 22368 })),
            Some((417, sim::Pos { x: 59808, y: 30240 })),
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
                    scout_to: sim::Pos { x: 10488, y: 48792 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 6048, y: 50016 },
                },
                square: [
                    sim::Pos { x: 10488, y: 46392 },
                    sim::Pos { x: 8088, y: 46392 },
                    sim::Pos { x: 8088, y: 48792 },
                    sim::Pos { x: 10488, y: 48792 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 10272, y: 46752 })),
            Some((415, sim::Pos { x: 10272, y: 53280 })),
            Some((416, sim::Pos { x: 11616, y: 48672 })),
            Some((417, sim::Pos { x: 6816, y: 49056 })),
            Some((418, sim::Pos { x: 5856, y: 49056 })),
            Some((419, sim::Pos { x: 6048, y: 50976 })),
            Some((420, sim::Pos { x: 8160, y: 50016 })),
            Some((421, sim::Pos { x: 10464, y: 48864 })),
            Some((423, sim::Pos { x: 8352, y: 49056 })),
            Some((423, sim::Pos { x: 5088, y: 50016 })),
            Some((424, sim::Pos { x: 6432, y: 48096 })),
            Some((425, sim::Pos { x: 9120, y: 50016 })),
            Some((426, sim::Pos { x: 5088, y: 50976 })),
            Some((434, sim::Pos { x: 3744, y: 53472 })),
            Some((437, sim::Pos { x: 4896, y: 48864 })),
            Some((437, sim::Pos { x: 8160, y: 52128 })),
            Some((437, sim::Pos { x: 9312, y: 49056 })),
            Some((438, sim::Pos { x: 5472, y: 47904 })),
            Some((525, sim::Pos { x: 8352, y: 50976 })),
            Some((526, sim::Pos { x: 7008, y: 47136 })),
            Some((527, sim::Pos { x: 9120, y: 48096 })),
            Some((531, sim::Pos { x: 5856, y: 46560 })),
            Some((531, sim::Pos { x: 9312, y: 47136 })),
            Some((531, sim::Pos { x: 10272, y: 47712 })),
            Some((531, sim::Pos { x: 4896, y: 46560 })),
            Some((525, sim::Pos { x: 5664, y: 51936 })),
            Some((527, sim::Pos { x: 9696, y: 50976 })),
            Some((527, sim::Pos { x: 4128, y: 50592 })),
            Some((531, sim::Pos { x: 11616, y: 50016 })),
            Some((531, sim::Pos { x: 11232, y: 47712 })),
            Some((531, sim::Pos { x: 11232, y: 53280 })),
            Some((531, sim::Pos { x: 11040, y: 54240 })),
            Some((532, sim::Pos { x: 7968, y: 47136 })),
            Some((414, sim::Pos { x: 3168, y: 50016 })),
            Some((414, sim::Pos { x: 9312, y: 53280 })),
            Some((414, sim::Pos { x: 5856, y: 45600 })),
            Some((414, sim::Pos { x: 11616, y: 50976 })),
            Some((414, sim::Pos { x: 11616, y: 51936 })),
            Some((414, sim::Pos { x: 10080, y: 45792 })),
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

/// **The wars of the thirty-ninth**, row for row with [`THIRTY_NINTH_ROWS`]:
/// the packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const THIRTY_NINTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((829, 0x425e60a2d6ab6bc7)), // row 2024
    Some((790, 0x987220cc630f2b91)), // row 2025
    Some((784, 0x6ab4476f2e6fef4f)), // row 2026
    Some((837, 0x25eea0b1007d12c4)), // row 2027
    Some((699, 0xaf509867ee809c33)), // row 2028
    Some((837, 0x1d14017afff69bef)), // row 2029
    Some((519, 0xace79969f9c1380e)), // row 2030
    Some((461, 0xa8fb66cea1bc65f9)), // row 2031
];

/// **The thirty-ninth's pins**, row for row with [`THIRTY_NINTH_ROWS`]:
/// as found by the pass of 2026-12-23, none of the eight whole. The `//
/// runNNNN: row R` line over each entry is what `pin_found.py` and `repin_held.py` key
/// on.
pub(crate) const THIRTY_NINTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2890: row 2024
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                9440, 11532, 24001, 11650, 11070, 11553, 9440, 11521, 11613, 24001, 12310, 11524,
            ],
            first: &[
                ("units", (9068, Some(501361758), 1746349237)),
                ("builds", (11532, Some(3031684322), 2078266094)),
                ("ammo", (11521, Some(3301295737), 2244332023)),
                ("deaths", (9743, Some(896096786), 978016791)),
                ("groups", (11553, Some(292420556), 300155875)),
                ("guys", (9068, Some(1552018974), 2158554741)),
                ("leaders", (11521, Some(4031297373), 3453991770)),
                ("cities", (11613, Some(2537860200), 2115480675)),
                ("goods", (12255, Some(2889708621), 2647487553)),
                ("world", (11524, Some(66701228), 2850539343)),
            ],
            over: None,
        },
        // Row 2024, item 5568: 9068 -> 11521, the Arab MLRS bears from its turret (docs/RECGAME.md §222).
        // Item 5570: the first partings stand; ammo agrees on 11,799 states, from 11,650 (docs/RECGAME.md §224).
        // Item 5571: 11521 -> 15161, a computer's peace brings goods (seat 3 to slot 0, 800 Wealth; docs/RECGAME.md §225).
        // Item 5583: ammo past its parting 16363 -> 16361, a person's guard lays out the old guards too (docs/RECGAME.md §231).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                16160, 16187, 24001, 16361, 16203, 16223, 16181, 16184, 16212, 24001, 17159, 16181,
            ],
            first: &[
                ("units", (15161, Some(2629379491), 1767843243)),
                ("builds", (16187, Some(3183773005), 1743029070)),
                ("ammo", (16181, Some(3512204240), 1835726187)),
                ("deaths", (16203, Some(1019838611), 1029079189)),
                ("groups", (16202, Some(1160195171), 2698390626)),
                ("guys", (16181, Some(547805286), 3952269528)),
                ("leaders", (16183, Some(1441708291), 4264868953)),
                ("cities", (16212, Some(1291040734), 2133178344)),
                ("goods", (17159, Some(199128660), 103970385)),
                ("world", (16181, Some(3514586501), 2625328375)),
            ],
            over: None,
        }),
    }),
    // run2891: row 2025
    Some(super::held_out::FirstScore {
        last: Some(10893),
        found: super::held_out::Score {
            states: 10894,
            agreed: [
                7828, 7981, 10894, 7963, 7968, 7991, 7851, 7977, 8032, 10894, 9359, 7967,
            ],
            first: &[
                ("units", (7828, Some(3859194532), 2328994471)),
                ("builds", (7978, Some(281868394), 1416951907)),
                ("ammo", (7961, Some(240818783), 3748636444)),
                ("deaths", (7968, Some(4012818490), 3947282488)),
                ("groups", (7991, Some(2921558520), 4042224120)),
                ("guys", (7851, Some(1898753392), 1233759542)),
                ("leaders", (7965, Some(103976565), 1153666675)),
                ("cities", (8028, Some(4269844107), 1763812899)),
                ("goods", (9359, Some(2083417024), 3022220064)),
                ("world", (7967, Some(267425710), 278435758)),
            ],
            over: None,
        },
        // Row 2025, items 5568 and 5570: 7828 stands; guys 7851 -> 7961 and goods 9359 -> 9407, off piece 4234's
        // turret node and walk rows (docs/RECGAME.md §224).
        // Item 5572: 7828 -> 9181, a land blow on a marked helicopter doubled (docs/RECGAME.md §226).
        moved: Some(super::held_out::Score {
            states: 10894,
            agreed: [
                9181, 9212, 10894, 9186, 9190, 9201, 9182, 9200, 9260, 10894, 9867, 9183,
            ],
            first: &[
                ("units", (9181, Some(3122598186), 1105734470)),
                ("builds", (9210, Some(3696947189), 3663327223)),
                ("ammo", (9186, Some(2431333258), 60636361)),
                ("deaths", (9190, Some(1607705438), 1621926751)),
                ("groups", (9201, Some(10328256), 2176936878)),
                ("guys", (9182, Some(181792435), 55897856)),
                ("leaders", (9184, Some(3817188267), 519679019)),
                ("cities", (9260, Some(233154512), 1558358054)),
                ("goods", (9462, Some(112356138), 3022220064)),
                ("world", (9183, Some(2166069027), 3401029664)),
            ],
            over: None,
        }),
    }),
    // run2892: row 2026
    Some(super::held_out::FirstScore {
        last: Some(10380),
        found: super::held_out::Score {
            states: 10381,
            agreed: [
                3765, 3836, 10381, 3822, 3796, 3784, 3765, 3784, 3975, 6992, 4064, 3796,
            ],
            first: &[
                ("units", (3765, Some(1052359847), 1320598897)),
                ("builds", (3836, Some(3738133023), 463036456)),
                ("ammo", (3773, Some(3513286704), 1017741100)),
                ("deaths", (3796, Some(1204964334), 2454673601)),
                ("groups", (3784, Some(1154681672), 2124352403)),
                ("guys", (3765, Some(4157470962), 2304768444)),
                ("leaders", (3784, Some(1915401675), 3923162786)),
                ("cities", (3965, Some(2574813855), 2693302944)),
                ("items", (4260, Some(503065575), 554970091)),
                ("goods", (4064, Some(4163109938), 7537718)),
                ("world", (3796, Some(2279387395), 2433659073)),
            ],
            over: None,
        },
        // Row 2026, item 5568: 3765 -> 3773, the age-2 Armed Caravan bears from its turret (docs/RECGAME.md §222).
        // Item 5570: 3773 -> 9561, piece 4234's walk rounds leave its turret (docs/RECGAME.md §224).
        // Item 5583: 9561 -> whole, a person's guard lays out the leader's old guards too (docs/RECGAME.md §231).
        moved: Some(super::held_out::Score {
            states: 10381,
            agreed: [10381; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2893: row 2027
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                6286, 6648, 24001, 6504, 6649, 6394, 6530, 5937, 6687, 19807, 6889, 6642,
            ],
            first: &[
                ("units", (5908, Some(1620514098), 3243185409)),
                ("builds", (6643, Some(1328966694), 991652903)),
                ("ammo", (5916, Some(2622592388), 421369702)),
                ("deaths", (6649, Some(1580517466), 2518141216)),
                ("groups", (5937, Some(2719834719), 279470629)),
                ("guys", (5908, Some(1885280856), 1106713127)),
                ("leaders", (5937, Some(1562566615), 4222869541)),
                ("cities", (6651, Some(1392222924), 1600627408)),
                ("items", (7414, Some(3051951512), 3043300758)),
                ("goods", (6889, Some(510385999), 533454673)),
                ("world", (6642, Some(4042194480), 4064214576)),
            ],
            over: None,
        },
        // Row 2027, item 5568: 5908 -> 5916, the age-2 Armed Caravan bears from its turret (docs/RECGAME.md §222).
        // Item 5570: 5916 -> 7299, piece 4234's walk rounds leave its turret (docs/RECGAME.md §224).
        // Item 5584: 7299 -> 7555, a trade sent to an unfinished building is refused (docs/RECGAME.md §232).
        // Item 5583: ammo past its parting 7662 -> 7693, a person's guard lays out the old guards too (docs/RECGAME.md §231).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                7555, 7570, 24001, 7693, 7562, 7574, 7555, 7568, 7581, 20964, 7704, 7566,
            ],
            first: &[
                ("units", (7555, Some(1976729081), 3808263349)),
                ("builds", (7561, Some(4107104327), 1813344328)),
                ("ammo", (7561, Some(2399508706), 4254570540)),
                ("deaths", (7562, Some(166984177), 333576690)),
                ("groups", (7574, Some(2005371363), 4255877574)),
                ("guys", (7555, Some(2586472701), 443248845)),
                ("leaders", (7568, Some(2149817336), 7838714)),
                ("cities", (7581, Some(1500947587), 1750246534)),
                ("items", (7958, Some(162795742), 3135575510)),
                ("goods", (7704, Some(1693246231), 1580786453)),
                ("world", (7566, Some(1614380269), 1562868973)),
            ],
            over: None,
        }),
    }),
    // run2894: row 2028
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                10180, 10849, 24001, 10964, 10673, 10920, 10671, 5842, 10945, 12212, 11428, 10848,
            ],
            first: &[
                ("units", (5254, Some(928267069), 3188997389)),
                ("builds", (10848, Some(1322461342), 1605970077)),
                ("ammo", (5292, Some(1032396656), 4155186686)),
                ("deaths", (5320, Some(3554613822), 839457249)),
                ("groups", (10878, Some(2931768827), 1749562080)),
                ("guys", (5254, Some(2751681409), 2251969873)),
                ("leaders", (5303, Some(2616259089), 1472983571)),
                ("cities", (10871, Some(2329983701), 3390814977)),
                ("items", (11244, Some(2818706503), 2887912535)),
                ("goods", (11139, Some(2744645619), 2735994865)),
                ("world", (10848, Some(3109938931), 2529617093)),
            ],
            over: None,
        },
        // Row 2028, item 5568: 5254 -> 5292, the age-2 Armed Caravan bears from its turret (docs/RECGAME.md §222).
        // Item 5570: 5292 -> 5438, piece 4234's walk rounds leave its turret (docs/RECGAME.md §224).
        // Item 5582: 5438 -> 5848, an age copies its aircraft's `z` into `last_z` (docs/RECGAME.md §230).
        // Item 5583: ammo, items and goods past its parting, a person's guard lays out the old guards too (docs/RECGAME.md §231).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                11545, 11566, 24001, 11702, 11569, 11570, 11545, 5848, 11591, 14910, 13752, 11555,
            ],
            first: &[
                ("units", (11545, Some(69822330), 314664805)),
                ("builds", (11566, Some(3973831196), 1472715760)),
                ("ammo", (11546, Some(3542744240), 4131519178)),
                ("deaths", (11569, Some(2087822157), 1762039146)),
                ("groups", (11570, Some(4142517214), 2101398908)),
                ("guys", (11545, Some(2218464657), 3889304644)),
                ("leaders", (5848, Some(559716490), 4090075323)),
                ("cities", (11591, Some(2954017040), 3404445866)),
                ("items", (12287, Some(3521579147), 3613853867)),
                ("goods", (11982, Some(3304060965), 3332896807)),
                ("world", (11555, Some(3205469607), 2789840102)),
            ],
            over: None,
        }),
    }),
    // run2895: row 2029
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                8922, 12626, 24001, 12499, 12035, 12586, 8922, 11145, 12653, 24001, 13870, 12618,
            ],
            first: &[
                ("units", (6847, Some(1064250914), 4089130476)),
                ("builds", (12626, Some(1976971217), 2080190301)),
                ("ammo", (6919, Some(449083610), 1928752354)),
                ("deaths", (6932, Some(3550365413), 3859367792)),
                ("groups", (12586, Some(532801636), 2520180926)),
                ("guys", (6847, Some(2666846679), 3691436449)),
                ("leaders", (6922, Some(348645530), 3211389087)),
                ("cities", (12651, Some(233025631), 3870994520)),
                ("goods", (13430, Some(671652883), 1011915799)),
                ("world", (12618, Some(3763051243), 160275221)),
            ],
            over: None,
        },
        // Row 2029, item 5568: 6847 -> 6919, the age-2 Armed Caravan bears from its turret (docs/RECGAME.md §222).
        // Item 5570: 6919 -> 8981, piece 4234's walk rounds leave its turret (docs/RECGAME.md §224).
        // Item 5582: 8981 -> 11150, an age climbs its helicopters once more (docs/RECGAME.md §230).
        // Item 5583: units past its parting on leaders 17961 -> 22348, a person's guard lays out the old guards too (docs/RECGAME.md §231).
        // Item 5588: 11150 -> 12916, a dead dock stays on its region's count (docs/RECGAME.md §235).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [
                22348, 22406, 24001, 22384, 22464, 22434, 22348, 12916, 22432, 24001, 23509, 22351,
            ],
            first: &[
                ("units", (22348, Some(3581210439), 3580882714)),
                ("builds", (22403, Some(2620860936), 2488543735)),
                ("ammo", (22351, Some(1169231967), 850465220)),
                ("deaths", (22464, Some(744998323), 803456436)),
                ("groups", (22434, Some(4084262850), 2705319915)),
                ("guys", (22348, Some(3692149464), 1825618812)),
                ("leaders", (12916, Some(2501136152), 1581272905)),
                ("cities", (22432, Some(1486998136), 1464847024)),
                ("goods", (23482, Some(2099814947), 857317859)),
                ("world", (22351, Some(3711035137), 3213353507)),
            ],
            over: None,
        }),
    }),
    // run2896: row 2030
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                10659, 10702, 24001, 11325, 10698, 10681, 10659, 10657, 10886, 10898, 11404, 10678,
            ],
            first: &[
                ("units", (10659, Some(3230642525), 3207901571)),
                ("builds", (10697, Some(1422808373), 2129613624)),
                ("ammo", (10658, Some(1061694701), 31665255)),
                ("deaths", (10698, Some(2229302131), 99837292)),
                ("groups", (10681, Some(1626165421), 4151857326)),
                ("guys", (10659, Some(3221270637), 777367699)),
                ("leaders", (10657, Some(1651739805), 2522845543)),
                ("cities", (10863, Some(1090354015), 1406172049)),
                ("items", (10898, Some(1210924013), 1303198717)),
                ("goods", (11167, Some(2962079034), 2226764944)),
                ("world", (10678, Some(2904817241), 1679359913)),
            ],
            over: None,
        },
        // Row 2030, item 5571: 10657 -> 19881, a computer's peace brings goods (seat 1 to 4, 300 Food; seat 6 to 3,
        // 100 Wealth and 100 Metal; docs/RECGAME.md §225).
        // Item 5584: 19881 -> whole, a second route on one pair of cities is refused (docs/RECGAME.md §232).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2897: row 2031
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                3215, 3102, 24001, 23866, 21180, 3102, 3215, 3102, 3302, 18784, 3412, 3215,
            ],
            first: &[
                ("units", (3215, Some(1322179455), 1734318278)),
                ("builds", (3102, Some(3684810096), 73513638)),
                ("ammo", (22729, Some(803016157), 1)),
                ("deaths", (10803, Some(2736524666), 3032288833)),
                ("groups", (3102, Some(2187856563), 861997900)),
                ("guys", (3215, Some(1039534192), 3821598850)),
                ("leaders", (3102, Some(2389953290), 3059010353)),
                ("cities", (3302, Some(207707966), 70213435)),
                ("items", (3362, Some(2282157554), 3709204082)),
                ("goods", (3412, Some(1689626365), 1680975611)),
                ("world", (3215, Some(3157318022), 431476933)),
            ],
            over: None,
        },
        // Row 2031, item 5573: 3102 -> whole, the newest of a line is past an upgrade the leader cannot have
        // (docs/RECGAME.md §227).
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The thirty-ninth's line**: the games whole of those taken, and the games
/// taken, from [`THIRTY_NINTH_SCORES`] alone (DECISIONS 184 §4).
pub(crate) const THIRTY_NINTH_LINE: (usize, usize) = super::held_out::line_of(&THIRTY_NINTH_SCORES);

/// **The thirty-ninth battery**, a `Battery` from its declaration. Row `k` is
/// `run2890 + k`, taken by the pass of 2026-12-23.
pub(crate) const THIRTY_NINTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_NINTH_LABEL,
    item: 5531,
    run: 2890,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_NINTH,
    scores: &THIRTY_NINTH_SCORES,
    scores_name: "THIRTY_NINTH_SCORES",
    line: THIRTY_NINTH_LINE,
    frames: THIRTY_NINTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::diff::held_fought::war_digest;
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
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
            teams: THIRTY_NINTH_PAGES[k].teams,
        }
    }

    /// Lobby `k`'s page as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let sets = THIRTY_NINTH_PAGES[k].sets.iter();
        let sets: Vec<_> = sets.map(|&(key, v)| (setting(key), v)).collect();
        page_with(d, 0, &sets, &fours(k))
    }

    /// **The sweep page the lobbies are held against**: `VICTORY` 2's, put back
    /// to the base's 0. The sweep holds none of the lobbies' own values.
    const SWEEP_PLACE: usize = 80;

    /// What lobby `k` moves off [`SWEEP_PLACE`]'s page.
    fn moved(k: usize) -> impl Iterator<Item = (usize, u8)> {
        assert_eq!(VALUE_SWEEP[SWEEP_PLACE], ("VICTORY", 2));
        let sets = THIRTY_NINTH_PAGES[k].sets.iter().chain(&[("VICTORY", 0)]);
        sets.map(|&(key, v)| (setting(key), v))
    }

    /// The sides slot 0 stands on toward slots 1 to 7
    /// ([`THIRTY_NINTH_SIDES`]).
    fn sides(s: &sim::Sim) -> String {
        (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect()
    }

    /// **The thirty-ninth declaration** (item 5531, before any file): each row
    /// is [`ORDER_ROW0`] plus its lobby's place, none of an earlier battery's;
    /// its page is [`SWEEP_PLACE`]'s sweep page with only the named
    /// settings and the teams moved; no two lobbies, and no earlier declared
    /// game, share a line; the teams are dealt as declared; the start is
    /// [`THIRTY_NINTH_EXTENTS`]' square with [`THIRTY_NINTH_SIDES`]; and the
    /// building human is [`THIRTY_NINTH_HUMANS`]'. `RON_HELD_OUT_PRINT=39`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_ninth_rows_are_each_lobby_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..8).map(|k| ORDER_ROW0 + k).collect();
        assert_eq!(rows, THIRTY_NINTH_ROWS.to_vec(), "the rows, in page order");
        let earlier = || {
            let all = crate::diff::held_out::BATTERIES.iter();
            all.filter(|b| b.label != THIRTY_NINTH_LABEL)
                .flat_map(|b| b.table.iter())
        };
        assert!(
            earlier().all(|h| !rows.contains(&h.row)),
            "a lobby's row is an earlier battery's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "39");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        let mut lines: Vec<(String, Vec<String>)> = Vec::new();
        for (k, &row) in THIRTY_NINTH_ROWS.iter().enumerate() {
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
            for &(key, v) in THIRTY_NINTH_PAGES[k].sets.iter().chain(&[("MAP_SIZE", 5)]) {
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
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_NINTH_EXTENTS[k], THIRTY_NINTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            assert_eq!(
                b.sim.leaders.team[..8],
                *THIRTY_NINTH_PAGES[k].teams,
                "row {row}: the teams as dealt"
            );
            assert_eq!(
                (sides(&b.sim).as_str(), b.sim.world.sea_map()),
                THIRTY_NINTH_SIDES[k],
                "row {row}: slot 0's sides and the sea"
            );
            let got = building_rule(&b, THIRTY_NINTH_ROUND_LAST)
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
                continue;
            }
            let want = &HELD_OUT_THIRTY_NINTH[k];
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
                THIRTY_NINTH_HUMANS.get(k),
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_NINTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_NINTH_HUMANS: &[Builds] = &[\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(k: usize) -> Vec<Order> {
        building_orders_with(
            &THIRTY_NINTH_HUMANS[k],
            THIRTY_NINTH_ROUND_LAST,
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
            "item{}-row{:03}-{THIRTY_NINTH_FRAMES}.rcx",
            THIRTY_NINTH.item_of(k),
            THIRTY_NINTH_ROWS[k]
        )
    }

    /// **The thirty-ninth's files are minted**: opt-in by
    /// `RON_THIRTY_NINTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_THIRTY_NINTH_OUT=<dir>`. The
    /// start each draft's header builds must give the row's human; the rule
    /// walks our game on it past our own close, and the file closes on
    /// [`THIRTY_NINTH_FRAMES`]. Never over a file.
    #[test]
    fn the_thirty_ninth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_NINTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_NINTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_NINTH_DRAFTS and RON_THIRTY_NINTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        eight_at_a_time(&rows, |&k| {
            let row = THIRTY_NINTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &THIRTY_NINTH_HUMANS[k];
            assert_eq!(
                building_rule(&start, THIRTY_NINTH_ROUND_LAST).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            assert_eq!(
                (sides(&start.sim).as_str(), start.sim.world.sea_map()),
                THIRTY_NINTH_SIDES[k],
                "row {row}: the draft's sides"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let mut orders = orders_walk(&loaded, &rec, human, THIRTY_NINTH_ROUND_LAST).orders;
            orders.retain(|o| o.0 <= THIRTY_NINTH_FRAMES);
            let war = war_of(k, &orders);
            eprintln!(
                "WAR {k} Some(({}, {:#018x})), // row {row}",
                war.len(),
                war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_NINTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        });
    }

    /// Row `k`'s file; `None` where this machine has none.
    fn file(k: usize) -> Option<RecGame> {
        let (Some(rcx), _) = crate::diff::held_out::tests::paths(&THIRTY_NINTH, k) else {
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

    /// **The thirty-ninth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are [`SWEEP_PLACE`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`THIRTY_NINTH_WARS`] pins it, and the closing one.
    #[test]
    fn the_thirty_ninth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (k, held) in HELD_OUT_THIRTY_NINTH.iter().enumerate() {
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
                THIRTY_NINTH_WARS[k],
                "row {row}: the war the mint walked"
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_NINTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as
    /// [`THIRTY_NINTH_PREDICTED`] says**, by the game-end walk
    /// ([`walk`](crate::diff::game_end::tests::walk)).
    #[test]
    fn the_thirty_ninth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let end = |&k: &usize| {
            crate::diff::game_end::tests::walk(&loaded, &THIRTY_NINTH, k, THIRTY_NINTH_FRAMES)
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
            if got != THIRTY_NINTH_PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    THIRTY_NINTH_ROWS[k], THIRTY_NINTH_PREDICTED[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// **The arms by which an order changed nothing**: every label of
    /// `held_orders::arm` that leaves the state as it was (test B8 of the
    /// pass of 2026-12-23, item 5568). A kind counts as acting on a file
    /// only by a label off this list. With five of them listed, a file whose
    /// every tribute read "a purse too short" still counted the kind.
    const IDLE: [&str; 19] = [
        "no plane ready",
        "nobody ordered",
        "nobody sent",
        "refused",
        "nobody inside",
        "dropped",
        "a purse too short",
        "nothing to clear",
        "no offer to clear",
        "committed before",
        "a commit not withdrawn",
        "refused, code 2, no proposal",
        "not refused",
        "not formed",
        "an order kept",
        "no city",
        "the statuses as they stood",
        "no cast stopped",
        "no arm read",
    ];

    /// **The four kinds whose label is a fall-through part their twins**
    /// (test B9 of the pass of 2026-12-23, item 5568): `recall`'s "the rally
    /// cleared", `trade`'s, `form`'s and `clear_tributes`' labels can each be
    /// read off a state the order did not write, so
    /// [`the_thirty_ninth_s_files_enter_each_kind_by_its_arm`] alone passes a
    /// handler that does nothing. Here each is walked beside a twin that is
    /// not given it, on row 2026's file, and the two must part. Made to fail
    /// with `recall`, `trade` and `form` each doing nothing. **It cannot see
    /// `clear_tributes` built as `clear_all`**: no treaty stands on any of
    /// the eight files when the order lands, so the two leave one state; the
    /// sim's `clearing_tributes_keeps_the_treaty_and_the_attacks` does.
    #[test]
    fn the_thirty_ninth_s_fall_through_kinds_part_their_twins() {
        const KINDS: [&str; 4] = ["recall", "trade", "form", "clear_tributes"];
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(rec) = file(2) else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let mut orders = orders_in(&rec);
        let last = THIRTY_NINTH_PREDICTED[2].0;
        orders.retain(|o| o.0 <= last);
        let got = effects(&inst, &loaded, &rec, &orders, &KINDS, last, true).0;
        for e in &got {
            println!("TWIN {} {} {:?} {:?}", e.kind, e.first, e.parted, e.arms);
        }
        let parted: Vec<_> = got.iter().filter(|e| e.parted.is_some()).collect();
        let parted: Vec<_> = parted.iter().map(|e| e.kind).collect();
        for kind in KINDS {
            assert!(parted.contains(&kind), "{kind} changes nothing: {parted:?}");
        }
    }

    /// **Each kind of each file by the arm it enters in ours**, held to
    /// [`THIRTY_NINTH_ARMS`] up to our close, so that a kind entered by its
    /// wrong arm shows; every one of the 24 acts on three files or more, and
    /// the stream delivers each but [`THIRTY_NINTH_SKIPS`]. **The item's count is here**: the handlers a
    /// scored game enters ([`ENTERED`](crate::diff::handlers::ENTERED)), that
    /// with these files' own, and the original's 83. The first two are one
    /// number since the eight were taken: the original enters all 24 too. The
    /// declaration read 32 for a base that was 50 (`docs/RECGAME.md` §223).
    #[test]
    fn the_thirty_ninth_s_files_enter_each_kind_by_its_arm() {
        use crate::diff::handlers::{ENTERED, NEVER};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..8).collect();
        let arms = |&k: &usize| {
            let rec = file(k)?;
            let last = Some(THIRTY_NINTH_PREDICTED[k].0).filter(|&e| e >= 0);
            let last = last.unwrap_or(THIRTY_NINTH_FRAMES);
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
            let row = THIRTY_NINTH_ROWS[k];
            let mut have: Vec<(&str, &[(&str, usize)])> = Vec::new();
            for kind in kinds() {
                let Some(e) = effects.iter().find(|e| e.kind == kind) else {
                    continue;
                };
                if kind == "siege_attack" {
                    println!("MLRS {k} &{:?}, // row {row}", e.mlrs);
                    if e.mlrs != THIRTY_NINTH_MLRS[k] {
                        wrong.push(format!("row {row}: the MLRS packages are {:?}", e.mlrs));
                    }
                }
                let skips = THIRTY_NINTH_SKIPS[k].iter().find(|s| s.0 == kind);
                if e.skipped != skips.map_or(0, |s| s.1) {
                    wrong.push(format!("row {row}: the stream skips {} {kind}", e.skipped));
                }
                if e.arms.iter().any(|a| !IDLE.contains(&a.0)) {
                    *acts.entry(kind).or_insert(0) += 1;
                }
                have.push((kind, &e.arms));
            }
            println!("ARMS {k} &{have:?}, // row {row}");
            if have != THIRTY_NINTH_ARMS[k] {
                wrong.push(format!("row {row}: its arms are not the pinned"));
            }
        }
        for kind in kinds() {
            let n = acts.get(kind).copied().unwrap_or(0);
            if n < 3 {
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

    /// **The thirty-ninth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last. A take with no pin is
    /// red, unless it is in flight or another tree's. Row 2024: TEAM_STYLE 0, Great Lakes.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2024() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[0]);
    }

    /// Row 2025 (TEAM_STYLE 8, East Indies) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2025() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[1]);
    }

    /// Row 2026 (TEAM_STYLE 11, Himalayas) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2026() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[2]);
    }

    /// Row 2027 (TEAM_STYLE 0, Mediterranean) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2027() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[3]);
    }

    /// Row 2028 (TEAM_STYLE 8, Southwest Mesa) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2028() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[4]);
    }

    /// Row 2029 (TEAM_STYLE 11, British Isles) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2029() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[5]);
    }

    /// Row 2030 (TEAM_STYLE 0, Old World) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2030() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[6]);
    }

    /// Row 2031 (TEAM_STYLE 11, New World) of [`the_thirty_ninth_held_out_games_score_as_pinned_row_2024`]'s eight.
    #[test]
    fn the_thirty_ninth_held_out_games_score_as_pinned_row_2031() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_NINTH, &[7]);
    }

    /// **The thirty-ninth's line, from its pins alone.**
    #[test]
    fn the_thirty_ninth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_NINTH);
    }
}
