//! `Wall::process@00640450`'s **site recruiter**: an unfinished wonder or
//! fort of a computer leader calls a citizen in (`docs/AI.md` §69).
//! `Build::process@0061edf0`'s **repair recruit** shares its search: a
//! computer's city past half its hits calls a citizen to repair it
//! (`docs/AI.md` §167, item 4594).
//!
//! Every 32 frames phased by `o`, inside the same `(frame + o) & 31` block
//! as the under-attack decay and **ahead of the `helpers` reset**, a site
//! that is not active (`WallData::is_active`, `+8 & 4`) and whose owner is
//! not human (`leader_flags & 4`) takes this arm when it is a wonder
//! (`BuildData::is_wonder`, Build vslot `+0x2c`) or its type is a fort
//! (`ObjectTypeData::is_fort`, vslot `+0xfc`, by the PDB's method record)
//! with no damage (`+0x24`). It wants `max(4, helpers)` builders, one more
//! for each rival's unbuilt wonder of the same type that is ahead of it but
//! not far ahead, and while `helpers` is short of that it asks
//! `ObjectsData::find_unit@0065ca80(site, SEARCH_FRIENDLY, who, 0xf00,
//! 0x200, FILTER_TYPE 0x32, FILTER_NOT_BUSY)` for one citizen and hands it
//! `add_build_order(site, QUEUE_NEW, 0)` — no action bit, which is how the
//! dump tells this order from `produce_building`'s swarm (`UNITORDER flags
//! 0` on run202's block 15383).
//!
//! `helpers` is read before this frame's reset, so it is the number of
//! builders that worked the site since the last one. A wonder `do_move`
//! has just stripped of its builder is exactly the case: Great Lakes'
//! Pyramids `1/2026`, placed on 15382 with `1/70` swarmed onto it, the
//! swarm's approach refused the same frame and both orders gone — and
//! then, on the site's own phase (15382 + 2026 = 544 × 32), `1/70` is the
//! nearest citizen that is not busy and is sent straight back.

use crate::Sim;
use crate::combat::Obj;
use crate::orders::{Body, QueuePos, index};
use crate::world::{Cell, Pos, vector_dist};

/// `max(4, helpers)`: the floor of builders a recruiting site wants.
const MIN_BUILDERS: i32 = 4;

/// The recruit's reach, `0xf00` — twenty tiles, in world units.
const RECRUIT_RANGE: i32 = 0xf00;

/// `Build::process@0061edf0`'s repair recruit's reach, `0x1e00` — forty
/// tiles, in world units (`61fea1`).
const CITY_REPAIR_RANGE: i32 = 0x1e00;

/// `__real_3eb33333`, the `0.35f` a rival's progress is compared against,
/// as the exact binary fraction the float holds: `0x333333 | 0x800000`
/// over `2^25`.
const RIVAL_EARLY: (i64, i64) = (11_744_051, 1 << 25);

