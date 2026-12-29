//! **The forty-third's four terms** (item 5671; `docs/RECGAME.md` §269): what
//! its human sends beside the fortieth's orders, and the state each term
//! needs before the original's rule can act, its *gate*. Each rule was unbuilt
//! in ours at the declaration, so a gate is read off our walk's state alone
//! ([`Gate`]). Three of the four are built since, items 5687, 5688 and 5690; the
//! razed rows met another rule ahead of theirs, item 5689.

use super::held_orders::{captains, citizens, go, package, unit_of};
use super::held_out::ROUND_EVERY;
use crate::commands::Command;
use crate::recgame::Order;
use sim::cities::build::Ident;
use sim::orders::Body;

/// A term, `held_orders::Beside`'s `Opens`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Term {
    /// Captains garrisoned in the ally's capital the break ends the alliance
    /// with, from two rounds ahead of round `breaks`.
    Lodged { breaks: i32 },
    /// The computers off from frame `off` to frame `on`, and the purse up
    /// each round: slot 0 leads the score.
    Leads { off: i32, on: i32 },
    /// A bare second city razed, and a Farm's site laid in it after the
    /// press, its builders stopped.
    Razed,
    /// A General trained at a Fort, sent off the seat's ground and its
    /// allies', and Entrench pressed there.
    Entrenched,
    /// The forty-fourth's four (item 5691, §279): a Farm's site laid in a
    /// second city, its builders sent home, then the city's Disband pressed.
    Sited,
    /// [`Term::Leads`]' orders, for a computer at peace with slot 0.
    AtPeace { off: i32, on: i32 },
    /// `CHEAT science 1 0` typed on frame `at`.
    Typed { at: i32 },
    /// [`Term::Leads`]' orders, for a leader slot 0 beats an age behind it.
    Ahead { off: i32, on: i32 },
    /// The forty-fifth's four (item 5709, §284): a patrol given eight shifted
    /// clicks and more, the army's in one row and its planes' in flight in the
    /// other.
    Patrolled { air: bool },
    /// A Spy on a march, and an `attack` at the head of its group's queue that
    /// spares Spies.
    Spared,
    /// A level cheat typed to its floor, on the first round from `at` its
    /// gate stands open on.
    Floored { at: i32, line: &'static str },
    /// A Library in a second city razed by its own Disband.
    Shelved,
    /// [`Term::Leads`]' orders, and a Disband at a Farm of a city just taken.
    Taken { off: i32, on: i32 },
}

/// The line [`Term::Typed`] sends: Science down to level 1, under
/// Mathematics' 2, slot 0's (`CHEAT <epoch> <level> <who>`,
/// `ConsoleWin::run_cmd`).
pub(super) const TYPED: &str = "CHEAT science 1 0";

/// What a term keeps between its frames.
#[derive(Debug, Default)]
pub(super) struct Held {
    /// The captains lodged, or on their way.
    lodged: Vec<i16>,
    /// The razed city's building, and the first frame its next Farm may be
    /// sent on.
    razed: Option<(i16, i32)>,
    /// The first frame [`Term::Sited`] may press a Disband again on.
    press: i32,
    /// The planes' clicks of [`Term::Patrolled`]: the round and how many.
    clicks: (i32, i32),
    /// [`Term::Floored`]'s line, sent.
    typed: bool,
}

/// The captains a term lodges.
const LODGED_MAX: usize = 4;
/// `queued` 2, `QUEUE_NEW`.
const QUEUE_NEW: i8 = 2;
/// `queued` 1, `QUEUE_LAST`: a shifted click.
const QUEUE_LAST: i8 = 1;
/// The purse's frame of a round, the forty-second's.
const PURSE_UP_AFTER: i32 = 110;
/// Two frames behind each of the army's orders, and on one of the frames
/// the round leaves free: a march that took a lodger off is taken back.
const LODGE_AFTER: [i32; 6] = [22, 102, 162, 222, 350, 562];
/// The first frame of a round [`Term::Razed`] uses, past the building
/// human's, the levy's and the two trains', whose second is written ahead.
const FREE_FROM: i32 = 64;
/// The Farm goes in behind the press.
const FARM_BEHIND: i32 = 40;
/// The tiles off a site its builder is sent home from.
const CREW_REACH: i32 = 6;
/// The frames between two presses of a Disband.
const PRESS_EVERY: i32 = 120;
/// The Fort's General, its march and its craft.
const GENERAL_AFTER: i32 = 44;
const ABROAD_AFTER: i32 = 24;
const ENTRENCH_AFTER: [i32; 2] = [352, 512];
/// `GENERAL` and `GENERALGERMAN`.
const GENERALS: [i32; 2] = [0x36, 0x39];
const FORTS: [Ident; 2] = [Ident::Fort, Ident::RedFort];
/// `SPY`.
const SPIES: [i32; 1] = [0x3a];
/// The army's patrol of a round and its shifted clicks, two frames apart, the
/// eighth ahead of the round's `form`: the seventh is a soldier's ninth point
/// (`Group::action_patrol@007030c0`), the eighth a plane's
/// (`Group::action_air_patrol@007029d0`).
const PATROL_AT: i32 = 100;
const CLICKS: i32 = 9;
/// The points a patrol holds where the next shifted click is its ninth.
const FULL_PATROL: usize = 8;
/// The planes' first click, behind the round's `launch_patrol`.
const AIR_FROM: i32 = 344;
/// The army's rounds with a long patrol.
const PATROL_ROUNDS: i32 = 4;
/// The Spy's march, and the attack.
const SPY_MARCH_AFTER: i32 = 262;
const SPY_ATTACK_AFTER: i32 = 270;
/// `Command::Attack`'s `ignore` bit that passes over a Spy.
const SPARE_SPIES: i32 = 1;
/// [`Term::Floored`]'s frame of a round, [`Term::Typed`]'s 12,202: no other package
/// stands there, and a file holds one a frame.
const LINE_AFTER: i32 = 202;
/// The frames of an assimilation left that a Farm's Disband is pressed with:
/// past the original's 119 calls.
const TAKEN_LEFT: i64 = 200;

/// The ally [`break_with_ally`](super::held_orders) breaks with, and its
/// capital's building.
fn ally_capital(s: &sim::Sim) -> Option<(usize, usize)> {
    let p =
        (1..s.leaders.defeated.len()).find(|&p| !s.leaders.defeated[p] && s.is_ally(0, p as u8))?;
    let mut all = s.cities.cities.iter();
    let c = all.find(|c| c.alive && c.capital && usize::from(c.owner) == p)?;
    Some((p, c.building))
}

