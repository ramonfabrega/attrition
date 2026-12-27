//! The object-number allocator and the unit store on the `Sim`: adding a unit
//! or a type, `find_free`, the lookups by object number, a figure's init and
//! set-type, and the muster's counts (`docs/STRUCTURE.md` §3, `units/`).
//!
//! Moved out of `lib.rs` unchanged by item 4014 (`docs/STRUCTURE.md` §5, move 6).

use crate::*;

impl Sim {
    /// `Object::insert_inside@00647e90` (`delta` 1) and
    /// `remove_from_inside@006480f0` (−1): a captain going into or out of a
    /// building moves one of the leader's garrison counts — a peasant, else
    /// a Stable type (`+0x40 == 0x1ac`), else `is_special` (the scout bit),
    /// else a Barracks type (`0x1ab`) — and with `LAKOTA_FOOD` set a Lakota
    /// leader's `0x2000000` (`docs/AI.md` §219), with
    /// `AMERICANS_BARRACKS_GATHER` set an American's for the Barracks arm
    /// (§292).
    ///
    /// The −1 is [`remove_inside_view::remove_from_inside_steps`] itself, the
    /// whole function swept under the emulator (item 3372); the +1 is its
    /// tail alone, [`remove_inside_view::garrison_tail`] behind the captain
    /// test — `insert_inside` is not swept.
    ///
    /// **A decoy moves no count** (item 3964, `docs/AI.md` §408): both
    /// functions test the unit record's `unit_masks & 1` (`+0x68`) ahead of
    /// the captain test — `insert_inside@00647e90`'s `(piVar2[0x1a] & 1) ==
    /// 0`, `remove_from_inside`'s the same — so a French decoy garrisoned
    /// counts as nothing.
    ///
    /// SEAM: the container's slot `0x20` is not modelled, nor
    /// `insert_inside`'s `in_a_building` — every caller here puts the unit in
    /// a building.
    pub(crate) fn track_garrison(&mut self, u: usize, delta: i32) {
        use crate::units::remove_inside_view::{RemoveInsideView, SimRemoveInside};
        let mut view = SimRemoveInside { sim: self, unit: u };
        if delta < 0 {
            crate::units::remove_inside_view::remove_from_inside_steps(&mut view);
        } else if !view.masked() && view.is_captain() {
            crate::units::remove_inside_view::garrison_tail(&mut view, delta);
        }
    }

    /// Adds a unit, registering it as a supply source if its type is one.
    ///
    /// This is `Unit::init`'s half of the supply bookkeeping and the reason to
    /// prefer it over pushing onto `units` directly: a supply wagon that never
    /// registered supplies nobody, silently.
    pub fn add_unit(&mut self, unit: Unit) -> usize {
        // `Unit::init@00612100:578` (`612d83`), for an owner below 8:
        // `leader_flags |= 0x800000`, the score's units bit
        // (`docs/LEADERS.md` §18.2).
        self.score_units_dirty(unit.owner);
        // `Unit::init` preserves an existing guy's point until seating it;
        // the collision move uses the new type's radius (COLLISION §23).
        // Only the latest occupant of the object number owns that figure.
        let previous_body = self
            .units
            .iter()
            .rev()
            .find(|old| old.owner == unit.owner && old.index == unit.index)
            .filter(|old| !old.alive() && !old.guys.is_empty())
            .map(|old| old.movement.body.pos);
        // **`path_recursion` (`UnitData +0xaf`) survives the slot**: only
        // `UnitData::UnitData@00606670` zeroes it, and `Unit::init@00612100`
        // never writes it, so a recycled object number keeps its last
        // occupant's count until the next `find_path`. French East Indies'
        // Hoplite captain `1/77`, born on 10765 into the slot a dead `1/77`
        // left, reads 1 on run630's 10766 (item 1458, `docs/GROUPS.md` §37.2).
        let mut unit = unit;
        if let Some(old) = self
            .units
            .iter()
            .rev()
            .find(|old| old.owner == unit.owner && old.index == unit.index && !old.alive())
        {
            unit.path_recursion = old.path_recursion;
        }
        // **The chain words survive the slot too** (`docs/COLLISION.md`
        // §3.2): `Object::init@00647750` writes `up` and `down` −1 and
        // neither `down_who` nor `up_who`, on the number's one instance.
        unit.chain = crate::movement::collide::ObjectChain::reinit(
            self.units
                .iter()
                .rev()
                .find(|old| old.owner == unit.owner && old.index == unit.index)
                .map(|old| &old.chain),
        );
        let i = self.units.len();
        let owner = unit.owner as usize;
        let source = unit.kind.supply_unit;
        // A unit handed in with its number already chosen (the harness reads
        // `o` from the dump) moves the mark past it, so a unit allocated next
        // does not collide with one the original numbered higher.
        let mark = &mut self.roster.marks[owner].unit;
        *mark = (*mark).max(unit.index.saturating_add(1));
        // `Unit::init` → `Object::init@00647750`: the unit takes the owner's
        // next uid, and `Unit::init:103` writes its birth cell's centre into
        // `los_x`/`los_y` (`docs/CHECKSUM.md` §17).
        unit.uid = self.next_uid(unit.owner);
        unit.birth_cell = Pos::new(
            unit.pos.x.div_euclid(48) * 48 + 24,
            unit.pos.y.div_euclid(48) * 48 + 24,
        );
        self.units.push(unit);
        self.seat_lists_take_the_number(i);
        // `Unit::init@00612100` caches the new unit's armour through
        // `Unit::update_armor@006054c0` (item 4464).
        self.update_armor(i);
        // `Unit::init@00612100:76`: `units_built` counts a unit whose type
        // has population (`+0x2f0`) — every unit record passes here once.
        if let Some(t) = self.units[i].ty
            && self.tables.unit_types[t].price.pop != 0
            && let Some(m) = self.roster.muster.get_mut(owner)
        {
            m.units_built += 1;
        }
        // `Unit::init`'s transport clause (`docs/TRANSPORT.md` §3.4).
        self.transport_init_unit(i);
        // `Unit::init@00612100:376` — a type that packs is **born packed**:
        // `unit_flags2 & 4` sets `unit_masks |= 0x80000` there and nothing
        // else in the function touches the bit. It is what makes a freshly
        // trained Fisherman skip `think_fish`'s 1,024-frame head and search
        // on its first idle frame (`docs/ORDERS.md` §6.8).
        if self.units[i]
            .ty
            .is_some_and(|t| self.tables.unit_types[t].combat.packs)
        {
            self.units[i].combat.packed = true;
        }
        // **`UnitData::get_combat_stance@00610a30` answers
        // `COMBAT_STAND_GROUND` for a type with no combat stances**
        // ([`crate::units::stance::get_stance`]): the `+0xb1` byte is the packer's,
        // the worker's or the caster's own, and every reader of vslot
        // `+0xf4` sees 2. This crate keeps the combat half apart as
        // [`combat::Stance`], so it is written here once. run842's packet
        // (item 2265, `docs/GOLDEN.md` §82): the Catapult `0/9`'s idle
        // search on tick 776 runs `find_nearby_target(0xc00, …)` — no
        // AGGRESSIVE `+0x180` — and never reaches the Small City at 2781.
        // The predicate is `UnitTypeData::get_stance_type@0061d350`'s
        // `Combat` arm: `role & MILITARY` and not `unit_flags2 & 4`. The
        // loader fills the profile's `combat_role` and `packs` from those
        // two columns, and a hand-built type may set either spelling.
        if self.units[i]
            .ty
            .is_some_and(|t| !self.type_has_combat_stances(t))
        {
            self.units[i].combat.stance = crate::combat::Stance::StandGround;
        }
        if source {
            self.units[i].supply_slot = Some(self.territory.supply[owner].list.register(i));
        }
        // `Unit::init@00612100:436` — a **land** caravan takes a slot in its
        // leader's `Caravans` list. `is_caravan` is `unit_flags2 & 8` and
        // the domain test is `UnitTypeData +0x218 == 0`, which is what
        // keeps the sea-domain Merchant Fleet out (`crate::economy::caravan` §2).
        // The hero arm is tested first (`:404`) and a hero is no caravan.
        let hero = self.units[i].ty.is_some_and(|ty| {
            self.tables.unit_types[ty]
                .cols
                .flag2(crate::ai::ai_load::uflags2::FLAG2_GENERAL)
        });
        let caravan_arm = !hero
            && self.units[i].ty.is_some_and(|ty| {
                self.tables.unit_types[ty]
                    .cols
                    .flag2(crate::ai::ai_load::uflags2::FLAG2_CARAVAN)
                    && self.tables.unit_types[ty].combat.domain
                        == crate::territory::attrition::Domain::Land
            });
        if caravan_arm {
            let who = self.units[i].owner;
            self.units[i].caravan = self.init_caravan(who, i);
        }
        // The rest of the union's arm: a hero's or a special's slot
        // (`docs/SCOUT.md` §16, item 4113).
        self.init_caster_slot(i, caravan_arm);
        self.note_hero_unit(i);
        self.note_unit_slot(i);
        // `Unit::init@00612100`'s own `update_los` (vtable `+0x160`), on the
        // finished unit — packed bit and all — before `add_to_world` reads
        // it for the disc (`docs/VISION.md` §2).
        self.update_los(i);
        // `Object::add_to_world`: both collision indices
        // (`docs/COLLISION.md` §2, §3) **and the vision disc**.
        if let Some(from) = previous_body {
            self.coll_rebirth(i, from);
        } else {
            self.coll_add(i);
        }
        if self.units[i].alive() && self.units[i].on_map {
            self.chain_add(i);
            // `update_seen(0)`, the whole disc rather than the ring
            // (`docs/VISION.md` §6). This was long credited to
            // `add_to_world`; item 3361 read it as `Unit::init`'s own call,
            // at the trainer's snapped centre — the same disc, so the same
            // effect — and [`Sim::come_out_place`]'s inside arm lights
            // none of its own. A unit *born* on the map once made none, so its owner's line of sight did not exist
            // until the unit first crossed a half-cell or the hundredth-
            // frame resync came round. Nothing read the plane closely
            // enough to notice until [`Sim::target_is_seen`]
            // (`docs/COMBAT.md` §31.4).
            self.update_seen(i, false);
        }
        i
    }

