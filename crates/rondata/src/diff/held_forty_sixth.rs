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
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
    ("", 0),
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
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
    (-1, 0, 0, -1, -1),
];

/// **Each defeat of [`FORTY_SIXTH_PREDICTED`]'s walks**, as `(slot,
/// defeat_type, defeated_by)`, −1 for no captor. **Ours' word**: no take
/// prints a defeat's captor or type.
#[cfg(test)]
const FORTY_SIXTH_FALLS: [&[(usize, i32, i32)]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// A file's kinds in the rule's order, each with the arms its packages enter
/// in ours up to our close, and the packages by each.
type Arms = &'static [(&'static str, &'static [(&'static str, usize)])];

/// **Each kind by the arm it enters**, row for row with
/// [`FORTY_SIXTH_ROWS`]; a kind the rule never sends there is left out.
pub(crate) const FORTY_SIXTH_ARMS: [Arms; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The frames each row's gate opens on in ours**, to our close, by
/// [`Gate`](super::held_gates::Gate) on the file played back: each `recall` at a
/// taken number with a plane of the dead holder's out; each `move_to` whose
/// `disembark` is 1; each `come_out` at a unit already out; and the typed line's.
/// As declared. No gate reads whether ours has the rule, so a landing that builds
/// one leaves it open.
#[cfg(test)]
const FORTY_SIXTH_GATES: [&[i32]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The frames another term's rule opens on**, by
/// [`Gate`](super::held_gates::Gate)'s `beside`, every watcher shown every file.
#[cfg(test)]
const FORTY_SIXTH_OTHERS: [&[(i32, super::held_gates::Rule)]; 8] = {
    [
        &[], // row 2080
        &[], // row 2081
        &[], // row 2082
        &[], // row 2083
        &[], // row 2084
        &[], // row 2085
        &[], // row 2086
        &[], // row 2087
    ]
};

/// **The `siege_attack`s whose group holds an MLRS**, by frame, row for row
/// (`docs/RECGAME.md` §223.3).
pub(crate) const FORTY_SIXTH_MLRS: [&[i32]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// The packages our stream does not act on, by kind, a row.
#[cfg(test)]
const FORTY_SIXTH_SKIPS: [&[(&str, usize)]; 8] = [&[], &[], &[], &[], &[], &[], &[], &[]];

/// **The forty-sixth's rows, as declared** (item 5726, before any file): each
/// lobby as the client builds it, printed by `RON_HELD_OUT_PRINT=46`.
pub(crate) const HELD_OUT_FORTY_SIXTH: [HeldOut; 8] = [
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
];

/// **The building human each file's start gave**, printed with the table.
pub(crate) const FORTY_SIXTH_HUMANS: &[Builds] = &[];

/// **The wars of the forty-sixth**, row for row with [`FORTY_SIXTH_ROWS`]: the
/// packages the file holds beyond its building human's, every kind of the
/// rule's among them, as `(count, war_digest)`, pinned off the mint's walk and
/// held against each file.
pub(crate) const FORTY_SIXTH_WARS: [Option<(usize, u64)>; 8] =
    [None, None, None, None, None, None, None, None];

/// **The forty-sixth's pins**, row for row with [`FORTY_SIXTH_ROWS`]: none is
/// taken yet. The `// runNNNN: row R` line over each entry is what `pin_found.py`
/// and `repin_held.py` key on.
pub(crate) const FORTY_SIXTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run3055: row 2080
    None, // run3056: row 2081
    None, // run3057: row 2082
    None, // run3058: row 2083
    None, // run3059: row 2084
    None, // run3060: row 2085
    None, // run3061: row 2086
    None, // run3062: row 2087
    None,
];

/// The battery's line, off its pins.
pub(crate) const FORTY_SIXTH_LINE: (usize, usize) = super::held_out::line_of(&FORTY_SIXTH_SCORES);

/// **The forty-sixth battery**, a `Battery` from its declaration. Row `k` is
/// `run3055 + k`, each reserved until the driver takes it (DECISIONS 191 §1).
pub(crate) const FORTY_SIXTH: super::held_out::Battery = super::held_out::Battery {
    label: FORTY_SIXTH_LABEL,
    item: 5726,
    run: 3055,
    runs: &[],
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
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_ninth::tests::IDLE;
    use crate::diff::held_thirty_seventh::tests::{draft, eight_at_a_time, lent_of};
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::{Choices, Event};
    use crate::recgame::{Order, RecGame};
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

    /// **Where `rec`'s header parts from the one row `k`'s page writes**, by
    /// the client's own road (`recgame::from_built` in the page's lobby): the
    /// first byte, and each side's length. Its packages are not asked.
    fn header_parts(d: &Desk, inst: &crate::Install, k: usize, rec: &RecGame) -> Option<String> {
        let c = page(d, k).expect("the page");
        let bare = |rec: &RecGame| {
            let mut rec = rec.clone();
            rec.packages.clear();
            crate::recgame::write(&rec)
        };
        let page = draft(&c, &lent_of(d, inst, &c)).expect("the page's header");
        let (want, got) = (bare(&page), bare(rec));
        let at = want.iter().zip(&got).position(|(a, b)| a != b);
        (want != got).then(|| format!("at {at:x?}, {} bytes for {}", got.len(), want.len()))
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
        let d = desk().expect("the pages");
        let only = std::env::var("RON_FORTY_SIXTH_ROWS").unwrap_or_default();
        let named = |k: &usize| only.is_empty() || only.contains(&FORTY_SIXTH_ROWS[*k].to_string());
        let rows: Vec<usize> = (0..8).filter(named).collect();
        let mint = |&k: &usize| {
            let row = FORTY_SIXTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            crate::rules_section::of_its_lobby(&inst, &loaded, &rec)
                .unwrap_or_else(|why| panic!("row {row}: the draft carries {why}"));
            assert_eq!(
                header_parts(&d, &inst, k, &rec),
                None,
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
    /// declaration's; its header is byte for byte the one its page writes
    /// ([`header_parts`]); its packages the frame-0 order, the building human's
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
        let (inst, d) = (crate::testenv::install(), desk());
        for (k, held) in HELD_OUT_FORTY_SIXTH.iter().enumerate() {
            let row = held.row;
            let Some(rec) = file(k) else { continue };
            if let (Some(inst), Some(d)) = (&inst, &d) {
                assert_eq!(
                    header_parts(d, inst, k, &rec),
                    None,
                    "row {row}: the header its page writes"
                );
            }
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
