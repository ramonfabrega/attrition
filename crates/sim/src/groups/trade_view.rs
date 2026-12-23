//! **`Group::action_trade@00701cc0`'s steps** (item 3381): a group's trade
//! order over a trade building, as a pure walk over a [`TradeView`]. The
//! swept steps read the world only through the view, so the sweep's port is
//! a view over the emulated original's windows (`docs/ORDERS.md` §29).
//!
//! The control flow is the original's, call for call: every leaf is one
//! virtual call, one direct callee or one inline read of the listing, asked
//! in the order the listing asks it, which is what the sweep holds. `p` is a
//! player and `o`/`u` an index in that player's `objects`/`units` array; the
//! original indexes both arrays by one object index. `who` is the building's
//! player (the command's second argument), `p` the group's own. The head is
//! the garrison order's, instruction for instruction
//! ([`crate::groups::garrison_view::garrison_head`]).
//!
//! [`SimTrade`] is the view over this crate's simulation, and
//! [`crate::Sim::group_action_trade`] the entry (item 5499,
//! `docs/CLIENT_INPUT.md` §110.5), which `finish_insert` calls too for a
//! route behind an inserted order (item 5516).

pub use crate::groups::garrison_view::{GarrisonHead, garrison_head};

/// `GroupData::count`'s first argument: `COUNT_TYPE`.
pub use crate::ids::count::COUNT_TYPE;
/// The caravan's type (`0x3b`).
pub const TYPE_CARAVAN: i32 = 0x3b;
/// The second type a group may trade with (`0x13e`), which also asks the
/// unit's coast test.
pub const TYPE_TRADE_SHIP: i32 = 0x13e;

/// What `Group::action_trade` asks of the group, the world and the objects.
pub trait TradeView: GarrisonHead {
    /// `Group::set_up_insert(&list)`: the `QUEUE_FIRST` re-entry's start.
    fn set_up_insert(&mut self);
    /// `Group::action_halt(0)`.
    fn action_halt(&mut self);
    /// `Group::finish_insert(&list)`.
    fn finish_insert(&mut self);
    /// The local order list's `clear`.
    fn list_clear(&mut self);
    /// `this + 0x10 = -1`: the group's formation is forgotten.
    fn set_form(&mut self);

    /// `objects[p][o]`'s slot `+0xc`.
    fn obj_slot0c(&mut self, p: i32, o: i32) -> bool;
    /// `objects[p][o]`'s slot `+0x4c`.
    fn obj_slot4c(&mut self, p: i32, o: i32) -> bool;
    /// Slot `+0xb0`, then the data's `is_trade` (slot `+0x24`, or
    /// `WallData::is_trade` inline: `is(0x19e, 0)`).
    fn data_is_trade(&mut self, p: i32, o: i32) -> bool;
    /// `GroupData::count(kind, ty, 0)`, `kind` [`COUNT_TYPE`].
    fn count_type(&mut self, kind: i32, ty: i32) -> i32;
    /// `[this + 0xc]`.
    fn count(&self) -> i32;
    /// The short `i` of the group's array at `+0x8cc`.
    fn member(&self, i: i32) -> i32;
    /// The building's tile region: `WorldData::get_tregion` of the
    /// `div_3_table` lookups of its position (the first call site).
    fn target_tregion(&mut self, p: i32, o: i32) -> i32;
    /// The same for the member `m` of the group's own player (the loop's
    /// call site).
    fn member_tregion(&mut self, p: i32, m: i32) -> i32;
    /// `objects[p][o]`'s slot `+8`.
    fn obj_alive(&mut self, p: i32, o: i32) -> bool;
    /// `objects[p][o]`'s slot `+0xbc`.
    fn obj_bc(&mut self, p: i32, o: i32) -> bool;
    /// `objects[p][o]`'s slot `+0x24`: the building trades by land.
    fn obj_is_trade(&mut self, p: i32, o: i32) -> bool;
    /// `objects[p][o]`'s slot `+0x28`: the building trades by sea.
    fn obj_is_sea_trade(&mut self, p: i32, o: i32) -> bool;
    /// `units[p][u]`'s slot `+0xd0` (`UnitData::is_caravan`).
    fn unit_is_caravan(&mut self, p: i32, u: i32) -> bool;
    /// `units[p][u]`'s `is(0x13e, 0)`.
    fn unit_is_ship(&mut self, p: i32, u: i32) -> bool;
    /// `Region::is_coast(regions[unit_region], target_region)`.
    fn is_coast(&mut self, unit_region: i32, target_region: i32) -> bool;
    /// `Unit::add_trade_order(b, who, c, d, queue, 1)`, queue in the
    /// original's numbering (`QUEUE_FIRST` 0, `QUEUE_LAST` 1, `QUEUE_NEW` 2).
    fn add_trade_order(&mut self, p: i32, u: i32, args: [i32; 4], queue: i32);
}

