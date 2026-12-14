//! `Army::find_muster_spot@006f5cc0` as steps over a view (item 3348,
//! `docs/ARMY.md` §13): the cell beside a target city an army forms at.
//! [`find_muster_spot_steps`] is the original's control flow in its order;
//! [`MusterView`] is what it reads and the callees it makes, which
//! [`SimMuster`] answers from the crate's [`Sim`] and
//! `sweep/army_find_muster_spot.rs` from the emulated original's windows.
//! The method's account is on [`Sim::find_muster_spot`].
//!
//! Every method of the view is **one reach into the original**: the object
//! methods are each a fresh `objects[tw][i]->vtable[0xac]()` and then one read
//! on what it answered, which is how the original asks (it never keeps the
//! record between questions), so the sweep's per-call windows are answered in
//! the same order and the recorded calls hold the order itself.
//!
//! The target and the chain of its city's buildings are **handles**: the
//! original's are indices into the target owner's object row (`param_1`, then
//! the type record's `+0x74` link), the crate's are positions in
//! [`SimMuster`]'s `elems`.

use crate::ai::army::Army;
use crate::combat::Obj;
use crate::movement::Angle;
use crate::world::{Cell, MOVE_49, Owner, Pos, vector_dist};
use crate::{Player, Sim};

/// What `find_muster_spot` reads of the army, the leaders, the objects, the
/// world and the other armies, and the callees it makes.
pub trait MusterView {
    /// `this+0x94`, the army's leader.
    fn who(&self) -> i32;
    /// `param_2`, the target's owner (its row of the object table).
    fn tw(&self) -> i32;
    /// `param_1`, the target's handle.
    fn first(&self) -> i32;
    /// `param_3 != 0`: the 7 x 7 neighbourhood.
    fn wide(&self) -> bool;
    /// `this+0x24 != 0`.
    fn navy(&self) -> bool;
    /// `this+0x2`, the army's slot.
    fn slot(&self) -> i32;
    /// `this+0x8`, the army's region.
    fn reg(&self) -> i32;
    /// `this+0x2c = h`.
    fn set_hurry(&mut self, h: i32);
    /// `(this+0x48, this+0x4c)`.
    fn muster(&self) -> (i32, i32);
    /// Writes `(this+0x48, this+0x4c)`.
    fn set_muster(&mut self, x: i32, y: i32);
    /// The army's point as a cell: `div_3_table[this+0x38 >> 8]`, `[this+0x3c >> 8]`.
    fn army_cell(&self) -> (i32, i32);
    /// `find_angle@0092d130(dx, dy)`.
    fn find_angle(&mut self, dx: i32, dy: i32) -> i32;
    /// `this+0x50 = a`.
    fn set_angle(&mut self, a: i32);
    /// Whether leader `b` is `a`'s friend: `b == leaders[a].+8`, or each
    /// side's diplomacy toward the other is 2 (`LeaderData::is_ally`).
    fn friend(&mut self, a: i32, b: i32) -> bool;
    /// `leaders[who].flags & 0x700 != 0`: it can transport.
    fn transports(&self) -> bool;
    /// The world's width and height in cells (`worldc +0`, `+4`).
    fn world_cells(&self) -> (i32, i32);

    /// `objects[tw][i]->vtable[0xac]()->+0x24 != 0`.
    fn elem_damaged(&mut self, i: i32) -> bool;
    /// `objects[tw][i]->vtable[0xac]()->+0x60 & 0x20`.
    fn elem_under_attack(&mut self, i: i32) -> bool;
    /// `objects[tw][i]->vtable[0xac]()->+0x74`: the next handle, negative for none.
    fn elem_next(&mut self, i: i32) -> i32;
    /// `objects[tw][i]`'s point as a cell (`div_3_table[(+0x10 ^ 0x63637) >> 8]`, `+0x14`).
    fn elem_cell(&self, i: i32) -> (i32, i32);
    /// `find_unit(point of i, SEARCH_ENEMY, who, 0x900, 0x200, FILTER_COMBAT, 0, 0,
    /// FILTER_DOMAIN, 0, 0)`: an enemy combat unit **on land** (`type +0x218 == 0`,
    /// `Search::valid_filter`'s `FILTER_DOMAIN` arm at `0067e06b`).
    fn find_combat(&mut self, i: i32) -> i32;
    /// `find_unit(point of i, SEARCH_ENEMY, who, 0x1200, 0x200, FILTER_TARGET, i, tw,
    /// FILTER_DOMAIN, 0, 0)`: an enemy land unit targeting `i`.
    fn find_target(&mut self, i: i32) -> i32;
    /// `find_building(point of i, SEARCH_ENEMY, who, 0x1200, 0x200, FILTER_COMBAT, 0, 0)`.
    fn find_building(&mut self, i: i32) -> i32;
    /// `count(this, COUNT_SIEGE, 0)`.
    fn siege(&mut self) -> i32;
    /// `objects.field_0x200 >= 0`: the row a search result lies in.
    fn found_row_ok(&self) -> bool;
    /// A search result's point as a cell.
    fn found_cell(&self, f: i32) -> (i32, i32);