    /// `Objects::find_free(who, base, limit, &mark, −1)`: the object number a
    /// new object of `who` takes. The band `[base, mark)` is scanned first for
    /// a number whose object is dead (`flags & 1` clear) and holds nothing
    /// (`+0x32 == 0`) — the first such is reused; failing that the mark
    /// itself, unless it has reached `limit`, in which case there is no room
    /// and the original's callers give up. A number below the mark that no
    /// object of ours carries at all counts as free too: the only way the sim
    /// gets one is a dump that omitted it, and a dump omits the dead.
    pub fn find_free(&mut self, who: Player, base: i16, limit: i16) -> Option<i16> {
        let w = who as usize;
        let mark = if base == BUILD_BASE {
            self.roster.marks[w].build
        } else {
            self.roster.marks[w].unit
        };
        // A number nothing carries is free; one an object holds is not.
        let mut free = vec![true; (mark - base).max(0) as usize];
        if base == BUILD_BASE {
            for b in &self.buildings {
                let i = b.index - base;
                if b.owner == who && (base..mark).contains(&b.index) {
                    free[i as usize] &=
                        find_free_reusable(b.alive, i16::from(b.hold_frames != 0), false, true);
                }
            }
        } else {
            // **The number's latest occupant is its one object** (item 4847,
            // `docs/RECGAME.md` §13.3): the original's array (`Objects +0x14
            // + who * 0x1c`) holds one pointer per number, so the reuse test
            // reads one object. This crate keeps every occupant as its own
            // entry, and the latest is the one the slot holds — as
            // `process_all`'s dead arm and `death_objs_inc_time` read it. An
            // earlier one is a body the slot no longer holds:
            // [`Sim::regrow_figure`] re-inits the dead tail's number in place
            // (`find_free`'s `param_5 >= 0` arm), leaving the old entry dead
            // at the 31 its close took, which `process_all` never counts down
            // again. Row 93's Volksgrenadier `1/16` (TI 109), dead on 8623
            // and regrown on 9218, held 16 so for good, and who=1's Infantry (TI 102)
            // on 10819 took 38 where theirs took 16 (run1799).
            let mut latest: Vec<Option<&Unit>> = vec![None; free.len()];
            for u in &self.units {
                if u.owner == who && (base..mark).contains(&u.index) {
                    latest[(u.index - base) as usize] = Some(u);
                }
            }
            for (slot, u) in free.iter_mut().zip(&latest) {
                if let Some(u) = u {
                    // The reuse test's captain term, `UnitData +0x8e`
                    // (`o_up`) negative (`0065adde`): a dead tail still
                    // linked under a live squad is held. 2400 read it so and
                    // the third pair fell (parked 2441) because the squad's
                    // last death left its dead tail linked here;
                    // [`Sim::relink_squad`]'s whole-squad arm clears it, as
                    // `Unit::close` does (`docs/AI.md` §324.2).
                    // The slot's `flags & 1`, not hit points: a captain
                    // rescaled past its hits holds its number (item 5322,
                    // `docs/RECGAME.md` §173).
                    *slot = find_free_reusable(
                        u.open(),
                        i16::from(u.hold_frames != 0),
                        true,
                        u.o_up.is_none(),
                    );
                }
            }
        }
        let mut m = i32::from(mark);
        let got = find_free_steps(i32::from(base), i32::from(limit), &mut m, |i| {
            free[(i - i32::from(base)) as usize]
        });
        if base == BUILD_BASE {
            self.roster.marks[w].build = m as i16;
        } else {
            self.roster.marks[w].unit = m as i16;
        }
        (got >= 0).then_some(got as i16)
    }