/// `Term::Lodged`'s package on `frame`.
fn lodge(s: &sim::Sim, frame: i32, breaks: i32, held: &mut Held) -> Vec<Order> {
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    let done = s.leaders.declare[0].broke_alliance != [0; 8];
    if done || r < breaks - 2 || !LODGE_AFTER.contains(&at) {
        return Vec::new();
    }
    let Some((p, b)) = ally_capital(s) else {
        return Vec::new();
    };
    let hall = &s.buildings[b];
    held.lodged.retain(|&o| unit_of(s, o).is_some());
    let mut can: Vec<(i64, i16)> = captains(s)
        .into_iter()
        .filter(|o| !held.lodged.contains(o))
        .filter_map(|o| {
            let u = unit_of(s, o)?;
            let fits = u.ty.zip(hall.ty).is_some_and(|(u, b)| s.can_garrison(u, b));
            let d = i64::from(u.pos.x - hall.pos.x).pow(2) + i64::from(u.pos.y - hall.pos.y).pow(2);
            fits.then_some((d, o))
        })
        .collect();
    can.sort_unstable();
    let room = LODGED_MAX.saturating_sub(held.lodged.len());
    held.lodged
        .extend(can.into_iter().take(room).map(|(_, o)| o));
    let out = |o: &i16| unit_of(s, *o).is_some_and(|u| u.inside.is_none());
    let group: Vec<i16> = held.lodged.iter().copied().filter(out).collect();
    let (ox, whom, queued) = (i32::from(hall.index), p as i32, i32::from(QUEUE_NEW));
    package(frame, group, Command::Garrison { ox, whom, queued })
}

/// `Term::Leads`' package on `frame`.
fn lead(frame: i32, off: i32, on: i32) -> Vec<Order> {
    if frame == off || frame == on {
        return vec![(frame, 0, vec![Command::CheatAiToggle])];
    }
    if frame % ROUND_EVERY == PURSE_UP_AFTER {
        return vec![(frame, 0, vec![Command::CheatIncreaseBuckets { who: 0 }])];
    }
    Vec::new()
}

/// Slot 0's live city records with their building's, the capital left out.
fn second_cities(s: &sim::Sim) -> impl Iterator<Item = (usize, &sim::cities::city::City)> {
    let all = s.cities.cities.iter().enumerate();
    all.filter(|(_, c)| c.alive && c.owner == 0 && !c.capital && !c.was_founding_capital)
}

/// The sites of city `c`.
fn sites(s: &sim::Sim, c: usize) -> Vec<usize> {
    let site = |b: &sim::cities::building::Building| b.alive && !b.active && b.city == Some(c);
    let head = s.cities.cities[c].building;
    (0..s.buildings.len())
        .filter(|&b| b != head && site(&s.buildings[b]))
        .collect()
}

/// `Term::Razed`'s package on a frame no other package holds.
fn raze(s: &sim::Sim, frame: i32, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM {
        return Vec::new();
    }
    let Some((o, next)) = held.razed else {
        // The window refuses a city with members (`validate_disband`).
        let bare = |c: &sim::cities::city::City| {
            let b = &s.buildings[c.building];
            let members =
                |k: &sim::cities::building::Building| k.alive && k.owner == 0 && k.index != b.index;
            b.active
                && !c.members.iter().any(|&k| members(&s.buildings[k]))
                && b.queue.count_disband() == 0
        };
        let Some((_, c)) = second_cities(s).find(|(_, c)| bare(c)) else {
            return Vec::new();
        };
        let o = s.buildings[c.building].index;
        held.razed = Some((o, frame + FARM_BEHIND));
        let (unit, num) = (sim::cities::queue_disband::DISBAND, 1);
        return package(frame, vec![o], Command::QueueUp { unit, num });
    };
    let head = s.building_by_o(0, o);
    let Some((k, c)) = second_cities(s).find(|(_, c)| Some(c.building) == head) else {
        held.razed = None;
        return Vec::new();
    };
    let at = |u: &sim::Unit, b: usize| {
        let on = |o: &sim::orders::Order| matches!(o.body, Body::Build(w) if w == b);
        u.orders.iter().any(on)
    };
    let laid = sites(s, k);
    let Some(&site) = laid.first() else {
        // One a round: the walk there is long, and a builder killed is one.
        if frame < next {
            return Vec::new();
        }
        held.razed = Some((o, frame + ROUND_EVERY));
        let ti = s
            .tables
            .build_types
            .iter()
            .position(|b| b.ident == Ident::Farm);
        let ti = ti.expect("the Farm") as i32 + crate::load::BASE_BUILDTYPES;
        let order = super::held_fought::site_order(s, frame, c.pos, ti);
        return order.into_iter().collect();
    };
    let crew = citizens(s)
        .into_iter()
        .filter(|&(_, u)| at(&s.units[u], site));
    package(frame, crew.map(|(o, _)| o).collect(), Command::Halt)
}

/// The unfinished buildings of city `c` a close takes out of `num_queued`: those
/// not `NO_CITY` (`City::close@00737550`, the test at `737966`).
fn counted_sites(s: &sim::Sim, c: usize) -> Vec<usize> {
    let bare = |b: &usize| {
        let ty = s.buildings[*b].ty;
        ty.is_some_and(|t| !s.tables.build_types[t].has(sim::cities::build::flags::NO_CITY))
    };
    sites(s, c).into_iter().filter(bare).collect()
}

/// `Term::Sited`'s package on a frame no other package holds. **The window's own
/// Disband is refused there**: it counts the members the close takes out, by the
/// one flag, so a site it lets stand is one the close leaves counted
/// (`docs/RECGAME.md` §279.1). The package is the road the original was run on.
fn sited(s: &sim::Sim, frame: i32, home: sim::Pos, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM {
        return Vec::new();
    }
    let wait = held.razed.map_or(0, |r| r.1);
    let can = |c: &sim::cities::city::City| s.buildings[c.building].active;
    // A site in a city: the press, and a builder that comes near sent home. A
    // `halt` would be one a frame, since an idle Citizen takes the site up again.
    for (k, c) in second_cities(s).filter(|(_, c)| can(c)) {
        let laid = counted_sites(s, k);
        let Some(&site) = laid.iter().find(|&&b| !s.buildings[b].started) else {
            continue;
        };
        let to = s.buildings[site].pos;
        let near = |u: &sim::Unit| {
            let on = |o: &sim::orders::Order| matches!(o.body, Body::Build(w) if w == site);
            let far = (u.pos.x - to.x).abs().max((u.pos.y - to.y).abs());
            far < CREW_REACH * sim::ids::scale::UNITS_PER_TILE && u.orders.iter().any(on)
        };
        let crew = citizens(s).into_iter();
        let crew = crew.filter(|&(_, u)| near(&s.units[u]));
        let crew: Vec<i16> = crew.map(|(o, _)| o).collect();
        if !crew.is_empty() {
            return package(frame, crew, go(home, QUEUE_NEW));
        }
        // A press the queue does not take, full of a round's trains, is not
        // sent again on every frame.
        let press = !s.disband_refused(&[c.building]) && frame >= held.press;
        if press {
            held.press = frame + PRESS_EVERY;
            let (unit, num) = (sim::cities::queue_disband::DISBAND, 1);
            let hall = s.buildings[c.building].index;
            return package(frame, vec![hall], Command::QueueUp { unit, num });
        }
    }
    let free =
        |c: &sim::cities::city::City| can(c) && s.buildings[c.building].queue.count_disband() == 0;
    let Some((_, c)) = second_cities(s).find(|(_, c)| free(c)) else {
        return Vec::new();
    };
    // One a round.
    if frame < wait {
        return Vec::new();
    }
    held.razed = Some((s.buildings[c.building].index, frame + ROUND_EVERY));
    let mut types = s.tables.build_types.iter();
    let ti = types.position(|b| b.ident == Ident::Farm);
    let ti = ti.expect("the Farm") as i32 + crate::load::BASE_BUILDTYPES;
    let order = super::held_fought::site_order(s, frame, c.pos, ti);
    order.into_iter().collect()
}