    /// `objects[tw][param_1]->vtable[0xac]()->+0x8 & 0x20`: the target's type is a city's.
    fn target_type_city(&mut self) -> bool;
    /// `BuildData::is_unassimilated` of the city's building (`vtable[0xac]()->+0x72`
    /// names the city, its record `+0x5e`/`+0x8` the building, `vtable[0x3c]()` its data).
    fn city_unassimilated(&mut self) -> bool;
    /// `CityData::get_radius` of the city that call named.
    fn city_radius(&mut self) -> i32;
    /// `objects[tw][param_1]->+0x8 & 0x20`: the target is a city.
    fn target_is_city(&self) -> bool;
    /// `objects[tw][param_1]->vtable[0xac]()->+0x72`: the target's city, negative for none.
    fn target_city(&mut self) -> i32;
    /// `cities[tw][c]->+0x4`.
    fn city_flags(&self, c: i32) -> i32;
    /// Writes `cities[tw][c]->+0x4`.
    fn set_city_flags(&mut self, c: i32, f: i32);
    /// `div_3_table[cities[tw][c]->+0xc >> 8]`, `[+0x10 >> 8]`: the city's cell, for the fallback.
    fn city_cell(&self, c: i32) -> (i32, i32);

    /// `armies[who].count`.
    fn armies(&self) -> i32;
    /// `armies[who].list[j]->valid != 0`.
    fn army_valid(&self, j: i32) -> bool;
    /// `armies[who].list[j]->+0x48`, `+0x4c`.
    fn army_muster(&self, j: i32) -> (i32, i32);

    /// `WData.flags` of the cell, as a `u16`.
    fn cell_flags(&self, x: i32, y: i32) -> i32;
    /// `WData.land` of the cell, a signed byte.
    fn cell_land(&self, x: i32, y: i32) -> i32;
    /// `WData.region` of the cell, a signed short.
    fn cell_region(&self, x: i32, y: i32) -> i32;
    /// `WData.who` of the cell, a signed byte: `-1` for none.
    fn cell_owner(&self, x: i32, y: i32) -> i32;
    /// `lands[class].move_rate`.
    fn move_rate(&self, class: i32) -> i32;
}

