//! **The gates' rider**: every rule of the original's with a watcher, shown each
//! frame's state ahead of its packages, and the packages (`docs/RECGAME.md` §284;
//! moved from `diff::held_gates` by item 5767, whose terms and orders stay there).

use super::arms::unit_of;
use super::{At, Rider, Sent};
use crate::commands::Command;
use crate::recgame::Order;
use sim::cities::build::Ident;
use sim::combat::Obj;
use sim::orders::Body;

/// The frames of a round of the held-out human's orders (DECISIONS 154 §7).
pub(crate) const ROUND_EVERY: i32 = 600;

/// Slot 0's hulls on the water with a rider.
pub(crate) fn hulls(s: &sim::Sim) -> Vec<i16> {
    let own = s.units.iter().enumerate();
    let hull = |(k, u): &(usize, &sim::Unit)| {
        let sea = u.owner == 0 && u.alive() && u.on_map && s.world.is_ocean(u.pos.cell());
        sea && !s.cargo_chain(*k).is_empty()
    };
    own.filter(hull).map(|(_, u)| u.index).collect()
}

/// **The most soldiers one order groups**: the lowest-numbered. The wire's
/// `group` counts in a byte, and a package holds `0x200` bytes
/// (`recgame::minted_packages`): fifty objects and the move are 126.
pub(crate) const FOUGHT_GROUP_MAX: usize = 50;

/// **Whether a unit type is a soldier**: a land type with a base attack,
/// no worker, and none of attrition's exempt, supply or trader kinds (a
/// Scout, a Caravan, a Merchant, a General or a Spy is none).
pub(crate) fn is_soldier(t: &sim::UnitType) -> bool {
    use sim::territory::attrition::Domain;
    t.kind.domain == Domain::Land
        && t.combat.attack > 0
        && t.worker == sim::orders::Worker::None
        && !t.kind.exempt_kind
        && !t.kind.supply_unit
        && !t.kind.trader
}

/// **Slot 0's soldiers on a state**, by object number, at most
/// [`FOUGHT_GROUP_MAX`]: alive, of a [`is_soldier`] type, and in neither a
/// building nor a unit.
pub(crate) fn soldiers(s: &sim::Sim) -> Vec<(i16, sim::Pos)> {
    let mut v: Vec<(i16, sim::Pos)> = s
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.alive() && u.inside.is_none() && u.inside_unit.is_none())
        .filter(|u| u.ty.is_some_and(|t| is_soldier(&s.tables.unit_types[t])))
        .map(|u| (u.index, u.pos))
        .collect();
    v.sort_unstable_by_key(|&(o, _)| o);
    v.truncate(FOUGHT_GROUP_MAX);
    v
}

/// `GENERAL` and `GENERALGERMAN`.
pub(crate) const GENERALS: [i32; 2] = [0x36, 0x39];

/// `SPY`.
pub(crate) const SPIES: [i32; 1] = [0x3a];

/// The points a patrol holds where the next shifted click is its ninth.
pub(crate) const FULL_PATROL: usize = 8;

/// `Command::Attack`'s `ignore` bit that passes over a Spy.
pub(crate) const SPARE_SPIES: i32 = 1;

/// `buildings` 5 of `leader_options`, HOLD FIRE: under 1 a gun attacks as under 0
/// (`gates/pass-1244-runner-1.md` §1).
pub(crate) const HOLD_FIRE: i32 = 5;

/// The three helicopters.
pub(crate) const HELICOPTERS: std::ops::RangeInclusive<i32> = 0x136..=0x138;

/// The Despot and Spitamenes, `THEDESPOT` and `SPITAMENES`
/// (`Cities::capture_city@00733380`).
pub(crate) const PLUNDERERS: [i32; 2] = [0x160, 0x16d];

/// The Despot's radius in tiles, a footprint added (`HeroesData::find_hero`).
pub(crate) const DESPOT_TILES: i32 = 12;

/// What a tile's own height may lack of the ground at a point of it, and how
/// high `Term::Grounded` waits for its plane to be.
pub(crate) const TILE_SLACK: i32 = 100;

/// What a finished member handed over adds to the plunder's base.
pub(crate) const MEMBER_BASE: i32 = 25;

