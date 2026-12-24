//! **The queue column** (item 5542, `docs/CLIENT_INPUT.md` §118.6;
//! `IFaceMainBase::setup_progress_buttons@0080db10`): the buttons down the
//! screen's right edge, for what the seat researches, the wonders everyone
//! builds and what the rivals' Libraries hold. Ours lays them for the
//! mouse alone: **nothing of the column is drawn**, neither the buttons nor
//! the timers over them (5540a), and a press on one does nothing yet.
//!
//! The rectangles, the top's timers, the wrap and the order of the arms are
//! diffed on the original's side (`tools/recomp/column.py`, 434 buttons).
//! The time limit's clock is run2887's; the chairs', the assassin's lines and
//! an offer's are one reading (item 5565, §125.4). Not built: an observer's
//! arm of the rivals' Libraries, and the timers of the `scene` flags, the
//! frame rate's and an alliance broken (§118.6).

use crate::hud::Rect;
use sim::cities::building::Building;
use sim::tech::{Kind, TypeId};
use sim::{Player, Sim};

/// `prefs & 0x40`: the column is shown. It moves nothing else.
const PREF_COLUMN: u32 = 0x40;
/// `draw_timers@0080b060`'s answer with no timer up.
const TOP: i32 = 45;
/// A button's size, what one takes down the screen and a column across it,
/// and the gap to the screen's right.
const SIZE: (i32, i32) = (61, 39);
const PITCH: (i32, i32) = (67, 45);
const INSET: i32 = 12;
/// `draw_game_timer@0080a3c0`'s step: its icon's 39 and 5. The eight icons
/// are one size (`interface.xml`'s `*_timer`).
const CLOCK: i32 = 44;
/// A line of the timers' font: the rush rules' line takes two (run854).
const LINE: i32 = 16;
/// The leaders' ring, `& 7`.
const LEADERS: usize = 8;

/// A button of the column: whose, the building's index, and what it shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    pub who: Player,
    pub o: i16,
    pub what: What,
}

/// What a button shows: a wonder's site, or an entry of the building's
/// queue, a type by its tree id (never a `TypeIndex`) or the disband.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Site,
    Type(TypeId),
    Disband,
}

/// **The column's buttons** for `seat` on a screen `width` wide, in the
/// order the original lays them. Within a leader the wonder sites go by
/// index: the original's go by `unbuilt_wonders`' list, which fills a hole
/// with its last, and the rectangles are the same.
pub fn laid(sim: &Sim, seat: Player, prefs: u32, width: i32) -> Vec<(Entry, Rect)> {
    if prefs & PREF_COLUMN == 0 {
        return Vec::new();
    }
    let top = top(sim, seat);
    let at = |(k, e)| (e, rect(k, top, width));
    entries(sim, seat).into_iter().enumerate().map(at).collect()
}

/// The `k`th button's rectangle: six in the first column and seven in each
/// later one, for the count is raised before it is asked and a new column
/// starts at 0 with its first button laid.
fn rect(k: usize, top: i32, width: i32) -> Rect {
    let k = k as i32;
    let (column, row) = if k < 6 {
        (0, k)
    } else {
        ((k - 6) / 7 + 1, (k - 6) % 7)
    };
    Rect {
        x: width - INSET - SIZE.0 - PITCH.0 * column,
        y: top + PITCH.1 * row,
        w: SIZE.0,
        h: SIZE.1,
    }
}

/// `leader_flags & 3 == 3`: seated and not defeated.
fn living(sim: &Sim, who: usize) -> bool {
    who < sim.tech.len() && !sim.leaders.defeated.get(who).copied().unwrap_or(false)
}

/// **Where the column starts**: under the timers `draw_timers@0080b060`
/// puts at the right edge, which runs first. Every term is a sum's, so the
/// order here is not theirs.
fn top(sim: &Sim, seat: Player) -> i32 {
    let lobby = &sim.ai.lobby;
    let seat = usize::from(seat);
    let alive = || (0..LEADERS).filter(|&i| living(sim, i));
    let mut y = TOP;
    // The assassin's: the seat's target, whoever hunts the seat, a blank.
    // `get_target@006da000` is the next living leader of `start_list`, so
    // with a rival living the seat has one, and while it lives itself the
    // living one before it hunts it, whatever the permutation.
    if lobby.team_style == 2 {
        let rival = alive().any(|i| i != seat);
        let hunted = rival && living(sim, seat);
        y += LINE * (i32::from(rival) + i32::from(hunted) + 1);
    }
    // The time limit's clock and the musical chairs'.
    if matches!(lobby.victory, 4 | 5) {
        y += CLOCK;
    }
    if lobby.rush_rules > 8 && !sim.war_allowed() {
        y += 2 * LINE;
    }
    if lobby.elimination == 1 {
        let clock = |i: &usize| {
            let end = sim.leaders.endgame.get(*i);
            end.is_some_and(|e| e.lost_capital_timer != 0)
        };
        y += CLOCK * alive().filter(clock).count() as i32;
    }
    if sim.combat.nukes.armageddon != 0 {
        y += 90;
    }
    if lobby.victory == 0 {
        if sim.wonder_winning() >= 0 {
            y += CLOCK;
        }
        // The first leader's alone. The original asks its team's share
        // again; the victory check stops the timer on the frame it fails.
        let clock = |i: usize| sim.ai.ai.get(i).is_some_and(|l| l.popwin_timer != 0);
        if alive().any(clock) {
            y += CLOCK;
        }
    }
    let offers = alive().filter(|&i| i != seat && offered(sim, seat, i));
    match offers.count() as i32 {
        0 => y,
        n => y + LINE * (n + 1),
    }
}

