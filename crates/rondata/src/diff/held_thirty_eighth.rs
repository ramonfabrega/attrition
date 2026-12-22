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

/// **The pages chosen**, in item 5510's order. The four eliminations take
/// four splits: on one split 0, 2 and 3 are one game in ours to its last
/// state wherever the human falls with its capital its only city.
///
/// - `ELIMINATION` 0 is the countdown's page with no countdown: seat 1 lives
///   past the frame its clock would be out on, to its last city.
/// - `ELIMINATION` 2: seat 4 falls first, with other cities, so by type 0
///   (the re-entered `lost_a_city`), and the human with its capital alone.
/// - `ELIMINATION` 3: the human still holds a city, and under 1 the same page
///   closes nowhere.
pub(crate) const THIRTY_EIGHTH_PAGES: [EndPage; 7] = [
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
];

/// **How ours ends each of [`THIRTY_EIGHTH_PAGES`]**, spelled as
/// [`PREDICTED`](super::held_thirty_seventh::PREDICTED) is: the last frame,
/// the winners' and losers' slot masks, the two types. A prediction.
pub(crate) const THIRTY_EIGHTH_PREDICTED: [(i32, u8, u8, i32, i32); 7] = [
    (8_153, 0b1000_0000, 0b0111_1111, 5, 5),
    (12_362, 0b1010_0000, 0b0101_1111, 3, 5),
    (18_519, 0b1111_1101, 0b0000_0010, 0, 0),
    (20_807, 0b0000_0000, 0b0001_0001, -1, 2),
    (14_631, 0b0000_0000, 0b1000_0001, -1, 3),
    (12_004, 0b0000_0000, 0b0000_0001, -1, 0),
    (16_416, 0b1111_1101, 0b0000_0010, 0, 0),
];

/// The frame the Nomad human disbands from. Left idle it falls to a raid,
/// on 13,425, by the same way.
const DISBANDS_ON: i32 = 12_000;

mod tests {
    use super::*;
    use crate::diff::held_eighteenth::EIGHTEENTH_EIGHTS;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_sixteenth::{Fours, SIXTEENTH_FRAMES};
    use crate::diff::held_thirty_seventh::tests::{
        Close, ELSEWHERE, Finished, Reach, WAYS, Watch, closed, draft, eight_at_a_time, end_of,
        finished, lent_of, walk,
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

    /// `pages` walked in ours, eight at a time.
    fn walks(d: &Desk, pages: &[Choices]) -> Vec<Result<Close, String>> {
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
            } else {
                walk(&d.loaded, r)
            }
        })
    }

    /// **The Nomad human's walk**: the recipe's human is read off its capital
    /// and a Nomad start has none, so this one stands idle to [`DISBANDS_ON`]
    /// and then disbands its units, the lowest first and one every second
    /// frame, each by the recipe's own `Group` and `Disband`.
    fn disbanding_walk(loaded: &crate::load::Loaded, rec: &crate::recgame::RecGame) -> Close {
        use crate::commands::Command;
        let mut built = crate::checksum::playback::recording_start(loaded, rec);
        built.sim.trace.trace_phases = false;
        let mut head = rec.clone();
        head.packages.truncate(1);
        let mut stream = crate::input::Stream::pump(&head);
        let (mut watch, mut orders, mut over) = (Watch::default(), Vec::new(), None);
        for frame in 0..=SIXTEENTH_FRAMES {
            if !watch.see(frame, &built.sim) {
                over = Some(frame);
                break;
            }
            let mine = built.sim.units.iter().filter(|u| u.owner == 0 && u.alive());
            let first = mine.map(|u| u.index).min();
            if let (true, Some(o)) = (frame >= DISBANDS_ON && frame % 2 == 0, first) {
                let o = (
                    frame,
                    0,
                    vec![
                        Command::Group {
                            who: 0,
                            objects: vec![o],
                        },
                        Command::Disband {
                            all: crate::script::DISBAND_ALL,
                        },
                    ],
                );
                stream.push(&o);
                orders.push(o);
            }
            stream.apply(frame, &mut built);
            built.sim.command().tick();
        }
        watch.close(over, &orders)
    }

    /// **The lister**: each page walked in ours to its close, where it fires
    /// its own way and no other, that way is one no closed game has fired,
    /// and the end is [`THIRTY_EIGHTH_PREDICTED`]'s. No two pages are one
    /// game in ours, and none closes on the frame a closed game of its teams
    /// does.
    #[test]
    fn the_thirty_eighth_s_pages_each_fire_their_own_way() {
        let Some(d) = desk() else { return };
        let pages: Vec<Choices> = THIRTY_EIGHTH_PAGES
            .iter()
            .map(|p| page(&d, p.victory, p.sets, p.teams).expect("the page"))
            .collect();
        let closes = walks(&d, &pages);
        let games = closed(&d.loaded);
        let (mut print, mut wrong) = (Vec::new(), Vec::new());
        for (k, (p, c)) in THIRTY_EIGHTH_PAGES.iter().zip(&closes).enumerate() {
            let c = c
                .as_ref()
                .unwrap_or_else(|why| panic!("page {k}: the human: {why}"));
            let end = end_of(c);
            let f = finished(&d, &pages[k], end);
            let took = fires(&f, c);
            print.push(format!("page {k}: {end:?} by {took:?}; {c:?}"));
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
            for (j, other) in closes[..k].iter().enumerate() {
                if other.as_ref() == Ok(c) {
                    wrong.push(format!("pages {j} and {k} are one game in ours"));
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
        for ((one, p), c) in list.split(';').zip(&pages).zip(walks(&d, &pages)) {
            let took = c.as_ref().map(|c| fires(&finished(&d, p, end_of(c)), c));
            eprintln!(
                "CLOSE {one}: {:?} by {took:?}; {c:?}",
                c.as_ref().ok().map(end_of)
            );
        }
    }
}
