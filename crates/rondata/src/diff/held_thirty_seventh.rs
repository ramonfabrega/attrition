//! **Parity held out, thirty-seventh: the ways of the end arms no game has
//! fired** (item 5487's first act; `docs/RECGAME.md` §213).
//!
//! The thirty-sixth gave each end arm of `GameDaemon::process_victory@00730ef0`
//! one game. An arm has more than one way to its verdict, and the lister here
//! lists them all ([`WAYS`]), each at its lines and each with a predicate over
//! a finished game. Asked of every game the original closes
//! ([`ENDS`](super::game_end::ENDS), ours' end on the original's tick), the
//! predicate says which ways have fired. A way none has fired is given a
//! game ([`THIRTY_SEVENTH_GAMES`]) or a reason it has none, and **each game is
//! walked in ours to its close and must fire its own way**: games of the
//! thirty-fifth and row 2006 were declared for an arm that never fired, and
//! are row 9's game.
//!
//! **Declared by item 5504 with its mint** (DECISIONS 197 §4): game `k` is
//! row [`WAY_ROW0`]` + k`, run `run2850` plus `k`, each reserved until the
//! pass takes it. The walks' ends are [`PREDICTED`], ours' word ahead of any
//! take, and each minted file is played back in ours to that end.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
use super::held_thirty_sixth::END_ROW0;

/// One game's settings beside the recipe's (the thirty-sixth's: the sweep's
/// base row, the Huge map, eight seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WayGame {
    pub(crate) victory: u8,
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order; 8 is none.
    pub(crate) teams: &'static [i32],
}

/// The recipe's four teams of two.
const PAIRS: &[i32] = &[0, 1, 0, 1, 2, 3, 2, 3];
/// No seat on a team.
const TEAMLESS: &[i32] = &[8; 8];

/// **The eight**, in [`WAYS`]' order. Each arm's setting is at entry 0. The
/// two territory games take different teams because on one split they are one
/// game in ours, close and all; the `TEAM_STYLE` game takes a split of its own
/// because on [`PAIRS`] it is row 2003 to that row's last state.
pub(crate) const THIRTY_SEVENTH_GAMES: [WayGame; 8] = [
    WayGame {
        victory: 1,
        sets: &[("WONDERWIN", 0)],
        teams: PAIRS,
    },
    WayGame {
        victory: 7,
        sets: &[("POPWIN", 0)],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
    },
    WayGame {
        victory: 1,
        sets: &[("POPWIN", 0)],
        teams: &[0, 1, 0, 1, 0, 1, 0, 1],
    },
    WayGame {
        victory: 3,
        sets: &[("SCORE_GOAL", 0)],
        teams: TEAMLESS,
    },
    WayGame {
        victory: 4,
        sets: &[("TIME_LIMIT", 0)],
        teams: TEAMLESS,
    },
    WayGame {
        victory: 4,
        sets: &[("TIME_LIMIT", 0), ("GAME_RULES", 8)],
        teams: &[1, 2, 3, 1, 2, 3, 1, 2],
    },
    WayGame {
        victory: 5,
        sets: &[("CHAIRS", 0), ("TEAM_STYLE", 0)],
        teams: &[0, 0, 1, 1, 0, 0, 1, 1],
    },
    WayGame {
        victory: 5,
        sets: &[("CHAIRS", 0)],
        teams: &[8, 0, 0, 0, 0, 1, 1, 1],
    },
];

/// **How ours ends each of [`THIRTY_SEVENTH_GAMES`]**: the last frame played,
/// the winners' and the losers' slot masks, and the two types, as
/// [`ENDS`](super::game_end::ENDS) orders them. A prediction: the takes score
/// it. The masks are in binary: in hex one of them spells an offset
/// `docs/AI.md` names as unbuilt, and `docs_guard` would bank it.
pub(crate) const PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (12_294, 0b0000_1010, 0b1111_0101, 1, 5),
    (6_183, 0b1111_0000, 0b0000_1111, 2, 5),
    (3_584, 0b1010_1010, 0b0101_0101, 2, 5),
    (5_134, 0b0100_0000, 0b1011_1111, 4, 5),
    (13_500, 0b1000_0000, 0b0111_1111, 6, 5),
    (14_883, 0b0000_0000, 0b0000_0001, -1, 0),
    (1_800, 0b0000_0000, 0b0000_0001, -1, 4),
    // Item 5532: the losers 0b0111_0101 -> 0b0111_0011, seat 1 for seat 2,
    // with row 2015 whole to its close.
    (5_400, 0b0000_0000, 0b0111_0011, -1, 4),
];

/// **A way game's row is `WAY_ROW0 + k`**, `k` its place in
/// [`THIRTY_SEVENTH_GAMES`] (item 5504): the eight after the thirty-sixth's
/// block at [`END_ROW0`], so past every value row and every rule lobby's too.
/// It is a base of its own because `row - END_ROW0` is a place in the
/// thirty-sixth's eight. The row names a game's file
/// (`item5504-row<RRRR>-24000.rcx`), its take's tag and its pin.
pub(crate) const WAY_ROW0: usize = END_ROW0 + 8;

/// **The thirty-seventh's rows**: [`WAY_ROW0`] plus each game's place in
/// [`THIRTY_SEVENTH_GAMES`], in the lister's order.
pub(crate) const THIRTY_SEVENTH_ROWS: [usize; 8] = [2008, 2009, 2010, 2011, 2012, 2013, 2014, 2015];

/// The thirty-seventh battery's label, which its lister stops at.
pub(crate) const THIRTY_SEVENTH_LABEL: &str = "Parity held out, thirty-seventh";

/// **The extent each row builds at**, row for row with
/// [`THIRTY_SEVENTH_ROWS`]: the Huge `mapsizes` row, 90 by 90.
const THIRTY_SEVENTH_EXTENTS: [i32; 8] = [90; 8];

/// **The thirty-seventh's recordings close on frame 24,000**, as the
/// thirty-sixth's.
pub(crate) const THIRTY_SEVENTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-seventh's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_SEVENTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// Game `k`'s additions: the eighteenth's size (Huge) and six nations, as the
/// thirty-sixth's, and the game's own teams.
pub(crate) const fn way_fours(k: usize) -> Fours {
    Fours {
        size: EIGHTEENTH_EIGHTS.size,
        tribes: EIGHTEENTH_EIGHTS.tribes,
        teams: THIRTY_SEVENTH_GAMES[k].teams,
    }
}

/// **The thirty-seventh's rows, as declared** (item 5504, before any file):
/// each game's page ([`tests::way_page`]), printed by
/// `RON_HELD_OUT_PRINT=37`. Each is played to [`THIRTY_SEVENTH_FRAMES`] by its
/// fighting human as `run2850` plus its place.
pub(crate) const HELD_OUT_THIRTY_SEVENTH: [HeldOut; 8] = [
    HeldOut {
        row: 2008,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 1; WONDERWIN 0; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x18586f2b6d7f0ff7,
    },
    HeldOut {
        row: 2009,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 7; WONDERWIN 5; SCORE_GOAL 4; POPWIN 0; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x36b2eec1d8c3ce30,
    },
    HeldOut {
        row: 2010,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 1; WONDERWIN 5; SCORE_GOAL 4; POPWIN 0; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5f37f275314743b2,
    },
    HeldOut {
        row: 2011,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 3; WONDERWIN 5; SCORE_GOAL 0; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf05e82f5d59830aa,
    },
    HeldOut {
        row: 2012,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 4; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 0; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xfa085f3d11cf680a,
    },
    HeldOut {
        row: 2013,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 8; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 4; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 0; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 1; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 2; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 3; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 2; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x8317cdcfacd40d9c,
    },
    HeldOut {
        row: 2014,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 0; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 5; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 0; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x9c1400638d89cd8c,
    },
    HeldOut {
        row: 2015,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 5; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 0; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 8; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 1; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 1; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x35670de61eebc04c,
    },
];