impl Sim {
    /// The recruit arm, for building `b` on a frame where its `(frame + o)
    /// & 31` is zero. The caller has already taken the arm's two outer
    /// gates — not active, not a human's — and has **not** yet reset
    /// `helpers`; [`Sim::oil_platform_abandoned`] has run first.
    pub(crate) fn site_recruit(&mut self, b: usize) {
        let bd = &self.buildings[b];
        // `BuildData::is_wonder@00472320`, the range `0x20d < type < 0x21f`
        // — the Forbidden City's `Ident` is not `Wonder`, its flag is (group
        // 5; A8 row 29).
        let wonder = self.is_wonder_site(b);
        if std::env::var("RON_DEBUG_ORPHAN")
            .is_ok_and(|s| crate::ai::ai_make::debug_make_wanted(&s, self.frame))
        {
            eprintln!(
                "RECRUIT f{} enter o={} who={} wonder={wonder} helpers={} damage={}",
                self.frame, bd.index, bd.owner, bd.helpers, bd.damage
            );
        }
        let fort = bd
            .ty
            .is_some_and(|t| crate::cities::build::is_fort(&self.tables.build_types, t))
            && bd.damage == 0;
        if !wonder && !fort {
            return;
        }
        let helpers = bd.helpers;
        let mut want = helpers.max(MIN_BUILDERS);
        if wonder {
            want += self.rival_wonders(b);
        }
        let early_out = helpers >= want;
        let (who, at) = (bd.owner, bd.pos);
        let probe = std::env::var("RON_DEBUG_ORPHAN")
            .is_ok_and(|s| crate::ai::ai_make::debug_make_wanted(&s, self.frame));
        if probe {
            let me = &self.buildings[b];
            for bd in self.buildings.iter() {
                if bd.ty == me.ty {
                    eprintln!(
                        "RECRUIT   same-type o={}/{} alive={} active={} jc={} ct={} ally={} clock={:?} live_ct={}",
                        bd.owner,
                        bd.index,
                        bd.alive,
                        bd.active,
                        bd.job_counter,
                        bd.constr_time,
                        self.is_ally(bd.owner, who),
                        bd.clock,
                        self.construct_time_of(self.building_by_o(bd.owner, bd.index).unwrap())
                    );
                }
            }
            for (w, e) in self.leaders.endgame.iter().enumerate() {
                eprintln!(
                    "RECRUIT   leader {w} defeated={:?} timer={} ally={}",
                    self.leaders.defeated.get(w),
                    e.wonderwin_timer,
                    self.is_ally(w as crate::Player, who)
                );
            }
        }
        if probe {
            eprintln!(
                "RECRUIT f{} who={who} site o={} helpers={helpers} want={want} at=({},{}) reg={:?}",
                self.frame,
                self.buildings[b].index,
                at.x,
                at.y,
                self.world.region_of(at.cell())
            );
            for u in self.units_by_o(who) {
                let un = &self.units[u];
                let d = vector_dist((un.pos.x - at.x).abs(), (un.pos.y - at.y).abs());
                if d > 2 * RECRUIT_RANGE {
                    continue;
                }
                eprintln!(
                    "RECRUIT   u o={} ty={:?} alive={} on_map={} pos=({},{}) reg={:?} d={d} action={:?}",
                    un.index,
                    un.ty,
                    un.alive(),
                    un.on_map,
                    un.pos.x,
                    un.pos.y,
                    self.world.region_of(un.pos.cell()),
                    self.action_of(u).map(|i| un.orders[i].index())
                );
            }
        }
        if early_out {
            return;
        }
        let Some(u) = self.find_idle_citizen(who, at, RECRUIT_RANGE) else {
            if probe {
                eprintln!("RECRUIT f{} none found", self.frame);
            }
            return;
        };
        if probe {
            eprintln!("RECRUIT f{} pick o={}", self.frame, self.units[u].index);
        }
        self.add_build_order(u, b, QueuePos::New, false);
    }

    /// **The city building's repair recruit** (item 4594, `docs/AI.md`
    /// §80.2 H12): `Build::process@0061edf0`, `61fe00`..`61feed`, in the
    /// same `(frame + o) & 63` block as the capture re-test and after it.
    /// The caller skips it when the re-test found an enemy (`%edi`, the
    /// search's answer, is `−1` unless the building was eligible and an
    /// enemy stood within `0xc00`). Then, in the listing's order: the
    /// owner is not human (`leader_flags & 4`), the building is a city
    /// (`WallData::can_capture@00471360`, `is(VILLAGE)`), its damage
    /// (`+0x24`) exceeds half its `hits(0)` (vslot `+0x11c`, `cltd; sub;
    /// sar`, rounded toward zero), its city's `city_flags & 2`
    /// (`no_heal`, the heal's veto) is clear, and the owner's
    /// `get_diff() > 1`. The nearest not-busy citizen within `0x1e00`
    /// (forty tiles, the `0x200` region gate, the site recruiter's
    /// `find_unit` at twice its reach) takes `add_repair_order(o, who,
    /// QUEUE_NEW, 0)` — no action bit. A gatherer is not busy: row 133's
    /// who=2 pulls its Citizen `2/72` off the walk to its Oil Well onto
    /// its capital `2/2000` (damage 5,949) on frame 1904.
    pub(crate) fn city_repair_recruit(&mut self, b: usize) {
        let bd = &self.buildings[b];
        let who = bd.owner;
        if self.cities.nation[who as usize].human
            || !self.building_is_city(b)
            || bd.damage <= bd.hits_now() / 2
        {
            return;
        }
        // SEAM: a city building always carries its city in the original
        // (`+0x72` indexes the owner's list unchecked); one without is
        // taken as refusing.
        let Some(c) = bd.city else {
            return;
        };
        if self.cities.cities[c].no_heal || self.ai_difficulty() <= 1 {
            return;
        }
        let at = bd.pos;
        let Some(u) = self.find_idle_citizen(who, at, CITY_REPAIR_RANGE) else {
            return;
        };
        self.add_repair_order(u, b, QueuePos::New, false);
    }