/// The original's control flow; the return is its `eax` (the last in-bounds
/// candidate's verdict, or 1), as a bool.
pub fn find_muster_spot_steps<V: MusterView>(v: &mut V) -> bool {
    let (who, tw, first, navy) = (v.who(), v.tw(), v.first(), v.navy());
    v.set_hurry(0);
    let mut local_c = false;
    if v.friend(who, tw) && !navy {
        v.set_muster(-1, -1);
        if first >= 0 {
            let mut i = first;
            loop {
                if v.elem_damaged(i) && v.elem_under_attack(i) {
                    let mut f = v.find_combat(i);
                    if f < 0 {
                        f = v.find_target(i);
                        if f < 0 && v.siege() != 0 {
                            f = v.find_building(i);
                        }
                    }
                    if f >= 0 && v.found_row_ok() {
                        let (fx, fy) = v.found_cell(f);
                        v.set_muster(fx, fy);
                        let (tx, ty) = v.elem_cell(first);
                        let a = v.find_angle(fx - tx, fy - ty);
                        v.set_angle(a);
                        v.set_hurry(1);
                        return true;
                    }
                    let (mx, my) = v.muster();
                    if mx < 0 || my < 0 {
                        let (cx, cy) = v.elem_cell(i);
                        v.set_muster(cx, cy);
                    }
                }
                i = v.elem_next(i);
                if i < 0 {
                    break;
                }
            }
        }
        let (mx, my) = v.muster();
        if mx < 0 || my < 0 {
            let (tx, ty) = v.elem_cell(first);
            v.set_muster(tx, ty);
        }
        let (_, h) = v.world_cells();
        let (mx, my) = v.muster();
        v.set_muster(mx, if my < h - 1 { my + 1 } else { my - 1 });
        let (mx, my) = v.muster();
        let (tx, ty) = v.elem_cell(first);
        let a = v.find_angle(mx - tx, my - ty);
        v.set_angle(a);
    }

    let (ax, ay) = v.army_cell();
    let mut inner = if !v.target_type_city() || navy {
        5
    } else if v.city_unassimilated() {
        4
    } else {
        let r = v.city_radius();
        let mut inner = ((r + ((r >> 31) & 3)) >> 2) + 1;
        if v.siege() == 0 && who != tw {
            inner /= 2;
        }
        inner
    };
    let walk = if v.wide() { 0x31 } else { 9 };
    let scored = if navy { 0x19 } else { 9 };
    let outer = (inner + (3 * i32::from(navy) + 1) * 2).min(0x40);
    // The tables hold 0x41 rings; a ring below the first is none.
    inner = inner.max(0);
    let circle = crate::ai::ai_place::circle();
    let (lo, hi) = (circle.radius[inner as usize], circle.radius[outer as usize]);
    let (w, h) = v.world_cells();
    let slot = v.slot();
    let reg = v.reg();
    let any_land = !navy && v.transports();

    // The best candidate so far: its score, its ring index, its cell.
    let mut best_score = 0;
    let mut best_idx = 999_999;
    let mut best: Option<(i32, i32)> = None;
    let mut i = lo;
    while i < hi {
        let (cx, cy) = (ax + circle.x[i], ay + circle.y[i]);
        if cx >= 0 && cy >= 0 && cx < w && cy < h {
            // Not too near another army of mine — the first that is ends the
            // candidate's walk before it scores, so it cannot win, and
            // leaves the last verdict as it was.
            let mut too_near = false;
            for j in 0..v.armies() {
                if j != slot && v.army_valid(j) {
                    let near = if v.friend(tw, who) { 4 } else { 2 };
                    let (mx, my) = v.army_muster(j);
                    if vector_dist((cx - mx).abs(), (cy - my).abs()) <= near {
                        too_near = true;
                        break;
                    }
                }
            }
            if !too_near {
                let mut score = 0;
                let mut out = false;
                for (j, &(dx, dy)) in MOVE_49[..walk].iter().enumerate() {
                    let (nx, ny) = (cx + dx, cy + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h {
                        out = true;
                        break;
                    }
                    if !navy {
                        // The neighbour's own neighbour in the same
                        // direction: another leader's cell — not mine, not
                        // a friend's, not the target owner's — is out.
                        let (mx, my) = (nx + dx, ny + dy);
                        if mx >= 0 && my >= 0 && mx < w && my < h {
                            let o = v.cell_owner(mx, my);
                            if o != -1 && !v.friend(who, o) && o != tw {
                                out = true;
                                break;
                            }
                        }
                    }
                    if j >= scored {
                        continue;
                    }
                    let nreg = v.cell_region(nx, ny);
                    if !(nreg == reg || (any_land && nreg < 0x41)) {
                        out = true;
                        break;
                    }
                    let f = v.cell_flags(nx, ny);
                    let land = v.cell_land(nx, ny);
                    // `WorldData::is_ocean`: not half land, and land 1 or 2.
                    let water = f & 0x100 == 0 && (land == 1 || land == 2);
                    // The five tests `WorldData::get_land` runs.
                    let class = if f & 4 != 0 {
                        3
                    } else if f & 0x20 != 0 {
                        4
                    } else if f & 0x50 != 0 {
                        5
                    } else if f & 8 != 0 {
                        ((f & 0x800) | 0x3000) >> 11
                    } else if water && f & 0x800 != 0 {
                        7
                    } else {
                        land
                    };
                    let admissible = if navy {
                        water
                    } else {
                        !water && class != 5 && class != 4 && class != 3
                    };
                    if !admissible {
                        out = true;
                        break;
                    }
                    if f & 0x4000 == 0 {
                        score += v.move_rate(class);
                    } else if navy && j > 8 {
                        score += 10;
                    }
                }
                local_c = !out;
                if !out && best_score < score {
                    best_score = score;
                    best = Some((cx, cy));
                    best_idx = i as i32;
                }
            }
            // The early stop: more than 0x28 entries past the best.
            if i as i32 - best_idx > 0x28 {
                local_c = true;
                break;
            }
        }
        i += 1;
    }
    if let Some((bx, by)) = best {
        v.set_muster(bx, by);
        let a = v.find_angle(bx - ax, by - ay);
        v.set_angle(a);
        if v.target_is_city() && who == tw {
            let c = v.target_city();
            if c >= 0 {
                let f = v.city_flags(c);
                if f & 1 != 0 {
                    v.set_city_flags(c, f & !0x2000);
                }
            }
        }
        return local_c;
    }

    // No cell. A land army at a city centre that is not a friend's, or whose
    // type is damaged: the city's cell, one row down.
    if !navy && v.target_is_city() && (!v.friend(who, tw) || v.elem_damaged(first)) {
        let c = v.target_city();
        let (cx, cy) = v.city_cell(c);
        v.set_muster(cx, cy);
        let (_, h) = v.world_cells();
        let (mx, my) = v.muster();
        v.set_muster(mx, if my < h - 1 { my + 1 } else { my - 1 });
        let (mx, my) = v.muster();
        let a = v.find_angle(mx - ax, my - ay);
        v.set_angle(a);
        return true;
    }
    // An active, untroubled city centre of my own: the mark §12 divides by
    // 20, and the caller sees the failure.
    if v.target_is_city() && who == tw {
        let c = v.target_city();
        if c >= 0 {
            let f = v.city_flags(c);
            if f & 3 == 1 {
                v.set_city_flags(c, f | 0x2000);
            }
        }
    }
    local_c
}

/// The siege muster's building search radius, `0x1200`
/// (`Army::find_muster_spot@006f5cc0`'s third search, `docs/ARMY.md` §27).
pub(crate) const SIEGE_BUILDING_RADIUS: i32 = 0x1200;

/// What one handle of the chain is, as the crate holds it.
struct Elem {
    /// The building, for a building target's chain.
    b: Option<usize>,
    pos: Pos,
    damaged: bool,
    under_attack: bool,
}

/// [`MusterView`] on the crate's state: the army `slot` of `who`, the target
/// `target` and its city's chain.
pub struct SimMuster<'a> {
    sim: &'a mut Sim,
    who: Player,
    slot: usize,
    tw: Player,
    wide: bool,
    /// The target, then the buildings after it in its city's chain.
    elems: Vec<Elem>,
    /// The target's city, when it is the city's centre.
    city: Option<(usize, usize)>,
    /// What the searches found, as cells.
    found: Vec<Cell>,
}

