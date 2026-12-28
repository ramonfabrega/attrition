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
}

/// The captains a term lodges.
const LODGED_MAX: usize = 4;
/// `queued` 2, `QUEUE_NEW`.
const QUEUE_NEW: i8 = 2;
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
        GENERAL_AFTER if led.len() < 2 => {
            let tree = &s.tables.tech_tree;
            let fort = s
                .buildings
                .iter()
                .filter(|b| b.owner == 0 && b.alive && b.active)
                .find_map(|b| {
                    let here = s.tables.build_types[b.ty?].tree?;
                    let mut all = s.tables.unit_types.iter();
                    let unit = all.find(|t| {
                        GENERALS.contains(&t.type_index)
                            && t.tree.is_some_and(|id| {
                                s.type_avail(0, id) == sim::tech::AVAILABLE
                                    && tree.queue_here(here, id)
                            })
                    })?;
                    Some((b.index, unit.type_index))
                });
            if let Some((o, unit)) = fort {
                return package(frame, vec![o], Command::QueueUp { unit, num: 1 });
            }
            let mut types = s.tables.build_types.iter().enumerate();
            let fort = types.find(|(_, b)| {
                FORTS.contains(&b.ident)
                    && b.tree
                        .is_some_and(|id| s.type_avail(0, id) == sim::tech::AVAILABLE)
            });
            let ti = fort.map(|(t, _)| t as i32 + crate::load::BASE_BUILDTYPES);
            ti.and_then(|ti| super::held_fought::site_order(s, frame, home, ti))
                .into_iter()
                .collect()
        }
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
        Term::Leads { off, on } | Term::AtPeace { off, on } | Term::Ahead { off, on } => {
            lead(frame, off, on)
        }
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
