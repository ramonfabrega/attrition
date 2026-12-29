//! Trade routes — the `Caravan` object a caravan unit owns, and the road it
//! plans between two cities.
//!
//! `docs/CARAVAN.md`. The mechanic is one object and five callers:
//!
//! 1. **Birth** (§2). `Unit::init` gives every **land** caravan a slot in its
//!    leader's twenty-slot `Caravans` list; the unit remembers the slot and
//!    the slot remembers the unit.
//! 2. **The order** (§3). `Unit::think_caravan` waits out the idle gate and
//!    queues a `TRADE_ROUTE` against the nearest allied city that could take
//!    another route.
//! 3. **The route** (§4). `Unit::do_trade` picks the far city — the best
//!    `Caravan::trade_value` over every allied city that can pair with the
//!    home one — writes the pair into the `Caravan`, and plans the road.
//! 4. **The road** (§5). `Caravan::build_road` is `crate::movement::roads`' search with
//!    the caravan arm on: eight directions, a heuristic sixteen times
//!    larger, and the right to **stop at the budget and carry on next
//!    frame**. A plan that stops is parked in the `Caravan`; `Unit::work`
//!    calls `build_road` again on every later frame until it finishes.
//!    What it leaves behind is a stack of world-unit waypoints, not a list
//!    of tiles (§5.3), and that stack is the route.
//! 5. **The legs** (§7). `do_trade`'s tail copies the route's stack onto the
//!    unit, offsets it a third of a step sideways, and issues a `pathed`
//!    move to its far end — then inverts the route so the next leg reads
//!    the other way. The caravan shuttles: it loads at the far city,
//!    unloads at the home one, and the round trip is what makes the route
//!    worth anything (§7.2).
//!
//! A trade route between two of East Indies' cities costs 12,965 road draws
//! over five frames, and until 2026-09-02 this crate spent none of them.

use crate::movement::roads::{RoadPlan, RoadSearch};
use crate::orders::{Body, PathData, QueuePos, TradeOrder, index, path_flag};
use crate::world::Pos;
use crate::{Player, Sim};

/// `Caravans::init@0073e870` gives every leader twenty `Caravan`s.
pub const CARAVAN_SLOTS: usize = 20;

/// One trade route — the original's `CaravanData` (0x44 bytes), whose whole
/// layout the type record names.
#[derive(Clone, Debug, Default)]
pub struct Caravan {
    /// `caravan_flags & 1`: the slot is in use.
    pub alive: bool,
    /// `caravan_flags & 2`: `do_trade` has written the pair. `Unit::work`'s
    /// gate is `& 6`.
    pub linked: bool,
    /// `caravan_flags & 4`: the route has completed a round trip — written
    /// where the caravan unloads at the **home** city, and the bit
    /// `City::compute_trade` counts, so a route that has not returned once
    /// is worth nothing (§7). `Caravan::restart_trade_route@0073d070` is
    /// its other writer (row 83, run1784).
    pub delivered: bool,
    /// `city2`/`whom` (+0x0, +0x2) — the **home** city, and the search's
    /// start.
    pub city_a: Option<usize>,
    /// `city3`/`whose` (+0x4, +0x6) — the far city, and the goal.
    pub city_b: Option<usize>,
    /// When `do_trade` linked the pair, as a rank among the links standing:
    /// one past the largest any standing link holds. Not a `CaravanData`
    /// field — it stands in for the order of each city's `vans`
    /// (`CityData +0x74`, `Array<CaravanLink>`). `ArrayBase<CaravanLink>::add@0046e550`
    /// appends, `do_trade` its one caller, and
    /// `Array<CaravanLink>::remove@0046e4e0` shifts the rest down, its one
    /// caller `end_trade_route`, so a city's links stand in the order they
    /// were made (item 4592, run1802: row 113's who=1 city 0 on 3995, the
    /// caravan `1/3` linked after who=2's `2/3`, walked after it).
    pub linked_at: u64,
    /// `o` (+0xa) — the caravan unit.
    pub unit: Option<usize>,
    /// `road` (+0x10): the plan as `Stack<PathData>` — **world** positions,
    /// near-goal end at index 0, which is the stack's own bottom. Its
    /// tolerances and flags are `build_road`'s, not the search's (§5.3), and
    /// it is what the legs walk (§7.1).
    pub road: Vec<PathData>,
    /// `road.size` (+0x14): the road stack's allocation. `Caravan::Caravan`
    /// leaves it 0 with `increment` (+0x1c, a `char`) −1, so every push past
    /// it **doubles** it (`increase_size@0046e8c0`: a negative step adds
    /// `size`, or 1 from 0). Its pushes are `find_road@00688a40`'s two ends
    /// on a fresh search and `astar_caravan_road@00685990`'s answer, so it
    /// is the high-water of those rounded up to a power of two. Nothing
    /// lowers it: `clear_road` moves only the length, and a slot is never
    /// freed (`Caravans::init_caravan@0073e1f0` reuses the object), so it
    /// survives [`Sim::close_caravan`] and the next route on the slot. It is
    /// what `do_trade`'s copy hands a caravan's path (item 4230).
    pub road_size: i32,
    /// `making_road` (+0x20): a search is parked and wants another frame.
    pub making_road: bool,
    /// `reset_road` (+0x24): somebody else's road changed the map, so throw
    /// the parked search away and start again.
    pub reset_road: bool,
    /// `openlist`/`openlistrefs`/`closedlist` (+0x28, +0x2c, +0x30) with
    /// `offset`, `endx` and `endy` (+0x34, +0x38, +0x3c) — the parked search.
    ///
    /// `traversed` (+0x40) is written beside them and **never read back**,
    /// which is why a resumed frame starts its budget again at zero.
    pub search: Option<RoadSearch>,
}

/// A road stack's allocation after pushes reaching `len` entries:
/// `increase_size` at `size <= length` by the stack's `increment` −1, which
/// adds `size` (or 1 from 0), so the allocation doubles until it holds them.
pub(crate) fn road_grow(size: &mut i32, len: usize) {
    let len = len as i32;
    while *size < len {
        *size += (*size).max(1);
    }
}

/// One leader's list — `PtrArray<Caravan>` and `LeaderData::caravan_mark`.
#[derive(Clone, Debug)]
pub struct Caravans {
    pub slots: Vec<Caravan>,
    /// `LeaderData +0x438`: one past the highest slot ever used, walked back
    /// down past trailing free slots by `close_caravan`.
    pub mark: usize,
}

impl Default for Caravans {
    fn default() -> Caravans {
        Caravans {
            slots: vec![Caravan::default(); CARAVAN_SLOTS],
            mark: 0,
        }
    }
}

/// Why a trade is refused, in the order [`Sim::trade_refusal`] asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoTrade {
    /// An end is a slot's at war.
    Enemy,
    /// An end is another's, and the seat has not the technology for it.
    Unlearned,
    /// Neither end is the seat's.
    NoneMine,
    /// No route is left, or the end is no city.
    Full,
}

impl Sim {
    // ------------------------------------------------------------------
    // §2 — birth and death
    // ------------------------------------------------------------------

    /// `Caravans::init_caravan@0073e1f0` — the first free slot below the
    /// mark, else the mark itself. `Unit::init@00612100:436` calls it for a
    /// unit that `is_caravan` (`unit_flags2 & 8`) **and whose type domain is
    /// land** (`UnitTypeData +0x218 == 0`), so a Merchant Fleet takes the
    /// special list instead and never owns a route.
    pub(crate) fn init_caravan(&mut self, who: Player, unit: usize) -> Option<usize> {
        let list = self.economy.caravans.get_mut(who as usize)?;
        let slot = (0..list.mark)
            .find(|&i| !list.slots[i].alive)
            .or_else(|| (list.mark < list.slots.len()).then_some(list.mark))?;
        list.mark = list.mark.max(slot + 1);
        // The object is reused, so its road stack's allocation stays.
        let road_size = list.slots[slot].road_size;
        list.slots[slot] = Caravan {
            alive: true,
            unit: Some(unit),
            road_size,
            ..Caravan::default()
        };
        Some(slot)
    }

    /// `Caravans::close_caravan@0073e350` — the slot goes back, the parked
    /// search with it, and the mark walks down past every dead slot at the
    /// top.
    pub(crate) fn close_caravan(&mut self, who: Player, slot: usize) {
        let Some(list) = self.economy.caravans.get_mut(who as usize) else {
            return;
        };
        let road_size = list.slots[slot].road_size;
        list.slots[slot] = Caravan {
            road_size,
            ..Caravan::default()
        };
        while list.mark > 0 && !list.slots[list.mark - 1].alive {
            list.mark -= 1;
        }
    }

    // ------------------------------------------------------------------
    // §3 — `Unit::think_caravan@005f5650`
    // ------------------------------------------------------------------

