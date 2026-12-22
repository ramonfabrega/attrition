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

/// **The pages chosen**, in item 5510's order.
pub(crate) const THIRTY_EIGHTH_PAGES: [EndPage; 1] = [EndPage {
    way: "a leader's own income at the goal, no teams",
    victory: 8,
    sets: &[("ECONWIN", 0)],
    teams: &[8; 8],
}];

/// **How ours ends each of [`THIRTY_EIGHTH_PAGES`]**, spelled as
/// [`PREDICTED`](super::held_thirty_seventh::PREDICTED) is: the last frame,
/// the winners' and losers' slot masks, the two types. A prediction.
pub(crate) const THIRTY_EIGHTH_PREDICTED: [(i32, u8, u8, i32, i32); 1] = [(8_153, 0b1000_0000, 0b0111_1111, 5, 5)];

mod tests {
    use super::*;
    use crate::diff::held_eighteenth::EIGHTEENTH_EIGHTS;
    use crate::diff::held_sixteenth::Fours;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_thirty_seventh::tests::{
        Close, ELSEWHERE, Finished, Reach, WAYS, closed, draft, eight_at_a_time, end_of, finished,
        lent_of, walk,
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

    /// Every way of the list a finished game fired, with where it stands.
    fn fires(f: &Finished) -> Vec<(&'static str, Reach)> {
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
        eight_at_a_time(&recs, |r| walk(&d.loaded, r))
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
            let took = fires(&f);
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
            let took = c.as_ref().map(|c| fires(&finished(&d, p, end_of(c))));
            eprintln!(
                "CLOSE {one}: {:?} by {took:?}; {c:?}",
                c.as_ref().ok().map(end_of)
            );
        }
    }
}