/// `Cities::capture_city`'s frames between two plunders of a city.
pub(crate) const PLUNDER_AGAIN: i64 = 0x1195;

/// Slot 0's live city records with their building's, the capital left out.
pub(crate) fn second_cities(
    s: &sim::Sim,
) -> impl Iterator<Item = (usize, &sim::cities::city::City)> {
    let all = s.cities.cities.iter().enumerate();
    all.filter(|(_, c)| c.alive && c.owner == 0 && !c.capital && !c.was_founding_capital)
}

/// The sites of city `c`.
pub(crate) fn sites(s: &sim::Sim, c: usize) -> Vec<usize> {
    let site = |b: &sim::cities::building::Building| b.alive && !b.active && b.city == Some(c);
    let head = s.cities.cities[c].building;
    (0..s.buildings.len())
        .filter(|&b| b != head && site(&s.buildings[b]))
        .collect()
}

/// The unfinished buildings of city `c` a close takes out of `num_queued`: those
/// not `NO_CITY` (`City::close@00737550`, the test at `737966`).
pub(crate) fn counted_sites(s: &sim::Sim, c: usize) -> Vec<usize> {
    let bare = |b: &usize| {
        let ty = s.buildings[*b].ty;
        ty.is_some_and(|t| !s.tables.build_types[t].has(sim::cities::build::flags::NO_CITY))
    };
    sites(s, c).into_iter().filter(bare).collect()
}

/// Slot 0's Spies on the map.
pub(crate) fn spies(s: &sim::Sim) -> Vec<i16> {
    let spy = |u: &&sim::Unit| {
        let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
        u.owner == 0 && u.alive() && u.on_map && ty.is_some_and(|t| SPIES.contains(&t))
    };
    let mut v: Vec<i16> = s.units.iter().filter(spy).map(|u| u.index).collect();
    v.sort_unstable();
    v
}

/// Slot 0's buildings of `ident`, `(place, building)`.
pub(crate) fn mine_of(
    s: &sim::Sim,
    ident: Ident,
) -> impl Iterator<Item = (usize, &sim::cities::building::Building)> {
    let all = s.buildings.iter().enumerate();
    all.filter(move |(_, b)| {
        let is = b.ty.is_some_and(|t| s.tables.build_types[t].ident == ident);
        b.owner == 0 && b.alive && is
    })
}

