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
pub(super) use crate::walk::gates::{
    GENERALS, Gate, HELICOPTERS, HOLD_FIRE, PLUNDERERS, Rule, SPARE_SPIES, SPIES, abroad, aloft,
    another_library, assimilation_left, behind_line, counted_sites, dist, escort, floor, generals,
    holds, hulls, map_bit, mine_of, mine_on_map, number_taken, planes_out, russian_towns,
    second_cities, sites, spies,
};
use sim::cities::build::Ident;
use sim::combat::Obj;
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
    /// The forty-sixth's four (item 5726, §289): slot 0's one Airbase razed with
    /// its planes up, the next building laid on its number, and a `recall` there.
    Rehomed,
    /// A `move_to` whose last byte, `disembark`, is 1: the soldiers', and a loaded
    /// hull's where one is at sea.
    Landed,
    /// A `come_out` at a unit already out: a soldier's captain, or a Citizen.
    Out { citizen: bool },
    /// A line that takes a level of a Spanish computer's, on the first round from
    /// `at` its gate stands open on.
    Mapped { at: i32, line: &'static str },
    /// The forty-seventh's four (item 5746, §256): the options' `buildings` at
    /// [`HOLD_FIRE`] by a `leader_options` past frame 0, and a Helicopter trained
    /// behind it and marched by an enemy's city.
    Stanced,
    /// A Citizen's `follow` or `guard` behind a walk, its target disbanded, a
    /// unit born on the number, and a `move_to` at the head.
    Followed { guard: bool },
    /// [`Term::Leads`]' orders, and slot 0's Despot stood by the city its army
    /// goes to.
    Plundered { off: i32, on: i32 },
    /// A `come_out` at a plane in flight.
    Grounded,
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
    /// [`Term::Floored`]'s line, or [`Term::Mapped`]'s, sent.
    typed: bool,
    /// [`Term::Rehomed`]'s Airbase under its Disband: `(slot, number)`.
    base: Option<(usize, i16)>,
    /// The buildings laid for its number.
    laid: usize,
    /// [`Term::Followed`]'s Citizen, its target, and the orders sent.
    chain: Option<Chain>,
    /// [`Term::Followed`]'s first frame of the next.
    again: i32,
}

/// What [`Term::Followed`] keeps of one chain: places in `Sim::units`.
#[derive(Debug, Clone, Copy)]
struct Chain {
    walker: usize,
    target: usize,
    step: usize,
}