    /// The idle gate, the home city, and the order. `true` ends the think.
    ///
    /// The threshold is **1** for an AI-driven unit and otherwise
    /// [`crate::units::stance::LeaderOptions::idle_wait`] — 12 under the default
    /// option — and after it the unit tries again every fifth frame:
    /// `idle == threshold || (idle − 2) % 5 == 0`.
    pub(crate) fn think_caravan(&mut self, u: usize) -> bool {
        let idle = self.units[u].idle;
        let threshold = if self.ai_driven(self.units[u].owner) {
            1
        } else {
            // `LeaderOptions +0x8`'s five arms (7, 12, 17, 32, 62) —
            // the same table `think_peasant` selects from, and
            // `think_caravan@005f5650:10` repeats those six lines
            // verbatim. No capture has a human caravan, so nothing here
            // is diff-backed; it is kept in step with its twin because
            // the two listings are (item 494).
            self.leader_options(self.units[u].owner).idle_wait()
        };
        if idle < threshold {
            return false;
        }
        if idle != threshold && !(idle - 2).is_multiple_of(5) {
            return false;
        }
        self.think_caravan_now(u)
    }

    /// `think_caravan(this, 1)`: the search and the order without the idle
    /// gate — `param_1` nonzero skips it (`005f5650:8`). `do_trade`'s
    /// `LAB_005eda11` calls it this way when the kill left the unit with no
    /// order (`5eda1c`..`5eda27`), so a refused route is given again on the
    /// same tick, partnerless (item 4583, run1800).
    pub(crate) fn think_caravan_now(&mut self, u: usize) -> bool {
        let Some(home) = self.find_trade_city(self.units[u].owner, self.units[u].pos) else {
            return false;
        };
        self.add_trade_order(u, home, (None, None), QueuePos::New, false);
        true
    }

    /// `ObjectsData::find_city(SEARCH_ALLIED, who, FILTER_CAN_TRADE)`: the
    /// nearest live city of any ally that could take another route. No
    /// region flag, no distance limit, and ties go to the **later** city —
    /// the original compares `<=`.
    ///
    /// `FILTER_CAN_TRADE` is jump-table arm 17 of
    /// `Search::valid_filter@0067dbb0` (`FILTER_CAN_TRADE = 18`,
    /// `FILTER_TYPE = 1`; the table is at `0067e57c` and the arm at
    /// `0067e204`). It is the same predicate as §4's loop with the scoring
    /// taken out: some allied city, not this one, that this city and it can
    /// both still pair with — and, as there, another leader's cities count
    /// only when the candidate's **owner** `has_preq(BASE_BONUSTYPES)`
    /// (`0067e285`).
    fn find_trade_city(&self, who: Player, at: Pos) -> Option<usize> {
        let mut best: Option<(usize, i32)> = None;
        for (i, c) in self.cities.cities.iter().enumerate() {
            if !c.alive || !self.is_ally(who, c.owner) {
                continue;
            }
            let d = crate::world::vector_dist(c.pos.x - at.x, c.pos.y - at.y);
            if best.is_some_and(|(_, bd)| d > bd) {
                continue;
            }
            if !self.city_can_trade(i) {
                continue;
            }
            best = Some((i, d));
        }
        best.map(|(i, _)| i)
    }

    /// `Search::valid_filter`'s `FILTER_CAN_TRADE` arm (`0067e204`): is
    /// there any allied city this one could still be paired with. Every
    /// test is asked of the candidate city's **owner** (`edi`), not of the
    /// leader searching: for each other leader `L`, `is_ally(owner, L)`
    /// and `has_preq(owner, BASE_BONUSTYPES)` (`0067e263`..`0067e291`) open
    /// `L`'s cities, and then `CityData::is_seen(c, owner)` and the two
    /// `get_empty_trade_routes`. The owner's own cities need neither.
    fn city_can_trade(&self, city: usize) -> bool {
        let owner = self.cities.cities[city].owner;
        let foreign_open = self.ally_caravan_preq_held(owner);
        (0..self.cities.cities.len()).any(|o| {
            o != city
                && (self.cities.cities[o].owner == owner || foreign_open)
                && self.trade_pair_free(owner, city, o)
        })
    }

    /// **`Console::verify_trade@007c4fa0`** (item 5373,
    /// `docs/CLIENT_INPUT.md` §74): whether `me`'s trader's right drag
    /// from the building `first` (to `second`, the release's, when one was
    /// found) is **refused**, the original's 1. The original's own feedback
    /// line and `S_INVALID_TRADE` are the console's and are not ours. In
    /// order:
    ///
    /// 1. each end's slot is `me` or one neither of whose `diplos`
    ///    (`LeaderData +0x74`) toward the other is 0, war: not
    ///    [`Sim::is_enemy`];
    /// 2. an end that is not `me`'s wants `has_preq(BASE_BONUSTYPES)`
    ///    (`Sim::ally_caravan_preq_held`) of `me`;
    /// 3. with no second end, `valid_filter(first, −1, −1, 0x11)`: arm 17
    ///    of the table at `0067e57c`, read at `7c52ab`, the
    ///    `FILTER_CAN_TRADE` arm (`0067e204`) of the first's city
    ///    (`BuildData +0x72`), `Sim::city_can_trade`. The arm's head
    ///    (`67e21f`) first asks `SubObjectData +0x8 & 0x20`, is a city
    ///    (`docs/CITIES.md` §1.2): a Market is refused there, whatever its
    ///    city, and so is a building in none;
    /// 4. with a second end, one of the two is `me`'s, and when both are in
    ///    a city, `CityData::get_empty_trade_routes@007395c0` of the first's
    ///    city toward the second's is not 0: no route joins them yet.
    ///
    /// `None` for an end that is not a live building answers refused.
    pub fn verify_trade(
        &self,
        me: Player,
        first: (Player, i16),
        second: Option<(Player, i16)>,
    ) -> bool {
        self.trade_refusal(me, first, second).is_some()
    }

    /// [`Sim::verify_trade`] with the reason, which the original says as a
    /// line; `None` where the trade goes out (item 5716).
    pub fn trade_refusal(
        &self,
        me: Player,
        first: (Player, i16),
        second: Option<(Player, i16)>,
    ) -> Option<NoTrade> {
        let find = |(who, o): (Player, i16)| {
            self.buildings
                .iter()
                .position(|b| b.alive && b.owner == who && b.index == o)
        };
        let Some(a) = find(first) else {
            return Some(NoTrade::Full);
        };
        let b = match second {
            Some(end) => match find(end) {
                Some(b) => Some(b),
                None => return Some(NoTrade::Full),
            },
            None => None,
        };
        let open = |who: Player| who == me || !self.is_enemy(me, who);
        if !open(first.0) || second.is_some_and(|(who, _)| !open(who)) {
            return Some(NoTrade::Enemy);
        }
        let foreign = first.0 != me || second.is_some_and(|(who, _)| who != me);
        if foreign && !self.ally_caravan_preq_held(me) {
            return Some(NoTrade::Unlearned);
        }
        let full = match b {
            None => {
                !(self.building_is_city(a)
                    && self.buildings[a]
                        .city
                        .is_some_and(|c| self.city_can_trade(c)))
            }
            Some(b) => {
                if first.0 != me && second.is_some_and(|(who, _)| who != me) {
                    return Some(NoTrade::NoneMine);
                }
                match (self.buildings[a].city, self.buildings[b].city) {
                    (Some(c), Some(d)) => self.trade_route_exists(c, d),
                    _ => false,
                }
            }
        };
        full.then_some(NoTrade::Full)
    }

    /// Both halves of the pairing test, which every caller makes together:
    /// the other city is alive, its owner an ally, this player has seen it,
    /// and **neither** city already runs a route to the other.
    ///
    /// So a pair of cities carries at most one route
    /// ([`Sim::empty_trade_routes`]).
    fn trade_pair_free(&self, who: Player, city: usize, other: usize) -> bool {
        let b = &self.cities.cities[other];
        if !b.alive || !self.is_ally(who, b.owner) {
            return false;
        }
        if !self.city_is_seen(other, who) {
            return false;
        }
        !self.trade_route_exists(city, other) && !self.trade_route_exists(other, city)
    }

    /// The largest [`Caravan::linked_at`] of any standing link, 0 with none.
    pub(crate) fn newest_link(&self) -> u64 {
        self.economy
            .caravans
            .iter()
            .flat_map(|l| l.slots[..l.mark].iter())
            .filter(|v| v.alive && v.linked)
            .map(|v| v.linked_at)
            .max()
            .unwrap_or(0)
    }

    /// **`CityData::get_empty_trade_routes@007395c0`** of `city` toward
    /// `other`: one less the entries of `city`'s `vans` whose van is linked
    /// and has `other` for **either** end. Every van of a city has that city
    /// for an end, so a city asked of itself counts all its routes (item 5646,
    /// `docs/RECGAME.md` §262).
    ///
    /// **Its callers ask it against 0** ([`Sim::trade_route_exists`]): a
    /// count of two answers -1, which is open to them. The link's gate keeps
    /// a pair of two cities at one, and only a city and itself reaches two.
    pub(crate) fn empty_trade_routes(&self, city: usize, other: usize) -> i32 {
        let ends = |&(k, w): &(i32, i32)| {
            let van = &self.economy.caravans[w as usize].slots[k as usize];
            van.city_a == Some(other) || van.city_b == Some(other)
        };
        1 - self.city_links(city).iter().filter(|l| ends(l)).count() as i32
    }

    /// [`Sim::empty_trade_routes`] answering 0, the one answer that refuses
    /// (`test eax, eax; je` at `5eda62` and `5eda82`).
    fn trade_route_exists(&self, city: usize, other: usize) -> bool {
        self.empty_trade_routes(city, other) == 0
    }

