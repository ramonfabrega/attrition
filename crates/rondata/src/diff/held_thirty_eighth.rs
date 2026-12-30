//! **Parity held out, thirty-eighth: the ends item 5510 built an arm for and
//! no closed game has fired** (item 5518; `docs/RECGAME.md` §213, "The
//! pages").
//!
//! The list of ways is the thirty-seventh's
//! ([`WAYS`](super::held_thirty_seventh::tests::WAYS) and
//! [`ELSEWHERE`](super::held_thirty_seventh::tests::ELSEWHERE)); the ones it
//! leaves at `Reach::Next` are this battery's supply. Each page here names its
//! way, is walked in ours to its close, and must fire that way and no other.
//!
//! **Declared by item 5521 with its mint** (DECISIONS 197 §4): page `k` is row
//! [`PAGE_ROW0`]` + k`, run `run2858` plus `k`, each reserved until the pass
//! takes it. Six pages seat the recipe's fighting human; page 5's disbands a
//! Nomad start and page 7's resigns ([`PageHuman`]). The walks' ends are
//! [`THIRTY_EIGHTH_PREDICTED`], and each minted file is played back in ours to
//! that end.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
use super::held_thirty_seventh::WAY_ROW0;

/// One page: the way it is for, by the list's own name, and what it moves off
/// the recipe (the thirty-sixth's: the sweep's base row, the Huge map, eight
/// seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EndPage {
    pub(crate) way: &'static str,
    pub(crate) victory: u8,
    /// Each a dropdown's entry, as the client's `--set` takes it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order; 8 is none.
    pub(crate) teams: &'static [i32],
}

/// The list's name for the capital's countdown, which
/// [`Close::run_out`](super::held_thirty_seventh::tests::Close) judges.
const COUNTDOWN: &str = "the capital's countdown run out";

/// The list's name for the plain resignation.
const RESIGNATION: &str = "a resignation";