/// The place of a [`Term::Patrolled`] click, `n` from 0: about `from`, two and
/// three tiles off, so that a round walks past the eighth leg.
fn leg(from: sim::Pos, n: i32) -> sim::Pos {
    let ring = [
        (2, 0),
        (2, 2),
        (0, 3),
        (-2, 2),
        (-2, 0),
        (-2, -2),
        (0, -3),
        (2, -2),
        (3, 0),
        (3, 3),
    ];
    let (x, y) = ring[n as usize % ring.len()];
    let tile = sim::ids::scale::UNITS_PER_TILE;
    sim::Pos {
        x: from.x + x * tile,
        y: from.y + y * tile,
    }
}

/// A shifted `patrol` of `group` about its first member, the `n`-th click.
fn click(s: &sim::Sim, frame: i32, group: Vec<i16>, n: i32) -> Vec<Order> {
    let Some(from) = group.first().and_then(|&o| unit_of(s, o)).map(|u| u.pos) else {
        return Vec::new();
    };
    let to = leg(from, n);
    let queued = if n == 0 { QUEUE_NEW } else { QUEUE_LAST };
    let (to_x, to_y) = (to.x, to.y);
    package(frame, group, Command::Patrol { to_x, to_y, queued })
}

/// The round's own orders [`Term::Patrolled`]'s long rounds leave out: its
/// `patrol`, and the `form` and the `halt` that would end the walk.
pub(super) fn left_out(term: Term, frame: i32, cmds: &[Command]) -> bool {
    let own = |c: &Command| {
        matches!(
            c,
            Command::Patrol { .. } | Command::Form { .. } | Command::Halt
        )
    };
    term == Term::Patrolled { air: false } && long_round(frame) && cmds.last().is_some_and(own)
}

const fn long_round(frame: i32) -> bool {
    let r = frame / ROUND_EVERY;
    r >= PATROL_ROUNDS && r % PATROL_ROUNDS == 0
}

/// Slot 0's planes under a patrol in the air.
fn patrolling(s: &sim::Sim) -> Vec<i16> {
    let up = |&(k, u): &(usize, &sim::Unit)| {
        let first = u.orders.front().map(|o| &o.body);
        u.owner == 0
            && u.alive()
            && u.on_map
            && s.is_plane(k)
            && matches!(first, Some(Body::AirPatrol(_)))
    };
    let mut v: Vec<i16> = s
        .units
        .iter()
        .enumerate()
        .filter(up)
        .map(|(_, u)| u.index)
        .collect();
    v.sort_unstable();
    v
}

/// `Term::Patrolled`'s package on `frame`.
fn patrol(s: &sim::Sim, frame: i32, air: bool, free: bool, held: &mut Held) -> Vec<Order> {
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    if !air {
        let n = at - PATROL_AT;
        if free || !long_round(frame) || n < 0 || n % 2 != 0 || n / 2 >= CLICKS {
            return Vec::new();
        }
        let army = super::held_fought::soldiers(s).into_iter().map(|(o, _)| o);
        let foot = |o: &i16| {
            !s.units
                .iter()
                .enumerate()
                .any(|(k, u)| u.owner == 0 && u.alive() && u.index == *o && s.is_plane(k))
        };
        return click(s, frame, army.filter(foot).collect(), n / 2);
    }
    if held.clicks.0 != r {
        held.clicks = (r, 0);
    }
    if !free || at < AIR_FROM || held.clicks.1 > CLICKS {
        return Vec::new();
    }
    let sent = click(s, frame, patrolling(s), held.clicks.1);
    held.clicks.1 += i32::from(!sent.is_empty());
    sent
}

/// Slot 0's Spies on the map.
fn spies(s: &sim::Sim) -> Vec<i16> {
    let spy = |u: &&sim::Unit| {
        let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
        u.owner == 0 && u.alive() && u.on_map && ty.is_some_and(|t| SPIES.contains(&t))
    };
    let mut v: Vec<i16> = s.units.iter().filter(spy).map(|u| u.index).collect();
    v.sort_unstable();
    v
}

/// `Term::Spared`'s package on `frame`: a Spy trained at a Fort, sent far with
/// a captain, and named with it in the attack eight frames on.
fn spared(s: &sim::Sim, frame: i32, home: sim::Pos) -> Vec<Order> {
    let led = spies(s);
    let pair = || -> Vec<i16> {
        let captain = captains(s).into_iter().find(|o| !led.contains(o));
        led.first()
            .copied()
            .zip(captain)
            .map_or_else(Vec::new, |(a, b)| vec![a, b])
    };
    match frame % ROUND_EVERY {
        GENERAL_AFTER if led.len() < 2 => from_fort(s, frame, home, &SPIES),
        SPY_MARCH_AFTER => super::held_fought::nearest_enemy_city(s, home)
            .map_or_else(Vec::new, |p| package(frame, pair(), go(p, QUEUE_NEW))),
        SPY_ATTACK_AFTER => {
            let group = pair();
            let Some(from) = group.first().and_then(|&o| unit_of(s, o)) else {
                return Vec::new();
            };
            let near = super::held_orders::targets(s, from.pos);
            near.first().map_or_else(Vec::new, |&(ox, whom)| {
                let (ignore, queued) = (SPARE_SPIES, 0);
                let attack = Command::Attack {
                    ox,
                    whom,
                    ignore,
                    queued,
                };
                package(frame, group, attack)
            })
        }
        _ => Vec::new(),
    }
}

/// A building of `idents` slot 0 may raise, about `at`.
fn raise(s: &sim::Sim, frame: i32, at: sim::Pos, idents: &[Ident]) -> Vec<Order> {
    let mut types = s.tables.build_types.iter().enumerate();
    let ty = types.find(|(_, b)| {
        idents.contains(&b.ident)
            && b.tree
                .is_some_and(|id| s.type_avail(0, id) == sim::tech::AVAILABLE)
    });
    let ti = ty.map(|(t, _)| t as i32 + crate::load::BASE_BUILDTYPES);
    ti.and_then(|ti| super::held_fought::site_order(s, frame, at, ti))
        .into_iter()
        .collect()
}

/// A unit of `types` queued at slot 0's Fort, or the Fort.
fn from_fort(s: &sim::Sim, frame: i32, home: sim::Pos, types: &[i32]) -> Vec<Order> {
    let tree = &s.tables.tech_tree;
    let mine = |b: &&sim::cities::building::Building| b.owner == 0 && b.alive && b.active;
    let fort = s.buildings.iter().filter(mine).find_map(|b| {
        let here = s.tables.build_types[b.ty?].tree?;
        let mut all = s.tables.unit_types.iter();
        let unit = all.find(|t| {
            types.contains(&t.type_index)
                && t.tree.is_some_and(|id| {
                    s.type_avail(0, id) == sim::tech::AVAILABLE && tree.queue_here(here, id)
                })
        })?;
        Some((b.index, unit.type_index))
    });
    if let Some((o, unit)) = fort {
        return package(frame, vec![o], Command::QueueUp { unit, num: 1 });
    }
    raise(s, frame, home, &FORTS)
}