impl<'a> SimMuster<'a> {
    pub fn new(sim: &'a mut Sim, who: Player, slot: usize, target: Obj, wide: bool) -> Self {
        let tw = sim.owner_of(target);
        let elems = match target {
            Obj::Building(b) => {
                let chain: Vec<usize> = match sim.buildings[b].city {
                    Some(c) => {
                        let ch = sim.city_chain(c);
                        ch.iter()
                            .position(|&x| x == b)
                            .map_or_else(|| vec![b], |at| ch[at..].to_vec())
                    }
                    None => vec![b],
                };
                chain
                    .into_iter()
                    .map(|m| {
                        let bd = &sim.buildings[m];
                        Elem {
                            b: Some(m),
                            pos: bd.pos,
                            damaged: bd.damage != 0,
                            under_attack: bd.is_under_attack(),
                        }
                    })
                    .collect()
            }
            Obj::Unit(_) => vec![Elem {
                b: None,
                pos: sim.pos_of(target),
                damaged: false,
                under_attack: false,
            }],
        };
        let city = match target {
            Obj::Building(b) => sim.buildings[b]
                .city
                .filter(|&c| sim.cities.cities[c].building == b)
                .map(|c| (b, c)),
            Obj::Unit(_) => None,
        };
        SimMuster {
            sim,
            who,
            slot,
            tw,
            wide,
            elems,
            city,
            found: Vec::new(),
        }
    }

    fn army(&self) -> &Army {
        &self.sim.ai.armies[self.who as usize].list[self.slot]
    }

    fn army_mut(&mut self) -> &mut Army {
        &mut self.sim.ai.armies[self.who as usize].list[self.slot]
    }

    fn found_at(&mut self, p: Cell) -> i32 {
        self.found.push(p);
        (self.found.len() - 1) as i32
    }
}