    /// The live unit of `who` numbered `o`, if any — the object a script or
    /// a producer holds by handle.
    /// **A seated group's list holds object numbers, so a reused number
    /// rejoins it** (item 4531, `docs/RECGAME.md` §12.2). `GroupData`'s
    /// list (`+0x8cc`) is shorts, and every test of a member reads
    /// `objects[who][short]` (`Group::get_num@00714700`'s large arm reads
    /// its byte `+8` bit 0). A member that died and was not pruned yet
    /// therefore names whichever unit holds its number next. This crate's
    /// lists hold slots of [`Sim::units`], and a reused number takes a new
    /// slot, so on the birth at slot `i`, each army's list and pool slot
    /// of the owner that still names a dead occupant of `i`'s number now
    /// names `i`. Row 55's Elite Javelineers `1/44` (TI 84), born on 5576
    /// into the number a dead member of who=1's army 5 left, stays in
    /// group 83 through `get_open_slot`'s `get_num` on run1769.
    fn seat_lists_take_the_number(&mut self, i: usize) {
        let (who, o) = (self.units[i].owner, self.units[i].index);
        let dead = |s: &Self, u: usize| {
            u != i && u < s.units.len() && {
                let x = &s.units[u];
                x.owner == who && x.index == o && !x.alive()
            }
        };
        let mut hits: Vec<(Option<usize>, usize, usize)> = Vec::new();
        if let Some(armies) = self.ai.armies.get(who as usize) {
            for (a, army) in armies.list.iter().enumerate() {
                for (k, &u) in army.units.iter().enumerate() {
                    if dead(self, u) {
                        hits.push((None, a, k));
                    }
                }
            }
        }
        for (p, pushed) in self.orders.pushed.iter().enumerate() {
            if pushed.who != who {
                continue;
            }
            for (k, &u) in pushed.list.iter().enumerate() {
                if dead(self, u) {
                    hits.push((Some(p), 0, k));
                }
            }
        }
        for (p, a, k) in hits {
            match p {
                Some(p) => self.orders.pushed[p].list[k] = i,
                None => self.ai.armies[who as usize].list[a].units[k] = i,
            }
        }
    }

    pub fn unit_by_o(&self, who: Player, o: i16) -> Option<usize> {
        self.unit_by_o_where(who, o, Unit::alive)
    }

    /// [`Self::unit_by_o`] on the slot's bit, `+8 & 1` ([`Unit::open`]),
    /// not hit points: `CommandPackage::process_group@0094a0c0`'s record
    /// (`:195`), its replay's keep test (`:144`-`:146`) and the hot key
    /// that rebuilds a selection (item 5431, the ledger's A-12). Since item
    /// 5454 [`Unit::alive`] is that bit and the two answer alike; the
    /// callers of `unit_by_o` are read, a row each (item 5489,
    /// `core::sibling_reads`).
    pub fn unit_by_o_open(&self, who: Player, o: i16) -> Option<usize> {
        self.unit_by_o_where(who, o, Unit::open)
    }

    fn unit_by_o_where(&self, who: Player, o: i16, live: fn(&Unit) -> bool) -> Option<usize> {
        let slots = &self.roster.object_slots;
        if slots.in_tick
            && slots.ready
            && slots.units_len == self.units.len()
            && slots.buildings_len == self.buildings.len()
        {
            if o < 0 {
                return None;
            }
            if let Some(crate::combat::Obj::Unit(u)) = slots
                .by_player
                .get(who as usize)
                .and_then(|row| row.get(o as usize).copied().flatten())
            {
                let unit = &self.units[u];
                if unit.owner == who && unit.index == o && live(unit) {
                    return Some(u);
                }
            }
            return None;
        }
        self.units
            .iter()
            .position(|u| u.owner == who && u.index == o && live(u))
    }

    /// `objects[who][o]`: the object the original's table holds at that
    /// number, alive or not — the newest unit or building given it (a
    /// reused number sits at the end of `self.units` and
    /// `self.buildings`), since a closed object keeps its slot and `uid`
    /// until `Objects::find_free` hands the number on.
    pub(crate) fn object_holding(&self, who: Player, o: i16) -> Option<crate::combat::Obj> {
        let slots = &self.roster.object_slots;
        if slots.in_tick
            && slots.ready
            && slots.units_len == self.units.len()
            && slots.buildings_len == self.buildings.len()
        {
            if o < 0 {
                return None;
            }
            return slots
                .by_player
                .get(who as usize)
                .and_then(|row| row.get(o as usize).copied().flatten());
        }
        if let Some(u) = self
            .units
            .iter()
            .rposition(|x| x.owner == who && x.index == o)
        {
            return Some(crate::combat::Obj::Unit(u));
        }
        self.buildings
            .iter()
            .rposition(|b| b.owner == who && b.index == o)
            .map(crate::combat::Obj::Building)
    }

    /// O(1) lookup of the newest unit holding `(who, o)` (alive or dead),
    /// backed by `object_slots` when synchronized.
    pub(crate) fn unit_holding(&self, who: i32, o: i32) -> Option<usize> {
        let slots = &self.roster.object_slots;
        if slots.in_tick
            && slots.ready
            && slots.units_len == self.units.len()
            && slots.buildings_len == self.buildings.len()
        {
            if who < 0 || o < 0 {
                return None;
            }
            return match slots
                .by_player
                .get(who as usize)
                .and_then(|row| row.get(o as usize).copied().flatten())
            {
                Some(crate::combat::Obj::Unit(u)) => Some(u),
                _ => None,
            };
        }
        self.units
            .iter()
            .rposition(|u| i32::from(u.owner) == who && i32::from(u.index) == o)
    }

    /// O(1) lookup of the newest building holding `(who, o)` (alive or dead),
    /// backed by `object_slots` when synchronized.
    pub(crate) fn building_holding(&self, who: Player, o: i16) -> Option<usize> {
        let slots = &self.roster.object_slots;
        if slots.in_tick
            && slots.ready
            && slots.units_len == self.units.len()
            && slots.buildings_len == self.buildings.len()
        {
            if o < 0 {
                return None;
            }
            match slots
                .by_player
                .get(who as usize)
                .and_then(|row| row.get(o as usize).copied().flatten())
            {
                Some(crate::combat::Obj::Building(b)) => return Some(b),
                None => return None,
                Some(crate::combat::Obj::Unit(_)) => {}
            }
        }
        self.buildings
            .iter()
            .rposition(|b| b.owner == who && b.index == o)
    }

    /// `objects[near_who][near_o]`: what the original's table holds at a
    /// unit's `near` **number** (`UnitData +0x34`/`+0x36`), alive or not.
    /// This crate keeps `near` as the slot its search found. The original
    /// keeps the number, and a number handed on after a death names the
    /// new holder (item 5203, `docs/RECGAME.md` §82). Row 65's
    /// `4/284` (TI 136) on 11123: `near` is `7/116`. Our slot held
    /// the dead uid 595, and the number holds uid 647 that the original
    /// retargets to.
    pub(crate) fn near_holding(&self, u: usize) -> Option<crate::combat::Obj> {
        let near = self.units[u].near?;
        let (o, who) = self.obj_o_who(near);
        if o < 0 || who < 0 {
            return None;
        }
        self.object_holding(who as Player, o as i16)
    }