/// Slot 0's buildings of `ident`, `(place, building)`.
fn mine_of(
    s: &sim::Sim,
    ident: Ident,
) -> impl Iterator<Item = (usize, &sim::cities::building::Building)> {
    let all = s.buildings.iter().enumerate();
    all.filter(move |(_, b)| {
        let is = b.ty.is_some_and(|t| s.tables.build_types[t].ident == ident);
        b.owner == 0 && b.alive && is
    })
}

/// `Term::Floored`'s package on `frame`: the line, once, on a state its gate
/// stands open on; and a Dock until then for the one that asks it.
fn floored(
    s: &sim::Sim,
    frame: i32,
    home: sim::Pos,
    (at, line): (i32, &str),
    free: bool,
    held: &mut Held,
) -> Vec<Order> {
    if held.typed {
        return Vec::new();
    }
    if !free {
        if frame < at || frame % ROUND_EVERY != LINE_AFTER || floor(s, line).is_none() {
            return Vec::new();
        }
        held.typed = true;
        let chat = Command::Chat {
            bits: 1,
            taunt: 0,
            taunt_num: 0,
            text: line.to_string(),
        };
        return vec![(frame, 0, vec![chat])];
    }
    let wait = held.razed.map_or(0, |r| r.1);
    let docks = mine_of(s, Ident::Dock).next().is_some();
    if !line.contains("science") || docks || frame < wait || frame % ROUND_EVERY < FREE_FROM {
        return Vec::new();
    }
    held.razed = Some((0, frame + ROUND_EVERY / 2));
    let about = std::iter::once(home).chain(second_cities(s).map(|(_, c)| c.pos));
    about
        .map(|p| raise(s, frame, p, &[Ident::Dock]))
        .find(|o| !o.is_empty())
        .unwrap_or_default()
}

/// What a typed level cheat takes that ours keeps, on `s`: `(rule, words)`.
/// A Military level lost leaves the population cap where it stands
/// (`Leader::set_epoch`: no store on the loss's chain); Written Word lost ends
/// in `Leader::check_transport@006bc5f0`, which takes the three transport bits
/// and every live unit's own.
fn floor(s: &sim::Sim, line: &str) -> Option<(Rule, String)> {
    let mut words = line.strip_prefix("CHEAT ")?.split(' ');
    let (word, to, who) = (words.next()?, words.next()?, words.next()?);
    let (to, who): (usize, usize) = (to.parse().ok()?, who.parse().ok()?);
    let m = &s.roster.muster[who];
    match word {
        "military" => {
            let held = s.tech[who].military_level();
            let limit = s.ai.lobby.pop_limit;
            let less = sim::economy::cost::pop_cap(&s.tables.tuning, to, limit, &m.bonuses);
            let line = format!("{who}: Military {held} to {to}, cap {} for {less}", m.cap);
            (held > to && less < m.cap).then_some((Rule::Cap, line))
        }
        "science" if to == 0 => {
            let up = s.ai.transport[who].level() != sim::ai::transport::TransportType::None;
            let own = |u: &&sim::Unit| usize::from(u.owner) == who && u.alive() && u.auto_transport;
            let n = s.units.iter().filter(own).count();
            let line = format!("{who}: {n} units with the transport bit");
            (up && n != 0).then_some((Rule::Transport, line))
        }
        _ => None,
    }
}

/// Whether Library `b` closes ahead of its Disband's unqueue
/// (`Build::do_queue@0061e410`, the pass of 2026-12-28's cells): another of its
/// owner's stands in a city, lower or in a city its owner holds as its own.
fn another_library(s: &sim::Sim, b: usize) -> bool {
    let me = &s.buildings[b];
    let other = |(k, o): (usize, &sim::cities::building::Building)| {
        let library =
            o.ty.is_some_and(|t| s.tables.build_types[t].ident == Ident::Library);
        let own = o.city.map(|c| s.cities.cities[c].race == Some(o.owner));
        k != b
            && library
            && o.owner == me.owner
            && o.alive
            && o.active
            && own.is_some_and(|own| own || o.index < me.index)
    };
    s.buildings.iter().enumerate().any(other)
}

/// `Term::Shelved`'s package on a frame no other package holds.
fn shelved(s: &sim::Sim, frame: i32, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM {
        return Vec::new();
    }
    let own = |c: usize| {
        let c = &s.cities.cities[c];
        c.alive && c.owner == 0 && c.race == Some(0) && !c.capital && !c.was_founding_capital
    };
    let mut there = mine_of(s, Ident::Library).filter(|(_, b)| b.city.is_some_and(own));
    if let Some((k, b)) = there.next() {
        let press = b.active && b.queue.items.is_empty() && another_library(s, k);
        return match press && frame >= held.press {
            true => {
                held.press = frame + PRESS_EVERY;
                package(frame, vec![b.index], Command::Disband { all: 0 })
            }
            false => Vec::new(),
        };
    }
    if frame < held.razed.map_or(0, |r| r.1) {
        return Vec::new();
    }
    let Some((_, c)) = second_cities(s).find(|&(k, _)| own(k)) else {
        return Vec::new();
    };
    held.razed = Some((0, frame + ROUND_EVERY));
    raise(s, frame, c.pos, &[Ident::Library])
}

/// The frames city `c`'s assimilation has left.
fn assimilation_left(s: &sim::Sim, c: usize) -> i64 {
    i64::from(s.tables.tuning.assimilation_timer) - s.assimilation_elapsed(c, s.frame)
}

/// `Term::Taken`'s Disband on a frame no other package holds.
fn taken(s: &sim::Sim, frame: i32, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM || frame < held.press {
        return Vec::new();
    }
    let fresh = |(k, b): &(usize, &sim::cities::building::Building)| {
        let left = b.city.map_or(0, |c| assimilation_left(s, c));
        b.active && b.queue.items.is_empty() && s.building_unassimilated(*k) && left > TAKEN_LEFT
    };
    let Some((_, b)) = mine_of(s, Ident::Farm).find(fresh) else {
        return Vec::new();
    };
    held.press = frame + PRESS_EVERY;
    package(frame, vec![b.index], Command::Disband { all: 0 })
}

/// Whether slot 0 holds Mathematics, by it an ally's sight, and a live ally
/// whose bit stands in its stored byte: what [`TYPED`] takes away.
fn sees_by_ally(s: &sim::Sim) -> Option<Vec<u8>> {
    let id = s.tables.tech_tree.roles.ally_los_preq?;
    let held = s.tables.tech_tree.has_tech(&s.tables.setup, &s.tech[0], id);
    let byte = s.ai.ai.first()?.census.ally_mask;
    let ally =
        |p: &u8| s.is_ally(0, *p) && !s.leaders.defeated[usize::from(*p)] && byte >> p & 1 != 0;
    let allies: Vec<u8> = (1..8u8).filter(ally).collect();
    (held && !allies.is_empty()).then_some(allies)
}

