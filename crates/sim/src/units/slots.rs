//! **The caster slots a unit is born into** (`docs/SCOUT.md` §16, item
//! 4113): `Specials::init_special@007401c0` and `Heroes::init_hero@0073a330`,
//! the two per-leader lists whose index `Unit::init@00612100:430`/`:460`
//! writes into the union at `UnitData +0x86`, and the two closes
//! `Unit::close@0060ee50` gives them back through.
//!
//! Both lists have the one shape [`crate::economy::caravan::Caravans`] has:
//! a record per slot with an in-use bit (`+0x28 & 1`), and a mark on the
//! leader one past the highest slot in use (`LeaderData +0x43c` for the
//! specials, `+0x420` for the heroes). A birth takes the first slot below
//! the mark whose bit is clear, else the mark itself — growing the array
//! when the mark has reached its length — and leaves the mark at
//! `max(mark, slot + 1)`. A close clears the bit and walks the mark down
//! past every free slot at the top. The record's other fields (the
//! caster's spell state) are not this module's; only the slot index is.
//!
//! **The hold doober** is the union's third writer and has its own table,
//! [`HoldDoobers`].

use crate::Sim;

/// Incremental index of unit or building slots matching a rare predicate
/// (live heroes or wonder buildings). Lazily activated on `Sim::tick` and
/// kept synchronized across spawns/closes; callers automatically fall back
/// to a full scan when `ready` is false or `tracked_len` differs from the
/// backing vector length (e.g. synthetic unit tests mutating `sim.units` or
/// `sim.buildings` directly).
#[derive(Clone, Default, PartialEq, Eq)]
pub struct UnitIndex {
    pub(crate) indices: Vec<usize>,
    /// The hero index's `indices` sorted out by owner, each list ascending
    /// ([`Sim::find_hero_unit_of`]); the wonder index leaves it empty.
    pub(crate) by_owner: Vec<Vec<usize>>,
    pub(crate) tracked_len: usize,
    pub(crate) ready: bool,
    pub(crate) fouche_present: bool,
}

// Derived acceleration cache, not simulation state: keep Debug opaque so
// `Sim` debug-diff checks (e.g. `minted::parted_places`) measure only real state.
impl std::fmt::Debug for UnitIndex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("UnitIndex(..)")
    }
}

/// O(1) lookup table mirroring the original's `objects[who][o]` — maps each
/// `(owner, index)` slot to the newest unit or building assigned to it.
/// Lazily initialized on `Sim::tick` and updated on spawns; falls back to
/// reverse scans whenever `ready` is false or lengths diverge.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct ObjectSlots {
    pub(crate) by_player: Vec<Vec<Option<crate::combat::Obj>>>,
    pub(crate) units_len: usize,
    pub(crate) buildings_len: usize,
    pub(crate) ready: bool,
    pub(crate) in_tick: bool,
}

impl std::fmt::Debug for ObjectSlots {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ObjectSlots(..)")
    }
}

/// Flat open-addressed cache of `Art::piece_lengths` and the gaia type range
/// of `Art::gaia_lengths`, replacing nested `BTreeMap` lookups and `range`
/// scans in `Sim::slot_length` and `Sim::packet_has`.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct PieceCache {
    /// Open-addressed table `(gpiece, row_idx)`: `u32::MAX` = empty,
    /// `u32::MAX - 1` = piece has anim keys outside `0..64` (fall back to map).
    pub(crate) table: Vec<(i32, u32)>,
    pub(crate) mask: usize,
    /// Dense rows indexed by `row_idx`; `u32::MAX` means slot absent from packet.
    pub(crate) rows: Vec<[u32; 64]>,
    pub(crate) gaia_min_ty: i32,
    pub(crate) gaia_max_ty: i32,
    pub(crate) piece_len: usize,
    pub(crate) gaia_len: usize,
    pub(crate) piece_hash: u64,
    pub(crate) gaia_hash: u64,
    pub(crate) ready: bool,
}

impl std::fmt::Debug for PieceCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PieceCache(..)")
    }
}