    /// `CityData::is_seen@00739560`.
    ///
    /// SEAM: taken as "the owner has ever seen the city's tile"; the
    /// original keeps a per-leader bit on the city and the fog read behind
    /// it is `crate::units::think::scout`'s. Every capture's cities are its own or in
    /// sight, so the two have not been told apart.
    fn city_is_seen(&self, city: usize, who: Player) -> bool {
        let c = &self.cities.cities[city];
        c.owner == who || self.was_seen_fog(c.pos.tile().x >> 1, c.pos.tile().y >> 1, who)
    }

    /// `do_trade@005ed270`'s `LAB_005eda11` (`5eda11`..`5eda27`): the order
    /// is killed, and a unit left with none thinks again **ungated**
    /// (`think_caravan(1)`), so a caravan whose route was refused holds a
    /// fresh, partnerless `TRADE_ROUTE` at the end of the tick.
    fn trade_give_up(&mut self, u: usize) {
        self.kill_current_order(u);
        if self.current_order(u).is_none() {
            self.think_caravan_now(u);
        }
    }

    /// **`do_trade@005ed270`'s AI tail on no partner** (`:254`–`:272`;
    /// item 5002, `docs/RECGAME.md` §19.6): after the order is killed, a
    /// unit carrying `unit_masks & 0x40000` walks to the city **after its
    /// home** in the home's owner's list — `param_1` is the home
    /// building's `+0x72` (`:127`) and `local_18` the order's `+0xc`
    /// (`:121`) — when that slot is below the owner's `num_cities`
    /// (`+0x408`) and alive (`flags & 1`): `go_to_city(idx + 1, owner,
    /// MOVE_TO)`. Row 96's Caravan `1/87` (TI 59, land) on tick 5343.
    fn trade_no_partner_tail(&mut self, u: usize, home: usize) {
        if !self.unit_ai_bit(u) {
            return;
        }
        let owner = self.cities.cities[home].owner;
        let next = self.city_index_in_owner(home) + 1;
        let Some(c) = self
            .cities
            .cities
            .iter()
            .enumerate()
            .filter(|(_, x)| x.owner == owner)
            .nth(next)
            .map(|(c, _)| c)
        else {
            return;
        };
        if self.cities.cities[c].alive {
            self.go_to_city(u, c, crate::orders::MoveKind::MoveTo);
        }
    }

    /// **`Unit::add_trade_order@005e4dc0(home, who, far, whose, queue,
    /// action)`**: `unit_masks & 0x200` cleared, one `TRADE_ROUTE` on the
    /// list, its `started` and `loaded` 0. `think_caravan` passes
    /// `QUEUE_NEW`, no far city and 0; a person's trade order its own queue
    /// and 1 (`Group::action_trade@00701cc0`, item 5499). The far end is
    /// its city, and the building named where that is not the city's own
    /// ([`TradeOrder::far`]).
    ///
    /// **A home in another region than the unit's** (`5e4ef0` on) turns
    /// `unit_masks & 0x800000` on for a unit its leader's transport level
    /// carries and that can ever transport.
    pub(crate) fn add_trade_order(
        &mut self,
        u: usize,
        home: usize,
        (dest, far): (Option<usize>, Option<usize>),
        queue: QueuePos,
        action: bool,
    ) {
        // `005e4dc0:29`: every trade order starts with `unit_masks & 0x200`
        // clear (item 4234).
        self.units[u].trade_unloaded = false;
        let at = self.world.tregion_alt(self.units[u].pos.tile());
        // A fixture's order may name no city; the original's always does.
        let city = self.cities.cities.get(home).map(|c| c.pos.tile());
        let home_at = city.map(|t| self.world.tregion_alt(t));
        if home_at.is_some_and(|h| h != at) {
            let level = self
                .ai
                .transport
                .get(self.units[u].owner as usize)
                .map(|t| t.level());
            if level.is_some_and(|l| self.unit_transport_type(u) <= l)
                && self.unit_can_ever_transport(u)
            {
                self.units[u].auto_transport = true;
            }
        }
        // `think_caravan` passes 0 as `add_trade_order`'s last argument,
        // which clears the order's bit 4 (`005e4dc0`); run357's block 5773
        // prints `flags 0`. A trade order is never a transit move, so
        // `get_action` finds it either way.
        let order = crate::orders::Order {
            flags: if action {
                crate::orders::flag::ACTION
            } else {
                0
            },
            body: Body::Trade(TradeOrder {
                home,
                dest,
                far,
                started: false,
                loaded: false,
            }),
        };
        self.enqueue_order(u, order, queue);
    }

    // ------------------------------------------------------------------
    // §4 — `Unit::do_trade@005ed270`
    // ------------------------------------------------------------------

    /// The order's own step. While a road is being planned the function
    /// returns at its head, which is why the retry lives in `Unit::work`;
    /// once one is laid, every later call is an **arrival** (§7).
    pub(crate) fn do_trade(&mut self, u: usize) {
        // **The first instruction of the step**, ahead of the caravan-slot
        // test and every one of the returns below: `do_trade@005ed270+0x40`
        // is the return address of `Unit::set_anim(CHAR_DEFAULT, 0, 1)`.
        // It draws nothing while the caravan is walking — a walk-category
        // guy whose body has not arrived leaves `Guy::set_anim` without a
        // roll — so its draws are the frames the unit is *standing* at a
        // city, which is why run54's word parted at 6198 and not at 6166.
        self.mark(crate::units::anim::SITE_TRADE);
        self.set_default_anim(u);
        let Some(v) = self.units[u].caravan else {
            return;
        };
        let who = self.units[u].owner;
        if self.economy.caravans[who as usize].slots[v].making_road {
            return;
        }
        let Some(Body::Trade(mut ord)) = self.current_order(u).map(|o| o.body.clone()) else {
            return;
        };
        if !self.cities.cities[ord.home].alive {
            self.trade_give_up(u);
            return;
        }
        // **The caravan and its home city in two regions** (the
        // `get_tregion` pair returning at `005ed483`): a caravan that cannot
        // `can_transport` gives the order up; one that can walks on. The
        // original's three region tests (`docs/CARAVAN.md` §11) each ask
        // `can_transport` only when the two regions differ.
        let at = self.world.tregion_alt(self.units[u].pos.tile());
        let home_at = self
            .world
            .tregion_alt(self.cities.cities[ord.home].pos.tile());
        let transport = self.unit_can_transport(u);
        if at != home_at && !transport {
            self.trade_give_up(u);
            return;
        }
        // **A far end that is not finished, or in no live city, is refused**
        // (`:297`–`:316`, the slot `+0x4c`, `WallData::is_active`, then
        // `BuildData +0x72` and the city's `flags & 1`; item 5584): row
        // 2027's caravan `0/16` on 7,299, sent to 2058 of 3, a building
        // going up in the city of 2012.
        if let Some(b) = ord.far {
            let b = &self.buildings[b];
            if !b.alive || !b.active || !ord.dest.is_some_and(|c| self.cities.cities[c].alive) {
                self.trade_give_up(u);
                return;
            }
        }
        if ord.dest.is_none() {
            let Some(dest) = self.pick_trade_partner(u, ord.home) else {
                // "No trade route available": the order dies and the unit
                // goes back to thinking.
                self.units[u].idle = 99;
                self.kill_current_order(u);
                self.trade_no_partner_tail(u, ord.home);
                return;
            };
            ord.dest = Some(dest);
            self.set_trade_order(u, ord);
        }
        let Some(dest) = ord.dest else { return };
        // **The pair, on every call** (`get_tregion` returning at
        // `005ed920`): the caravan off its home's region, or the far city
        // off it, needs `can_transport`.
        let far_pos = match ord.far {
            Some(b) => self.buildings[b].pos,
            None => self.cities.cities[dest].pos,
        };
        let dest_at = self.world.tregion_alt(far_pos.tile());
        if (at != home_at || home_at != dest_at) && !transport {
            self.trade_give_up(u);
            return;
        }
        if ord.started {
            self.trade_legs(u, v, ord, false);
            return;
        }
        // **The link's own gate** (`5ed97a`..`5ed9b9`, ahead of the two
        // `get_empty_trade_routes` and the link): unless both the partner
        // and the home are the caravan owner's, its leader must
        // `has_preq(BASE_BONUSTYPES)` (`0x6db810` at `5ed99b`), else
        // `LAB_005eda11`. The partner search admits only the owner's own
        // cities when the home is an ally's, so a caravan homed on an
        // ally's city without the preq is refused here every tick: its
        // partner is written, the order killed and given again (item 4583;
        // run1800's packet at 1563, row 73's who=2 Caravan `2/31` homed on
        // who=1's city 3, `docs/CARAVAN.md` §4).
        let home_owner = self.cities.cities[ord.home].owner;
        let dest_owner = self.cities.cities[dest].owner;
        if !(dest_owner == who && home_owner == who) && !self.ally_caravan_preq_held(who) {
            self.trade_give_up(u);
            return;
        }
        // **A pair of cities carries one route** (`5eda62`, `5eda82`: the two
        // `get_empty_trade_routes@007395c0`, item 5584): either answering 0
        // is `LAB_005eda11`. The partner search never picks such a pair; a
        // person's order names one (rows 2027 and 2030 of the thirty-ninth).
        // Nor does it pick the home itself, which a person's order names by a
        // building of the home's own city: refused by one route of the city's,
        // whatever its other end (item 5646, row 2042 of the forty-first).
        if self.trade_route_exists(ord.home, dest) {
            self.trade_give_up(u);
            return;
        }
        // The nearer city becomes the route's `city2` — the search's start —
        // and the further its `city3`.
        let here = self.units[u].pos;
        let da = crate::world::vector_dist(
            self.cities.cities[ord.home].pos.x - here.x,
            self.cities.cities[ord.home].pos.y - here.y,
        );
        let db = crate::world::vector_dist(
            self.cities.cities[dest].pos.x - here.x,
            self.cities.cities[dest].pos.y - here.y,
        );
        // A tie is the home's (`jge` at `5edaf9`, item 5626).
        let swapped = db < da;
        let (a, b) = if swapped {
            (dest, ord.home)
        } else {
            (ord.home, dest)
        };
        // Both cities' `vans` take the link at their end
        // (`ArrayBase<CaravanLink>::add@0046e550`, `do_trade:363`, `:371`).
        let linked_at = self.newest_link() + 1;
        let list = &mut self.economy.caravans[who as usize].slots[v];
        list.city_a = Some(a);
        list.city_b = Some(b);
        list.alive = true;
        list.linked = true;
        list.linked_at = linked_at;
        ord.started = true;
        self.set_trade_order(u, ord);
        // **Both cities' trade, recomputed on the route's first call**
        // (`do_trade@005ed270:393–396`, after the pair is linked and before
        // `build_road`). The new route adds nothing — it has not delivered
        // — but the recompute re-sums every route each city already holds
        // at today's `trade_value`, the partner's building count, which a
        // round trip is otherwise the only thing to refresh. Great Sahara
        // at Toughest's `1/52` takes city 2 ↔ 3 on 6587, and city 2's
        // older route to city 1 is worth eight sixteenths more from there:
        // who=1's wealth income 992 → 1000 (`docs/CARAVAN.md` §7.2,
        // `docs/AI.md` §99.10, item 1275).
        self.compute_trade(a);
        self.compute_trade(b);
        // **A plan that did not finish sends the caravan walking.**
        // `do_trade@005ed270:397`: `build_road` answering −1 queues a
        // `QUEUE_FIRST` move to the **near** city's own point and returns,
        // so the unit walks its first leg while the road is still being
        // searched. That walk is what puts its two crew figures into a
        // walking animation, and their clocks are two of run54's frame
        // 6169 draws (`docs/CARAVAN.md` §4.1).
        //
        // ~~**The facing is the literal pair, not a bearing.**~~ **The
        // facing is the bearing** (`docs/CARAVAN.md` §11): the decompiler
        // prints `find_angle(param_3, param_4)`, but `find_angle@0092d130`
        // takes `ecx` and `edx`, and `add_move_order`'s listing loads them
        // with the destination less the unit's own point (`616edc`..`616f1f`).
        // run357's block 5774 reads it: 546111488 on `1/33`'s move.
        if self.caravan_build_road(who, v) < 0 {
            let to = self.cities.cities[a].pos;
            self.add_move_order(
                u,
                to,
                crate::orders::MoveKind::MoveTo,
                QueuePos::First,
                false,
            );
            return;
        }
        self.trade_legs(u, v, ord, swapped);
    }