/// `Group::action_trade(b, who, c, d, queue)`: `b` the building's index in
/// `who`'s objects, `queue` in the original's numbering.
pub fn action_trade_steps<V: TradeView>(v: &mut V, b: i32, who: i32, c: i32, d: i32, queue: i32) {
    garrison_head(v);
    if !v.obj_slot0c(who, b) || !v.obj_slot4c(who, b) || !v.data_is_trade(who, b) {
        return;
    }
    if v.count_type(COUNT_TYPE, TYPE_CARAVAN) == 0 && v.count_type(COUNT_TYPE, TYPE_TRADE_SHIP) == 0
    {
        return;
    }
    if queue == 0 {
        // The insert dance: the group halts, takes the trade at `QUEUE_NEW`
        // and re-issues what it was doing (`finish_insert`).
        v.set_up_insert();
        v.action_halt();
        action_trade_steps(v, b, who, c, d, 2);
        v.finish_insert();
        v.list_clear();
        return;
    }
    v.set_form();
    let p = v.who() & 0xff;
    let target = v.target_tregion(who, b);
    if v.count() <= 0 {
        return;
    }
    let mut i = 0;
    loop {
        let m = v.member(i);
        trade_member(v, p, m, [b, who, c, d], queue, target);
        i += 1;
        if i >= v.count() {
            break;
        }
    }
}

/// One member of the walk: the listing's body from `00701f10` to
/// `0070209a`.
fn trade_member<V: TradeView>(v: &mut V, p: i32, m: i32, args: [i32; 4], queue: i32, target: i32) {
    if !v.obj_alive(p, m) || !v.obj_bc(p, m) {
        return;
    }
    let region = v.member_tregion(p, m);
    let [b, who, ..] = args;
    if v.obj_is_trade(who, b) {
        // A land trade building takes a caravan.
        if !v.unit_is_caravan(p, m) {
            return;
        }
    } else if v.obj_is_sea_trade(who, b) {
        // A sea one takes the other type, and only from the coast.
        if !v.unit_is_ship(p, m) || !v.is_coast(region, target) {
            return;
        }
    }
    // Neither: any member goes (`00702064`).
    let q = if queue == 1 { 1 } else { 2 };
    v.add_trade_order(p, m, args, q);
}

/// This crate's [`TradeView`]: a member is a unit index and the trade
/// building a building index, told apart by the method that asks.
/// `is_trade` is `is(0x19e, 0)`, the City's lineage
/// (`WallData::is_trade@006424e0`), and `is_sea_trade` the Dock's
/// (`@004722f0`, `is(0x1b0, 0)`). **The head asks `is_trade` of the
/// building** (`00701dd3`), so a Dock is refused before the walk and its
/// `is_sea_trade` arm is dead: only a caravan is ever sent.
///
/// SEAM: the scenario's ignore-orders sweep and the group's refresh.
struct SimTrade<'a> {
    sim: &'a mut crate::Sim,
    g: &'a crate::groups::group::Group,
    insert: Option<crate::groups::group::Insert>,
}

impl SimTrade<'_> {
    fn city(&self, o: i32) -> Option<usize> {
        let b = usize::try_from(o).ok()?;
        let c = self.sim.buildings.get(b)?.city?;
        self.sim.building_is_city(b).then_some(c)
    }
}

impl GarrisonHead for SimTrade<'_> {
    fn who(&self) -> i32 {
        i32::from(self.g.who)
    }
    fn ignore_orders(&self) -> bool {
        false
    }
    fn ignoring_count(&self, _who: i32) -> i32 {
        0
    }
    fn ignoring_at(&self, _who: i32, _i: i32) -> i32 {
        -1
    }
    fn drop_ignored(&mut self, _o: i32, _who: i32) {}
    fn refresh(&mut self) {}
}

