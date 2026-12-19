//! **Parity held out, thirty-second** (items 5317 and 5350; DECISIONS 196
//! §4, 166 §4, 188 §3 to §5, 189 §1): the first battery chosen by what no
//! game has covered rather than by the row rule's next residue, played on
//! the thirty-first's recipe (`docs/RECGAME.md` §165): the Huge map with
//! eight seats, four teams of two, to 24,000, its human fighting from
//! round 1 ([`WAR_FROM_START`](super::held_fought::WAR_FROM_START)) and the
//! `ai off` toggle a pair ([`Toggle::Pair`](super::held_out::Toggle::Pair)).
//!
//! Ramon asked whether batteries can be made more concise. The last two
//! took sixteen games by the row rule and six parted as found; ten came
//! whole, and a game whole on arrival confirms and finds nothing. So this
//! battery opens on a lister ([`tests::the_thirty_second_s_eight_are_the_least_covered_settings`]):
//! every game the 31 batteries before it declared, counted by its lobby's
//! settings, beside the 161 rule lobbies no battery has played at the Huge
//! size less the two the recipe refuses ([`REFUSED`]); the eight it takes
//! are the rows whose settings the games so far cover least, and the row
//! rule's residue 14 breaks a tie (`docs/RECGAME.md` §170, §184).
//!
//! Every row's human builds, trains and researches by
//! [`building_rule`](super::held_out::building_rule) ([`THIRTY_SECOND_HUMANS`],
//! read off the start) and, from round 1, musters, levies and attack-moves
//! by [`fought_orders`](super::held_fought::fought_orders), computed from
//! our walk of the row's own draft. Declared whole, eight rows, before any
//! file: [`THIRTY_SECOND_ROWS`].

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_out::{Builds, HeldOut, Kinded, Ordering, Scripted};
use super::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};

/// **The eight, in the order the lister chose them**: greedily, each the
/// rule lobby not yet played at the Huge size and not [`REFUSED`] whose
/// rarest settings the Huge games so far (and the rows chosen before it)
/// cover least, ties to residue 14 and then to the row's order. Row 160
/// holds `REVEAL_MAP` 3 and row 19 map 15, which no game has held; rows 14
/// and 24 hold maps 6 and 22, which no Huge game has; rows 159, 114, 142
/// and 27 hold the computers' nations the Huge games hold least. Item
/// 5317 chose 119, 160, 19, 22, 14, 24, 159 and 114; item 5350's
/// declaration printed rows 22 and 119 refused, as the small map's
/// batteries had (`docs/RECGAME.md` §26, §27), and with them passed over
/// the lister keeps the other six and takes 142 and 27, its next two.
#[cfg(test)]
pub(crate) const THIRTY_SECOND_CHOSEN: [usize; 8] = [160, 19, 14, 24, 159, 114, 142, 27];

/// **The thirty-second's rows**: [`THIRTY_SECOND_CHOSEN`] in row order.
pub(crate) const THIRTY_SECOND_ROWS: [usize; 8] = [14, 19, 24, 27, 114, 142, 159, 160];

/// **The rule lobbies the recipe refuses**, each with its refusal's print
/// (item 5350's declaration): [`building_rule`](super::held_out::building_rule)
/// names no human off the start this crate builds from the row seated at
/// the Huge size, as it named none at the small (`docs/RECGAME.md` §26,
/// §27). The lister passes over them, as the row rule passes over residues
/// 2 and 19, and the declaration's test holds each refusal.
#[cfg(test)]
pub(crate) const REFUSED: [(usize, &str); 2] = [
    (22, "slot 0 has no unit 0"),
    (119, "no clear Farm site near the capital"),
];

/// **The thirty-second's additions are the eighteenth's**, as the
/// nineteenth's to the twenty-seventh's: the Huge map (`MAP_SIZE` 5); the
/// six nations item 5100's Huge lobbies add in that seat order; four teams
/// of two by place (0, 1, 0, 1, 2, 3, 2, 3).
pub(crate) const THIRTY_SECOND_EIGHTS: Fours = EIGHTEENTH_EIGHTS;

/// **The seats each row's lobby holds as it stands**, row for row with
/// [`THIRTY_SECOND_ROWS`], so each takes the rest of the six additions
/// ([`Fours::events`]): eight seats. Every row holds two (item 5350's
/// print).
const THIRTY_SECOND_OWN: [usize; 8] = [2, 2, 2, 2, 2, 2, 2, 2];

/// **The extent each row builds at**, row for row with
/// [`THIRTY_SECOND_ROWS`]: the Huge `mapsizes` row, 90 by 90 (a New
/// World, `MAP_STYLE` 16, would build at eleven tenths of it, `docs/START.md`
/// §2, step 1; none of the eight is one).
const THIRTY_SECOND_EXTENTS: [i32; 8] = [90, 90, 90, 90, 90, 90, 90, 90];

/// **The thirty-second's recordings close on frame 24,000**, as the
/// nineteenth's.
pub(crate) const THIRTY_SECOND_FRAMES: i32 = SIXTEENTH_FRAMES;

/// The thirty-second's last round's frame, the sixteenth's: thirty-nine
/// rounds.
pub(crate) const THIRTY_SECOND_ROUND_LAST: i32 = SIXTEENTH_ROUND_LAST;

/// **The thirty-second's rows, as declared** (item 5350, before any file):
/// each row of [`THIRTY_SECOND_ROWS`] with [`THIRTY_SECOND_EIGHTS`] on the
/// page, printed by `RON_HELD_OUT_PRINT=32`. Each is played to
/// [`THIRTY_SECOND_FRAMES`] by its fighting human as `run2527` plus its
/// place.
pub(crate) const HELD_OUT_THIRTY_SECOND: [HeldOut; 8] = [
    HeldOut {
        row: 14,
        capture: "gamelog-run1117-oldworld-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 6; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x5ecadf22e5d1be09,
    },
    HeldOut {
        row: 19,
        capture: "gamelog-run1122-warringstates-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 15; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xad6762631203c70b,
    },
    HeldOut {
        row: 24,
        capture: "gamelog-run1127-britishisles-cover1-clickfree-diagonal.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 22; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xbe256bdfd4e2e015,
    },
    HeldOut {
        row: 27,
        capture: "gamelog-run1146-greatsahara-aztec-alltech-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 3; STARTING_TOWN 2; STARTING_RESOURCES 7; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 8; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x02f04fdb0b2f1e14,
    },
    HeldOut {
        row: 114,
        capture: "gamelog-run1525-southwestmesa-inca-diff2-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 10; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 2; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 2; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Huayna Capac",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x3c7abd6cfd316b8a,
    },
    HeldOut {
        row: 142,
        capture: "gamelog-run957-greatsahara-greek-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 5; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Pericles",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x930928531b590841,
    },
    HeldOut {
        row: 159,
        capture: "gamelog-run998-eastindies-aztec-diff1-start.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 18; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 1; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 1; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player",
            "flags 1; tribe 0; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; Emperor Moctezuma",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0x7495fd8f93b420ee,
    },
    HeldOut {
        row: 160,
        capture: "gamelog-scratch-2026-08-20-2219.txt",
        info: "TEAM_STYLE 1; MAP_STYLE 7; MAP_SIZE 5; PLAYERS 7; MAX_OBSERVERS 0; GAME_SPEED 2; GAME_RULES 1; DIFFICULTY 0; STARTING_TOWN 2; STARTING_RESOURCES 1; STARTING_RESOURCES2 1; TECH_COST 3; REVEAL_MAP 3; POP_LIMIT 5; RUSH_RULES 0; CANNON_TIMES 0; STARTING_TECHNOLOGY 0; STARTING_TECHNOLOGY2 1; ENDING_TECHNOLOGY 7; ELIMINATION 1; VICTORY 0; WONDERWIN 5; SCORE_GOAL 4; POPWIN 8; TIME_LIMIT 1; CHAIRS 3; ECONWIN 2; SCENARIO_TYPE 0; SCRIPT_TYPE 0; MODS 0; (int)seed 12345; checksum_deep 0; checksum_window_size 256; checksum_failure_threshold 0; flags 0",
        players: &[
            "flags 7; tribe 4; who 0; team 0; handicap 0; play 0; pauses 0; diff 2; pop_cap_frame 0; Player 1",
            "flags 1; tribe 11; who 1; team 1; handicap 0; play 1; pauses 0; diff 2; pop_cap_frame 0; William the Conqueror",
            "flags 1; tribe 20; who 2; team 0; handicap 0; play 2; pauses 0; diff 2; pop_cap_frame 0; George Washington",
            "flags 1; tribe 21; who 3; team 1; handicap 0; play 3; pauses 0; diff 2; pop_cap_frame 0; King Vikramaditya VI",
            "flags 1; tribe 12; who 4; team 2; handicap 0; play 4; pauses 0; diff 2; pop_cap_frame 0; Alaric the Visigoth",
            "flags 1; tribe 10; who 5; team 3; handicap 0; play 5; pauses 0; diff 2; pop_cap_frame 0; King Louis XIV",
            "flags 1; tribe 14; who 6; team 2; handicap 0; play 6; pauses 0; diff 2; pop_cap_frame 0; Emperor Shi Huangdi",
            "flags 1; tribe 7; who 7; team 3; handicap 0; play 7; pauses 0; diff 2; pop_cap_frame 0; Queen Cleopatra",
        ],
        digest: 0xdf6aa2841971415f,
    },
];

