//! **Parity held out, thirty-ninth: the human who gives every order, on
//! eight declared lobbies** (item 5531; `docs/RECGAME.md` §223).
//!
//! The rule is [`held_orders`](super::held_orders)' whole, 24 kinds, which was
//! read on one draft's lobby alone. Each lobby here is the sweep's base page
//! on the Huge map with eight seats, moved to a `TEAM_STYLE` that lets a
//! person change sides (0, 8 or 11), with a map, an age and teams of its own.

use super::held_eighteenth::EIGHTEENTH_EIGHTS;
use super::held_sixteenth::Fours;

/// One lobby: what it moves off the recipe (the sweep's base row, the Huge
/// map, eight seats).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct OrderPage {
    /// Each a dropdown's entry, as the client's `--set` takes it.
    pub(crate) sets: &'static [(&'static str, u8)],
    /// The page's teams in seat order.
    pub(crate) teams: &'static [i32],
}

pub(crate) const THIRTY_NINTH_PAGES: [OrderPage; 8] = [
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 14),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 18),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 9),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 7),
        ],
        teams: &[0, 0, 0, 0, 1, 1, 1, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 12),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 1, 0, 0, 1, 1, 0],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 8),
            ("MAP_STYLE", 10),
            ("DIFFICULTY", 2),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 0, 1, 1, 2, 2, 3, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 22),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 7),
            ("STARTING_TECHNOLOGY", 6),
        ],
        teams: &[0, 1, 0, 1, 2, 3, 2, 3],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 0),
            ("MAP_STYLE", 6),
            ("DIFFICULTY", 0),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 3),
        ],
        teams: &[0, 1, 0, 1, 0, 1, 0, 1],
    },
    OrderPage {
        sets: &[
            ("TEAM_STYLE", 11),
            ("MAP_STYLE", 16),
            ("DIFFICULTY", 1),
            ("STARTING_RESOURCES", 1),
            ("STARTING_TECHNOLOGY", 5),
        ],
        teams: &[0, 0, 1, 1, 0, 0, 1, 1],
    },
];

pub(crate) mod tests {
    use super::*;
    use crate::diff::held_orders::{KINDS, SIX, effects, orders_walk};
    use crate::diff::held_out::building_rule;
    use crate::diff::held_sixteenth::tests::{Desk, desk};
    use crate::diff::held_sixteenth::{SIXTEENTH_FRAMES, SIXTEENTH_ROUND_LAST};
    use crate::diff::held_thirty_seventh::tests::{draft, lent_of};
    use crate::diff::held_thirty_sixth::tests::{page_with, setting};
    use crate::lobby::Choices;

    /// Page `k` as the client builds it.
    fn page(d: &Desk, k: usize) -> Result<Choices, String> {
        let p = &THIRTY_NINTH_PAGES[k];
        let sets: Vec<_> = p.sets.iter().map(|&(key, v)| (setting(key), v)).collect();
        let fours = Fours {
            size: EIGHTEENTH_EIGHTS.size,
            tribes: EIGHTEENTH_EIGHTS.tribes,
            teams: p.teams,
        };
        page_with(d, 0, &sets, &fours)
    }

    /// **A lobby walked in ours by the rule**, opt-in by
    /// `RON_THIRTY_NINTH_WALK=<k>`: slot 0's relations on the start, the sea,
    /// each kind's packages and arms, and where our game ends.
    #[test]
    fn a_candidate_order_lobby_is_walked() {
        let Some(k) = std::env::var("RON_THIRTY_NINTH_WALK")
            .ok()
            .and_then(|k| k.parse().ok())
        else {
            eprintln!("skipping: RON_THIRTY_NINTH_WALK names no page");
            return;
        };
        let k: usize = k;
        let d = desk().expect("the logs and the install");
        let inst = crate::testenv::install().expect("the install");
        let c = page(&d, k).expect("the page");
        let rec = draft(&c, &lent_of(&d, &inst, &c)).expect("the draft");
        let built = crate::checksum::playback::recording_start(&d.loaded, &rec);
        let s = &built.sim;
        let side: String = (1..8u8)
            .map(|p| match (s.is_enemy(0, p), s.is_ally(0, p)) {
                (true, _) => 'w',
                (_, true) => 'a',
                _ => 'p',
            })
            .collect();
        eprintln!(
            "PAGE {k} teams dealt {:?} declared {:?}, sea_map {}",
            &s.leaders.team,
            THIRTY_NINTH_PAGES[k].teams,
            s.world.sea_map()
        );
        eprintln!(
            "PAGE {k} sides 1..7 {side}; {} by {}; units {} builds {}",
            s.world.width(),
            s.world.height(),
            s.units.len(),
            s.buildings.len()
        );
        let human = building_rule(&built, SIXTEENTH_ROUND_LAST);
        let human = human.unwrap_or_else(|why| panic!("page {k}: {why}"));
        let w = orders_walk(&d.loaded, &rec, &human, SIXTEENTH_ROUND_LAST);
        eprintln!("PAGE {k} over {:?}, {} packages", w.over, w.orders.len());
        let mut orders = w.orders;
        let end = w.over.map_or(SIXTEENTH_FRAMES, |o| o - 1);
        orders.retain(|o| o.0 <= end);
        let kinds: Vec<&'static str> = KINDS.into_iter().chain(SIX).collect();
        let (got, _) = effects(&inst, &d.loaded, &rec, &orders, &kinds, end);
        for kind in kinds {
            match got.iter().find(|e| e.kind == kind) {
                Some(e) => eprintln!(
                    "PAGE {k} {kind}: {} from {}, parts {:?}, {:?}",
                    e.packages,
                    e.first,
                    e.parted.as_ref().map(|p| p.0),
                    e.arms
                ),
                None => eprintln!("PAGE {k} {kind}: none sent"),
            }
        }
    }
}