/// **The pages chosen**, in item 5510's order. The four eliminations take
/// four splits: on one split 0, 2 and 3 are one game in ours to its last
/// state wherever the human falls with its capital its only city.
///
/// - `ELIMINATION` 0 is the countdown's page with no countdown: seat 1 lives
///   past the frame its clock would be out on, to its last city.
/// - `ELIMINATION` 2: seat 4 falls first, with other cities, so by type 0
///   (the re-entered `lost_a_city`), and the human with its capital alone.
/// - The resignation's split closes nowhere of its own. On the
///   thirty-seventh's game 1's it was that game to its close.
/// - `ELIMINATION` 3: the human still holds a city, and under 1 the same page
///   closes nowhere.
pub(crate) const THIRTY_EIGHTH_PAGES: [EndPage; 8] = [
    EndPage {
        way: "a leader's own income at the goal, no teams",
        victory: 8,
        sets: &[("ECONWIN", 0)],
        teams: &[8; 8],
    },
    EndPage {
        way: "the Tech Race, the ending age gained under VICTORY 9",
        victory: 9,
        sets: &[("ENDING_TECHNOLOGY", 0)],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    EndPage {
        way: "the last city lost under ELIMINATION 0, Conquest",
        victory: 2,
        sets: &[("ELIMINATION", 0)],
        teams: &[0, 1, 0, 0, 0, 0, 0, 0],
    },
    EndPage {
        way: "the capital lost under ELIMINATION 2, Sudden Death Capital",
        victory: 0,
        sets: &[("ELIMINATION", 2)],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    EndPage {
        way: "a city of its own race lost under ELIMINATION 3, Sudden Death",
        victory: 0,
        sets: &[("ELIMINATION", 3)],
        teams: &[0, 1, 1, 0, 0, 1, 1, 0],
    },
    EndPage {
        way: "the last unit closed with no city",
        victory: 0,
        sets: &[("ELIMINATION", 3), ("STARTING_TOWN", 0)],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    EndPage {
        way: COUNTDOWN,
        victory: 2,
        sets: &[("ELIMINATION", 1)],
        teams: &[0, 1, 0, 0, 0, 0, 0, 0],
    },
    EndPage {
        way: RESIGNATION,
        victory: 2,
        sets: &[],
        teams: &[0, 0, 0, 1, 1, 0, 1, 0],
    },
];

/// **How ours ends each of [`THIRTY_EIGHTH_PAGES`]**, spelled as
/// [`PREDICTED`](super::held_thirty_seventh::PREDICTED) is: the last frame,
/// the winners' and losers' slot masks, the two types. A prediction.
pub(crate) const THIRTY_EIGHTH_PREDICTED: [(i32, u8, u8, i32, i32); 8] = [
    (8_153, 0b1000_0000, 0b0111_1111, 5, 5),
    // Item 5534: 12_362 and slots 5 and 7 -> 11_787 and slots 4 and 6. Its
    // file ends apart, on the original's own frame: [`file_end`].
    (11_787, 0b0101_0000, 0b1010_1111, 3, 5),
    (18_519, 0b1111_1101, 0b0000_0010, 0, 0),
    // Item 5535: 20_807 -> 20_385, an army's target counts no decoy wagon. Its
    // file ends apart, on the original's own frame: [`file_end`].
    (20_385, 0b0000_0000, 0b0000_0001, -1, 2),
    // Item 5532: 14_631 -> 14_602, a defeated leader's cities off the
    // scout's walk. Item 5536: 14_602 -> 20_889, a computer's walks count a
    // defeated leader. Its file ends apart: [`file_end`].
    (20_889, 0b0000_0000, 0b1000_0001, -1, 3),
    (12_004, 0b0000_0000, 0b0000_0001, -1, 0),
    (16_416, 0b1111_1101, 0b0000_0010, 0, 0),
    (12_000, 0b0000_0000, 0b0000_0001, -1, 6),
];

/// **How ours ends minted file `k`**: [`THIRTY_EIGHTH_PREDICTED`]'s, but for
/// rows 2017's, 2019's and 2020's. Row 2020's file holds the orders the page's rule gave under the rules
/// of its mint (item 5521), and the page walked today gives others: since item
/// 5536 the file is over on no frame, as in the original (−1, slot 7 alone
/// defeated), and the page ends on 20,889. Item 5532 had left them on 14,597
/// and 14,602, both on 14,631 before.
/// Row 2017's the same since item 5534: the file on 11,587, where the
/// original closes it, and the page on 11,787, both on 12,362 before.
/// Row 2019's since item 5535: the file on 21,309, where the original closes
/// it, slots 0 and 4 down, and the page on 20,385, both on 20,807 before.
#[cfg(test)]
const fn file_end(k: usize) -> (i32, u8, u8, i32, i32) {
    let mut end = THIRTY_EIGHTH_PREDICTED[k];
    match THIRTY_EIGHTH_ROWS[k] {
        2017 => end.0 = 11_587,
        2019 => end = (21_309, 0b0000_0000, 0b0001_0001, -1, 2),
        2020 => end = (-1, 0b0000_0000, 0b1000_0000, -1, 3),
        _ => {}
    }
    end
}

/// [`file_end`] of each of the eight, as the rows' readers take it.
#[cfg(test)]
const FILE_ENDS: [(i32, u8, u8, i32, i32); 8] = [
    file_end(0),
    file_end(1),
    file_end(2),
    file_end(3),
    file_end(4),
    file_end(5),
    file_end(6),
    file_end(7),
];

/// The frame the Nomad human disbands from. Left idle it falls to a raid,
/// on 13,425, by the same way.
const DISBANDS_ON: i32 = 12_000;

/// The frame the resigning human's `resign` is issued on.
const RESIGNS_ON: i32 = 12_000;

/// **A page's row is `PAGE_ROW0 + k`**, `k` its place in
/// [`THIRTY_EIGHTH_PAGES`] (item 5521): the eight after the thirty-seventh's
/// block at [`WAY_ROW0`]. The row names a game's file
/// (`item5521-row<RRRR>-24000.rcx`), its take's tag and its pin.
pub(crate) const PAGE_ROW0: usize = WAY_ROW0 + 8;

/// **The thirty-eighth's rows**: [`PAGE_ROW0`] plus each page's place.
pub(crate) const THIRTY_EIGHTH_ROWS: [usize; 8] = [2016, 2017, 2018, 2019, 2020, 2021, 2022, 2023];

/// The thirty-eighth battery's label.
pub(crate) const THIRTY_EIGHTH_LABEL: &str = "Parity held out, thirty-eighth";

/// **The extent each row builds at**: the Huge `mapsizes` row, 90 by 90.
const THIRTY_EIGHTH_EXTENTS: [i32; 8] = [90; 8];

/// **The thirty-eighth's recordings close on frame 24,000**, as the
/// thirty-seventh's.
pub(crate) const THIRTY_EIGHTH_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The last round's frame of a human that plays to the end, the sixteenth's.
pub(crate) const THIRTY_EIGHTH_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// Page `k`'s additions: the eighteenth's size (Huge) and six nations, and the
/// page's own teams.
pub(crate) const fn page_fours(k: usize) -> Fours {
    Fours {
        size: EIGHTEENTH_EIGHTS.size,
        tribes: EIGHTEENTH_EIGHTS.tribes,
        teams: THIRTY_EIGHTH_PAGES[k].teams,
    }
}

/// **A row's human**, by what its file holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PageHuman {
    /// The recipe's: [`building_rule`](super::held_out::building_rule)'s
    /// orders and the war, to the last round.
    Fights(Builds),
    /// The recipe's to [`RESIGNS_ON`], where its last order is a `resign`.
    Resigns(Builds),
    /// [`nomad_rule`](tests::nomad_rule)'s: these units and no other order,
    /// from [`DISBANDS_ON`], one every second frame.
    Disbands([i16; 3]),
}

/// **The thirty-eighth's rows, as declared** (item 5521, before any file):
/// each page as the client builds it, printed by `RON_HELD_OUT_PRINT=38`. Each
/// is played to [`THIRTY_EIGHTH_FRAMES`] as `run2858` plus its place.
pub(crate) const HELD_OUT_THIRTY_EIGHTH: [HeldOut; 8] = [
    HeldOut {
        row: 2016,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 8; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 0; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x5a03144c92ff312b,
    },
    HeldOut {
        row: 2017,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 1; ELIMINATION 1; VICTORY 9; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0xf87aad1291f846cc,
    },
    HeldOut {
        row: 2018,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 0; VICTORY 2; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 0; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xa6087301c15081df,
    },
    HeldOut {
        row: 2019,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 2; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x473c9395ad6ee5f4,
    },
    HeldOut {
        row: 2020,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 3; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x741f1f37cc73d077,
    },
    HeldOut {
        row: 2021,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 0; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 3; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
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
        digest: 0x782c7c73e663d287,
    },
    HeldOut {
        row: 2022,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 2; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 0; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 0; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 0; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xae67ebd05578e03e,
    },
    HeldOut {
        row: 2023,
        capture: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 14; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 4; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 2; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 22; who 1; team 0; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Beatrix Wilhelmina Armgard",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 1; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 0; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 1; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 0; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x83618bfc7b6f94ae,
    },
];

/// **The thirty-eighth's humans**, as [`tests::human_of`] reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_EIGHTH`].
pub(crate) const THIRTY_EIGHTH_HUMANS: [PageHuman; 8] = [
    PageHuman::Fights(Builds {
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
    }),
    PageHuman::Fights(Builds {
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
            Some((437, sim::Pos { x: 51168, y: 2592 })),
            Some((437, sim::Pos { x: 51360, y: 672 })),
            Some((437, sim::Pos { x: 48672, y: 480 })),
            Some((521, sim::Pos { x: 48288, y: 2400 })),
            Some((414, sim::Pos { x: 48672, y: 6240 })),
            Some((414, sim::Pos { x: 47712, y: 5856 })),
            Some((417, sim::Pos { x: 50400, y: 3744 })),
            Some((418, sim::Pos { x: 49056, y: 3360 })),
            Some((437, sim::Pos { x: 52128, y: 2592 })),
            Some((437, sim::Pos { x: 51360, y: 3552 })),
            Some((521, sim::Pos { x: 52128, y: 1632 })),
            Some((527, sim::Pos { x: 47904, y: 3360 })),
            Some((527, sim::Pos { x: 52320, y: 3552 })),
            Some((414, sim::Pos { x: 51936, y: 6048 })),
            Some((414, sim::Pos { x: 46752, y: 5856 })),
            Some((417, sim::Pos { x: 47712, y: 480 })),
            Some((418, sim::Pos { x: 47328, y: 2400 })),
            Some((419, sim::Pos { x: 53280, y: 3168 })),
            Some((420, sim::Pos { x: 48672, y: 4320 })),
            Some((437, sim::Pos { x: 52320, y: 480 })),
            Some((419, sim::Pos { x: 53280, y: 4128 })),
            Some((418, sim::Pos { x: 50784, y: 4704 })),
            Some((419, sim::Pos { x: 54624, y: 1824 })),
            Some((427, sim::Pos { x: 53280, y: 1248 })),
            Some((427, sim::Pos { x: 51744, y: 4512 })),
            Some((427, sim::Pos { x: 46752, y: 480 })),
            Some((427, sim::Pos { x: 46560, y: 1440 })),
            Some((427, sim::Pos { x: 46944, y: 3360 })),
            Some((428, sim::Pos { x: 47712, y: 4320 })),
            Some((430, sim::Pos { x: 46368, y: 2400 })),
            Some((439, sim::Pos { x: 53280, y: 288 })),
            Some((439, sim::Pos { x: 49056, y: 5280 })),
            Some((439, sim::Pos { x: 50784, y: 5664 })),
            Some((439, sim::Pos { x: 54240, y: 864 })),
            Some((439, sim::Pos { x: 45792, y: 480 })),
            Some((439, sim::Pos { x: 52704, y: 5088 })),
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
            Some((2005, 544)),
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
    }),
    PageHuman::Fights(Builds {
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
    }),
    PageHuman::Fights(Builds {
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
    }),
    PageHuman::Fights(Builds {
        kinded: Kinded {
            ordering: Ordering {
                first: Scripted {
                    scout: 0,
                    scout_to: sim::Pos { x: 63288, y: 51096 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 65184, y: 49056 },
                },
                square: [
                    sim::Pos { x: 63288, y: 48696 },
                    sim::Pos { x: 65688, y: 48696 },
                    sim::Pos { x: 65688, y: 51096 },
                    sim::Pos { x: 63288, y: 51096 },
                ],
            },
            crew: &[1, 2, 3, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 62112, y: 46752 })),
            Some((417, sim::Pos { x: 64416, y: 50592 })),
            Some((418, sim::Pos { x: 65184, y: 51552 })),
            Some((420, sim::Pos { x: 66144, y: 51360 })),
            Some((420, sim::Pos { x: 66912, y: 49632 })),
            Some((423, sim::Pos { x: 64224, y: 51552 })),
            Some((424, sim::Pos { x: 64992, y: 48096 })),
            Some((425, sim::Pos { x: 63456, y: 50592 })),
            Some((425, sim::Pos { x: 66912, y: 48672 })),
            Some((437, sim::Pos { x: 65952, y: 48096 })),
            Some((437, sim::Pos { x: 66144, y: 52320 })),
            Some((437, sim::Pos { x: 65184, y: 52512 })),
            Some((437, sim::Pos { x: 67872, y: 49632 })),
            Some((438, sim::Pos { x: 66912, y: 47712 })),
            Some((522, sim::Pos { x: 63840, y: 49056 })),
            Some((526, sim::Pos { x: 67872, y: 48672 })),
            Some((527, sim::Pos { x: 65376, y: 47136 })),
            Some((531, sim::Pos { x: 68448, y: 46560 })),
            Some((531, sim::Pos { x: 68448, y: 53472 })),
            Some((531, sim::Pos { x: 64032, y: 45408 })),
            Some((531, sim::Pos { x: 60768, y: 48672 })),
            Some((532, sim::Pos { x: 62496, y: 50208 })),
            Some((533, sim::Pos { x: 64416, y: 47136 })),
            Some((531, sim::Pos { x: 60768, y: 51360 })),
            Some((531, sim::Pos { x: 63072, y: 45792 })),
            Some((532, sim::Pos { x: 62496, y: 48864 })),
            Some((533, sim::Pos { x: 62496, y: 51168 })),
            Some((531, sim::Pos { x: 61152, y: 47712 })),
            Some((534, sim::Pos { x: 66144, y: 53280 })),
            Some((531, sim::Pos { x: 61152, y: 52320 })),
            Some((531, sim::Pos { x: 67296, y: 45600 })),
            Some((531, sim::Pos { x: 68256, y: 45600 })),
            Some((534, sim::Pos { x: 67872, y: 47712 })),
            Some((534, sim::Pos { x: 66336, y: 46752 })),
            Some((534, sim::Pos { x: 67104, y: 53280 })),
            Some((414, sim::Pos { x: 62112, y: 45792 })),
            Some((414, sim::Pos { x: 61536, y: 53856 })),
            Some((417, sim::Pos { x: 63456, y: 47328 })),
            Some((417, sim::Pos { x: 68832, y: 50016 })),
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
    }),
    PageHuman::Disbands([0, 1, 2]),
    PageHuman::Fights(Builds {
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
    }),
    PageHuman::Resigns(Builds {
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
    }),
];

/// **The wars of the thirty-eighth**, row for row with
/// [`THIRTY_EIGHTH_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the mint's
/// walk and held against each file. The resignation is one of row 2023's, and
/// row 2021's are its three disbandings, since it builds nothing.
pub(crate) const THIRTY_EIGHTH_WARS: [Option<(usize, u64)>; 8] = [
    Some((118, 0x16114d30dad06f45)), // row 2016
    Some((136, 0x768ed0ac8ae4fb8e)), // row 2017
    Some((127, 0xd08162a0593a9c67)), // row 2018
    Some((109, 0x57747e0a6e279fd5)), // row 2019
    Some((124, 0x0131fc818ac7c92f)), // row 2020
    Some((3, 0x3700d91044e9bc10)),   // row 2021
    Some((125, 0x7987131cf21bad97)), // row 2022
    Some((58, 0x3997f738e0e8fcf4)),  // row 2023
];

/// **The thirty-eighth's pins**, row for row with [`THIRTY_EIGHTH_ROWS`]:
/// `None` while a row is untaken (item 5521's declaration; the takes are the
/// pass's). The `// runNNNN: row R` line over each entry is what
/// `pin_found.py` and `repin_held.py` key on.
pub(crate) const THIRTY_EIGHTH_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2858: row 2016
    Some(super::held_out::FirstScore {
        last: Some(8153),
        found: super::held_out::Score {
            states: 8154,
            agreed: [
                8154, 8154, 8154, 8154, 8154, 8154, 8154, 8154, 8154, 8154, 8154, 8154,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2859: row 2017
    Some(super::held_out::FirstScore {
        last: Some(11587),
        found: super::held_out::Score {
            states: 11588,
            agreed: [
                2733, 2733, 11588, 7342, 5014, 2833, 2733, 2733, 2733, 3234, 3279, 2733,
            ],
            first: &[
                ("units", (2733, Some(2750747776), 999960132)),
                ("builds", (2733, Some(3276698127), 1768133688)),
                ("ammo", (3815, Some(2997750313), 1)),
                ("deaths", (4242, Some(1), 726342037)),
                ("groups", (2833, Some(1665205832), 2594309755)),
                ("guys", (2733, Some(1734802553), 4034460903)),
                ("leaders", (2733, Some(1192472680), 2580328454)),
                ("cities", (2733, Some(4154550834), 3957615151)),
                ("items", (3234, Some(3618668652), 1034977324)),
                ("goods", (2963, Some(1969312113), 842158369)),
                ("world", (2733, Some(1370104591), 4131138378)),
            ],
            over: None,
        },
        // Item 5534: 2733 -> none. `get_cost` prices a good the leader cannot
        // use, so an Ancient leader's Coinage head clears `make_stuff`'s
        // `need` and who 3 buys its Farm.
        moved: Some(super::held_out::Score {
            states: 11588,
            agreed: [11588; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2860: row 2018
    Some(super::held_out::FirstScore {
        last: Some(18519),
        found: super::held_out::Score {
            states: 18520,
            agreed: [
                18520, 18520, 18520, 18520, 18520, 18520, 18520, 18520, 18520, 18520, 18520, 18520,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2861: row 2019
    Some(super::held_out::FirstScore {
        last: Some(21309),
        found: super::held_out::Score {
            states: 21310,
            agreed: [
                14587, 14594, 21310, 14594, 14588, 14587, 14587, 14587, 14626, 14960, 14968, 14587,
            ],
            first: &[
                ("units", (14587, Some(1874907214), 1380758597)),
                ("builds", (14590, Some(1350059102), 420627100)),
                ("ammo", (14594, Some(90127525), 2016822998)),
                ("deaths", (14588, Some(2547738582), 2680514388)),
                ("groups", (14587, Some(169170063), 2601014416)),
                ("guys", (14587, Some(1139661737), 2767905942)),
                ("leaders", (14587, Some(2784791442), 605261411)),
                ("cities", (14626, Some(1837370662), 1801981221)),
                ("items", (14960, Some(4193065463), 3357611364)),
                ("goods", (14968, Some(2299681761), 3430046705)),
                ("world", (14587, Some(4078987723), 1604872993)),
            ],
            over: Some(20808),
        },
        // Item 5535: 14,587 -> 20,734 on `leaders` alone, a decoy of a supply
        // wagon being no wagon to `Army::find_target`; and whole beside item
        // 5536's rule, a defeated leader's units in the production value.
        moved: Some(super::held_out::Score {
            states: 21310,
            agreed: [21310; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2862: row 2020
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                13884, 13883, 24001, 13905, 13897, 13901, 13884, 13855, 13904, 15276, 14275, 13889,
            ],
            first: &[
                ("units", (13884, Some(2518933985), 3246252522)),
                ("builds", (13883, Some(4200174037), 1262195196)),
                ("ammo", (13884, Some(3006051521), 1411233132)),
                ("deaths", (13897, Some(96069903), 164358416)),
                ("groups", (13901, Some(718330275), 43243938)),
                ("guys", (13884, Some(3883132516), 205514349)),
                ("leaders", (13855, Some(2978537229), 1082974320)),
                ("cities", (13904, Some(3868780857), 3126716591)),
                ("items", (13939, Some(2791186190), 3068010286)),
                ("goods", (14089, Some(705847638), 1585668374)),
                ("world", (13889, Some(1895563876), 945422990)),
            ],
            over: Some(14632),
        },
        // Item 5532: past the first parting alone. A defeated leader's cities
        // draw no scout ring and its queue is cleaned from its end. Item 5536:
        // 13,855 -> 17,958, `items` whole and over on no frame, as the original:
        // a defeated leader's units count in the production value, and nine
        // more of a computer's walks ask the seat and not the defeat. Item
        // 5544: 17,958 -> none. The placement's city and Fort spacing ask the
        // seat too: who 2's Fortress (445) on tick 17,957 is refused on three
        // of its four centres by defeated leader 7's standing city.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2863: row 2021
    Some(super::held_out::FirstScore {
        last: Some(12004),
        found: super::held_out::Score {
            states: 12005,
            agreed: [
                1452, 1348, 12005, 12005, 12001, 1514, 1452, 1348, 1451, 5594, 4428, 1348,
            ],
            first: &[
                ("units", (1452, Some(2106550326), 2339002912)),
                ("builds", (1348, Some(3345221225), 2355496607)),
                ("deaths", (12001, Some(3162901993), 3167292906)),
                ("groups", (1474, Some(2411467048), 3015840041)),
                ("guys", (1452, Some(1369568855), 3319132929)),
                ("leaders", (1348, Some(301053139), 2119349463)),
                ("cities", (1451, Some(4095609890), 4157475936)),
                ("items", (1575, Some(3437802122), 545631870)),
                ("goods", (2176, Some(3854782176), 4013379298)),
                ("world", (1348, Some(1142448325), 4245979427)),
            ],
            over: None,
        },
        // Item 5533: `Build::activate`'s head asks for the Chinese bonus with
        // the city count one up, so who 6's first city `6/2000` is a Large
        // City on 1348 (`type` 415, `myhits` 2500, `mylos` 17, `pop` 3).
        // `builds`, `leaders` and `world` part there no more; the next is
        // `leaders` alone on 1663.
        // Item 5539: the caps ask the nation's bonus every frame (record 7's
        // Food cap 1232 on 1663, ours 1120) and an Indian nomad's first city
        // is worn before the bonus opens (81 cells' `val` on 1683). Whole.
        moved: Some(super::held_out::Score {
            states: 12005,
            agreed: [12005; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2864: row 2022
    Some(super::held_out::FirstScore {
        last: Some(16416),
        found: super::held_out::Score {
            states: 16417,
            agreed: [
                16417, 16417, 16417, 16417, 16417, 16417, 16417, 16417, 16417, 16417, 16417, 16417,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2865: row 2023
    Some(super::held_out::FirstScore {
        last: Some(12000),
        found: super::held_out::Score {
            states: 12001,
            agreed: [
                12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001, 12001,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];

/// **The thirty-eighth's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_EIGHTH_SCORES`] alone. **Computed from its
/// declaration** (DECISIONS 184 §4).
pub(crate) const THIRTY_EIGHTH_LINE: (usize, usize) =
    super::held_out::line_of(&THIRTY_EIGHTH_SCORES);

/// **The thirty-eighth battery** (item 5521), a `Battery` from its
/// declaration. Row `k` is `run2858 + k`, each reserved until the pass takes
/// it (DECISIONS 191 §1).
pub(crate) const THIRTY_EIGHTH: super::held_out::Battery = super::held_out::Battery {
    label: THIRTY_EIGHTH_LABEL,
    item: 5521,
    run: 2858,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_EIGHTH,
    scores: &THIRTY_EIGHTH_SCORES,
    scores_name: "THIRTY_EIGHTH_SCORES",
    line: THIRTY_EIGHTH_LINE,
    frames: THIRTY_EIGHTH_FRAMES,
};

pub(crate) mod tests {
    use super::*;
    use crate::diff::held_fought::{WAR_FROM_START, war_digest};
    use crate::diff::held_out::{Toggle, building_orders_with, building_rule};
    use crate::diff::held_rows::{Field, Held};
    use crate::diff::held_sixteenth::tests::{Desk, built, desk};
    use crate::diff::held_thirty_fifth::tests::value_page;
    use crate::diff::held_thirty_fourth::{VALUE_BASE_ROW, VALUE_SWEEP};
    use crate::diff::held_thirty_seventh::THIRTY_SEVENTH_GAMES;
    use crate::diff::held_thirty_seventh::tests::{
        Close, ELSEWHERE, Finished, Reach, WAYS, Watch, closed, draft, eight_at_a_time, end_of,
        finished, lent_of, walk, way_page,
    };
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::Choices;

    /// The page of `victory`, `sets` and `teams` as the client builds it.
    fn page(
        d: &Desk,
        victory: u8,
        sets: &[(&str, u8)],
        teams: &'static [i32],
    ) -> Result<Choices, String> {
        let sets: Vec<_> = sets.iter().map(|&(k, v)| (setting(k), v)).collect();
        let fours = Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams,
        };
        page_with(d, victory, &sets, &fours)
    }

    /// Every way of the list a finished game fired, with where it stands. A
    /// close by the lowest fallen seat's run-out clock is the countdown's
    /// alone, whatever type the seat's last city wrote.
    fn fires(f: &Finished, c: &Close) -> Vec<(&'static str, Reach)> {
        let lowest = c.fates.iter().filter(|x| !x.2).map(|x| x.1).min();
        if f.victory_type < 1 && lowest.is_some_and(|w| c.run_out.contains(&w)) {
            return ELSEWHERE
                .iter()
                .filter(|e| e.name == COUNTDOWN)
                .map(|e| (e.name, e.reach))
                .collect();
        }
        let arms = WAYS
            .iter()
            .filter(|w| (w.fired)(f))
            .map(|w| (w.name, w.reach));
        let other = ELSEWHERE
            .iter()
            .filter(|e| (e.fired)(f))
            .map(|e| (e.name, e.reach));
        arms.chain(other).collect()
    }

    /// `pages` walked in ours, eight at a time; `resigns` says whose human does.
    fn walks(
        d: &Desk,
        pages: &[Choices],
        resigns: impl Fn(usize) -> bool + Sync,
    ) -> Vec<Result<Close, String>> {
        let inst = crate::testenv::install().expect("the desk's install");
        let lent = lent_of(d, &inst, &pages[0]);
        let recs: Vec<_> = pages
            .iter()
            .map(|c| draft(c, &lent).expect("the draft"))
            .collect();
        let nomad = |k: usize| pages[k].settings[setting("STARTING_TOWN")] == 0;
        let recs: Vec<_> = recs.iter().enumerate().collect();
        eight_at_a_time(&recs, |&(k, r)| {
            if nomad(k) {
                Ok(disbanding_walk(&d.loaded, r))
            } else if resigns(k) {
                resigning_walk(&d.loaded, r)
            } else {
                walk(&d.loaded, r)
            }
        })
    }

    /// `rec`'s start played by `orders`, each asked of the state its frame
    /// opens on, stopping where the game closes.
    fn played(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
        mut orders: impl FnMut(i32, &sim::Sim) -> Vec<crate::recgame::Order>,
    ) -> Close {
        let mut built = crate::checksum::playback::recording_start(loaded, rec);
        built.sim.trace.trace_phases = false;
        let mut head = rec.clone();
        head.packages.truncate(1);
        let mut stream = crate::input::Stream::pump(&head);
        let (mut watch, mut out, mut over) = (Watch::default(), Vec::new(), None);
        for frame in 0..=SIXTEENTH_FRAMES {
            if !watch.see(frame, &built.sim) {
                over = Some(frame);
                break;
            }
            for o in orders(frame, &built.sim) {
                stream.push(&o);
                out.push(o);
            }
            stream.apply(frame, &mut built);
            built.sim.command().tick();
        }
        watch.close(over, &out)
    }

    /// **The Nomad human's walk**: the recipe's human is read off its capital
    /// and a Nomad start has none, so this one stands idle to [`DISBANDS_ON`]
    /// and then disbands its units, the lowest first and one every second
    /// frame, each by the recipe's own `Group` and `Disband`.
    fn disbanding_walk(loaded: &crate::load::Loaded, rec: &crate::recgame::RecGame) -> Close {
        use crate::commands::Command;
        played(loaded, rec, |frame, s| {
            if frame < DISBANDS_ON || frame % 2 != 0 {
                return Vec::new();
            }
            let mine = s.units.iter().filter(|u| u.owner == 0 && u.alive());
            let Some(first) = mine.map(|u| u.index).min() else {
                return Vec::new();
            };
            let group = Command::Group {
                who: 0,
                objects: vec![first],
            };
            let disband = Command::Disband {
                all: crate::script::DISBAND_ALL,
            };
            vec![(frame, 0, vec![group, disband])]
        })
    }

    /// **The resigning human's orders**: the recipe's to [`RESIGNS_ON`], then
    /// the `resign` the client issues (item 5492).
    fn resigning_orders(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
        b: &Builds,
    ) -> Vec<crate::recgame::Order> {
        let before = crate::diff::held_fought::fought_walk_with(
            loaded,
            rec,
            b,
            THIRTY_EIGHTH_ROUND_LAST,
            WAR_FROM_START,
            Toggle::Pair,
            |frame, _| frame < RESIGNS_ON,
        );
        let mut all = before.orders;
        all.push((
            RESIGNS_ON,
            0,
            vec![crate::commands::Command::Resign { play: 0 }],
        ));
        all
    }

    /// The resigning human's walk: [`resigning_orders`] to the close.
    fn resigning_walk(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
    ) -> Result<Close, String> {
        let start = crate::checksum::playback::recording_start(loaded, rec);
        let b = building_rule(&start, THIRTY_EIGHTH_ROUND_LAST)?;
        let all = resigning_orders(loaded, rec, &b);
        Ok(played(loaded, rec, |frame, _| {
            all.iter().filter(|o| o.0 == frame).cloned().collect()
        }))
    }

    /// **The lister**: each page walked in ours to its close, where it fires
    /// its own way and no other, that way is one no closed game has fired,
    /// and the end is [`THIRTY_EIGHTH_PREDICTED`]'s. No page is another's game
    /// as far as the shorter goes, nor one of the thirty-seventh's (by
    /// [`Close::trail`]), and none closes on the frame a closed game of its
    /// teams does.
    #[test]
    fn the_thirty_eighth_s_pages_each_fire_their_own_way() {
        let Some(d) = desk() else { return };
        let pages: Vec<Choices> = THIRTY_EIGHTH_PAGES
            .iter()
            .map(|p| page(&d, p.victory, p.sets, p.teams).expect("the page"))
            .collect();
        let closes = walks(&d, &pages, |k| THIRTY_EIGHTH_PAGES[k].way == RESIGNATION);
        let old: Vec<Choices> = (0..THIRTY_SEVENTH_GAMES.len())
            .map(|k| way_page(&d, k).expect("the thirty-seventh's page"))
            .collect();
        let before = walks(&d, &old, |_| false);
        let games = closed(&d.loaded);
        let (mut print, mut wrong) = (Vec::new(), Vec::new());
        for (k, (p, c)) in THIRTY_EIGHTH_PAGES.iter().zip(&closes).enumerate() {
            let c = c
                .as_ref()
                .unwrap_or_else(|why| panic!("page {k}: the human: {why}"));
            let end = end_of(c);
            let f = finished(&d, &pages[k], end);
            let took = fires(&f, c);
            print.push(format!(
                "page {k}: {end:?} by {took:?}; {:?}, clocks {:?}",
                c.fates, c.clocks
            ));
            if c.over.is_none() {
                wrong.push(format!("page {k} does not close"));
            }
            if took != [(p.way, Reach::Next)] {
                wrong.push(format!("page {k} fires {took:?}, not {:?}", p.way));
            }
            if end != THIRTY_EIGHTH_PREDICTED[k] {
                wrong.push(format!("page {k} ends as {end:?}"));
            }
            for (row, run, _, o) in &games {
                if o.last == f.last && o.teams == f.teams {
                    wrong.push(format!("page {k} closes where row {row} (run{run}) does"));
                }
            }
            let rest = closes.iter().enumerate().skip(k + 1);
            let rest = rest.map(|(j, o)| (format!("page {j}"), o));
            let old = before.iter().enumerate();
            for (name, o) in rest.chain(old.map(|(j, o)| (format!("the 37th's {j}"), o))) {
                let o = o.as_ref().expect("a walked page");
                let same = c.trail.iter().zip(&o.trail).take_while(|(a, b)| a == b);
                let (same, short) = (same.count(), c.trail.len().min(o.trail.len()));
                if same == short {
                    wrong.push(format!(
                        "page {k} and {name} are one game to the shorter's end"
                    ));
                } else if same > 1 {
                    print.push(format!(
                        "  with {name}: one game to round {} of {short}",
                        same - 1
                    ));
                }
            }
        }
        let print = print.join("\n");
        println!("{print}");
        assert!(wrong.is_empty(), "{}\n{print}", wrong.join("\n"));
    }

    /// **Candidate pages walked**: opt-in by `RON_WALK_PAGES`, pages apart by
    /// `;`, each `VICTORY/KEY=v,KEY=v/teams`, the teams eight digits. One
    /// `CLOSE` line a page: its end, the ways it fires, its verdicts.
    #[test]
    fn a_candidate_end_page_is_walked_to_its_close_in_ours() {
        let Ok(list) = std::env::var("RON_WALK_PAGES") else {
            eprintln!("skipping: RON_WALK_PAGES names no pages");
            return;
        };
        let resign = std::env::var_os("RON_WALK_RESIGNS").is_some();
        let d = desk().expect("the desk");
        let pages: Vec<Choices> = list
            .split(';')
            .map(|one| {
                let part: Vec<&str> = one.split('/').collect();
                let sets: Vec<(&str, u8)> = part[1]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.split_once('=').expect("KEY=v"))
                    .map(|(k, v)| (k, v.parse().expect("a value")))
                    .collect();
                let teams = part[2].bytes().map(|b| i32::from(b - b'0')).collect();
                page(
                    &d,
                    part[0].parse().expect("VICTORY"),
                    &sets,
                    Vec::leak(teams),
                )
                .expect("the page")
            })
            .collect();
        for ((one, p), c) in list
            .split(';')
            .zip(&pages)
            .zip(walks(&d, &pages, |_| resign))
        {
            let took = c.as_ref().map(|c| fires(&finished(&d, p, end_of(c)), c));
            eprintln!(
                "CLOSE {one}: {:?} by {took:?}; {c:?}",
                c.as_ref().ok().map(end_of)
            );
        }
    }

    /// **The Nomad human's rule** (item 5521), beside
    /// [`building_rule`], which reads a capital and rightly refuses a start
    /// with none: slot 0 holds no building, and its three units are the ones
    /// it disbands, by object number.
    pub(crate) fn nomad_rule(built: &crate::diff::Built) -> Result<PageHuman, String> {
        let s = &built.sim;
        if s.buildings.iter().any(|b| b.owner == 0 && b.alive) {
            return Err("slot 0 starts with a building".into());
        }
        let mine = s.units.iter().filter(|u| u.owner == 0 && u.alive());
        let mut units: Vec<i16> = mine.map(|u| u.index).collect();
        units.sort_unstable();
        let three: [i16; 3] = units
            .try_into()
            .map_err(|u| format!("slot 0 starts with the units {u:?}, not three"))?;
        Ok(PageHuman::Disbands(three))
    }

    /// Page `k`'s human off its start: [`nomad_rule`]'s under
    /// `STARTING_TOWN` 0, [`building_rule`]'s on every other page.
    pub(crate) fn human_of(k: usize, built: &crate::diff::Built) -> Result<PageHuman, String> {
        let p = &THIRTY_EIGHTH_PAGES[k];
        if p.sets.contains(&("STARTING_TOWN", 0)) {
            return nomad_rule(built);
        }
        let b = building_rule(built, THIRTY_EIGHTH_ROUND_LAST)?;
        Ok(if p.way == RESIGNATION {
            PageHuman::Resigns(b)
        } else {
            PageHuman::Fights(b)
        })
    }

    /// The settings page `k` moves, `VICTORY` among them, each with the byte
    /// its header holds. A page names a dropdown's entry, which is that byte
    /// but on `ENDING_TECHNOLOGY`'s row, where the byte is the entry plus one
    /// ([`Choices::entry`]): page 1's entry 0 is byte 1.
    fn named(k: usize) -> Vec<(&'static str, u8)> {
        let p = &THIRTY_EIGHTH_PAGES[k];
        let mut all = vec![("VICTORY", p.victory)];
        all.extend(p.sets.iter().map(|&(key, v)| {
            let plus = u8::from(setting(key) == crate::lobby::ENDING_TECHNOLOGY);
            (key, v + plus)
        }));
        all
    }

    /// `k`'s place in [`VALUE_SWEEP`]: its `VICTORY` value's; under
    /// `VICTORY` 0, which is the base page's own and no sweep value, its
    /// `ELIMINATION`'s.
    fn sweep_place(k: usize) -> usize {
        let place = |kv: (&str, u8)| VALUE_SWEEP.iter().position(|&x| x == kv);
        named(k)
            .into_iter()
            .find_map(place)
            .unwrap_or_else(|| panic!("page {k} names no sweep value"))
    }

    /// The setting a page names that its sweep page already holds: page 6's
    /// `ELIMINATION` 1 is the base's, named because page 2 is its twin under 0.
    /// `VICTORY` 0 is the base's too.
    fn stands(k: usize, key: &str) -> bool {
        (k == 6 && key == "ELIMINATION") || (key == "VICTORY")
    }

    /// **The thirty-eighth declaration** (item 5521's first act, before any
    /// file): each row of [`THIRTY_EIGHTH_ROWS`] is [`PAGE_ROW0`] plus its
    /// page's place, none of an earlier battery's; its page is its
    /// [`sweep_place`]'s sweep page with only the named settings and the teams
    /// moved, each off the sweep's value unless it [`stands`]; the start this
    /// crate builds from it is [`THIRTY_EIGHTH_EXTENTS`]' square; and the human
    /// [`human_of`] reads off that is the row's of [`THIRTY_EIGHTH_HUMANS`].
    /// `RON_HELD_OUT_PRINT=38` prints both tables as Rust.
    #[test]
    fn the_thirty_eighth_rows_are_each_page_on_the_huge_map_with_eight_seats() {
        let rows: Vec<usize> = (0..THIRTY_EIGHTH_PAGES.len())
            .map(|k| PAGE_ROW0 + k)
            .collect();
        assert_eq!(rows, THIRTY_EIGHTH_ROWS.to_vec(), "the rows, in page order");
        for b in crate::diff::held_out::BATTERIES {
            assert!(
                b.label == THIRTY_EIGHTH_LABEL || b.table.iter().all(|h| !rows.contains(&h.row)),
                "a page's row is none of {}'s",
                b.label
            );
        }
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "38");
        let (mut table, mut humans) = (Vec::new(), Vec::new());
        for (k, (&row, p)) in THIRTY_EIGHTH_ROWS
            .iter()
            .zip(&THIRTY_EIGHTH_PAGES)
            .enumerate()
        {
            let c = page(&d, p.victory, p.sets, p.teams)
                .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let mut want = value_page(&d, sweep_place(k))
                .unwrap_or_else(|why| panic!("row {row}: the sweep's page: {why}"));
            for (key, v) in named(k) {
                let s = setting(key);
                let on_sweep = VALUE_SWEEP[sweep_place(k)] == (key, v) || stands(k, key);
                assert_eq!(
                    want.settings[s] == v,
                    on_sweep,
                    "row {row}: {key} {v} against the sweep's page"
                );
                want.settings[s] = v;
            }
            assert_eq!(want.seats.len(), 8, "row {row}: eight seats");
            for (seat, team) in want.seats.iter_mut().zip(page_fours(k).teams) {
                seat.team = *team;
            }
            assert_eq!(
                c, want,
                "row {row}: the sweep's page with only the named settings moved"
            );
            let (info, players, digest) = crate::diff::held_out::columns(&c.lines());
            for (key, v) in named(k).into_iter().chain([("MAP_SIZE", 5)]) {
                assert!(
                    format!("; {info}").contains(&format!("; {key} {v}; ")),
                    "row {row}: {key} {v}: {info}"
                );
            }
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_EIGHTH_EXTENTS[k], THIRTY_EIGHTH_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            // Each rule refuses the other's start.
            let builder = building_rule(&b, THIRTY_EIGHTH_ROUND_LAST);
            assert_eq!(
                (builder.is_err(), nomad_rule(&b).is_err()),
                (k == 5, k != 5),
                "row {row}: one rule reads its start"
            );
            let got = human_of(k, &b).unwrap_or_else(|why| panic!("row {row}: {why}"));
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
                    "    PageHuman::{},",
                    crate::diff::held_out::as_rust(&format!("{got:?}"))
                ));
                continue;
            }
            let want = &HELD_OUT_THIRTY_EIGHTH[k];
            assert_eq!(
                (row, capture, info.as_str(), players, digest),
                (
                    want.row,
                    want.capture,
                    want.info,
                    want.players.iter().map(|s| s.to_string()).collect(),
                    want.digest
                ),
                "row {row}: the page, seated"
            );
            assert_eq!(
                got, THIRTY_EIGHTH_HUMANS[k],
                "row {row}: the human its rule names"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_EIGHTH: [HeldOut; 8] = [\n{}\n];",
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_EIGHTH_HUMANS: [PageHuman; 8] = [\n{}\n];",
                humans.join("\n")
            );
        }
    }

    /// The Nomad human's orders by its rule: `units` disbanded in turn from
    /// [`DISBANDS_ON`], one every second frame, each by the recipe's own
    /// `Group` and `Disband`. [`disbanding_walk`] reads the same off the state,
    /// and the mint asks that the two agree.
    fn disbanding_orders(units: &[i16; 3]) -> Vec<crate::recgame::Order> {
        use crate::commands::Command;
        (0..)
            .zip(units)
            .map(|(k, &o)| {
                let group = Command::Group {
                    who: 0,
                    objects: vec![o],
                };
                let disband = Command::Disband {
                    all: crate::script::DISBAND_ALL,
                };
                (DISBANDS_ON + 2 * k, 0, vec![group, disband])
            })
            .collect()
    }

    /// Row `k`'s orders, as its [`PageHuman`] plays them on `rec`'s start. The
    /// fighting walk never stops at our close: the original may play on.
    fn orders_of(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
        human: &PageHuman,
    ) -> Vec<crate::recgame::Order> {
        match human {
            PageHuman::Fights(b) => {
                let (last, war) = (THIRTY_EIGHTH_ROUND_LAST, WAR_FROM_START);
                crate::diff::held_fought::fought_orders(loaded, rec, b, last, war, Toggle::Pair).0
            }
            PageHuman::Resigns(b) => resigning_orders(loaded, rec, b),
            PageHuman::Disbands(units) => {
                let all = disbanding_orders(units);
                assert_eq!(
                    war_digest(&all),
                    disbanding_walk(loaded, rec).orders,
                    "the rule's disbandings are the walk's"
                );
                all
            }
        }
    }

    /// The building human's part of row `k`'s orders.
    fn building_part(human: &PageHuman) -> Vec<crate::recgame::Order> {
        let built = |b| building_orders_with(b, THIRTY_EIGHTH_ROUND_LAST, Toggle::Pair);
        match human {
            PageHuman::Fights(b) => built(b),
            PageHuman::Resigns(b) => {
                let mut all = built(b);
                all.retain(|o| o.0 < RESIGNS_ON);
                all
            }
            PageHuman::Disbands(_) => Vec::new(),
        }
    }

    /// The packages of `orders` beyond the building human's.
    fn war_of(human: &PageHuman, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = building_part(human);
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// Row `k`'s recording's name.
    fn battery_file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_EIGHTH_FRAMES}.rcx",
            THIRTY_EIGHTH.item_of(k),
            THIRTY_EIGHTH_ROWS[k]
        )
    }

    /// **The thirty-eighth's files are minted** (item 5521): opt-in by
    /// `RON_THIRTY_EIGHTH_DRAFTS=<dir>`, holding `row<RRRR>.rcx` for each row,
    /// the client's idle recording of its page (`client --record --headless
    /// --page-of <base capture> --set VICTORY=<v> --set <each of the page's>
    /// --set MAP_SIZE=5 --seat 20 --seat 21 --seat 12 --seat 10 --seat 14
    /// --seat 7`, `--team <seat>=<t>` a seat, `--frame 1`), and
    /// `RON_THIRTY_EIGHTH_OUT=<dir>`. The start each draft's header builds must
    /// give its rule the row's human, whose orders ([`orders_of`]) close on
    /// [`THIRTY_EIGHTH_FRAMES`], never over a file. Each row's war prints as
    /// its [`THIRTY_EIGHTH_WARS`] entry, with its marches.
    #[test]
    fn the_thirty_eighth_s_files_are_minted() {
        use crate::commands::Command;
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_EIGHTH_DRAFTS"),
            std::env::var_os("RON_THIRTY_EIGHTH_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_EIGHTH_DRAFTS and RON_THIRTY_EIGHTH_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..THIRTY_EIGHTH_ROWS.len()).collect();
        eight_at_a_time(&rows, |&k| {
            let row = THIRTY_EIGHTH_ROWS[k];
            let draft = std::path::Path::new(&drafts).join(format!("row{row}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                return;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let human = &THIRTY_EIGHTH_HUMANS[k];
            assert_eq!(
                human_of(k, &start).as_ref(),
                Ok(human),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let orders = orders_of(&loaded, &rec, human);
            let war = war_of(human, &orders);
            let marches: Vec<usize> = war
                .iter()
                .filter_map(|(_, _, c)| match c.as_slice() {
                    [Command::Group { objects, .. }, Command::MoveTo { .. }] => Some(objects.len()),
                    _ => None,
                })
                .collect();
            eprintln!(
                "row {row}: THIRTY_EIGHTH_WARS[{k}] = Some(({}, {:#018x})); {} marches of {} soldiers, the last order on {:?}",
                war.len(),
                war_digest(&war),
                marches.len(),
                marches.iter().sum::<usize>(),
                orders.last().map(|o| o.0),
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_EIGHTH_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(battery_file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        });
    }

    /// **The thirty-eighth's files carry the declared lobby and orders**: each
    /// file's option bytes and active slots are its [`sweep_place`]'s sweep
    /// file's (`item5383-v<KKK>-start254.rcx`), an independent mint, with only
    /// the named settings and the teams moved; its slots are the
    /// declaration's; its packages the frame-0 order, the building human's
    /// part, its war as [`THIRTY_EIGHTH_WARS`] pins it, and the closing one on
    /// [`THIRTY_EIGHTH_FRAMES`].
    ///
    /// **The two new humans are read in the packages' bytes**, spelled here
    /// from `docs/COMMANDS.md` and not by the writer: page 5's three `group`s
    /// of one unit with a `disband`, page 7's `resign` of play 0 alone in the
    /// last package before the close. That form is the original's own: a
    /// person's recorded resignation reads so (`docs/RECGAME.md` §213).
    #[test]
    fn the_thirty_eighth_s_files_carry_the_declared_lobby_and_orders() {
        let slots = |rec: &crate::recgame::RecGame| -> Vec<[i64; 6]> {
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
        let home = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default());
        for (k, held) in HELD_OUT_THIRTY_EIGHTH.iter().enumerate() {
            let row = held.row;
            let (Some(rcx), _) = crate::diff::held_out::tests::paths(&THIRTY_EIGHTH, k) else {
                eprintln!("skipping: no {}", battery_file_name(k));
                continue;
            };
            let rec = crate::recgame::read(&rcx.to_string_lossy()).expect("the file");
            let want: Vec<[i64; 6]> = held
                .players
                .iter()
                .map(|p| {
                    ["flags", "tribe", "who", "team", "handicap", "play"].map(|key| field(p, key))
                })
                .collect();
            assert_eq!(slots(&rec), want, "row {row}: the declared seats");
            let place = sweep_place(k);
            let sweep = crate::testenv::experiment(
                &home.join("ron-golden/recordings"),
                &format!("item5383-v{place:03}-start254.rcx"),
            )
            .unwrap_or_else(|| panic!("row {row}: value {place}'s sweep file"));
            let sweep = crate::recgame::read(&sweep.to_string_lossy()).expect("the sweep file");
            let mut options = sweep.options;
            for (key, v) in named(k) {
                options[setting(key)] = v;
            }
            let mut seats = slots(&sweep);
            for (seat, team) in seats.iter_mut().zip(page_fours(k).teams) {
                seat[3] = i64::from(*team);
            }
            assert_eq!(
                (&rec.options, slots(&rec)),
                (&options, seats),
                "row {row}: value {place}'s page as the sweep minted it, with only the named settings moved"
            );
            assert_eq!(
                (
                    rec.options[setting("MAP_SIZE")],
                    rec.options[crate::recgame::PLAYERS_OPTION]
                ),
                (5, 7),
                "row {row}: the Huge map, eight seats"
            );
            let inner = &rec.packages[1..rec.packages.len() - 1];
            let orders: Vec<_> = inner
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let human = &THIRTY_EIGHTH_HUMANS[k];
            let war = war_of(human, &orders);
            let mut rest = orders.clone();
            rest.retain(|o| !war.contains(o));
            assert_eq!(
                rest,
                building_part(human),
                "row {row}: the building human's orders"
            );
            assert!(
                war.iter().all(|(f, p, _)| *p == 0
                    && *f >= crate::diff::held_out::ROUND_EVERY * WAR_FROM_START.from),
                "row {row}: the war is slot 0's, from round {}",
                WAR_FROM_START.from
            );
            assert_eq!(
                Some((war.len(), war_digest(&war))),
                THIRTY_EIGHTH_WARS[k],
                "row {row}: the war the mint walked"
            );
            let bytes: Vec<(i32, &[u8])> = inner.iter().map(|p| (p.frame, &p.data[..])).collect();
            match human {
                PageHuman::Fights(_) => assert!(
                    orders
                        .iter()
                        .flat_map(|o| &o.2)
                        .all(|c| !matches!(c, crate::commands::Command::Resign { .. })),
                    "row {row}: a fighting human does not resign"
                ),
                PageHuman::Resigns(_) => assert_eq!(
                    bytes.last(),
                    Some(&(12_000, &[0x46, 0, 0, 0, 0][..])),
                    "row {row}: the resignation's bytes"
                ),
                PageHuman::Disbands(_) => assert_eq!(
                    bytes,
                    [
                        (12_000, &[0x00, 1, 0, 0, 0, 0x15, 0, 0, 0, 0][..]),
                        (12_002, &[0x00, 1, 0, 1, 0, 0x15, 0, 0, 0, 0][..]),
                        (12_004, &[0x00, 1, 0, 2, 0, 0x15, 0, 0, 0, 0][..]),
                    ],
                    "row {row}: the disbandings' bytes"
                ),
            }
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_EIGHTH_FRAMES, 0),
                "row {row}: the closing package"
            );
        }
    }

    /// **Each minted file, played back in ours, ends as [`file_end`]
    /// says** (item 5521): the lister's walks issue
    /// their orders as they go, so the file's own packages are played through
    /// the game-end walk ([`walk`](crate::diff::game_end::tests::walk)) and
    /// must close on the same frame with the same winners, losers and types.
    #[test]
    fn the_thirty_eighth_s_files_end_in_ours_as_predicted() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let rows: Vec<usize> = (0..THIRTY_EIGHTH_ROWS.len()).collect();
        let ends = eight_at_a_time(&rows, |&k| {
            // `-1`: not over on any frame, so the whole file is played.
            let last = Some(file_end(k).0).filter(|&e| e >= 0);
            let last = last.unwrap_or(THIRTY_EIGHTH_FRAMES);
            crate::diff::game_end::tests::walk(&loaded, &THIRTY_EIGHTH, k, last)
        });
        let mut wrong = Vec::new();
        for (k, e) in ends.iter().enumerate() {
            let row = THIRTY_EIGHTH_ROWS[k];
            let Some(e) = e else {
                eprintln!("skipping: no {}", battery_file_name(k));
                continue;
            };
            let last = e.over.map_or(-1, |o| o - 1);
            let got = (last, e.won, e.defeated, e.victory_type, e.defeat_type);
            println!("row {row} ends in ours as {got:?}");
            if got != file_end(k) {
                wrong.push(format!("row {row}: {got:?}, not {:?}", file_end(k)));
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The battery as its rows' readers take it: it pins its ends alone. Its games' one
    /// ask is [`Held::asks`].
    pub(crate) const HELD: Held = Held::of_ends(&THIRTY_EIGHTH, &FILE_ENDS);

    /// [`the_thirty_eighth_s_files_end_in_ours_as_predicted`], off the walk's rows.
    #[test]
    fn the_thirty_eighth_s_rows_end_as_predicted() {
        HELD.judged(|k, r| HELD.end(k, r));
    }

    /// The fields of the ends' lines no reader turns red on: whom a leader fell to,
    /// which this battery never pinned, and the army of the fallen, which is
    /// `game_end`'s.
    const UNREAD: &[Field] = &[("end", "fell", 3), ("end", "fell", 4)];

    /// [`Held::fields_are_read`] on the one section this battery reads beside the sums.
    #[test]
    fn every_field_of_the_thirty_eighth_s_ends_is_read() {
        HELD.fields_are_read(&["end"], UNREAD);
    }

    /// **The thirty-eighth's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's. Row 2016:
    /// VICTORY 8, ECONWIN 0, no teams.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2016() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[0]);
    }

    /// Row 2017 (VICTORY 9, the first ending age) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2017() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[1]);
    }

    /// Row 2018 (VICTORY 2, ELIMINATION 0) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2018() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[2]);
    }

    /// Row 2019 (VICTORY 0, ELIMINATION 2) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2019() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[3]);
    }

    /// Row 2020 (VICTORY 0, ELIMINATION 3) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2020() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[4]);
    }

    /// Row 2021 (a Nomad start disbanded under ELIMINATION 3) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2021() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[5]);
    }

    /// Row 2022 (VICTORY 2, ELIMINATION 1) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2022() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[6]);
    }

    /// Row 2023 (VICTORY 2, the human resigning on 12,000) of [`the_thirty_eighth_held_out_games_score_as_pinned_row_2016`]'s eight.
    #[test]
    fn the_thirty_eighth_held_out_games_score_as_pinned_row_2023() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_EIGHTH, &[7]);
    }

    /// **The thirty-eighth's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_eighth_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_EIGHTH);
    }
}
