//! **Parity held out, thirty-eighth: the ends item 5510 built an arm for and
//! no closed game has fired** (item 5518; `docs/RECGAME.md` §213, "The
//! pages").
//!
//! The list of ways is the thirty-seventh's
//! ([`WAYS`](super::held_thirty_seventh::tests::WAYS) and
//! [`ELSEWHERE`](super::held_thirty_seventh::tests::ELSEWHERE)); the ones it
//! leaves at `Reach::Next` are this battery's supply. Each page here names its
//! way, is walked in ours to its close, and must fire that way and no other.
//! **The walks and nothing else**: no row, run or file is declared here.

/// One page: the way it is for, by the list's own name, and what it moves off
/// the recipe (the thirty-sixth's: the sweep's base row, the Huge map, eight
/// seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EndPage {
    pub(crate) way: &'static str,
    pub(crate) victory: u8,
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
    (12_362, 0b1010_0000, 0b0101_1111, 3, 5),
    (18_519, 0b1111_1101, 0b0000_0010, 0, 0),
    (20_807, 0b0000_0000, 0b0001_0001, -1, 2),
    (14_631, 0b0000_0000, 0b1000_0001, -1, 3),
    (12_004, 0b0000_0000, 0b0000_0001, -1, 0),
    (16_416, 0b1111_1101, 0b0000_0010, 0, 0),
    (12_000, 0b0000_0000, 0b0000_0001, -1, 6),
];

/// The frame the Nomad human disbands from. Left idle it falls to a raid,
/// on 13,425, by the same way.
const DISBANDS_ON: i32 = 12_000;

/// The frame the resigning human's `resign` is issued on.
const RESIGNS_ON: i32 = 12_000;

mod tests {
    use super::*;
    use crate::diff::held_eighteenth::EIGHTEENTH_EIGHTS;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_sixteenth::{Fours, SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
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

    /// **The resigning human's walk**: the recipe's, whose last order is the
    /// `resign` the client issues (item 5492), on [`RESIGNS_ON`].
    fn resigning_walk(
        loaded: &crate::load::Loaded,
        rec: &crate::recgame::RecGame,
    ) -> Result<Close, String> {
        use crate::diff::held_fought::{WAR_FROM_START, fought_walk_with};
        let start = crate::checksum::playback::recording_start(loaded, rec);
        let b = crate::diff::held_out::building_rule(&start, SIXTEENTH_ROUND_LAST)?;
        let before = fought_walk_with(
            loaded,
            rec,
            &b,
            SIXTEENTH_ROUND_LAST,
            WAR_FROM_START,
            crate::diff::held_out::Toggle::Pair,
            |frame, _| frame < RESIGNS_ON,
        );
        let mut all = before.orders;
        all.push((
            RESIGNS_ON,
            0,
            vec![crate::commands::Command::Resign { play: 0 }],
        ));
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
}