    /// **A building's target and its sighting are numbers too** (item 5603,
    /// `docs/RECGAME.md` §242): `BuildData` keeps `attack_ox`/`attack_whom`
    /// (`+0x7c`/`+0x81`) and `near_o`/`near_who` (`+0x34`/`+0x36`), no uid,
    /// and `Build::process@0061edf0` reads `objects[whom][ox]` at each use
    /// (`61ef19`..`61ef30`). This crate keeps the slot its search found, so
    /// the two are pointed at the numbers' present holders before a
    /// building's process or its `Wall::inc_time` cycle reads them. The pair
    /// a checksum writes is the same before and after.
    ///
    /// Row 2024's SAM `3/2055` (TI 525) stands jammed, so `do_attack`
    /// returns before it reads its target and the pair (108, 1) outlives
    /// the unit it was taken for; the Transport Helicopter (TI 311) born
    /// `1/108` on 18,512 is what the turret turns at from that frame.
    /// The target, then the sighting.
    pub(crate) fn building_aims_take_their_numbers(
        &mut self,
        b: usize,
    ) -> (Option<crate::combat::Obj>, Option<crate::combat::Obj>) {
        let holder = |held: Option<crate::combat::Obj>| {
            let o = held?;
            let (n, who) = self.obj_o_who(o);
            if n < 0 || who < 0 {
                return held;
            }
            self.object_holding(who as Player, n as i16).or(held)
        };
        let (target, near) = (
            holder(self.buildings[b].target),
            holder(self.buildings[b].near),
        );
        self.buildings[b].target = target;
        self.buildings[b].near = near;
        (target, near)
    }

    /// `units.list[collide_who][collide_o]`: the unit the original's table
    /// holds at a unit's collider's number, **alive or not**, where
    /// `Sim::collider_of` asks `alive()`. `resolve_unit_collision@005f9d30`
    /// copies the two fields at entry (`:75`–`:78`) and its pause guard
    /// dereferences the slot with no liveness test (`:494`; item 5076,
    /// `docs/COLLISION.md` §6): row 97's Flamethrower `1/109` rolls off
    /// the dead Tank `2/62`, whose slot still names it back (run2066).
    pub(crate) fn collide_slot(&self, u: usize) -> Option<usize> {
        let (o, who) = (self.units[u].collide_o, self.units[u].collide_who);
        if o < 0 || who < 0 {
            return None;
        }
        match self.object_holding(who as Player, o) {
            Some(crate::combat::Obj::Unit(c)) => Some(c),
            _ => None,
        }
    }

    /// The object's `uid` (`Object +0x30`).
    pub(crate) fn object_uid(&self, t: crate::combat::Obj) -> u16 {
        match t {
            crate::combat::Obj::Unit(u) => self.units[u].uid,
            crate::combat::Obj::Building(b) => self.buildings[b].uid,
        }
    }

    /// `who`'s unit slots in the original's list order — `units[who][o]`
    /// walked from 0, which is object number, not this crate's slot order
    /// (a reused number sits at the end of `self.units`). Dead units are
    /// kept; a caller filters on `alive()` as the original's `vtable+8`
    /// does.
    pub(crate) fn units_by_o(&self, who: Player) -> Vec<usize> {
        let mut v: Vec<usize> = (0..self.units.len())
            .filter(|&u| self.units[u].owner == who)
            .collect();
        v.sort_by_key(|&u| self.units[u].index);
        v
    }

    /// `Object::init@00647750`'s `uid`: the player's counter
    /// (`Objects +0x1d4 + 2 who`, [`crate::units::unit::Marks::uid`]),
    /// returned and then advanced, a `ushort` that wraps.
    pub(crate) fn next_uid(&mut self, who: Player) -> u16 {
        let Some(m) = self.roster.marks.get_mut(who as usize) else {
            return 0;
        };
        let uid = m.uid;
        m.uid = m.uid.wrapping_add(1);
        uid
    }

    /// The live building of `who` numbered `o`, if any.
    pub fn building_by_o(&self, who: Player, o: i16) -> Option<usize> {
        self.buildings
            .iter()
            .position(|b| b.owner == who && b.index == o && b.alive)
    }

    /// Whether building `b`'s object number has gone to a later building —
    /// the only way the original's `uid` test on it can fail, because a
    /// closed building keeps its uid until `Objects::find_free` reuses the
    /// number. A handle that was never valid counts as reused.
    ///
    /// The newest building on the number is [`Sim::building_holding`]'s
    /// answer, the slot table's inside a tick: the number is reused exactly
    /// when that is not `b`. A citizen with a build, repair, garrison or
    /// gather order asks this on every frame, and the scan it replaces
    /// ([`Sim::building_slot_reused_scan`]) was 3.3 % of a held-out walk.
    pub(crate) fn building_slot_reused(&self, b: usize) -> bool {
        let Some(bd) = self.buildings.get(b) else {
            return true;
        };
        // A number below zero is in no table.
        let reused = if bd.index < 0 {
            self.building_slot_reused_scan(b)
        } else {
            self.building_holding(bd.owner, bd.index) != Some(b)
        };
        #[cfg(test)]
        assert_eq!(
            reused,
            self.building_slot_reused_scan(b),
            "building_slot_reused({b}) against its scan"
        );
        reused
    }

    /// [`Sim::building_slot_reused`] as it was written first: every later
    /// building asked for the same owner and number. The reference the
    /// table's answer is held to in every test of this crate.
    pub(crate) fn building_slot_reused_scan(&self, b: usize) -> bool {
        let Some(bd) = self.buildings.get(b) else {
            return true;
        };
        self.buildings[b + 1..]
            .iter()
            .any(|x| x.owner == bd.owner && x.index == bd.index)
    }

    /// Registers a unit type and returns its id.
    ///
    /// Every player's muster grows with it, because a type nobody has built is
    /// still a type whose count the ramp reads — as zero, which is what makes
    /// the first one cheap.
    pub fn add_unit_type(&mut self, ty: UnitType) -> usize {
        let id = self.tables.unit_types.len();
        let groups = ty.group.map_or(0, |g| g + 1);
        let tree = ty.tree;
        self.tables.unit_types.push(ty);
        // The combat table grows with the type space, at 100 until a
        // builder fills the new row and column.
        if self.combat.table.width() < self.tables.unit_types.len() {
            self.combat.table = self
                .combat
                .table
                .grown(self.tables.unit_types.len(), self.tables.build_types.len());
        }
        for (who, m) in self.roster.muster.iter_mut().enumerate() {
            m.by_type.push(0);
            m.queued_by_type.push(0);
            // A type in the tree starts with the tree's bit — a free unit
            // the starting position already owns is a train job from the
            // first frame.
            m.researched
                .push(tree.is_some_and(|id| self.tech[who].tech[id]));
            if m.by_group.len() < groups {
                m.by_group.resize(groups, 0);
                m.queued_by_group.resize(groups, 0);
            }
        }
        id
    }