/// **The unit record of each `TypeIndex`**, the first where a nation's twin
/// shares one: [`Sim::unit_rec_of_index`]'s walk of the unit types made
/// once a tick. A leader's count of a hero type (`has_general`'s early
/// return, the CEO's range and sight) asked the walk once a unit. Rebuilt
/// at every `Sim::tick`'s entry and dropped at its end, and read only
/// while the unit types are as many as it was built from; else the walk.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct TypeRows {
    /// `TypeIndex` to record + 1; 0 for none.
    pub(crate) by_index: Vec<u32>,
    pub(crate) types_len: usize,
    pub(crate) ready: bool,
}

impl TypeRows {
    /// The largest `TypeIndex` the table holds (the shipped data's are
    /// under `0x300`). One past it is asked of the walk.
    pub(crate) const CAP: i32 = u16::MAX as i32;

    /// `ti`'s place in the table, if the table holds such an index.
    pub(crate) fn slot(ti: i32) -> Option<usize> {
        (0..=Self::CAP).contains(&ti).then_some(ti as usize)
    }
}

impl std::fmt::Debug for TypeRows {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("TypeRows(..)")
    }
}

pub(crate) enum PieceLookup {
    /// Piece is in `piece_lengths` and slot `anim` has this length (`None` = absent).
    Hit(Option<u32>),
    /// Piece is not in `piece_lengths`.
    NotInMap,
    /// Out-of-range anim or uninitialized cache: consult `BTreeMap`.
    Fallback,
}

impl PieceCache {
    #[inline]
    fn hash_piece(gpiece: i32, mask: usize) -> usize {
        let h = (gpiece as u32 as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        ((h ^ (h >> 32)) as usize) & mask
    }

    #[inline]
    pub(crate) fn lookup(&self, gpiece: i32, anim: i8) -> PieceLookup {
        if !self.ready || self.table.is_empty() {
            return PieceLookup::Fallback;
        }
        let mut i = Self::hash_piece(gpiece, self.mask);
        loop {
            let (k, row_idx) = self.table[i];
            if row_idx == u32::MAX {
                return PieceLookup::NotInMap;
            }
            if k == gpiece {
                if row_idx == u32::MAX - 1 || !(0..64).contains(&anim) {
                    return PieceLookup::Fallback;
                }
                let v = self.rows[row_idx as usize][anim as usize];
                return PieceLookup::Hit((v != u32::MAX).then_some(v));
            }
            i = (i + 1) & self.mask;
        }
    }

    #[inline]
    pub(crate) fn is_synced(&self, art: &crate::units::anim::Art) -> bool {
        self.ready
            && self.piece_len == art.piece_lengths().len()
            && self.gaia_len == art.gaia_lengths().len()
            && self.piece_hash == art.piece_hash()
            && self.gaia_hash == art.gaia_hash()
    }

    #[inline]
    pub(crate) fn maybe_gaia(&self, ty: i32) -> bool {
        self.gaia_len > 0 && ty >= self.gaia_min_ty && ty <= self.gaia_max_ty
    }
}

/// One leader's specials or heroes list: the in-use bits, and the mark.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SlotList {
    /// One per record the array holds: `+0x28 & 1`, in use.
    pub in_use: Vec<bool>,
    /// The leader's mark (`+0x43c` specials, `+0x420` heroes).
    pub mark: usize,
}

impl SlotList {
    /// `init_special` / `init_hero`: the first free slot below the mark,
    /// else the mark (the array grown by one when the mark is its length).
    pub fn take(&mut self) -> usize {
        let slot = (0..self.mark)
            .find(|&i| !self.in_use[i])
            .unwrap_or(self.mark);
        if slot == self.in_use.len() {
            self.in_use.push(false);
        }
        self.in_use[slot] = true;
        self.mark = self.mark.max(slot + 1);
        slot
    }

    /// `close_special` / `close_hero`: the bit cleared, then the mark walked
    /// down while the record under it is free.
    pub fn give_back(&mut self, slot: usize) {
        if let Some(b) = self.in_use.get_mut(slot) {
            *b = false;
        }
        while self.mark > 0 && !self.in_use[self.mark - 1] {
            self.mark -= 1;
        }
    }
}

