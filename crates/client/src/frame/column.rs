//! **The queue column** (item 5542, `docs/CLIENT_INPUT.md` §118.6;
//! `IFaceMainBase::setup_progress_buttons@0080db10`): the buttons down the
//! screen's right edge, for what the seat researches, the wonders everyone
//! builds and what the rivals' Libraries hold. Ours lays them for the
//! mouse alone: **nothing of the column is drawn**, neither the buttons nor
//! the timers over them (5540a), and a press on one does nothing yet.
//!
//! The rectangles, the top's timers, the wrap and the order of the arms are
//! diffed on the original's side (`tools/recomp/column.py`, 420 buttons).
//! Not built: an observer's arm of the rivals' Libraries, and the timers no
//! packet shows (§118.6's list).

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
    let top = top(sim);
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
/// puts at the right edge, which runs first.
fn top(sim: &Sim) -> i32 {
    let lobby = &sim.ai.lobby;
    let alive = || (0..LEADERS).filter(|&i| living(sim, i));
    let mut y = TOP;
    if lobby.rush_rules > 8 && !sim.war_allowed() {
        y += 32;
    }
    if lobby.elimination == 1 {
        let clock = |i: &usize| {
            let end = sim.leaders.endgame.get(*i);
            end.is_some_and(|e| e.lost_capital_timer != 0)
        };
        y += 44 * alive().filter(clock).count() as i32;
    }
    if sim.combat.nukes.armageddon != 0 {
        y += 90;
    }
    if lobby.victory == 0 {
        if sim.wonder_winning() >= 0 {
            y += 44;
        }
        // The first leader's alone. The original asks its team's share
        // again; the victory check stops the timer on the frame it fails.
        let clock = |i: usize| sim.ai.ai.get(i).is_some_and(|l| l.popwin_timer != 0);
        if alive().any(clock) {
            y += 44;
        }
    }
    y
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

/// `b`'s queue from its head, less what `shown` leaves out by its place.
fn queued(sim: &Sim, b: &Building, shown: impl Fn(usize, What) -> bool) -> Vec<Entry> {
    let what = |i: &sim::cities::production::Item| {
        if i.disband {
            return Some(What::Disband);
        }
        let unit = || sim.tables.unit_types.get(i.ty).and_then(|u| u.tree);
        i.tech.or_else(unit).map(What::Type)
    };
    let items = b.queue.items.iter().enumerate();
    items
        .filter_map(|(k, i)| what(i).map(|w| (k, w)))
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
}