    /// Recomputes every player's population cap from scratch —
    /// `Leader::calc_pop_cap`, which the original also calls wholesale
    /// whenever anything that feeds it changes.
    ///
    /// The peacocks term is read off the live rare mask, as the original's
    /// `testb $0x8, 0x6da6(%esi)` reads it on every call ([`economy::PEACOCKS`]),
    /// so a recompute for any other cause sees the mask as it stands. The
    /// Colossus term is `has_wonder(0x20f)`, asked live on the same call
    /// (`006dc490`'s last statement, item 3326, `docs/AI.md` §266).
    pub fn recompute_pop_caps(&mut self) {
        let peacocks = 1u64 << (economy::PEACOCKS - economy::BASE_RARE);
        let colossus: Vec<bool> = (0..self.roster.muster.len())
            .map(|who| {
                u8::try_from(who)
                    .is_ok_and(|p| self.wonders_held(p) & (1 << tech::wonder::COLOSSUS) != 0)
            })
            .collect();
        let vr: Vec<bool> = (0..self.roster.muster.len())
            .map(|who| u8::try_from(who).is_ok_and(|p| self.holds_virtual_reality_bonus(p)))
            .collect();
        for (who, m) in self.roster.muster.iter_mut().enumerate() {
            m.bonuses.peacocks = self
                .economy
                .ledgers
                .get(who)
                .is_some_and(|l| l.rare & peacocks != 0);
            m.bonuses.colossus = colossus[who];
            // `Leader::calc_pop_cap`'s `has_tribe_bonus(3)` (`:68`–`73`): the
            // flag [`cost::pop_cap`]'s Bantu arm reads, which had no writer
            // until the Bantu word's block 1 printed who=1's cap at 50
            // against this crate's 25 (run978, `docs/AI.md` §276).
            m.bonuses.bantu = self.cities.nation.get(who).is_some_and(|n| n.bantu);
            // `:80`: `has_preq(VIRTUAL_REALITY_BONUS)` sets the cap to the
            // lobby's limit (item 5172).
            m.bonuses.virtual_reality = vr[who];
            // A leader `calc_pop_cap` has not run for keeps `Leader::init`'s
            // 0 (`Muster::cap_unset`).
            if m.cap_unset {
                continue;
            }
            m.cap = crate::economy::cost::pop_cap(
                &self.tables.tuning,
                m.military_level,
                m.limit,
                &m.bonuses,
            );
        }
    }

    /// `Unit::init@00612100` on one object number — the pass of
    /// [`Sim::init_unit`]'s loop, and what `Unit::repair_damage@0060de10`
    /// calls through vslot `+0x8c` when it regrows a figure (item 3993,
    /// `docs/GOLDEN.md` §186): the unit, its stance, its birth masks, and
    /// `Guy::init_real`'s draw. `pos` is the snapped birth point.
    pub(crate) fn init_figure(&mut self, who: Player, ty: usize, index: i16, pos: Pos) -> usize {
        let mut unit = Unit::new(who, index, pos, self.unit_hits(who, ty));
        unit.kind = self.tables.unit_types[ty].kind;
        unit.ty = Some(ty);
        unit.type_index = self.tables.unit_types[ty].type_index;
        unit.form = init_form(unit.type_index);
        // The stance is a switch on the *type's* stance kind and then,
        // when the trainer shares that kind, the trainer's own byte —
        // `Unit::init@00612100:282–309` and `Build::train@0062f9b0:86`
        // (`crate::units::stance`, `docs/ORDERS.md` §5.10). A trainer is what
        // [`Sim::build_train`] passes; a free-standing spawn has none.
        unit.stance = self.init_stance(who, ty);
        unit.movement.speed = self.type_speed(who, ty);
        unit.movement.turning = self.turning_for(ty);
        let u = self.add_unit(unit);
        // `Unit::init@00612100:592`: a spy (`is(SPY, 0)`, the lineage)
        // is born with half its pool spent.
        if self.unit_is_spy(u) {
            self.units[u].mana_burn = i16::try_from(self.unit_mana(u) / 2).unwrap_or(0);
        }
        // `Unit::init@00612100:598-611` (item 2165, `docs/GOLDEN.md`
        // §79): a unit of the Bark line (`is(BARK)`, the lineage) takes
        // `unit_masks2 |= 4`, and a computer's (`leader_flags & 4`
        // clear, `is_human` inlined) `Unit::set_stance@00605310(3, 0)`,
        // RAID, over the stance the switch above gave it. run835's
        // `1/8` is born `stance 3`, the human `0/6` and `0/7` at 0;
        // every AI Bark on disk carries both.
        if self.unit_line_is(u, crate::ai::army::BARK) {
            self.units[u].unit_masks2 |= crate::combat::umask2::MASK2_BARK;
            if !self
                .cities
                .nation
                .get(who as usize)
                .is_some_and(|n| n.human)
            {
                self.units[u].stance = 3;
                self.units[u].combat.stance = crate::combat::Stance::Raid;
            }
        }
        self.init_iroquois_masks(u);
        // `Unit::init@00612100:613-626` (item 2351, `docs/AI.md` §219):
        // a Lakota unit the food term counts — a citizen (`TypeIndex`
        // `0x32`, `0x33`), a scout (`is(SCOUT, 0)`) or a Stable type
        // (`+0x40 == 0x1ac`) — raises the leader's `0x2000000`.
        // [`Sim::lakota_food_unit`], which `Unit::close` asks too.
        if self.lakota_food_unit(who, u, ty) {
            self.economy_changed(who);
        }
        // `Unit::init@00612100:629-641` (item 3384, `docs/AI.md` §292):
        // an American Barracks type (`+0x40 == 0x1ab`) that is not a
        // scout, with `AMERICANS_BARRACKS_GATHER` set, raises it too.
        if self.american_barracks_unit(who, u, ty) {
            self.economy_changed(who);
        }
        // `Unit::init` → `Guy::init_real`: the figure's one draw.
        // (The unit's `ty` stays unset here, as it always has; the
        // piece lookup takes the type directly.)
        self.init_guys(u, Some(ty));
        // **`Unit::init@00612100:549`'s `set_new_location(x, y, 1, 1)`**
        // (item 3804, `docs/GOLDEN.md` §152.3): its guy half is
        // `Guy::set_new_location`'s, so a helicopter's figure takes
        // its first climb at birth ([`Sim::helicopter_climb`], read
        // here off the type, which the unit does not carry yet).
        // run1469's Attack Helicopters fly 30 higher than ours did
        // from their first frame, and their rounds aim at that.
        if self.tables.unit_types[ty].cols.unit_flags & crate::ai::ai_load::uflags::FLAG_HELICOPTER
            != 0
            && self.tables.unit_types[ty].combat.domain == crate::territory::attrition::Domain::Air
        {
            let ground = self.ground_z(self.units[u].pos);
            let af = &mut self.units[u].airframe;
            af.z += (ground - af.z + 1000).clamp(-30, 30);
            af.last_z = af.z;
        }
        // **And its figures' `last` is the seat, facing `INITIAL`** (item
        // 5155, `docs/RECGAME.md` §40.2): the same call's `param_3` hands
        // each figure to `Guy::set_new_location(…, 1)`, which copies the
        // point into `last_x`/`last_y` (`005d86f0:66–70`), and `param_4`'s
        // `Guy::set_angle(guy 0, angle, 1)` writes `last_angle` beside
        // `angle` with the unit's `0x55555555` (`:79`), recursing into the
        // crew. A figure no `Guy::move` head has reached since keeps it:
        // row 40's Trebuchets `1/35` and `1/95` (TI 266), born on 7285,
        // turn their figures to 1372003669 and 1491307861 before the dump
        // and print `last_angle` 1431655765 on all four (run2325). Ours'
        // `last` was empty there and the guys line printed the turn.
        self.guys_last_on_point(u);
        // `Unit::init@00612100:467`: a government patriot's birth is
        // stamped on its leader, and that stamp is what keeps a
        // Senate from training a second one.
        if self.tables.unit_types[ty].tree.is_some_and(|t| {
            self.tables
                .tech_tree
                .kind(t)
                .unit()
                .is_some_and(|x| x.patriot)
        }) {
            self.tech[who as usize].gov_hero_frame = self.frame;
        }
        u
    }

