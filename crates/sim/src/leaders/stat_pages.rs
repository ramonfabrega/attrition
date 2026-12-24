//! **What the score list's library, market and economy pages count**
//! (`StatWin::setup_entries@007ed7b0` :666 to :1419, item 5602,
//! `docs/CLIENT_INPUT.md` §137.6). It reads the simulation and writes
//! nothing.

use crate::combat::Obj;
use crate::ids::ty;
use crate::orders::{Body, Worker, index};
use crate::tech::TypeId;
use crate::{Player, Sim};

/// `num_buildings` of the cities: the Small, the Large with the Forbidden City's `0x75`
/// folded in, the Major, and the Senate's `0x18`.
const CITIES: [(usize, Option<usize>); 4] = [(0, None), (1, Some(0x75)), (2, None), (0x18, None)];
/// The University, the Library, the Market, the Temple, the Granary, the
/// Lumber Mill, the Smelter and the Refinery, in the page's order.
const MAKERS: [usize; 8] = [6, 0x15, MARKET, 0x17, 9, 0xa, 0xb, 0xc];
const MARKET: usize = 0x16;
/// The two that have a line at none.
const ALWAYS: [usize; 2] = [0x15, MARKET];

/// The library page: `(building record, how many)`, the cities' lines above
/// the wonder points and the makers' under it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Library {
    pub cities: Vec<(usize, i32)>,
    pub wonders: i32,
    pub makers: Vec<(usize, i32)>,
}

/// The market page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Market {
    /// `can_buy_sell` is 0: whether a market is wanted, and whether the
    /// ability is.
    Closed { market: bool, ability: bool },
    /// `(good, buy, sell)` of each good to be had, and the market's record
    /// with how many.
    Open {
        prices: Vec<(usize, i32, i32)>,
        markets: (usize, i32),
    },
}

/// The economy page's counts. `slots` is `LeaderData::gather_slots`, by good.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Economy {
    pub routes: i32,
    pub route_limit: i32,
    pub caravan: TypeId,
    pub idle_caravans: i32,
    pub fishermen: i32,
    pub farmers: i32,
    pub lumberjacks: i32,
    pub scholars: i32,
    pub miners: i32,
    pub drillers: i32,
    pub slots: [i32; crate::economy::RESOURCES],
    pub builders: i32,
    pub repairers: i32,
    pub garrison: i32,
    pub rares: i32,
    pub idle_merchants: i32,
    pub scholar: TypeId,
    pub idle_scholars: i32,
    pub citizen: TypeId,
    pub idle_citizens: i32,
}

/// A leader's block on the wonders page: its points, its finished wonders as
/// `(building record, WONDER_VAL)` in type order, and its sites as
/// `(building record, percent)` in the list's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wonders {
    pub who: usize,
    pub points: i32,
    pub held: Vec<(usize, i32)>,
    pub sites: Vec<(usize, i32)>,
}

impl Sim {
    /// **The wonders page as `seat` is shown it** (:182 to :374): the seat,
    /// then the others in slot order, each in play (`leader_flags & 1`, which
    /// a defeat leaves) with points or a site to show.
    pub fn wonders_page(&self, seat: Player) -> Vec<Wonders> {
        let players = self.territory.players.len().min(8) as Player;
        let others = (0..players).filter(|&w| w != seat);
        let block = |who: Player| {
            let types = &self.tables.build_types;
            let held = self.wonders_held(who);
            let line = self.tables.tech_tree.roles.wonder_line.iter().enumerate();
            let held = line.filter(|(k, _)| held & (1 << k) != 0);
            let held = held.filter_map(|(_, &t)| {
                let record = types.iter().position(|b| b.tree == Some(t))?;
                Some((record, types[record].wonder_points()))
            });
            let sites = self.wonder_sites(seat, who).filter_map(|b| {
                let bd = &self.buildings[b];
                let done = bd.job_counter.wrapping_mul(100);
                let percent = done.checked_div(self.construct_time_of(b));
                Some((bd.ty?, percent.unwrap_or(0)))
            });
            Wonders {
                who: who.into(),
                points: self.wonder_points(who),
                held: held.collect(),
                sites: sites.collect(),
            }
        };
        let shown = |w: &Wonders| w.points != 0 || !w.sites.is_empty();
        let seat = (seat < players).then_some(seat);
        seat.into_iter()
            .chain(others)
            .map(block)
            .filter(shown)
            .collect()
    }

    /// A building record's newest for `who`, and how many of it and of what
    /// it becomes stand (`get_buildings@006e0680`).
    fn newest_and_count(&self, who: Player, built: &[i32], record: usize) -> (usize, i32) {
        let types = &self.tables.build_types;
        let now = types[record]
            .tree
            .map(|t| {
                let tree = &self.tables.tech_tree;
                tree.current_upgrade(&self.tables.setup, &self.tech[usize::from(who)], t)
            })
            .and_then(|t| types.iter().position(|b| b.tree == Some(t)))
            .unwrap_or(record);
        let line = std::iter::successors(Some(now), |&r| types.get(r)?.to).take(types.len());
        (now, line.filter_map(|r| built.get(r)).sum())
    }