    // ------------------------------------------------------------------
    // §7 — the legs, `do_trade@005ed270+0xae6` and `+0xdaa`
    // ------------------------------------------------------------------

    /// The tail of `do_trade`, reached on the frame the route is
    /// established and on every later frame the order is current again —
    /// which is every frame the caravan **arrives**, because the move a leg
    /// queues goes in with `QUEUE_FIRST` and `do_trade` does not run under
    /// it.
    ///
    /// Two halves. The first is the arrival test, made against **one** of
    /// the two cities — the far one while the caravan is empty and the home
    /// one while it is carrying — and it is what turns `loaded` over, marks
    /// the route as having delivered, and pays. The second is the leg
    /// itself (§7.1).
    ///
    /// **`swapped`: the route's first call, its far city strictly nearer
    /// than its home** (item 5626, `docs/RECGAME.md` §251). To name the near
    /// end first `do_trade` exchanges the two ends' index and owner in its
    /// own locals (`5edafb`..`5edb10`) and runs on into this tail, whose
    /// loading arm takes them for unexchanged. So the far city is marked and
    /// paid as if reached from **itself**, and the building the arrival is
    /// measured from is the one of the far end's number in the **home
    /// owner's** list: the far city only when one leader holds both. Every
    /// later call reads the ends from the order again.
    fn trade_legs(&mut self, u: usize, v: usize, mut ord: TradeOrder, swapped: bool) {
        let who = self.units[u].owner;
        let home = ord.home;
        let Some(dest) = ord.dest else { return };
        // The preamble's refusals: both ends are still cities, and alive.
        //
        // SEAM: the original re-reads each end through its **object** and
        // checks `is_active_wallbuild` and the vtable's own "am I a city",
        // which is how a route survives its city being replaced in the
        // slot; this crate holds the city index and asks the city.
        if !self.cities.cities[home].alive || !self.cities.cities[dest].alive {
            self.trade_give_up(u);
            return;
        }
        // `:591`–`:600`: the far end asks `is_trade` (slot `+0x24`) of the
        // building named, so one that is not its city's own ends the route
        // here, its link made and its road laid (item 5584).
        let far_city = if swapped {
            self.trade_far_city_swapped(home, ord.far.unwrap_or(self.cities.cities[dest].building))
        } else {
            ord.far.is_none().then_some(dest)
        };
        let target = if ord.loaded { Some(home) } else { far_city };
        let Some(target) = target else {
            self.trade_give_up(u);
            return;
        };
        // **With no road the arm entered names the city**, whether or not
        // the call arrives (item 5692, `docs/CARAVAN.md` §7.1): `:444`–`:484`
        // is the loaded one's and leaves the far end to the tail,
        // `:592`–`:641` the empty one's and leaves the home.
        let next = if ord.loaded { dest } else { home };
        let span = self.city_span(target);
        let here = self.units[u].pos;
        let c = self.cities.cities[target].pos;
        if (here.x - c.x).abs() <= span + 0x306 && (here.y - c.y).abs() <= span + 0x306 {
            ord.loaded = !ord.loaded;
            self.set_trade_order(u, ord);
            // `unit_masks |= 0x200` goes with the unload (`do_trade:470`,
            // item 4234), ahead of the decoy test; the checksum walks it.
            if !ord.loaded {
                self.units[u].trade_unloaded = true;
            }
            // A **decoy** does none of the rest: `unit_masks & 1`.
            if !self.units[u].decoy {
                if ord.loaded {
                    let from = if swapped { dest } else { home };
                    self.city_new_caravan(target, self.cities.cities[from].owner, from);
                } else {
                    // The home city is where a round trip closes, and the
                    // only place `caravan_flags & 4` is written — which is
                    // the bit `City::compute_trade` counts, so a route pays
                    // nothing at all until its first full return.
                    self.economy.caravans[who as usize].slots[v].delivered = true;
                    self.compute_trade(home);
                    self.compute_trade(dest);
                    self.city_new_caravan(home, self.cities.cities[dest].owner, dest);
                }
            }
        }
        self.trade_walk(u, v, next, span);
    }

    /// The city a `swapped` first call measures its arrival from
    /// ([`Sim::trade_legs`]): the finished building of `named`'s number in
    /// `home`'s owner's list, when it is a city (`5edeb4`..`5edef1`).
    ///
    /// SEAM: a number that leader has never used is a null in the
    /// original's array, and the read of it a fault; refused here.
    fn trade_far_city_swapped(&self, home: usize, named: usize) -> Option<usize> {
        let owner = self.cities.cities[home].owner;
        let b = self.building_by_o(owner, self.buildings[named].index)?;
        let city = self.buildings[b].city?;
        (self.buildings[b].active && self.cities.cities[city].building == b).then_some(city)
    }