    /// `Objects::init_unit@0065e0c0` — **a squad is `uber_size` units, not
    /// one unit with three figures.**
    ///
    /// The loop runs `UnitTypeData::uber_size` times, and each pass is a
    /// whole `Unit::init` with its own `Guy::init_real` draw. The figures
    /// each unit gets are `crew_size + squad_size`, and `squad_size` is
    /// **written 1 by `UnitType::init` and never written again** — so the
    /// three figures of a Bowmen are three *objects*, threaded
    /// `o_up`/`o_down` as a list (the head's `o_up` is −1 and the tail's
    /// `o_down` is; a member's `o_up` is the member before it, not the
    /// captain — run17's frame 1301 has `6 → 7 → 8` exactly so).
    ///
    /// Only the head is counted: every member with an `o_up` is handed
    /// straight back to `track_unit_type(·, −1, ·)`, so `num_units`,
    /// `control` and the two running totals see one unit for the squad.
    ///
    /// SEAM: the original seats each member with `find_nearby_spot` around
    /// the captain before it returns; here they share the captain's
    /// position until [`Sim::come_out`] or a formation moves them. The
    /// search takes no draw, so the stream does not know the difference.
    pub fn init_unit(&mut self, who: Player, ty: usize, pos: Pos) -> usize {
        // **`Unit::init@00612100:68-73` snaps the birth point for every
        // unit**, whatever its owner or domain (twenty-fourth pass, group
        // 17; A3 row 3): a trained unit at its trainer's whole-tile centre
        // is born 24 south and east of it, which a unit kept inside shows.
        let pos = Pos::new(gaia::init_snap(pos.x), gaia::init_snap(pos.y));
        let n = self.tables.unit_types[ty].combat.uber_size.max(1);
        let mut head = None;
        let mut prev = None;
        for _ in 0..n {
            // `find_free(who, 0, 2000, …)`; a full band (2,000 live units
            // of one player) is not modelled as a refusal here, so the
            // number saturates instead.
            let index = self
                .find_free(who, UNIT_BASE, BUILD_BASE)
                .unwrap_or(i16::MAX);
            // `Unit::set_type@00612fa0`'s `+1` block counts the captain
            // only for a type with population, or one of population 0 that
            // is `is(FIGHTERBOMBER)` or a governor-hero: the gate
            // `Unit::close` takes it back behind (item 4159, the residue's
            // 4187a). A scripted Transport Freighter (`POP` 0) is in no
            // `num_units`. **It counts before the disc** (item 5156):
            // `Unit::init@00612100:73`'s `Object::init` reaches
            // `SubObject::init`'s `set_type(type, 1)` (vslot `+0x84`), and
            // `update_seen(0)` (`+0x174`) comes at `:584`, so a newborn CEO
            // (`0x165`) reads its own count in `UnitData::los`'s CEO term
            // and lights its disc a fog cell wider. Row 92's `1/4`, who=1's
            // first CEO, on 12621 (`docs/VISION.md` §6).
            if head.is_none() && self.type_counts_in_muster(ty) {
                self.track_unit_type(who, ty, 1);
            }
            let u = self.init_figure(who, ty, index, pos);
            match (head, prev) {
                (None, _) => {
                    head = Some(u);
                }
                (Some(h), Some(p)) => {
                    // `Objects::init_unit@0065e0c0:92,174`: a follower's
                    // `units_built` is taken back with its `control` and
                    // `active` (which this crate never added). SEAM: the
                    // arm a population-0 type takes under `is(0x134)` or a
                    // governor-hero, which takes back a count never added,
                    // is not read (no squad of those types is built here).
                    if self.tables.unit_types[ty].price.pop != 0
                        && let Some(m) = self.roster.muster.get_mut(who as usize)
                    {
                        m.units_built -= 1;
                    }
                    let captain = self.units[h].index;
                    self.units[u].captain = false;
                    self.units[u].combat.captain = i32::from(captain);
                    self.units[u].o_up = Some(p);
                    self.units[p].o_down = Some(u);
                    // **The squad is seated around its captain**
                    // (`Objects::init_unit@0065e0c0`, the block ending at
                    // `Unit::set_new_location(spot, 1, 1)`). Every member
                    // past the first is born on the captain's point and
                    // then moved to a free spot near it — the ring
                    // `[size · 0x30, size · 0x60 + 0xc0]`, step −1 (so an
                    // eighth of the span), the bias angle the unit's own
                    // (`UnitData +0x50`, `0x55555555` at birth), and
                    // `FILTER_NOT_ME` with this unit's own `o`/`who`.
                    //
                    // **The search takes no draw**, so the stream never
                    // knew the difference; the positions did, and they
                    // are what the golden record pins. `add hoplite
                    // who=0 4,40` puts the three at `(888, 7800)`,
                    // `(1032, 7800)`, `(936, 7944)` and `who=1 5,40` at
                    // `(1368, 7992)`, `(1512, 7992)`, `(1416, 8136)` —
                    // six coordinates this reproduces exactly, and the
                    // second captain's is the test that matters: with
                    // the squad stacked on one point the near spots stay
                    // free and the second `add` lands 18 tiles from
                    // where the original puts it (`docs/ANIM.md` §6.3,
                    // `docs/INPUT.md` §11.5).
                    //
                    // The original guards the move with a cell test —
                    // the requested point and the captain's own must
                    // share a `0x30` cell — which cannot fail here,
                    // because this crate's caller places the captain on
                    // the requested point itself. And it runs the same
                    // block for **member 0**, whose `get_captain` is its
                    // own index; the dump says the captain does not
                    // move, so the arm is taken as members 1.. only and
                    // the first member's outcome is an open question
                    // (`docs/ANIM.md` §6.4).
                    let size = self.coll_size(u);
                    let centre = self.units[h].pos;
                    let angle = self.units[u].movement.facing;
                    if let Some(spot) = self.find_nearby_spot(
                        u,
                        centre,
                        size * 0x30,
                        size * 0x60 + 0xc0,
                        -1,
                        angle,
                        None,
                    ) {
                        let before = self.units[u].pos;
                        self.set_new_location(u, spot, true);
                        // **The seated member lights the disc at its own
                        // spot** (`docs/GOLDEN.md` §72) when
                        // `Unit::set_new_location@005f8d20` crosses a **fog
                        // cell**: a tile change whose `p / 0x180` moved calls
                        // vslot `+0x174`, `Object::update_seen(param_3 ==
                        // 0)`, the whole disc for this call's `param_3` of 1.
                        // The world-cell arm (`div_3_table[p >> 8]`,
                        // `add_to_world`'s `update_seen(0)`) lights the same
                        // disc and implies the fog crossing. This read
                        // `p >> 8` on both axes, so the decoy squad's member
                        // `1/37` seated 144 east of its captain inside one
                        // `p >> 8` column, but across a fog cell, lit nothing
                        // (row 30, run1755 on 1662; `docs/journal/2026-11-21-item-4509.md`).
                        // Only this seating is built: the same call on every
                        // cell crossing moved the successor pair's first draw
                        // parting 3188 → 1387.
                        self.moved_to(u, before, false);
                    }
                }
                (Some(_), None) => unreachable!("a head is set with its own index"),
            }
            prev = Some(u);
        }
        head.expect("uber_size is at least one")
    }

