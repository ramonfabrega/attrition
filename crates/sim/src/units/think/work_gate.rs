//! `Unit::work@0060d180`'s prologue (`:40-87`) as steps over a view (item
//! 3348): the 32-frame clock, the attack latch, the `0x100` clear and the
//! recharging gate that returns before the dispatch. [`work_gate_steps`] is
//! the original's control flow in its order; [`WorkGateView`] is what it
//! reads and writes, which [`SimWorkGate`] answers from the crate's [`Sim`]
//! and `sweep/unit_work.rs` from the emulated original's windows. The
//! method's account is on [`Sim::work`].
//!
//! The sweep runs `Unit::work` from its entry **up to the first call after
//! the gate** (`this->vtable[0xd0]`, `is_caravan`'s slot, stubbed as the
//! call that ends the row — `sweep_gen.py --stop-stub`), so the whole
//! function is not swept: the caravan block, the move dispatch, the action
//! tail and `do_job` are what that stop leaves out.

use crate::Sim;
use crate::orders::{flag, index};

/// What the prologue reads and writes. One method is one reach into the
/// unit or its order; the original reads the order's type through the
/// order's vtable slot `0x10` once, which [`WorkGateView::order_type`] is.
pub trait WorkGateView {
    /// `(frame + (short)o) & 0x8000001f == 0` by the original's own signed
    /// arithmetic: one frame in 32, phased by the unit's object number.
    fn clock_edge(&self) -> bool;
    /// The attack latch (`+0x8` bit 7).
    fn attack_latch(&self) -> bool;
    /// `+0x40 = 0`: the visibility the unit has made itself.
    fn clear_visible(&mut self);
    /// `+0x68 &= ~4`: the in-danger latch.
    fn clear_in_danger(&mut self);
    /// The front order's type (the order's slot `0x10`), `None` for no
    /// order; asked once.
    fn order_type(&mut self) -> Option<i32>;
    /// The front order's `flags` (`+0x4`).
    fn order_flags(&self) -> u32;
    /// `+0x8 &= 0x7f`: the latch dropped.
    fn drop_attack_latch(&mut self);
    /// `+0x68 & 0x100`: the AUTO EXPLORE mark, [`crate::Unit::auto_explore`]
    /// (`Group::action_unitmask@006fcb90` sets it, item 4291). A person's
    /// order that is not `EXPLORE_TO` takes it off here (item 4973,
    /// `docs/RECGAME.md` §19.1: row 16's Scout on 12001).
    fn mask_100(&self) -> bool;
    /// `+0x68 &= ~0x100`.
    fn clear_mask_100(&mut self);
    /// The unit's `recharging` byte (`+0xae`).
    fn recharging(&self) -> u8;
    /// The unit type's `max_range` (`+0x1fc`).
    fn type_max_range(&self) -> i32;
    /// The unit type's `unit_flags & 0x400` (`k`, "melee AND ranged
    /// attacks").
    fn type_melee_and_ranged(&self) -> bool;
}

/// What the prologue answered: the unit goes on to the dispatch, or
/// `Unit::work` returns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gate {
    Go,
    Return,
}

/// `EXPLORE_TO`, the one type the `0x100` clear skips.
const EXPLORE_TO: i32 = index::EXPLORE_TO as i32;
const ATTACK: i32 = index::ATTACK as i32;

/// The prologue, in the original's order (`work@0060d180:40-87`).
pub fn work_gate_steps<V: WorkGateView>(v: &mut V) -> Gate {
    let ty = v.order_type();
    let flags = v.order_flags();
    let has_order = ty.is_some();
    let ty = ty.unwrap_or(i32::from(index::NONE));
    if v.clock_edge() {
        if !v.attack_latch() {
            v.clear_visible();
        }
        v.clear_in_danger();
    }
    if ty != ATTACK {
        v.drop_attack_latch();
        if v.mask_100() && has_order && flags & u32::from(flag::ACTION) != 0 && ty != EXPLORE_TO {
            v.clear_mask_100();
        }
        if v.recharging() != 0
            && v.type_max_range() == 0
            && !v.type_melee_and_ranged()
            && (!has_order || flags & u32::from(flag::ACTION) == 0)
        {
            return Gate::Return;
        }
    }
    Gate::Go
}

/// [`WorkGateView`] over the crate's unit.
pub struct SimWorkGate<'a> {
    sim: &'a mut Sim,
    u: usize,
    frame: i64,
}

impl<'a> SimWorkGate<'a> {
    pub fn new(sim: &'a mut Sim, u: usize, frame: i64) -> Self {
        Self { sim, u, frame }
    }
}