/// The type `t` a building of `who`'s is made again as: the newest of its
/// line `who` holds.
fn newest(s: &sim::Sim, who: usize, t: usize) -> usize {
    let tree = &s.tables.tech_tree;
    let Some(id) = s.tables.build_types[t].tree else {
        return t;
    };
    let up = tree.current_upgrade(&s.tables.setup, &s.tech[who], id);
    let mut all = s.tables.build_types.iter();
    all.position(|b| b.tree == Some(up)).unwrap_or(t)
}

/// Whether `p` is neither slot 0's ground nor an ally's.
fn abroad(s: &sim::Sim, p: sim::Pos) -> bool {
    match s.world.owner_at(p) {
        sim::world::Owner::Player(w) => w != 0 && !s.is_ally(0, w),
        _ => true,
    }
}

/// Slot 0's Generals on the map, with their places.
fn generals(s: &sim::Sim) -> Vec<(i16, sim::Pos)> {
    let general = |u: &&sim::Unit| {
        let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
        u.owner == 0 && u.alive() && u.on_map && ty.is_some_and(|t| GENERALS.contains(&t))
    };
    let mut v: Vec<_> = s
        .units
        .iter()
        .filter(general)
        .map(|u| (u.index, u.pos))
        .collect();
    v.sort_unstable_by_key(|g| g.0);
    v
}

/// Whether the original refuses an Entrench's package on `s`: its group
/// names a General of slot 0's, and none of them stands on the seat's ground
/// or an ally's (`GroupOut::validate_spell@007095e0`).
#[cfg(test)]
pub(super) fn refuses_entrench(s: &sim::Sim, cmds: &[Command]) -> bool {
    let Some(Command::Group { objects, .. }) = cmds.first() else {
        return false;
    };
    let led = generals(s);
    let mut named = led.iter().filter(|g| objects.contains(&g.0)).peekable();
    named.peek().is_some() && named.all(|g| abroad(s, g.1))
}

/// Whether the original refuses a Farm's package on `s` for the city it would
/// stand in: that city holds a `DISBAND`, and the site's verdict is
/// `RAZING_TOWN` (`BuildTypeData::blocked_location@006375b0`).
#[cfg(test)]
pub(super) fn refuses_razed_farm(s: &sim::Sim, cmds: &[Command]) -> bool {
    let Some(&Command::Build { x, y, build, .. }) = cmds.last() else {
        return false;
    };
    let ty = usize::try_from(build - crate::load::BASE_BUILDTYPES).ok();
    let farm = |&t: &usize| s.tables.build_types.get(t).map(|b| b.ident) == Some(Ident::Farm);
    let (Some(ty), at) = (ty.filter(farm), sim::Pos { x, y }) else {
        return false;
    };
    let town = s.get_town(0, ty, at).map(|c| s.cities.cities[c].building);
    town.is_some_and(|b| s.buildings[b].queue.count_disband() != 0)
        && s.blocked_site(Some(0), ty, at, None) == sim::cities::place::Blocked::RazingTown
}

/// `Term::Entrenched`'s package on `frame`.
fn entrench(s: &sim::Sim, frame: i32, home: sim::Pos) -> Vec<Order> {
    let at = frame % ROUND_EVERY;
    let led = generals(s);
    match at {
        GENERAL_AFTER if led.len() < 2 => from_fort(s, frame, home, &GENERALS),
        ABROAD_AFTER => {
            let Some(&(o, p)) = led.first().filter(|g| !abroad(s, g.1)) else {
                return Vec::new();
            };
            // The nearest city of nobody's on our side.
            let far = |c: &&sim::cities::city::City| c.alive && !s.is_ally(0, c.owner);
            let near =
                s.cities.cities.iter().filter(far).min_by_key(|c| {
                    i64::from(c.pos.x - p.x).pow(2) + i64::from(c.pos.y - p.y).pow(2)
                });
            near.map_or_else(Vec::new, |c| package(frame, vec![o], go(c.pos, QUEUE_NEW)))
        }
        at if ENTRENCH_AFTER.contains(&at) => {
            let away = led.iter().filter(|g| abroad(s, g.1)).map(|g| g.0).take(1);
            let (ox, whom, x, y) = (-1, -1, 0, 0);
            let spell = sim::orders::spell::ENTRENCH;
            let cast = Command::Spell {
                ox,
                whom,
                spell,
                x,
                y,
            };
            package(frame, away.collect(), cast)
        }
        _ => Vec::new(),
    }
}

/// `term`'s orders on `frame`, read off the state they land on; `free` is
/// whether no other package of the rule's stands there.
pub(super) fn orders(
    s: &sim::Sim,
    frame: i32,
    home: sim::Pos,
    term: Term,
    free: bool,
    held: &mut Held,
) -> Vec<Order> {
    match term {
        Term::Lodged { breaks } => lodge(s, frame, breaks, held),
        Term::Taken { .. } if free => taken(s, frame, held),
        Term::Leads { off, on }
        | Term::AtPeace { off, on }
        | Term::Ahead { off, on }
        | Term::Taken { off, on }
            if !free =>
        {
            lead(frame, off, on)
        }
        Term::Leads { .. } | Term::AtPeace { .. } | Term::Ahead { .. } | Term::Taken { .. } => {
            Vec::new()
        }
        Term::Patrolled { air } => patrol(s, frame, air, free, held),
        Term::Spared if free => Vec::new(),
        Term::Spared => spared(s, frame, home),
        Term::Floored { at, line } => floored(s, frame, home, (at, line), free, held),
        Term::Shelved if free => shelved(s, frame, held),
        Term::Shelved => Vec::new(),
        Term::Sited if free => sited(s, frame, home, held),
        Term::Sited => Vec::new(),
        Term::Typed { at } if frame == at => vec![(
            frame,
            0,
            vec![Command::Chat {
                bits: 1,
                taunt: 0,
                taunt_num: 0,
                text: TYPED.to_string(),
            }],
        )],
        Term::Typed { .. } => Vec::new(),
        Term::Razed if free => raze(s, frame, held),
        Term::Razed => Vec::new(),
        Term::Entrenched => entrench(s, frame, home),
    }
}

/// The packages of `frame` in `orders`, which stand by frame.
#[cfg(test)]
pub(super) fn sent_on(orders: &[Order], frame: i32) -> &[Order] {
    let from = orders.partition_point(|o| o.0 < frame);
    let to = orders.partition_point(|o| o.0 <= frame);
    &orders[from..to]
}

/// **A rule of the original's with a watcher**: every term's, whatever file is
/// walked. A row whose file enters another term's rule parts on that one, and
/// row 2066 did, unwatched, on 10,265 (item 5709, `docs/RECGAME.md` §284.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rule {
    /// [`Term::Lodged`]'s.
    Lodged,
    /// [`Term::Leads`]' and [`Term::AtPeace`]'s, whoever is at war.
    Leads,
    Razed,
    Entrenched,
    Sited,
    Typed,
    Ahead,
    /// A soldier's ninth point, or a plane's.
    Ninth,
    Spared,
    /// A Military level lost, the population cap's.
    Cap,
    /// Written Word lost, the transport bits'.
    Transport,
    Library,
    Taken,
    /// A finished Refinery left in no city: a reserve, no term's.
    Refinery,
}

