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
//! **Declared with its mint** (DECISIONS 197 §4), and taken by the driver.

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
/// [`GATE_ROW0`]. The row names a game's file (`item5709-row<RRRR>-24000.rcx`),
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
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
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
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
];

/// **Each defeat of [`FORTY_FIFTH_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_FIFTH_FALLS: [&[(usize, i32, i32)]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_FIFTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_FIFTH_ARMS: [Arms; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: each shifted click
/// on a patrol of eight points; each `attack` that spares a Spy with an order;
/// the typed line's; each end of a Library's own Disband with another standing;
/// and each press of one in a city taken. As declared. No gate reads whether ours
/// has the rule, so a landing that builds one leaves it open.
#[cfg(test)]
const FORTY_FIFTH_GATES: [&[i32]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The frames another term's rule opens on**, by
/// [`Gate`](super::held_gates::Gate)'s `beside`, every watcher shown every file.
#[cfg(test)]
const FORTY_FIFTH_OTHERS: [&[(i32, super::held_gates::Rule)]; 8] = {
    use super::held_gates::Rule::Ahead;
    [
        &[],               // row 2072
        &[],               // row 2073
        &[],               // row 2074
        &[],               // row 2075
        &[],               // row 2076
        &[],               // row 2077
        &[],               // row 2078
        &[(10750, Ahead)], // row 2079
    ]
};

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_FIFTH_MLRS: [&[i32]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// The packages our stream does not act on, by kind, a row.
#[cfg(test)]
const FORTY_FIFTH_SKIPS: [&[(&str, usize)]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The forty-fifth's rows, as declared** (item 5709, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=45`.
pub(crate) const HELD_OUT_FORTY_FIFTH: [HeldOut; 8] = [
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
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_FIFTH_HUMANS: &[Builds] = &[];

/// **The wars of the forty-fifth**, row for row with [`FORTY_FIFTH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_FIFTH_WARS: [Option<(usize, u64)>; 8] =
    [None, None, None, None, None, None, None, None];

/// **The forty-fifth's pins**, row for row with [`FORTY_FIFTH_ROWS`]: none is
/// taken yet. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_FIFTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run3026: row 2072
    None, // run3027: row 2073
    None, // run3028: row 2074
    None, // run3029: row 2075
    None, // run3030: row 2076
    None, // run3031: row 2077
    None, // run3032: row 2078
    None, // run3033: row 2079
    None,
];

/// The battery's line, off its pins.
pub(crate) const FORTY_FIFTH_LINE: (usize, usize) = super::held_out::line_of(&FORTY_FIFTH_SCORES);

/// **The forty-fifth battery**, a `Battery` from its declaration. Row `k` is
/// `run3026 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
pub(crate) const FORTY_FIFTH: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_FIFTH_LABEL,
    item: 5709,
    run: 3026,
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
    use sim::cities::build::Ident;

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
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture>`, `--set` each of the page's and `MAP_SIZE=5`,
    /// `--seat 20 --seat 21 --seat 12 --seat 10 --seat 14 --seat 7`, `--team
    /// <seat>=<t>` a seat, `--frame 1`), and `RON_FORTY_FIFTH_OUT=<dir>`. The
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
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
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
    /// declaration's; its packages the frame-0 order, the building human's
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
    /// wrong arm shows; every one acts on two files or more, and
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
    /// row.** A long patrol is a round of eight shifted clicks and more, of a group
    /// with no plane or of planes alone; the attack that spares Spies stands at the
    /// queue's head, on a live enemy, and names a Spy and a captain; a line is typed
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
            let mut n = [0; 7];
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
                                let air = planes.contains(&true);
                                assert!(!planes.is_empty(), "row {row}, {f}: nobody");
                                assert!(
                                    planes.iter().all(|&p| p == air),
                                    "row {row}, {f}: planes and soldiers"
                                );
                                n[usize::from(air)] += 1;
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
                            n[2] += 1;
                            assert_eq!(*queued, 0, "row {row}, {f}: not at the head");
                            let who = u8::try_from(*whom).expect("a leader");
                            assert!(s.is_enemy(0, who), "row {row}, {f}: {whom} no enemy");
                            let at = s.building_by_o(who, *ox as i16);
                            assert!(at.is_some(), "row {row}, {f}: no building {whom}/{ox}");
                            assert_eq!(objects.len(), 2, "row {row}, {f}: {objects:?}");
                        }
                        [Command::Chat { text, bits, .. }] if text.starts_with("CHEAT") => {
                            n[3] += 1;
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
                                    n[4] += 1;
                                    let own = c.owner == 0 && c.race == Some(0) && !c.capital;
                                    assert!(own, "row {row}, {f}: no second city of 0's own");
                                }
                                Ident::Farm => {
                                    n[5] += 1;
                                    assert!(s.building_unassimilated(b), "row {row}, {f}: its own");
                                }
                                other => panic!("row {row}, {f}: a Disband of a {other:?}"),
                            }
                        }
                        [Command::CheatAiToggle] => {
                            n[6] += 1;
                            let Term::Taken { off, on } = term else {
                                panic!("row {row}, {f}: the computers toggled");
                            };
                            assert!(f == off || f == on, "row {row}, {f}: a toggle");
                        }
                        _ => {}
                    }
                }
            });
            Some(n)
        };
        for (k, n) in eight_at_a_time(&rows, sent).into_iter().enumerate() {
            let Some(n) = n else { continue };
            println!("SENT {k} {n:?}: foot, air, spared, lines, Libraries, Farms, toggles");
            let own: &[usize] = match FORTY_FIFTH_BESIDE[k] {
                Term::Patrolled { air } => &[[0], [1]][usize::from(air)],
                Term::Spared => &[2],
                Term::Floored { .. } => &[3],
                Term::Shelved => &[4],
                Term::Taken { .. } => &[5, 6],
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