/// Leader `i` has an offer to `seat` up: its `any_offer`, and a deal in the
/// seat's own record that asks a treaty, a good or an attack.
fn offered(sim: &Sim, seat: usize, i: usize) -> bool {
    let dip = |a: usize, b: usize| sim.leaders.tribute.get(a).and_then(|t| t.dip.get(b));
    let (Some(mine), Some(theirs)) = (dip(seat, i), dip(i, seat)) else {
        return false;
    };
    let asks = mine.treaty != -1 || mine.offers.iter().chain(&mine.attacks).any(|&n| n != 0);
    asks && theirs.any_offer != 0
}

/// `who`'s standing buildings by index.
fn buildings(sim: &Sim, who: usize) -> Vec<&Building> {
    let own = |b: &&Building| b.alive && usize::from(b.owner) == who;
    let mut v: Vec<_> = sim.buildings.iter().filter(own).collect();
    v.sort_by_key(|b| b.index);
    v
}

/// Who is in the column, in order: the seat's own queues, every living
/// leader's unfinished wonders, the rivals' Libraries.
fn entries(sim: &Sim, seat: Player) -> Vec<Entry> {
    let mut v = Vec::new();
    for b in buildings(sim, seat.into()) {
        if b.active {
            v.extend(queued(sim, b, |k, what| researched(sim, seat, k, what)));
        }
    }
    let ring = || (0..LEADERS).map(|i| (usize::from(seat) + i) % LEADERS);
    for who in ring().filter(|&w| living(sim, w)) {
        let site = |b: &&Building| {
            let wonder = b.ty.is_some_and(|t| sim.tables.build_types[t].wonder);
            wonder && !b.active && (b.owner == seat || b.started)
        };
        v.extend(buildings(sim, who).into_iter().filter(site).map(|b| Entry {
            who: b.owner,
            o: b.index,
            what: What::Site,
        }));
    }
    let barred = !sim.war_allowed();
    for who in ring().skip(1).filter(|&w| living(sim, w)) {
        let mut libraries = buildings(sim, who);
        libraries.retain(|b| b.active && is_library(b));
        let bit = 1u8.checked_shl(seat.into()).unwrap_or(0);
        let ages = barred || libraries.iter().any(|b| b.infiltrated & bit != 0);
        if let Some(b) = libraries.iter().find(|b| b.city.is_some()) {
            let tree = &sim.tables.tech_tree;
            v.extend(queued(sim, b, |_, what| match what {
                What::Type(t) => match tree.kind(t) {
                    Kind::Final => true,
                    Kind::Age(_) => ages,
                    _ => false,
                },
                _ => false,
            }));
        }
    }
    v
}

fn is_library(b: &Building) -> bool {
    b.ty.is_some_and(|t| t as i32 + rondata::load::BASE_BUILDTYPES == super::slots::LIBRARY)
}

/// What an entry of a queue makes.
pub(super) fn what(sim: &Sim, i: &sim::cities::production::Item) -> Option<What> {
    if i.disband {
        return Some(What::Disband);
    }
    let unit = || sim.tables.unit_types.get(i.ty).and_then(|u| u.tree);
    i.tech.or_else(unit).map(What::Type)
}

/// `b`'s queue from its head, less what `shown` leaves out by its place.
fn queued(sim: &Sim, b: &Building, shown: impl Fn(usize, What) -> bool) -> Vec<Entry> {
    let items = b.queue.items.iter().enumerate();
    items
        .filter_map(|(k, i)| what(sim, i).map(|w| (k, w)))
        .filter(|&(k, w)| shown(k, w))
        .map(|(_, what)| Entry {
            who: b.owner,
            o: b.index,
            what,
        })
        .collect()
}