impl TradeView for SimTrade<'_> {
    fn set_up_insert(&mut self) {
        self.insert = Some(self.sim.group_set_up_insert(self.g));
    }
    fn action_halt(&mut self) {
        self.sim.group_action_halt(self.g, 0);
    }
    fn finish_insert(&mut self) {
        if let Some(i) = self.insert.take() {
            self.sim.group_finish_insert(self.g, i);
        }
    }
    fn list_clear(&mut self) {}
    fn set_form(&mut self) {
        if let Some(st) = self.sim.gstate_mut(self.g) {
            st.form = -1;
        }
    }
    fn obj_slot0c(&mut self, _p: i32, o: i32) -> bool {
        self.sim.buildings[o as usize].alive
    }
    /// `WallData::is_active@00472350`, `flags & 4`: construction finished.
    fn obj_slot4c(&mut self, _p: i32, o: i32) -> bool {
        self.sim.buildings[o as usize].active
    }
    fn data_is_trade(&mut self, _p: i32, o: i32) -> bool {
        self.city(o).is_some()
    }
    fn count_type(&mut self, _kind: i32, ty: i32) -> i32 {
        let t = ty as crate::tech::TypeId;
        let of = |&&u: &&usize| self.sim.units[u].open() && self.sim.unit_line_is(u, t);
        self.g.list.iter().filter(of).count() as i32
    }
    fn count(&self) -> i32 {
        self.g.list.len() as i32
    }
    fn member(&self, i: i32) -> i32 {
        self.g.list[i as usize] as i32
    }
    fn target_tregion(&mut self, _p: i32, o: i32) -> i32 {
        let at = self.sim.buildings[o as usize].pos.tile();
        self.sim.world.tregion_alt(at).map_or(-1, i32::from)
    }
    fn member_tregion(&mut self, _p: i32, m: i32) -> i32 {
        let at = self.sim.units[m as usize].pos.tile();
        self.sim.world.tregion_alt(at).map_or(-1, i32::from)
    }
    fn obj_alive(&mut self, _p: i32, o: i32) -> bool {
        self.sim.units[o as usize].open()
    }
    fn obj_bc(&mut self, _p: i32, o: i32) -> bool {
        self.sim.units[o as usize].on_map
    }
    fn obj_is_trade(&mut self, _p: i32, o: i32) -> bool {
        self.city(o).is_some()
    }
    fn obj_is_sea_trade(&mut self, _p: i32, _o: i32) -> bool {
        false
    }
    fn unit_is_caravan(&mut self, _p: i32, u: i32) -> bool {
        self.sim.units[u as usize].ty.is_some_and(|t| {
            self.sim.tables.unit_types[t]
                .cols
                .flag2(crate::ai::ai_load::uflags2::FLAG2_CARAVAN)
        })
    }
    fn unit_is_ship(&mut self, _p: i32, u: i32) -> bool {
        self.sim
            .unit_line_is(u as usize, TYPE_TRADE_SHIP as crate::tech::TypeId)
    }
    fn is_coast(&mut self, a: i32, b: i32) -> bool {
        match (u16::try_from(a), u16::try_from(b)) {
            (Ok(a), Ok(b)) => self.sim.world.is_coast(a, b),
            _ => false,
        }
    }
    fn add_trade_order(&mut self, _p: i32, u: i32, args: [i32; 4], queue: i32) {
        let Some(home) = self.city(args[0]) else {
            return;
        };
        let queue = if queue == 1 {
            crate::orders::QueuePos::Last
        } else {
            crate::orders::QueuePos::New
        };
        // A far end that is no city stays the building it names, which
        // `do_trade` refuses (item 5584); only `-1` is the route's own pick.
        let dest = self.city(args[2]);
        let far = usize::try_from(args[2]).ok().filter(|_| dest.is_none());
        let dest = dest.or_else(|| self.sim.buildings.get(far?)?.city);
        self.sim
            .add_trade_order(u as usize, home, (dest, far), queue, true);
    }
}

impl crate::Sim {
    /// **`Group::action_trade@00701cc0`** (item 5499, `docs/CLIENT_INPUT.md`
    /// §110.5), `CommandPackage::process_trade`'s call: every caravan of
    /// the group takes a trade route homed on the city `b`, its far end
    /// `far` or `do_trade`'s own pick.
    pub fn group_action_trade(
        &mut self,
        g: &crate::groups::group::Group,
        b: usize,
        far: Option<usize>,
        queue: crate::orders::QueuePos,
    ) {
        let whose = |b: usize| i32::from(self.buildings[b].owner);
        let (who, whose) = (whose(b), far.map_or(-1, whose));
        let queue = match queue {
            crate::orders::QueuePos::First => 0,
            crate::orders::QueuePos::Last => 1,
            crate::orders::QueuePos::New => 2,
        };
        let far = far.map_or(-1, |b| b as i32);
        let mut v = SimTrade {
            sim: self,
            g,
            insert: None,
        };
        action_trade_steps(&mut v, b as i32, who, far, whose, queue);
    }
}