    /// **The oil platform's arm** (`Wall::process@00640450`, `64050e`–
    /// `640588`; `docs/AI.md` §162), inside the recruiter's block and ahead
    /// of it: on `(frame + o) & 0x7f == 0`, a site whose type `is(0x1a6, 0)`
    /// (the type's vslot `+0x60`, the lineage test) and that no unit of its
    /// owner targets is disbanded (`Object::disband(0)`) and `Wall::process`
    /// returns. The search is `ObjectsData::find_unit@0065ca80(site,
    /// SEARCH_FRIENDLY, who, −1, 0, FILTER_TARGET, o, who, FILTER_ALL)`:
    /// range −1 walks the owner's whole list, and `FILTER_TARGET` (11, the
    /// arm at `0067dfa4` of `Search::valid_filter`'s table at `0067e57c`)
    /// asks `UnitData::get_action@00608450` — the action, never a queued
    /// order — for its `get_target_order` (order vslot `+0xb4`, by the
    /// PDB's method record) and compares that order's `ox`/`whom`
    /// (`+0x8`/`+0xc`) with the site. A citizen holding the site two orders
    /// down its stack does not keep it: run679's `1/10`, on `Build 2026`
    /// with `Build 2037` beneath, and the Oil Platform `1/2037` gone on
    /// frame 1419 (1419 + 2037 = 27 × 128).
    ///
    /// Returns whether the site was disbanded.
    pub(crate) fn oil_platform_abandoned(&mut self, b: usize, frame: i64) -> bool {
        let bd = &self.buildings[b];
        if bd.phase(frame) & 0x7f != 0
            || !bd.ty.is_some_and(|t| {
                crate::cities::build::is(
                    &self.tables.build_types,
                    t,
                    crate::cities::build::Ident::OilPlatform,
                )
            })
        {
            return false;
        }
        let who = bd.owner;
        let targeted = (0..self.units.len()).any(|u| {
            let unit = &self.units[u];
            unit.alive() && unit.on_map && unit.owner == who && self.action_targets_building(u, b)
        });
        if targeted {
            return false;
        }
        self.disband_building(b, false);
        true
    }

    /// `FILTER_TARGET`'s test on one unit: its action's target order names
    /// building `b`. The `TargetOrder` classes whose target can be a
    /// building in this crate — build, repair, garrison, gather, attack and
    /// a cast; a follow or a guard names a unit.
    pub(crate) fn action_targets_building(&self, u: usize, b: usize) -> bool {
        let unit = &self.units[u];
        let Some(i) = self.action_of(u) else {
            return false;
        };
        match unit.orders[i].body {
            Body::Build(t) | Body::Repair(t) => t == b,
            Body::Garrison { building, .. } => building == b,
            Body::Gather(g) => g.building == b,
            // vslot `+0xb4`'s raw `(ox, whom)` against the site's own
            // `(o, who)`: the action's pair, never the copy (item 5084).
            Body::Attack(_) => {
                self.action_attack_pair(u)
                    == Some((self.buildings[b].index, self.buildings[b].owner))
            }
            Body::Cast(c) => c.target == Some(Obj::Building(b)),
            _ => false,
        }
    }

    /// `BuildData::is_wonder@00472320`: the type's range flag, which the
    /// Forbidden City carries and its `Ident` does not.
    fn is_wonder_site(&self, b: usize) -> bool {
        self.buildings[b]
            .ty
            .is_some_and(|t| self.tables.build_types[t].wonder)
    }

    /// The wonder's extra builders, over the leaders that are seated
    /// (`flags & 3 == 3`) and not this one's ally (`LeaderData::is_ally`,
    /// which answers 1 for the owner's own slot): **a leader whose wonder
    /// clock runs (`wonderwin_timer`, `+0x44c`, nonzero) counts one**, and
    /// its wonders are not walked; any other counts one for every unbuilt
    /// wonder of the same type whose progress is ahead of this one's and
    /// either under twice it or under `0.35`.
    ///
    /// The timer arm (item 4766, `docs/RECGAME.md` §13.5): `Wall::process
    /// @00640450`'s leader loop tests `+0x44c` before the walk of
    /// `unbuilt_wonders.lists[leader]`, and on nonzero adds one instead.
    /// run1797's who=1 starts its clock on 4376 (`wonderwin_stamp` 4376,
    /// timer 1, in the leaders record), and on 4387 who=2's wonder site
    /// `2/2014`, five builders strong, wants six and pulls its Citizen
    /// `2/40` off its gather.
    ///
    /// Progress is `job_counter / construct_time(0)` in the original, two
    /// `float` quotients. Here each comparison is the exact rational one,
    /// cross-multiplied in `i64`; a zero construct time compares false
    /// everywhere, as the float's infinity or NaN does, and leaves the
    /// timer arm's count. SEAM: the two part only where a quotient's
    /// rounding to `float` lands it on the other side of a bound, and
    /// `construct_time(0)` (Build vslot `+0x18c`) is read as the stored
    /// `constr_time`; no capture on file has two leaders building the same
    /// wonder.
    fn rival_wonders(&self, b: usize) -> i32 {
        let me = &self.buildings[b];
        let (j0, c0) = (i64::from(me.job_counter), i64::from(me.constr_time));
        let who = me.owner;
        let rival = |w: usize| {
            !self.leaders.defeated.get(w).copied().unwrap_or(true)
                && !self.is_ally(w as crate::Player, who)
        };
        let clock = |w: usize| {
            self.leaders
                .endgame
                .get(w)
                .is_some_and(|e| e.wonderwin_timer != 0)
        };
        let mut extra = (0..self.leaders.endgame.len())
            .filter(|&w| rival(w) && clock(w))
            .count() as i32;
        if c0 <= 0 {
            return extra;
        }
        for (o, bd) in self.buildings.iter().enumerate() {
            if o == b || !bd.alive || bd.active || bd.ty != me.ty || bd.owner == who {
                continue;
            }
            let w = bd.owner as usize;
            if !rival(w) || clock(w) {
                continue;
            }
            let (j, c) = (i64::from(bd.job_counter), i64::from(bd.constr_time));
            if c <= 0 {
                continue;
            }
            let ahead = j0 * c < j * c0;
            let close = j * c0 < 2 * j0 * c;
            let early = j * RIVAL_EARLY.1 < RIVAL_EARLY.0 * c;
            if ahead && (close || early) {
                extra += 1;
            }
        }
        extra
    }