    /// §7.1 — `LAB_005ee01a`, the leg.
    ///
    /// With a road planned the caravan walks **the route's own stack**: it
    /// is oriented so the end nearest the unit is on top, copied whole onto
    /// the unit's path, smoothed, and then the top — the node under the
    /// unit's feet — is popped off and a `QUEUE_FIRST` move issued to the
    /// stack's *bottom*, which is the far end. The move carries
    /// [`flag::PATHED`], so `do_move` walks what is already there rather
    /// than planning; and the route's stack is inverted on the way out, so
    /// the next leg reads the other way.
    ///
    /// The smoothing is a **perpendicular** offset, not a shortening: each
    /// node past the first takes `+dy/3` on x and `−dx/3` on y, where
    /// `(dx, dy)` is the step from the node before it and both are read
    /// before either is written. It applies only where the step is inside
    /// `0xc0` on both axes — one tile — so a leg that jumps a sampled water
    /// run is left alone. The listing settles the arithmetic
    /// (`5ee174`–`5ee1a1`): the second half's magic is `0x55555555` with a
    /// `sub`/`sar`, which is `x / −3` and not `x / 3`.
    ///
    /// `fallback` is the city the walk aims at when there is no road, and
    /// `span` the footprint of the city the arrival test above used — the
    /// original's `local_38`, which is deliberately the **other** city's.
    fn trade_walk(&mut self, u: usize, v: usize, fallback: usize, span: i32) {
        let who = self.units[u].owner as usize;
        if self.economy.caravans[who].slots[v].road.is_empty() {
            self.trade_walk_no_road(u, fallback, span);
            return;
        }
        let here = self.units[u].pos;
        let road = &self.economy.caravans[who].slots[v].road;
        let (first, last) = (road[0].to, road[road.len() - 1].to);
        let d_bottom =
            crate::world::vector_dist((first.x - here.x).abs(), (first.y - here.y).abs());
        let d_top = crate::world::vector_dist((last.x - here.x).abs(), (last.y - here.y).abs());
        if d_bottom < d_top {
            self.economy.caravans[who].slots[v].road.reverse();
        }
        let mut path = self.economy.caravans[who].slots[v].road.clone();
        offset_road(&mut path);
        // `do_trade@005ed270:501`'s `Stack<PathData>::operator=`: the
        // unit's `size` grows to the road stack's own, not a block of 10.
        let road_size = self.economy.caravans[who].slots[v].road_size;
        self.units[u].path.assign(path, road_size);
        // `Stack<PathData>::pop@0046d870` returns the slot it left, which
        // stays as written, and the goal is `list[0]` whatever the length:
        // on a road of one point, the popped node itself (item 5394,
        // `docs/CARAVAN.md` §7.1; the road is not empty here).
        let Some(popped) = self.units[u].path.pop() else {
            return;
        };
        let goal = self.units[u].path.first().map_or(popped.to, |p| p.to);
        // `add_move_order`'s facing is the bearing to the goal (§4.1's
        // listing), and its fourth argument, 1 here, is the pathed flag.
        let facing = crate::movement::find_angle(goal.x - here.x, goal.y - here.y);
        self.add_move_facing_order(
            u,
            goal,
            crate::orders::MoveKind::MoveTo,
            QueuePos::First,
            false,
            facing,
            None,
            true,
        );
        // The next waypoint in another region is a **transport** waypoint:
        // the same `path_flag::BOARDS_TRANSPORT` the tile grid writes, popped and
        // pushed back rather than edited in place (`docs/PATHFINDER.md` §7).
        // Both reads are `WorldData::get_tregion@006b52e0`
        // (`do_trade@005ed270:546`–`547`), whose coastal arm answers a
        // `0x100` cell's `region2` on an ocean tile (item 4967: row 26's
        // `2/24` on 3000, the next node a shore cell's water).
        // `Stack<PathData>::peek@0046d890` answers `list[0]` on an empty
        // stack: the popped node again, and the pop before the push then
        // changes nothing.
        let top = self.units[u].path.last().copied().unwrap_or(popped);
        let mine = self.world.tregion_alt(here.tile());
        if self.world.tregion_alt(top.to.tile()) != mine {
            self.units[u].path.pop();
            self.units[u].path.push(PathData {
                flags: top.flags | path_flag::BOARDS_TRANSPORT,
                ..top
            });
        }
        self.economy.caravans[who].slots[v].road.reverse();
    }

    /// The no-road arm of §7.1 (`5ee2ed`..`5ee3d9`): a move to
    /// `UnitType::find_nearby_spot@0061de70`'s spot round `city`, on rings
    /// from `span` to `span + 0xc0`, swept from the caravan's own side of it.
    /// A search that finds none hands back its centre, so the walk is to the
    /// city's own point. The gate is the **spot's** distance from the city
    /// and never the caravan's: one half way has its order too (item 5692).
    fn trade_walk_no_road(&mut self, u: usize, city: usize, span: i32) {
        let c = self.cities.cities[city].pos;
        let here = self.units[u].pos;
        let angle = crate::movement::find_angle(here.x - c.x, here.y - c.y);
        let to = self
            .find_nearby_spot(u, c, span, span + 0xc0, 0, angle, None)
            .unwrap_or(c);
        if crate::world::vector_dist(to.x - c.x, to.y - c.y) > span + 0xc6 {
            return;
        }
        self.add_move_order(
            u,
            to,
            crate::orders::MoveKind::MoveTo,
            QueuePos::First,
            false,
        );
    }

    /// `max(x_size, y_size) · 0x60` of a city's own building type — the
    /// original's `local_38`, half a footprint in world units, and what the
    /// arrival box is measured out from.
    fn city_span(&self, city: usize) -> i32 {
        let b = self.cities.cities[city].building;
        self.buildings[b].ty.map_or(0, |ty| {
            let t = &self.tables.build_types[ty];
            if t.x_size > t.y_size {
                t.x_size * 0x60
            } else {
                t.y_size * 0x60
            }
        })
    }

    /// `City::compute_trade@00739640`: `trade_val` is the sum, over every
    /// route this city is an end of that has **delivered at least once**
    /// and whose other end is still alive, of `trade_value(·) · 16 / 2`
    /// ([`compute_trade_steps`], which the sweep backs).
    ///
    /// It is what a city contributes to its owner's wealth rate on top of
    /// its gatherers (`crate::economy::city_rates`), and a change marks the
    /// leader's economy dirty.
    ///
    /// The original walks the city's own `vans` (`+0x84`, `+0x78` long)
    /// **entry by entry**, which here is [`Sim::city_links`]: a route from a
    /// city to itself is listed twice and pays twice (item 5692,
    /// `docs/CARAVAN.md` §7.2). An end's leader is the city's owner today.
    pub(crate) fn compute_trade(&mut self, city: usize) {
        let was = self.cities.cities[city].trade_val;
        let owner = self.cities.cities[city].owner;
        let end = |c: Option<usize>| match c {
            Some(c) => (c as i32, self.cities.cities[c].owner as i32),
            None => (-1, 0),
        };
        let routes: Vec<TradeRoute> = self
            .city_links(city)
            .into_iter()
            .map(|(k, w)| &self.economy.caravans[w as usize].slots[k as usize])
            .map(|van| TradeRoute {
                delivered: van.delivered,
                a: end(van.city_a),
                b: end(van.city_b),
            })
            .collect();
        let val = compute_trade_steps(
            owner as i32,
            routes,
            |c, _| self.cities.cities[c as usize].alive,
            |e, o| self.trade_value(e.0 as usize, o.0 as usize),
        );
        let val = i32::from(val);
        self.cities.cities[city].trade_val = val;
        if was != val {
            self.economy_changed(owner);
        }
    }

    /// `City::new_caravan@00739750`: the **one-off** a leader is paid the
    /// first time one of its caravans reaches this city from a given
    /// partner.
    ///
    /// `traded_with[who]` is a bit per partner city, so the bonus is paid
    /// once per (city, leader, partner). The amount is the leader's
    /// **Commerce** level plus one, times ten — times **twenty** when the
    /// leader is not this city's owner — and it lands in wealth.
    ///
    /// Commerce, not Civic: `00739799`–`0073979f` load
    /// `LeaderDataEncrypt +0xf0`, and `epoch` opens at `+0xe8`, so the
    /// level is `epoch[2]` (`docs/CARAVAN.md` §7.3, item 573).
    ///
    /// **The bit is the partner's index in its owner's cities** (item
    /// 4229): `Unit::do_trade@005ed270:479, 637` pass the partner
    /// building's `BuildData +0x72` (`city`), the index `cities.lists[who]`
    /// is read at, never a number across leaders. On run1585's 4030, city
    /// 0's `traded_with[1]` reads 2 (leader 1's city 1) where the crate's
    /// global index made it 4.
    ///
    /// SEAM: the feedback line and its sound are the console player's only.
    fn city_new_caravan(&mut self, city: usize, who: Player, partner: usize) {
        let w = who as usize;
        let Some(bit) = u32::try_from(self.city_index_in_owner(partner))
            .ok()
            .filter(|b| *b < 32)
        else {
            return;
        };
        let mask = 1u32 << bit;
        if self.cities.cities[city].traded_with[w] & mask != 0 {
            return;
        }
        self.cities.cities[city].traded_with[w] |= mask;
        let level = self.tech[w].epoch[crate::tech::Line::Commerce.index()] + 1;
        let pay = if who == self.cities.cities[city].owner {
            level * 10
        } else {
            level * 20
        };
        self.economy.ledgers[w].bucket[crate::economy::Resource::Wealth as usize] += pay;
    }

    /// `BuildData +0x72` of city `c`'s centre: its index in its owner's
    /// list, dead slots counted, as `cities.lists[who]` keeps them (the
    /// same count `LocationView::bd_city` makes).
    pub(crate) fn city_index_in_owner(&self, c: usize) -> usize {
        let owner = self.cities.cities[c].owner;
        self.cities.cities[..c]
            .iter()
            .filter(|x| x.owner == owner)
            .count()
    }

    /// Rewrite the current order's body in place.
    fn set_trade_order(&mut self, u: usize, ord: TradeOrder) {
        if let Some(o) = self.units[u].orders.front_mut() {
            o.body = Body::Trade(ord);
        }
    }

