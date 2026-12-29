//! **The starting units' two setup steps** (item 4063, `docs/START.md` §2
//! step 7, `docs/ORDERS.md` §9.3): `Setup::place_unit@005abca0`, the
//! scattered placement a scout takes, and `Unit::come_out@00617c10(u, 0)`
//! for a unit standing on the map inside nothing — the step a starting
//! citizen born on its building's point takes off the footprint.
//!
//! Neither is on a live path. `Setup::build_units@005aafc0` calls both at
//! frame 0, and the lobby path (`rondata::diff::start::from_lobby`) is
//! their one caller here; the installer takes every position from a dump.

use crate::units::come_out_view::SimComeOut;
use crate::units::think::scout::circle;
use crate::{Cell, Player, Pos, Sim};

/// `place_unit`'s tries on a start with a city (`0x3c`).
pub const PLACE_TRIES: i32 = 0x3c;
/// The ring a start with a city draws from: `circle_radius[2]`.
pub const PLACE_RING: usize = 2;
/// `place_unit`'s tries on a Nomad start (`starting_town == 0`).
pub const NOMAD_TRIES: i32 = 500;
/// The ring a Nomad start's first unit draws from, `circle_radius[8]`,
/// and the ring every unit after it does, `circle_radius[0x18]`: the
/// test is `LeaderData.active` (+0x93c), the leader's count of live units.
pub const NOMAD_RING_FIRST: usize = 8;
pub const NOMAD_RING: usize = 0x18;

impl Sim {
    /// **`Setup::build_cities@005ab910` on a Nomad start** (item 5388, arm
    /// d; `docs/START.md` §2.1): the leader's `home_reg` is the start
    /// cell's region, and no city is built. So `Leader::calc_pop_cap` does
    /// not run for it, and its `pop_cap` stays the 0 `Leader::init` left
    /// until a cause of its own ([`Sim::recompute_pop_cap`]): the survey's
    /// Nomad lobby s011 prints 0 for each of its eight leaders on state 1,
    /// where this crate held 25. **The exception below, a starting Military
    /// level, is ours alone**: `Leader::init@006e3930:623` writes the 0 past
    /// every setup technology (the readings' ledger, A-27; `docs/START.md` §2.1).
    pub fn nomad_start(&mut self, who: Player, start: Cell) {
        if let Some(reg) = self.world.region_of(start) {
            self.ai.ai[who as usize].census.home_reg = i32::from(reg);
        }
        let m = &mut self.roster.muster[who as usize];
        if m.military_level == 0 {
            m.cap = 0;
        }
    }

    /// **`Setup::place_unit@005abca0(who, city, type, x, y)`** on a start
    /// with a city: the anchor is the city's own point; up to sixty tries,
    /// each `Random::get(0, 0xffff) % circle_radius[2]` (no draw when the
    /// ring holds one point) picking an offset off the anchor's cell; the
    /// first cell [`Sim::place_unit_admits`] gets
    /// `Objects::init_unit(who, type, cell centre)` — and **no `come_out`**:
    /// the unit stands where `Unit::init` snapped it. `ty` is already the
    /// leader's `current_upgrade` (the original takes it again, which is
    /// idempotent).
    ///
    /// **A Nomad start** (`starting_town == 0`, item 5388 arm d;
    /// `docs/START.md` §2 step 7): no city, so the anchor is `at`, the
    /// start cell's centre; up to 500 tries, each from `circle_radius[8]`
    /// while the leader has no live unit and from `circle_radius[0x18]`
    /// once it has one; and when every try is refused, the unit is born on
    /// the anchor itself and steps off it by `Unit::come_out(u, 0)`.
    ///
    /// **Every try refused beside a city**: `Build::train(city, type)`
    /// ([`Sim::build_train`]), the unit born inside the city and let out
    /// as a trained one is.
    pub fn place_unit(&mut self, who: Player, city: Option<usize>, ty: usize, at: Pos) -> usize {
        let nomad = self.ai.lobby.starting_town == 0;
        let anchor = city.map_or(at, |b| self.buildings[b].pos).cell();
        let table = circle::table();
        let (tries, ring) = if !nomad {
            (PLACE_TRIES, PLACE_RING)
        } else if self.ai.ai[who as usize].census.active != 0 {
            (NOMAD_TRIES, NOMAD_RING)
        } else {
            (NOMAD_TRIES, NOMAD_RING_FIRST)
        };
        let n = table.radius[ring];
        for _ in 0..tries {
            let idx = if n == 1 || n - 1 < 0 {
                0
            } else {
                self.rng.get(0, 0xffff) % n
            } as usize;
            let c = Cell::new(
                anchor.x + i32::from(table.x[idx]),
                anchor.y + i32::from(table.y[idx]),
            );
            if self.place_unit_admits(anchor, c) {
                let centre = Pos::new(c.x * 0x300 + 0x180, c.y * 0x300 + 0x180);
                return self.init_unit(who, ty, centre);
            }
        }
        if let Some(b) = city {
            return self.build_train(b, ty).unit;
        }
        let u = self.init_unit(who, ty, at);
        self.come_out_own_point(u);
        u
    }

