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
/// The Disband's calls left that [`Term::Rehomed`]'s planes go up from.
const UP_FROM: i32 = 30;
/// The frames between two sites laid for the razed Airbase's number.
const LAY_EVERY: i32 = 6;
/// The first round of [`Term::Landed`] and [`Term::Out`].
const ASHORE_ROUND: i32 = 4;
/// `buildings` 5 of `leader_options`, HOLD FIRE: under 1 a gun attacks as under 0
/// (`gates/pass-1244-runner-1.md` §1).
const HOLD_FIRE: i32 = 5;
/// The mask of every file's own frame-0 `leader_options`, its `BitMask` struct
/// raw: bits 1 and 3.
pub(super) const OPTIONS_MASK: [u8; 16] = [32, 0, 0, 0, 4, 0, 0, 0, 2, 0, 0, 0, 10, 0, 0, 0];
/// The three helicopters.
const HELICOPTERS: std::ops::RangeInclusive<i32> = 0x136..=0x138;
/// The tiles off the enemy's city [`Term::Stanced`]'s Helicopter stands at, and how
/// near is there.
const HOVER_TILES: i32 = 5;
const THERE_TILES: i32 = 3;
/// The walk ahead of [`Term::Followed`]'s order, in `move_to`s, and how far each
/// is from the capital in tiles.
const CHAIN_WALKS: usize = 8;
const CHAIN_TILES: i32 = 5;
/// The Despot and Spitamenes, `THEDESPOT` and `SPITAMENES`
/// (`Cities::capture_city@00733380`).
const PLUNDERERS: [i32; 2] = [0x160, 0x16d];
/// `DESPOTISM`.
const DESPOTISM: i32 = 0x26f;
/// The Despot's radius in tiles, a footprint added (`HeroesData::find_hero`).
const DESPOT_TILES: i32 = 12;
/// Where he stands: inside the radius, off the city's own guns.
const STAND_TILES: i32 = 16;
/// What a tile's own height may lack of the ground at a point of it, and how
/// high [`Term::Grounded`] waits for its plane to be.
const TILE_SLACK: i32 = 100;
const HIGH: i32 = 500;
/// The soldiers of one more train a round, and the frames between the army's
/// marches; `orders` 2, `ATTACK_TO`.
const LEVY_MORE: i32 = 5;
const MARCH_EVERY: i32 = 90;
const ATTACK_TO: i8 = 2;
/// What a finished member handed over adds to the plunder's base.
const MEMBER_BASE: i32 = 25;
/// `Cities::capture_city`'s frames between two plunders of a city.
const PLUNDER_AGAIN: i64 = 0x1195;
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