    /// §4's selection loop: over every leader that is an ally and every one
    /// of its cities, the best `Caravan::trade_value`, quadrupled when the
    /// home city is the caravan owner's own.
    fn pick_trade_partner(&mut self, u: usize, home: usize) -> Option<usize> {
        let who = self.units[u].owner;
        let home_at = self.world.tregion_alt(self.cities.cities[home].pos.tile());
        let transport = self.unit_can_transport(u);
        let mine = self.cities.cities[home].owner == who;
        // `005ed544`..`005ed566`: another leader's cities enter only when
        // I `has_preq(BASE_BONUSTYPES)` and the home city is my own
        // (`docs/CARAVAN.md` §4); my own enter whatever the home.
        let foreign_open = mine && self.ally_caravan_preq_held(who);
        let mut best: Option<(usize, i32)> = None;
        // **Leader by leader, each leader's cities in its own list**
        // (`005ed4c0`..`005ed6c0`: the outer loop steps `leaders.list` by
        // `0x6eec` from leader 0, the inner one the leader's `num_cities`
        // at `+0x408`), keeping the first strict maximum (`local_40 <
        // iVar8`). The global city array mixes owners, so on a tie the walk
        // order is the answer: row 60 of the nineteenth at 5814, who=7's
        // Caravan `7/2319` (TI 59) homed on who=7's city 3, two partners at
        // one value, who=5's city 1 ahead of who=7's city 0 (item 5135).
        let mut order: Vec<usize> = (0..self.cities.cities.len()).collect();
        order.sort_by_key(|&c| self.cities.cities[c].owner);
        for other in order {
            if other == home || !self.trade_pair_free(who, home, other) {
                continue;
            }
            if self.cities.cities[other].owner != who && !foreign_open {
                continue;
            }
            // **The cross-region arm** (`docs/CARAVAN.md` §11, the
            // `get_tregion` returning at `005ed631`): a partner in another
            // region than the **home city's** is admitted when the caravan
            // `can_transport`. East Indies' London and
            // Newcastle are regions 11 and 5, and the AI's caravan crosses.
            if self.world.tregion_alt(self.cities.cities[other].pos.tile()) != home_at && !transport
            {
                continue;
            }
            // `5ed65a`: the caravan's own home goes in `ecx`/`edx` when the
            // home is its owner's, and the partner does otherwise — the end
            // whose leader the bonuses ask.
            let v = if mine {
                self.trade_value(home, other) << 2
            } else {
                self.trade_value(other, home)
            };
            if best.is_none_or(|(_, bv)| bv < v) {
                best = Some((other, v));
            }
        }
        best.map(|(c, _)| c)
    }

    /// `has_preq(BASE_BONUSTYPES)`: the first bonus row's one prerequisite
    /// (Trade in the shipped file), held as a technology; a tree that does
    /// not name it grants it, as [`Sim::colonize_preq_held`] does.
    pub(crate) fn ally_caravan_preq_held(&self, who: Player) -> bool {
        match self.tables.tech_tree.roles.ally_caravan_preq {
            Some(t) => {
                self.tables
                    .tech_tree
                    .has_tech(&self.tables.setup, &self.tech[who as usize], t)
            }
            None => true,
        }
    }

    /// `Caravan::trade_value@0073d9d0`: the two cities' trade values, scaled
    /// by the distance band, by half again for a foreign partner, and by the
    /// two bonuses.
    ///
    /// `a` is the end the original passes in `ecx`/`edx` — a register pair
    /// the decompiler drops — and its **owner** is the leader both bonuses
    /// ask. Everything before them is symmetric in the two ends.
    pub(crate) fn trade_value(&self, a: usize, b: usize) -> i32 {
        // The two bonuses ask `a`'s owner: the caravans' nation power
        // (`has_tribe_bonus(0x15)`), then the Spice rare (`rare` or
        // `rare_conquest`, bit 6) — Great Sahara's who=1 holds Spice, and
        // its two cities' routes went 22 → 26 on 14660 (`docs/CARAVAN.md`
        // §4).
        let lead = self.cities.cities[a].owner;
        trade_value_steps(
            (self.cities.cities[a].pos, self.cities.cities[b].pos),
            lead != self.cities.cities[b].owner,
            |pa, pb| self.trade_distance(pa, pb),
            |end_a| self.city_trade_value(if end_a { a } else { b }),
            |bonus| {
                self.tables.tech_tree.has_tribe_bonus(
                    &self.tables.setup,
                    &self.tech[lead as usize],
                    bonus,
                )
            },
            self.has_rare(lead, crate::economy::SPICE),
            (
                self.tables.tuning.indians_caravan,
                self.tables.tuning.spice_caravan_income,
            ),
        )
    }

    /// `Caravan::distance@0073d300`: a band, not a distance — 0 under a
    /// quarter of the map's width, 1 under a half, 2 under four fifths, 3
    /// beyond.
    ///
    /// **The distance is in cells, not world units**, and the width it is
    /// compared against is `WorldData::xs` — the same grid.
    /// `Caravan::trade_value@0073d9d0` hands `distance` four
    /// `div_3_table[coord >> 8]` values, which is `floor(floor(x / 256) / 3)`
    /// — this crate's [`Pos::cell`](crate::world::Pos::cell), one coordinate
    /// at a time, the same double floor `produce_building`'s builder
    /// distance takes (`docs/AI.md` §2.20). Measuring the world-unit
    /// distance instead put every pair in band 3 and doubled every trade
    /// route's value (`docs/CARAVAN.md` §3.1).
    fn trade_distance(&self, pa: crate::world::Cell, pb: crate::world::Cell) -> i32 {
        let d = crate::world::vector_dist(pa.x - pb.x, pa.y - pb.y);
        distance_band(d, self.world.width())
    } // twin of Caravan::distance

    /// `CityData::get_trade_value@007363f0`: the city's building count, plus
    /// two for a Large City and four for a Major City or better.
    ///
    /// The count is `CityData::num_buildings@00738190` — the whole chain
    /// **including the city building itself**, and only its *finished*
    /// members — not the member list's length. A city of nine buildings
    /// scored eight (`docs/CARAVAN.md` §3.1).
    fn city_trade_value(&self, c: usize) -> i32 {
        let n = self.num_buildings(c);
        let Some(ty) = self.buildings[self.cities.cities[c].building].ty else {
            return n;
        };
        // `TOWN` (0x19f) is the Large City; `METROPOLIS` (0x1a0) and
        // `FORBIDDENCITY` (0x213) are the two that score four.
        if self.tables.build_types[ty].ident == crate::cities::build::Ident::Town {
            return n + 2;
        }
        if matches!(
            self.tables.build_types[ty].ident,
            crate::cities::build::Ident::Metropolis | crate::cities::build::Ident::ForbiddenCity
        ) {
            return n + 4;
        }
        n
    } // twin of CityData::get_trade_value

    // ------------------------------------------------------------------
    // §5 — `Caravan::build_road@0073db10`
    // ------------------------------------------------------------------

    /// **`build_road`'s gate** (`0073dbb0`–`0073dc5b`): `true` when a parked
    /// search is to be resumed — `making_road` (`+0x20`), no `reset_road`
    /// (`+0x24`) and a search parked (`+0x28`). Otherwise the search starts
    /// over, and when `+0x24` is set or nothing is parked the label
    /// `LAB_0073dbf5` runs `clear_temp_road` and writes `+0x24 = 0` — **the
    /// restart consumes the flag**, so the search it parks is resumed on the
    /// next frame and not thrown away again. This crate cleared the search
    /// and kept the flag from the route's first reset to its next road
    /// (`docs/AI.md` §157).
    fn road_gate(van: &mut Caravan) -> bool {
        if van.making_road && !van.reset_road && van.search.is_some() {
            return true;
        }
        if van.reset_road || van.search.is_none() {
            van.search = None;
            van.making_road = false;
            van.reset_road = false;
        }
        false
    } // absorbs PathFinder::find_road_restore