impl MusterView for SimMuster<'_> {
    fn who(&self) -> i32 {
        i32::from(self.who)
    }
    fn tw(&self) -> i32 {
        i32::from(self.tw)
    }
    fn first(&self) -> i32 {
        0
    }
    fn wide(&self) -> bool {
        self.wide
    }
    fn navy(&self) -> bool {
        self.army().navy
    }
    fn slot(&self) -> i32 {
        self.slot as i32
    }
    fn reg(&self) -> i32 {
        self.army().reg.map_or(-1, i32::from)
    }
    fn set_hurry(&mut self, h: i32) {
        self.army_mut().hurry = h;
    }
    fn muster(&self) -> (i32, i32) {
        let m = self.army().muster;
        (m.x, m.y)
    }
    fn set_muster(&mut self, x: i32, y: i32) {
        self.army_mut().muster = Cell { x, y };
    }
    fn army_cell(&self) -> (i32, i32) {
        let c = self.army().pos.cell();
        (c.x, c.y)
    }
    fn find_angle(&mut self, dx: i32, dy: i32) -> i32 {
        crate::movement::find_angle(dx, dy).0
    }
    fn set_angle(&mut self, a: i32) {
        self.army_mut().muster_angle = Angle(a);
    }
    fn friend(&mut self, a: i32, b: i32) -> bool {
        // Total: a leader outside the table is nobody's friend.
        let n = self.sim.territory.players.len() as i32;
        (0..n).contains(&a) && (0..n).contains(&b) && self.sim.is_ally(a as Player, b as Player)
    }
    fn transports(&self) -> bool {
        self.sim.transport_level(self.who) as i32 != 0
    }
    fn world_cells(&self) -> (i32, i32) {
        (self.sim.world.width(), self.sim.world.height())
    }

    fn elem_damaged(&mut self, i: i32) -> bool {
        self.elems[i as usize].damaged
    }
    fn elem_under_attack(&mut self, i: i32) -> bool {
        self.elems[i as usize].under_attack
    }
    fn elem_next(&mut self, i: i32) -> i32 {
        if (i as usize) + 1 < self.elems.len() {
            i + 1
        } else {
            -1
        }
    }
    fn elem_cell(&self, i: i32) -> (i32, i32) {
        let c = self.elems[i as usize].pos.cell();
        (c.x, c.y)
    }
    fn find_combat(&mut self, i: i32) -> i32 {
        let p = self.elems[i as usize].pos;
        // `FILTER_DOMAIN, 0` (item 4159's sixth residue): run1075's staged
        // ship `0/20` beside a damaged building of who=1's capital hurried
        // army 0 on its 2300 tick in this crate alone.
        let land = Some(crate::territory::attrition::Domain::Land);
        if std::env::var("RON_PROBE_5253").is_ok() && self.who == 6 && (4580..=4586).contains(&self.sim.frame) {
            let e = &self.elems[i as usize];
            eprintln!(
                "M5253 frame {} slot {} elem {i} b {:?} pos {:?} cell {:?} damaged {} ua {} found {:?}",
                self.sim.frame, self.slot, e.b.map(|b| (self.sim.buildings[b].owner, self.sim.buildings[b].index)), p, p.cell(), e.damaged, e.under_attack,
                self.sim.nearest_enemy_attacker_in(self.who, p, 0x900, land).map(|u| (self.sim.units[u].owner, self.sim.units[u].index, self.sim.units[u].pos, self.sim.units[u].pos.cell()))
            );
            for (j, e) in self.elems.iter().enumerate() {
                let b = e.b.map(|b| (self.sim.buildings[b].owner, self.sim.buildings[b].index, self.sim.buildings[b].hits, self.sim.buildings[b].health, self.sim.buildings[b].active));
                let n = self.sim.nearest_enemy_attacker_in(self.who, e.pos, 0x900, land).map(|u| (self.sim.units[u].owner, self.sim.units[u].index, self.sim.units[u].pos.cell()));
                eprintln!("  E5253 {j} b {b:?} pos {:?} cell {:?} region {:?} damaged {} ua {} nearest {n:?}", e.pos, e.pos.cell(), self.sim.world.region_of(e.pos.cell()), e.damaged, e.under_attack);
            }
            for k in 0..self.sim.units.len() {
                let u = &self.sim.units[k];
                if !u.alive() || !u.on_map || u.is_gaia() || u.owner >= crate::world::PLAYER_SLOTS || !self.sim.is_enemy(self.who, u.owner) {
                    continue;
                }
                let d = crate::world::vector_dist((u.pos.x - p.x).abs(), (u.pos.y - p.y).abs());
                if d <= 0x1400 {
                    eprintln!(
                        "  C5253 {}/{} ti {} d {d} pos {:?} cell {:?} region {:?} dom {:?} attack {} combat {} cellchain {}",
                        u.owner, u.index,
                        u.ty.map_or(-1, |t| self.sim.tables.unit_types[t].type_index as i64),
                        u.pos, u.pos.cell(), self.sim.world.region_of(u.pos.cell()), u.kind.domain,
                        self.sim.attack_of(Obj::Unit(k)), self.sim.profile(Obj::Unit(k)).combat_role,
                        self.sim.cell_chain(u.pos.cell()).contains(&k)
                    );
                }
            }
        }
        match self.sim.nearest_enemy_attacker_in(self.who, p, 0x900, land) {
            Some(u) => {
                let c = self.sim.units[u].pos.cell();
                self.found_at(c)
            }
            None => -1,
        }
    }
    /// `find_unit(point of i, SEARCH_ENEMY, who, 0x1200, 0x200, FILTER_TARGET,
    /// i, tw, FILTER_DOMAIN, 0, 0)` as [`Sim::find_unit_walk`] walks it
    /// (item 4794, `docs/RECGAME.md` §14.3): the **nearest** enemy land unit
    /// whose action targets the building, the last of a tie. This crate took
    /// the first such unit in its storage order: run1848's 8640 tick, who=2's
    /// four armies chasing the attackers of building 147 mustered at `1/79`'s
    /// cell (22, 9), 3399 off, where the original's took `1/80`'s (23, 11),
    /// 3025 off. `FILTER_TARGET` is [`Sim::action_targets_building`].
    fn find_target(&mut self, i: i32) -> i32 {
        let e = &self.elems[i as usize];
        let (who, p) = (self.who, e.pos);
        let Some(b) = e.b else {
            return -1;
        };
        let sim = &*self.sim;
        let found = sim.find_unit_walk(p, 0x1200, |k| {
            let u = &sim.units[k];
            u.alive()
                && u.on_map
                && sim.valid_search(3, who, u.owner)
                && sim.action_targets_building(k, b)
                && u.kind.domain == crate::territory::attrition::Domain::Land
        });
        match found {
            Some((_, u)) => {
                let c = self.sim.units[u].pos.cell();
                self.found_at(c)
            }
            None => -1,
        }
    }
    fn find_building(&mut self, i: i32) -> i32 {
        let p = self.elems[i as usize].pos;
        match self
            .sim
            .find_enemy_combat_building(self.who, p, SIEGE_BUILDING_RADIUS)
        {
            Some(b) => {
                let c = self.sim.buildings[b].pos.cell();
                self.found_at(c)
            }
            None => -1,
        }
    }
    fn siege(&mut self) -> i32 {
        self.sim.army_count_siege(self.who, self.slot)
    }
    fn found_row_ok(&self) -> bool {
        true
    }
    fn found_cell(&self, f: i32) -> (i32, i32) {
        let c = self.found[f as usize];
        (c.x, c.y)
    }

    fn target_type_city(&mut self) -> bool {
        self.city.is_some()
    }
    fn city_unassimilated(&mut self) -> bool {
        self.city
            .is_some_and(|(b, _)| self.sim.building_unassimilated(b))
    }
    fn city_radius(&mut self) -> i32 {
        self.city.map_or(0, |(_, c)| self.sim.radius_of(c))
    }
    fn target_is_city(&self) -> bool {
        self.city.is_some()
    }
    fn target_city(&mut self) -> i32 {
        self.city.map_or(-1, |(_, c)| c as i32)
    }
    fn city_flags(&self, c: i32) -> i32 {
        let city = &self.sim.cities.cities[c as usize];
        i32::from(city.alive) | i32::from(city.no_heal) << 1 | i32::from(city.no_muster) << 13
    }
    fn set_city_flags(&mut self, c: i32, f: i32) {
        self.sim.cities.cities[c as usize].no_muster = f & 0x2000 != 0;
    }
    fn city_cell(&self, c: i32) -> (i32, i32) {
        let p = self.sim.cities.cities[c as usize].pos.cell();
        (p.x, p.y)
    }

    fn armies(&self) -> i32 {
        self.sim.ai.armies[self.who as usize].list.len() as i32
    }
    fn army_valid(&self, j: i32) -> bool {
        self.sim.ai.armies[self.who as usize].list[j as usize].valid
    }
    fn army_muster(&self, j: i32) -> (i32, i32) {
        let m = self.sim.ai.armies[self.who as usize].list[j as usize].muster;
        (m.x, m.y)
    }

    fn cell_flags(&self, x: i32, y: i32) -> i32 {
        i32::from(self.sim.world.cell_data(Cell { x, y }).flags)
    }
    fn cell_land(&self, x: i32, y: i32) -> i32 {
        i32::from(self.sim.world.cell_data(Cell { x, y }).land)
    }
    fn cell_region(&self, x: i32, y: i32) -> i32 {
        self.sim
            .world
            .region_of(Cell { x, y })
            .map_or(-1, i32::from)
    }
    fn cell_owner(&self, x: i32, y: i32) -> i32 {
        match self.sim.world.owner(Cell { x, y }) {
            Owner::None => -1,
            Owner::Ambiguous => -2,
            Owner::Player(p) => i32::from(p),
        }
    }
    fn move_rate(&self, _class: i32) -> i32 {
        Sim::LAND_MOVE_RATE
    }
}