    /// `place_unit`'s cell test: on the map, the anchor's `region`,
    /// `flags & 0x30` clear, `flags & 0x100` clear, a `land` that is
    /// neither 1 nor 2, no object on the cell (`WData.down` negative — a
    /// good's `-2` and a goody's `-3` pass, a unit's or a building's chain
    /// does not), the centre tile's mask with bit 14 clear and its low two
    /// bits not 3, and `flags` bit 15 clear.
    ///
    /// The object half: [`crate::world::WorldState::chain_heads`] is the
    /// units' chain, which drops a building (the whole chain is held
    /// beside it, `docs/COLLISION.md` §3.2, and not read here), so a
    /// live building whose point is on the cell stands in for the building
    /// on the original's chain (`Object::add_to_world@0064d8c0` threads
    /// every object on its own point's cell).
    pub fn place_unit_admits(&self, anchor: Cell, c: Cell) -> bool {
        let w = &self.world;
        if c.x < 0 || c.y < 0 || c.x >= w.width() || c.y >= w.height() {
            return false;
        }
        if w.region_of(c) != w.region_of(anchor) {
            return false;
        }
        let d = w.cell_data(c);
        if d.flags & 0x30 != 0 || d.flags & 0x100 != 0 || matches!(d.land, 1 | 2) {
            return false;
        }
        let slot = (c.y as usize) * (w.width() as usize) + (c.x as usize);
        let object = d.down >= 0
            || self.terrain.chain_heads[slot].is_some()
            || self.buildings.iter().any(|b| b.alive && b.pos.cell() == c);
        if object {
            return false;
        }
        let mask = w.tile_mask(Pos::new(c.x * 4 + 2, c.y * 4 + 2));
        mask & 0x4000 == 0 && mask & 3 != 3 && d.flags & 0x8000 == 0
    }

    /// **`Unit::come_out@00617c10(u, 0)` for a unit inside nothing**: the
    /// listing's no-host arm — a sweep round the unit's own point from its
    /// type's `block_radius` out `UNIT_DISEMBARK_DISTANCE` under
    /// `FILTER_NOT_ME`, then again collision-off, else where it stands —
    /// and `set_new_location(·, ·, 1, 1)` there. Its tail (the path wipe a
    /// computer's unit takes) is not walked: a Citizen or Scholar
    /// (`0x32..=0x35`) is exempt from it, and a fresh unit has nothing to
    /// wipe.
    ///
    /// **And the step lights its disc** (item 4210, `docs/START.md` §7.2).
    /// The no-host arm does not store the spot before
    /// `set_new_location(·, ·, 1, 1)` (`00617c10:518`), as every inside arm
    /// does. So `005f8d20`'s half-cell test sees the unit's old fog cell,
    /// and a step that crosses one calls vslot `+0x174` with
    /// `param_3 == 0`: `update_seen(0)`, the whole disc at the new spot.
    /// run1429's Aztec citizen `1/7`, born on `1/2001`'s point at fog
    /// (105, 46) and stepped to (105, 47), lights (101, 49), (102, 50),
    /// (103, 51) and (104, 51) for its owner in the `[Start Game]` dump.
    pub fn come_out_own_point(&mut self, u: usize) -> Pos {
        let spot = SimComeOut::own_point(self, u).run();
        let from = self.units[u].pos;
        let at = spot.unwrap_or(from);
        self.set_new_location(u, at, true);
        self.moved_to(u, from, false);
        at
    }
}

#[cfg(test)]
mod tests;
