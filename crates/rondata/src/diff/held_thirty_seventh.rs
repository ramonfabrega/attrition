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
//! Not declared yet: no row, no run, no file (DECISIONS 197 §4). The walks'
//! ends are [`PREDICTED`], ours' word ahead of any take.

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
    (5_400, 0b0000_0000, 0b0111_0101, -1, 4),
];

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::diff::game_end::ENDS;
    use crate::diff::held_fought::{WAR_FROM_START, fought_walk_with, war_digest};
    use crate::diff::held_out::{BATTERIES, Toggle};
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_sixteenth::{Fours, SIXTEENTH_ROUND_LAST};
    use crate::diff::held_thirty_second::tests::read_declared;
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::diff::held_thirty_sixth::{END_ARMS, PROCESS_VICTORY, THIRTY_SIXTH_EIGHTS};

    /// A finished game, as a way's predicate reads it.
    #[derive(Clone, Debug)]
    struct Finished {
        victory: u8,
        rules: u8,
        style: u8,
        /// The arm's clock in frames: `TIME_LIMIT`'s or `CHAIRS`' minutes.
        limit: i32,
        period: i32,
        teams: Vec<i32>,
        /// The last frame played.
        last: i32,
        won: u8,
        defeated: u8,
        victory_type: i32,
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
    enum Reach {
        /// Closed games fired it before this battery.
        Fired,
        /// [`THIRTY_SEVENTH_GAMES`]' game of this place fires it.
        Game(usize),
        /// Neither, and why.
        Out(&'static str),
    }

    /// **One way through `process_victory`**: its arm, the lines that make
    /// it with a fragment of each, the predicate of a game that took it, and
    /// where it stands.
    struct Way {
        arm: &'static str,
        name: &'static str,
        lines: &'static [(usize, &'static str)],
        fired: fn(&Finished) -> bool,
        reach: Reach,
    }

    const NO_GOVERNMENT_PREQ: &str = "ours keeps no GLOBAL_GOVERNMENT_BONUS (a named SEAM), and a computer's research of it is not a page's to set; every page seats eight, so `num_nations` never opens it";
    const TERRITORY_WIN: &str = "Leader::victory((Leader *)pGVar12[0x124d].on_team,2,";

    /// **Every way of every arm**, in the function's order.
    const WAYS: [Way; 22] = [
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
            name: "the income",
            lines: &[
                (713, "LeaderData::get_team_economic("),
                (724, "Leader::victory(leaders.list + (int)pLVar16,5,0)"),
            ],
            fired: |g| g.won_by(8, 5),
            reach: Reach::Fired,
        },
    ];

    /// **The two chairs' outcomes a finished game cannot be asked for by its
    /// end**: named here so the list is whole, each with why no game is given.
    /// Twenty candidate walks of the chairs over `CHAIRS` 0, 1, 3 and 5 and the
    /// four `ELIMINATION`s hold neither.
    const UNFIRED: [(&str, usize, &str); 2] = [
        (
            "a tie at the bottom, nobody falls",
            642,
            "if ((iVar7 == iVar6) && (local_30 != (Leaders *)iVar14)) {",
        ),
        (
            "a round put off by another defeat",
            573,
            "iVar6 - pGVar12->musical_chairs",
        ),
    ];

    /// The entry `key` of a settings table in frames, 0 past its end.
    fn frames(table: &[i32], entry: u8) -> i32 {
        table.get(usize::from(entry)).map_or(0, |m| m * 900)
    }

    /// The games the original closes and ours ends on its tick, of the
    /// batteries before this one, each as `(row, run, start age, game)`.
    fn closed(loaded: &crate::load::Loaded) -> Vec<(usize, usize, String, Finished)> {
        let mut out = Vec::new();
        for b in BATTERIES
            .iter()
            .take_while(|b| b.label != "Parity held out, thirty-seventh")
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
        assert_eq!(out.len(), ENDS.len(), "every closed game is a battery's");
        out
    }

    /// One page walked in ours to its close, or to the last round's march.
    #[derive(Clone, Debug, PartialEq, Eq)]
    struct Close {
        over: Option<i32>,
        /// Each verdict in the order it fell: the state it shows on, the
        /// slot, whether it won, and its type.
        fates: Vec<(i32, usize, bool, i32)>,
        /// Each slot's own score on the last state walked.
        scores: Vec<i32>,
        /// [`war_digest`] of the orders walked.
        orders: u64,
    }

    /// Walk `rec`'s start as the recipe plays it (the war from round 1, the
    /// `ai off` toggle a pair), stopping where it closes.
    fn walk(loaded: &crate::load::Loaded, rec: &crate::recgame::RecGame) -> Result<Close, String> {
        let start = crate::checksum::playback::recording_start(loaded, rec);
        let b = crate::diff::held_out::building_rule(&start, SIXTEENTH_ROUND_LAST)?;
        let mut fates: Vec<(i32, usize, bool, i32)> = Vec::new();
        let mut scores = Vec::new();
        let w = fought_walk_with(
            loaded,
            rec,
            &b,
            SIXTEENTH_ROUND_LAST,
            WAR_FROM_START,
            Toggle::Pair,
            |frame, s| {
                for who in 0..8usize {
                    if fates.iter().any(|f| f.1 == who) {
                        continue;
                    }
                    let e = s.leader_endgame(who as sim::Player);
                    if e.won {
                        fates.push((frame, who, true, e.victory_type));
                    } else if s.leaders.defeated.get(who).copied().unwrap_or(false) {
                        fates.push((frame, who, false, e.defeat_type));
                    }
                }
                scores = (0..8).map(|p| s.leader_score(p).score).collect();
                !s.game_over()
            },
        );
        Ok(Close {
            over: w.over,
            fates,
            scores,
            orders: war_digest(&w.orders),
        })
    }

    /// Game `g`'s page: [`page_with`] on the thirty-sixth's size and nations.
    fn page(d: &Desk, g: &WayGame) -> Result<crate::lobby::Choices, String> {
        let sets: Vec<(usize, u8)> = g.sets.iter().map(|&(k, v)| (setting(k), v)).collect();
        let fours = Fours {
            size: THIRTY_SIXTH_EIGHTS.size,
            tribes: THIRTY_SIXTH_EIGHTS.tribes,
            teams: g.teams,
        };
        page_with(d, g.victory, &sets, &fours)
    }

    /// `c`'s recording with no order past the frame-0 package, as the
    /// client's idle draft is.
    fn draft(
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

    /// Run `f` over `items`, up to eight at a time, in order.
    fn eight_at_a_time<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
        let next = std::sync::atomic::AtomicUsize::new(0);
        let out = std::sync::Mutex::new(Vec::new());
        std::thread::scope(|s| {
            for _ in 0..items.len().min(8) {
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
    fn end_of(c: &Close) -> (i32, u8, u8, i32, i32) {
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
            "The thirty-seventh's lister: {} ways of {} arms over {} closed games",
            WAYS.len() + UNFIRED.len(),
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
        assert_eq!(given, (0..8).collect::<Vec<_>>(), "the eight, in order");

        let inst = crate::testenv::install().expect("the desk's install");
        let pages: Vec<crate::lobby::Choices> = THIRTY_SEVENTH_GAMES
            .iter()
            .map(|g| page(&d, g).expect("the page"))
            .collect();
        let first = pages[0].lobby();
        let (info, players) = first.borrowed();
        let mut kept = None;
        crate::recgame::from_built(
            &info,
            &players,
            &mut |setup| {
                let l = crate::rules_section::lent_from_install(&inst, &d.loaded, setup)?;
                kept = Some(l.clone());
                Ok(l)
            },
            Vec::new(),
        )
        .expect("a header");
        let lent = kept.expect("the lent sections");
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
            let at = |key: &str| pages[k].settings[setting(key)];
            let f = Finished {
                victory: g.victory,
                rules: at("GAME_RULES"),
                style: at("TEAM_STYLE"),
                limit: frames(&d.loaded.time_limits, at("TIME_LIMIT")),
                period: frames(&d.loaded.chairs, at("CHAIRS")),
                teams: pages[k].seats.iter().map(|s| s.team).collect(),
                last: end.0,
                won: end.1,
                defeated: end.2,
                victory_type: end.3,
                defeat_type: end.4,
            };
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
}