    /// One frame's worth of the route's road plan.
    ///
    /// Returns the original's own answer: 1 when the road was laid, 0 when
    /// there was nothing to plan, −1 when the budget stopped the search and
    /// it wants another frame.
    pub(crate) fn caravan_build_road(&mut self, who: Player, v: usize) -> i32 {
        let w = who as usize;
        self.economy.caravans[w].slots[v].road.clear();
        let (Some(a), Some(b)) = (
            self.economy.caravans[w].slots[v].city_a,
            self.economy.caravans[w].slots[v].city_b,
        ) else {
            self.clear_temp_road(who, v);
            return 0;
        };
        if !self.cities.cities[a].alive || !self.cities.cities[b].alive {
            self.clear_temp_road(who, v);
            return 0;
        }
        let ends = (
            self.cities.cities[a].building,
            self.cities.cities[b].building,
        );
        // The three-way gate at `build_road`'s head: a parked search that
        // nothing has invalidated is **resumed**; anything else starts over,
        // and `clear_temp_road` throws the parked one away.
        let resume = Self::road_gate(&mut self.economy.caravans[w].slots[v]);
        let mut st = if resume {
            let van = &mut self.economy.caravans[w].slots[v];
            // `astar_caravan_road@00685990` writes `+0x20 = 0` as it takes
            // the parked search up, and 1 again only where its budget stops
            // it: behind the answer 0 it stays 0, and only a caravan killed
            // asks again ([`Sim::caravan_killed`]; item 5692,
            // `docs/CARAVAN.md` §7.1).
            van.making_road = false;
            van.search.take().expect("the parked search")
        } else {
            let Some(st) = self.start_road(ends.0, ends.1) else {
                return -1;
            };
            // `find_road@00688a40:99`, `:104`: a fresh search pushes its two
            // ends onto the cleared road stack before the search pops them.
            road_grow(&mut self.economy.caravans[w].slots[v].road_size, 2);
            st
        };
        // `find_road@00688a40+0x2ac` sets `pathfinder+0x98` from the
        // caravan **unit** — `UnitData::can_transport` — so a route whose
        // caravan may auto-transport prices ocean tiles instead of refusing
        // them (`docs/CARAVAN.md` §5.1).
        let can_transport = self.economy.caravans[w].slots[v]
            .unit
            .is_some_and(|u| self.unit_can_transport(u));
        match self.step_road_caravan(&mut st, ends, can_transport) {
            RoadPlan::Budget => {
                let van = &mut self.economy.caravans[w].slots[v];
                van.search = Some(st);
                van.making_road = true;
                -1
            }
            RoadPlan::None => {
                self.economy.caravans[w].slots[v].road.clear();
                0
            }
            RoadPlan::Road(nodes) => {
                // `astar_caravan_road@00685990:329` pushes the answer onto
                // the road stack; `build_road`'s push-back keeps fewer.
                road_grow(
                    &mut self.economy.caravans[w].slots[v].road_size,
                    nodes.len(),
                );
                let road = self.lay_caravan_road(&nodes);
                let van = &mut self.economy.caravans[w].slots[v];
                van.road = road;
                van.reset_road = false;
                van.making_road = false;
                van.search = None;
                // `Caravans::reset_paths@0073e060`: the map just changed, so
                // every other leader's part-planned route starts again.
                self.caravans_reset_paths();
                1
            }
        }
    }

    /// `Caravan::build_road@0073db10:82` — the loop that turns the search's
    /// answer into the route's own stack, and the only place a trade road
    /// is written to the map.
    ///
    /// It walks the search's stack **from the top down**, which is the
    /// near-*start* end first, into a scratch stack that is then popped
    /// back on — so the orientation survives and the decisions inside are
    /// made in walking order.
    ///
    /// Two things happen per node. A node on **open water** lays nothing
    /// and is *sampled*: the first of a run is kept with a tolerance of
    /// `0x180` and sets a countdown of four, and the next four are dropped
    /// outright — unless fewer than five nodes have been written or fewer
    /// than five are left, at the two ends, where every one is kept.
    /// Everything else lays a road tile and takes [`path_flag::ROAD_LAID`]. Both
    /// ends of what survives take [`path_flag::FINAL`].
    ///
    /// The tolerance is the search's own `0x60` (`astar_caravan_road`
    /// `+0x9a6`) everywhere else.
    fn lay_caravan_road(&mut self, nodes: &[Pos]) -> Vec<PathData> {
        let mut out: Vec<PathData> = Vec::with_capacity(nodes.len());
        let mut run: i32 = 0;
        for i in (0..nodes.len()).rev() {
            let p = nodes[i];
            let t = p.tile();
            let mut e = PathData {
                to: p,
                tolerance: 0x60,
                flags: 0,
            };
            if self.world.tile_mask(t) & crate::world::tile::SURFACE
                == crate::world::tile::SURFACE_OCEAN
            {
                if run != 0 && i >= 5 && out.len() >= 5 {
                    run -= 1;
                    continue;
                }
                run = 4;
                e.tolerance = 0x180;
            } else {
                // `World::set_road_at(x, y, 1, 1, 0)` (`build_road:124`):
                // the fourth argument makes the element's count a
                // `pending_camel_steps` and runs `add_roads(1)`, whose
                // `set_diags` tail counts its corners the same way (item
                // 3287, `docs/ROADS.md` §12).
                self.world_set_road_at(t, true, 1, 0);
                e.flags |= path_flag::ROAD_LAID;
                run = 0;
            }
            if out.is_empty() || i == 0 {
                e.flags |= path_flag::FINAL;
            }
            out.push(e);
        }
        out.reverse();
        out
    }

    /// **`Unit::do_move@005f7b30:437`–`478` — a caravan taking a waypoint
    /// its road was laid on** (`docs/CARAVAN.md` §10). With the unit's
    /// action a `TRADE_ROUTE` and the new waypoint flagged
    /// [`path_flag::ROAD_LAID`], a tile that is no longer road (`mask & 0x30 !=
    /// 0x10`) and is built on or blocked — `WorldData::is_built_at@0046f880`
    /// is `(mask & 3) == 3 || mask & 0x80`, and `mask & 0x4000` beside it —
    /// has the route **verified** and every waypoint of the unit's own path
    /// loses the flag, so the walk asks once.
    ///
    /// SEAM: `TerrainOut::caravan_step`, called first on any tile that is
    /// not open water, is the renderer's wheel ruts and nothing else.
    pub(crate) fn caravan_road_step(&mut self, u: usize, at: Pos) {
        use crate::world::tile;
        let m = self.world.tile_mask(at.tile());
        if m & tile::SURFACE == tile::SURFACE_ROAD {
            return;
        }
        let built = m & tile::OBJECT == tile::OBJECT_BUILDING || m & tile::PLACED != 0;
        if !built && m & tile::BLOCKED == 0 {
            return;
        }
        if let Some(v) = self.units[u].caravan {
            self.caravan_verify_road(self.units[u].owner, v);
        }
        for p in self.units[u].path.iter_mut() {
            p.flags &= !path_flag::ROAD_LAID;
        }
    }

    /// `Caravans::new_danger` and `Caravan::restart_trade_route`.
    /// A killing blow on a linked land caravan warns friendly routes when
    /// the ground is unfriendly or the dealer is a building (CARAVAN §10.4).
    pub(crate) fn caravan_killed(&mut self, u: usize, by_building: bool) {
        let unit = &self.units[u];
        let Some(slot) = unit.caravan else { return };
        let who = unit.owner;
        let at = unit.pos;
        let van = &self.economy.caravans[who as usize].slots[slot];
        if !self.is_captain(u)
            || !van.alive
            || !van.linked
            || !unit.ty.is_some_and(|ty| {
                let ty = &self.tables.unit_types[ty];
                ty.kind.domain == crate::territory::attrition::Domain::Land
                    && ty.cols.flag2(crate::ai::ai_load::uflags2::FLAG2_CARAVAN)
            })
        {
            return;
        }
        if !by_building
            && self
                .world
                .owner_at(at)
                .player()
                .is_some_and(|owner| self.is_ally(who, owner))
        {
            return;
        }
        for owner in 0..self.territory.players.len() as Player {
            if self.leaders.defeated[owner as usize] || !self.is_ally(owner, who) {
                continue;
            }
            for slot in 0..self.economy.caravans[owner as usize].mark {
                let van = &self.economy.caravans[owner as usize].slots[slot];
                if !van.alive || !van.linked {
                    continue;
                }
                if van.making_road
                    || van.road.is_empty()
                    || van
                        .road
                        .iter()
                        .any(|p| crate::world::vector_dist(p.to.x - at.x, p.to.y - at.y) <= 0x600)
                {
                    let unit = van.unit;
                    self.clear_temp_road(owner, slot);
                    let van = &mut self.economy.caravans[owner as usize].slots[slot];
                    van.road.clear();
                    van.delivered = false;
                    // The dying caravan is still allocated until Unit::close.
                    if let Some(other) = unit
                        && (other == u || self.units[other].alive())
                    {
                        self.repath(other);
                        self.caravan_build_road(owner, slot);
                    }
                }
            }
        }
    }

    /// `Caravan::verify_road@0073d950`: the first tile of the route's own
    /// road stack that is built on — `(mask & 3) == 3` or `mask & 0x80`,
    /// `is_built_at`'s test read off the mask's low byte — starts the road
    /// over (`build_road`, a fresh search: nothing is parked). A route
    /// whose every tile is clear is left alone.
    fn caravan_verify_road(&mut self, who: Player, v: usize) {
        use crate::world::tile;
        let hit = self.economy.caravans[who as usize].slots[v]
            .road
            .iter()
            .any(|p| {
                let m = self.world.tile_mask(p.to.tile());
                m & tile::PLACED != 0 || m & tile::OBJECT == tile::OBJECT_BUILDING
            });
        if hit {
            self.caravan_build_road(who, v);
        }
    } // twin of Caravan::verify_road

    /// `Caravan::clear_temp_road@0073de80`: the parked search is freed and
    /// `making_road` cleared with it.
    fn clear_temp_road(&mut self, who: Player, v: usize) {
        let van = &mut self.economy.caravans[who as usize].slots[v];
        van.search = None;
        van.making_road = false;
    }