impl Term {
    /// The rule the term's orders are sent for.
    const fn rule(self) -> Rule {
        match self {
            Term::Lodged { .. } => Rule::Lodged,
            Term::Leads { .. } | Term::AtPeace { .. } => Rule::Leads,
            Term::Razed => Rule::Razed,
            Term::Entrenched => Rule::Entrenched,
            Term::Sited => Rule::Sited,
            Term::Typed { .. } => Rule::Typed,
            Term::Ahead { .. } => Rule::Ahead,
            Term::Patrolled { .. } => Rule::Ninth,
            Term::Spared => Rule::Spared,
            Term::Floored { line, .. } => match line.as_bytes()[6] {
                b'm' => Rule::Cap,
                _ => Rule::Transport,
            },
            Term::Shelved => Rule::Library,
            Term::Taken { .. } => Rule::Taken,
        }
    }
}

/// **Every term's gate, watched on one file**: shown each frame's state ahead
/// of its packages, and the packages, it keeps a line for each frame a gate
/// stands open on, the file's own term's apart from the others', and prints
/// the walk to it.
#[derive(Debug)]
pub(super) struct Gate {
    term: Term,
    /// `(frame, what)`, each opening of the file's own term.
    pub(super) open: Vec<(i32, String)>,
    /// `(frame, whose, what)`, each opening of another term's rule: a second
    /// leaf of the row's where ours has not built it.
    pub(super) beside: Vec<(i32, Rule, String)>,
    /// The walk's own words on the way: never read by a pin.
    pub(super) seen: Vec<(i32, String)>,
    /// The state before's: units inside an ally's, by ally.
    inside: Vec<(i16, usize)>,
    broke: bool,
    /// Slot 0's live second cities, each with its sites.
    cities: Vec<(usize, Vec<i16>)>,
    crafts: usize,
    /// Slot 0's cities under a Disband, each with the sites that stood in it
    /// when it was pressed.
    pressed: Vec<(usize, Vec<i16>)>,
    /// The state before's trainers a line of types goes on from, by leader:
    /// `(owner, place, type)`.
    trainers: Vec<(usize, sim::Pos, usize)>,
    fallen: [bool; 8],
    /// The state before's buildings with a Disband queued.
    razing: Vec<usize>,
    /// The state before's units of slot 0 on a full patrol's last point.
    eighth: Vec<i16>,
}

/// The units of package `cmds`, named by its `group` half.
fn named(s: &sim::Sim, cmds: &[Command]) -> Vec<usize> {
    let Some(Command::Group { objects, .. }) = cmds.first() else {
        return Vec::new();
    };
    let own =
        |(_, u): &(usize, &sim::Unit)| u.owner == 0 && u.alive() && objects.contains(&u.index);
    let all = s.units.iter().enumerate();
    all.filter(own).map(|(k, _)| k).collect()
}

impl Gate {
    pub(super) fn of(term: Term) -> Self {
        Gate {
            term,
            open: Vec::new(),
            beside: Vec::new(),
            seen: Vec::new(),
            inside: Vec::new(),
            broke: false,
            cities: Vec::new(),
            crafts: 0,
            pressed: Vec::new(),
            trainers: Vec::new(),
            fallen: [false; 8],
            razing: Vec::new(),
            eighth: Vec::new(),
        }
    }

    /// The state ahead of `frame`'s packages, and the packages. **Every
    /// watcher is shown every file.**
    pub(super) fn see(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        self.see_lodged(frame, s);
        self.see_lead(frame, s);
        self.see_sited(frame, s);
        self.see_typed(frame, s, sent);
        self.see_ahead(frame, s);
        self.see_razed(frame, s);
        self.see_entrenched(frame, s);
        self.see_ninth(frame, s, sent);
        self.see_ninth_leg(frame, s);
        self.see_spared(frame, s, sent);
        self.see_floor(frame, s, sent);
        self.see_disbands(frame, s);
    }

    /// An opening of `rule`'s on `frame`.
    fn opens(&mut self, frame: i32, rule: Rule, what: String) {
        match self.term.rule() == rule {
            true => self.open.push((frame, what)),
            false => self.beside.push((frame, rule, what)),
        }
    }

    /// **Open where the break lands with one of either side's units inside a
    /// building of the other's** (`Leader::eject_my_shit_from_his_ass`).
    fn see_lodged(&mut self, frame: i32, s: &sim::Sim) {
        let broke = s.leaders.declare[0].broke_alliance != [0; 8];
        if broke && !self.broke {
            let was = std::mem::take(&mut self.inside);
            let gone: Vec<_> = was
                .iter()
                .filter(|(_, p)| !s.is_ally(0, *p as u8))
                .collect();
            self.seen
                .push((frame, format!("the break, {} inside", was.len())));
            if !gone.is_empty() {
                self.opens(
                    frame - 1,
                    Rule::Lodged,
                    format!("inside the ally's: {gone:?}"),
                );
            }
        }
        self.broke = broke;
        let now: Vec<(i16, usize)> = s
            .units
            .iter()
            .filter(|u| u.owner == 0 && u.alive())
            .filter_map(|u| {
                let p = s.buildings[u.inside?].owner;
                (p != 0).then_some((u.index, usize::from(p)))
            })
            .collect();
        if now != self.inside {
            self.seen.push((frame, format!("inside another's {now:?}")));
        }
        self.inside = now;
    }

    /// **Open on a computer's pass over slot 0 with slot 0 on top**
    /// (`Leader::diplomacy@006bc950`'s `bVar33`, `:1084`): from
    /// `(seed % 10 + 25) * 900`, at difficulty above 2, met, not at the
    /// `& 4`, no mutual ally, and at most two scoring above the computer.
    fn see_lead(&mut self, frame: i32, s: &sim::Sim) {
        let from = (s.info_seed() % 10 + 25) * 900;
        let score = |l: usize| s.leaders.score.get(l).map_or(0, |x| x.score);
        let live = || (0..8usize).filter(|&l| !s.leaders.defeated[l]);
        if frame % 1500 == 0 || frame == from {
            let all: Vec<_> = (0..8).map(score).collect();
            self.seen.push((frame, format!("scores {all:?}")));
        }
        if self.open.last().is_some_and(|o| o.0 + 1 == frame) {
            let war: Vec<_> = (1..8u8).map(|p| s.is_enemy(0, p)).collect();
            self.seen
                .push((frame, format!("behind the gate, at war {war:?}")));
        }
        if frame < from || s.ai.ai_off || s.ai_difficulty() <= 2 {
            return;
        }
        if live().max_by_key(|&l| (score(l), l)) != Some(0) {
            return;
        }
        for me in live().filter(|&me| me != 0) {
            let above = live().filter(|&l| score(l) > score(me)).count();
            let treaty = s.leaders.treaties[me][0];
            let agenda = s.leaders.agendas[me][0];
            let deal = &s.leaders.tribute[me];
            let mut period: i64 = 0x800;
            if deal.dip[0].agree != 1 {
                if deal.tribute_demanded[0] != 0 {
                    period = 0x2000;
                }
                if deal.counteroffer[0] != 0 {
                    period *= 2;
                }
            }
            if agenda & 8 == 0 {
                period >>= 2;
            }
            let phase = me as i64 * 8 * (period >> 6) + i64::from(frame);
            let passes = agenda & 4 != 0 || (period - 1) & phase == 0;
            let allied = s.is_ally(0, me as u8) && s.is_ally(me as u8, 0);
            if passes && treaty & 1 != 0 && treaty & 4 == 0 && !allied {
                let war = s.is_enemy(0, me as u8);
                let line = format!(
                    "{me} passes over the top, {above} above it, treaty {treaty}, war {war}"
                );
                let calm = !war || matches!(self.term, Term::Leads { .. });
                match above < 3 && calm {
                    true => self.opens(frame, Rule::Leads, line),
                    false => self.seen.push((frame, line)),
                }
            }
        }
    }