/// **The hold doobers' table** (`Doober::doober_hold_type`, `_locs`,
/// `_fade`; the global `doobers`): the prop a woodcutter or miner holds at
/// its tile. Only the fade matters to the simulation, because a slot is
/// free exactly when its fade is 0: `Doober::add_hold_doober@00846dd0`
/// takes the first slot whose fade is 0, else appends one, and writes 1;
/// `Doober::remove_hold_doobers@00846cd0` writes −255 (`0xffffff01`); and
/// `Doober::inc_time@00846770`, the last call but one of
/// `Objects::inc_time@0065db70`, steps every fade by 10 toward 255 or
/// toward 0, freeing a slot that reaches 0 and trimming free slots off the
/// end (`docs/ORDERS.md` §6.12). The type and the point are the
/// renderer's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HoldDoobers {
    /// `doober_hold_fade`, one per slot: 0 free, 1..=255 fading in or
    /// held, negative fading out.
    pub fade: Vec<i32>,
}

/// `remove_hold_doobers`' fade: `0xffffff01`.
const FADE_OUT: i32 = -255;
/// `inc_time`'s step, both ways.
const FADE_STEP: i32 = 10;
/// `inc_time`'s ceiling.
const FADE_FULL: i32 = 0xff;

impl HoldDoobers {
    /// `Doober::add_hold_doober`: the first slot whose fade is 0, else a
    /// new one at the end; its fade 1.
    pub fn add(&mut self) -> usize {
        let slot = self
            .fade
            .iter()
            .position(|&f| f == 0)
            .unwrap_or(self.fade.len());
        if slot == self.fade.len() {
            self.fade.push(0);
        }
        self.fade[slot] = 1;
        slot
    }

    /// `Doober::remove_hold_doobers(slot)`: the fade set to −255. An index
    /// past the table is the original's `Invalid Doober Index` report and
    /// writes nothing.
    pub fn remove(&mut self, slot: usize) {
        if let Some(f) = self.fade.get_mut(slot) {
            *f = FADE_OUT;
        }
    }

    /// `Doober::inc_time`: every slot in order. A negative fade climbs by
    /// 10, and one that would reach 0 or above is 0 — and when it is the
    /// last slot, every free slot at the end is dropped. A positive fade
    /// climbs by 10 to 255.
    pub fn inc_time(&mut self) {
        let mut i = 0;
        while i < self.fade.len() {
            let f = self.fade[i];
            if f < 0 {
                if f + FADE_STEP < 0 {
                    self.fade[i] = f + FADE_STEP;
                } else {
                    self.fade[i] = 0;
                    if i + 1 == self.fade.len() {
                        while self.fade.last() == Some(&0) {
                            self.fade.pop();
                        }
                    }
                }
            } else if f > 0 {
                self.fade[i] = (f + FADE_STEP).min(FADE_FULL);
            }
            i += 1;
        }
    }
}

/// `ObjectData::is_worker` as the hold-doober sites test it, inline or by
/// call: the four citizen types, `TypeIndex` `0x32..=0x35`.
pub const DOOBER_HOLDERS: std::ops::RangeInclusive<i32> = 0x32..=0x35;

impl Sim {
    /// `Unit::init@00612100:405`–`:460`'s union arm for unit `u`, after the
    /// supply slot: a **hero** (`unit_flags2 & 0x20`) takes a heroes slot;
    /// else a land **caravan** has taken its route slot already
    /// ([`Sim::init_caravan`], `caravan_arm`); else a citizen type
    /// (`0x32..=0x35`) keeps −1, and a **special** (`unit_flags2 & 0x10`)
    /// takes a specials slot.
    pub(crate) fn init_caster_slot(&mut self, u: usize, caravan_arm: bool) {
        let Some(t) = self.units[u].ty else {
            return;
        };
        let cols = &self.tables.unit_types[t].cols;
        let hero = cols.flag2(crate::ai::ai_load::uflags2::FLAG2_GENERAL);
        let special = cols.flag2(crate::ai::ai_load::uflags2::FLAG2_SCOUT);
        let who = self.units[u].owner as usize;
        if hero {
            if let Some(list) = self.roster.heroes.get_mut(who) {
                self.units[u].hero = Some(list.take());
            }
            return;
        }
        if caravan_arm || DOOBER_HOLDERS.contains(&self.units[u].type_index) {
            return;
        }
        if special && let Some(list) = self.roster.specials.get_mut(who) {
            self.units[u].special = Some(list.take());
        }
    }