    /// The library page's counts for `who`.
    pub fn library_page(&self, who: Player) -> Library {
        let (built, _) = self.building_counts(who);
        let of = |r: usize| built.get(r).copied().unwrap_or(0);
        let cities = CITIES.map(|(r, with)| (r, of(r) + with.map_or(0, of)));
        let makers = MAKERS.map(|r| (r, self.newest_and_count(who, &built, r)));
        Library {
            cities: cities.into_iter().filter(|c| c.1 != 0).collect(),
            wonders: self.team_wonder_points(who),
            makers: makers
                .into_iter()
                .filter(|(r, c)| c.1 != 0 || ALWAYS.contains(r))
                .map(|(_, c)| c)
                .collect(),
        }
    }

    /// The market page's for `who`.
    pub fn market_page(&self, who: Player) -> Market {
        let (tree, setup) = (&self.tables.tech_tree, &self.tables.setup);
        let ability =
            tree.has_tribe_bonus(setup, &self.tech[usize::from(who)], 4) || self.can_buy_sell(who);
        let market = self.has_market(who);
        if !(ability && market) {
            return Market::Closed {
                market: !market,
                ability: !ability,
            };
        }
        let prices = [0, 1, 4, 5]
            .into_iter()
            .filter(|&g| self.good_avail(who, g));
        let (built, _) = self.building_counts(who);
        Market::Open {
            prices: prices
                .map(|g| {
                    let (buy, sell) = self.calc_market_prices(who, g);
                    (g, buy, sell)
                })
                .collect(),
            markets: self.newest_and_count(who, &built, MARKET),
        }
    }

    /// The economy page's for `who`: every unit of theirs by what it is at.
    pub fn economy_page(&self, who: Player) -> Economy {
        let (tree, setup) = (&self.tables.tech_tree, &self.tables.setup);
        let p = &self.tech[usize::from(who)];
        let theirs = |t| tree.get_graft(setup, p, Some(t)).unwrap_or(t);
        let mut e = Economy {
            route_limit: self.caravan_cap(who),
            caravan: tree.current_upgrade(setup, p, ty::CARAVAN),
            slots: self.economy.ledgers[usize::from(who)].gather_slots,
            scholar: theirs(0x34),
            citizen: theirs(0x32),
            ..Economy::default()
        };
        for u in 0..self.units.len() {
            if self.units[u].alive() && self.units[u].owner == who {
                self.economy_unit(u, &mut e);
            }
        }
        e
    }

    fn economy_unit(&self, u: usize, e: &mut Economy) {
        let unit = &self.units[u];
        let action = self.action_of(u).map(|i| &unit.orders[i]);
        if self.unit_is(u, ty::CARAVAN) {
            match action.map(|o| o.index()) {
                Some(index::TRADE_ROUTE) => e.routes += 1,
                _ => e.idle_caravans += 1,
            }
            return;
        }
        if self.is_merchant(u) {
            match unit.combat.packed {
                true => e.idle_merchants += 1,
                false => e.rares += 1,
            }
        }
        if self.unit_is(u, FISHERMEN) {
            e.fishermen += i32::from(self.is_idle(u));
            return;
        }
        if !self.is_worker(u) {
            return;
        }
        let scholar = self.worker_of(u) == Worker::Scholar;
        let idle = |e: &mut Economy| match scholar {
            true => e.idle_scholars += 1,
            false => e.idle_citizens += 1,
        };
        if !unit.on_map {
            match self.get_inside(u) {
                Some(Obj::Building(b)) => match self.buildings[b].ty {
                    Some(UNIVERSITY) if scholar => e.scholars += 1,
                    Some(OIL_PLATFORM) => e.drillers += 1,
                    _ => e.garrison += 1,
                },
                Some(Obj::Unit(v)) => {
                    let at = self.action_of(v).map(|i| self.units[v].orders[i].index());
                    match at {
                        Some(index::BUILD_AT) => e.builders += 1,
                        _ => idle(e),
                    }
                }
                _ => e.garrison += 1,
            }
            return;
        }
        match action.map(|o| (o.index(), &o.body)) {
            Some((index::BUILD_AT, _)) => e.builders += 1,
            Some((index::REPAIR, _)) => e.repairers += 1,
            Some((_, Body::Gather(g))) => match self.buildings[g.building].ty {
                Some(3) => e.farmers += 1,
                Some(4) => e.lumberjacks += 1,
                Some(5) => e.miners += 1,
                Some(UNIVERSITY) => e.scholars += 1,
                Some(OIL_WELL | OIL_PLATFORM) => e.drillers += 1,
                _ => {}
            },
            _ => idle(e),
        }
    }
}

const FISHERMEN: TypeId = 0x13d;
const UNIVERSITY: usize = 6;
const OIL_WELL: usize = 7;
const OIL_PLATFORM: usize = 8;