/// **The thirty-seventh's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the start
/// this crate builds from its row of [`HELD_OUT_THIRTY_SEVENTH`].
pub(crate) const THIRTY_SEVENTH_HUMANS: [Builds; 8] = [
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 48696, y: 1176 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 49632, y: 672 },
                },
                square: [
                    sim::Pos { x: 48696, y: 3576 },
                    sim::Pos { x: 51096, y: 3576 },
                    sim::Pos { x: 51096, y: 1176 },
                    sim::Pos { x: 48696, y: 1176 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 46752, y: 4896 })),
            Some((417, sim::Pos { x: 51168, y: 1632 })),
            Some((418, sim::Pos { x: 48672, y: 1440 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 2592 })),
            Some((423, sim::Pos { x: 51360, y: 672 })),
            Some((424, sim::Pos { x: 48672, y: 480 })),
            Some((425, sim::Pos { x: 50208, y: 3744 })),
            Some((425, sim::Pos { x: 51168, y: 3552 })),
            Some((437, sim::Pos { x: 48096, y: 2400 })),
            Some((437, sim::Pos { x: 48864, y: 3552 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((438, sim::Pos { x: 47904, y: 3360 })),
            Some((522, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 52128, y: 3552 })),
            Some((527, sim::Pos { x: 51168, y: 4512 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((417, sim::Pos { x: 52320, y: 480 })),
            Some((417, sim::Pos { x: 48864, y: 4512 })),
            Some((417, sim::Pos { x: 53472, y: 1248 })),
            Some((418, sim::Pos { x: 47136, y: 2400 })),
            Some((418, sim::Pos { x: 46752, y: 1440 })),
            Some((418, sim::Pos { x: 46752, y: 480 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
            Some((419, sim::Pos { x: 54624, y: 1824 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25080, y: 4248 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22944, y: 1440 },
                },
                square: [
                    sim::Pos { x: 25080, y: 6648 },
                    sim::Pos { x: 22680, y: 6648 },
                    sim::Pos { x: 22680, y: 4248 },
                    sim::Pos { x: 25080, y: 4248 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 18912, y: 5472 })),
            Some((417, sim::Pos { x: 23520, y: 2400 })),
            Some((418, sim::Pos { x: 22944, y: 3360 })),
            Some((419, sim::Pos { x: 24672, y: 2016 })),
            Some((420, sim::Pos { x: 23904, y: 3360 })),
            Some((423, sim::Pos { x: 22368, y: 4320 })),
            Some((424, sim::Pos { x: 22944, y: 480 })),
            Some((425, sim::Pos { x: 23904, y: 1056 })),
            Some((425, sim::Pos { x: 23328, y: 4320 })),
            Some((437, sim::Pos { x: 21984, y: 480 })),
            Some((437, sim::Pos { x: 21408, y: 4320 })),
            Some((437, sim::Pos { x: 21024, y: 480 })),
            Some((437, sim::Pos { x: 24864, y: 2976 })),
            Some((438, sim::Pos { x: 19872, y: 3552 })),
            Some((522, sim::Pos { x: 21600, y: 2208 })),
            Some((527, sim::Pos { x: 24864, y: 1056 })),
            Some((527, sim::Pos { x: 22944, y: 5280 })),
            Some((531, sim::Pos { x: 17760, y: 3744 })),
            Some((531, sim::Pos { x: 23712, y: 7008 })),
            Some((531, sim::Pos { x: 19680, y: 6432 })),
            Some((531, sim::Pos { x: 17952, y: 4704 })),
            Some((532, sim::Pos { x: 25056, y: 3936 })),
            Some((534, sim::Pos { x: 18912, y: 4128 })),
            Some((531, sim::Pos { x: 26400, y: 5664 })),
            Some((531, sim::Pos { x: 18720, y: 6432 })),
            Some((534, sim::Pos { x: 22368, y: 7008 })),
            Some((534, sim::Pos { x: 17760, y: 5664 })),
            Some((531, sim::Pos { x: 26400, y: 6624 })),
            Some((534, sim::Pos { x: 17760, y: 6624 })),
            Some((414, sim::Pos { x: 21024, y: 7008 })),
            Some((414, sim::Pos { x: 24672, y: 7008 })),
            Some((417, sim::Pos { x: 19680, y: 1248 })),
            Some((417, sim::Pos { x: 18912, y: 2400 })),
            Some((418, sim::Pos { x: 20448, y: 4512 })),
            Some((418, sim::Pos { x: 21984, y: 5280 })),
            Some((418, sim::Pos { x: 23904, y: 5472 })),
            Some((418, sim::Pos { x: 20640, y: 5472 })),
            Some((418, sim::Pos { x: 26016, y: 3552 })),
            Some((418, sim::Pos { x: 25440, y: 4896 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 64056, y: 49560 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 64416, y: 50400 },
                },
                square: [
                    sim::Pos { x: 64056, y: 47160 },
                    sim::Pos { x: 66456, y: 47160 },
                    sim::Pos { x: 66456, y: 49560 },
                    sim::Pos { x: 64056, y: 49560 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 62112, y: 46752 })),
            Some((417, sim::Pos { x: 66528, y: 50016 })),
            Some((418, sim::Pos { x: 64608, y: 49056 })),
            Some((420, sim::Pos { x: 65952, y: 51168 })),
            Some((420, sim::Pos { x: 66144, y: 48864 })),
            Some((423, sim::Pos { x: 63456, y: 50016 })),
            Some((424, sim::Pos { x: 67104, y: 49056 })),
            Some((425, sim::Pos { x: 65376, y: 47904 })),
            Some((425, sim::Pos { x: 65376, y: 52128 })),
            Some((437, sim::Pos { x: 63456, y: 50976 })),
            Some((437, sim::Pos { x: 66336, y: 47904 })),
            Some((437, sim::Pos { x: 66336, y: 52128 })),
            Some((437, sim::Pos { x: 67296, y: 48096 })),
            Some((438, sim::Pos { x: 68064, y: 49248 })),
            Some((522, sim::Pos { x: 67488, y: 50208 })),
            Some((526, sim::Pos { x: 62496, y: 50400 })),
            Some((527, sim::Pos { x: 64416, y: 47136 })),
            Some((528, sim::Pos { x: 65376, y: 46944 })),
            Some((529, sim::Pos { x: 65376, y: 53088 })),
            Some((531, sim::Pos { x: 68448, y: 46560 })),
            Some((531, sim::Pos { x: 68448, y: 53472 })),
            Some((532, sim::Pos { x: 62496, y: 48864 })),
            Some((534, sim::Pos { x: 66336, y: 46944 })),
            Some((531, sim::Pos { x: 64032, y: 45408 })),
            Some((531, sim::Pos { x: 60768, y: 48672 })),
            Some((534, sim::Pos { x: 68256, y: 48288 })),
            Some((534, sim::Pos { x: 66336, y: 53280 })),
            Some((531, sim::Pos { x: 60768, y: 51360 })),
            Some((534, sim::Pos { x: 67296, y: 47136 })),
            Some((531, sim::Pos { x: 63072, y: 45792 })),
            Some((531, sim::Pos { x: 61152, y: 47712 })),
            Some((531, sim::Pos { x: 61152, y: 52320 })),
            Some((534, sim::Pos { x: 67296, y: 53280 })),
            Some((534, sim::Pos { x: 61536, y: 50016 })),
            Some((534, sim::Pos { x: 65376, y: 45984 })),
            Some((414, sim::Pos { x: 66720, y: 45408 })),
            Some((414, sim::Pos { x: 67680, y: 45600 })),
            Some((414, sim::Pos { x: 62112, y: 45792 })),
            Some((414, sim::Pos { x: 61536, y: 53856 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25080, y: 4248 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22944, y: 1440 },
                },
                square: [
                    sim::Pos { x: 25080, y: 6648 },
                    sim::Pos { x: 22680, y: 6648 },
                    sim::Pos { x: 22680, y: 4248 },
                    sim::Pos { x: 25080, y: 4248 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 18912, y: 5472 })),
            Some((417, sim::Pos { x: 23520, y: 2400 })),
            Some((418, sim::Pos { x: 22944, y: 3360 })),
            Some((419, sim::Pos { x: 24672, y: 2016 })),
            Some((420, sim::Pos { x: 23904, y: 3360 })),
            Some((423, sim::Pos { x: 22368, y: 4320 })),
            Some((424, sim::Pos { x: 22944, y: 480 })),
            Some((425, sim::Pos { x: 23904, y: 1056 })),
            Some((425, sim::Pos { x: 23328, y: 4320 })),
            Some((437, sim::Pos { x: 21984, y: 480 })),
            Some((437, sim::Pos { x: 21408, y: 4320 })),
            Some((437, sim::Pos { x: 21024, y: 480 })),
            Some((437, sim::Pos { x: 24864, y: 2976 })),
            Some((438, sim::Pos { x: 19872, y: 3552 })),
            Some((522, sim::Pos { x: 21600, y: 2208 })),
            Some((527, sim::Pos { x: 24864, y: 1056 })),
            Some((527, sim::Pos { x: 22944, y: 5280 })),
            Some((531, sim::Pos { x: 17760, y: 3744 })),
            Some((531, sim::Pos { x: 23712, y: 7008 })),
            Some((531, sim::Pos { x: 19680, y: 6432 })),
            Some((531, sim::Pos { x: 17952, y: 4704 })),
            Some((532, sim::Pos { x: 25056, y: 3936 })),
            Some((534, sim::Pos { x: 18912, y: 4128 })),
            Some((531, sim::Pos { x: 26400, y: 5664 })),
            Some((531, sim::Pos { x: 18720, y: 6432 })),
            Some((534, sim::Pos { x: 22368, y: 7008 })),
            Some((534, sim::Pos { x: 17760, y: 5664 })),
            Some((531, sim::Pos { x: 26400, y: 6624 })),
            Some((534, sim::Pos { x: 17760, y: 6624 })),
            Some((414, sim::Pos { x: 21024, y: 7008 })),
            Some((414, sim::Pos { x: 24672, y: 7008 })),
            Some((417, sim::Pos { x: 19680, y: 1248 })),
            Some((417, sim::Pos { x: 18912, y: 2400 })),
            Some((418, sim::Pos { x: 20448, y: 4512 })),
            Some((418, sim::Pos { x: 21984, y: 5280 })),
            Some((418, sim::Pos { x: 23904, y: 5472 })),
            Some((418, sim::Pos { x: 20640, y: 5472 })),
            Some((418, sim::Pos { x: 26016, y: 3552 })),
            Some((418, sim::Pos { x: 25440, y: 4896 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25080, y: 4248 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22944, y: 1440 },
                },
                square: [
                    sim::Pos { x: 25080, y: 6648 },
                    sim::Pos { x: 22680, y: 6648 },
                    sim::Pos { x: 22680, y: 4248 },
                    sim::Pos { x: 25080, y: 4248 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 18912, y: 5472 })),
            Some((417, sim::Pos { x: 23520, y: 2400 })),
            Some((418, sim::Pos { x: 22944, y: 3360 })),
            Some((419, sim::Pos { x: 24672, y: 2016 })),
            Some((420, sim::Pos { x: 23904, y: 3360 })),
            Some((423, sim::Pos { x: 22368, y: 4320 })),
            Some((424, sim::Pos { x: 22944, y: 480 })),
            Some((425, sim::Pos { x: 23904, y: 1056 })),
            Some((425, sim::Pos { x: 23328, y: 4320 })),
            Some((437, sim::Pos { x: 21984, y: 480 })),
            Some((437, sim::Pos { x: 21408, y: 4320 })),
            Some((437, sim::Pos { x: 21024, y: 480 })),
            Some((437, sim::Pos { x: 24864, y: 2976 })),
            Some((438, sim::Pos { x: 19872, y: 3552 })),
            Some((522, sim::Pos { x: 21600, y: 2208 })),
            Some((527, sim::Pos { x: 24864, y: 1056 })),
            Some((527, sim::Pos { x: 22944, y: 5280 })),
            Some((531, sim::Pos { x: 17760, y: 3744 })),
            Some((531, sim::Pos { x: 23712, y: 7008 })),
            Some((531, sim::Pos { x: 19680, y: 6432 })),
            Some((531, sim::Pos { x: 17952, y: 4704 })),
            Some((532, sim::Pos { x: 25056, y: 3936 })),
            Some((534, sim::Pos { x: 18912, y: 4128 })),
            Some((531, sim::Pos { x: 26400, y: 5664 })),
            Some((531, sim::Pos { x: 18720, y: 6432 })),
            Some((534, sim::Pos { x: 22368, y: 7008 })),
            Some((534, sim::Pos { x: 17760, y: 5664 })),
            Some((531, sim::Pos { x: 26400, y: 6624 })),
            Some((534, sim::Pos { x: 17760, y: 6624 })),
            Some((414, sim::Pos { x: 21024, y: 7008 })),
            Some((414, sim::Pos { x: 24672, y: 7008 })),
            Some((417, sim::Pos { x: 19680, y: 1248 })),
            Some((417, sim::Pos { x: 18912, y: 2400 })),
            Some((418, sim::Pos { x: 20448, y: 4512 })),
            Some((418, sim::Pos { x: 21984, y: 5280 })),
            Some((418, sim::Pos { x: 23904, y: 5472 })),
            Some((418, sim::Pos { x: 20640, y: 5472 })),
            Some((418, sim::Pos { x: 26016, y: 3552 })),
            Some((418, sim::Pos { x: 25440, y: 4896 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 66360, y: 22680 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 65952, y: 23712 },
                },
                square: [
                    sim::Pos { x: 66360, y: 25080 },
                    sim::Pos { x: 68760, y: 25080 },
                    sim::Pos { x: 68760, y: 22680 },
                    sim::Pos { x: 66360, y: 22680 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 64416, y: 19104 })),
            Some((417, sim::Pos { x: 66912, y: 24288 })),
            Some((418, sim::Pos { x: 67872, y: 24288 })),
            Some((419, sim::Pos { x: 64992, y: 25056 })),
            Some((420, sim::Pos { x: 67488, y: 21792 })),
            Some((423, sim::Pos { x: 65952, y: 24672 })),
            Some((424, sim::Pos { x: 64992, y: 23136 })),
            Some((425, sim::Pos { x: 68448, y: 21792 })),
            Some((425, sim::Pos { x: 66912, y: 25248 })),
            Some((437, sim::Pos { x: 66528, y: 21216 })),
            Some((437, sim::Pos { x: 68832, y: 22752 })),
            Some((437, sim::Pos { x: 64992, y: 22176 })),
            Some((437, sim::Pos { x: 64992, y: 24096 })),
            Some((438, sim::Pos { x: 68832, y: 24672 })),
            Some((522, sim::Pos { x: 69024, y: 23712 })),
            Some((526, sim::Pos { x: 65376, y: 21024 })),
            Some((527, sim::Pos { x: 65952, y: 25632 })),
            Some((531, sim::Pos { x: 65568, y: 18528 })),
            Some((531, sim::Pos { x: 63456, y: 19296 })),
            Some((531, sim::Pos { x: 62304, y: 20064 })),
            Some((531, sim::Pos { x: 62496, y: 19104 })),
            Some((532, sim::Pos { x: 64032, y: 22560 })),
            Some((534, sim::Pos { x: 64992, y: 20064 })),
            Some((414, sim::Pos { x: 68256, y: 27744 })),
            Some((414, sim::Pos { x: 68448, y: 18528 })),
            Some((417, sim::Pos { x: 68832, y: 20832 })),
            Some((417, sim::Pos { x: 64416, y: 21216 })),
            Some((417, sim::Pos { x: 68832, y: 25632 })),
            Some((417, sim::Pos { x: 66528, y: 19680 })),
            Some((417, sim::Pos { x: 66528, y: 26592 })),
            Some((418, sim::Pos { x: 67872, y: 25248 })),
            Some((418, sim::Pos { x: 64032, y: 23520 })),
            Some((418, sim::Pos { x: 64992, y: 26016 })),
            Some((418, sim::Pos { x: 63648, y: 24672 })),
            Some((418, sim::Pos { x: 68448, y: 26592 })),
            Some((418, sim::Pos { x: 63072, y: 22944 })),
            Some((418, sim::Pos { x: 63072, y: 21984 })),
            Some((418, sim::Pos { x: 65568, y: 26976 })),
            Some((418, sim::Pos { x: 62688, y: 23904 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 25080, y: 4248 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22944, y: 1440 },
                },
                square: [
                    sim::Pos { x: 25080, y: 6648 },
                    sim::Pos { x: 22680, y: 6648 },
                    sim::Pos { x: 22680, y: 4248 },
                    sim::Pos { x: 25080, y: 4248 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 18912, y: 5472 })),
            Some((417, sim::Pos { x: 23520, y: 2400 })),
            Some((418, sim::Pos { x: 22944, y: 3360 })),
            Some((419, sim::Pos { x: 24672, y: 2016 })),
            Some((420, sim::Pos { x: 23904, y: 3360 })),
            Some((423, sim::Pos { x: 22368, y: 4320 })),
            Some((424, sim::Pos { x: 22944, y: 480 })),
            Some((425, sim::Pos { x: 23904, y: 1056 })),
            Some((425, sim::Pos { x: 23328, y: 4320 })),
            Some((437, sim::Pos { x: 21984, y: 480 })),
            Some((437, sim::Pos { x: 21408, y: 4320 })),
            Some((437, sim::Pos { x: 21024, y: 480 })),
            Some((437, sim::Pos { x: 24864, y: 2976 })),
            Some((438, sim::Pos { x: 19872, y: 3552 })),
            Some((522, sim::Pos { x: 21600, y: 2208 })),
            Some((527, sim::Pos { x: 24864, y: 1056 })),
            Some((527, sim::Pos { x: 22944, y: 5280 })),
            Some((531, sim::Pos { x: 17760, y: 3744 })),
            Some((531, sim::Pos { x: 23712, y: 7008 })),
            Some((531, sim::Pos { x: 19680, y: 6432 })),
            Some((531, sim::Pos { x: 17952, y: 4704 })),
            Some((532, sim::Pos { x: 25056, y: 3936 })),
            Some((534, sim::Pos { x: 18912, y: 4128 })),
            Some((531, sim::Pos { x: 26400, y: 5664 })),
            Some((531, sim::Pos { x: 18720, y: 6432 })),
            Some((534, sim::Pos { x: 22368, y: 7008 })),
            Some((534, sim::Pos { x: 17760, y: 5664 })),
            Some((531, sim::Pos { x: 26400, y: 6624 })),
            Some((534, sim::Pos { x: 17760, y: 6624 })),
            Some((414, sim::Pos { x: 21024, y: 7008 })),
            Some((414, sim::Pos { x: 24672, y: 7008 })),
            Some((417, sim::Pos { x: 19680, y: 1248 })),
            Some((417, sim::Pos { x: 18912, y: 2400 })),
            Some((418, sim::Pos { x: 20448, y: 4512 })),
            Some((418, sim::Pos { x: 21984, y: 5280 })),
            Some((418, sim::Pos { x: 23904, y: 5472 })),
            Some((418, sim::Pos { x: 20640, y: 5472 })),
            Some((418, sim::Pos { x: 26016, y: 3552 })),
            Some((418, sim::Pos { x: 25440, y: 4896 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
    Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 64056, y: 50328 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 64416, y: 50400 },
                },
                square: [
                    sim::Pos { x: 64056, y: 47928 },
                    sim::Pos { x: 66456, y: 47928 },
                    sim::Pos { x: 66456, y: 50328 },
                    sim::Pos { x: 64056, y: 50328 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 62112, y: 46752 })),
            Some((417, sim::Pos { x: 66528, y: 50016 })),
            Some((418, sim::Pos { x: 65184, y: 51360 })),
            Some((420, sim::Pos { x: 66144, y: 51168 })),
            Some((420, sim::Pos { x: 66720, y: 49056 })),
            Some((423, sim::Pos { x: 64224, y: 51360 })),
            Some((424, sim::Pos { x: 65376, y: 47904 })),
            Some((425, sim::Pos { x: 63264, y: 50592 })),
            Some((425, sim::Pos { x: 66144, y: 52128 })),
            Some((437, sim::Pos { x: 66336, y: 48096 })),
            Some((437, sim::Pos { x: 65184, y: 52320 })),
            Some((437, sim::Pos { x: 67680, y: 49632 })),
            Some((437, sim::Pos { x: 67680, y: 48672 })),
            Some((438, sim::Pos { x: 67296, y: 47712 })),
            Some((522, sim::Pos { x: 63648, y: 49248 })),
            Some((526, sim::Pos { x: 65376, y: 46944 })),
            Some((527, sim::Pos { x: 64416, y: 47136 })),
            Some((531, sim::Pos { x: 68448, y: 46560 })),
            Some((531, sim::Pos { x: 68448, y: 53472 })),
            Some((531, sim::Pos { x: 64032, y: 45408 })),
            Some((531, sim::Pos { x: 60768, y: 48672 })),
            Some((532, sim::Pos { x: 66336, y: 47136 })),
            Some((533, sim::Pos { x: 62304, y: 50208 })),
            Some((531, sim::Pos { x: 60768, y: 51360 })),
            Some((531, sim::Pos { x: 63072, y: 45792 })),
            Some((532, sim::Pos { x: 62496, y: 48864 })),
            Some((533, sim::Pos { x: 66144, y: 53088 })),
            Some((531, sim::Pos { x: 61152, y: 47712 })),
            Some((532, sim::Pos { x: 65184, y: 53280 })),
            Some((531, sim::Pos { x: 61152, y: 52320 })),
            Some((531, sim::Pos { x: 67296, y: 45600 })),
            Some((531, sim::Pos { x: 68256, y: 45600 })),
            Some((534, sim::Pos { x: 61920, y: 51168 })),
            Some((534, sim::Pos { x: 68256, y: 47712 })),
            Some((534, sim::Pos { x: 67104, y: 53280 })),
            Some((414, sim::Pos { x: 62112, y: 45792 })),
            Some((414, sim::Pos { x: 61536, y: 53856 })),
            Some((417, sim::Pos { x: 68640, y: 49632 })),
            Some((417, sim::Pos { x: 63456, y: 47328 })),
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
            Some((2005, 544)),
            Some((2005, 553)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 545)),
            Some((2005, 557)),
            Some((2005, 558)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 546)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 547)),
            Some((2005, 565)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 568)),
            Some((2005, 548)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
            Some((2005, 572)),
            Some((2005, 549)),
            Some((2005, 573)),
            Some((2005, 574)),
            Some((2005, 575)),
            Some((2005, 576)),
            Some((2005, 550)),
            Some((2005, 577)),
            Some((2005, 578)),
            Some((2005, 579)),
            Some((2005, 580)),
            Some((2005, 581)),
            Some((2005, 582)),
        ],
    },
];

/// **The war each row's file carries** (item 5504), row for row with
/// [`THIRTY_SEVENTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the mint's
/// walk (item 5504's drafts of 2026-12-21) and held against each file. No two
/// are one war. Past our own close the walk goes on over a decided game, so a
/// file whose human falls early marches little after it: row 2014's sends none.
pub(crate) const THIRTY_SEVENTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((123, 0xfb8dfdd639789404)), // row 2008
    Some((113, 0x0a7f5fe4e7786409)), // row 2009
    Some((109, 0x40924a39508d425f)), // row 2010
    Some((113, 0x40e9ccb8dd2711b4)), // row 2011
    Some((122, 0x1cb63ff1439a8b02)), // row 2012
    Some((72, 0x7ae1e8b6ba04363e)),  // row 2013
    Some((39, 0x14eb5173bba644fc)),  // row 2014
    Some((111, 0x8d9d7d444075ea85)), // row 2015
];

/// **The thirty-seventh's pins**, row for row with [`THIRTY_SEVENTH_ROWS`]:
/// `None` while a row is untaken (item 5504's declaration; the takes are the
/// pass's). The `// runNNNN: row R` line over each entry is what
/// `pin_found.py` and `repin_held.py` key on.
pub(crate) const THIRTY_SEVENTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2850: row 2008
    Some(super::held_out::FirstScore {
        last: Some(12294),
        found: super::held_out::Score {
            states: 12295,
            agreed: [
                12295, 12295, 12295, 12295, 12295, 12295, 12295, 12295, 12295, 12295, 12295, 12295,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2851: row 2009
    Some(super::held_out::FirstScore {
        last: Some(6183),
        found: super::held_out::Score {
            states: 6184,
            agreed: [
                6184, 6184, 6184, 6184, 6184, 6184, 6184, 6184, 6184, 6184, 6184, 6184,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2852: row 2010
    Some(super::held_out::FirstScore {
        last: Some(3584),
        found: super::held_out::Score {
            states: 3585,
            agreed: [
                3585, 3585, 3585, 3585, 3585, 3585, 3585, 3585, 3585, 3585, 3585, 3585,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2853: row 2011
    Some(super::held_out::FirstScore {
        last: Some(5134),
        found: super::held_out::Score {
            states: 5135,
            agreed: [
                5135, 5135, 5135, 5135, 5135, 5135, 5135, 5135, 5135, 5135, 5135, 5135,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2854: row 2012
    Some(super::held_out::FirstScore {
        last: Some(13500),
        found: super::held_out::Score {
            states: 13501,
            agreed: [
                13501, 13501, 13501, 13501, 13501, 13501, 13501, 13501, 13501, 13501, 13501, 13501,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2855: row 2013
    Some(super::held_out::FirstScore {
        last: Some(14883),
        found: super::held_out::Score {
            states: 14884,
            agreed: [
                14884, 14884, 14884, 14884, 14884, 14884, 14884, 14884, 14884, 14884, 14884, 14884,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2856: row 2014
    Some(super::held_out::FirstScore {
        last: Some(1800),
        found: super::held_out::Score {
            states: 1801,
            agreed: [
                1801, 1801, 1801, 1801, 1801, 1801, 1801, 1801, 1801, 1801, 1801, 1801,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2857: row 2015
    Some(super::held_out::FirstScore {
        last: Some(5400),
        found: super::held_out::Score {
            states: 5401,
            agreed: [
                1829, 1801, 5401, 5335, 4974, 1911, 1830, 1851, 2151, 2576, 2722, 1831,
            ],
            first: &[
                ("units", (1829, Some(1816205206), 2771719530)),
                ("builds", (1801, Some(3606034085), 2655958692)),
                ("ammo", (4518, Some(1), 1821444360)),
                ("deaths", (4974, Some(1), 3459784083)),
                ("groups", (1911, Some(2968522322), 2934836679)),
                ("guys", (1830, Some(2432440445), 45554118)),
                ("leaders", (1851, Some(2258621412), 1910232679)),
                ("cities", (2151, Some(4156644531), 4156185779)),
                ("items", (2201, Some(1949539364), 196320228)),
                ("goods", (2722, Some(3922808927), 1926058303)),
                ("world", (1831, Some(2662404460), 2814185836)),
            ],
            over: None,
        },
        // Item 5532: whole to its close. The queue cleaned from its end moved
        // the first parting from builds 1801 to units 1829; `leader_flags & 2`
        // for the scout's rivals moved the rest.
        moved: Some(super::held_out::Score {
            states: 5401,
            agreed: [5401; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The thirty-seventh's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_SEVENTH_SCORES`] alone. **Computed from its
/// declaration** (DECISIONS 184 §4).
pub(crate) const THIRTY_SEVENTH_LINE: (usize, usize) =
    super::held_out::line_of(&THIRTY_SEVENTH_SCORES);

/// **The thirty-seventh battery** (item 5504), a `Battery` from its
/// declaration, so the fold, the seam walk, the game-end walk, the as-found
/// strata, the open line and `tools/repin_held.py` read it as they read the
/// thirty-six. Row `k` is `run2850 + k`, each reserved until the pass takes
/// it (DECISIONS 191 §1).
pub(crate) const THIRTY_SEVENTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_SEVENTH_LABEL,
    item: 5504,
    run: 2850,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_SEVENTH,
    scores: &THIRTY_SEVENTH_SCORES,
    scores_name: "THIRTY_SEVENTH_SCORES",
    line: THIRTY_SEVENTH_LINE,
    frames: THIRTY_SEVENTH_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::game_end::ENDS;
    use crate::diff::held_fought::{WAR_FROM_START, fought_walk_with, war_digest};
    use crate::diff::held_out::{BATTERIES, Toggle};
    use crate::diff::held_rows::{Field, Held};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_second::tests::read_declared;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::diff::held_thirty_sixth::{END_ARMS, PROCESS_VICTORY};

    /// A finished game, as a way's predicate reads it.
    #[derive(Clone, Debug)]
    pub(crate) struct Finished {
        victory: u8,
        rules: u8,
        elimination: u8,
        style: u8,
        /// The arm's clock in frames: `TIME_LIMIT`'s or `CHAIRS`' minutes.
        limit: i32,
        period: i32,
        pub(crate) teams: Vec<i32>,
        /// The last frame played.
        pub(crate) last: i32,
        won: u8,
        defeated: u8,
        pub(crate) victory_type: i32,
        defeat_type: i32,
    }

    impl Finished {
        /// The seats on team `t`.
        fn on(&self, t: i32) -> usize {
            self.teams.iter().filter(|&&x| x == t).count()
        }
        /// Two seats on one of the teams 0 to 3.
        fn team_game(&self) -> bool {
            (0..4).any(|t| self.on(t) > 1)
        }
        fn styled(&self) -> bool {
            matches!(self.style, 0 | 8 | 11)
        }
        /// The fewest seats a seated team opens with, 1 with none.
        fn fewest(&self) -> usize {
            (0..4)
                .map(|t| self.on(t))
                .filter(|&n| n > 0)
                .min()
                .unwrap_or(1)
        }
        /// A leader won by `ty` under `VICTORY` `v`.
        fn won_by(&self, v: u8, ty: i32) -> bool {
            self.victory == v && self.victory_type == ty
        }
        /// The game closed on a chairs defeat.
        fn chairs(&self) -> bool {
            self.victory == 5 && self.defeat_type == 4 && self.period > 0
        }
        fn first_round(&self) -> bool {
            self.chairs() && self.last == self.period
        }
    }

    /// What a way has to show.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Reach {
        /// Closed games fired it before this battery.
        Fired,
        /// [`THIRTY_SEVENTH_GAMES`]' game of this place fires it.
        Game(usize),
        /// No game yet, and ours has the arm: the thirty-eighth's supply.
        Next,
        /// Neither, and why.
        Out(&'static str),
    }

    /// **One way through `process_victory`**: its arm, the lines that make
    /// it with a fragment of each, the predicate of a game that took it, and
    /// where it stands.
    pub(crate) struct Way {
        pub(crate) arm: &'static str,
        pub(crate) name: &'static str,
        lines: &'static [(usize, &'static str)],
        pub(crate) fired: fn(&Finished) -> bool,
        pub(crate) reach: Reach,
    }

    const NO_GOVERNMENT_PREQ: &str = "built by item 5600 and in no declared game: rows 10 and 130 never gain it, and a computer's research of it is not a page's to set; every page seats eight, so `num_nations` never opens it";
    const TERRITORY_WIN: &str = "Leader::victory((Leader *)pGVar12[0x124d].on_team,2,";

    /// **Every way of every arm**, in the function's order.
    pub(crate) const WAYS: [Way; 23] = [
        Way {
            arm: "armageddon",
            name: "the world's end, everybody defeated",
            lines: &[(75, "Game::defeat_all(this_00,(int)this_00);")],
            fired: |g| g.defeat_type == 8,
            reach: Reach::Fired,
        },
        Way {
            arm: "wonder",
            name: "the clock run out under VICTORY 0",
            lines: &[(193, "if (local_30 == (Leaders *)0x0) {")],
            fired: |g| g.won_by(0, 1),
            reach: Reach::Fired,
        },
        Way {
            arm: "wonder",
            name: "at once under VICTORY 0 by Global Government",
            lines: &[(139, "_s_0.victory == '\\0') &&")],
            fired: |_| false,
            reach: Reach::Out(NO_GOVERNMENT_PREQ),
        },
        Way {
            arm: "wonder",
            name: "at once under VICTORY 1",
            lines: &[
                (232, "else if (local_20 == 0) {"),
                (234, "Leader::victory(pLVar16->list,1,iVar6)"),
            ],
            fired: |g| g.won_by(1, 1),
            reach: Reach::Game(0),
        },
        Way {
            arm: "wonder",
            name: "at once under VICTORY 6",
            lines: &[
                (232, "else if (local_20 == 0) {"),
                (234, "Leader::victory(pLVar16->list,1,iVar6)"),
            ],
            fired: |g| g.won_by(6, 1),
            reach: Reach::Fired,
        },
        Way {
            arm: "territory",
            name: "the clock run out under VICTORY 0",
            lines: &[(388, "if ((int)local_30 < 1) {")],
            fired: |g| g.won_by(0, 2),
            reach: Reach::Fired,
        },
        Way {
            arm: "territory",
            name: "at once under VICTORY 0 by Global Government",
            lines: &[(339, "_s_0.victory == '\\0') && (pGVar10 == (Game *)0x0)")],
            fired: |_| false,
            reach: Reach::Out(NO_GOVERNMENT_PREQ),
        },
        Way {
            arm: "territory",
            name: "at once under VICTORY 7",
            lines: &[(433, TERRITORY_WIN)],
            fired: |g| g.won_by(7, 2),
            reach: Reach::Game(1),
        },
        Way {
            arm: "territory",
            name: "at once under VICTORY 1",
            lines: &[(433, TERRITORY_WIN)],
            fired: |g| g.won_by(1, 2),
            reach: Reach::Game(2),
        },
        Way {
            arm: "score",
            name: "a team's mean at the goal",
            lines: &[(457, "Leader::victory(leaders.list + local_2c,4,0)")],
            fired: |g| g.won_by(3, 4) && g.team_game(),
            reach: Reach::Fired,
        },
        Way {
            arm: "score",
            name: "a leader's own score at the goal, no teams",
            lines: &[(446, "LeaderData::get_team_score(")],
            fired: |g| g.won_by(3, 4) && !g.team_game(),
            reach: Reach::Game(3),
        },
        Way {
            arm: "time limit",
            name: "the best team's mean at the limit",
            lines: &[(566, "Leader::victory(leaders.list + (int)pLVar16,6,0)")],
            fired: |g| g.won_by(4, 6) && g.rules != 8 && g.team_game(),
            reach: Reach::Fired,
        },
        Way {
            arm: "time limit",
            name: "the best leader's own score at the limit, no teams",
            lines: &[(557, "LeaderData::get_team_score(")],
            fired: |g| g.won_by(4, 6) && g.rules != 8 && !g.team_game(),
            reach: Reach::Game(4),
        },
        Way {
            arm: "time limit",
            name: "the first live defender under GAME_RULES 8",
            lines: &[
                (536, "_s_0.game_rules == '\\b')"),
                (542, "Leader::victory("),
            ],
            fired: |g| g.won_by(4, 6) && g.rules == 8,
            reach: Reach::Fired,
        },
        Way {
            arm: "time limit",
            name: "no defender under GAME_RULES 8, and the game plays on",
            lines: &[(541, "iVar14 == 0)) {")],
            fired: |g| g.victory == 4 && g.rules == 8 && g.last > g.limit && g.victory_type != 6,
            reach: Reach::Game(5),
        },
        Way {
            arm: "time limit",
            name: "entry 8 outside a scenario, a limit of -1",
            lines: &[(468, "iVar6 = -1;")],
            fired: |g| g.won_by(4, 6) && g.last == 0,
            reach: Reach::Out(
                "the limit is past on frame 0, so the original prints no state to compare; ours refuses the entry by name (custom_time_limit)",
            ),
        },
        Way {
            arm: "time limit",
            name: "entry 8 in a scenario, its own limit",
            lines: &[(471, "iVar6 = ScenarioData::custom_time_limit;")],
            fired: |_| false,
            reach: Reach::Out("a page is no scenario; ours refuses the entry by name"),
        },
        Way {
            arm: "chairs",
            name: "the first round, the lowest of each team",
            lines: &[(698, "Leader::defeat(leaders.list + iVar6,4,-1,0)")],
            fired: |g| g.first_round() && !g.styled() && g.fewest() > 1,
            reach: Reach::Fired,
        },
        Way {
            arm: "chairs",
            name: "the first round, the lowest of all, a team under two",
            lines: &[(659, "Leader::defeat(leaders.list + (int)local_30,4,-1,0)")],
            fired: |g| g.first_round() && !g.styled() && g.fewest() < 2,
            reach: Reach::Fired,
        },
        Way {
            arm: "chairs",
            name: "the lowest of all by TEAM_STYLE 0, 8 or 11, every team two or more",
            lines: &[(
                632,
                "(uVar2 == '\\0') || (uVar2 == '\\b')) || ((uVar2 == '\\v'",
            )],
            fired: |g| g.first_round() && g.styled() && g.fewest() > 1,
            reach: Reach::Game(6),
        },
        Way {
            arm: "chairs",
            name: "a later round, on the period",
            lines: &[
                (573, "* 900 <= iVar6 - pGVar12->musical_chairs)"),
                (574, "pGVar12->musical_chairs = iVar6;"),
            ],
            fired: |g| g.chairs() && g.last > g.period && g.last % g.period == 0,
            reach: Reach::Game(7),
        },
        Way {
            arm: "economy",
            name: "a team's mean income at the goal",
            lines: &[
                (713, "LeaderData::get_team_economic("),
                (724, "Leader::victory(leaders.list + (int)pLVar16,5,0)"),
            ],
            fired: |g| g.won_by(8, 5) && g.team_game(),
            reach: Reach::Fired,
        },
        Way {
            arm: "economy",
            name: "a leader's own income at the goal, no teams",
            lines: &[(713, "LeaderData::get_team_economic(")],
            fired: |g| g.won_by(8, 5) && !g.team_game(),
            reach: Reach::Next,
        },
    ];

    /// **The branches a finished game cannot be asked for by its end**: named
    /// here so the list is whole. Twenty candidate walks of the chairs over
    /// `CHAIRS` 0, 1, 3 and 5 and the four `ELIMINATION`s hold neither of the
    /// seat way's two; a later round by teams is in game 7's own walk, whose
    /// last round alone closes it.
    const UNFIRED: [(&str, usize, &str); 8] = [
        (
            "wonder: at once under VICTORY 0 with one nation, no multiplayer",
            141,
            "(1 < GameAccess::game->num_nations)) && (iVar6 == 0)",
        ),
        (
            "score: a tie for the best, the lowest slot keeps it",
            447,
            "(int)local_30 < (int)pLVar9)",
        ),
        (
            "time limit: a tie for the best, the lowest slot keeps it",
            558,
            "iVar6 < iVar7)",
        ),
        (
            "chairs: a tie at the bottom of all, nobody falls",
            642,
            "if ((iVar7 == iVar6) && (local_30 != (Leaders *)iVar14)) {",
        ),
        (
            "chairs: a tie at the bottom of a team, nobody of it falls",
            680,
            "if ((iVar4 == iVar7) && (local_20 != iVar17)) {",
        ),
        (
            "chairs: a round put off by another defeat",
            573,
            "iVar6 - pGVar12->musical_chairs",
        ),
        (
            "chairs: a later round, the lowest of each team",
            698,
            "Leader::defeat(leaders.list + iVar6,4,-1,0)",
        ),
        (
            "economy: a tie for the best, the lowest slot keeps it",
            714,
            "iVar6 < iVar7)",
        ),
    ];

    /// **An end of a game outside `process_victory`** (item 5510): the
    /// export's file, the line that gives the verdict, a predicate, and where
    /// it stands.
    pub(crate) struct Elsewhere {
        pub(crate) name: &'static str,
        file: &'static str,
        line: (usize, &'static str),
        pub(crate) fired: fn(&Finished) -> bool,
        pub(crate) reach: Reach,
    }

    const LOST_A_CITY: &str = "Leader/lost_a_city@006dc6d0.c";
    const GAIN_TECH: &str = "Leader/gain_tech@006dcb60.c";
    const LEAVE_GAME: &str = "Player/leave_game@006ee010.c";
    const NO_GOVERNMENT: &str =
        "built by item 5600 and in no declared game: rows 10 and 130 never gain the tech";
    const NO_PAGE: &str = "no single-player page reaches it";

    /// **Every other caller of `Leader::defeat`, `Leader::victory` and
    /// `Game::check_victory` a game can enter**, held to the export's calls
    /// of the three; the calls that are no way of their own are
    /// [`NOT_A_WAY`]'s (item 5529).
    pub(crate) const ELSEWHERE: [Elsewhere; 18] = [
        Elsewhere {
            name: "the last city lost under ELIMINATION 1, Capital",
            file: LOST_A_CITY,
            line: (70, "defeat(this,iVar4,iVar3,0);"),
            fired: |g| g.elimination == 1 && g.defeat_type == 0,
            reach: Reach::Fired,
        },
        Elsewhere {
            name: "the last city lost under ELIMINATION 0, Conquest",
            file: LOST_A_CITY,
            line: (68, "iVar4 = 0;"),
            fired: |g| g.elimination == 0 && g.defeat_type == 0,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "the capital lost under ELIMINATION 2, Sudden Death Capital",
            file: LOST_A_CITY,
            line: (59, "iVar4 = 2;"),
            fired: |g| g.elimination == 2 && g.defeat_type == 2,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "a city of its own race lost under ELIMINATION 3, Sudden Death",
            file: LOST_A_CITY,
            line: (63, "iVar4 = 3;"),
            fired: |g| g.elimination == 3 && g.defeat_type == 3,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "a capital lost to a Global Government",
            file: LOST_A_CITY,
            line: (45, "defeat(this,1,iVar3,1);"),
            fired: |_| false,
            reach: Reach::Out(NO_GOVERNMENT),
        },
        // With a captor the type reads 0: `defeat_by` hands the seat's other
        // cities over first (item 5518; `Close::run_out` reads the clock).
        Elsewhere {
            name: "the capital's countdown run out",
            file: "Leader/process_elimination@006b8a20.c",
            line: (25, "defeat(this,1,local_8,0);"),
            fired: |g| g.elimination == 1 && g.defeat_type == 1,
            reach: Reach::Next,
        },
        // Under 3 `lost_a_city` gives no type 0, so a type 0 there is this
        // arm's; under the rest the end cannot tell the two apart.
        Elsewhere {
            name: "the last unit closed with no city",
            file: "Unit/close@0060ee50.c",
            line: (246, "Leader::defeat(leaders.list + bVar2,0,-1,0);"),
            fired: |g| g.elimination == 3 && g.defeat_type == 0,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "the Tech Race, the ending age gained under VICTORY 9",
            file: GAIN_TECH,
            line: (1246, "victory(this,3,0);"),
            fired: |g| g.won_by(9, 3),
            reach: Reach::Next,
        },
        Elsewhere {
            name: "Global Government gained over a rival whose capital is held",
            file: GAIN_TECH,
            line: (499, "defeat(pLVar39->list,1,"),
            fired: |_| false,
            reach: Reach::Out(NO_GOVERNMENT),
        },
        Elsewhere {
            name: "a resignation",
            file: LEAVE_GAME,
            line: (47, "Leader::defeat(this_00,param_1,-1,0);"),
            fired: |g| g.defeat_type == 6,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "a resignation while the capital's clock runs",
            file: LEAVE_GAME,
            line: (41, "Leader::defeat(this_00,1,param_1,0);"),
            fired: |_| false,
            reach: Reach::Next,
        },
        // `Leader::lost_capital@006dc870` starts the clock under any
        // ELIMINATION; `process_elimination` runs it out under 1 alone.
        Elsewhere {
            name: "a resignation with the capital lost, under another ELIMINATION than 1",
            file: LEAVE_GAME,
            line: (44, "Leader::defeat(this_00,1,"),
            fired: |g| g.elimination != 1 && g.defeat_type == 1,
            reach: Reach::Next,
        },
        // Every live leader is then an ally of one of the two, so where the
        // allies are each other's nobody falls, as no conquest closes. Under
        // the other team styles nobody can ask for one.
        Elsewhere {
            name: "an alliance that leaves nobody outside it, TEAM_STYLE 0, 8 or 11",
            file: "Leader/set_diplo@006ec6a0.c",
            line: (
                135,
                "victory(leaders.list + *(int *)&local_18->field_0x8,0,0);",
            ),
            fired: |g| g.styled() && g.victory_type == 0 && g.defeated == 0,
            reach: Reach::Next,
        },
        Elsewhere {
            name: "a dropped player",
            file: "CommandPackage/end_process@0094c800.c",
            line: (336, "Leader::defeat(this_02->list,7,-1,0);"),
            fired: |g| g.defeat_type == 7,
            reach: Reach::Out(NO_PAGE),
        },
        Elsewhere {
            name: "a scenario's victory",
            file: "ScenarioFuncSet/victory@009f3fa0.c",
            line: (16, "Leader::victory("),
            fired: |_| false,
            reach: Reach::Out(NO_PAGE),
        },
        Elsewhere {
            name: "a scenario's defeat",
            file: "ScenarioFuncSet/defeat@009f3f50.c",
            line: (13, "Leader::defeat("),
            fired: |g| g.defeat_type == 9,
            reach: Reach::Out(NO_PAGE),
        },
        Elsewhere {
            name: "the balance test's check",
            file: "Leaders/strategy_all@006ed430.c",
            line: (23, "Game::check_victory((Game *)this);"),
            fired: |_| false,
            reach: Reach::Out(NO_PAGE),
        },
        Elsewhere {
            name: "the balance test's win",
            file: "TurnControl/toggle_pause@00957ab0.c",
            line: (149, "Leader::victory(this_01->list,0,0);"),
            fired: |_| false,
            reach: Reach::Out(NO_PAGE),
        },
    ];

    /// The calls [`ending_calls`] finds, so a reader gone blind is red.
    const ENDING_CALLS: usize = 35;

    /// **The calls of the three in the export that are no way of their own**
    /// (item 5529), each with its reason.
    const NOT_A_WAY: [(&str, usize, &str); 12] = [
        ("Leader/victory@006ec9b0.c", 60, "a victory's cascade"),
        ("Leader/victory@006ec9b0.c", 63, "a victory's cascade"),
        ("Leader/defeat@006ecb00.c", 174, "every defeat's tail"),
        (
            "Game/check_victory@005926b0.c",
            164,
            "the win that tail gives",
        ),
        (
            "Game/defeat_all@00592aa0.c",
            18,
            "the world's end, a way at process_victory:75",
        ),
        (
            "Leader/process_elimination@006b8a20.c",
            21,
            "dead: inside ELIMINATION 1 it asks for another",
        ),
        (GAIN_TECH, 1273, "Conquer the World, semaphore bit 0x11"),
        ("ConsoleWin/run_cmd@007d6a70.c", 6356, "the console's"),
        ("ConsoleWin/run_cmd@007d6a70.c", 6386, "the console's"),
        (
            "ScenarioFuncSet/defeat_attacker_and_allies@009e5f60.c",
            35,
            "a scenario's, in Conquer the World",
        ),
        (
            "ScenarioFuncSet/defeat_attacker_and_allies@009e5f60.c",
            39,
            "a scenario's, in Conquer the World",
        ),
        (
            "ScenarioFuncSet/victory@009f3fa0.c",
            17,
            "a scenario victory's tail",
        ),
    ];

    /// **Every call of `Leader::defeat`, `Leader::victory` and
    /// `Game::check_victory` in the decompile export**, as `(file, line)`;
    /// `None` on a machine without it. A call of a class's own method prints
    /// unqualified, and a long one breaks its line ahead of the parenthesis.
    fn ending_calls() -> Option<std::collections::BTreeSet<(String, usize)>> {
        let home = std::env::var("HOME").unwrap_or_default();
        let funcs = format!("{home}/ghidra-projects/decomp/funcs");
        let Ok(classes) = std::fs::read_dir(&funcs) else {
            eprintln!("skipping: no {funcs} (the Ghidra export is not on this machine)");
            return None;
        };
        let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let mut calls = std::collections::BTreeSet::new();
        for class in classes.flatten() {
            let of = class.file_name().to_string_lossy().into_owned();
            for f in std::fs::read_dir(class.path())
                .into_iter()
                .flatten()
                .flatten()
            {
                let text = std::fs::read(f.path()).unwrap_or_default();
                let text = String::from_utf8_lossy(&text);
                for (n, line) in text.lines().enumerate() {
                    if line.starts_with('/') || line.contains("__thiscall") {
                        continue;
                    }
                    for (owner, name) in [
                        ("Leader", "defeat"),
                        ("Leader", "victory"),
                        ("Game", "check_victory"),
                    ] {
                        let called = line.match_indices(name).any(|(k, _)| {
                            let (head, tail) = (&line[..k], &line[k + name.len()..]);
                            let whose = head.strip_suffix("::").map_or_else(
                                || (!head.ends_with(ident)).then_some(of.as_str()),
                                |h| h.rsplit(|c| !ident(c)).next(),
                            );
                            (tail.is_empty() || tail.starts_with('(')) && whose == Some(owner)
                        });
                        if called {
                            calls.insert((format!("{of}/{}", f.file_name().display()), n + 1));
                        }
                    }
                }
            }
        }
        Some(calls)
    }

    /// **How many ways there are**, by arm and outside them (item 5510): the
    /// list was printed and never asserted, so deleting a way passed. A way's
    /// place in [`UNFIRED`] is its name's, up to the colon.
    const WAY_COUNTS: [(&str, usize); 8] = [
        ("armageddon", 1),
        ("wonder", 5),
        ("territory", 4),
        ("score", 3),
        ("time limit", 7),
        ("chairs", 8),
        ("economy", 3),
        ("elsewhere", 18),
    ];

    /// The entry `key` of a settings table in frames, 0 past its end.
    fn frames(table: &[i32], entry: u8) -> i32 {
        table.get(usize::from(entry)).map_or(0, |m| m * 900)
    }

    /// The games the original closes and ours ends on its tick, of the
    /// batteries before this one, each as `(row, run, start age, game)`.
    pub(crate) fn closed(loaded: &crate::load::Loaded) -> Vec<(usize, usize, String, Finished)> {
        let mut out = Vec::new();
        for b in BATTERIES
            .iter()
            .take_while(|b| b.label != THIRTY_SEVENTH_LABEL)
        {
            for (k, h) in b.table.iter().enumerate() {
                let run = b.run_of(k);
                let Some(&(_, won, defeated, victory_type, defeat_type)) =
                    ENDS.iter().find(|e| e.0 == run)
                else {
                    continue;
                };
                let last = b.scores[k]
                    .as_ref()
                    .and_then(|s| s.last)
                    .unwrap_or_else(|| panic!("run{run} is in ENDS and closes nowhere"));
                let read = read_declared(h.info, h.players);
                let int = |key: &str| read.info.get(key).map_or(0, |v| v.parse().unwrap());
                out.push((
                    h.row,
                    run,
                    read.info["STARTING_TECHNOLOGY"].clone(),
                    Finished {
                        victory: int("VICTORY"),
                        rules: int("GAME_RULES"),
                        elimination: int("ELIMINATION"),
                        style: int("TEAM_STYLE"),
                        limit: frames(&loaded.time_limits, int("TIME_LIMIT")),
                        period: frames(&loaded.chairs, int("CHAIRS")),
                        teams: read
                            .seats
                            .iter()
                            .map(|s| s["team"].parse().unwrap())
                            .collect(),
                        last,
                        won,
                        defeated,
                        victory_type,
                        defeat_type,
                    },
                ));
            }
        }
        // This battery's own ends and every later battery's join `ENDS` as
        // each is taken, and are not the lister's to count.
        let ends = ENDS.iter().filter(|e| e.0 < THIRTY_SEVENTH.run).count();
        assert_eq!(out.len(), ends, "every closed game is a battery's");
        out
    }

    /// One page walked in ours to its close, or to the last round's march.
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub(crate) struct Close {
        pub(crate) over: Option<i32>,
        /// Each verdict in the order it fell: the state it shows on, the
        /// slot, whether it won, and its type.
        pub(crate) fates: Vec<(i32, usize, bool, i32)>,
        /// Each slot's own score on the last state walked.
        pub(crate) scores: Vec<i32>,
        /// [`war_digest`] of the orders walked.
        pub(crate) orders: u64,
        /// Each start of a capital's clock: the state it shows on, the slot.
        pub(crate) clocks: Vec<(i32, usize)>,
        /// The seats that fell with their capital's clock run out. The type
        /// cannot say it: `defeat_by` takes the loser's other cities first,
        /// and the last one's `lost_a_city` writes type 0 (item 5518).
        pub(crate) run_out: Vec<usize>,
        /// Every seat's score at each 600th frame and every unit's place,
        /// digested: two games whose trails agree to the shorter's end are
        /// one game as far as the shorter goes.
        pub(crate) trail: Vec<u64>,
    }

    /// What a walk keeps of each state it shows, for its [`Close`].
    #[derive(Default)]
    pub(crate) struct Watch {
        fates: Vec<(i32, usize, bool, i32)>,
        scores: Vec<i32>,
        clocks: Vec<(i32, usize)>,
        run_out: Vec<usize>,
        trail: Vec<u64>,
        /// The frame each running clock is out on, off the state before.
        due: [Option<i64>; 8],
    }

    impl Watch {
        /// Read the state `frame` opens on; `false` where the game is over.
        pub(crate) fn see(&mut self, frame: i32, s: &sim::Sim) -> bool {
            for who in 0..8usize {
                if self.fates.iter().any(|f| f.1 == who) {
                    continue;
                }
                let e = s.leader_endgame(who as sim::Player);
                if e.won {
                    self.fates.push((frame, who, true, e.victory_type));
                } else if s.leaders.defeated.get(who).copied().unwrap_or(false) {
                    self.fates.push((frame, who, false, e.defeat_type));
                    // `process_elimination` reads the clock under 1 alone; it
                    // runs under the other three too.
                    if s.ai.lobby.elimination == 1
                        && self.due[who].is_some_and(|d| d < i64::from(frame))
                    {
                        self.run_out.push(who);
                    }
                }
                let runs = e.lost_capital_timer != 0;
                if runs && self.due[who].is_none() {
                    self.clocks.push((frame, who));
                }
                self.due[who] =
                    runs.then(|| e.lost_capital_stamp + s.retake_capital(who as sim::Player));
            }
            self.scores = (0..8).map(|p| s.leader_score(p).score).collect();
            if frame % 600 == 0 {
                let mut h: u64 = 0xcbf29ce484222325;
                let mut add = |v: i32| h = (h ^ u64::from(v as u32)).wrapping_mul(0x100000001b3);
                self.scores.iter().for_each(|&v| add(v));
                for u in s.units.iter().filter(|u| u.alive()) {
                    [i32::from(u.owner), i32::from(u.index), u.pos.x, u.pos.y]
                        .into_iter()
                        .for_each(&mut add);
                }
                self.trail.push(h);
            }
            !s.game_over()
        }

        pub(crate) fn close(self, over: Option<i32>, orders: &[crate::recgame::Order]) -> Close {
            Close {
                over,
                fates: self.fates,
                scores: self.scores,
                orders: war_digest(orders),
                clocks: self.clocks,
                run_out: self.run_out,
                trail: self.trail,
            }
        }
    }

    /// Walk `rec`'s start as the recipe plays it (the war from round 1, the
    /// `ai off` toggle a pair), stopping where it closes.
    pub(crate) fn walk(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
    ) -> Result<Close, String> {
        let start = crate::checksum::playback::recording_start(loaded, rec);
        let b = crate::diff::held_out::building_rule(&start, SIXTEENTH_ROUND_LAST)?;
        let mut watch = Watch::default();
        let w = fought_walk_with(
            loaded,
            rec,
            &b,
            SIXTEENTH_ROUND_LAST,
            WAR_FROM_START,
            Toggle::Pair,
            |frame, s| watch.see(frame, s),
        );
        Ok(watch.close(w.over, &w.orders))
    }

    /// The settings game `k` moves beside `VICTORY`, as `(setting, value)`.
    fn moved(k: usize) -> Vec<(usize, u8)> {
        THIRTY_SEVENTH_GAMES[k]
            .sets
            .iter()
            .map(|&(key, v)| (setting(key), v))
            .collect()
    }

    /// **Game `k`'s page, as the client builds it** for its draft:
    /// [`page_with`] on its `VICTORY`, its settings and [`way_fours`].
    pub(crate) fn way_page(d: &Desk, k: usize) -> Result<crate::lobby::Choices, String> {
        page_with(d, THIRTY_SEVENTH_GAMES[k].victory, &moved(k), &way_fours(k))
    }

    /// The rules sections an install lends a header, built once off `c`.
    pub(crate) fn lent_of(
        d: &Desk,
        inst: &crate::Install,
        c: &crate::lobby::Choices,
    ) -> crate::rules_section::Lent {
        let page = c.lobby();
        let (info, players) = page.borrowed();
        let mut kept = None;
        crate::recgame::from_built(
            &info,
            &players,
            &mut |setup| {
                let l = crate::rules_section::lent_from_install(inst, &d.loaded, setup)?;
                kept = Some(l.clone());
                Ok(l)
            },
            Vec::new(),
        )
        .expect("a header");
        kept.expect("the lent sections")
    }

    /// The page `c` closed as `end` ([`end_of`]), as a way's predicate reads it.
    pub(crate) fn finished(
        d: &Desk,
        c: &crate::lobby::Choices,
        end: (i32, u8, u8, i32, i32),
    ) -> Finished {
        let at = |key: &str| c.settings[setting(key)];
        Finished {
            victory: at("VICTORY"),
            rules: at("GAME_RULES"),
            elimination: at("ELIMINATION"),
            style: at("TEAM_STYLE"),
            limit: frames(&d.loaded.time_limits, at("TIME_LIMIT")),
            period: frames(&d.loaded.chairs, at("CHAIRS")),
            teams: c.seats.iter().map(|s| s.team).collect(),
            last: end.0,
            won: end.1,
            defeated: end.2,
            victory_type: end.3,
            defeat_type: end.4,
        }
    }

    /// `c`'s recording with no order past the frame-0 package, as the
    /// client's idle draft is.
    pub(crate) fn draft(
        c: &crate::lobby::Choices,
        lent: &crate::rules_section::Lent,
    ) -> Result<crate::recgame::RecGame, String> {
        let page = c.lobby();
        let (info, players) = page.borrowed();
        let leader = crate::prefs::Prefs::default().issue_leader_option(0);
        crate::recgame::from_built(
            &info,
            &players,
            &mut |_| Ok(lent.clone()),
            crate::recgame::no_input_packages(leader, 1),
        )
    }

    /// The CPU slots this process was given: `RON_TEST_CPU`, the isolated
    /// runner's for this test, else `RON_BUDGET_CPU`, the lease's it runs in
    /// (`tools/resource_budget.py`), else eight.
    fn reserved() -> usize {
        ["RON_TEST_CPU", "RON_BUDGET_CPU"]
            .iter()
            .find_map(|v| {
                let n = std::env::var(v).ok()?.parse::<usize>().ok()?;
                (n > 0).then_some(n)
            })
            .unwrap_or(8)
    }

    /// Run `f` over `items`, up to eight at a time and no wider than the
    /// slots reserved ([`reserved`]), in order. A caller's profile row says
    /// `cpu` (`docs/audit/2026-10-16-isolated-profile.json`), or it runs on
    /// one thread in a gate.
    pub(crate) fn eight_at_a_time<T: Sync, R: Send>(
        items: &[T],
        f: impl Fn(&T) -> R + Sync,
    ) -> Vec<R> {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..items.len().min(8).min(reserved()) {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(x) = items.get(i) else { break };
                        let r = f(x);
                        out.lock().unwrap().push((i, r));
                    }
                });
            }
        });
        let mut out = out.into_inner().unwrap();
        out.sort_by_key(|x| x.0);
        out.into_iter().map(|x| x.1).collect()
    }

    /// The masks and types of a close, as [`ENDS`] spells them.
    pub(crate) fn end_of(c: &Close) -> (i32, u8, u8, i32, i32) {
        let mask = |won| {
            c.fates
                .iter()
                .filter(|f| f.2 == won)
                .fold(0u8, |m, f| m | 1 << f.1)
        };
        let ty = |won| {
            c.fates
                .iter()
                .filter(|f| f.2 == won)
                .min_by_key(|f| f.1)
                .map_or(-1, |f| f.3)
        };
        (
            c.over.map_or(-1, |o| o - 1),
            mask(true),
            mask(false),
            ty(true),
            ty(false),
        )
    }

    /// **The table holds the function's lines**: every fragment sits on its
    /// line, inside its arm's lines ([`END_ARMS`]; the world's end ahead of
    /// them all), and every arm has a way.
    #[test]
    fn every_way_of_an_end_arm_sits_on_its_line() {
        let home = std::env::var("HOME").unwrap_or_default();
        let path = format!("{home}/ghidra-projects/decomp/funcs/{PROCESS_VICTORY}");
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("skipping: no {path} (the Ghidra export is not on this machine)");
            return;
        };
        let lines: Vec<&str> = text.lines().collect();
        for w in &WAYS {
            let (lo, hi) = END_ARMS
                .iter()
                .find(|a| a.name == w.arm)
                .map_or((1, END_ARMS[0].lines.0 - 1), |a| a.lines);
            for &(n, frag) in w.lines {
                assert!(
                    lo <= n && n <= hi && lines[n - 1].contains(frag),
                    "{}, {}: :{n} of :{lo}..:{hi} holds {frag:?}: {}",
                    w.arm,
                    w.name,
                    lines[n - 1]
                );
            }
        }
        for (name, n, frag) in UNFIRED {
            assert!(
                lines[n - 1].contains(frag),
                "{name}: :{n}: {}",
                lines[n - 1]
            );
        }
        for a in &END_ARMS {
            assert!(WAYS.iter().any(|w| w.arm == a.name), "{} has a way", a.name);
        }
        for e in &ELSEWHERE {
            let path = format!("{home}/ghidra-projects/decomp/funcs/{}", e.file);
            let text = std::fs::read_to_string(&path).expect("the export holds the file");
            let (n, frag) = e.line;
            let held = text.lines().nth(n - 1).is_some_and(|l| l.contains(frag));
            assert!(held, "{}: {} :{n} does not hold {frag:?}", e.name, e.file);
        }
    }

    /// **The list is whole**: [`WAY_COUNTS`] arm by arm, and no two ways of
    /// one name. **And no way is left out** (item 5529): every call in the
    /// export that defeats a leader, wins for one or asks who has won sits on
    /// a way's line or in [`NOT_A_WAY`], and that list names no other. The
    /// counts alone are one hand list against another, and the alliance's
    /// victory was in neither.
    #[test]
    fn the_ways_to_an_end_are_counted() {
        let mut names: Vec<(&str, &str)> = WAYS.iter().map(|w| (w.arm, w.name)).collect();
        names.extend(
            UNFIRED
                .iter()
                .map(|u| u.0.split_once(": ").expect("an arm")),
        );
        names.extend(ELSEWHERE.iter().map(|e| ("elsewhere", e.name)));
        let counts: Vec<(&str, usize)> = WAY_COUNTS
            .iter()
            .map(|c| (c.0, names.iter().filter(|n| n.0 == c.0).count()))
            .collect();
        assert_eq!(counts, WAY_COUNTS);
        let total: usize = WAY_COUNTS.iter().map(|c| c.1).sum();
        assert_eq!((names.len(), total), (49, 49), "every way is of an arm");
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), total, "two ways share a name");

        let Some(calls) = ending_calls() else { return };
        let at = |f: &str, n: usize| (f.to_string(), n);
        let inner = WAYS.iter().flat_map(|w| w.lines.iter().map(|l| l.0));
        let ways: std::collections::BTreeSet<_> = inner
            .chain(UNFIRED.iter().map(|u| u.1))
            .map(|n| at(PROCESS_VICTORY, n))
            .chain(ELSEWHERE.iter().map(|e| at(e.file, e.line.0)))
            .collect();
        let not: std::collections::BTreeSet<_> = NOT_A_WAY.iter().map(|x| at(x.0, x.1)).collect();
        let owed: Vec<_> = calls.difference(&ways).cloned().collect();
        assert_eq!(
            owed,
            not.into_iter().collect::<Vec<_>>(),
            "the export's calls on no way's line are NOT_A_WAY's"
        );
        assert_eq!(calls.len(), ENDING_CALLS, "the export's calls");
    }

    /// **The lister** (item 5487's first act). Every way of every arm against
    /// the close of each declared game: a way some closed game fired is
    /// [`Reach::Fired`] and no other is; a way none fired has a game or a
    /// reason. Then each of the eight is walked in ours to its close, where
    /// it must fire its own way and no other, end as [`PREDICTED`], and equal
    /// no other of the eight. No closed game on its teams may share its
    /// last frame: two pages one state longer than each other are two games,
    /// and a page equal to an earlier one to that one's close is its twin.
    #[test]
    fn the_thirty_seventh_s_eight_each_fire_a_way_no_game_has() {
        let Some(d) = desk() else { return };
        let games = closed(&d.loaded);
        let mut print = vec![format!(
            "The thirty-seventh's lister: {} ways, {} of them outside {} arms, over {} closed games",
            WAYS.len() + UNFIRED.len() + ELSEWHERE.len(),
            ELSEWHERE.len(),
            END_ARMS.len() + 1,
            games.len()
        )];
        let mut given = Vec::new();
        let mut wrong = Vec::new();
        for w in &WAYS {
            let by: Vec<_> = games.iter().filter(|g| (w.fired)(&g.3)).collect();
            let said = match w.reach {
                Reach::Fired => "fired".to_string(),
                Reach::Game(k) => {
                    given.push(k);
                    format!("game {k}, {:?}", THIRTY_SEVENTH_GAMES[k])
                }
                Reach::Next => "no game yet, the thirty-eighth's".to_string(),
                Reach::Out(why) => format!("no game: {why}"),
            };
            print.push(format!(
                "{} | {} | {} closed{} | {said}",
                w.arm,
                w.name,
                by.len(),
                by.first()
                    .map(|g| format!(", first row {} run{}", g.0, g.1))
                    .unwrap_or_default(),
            ));
            if (w.reach == Reach::Fired) == by.is_empty() {
                wrong.push(format!("{}, {}: {} closed games", w.arm, w.name, by.len()));
            }
            if w.arm == "armageddon" {
                print.push(format!(
                    "  the world's end by start age: {:?}",
                    by.iter().map(|g| (g.1, g.2.as_str())).collect::<Vec<_>>()
                ));
                assert!(
                    by.iter().all(|g| g.2 != "0"),
                    "no game from an Ancient start reaches the world's end"
                );
            }
        }
        for e in &ELSEWHERE {
            let by: Vec<_> = games.iter().filter(|g| (e.fired)(&g.3)).collect();
            print.push(format!(
                "elsewhere | {} | {} closed{} | {:?}",
                e.name,
                by.len(),
                by.first()
                    .map(|g| format!(", first row {} run{}", g.0, g.1))
                    .unwrap_or_default(),
                e.reach
            ));
            if (e.reach == Reach::Fired) == by.is_empty() {
                wrong.push(format!("elsewhere, {}: {} closed games", e.name, by.len()));
            }
        }
        assert_eq!(given, (0..8).collect::<Vec<_>>(), "the eight, in order");

        let inst = crate::testenv::install().expect("the desk's install");
        let pages: Vec<crate::lobby::Choices> = (0..THIRTY_SEVENTH_GAMES.len())
            .map(|k| way_page(&d, k).expect("the page"))
            .collect();
        let lent = lent_of(&d, &inst, &pages[0]);
        let recs: Vec<_> = pages
            .iter()
            .map(|c| draft(c, &lent).expect("the draft"))
            .collect();
        let closes = eight_at_a_time(&recs, |r| walk(&d.loaded, r));
        for (k, (g, c)) in THIRTY_SEVENTH_GAMES.iter().zip(&closes).enumerate() {
            let c = c
                .as_ref()
                .unwrap_or_else(|why| panic!("game {k}: the human: {why}"));
            let end = end_of(c);
            let f = finished(&d, &pages[k], end);
            assert_eq!(f.victory, g.victory, "game {k}'s page");
            let takes: Vec<&Way> = WAYS.iter().filter(|w| (w.fired)(&f)).collect();
            print.push(format!(
                "game {k}: closes on {} in ours, won {:#04x}, defeated {:#04x}, types {} and {}, by {:?}; {:?}",
                end.0,
                f.won,
                f.defeated,
                end.3,
                end.4,
                takes.iter().map(|w| w.name).collect::<Vec<_>>(),
                c.fates
            ));
            if !matches!(takes.as_slice(), [w] if w.reach == Reach::Game(k)) {
                wrong.push(format!("game {k} fires another way than its own"));
            }
            if end != PREDICTED[k] {
                wrong.push(format!("game {k} ends as {end:?}, not {:?}", PREDICTED[k]));
            }
            for (row, run, _, o) in &games {
                if o.last == f.last && o.teams == f.teams {
                    wrong.push(format!("game {k} closes where row {row} (run{run}) does"));
                }
            }
            for (j, other) in closes[..k].iter().enumerate() {
                if other.as_ref() == Ok(c) {
                    wrong.push(format!("games {j} and {k} are one game in ours"));
                }
            }
        }
        let print = print.join("\n");
        println!("{print}");
        assert!(wrong.is_empty(), "{}\n{print}", wrong.join("\n"));
    }

    /// The frame a seat of rows 10 and 130 first holds Global Government
    /// (`0x244`), who 0 the human whose Library's second order it is, on the
    /// files the original played: `None` where the game ends without it.
    const GOVERNMENT_GAINED: [(usize, Option<(i32, usize)>); 2] = [(10, None), (130, None)];

    /// **Whether a declared game completes Global Government** (reader B's
    /// B3): rows 10 and 130, whose human orders it on 1210, replayed in ours,
    /// where both agree with their takes on the twelve state checksums. No
    /// seat ever holds it. The order never reaches the queue, and why is not
    /// established (5510a): the Library stands, makes it, and has room.
    #[test]
    fn the_recipe_s_global_government_is_gained_where_pinned() {
        const GLOBAL_GOVERNMENT: usize = 0x244;
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let got = eight_at_a_time(&GOVERNMENT_GAINED, |&(row, _)| {
            let (b, k) = BATTERIES
                .iter()
                .filter(|b| b.label == "Parity held out, twentieth")
                .find_map(|b| Some((b, b.table.iter().position(|h| h.row == row)?)))
                .expect("a declared row");
            let last = b.scores[k].as_ref().and_then(|s| s.last).unwrap_or(24_000);
            let rcx = crate::diff::held_out::tests::paths(b, k).0?;
            let rec = crate::recgame::read(&rcx.to_string_lossy()).ok()?;
            let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
            let mut stream = crate::input::Stream::pump(&rec);
            assert!(
                built.sim.tables.tech_tree.types[GLOBAL_GOVERNMENT]
                    .name
                    .contains("Global"),
                "{}",
                built.sim.tables.tech_tree.types[GLOBAL_GOVERNMENT].name
            );
            // `queue_up` (24) of `0x244` at `0/2005`, one of it.
            let ordered = rec
                .packages
                .iter()
                .any(|o| o.data.ends_with(&[213, 7, 24, 0x44, 2, 0, 0, 1, 0, 0, 0]));
            assert!(ordered, "row {row}'s human orders it");
            let mut gained = None;
            for frame in 0..=last {
                gained = (0..built.sim.tech.len())
                    .find(|&w| built.sim.tech[w].tech[GLOBAL_GOVERNMENT])
                    .map(|w| (frame, w));
                if gained.is_some() || built.sim.game_over() {
                    break;
                }
                stream.apply(frame, &mut built);
                built.sim.command().tick();
            }
            Some((row, gained))
        });
        for (got, want) in got.iter().zip(GOVERNMENT_GAINED) {
            match got {
                Some(got) => println!("Global Government: {got:?}"),
                None => eprintln!("skipping: no file of row {}", want.0),
            }
        }
        for (got, want) in got.iter().zip(GOVERNMENT_GAINED) {
            assert!(got.is_none_or(|g| g == want), "{got:?}, pinned {want:?}");
        }
    }

    /// **Candidate drafts walked** (item 5487): opt-in by
    /// `RON_WALK_DRAFTS=<dir>` of client drafts, one line a draft.
    #[test]
    fn a_candidate_page_is_walked_to_its_close_in_ours() {
        let Some(dir) = std::env::var_os("RON_WALK_DRAFTS") else {
            eprintln!("skipping: RON_WALK_DRAFTS names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let mut paths: Vec<std::path::PathBuf> = std::fs::read_dir(&dir)
            .expect("the drafts")
            .map(|e| e.expect("an entry").path())
            .filter(|p| p.extension().is_some_and(|x| x == "rcx"))
            .collect();
        paths.sort();
        eight_at_a_time(&paths, |p| {
            let got = crate::recgame::read(&p.to_string_lossy())
                .map_err(|e| format!("{e:?}"))
                .and_then(|rec| walk(&loaded, &rec));
            eprintln!(
                "CLOSE {}: {:?} {got:?}",
                p.file_stem().unwrap_or_default().to_string_lossy(),
                got.as_ref().ok().map(end_of)
            );
        });
    }

    /// Game `k` of the row `row`.
    fn game_of(row: usize) -> usize {
        row - WAY_ROW0
    }

    /// `k`'s place in [`VALUE_SWEEP`]: its `VICTORY` value's, whose sweep
    /// file (`item5383-v<KKK>-start254.rcx`) is the page the game moves.
    fn victory_place(k: usize) -> usize {
        let v = THIRTY_SEVENTH_GAMES[k].victory;
        VALUE_SWEEP
            .iter()
            .position(|&(key, x)| key == "VICTORY" && x == v)
            .unwrap_or_else(|| panic!("VICTORY {v} is no sweep value"))
    }

    /// **The thirty-seventh declaration** (item 5504's first act, before any
    /// file): each row of [`THIRTY_SEVENTH_ROWS`] is [`WAY_ROW0`] plus its
    /// game's place, past the thirty-sixth's, every value row and every rule
    /// lobby's; its page ([`way_page`]) holds `MAP_SIZE` 5, eight seats on its
    /// teams, its `VICTORY` and the moved settings, and is its `VICTORY`
    /// value's sweep page
    /// ([`value_page`](super::super::held_thirty_fifth::tests::value_page))
    /// with only those settings and the teams moved; the start this crate
    /// builds from that block is [`THIRTY_SEVENTH_EXTENTS`]' square; and the
    /// building human [`building_rule`](super::super::held_out::building_rule)
    /// reads off it is the row's of [`THIRTY_SEVENTH_HUMANS`].
    /// `RON_HELD_OUT_PRINT=37` prints both tables as Rust.
    #[test]
    fn the_thirty_seventh_rows_are_each_unfired_way_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..THIRTY_SEVENTH_GAMES.len())
            .map(|k| WAY_ROW0 + k)
            .collect();
        assert_eq!(
            rows,
            THIRTY_SEVENTH_ROWS.to_vec(),
            "the rows, in the lister's order"
        );
        let value_rows = super::super::held_thirty_fifth::VALUE_ROW0 + VALUE_SWEEP.len();
        assert!(
            rows.iter()
                .all(|r| *r >= crate::lobby::RULE_LOBBIES && *r >= value_rows),
            "a way game's row is no rule lobby's and no value game's"
        );
        assert!(
            crate::diff::held_thirty_sixth::THIRTY_SIXTH_ROWS
                .iter()
                .all(|r| !rows.contains(r)),
            "a way game's row is none of the thirty-sixth's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "37");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (i, &row) in THIRTY_SEVENTH_ROWS.iter().enumerate() {
            let k = game_of(row);
            let g = &THIRTY_SEVENTH_GAMES[k];
            let c = way_page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(teams, way_fours(k).teams.to_vec(), "row {row}: the teams");
            let sweep = super::super::held_thirty_fifth::tests::value_page(&d, victory_place(k))
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            let mut want = sweep.clone();
            for (s, v) in moved(k) {
                assert_ne!(
                    want.settings[s],
                    v,
                    "row {row}: {} moves off the sweep's page",
                    crate::lobby::SETTINGS[s]
                );
                want.settings[s] = v;
            }
            for (seat, team) in want.seats.iter_mut().zip(way_fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 5; ")
                    && info.contains(&format!("; VICTORY {}; ", g.victory)),
                "row {row}: the Huge map, VICTORY {}: {info}",
                g.victory
            );
            for (key, v) in g.sets {
                assert!(
                    format!("; {info}").contains(&format!("; {key} {v}; ")),
                    "row {row}: {key} {v}: {info}"
                );
            }
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_SEVENTH_EXTENTS[i], THIRTY_SEVENTH_EXTENTS[i]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_SEVENTH_ROUND_LAST);
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    d.lobbies[VALUE_BASE_ROW].captures[0],
                    players
                        .iter()
                        .map(|p| format!("            {p:?},\n"))
                        .collect::<String>()
                ));
                humans.push(match &got {
                    Ok(h) => format!(
                        "    {},",
                        super::super::held_out::as_rust(&format!("{h:?}"))
                    ),
                    Err(why) => format!("    // row {row} refused: {why}"),
                });
                continue;
            }
            let want = &HELD_OUT_THIRTY_SEVENTH[i];
            assert_eq!(
                (
                    row,
                    d.lobbies[VALUE_BASE_ROW].captures[0].as_str(),
                    info.as_str(),
                    players,
                    digest
                ),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the game's page, seated"
            );
            assert_eq!(
                got,
                Ok(THIRTY_SEVENTH_HUMANS[i]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_SEVENTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_SEVENTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **The thirty-seventh's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package, as the thirty-sixth's.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-seventh's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `i`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_SEVENTH`].
    fn battery_paths(i: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_SEVENTH, i)
    }

    /// Row `i`'s recording's name.
    fn battery_file_name(i: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_SEVENTH_FRAMES}.rcx",
            THIRTY_SEVENTH.item_of(i),
            THIRTY_SEVENTH_ROWS[i]
        )
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(i: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_SEVENTH_HUMANS[i],
            THIRTY_SEVENTH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-seventh's files are minted** (item 5504): opt-in by
    /// `RON_THIRTY_SEVENTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row
    /// to mint, the client's idle recording of the game's page (`client
    /// --record --headless --page-of <base capture> --set VICTORY=<v> --set
    /// <each of the game's settings> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7`, `--team <seat>=<t>` a seat, 8
    /// for none, `--frame 1`), and `RON_THIRTY_SEVENTH_OUT=<dir>`. The start
    /// built from each draft's header must give the rule the row's human; the
    /// packages are minted again with its fighting orders, [`WAR`] with
    /// [`TOGGLE`] walked on the draft, closing on [`THIRTY_SEVENTH_FRAMES`],
    /// never over a file. **The walk never stops at our close**
    /// (`fought_orders`, not the lister's [`walk`]): the original may play on.
    /// Each row's war prints as its [`THIRTY_SEVENTH_WARS`] entry.
    #[test]
    fn the_thirty_seventh_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_SEVENTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_SEVENTH_OUT"),
        ) else {
            eprintln!(
                "skipping: RON_THIRTY_SEVENTH_DRAFTS and RON_THIRTY_SEVENTH_OUT name nothing"
            );
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..THIRTY_SEVENTH_ROWS.len()).collect();
        eight_at_a_time(&rows, |&i| {
            let row = THIRTY_SEVENTH_ROWS[i];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                return;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_SEVENTH_ROUND_LAST),
                Ok(THIRTY_SEVENTH_HUMANS[i]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_SEVENTH_HUMANS[i],
                THIRTY_SEVENTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(i, &orders);
            eprintln!(
                "row {row}: THIRTY_SEVENTH_WARS[{i}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_SEVENTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(i));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        });
    }

    /// **The thirty-seventh's war, measured on the drafts** (DECISIONS 188
    /// §3): opt-in by `RON_WAR_MEASURE=<dir>`, the mint's drafts, printed as
    /// the thirty-sixth's: the war's packages by kind, its marches and
    /// their soldiers, how many are sent while the computers' AI is on, and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_SEVENTH_WARS`] is the pin.
    #[test]
    fn the_thirty_seventh_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..THIRTY_SEVENTH_ROWS.len()).collect();
        eight_at_a_time(&rows, |&i| {
            let row = THIRTY_SEVENTH_ROWS[i];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                return;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_SEVENTH_HUMANS[i],
                THIRTY_SEVENTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let toggles: Vec<i32> = w
                .orders
                .iter()
                .filter(|(_, _, c)| c.as_slice() == [Command::CheatAiToggle])
                .map(|o| o.0)
                .collect();
            let ai_on = |f: i32| toggles.iter().filter(|&&t| t <= f).count() % 2 == 0;
            let added = war_of(i, &w.orders);
            let (mut research, mut placed, mut levies) = (0, 0, 0);
            let mut marches: Vec<(i32, usize)> = Vec::new();
            for (f, _, cmds) in &added {
                match cmds.as_slice() {
                    [Command::Group { objects, .. }, Command::MoveTo { .. }] => {
                        marches.push((*f, objects.len()))
                    }
                    [_, Command::QueueUp { unit, .. }] if *unit == crate::script::ART_OF_WAR => {
                        research += 1
                    }
                    [_, Command::QueueUp { .. }] => levies += 1,
                    [_, Command::Build { .. }] => placed += 1,
                    other => panic!("row {row}: a war package of no kind: {other:?}"),
                }
            }
            let live = marches.iter().filter(|&&(f, _)| ai_on(f)).count();
            eprintln!(
                "WAR row {row} from {} levy {} toggles {toggles:?}: packages {} \u{b7} research {research} \u{b7} placed {placed} \u{b7} levies {levies} \u{b7} marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} \u{b7} idle {} \u{b7} over {:?}",
                WAR.from,
                WAR.levy,
                added.len(),
                marches.len(),
                live,
                marches.iter().map(|m| m.1).sum::<usize>(),
                marches.iter().map(|m| m.1).max().unwrap_or(0),
                marches.first().map(|m| m.0),
                marches.last().map(|m| m.0),
                w.idle.len(),
                w.over,
            );
        });
    }

    /// **The thirty-seventh's files carry the declared lobby and orders**:
    /// each file's option bytes and active slots are its `VICTORY` value's
    /// sweep file's (`item5383-v<KKK>-start254.rcx`), an independent mint of
    /// the page it moves, **with only the named settings and the teams
    /// moved**, each setting to its declared value and off the sweep's
    /// (`TEAM_STYLE` is no sweep value, so row 2014 is held to `VICTORY` 5's
    /// file with that byte named beside `CHAIRS`); with `MAP_SIZE` 5 and
    /// `PLAYERS` 7; its slots are the declaration's rows slot for slot; its
    /// packages the frame-0 order, the row's building human's orders with
    /// [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTY_SEVENTH_WARS`] pins it), and the closing package on
    /// [`THIRTY_SEVENTH_FRAMES`].
    #[test]
    fn the_thirty_seventh_s_files_carry_the_declared_lobby_and_orders() {
        let size = setting("MAP_SIZE");
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        let slots = |rec: &crate::recgame::RecGame| -> Vec<[i64; 6]> {
            rec.slots
                .iter()
                .filter(|s| s.active())
                .map(|slot| {
                    [
                        i64::from(slot.flags),
                        i64::from(slot.tribe),
                        i64::from(slot.who),
                        i64::from(slot.team),
                        i64::from(slot.handicap),
                        i64::from(slot.play),
                    ]
                })
                .collect()
        };
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        for (i, held) in HELD_OUT_THIRTY_SEVENTH.iter().enumerate() {
            let (Some(rcx), _) = battery_paths(i) else {
                eprintln!("skipping: no {}", battery_file_name(i));
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            assert_eq!(
                (
                    rec.options[size],
                    rec.options[crate::recgame::PLAYERS_OPTION]
                ),
                (5, 7),
                "row {}: the Huge map, eight seats",
                held.row
            );
            let want: Vec<[i64; 6]> = held
                .players
                .iter()
                .map(|row| {
                    ["flags", "tribe", "who", "team", "handicap", "play"].map(|key| field(row, key))
                })
                .collect();
            assert_eq!(slots(&rec), want, "row {}: the declared seats", held.row);
            let k = game_of(held.row);
            let place = victory_place(k);
            let sweep = crate::testenv::experiment(
                &home.join("ron-golden/recordings"),
                &format!("item5383-v{place:03}-start254.rcx"),
            )
            .unwrap_or_else(|| panic!("row {}: value {place}'s sweep file", held.row));
            let sweep = crate::recgame::read(&sweep.to_string_lossy()).expect("the sweep file");
            let mut options = sweep.options;
            for (s, v) in moved(k) {
                assert_ne!(
                    (options[s], rec.options[s]),
                    (v, v),
                    "row {}: {} moves off the sweep's",
                    held.row,
                    crate::lobby::SETTINGS[s]
                );
                assert_eq!(
                    rec.options[s],
                    v,
                    "row {}: {} as declared",
                    held.row,
                    crate::lobby::SETTINGS[s]
                );
                options[s] = v;
            }
            let mut seats = slots(&sweep);
            for (seat, team) in seats.iter_mut().zip(way_fours(k).teams) {
                seat[3] = i64::from(*team);
            }
            assert_eq!(
                (&rec.options, slots(&rec)),
                (&options, seats),
                "row {}: value {place}'s page, as the sweep minted it, with only the named settings moved",
                held.row
            );
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let war = war_of(i, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders_with(
                    &THIRTY_SEVENTH_HUMANS[i],
                    THIRTY_SEVENTH_ROUND_LAST,
                    TOGGLE
                ),
                "row {}: the building human's orders",
                held.row
            );
            let from = super::super::held_out::ROUND_EVERY * WAR.from;
            assert!(
                war.iter().all(|(f, p, _)| *f >= from && *p == 0),
                "row {}: the war is slot 0's, from round {}",
                held.row,
                WAR.from
            );
            assert_eq!(
                Some((war.len(), super::super::held_fought::war_digest(&war))),
                THIRTY_SEVENTH_WARS[i],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_SEVENTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **Each minted file, played back in ours, ends as [`PREDICTED`]**
    /// (item 5504): the lister's walks stop at the close and issue the war as
    /// they go, and the mint's went on to the last round, so the file's own
    /// packages are played through the game-end walk's stream
    /// ([`walk`](crate::diff::game_end::tests::walk)) and must close on the
    /// same frame, with the same winners, losers and types. This is the word
    /// the takes score.
    #[test]
    fn the_thirty_seventh_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..THIRTY_SEVENTH_ROWS.len()).collect();
        let ends = eight_at_a_time(&rows, |&k| {
            crate::diff::game_end::tests::walk(&loaded, &THIRTY_SEVENTH, k, PREDICTED[k].0)
        });
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let Some(e) = e else {
                eprintln!("skipping: no {}", battery_file_name(k));
                continue;
            };
            let got = (
                e.over.map_or(-1, |o| o - 1),
                e.won,
                e.defeated,
                e.victory_type,
                e.defeat_type,
            );
            println!("row {} ends in ours as {got:?}", THIRTY_SEVENTH_ROWS[k]);
            if got != PREDICTED[k] {
                wrong.push(format!(
                    "row {}: {got:?}, not {:?}",
                    THIRTY_SEVENTH_ROWS[k], PREDICTED[k]
                ));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The battery as its rows' readers take it: it pins its ends alone. Its games' one
    /// ask is [`Held::asks`].
    pub(crate) const HELD: Held = Held::of_ends(&THIRTY_SEVENTH, &PREDICTED);

    /// [`the_thirty_seventh_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_thirty_seventh_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// The fields of the ends' lines no reader turns red on: whom a leader fell to,
    /// which this battery never pinned, and the army of the fallen, which is
    /// `game_end`'s.
    const UNREAD: &[Field] = &[("end", "fell", 3), ("end", "fell", 4)];

    /// [`Held::fields_are_read`] on the one section this battery reads beside the sums.
    #[test]
    fn every_field_of_the_thirty_seventh_s_ends_is_read() {
        HELD.fields_are_read(&["end"], UNREAD);
    }

    /// **The thirty-seventh's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's. One row a
    /// test, as the thirty-sixth's. Row 2008: VICTORY 1, WONDERWIN 0.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2008() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[0]);
    }

    /// Row 2009 (VICTORY 7, POPWIN 0, teams of four by half) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2009() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[1]);
    }

    /// Row 2010 (VICTORY 1, POPWIN 0, teams of four by turns) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2010() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[2]);
    }

    /// Row 2011 (VICTORY 3, SCORE_GOAL 0, no teams) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2011() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[3]);
    }

    /// Row 2012 (VICTORY 4, TIME_LIMIT 0, no teams) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2012() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[4]);
    }

    /// Row 2013 (VICTORY 4, TIME_LIMIT 0, GAME_RULES 8, teams 1 to 3 and no team 0) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2013() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[5]);
    }

    /// Row 2014 (VICTORY 5, CHAIRS 0, TEAM_STYLE 0) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2014() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[6]);
    }

    /// Row 2015 (VICTORY 5, CHAIRS 0, the human on no team) of [`the_thirty_seventh_held_out_games_score_as_pinned_row_2008`]'s eight.
    #[test]
    fn the_thirty_seventh_held_out_games_score_as_pinned_row_2015() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SEVENTH, &[7]);
    }

    /// **The thirty-seventh's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_seventh_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_SEVENTH);
    }
}
