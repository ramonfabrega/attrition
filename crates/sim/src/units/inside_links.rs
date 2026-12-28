//! **`Object::insert_inside@00647e90` and `Object::remove_from_inside@
//! 006480f0`, the links' half** (item 5688, `docs/RECGAME.md` §276): the one
//! place a unit joins or leaves the chain of what holds it.
//!
//! The original threads a host's occupants on one chain, whatever squads
//! they are of: `inside_down` (`+0x28`, with its `who` at `+0x3e`) on the
//! host and on each unit, `inside_up` (`+0x82`, `+0xb4`) on each unit. The
//! numbers are read off the chain here as they are asked for; the two `who`
//! bytes are **stored**, because the original leaves them behind:
//!
//! ```text
//! init                 both the owner's
//! insert_inside(u)     bottom.down_who = u.owner ; u.up_who = bottom.owner
//!                      (u's own down_who is not written)
//! remove_from_inside(u)  above.down_who = u.down_who
//!                      below.up_who = u.up_who, when there is one below
//!                      (u keeps both)
//! ```
//!
//! So a byte differs from its neighbour's owner only where a host and its
//! occupants are of two seats, and it stands there until the next entry or
//! exit writes it over.

use crate::Sim;
use crate::combat::Obj;

impl Sim {
    /// What holds `u`: its building or its boat.
    pub(crate) fn inside_host(&self, u: usize) -> Option<Obj> {
        let un = &self.units[u];
        un.inside_unit
            .map(Obj::Unit)
            .or(un.inside.map(Obj::Building))
    }

    /// `host`'s chain, head first, by the order each figure entered
    /// ([`crate::Unit::boarded`]): its live occupants, and `with` whether or
    /// not it still lives, since a death closes its slot before it leaves.
    fn inside_chain(&self, host: Obj, with: Option<usize>) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.units.len())
            .filter(|&x| {
                self.inside_host(x) == Some(host) && (self.units[x].alive() || with == Some(x))
            })
            .collect();
        v.sort_by_key(|&x| self.units[x].boarded);
        v
    }

    fn set_inside_down_who(&mut self, at: Obj, who: crate::Player) {
        match at {
            Obj::Unit(x) => self.units[x].inside_down_who = who,
            Obj::Building(b) => self.buildings[b].inside_down_who = who,
        }
    }

    /// `Object::insert_inside@00647e90`: `u` at the bottom of `host`'s
    /// chain, off the map. The caller has taken it out of the world.
    pub(crate) fn insert_inside(&mut self, u: usize, host: Obj) {
        // A second entry into the host it is already in moves nothing.
        if self.inside_host(u) != Some(host) {
            let bottom = self.inside_chain(host, None).pop();
            let boarded = bottom.map_or(1, |x| self.units[x].boarded + 1);
            let bottom = bottom.map_or(host, Obj::Unit);
            let up_who = match bottom {
                Obj::Unit(x) => self.units[x].owner,
                Obj::Building(b) => self.buildings[b].owner,
            };
            self.set_inside_down_who(bottom, self.units[u].owner);
            let un = &mut self.units[u];
            un.inside_up_who = up_who;
            un.boarded = boarded;
            (un.inside, un.inside_unit) = match host {
                Obj::Building(b) => (Some(b), None),
                Obj::Unit(h) => (None, Some(h)),
            };
        }
        self.units[u].on_map = false;
    }

    /// `Object::remove_from_inside@006480f0`'s splice: the neighbours take
    /// `u`'s two `who`s and `u` keeps them. Nothing on a unit inside nothing.
    ///
    /// A dead unit's own [`crate::Unit::inside`] outlives this (its close
    /// reads it), so the holder is the caller's to clear;
    /// [`Sim::remove_from_inside`] does both.
    pub(crate) fn splice_inside(&mut self, u: usize) {
        let Some(host) = self.inside_host(u) else {
            return;
        };
        let chain = self.inside_chain(host, Some(u));
        let Some(k) = chain.iter().position(|&x| x == u) else {
            return;
        };
        let (down_who, up_who) = (self.units[u].inside_down_who, self.units[u].inside_up_who);
        let above = k.checked_sub(1).map_or(host, |k| Obj::Unit(chain[k]));
        self.set_inside_down_who(above, down_who);
        if let Some(&below) = chain.get(k + 1) {
            self.units[below].inside_up_who = up_who;
        }
    }

    /// [`Sim::splice_inside`], and `u` is inside nothing.
    pub(crate) fn remove_from_inside(&mut self, u: usize) {
        self.splice_inside(u);
        self.units[u].inside = None;
        self.units[u].inside_unit = None;
    }

    /// `remove_from_inside` of a boat that stands in building `b` with
    /// riders of its own: the chain runs on through the boat, so its first
    /// rider is the one below it, and the riders are `b`'s from here.
    pub(crate) fn splice_boat_inside(&mut self, boat: usize, b: usize) {
        let riders = self.cargo_chain(boat);
        self.splice_inside(boat);
        let up_who = self.units[boat].inside_up_who;
        self.units[boat].inside = None;
        if let Some(&first) = riders.first() {
            self.units[first].inside_up_who = up_who;
        }
        let mut boarded = self
            .inside_chain(Obj::Building(b), None)
            .pop()
            .map_or(1, |x| self.units[x].boarded + 1);
        for r in riders {
            let un = &mut self.units[r];
            un.inside_unit = None;
            un.inside = Some(b);
            un.boarded = boarded;
            boarded += 1;
        }
    }
}
