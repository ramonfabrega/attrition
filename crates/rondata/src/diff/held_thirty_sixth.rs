//! **Parity held out, thirty-sixth** (items 5461 and 5476; DECISIONS 205
//! §2; `docs/RECGAME.md` §207): each end condition under the `VICTORY`
//! that reads it.
//!
//! `GameDaemon::process_victory@00730ef0` reads `SCORE_GOAL` under
//! `VICTORY` 3 alone, `TIME_LIMIT` under 4, `CHAIRS` under 5 and `ECONWIN`
//! under 8. Every game the thirty-five batteries declare holds `VICTORY` 0
//! but one, which holds 9, so the value sweep's values of those four were
//! read by nothing. The thirty-sixth is the games that fire each arm.
//!
//! **The lister** (item 5461): the arms as the function's own lines
//! ([`END_ARMS`]), held against the decompile export, and the eight games
//! the rule derives from them ([`THIRTY_SIXTH_GAMES`]).
//!
//! **The declaration** (item 5476): each game's page is the value sweep's
//! page of its `VICTORY` value with the named settings moved — the arm's
//! own at its entry 0, then `GAME_RULES` 8 where the way names it — and,
//! for the chairs' seat way, the page's teams 0 to 7
//! ([`THIRTY_SIXTH_OWN`]). Declared on the thirty-fifth's recipe: the Huge
//! map, eight seats, to 24,000, the human building and fighting from round
//! 1, the `ai off` toggle a pair. A game's row is no lobby's and no value
//! game's: [`END_ROW0`]` + k`, `k` its place in [`THIRTY_SIXTH_GAMES`].

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The function the lister reads**, under the export's `funcs/`.
pub(crate) const PROCESS_VICTORY: &str = "GameDaemon/process_victory@00730ef0.c";

/// **One way through an arm** to its verdict: the line that decides it,
/// a fragment of that line's text, and what a game sets beside `VICTORY`
/// and the arm's own setting to take it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Way {
    /// What the way is, in a word.
    pub(crate) name: &'static str,
    /// Its line in [`PROCESS_VICTORY`], 1-based.
    pub(crate) line: usize,
    /// A fragment of that line.
    pub(crate) test: &'static str,
    /// The settings beside `VICTORY` and the arm's own that take it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams 0 to 7 ([`THIRTY_SIXTH_OWN`]), where the recipe's
    /// are four of two.
    pub(crate) own_teams: bool,
}

/// **One end arm of `process_victory`**: the `VICTORY` values its gate
/// admits, its lines, what it reads, and its ways.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EndArm {
    /// The arm, in a word.
    pub(crate) name: &'static str,
    /// The gate's first line (the `victory` load or the test itself);
    /// the gate's compares sit on it and the line after.
    pub(crate) gate: usize,
    /// The `VICTORY` values the gate admits.
    pub(crate) victory: &'static [u8],
    /// The arm's lines, first to last, inclusive.
    pub(crate) lines: (usize, usize),
    /// The fragment that is the arm's read of its setting: a field of
    /// `GameInfo`, or the call that reads it.
    pub(crate) reads: &'static str,
    /// The lobby's key for that setting.
    pub(crate) setting: &'static str,
    /// The ways to the arm's verdict.
    pub(crate) ways: &'static [Way],
}