/// **The thirty-second's humans' builds**, as
/// [`building_rule`](super::held_out::building_rule) reads each off the
/// start this crate builds from its row of [`HELD_OUT_THIRTY_SECOND`]: §9's
/// orders, the square, the kinds' objects, and a building, a train and a
/// research a round to [`THIRTY_SECOND_ROUND_LAST`]. The war beside them is
/// [`fought_orders`](super::held_fought::fought_orders)', walked on the
/// row's draft at the mint and pinned by [`THIRTY_SECOND_WARS`].
pub(crate) const THIRTY_SECOND_HUMANS: [Builds; 8] = [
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
            Some((417, sim::Pos { x: 60768, y: 28128 })),
            Some((418, sim::Pos { x: 59808, y: 26016 })),
            Some((419, sim::Pos { x: 60384, y: 31584 })),
            Some((420, sim::Pos { x: 61728, y: 25824 })),
            Some((423, sim::Pos { x: 59808, y: 28320 })),
            Some((424, sim::Pos { x: 61728, y: 28320 })),
            Some((425, sim::Pos { x: 60768, y: 25056 })),
            Some((425, sim::Pos { x: 60768, y: 29088 })),
            Some((437, sim::Pos { x: 61920, y: 26784 })),
            Some((437, sim::Pos { x: 59808, y: 25056 })),
            Some((437, sim::Pos { x: 58848, y: 27936 })),
            Some((437, sim::Pos { x: 58848, y: 25824 })),
            Some((438, sim::Pos { x: 61728, y: 24864 })),
            Some((522, sim::Pos { x: 62688, y: 27936 })),
            Some((526, sim::Pos { x: 62688, y: 25440 })),
            Some((527, sim::Pos { x: 59808, y: 29280 })),
            Some((528, sim::Pos { x: 58848, y: 28896 })),
            Some((529, sim::Pos { x: 60768, y: 24096 })),
            Some((530, sim::Pos { x: 63840, y: 26976 })),
            Some((531, sim::Pos { x: 57504, y: 30240 })),
            Some((532, sim::Pos { x: 58848, y: 24864 })),
            Some((533, sim::Pos { x: 57888, y: 27360 })),
            Some((530, sim::Pos { x: 60768, y: 30048 })),
            Some((531, sim::Pos { x: 56160, y: 25632 })),
            Some((532, sim::Pos { x: 59808, y: 24096 })),
            Some((533, sim::Pos { x: 63648, y: 26016 })),
            Some((531, sim::Pos { x: 56544, y: 24672 })),
            Some((532, sim::Pos { x: 63648, y: 27936 })),
            Some((531, sim::Pos { x: 56544, y: 23712 })),
            Some((531, sim::Pos { x: 57120, y: 22752 })),
            Some((531, sim::Pos { x: 56160, y: 22752 })),
            Some((534, sim::Pos { x: 62688, y: 24480 })),
            Some((534, sim::Pos { x: 61728, y: 23904 })),
            Some((534, sim::Pos { x: 57888, y: 28704 })),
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
                    scout_to: sim::Pos { x: 46392, y: 18840 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 48864, y: 20064 },
                },
                square: [
                    sim::Pos { x: 46392, y: 21240 },
                    sim::Pos { x: 48792, y: 21240 },
                    sim::Pos { x: 48792, y: 18840 },
                    sim::Pos { x: 46392, y: 18840 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 45216, y: 16032 })),
            Some((417, sim::Pos { x: 47712, y: 21216 })),
            Some((418, sim::Pos { x: 46752, y: 20640 })),
            Some((419, sim::Pos { x: 46176, y: 18912 })),
            Some((420, sim::Pos { x: 48864, y: 21024 })),
            Some((423, sim::Pos { x: 49056, y: 19104 })),
            Some((424, sim::Pos { x: 46752, y: 21600 })),
            Some((425, sim::Pos { x: 45792, y: 20832 })),
            Some((425, sim::Pos { x: 49824, y: 20064 })),
            Some((437, sim::Pos { x: 48096, y: 18144 })),
            Some((437, sim::Pos { x: 47712, y: 22176 })),
            Some((437, sim::Pos { x: 48672, y: 21984 })),
            Some((437, sim::Pos { x: 49824, y: 21024 })),
            Some((438, sim::Pos { x: 49056, y: 18144 })),
            Some((522, sim::Pos { x: 46752, y: 17952 })),
            Some((527, sim::Pos { x: 46752, y: 22560 })),
            Some((527, sim::Pos { x: 48096, y: 17184 })),
            Some((531, sim::Pos { x: 46176, y: 15456 })),
            Some((532, sim::Pos { x: 45600, y: 17952 })),
            Some((530, sim::Pos { x: 49632, y: 21984 })),
            Some((532, sim::Pos { x: 48672, y: 22944 })),
            Some((532, sim::Pos { x: 50784, y: 19680 })),
            Some((533, sim::Pos { x: 45792, y: 22560 })),
            Some((534, sim::Pos { x: 49056, y: 16800 })),
            Some((534, sim::Pos { x: 48480, y: 15840 })),
            Some((417, sim::Pos { x: 44832, y: 22560 })),
            Some((418, sim::Pos { x: 47712, y: 23136 })),
            Some((418, sim::Pos { x: 47136, y: 16800 })),
            Some((418, sim::Pos { x: 50016, y: 17568 })),
            Some((418, sim::Pos { x: 45984, y: 16992 })),
            Some((418, sim::Pos { x: 44640, y: 18336 })),
            Some((418, sim::Pos { x: 45984, y: 23520 })),
            Some((418, sim::Pos { x: 48672, y: 23904 })),
            Some((418, sim::Pos { x: 47712, y: 24096 })),
            Some((418, sim::Pos { x: 51552, y: 18720 })),
            Some((418, sim::Pos { x: 45024, y: 16992 })),
            Some((418, sim::Pos { x: 50976, y: 17568 })),
            Some((418, sim::Pos { x: 50016, y: 16608 })),
            Some((418, sim::Pos { x: 45024, y: 23520 })),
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
                    scout_to: sim::Pos { x: 18936, y: 60312 },
                    capital: 2000,
                    builder: 5,
                    farm_at: sim::Pos { x: 16032, y: 59040 },
                },
                square: [
                    sim::Pos { x: 18936, y: 57912 },
                    sim::Pos { x: 16536, y: 57912 },
                    sim::Pos { x: 16536, y: 60312 },
                    sim::Pos { x: 18936, y: 60312 },
                ],
            },
            crew: &[1, 2, 3, 4],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 20256, y: 55968 })),
            Some((417, sim::Pos { x: 16992, y: 60384 })),
            Some((418, sim::Pos { x: 17952, y: 59232 })),
            Some((419, sim::Pos { x: 20832, y: 58848 })),
            Some((420, sim::Pos { x: 18144, y: 60192 })),
            Some((423, sim::Pos { x: 16032, y: 60768 })),
            Some((424, sim::Pos { x: 17568, y: 57312 })),
            Some((425, sim::Pos { x: 19104, y: 59424 })),
            Some((425, sim::Pos { x: 14880, y: 59616 })),
            Some((437, sim::Pos { x: 15840, y: 57504 })),
            Some((437, sim::Pos { x: 17952, y: 61152 })),
            Some((437, sim::Pos { x: 15072, y: 60576 })),
            Some((437, sim::Pos { x: 19104, y: 60384 })),
            Some((438, sim::Pos { x: 16608, y: 61728 })),
            Some((522, sim::Pos { x: 17952, y: 58272 })),
            Some((526, sim::Pos { x: 18528, y: 56928 })),
            Some((527, sim::Pos { x: 19104, y: 61344 })),
            Some((531, sim::Pos { x: 13728, y: 62496 })),
            Some((531, sim::Pos { x: 20256, y: 62496 })),
            Some((531, sim::Pos { x: 21600, y: 60576 })),
            Some((531, sim::Pos { x: 12768, y: 61536 })),
            Some((532, sim::Pos { x: 20064, y: 59808 })),
            Some((534, sim::Pos { x: 14112, y: 60960 })),
            Some((531, sim::Pos { x: 21216, y: 61536 })),
            Some((531, sim::Pos { x: 14688, y: 63456 })),
            Some((534, sim::Pos { x: 20064, y: 60768 })),
            Some((534, sim::Pos { x: 15840, y: 62880 })),
            Some((531, sim::Pos { x: 20256, y: 55008 })),
            Some((534, sim::Pos { x: 19296, y: 55968 })),
            Some((531, sim::Pos { x: 12768, y: 62496 })),
            Some((531, sim::Pos { x: 21216, y: 62496 })),
            Some((414, sim::Pos { x: 20064, y: 63456 })),
            Some((417, sim::Pos { x: 16608, y: 56544 })),
            Some((417, sim::Pos { x: 15648, y: 61728 })),
            Some((417, sim::Pos { x: 14880, y: 57312 })),
            Some((417, sim::Pos { x: 19488, y: 57312 })),
            Some((417, sim::Pos { x: 13920, y: 58080 })),
            Some((418, sim::Pos { x: 19488, y: 58464 })),
            Some((418, sim::Pos { x: 13920, y: 60000 })),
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
                    scout_to: sim::Pos { x: 43320, y: 9624 },
                    capital: 2000,
                    builder: 4,
                    farm_at: sim::Pos { x: 45984, y: 9888 },
                },
                square: [
                    sim::Pos { x: 43320, y: 12024 },
                    sim::Pos { x: 45720, y: 12024 },
                    sim::Pos { x: 45720, y: 9624 },
                    sim::Pos { x: 43320, y: 9624 },
                ],
            },
            crew: &[1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 12, 13],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((415, sim::Pos { x: 43680, y: 13344 })),
            Some((416, sim::Pos { x: 50208, y: 13344 })),
            Some((417, sim::Pos { x: 47328, y: 9120 })),
            Some((418, sim::Pos { x: 45984, y: 8544 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((421, sim::Pos { x: 43488, y: 12000 })),
            Some((423, sim::Pos { x: 47520, y: 11232 })),
            Some((423, sim::Pos { x: 48288, y: 9120 })),
            Some((424, sim::Pos { x: 48480, y: 11040 })),
            Some((425, sim::Pos { x: 45600, y: 11424 })),
            Some((426, sim::Pos { x: 47328, y: 8160 })),
            Some((427, sim::Pos { x: 45024, y: 10080 })),
            Some((429, sim::Pos { x: 47520, y: 12192 })),
            Some((431, sim::Pos { x: 46560, y: 12384 })),
            Some((437, sim::Pos { x: 48288, y: 8160 })),
            Some((437, sim::Pos { x: 48480, y: 12000 })),
            Some((437, sim::Pos { x: 44640, y: 11040 })),
            Some((437, sim::Pos { x: 49248, y: 8928 })),
            Some((438, sim::Pos { x: 45600, y: 12384 })),
            Some((442, sim::Pos { x: 49056, y: 10080 })),
            Some((446, sim::Pos { x: 49440, y: 11424 })),
            Some((447, sim::Pos { x: 47136, y: 7200 })),
            Some((520, sim::Pos { x: 44256, y: 9120 })),
            Some((525, sim::Pos { x: 46176, y: 7584 })),
            Some((526, sim::Pos { x: 44064, y: 10080 })),
            Some((527, sim::Pos { x: 44640, y: 12000 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((532, sim::Pos { x: 48096, y: 7200 })),
            Some((533, sim::Pos { x: 47520, y: 13152 })),
            Some((534, sim::Pos { x: 48480, y: 12960 })),
            Some((414, sim::Pos { x: 48288, y: 14688 })),
            Some((414, sim::Pos { x: 51168, y: 12384 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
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
                    scout_to: sim::Pos { x: 12792, y: 24984 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 10464, y: 22176 },
                },
                square: [
                    sim::Pos { x: 12792, y: 27384 },
                    sim::Pos { x: 10392, y: 27384 },
                    sim::Pos { x: 10392, y: 24984 },
                    sim::Pos { x: 12792, y: 24984 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 6816, y: 26400 })),
            Some((417, sim::Pos { x: 9120, y: 23712 })),
            Some((418, sim::Pos { x: 8544, y: 22752 })),
            Some((419, sim::Pos { x: 13152, y: 22752 })),
            Some((420, sim::Pos { x: 10080, y: 24288 })),
            Some((423, sim::Pos { x: 9120, y: 24672 })),
            Some((424, sim::Pos { x: 11040, y: 24672 })),
            Some((425, sim::Pos { x: 8160, y: 23712 })),
            Some((425, sim::Pos { x: 10080, y: 21024 })),
            Some((437, sim::Pos { x: 12192, y: 23136 })),
            Some((437, sim::Pos { x: 10080, y: 25248 })),
            Some((437, sim::Pos { x: 9120, y: 21216 })),
            Some((437, sim::Pos { x: 12192, y: 24096 })),
            Some((438, sim::Pos { x: 8160, y: 24672 })),
            Some((522, sim::Pos { x: 11040, y: 21216 })),
            Some((526, sim::Pos { x: 9120, y: 25632 })),
            Some((527, sim::Pos { x: 11040, y: 25632 })),
            Some((528, sim::Pos { x: 12000, y: 25056 })),
            Some((529, sim::Pos { x: 7200, y: 23712 })),
            Some((530, sim::Pos { x: 10080, y: 20064 })),
            Some((531, sim::Pos { x: 13152, y: 19680 })),
            Some((532, sim::Pos { x: 8160, y: 21024 })),
            Some((533, sim::Pos { x: 9120, y: 20256 })),
            Some((530, sim::Pos { x: 10080, y: 26208 })),
            Some((531, sim::Pos { x: 7584, y: 19104 })),
            Some((532, sim::Pos { x: 11040, y: 20256 })),
            Some((533, sim::Pos { x: 13152, y: 23712 })),
            Some((531, sim::Pos { x: 14112, y: 20640 })),
            Some((534, sim::Pos { x: 8160, y: 25632 })),
            Some((531, sim::Pos { x: 8736, y: 18528 })),
            Some((531, sim::Pos { x: 11424, y: 18528 })),
            Some((531, sim::Pos { x: 5472, y: 21792 })),
            Some((534, sim::Pos { x: 7200, y: 24672 })),
            Some((534, sim::Pos { x: 13152, y: 24672 })),
            Some((534, sim::Pos { x: 12000, y: 26016 })),
            Some((414, sim::Pos { x: 5472, y: 24480 })),
            Some((414, sim::Pos { x: 5856, y: 25440 })),
            Some((414, sim::Pos { x: 7776, y: 27360 })),
            Some((414, sim::Pos { x: 12384, y: 18720 })),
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
                    scout_to: sim::Pos { x: 46392, y: 11160 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 47520, y: 9120 },
                },
                square: [
                    sim::Pos { x: 46392, y: 13560 },
                    sim::Pos { x: 48792, y: 13560 },
                    sim::Pos { x: 48792, y: 11160 },
                    sim::Pos { x: 46392, y: 11160 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 45984, y: 10656 })),
            Some((418, sim::Pos { x: 45984, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 48096, y: 10080 })),
            Some((423, sim::Pos { x: 48096, y: 11040 })),
            Some((424, sim::Pos { x: 46368, y: 11616 })),
            Some((425, sim::Pos { x: 48480, y: 9120 })),
            Some((425, sim::Pos { x: 45024, y: 10080 })),
            Some((437, sim::Pos { x: 47136, y: 8160 })),
            Some((437, sim::Pos { x: 45024, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 11040 })),
            Some((437, sim::Pos { x: 48096, y: 8160 })),
            Some((438, sim::Pos { x: 49056, y: 11232 })),
            Some((522, sim::Pos { x: 49056, y: 10080 })),
            Some((526, sim::Pos { x: 45408, y: 12000 })),
            Some((527, sim::Pos { x: 46368, y: 12576 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 47520, y: 7200 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 49056, y: 8160 })),
            Some((533, sim::Pos { x: 46560, y: 7200 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 47328, y: 12960 })),
            Some((533, sim::Pos { x: 49056, y: 12192 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((534, sim::Pos { x: 48480, y: 7200 })),
            Some((534, sim::Pos { x: 45408, y: 12960 })),
            Some((534, sim::Pos { x: 48288, y: 13152 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
            Some((414, sim::Pos { x: 51552, y: 8160 })),
            Some((414, sim::Pos { x: 51168, y: 7200 })),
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
                    scout_to: sim::Pos { x: 24312, y: 63384 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 22752, y: 62304 },
                },
                square: [
                    sim::Pos { x: 24312, y: 60984 },
                    sim::Pos { x: 21912, y: 60984 },
                    sim::Pos { x: 21912, y: 63384 },
                    sim::Pos { x: 24312, y: 63384 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 23520, y: 57888 })),
            Some((417, sim::Pos { x: 21600, y: 63456 })),
            Some((418, sim::Pos { x: 20640, y: 61344 })),
            Some((419, sim::Pos { x: 21600, y: 60576 })),
            Some((420, sim::Pos { x: 22752, y: 61344 })),
            Some((423, sim::Pos { x: 20640, y: 63648 })),
            Some((424, sim::Pos { x: 23328, y: 63264 })),
            Some((425, sim::Pos { x: 19488, y: 62304 })),
            Some((425, sim::Pos { x: 23712, y: 62304 })),
            Some((437, sim::Pos { x: 21600, y: 64416 })),
            Some((437, sim::Pos { x: 19680, y: 61344 })),
            Some((437, sim::Pos { x: 19680, y: 63264 })),
            Some((437, sim::Pos { x: 23712, y: 61344 })),
            Some((438, sim::Pos { x: 20640, y: 64608 })),
            Some((522, sim::Pos { x: 22752, y: 60384 })),
            Some((526, sim::Pos { x: 19680, y: 64224 })),
            Some((527, sim::Pos { x: 24288, y: 63264 })),
            Some((528, sim::Pos { x: 18528, y: 62304 })),
            Some((529, sim::Pos { x: 24672, y: 62304 })),
            Some((531, sim::Pos { x: 17568, y: 58848 })),
            Some((531, sim::Pos { x: 17760, y: 57888 })),
            Some((532, sim::Pos { x: 18720, y: 61344 })),
            Some((533, sim::Pos { x: 18720, y: 63264 })),
            Some((534, sim::Pos { x: 24672, y: 61344 })),
            Some((531, sim::Pos { x: 18720, y: 64416 })),
            Some((534, sim::Pos { x: 17760, y: 63264 })),
            Some((534, sim::Pos { x: 25632, y: 62304 })),
            Some((531, sim::Pos { x: 25632, y: 61344 })),
            Some((534, sim::Pos { x: 25632, y: 63264 })),
            Some((531, sim::Pos { x: 25440, y: 60384 })),
            Some((414, sim::Pos { x: 17568, y: 62304 })),
            Some((417, sim::Pos { x: 21792, y: 59616 })),
            Some((417, sim::Pos { x: 19680, y: 60384 })),
            Some((417, sim::Pos { x: 23712, y: 60384 })),
            Some((417, sim::Pos { x: 22752, y: 59424 })),
            Some((417, sim::Pos { x: 22176, y: 65376 })),
            Some((418, sim::Pos { x: 18720, y: 60384 })),
            Some((418, sim::Pos { x: 22368, y: 58464 })),
            Some((418, sim::Pos { x: 18528, y: 59424 })),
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
                    scout_to: sim::Pos { x: 44856, y: 11160 },
                    capital: 2000,
                    builder: 3,
                    farm_at: sim::Pos { x: 45984, y: 10656 },
                },
                square: [
                    sim::Pos { x: 44856, y: 13560 },
                    sim::Pos { x: 47256, y: 13560 },
                    sim::Pos { x: 47256, y: 11160 },
                    sim::Pos { x: 44856, y: 11160 },
                ],
            },
            crew: &[1, 2, 4, 5],
            camp: Some(2001),
            capital_uid: 0,
            seats: 8,
        },
        places: &[
            Some((414, sim::Pos { x: 50208, y: 6816 })),
            Some((417, sim::Pos { x: 46944, y: 11232 })),
            Some((418, sim::Pos { x: 47520, y: 9312 })),
            Some((419, sim::Pos { x: 45024, y: 8160 })),
            Some((420, sim::Pos { x: 47904, y: 11232 })),
            Some((423, sim::Pos { x: 48480, y: 9504 })),
            Some((424, sim::Pos { x: 45984, y: 11616 })),
            Some((425, sim::Pos { x: 47712, y: 8352 })),
            Some((425, sim::Pos { x: 45024, y: 10656 })),
            Some((437, sim::Pos { x: 45984, y: 9120 })),
            Some((437, sim::Pos { x: 45024, y: 9696 })),
            Some((437, sim::Pos { x: 46944, y: 12192 })),
            Some((437, sim::Pos { x: 48672, y: 8544 })),
            Some((438, sim::Pos { x: 47904, y: 12192 })),
            Some((522, sim::Pos { x: 45024, y: 11616 })),
            Some((526, sim::Pos { x: 45984, y: 12576 })),
            Some((527, sim::Pos { x: 47328, y: 7392 })),
            Some((528, sim::Pos { x: 44064, y: 10080 })),
            Some((529, sim::Pos { x: 46944, y: 13152 })),
            Some((531, sim::Pos { x: 43680, y: 13344 })),
            Some((531, sim::Pos { x: 50208, y: 13344 })),
            Some((532, sim::Pos { x: 48864, y: 12192 })),
            Some((533, sim::Pos { x: 48288, y: 7392 })),
            Some((531, sim::Pos { x: 48288, y: 5472 })),
            Some((531, sim::Pos { x: 42336, y: 8736 })),
            Some((532, sim::Pos { x: 44064, y: 9120 })),
            Some((533, sim::Pos { x: 49824, y: 11232 })),
            Some((531, sim::Pos { x: 51552, y: 11424 })),
            Some((534, sim::Pos { x: 45024, y: 12576 })),
            Some((531, sim::Pos { x: 45600, y: 14688 })),
            Some((531, sim::Pos { x: 48288, y: 14688 })),
            Some((531, sim::Pos { x: 51168, y: 12384 })),
            Some((534, sim::Pos { x: 47904, y: 13152 })),
            Some((534, sim::Pos { x: 49248, y: 7392 })),
            Some((534, sim::Pos { x: 45984, y: 13536 })),
            Some((414, sim::Pos { x: 44640, y: 14304 })),
            Some((414, sim::Pos { x: 49248, y: 14304 })),
            Some((414, sim::Pos { x: 51552, y: 8160 })),
            Some((414, sim::Pos { x: 51168, y: 7200 })),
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

/// **The war each row's file carries** (item 5350), row for row with
/// [`THIRTY_SECOND_ROWS`]: the packages the file holds beyond its building
/// human's (the toggle pair's included), as `(count, war_digest)`
/// ([`war_digest`](super::held_fought::war_digest)), pinned off the
/// mint's walk (`RON_THIRTY_SECOND_OUT`, item 5355's drafts of 2026-12-18)
/// and held against each file. Every row carries one.
pub(crate) const THIRTY_SECOND_WARS: [Option<(usize, u64)>; 8] = [
    Some((136, 0xf45fef1e4fc30414)),
    Some((33, 0xa7c02cb90dec3b71)),
    Some((137, 0x6c7c40fb7b684173)),
    Some((61, 0x03c7c8eae2222fb3)),
    Some((133, 0xc2a5e187a4724101)),
    Some((134, 0x29496d9fbd53ff6b)),
    Some((137, 0xa54644dcb7841f7e)),
    Some((156, 0xb8805a0d4c5f0e8a)),
];

/// **The thirty-second's pins**, row for row with [`THIRTY_SECOND_ROWS`]:
/// `None` while a row is untaken (item 5350's declaration).
/// The `// runNNNN: row R` line over each entry is what `repin_held.py`
/// keys on, by its run (`REPLAYED`): the thirteenth battery's table holds the
/// same row numbers.
/// Spread one entry under each line from the declaration (item 5178's
/// journal, "For the Loop").
pub(crate) const THIRTY_SECOND_SCORES: [Option<super::held_out::FirstScore>; 8] = [
    // run2527: row 14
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
    // run2528: row 19
    Some(super::held_out::FirstScore {
        last: Some(23759),
        found: super::held_out::Score {
            states: 23760,
            agreed: [0, 0, 23760, 5473, 6920, 1, 0, 0, 0, 4897, 0, 0],
            first: &[
                ("units", (0, Some(2563717434), 2292986406)),
                ("builds", (0, Some(935294502), 1074362122)),
                ("ammo", (5404, Some(1805847851), 1)),
                ("deaths", (6114, Some(1622478210), 1)),
                ("groups", (1, Some(3103912481), 763162974)),
                ("guys", (0, Some(1806482904), 1001438216)),
                ("leaders", (0, Some(1922675414), 1936241356)),
                ("cities", (0, Some(436807820), 1821255756)),
                ("items", (0, Some(3507426938), 2676954746)),
                ("goods", (0, Some(2291431596), 2245294252)),
                ("world", (0, Some(254478399), 3779958934)),
            ],
            over: Some(19832),
        },
        // Item 5360: a kept start gives a teammate built early its own
        // cell (`empire_slot`), so state 0 agrees on every line and the
        // first parting is state 1's builds and leaders. Item 5371: whole,
        // 23,760 of 23,760 on every line (1 → whole on builds and leaders):
        // `plan_strategy`'s sea-class-2 arm writes leaders 1, 3, 4, 5 and 7's
        // `strategy[3]` 0x09, and setup's `compute_all_territory` flags every
        // region for the first tick's refind, so seat 0's camp (2001) reads
        // `gather_max` 0 inside seat 6's borders.
        moved: Some(super::held_out::Score {
            states: 23760,
            agreed: [23760; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2529: row 24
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
    // run2530: row 27
    Some(super::held_out::FirstScore {
        last: Some(8729),
        found: super::held_out::Score {
            states: 8730,
            agreed: [
                8730, 8730, 8730, 8730, 8730, 8730, 8730, 8730, 8730, 8730, 8730, 8730,
            ],
            first: &[],
            over: None,
        },
        moved: None,
    }),
    // run2531: row 114
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                23831, 23847, 24001, 23835, 23834, 23863, 23832, 23847, 23848, 24001, 24001, 23837,
            ],
            first: &[
                ("units", (23831, Some(3853306445), 3138701897)),
                ("builds", (23847, Some(910224017), 1514531470)),
                ("ammo", (23835, Some(544498158), 3600048547)),
                ("deaths", (23834, Some(2899356100), 2894965187)),
                ("groups", (23849, Some(1391121545), 2041435251)),
                ("guys", (23832, Some(632719927), 1947961964)),
                ("leaders", (23832, Some(2174017842), 3829195060)),
                ("cities", (23847, Some(1629005375), 1051698728)),
                ("world", (23837, Some(4239016628), 3270525578)),
            ],
            over: None,
        },
        // Item 5359 (`docs/RECGAME.md` §186): `compare_target`'s raid arm
        // reads the searcher's own `unit_masks & 0x40000` (`bVar3`), so
        // who 5's raiding Hoplites `5/61`, the bit clear, weigh a peasant at
        // `+9,000,000` and re-search onto the Citizen `1/195` beside them
        // on 23831, not the wounded `1/197`; units 23831, guys 23832, deaths
        // 23834, ammo 23835, world 23837, builds and leaders 23847, cities
        // 23848, groups 23863 -> whole (24001): row 114 reads whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
    // run2532: row 142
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
    // run2533: row 159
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
    // run2534: row 160
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [
                24001, 5099, 24001, 24001, 24001, 24001, 24001, 0, 24001, 23999, 24001, 0,
            ],
            first: &[
                ("builds", (2277, Some(2016885994), 357776650)),
                ("leaders", (0, Some(255251548), 589091980)),
                ("items", (234, Some(1240453195), 1067438151)),
                ("world", (0, Some(1036981423), 1938886567)),
            ],
            over: None,
        },
        // Item 5361 (`docs/RECGAME.md` §188): under `REVEAL_MAP` 3
        // `GameDaemon::update_all_seen` does nothing, and `Leader::init`
        // starts every slot's `treaties` at 1. On state 1, fog byte 3731
        // reads `seen2` 0x05 in ours and 0x01 in theirs (the frame-0 team share), and
        // who 7's `explored` 0x2d and 0x2c. Leaders and world 0 -> 24,001,
        // items 23,999 -> 24,001, builds 5,099 -> 24,001: the row whole.
        moved: Some(super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        }),
    }),
];

/// **The thirty-second's line**: the games whole of those taken, and the
/// games taken, from [`THIRTY_SECOND_SCORES`] alone. Item 5350's
/// declaration: (0, 0). **Computed from its declaration** (DECISIONS 184
/// §4): a row's landing writes its own `moved` and nothing here.
pub(crate) const THIRTY_SECOND_LINE: (usize, usize) =
    super::held_out::line_of(&THIRTY_SECOND_SCORES);

/// **The thirty-second battery** (item 5350; DECISIONS 179 §4, 188 §3), a
/// `Battery` from its declaration, so the fold, the seam walk, the game-end
/// walk, the as-found strata, the open line and `tools/repin_held.py`
/// (its row set by run) read it as they read the thirty-one. Item 5350
/// mints every file; row `k` is `run2527 + k`.
pub(crate) const THIRTY_SECOND: super::held_out::Battery = super::held_out::Battery {
    label: "Parity held out, thirty-second",
    item: 5350,
    run: 2527,
    runs: &[],
    items: &[],
    table: &HELD_OUT_THIRTY_SECOND,
    scores: &THIRTY_SECOND_SCORES,
    scores_name: "THIRTY_SECOND_SCORES",
    line: THIRTY_SECOND_LINE,
    frames: THIRTY_SECOND_FRAMES,
};

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::held_sixteenth::seated_page;
    use crate::diff::held_sixteenth::tests::{built, desk};

    /// **The thirty-second's war** (DECISIONS 188 §3): from round 1, one
    /// soldier a package.
    const WAR: super::super::held_fought::War = super::super::held_fought::WAR_FROM_START;

    /// **The thirty-second's toggle**: a pair, on `600 r + 2` and `+ 4`.
    const TOGGLE: super::super::held_out::Toggle = super::super::held_out::Toggle::Pair;

    /// Where row `k`'s file and take sit: `held_out::tests::paths`, off
    /// [`THIRTY_SECOND`].
    fn paths(k: usize) -> (Option<std::path::PathBuf>, Option<std::path::PathBuf>) {
        super::super::held_out::tests::paths(&THIRTY_SECOND, k)
    }

    /// Row `k`'s recording's name.
    fn file_name(k: usize) -> String {
        format!(
            "item{}-row{:03}-{THIRTY_SECOND_FRAMES}.rcx",
            THIRTY_SECOND.item_of(k),
            THIRTY_SECOND_ROWS[k]
        )
    }

    /// **The rows whose start a rule moved after their file was minted**
    /// (item 5360). Row 19's file holds the building human
    /// [`building_rule`](super::super::held_out::building_rule) read off a
    /// start that put seats 1/2 and 5/6 on each other's cells; with
    /// `empire_slot` the rule reads other places off the corrected start.
    /// The file is the game both sides play, so its orders stand and
    /// [`THIRTY_SECOND_HUMANS`] keeps them; the declaration checks such a
    /// row reads a different human now, so the entry cannot outlive its
    /// cause.
    const MOVED_STARTS: &[usize] = &[19];

    /// **Refusals a later item lifted.** Row 22 (East Meets West under
    /// teams) was refused at the declaration because its map was: the start
    /// held no object, so `slot 0 has no unit 0`. Item 5378 composes the map
    /// and the recipe names a human off it. [`REFUSED`] keeps the row: the
    /// lister chose the thirty-second's eight with it passed over, and a
    /// declared battery's rows do not move. The declaration checks the
    /// recipe takes the row now, so the entry cannot outlive its cause.
    /// Seen red at the merge of 2026-12-19, on the old assertion.
    const COMPOSED_SINCE: &[usize] = &[22];

    /// **The thirty-second declaration** (item 5350's first act, before any
    /// file): each row of [`THIRTY_SECOND_ROWS`] with [`THIRTY_SECOND_EIGHTS`]
    /// on the page, from its own two seats, holds `MAP_SIZE 5` and eight
    /// seats on four teams of two; the start this crate builds from that
    /// block is [`THIRTY_SECOND_EXTENTS`]' square; and the building human
    /// [`building_rule`](super::super::held_out::building_rule) reads off
    /// it is the row's of [`THIRTY_SECOND_HUMANS`]. `RON_HELD_OUT_PRINT=32`
    /// prints both tables as Rust.
    #[test]
    fn the_thirty_second_rows_are_the_rule_s_on_the_huge_map_with_eight_seats() {
        let Some(d) = desk() else { return };
        let print = std::env::var("RON_HELD_OUT_PRINT").is_ok_and(|v| v == "32");
        let mut table = Vec::new();
        let mut humans = Vec::new();
        for (k, &row) in THIRTY_SECOND_ROWS.iter().enumerate() {
            let c = seated_page(
                &d.roster,
                &d.lobbies,
                row,
                &THIRTY_SECOND_EIGHTS,
                THIRTY_SECOND_OWN[k],
            )
            .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            assert_eq!(c.seats.len(), 8, "row {row}: eight seats");
            let teams: Vec<i32> = c.seats.iter().map(|s| s.team).collect();
            assert_eq!(
                teams,
                THIRTY_SECOND_EIGHTS.teams.to_vec(),
                "row {row}: four teams of two"
            );
            let (info, players, digest) = super::super::held_out::columns(&c.lines());
            assert!(
                info.contains("; MAP_SIZE 5; "),
                "row {row}: the Huge map: {info}"
            );
            let (b, notes) = built(&d, &c);
            assert_eq!(
                (b.sim.world.width(), b.sim.world.height()),
                (THIRTY_SECOND_EXTENTS[k], THIRTY_SECOND_EXTENTS[k]),
                "row {row}: the Huge map's extent; notes {notes:?}"
            );
            let got = super::super::held_out::building_rule(&b, THIRTY_SECOND_ROUND_LAST);
            if print {
                table.push(format!(
                    "    HeldOut {{\n        row: {row},\n        capture: {:?},\n        info: {info:?},\n        players: &[\n{}        ],\n        digest: {digest:#018x},\n    }},",
                    d.lobbies[row].captures[0],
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
            let want = &HELD_OUT_THIRTY_SECOND[k];
            assert_eq!(
                (
                    row,
                    d.lobbies[row].captures[0].as_str(),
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
                "row {row}: the lobby the rule named, seated"
            );
            if MOVED_STARTS.contains(&row) {
                assert_ne!(
                    got,
                    Ok(THIRTY_SECOND_HUMANS[k]),
                    "row {row}: listed in MOVED_STARTS, yet the rule reads the minted human"
                );
                continue;
            }
            assert_eq!(
                got,
                Ok(THIRTY_SECOND_HUMANS[k]),
                "row {row}: the human the rule names"
            );
        }
        for (row, why) in REFUSED {
            let c = seated_page(&d.roster, &d.lobbies, row, &THIRTY_SECOND_EIGHTS, 2)
                .unwrap_or_else(|why| panic!("row {row}: the page: {why}"));
            let (b, _) = built(&d, &c);
            let got = super::super::held_out::building_rule(&b, THIRTY_SECOND_ROUND_LAST);
            if COMPOSED_SINCE.contains(&row) {
                assert!(
                    got.is_ok(),
                    "row {row}: listed in COMPOSED_SINCE, yet the recipe still refuses it: {:?}",
                    got.err()
                );
                continue;
            }
            assert_eq!(
                got.err(),
                Some(why.to_string()),
                "row {row}: the recipe refuses it, and the lister passes it over"
            );
        }
        if print {
            println!(
                "pub(crate) const HELD_OUT_THIRTY_SECOND: [HeldOut; {}] = [\n{}\n];",
                table.len(),
                table.join("\n")
            );
            println!(
                "pub(crate) const THIRTY_SECOND_HUMANS: [Builds; {}] = [\n{}\n];",
                humans.len(),
                humans.join("\n")
            );
        }
    }

    /// **The packages a row's file holds beyond its building human's**:
    /// the war, as [`fought_orders`](super::super::held_fought::fought_orders)
    /// adds it. The building human's are [`TOGGLE`]'s.
    fn war_of(k: usize, orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = super::super::held_out::building_orders_with(
            &THIRTY_SECOND_HUMANS[k],
            THIRTY_SECOND_ROUND_LAST,
            TOGGLE,
        );
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **The thirty-second's files are minted** (item 5350): opt-in by
    /// `RON_THIRTY_SECOND_DRAFTS=<dir>`, holding `row<RRR>.rcx` for each row
    /// to mint, the client's idle recording of the row (`client --record
    /// --headless --page-of <capture> --set MAP_SIZE=5 --seat 20 --seat 21
    /// --seat 12 --seat 10 --seat 14 --seat 7 --team 0=0 --team 1=1 --team
    /// 2=0 --team 3=1 --team 4=2 --team 5=3 --team 6=2 --team 7=3 --frame
    /// 1`), and `RON_THIRTY_SECOND_OUT=<dir>`. The start built from each
    /// draft's header must give the rule the row's human; the packages are
    /// minted again with its fighting orders, [`fought_orders`] walked on the
    /// draft (the building human's with [`TOGGLE`]'s pair, and [`WAR`], from
    /// round 1), closing on
    /// [`THIRTY_SECOND_FRAMES`], never over a file. Each row's war prints
    /// as its [`THIRTY_SECOND_WARS`] entry.
    ///
    /// [`fought_orders`]: super::super::held_fought::fought_orders
    #[test]
    fn the_thirty_second_s_files_are_minted() {
        let (Some(drafts), Some(out)) = (
            std::env::var_os("RON_THIRTY_SECOND_DRAFTS"),
            std::env::var_os("RON_THIRTY_SECOND_OUT"),
        ) else {
            eprintln!("skipping: RON_THIRTY_SECOND_DRAFTS and RON_THIRTY_SECOND_OUT name nothing");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_SECOND_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let mut rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let built = crate::checksum::playback::recording_start(&loaded, &rec);
            assert_eq!(
                super::super::held_out::building_rule(&built, THIRTY_SECOND_ROUND_LAST),
                Ok(THIRTY_SECOND_HUMANS[k]),
                "row {row}: the draft's start"
            );
            let leader =
                crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
            let (orders, idle) = super::super::held_fought::fought_orders(
                &loaded,
                &rec,
                &THIRTY_SECOND_HUMANS[k],
                THIRTY_SECOND_ROUND_LAST,
                WAR,
                TOGGLE,
            );
            let war = war_of(k, &orders);
            eprintln!(
                "row {row}: THIRTY_SECOND_WARS[{k}] = Some(({}, {:#018x})); marches idle on {idle:?}",
                war.len(),
                super::super::held_fought::war_digest(&war)
            );
            rec.packages = crate::recgame::minted_packages(leader, &orders, THIRTY_SECOND_FRAMES)
                .expect("the orders mint");
            let path = std::path::Path::new(&out).join(file_name(k));
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
    }

    /// **The thirty-second's war, measured on the drafts** (DECISIONS 188 §3,
    /// item 5350's declaration): opt-in by `RON_WAR_MEASURE=<dir>`, the
    /// mint's drafts. Each row's file is walked once, [`WAR`] with
    /// [`TOGGLE`], and printed as the twenty-eighth's
    /// `a_war_s_shape_is_measured_on_the_drafts` prints a shape: the war's
    /// packages by kind, its marches and their soldiers, how many are sent
    /// while the computers' AI is on (read off the file's own toggles), and
    /// the frame our walk ends the game on. Nothing is held: the mint's
    /// [`THIRTY_SECOND_WARS`] is the pin.
    #[test]
    fn the_thirty_second_s_war_is_measured_on_the_drafts() {
        use super::super::held_fought::fought_walk;
        use crate::commands::Command;
        let Some(drafts) = std::env::var_os("RON_WAR_MEASURE") else {
            eprintln!("skipping: RON_WAR_MEASURE names no drafts");
            return;
        };
        let inst = crate::testenv::install().expect("an install");
        let loaded = crate::load::load(&inst).unwrap();
        for (k, &row) in THIRTY_SECOND_ROWS.iter().enumerate() {
            let draft = std::path::Path::new(&drafts).join(format!("row{row:03}.rcx"));
            if !draft.is_file() {
                eprintln!("row {row}: no draft");
                continue;
            }
            let rec = crate::recgame::read(&draft.to_string_lossy()).expect("the draft");
            let w = fought_walk(
                &loaded,
                &rec,
                &THIRTY_SECOND_HUMANS[k],
                THIRTY_SECOND_ROUND_LAST,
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
            let added = war_of(k, &w.orders);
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
                "WAR row {row} from {} levy {} toggles {toggles:?}: packages {} · research {research} · placed {placed} · levies {levies} · marches {} ({} with the AI on) of {} soldiers, largest {}, {:?} to {:?} · idle {} · over {:?}",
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

    /// **The thirty-second's files carry the declared lobby and orders**:
    /// `MAP_SIZE` 5 and `PLAYERS` 7 (the seats less one) in each file's
    /// option bytes, its eight active slots the declaration's rows slot for
    /// slot, its packages the frame-0 order, the row's building human's
    /// orders with [`TOGGLE`]'s pair, its war (slot 0's, from round 1, as
    /// [`THIRTY_SECOND_WARS`] pins it), and the closing package on
    /// [`THIRTY_SECOND_FRAMES`].
    #[test]
    fn the_thirty_second_s_files_carry_the_declared_lobby_and_orders() {
        let size = crate::lobby::SETTINGS
            .iter()
            .position(|s| *s == "MAP_SIZE")
            .unwrap();
        let field = |row: &str, key: &str| -> i64 {
            row.split("; ")
                .find_map(|kv| kv.strip_prefix(key)?.strip_prefix(' ')?.parse().ok())
                .unwrap_or_else(|| panic!("{key} in {row}"))
        };
        for (k, held) in HELD_OUT_THIRTY_SECOND.iter().enumerate() {
            let (Some(rcx), _) = paths(k) else {
                eprintln!("skipping: no {}", file_name(k));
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
            let active: Vec<_> = rec.slots.iter().filter(|s| s.active()).collect();
            assert_eq!(active.len(), held.players.len(), "row {}: seats", held.row);
            for (slot, row) in active.iter().zip(held.players) {
                let got = [
                    i64::from(slot.flags),
                    i64::from(slot.tribe),
                    i64::from(slot.who),
                    i64::from(slot.team),
                    i64::from(slot.handicap),
                    i64::from(slot.play),
                ];
                let want = ["flags", "tribe", "who", "team", "handicap", "play"]
                    .map(|key| field(row, key));
                assert_eq!(got, want, "row {}: {row}", held.row);
            }
            let orders: Vec<_> = rec.packages[1..rec.packages.len() - 1]
                .iter()
                .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
                .collect();
            let war = war_of(k, &orders);
            let mut built_only = orders.clone();
            built_only.retain(|o| !war.contains(o));
            assert_eq!(
                built_only,
                super::super::held_out::building_orders_with(
                    &THIRTY_SECOND_HUMANS[k],
                    THIRTY_SECOND_ROUND_LAST,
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
                THIRTY_SECOND_WARS[k],
                "row {}: the war the mint walked",
                held.row
            );
            let last = rec.packages.last().unwrap();
            assert_eq!(
                (last.frame, last.data.len()),
                (THIRTY_SECOND_FRAMES, 0),
                "row {}: the closing package",
                held.row
            );
        }
    }

    /// **The thirty-second's games score as pinned**: each row's file against
    /// its run's take, every state to the pin's last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict). A take with
    /// no pin is red, unless it is in flight or another tree's.
    ///
    /// One row a test since the pass of 2026-12-17, as the sixteenth to the
    /// twenty-eighth stand (`neon/gate-performance`): the gate schedules a
    /// game a slot, and a row's lane names its own row's test.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_14() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[0]);
    }

    /// Row 19 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_19() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[1]);
    }

    /// Row 24 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_24() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[2]);
    }

    /// Row 27 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_27() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[3]);
    }

    /// Row 114 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_114() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[4]);
    }

    /// Row 142 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_142() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[5]);
    }

    /// Row 159 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_159() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[6]);
    }

    /// Row 160 of [`the_thirty_second_held_out_games_score_as_pinned_row_14`]'s eight.
    #[test]
    fn the_thirty_second_held_out_games_score_as_pinned_row_160() {
        super::super::held_out::tests::games_score_rows_as_pinned(&THIRTY_SECOND, &[7]);
    }

    /// **The thirty-second's line, from its pins alone**: the games whole now
    /// of those taken, and the games taken.
    #[test]
    fn the_thirty_second_held_out_line_reads_as_pinned() {
        super::super::held_out::tests::line_reads_as_pinned(&THIRTY_SECOND);
    }

    use crate::diff::held_out::{BATTERIES, Battery};
    use std::collections::{BTreeMap, BTreeSet};

    /// The `GAMEINFO` keys the lister reads as **the rules**: every key of
    /// the block a lobby can set that is neither the map, the ages, the
    /// difficulty nor the seats, and that is not the recipe's own
    /// (`MAP_SIZE`, `TEAM_STYLE`, `PLAYERS`) or the run's (`seed`, the
    /// checksum keys, `flags`).
    pub(crate) const RULES: [&str; 22] = [
        "GAME_SPEED",
        "GAME_RULES",
        "STARTING_TOWN",
        "STARTING_RESOURCES",
        "STARTING_RESOURCES2",
        "TECH_COST",
        "REVEAL_MAP",
        "POP_LIMIT",
        "RUSH_RULES",
        "CANNON_TIMES",
        "STARTING_TECHNOLOGY2",
        "ELIMINATION",
        "VICTORY",
        "WONDERWIN",
        "SCORE_GOAL",
        "POPWIN",
        "TIME_LIMIT",
        "CHAIRS",
        "ECONWIN",
        "SCENARIO_TYPE",
        "SCRIPT_TYPE",
        "MODS",
    ];

    /// One setting a game holds: its dimension and its value.
    pub(crate) type Setting = (String, String);

    /// A lobby read as the lister reads it: the `GAMEINFO` keys, and each
    /// seat's keys.
    pub(crate) struct Read {
        pub(crate) info: BTreeMap<String, String>,
        pub(crate) seats: Vec<BTreeMap<String, String>>,
    }

    fn pairs<'a>(parts: impl Iterator<Item = &'a str>) -> BTreeMap<String, String> {
        parts
            .filter_map(|p| {
                let p = p.trim();
                let p = p.strip_prefix("(int)").unwrap_or(p);
                let (k, v) = p.split_once(' ')?;
                Some((k.to_string(), v.to_string()))
            })
            .collect()
    }

    /// A declared game's lobby: [`HeldOut`](super::super::held_out::HeldOut)'s
    /// two written-out columns.
    pub(crate) fn read_declared(info: &str, players: &[&str]) -> Read {
        Read {
            info: pairs(info.split("; ")),
            seats: players.iter().map(|p| pairs(p.split("; "))).collect(),
        }
    }

    /// A rule lobby on disk: its `GAMEINFO` lines, a seat opening at each
    /// `BEGIN PLAYER`.
    pub(crate) fn read_on_disk(lines: &[String]) -> Read {
        let (mut info, mut seats) = (Vec::new(), Vec::<Vec<&str>>::new());
        for l in lines {
            if l == "BEGIN PLAYER" {
                seats.push(Vec::new());
            } else if let Some(s) = seats.last_mut() {
                s.push(l);
            } else {
                info.push(l.as_str());
            }
        }
        Read {
            info: pairs(info.into_iter()),
            seats: seats.into_iter().map(|s| pairs(s.into_iter())).collect(),
        }
    }

    /// **A game's settings**, one a dimension and value: the map
    /// (`MAP_STYLE`), the ages (`STARTING_TECHNOLOGY`, `ENDING_TECHNOLOGY`),
    /// the difficulty (`DIFFICULTY`), each of [`RULES`], the human's nation
    /// (the seat whose `flags` is 7) and each computer's nation, once a
    /// nation however many seats hold it.
    pub(crate) fn settings(r: &Read) -> BTreeSet<Setting> {
        let mut out = BTreeSet::new();
        let mut put = |dim: &str, v: &str| out.insert((dim.to_string(), v.to_string()));
        for (dim, key) in [
            ("map", "MAP_STYLE"),
            ("start age", "STARTING_TECHNOLOGY"),
            ("end age", "ENDING_TECHNOLOGY"),
            ("difficulty", "DIFFICULTY"),
        ] {
            put(dim, r.info.get(key).map_or("-", String::as_str));
        }
        for key in RULES {
            put(key, r.info.get(key).map_or("-", String::as_str));
        }
        for s in &r.seats {
            let tribe = s.get("tribe").map_or("-", String::as_str);
            let dim = if s.get("flags").is_some_and(|f| f == "7") {
                "human"
            } else {
                "computer"
            };
            put(dim, tribe);
        }
        out
    }

    /// One declared game, as the lister counts it.
    struct Game {
        row: usize,
        huge: bool,
        /// Taken and scored: whether its first parting stood as found.
        parted: Option<bool>,
        settings: BTreeSet<Setting>,
    }

    /// **The batteries the lister counts: those declared before the
    /// thirty-second** (item 5350's declaration). Counted with its own
    /// eight, the lister would read the rows it chose as played and choose
    /// again.
    fn before() -> &'static [&'static Battery] {
        let k = BATTERIES
            .iter()
            .position(|b| b.label == THIRTY_SECOND.label)
            .unwrap_or(BATTERIES.len());
        &BATTERIES[..k]
    }

    fn games() -> Vec<Game> {
        let mut out = Vec::new();
        for b in before() {
            let b: &Battery = b;
            for (k, h) in b.table.iter().enumerate() {
                let r = read_declared(h.info, h.players);
                out.push(Game {
                    row: h.row,
                    huge: r.info.get("MAP_SIZE").is_some_and(|s| s == "5"),
                    parted: b.scores[k].as_ref().map(|p| !p.found.first.is_empty()),
                    settings: settings(&r),
                });
            }
        }
        out
    }

    /// **A candidate's settings at the Huge size**: its own lobby's, with
    /// the six nations item 5100's Huge additions seat
    /// ([`ADDED_TRIBES`](super::super::start::by_size::ADDED_TRIBES)) as
    /// computers. A row with three seats of its own takes five of them and
    /// a row with two all six; the sixth, tribe 7, is held by every Huge
    /// game whatever the row, so the lister counts all six.
    pub(crate) fn at_huge(r: &Read) -> BTreeSet<Setting> {
        let mut s = settings(r);
        for t in super::super::start::by_size::ADDED_TRIBES {
            s.insert(("computer".to_string(), t.to_string()));
        }
        s
    }

    /// The count of games holding each setting.
    pub(crate) fn counts<'a>(
        sets: impl Iterator<Item = &'a BTreeSet<Setting>>,
    ) -> BTreeMap<Setting, usize> {
        let mut c = BTreeMap::new();
        for s in sets {
            for x in s {
                *c.entry(x.clone()).or_insert(0) += 1;
            }
        }
        c
    }

    /// **A candidate's key**: its settings' Huge counts ascending, then
    /// their counts over every game ascending, then whether its row is the
    /// row rule's residue 14 (first if it is), then its row. The least key
    /// is the least covered.
    fn key(
        row: usize,
        s: &BTreeSet<Setting>,
        huge: &BTreeMap<Setting, usize>,
        all: &BTreeMap<Setting, usize>,
    ) -> (Vec<usize>, Vec<usize>, bool, usize) {
        let mut h: Vec<usize> = s
            .iter()
            .map(|x| huge.get(x).copied().unwrap_or(0))
            .collect();
        let mut a: Vec<usize> = s.iter().map(|x| all.get(x).copied().unwrap_or(0)).collect();
        h.sort_unstable();
        a.sort_unstable();
        (h, a, row % 20 != 14, row)
    }

    /// **The lister** (item 5317's first act; DECISIONS 196 §4): what the
    /// 248 declared games cover, by setting, and the eight rule lobbies the
    /// thirty-second takes.
    ///
    /// Its print is the table: each setting any game or candidate holds,
    /// with the games that hold it at every size, at the Huge size, and of
    /// those taken how many parted as found; then the candidates in the
    /// order they were chosen, each with its settings no Huge game holds.
    /// The games are [`BATTERIES`]' declared tables, so the count needs no
    /// file; the candidates are the rule lobbies on disk
    /// ([`crate::lobby::rule_lobbies`]) no battery has declared at
    /// `MAP_SIZE` 5, and without the logs the test says so and passes.
    ///
    /// **Not counted: the functions the games' traces enter.** No held-out
    /// take carried a coverage trace (each is `RON_CHECKSUMS` alone,
    /// `docs/RUNS.md`), and a row's first capture at `cover=1` is the
    /// original's first 37 frames of its lobby on the small map, which is
    /// the map's generation and not the game. The lister counts the
    /// lobbies.
    #[test]
    fn the_thirty_second_s_eight_are_the_least_covered_settings() {
        let games = games();
        assert_eq!(games.len(), 8 * before().len(), "eight a battery");
        assert_eq!(before().len(), 31, "the thirty-one before it");
        let Some(dir) = crate::testenv::gamelog_dir() else {
            eprintln!("skipping: no gamelog directory (set RON_GAMELOG_DIR)");
            return;
        };
        let lobbies = crate::lobby::rule_lobbies(&dir).expect("the rule lobbies");
        assert_eq!(lobbies.len(), crate::lobby::RULE_LOBBIES);

        let played_huge: BTreeSet<usize> = games.iter().filter(|g| g.huge).map(|g| g.row).collect();
        let played: BTreeSet<usize> = games.iter().map(|g| g.row).collect();
        let candidates: Vec<(usize, BTreeSet<Setting>)> = lobbies
            .iter()
            .enumerate()
            .filter(|(row, _)| !played_huge.contains(row) && !REFUSED.iter().any(|(r, _)| r == row))
            .map(|(row, l)| (row, at_huge(&read_on_disk(&l.lines))))
            .collect();

        let all = counts(games.iter().map(|g| &g.settings));
        let huge = counts(games.iter().filter(|g| g.huge).map(|g| &g.settings));
        let mut parted: BTreeMap<Setting, (usize, usize)> = BTreeMap::new();
        for g in &games {
            if let Some(p) = g.parted {
                for s in &g.settings {
                    let e = parted.entry(s.clone()).or_insert((0, 0));
                    e.0 += usize::from(p);
                    e.1 += 1;
                }
            }
        }
        let cand = counts(candidates.iter().map(|(_, s)| s));

        let mut lines = vec![format!(
            "The lister: {} games declared ({} at the Huge size, rows {}), {} rule lobbies, \
             {} never declared, {} candidates not yet at the Huge size",
            games.len(),
            games.iter().filter(|g| g.huge).count(),
            played_huge.len(),
            lobbies.len(),
            lobbies.len() - played.len(),
            candidates.len()
        )];
        lines.push(String::new());
        lines.push(format!(
            "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>10} |",
            "setting", "value", "games", "huge", "parted/taken", "candidates"
        ));
        let keys: BTreeSet<&Setting> = all.keys().chain(cand.keys()).collect();
        let mut by_dim: BTreeMap<&str, Vec<&Setting>> = BTreeMap::new();
        for k in &keys {
            by_dim.entry(k.0.as_str()).or_default().push(k);
        }
        for (dim, ks) in &by_dim {
            // A rule every game and every candidate holds at one value says
            // nothing: it is named once, below the table.
            if ks.len() == 1 && RULES.contains(dim) {
                continue;
            }
            for k in ks {
                let (p, t) = parted.get(*k).copied().unwrap_or((0, 0));
                lines.push(format!(
                    "| {:<20} | {:>5} | {:>5} | {:>4} | {:>12} | {:>10} |",
                    dim,
                    k.1,
                    all.get(*k).copied().unwrap_or(0),
                    huge.get(*k).copied().unwrap_or(0),
                    format!("{p}/{t}"),
                    cand.get(*k).copied().unwrap_or(0),
                ));
            }
        }
        let fixed: Vec<&str> = by_dim
            .iter()
            .filter(|(d, ks)| ks.len() == 1 && RULES.contains(d))
            .map(|(d, _)| *d)
            .collect();
        lines.push(format!(
            "one value in every game and candidate: {}",
            fixed.join(", ")
        ));

        // The greedy pick: each round the least key, its settings then
        // counted as a Huge game's.
        let (mut huge_now, mut all_now) = (huge.clone(), all.clone());
        let mut left = candidates.clone();
        let mut chosen = Vec::new();
        lines.push(String::new());
        lines.push("The eight, in the order chosen (a setting no Huge game holds, then its count over every game):".into());
        for n in 0..8 {
            let (i, _) = left
                .iter()
                .enumerate()
                .min_by_key(|(_, (row, s))| key(*row, s, &huge_now, &all_now))
                .expect("a candidate");
            let (row, s) = left.remove(i);
            let new: Vec<String> = s
                .iter()
                .filter(|x| huge_now.get(*x).copied().unwrap_or(0) == 0)
                .map(|x| format!("{} {} ({})", x.0, x.1, all_now.get(x).copied().unwrap_or(0)))
                .collect();
            let (h, a, _, _) = key(row, &s, &huge_now, &all_now);
            lines.push(format!(
                "{}. row {row:>3} (residue {:>2}{}): {} | rarest Huge {:?}, every game {:?}",
                n + 1,
                row % 20,
                if played.contains(&row) {
                    ""
                } else {
                    ", never declared"
                },
                if new.is_empty() {
                    "-".to_string()
                } else {
                    new.join(", ")
                },
                &h[..h.len().min(4)],
                &a[..a.len().min(4)],
            ));
            for x in &s {
                *huge_now.entry(x.clone()).or_insert(0) += 1;
                *all_now.entry(x.clone()).or_insert(0) += 1;
            }
            chosen.push(row);
        }
        let print = lines.join("\n");
        println!("{print}");
        assert_eq!(
            chosen,
            THIRTY_SECOND_CHOSEN.to_vec(),
            "the eight the lister chooses\n{print}"
        );
        let mut sorted = chosen;
        sorted.sort_unstable();
        assert_eq!(
            sorted,
            THIRTY_SECOND_ROWS.to_vec(),
            "the rows, in row order"
        );
    }
}