    /// `Unit::close@0060ee50:360`–`:404`'s two caster closes, and its
    /// hold-doober removal at `:133`–`:139` for a citizen type.
    pub(crate) fn close_caster_slot(&mut self, u: usize) {
        let who = self.units[u].owner as usize;
        if let Some(slot) = self.units[u].hero.take() {
            // `Heroes::close_hero@0073a480`: the caster's spells first.
            self.close_hero_spells(u);
            if let Some(list) = self.roster.heroes.get_mut(who) {
                list.give_back(slot);
            }
        }
        if self.roster.hero_index.ready {
            self.roster.hero_index.indices.retain(|&h| h != u);
            if let Some(mine) = self.roster.hero_index.by_owner.get_mut(who) {
                mine.retain(|&h| h != u);
            }
        }
        if let Some(slot) = self.units[u].special.take()
            && let Some(list) = self.roster.specials.get_mut(who)
        {
            list.give_back(slot);
        }
        if DOOBER_HOLDERS.contains(&self.units[u].type_index) {
            self.remove_hold_doober(u);
        }
    }

    /// Synchronize the incremental live-hero index at `Sim::tick` entry.
    /// Rebuilt unconditionally each tick (reusing vector capacity) so any
    /// between-tick in-place edit to `units[i].type_index` or `health` at
    /// unchanged vector length cannot leave the index stale.
    pub(crate) fn sync_hero_index(&mut self) {
        self.roster.hero_index.indices.clear();
        for mine in &mut self.roster.hero_index.by_owner {
            mine.clear();
        }
        let mut fouche_present = false;
        for u in 0..self.units.len() {
            if self.units[u].type_index == crate::ai::ai_sites::FOUCHE {
                fouche_present = true;
            }
            if self.units[u].alive() && self.is_hero_unit(u) {
                self.roster.hero_index.indices.push(u);
                let who = self.units[u].owner as usize;
                let by_owner = &mut self.roster.hero_index.by_owner;
                if by_owner.len() <= who {
                    by_owner.resize_with(who + 1, Vec::new);
                }
                by_owner[who].push(u);
            }
        }
        self.roster.hero_index.tracked_len = self.units.len();
        self.roster.hero_index.fouche_present = fouche_present;
        self.roster.hero_index.ready = true;
    }

    /// Record a newly added or upgraded unit into the incremental hero index
    /// when active.
    pub(crate) fn note_hero_unit(&mut self, u: usize) {
        if !self.roster.hero_index.ready {
            return;
        }
        if self.units[u].type_index == crate::ai::ai_sites::FOUCHE {
            self.roster.hero_index.fouche_present = true;
        }
        if self.units[u].alive()
            && self.is_hero_unit(u)
            && let Err(pos) = self.roster.hero_index.indices.binary_search(&u)
        {
            self.roster.hero_index.indices.insert(pos, u);
            let who = self.units[u].owner as usize;
            let by_owner = &mut self.roster.hero_index.by_owner;
            if by_owner.len() <= who {
                by_owner.resize_with(who + 1, Vec::new);
            }
            if let Err(pos) = by_owner[who].binary_search(&u) {
                by_owner[who].insert(pos, u);
            }
        }
        self.roster.hero_index.tracked_len = self.units.len();
    }