/// **`process_victory`'s six end arms**, in the function's order, each at
/// its lines in [`PROCESS_VICTORY`] (DECISIONS 205 §2, read by the pass;
/// held by the lister). The wonder arm reads `WONDERWIN` in
/// `Game::wonder_winning` (`:40`, `_s_0.wonderwin`); the territory arm's
/// `popwin` at `:254`. The time arm's two ways split at `:536` on
/// `game_rules` 8 (team 0 wins at the limit) against the best team score
/// at `:566`; the chairs arm's at `:631`, the seat's defeat when
/// `team_style` is 0, 8 or 11 or the smallest team holds fewer than two
/// (`:659`), else a defeat a team (`:698`).
pub(crate) const END_ARMS: [EndArm; 6] = [
    EndArm {
        name: "wonder",
        gate: 78,
        victory: &[0, 1, 6],
        lines: (78, 247),
        reads: "Game::wonder_winning(",
        setting: "WONDERWIN",
        ways: &[Way {
            name: "the wonder points",
            line: 234,
            test: "Leader::victory(pLVar16->list,1,iVar6)",
            sets: &[],
            own_teams: false,
        }],
    },
    EndArm {
        name: "territory",
        gate: 249,
        victory: &[7, 0, 1],
        lines: (249, 435),
        reads: "_s_0.popwin",
        setting: "POPWIN",
        ways: &[Way {
            name: "the land held",
            line: 433,
            test: "Leader::victory((Leader *)pGVar12[0x124d].on_team,2,",
            sets: &[],
            own_teams: false,
        }],
    },
    EndArm {
        name: "score",
        gate: 438,
        victory: &[3],
        lines: (438, 459),
        reads: "_s_0.score_goal",
        setting: "SCORE_GOAL",
        ways: &[Way {
            name: "the goal",
            line: 457,
            test: "Leader::victory(leaders.list + local_2c,4,0)",
            sets: &[],
            own_teams: false,
        }],
    },
    EndArm {
        name: "time limit",
        gate: 461,
        victory: &[4],
        lines: (461, 569),
        reads: "_s_0.time_limit",
        setting: "TIME_LIMIT",
        ways: &[
            Way {
                name: "the best team score at the limit",
                line: 566,
                test: "Leader::victory(leaders.list + (int)pLVar16,6,0)",
                sets: &[],
                own_teams: false,
            },
            Way {
                name: "team 0 at the limit under GAME_RULES 8",
                line: 536,
                test: "else if ((pGVar12->info).field6_0x18._s_0.game_rules == '\\b')",
                sets: &[("GAME_RULES", 8)],
                own_teams: false,
            },
        ],
    },
    EndArm {
        name: "chairs",
        gate: 571,
        victory: &[5],
        lines: (571, 703),
        reads: "_s_0.chairs",
        setting: "CHAIRS",
        ways: &[
            Way {
                name: "the lowest score of each team",
                line: 698,
                test: "Leader::defeat(leaders.list + iVar6,4,-1,0)",
                sets: &[],
                own_teams: false,
            },
            Way {
                name: "the lowest score of all the live seats",
                line: 659,
                test: "Leader::defeat(leaders.list + (int)local_30,4,-1,0)",
                sets: &[],
                own_teams: true,
            },
        ],
    },
    EndArm {
        name: "economy",
        gate: 705,
        victory: &[8],
        lines: (705, 726),
        reads: "_s_0.econwin",
        setting: "ECONWIN",
        ways: &[Way {
            name: "the income",
            line: 724,
            test: "Leader::victory(leaders.list + (int)pLVar16,5,0)",
            sets: &[],
            own_teams: false,
        }],
    },
];

/// **One game of the thirty-sixth, as the lister derives it**: its
/// `VICTORY`, the settings it sets beside it (the arm's own at its entry 0
/// first, then the way's), and whether its page takes teams 0 to 7.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EndGame {
    pub(crate) victory: u8,
    pub(crate) sets: &'static [(&'static str, u8)],
    pub(crate) own_teams: bool,
}

/// **The thirty-sixth's eight, in the order the lister derives them**
/// (item 5461; DECISIONS 205 §2): each `VICTORY` value no declared game
/// holds whose arms differ from every held value's, by value; each arm it
/// admits, in [`END_ARMS`]' order; each way, in the arm's order. The
/// arm's setting sits at its entry 0, the least of its `rules.xml`
/// category.
pub(crate) const THIRTY_SIXTH_GAMES: [EndGame; 8] = [
    EndGame {
        victory: 3,
        sets: &[("SCORE_GOAL", 0)],
        own_teams: false,
    },
    EndGame {
        victory: 4,
        sets: &[("TIME_LIMIT", 0)],
        own_teams: false,
    },
    EndGame {
        victory: 4,
        sets: &[("TIME_LIMIT", 0), ("GAME_RULES", 8)],
        own_teams: false,
    },
    EndGame {
        victory: 5,
        sets: &[("CHAIRS", 0)],
        own_teams: false,
    },
    EndGame {
        victory: 5,
        sets: &[("CHAIRS", 0)],
        own_teams: true,
    },
    EndGame {
        victory: 6,
        sets: &[("WONDERWIN", 0)],
        own_teams: false,
    },
    EndGame {
        victory: 7,
        sets: &[("POPWIN", 0)],
        own_teams: false,
    },
    EndGame {
        victory: 8,
        sets: &[("ECONWIN", 0)],
        own_teams: false,
    },
];

/// **An end game's row is `END_ROW0 + k`**, `k` its place in
/// [`THIRTY_SIXTH_GAMES`] (item 5476). Each game sets two or three
/// settings on one base page, so it is no sweep value and takes no
/// [`VALUE_ROW0`](super::held_thirty_fifth::VALUE_ROW0) row: its base sits
/// past every value row (`1000 + k` for the 170 values) and every rule
/// lobby's ([`RULE_LOBBIES`](crate::lobby::RULE_LOBBIES)). The row names a
/// game's file (`item5476-row<RRRR>-24000.rcx`), its take's tag and its
/// pin, and what `held_out`'s row rule test keys on.
pub(crate) const END_ROW0: usize = 2000;

/// **The thirty-sixth's rows**: [`END_ROW0`] plus each game's place in
/// [`THIRTY_SIXTH_GAMES`], in the lister's order.
pub(crate) const THIRTY_SIXTH_ROWS: [usize; 8] = [2000, 2001, 2002, 2003, 2004, 2005, 2006, 2007];