    /// **Open where a city of slot 0's closes with a site standing in it**
    /// (`City::close@00737550`).
    fn see_razed(&mut self, frame: i32, s: &sim::Sim) {
        let now: Vec<(usize, Vec<i16>)> = second_cities(s)
            .map(|(k, _)| {
                let laid = sites(s, k);
                (k, laid.into_iter().map(|b| s.buildings[b].index).collect())
            })
            .collect();
        let mut gone = Vec::new();
        for (k, laid) in &self.cities {
            if now.iter().any(|n| n.0 == *k) {
                continue;
            }
            let stand = |o: &&i16| {
                let b = s.building_by_o(0, **o);
                b.is_some_and(|b| s.buildings[b].alive && !s.buildings[b].active)
            };
            let left: Vec<_> = laid.iter().filter(stand).collect();
            self.seen
                .push((frame, format!("city {k} closed, sites {laid:?}")));
            if !left.is_empty() {
                gone.push(format!("city {k} closed, {left:?} standing"));
            }
        }
        for line in gone {
            self.opens(frame, Rule::Razed, line);
        }
        if now != self.cities {
            let members = second_cities(s).map(|(k, c)| (k, c.members.len()));
            let members: Vec<_> = members.collect();
            self.seen
                .push((frame, format!("cities {now:?}, members {members:?}")));
        }
        self.cities = now;
    }

    /// **Open where the clock of a Disband ends at a city of slot 0's with a
    /// site in it that stood there before the press** (`City::close@00737550`,
    /// `Wall::decrement_stats@00642da0`): the original refuses a town's site
    /// behind the press, so a site laid later is not counted. The frame is the
    /// state behind the clock's last call, the first the close shows on; ours'
    /// own close is not asked.
    fn see_sited(&mut self, frame: i32, s: &sim::Sim) {
        let live = |b: usize| s.buildings[b].alive && !s.buildings[b].active;
        for (k, laid) in std::mem::take(&mut self.pressed) {
            let c = &s.cities.cities[k];
            if !c.alive || s.buildings[c.building].queue.count_disband() == 0 {
                continue;
            }
            if s.disband_calls_left(c.building) != Some(1) {
                self.pressed.push((k, laid));
                continue;
            }
            let stand = |o: &&i16| s.building_by_o(0, **o).is_some_and(live);
            let left: Vec<_> = laid.iter().filter(stand).collect();
            let line = format!("city {k} closes, {left:?} of {laid:?} standing");
            match left.is_empty() {
                true => self.seen.push((frame + 1, line)),
                false => self.opens(frame + 1, Rule::Sited, line),
            }
            self.pressed.push((k, laid));
        }
        for (k, c) in second_cities(s) {
            let under = s.buildings[c.building].queue.count_disband() != 0;
            let known = self.pressed.iter().any(|p| p.0 == k);
            if under && !known {
                let laid = counted_sites(s, k)
                    .into_iter()
                    .map(|b| s.buildings[b].index);
                let laid: Vec<i16> = laid.collect();
                self.seen
                    .push((frame, format!("city {k} under a Disband, sites {laid:?}")));
                self.pressed.push((k, laid));
            }
        }
    }