    /// `Unit::set_type@00612fa0(t, SET_TYPE_NORMAL)`, as far as this
    /// simulation carries state for it.
    ///
    /// The order is the original's: the leader's counters come **off** for
    /// the old type before the swap (`6130d1`'s `track_unit_type(·, −1,
    /// ·)` and the two running totals), the record and the derived stats
    /// change, the guys are re-initialised ([`Sim::reinit_guys_begin`]), and the
    /// counters go **on** for the new one. Only a captain is counted, the
    /// same rule `Objects::init_unit` follows for a squad.
    ///
    /// **Damage carries.** `set_type` never writes `myhits`; the object's
    /// `damage` (`ObjectData +0x24`) is untouched by the swap, so a unit
    /// converted at half health is at the *new* type's hits minus the same
    /// damage. This crate stores the complement, so the subtraction is
    /// explicit.
    ///
    /// The tail's `update_gpiece` is [`Sim::reinit_guys_begin`]' piece write, and
    /// each `init_real` re-pieces its guy before it reads the flags, so a
    /// converted guy's `guy_flags & 8` is the new piece's
    /// ([`crate::units::anim::Guy::flag_piece`]).
    ///
    /// **No same-type guard** (item 3787, `docs/GOLDEN.md` §150.2): the
    /// original's `set_type` re-initialises the guys whatever the old type
    /// was, so a Senate's second government `set_type`s a standing Despot
    /// to The Despot and spends its three `init_real` draws — who=1's `1/30`
    /// on the second melee's frame 828. A caller that must not convert in
    /// place tests for itself, as `gain_tech`'s upgrade walk does.
    ///
    /// The `is(0x165, 1)` CEO bit and its `update_ceo_position` are
    /// written (item 4502, [`Sim::init_ceo_mask`]). SEAM: the two vslots `+0x15c` and `+0x160` the
    /// tail calls before `update_armor`/`update_speed` — none has state
    /// here.
    pub(crate) fn unit_set_type(&mut self, u: usize, rec: usize) {
        if self.units[u].ty.is_none() {
            return;
        }
        // The steps are `unit_set_type_view::set_type_steps`, the walk the
        // sweep `unit_set_type_normal` holds to the original's bytes; the
        // adapter says what this crate keeps of each.
        let mut view = set_type_adapter::SimSetType::new(self, u, rec);
        crate::units::unit_set_type_view::set_type_steps(
            &mut view,
            rec as i32,
            crate::units::unit_set_type_view::SET_TYPE_NORMAL,
        );
    } // twin of Unit::set_type

    /// `UnitTypeData::get_stance_type@0061d350`'s `Combat` arm: `role &
    /// MILITARY` and not `unit_flags2 & 4`, in either spelling a type may
    /// carry them in.
    fn type_has_combat_stances(&self, t: usize) -> bool {
        let ty = &self.tables.unit_types[t];
        let military = ty.combat.combat_role || ty.cols.is(crate::ai::ai_load::role::ROLE_MILITARY);
        let packs = ty.combat.packs || ty.cols.flag2(crate::ai::ai_load::uflags2::PACKS);
        military && !packs
    }

    /// **The combat stance read again after a type change** (item 5670,
    /// `docs/RECGAME.md` §268). `UnitData::get_combat_stance@00610a30` keeps
    /// no word of its own: it answers the `+0xb1` byte for a type with
    /// combat stances and `COMBAT_STAND_GROUND` for any other, and no step of
    /// `Unit::set_type@00612fa0` writes the byte. This crate keeps the
    /// answer apart as `combat.stance`, so the swap reads it again: a
    /// Citizen made a Militia fights by the byte it was a Citizen with.
    pub(crate) fn reread_combat_stance(&mut self, u: usize) {
        let Some(t) = self.units[u].ty else { return };
        // PROBE 5670, reverted whole.
        let probe_was = self.units[u].combat.stance;
        let probe_now = if self.type_has_combat_stances(t) {
            crate::groups::group::combat_stance_of(self.units[u].stance).unwrap_or(probe_was)
        } else {
            crate::combat::Stance::StandGround
        };
        if probe_was != probe_now && std::env::var_os("RON_PROBE_5670").is_some() {
            eprintln!(
                "PROBE5670 frame {} {}/{} -> TI {} rare {} byte {} {:?} -> {:?}",
                self.frame,
                self.units[u].owner,
                self.units[u].index,
                self.units[u].type_index,
                self.units[u].rare,
                self.units[u].stance,
                probe_was,
                probe_now
            );
        }
        if !self.type_has_combat_stances(t) {
            self.units[u].combat.stance = crate::combat::Stance::StandGround;
        } else if let Some(st) = crate::groups::group::combat_stance_of(self.units[u].stance) {
            self.units[u].combat.stance = st;
        }
    }

    /// `SubObjectData::flags & 0x40` of a unit, the detector's bit, which
    /// `Object::update_seen@00651b80:107` reads for `seen3`.
    /// `Object::init@00647750:39` raises it when the type's `objmask` carries
    /// `0x2000000` ([`crate::combat::mask::DETECT`]) and is its one writer: a
    /// type change leaves it ([`crate::Unit::detects_from_birth`], item 5614,
    /// `docs/RECGAME.md` §252). A building's is read off its type: no
    /// building of the data changes `DETECT` along its lineage.
    pub(crate) fn unit_detects(&self, u: usize) -> bool {
        let un = &self.units[u];
        un.detects_from_birth.unwrap_or_else(|| {
            un.ty.is_some_and(|t| {
                self.tables.unit_types[t].combat.obj_masks & crate::combat::mask::DETECT != 0
            })
        })
    }

    /// **`Object::take_damage@00652020`'s remainder test** (decompile lines 311-329,
    /// the `+0x308` block): a figure of a squad type takes `hits − (uber − 1)
    /// · hits / uber` — the remainder — only when it is a captain (vslot
    /// `+0xe8`) **and** `UnitData::curr_uber_size(this, 1)` answers 1, the
    /// last figure standing; every other figure takes `hits / uber`. The
    /// count is live: this crate read its stored [`Unit::squad_size`], which
    /// nothing outside the tests writes past 1, so every captain of a whole
    /// squad took the remainder and outlived its members by a point (item
    /// 3618, `docs/AI.md` §326.2: Great Sahara's six Elite Javelineers
    /// squads on 4442, `1/200` falling at 37 where theirs falls at 36).
    pub(crate) fn takes_remainder_share(&self, i: usize) -> bool {
        let u = &self.units[i];
        u.combat.captain == i32::from(u.index) && self.curr_uber_size(i) == 1
    }

    /// The squad a captain heads, captain first — `o_down` walked.
    /// `UnitData::curr_uber_size`: the figures in `i`'s squad now — up
    /// the `o_up` links to the captain, then the captain's chain. A dead
    /// figure is **not** relinked out: `Unit::close` re-appends it at the
    /// chain's tail, and the walk stops at it because `0060a760` follows
    /// `o_down` only while the next figure's `flags & 1` holds, the bit
    /// `Object::close@00647160` clears (item 3612: run1254b's `1/46` dies
    /// on 3225 and `1/47` takes the two-figure share on the same block).
    pub fn curr_uber_size(&self, i: usize) -> i32 {
        squad_size(
            i,
            |u| self.units[u].o_up,
            |u| self.units[u].o_down.filter(|&d| self.units[d].alive()),
        )
    }

