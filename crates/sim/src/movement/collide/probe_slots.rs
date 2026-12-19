//! **A probe's slots** (`docs/COLLISION.md` §4.2): what
//! `CollCheck::fill_slots@006820e0` leaves a probe able to read, and the
//! two questions [`crate::movement::collide`]'s walks ask of it. Moved out
//! of `collide.rs` whole (the `night-perf` row, 2026-12-18), which is the
//! structure track's largest file.

use super::*;

/// What `CollCheck::fill_slots@006820e0` leaves a probe able to read
/// (`docs/COLLISION.md` §4.2): the world cells of the probe's 2×2 slots
/// whose `WData::region` is the probe centre's own `get_tregion`, or all of
/// them when that is none. A slot the gate refuses reads as empty.
pub(super) struct ProbeSlots {
    /// The probe centre's `get_tregion`; `None` reads every world cell.
    pub(super) region: Option<u16>,
    /// A `nocoll` probe's slots, each the block it reads: the pathfinder's
    /// copy when the tree held one, and otherwise the gated live block it
    /// has just copied ([`Sim::coll_copies`]), the first `n` of the four.
    /// None for a probe that reads the live blocks. A fixed array rather
    /// than a `Vec`: `valid_ucoord` builds one per 48-cell it asks.
    pub(super) copied: [((i32, i32), [u16; 16]); 4],
    pub(super) n: usize,
}

impl ProbeSlots {
    /// The slot holding the unit cell `p` gave the probe a block at all.
    pub(super) fn readable(&self, sim: &Sim, p: Pos) -> bool {
        let c = Cell::new(
            p.x.div_euclid(UCELLS_PER_CELL),
            p.y.div_euclid(UCELLS_PER_CELL),
        );
        self.region
            .is_none_or(|r| sim.world.region_of(c) == Some(r))
    }

    /// The copy the probe reads for the world cell holding `p`, if it
    /// reads one.
    pub(super) fn copy(&self, p: Pos) -> Option<&[u16; 16]> {
        let c = (
            p.x.div_euclid(UCELLS_PER_CELL),
            p.y.div_euclid(UCELLS_PER_CELL),
        );
        self.copied[..self.n]
            .iter()
            .find(|(k, _)| *k == c)
            .map(|(_, b)| b)
    }

    pub(super) fn get(&self, sim: &Sim, p: Pos) -> bool {
        if let Some(b) = self.copy(p) {
            let (dx, dy) = (
                p.x.rem_euclid(UCELLS_PER_CELL),
                p.y.rem_euclid(UCELLS_PER_CELL),
            );
            return b[dy as usize] >> dx & 1 != 0;
        }
        self.readable(sim, p) && sim.movement.coll.get(p.x, p.y)
    }

    /// `local_30[slot] == 0`: the slot has a block, the region gate let
    /// it through, and `BitMask<768>::empty` says it holds a bit.
    pub(super) fn live(&self, sim: &Sim, p: Pos) -> bool {
        if let Some(b) = self.copy(p) {
            return b.iter().any(|&r| r != 0);
        }
        self.readable(sim, p)
            && sim.movement.coll.any_in_cell(
                p.x.div_euclid(UCELLS_PER_CELL),
                p.y.div_euclid(UCELLS_PER_CELL),
            )
    }
}