/// The thirty-sixth battery's label, which the lister's [`tests::before`]
/// stops at.
pub(crate) const THIRTY_SIXTH_LABEL: &str = "Parity held out, thirty-sixth";

/// **The thirty-sixth's additions are the eighteenth's**, as the
/// thirty-fifth's and the value sweep's: the Huge map (`MAP_SIZE` 5), the
/// six nations item 5100's Huge lobbies add, four teams of two by place.
pub(crate) const THIRTY_SIXTH_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The chairs' seat way's additions** (`process_victory:631`, the
/// smallest team under two): [`THIRTY_SIXTH_EIGHTS`]' size and nations, and
/// the page's teams 0 to 7 in seat order (`--team i=i`; `NO_TEAM` is 8).
///
/// **That is not every seat its own team, in the original or in ours**
/// (item 5486, `docs/RECGAME.md` §211). `Game::init_teams@0058ae70` counts
/// teams 0 to 3 alone (`:140`) and deals the seat on team 5 one of them
/// (`:431`-`:516`), so the game is four teams with seat 5 dealt to one,
/// team 3 here, and seats 4, 6 and 7 on none. The seat way is reached by
/// the teams of one, never by `on_team[4..=7]`, which nothing raises.
pub(crate) const THIRTY_SIXTH_OWN: Fours = Fours {
    size: 5,
    tribes: EIGHTEENTH_EIGHTS.tribes,
    teams: &[0, 1, 2, 3, 4, 5, 6, 7],
};

/// **The extent each row builds at**, row for row with
/// [`THIRTY_SIXTH_ROWS`]: the Huge `mapsizes` row, 90 by 90.
const THIRTY_SIXTH_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirty-sixth's recordings close on frame 24,000**, as the
/// thirty-fifth's.
pub(crate) const THIRTY_SIXTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-sixth's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_SIXTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirty-sixth's rows, as declared** (item 5476, before any file):
/// each game's page ([`tests::end_page`]), printed by
/// `RON_HELD_OUT_PRINT=36`. Each is played to [`THIRTY_SIXTH_FRAMES`] by
/// its fighting human as `run2841` plus its place.
pub(crate) const HELD_OUT_THIRTY_SIXTH: [HeldOut; 8] = [
    HeldOut {
        row: 2000,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 3; WONDERWIN 5; SCORE_GOAL 0; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x0404323ad9f4d590,
    },
    HeldOut {
        row: 2001,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 4; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 0; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x31917338fecb6970,
    },
    HeldOut {
        row: 2002,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 8; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 4; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 0; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xbd3ba377aaf9daa5,
    },
    HeldOut {
        row: 2003,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 5; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 0; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x7adbf31aec2c87a1,
    },
    HeldOut {
        row: 2004,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 5; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 0; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 2; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 3; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 4; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 5; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 6; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 7; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x4604a487128e82e5,
    },
    HeldOut {
        row: 2005,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 6; WONDERWIN 0; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5997578672a21c50,
    },
    HeldOut {
        row: 2006,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 7; WONDERWIN 5; SCORE_GOAL 4; POPWIN 0; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x8e991047759b50f8,
    },
    HeldOut {
        row: 2007,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 8; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 0; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x996b6edd56d45e69,
    },
];

/// **The thirty-sixth's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_SIXTH`].
pub(crate) const THIRTY_SIXTH_HUMANS: [Builds; 8] = [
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
            Some((418, sim::Pos { x: 48672, y: 480 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 51168, y: 2592 })),
            Some((423, sim::Pos { x: 51360, y: 672 })),
            Some((424, sim::Pos { x: 50208, y: 3744 })),
            Some((425, sim::Pos { x: 51168, y: 3552 })),
            Some((427, sim::Pos { x: 48096, y: 2400 })),
            Some((428, sim::Pos { x: 48864, y: 3552 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 47712, y: 480 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((437, sim::Pos { x: 47904, y: 3360 })),
            Some((438, sim::Pos { x: 52128, y: 3552 })),
            Some((439, sim::Pos { x: 52128, y: 1632 })),
            Some((522, sim::Pos { x: 47136, y: 2400 })),
            Some((437, sim::Pos { x: 48864, y: 4512 })),
            Some((438, sim::Pos { x: 53280, y: 864 })),
            Some((439, sim::Pos { x: 51168, y: 4512 })),
            Some((523, sim::Pos { x: 46752, y: 1440 })),
            Some((531, sim::Pos { x: 48096, y: 6048 })),
            Some((531, sim::Pos { x: 51936, y: 6048 })),
            Some((520, sim::Pos { x: 47904, y: 4320 })),
            Some((524, sim::Pos { x: 46752, y: 480 })),
            Some((531, sim::Pos { x: 47136, y: 5856 })),
            Some((531, sim::Pos { x: 45792, y: 5472 })),
            Some((534, sim::Pos { x: 46944, y: 3360 })),
            Some((534, sim::Pos { x: 52128, y: 4512 })),
            Some((534, sim::Pos { x: 45792, y: 1632 })),
            Some((418, sim::Pos { x: 49824, y: 5472 })),
            Some((418, sim::Pos { x: 50784, y: 5472 })),
            Some((418, sim::Pos { x: 53088, y: 4320 })),
            Some((418, sim::Pos { x: 45984, y: 2592 })),
            Some((418, sim::Pos { x: 45792, y: 672 })),
            Some((418, sim::Pos { x: 53088, y: 5280 })),
            Some((418, sim::Pos { x: 54048, y: 4512 })),
            Some((418, sim::Pos { x: 52896, y: 6240 })),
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
            Some((2005, 552)),
            Some((2005, 553)),
            Some((2005, 545)),
            Some((2005, 554)),
            Some((2005, 555)),
            Some((2005, 556)),
            Some((2005, 557)),
            Some((2005, 546)),
            Some((2005, 559)),
            Some((2005, 560)),
            Some((2005, 561)),
            Some((2005, 562)),
            Some((2005, 547)),
            Some((2005, 563)),
            Some((2005, 564)),
            Some((2005, 566)),
            Some((2005, 567)),
            Some((2005, 548)),
            Some((2005, 568)),
            Some((2005, 569)),
            Some((2005, 570)),
            Some((2005, 571)),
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
];

/// **The war each row's file carries** (item 5476), row for row with
/// [`THIRTY_SIXTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the mint's
/// walk (item 5476's drafts of 2026-12-21) and held against each file.
/// Rows 2000, 2001, 2003 and 2006 walk one war, the thirty-fifth's row
/// 1021's: our walk reads none of their arms (`SCORE_GOAL`, `TIME_LIMIT`,
/// `CHAIRS`, `POPWIN`), and it is over on 17,053 in ours. Row 2002
/// (`GAME_RULES` 8, Barbarians at the Gates: team 0 starts with double
/// resources an age ahead, so it is another game than row 2001's from its
/// first state, not at the limit alone; `docs/RECGAME.md` §207, item 5489)
/// walks the largest and is never over in our walk. That
/// was the mint's walk: since item 5485 ours reads `TIME_LIMIT`, and rows
/// 2001 and 2002 are over on 13,501, their packages past it unread.
pub(crate) const THIRTY_SIXTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 2000
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 2001
    Some((166, 0x1d2dea946d290bae)), // row 2002
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 2003
    Some((92, 0xbea3a244517a6175)),  // row 2004
    Some((125, 0x67dc179c45c0b283)), // row 2005
    Some((85, 0x94d8de7d2bf0ae5e)),  // row 2006
    Some((85, 0xfdc748da349afefe)),  // row 2007
];

/// **The thirty-sixth's pins**, row for row with [`THIRTY_SIXTH_ROWS`]:
/// `None` while a row is untaken (item 5476's declaration; the takes are
/// the pass's). The `// runNNNN: row R` line over each entry is what
/// `pin_found.py` and `repin_held.py` key on.
pub(crate) const THIRTY_SIXTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2841: row 2000
    Some(super::held_out::FirstScore {
        last: Some(5316),
        found: super::held_out::Score {
            states: 5317,
            agreed: [
                5317, 5317, 5317, 5317, 5317, 5317, 5317, 5317, 5317, 5317, 5317, 5317,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2842: row 2001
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
    // run2843: row 2002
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
    // run2844: row 2003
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
    // run2845: row 2004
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
    // run2846: row 2005
    Some(super::held_out::FirstScore {
        last: Some(20453),
        found: super::held_out::Score {
            states: 20454,
            agreed: [
                20454, 20454, 20454, 20454, 20454, 20454, 20454, 20454, 20454, 20454, 20454, 20454,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2847: row 2006
    Some(super::held_out::FirstScore {
        last: Some(17052),
        found: super::held_out::Score {
            states: 17053,
            agreed: [
                17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053, 17053,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2848: row 2007
    Some(super::held_out::FirstScore {
        last: Some(8481),
        found: super::held_out::Score {
            states: 8482,
            agreed: [
                8482, 8482, 8482, 8482, 8482, 8482, 8482, 8482, 8482, 8482, 8482, 8482,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The thirty-sixth's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_SIXTH_SCORES`] alone. **Computed from its
/// declaration** (DECISIONS 184 §4).
pub(crate) const THIRTY_SIXTH_LINE: (usize, usize) = super::held_out::line_of(&THIRTY_SIXTH_SCORES);

/// **The thirty-sixth battery** (item 5476; DECISIONS 205 §2), a `Battery`
/// from its declaration, so the fold, the seam walk, the game-end walk, the
/// as-found strata, the open line and `tools/repin_held.py` read it as they
/// read the thirty-five. Row `k` is `run2841 + k`, each reserved until the
/// pass takes it (DECISIONS 191 §1).
pub(crate) const THIRTY_SIXTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_SIXTH_LABEL,
    item: 5476,
    run: 2841,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_SIXTH,
    scores: &THIRTY_SIXTH_SCORES,
    scores_name: "THIRTY_SIXTH_SCORES",
    line: THIRTY_SIXTH_LINE,
    frames: THIRTY_SIXTH_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fourth::{VALUE_BASE_OWN, VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_second::tests::{read_declared, settings};
    use std::collections::BTreeSet;

    /// **The batteries the thirty-sixth's lister counts: the 35 before
    /// it**, as each lister before counts those before its own battery.
    pub(crate) fn before() -> &'static [&'static crate::diff::held_out::Battery] {
        let k = BATTERIES
            .iter()
            .position(|b| b.label == THIRTY_SIXTH_LABEL)
            .unwrap_or(BATTERIES.len());
        &BATTERIES[..k]
    }

    /// A game as the lister derives it: `VICTORY`, the settings beside it,
    /// the page's teams 0 to 7.
    type Derived = (u8, Vec<(&'static str, u8)>, bool);

    /// A C character literal's value as the decompiler spells one:
    /// `'\0'`, `'\a'`, `'\b'`, `'\v'`, `'\x06'`.
    fn char_value(lit: &str) -> Option<u8> {
        match lit {
            "\\0" => Some(0),
            "\\a" => Some(7),
            "\\b" => Some(8),
            "\\t" => Some(9),
            "\\n" => Some(10),
            "\\v" => Some(11),
            _ => {
                let hex = lit.strip_prefix("\\x")?;
                u8::from_str_radix(hex, 16).ok()
            }
        }
    }

    /// Every `== '<c>'` compare on `text`, as values.
    fn compares(text: &str) -> BTreeSet<u8> {
        text.split("== '")
            .skip(1)
            .filter_map(|rest| char_value(rest.split('\'').next()?))
            .collect()
    }

    /// The arms of [`END_ARMS`] whose gate admits `v`, by index.
    fn arms_of(v: u8) -> Vec<usize> {
        (0..END_ARMS.len())
            .filter(|&a| END_ARMS[a].victory.contains(&v))
            .collect()
    }

    /// **The lister** (item 5461's first act; DECISIONS 205 §2).
    ///
    /// First the table: in the export's `process_victory`, each arm's gate
    /// compares `victory` against exactly its values; the arms run in
    /// order and do not overlap; every line that reads an arm's setting
    /// sits inside that arm, so a setting is read under no other
    /// `VICTORY`; every other `victory` compare sits inside an arm that
    /// admits the value it tests; each way's line holds its test.
    ///
    /// Then the eight: over the `VICTORY` values the value sweep offers
    /// with the base page's 0, a value is a candidate when no declared game
    /// holds it, its gates admit an arm, and its arms are no held value's
    /// arms. Each candidate's arms give a game a way, the arm's setting at
    /// entry 0. The print names every value's verdict and every game.
    #[test]
    fn the_thirty_sixth_s_eight_are_each_end_arm_under_its_own_victory() {
        let home = std::env::var("HOME").unwrap_or_default();
        let path = format!("{home}/ghidra-projects/decomp/funcs/{PROCESS_VICTORY}");
        let Ok(text) = std::fs::read_to_string(&path) else {
            eprintln!("skipping: no {path} (the Ghidra export is not on this machine)");
            return;
        };
        let lines: Vec<&str> = text.lines().collect();
        let line = |n: usize| lines.get(n - 1).copied().unwrap_or("");
        assert!(
            line(1).contains("GameDaemon::process_victory  @ 00730ef0"),
            "the export's header: {}",
            line(1)
        );
        let mut last = 0;
        for arm in &END_ARMS {
            let (lo, hi) = arm.lines;
            assert!(
                last < lo && lo == arm.gate && lo <= hi,
                "{}: the arms run in order",
                arm.name
            );
            last = hi;
            let gate = format!("{} {}", line(arm.gate), line(arm.gate + 1));
            let want: BTreeSet<u8> = arm.victory.iter().copied().collect();
            assert!(
                gate.contains("_s_0.victory") || line(arm.gate - 1).contains("_s_0.victory"),
                "{}: :{} loads victory: {gate}",
                arm.name,
                arm.gate
            );
            assert_eq!(
                compares(&gate),
                want,
                "{}: the gate at :{}",
                arm.name,
                arm.gate
            );
            let reads: Vec<usize> = (1..=lines.len())
                .filter(|&n| line(n).contains(arm.reads))
                .collect();
            assert!(!reads.is_empty(), "{}: {} is read", arm.name, arm.reads);
            assert!(
                reads.iter().all(|&n| lo <= n && n <= hi),
                "{}: {} is read at {reads:?}, outside :{lo}..:{hi}",
                arm.name,
                arm.reads
            );
            for way in arm.ways {
                assert!(
                    lo <= way.line && way.line <= hi && line(way.line).contains(way.test),
                    "{}: {} at :{} holds {:?}: {}",
                    arm.name,
                    way.name,
                    way.line,
                    way.test,
                    line(way.line)
                );
            }
        }
        for n in 1..=lines.len() {
            if !line(n).contains("_s_0.victory") || END_ARMS.iter().any(|a| a.gate == n) {
                continue;
            }
            let tested = compares(line(n));
            let inside = END_ARMS
                .iter()
                .find(|a| a.lines.0 <= n && n <= a.lines.1)
                .unwrap_or_else(|| panic!(":{n} tests victory outside every arm: {}", line(n)));
            assert!(
                !tested.is_empty() && tested.iter().all(|v| inside.victory.contains(v)),
                ":{n} tests {tested:?} inside the {} arm, which admits {:?}",
                inside.name,
                inside.victory
            );
        }

        let mut held: BTreeSet<u8> = BTreeSet::new();
        let mut games = 0;
        for b in before() {
            for h in b.table {
                games += 1;
                for (key, v) in settings(&read_declared(h.info, h.players)) {
                    if key == "VICTORY" {
                        held.insert(v.parse().expect("a VICTORY value"));
                    }
                }
            }
        }
        let offered: BTreeSet<u8> = std::iter::once(0)
            .chain(
                VALUE_SWEEP
                    .iter()
                    .filter(|(k, _)| *k == "VICTORY")
                    .map(|(_, v)| *v),
            )
            .collect();
        let held_arms: BTreeSet<Vec<usize>> = held.iter().map(|&v| arms_of(v)).collect();
        let mut print = vec![format!(
            "The thirty-sixth's lister: {games} games over {} batteries hold VICTORY {held:?}; the sweep offers {offered:?}",
            before().len()
        )];
        let mut derived: Vec<Derived> = Vec::new();
        for &v in &offered {
            let arms = arms_of(v);
            let names: Vec<&str> = arms.iter().map(|&a| END_ARMS[a].name).collect();
            let verdict = if held.contains(&v) {
                "held".to_string()
            } else if arms.is_empty() {
                "no arm reads a setting under it".to_string()
            } else if held_arms.contains(&arms) {
                "its arms are a held value's".to_string()
            } else {
                let mut out = Vec::new();
                for &a in &arms {
                    let arm = &END_ARMS[a];
                    for way in arm.ways {
                        let mut sets = vec![(arm.setting, 0u8)];
                        sets.extend_from_slice(way.sets);
                        out.push(format!(
                            "{} {} ({}, :{}){}",
                            arm.setting,
                            0,
                            way.name,
                            way.line,
                            way.sets
                                .iter()
                                .map(|(k, x)| format!(" with {k} {x}"))
                                .chain(
                                    way.own_teams
                                        .then(|| " with the page's teams 0 to 7".to_string())
                                )
                                .collect::<String>()
                        ));
                        derived.push((v, sets, way.own_teams));
                    }
                }
                out.join("; ")
            };
            print.push(format!("VICTORY {v} ({}): {verdict}", names.join(", ")));
        }
        let print = print.join("\n");
        println!("{print}");
        let want: Vec<Derived> = THIRTY_SIXTH_GAMES
            .iter()
            .map(|g| (g.victory, g.sets.to_vec(), g.own_teams))
            .collect();
        assert_eq!(derived, want, "the eight the lister derives\n{print}");
    }

    /// Game `k` of the row `row`.
    fn game_of(row: usize) -> usize {
        row - END_ROW0
    }

    /// `k`'s place in [`VALUE_SWEEP`]: its `VICTORY` value's, whose sweep
    /// file (`item5383-v<KKK>-start254.rcx`) is the page the game moves.
    fn victory_place(k: usize) -> usize {
        let v = THIRTY_SIXTH_GAMES[k].victory;
        VALUE_SWEEP
            .iter()
            .position(|&(key, x)| key == "VICTORY" && x == v)
            .unwrap_or_else(|| panic!("VICTORY {v} is no sweep value"))
    }

    /// A setting's index in [`crate::lobby::SETTINGS`], which is its
    /// option's in a recording.
    pub(crate) fn setting(key: &str) -> usize {
        crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == key)
            .unwrap_or_else(|| panic!("{key} is no setting"))
    }

    /// **The settings game `k` moves off its `VICTORY` value's sweep
    /// page**, as `(setting, value)`: the arm's own at entry 0, then the
    /// way's.
    fn moved(k: usize) -> Vec<(usize, u8)> {
        THIRTY_SIXTH_GAMES[k]
            .sets
            .iter()
            .map(|&(key, v)| (setting(key), v))
            .collect()
    }

    /// Game `k`'s additions: [`THIRTY_SIXTH_OWN`] on the chairs' seat way,
    /// else [`THIRTY_SIXTH_EIGHTS`].
    fn fours(k: usize) -> &'static Fours {
        if THIRTY_SIXTH_GAMES[k].own_teams {
            &THIRTY_SIXTH_OWN
        } else {
            &THIRTY_SIXTH_EIGHTS
        }
    }

    /// **Game `k`'s page, as the client builds it** for its draft
    /// (`crates/client/src/main.rs`, `--page-of`): the sweep's base row's
    /// events, then each `--set` (`VICTORY`, the arm's setting at 0, then
    /// `GAME_RULES` 8 where named, before the Huge size, as the sweep set
    /// its value), the `--seat` additions, and the `--team`s last (`i=i`
    /// on the seat way). Our `Event::Set` applies no preset, so the order
    /// is the client's.
    pub(crate) fn end_page(d: &Desk, k: usize) -> Result<crate::lobby::Choices, String> {
        page_with(d, THIRTY_SIXTH_GAMES[k].victory, &moved(k), fours(k))
    }

    /// The sweep's base page with `VICTORY` at `victory`, then `sets` moved,
    /// then `fours`' size, nations and teams: [`end_page`]'s events, which
    /// the thirty-seventh's lister builds its pages with too (item 5487).
    pub(crate) fn page_with(
        d: &Desk,
        victory: u8,
        sets: &[(usize, u8)],
        fours: &Fours,
    ) -> Result<crate::lobby::Choices, String> {
        use crate::lobby::Event;
        let lobby = crate::lobby::Lobby::parse(&d.lobbies[VALUE_BASE_ROW].block)
            .ok_or("the base row's block")?;
        let mut c = crate::lobby::Choices::blank();
        for e in crate::lobby::events_for(&lobby, &d.roster) {
            c.apply(&e, &d.roster)?;
        }
        if c.seats.len() != VALUE_BASE_OWN {
            return Err(format!("{} seats on the base page", c.seats.len()));
        }
        let mut events = vec![Event::Set {
            setting: setting("VICTORY"),
            value: victory,
        }];
        events.extend(
            sets.iter()
                .map(|&(setting, value)| Event::Set { setting, value }),
        );
        events.extend(fours.events(c.seats.len()));
        for e in events {
            c.apply(&e, &d.roster)
                .map_err(|why| format!("{e:?}: {why}"))?;
        }
        Ok(c)
    }

    /// **The thirty-sixth declaration** (item 5476's first act, before any
    /// file): each row of [`THIRTY_SIXTH_ROWS`] is [`END_ROW0`] plus its
    /// game's place, past every value row and every rule lobby's; its page
    /// ([`end_page`]) holds `MAP_SIZE` 5, eight seats on its teams, its
    /// `VICTORY` and the moved settings, and is its `VICTORY` value's sweep
    /// page ([`value_page`](super::super::held_thirty_fifth::tests::value_page))
    /// with only those settings and, on the seat way, the teams moved; the
    /// start this crate builds from that block is
    /// [`THIRTY_SIXTH_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off it
    /// is the row's of [`THIRTY_SIXTH_HUMANS`]. `RON_HELD_OUT_PRINT=36`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_sixth_rows_are_each_end_arm_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..THIRTY_SIXTH_GAMES.len())
            .map(|k| END_ROW0 + k)
            .collect();
        assert_eq!(
            rows,
            THIRTY_SIXTH_ROWS.to_vec(),
            "the rows, in the lister's order"
        );
        let value_rows = super::super::held_thirty_fifth::VALUE_ROW0 + VALUE_SWEEP.len();
        assert!(
            rows.iter()
                .all(|r| *r >= crate::lobby::RULE_LOBBIES && *r >= value_rows),
            "an end game's row is no rule lobby's and no value game's"
        );
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "36");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (i, &row) in THIRTY_SIXTH_ROWS.iter().enumerate() {
            let k = game_of(row);
            let g = &THIRTY_SIXTH_GAMES[k];
            let c = end_page(&d, k).unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(teams, fours(k).teams.to_vec(), "row {row}: the teams");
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
            for (seat, team) in want.seats.iter_mut().zip(fours(k).teams) {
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
                    info.contains(&format!("; {key} {v}; ")),
                    "row {row}: {key} {v}: {info}"
                );
            }
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_SIXTH_EXTENTS[i], THIRTY_SIXTH_EXTENTS[i]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_SIXTH_ROUND_LAST);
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
            let want = &HELD_OUT_THIRTY_SIXTH[i];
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
                Ok(THIRTY_SIXTH_HUMANS[i]),
                "row {row}: the human the rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_SIXTH: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_SIXTH_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **The thirty-sixth's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package, as the thirty-fifth's.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-sixth's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `i`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_SIXTH`].
    fn battery_paths(i: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_SIXTH, i)
    }

    /// Row `i`'s recording's name.
    fn battery_file_name(i: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_SIXTH_FRAMES}.rcx",
            THIRTY_SIXTH.item_of(i),
            THIRTY_SIXTH_ROWS[i]
        )
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(i: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_SIXTH_HUMANS[i],
            THIRTY_SIXTH_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-sixth's files are minted** (item 5476): opt-in by
    /// `RON_THIRTY_SIXTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row
    /// to mint, the client's idle recording of the game's page (`client
    /// --record --headless --page-of <base capture> --set VICTORY=<v> --set
    /// <the arm's setting>=0 [--set GAME_RULES=8] --set MAP_SIZE=5 --seat 20
    /// --seat 21 --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team
    /// 1=1 --team 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team
    /// 7=3 --frame 1`, the seat way's teams `i=i`), and
    /// `RON_THIRTY_SIXTH_OUT=<dir>`. The start built from each draft's
    /// header must give the rule the row's human; the packages are minted
    /// again with its fighting orders, [`WAR`] with [`TOGGLE`] walked on the
    /// draft, closing on [`THIRTY_SIXTH_FRAMES`], never over a file. Each
    /// row's war prints as its [`THIRTY_SIXTH_WARS`] entry.
    #[test]
    fn the_thirty_sixth_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_SIXTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_SIXTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_SIXTH_DRAFTS and RON_THIRTY_SIXTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (i, &row) in THIRTY_SIXTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_SIXTH_ROUND_LAST),
                Ok(THIRTY_SIXTH_HUMANS[i]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_SIXTH_HUMANS[i],
                THIRTY_SIXTH_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(i, &orders);
            eprintln!(
                "row {row}: THIRTY_SIXTH_WARS[{i}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_SIXTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(i));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirty-sixth's war, measured on the drafts** (DECISIONS 188
    /// §3): opt-in by `RON_WAR_MEASURE=<dir>`, the mint's drafts, printed as
    /// the thirty-fifth's: the war's packages by kind, its marches and
    /// their soldiers, how many are sent while the computers' AI is on, and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_SIXTH_WARS`] is the pin.
    #[test]
    fn the_thirty_sixth_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (i, &row) in THIRTY_SIXTH_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_SIXTH_HUMANS[i],
                THIRTY_SIXTH_ROUND_LAST,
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
        }
    }

    /// **The thirty-sixth's files carry the declared lobby and orders**:
    /// each file's option bytes and active slots are its `VICTORY` value's
    /// sweep file's (`item5383-v<KKK>-start254.rcx`, whole to state 254 as
    /// found), an independent mint of the page it moves, **with only the
    /// named settings moved** — each to its declared value and off the
    /// sweep's — and, on the seat way, each slot's team its own; with
    /// `MAP_SIZE` 5 and `PLAYERS` 7; its slots are the declaration's rows
    /// slot for slot; its packages the frame-0 order, the row's building
    /// human's orders with [`TOGGLE`]'s pair, its war (slot 0's, from round
    /// 1, as [`THIRTY_SIXTH_WARS`] pins it), and the closing package on
    /// [`THIRTY_SIXTH_FRAMES`].
    #[test]
    fn the_thirty_sixth_s_files_carry_the_declared_lobby_and_orders() {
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
        for (i, held) in HELD_OUT_THIRTY_SIXTH.iter().enumerate() {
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
            for (seat, team) in seats.iter_mut().zip(fours(k).teams) {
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
                    &THIRTY_SIXTH_HUMANS[i],
                    THIRTY_SIXTH_ROUND_LAST,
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
                THIRTY_SIXTH_WARS[i],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_SIXTH_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirty-sixth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's. One row a
    /// test, as the thirty-fifth's. Row 2000: VICTORY 3, SCORE_GOAL 0.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2000() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[0]);
    }

    /// Row 2001 (VICTORY 4, TIME_LIMIT 0) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2001() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[1]);
    }

    /// Row 2002 (VICTORY 4, TIME_LIMIT 0, GAME_RULES 8) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2002() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[2]);
    }

    /// Row 2003 (VICTORY 5, CHAIRS 0, four teams of two) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2003() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[3]);
    }

    /// Row 2004 (VICTORY 5, CHAIRS 0, the page's teams 0 to 7) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2004() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[4]);
    }

    /// Row 2005 (VICTORY 6, WONDERWIN 0) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2005() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[5]);
    }

    /// Row 2006 (VICTORY 7, POPWIN 0) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2006() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[6]);
    }

    /// Row 2007 (VICTORY 8, ECONWIN 0) of [`the_thirty_sixth_held_out_games_score_as_pinned_row_2000`]'s eight.
    #[test]
    fn the_thirty_sixth_held_out_games_score_as_pinned_row_2007() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SIXTH, &[7]);
    }

    /// **The thirty-sixth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_sixth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_SIXTH);
    }
}