/// The seat's own entry `k` is shown: not a unit or a building it already
/// has the bit of, which is plain training, and no spell past the head.
/// The units are diffed on five packets (item 5553, §123); no packet holds a
/// building or a spell in the seat's queue.
fn researched(sim: &Sim, seat: Player, k: usize, what: What) -> bool {
    let What::Type(t) = what else {
        return k == 0;
    };
    let kind = sim.tables.tech_tree.kind(t);
    let had = || sim.tech[usize::from(seat)].tech[t];
    !((kind.is_unit() || kind.is_building()) && had())
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::cities::production::Item;

    /// Run2268's 34 and run1852's top: the wrap at six, then at seven.
    #[test]
    fn the_column_wraps_at_six_then_at_seven() {
        let at = |k, top| {
            let r = rect(k, top, 1920);
            (r.x, r.y, r.x + r.w, r.y + r.h)
        };
        assert_eq!(at(0, 45), (1847, 45, 1908, 84));
        assert_eq!(at(5, 45), (1847, 270, 1908, 309));
        assert_eq!(at(6, 45), (1780, 45, 1841, 84));
        assert_eq!(at(12, 45), (1780, 315, 1841, 354));
        assert_eq!(at(13, 45), (1713, 45, 1774, 84));
        assert_eq!(at(33, 45), (1579, 315, 1640, 354));
        assert_eq!(at(7, 179), (1780, 224, 1841, 263));
    }

    /// Three seats, and a disband in the seat's queue for a button.
    fn game() -> Sim {
        let mut s = Sim::new(sim::Tuning::RON, sim::World::new(2, 2), 3);
        let b = s.add_building(0, sim::Pos::new(0, 0), 5);
        s.buildings[b].queue.items.push(Item {
            disband: true,
            ..Item::default()
        });
        s
    }

    /// The first button's top, as the mouse is given it.
    fn first(s: &Sim) -> i32 {
        laid(s, 0, PREF_COLUMN, 1920)[0].1.y
    }

    /// `:560` and `:640`: the time limit's clock is run2887's, the chairs'
    /// one reading. No other victory has either.
    #[test]
    fn a_clock_under_the_time_limit_and_the_chairs() {
        let mut s = game();
        for victory in 0..10 {
            s.ai.lobby.victory = victory;
            let clock = if matches!(victory, 4 | 5) { 44 } else { 0 };
            assert_eq!(first(&s), 45 + clock, "victory {victory}");
        }
    }

    /// `:422` to `:558`: my target, who hunts me, a blank.
    #[test]
    fn the_assassin_s_lines() {
        let mut s = game();
        s.ai.lobby.team_style = 2;
        assert_eq!(first(&s), 45 + 48, "both lines and the blank");
        s.leaders.defeated[1] = true;
        assert_eq!(first(&s), 45 + 48, "one rival is both");
        s.leaders.defeated[2] = true;
        assert_eq!(first(&s), 45 + 16, "nobody left: the blank alone");
        s.leaders.defeated = vec![true, false, false];
        assert_eq!(first(&s), 45 + 32, "a beaten seat has a target, no hunter");
        s.ai.lobby.team_style = 3;
        assert_eq!(first(&s), 45, "another team style");
    }

    /// `:1384` to `:1625`: a line for each living leader whose `any_offer`
    /// to the seat is up and whose deal asks something, then one blank.
    #[test]
    fn a_line_a_leader_with_an_offer() {
        let mut s = game();
        s.leaders.tribute[1].dip[0].any_offer = 1;
        assert_eq!(first(&s), 45, "an offer of nothing");
        for ask in 0..3 {
            let d = &mut s.leaders.tribute[0].dip[1];
            *d = Default::default();
            match ask {
                0 => d.treaty = 1,
                1 => d.offers[5] = -20,
                _ => d.attacks[7] = 1,
            }
            assert_eq!(first(&s), 45 + 32, "ask {ask}");
        }
        s.leaders.tribute[0].dip[2].treaty = 2;
        assert_eq!(first(&s), 45 + 32, "a deal the other has not offered");
        s.leaders.tribute[2].dip[0].any_offer = 1;
        assert_eq!(first(&s), 45 + 48, "two leaders and one blank");
        s.leaders.defeated[1] = true;
        assert_eq!(first(&s), 45 + 32, "a beaten leader's is not drawn");
    }

    /// The same through the orders: `clear_agree` takes `any_offer` back in
    /// the action that sets it, so a deal on the table moves nothing. An
    /// attack asked of no slot is what leaves it up.
    #[test]
    fn a_proposal_leaves_no_line() {
        let mut s = game();
        s.action_treaty(1, 0, 1);
        assert_eq!(s.leaders.tribute[0].dip[1].treaty, 1);
        assert_eq!(first(&s), 45);
        s.action_attack(1, 0, -1, 1);
        assert_eq!(first(&s), 45 + 32);
    }
}