    /// Synchronize the O(1) `objects[who][o]` slot table at `Sim::tick` entry.
    /// Rebuilt unconditionally each tick (reusing per-player row capacities) so
    /// any between-tick in-place edit to `owner` or `index` at unchanged vector
    /// lengths cannot serve stale slots during the tick (`pass-1215` F2).
    pub(crate) fn sync_object_slots(&mut self) {
        let s = &mut self.roster.object_slots;
        s.in_tick = true;
        for row in &mut s.by_player {
            row.clear();
        }
        for (b, bd) in self.buildings.iter().enumerate() {
            if bd.index < 0 {
                continue;
            }
            let w = bd.owner as usize;
            let o = bd.index as usize;
            if s.by_player.len() <= w {
                s.by_player.resize_with(w + 1, Vec::new);
            }
            let row = &mut s.by_player[w];
            if row.len() <= o {
                row.resize(o + 1, None);
            }
            row[o] = Some(crate::combat::Obj::Building(b));
        }
        for (u, un) in self.units.iter().enumerate() {
            if un.index < 0 {
                continue;
            }
            let w = un.owner as usize;
            let o = un.index as usize;
            if s.by_player.len() <= w {
                s.by_player.resize_with(w + 1, Vec::new);
            }
            let row = &mut s.by_player[w];
            if row.len() <= o {
                row.resize(o + 1, None);
            }
            row[o] = Some(crate::combat::Obj::Unit(u));
        }
        s.units_len = self.units.len();
        s.buildings_len = self.buildings.len();
        s.ready = true;
    }

    /// Synchronize the flat `Art::piece_lengths` / `gaia_lengths` cache at
    /// `Sim::tick` entry. Rebuilt whenever length or content digest changes.
    pub(crate) fn sync_piece_cache(&mut self) {
        let art = &self.roster.art;
        let c = &mut self.roster.piece_cache;
        if c.is_synced(art) {
            return;
        }
        let plen = art.piece_lengths().len();
        let glen = art.gaia_lengths().len();
        let (gaia_min_ty, gaia_max_ty) = match (
            art.gaia_lengths().first_key_value(),
            art.gaia_lengths().last_key_value(),
        ) {
            (Some((&(lo, _, _), _)), Some((&(hi, _, _), _))) => (lo, hi),
            _ => (i32::MAX, i32::MIN),
        };
        c.gaia_min_ty = gaia_min_ty;
        c.gaia_max_ty = gaia_max_ty;
        c.piece_len = plen;
        c.gaia_len = glen;
        c.piece_hash = art.piece_hash();
        c.gaia_hash = art.gaia_hash();
        c.rows.clear();
        if plen == 0 {
            c.table.clear();
            c.mask = 0;
            c.ready = true;
            return;
        }
        let cap = (plen * 2).max(16).next_power_of_two();
        let mask = cap - 1;
        c.table.clear();
        c.table.resize(cap, (0, u32::MAX));
        c.mask = mask;
        c.rows.reserve(plen);
        for (&gpiece, slots) in art.piece_lengths() {
            let row_idx = if slots.keys().all(|&a| (0..64).contains(&a))
                && slots.values().all(|&v| v != u32::MAX)
            {
                let mut row = [u32::MAX; 64];
                for (&a, &v) in slots {
                    row[a as usize] = v;
                }
                let idx = c.rows.len() as u32;
                c.rows.push(row);
                idx
            } else {
                u32::MAX - 1
            };
            let mut i = PieceCache::hash_piece(gpiece, mask);
            while c.table[i].1 != u32::MAX {
                i = (i + 1) & mask;
            }
            c.table[i] = (gpiece, row_idx);
        }
        c.ready = true;
    }

    /// Synchronize [`TypeRows`] at `Sim::tick` entry: every unit type's
    /// record under its `TypeIndex`, the first kept.
    pub(crate) fn sync_type_rows(&mut self) {
        let rows = &mut self.roster.type_rows;
        rows.by_index.clear();
        for (r, t) in self.tables.unit_types.iter().enumerate() {
            // An index past the cap is left to the walk
            // ([`Sim::unit_rec_of_index`]): the table is as long as the
            // largest index it holds, and a record may carry any `i32`.
            let Some(ti) = TypeRows::slot(t.type_index) else {
                continue;
            };
            if rows.by_index.len() <= ti {
                rows.by_index.resize(ti + 1, 0);
            }
            if rows.by_index[ti] == 0 {
                rows.by_index[ti] = r as u32 + 1;
            }
        }
        rows.types_len = self.tables.unit_types.len();
        rows.ready = true;
    }