    /// `ObjectsData::find_unit@0065ca80` as the recruiter calls it: the
    /// **nearest** of `who`'s own citizens (`SEARCH_FRIENDLY` is case 1 of
    /// `Search::valid_search@0067daa0`, the searcher's own leader) that is
    /// on the map, not busy, and in the tile region of `at`'s cell (the
    /// `0x200` flag), within `range` world units by `vector_dist`.
    ///
    /// - `FILTER_TYPE 0x32` is arm 0 of `Search::valid_filter`'s table
    ///   (`0067dbc3`): `ObjectData::is(PEASANTS, 1)`, the strict lineage.
    /// - `FILTER_NOT_BUSY` (12) is arm 11 (`0067e019`, read off the
    ///   listing): `SubObjectData::is_unit` (vslot `+0x18`, by the PDB),
    ///   then `UnitData::action_type` ∈ {NONE, GATHER, MOVE_TO}. A
    ///   gatherer is not busy.
    ///
    /// Both walks keep `<=` against the running best, so a tie goes to the
    /// **last** candidate in walk order. The list walk (while `total_units`
    /// is under `circle_radius[5]`) is the owner's units in `o` order; the
    /// circle walk is the cells of the ring in circle order, each cell's
    /// object chain from its head.
    pub(crate) fn find_idle_citizen(
        &self,
        who: crate::Player,
        at: Pos,
        range: i32,
    ) -> Option<usize> {
        let region = self.world.region_of(at.cell());
        let root = self
            .tables
            .tech_tree
            .types
            .iter()
            .position(|d| d.kind.is_unit())?;
        let fits = |u: usize| -> Option<i32> {
            let unit = &self.units[u];
            if !unit.alive() || !unit.on_map || unit.owner != who {
                return None;
            }
            let citizen = unit
                .ty
                .and_then(|r| self.tables.unit_types[r].tree)
                .is_some_and(|t| self.tables.tech_tree.is(t, root, true));
            if !citizen {
                return None;
            }
            let action = self
                .action_of(u)
                .map_or(index::NONE, |i| unit.orders[i].index());
            if !matches!(action, index::NONE | index::GATHER | index::MOVE_TO) {
                return None;
            }
            if self.world.region_of(unit.pos.cell()) != region {
                return None;
            }
            let d = vector_dist((unit.pos.x - at.x).abs(), (unit.pos.y - at.y).abs());
            (d <= range).then_some(d)
        };
        let mut best: Option<(i32, usize)> = None;
        let take = |u: usize, best: &mut Option<(i32, usize)>| {
            if let Some(d) = fits(u)
                && best.is_none_or(|(bd, _)| d <= bd)
            {
                *best = Some((d, u));
            }
        };
        let circle = crate::ai::ai_place::circle();
        let ring = ((range + 0x2ff) / 0x300) as usize;
        let live = self.total_units();
        if live < circle.radius[ring] {
            let mut mine: Vec<usize> = (0..self.units.len())
                .filter(|&u| self.units[u].owner == who)
                .collect();
            mine.sort_by_key(|&u| self.units[u].index);
            for u in mine {
                take(u, &mut best);
            }
        } else {
            let c0 = at.cell();
            let width = self.world.width() as usize;
            for i in 0..circle.radius[ring] {
                let c = Cell::new(c0.x + circle.x[i], c0.y + circle.y[i]);
                if !self.world.contains(c) || self.world.region_of(c) != region {
                    continue;
                }
                let mut next = self.terrain.chain_heads[(c.y as usize) * width + (c.x as usize)];
                while let Some(u) = next {
                    next = self.units[u].down;
                    take(u, &mut best);
                }
            }
        }
        best.map(|(_, u)| u)
    }
}

#[cfg(test)]
mod tests;