/// What a line typed to leaders `bits` takes that ours kept, on `s`: each
/// `(rule, words)`. A Military level lost leaves the population cap where it
/// stands (`Leader::set_epoch`: no store on the loss's chain); Written Word lost
/// ends in `Leader::check_transport@006bc5f0`, which takes the three transport
/// bits and every live unit's own. Asked of the seat's levels behind the line,
/// whichever word takes them.
pub(crate) fn floor(s: &sim::Sim, bits: i32, line: &str) -> Vec<(Rule, String)> {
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
pub(crate) fn another_library(s: &sim::Sim, b: usize) -> bool {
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

/// Slot 0's planes out on the map, each with its current air order's home and
/// its `mana_burn`: `UnitData::home_base@00609dc0`'s pair, ours as a slot.
pub(crate) fn planes_out(s: &sim::Sim) -> Vec<(i16, usize, i16)> {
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

pub(crate) fn dist(a: sim::Pos, b: sim::Pos) -> i32 {
    sim::world::vector_dist((a.x - b.x).abs(), (a.y - b.y).abs())
}

/// Slot 0's live units on the map of `types`, by number.
pub(crate) fn mine_on_map(s: &sim::Sim, types: impl Fn(i32) -> bool) -> Vec<usize> {
    let is = |u: &sim::Unit| {
        let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
        u.owner == 0 && u.alive() && u.on_map && ty.is_some_and(&types)
    };
    let mut v: Vec<usize> = (0..s.units.len()).filter(|&k| is(&s.units[k])).collect();
    v.sort_unstable_by_key(|&k| s.units[k].index);
    v
}

/// The order of `u`'s that names a unit by number, `follow` or `guard`: its target
/// and whether it is a guard.
pub(crate) fn escort(u: &sim::Unit) -> Option<(usize, bool)> {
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
pub(crate) fn number_taken(s: &sim::Sim, u: usize) -> Option<(usize, usize, bool)> {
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

pub(crate) fn helicopter(s: &sim::Sim, u: usize) -> bool {
    let ty = s.units[u].ty.map(|t| s.tables.unit_types[t].type_index);
    ty.is_some_and(|t| HELICOPTERS.contains(&t))
}

/// The ground under a unit, and its first figure's height, where it is a plane
/// out on the map: no helicopter and no missile, whose arms are others.
pub(crate) fn aloft(s: &sim::Sim, u: usize) -> Option<(i32, i32)> {
    let un = &s.units[u];
    let out = un.alive() && un.on_map && un.inside.is_none() && un.inside_unit.is_none();
    let plane = s.is_plane(u) && !helicopter(s, u) && !s.is_missile(u);
    let ground = s.world.tile_z(un.pos.tile());
    (out && plane && un.airframe.z > ground + TILE_SLACK).then_some((ground, un.airframe.z))
}

/// What a line typed to leaders `bits` takes that ours kept of a Spanish
/// leader's map (`Leader::fix_tech_flags@006d2480`): any technology lost, with
/// Electronics not held **behind** it, and `leader_flags & 0x1000` falls. What
/// the seat held before is not asked.
pub(crate) fn map_bit(s: &sim::Sim, bits: i32, line: &str) -> Option<String> {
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
pub(crate) fn holds(s: &sim::Sim, p: &sim::tech::PlayerTech, t: Option<sim::tech::TypeId>) -> bool {
    t.is_some_and(|t| s.tables.tech_tree.has_tech(&s.tables.setup, p, t))
}

/// The technologies `had` holds and `behind` does not: what
/// `Leader::lose_tech@006d2850` hands `fix_tech_flags`, a unit's or a
/// building's type apart.
pub(crate) fn techs_lost(
    s: &sim::Sim,
    had: &sim::tech::PlayerTech,
    behind: &sim::tech::PlayerTech,
) -> usize {
    let tree = &s.tables.tech_tree;
    let all = (0..had.tech.len()).filter(|&t| tree.kind(t).is_tech());
    all.filter(|&t| holds(s, had, Some(t)) && !holds(s, behind, Some(t)))
        .count()
}

/// The frames city `c`'s assimilation has left.
pub(crate) fn assimilation_left(s: &sim::Sim, c: usize) -> i64 {
    i64::from(s.tables.tuning.assimilation_timer) - s.assimilation_elapsed(c, s.frame)
}

/// Whether `who` holds Mathematics, by it an ally's sight, and a live ally
/// whose bit stands in its stored byte: what a line that takes Mathematics,
/// [`TYPED`] or another, takes away.
pub(crate) fn sees_by_ally(s: &sim::Sim, who: usize) -> Option<Vec<u8>> {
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
pub(crate) fn behind_line(
    s: &sim::Sim,
    bits: i32,
    line: &str,
) -> Option<(usize, sim::tech::PlayerTech)> {
    crate::golden::levels_behind(bits, line, s)
}

/// The typed lines of a frame's packages, each with its bits.
pub(crate) fn lines_of(sent: &[Order]) -> impl Iterator<Item = (i32, &str)> {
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
pub(crate) fn homes_taken(s: &sim::Sim) -> Vec<(u8, i16, usize, Obj)> {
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
pub(crate) fn newest(s: &sim::Sim, who: usize, t: usize) -> usize {
    let tree = &s.tables.tech_tree;
    let Some(id) = s.tables.build_types[t].tree else {
        return t;
    };
    let up = tree.current_upgrade(&s.tables.setup, &s.tech[who], id);
    let mut all = s.tables.build_types.iter();
    all.position(|b| b.tree == Some(up)).unwrap_or(t)
}

/// Whether `p` is neither slot 0's ground nor an ally's.
pub(crate) fn abroad(s: &sim::Sim, p: sim::Pos) -> bool {
    match s.world.owner_at(p) {
        sim::world::Owner::Player(w) => w != 0 && !s.is_ally(0, w),
        _ => true,
    }
}

/// Slot 0's Generals on the map, with their places.
pub(crate) fn generals(s: &sim::Sim) -> Vec<(i16, sim::Pos)> {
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

/// **A rule of the original's with a watcher**: every term's, whatever file is
/// walked. A row whose file enters another term's rule parts on that one, and
/// row 2066 did, unwatched, on 10,265 (item 5709, `docs/RECGAME.md` §284.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Rule {
    /// `Term::Lodged`'s.
    Lodged,
    /// `Term::Leads`': the passing computer is at war with slot 0.
    Leads,
    /// `Term::AtPeace`'s: it is not.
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
    /// A plane's home is a number, whoever holds it now: `Term::Rehomed`'s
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

/// **Every term's gate, watched on one file**: shown each frame's state ahead
/// of its packages, and the packages, it keeps a line for each frame a gate
/// stands open on, the file's own term's apart from the others', and prints
/// the walk to it.
#[derive(Debug)]
pub(crate) struct Gate {
    /// The rule the file's own term sends its orders for, if it is watched for one.
    whose: Option<Rule>,
    /// `(frame, what)`, each opening of the file's own term.
    pub(crate) open: Vec<(i32, String)>,
    /// `(frame, whose, what)`, each opening of another term's rule: a second
    /// leaf of the row's where ours has not built it.
    pub(crate) beside: Vec<(i32, Rule, String)>,
    /// The walk's own words on the way: never read by a pin.
    pub(crate) seen: Vec<(i32, String)>,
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
pub(crate) struct Town {
    pub(crate) place: usize,
    pub(crate) owner: u8,
    pub(crate) pos: sim::Pos,
    /// Whether it pays: no capital, assimilated, not plundered of late, a base.
    pub(crate) pays: bool,
    pub(crate) base: i32,
    /// `(x_size + y_size) * 0x60`.
    pub(crate) foot: i32,
}

/// The cities of the Russians' on `s`.
pub(crate) fn russian_towns(s: &sim::Sim) -> Vec<Town> {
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
pub(crate) fn named(s: &sim::Sim, cmds: &[Command]) -> Vec<usize> {
    let Some(Command::Group { objects, .. }) = cmds.first() else {
        return Vec::new();
    };
    let own =
        |(_, u): &(usize, &sim::Unit)| u.owner == 0 && u.alive() && objects.contains(&u.index);
    let all = s.units.iter().enumerate();
    all.filter(own).map(|(k, _)| k).collect()
}

impl Gate {
    /// The gates of a file sent for `whose`; for no rule, every opening stands in
    /// [`Self::beside`], which is what a walk's row keeps.
    pub(crate) fn of(whose: impl Into<Option<Rule>>) -> Self {
        Gate {
            whose: whose.into(),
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
    pub(crate) fn see(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn opens(&mut self, frame: i32, rule: Rule, what: String) {
        match self.whose == Some(rule) {
            true => self.open.push((frame, what)),
            false => self.beside.push((frame, rule, what)),
        }
    }

    /// **Open where the break lands with one of either side's units inside a
    /// building of the other's** (`Leader::eject_my_shit_from_his_ass`).
    pub(crate) fn see_lodged(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_lead(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_razed(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_sited(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_typed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_ahead(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_ninth(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_ninth_leg(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_spared(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_floor(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_refinery(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_homed(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_rehomed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_landed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_out(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_mapped(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
    pub(crate) fn see_stanced(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_followed(&mut self, frame: i32, s: &sim::Sim, sent: &[Order]) {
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
            let head = cmds.last().and_then(super::arms::queue_of) == Some(0);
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
    pub(crate) fn see_plundered(&mut self, frame: i32, s: &sim::Sim) {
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
            let army = soldiers(s);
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
    pub(crate) fn see_disbands(&mut self, frame: i32, s: &sim::Sim) {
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
    pub(crate) fn see_entrenched(&mut self, frame: i32, s: &sim::Sim) {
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

/// Whether the original refuses an Entrench's package on `s`: its group
/// names a General of slot 0's, and none of them stands on the seat's ground
/// or an ally's (`GroupOut::validate_spell@007095e0`).
pub(crate) fn refuses_entrench(s: &sim::Sim, cmds: &[Command]) -> bool {
    let Some(Command::Group { objects, .. }) = cmds.first() else {
        return false;
    };
    let led = generals(s);
    let mut named = led.iter().filter(|g| objects.contains(&g.0)).peekable();
    named.peek().is_some() && named.all(|g| abroad(s, g.1))
}

/// A `build`'s type, if it is a Farm's.
fn farm(s: &sim::Sim, build: i32) -> Option<usize> {
    let ty = usize::try_from(build - crate::load::BASE_BUILDTYPES).ok();
    ty.filter(|&t| s.tables.build_types.get(t).map(|b| b.ident) == Some(Ident::Farm))
}

/// Whether the original refuses a Farm's package on `s` for the city it would
/// stand in: that city holds a `DISBAND`, and the site's verdict is
/// `RAZING_TOWN` (`BuildTypeData::blocked_location@006375b0`).
pub(crate) fn refuses_razed_farm(s: &sim::Sim, cmds: &[Command]) -> bool {
    let Some(&Command::Build { x, y, build, .. }) = cmds.last() else {
        return false;
    };
    let (Some(ty), at) = (farm(s, build), sim::Pos { x, y }) else {
        return false;
    };
    let town = s.get_town(0, ty, at).map(|c| s.cities.cities[c].building);
    town.is_some_and(|b| s.buildings[b].queue.count_disband() != 0)
        && s.blocked_site(Some(0), ty, at, None) == sim::cities::place::Blocked::RazingTown
}

/// The rider: a [`Gate`] of no term's, so that a row holds no pin, and the two
/// watches of [`super::ALSO`] that are its.
pub(crate) struct Gates {
    gate: Gate,
    turn: bool,
    press: bool,
    /// The state before's: whether each leader's agenda is on slot 0, and whether
    /// the two were at war.
    was: [(bool, bool); 8],
    lines: Vec<String>,
}

impl Gates {
    pub(crate) fn of(also: &[String]) -> Self {
        let asked = |word: &str| also.iter().any(|w| w == word);
        Gates {
            gate: Gate::of(None),
            turn: asked("turn"),
            press: asked("press"),
            was: [(false, false); 8],
            lines: Vec::new(),
        }
    }

    /// **Each pass that sets the 0x20 of a computer's agenda on slot 0**, on the
    /// frame ahead of the state it shows on, and whether they were at war ahead of
    /// it (item 5690, `docs/RECGAME.md` §278).
    fn see_turns(&mut self, frame: i32, s: &sim::Sim) {
        for (me, was) in self.was.iter_mut().enumerate().skip(1) {
            let now = s.leaders.agendas[me][0] & 0x20 != 0;
            if now && !was.0 {
                let with = if was.1 { "at war" } else { "at peace" };
                self.lines
                    .push(format!("turn | {} | {me} | {with}", frame - 1));
            }
            *was = (now, s.is_enemy(me as u8, 0));
        }
    }

    /// **Each Entrench and each Farm pressed**, and whether the original refuses it
    /// on the state it lands on.
    fn see_presses(&mut self, at: &At) {
        let s = &at.built.sim;
        for (p, (_, _, cmds)) in at.sent.iter().enumerate() {
            let (what, refused) = match cmds.as_slice() {
                [_, Command::Spell { spell, .. }] if *spell == sim::orders::spell::ENTRENCH => {
                    ("Entrench", refuses_entrench(s, cmds))
                }
                [_, Command::Build { build, .. }] if farm(s, *build).is_some() => {
                    ("Farm", refuses_razed_farm(s, cmds))
                }
                _ => continue,
            };
            let says = if refused { "refused" } else { "taken" };
            let (f, p) = (at.frame, at.first + p);
            self.lines
                .push(format!("press | {f} | {p} | {what} | {says}"));
        }
    }
}

impl Rider for Gates {
    fn name(&self) -> &'static str {
        "gates"
    }

    fn state(&mut self, at: &At) -> bool {
        if at.frame > at.to {
            return false;
        }
        // The frame-0 order is no term's, and no gate was ever shown it.
        let sent = &at.sent[usize::from(at.first == 0 && !at.sent.is_empty())..];
        self.gate.see(at.frame, &at.built.sim, sent);
        if self.turn {
            self.see_turns(at.frame, &at.built.sim);
        }
        if self.press {
            self.see_presses(at);
        }
        true
    }

    fn applied(&mut self, _: &Sent, _: &crate::input::Applied) {}

    fn lines(&self) -> Vec<String> {
        let open = self.gate.beside.iter();
        open.map(|(f, rule, what)| format!("open | {f} | {rule:?} | {what}"))
            .chain(self.lines.iter().cloned())
            .collect()
    }
}