    /// Record a newly added unit in the O(1) slot table when active.
    pub(crate) fn note_unit_slot(&mut self, u: usize) {
        if !self.roster.object_slots.ready {
            return;
        }
        let un = &self.units[u];
        if un.index >= 0 {
            let w = un.owner as usize;
            let o = un.index as usize;
            let s = &mut self.roster.object_slots;
            if s.by_player.len() <= w {
                s.by_player.resize_with(w + 1, Vec::new);
            }
            let row = &mut s.by_player[w];
            if row.len() <= o {
                row.resize(o + 1, None);
            }
            row[o] = Some(crate::combat::Obj::Unit(u));
        }
        self.roster.object_slots.units_len = self.units.len();
    }

    /// Record a newly added building in the O(1) slot table when active.
    /// Units keep precedence if a slot ever shared a number, matching `object_holding`.
    pub(crate) fn note_building_slot(&mut self, b: usize) {
        if !self.roster.object_slots.ready {
            return;
        }
        let bd = &self.buildings[b];
        if bd.index >= 0 {
            let w = bd.owner as usize;
            let o = bd.index as usize;
            let s = &mut self.roster.object_slots;
            if s.by_player.len() <= w {
                s.by_player.resize_with(w + 1, Vec::new);
            }
            let row = &mut s.by_player[w];
            if row.len() <= o {
                row.resize(o + 1, None);
            }
            if !matches!(row[o], Some(crate::combat::Obj::Unit(_))) {
                row[o] = Some(crate::combat::Obj::Building(b));
            }
        }
        self.roster.object_slots.buildings_len = self.buildings.len();
    }

    /// **The first of `who`'s live heroes, in slot order, that satisfies
    /// `pred`**, for a predicate that holds only of `who`'s units (every
    /// `HeroesData::find_hero` walk is one leader's list). It reads the
    /// tick's hero index when that is ready and as long as the units, else
    /// it walks every unit. A unit's `has_general`, its rally armour, its
    /// march and its cloak each asked every leader's heroes; a hero of
    /// another leader answers none of them. Under `cfg(test)` every call is
    /// held to the walk over every unit.
    #[inline]
    pub(crate) fn find_hero_unit_of(
        &self,
        who: crate::Player,
        pred: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        let ix = &self.roster.hero_index;
        let found = if ix.ready && ix.tracked_len == self.units.len() {
            ix.by_owner
                .get(who as usize)
                .and_then(|mine| mine.iter().copied().find(|&h| pred(h)))
        } else {
            (0..self.units.len()).find(|&h| pred(h))
        };
        #[cfg(test)]
        assert_eq!(
            found,
            (0..self.units.len()).find(|&h| pred(h)),
            "find_hero_unit_of({who}): the leader's heroes against the walk over every unit"
        );
        found
    }

    #[inline]
    pub(crate) fn any_hero_unit_of(
        &self,
        who: crate::Player,
        pred: impl Fn(usize) -> bool,
    ) -> bool {
        self.find_hero_unit_of(who, pred).is_some()
    }

    /// `Unit::do_non_flat_gather@005f0170:212`–`:256`: a gatherer at its
    /// tile with no hold doober takes one.
    pub(crate) fn add_hold_doober(&mut self, u: usize) {
        if self.units[u].doober.is_none() {
            self.units[u].doober = Some(self.roster.hold_doobers.add());
        }
    }

    /// `Doober::remove_hold_doobers(unit +0x86)` and `+0x86 = −1`, for a
    /// unit holding one; nothing otherwise. Each caller tests its own
    /// predicate first (`docs/ORDERS.md` §6.12).
    pub(crate) fn remove_hold_doober(&mut self, u: usize) {
        if let Some(slot) = self.units[u].doober.take() {
            self.roster.hold_doobers.remove(slot);
        }
    }

    /// `Doober::inc_time@00846770` from `Objects::inc_time`.
    pub(crate) fn hold_doobers_inc_time(&mut self) {
        self.roster.hold_doobers.inc_time();
    }

    /// The union's value for a hero, a special or a hold doober, for the
    /// units line (`docs/CHECKSUM.md` §18).
    pub(crate) fn caster_or_doober_slot(&self, u: usize) -> Option<usize> {
        let un = &self.units[u];
        un.hero.or(un.special).or(un.doober)
    }
}

#[cfg(test)]
mod tests;