impl WorkGateView for SimWorkGate<'_> {
    fn clock_edge(&self) -> bool {
        self.sim.units[self.u].phase(self.frame).rem_euclid(32) == 0
    }
    fn attack_latch(&self) -> bool {
        self.sim.units[self.u].attacking
    }
    fn clear_visible(&mut self) {
        self.sim.units[self.u].visible = 0;
    }
    fn clear_in_danger(&mut self) {
        self.sim.units[self.u].in_danger = false;
    }
    fn order_type(&mut self) -> Option<i32> {
        self.sim.current_order(self.u).map(|o| i32::from(o.index()))
    }
    fn order_flags(&self) -> u32 {
        self.sim
            .current_order(self.u)
            .map_or(0, |o| u32::from(o.flags))
    }
    fn drop_attack_latch(&mut self) {
        self.sim.units[self.u].attacking = false;
    }
    fn mask_100(&self) -> bool {
        self.sim.units[self.u].auto_explore
    }
    fn clear_mask_100(&mut self) {
        self.sim.units[self.u].auto_explore = false;
    }
    fn recharging(&self) -> u8 {
        // An animal has no gate: `Animal::work@005d7330` is its own entry.
        if self.sim.units[self.u].is_gaia() {
            0
        } else {
            self.sim.units[self.u].combat.recharging
        }
    }
    fn type_max_range(&self) -> i32 {
        self.sim.profile(crate::combat::Obj::Unit(self.u)).max_range
    }
    fn type_melee_and_ranged(&self) -> bool {
        self.sim.units[self.u].ty.is_some_and(|t| {
            self.sim.tables.unit_types[t]
                .cols
                .flag(crate::ai::ai_load::uflags::MELEE_AND_RANGED)
        })
    }
}

/// What the lines after the dispatch read (`work@0060d180:0060d733-0060d79c`,
/// item 3348): the "freshly ordered" latch, the type's identity, the open
/// path search. The order is the one the dispatch left at the head.
pub trait WorkTailView {
    /// `+0x8 & 8`: set by `check_idle`.
    fn fresh_latch(&self) -> bool;
    /// `+0x8 &= ~8`.
    fn clear_fresh_latch(&mut self);
    /// The unit type's index (`+0x4`).
    fn type_id(&self) -> i32;
    /// `this->type->vtable[0x60](0x13d, 0)`: `is(FISHERMEN)`.
    fn type_is_fisherman(&mut self) -> bool;
    /// `leaders.list[owner] |= 0x2000000`: the economy is dirty.
    fn mark_leader_dirty(&mut self);
    /// `+0x104 != 0`: a suspended path search is open.
    fn has_open_search(&self) -> bool;
    /// The head order's slot `+0x14`, `is_move`.
    fn order_is_move(&mut self) -> bool;
    /// `Unit::clear_partial_path@005e3920`.
    fn clear_partial_path(&mut self);
}

/// The merchants' type indices (`MERCHANTS`) the leader latch tests by id.
const MERCHANT_IDS: [i32; 3] = [0x3d, 0x3e, 0x190];
/// `TypeIndex::FISHERMEN`.
const FISHERMEN_ID: i32 = 0x13d;
const _: () = assert!(FISHERMEN_ID == crate::units::think::fish::FISHERMEN as i32);

/// `:0060d733-0060d779`: an order of any type (`local_8 != NONE`) with the
/// fresh latch up drops it, and a merchant or a fisherman first marks its
/// leader's economy dirty. `order_type` is the type `Unit::work` holds after
/// its dispatch.
pub fn fresh_latch_steps<V: WorkTailView>(v: &mut V, order_type: i32) {
    if order_type == i32::from(index::NONE) || !v.fresh_latch() {
        return;
    }
    if MERCHANT_IDS.contains(&v.type_id()) || v.type_is_fisherman() {
        v.mark_leader_dirty();
    }
    v.clear_fresh_latch();
}

/// `:0060d77d-0060d79c`: an open path search under a head order that is
/// not a move is dropped. `has_order` is whether the head exists.
pub fn partial_path_steps<V: WorkTailView>(v: &mut V, has_order: bool) {
    if v.has_open_search() && has_order && !v.order_is_move() {
        v.clear_partial_path();
    }
}

impl WorkTailView for SimWorkGate<'_> {
    fn fresh_latch(&self) -> bool {
        self.sim.units[self.u].idle_latch
    }
    fn clear_fresh_latch(&mut self) {
        self.sim.units[self.u].idle_latch = false;
    }
    fn type_id(&self) -> i32 {
        self.sim.unit_tree(self.u).map_or(-1, |t| t as i32)
    }
    fn type_is_fisherman(&mut self) -> bool {
        self.sim
            .unit_line_is(self.u, crate::units::think::fish::FISHERMEN)
    }
    fn mark_leader_dirty(&mut self) {
        let who = self.sim.units[self.u].owner;
        self.sim.economy_changed(who);
    }
    fn has_open_search(&self) -> bool {
        self.sim.units[self.u].search.is_some()
    }
    fn order_is_move(&mut self) -> bool {
        self.sim
            .current_order(self.u)
            .is_some_and(crate::orders::Order::is_move)
    }
    fn clear_partial_path(&mut self) {
        self.sim.clear_partial_path(self.u);
    }
}
