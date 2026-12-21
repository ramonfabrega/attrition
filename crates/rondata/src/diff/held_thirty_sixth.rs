//! **Parity held out, thirty-sixth** (item 5461; DECISIONS 205 §2;
//! `docs/RECGAME.md` §207): each end condition under the `VICTORY` that
//! reads it.
//!
//! `GameDaemon::process_victory@00730ef0` reads `SCORE_GOAL` under
//! `VICTORY` 3 alone, `TIME_LIMIT` under 4, `CHAIRS` under 5 and `ECONWIN`
//! under 8. Every game the thirty-five batteries declare holds `VICTORY` 0
//! but one, which holds 9, so the value sweep's values of those four were
//! read by nothing. The thirty-sixth is the games that fire each arm.
//!
//! **This module is the lister alone** (item 5461's first act): the arms
//! as the function's own lines ([`END_ARMS`]), held against the
//! decompile export, and the eight games the rule derives from them
//! ([`THIRTY_SIXTH_GAMES`]). It holds no declaration: the rows, their
//! pages and their files land with the mint (DECISIONS 197 §4), and until
//! then the module is the tests' alone.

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
    /// Every seat its own team, where the recipe's are four of two.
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
                name: "a team's last seat",
                line: 698,
                test: "Leader::defeat(leaders.list + iVar6,4,-1,0)",
                sets: &[],
                own_teams: false,
            },
            Way {
                name: "the last seat",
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
/// first, then the way's), and whether every seat is its own team.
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_out::BATTERIES;
    use crate::diff::held_thirty_fourth::VALUE_SWEEP;
    use crate::diff::held_thirty_second::tests::{read_declared, settings};
    use std::collections::BTreeSet;

    /// A game as the lister derives it: `VICTORY`, the settings beside it,
    /// every seat its own team.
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
        for b in BATTERIES {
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
            BATTERIES.len()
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
                                        .then(|| " with every seat its own team".to_string())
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
}
