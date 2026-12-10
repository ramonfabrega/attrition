//! **`Army::is_moving@006f5470`'s steps**, as a walk over an
//! [`ArmyIsMovingView`]: [`crate::Sim::army_is_moving`] is this walk over the
//! army's slot, and the sweep's port is this walk over the emulated
//! original's windows (`Sim::is_moving` of `attack_pos.rs`, the
//! `UnitData::is_moving` of one unit's head order, is a namesake and not
//! this).
//!
//! The army's `count` units are visited in `get_unit` order. A unit that is
//! not active and on the map, or has no head order, adds nothing. Otherwise
//! the head order's `is_move` decides: a unit **not** walking counts when it
//! stands outside the army's region, and a unit walking counts when it is
//! within `0xf00` of the centre of gravity (asked once, on the first such
//! unit). More than a sixth of `count` is moving.

use super::{cell_centre, dist};
use crate::world::Pos;
use crate::{Player, Sim};

/// What `Army::is_moving` asks of the army, the units and the world.
pub trait ArmyIsMovingView {
    /// The word at `+0x10`: the army's unit count (loop bound and divisor).
    fn count(&self) -> i32;
    /// `ArmyData::get_unit` — the unit at position `i`, negative for none.
    fn unit(&mut self, i: i32) -> i32;
    /// The unit's vslot `+0x8`.
    fn is_active(&mut self, u: i32) -> bool;
    /// The unit's vslot `+0xbc`.
    fn is_on_map(&mut self, u: i32) -> bool;
    /// The head order's `is_move` (vslot `+0x14`), `None` when the unit has
    /// no head order.
    fn head_is_move(&mut self, u: i32) -> Option<bool>;
    /// Whether the unit's region is not the army's region (`+0x8`).
    fn outside_region(&mut self, u: i32) -> bool;
    /// `Army::center_of_gravity`, as a point.
    fn centre_of_gravity(&mut self) -> Pos;
    /// `vector_dist` from the unit to `c`.
    fn dist_to(&mut self, u: i32, c: Pos) -> i32;
}

/// `Army::is_moving@006f5470`.
pub fn army_is_moving<V: ArmyIsMovingView>(v: &mut V) -> bool {
    let count = v.count();
    let mut cog: Option<Pos> = None;
    let mut moving = 0;
    for i in 0..count.max(0) {
        let u = v.unit(i);
        if u < 0 {
            continue;
        }
        if !v.is_active(u) || !v.is_on_map(u) {
            continue;
        }
        let Some(is_move) = v.head_is_move(u) else {
            continue;
        };
        if !is_move {
            if v.outside_region(u) {
                moving += 1;
            }
            continue;
        }
        let c = match cog {
            Some(c) => c,
            None => *cog.insert(v.centre_of_gravity()),
        };
        if v.dist_to(u, c) <= 0xf00 {
            moving += 1;
        }
    }
    count / 6 < moving
}

impl Sim {
    /// `Army::is_moving@006f5470`: more than a sixth of the units either
    /// standing outside the region or walking near the centre of gravity
    /// (the walk is [`army_is_moving`]).
    pub fn army_is_moving(&self, who: Player, slot: usize) -> bool {
        army_is_moving(&mut SimIsMoving { s: self, who, slot })
    } // twin of Army::is_moving
}

/// [`ArmyIsMovingView`] over one army of the sim (moved from `ai/army.rs`,
/// item 5157).
struct SimIsMoving<'a> {
    s: &'a Sim,
    who: Player,
    slot: usize,
}

impl ArmyIsMovingView for SimIsMoving<'_> {
    fn count(&self) -> i32 {
        self.s.ai.armies[self.who as usize].list[self.slot].num_units
    }
    /// `ArmyData::get_unit@006f9df0` walks the counted record (item 5157).
    fn unit(&mut self, i: i32) -> i32 {
        let a = &self.s.ai.armies[self.who as usize].list[self.slot];
        self.s
            .army_counted(self.who, self.slot, a.units.clone())
            .get(i as usize)
            .map_or(-1, |&u| u as i32)
    }
    fn is_active(&mut self, u: i32) -> bool {
        self.s.units[u as usize].alive()
    }
    fn is_on_map(&mut self, u: i32) -> bool {
        self.s.units[u as usize].on_map
    }
    fn head_is_move(&mut self, u: i32) -> Option<bool> {
        self.s.units[u as usize]
            .orders
            .front()
            .map(crate::orders::Order::is_move)
    }
    fn outside_region(&mut self, u: i32) -> bool {
        let reg = self.s.ai.armies[self.who as usize].list[self.slot].reg;
        self.s.world.region_of(self.s.units[u as usize].pos.cell()) != reg
    }
    fn centre_of_gravity(&mut self) -> Pos {
        cell_centre(self.s.army_centre_of_gravity(self.who, self.slot))
    }
    fn dist_to(&mut self, u: i32, c: Pos) -> i32 {
        dist(self.s.units[u as usize].pos, c)
    }
}