    /// **Open where the line that takes Mathematics lands and slot 0 sees by an
    /// ally** (`Leader::fix_tech_flags@006d2480`).
    fn see_typed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        let typed = |c: &Command| matches!(c, Command::Chat { text, .. } if text == TYPED);
        let lands = sent.iter().any(|o| o.2.iter().any(typed));
        if frame % 1200 != 2 && !lands {
            return;
        }
        let line = format!("sees by {:?}", sees_by_ally(s));
        match lands && sees_by_ally(s).is_some() {
            true => self.opens(frame, Rule::Typed, line),
            false => self.seen.push((frame, line)),
        }
    }

    /// **Open where a leader falls to a captor who holds a newer type of a
    /// trainer it had** (`Leader::defeat_by@006d1c80`,
    /// `Build::swap_team@00628210`): the captor's tier against the state
    /// before's types. Whether ours hands one over is not asked. None goes over
    /// under `ELIMINATION` 3 (§281).
    fn see_ahead(&mut self, frame: i32, s: &sim::Sim) {
        let was = std::mem::take(&mut self.trainers);
        for p in 0..8usize {
            let end = s.leader_endgame(p as u8);
            if !s.leaders.defeated[p] || std::mem::replace(&mut self.fallen[p], true) {
                continue;
            }
            let (by, ty) = (end.defeated_by, end.defeat_type);
            let had: Vec<_> = was.iter().filter(|w| w.0 == p).map(|w| w.2).collect();
            let captor = usize::try_from(by).ok().filter(|&o| o != p);
            let behind: Vec<_> = captor.map_or_else(Vec::new, |o| {
                let up = had.iter().map(|&t| (t, newest(s, o, t)));
                up.filter(|h| h.0 != h.1).collect()
            });
            let line = format!("{p} falls to {by}, type {ty}: trainers {had:?}, behind {behind:?}");
            match behind.is_empty() {
                true => self.seen.push((frame, line)),
                false => self.opens(frame, Rule::Ahead, line),
            }
        }
        let line_of = |t: usize| {
            // A Dock's three types share an `Ident`.
            let line = [Ident::Stable, Ident::SiegeFactory, Ident::Dock];
            line.contains(&s.tables.build_types[t].ident)
        };
        self.trainers = s
            .buildings
            .iter()
            .filter(|b| b.alive && b.active)
            .filter_map(|b| {
                let t = b.ty.filter(|&t| line_of(t))?;
                Some((usize::from(b.owner), b.pos, t))
            })
            .collect();
        if frame % 3000 == 0 {
            let ages: Vec<_> = s.tech.iter().take(8).map(|t| t.ages).collect();
            let had: Vec<_> = self.trainers.iter().map(|w| w.0).collect();
            self.seen
                .push((frame, format!("ages {ages:?}, old trainers of {had:?}")));
        }
    }

    /// **Open where a shifted `patrol` lands on a patrol of eight points**
    /// (`Group::action_patrol@007030c0`, `action_air_patrol@007029d0`): a member
    /// on the map and not busy, a soldier in a group with no plane, or a plane
    /// under its own.
    fn see_ninth(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for (.., cmds) in sent {
            let Some(Command::Patrol { queued: 1, .. }) = cmds.last() else {
                continue;
            };
            let group = named(s, cmds);
            let air = group.iter().any(|&k| s.is_plane(k));
            let points = |&k: &usize| {
                let u = &s.units[k];
                let of = |o: &sim::orders::Order| match &o.body {
                    Body::Patrol(p) if !air => Some(p.points.len()),
                    Body::AirPatrol(p) if air => Some(p.points.len()),
                    _ => None,
                };
                let first = usize::from(air).max(usize::from(!air) * u.orders.len());
                let n = u.orders.iter().take(first).find_map(of)?;
                (u.on_map && !s.is_busy(k)).then_some((u.index, n))
            };
            let all: Vec<_> = group.iter().filter_map(points).collect();
            let full: Vec<i16> = all
                .iter()
                .filter(|p| p.1 >= FULL_PATROL)
                .map(|p| p.0)
                .collect();
            if !full.is_empty() {
                let line = format!("a ninth point, air {air}: {full:?} of {all:?}");
                self.opens(frame, Rule::Ninth, line);
            }
        }
    }

    /// Prints where a patrol of slot 0's of eight points or more leaves its
    /// eighth: the leg to a ninth.
    fn see_ninth_leg(&mut self, frame: i32, s: &sim::Sim) {
        let own = s.units.iter().filter(|u| u.owner == 0 && u.alive());
        let at = |u: &sim::Unit| {
            let (len, at) = u.orders.iter().find_map(|o| match &o.body {
                Body::Patrol(p) => Some((p.points.len(), p.waypoint)),
                Body::AirPatrol(p) => Some((p.points.len(), p.waypoint)),
                _ => None,
            })?;
            (len >= FULL_PATROL).then_some((u.index, at))
        };
        let full: Vec<_> = own.filter_map(at).collect();
        for &(o, at) in &full {
            if at + 1 != FULL_PATROL && self.eighth.contains(&o) {
                let line = format!("{o} leaves a full patrol's eighth point for {at}");
                self.seen.push((frame, line));
            }
        }
        let last = |p: &&(i16, usize)| p.1 + 1 == FULL_PATROL;
        self.eighth = full.iter().filter(last).map(|p| p.0).collect();
    }

    /// **Open where an `attack` that spares Spies lands at the head of the queue
    /// of a group with a Spy that holds an order** (`Group::action_halt@0070d0c0`).
    fn see_spared(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for (.., cmds) in sent {
            let Some(&Command::Attack {
                ox,
                whom,
                ignore,
                queued: 0,
            }) = cmds.last()
            else {
                continue;
            };
            if ignore & SPARE_SPIES == 0 {
                continue;
            }
            let led = spies(s);
            let has = |&k: &usize| led.contains(&s.units[k].index);
            let spies: Vec<_> = named(s, cmds)
                .into_iter()
                .filter(has)
                .map(|k| (s.units[k].index, s.units[k].orders.len(), s.is_busy(k)))
                .collect();
            let line = format!("spared {spies:?} (orders, busy), at {whom}/{ox}");
            match spies.iter().any(|p| p.1 != 0) {
                true => self.opens(frame, Rule::Spared, line),
                false => self.seen.push((frame, line)),
            }
        }
    }

    /// **Open where a level cheat lands that takes what [`floor`] names.**
    fn see_floor(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for c in sent.iter().flat_map(|o| &o.2) {
            if let Command::Chat { text, .. } = c
                && let Some((rule, line)) = floor(s, text)
            {
                self.opens(frame, rule, line);
            }
        }
        if frame % 1800 == 2 {
            let docks = mine_of(s, Ident::Dock).filter(|(_, b)| b.active).count();
            let line = format!(
                "{docks} Docks; {:?}; {:?}",
                floor(s, "CHEAT military 0 0"),
                floor(s, "CHEAT science 0 0")
            );
            self.seen.push((frame, line));
        }
    }

    /// **Three rules of a Disband's, whoever's.** A Library's with another of
    /// the seat's standing, on the state behind its clock's last call
    /// ([`another_library`]); a finished Refinery in a city whose own Disband
    /// ends, the same; and a building in a city taken and not yet assimilated
    /// (`ObjectData::train_time@006508c0`, 25/16 as long), on the frame the press
    /// lands, with the state ours closes it on.
    fn see_disbands(&mut self, frame: i32, s: &sim::Sim) {
        let has = |(_, b): &(usize, &sim::cities::building::Building)| {
            b.alive && b.queue.count_disband() != 0
        };
        let now: Vec<usize> = s
            .buildings
            .iter()
            .enumerate()
            .filter(has)
            .map(|b| b.0)
            .collect();
        for &k in &now {
            let b = &s.buildings[k];
            let id = (b.owner, b.index);
            let is = |b: usize, ident| {
                let ty = s.buildings[b].ty;
                ty.is_some_and(|t| s.tables.build_types[t].ident == ident)
            };
            let left = s.disband_calls_left(k);
            let ends = left == Some(1);
            if ends && is(k, Ident::Library) && another_library(s, k) {
                let line = format!("Library {id:?} ends its Disband, another stands");
                self.opens(frame + 1, Rule::Library, line);
            }
            if ends && let Some(c) = b.city.filter(|_| s.building_is_city(k)) {
                let members = &s.cities.cities[c].members;
                let left = |&&m: &&usize| s.buildings[m].active && is(m, Ident::Refinery);
                if members.iter().any(|m| left(&m)) {
                    let line = format!("city {id:?} ends its Disband over a Refinery");
                    self.opens(frame + 1, Rule::Refinery, line);
                }
            }
            if self.razing.contains(&k) || !s.building_unassimilated(k) {
                continue;
            }
            let to = b.city.map_or(0, |c| assimilation_left(s, c));
            let line = format!("{id:?} pressed, {left:?} calls left, {to} to its assimilation");
            match left.is_some_and(|n| i64::from(n) < to) {
                true => self.opens(frame - 1, Rule::Taken, line),
                false => self.seen.push((frame - 1, line)),
            }
        }
        self.razing = now;
    }

    /// **Open where a General is under an Entrench off the seat's ground and
    /// its allies'** (`GroupOut::validate_spell@007095e0`, which refuses it).
    fn see_entrenched(&mut self, frame: i32, s: &sim::Sim) {
        let under = |o: i16| {
            let craft = |x: &sim::orders::Order| match x.body {
                Body::Cast(c) => c.spell == sim::orders::spell::ENTRENCH,
                _ => false,
            };
            unit_of(s, o).is_some_and(|u| u.orders.iter().any(craft))
        };
        let led = generals(s);
        let cast: Vec<_> = led
            .iter()
            .filter(|g| under(g.0) && abroad(s, g.1))
            .collect();
        if cast.len() > self.crafts {
            self.opens(
                frame - 1,
                Rule::Entrenched,
                format!("under Entrench abroad: {cast:?}"),
            );
        }
        self.crafts = cast.len();
        if frame % 600 == 510 {
            let at: Vec<_> = led.iter().map(|g| (g.0, abroad(s, g.1))).collect();
            self.seen.push((frame, format!("Generals, abroad {at:?}")));
        }
    }
}