    /// `Caravans::reset_paths@0073e060`: every alive route of every leader
    /// that is mid-search is told to start again.
    fn caravans_reset_paths(&mut self) {
        for l in &mut self.economy.caravans {
            for v in &mut l.slots {
                if v.alive && v.making_road {
                    v.reset_road = true;
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // §6 — `Unit::work@0060d180`'s caravan block
    // ------------------------------------------------------------------

    /// The retry, ahead of the order dispatch: a caravan whose route is
    /// linked and whose current action is still a `TRADE_ROUTE` runs another
    /// frame of `build_road` while one is parked; anything else ends the
    /// route.
    pub(crate) fn caravan_work(&mut self, u: usize) {
        let Some(v) = self.units[u].caravan else {
            return;
        };
        let who = self.units[u].owner;
        if !self.economy.caravans[who as usize].slots[v].linked {
            return;
        }
        if self.order_type(u) == index::CAST_SPELL {
            return;
        }
        // The test is on the **action**, not the current order: while the
        // road is unfinished the caravan is walking, so a plain move is
        // current and the `TRADE_ROUTE` sits behind it as the intent.
        let is_trade = self
            .action_of(u)
            .is_some_and(|i| self.units[u].orders[i].index() == index::TRADE_ROUTE);
        if !is_trade {
            self.end_trade_route(u);
            return;
        }
        if self.economy.caravans[who as usize].slots[v].making_road {
            self.caravan_build_road(who, v);
        }
        // SEAM: `work@0060d180:114`'s tail — when the *current* order is
        // not a `TRADE_ROUTE` the original also tests the one before the
        // list's last and ends the route if that is not one either. It
        // cannot fire while the only two orders are this pair.
    }

    /// `City::close@00737550:191`–`:205`'s last arm for city `c` (item
    /// 4463; called from [`Sim::close_city`]'s tail, after `lost_a_city`).
    pub(crate) fn close_city_caravans(&mut self, c: usize) {
        // `City::close@00737550:191`–`:205`, its last arm: every caravan
        // linked to the closed city (`vans`, `+0x78` long) whose slot and
        // unit are alive is `Unit::repath`ed, which pops the walk it is on
        // until the `TRADE_ROUTE` heads its list; `do_trade` then finds
        // the home closed and the order dies (item 4463: run1724's 3887,
        // the Inca capital taken, its caravan holding no order on 3888).
        for (k, w) in self.city_links(c) {
            let van = &self.economy.caravans[w as usize].slots[k as usize];
            if let Some(u) = van.unit.filter(|_| van.alive)
                && self.units[u].alive()
            {
                self.repath(u);
            }
        }
    }

    /// `Unit::end_trade_route@005e3bd0`: the route is given up — the pair
    /// forgotten, the plan and any parked search with it.
    pub fn end_trade_route(&mut self, u: usize) {
        // `005e3bd0:18`: `unit_masks & 0x200` cleared first (item 4234).
        self.units[u].trade_unloaded = false;
        let Some(v) = self.units[u].caravan else {
            return;
        };
        let who = self.units[u].owner;
        self.clear_temp_road(who, v);
        let van = &mut self.economy.caravans[who as usize].slots[v];
        van.road.clear();
        van.linked = false;
        van.delivered = false;
        van.city_a = None;
        van.city_b = None;
        van.reset_road = false;
        // `005e3bd0:31`–`:85`, when the action is the `TRADE_ROUTE` (item
        // 4463): its `loaded` (`+0x20`) cleared, and each end whose
        // building is an active build in a live city lets the link go
        // (`Array<CaravanLink>::remove`) and recounts its trade
        // (`City::compute_trade`). An end that has closed — a captured
        // city's old record — is skipped. This crate's links are the
        // slot's `city_a`/`city_b`, cleared above, so the recount is what
        // is left to do.
        let Some(i) = self.action_of(u) else {
            return;
        };
        let Body::Trade(mut ord) = self.units[u].orders[i].body else {
            return;
        };
        ord.loaded = false;
        self.units[u].orders[i].body = Body::Trade(ord);
        let ends = [(Some(ord.home), None), (ord.dest, ord.far)];
        for (c, far) in ends.into_iter().filter_map(|(c, b)| Some((c?, b))) {
            let b = far.unwrap_or(self.cities.cities[c].building);
            if self.cities.cities[c].alive && self.buildings[b].alive && self.buildings[b].active {
                self.compute_trade(c);
            }
        }
    }
}

/// §7.1's smoothing pass, in place: every node past the first is displaced
/// a third of the step that reaches it, **turned a quarter turn** — `+dy/3`
/// on x and `−dx/3` on y — so the caravan walks beside its road rather than
/// down the middle of it. A step longer than `0xc0` on either axis, which
/// is what a sampled water run leaves, is left alone.
///
/// Both deltas are measured against the previous node **before** it was
/// displaced, so the offsets do not compound.
fn offset_road(path: &mut [PathData]) {
    let Some(first) = path.first().map(|p| p.to) else {
        return;
    };
    let mut prev = first;
    for e in path.iter_mut().skip(1) {
        let here = e.to;
        let (dx, dy) = (here.x - prev.x, here.y - prev.y);
        prev = here;
        if dx.abs() > 0xc0 || dy.abs() > 0xc0 {
            continue;
        }
        e.to.x += dy / 3;
        e.to.y -= dx / 3;
    }
}

/// `Caravan::distance@0073d300`'s band of a cell distance `d` against the
/// map's width `w` (`WorldData::xs`): every quotient truncates toward zero
/// and `w * 4` wraps, as the original's `cdq`/`sar` and `imul` do — swept
/// against the emulated original on any `i32` pair (item 2181).
/// `Caravan::trade_value@0073d9d0`'s arithmetic, its callees handed in: the
/// distance band of the two ends' cells (`a`'s first, as the original pushes
/// `distance`'s four `div_3_table[coord >> 8]` words), the two cities'
/// trade values (`a`'s asked first, `true`), the leader's nation power
/// (`has_tribe_bonus(0x15)`, asked every time) and its Spice; `foreign` is
/// the two ends' leaders differing (`0073da78`), `pct` the constants'
/// `indians_caravan` (`+0x890`) and `spice_caravan_income` (`+0x8f0`).
///
/// The products are the original's 32-bit `imul`s (`0073da69`, `0073dab4`,
/// `0073daec`), so they wrap as its do; every division truncates toward
/// zero, as its reciprocal multiplies and `cdq`/`sar` do.
pub(crate) fn trade_value_steps(
    (a, b): (Pos, Pos),
    foreign: bool,
    band: impl FnOnce(crate::world::Cell, crate::world::Cell) -> i32,
    mut city: impl FnMut(bool) -> i32,
    tribe: impl FnOnce(usize) -> bool,
    spice: bool,
    pct: (i32, i32),
) -> i32 {
    let d = band(a.cell(), b.cell());
    let ta = city(true);
    let mut v = ta.wrapping_add(city(false));
    if d != 0 {
        v = d.wrapping_add(3).wrapping_mul(v) / 3;
    }
    if foreign {
        v = v.wrapping_mul(3) / 2;
    }
    if tribe(0x15) {
        v = pct.0.wrapping_add(100).wrapping_mul(v) / 100;
    }
    if spice {
        v = pct.1.wrapping_add(100).wrapping_mul(v) / 100;
    }
    v
}

pub(crate) fn distance_band(d: i32, w: i32) -> i32 {
    if d < w / 4 {
        return 0;
    }
    if d < w / 2 {
        return 1;
    }
    2 + i32::from(w.wrapping_mul(4) / 5 <= d)
}

/// One route as `City::compute_trade@00739640` reads it: the delivered bit
/// (`caravan_flags & 4`, `+0xc`) and each end as `(index, leader)` —
/// `city2`/`whom` (`+0x0`, `+0x2`) and `city3`/`whose` (`+0x4`, `+0x6`), a
/// negative index an empty end.
#[derive(Clone, Copy, Debug)]
pub(crate) struct TradeRoute {
    pub delivered: bool,
    pub a: (i32, i32),
    pub b: (i32, i32),
}

/// `City::compute_trade@00739640`'s sum over `routes`, the city's own: a
/// route counts when it has delivered (`00739690`), both ends are set
/// (`0073969d`, `007396a6`) and both are alive (`+0x4 & 1`, `007396d5`,
/// `007396ee`, the first end first). `value(e, o)` is
/// `Caravan::trade_value` with `e` in `ecx`/`edx` and `o` pushed — `e` the
/// first end when its leader is `owner`, the city's, and the second end
/// otherwise (`007396f4`–`00739709`). Each value goes in `· 16 / 2`, a
/// signed halving (`00739710`–`00739719`), and the sum is the original's
/// **16-bit** `trade_val` (`addw` at `0073971b`), wrapping.
pub(crate) fn compute_trade_steps(
    owner: i32,
    routes: impl IntoIterator<Item = TradeRoute>,
    mut alive: impl FnMut(i32, i32) -> bool,
    mut value: impl FnMut((i32, i32), (i32, i32)) -> i32,
) -> i16 {
    let mut sum: i16 = 0;
    for r in routes {
        if !r.delivered || r.a.0 < 0 || r.b.0 < 0 {
            continue;
        }
        if !alive(r.a.0, r.a.1) || !alive(r.b.0, r.b.1) {
            continue;
        }
        let (e, o) = if r.a.1 == owner {
            (r.a, r.b)
        } else {
            (r.b, r.a)
        };
        let v = value(e, o).wrapping_shl(4) / 2;
        sum = sum.wrapping_add(v as i16);
    }
    sum
}

#[cfg(test)]
mod tests;