/// The muster's enemy search (item 4159's sixth residue moved it here from
/// `ai/army.rs`, beside its domain-filtered caller in [`SimMuster`]).
impl Sim {
    /// **`ObjectsData::find_building@0065d260(point, SEARCH_ENEMY, who,
    /// radius, 0x200, FILTER_COMBAT, 0, 0)`**, as the siege muster asks it
    /// (item 4672, `docs/ARMY.md` §27): the enemy combat building nearest
    /// `at`, or `None`.
    ///
    /// - **The circle arm.** `(radius + 0x2ff) / 0x300` is 6 for `0x1200`
    ///   (`<= 9`), so the walk is the cells
    ///   `circle_x/y[..circle_radius[6]]` round `at`'s cell, in bounds,
    ///   each cell's building chain; a building lies in its centre's cell
    ///   (the arm `Sim::find_dock_near`'s sea search already walks), from
    ///   its head, so a tie in one cell keeps the oldest (item 5088, 5062's
    ///   B 4.25; this walked the cell by slot).
    /// - **`0x200`, the region flag**: a cell whose `WData` region (`+4`)
    ///   is not `at`'s cell's is skipped whole.
    /// - **The gates**: a leader below eight that `valid_search` admits as
    ///   `who`'s enemy; vslots `+0xc` (`SubObjectData::is_active`, alive)
    ///   and `+0x4c` (`WallData::is_active`, finished); and
    ///   `valid_filter`'s arm 8 (`FILTER_COMBAT`, `0067de47`, read off the
    ///   listing): on a building (vslot `+0x1c`, `0041e0e0`, `mov eax, 1`)
    ///   **not a city** (`+8 & 0x20` set refuses, `67de77`), finished
    ///   again, its type's attack (`+0x1e8`) non-zero, and `hits_left`
    ///   (vslot `+0x114`) non-zero.
    /// - **The distance is `vector_dist` in tiles** (listing
    ///   `0065d471`–`0065d4b5`: `sar 6` through `div_3_table` on both
    ///   points), the winner test `<=` against the best and the bound, so
    ///   a tie goes to the last in walk order. The bound, in tiles, never
    ///   binds inside six cells.
    pub(crate) fn find_enemy_combat_building(
        &self,
        who: Player,
        at: Pos,
        radius: i32,
    ) -> Option<usize> {
        let types = &self.tables.build_types;
        let cand = |b: usize| {
            let bd = &self.buildings[b];
            bd.alive
                && bd.active
                && bd.owner < crate::world::PLAYER_SLOTS
                && self.is_enemy(who, bd.owner)
                && !self.building_is_city(b)
                && bd.ty.is_some_and(|t| types[t].attack != 0)
                && bd.health > 0
        };
        let circ = crate::ai::ai_place::circle();
        let home = at.cell();
        let region = self.world.region_of(home);
        let (w, h) = (self.world.width(), self.world.height());
        let a = at.tile();
        let mut best: Option<(i32, usize)> = None;
        for k in 0..circ.radius[((radius + 0x2ff) / 0x300) as usize] {
            let cell = Cell::new(home.x + circ.x[k], home.y + circ.y[k]);
            if cell.x < 0 || cell.y < 0 || cell.x >= w || cell.y >= h {
                continue;
            }
            if self.world.region_of(cell) != region {
                continue;
            }
            for b in self.buildings_on_chain(cell).filter(|&b| cand(b)) {
                let p = self.buildings[b].pos.tile();
                let d = vector_dist((p.x - a.x).abs(), (p.y - a.y).abs());
                if d <= radius && best.is_none_or(|(e, _)| d <= e) {
                    best = Some((d, b));
                }
            }
        }
        best.map(|(_, b)| b)
    }