/// The captains a term lodges.
const LODGED_MAX: usize = 4;
/// `queued` 2, `QUEUE_NEW`.
const QUEUE_NEW: i8 = 2;
/// `queued` 0, `QUEUE_FIRST`: the order at the head.
const QUEUE_FIRST: i8 = 0;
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
const FORTS: [Ident; 2] = [Ident::Fort, Ident::RedFort];
/// The army's patrol of a round and its shifted clicks, two frames apart, the
/// eighth ahead of the round's `form`: the seventh is a soldier's ninth point
/// (`Group::action_patrol@007030c0`), the eighth a plane's
/// (`Group::action_air_patrol@007029d0`).
const PATROL_AT: i32 = 100;
const CLICKS: i32 = 9;
/// The planes' first click, behind the round's `launch_patrol`.
const AIR_FROM: i32 = 344;
/// The army's rounds with a long patrol.
const PATROL_ROUNDS: i32 = 4;
/// The Spy's march, and the attack.
const SPY_MARCH_AFTER: i32 = 262;
const SPY_ATTACK_AFTER: i32 = 270;
/// [`Term::Floored`]'s frame of a round, [`Term::Typed`]'s 12,202: no other package
/// stands there, and a file holds one a frame.
const LINE_AFTER: i32 = 202;
/// The Disband's calls left that [`Term::Rehomed`]'s planes go up from.
const UP_FROM: i32 = 30;
/// The frames between two sites laid for the razed Airbase's number.
const LAY_EVERY: i32 = 6;
/// The first round of [`Term::Landed`] and [`Term::Out`].
const ASHORE_ROUND: i32 = 4;
/// The mask of every file's own frame-0 `leader_options`, its `BitMask` struct
/// raw: bits 1 and 3.
pub(super) const OPTIONS_MASK: [u8; 16] = [32, 0, 0, 0, 4, 0, 0, 0, 2, 0, 0, 0, 10, 0, 0, 0];
/// The tiles off the enemy's city [`Term::Stanced`]'s Helicopter stands at, and how
/// near is there.
const HOVER_TILES: i32 = 5;
const THERE_TILES: i32 = 3;
/// The walk ahead of [`Term::Followed`]'s order, in `move_to`s, and how far each
/// is from the capital in tiles.
const CHAIN_WALKS: usize = 8;
const CHAIN_TILES: i32 = 5;
/// `DESPOTISM`.
const DESPOTISM: i32 = 0x26f;
/// Where he stands: inside the radius, off the city's own guns.
const STAND_TILES: i32 = 16;
const HIGH: i32 = 500;
/// The soldiers of one more train a round, and the frames between the army's
/// marches; `orders` 2, `ATTACK_TO`.
const LEVY_MORE: i32 = 5;
const MARCH_EVERY: i32 = 90;
const ATTACK_TO: i8 = 2;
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
        if frame < at || frame % ROUND_EVERY != LINE_AFTER || floor(s, 1, line).is_empty() {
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

/// Slot 0's planes in building `b` that a `launch_patrol` sends up.
fn can_fly(s: &sim::Sim, b: usize) -> usize {
    let own = s.units.iter().enumerate();
    own.filter(|(k, u)| {
        let inside = u.owner == 0 && u.alive() && u.inside == Some(b);
        inside && u.mana_burn == 0 && s.is_plane(*k) && !s.is_missile(*k)
    })
    .count()
}

/// `Term::Rehomed`'s package on a frame no other package holds: the Disband, the
/// planes up ahead of the close, a site on the number, the `recall`.
fn rehomed(s: &sim::Sim, frame: i32, home: sim::Pos, held: &mut Held) -> Vec<Order> {
    let Some((b, o)) = held.base else {
        if frame % ROUND_EVERY < FREE_FROM || frame < held.press {
            return Vec::new();
        }
        // One Airbase: with a second the planes ask for the nearest.
        let bases: Vec<_> = mine_of(s, Ident::Airbase).collect();
        let [(b, base)] = bases[..] else {
            return Vec::new();
        };
        let ready = base.active && base.queue.items.is_empty() && !s.disband_refused(&[b]);
        if !ready || can_fly(s, b) == 0 {
            return Vec::new();
        }
        (held.base, held.press) = (Some((b, base.index)), frame + 2);
        held.laid = 0;
        return package(frame, vec![base.index], Command::Disband { all: 0 });
    };
    let base = &s.buildings[b];
    if base.alive {
        let left = s.disband_calls_left(b);
        if left.is_none() && frame > held.press {
            (held.base, held.press) = (None, frame + PRESS_EVERY);
        }
        if left.is_some_and(|n| n <= UP_FROM) && can_fly(s, b) != 0 {
            let launch = Command::LaunchPatrol {
                to_x: home.x,
                to_y: home.y,
                queued: i32::from(QUEUE_NEW),
                shift: 0,
                ctrl: 0,
                alt: 0,
            };
            return package(frame, vec![o], launch);
        }
        return Vec::new();
    }
    if !planes_out(s).iter().any(|p| p.1 == b) {
        (held.base, held.press) = (None, frame + PRESS_EVERY);
        return Vec::new();
    }
    if s.building_by_o(0, o).is_some_and(|k| s.buildings[k].alive) {
        (held.base, held.press) = (None, frame + PRESS_EVERY);
        return package(frame, vec![o], Command::Recall);
    }
    // The number is held for 30 frames behind the close.
    if base.hold_frames != 0 || frame < held.press {
        return Vec::new();
    }
    let idents = [Ident::Airbase, Ident::Farm, Ident::Barracks];
    let about = std::iter::once(home).chain(second_cities(s).map(|(_, c)| c.pos));
    for at in about {
        for k in 0..idents.len() {
            let site = raise(s, frame, at, &[idents[(held.laid + k) % idents.len()]]);
            if !site.is_empty() {
                (held.laid, held.press) = (held.laid + k + 1, frame + LAY_EVERY);
                return site;
            }
        }
    }
    Vec::new()
}

/// `Term::Landed`'s package on a frame no other package holds, one a round, a
/// loaded hull's ahead of the soldiers'.
fn landed(s: &sim::Sim, frame: i32, home: sim::Pos, held: &mut Held) -> Vec<Order> {
    let round = frame / ROUND_EVERY;
    if frame % ROUND_EVERY < FREE_FROM || round < ASHORE_ROUND {
        return Vec::new();
    }
    let to = |p: sim::Pos| {
        let mut go = go(p, QUEUE_NEW);
        if let Command::MoveTo { disembark, .. } = &mut go {
            *disembark = 1;
        }
        go
    };
    // `clicks`: the round, and its orders: 1 the soldiers', 2 a hull's.
    if held.clicks.0 != round {
        held.clicks = (round, 0);
    }
    if held.clicks.1 & 2 == 0
        && let Some(&hull) = hulls(s).first()
    {
        held.clicks.1 |= 2;
        let goal = super::held_fought::nearest_enemy_city(s, home).unwrap_or(home);
        return package(frame, vec![hull], to(goal));
    }
    if held.clicks.1 == 0 {
        held.clicks.1 = 1;
        let ashore = |&o: &i16| unit_of(s, o).is_some_and(|u| u.on_map);
        let group: Vec<i16> = captains(s).into_iter().filter(ashore).take(3).collect();
        return package(frame, group, to(home));
    }
    Vec::new()
}

/// Whether a `come_out` of `u` is one of a unit already out: on the map, in no
/// building, no hull, and no plane nor on the water (whose arms were not run).
fn ashore(s: &sim::Sim, u: usize) -> bool {
    let un = &s.units[u];
    let out = un.alive() && un.on_map && un.inside.is_none() && un.inside_unit.is_none();
    out && !s.is_plane(u) && !s.world.is_ocean(un.pos.cell())
}

/// `Term::Out`'s package on a frame no other package holds, one a round.
fn out(s: &sim::Sim, frame: i32, citizen: bool, held: &mut Held) -> Vec<Order> {
    let round = frame / ROUND_EVERY;
    if frame % ROUND_EVERY < FREE_FROM || round < ASHORE_ROUND || held.clicks.0 == round {
        return Vec::new();
    }
    let place = |o: i16| {
        let mut own = s.units.iter();
        own.position(|u| u.owner == 0 && u.alive() && u.index == o)
    };
    let who = match citizen {
        true => citizens(s).into_iter().map(|(_, u)| u).collect(),
        false => captains(s)
            .into_iter()
            .filter_map(place)
            .collect::<Vec<_>>(),
    };
    let Some(u) = who.into_iter().find(|&u| ashore(s, u)) else {
        return Vec::new();
    };
    held.clicks.0 = round;
    let (who, o, uid) = (0, i32::from(s.units[u].index), s.units[u].uid as i16);
    vec![(frame, 0, vec![Command::ComeOut { who, o, uid }])]
}

/// The point `tiles` off `to`, on the line to `from`.
fn short_of(to: sim::Pos, from: sim::Pos, tiles: i32) -> sim::Pos {
    let (dx, dy) = (from.x - to.x, from.y - to.y);
    let far = i64::from(sim::world::vector_dist(dx.abs(), dy.abs())).max(1);
    let off = i64::from(tiles * sim::ids::scale::UNITS_PER_TILE).min(far);
    sim::Pos {
        x: to.x + (i64::from(dx) * off / far) as i32,
        y: to.y + (i64::from(dy) * off / far) as i32,
    }
}

/// `Term::Stanced`'s package on a frame no other package holds: the option, the
/// captains put back to the option's own default, a Helicopter, its march.
fn stanced(s: &sim::Sim, frame: i32, home: sim::Pos, held: &mut Held) -> Vec<Order> {
    let round = frame / ROUND_EVERY;
    if frame % ROUND_EVERY < FREE_FROM || round < ASHORE_ROUND {
        return Vec::new();
    }
    let Some((_, base)) = mine_of(s, Ident::Airbase).find(|(_, b)| b.active) else {
        return Vec::new();
    };
    if !held.typed {
        held.typed = true;
        let options = Command::LeaderOptions {
            who: 0,
            peasants: 0,
            peasants_wait: 2,
            buildings: HOLD_FIRE,
            mask: OPTIONS_MASK,
        };
        return vec![(frame, 0, vec![options])];
    }
    // `clicks`: the round, and its orders: 1 the captains', 2 the train.
    if held.clicks.0 != round {
        held.clicks = (round, 0);
    }
    if held.clicks.1 & 1 == 0 {
        held.clicks.1 |= 1;
        let held = |o: &i16| unit_of(s, *o).is_some_and(|u| i32::from(u.stance) == HOLD_FIRE);
        let group: Vec<i16> = captains(s).into_iter().filter(held).collect();
        if !group.is_empty() {
            return package(frame, group, Command::Stance { stance: 0 });
        }
    }
    let up = mine_on_map(s, |t| HELICOPTERS.contains(&t));
    if held.clicks.1 & 2 == 0 && up.len() < 2 {
        held.clicks.1 |= 2;
        let tree = &s.tables.tech_tree;
        let here = base.ty.and_then(|t| s.tables.build_types[t].tree);
        let can = |t: &&sim::UnitType| {
            let open = |id| {
                let queued = here.is_some_and(|h| tree.queue_here(h, id));
                queued && s.type_avail(0, id) == sim::tech::AVAILABLE
            };
            HELICOPTERS.contains(&t.type_index) && t.tree.is_some_and(open)
        };
        let types = s.tables.unit_types.iter().filter(can);
        let Some(unit) = types.map(|t| t.type_index).max() else {
            return Vec::new();
        };
        return package(frame, vec![base.index], Command::QueueUp { unit, num: 1 });
    }
    let Some(foe) = super::held_fought::nearest_enemy_city(s, home) else {
        return Vec::new();
    };
    let to = short_of(foe, home, HOVER_TILES);
    let there = THERE_TILES * sim::ids::scale::UNITS_PER_TILE;
    let away = |k: &usize| {
        let u = &s.units[*k];
        u.orders.is_empty() && dist(u.pos, to) > there
    };
    let away: Vec<i16> = up
        .into_iter()
        .filter(away)
        .map(|k| s.units[k].index)
        .collect();
    if away.is_empty() || frame < held.press {
        return Vec::new();
    }
    held.press = frame + PRESS_EVERY;
    package(frame, away, go(to, QUEUE_NEW))
}

/// `Term::Followed`'s package on a frame no other package holds.
fn followed(s: &sim::Sim, frame: i32, home: sim::Pos, guard: bool, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM || frame / ROUND_EVERY == 0 || frame < held.again {
        return Vec::new();
    }
    let walk = |n: usize, queued| {
        let far = leg(home, n as i32 * 4);
        let at = |a: i32, b: i32| b + (a - b) * CHAIN_TILES;
        let to = sim::Pos {
            x: at(far.x, home.x),
            y: at(far.y, home.y),
        };
        go(to, queued)
    };
    let Some(mut c) = held.chain else {
        // A birth takes the lowest free number, so the lowest Citizen's is soon
        // taken again; the walker is neither the next, who casts the crafts, nor
        // the highest, who lays the sites.
        let all = citizens(s);
        let [first, _, .., walker, _] = all[..] else {
            return Vec::new();
        };
        held.chain = Some(Chain {
            walker: walker.1,
            target: first.1,
            step: 1,
        });
        return package(frame, vec![walker.0], walk(0, QUEUE_NEW));
    };
    let (a, t) = (&s.units[c.walker], &s.units[c.target]);
    let sent = c.step;
    c.step += 1;
    held.chain = Some(c);
    let off = |held: &mut Held| {
        held.chain = None;
        held.again = frame + PRESS_EVERY;
        Vec::new()
    };
    let named = escort(a).is_some_and(|e| e.0 == c.target);
    if !a.alive() || !a.on_map || sent > CHAIN_WALKS && !named {
        return off(held);
    }
    if sent <= CHAIN_WALKS && !t.alive() {
        return off(held);
    }
    if sent < CHAIN_WALKS {
        return package(frame, vec![a.index], walk(sent, QUEUE_LAST));
    }
    if sent == CHAIN_WALKS {
        let (ox, whom, queued) = (i32::from(t.index), 0, i32::from(QUEUE_LAST));
        let order = match guard {
            true => Command::Guard { ox, whom, queued },
            false => Command::Follow { ox, whom, queued },
        };
        return package(frame, vec![a.index], order);
    }
    if t.alive() {
        // Once, and a target that stands is a chain let go.
        return match sent == CHAIN_WALKS + 1 {
            true => package(frame, vec![t.index], Command::Disband { all: 0 }),
            false => off(held),
        };
    }
    if sent == CHAIN_WALKS + 2 {
        // A birth behind the number's 30 held frames, whatever the round trains.
        let hall = second_cities(s).map(|(_, c)| c.building);
        let own = s.cities.cities.iter().filter(|c| c.alive && c.owner == 0);
        let hall = own.map(|c| c.building).chain(hall).next();
        let (unit, num) = (crate::script::CITIZEN, 2);
        return hall.map_or_else(Vec::new, |b| {
            package(
                frame,
                vec![s.buildings[b].index],
                Command::QueueUp { unit, num },
            )
        });
    }
    if number_taken(s, c.walker).is_none() {
        return Vec::new();
    }
    held.chain = None;
    held.again = frame + PRESS_EVERY;
    package(frame, vec![a.index], walk(1, QUEUE_FIRST))
}

/// `Term::Plundered`'s package on a frame no other package holds: the Senate,
/// Despotism, and the Despot he comes with sent by the city the army goes to.
fn plundered(s: &sim::Sim, frame: i32, home: sim::Pos, held: &mut Held) -> Vec<Order> {
    if frame % ROUND_EVERY < FREE_FROM || frame < held.press {
        return Vec::new();
    }
    let him = mine_on_map(s, |t| PLUNDERERS.contains(&t));
    let Some(&him) = him.first() else {
        held.press = frame + PRESS_EVERY;
        let Some((_, senate)) = mine_of(s, Ident::Senate).next() else {
            return raise(s, frame, home, &[Ident::Senate]);
        };
        let ready = senate.active && senate.queue.items.is_empty();
        return match ready && s.tech[0].gov_hero_frame < 0 {
            true => {
                let (unit, num) = (DESPOTISM, 1);
                package(frame, vec![senate.index], Command::QueueUp { unit, num })
            }
            false => Vec::new(),
        };
    };
    let paying = russian_towns(s).into_iter();
    let paying = paying.filter(|t| t.pays && t.base != 0 && s.is_enemy(0, t.owner));
    let town = paying.min_by_key(|t| (dist(t.pos, home), t.place));
    let round = frame / ROUND_EVERY;
    if held.clicks.0 != round {
        held.clicks = (round, 0);
    }
    let army = super::held_fought::soldiers(s);
    // Soldiers past the round's own levy, then the army at the city, again
    // behind each of the round's orders that call it home.
    let levy = super::held_fought::trainers(s, round as usize);
    if let Some(&(o, unit)) = levy.get(held.clicks.1 as usize) {
        held.clicks.1 += 1;
        return package(
            frame,
            vec![o],
            Command::QueueUp {
                unit,
                num: LEVY_MORE,
            },
        );
    }
    if let Some(t) = town.filter(|_| !army.is_empty() && frame >= held.again) {
        held.again = frame + MARCH_EVERY;
        let mut at = go(t.pos, QUEUE_NEW);
        if let Command::MoveTo { orders, .. } = &mut at {
            *orders = ATTACK_TO;
        }
        return package(frame, army.into_iter().map(|a| a.0).collect(), at);
    }
    let n = army.len().max(1) as i64;
    let sum = |of: fn(&sim::Pos) -> i32| army.iter().map(|(_, p)| i64::from(of(p))).sum::<i64>();
    let from = match army.is_empty() {
        true => home,
        false => sim::Pos {
            x: (sum(|p| p.x) / n) as i32,
            y: (sum(|p| p.y) / n) as i32,
        },
    };
    let near = super::held_fought::nearest_enemy_city(s, from);
    let Some(foe) = town.map(|t| t.pos).or(near) else {
        return Vec::new();
    };
    let u = &s.units[him];
    let to = short_of(foe, u.pos, STAND_TILES);
    let there = THERE_TILES * sim::ids::scale::UNITS_PER_TILE;
    if dist(u.pos, to) <= there || frame < held.laid as i32 {
        return Vec::new();
    }
    held.laid = (frame + PRESS_EVERY) as usize;
    package(frame, vec![u.index], go(to, QUEUE_NEW))
}

/// `Term::Grounded`'s package on a frame no other package holds, one a round.
fn grounded(s: &sim::Sim, frame: i32, held: &mut Held) -> Vec<Order> {
    let round = frame / ROUND_EVERY;
    if frame % ROUND_EVERY < FREE_FROM || round < ASHORE_ROUND || held.clicks.0 == round {
        return Vec::new();
    }
    let high = |k: usize| aloft(s, k).is_some_and(|(ground, z)| z > ground + HIGH);
    let up = |k: &usize| s.units[*k].owner == 0 && high(*k);
    let Some(u) = (0..s.units.len())
        .filter(up)
        .min_by_key(|&k| s.units[k].index)
    else {
        return Vec::new();
    };
    held.clicks.0 = round;
    let (who, o, uid) = (0, i32::from(s.units[u].index), s.units[u].uid as i16);
    vec![(frame, 0, vec![Command::ComeOut { who, o, uid }])]
}

/// `Term::Mapped`'s line, once.
fn mapped(s: &sim::Sim, frame: i32, at: i32, line: &str, held: &mut Held) -> Vec<Order> {
    let round = frame >= at && frame % ROUND_EVERY == LINE_AFTER;
    if held.typed || !round || map_bit(s, 1, line).is_none() {
        return Vec::new();
    }
    held.typed = true;
    let chat = Command::Chat {
        bits: 1,
        taunt: 0,
        taunt_num: 0,
        text: line.to_string(),
    };
    vec![(frame, 0, vec![chat])]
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
        | Term::Plundered { off, on }
            if !free =>
        {
            lead(frame, off, on)
        }
        Term::Leads { .. } | Term::AtPeace { .. } | Term::Ahead { .. } | Term::Taken { .. } => {
            Vec::new()
        }
        Term::Stanced if free => stanced(s, frame, home, held),
        Term::Followed { guard } if free => followed(s, frame, home, guard, held),
        Term::Plundered { .. } if free => plundered(s, frame, home, held),
        Term::Grounded if free => grounded(s, frame, held),
        Term::Stanced | Term::Followed { .. } | Term::Plundered { .. } | Term::Grounded => {
            Vec::new()
        }
        Term::Patrolled { air } => patrol(s, frame, air, free, held),
        Term::Spared if free => Vec::new(),
        Term::Spared => spared(s, frame, home),
        Term::Floored { at, line } => floored(s, frame, home, (at, line), free, held),
        Term::Rehomed if free => rehomed(s, frame, home, held),
        Term::Landed if free => landed(s, frame, home, held),
        Term::Out { citizen } if free => out(s, frame, citizen, held),
        Term::Mapped { at, line } if !free => mapped(s, frame, at, line, held),
        Term::Rehomed | Term::Landed | Term::Out { .. } | Term::Mapped { .. } => Vec::new(),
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

impl Term {
    /// The rule the term's orders are sent for.
    pub(super) const fn rule(self) -> Rule {
        match self {
            Term::Lodged { .. } => Rule::Lodged,
            Term::Leads { .. } => Rule::Leads,
            Term::AtPeace { .. } => Rule::AtPeace,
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
            Term::Rehomed => Rule::Rehomed,
            Term::Landed => Rule::Landed,
            Term::Out { .. } => Rule::Out,
            Term::Mapped { .. } => Rule::Mapped,
            Term::Stanced => Rule::Stanced,
            Term::Followed { .. } => Rule::Followed,
            Term::Plundered { .. } => Rule::Plundered,
            Term::Grounded => Rule::Grounded,
        }
    }
}

impl From<Term> for Option<Rule> {
    fn from(term: Term) -> Self {
        Some(term.rule())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The Refinery's gate opens on an orphan that pays, and on no other**
    /// (reader D's D7, the pass of 2026-12-28, evening): a second city of slot
    /// 0's with a Refinery is closed. In no city it opens with an oil income and
    /// stays shut without one. A city that takes it in is not posed here.
    #[test]
    fn the_refinery_s_gate_asks_a_city_and_an_income() {
        let home = std::env::var("HOME").unwrap_or_default();
        let recordings = std::path::PathBuf::from(home).join("ron-golden/recordings");
        let page = crate::testenv::experiment(&recordings, "item5383-v080-start254.rcx");
        let (Some(page), Some(inst)) = (page, crate::testenv::install()) else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let page = crate::recgame::read(&page.to_string_lossy()).expect("the sweep page");
        let opened = |income: i32| -> Vec<(i32, Rule)> {
            let mut built = crate::checksum::playback::recording_start(&loaded, &page);
            let s = &mut built.sim;
            let ty = |i| s.tables.build_types.iter().position(|b| b.ident == i);
            let (village, refinery) = (ty(Ident::Village).unwrap(), ty(Ident::Refinery).unwrap());
            let tile = sim::ids::scale::UNITS_PER_TILE;
            let far = s.cities.cities.iter().filter(|c| c.alive).map(|c| c.pos);
            let far: Vec<_> = far.collect();
            // The cell of the map farthest from every city.
            let (n, cell) = (s.world.width(), sim::ids::scale::TILES_PER_CELL * tile);
            let cells = (8..n - 8).flat_map(|x| (8..n - 8).map(move |y| (x, y)));
            let at = cells
                .map(|(x, y)| sim::Pos {
                    x: x * cell,
                    y: y * cell,
                })
                .max_by_key(|p| {
                    let d = |c: &sim::Pos| (c.x - p.x).abs().max((c.y - p.y).abs());
                    far.iter().map(d).min()
                })
                .expect("a cell");
            let by = |x: i32| sim::Pos {
                x: at.x + x * tile,
                y: at.y,
            };
            let mut raise = |t, p| {
                let b = s.setup().init_build(0, t, p, false);
                s.setup().activate(b, false, false);
                b
            };
            let city = raise(village, at);
            let b = raise(refinery, by(8));
            assert!(s.buildings[b].active && s.buildings[b].city == s.buildings[city].city);
            s.economy.ledgers[0].income[sim::economy::Resource::Oil as usize] = income;
            let mut gate = Gate::of(Term::Sited);
            gate.see_refinery(1, s);
            s.setup().close_building(city, false);
            let behind = (s.buildings[b].active, s.buildings[b].city.is_some());
            assert_eq!(behind, (true, false), "the Refinery behind the close");
            gate.see_refinery(2, s);
            gate.see_refinery(3, s);
            gate.beside.iter().map(|o| (o.0, o.1)).collect()
        };
        assert_eq!(opened(100), [(2, Rule::Refinery)], "an orphan pays");
        assert_eq!(opened(0), [], "no oil income");
    }

    /// The sweep page's game at its start, with the install it was built on;
    /// `None` where the machine has neither.
    fn a_page() -> Option<(crate::load::Loaded, crate::recgame::RecGame)> {
        let home = std::env::var("HOME").unwrap_or_default();
        let recordings = std::path::PathBuf::from(home).join("ron-golden/recordings");
        let page = crate::testenv::experiment(&recordings, "item5383-v080-start254.rcx");
        let (page, inst) = (page?, crate::testenv::install()?);
        let loaded = crate::load::load(&inst).unwrap();
        let page = crate::recgame::read(&page.to_string_lossy()).expect("the sweep page");
        Some((loaded, page))
    }

    /// `line` typed to leaders `bits` by slot 0, as a file holds it.
    fn typed(bits: i32, line: &str) -> Vec<Order> {
        let chat = Command::Chat {
            bits,
            taunt: 0,
            taunt_num: 0,
            text: line.to_string(),
        };
        vec![(1, 0, vec![chat])]
    }

    /// Playback's own act on such a line, `CommandPackage::process_chat`'s.
    fn obey(built: &mut crate::diff::Built, sent: &[Order]) {
        let mut stream = crate::input::Stream::pump_empty();
        for o in sent {
            stream.push(o);
        }
        stream.apply(1, built);
    }

    /// Slots 0 and 1 allied Spaniards on every level and age, each with a
    /// Dock, a unit with the transport bit, and the other's bit in its byte.
    fn two_spaniards(
        loaded: &crate::load::Loaded,
        page: &crate::recgame::RecGame,
    ) -> crate::diff::Built {
        let mut built = crate::checksum::playback::recording_start(loaded, page);
        for who in 0..2u8 {
            let w = usize::from(who);
            let s = &mut built.sim;
            s.set_tribe(who, sim::ids::tribe::SPANISH as i64);
            (s.leaders.allied[w][1 - w], s.ai.lobby.pop_limit) = (true, 200);
            obey(&mut built, &typed(1, &format!("CHEAT library 7 {who}")));
            // Slot 0 holds no Electronics, nor what hangs on it: its map is the
            // nation's bit alone.
            let map = built.sim.tables.tech_tree.roles.explore_map_preq;
            built.sim.tech[w].tech[map.expect("Electronics")] = who == 1;
            obey(&mut built, &typed(1, &format!("CHEAT civic 7 {who}")));
            let s = &mut built.sim;
            let dock = s
                .tables
                .build_types
                .iter()
                .position(|b| b.ident == Ident::Dock);
            let at = s
                .cities
                .cities
                .iter()
                .find(|c| c.owner == who)
                .expect("a city")
                .pos;
            let b = s.setup().init_build(who, dock.expect("a Dock"), at, false);
            s.setup().activate(b, false, false);
            s.check_transport(who);
            s.leaders.spanish_map[w] = true;
            s.ai.ai[w].census.ally_mask |= 1 << (1 - w);
            // Slot 1's units have none: the leader's three bits go all the same.
            for u in s.units.iter_mut().filter(|u| u.owner == who) {
                u.auto_transport = who == 0;
            }
        }
        built
    }

    /// The rules a line is typed for that `s` has entered between two states:
    /// what playback's act on it took from each seat.
    fn taken_by(was: &sim::Sim, is: &sim::Sim) -> Vec<(Rule, usize)> {
        let none = sim::ai::transport::TransportType::None;
        let mut out = Vec::new();
        for w in 0..2usize {
            let mask = |s: &sim::Sim| s.ai.ai[w].census.ally_mask >> (1 - w) & 1 != 0;
            let level = |s: &sim::Sim| s.tech[w].military_level();
            let map = is.tables.tech_tree.roles.explore_map_preq;
            let fell = was.leaders.spanish_map[w] && !is.leaders.spanish_map[w];
            let up = |s: &sim::Sim| s.ai.transport[w].level() != none;
            let had = [
                (Rule::Typed, mask(was) && !mask(is)),
                (Rule::Cap, level(was) > level(is)),
                (Rule::Transport, up(was) && !up(is)),
                // `0x1000` is the nation's bit or Electronics'.
                (Rule::Mapped, fell && !holds(is, &is.tech[w], map)),
            ];
            out.extend(had.iter().filter(|h| h.1).map(|h| (h.0, w)));
        }
        out.sort_unstable();
        out
    }

    /// **A typed line is read as playback reads it** (item 5750, reader c's C4
    /// of the pass of 2026-12-29, morning): on two Spaniards with every level,
    /// the rules the watchers open on a line are the ones the state enters
    /// when playback obeys it (`golden::typed_cheat`, `type_level_cheat`), in
    /// each of its forms, its six words and its bits. A line nobody obeys
    /// opens nothing.
    #[test]
    fn a_typed_line_is_read_as_playback_reads_it() {
        let Some((loaded, page)) = a_page() else {
            return;
        };
        let lines = [
            (1, "CHEAT science 1 0"),
            (1, "CHEAT science 1 1"),
            (1, "CHEAT science 1"),
            (1, "cheat Science 1 who=1"),
            (1, "CHEAT science who=1 1"),
            (1, "CHEAT  science  1  1"),
            (2, "CHEAT science 0 1"),
            (1, "CHEAT military 0 1"),
            (1, "CHEAT civic 2 1"),
            (1, "CHEAT commerce 2"),
            (1, "CHEAT age 2 1"),
            (1, "CHEAT age 2"),
            (1, "CHEAT library 3 1"),
            (1, "CHEAT library 0"),
            (1, "CHEAT science 7 1"),
            (1, "CHEAT civic 7"),
            (1, "CHEAT science -1 1"),
            (-1, "CHEAT science 1 1"),
            (0, "CHEAT science 1 1"),
            (1, "CHEAT science"),
            (1, "CHEAT resource 500"),
            (1, "science 1 1"),
        ];
        let mut parted = Vec::new();
        let mut entered = std::collections::BTreeSet::new();
        for (bits, line) in lines {
            let mut built = two_spaniards(&loaded, &page);
            let (was, sent) = (built.sim.clone(), typed(bits, line));
            let mut gate = Gate::of(Term::Sited);
            gate.see_typed(1, &was, &sent);
            gate.see_floor(1, &was, &sent);
            gate.see_mapped(1, &was, &sent);
            obey(&mut built, &sent);
            let read = behind_line(&was, bits, line);
            for w in 0..2 {
                let is = &built.sim.tech[w];
                let own = read.as_ref().filter(|r| r.0 == w).map(|r| &r.1);
                let held = own.unwrap_or(&was.tech[w]);
                assert_eq!((&held.tech, held.epoch), (&is.tech, is.epoch), "{line}");
                assert_eq!(held.ages, is.ages, "{line}");
            }
            let want: Vec<Rule> = taken_by(&was, &built.sim).iter().map(|t| t.0).collect();
            entered.extend(want.iter().copied());
            let mut got: Vec<Rule> = gate.beside.iter().map(|o| o.1).collect();
            got.sort_unstable();
            println!("LINE {bits} {line}: {want:?}");
            if got != want {
                parted.push(format!("{bits} {line:?}: opens {got:?}, playback {want:?}"));
            }
        }
        let all = [Rule::Typed, Rule::Cap, Rule::Transport, Rule::Mapped];
        assert!(
            all.iter().all(|r| entered.contains(r)),
            "entered: {entered:?}"
        );
        assert!(parted.is_empty(), "{}", parted.join("\n"));
    }

    /// **The map's gate opens on a Spaniard who loses Electronics itself**
    /// (item 5750, reader c's C3; `Leader::fix_tech_flags@006d2480:33`): what is
    /// asked is what is held behind the loss. A line that keeps it is the control.
    #[test]
    fn a_spaniard_who_loses_electronics_opens_the_map_s_gate() {
        let Some((loaded, page)) = a_page() else {
            return;
        };
        let mut parted = Vec::new();
        for (line, keeps) in [("CHEAT library 0 1", false), ("CHEAT military 6 1", true)] {
            let mut built = two_spaniards(&loaded, &page);
            let tree = &built.sim.tables.tech_tree;
            let map = tree.roles.explore_map_preq.expect("Electronics");
            built.sim.tech[1].tech[map] = true;
            let (was, sent) = (built.sim.clone(), typed(1, line));
            let mut gate = Gate::of(Term::Sited);
            gate.see_mapped(1, &was, &sent);
            obey(&mut built, &sent);
            assert_eq!(built.sim.tech[1].tech[map], keeps, "{line}");
            let lost = was.tech[1].tech != built.sim.tech[1].tech;
            assert!(lost, "{line}: something is lost");
            let open = gate.beside.iter().any(|o| o.1 == Rule::Mapped);
            if open == keeps {
                parted.push(format!("{line}: Electronics kept {keeps}, open {open}"));
            }
        }
        assert!(parted.is_empty(), "{}", parted.join("\n"));
    }

    /// **Which closed rows back the readers of a home**: [`homes_taken`] on every
    /// state of every battery's file to our close, printed (item 5750,
    /// `docs/RECGAME.md` §290).
    #[test]
    #[ignore = "a print: every battery's file walked whole"]
    fn the_closed_files_with_a_home_s_number_taken() {
        use crate::diff::held_out::{BATTERIES, tests::paths};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let games = BATTERIES
            .iter()
            .flat_map(|b| (0..b.table.len()).map(move |k| (b, k)));
        let games: Vec<_> = games.collect();
        let seen = crate::diff::held_thirty_seventh::tests::eight_at_a_time(&games, |&(b, k)| {
            let rec = crate::recgame::read(&paths(b, k).0?.to_string_lossy()).expect("a file");
            let last = b.scores[k].as_ref().and_then(|p| p.last);
            let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
            let mut stream = crate::input::Stream::pump(&rec);
            let mut gate = Gate::of(Term::Sited);
            for frame in 0..=last.unwrap_or(b.frames) {
                gate.see_homed(frame, &built.sim);
                stream.apply(frame, &mut built);
                built.sim.command().tick();
            }
            Some(gate.beside)
        });
        let walked = seen.iter().flatten().count();
        let mut rows = 0;
        for ((b, k), open) in games.iter().zip(&seen) {
            let open = open.iter().flatten().collect::<Vec<_>>();
            rows += usize::from(!open.is_empty());
            for (f, _, what) in open {
                println!("TAKEN {} state {f}: {what}", b.file_name(*k));
            }
        }
        println!("TAKEN {rows} rows of {walked} files");
    }

    /// **A taken number is seen at any seat, with no package** (item 5750,
    /// reader c's C5; `Unit::check_fuel@005e9be0`, `UnitData::home_base@00609dc0`):
    /// a unit's air order whose home is dead, and whose number a live object of
    /// the owner's holds. Each of the three air orders, two seats, a building's
    /// number and a unit's; shut while the home stands and while nobody holds
    /// the number. Once a holder, and once more when a site is finished.
    #[test]
    fn a_taken_number_is_seen_from_any_seat() {
        use sim::orders::{AirAttackGroundOrder, AirPatrolOrder, CRUISING_ALT, StrafeOrder};
        let Some((loaded, page)) = a_page() else {
            return;
        };
        let built = crate::checksum::playback::recording_start(&loaded, &page);
        let mut parted = Vec::new();
        for who in [0u8, 1] {
            for (kind, afloat) in [(0, false), (1, false), (2, false), (0, true)] {
                let mut s = built.sim.clone();
                let own = s.cities.cities.iter().find(|c| c.owner == who);
                let at = own.expect("a city").pos;
                let unit = |i| s.tables.unit_types.iter().position(|t| t.type_index == i);
                let [fighter, carrier] = [291, 0x15f].map(|i| unit(i).expect("a type"));
                let build = |i| s.tables.build_types.iter().position(|b| b.ident == i);
                let [base, farm] = [Ident::Airbase, Ident::Farm].map(|i| build(i).expect("a type"));
                let lay = |s: &mut sim::Sim, first: bool| match (afloat, first) {
                    (true, _) => Obj::Unit(s.setup().init_unit(who, carrier, at)),
                    (_, true) => Obj::Building(s.setup().init_build(who, base, at, false)),
                    (_, false) => Obj::Building(s.setup().init_build(who, farm, at, false)),
                };
                let home = lay(&mut s, true);
                let plane = s.setup().init_unit(who, fighter, at);
                let (cruising_alt, sharp_turn, returning) = (CRUISING_ALT, 0, false);
                let body = match kind {
                    0 => Body::AirPatrol(AirPatrolOrder::over(at, Some(home))),
                    1 => Body::Strafe(StrafeOrder {
                        target: None,
                        mandatory: false,
                        home: Some(home),
                        cruising_alt,
                        sharp_turn,
                        returning,
                        at: None,
                        cleared_uid: None,
                    }),
                    _ => Body::AirAttackGround(AirAttackGroundOrder {
                        at,
                        home: Some(home),
                        cruising_alt,
                        sharp_turn,
                        returning,
                    }),
                };
                s.units[plane].orders.clear();
                let order = sim::orders::Order { flags: 0, body };
                s.units[plane].orders.push_back(order);
                assert!(s.units[plane].on_map && s.is_plane(plane));
                let mut gate = Gate::of(Term::Sited);
                gate.see_rehomed(1, &s, &[]);
                let o = match home {
                    Obj::Building(b) => {
                        s.buildings[b].alive = false;
                        s.buildings[b].index
                    }
                    Obj::Unit(u) => {
                        (s.units[u].closed_with_hits, s.units[u].health) = (true, 0);
                        s.units[u].index
                    }
                };
                gate.see_rehomed(2, &s, &[]);
                match lay(&mut s, false) {
                    Obj::Building(b) => s.buildings[b].index = o,
                    Obj::Unit(u) => s.units[u].index = o,
                }
                gate.see_rehomed(3, &s, &[]);
                gate.see_rehomed(4, &s, &[]);
                if let Some(b) = s.building_by_o(who, o) {
                    s.buildings[b].active = true;
                }
                gate.see_rehomed(5, &s, &[]);
                let want: &[i32] = if afloat { &[3] } else { &[3, 5] };
                let at: Vec<i32> = gate.beside.iter().map(|b| b.0).collect();
                if at != want {
                    parted.push(format!(
                        "seat {who}, order {kind}, afloat {afloat}: opens on {at:?}"
                    ));
                }
            }
        }
        assert!(parted.is_empty(), "{}", parted.join("\n"));
    }
}