    pub fn squad_members(&self, captain: usize) -> Vec<usize> {
        let mut out = vec![captain];
        let mut cur = self.units[captain].o_down;
        let mut guard = 0;
        while let Some(u) = cur {
            out.push(u);
            cur = self.units[u].o_down;
            guard += 1;
            if guard > 16 {
                break;
            }
        }
        out
    }

    /// **The gate both of the count's per-object writers share**
    /// (`docs/TRANSPORT.md` §16): `Unit::set_type@00612fa0`'s `+1` block
    /// on a birth and `Unit::close@0060ee50`'s `−1` at `0060f3db` on a
    /// close each move `num_units`, `control` and `active` only for a
    /// unit that is no squad follower (`is_captain`, `+0x8e`) and whose
    /// type has population (`+0x2f0 control_cost`) — the `pop == 0` arm
    /// admits `is(0x134)` and a governor-hero alone — with `+0x68 & 1`
    /// clear. So a Merchant Fleet (`POP` 1) is counted and a Transport
    /// Barge (`POP` 0) is not: run462's block 10178 holds the barge `1/78`
    /// and the fleet `1/83`, and its `num_units` has `[268]` 1 and no
    /// `[270]`.
    ///
    /// The governor-hero test is [`Sim::type_is_hero`] (item 3794).
    ///
    /// SEAM: the `pop == 0` arm's `is(0x134)` is not read here, and answers
    /// no; `+0x68 & 1` has no state here.
    pub(crate) fn counts_in_muster(&self, u: usize) -> bool {
        let unit = &self.units[u];
        unit.captain && unit.ty.is_some_and(|t| self.type_counts_in_muster(t))
    }

    /// [`Sim::counts_in_muster`]'s type half: population, or a
    /// governor-hero (the `is(0x134)` arm answers no, as there).
    pub(crate) fn type_counts_in_muster(&self, ty: usize) -> bool {
        // `close_count`'s and `counts_in_muster`'s SEAM: the `is(0x134)`
        // half of the population-0 arm, answered no here.
        crate::seam!(
            "pop0_line_134",
            self.tables.unit_types[ty].price.pop == 0
                && !self.type_is_hero(ty)
                && self.tables.unit_types[ty]
                    .tree
                    .is_some_and(|t| self.tables.tech_tree.is(t, 0x134, false))
        );
        self.tables.unit_types[ty].price.pop != 0 || self.type_is_hero(ty)
    }

    /// **`UnitData::is_gov_hero@0046ce70`** on a unit of type `ty`: the
    /// type's `unit_flags & 0x4000000` (`+0x2b4`), the hero digit `1` of its
    /// `OBJ_MASK` — the six government patriots and a scenario's heroes
    /// (`docs/GOLDEN.md` §149.11, §151.1).
    pub(crate) fn type_is_hero(&self, ty: usize) -> bool {
        self.tables.unit_types[ty]
            .tree
            .and_then(|t| self.tables.tech_tree.types.get(t))
            .and_then(|d| d.kind.unit())
            .is_some_and(|x| x.hero)
    }

    /// `Leader::track_unit_type`, and the two lines every one of its call
    /// sites carries beside it: `control` and **`active`**.
    ///
    /// `active` is not a census output. `Unit::set_type@00612fa0:74,284`
    /// moves `num_units`, `control` and `active` in one guarded block in
    /// each direction, and `Objects::init_unit@0065e0c0:92,174` undoes all
    /// three when the new unit turns out to be a squad follower; the
    /// sweep's own recount (`Leader::plan_strategy@006b9620:127,508`) only
    /// re-derives every two hundred frames what these writers have been
    /// keeping live. Modelling the recount alone left `active` a stale
    /// snapshot — 31 against the original's 32 on 62 of run91's 86 blocks,
    /// item 303. `docs/AI.md` §37.
    ///
    /// Keeping the four on one statement is the same reasoning as
    /// [`Sim::track_tree_queued`]: they agree by construction rather than
    /// by inspection.
    pub fn track_unit_type(&mut self, who: Player, ty: usize, delta: i32) {
        let pop = self.tables.unit_types[ty].price.pop;
        let group = self.tables.unit_types[ty].group;
        let muster = &mut self.roster.muster[who as usize];
        muster.by_type[ty] += delta;
        muster.control += pop * delta;
        if let Some(g) = group {
            muster.by_group[g] += delta;
        }
        self.ai.ai[who as usize].census.active += delta;
        self.track_civilian_type(who, ty, delta);
        // `track_unit_type:62–69`: a `SPECIALFORCES` type's own count decides
        // `leader_flags & 0x20000` (item 4400). The arm is skipped only for a
        // militia counted from its building, which is never this lineage.
        let sf = self.tables.unit_types[ty].tree.is_some_and(|t| {
            t == SPECIALFORCES
                || (t < self.tables.tech_tree.types.len()
                    && self.tables.tech_tree.is(t, SPECIALFORCES, false))
        });
        if sf && let Some(b) = self.leaders.special_forces.get_mut(who as usize) {
            *b = self.roster.muster[who as usize].by_type[ty] != 0;
        }
    }

    /// The live half of the census's civilian counts (item 1398,
    /// `docs/AI.md` §103): `Leader::track_unit_type@006e0dd0` moves
    /// `peasants` (`+0x978`) and `scholars` (`+0x97c`) by the type's
    /// predicate, and `Unit::set_type@00612fa0` and `Unit::close@0060ee50`
    /// move `caras` (`+0x980`), so a unit born or closed between two
    /// sweeps is already in the count `create_units` and `make_stuff` read.
    /// The sweep zeroes and recounts them, as the original's does.
    pub(crate) fn track_civilian_type(&mut self, who: Player, ty: usize, delta: i32) {
        let worker = self.tables.unit_types[ty].worker;
        // The live writer uses is_caravan (including Merchant Fleets),
        // while the periodic census counts the land CARA lineage alone.
        // A sweep can drop a fleet from caras before its close subtracts
        // one. docs/AI.md §177 holds this observed asymmetry.
        let caravan = self.tables.unit_types[ty]
            .cols
            .flag2(crate::ai::ai_load::uflags2::FLAG2_CARAVAN);
        // `scouts` (`+0x988`) is the third arm of the same chain —
        // `role & 0x10` on a type neither peasant nor scholar — and no
        // sweep recounts it (`docs/AI.md` §219).
        let scout = self.tables.unit_types[ty]
            .cols
            .is(crate::ai::ai_load::role::ROLE_SCOUT);
        let census = &mut self.ai.ai[who as usize].census;
        match worker {
            crate::orders::Worker::Citizen => census.peasants += delta,
            crate::orders::Worker::Scholar => census.scholars += delta,
            crate::orders::Worker::None if caravan => census.caras += delta,
            crate::orders::Worker::None => {}
        }
        if scout && matches!(worker, crate::orders::Worker::None) {
            census.scouts += delta;
        }
    }
}

/// `SPECIALFORCES` (`TypeIndex` 0x4b), the lineage
/// `Leader::track_unit_type@006e0dd0`'s jammer arm asks (item 4400).
const SPECIALFORCES: crate::tech::TypeId = 0x4b;