    /// `find_unit(SEARCH_ENEMY, FILTER_COMBAT)`: the nearest enemy unit of
    /// `who` with an attack within `range` of `p`.
    ///
    /// **`FILTER_COMBAT` is an attack and the combat role** (item 4691):
    /// `Search::valid_filter@0067dbb0`'s arm 8 takes the unit branch at
    /// `0067debf`, which returns `type +0x1e8 != 0` and then `type +0x2c8
    /// >> 16 & 1`, the type's `role & 0x10000`. A Citizen (TI 50) has an
    /// attack of 40 and no combat role, so it is no combat unit. run1797's
    /// three who=2 Citizens beside who=1's newly taken city `1/2067` on
    /// 3619 hurried army 0's muster in this crate alone, and its move on
    /// 3620 stabled the wagons, siege and generals in the city
    /// (`docs/GROUPS.md` §6.5) where the original marched them.
    ///
    /// The search's leader loop stops at eight (`world::PLAYER_SLOTS`), so
    /// gaia's animals are not in its space at all — and asking the diplomacy
    /// question about them is what panicked the first fuzzed seed.
    pub(crate) fn nearest_enemy_attacker(&self, who: Player, p: Pos, range: i32) -> Option<usize> {
        self.nearest_enemy_attacker_in(who, p, range, None)
    }