/// What a line typed to leaders `bits` takes that ours kept, on `s`: each
/// `(rule, words)`. A Military level lost leaves the population cap where it
/// stands (`Leader::set_epoch`: no store on the loss's chain); Written Word lost
/// ends in `Leader::check_transport@006bc5f0`, which takes the three transport
/// bits and every live unit's own. Asked of the seat's levels behind the line,
/// whichever word takes them.
fn floor(s: &sim::Sim, bits: i32, line: &str) -> Vec<(Rule, String)> {
    let Some((who, behind)) = behind_line(s, bits, line) else {
        return Vec::new();
    };
    let (had, m) = (&s.tech[who], &s.roster.muster[who]);
    let (held, to) = (had.military_level(), behind.military_level());
    let limit = s.ai.lobby.pop_limit;
    let less = sim::economy::cost::pop_cap(&s.tables.tuning, to, limit, &m.bonuses);
    let mut out = Vec::new();
    if held > to && less < m.cap {
        let line = format!("{who}: Military {held} to {to}, cap {} for {less}", m.cap);
        out.push((Rule::Cap, line));
    }
    let up = s.ai.transport[who].level() != sim::ai::transport::TransportType::None;
    let word = s.tables.tech_tree.roles.transport_preq;
    if up && holds(s, had, word) && !holds(s, &behind, word) {
        let own = |u: &&sim::Unit| usize::from(u.owner) == who && u.alive() && u.auto_transport;
        let n = s.units.iter().filter(own).count();
        let line = format!("{who}: {n} units with the transport bit");
        out.push((Rule::Transport, line));
    }
    out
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

/// Slot 0's planes in building `b` that a `launch_patrol` sends up.
fn can_fly(s: &sim::Sim, b: usize) -> usize {
    let own = s.units.iter().enumerate();
    own.filter(|(k, u)| {
        let inside = u.owner == 0 && u.alive() && u.inside == Some(b);
        inside && u.mana_burn == 0 && s.is_plane(*k) && !s.is_missile(*k)
    })
    .count()
}

/// Slot 0's planes out on the map, each with its current air order's home and
/// its `mana_burn`: `UnitData::home_base@00609dc0`'s pair, ours as a slot.
fn planes_out(s: &sim::Sim) -> Vec<(i16, usize, i16)> {
    let own = s.units.iter().enumerate();
    own.filter(|(k, u)| {
        u.owner == 0 && u.alive() && u.on_map && s.is_plane(*k) && !s.is_missile(*k)
    })
    .filter_map(|(k, u)| {
        let home = match &s.current_order(k)?.body {
            Body::Strafe(f) => f.home,
            Body::AirPatrol(p) => p.home,
            _ => None,
        };
        Some((u.index, home?.building()?, u.mana_burn))
    })
    .collect()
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

/// Slot 0's hulls on the water with a rider.
fn hulls(s: &sim::Sim) -> Vec<i16> {
    let own = s.units.iter().enumerate();
    let hull = |(k, u): &(usize, &sim::Unit)| {
        let sea = u.owner == 0 && u.alive() && u.on_map && s.world.is_ocean(u.pos.cell());
        sea && !s.cargo_chain(*k).is_empty()
    };
    own.filter(hull).map(|(_, u)| u.index).collect()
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

fn dist(a: sim::Pos, b: sim::Pos) -> i32 {
    sim::world::vector_dist((a.x - b.x).abs(), (a.y - b.y).abs())
}

/// Slot 0's live units on the map of `types`, by number.
fn mine_on_map(s: &sim::Sim, types: impl Fn(i32) -> bool) -> Vec<usize> {
    let is = |u: &sim::Unit| {
        let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
        u.owner == 0 && u.alive() && u.on_map && ty.is_some_and(&types)
    };
    let mut v: Vec<usize> = (0..s.units.len()).filter(|&k| is(&s.units[k])).collect();
    v.sort_unstable_by_key(|&k| s.units[k].index);
    v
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

/// The order of `u`'s that names a unit by number, `follow` or `guard`: its target
/// and whether it is a guard.
fn escort(u: &sim::Unit) -> Option<(usize, bool)> {
    u.orders.iter().find_map(|o| match &o.body {
        Body::Follow(f) => Some((f.target, false)),
        Body::Guard(g) => Some((g.target, true)),
        _ => None,
    })
}

/// **Who a copied `follow` or `guard` of `u`'s would be given**
/// (`Group::finish_insert@0070e620`): its target is dead, its number a live
/// unit's on the map, for a follow no plane and for a guard one of an ally's or
/// its own.
fn number_taken(s: &sim::Sim, u: usize) -> Option<(usize, usize, bool)> {
    let (t, guard) = escort(&s.units[u])?;
    let was = &s.units[t];
    if was.alive() {
        return None;
    }
    let now = s.unit_by_o(was.owner, was.index)?;
    let owner = s.units[u].owner;
    let plane = s.is_plane(now) && !helicopter(s, now);
    let taken = match guard {
        true => was.owner == owner || s.is_ally(owner, was.owner),
        false => !plane,
    };
    (s.units[now].on_map && taken).then_some((t, now, guard))
}

fn helicopter(s: &sim::Sim, u: usize) -> bool {
    let ty = s.units[u].ty.map(|t| s.tables.unit_types[t].type_index);
    ty.is_some_and(|t| HELICOPTERS.contains(&t))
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

/// The ground under a unit, and its first figure's height, where it is a plane
/// out on the map: no helicopter and no missile, whose arms are others.
fn aloft(s: &sim::Sim, u: usize) -> Option<(i32, i32)> {
    let un = &s.units[u];
    let out = un.alive() && un.on_map && un.inside.is_none() && un.inside_unit.is_none();
    let plane = s.is_plane(u) && !helicopter(s, u) && !s.is_missile(u);
    let ground = s.world.tile_z(un.pos.tile());
    (out && plane && un.airframe.z > ground + TILE_SLACK).then_some((ground, un.airframe.z))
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

/// What a line typed to leaders `bits` takes that ours kept of a Spanish
/// leader's map (`Leader::fix_tech_flags@006d2480`): any technology lost, with
/// Electronics not held **behind** it, and `leader_flags & 0x1000` falls. What
/// the seat held before is not asked.
fn map_bit(s: &sim::Sim, bits: i32, line: &str) -> Option<String> {
    let (who, behind) = behind_line(s, bits, line)?;
    let (tree, setup, had) = (&s.tables.tech_tree, &s.tables.setup, &s.tech[who]);
    let spanish = tree.has_tribe_bonus(setup, had, sim::ids::tribe::SPANISH);
    let lost = techs_lost(s, had, &behind);
    let kept = holds(s, &behind, tree.roles.explore_map_preq);
    let live = !s.leaders.defeated[who];
    let cities = s.cities.cities.iter();
    let cities = cities.filter(|c| c.alive && usize::from(c.owner) == who);
    (spanish && live && lost != 0 && !kept).then(|| {
        let n = cities.count();
        format!(
            "{who}, Spanish: {:?} to {:?}, {lost} technologies lost, {n} cities",
            had.epoch, behind.epoch
        )
    })
}

/// Whether `p` holds the technology a role names.
fn holds(s: &sim::Sim, p: &sim::tech::PlayerTech, t: Option<sim::tech::TypeId>) -> bool {
    t.is_some_and(|t| s.tables.tech_tree.has_tech(&s.tables.setup, p, t))
}

/// The technologies `had` holds and `behind` does not: what
/// `Leader::lose_tech@006d2850` hands `fix_tech_flags`, a unit's or a
/// building's type apart.
fn techs_lost(s: &sim::Sim, had: &sim::tech::PlayerTech, behind: &sim::tech::PlayerTech) -> usize {
    let tree = &s.tables.tech_tree;
    let all = (0..had.tech.len()).filter(|&t| tree.kind(t).is_tech());
    all.filter(|&t| holds(s, had, Some(t)) && !holds(s, behind, Some(t)))
        .count()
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

/// Whether `who` holds Mathematics, by it an ally's sight, and a live ally
/// whose bit stands in its stored byte: what a line that takes Mathematics,
/// [`TYPED`] or another, takes away.
fn sees_by_ally(s: &sim::Sim, who: usize) -> Option<Vec<u8>> {
    let id = s.tables.tech_tree.roles.ally_los_preq?;
    let tree = &s.tables.tech_tree;
    let held = tree.has_tech(&s.tables.setup, &s.tech[who], id);
    let byte = s.ai.ai.get(who)?.census.ally_mask;
    let ally = |p: &u8| {
        let live = !s.leaders.defeated[usize::from(*p)];
        usize::from(*p) != who && s.is_ally(who as u8, *p) && live && byte >> p & 1 != 0
    };
    let allies: Vec<u8> = (0..8u8).filter(ally).collect();
    (held && !allies.is_empty()).then_some(allies)
}

/// The seat a line typed to leaders `bits` names, and what it holds behind it:
/// playback's own reading ([`levels_behind`](crate::golden::levels_behind)), so
/// its six words, its forms and its bits, and `None` for a line nobody obeys.
fn behind_line(s: &sim::Sim, bits: i32, line: &str) -> Option<(usize, sim::tech::PlayerTech)> {
    crate::golden::levels_behind(bits, line, s)
}

/// The typed lines of a frame's packages, each with its bits.
fn lines_of(sent: &[Order]) -> impl Iterator<Item = (i32, &str)> {
    let all = sent.iter().flat_map(|o| &o.2);
    all.filter_map(|c| match c {
        Command::Chat { bits, text, .. } => Some((*bits, text.as_str())),
        _ => None,
    })
}

/// Each object aloft whose air order's home is dead, with the live object of its
/// owner's that holds the home's number now: `(owner, number, unit, holder)`. An
/// `AirOrder` keeps `oxx` and `whose` and no uid, so every reader of a home
/// (`Unit::check_fuel@005e9be0`, `UnitData::home_base@00609dc0`) asks the holder,
/// finished or not, and no package is needed.
fn homes_taken(s: &sim::Sim) -> Vec<(u8, i16, usize, Obj)> {
    let mut out = Vec::new();
    for (k, u) in s.units.iter().enumerate() {
        if !u.alive() || !u.on_map {
            continue;
        }
        let home = match s.current_order(k).map(|o| &o.body) {
            Some(Body::Strafe(f)) => f.home,
            Some(Body::AirPatrol(p)) => p.home,
            Some(Body::AirAttackGround(g)) => g.home,
            _ => None,
        };
        let (owner, o) = match home {
            Some(Obj::Building(b)) if !s.buildings[b].alive => {
                (s.buildings[b].owner, s.buildings[b].index)
            }
            Some(Obj::Unit(c)) if !s.units[c].alive() => (s.units[c].owner, s.units[c].index),
            _ => continue,
        };
        let holder = s.building_by_o(owner, o).map(Obj::Building);
        if let Some(holder) = holder.or_else(|| s.unit_by_o(owner, o).map(Obj::Unit)) {
            out.push((owner, o, k, holder));
        }
    }
    out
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

/// **A rule of the original's with a watcher**: every term's, whatever file is
/// walked. A row whose file enters another term's rule parts on that one, and
/// row 2066 did, unwatched, on 10,265 (item 5709, `docs/RECGAME.md` §284.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Rule {
    /// [`Term::Lodged`]'s.
    Lodged,
    /// [`Term::Leads`]': the passing computer is at war with slot 0.
    Leads,
    /// [`Term::AtPeace`]'s: it is not.
    AtPeace,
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
    /// A plane's home is a number, whoever holds it now: [`Term::Rehomed`]'s
    /// `recall` at a taken one.
    Rehomed,
    /// The same rule with no package, at any seat: a home's number is taken
    /// with a plane of the dead holder's aloft.
    Homed,
    /// A `move_to`'s `disembark` byte.
    Landed,
    /// A `come_out` at a unit ashore.
    Out,
    /// The Spanish map bit.
    Mapped,
    /// A combat unit whose trainer is of another stance kind, under the option.
    Stanced,
    /// A `follow` or a `guard` copied at an insert, its number another's.
    Followed,
    /// The Despot's plunder of a Russian's city.
    Plundered,
    /// A `come_out` at a plane in flight.
    Grounded,
}

impl Term {
    /// The rule the term's orders are sent for.
    const fn rule(self) -> Rule {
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
    /// The orphaned Refineries already opened on, `(owner, number)`.
    orphans: Vec<(u8, i16)>,
    /// The taken homes already opened on, `(unit, holder, finished)`.
    homed: Vec<(usize, Obj, bool)>,
    /// The state before's escorts of the dead.
    orphaned: Vec<(i16, i16, bool)>,
    /// The idle units already opened on.
    idle: Vec<usize>,
    /// The state before's cities of a Russian's.
    russian: Vec<Town>,
    /// The state before's Despots on the map, `(owner, place)`.
    despots: Vec<(u8, sim::Pos)>,
}

/// A Russian's city, as `Cities::capture_city@00733380`'s plunder asks it.
#[derive(Debug, Clone, Copy)]
struct Town {
    place: usize,
    owner: u8,
    pos: sim::Pos,
    /// Whether it pays: no capital, assimilated, not plundered of late, a base.
    pays: bool,
    base: i32,
    /// `(x_size + y_size) * 0x60`.
    foot: i32,
}

/// The cities of the Russians' on `s`.
fn russian_towns(s: &sim::Sim) -> Vec<Town> {
    let (tree, setup) = (&s.tables.tech_tree, &s.tables.setup);
    let russian = |p: u8| {
        let t = s.tech.get(usize::from(p));
        t.is_some_and(|t| tree.has_tribe_bonus(setup, t, sim::ids::tribe::RUSSIANS))
    };
    let member = |&b: &usize| {
        let ty = s.buildings[b].ty.map(|t| &s.tables.build_types[t]);
        s.buildings[b].alive
            && s.buildings[b].active
            && ty.is_some_and(|t| !t.has(sim::cities::build::flags::NO_CITY))
    };
    let towns = s.cities.cities.iter().enumerate();
    let towns = towns.filter(|(_, c)| c.alive && russian(c.owner));
    let towns = towns.map(|(place, c)| {
        let of_late = c.capture_stamp != 0 && s.frame - c.capture_stamp < PLUNDER_AGAIN;
        let level = s.city_level_of(place) - 1;
        let members = c.members.iter().filter(|b| member(b)).count() as i32;
        let ty = s.buildings[c.building].ty.map(|t| &s.tables.build_types[t]);
        Town {
            place,
            owner: c.owner,
            pos: c.pos,
            pays: !c.capital && !c.unassimilated && !of_late,
            base: s.tables.tuning.city_plunder_per_level * level + MEMBER_BASE * members,
            foot: ty.map_or(0, |t| (t.x_size + t.y_size) * 0x60),
        }
    });
    towns.collect()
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
            orphans: Vec::new(),
            homed: Vec::new(),
            orphaned: Vec::new(),
            idle: Vec::new(),
            russian: Vec::new(),
            despots: Vec::new(),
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
        self.see_refinery(frame, s);
        self.see_rehomed(frame, s, sent);
        self.see_landed(frame, s, sent);
        self.see_out(frame, s, sent);
        self.see_mapped(frame, s, sent);
        self.see_stanced(frame, s);
        self.see_followed(frame, s, sent);
        self.see_plundered(frame, s);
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
    /// `& 4`, no mutual ally, and at most two scoring above the computer. The
    /// rule is the state's, at war or not, and never the file's.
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
                let rule = if war { Rule::Leads } else { Rule::AtPeace };
                match above < 3 {
                    true => self.opens(frame, rule, line),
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

    /// **Open where a line that takes Mathematics lands and its seat sees by an
    /// ally** (`Leader::fix_tech_flags@006d2480`), whichever level it names.
    fn see_typed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        let mut landed = false;
        for (bits, line) in lines_of(sent) {
            let Some((who, behind)) = behind_line(s, bits, line) else {
                continue;
            };
            let has = |p| holds(s, p, s.tables.tech_tree.roles.ally_los_preq);
            let (by, taken) = (sees_by_ally(s, who), has(&s.tech[who]) && !has(&behind));
            let what = format!("{who} sees by {by:?}, Mathematics taken {taken}");
            landed = true;
            match taken && by.is_some() {
                true => self.opens(frame, Rule::Typed, what),
                false => self.seen.push((frame, what)),
            }
        }
        if frame % 1200 == 2 && !landed {
            let line = format!("sees by {:?}", sees_by_ally(s, 0));
            self.seen.push((frame, line));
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
        for (bits, line) in lines_of(sent) {
            for (rule, line) in floor(s, bits, line) {
                self.opens(frame, rule, line);
            }
        }
        if frame % 1800 == 2 {
            let docks = mine_of(s, Ident::Dock).filter(|(_, b)| b.active).count();
            let line = format!(
                "{docks} Docks; {:?}; {:?}",
                floor(s, 1, "CHEAT military 0 0"),
                floor(s, 1, "CHEAT science 0 0")
            );
            self.seen.push((frame, line));
        }
    }

    /// **Open where a finished Refinery stands in no city and its owner has an
    /// oil income** (`Leader::calc_gather@006ceee0:270` scales it by
    /// `num_buildings`, which `City::close@00737550:165` takes the Refinery out
    /// of): one another city takes in is in that one, whoever closed the first,
    /// a Disband or `Cities::capture_city@00733380`. Once a Refinery.
    fn see_refinery(&mut self, frame: i32, s: &sim::Sim) {
        let refinery = |b: &&sim::cities::building::Building| {
            let is =
                b.ty.is_some_and(|t| s.tables.build_types[t].ident == Ident::Refinery);
            b.alive && b.active && is && b.city.is_none()
        };
        let oil = sim::economy::Resource::Oil as usize;
        let mut lines = Vec::new();
        for b in s.buildings.iter().filter(refinery) {
            let id = (b.owner, b.index);
            let ledger = s.economy.ledgers.get(usize::from(b.owner));
            let income = ledger.map_or(0, |l| l.income[oil]);
            if income != 0 && !self.orphans.contains(&id) {
                self.orphans.push(id);
                lines.push(format!("Refinery {id:?} in no city, oil income {income}"));
            }
        }
        for line in lines {
            self.opens(frame, Rule::Refinery, line);
        }
    }

    /// **Open where a home's number is taken with a unit of the dead holder's
    /// aloft** ([`homes_taken`]), any seat's and no package asked. Once a unit
    /// and a holder, and again where the holder is finished under it.
    fn see_homed(&mut self, frame: i32, s: &sim::Sim) {
        for (owner, o, u, holder) in homes_taken(s) {
            // A site is no home and a finished hangar is: two states.
            let finished = match holder {
                Obj::Building(b) => s.buildings[b].active,
                Obj::Unit(_) => true,
            };
            if self.homed.contains(&(u, holder, finished)) {
                continue;
            }
            self.homed.push((u, holder, finished));
            let ty = s.units[u].ty.map(|t| s.tables.unit_types[t].type_index);
            let by = match holder {
                Obj::Building(b) => {
                    let ident = s.buildings[b].ty.map(|t| s.tables.build_types[t].ident);
                    format!("a building, {ident:?}, finished {finished}")
                }
                Obj::Unit(c) => {
                    let ty = s.units[c].ty.map(|t| s.tables.unit_types[t].type_index);
                    format!("a unit, type {ty:?}")
                }
            };
            let line = format!(
                "{owner}/{} (type {ty:?}): home {o} is {by}",
                s.units[u].index
            );
            self.opens(frame, Rule::Homed, line);
        }
    }

    /// **Open where a `recall` names a live building of slot 0's whose number is
    /// the home of a plane out on the map, and the plane's own home is dead**
    /// (`Group::action_recall@006fa7e0`, `GroupData::member@0070f8f0`): the
    /// number answers, a site's as an Airbase's. Prints a Disband of an Airbase.
    fn see_rehomed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        self.see_homed(frame, s);
        for (.., cmds) in sent {
            let [Command::Group { objects, .. }, order] = cmds.as_slice() else {
                continue;
            };
            let named = objects.iter().filter_map(|&o| s.building_by_o(0, o));
            let named: Vec<usize> = named.filter(|&b| s.buildings[b].alive).collect();
            let ident = |b: usize| s.buildings[b].ty.map(|t| s.tables.build_types[t].ident);
            match order {
                Command::Recall => {
                    let by_number = |p: &(i16, usize, i16)| {
                        let home = &s.buildings[p.1];
                        let holds = |&b: &usize| b != p.1 && s.buildings[b].index == home.index;
                        !home.alive && home.owner == 0 && named.iter().any(holds)
                    };
                    let out = planes_out(s);
                    let homed: Vec<_> = out.iter().filter(|p| by_number(p)).collect();
                    if homed.is_empty() {
                        continue;
                    }
                    let held = named.iter().map(|&b| (ident(b), s.buildings[b].active));
                    let bases = mine_of(s, Ident::Airbase).filter(|(_, b)| b.active).count();
                    let line = format!(
                        "recall at {objects:?} {:?}: planes (number, home, burn) {homed:?} of {}, {bases} Airbases",
                        held.collect::<Vec<_>>(),
                        out.len()
                    );
                    self.opens(frame, Rule::Rehomed, line);
                }
                Command::Disband { .. }
                    if named.iter().any(|&b| ident(b) == Some(Ident::Airbase)) =>
                {
                    let inside = named.iter().map(|&b| s.buildings[b].garrison.len());
                    let inside: Vec<_> = inside.collect();
                    let line = format!("Airbase {objects:?} pressed, {inside:?} inside");
                    self.seen.push((frame, line));
                }
                _ => {}
            }
        }
        // The planes a close catches inside die with it: a second face.
        for (b, base) in mine_of(s, Ident::Airbase) {
            if s.disband_calls_left(b) == Some(1) {
                let (n, out) = (base.garrison.len(), planes_out(s).len());
                let line = format!("Airbase {} closes: {n} inside, {out} out", base.index);
                self.seen.push((frame, line));
            }
        }
    }

    /// **Open where a `move_to` with its `disembark` byte orders a unit of slot
    /// 0's on the map** (`Group::action_move_near@00704990`): the order's flag 0x20.
    /// Says which are hulls, loaded and at sea.
    fn see_landed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for (.., cmds) in sent {
            let flagged = |c: &Command| match c {
                Command::MoveTo { disembark, .. } => *disembark != 0,
                _ => false,
            };
            if !cmds.last().is_some_and(flagged) {
                continue;
            }
            let on = named(s, cmds).into_iter().filter(|&k| s.units[k].on_map);
            let on: Vec<i16> = on.map(|k| s.units[k].index).collect();
            let hulls = hulls(s);
            let sea: Vec<_> = on.iter().filter(|o| hulls.contains(o)).collect();
            let line = format!("disembark: {on:?}, hulls {sea:?}");
            match on.is_empty() {
                true => self.seen.push((frame, line)),
                false => self.opens(frame, Rule::Landed, line),
            }
        }
        if frame % 1200 == 0 && !hulls(s).is_empty() {
            self.seen.push((frame, format!("hulls {:?}", hulls(s))));
        }
    }

    /// **Open where a `come_out` lands on a unit of its `uid` already out**
    /// (`CommandPackage::process_come_out@009465d0`).
    fn see_out(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for c in sent.iter().flat_map(|o| &o.2) {
            let &Command::ComeOut { who, o, uid } = c else {
                continue;
            };
            let is = |u: &sim::Unit| {
                let live = u.alive() && u.uid as i16 == uid;
                live && i32::from(u.owner) == who && i32::from(u.index) == o
            };
            let Some(u) = s.units.iter().position(is) else {
                continue;
            };
            let un = &s.units[u];
            let ty = un.ty.map(|t| s.tables.unit_types[t].type_index);
            let line = format!(
                "come_out at {who}/{o}, type {ty:?}, {} orders, busy {}",
                un.orders.len(),
                s.is_busy(u)
            );
            // A plane's is another rule, and only with its figure up
            // (`Unit::come_out`, `618709`).
            if s.is_plane(u) && !helicopter(s, u) {
                match aloft(s, u) {
                    Some((ground, z)) => {
                        let line = format!("{line}, at {z} over {ground}");
                        self.opens(frame, Rule::Grounded, line);
                    }
                    None => self.seen.push((frame, line)),
                }
                continue;
            }
            match un.on_map && un.inside.is_none() && un.inside_unit.is_none() {
                true => self.opens(frame, Rule::Out, line),
                false => self.seen.push((frame, line)),
            }
        }
    }

    /// **Open where a line lands that takes a Spanish leader's map bit**
    /// ([`map_bit`]).
    fn see_mapped(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        for (bits, line) in lines_of(sent) {
            if let Some(what) = map_bit(s, bits, line) {
                self.opens(frame, Rule::Mapped, format!("{line}: {what}"));
            }
        }
        if frame % 1800 == 2 {
            let line = format!(
                "epochs of 1 {:?}, power {:?}",
                s.tech[1].epoch, s.tech[1].power
            );
            self.seen.push((frame, line));
        }
    }

    /// **Open where a person's unit stands idle under the option's HOLD FIRE with
    /// an enemy its search would take under 0**: a combat type whose trainer is
    /// of another stance kind, so that `Build::train@0062f9b0` left the byte
    /// `Unit::init` gave it. It asks the byte the file's `leader_options` meets,
    /// never the copy ours fights by; the search is ours', on a copy of the
    /// state with that one unit at 0. Once a stand.
    fn see_stanced(&mut self, frame: i32, s: &sim::Sim) {
        use sim::units::stance::{StanceType, build_stance_type};
        let trained_by_another = |t: usize| {
            let tree = &s.tables.tech_tree;
            let unit = s.tables.unit_types[t].tree;
            let mut all = s.tables.build_types.iter().enumerate();
            let of = |b: usize| build_stance_type(&s.tables.build_types, b);
            !all.any(|(b, r)| {
                let here = r.tree.zip(unit);
                here.is_some_and(|(b, u)| tree.queue_here(b, u)) && of(b) == StanceType::Combat
            })
        };
        let stands = |k: &usize| {
            let u = &s.units[*k];
            u.alive()
                && u.on_map
                && i32::from(u.stance) == HOLD_FIRE
                && u.orders.is_empty()
                && s.cities.nation[usize::from(u.owner)].human
                && u.ty.is_some_and(|t| {
                    s.type_stance_type(t) == StanceType::Combat && trained_by_another(t)
                })
        };
        let now: Vec<usize> = (0..s.units.len()).filter(stands).collect();
        self.idle.retain(|k| now.contains(k));
        for k in now {
            if self.idle.contains(&k) {
                continue;
            }
            let mut asked = s.clone();
            asked.units[k].combat.stance = sim::combat::Stance::Aggressive;
            let Some(foe) = asked.find_melee_target(k, -1) else {
                continue;
            };
            self.idle.push(k);
            let at = match foe {
                Obj::Unit(v) => (s.units[v].owner, s.units[v].index, s.units[v].pos),
                Obj::Building(b) => {
                    let b = &s.buildings[b];
                    (b.owner, b.index, b.pos)
                }
            };
            let u = &s.units[k];
            let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
            let line = format!(
                "{}/{} type {ty:?} idle under {}, {}/{} {} off",
                u.owner,
                u.index,
                u.stance,
                at.0,
                at.1,
                dist(u.pos, at.2)
            );
            self.opens(frame, Rule::Stanced, line);
        }
        if frame % ROUND_EVERY == 0 {
            let up = mine_on_map(s, |t| HELICOPTERS.contains(&t));
            let up = up.iter().map(|&k| {
                let u = &s.units[k];
                (u.index, u.pos, u.stance, u.orders.len())
            });
            let up: Vec<_> = up.collect();
            if !up.is_empty() {
                self.seen.push((frame, format!("helicopters {up:?}")));
            }
        }
    }

    /// **Open where an order at the head of the queue lands on a unit whose
    /// `follow` or `guard` names a number another unit holds now**
    /// ([`number_taken`]). Prints both `uid`s, and how many the package names.
    fn see_followed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
        // The chain's steps, where a target dies and where its number is taken.
        let own = (0..s.units.len()).filter(|&k| s.units[k].owner == 0 && s.units[k].alive());
        let dead = own.filter_map(|k| {
            let t = escort(&s.units[k])?.0;
            let n = s.units[t].index;
            (!s.units[t].alive()).then(|| (s.units[k].index, n, number_taken(s, k).is_some()))
        });
        let dead: Vec<_> = dead.collect();
        if dead != self.orphaned {
            let line = format!("escorts of the dead (unit, number, taken) {dead:?}");
            self.seen.push((frame, line));
            self.orphaned = dead;
        }
        for (.., cmds) in sent {
            let head = cmds.last().and_then(super::held_orders::queue_of) == Some(0);
            if !head {
                continue;
            }
            let group = named(s, cmds);
            for &k in &group {
                let u = &s.units[k];
                let Some((was, now, guard)) = number_taken(s, k) else {
                    if escort(u).is_some_and(|e| !s.units[e.0].alive()) {
                        let line = format!("{} escorts the dead, its number free", u.index);
                        self.seen.push((frame, line));
                    }
                    continue;
                };
                let line = format!(
                    "{} of {}, guard {guard}: {} was uid {}, is uid {}, {} orders",
                    u.index,
                    group.len(),
                    s.units[was].index,
                    s.units[was].uid,
                    s.units[now].uid,
                    u.orders.len()
                );
                self.opens(frame, Rule::Followed, line);
            }
        }
    }

    /// **Open where a Russian's city that pays passes to a leader with a Despot
    /// by it** (`Cities::capture_city@00733380`), read off the state before.
    /// Prints the distance at every capture of a Russian's.
    fn see_plundered(&mut self, frame: i32, s: &sim::Sim) {
        let was = std::mem::take(&mut self.russian);
        for t in was {
            let same = &s.cities.cities[t.place];
            if same.alive && same.owner == t.owner {
                continue;
            }
            let held = |c: &&sim::cities::city::City| c.alive && c.pos == t.pos;
            let Some(to) = s.cities.cities.iter().find(held).map(|c| c.owner) else {
                self.seen.push((frame, format!("{t:?} closed")));
                continue;
            };
            let off = self.despots.iter().filter(|d| d.0 == to);
            let off = off.map(|d| dist(d.1, t.pos)).min();
            let near = DESPOT_TILES * sim::ids::scale::UNITS_PER_TILE + t.foot;
            let t = &t;
            let line = format!("{t:?} to {to}, its Despot {off:?} off, {near} near");
            match t.pays && t.base != 0 && off.is_some_and(|d| d <= near) {
                true => self.opens(frame - 1, Rule::Plundered, line),
                false => self.seen.push((frame - 1, line)),
            }
        }
        self.russian = russian_towns(s);
        if frame % 1200 == 0 && !self.russian.is_empty() {
            let army = super::held_fought::soldiers(s);
            let near = |t: &Town| army.iter().map(|a| dist(a.1, t.pos)).min();
            let hits = |t: &Town| {
                let b = &s.buildings[s.cities.cities[t.place].building];
                (b.health, b.hits)
            };
            let towns = self.russian.iter();
            let towns = towns.map(|t| (t.owner, t.pos, t.pays, t.base, near(t), hits(t)));
            let towns: Vec<_> = towns.collect();
            let line = format!("Russian towns {towns:?}, soldiers {}", army.len());
            self.seen.push((frame, line));
        }
        let him = |u: &&sim::Unit| {
            let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
            u.alive() && u.on_map && ty.is_some_and(|t| PLUNDERERS.contains(&t))
        };
        let him = s.units.iter().filter(him);
        let now: Vec<(u8, sim::Pos)> = him.map(|u| (u.owner, u.pos)).collect();
        if now.len() != self.despots.len() || frame % 1200 == 0 && !now.is_empty() {
            self.seen.push((frame, format!("Despots {now:?}")));
        }
        self.despots = now;
    }

    /// **Two rules of a Disband's, whoever's.** A Library's with another of
    /// the seat's standing, on the state behind its clock's last call
    /// ([`another_library`]); and a building in a city taken and not yet assimilated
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