    /// [`Self::nearest_enemy_attacker`] with `find_unit`'s second filter
    /// `FILTER_DOMAIN, d` when `domain` is `Some(d)`:
    /// `Search::valid_filter@0067dbb0`'s arm for it (`0067e06b`) is
    /// `type +0x218 == d`, [`crate::Unit::kind`]'s domain.
    ///
    /// **The walk is [`Self::find_unit_walk`]'s, and a tie goes to the last**
    /// (item 5121, `docs/RECGAME.md` §32.2): `ObjectsData::find_unit@0065ca80`
    /// compares `<=` on both of its walks. This crate scanned storage order
    /// and kept the first of a tie. Row 72's 5611 tick (run2208): who=5's
    /// `find_muster_spot` on its element `5/2037` found who=2's `2/19` and
    /// `2/151` both at `vector_dist` 1932; ours took `2/19`, cell (80, 50),
    /// and the original `2/151`, cell (80, 49), so armies 2 and 4 formed
    /// 192 off a different cell's centre.
    pub(crate) fn nearest_enemy_attacker_in(
        &self,
        who: Player,
        p: Pos,
        range: i32,
        domain: Option<crate::territory::attrition::Domain>,
    ) -> Option<usize> {
        self.find_unit_walk(p, range, |i| {
            let u = &self.units[i];
            u.alive()
                && u.on_map
                && !u.is_gaia()
                && self.is_enemy(who, u.owner)
                && domain.is_none_or(|d| u.kind.domain == d)
                && self.attack_of(Obj::Unit(i)) != 0
                && self.profile(Obj::Unit(i)).combat_role
        })
        .map(|(_, i)| i)
    }
}

impl crate::Sim {
    /// `ObjectsData::find_building@0065d260(x, y, SEARCH_ENEMY, me, 0x300,
    /// 0x200, FILTER_COMBAT, 0, 0) >= 0`, the siege test of
    /// `Army::do_forming@006f43c0` and `Army::march_to_target@006f4d80`.
    ///
    /// **It is [`Self::find_enemy_combat_building`] at `0x300`** (item 5006,
    /// `docs/RECGAME.md` §19.6.1): ring 1 of the circle round the point's
    /// cell, the point's cell region, and `valid_filter`'s **building** arm.
    /// That arm (`0067de66`–`0067debc`) asks vslot `+0x1c`, which a building
    /// answers 1, then refuses a city (`+8 & 0x20`, `67de77`) and an
    /// unfinished building (vslot `+0x4c`), and keeps one whose type's
    /// `attack` (`+0x1e8`) and `hits_left` (vslot `+0x114`) are non-zero. The
    /// `+0x2c8 >> 16 & 1` test at `0067debf` is the **unit** arm: it reads
    /// the units table (`0xc0aec0`), and a building never reaches it.
    ///
    /// Item 4919 read that unit arm as the building's
    /// (`garrison_max & 0x10000`), within one cell. Row 138's case on 10234
    /// was who=2's **city** `2/2029` (`attack` 80), 432 units off, which the
    /// city test refuses, so that row stands either way. Row 96's on 12991
    /// is who=2's `2/2021` (`attack` 120, `garrison_max` 5), 228 units from
    /// who=1's army 0's point (19004, 4956). The original's search returns
    /// 2021 (`step4.py` on run1973's packet, `006f450c`: `eax` `0x7e5`), and
    /// the army sends its three siege units to the point and guards on them.
    /// The stand-in refused the tower and moved the whole group: group 64's
    /// `form` 0 against −1, `order_num` 55 against 53.
    pub(crate) fn army_enemy_combat_building_near(
        &self,
        who: crate::Player,
        p: crate::world::Pos,
    ) -> bool {
        self.find_enemy_combat_building(who, p, 0x300).is_some()
    }
}
