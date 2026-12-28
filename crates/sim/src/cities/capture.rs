//! **`Build::check_capture@006276a0`** — the capture test, step for step
//! (item 3356; `docs/CITIES.md` §7.2).
//!
//! The function is one tall conditional: a city building at zero asks
//! whether the attackers in its radius outweigh the defenders, and if they
//! do, hands the city over. [`check_capture_steps`] is that, over a
//! [`CaptureView`] that names every access it makes, in the order it makes
//! them: [`SimCapture`] answers from this crate's state, and the sweep
//! (`crates/sim/tests/sweep/build_check_capture.rs`) answers from the
//! emulated original's windows.
//!
//! **The walk is the original's.** The tally does not scan the object lists:
//! it walks `circle_x`/`circle_y` out to `circle_radius[ring]` round the
//! building's cell and follows each cell's chain (`WorldData::get_down`,
//! then `+0x2c`/`+0x2e` of each object) — so an object is counted only when
//! its *cell* lies in the octagon, whatever its distance (`docs/CITIES.md`
//! §7.2). [`SimCapture`] builds the chains for the objects near the building
//! once a call; the crate keeps no chain for buildings.
//!
//! **The village arm is the original's dead code** (item 5174, ledger
//! A-10; `docs/CITIES.md` §7.1). The crate keeps no counterpart of a
//! building's `flags & 0x20`, so [`SimCapture::centre`] answers yes for
//! every city. That is the original's answer too: `SubObject::init` sets
//! the bit from the same lineage test `check_capture_eligible` asks, and
//! no writer clears it on a live building, so the village arm
//! (`swap_team`, the console's sound and message, the hand-over notice) is
//! never entered on either side; its methods are inert.

use std::collections::BTreeMap;

use crate::combat::Obj;
use crate::world::{Cell, Pos, vector_dist};
use crate::{Player, Sim};

/// Everything `Build::check_capture` reads or does, one method an access,
/// in the order the function makes them (a method that is a stubbed call
/// in the sweep logs it there). `H` names a chain element: the sweep's
/// `(list, index)` pair, the `Sim`'s candidate number.
pub trait CaptureView {
    type H: Copy + PartialEq;
    /// `BuildData::check_capture_eligible@0062d1d0`.
    fn eligible(&mut self) -> bool;
    /// The building's `+0x28` short: `inside_down`, negative when empty.
    fn inside_down(&mut self) -> i32;
    /// `objects[who][o]`'s vslot `+0xac` record, `build_masks |= 0x4000`.
    fn eject_pending(&mut self);
    /// The byte at `+0x9`.
    fn owner(&mut self) -> i32;
    /// The building itself, as a chain element would name it.
    fn building(&mut self) -> Self::H;
    /// `flags & 0x20`: a city centre, not a village.
    fn centre(&mut self) -> bool;
    /// The building's `x`/`y` (`+0x10`/`+0x14` ^ `0x63637`).
    fn building_pos(&mut self) -> (i32, i32);
    /// `div_3_table[i]`.
    fn div3(&mut self, i: i32) -> i32;
    /// `leaders[who]`'s `+0x8`.
    fn leader_id(&mut self, who: i32) -> i32;
    /// `leaders[who]`'s flags word: bit 0 in use, bit 1 alive.
    fn leader_flags(&mut self, who: i32) -> i32;
    /// `leaders[who]`'s `+0x74 + 4 * other`.
    fn relation(&mut self, who: i32, other: i32) -> i32;
    /// `leadersc[who]`'s `+0x74 + 4 * leader`.
    fn relation_const(&mut self, who: i32, leader: i32) -> i32;
    /// `LeaderData::is_ally@006edb50` on `leaders[who]`.
    fn is_ally(&mut self, who: i32, other: i32) -> bool;
    /// `LeaderData::is_enemy@006ebaa0` on `leaders[who]`.
    fn is_enemy(&mut self, who: i32, other: i32) -> bool;
    /// `objects[who][idx]`.
    fn handle(&mut self, who: i32, idx: i32) -> Self::H;
    /// The object's type's `+0x218`: 0 land, 1 and 2 not.
    fn kind(&mut self, h: Self::H) -> i32;
    /// Vslot `+0x18`: a unit.
    fn is_unit(&mut self, h: Self::H) -> bool;
    /// `units[who][idx]`'s `unit_masks & 1`: a decoy.
    fn decoy(&mut self, h: Self::H) -> bool;
    /// Vslot `+0x120`.
    fn can_capture(&mut self, h: Self::H) -> bool;
    /// The type's `unit_flags & 0x8000000`: a missile.
    fn missile(&mut self, h: Self::H) -> bool;
    /// The object's `flags & 1`.
    fn in_use(&mut self, h: Self::H) -> bool;
    /// The list the element lives in: its owner.
    fn player(&mut self, h: Self::H) -> i32;
    /// `Search::valid_filter@0067dbb0` on the element, filter 8.
    fn valid_filter(&mut self, h: Self::H) -> bool;
    /// The element's `x`/`y`.
    fn pos(&mut self, h: Self::H) -> (i32, i32);
    /// Vslot `+0xec`: what it counts for in a capture.
    fn value(&mut self, h: Self::H) -> i32;
    /// Vslot `+0x20`: a building.
    fn is_building(&mut self, h: Self::H) -> bool;
    /// A defending building's extra weight: vslot `+0xac` record's type's
    /// vslot `+0xfc` (a fort), and `num_inside(1)` of the record.
    fn garrison_weight(&mut self, h: Self::H) -> i32;
    /// The building's `visible` bit for `who` raised, and `update_local_seen`
    /// asked, when the bit was not already up.
    fn reveal(&mut self, h: Self::H, who: i32);
    /// The city's `+0x20` stamp.
    fn city_stamp(&mut self) -> i32;
    /// The city's `+0x28` strength.
    fn city_strength(&mut self) -> i32;
    /// The building's `+0x72` short: its city's number in its owner's list.
    fn city_index(&mut self) -> i32;
    /// The city's `+0x60` byte.
    fn city_founder(&mut self) -> i32;
    /// The city's `+0x5f` byte.
    fn city_race(&mut self) -> i32;
    /// `game->frame`.
    fn frame(&mut self) -> i32;
    /// `constants->city_capture_radius`.
    fn city_capture_radius(&mut self) -> i32;
    /// `constants->unit_respond_range`.
    fn unit_respond_range(&mut self) -> i32;
    /// `WorldData::valid(&x, &y)`.
    fn valid_tile(&mut self, x: i32, y: i32) -> bool;
    /// `WorldData::get_down`: its answer, and the head of the cell's chain
    /// it wrote (`None` for a negative index).
    fn get_down(&mut self, x: i32, y: i32) -> (bool, Option<Self::H>);
    /// The land id at the tile (`+0x134`, `+4`, a short).
    fn tile_region(&mut self, x: i32, y: i32) -> u16;
    /// The element's `+0x2c`/`+0x2e` link, `None` for a negative index.
    fn next(&mut self, h: Self::H) -> Option<Self::H>;
    /// `Cities::capture_city@00733380(taker, city, owner)`; `ecx` is the
    /// register the caller last left (a leaders row, or the city number).
    /// Answers the new city's number.
    fn capture_city(&mut self, taker: i32, city: i32, owner: i32, ecx: i32) -> i32;
    /// `cities[taker][city].capture_strength = v`.
    fn set_city_strength(&mut self, taker: i32, city: i32, v: i32);
    /// The village arm: vslot `+0x94`, `swap_team(who)`; the new object's
    /// number, negative when the swap failed.
    fn swap_team(&mut self, who: i32) -> i32;
    /// A failed swap: `Object::die(0, -1, 0.0)` (`Build`'s own, or the
    /// vtable's `+0x158`).
    fn die(&mut self);
    /// `MiscAccess::console->who`.
    fn console_who(&mut self) -> i32;
    /// `SoundGlobal::play(console, sound)`.
    fn play(&mut self, sound: i32);
    /// The captured notice: the new object's name through the message
    /// window.
    fn announce(&mut self, new: i32, who: i32);
    /// The new object's data record's vslot `+0x1a8(0, 1, 0)`.
    fn activate_new(&mut self, new: i32, who: i32);
    /// The building's own vslot `+0x150(0, -1, 0)`.
    fn close_old(&mut self);
    /// The new object's data record's `mask_me(1, 2)`.
    fn mask_new(&mut self, new: i32, who: i32);
}

/// `Build::check_capture@006276a0(this, idx, who)`: the captor is
/// `objects[who][idx]`. Answers the executable's `eax`: 1 when ownership
/// changed.
pub fn check_capture_steps<V: CaptureView>(v: &mut V, idx: i32, p2: i32) -> i32 {
    if !v.eligible() {
        return 0;
    }
    if v.inside_down() >= 0 {
        v.eject_pending();
        return 0;
    }
    let who = v.owner();
    // The captor is not the owner's own leader, or the two are not allied
    // both ways, or the owner is out; and the captor is not out.
    let lid = v.leader_id(who);
    let apart = p2 != lid && (v.relation(who, p2) != 2 || v.relation_const(p2, lid) != 2);
    if !(apart || v.leader_flags(who) & 2 == 0) {
        return 0;
    }
    if v.leader_flags(p2) & 2 == 0 {
        return 0;
    }
    let captor = v.handle(p2, idx);
    if v.kind(captor) != 0 || !v.is_unit(captor) || v.decoy(captor) || !v.can_capture(captor) {
        return 0;
    }
    if v.missile(captor) {
        return 0;
    }
    let stamp = v.city_stamp();
    let age = v.frame().wrapping_sub(stamp);
    if age < 0x4b {
        return 0;
    }
    let centre = v.centre();
    let radius = if centre {
        v.city_capture_radius()
    } else {
        v.unit_respond_range()
    };
    let lim = radius.wrapping_mul(0xc0);
    let ring = lim.wrapping_add(0x2ff) / 0x300;
    let (bx, by) = v.building_pos();
    let (tx, ty) = (v.div3(bx >> 8), v.div3(by >> 8));
    let region = v.tile_region(tx, ty);
    let def_base = if age < 900 { v.city_strength() } else { 2 };
    let mine = if v.kind(captor) == 0 {
        v.value(captor)
    } else {
        0
    };
    let mut tally = [0i32; 8];
    tally[p2 as usize] = mine;
    tally[who as usize] = def_base;
    let (mut attackers, mut defenders) = (mine, def_base);
    let me = v.building();
    let circle = crate::ai::ai_place::circle();
    let ring_len = usize::try_from(ring)
        .ok()
        .and_then(|r| circle.radius.get(r).copied())
        .unwrap_or(0);
    for i in 0..ring_len {
        let (x, y) = (tx.wrapping_add(circle.x[i]), ty.wrapping_add(circle.y[i]));
        if !v.valid_tile(x, y) {
            continue;
        }
        let (down, head) = v.get_down(x, y);
        if !down || v.tile_region(x, y) != region {
            continue;
        }
        let mut cur = head;
        while let Some(h) = cur {
            cur = v.next(h);
            if h == me || h == captor {
                continue;
            }
            if !v.in_use(h) {
                continue;
            }
            let k = v.kind(h);
            if k == 2 || k == 1 {
                continue;
            }
            if v.is_unit(h) && v.decoy(h) {
                continue;
            }
            if !v.valid_filter(h) {
                continue;
            }
            let (ox, oy) = v.pos(h);
            let d = vector_dist(
                ox.wrapping_sub(bx).wrapping_abs(),
                oy.wrapping_sub(by).wrapping_abs(),
            );
            if d > lim {
                continue;
            }
            let mut val = v.value(h);
            let pl = v.player(h);
            if val != 0 && v.is_building(h) && pl == who {
                val = val.wrapping_add(v.garrison_weight(h));
                v.reveal(h, p2);
            }
            tally[pl as usize] = tally[pl as usize].wrapping_add(val);
            if pl == p2 || (v.is_ally(p2, pl) && v.is_enemy(who, pl)) {
                attackers = attackers.wrapping_add(val);
            } else if pl == who || (v.is_ally(who, pl) && v.is_enemy(p2, pl)) {
                defenders = defenders.wrapping_add(val);
            }
        }
    }
    if defenders >= attackers {
        return 0;
    }
    if centre {
        // The captor: the allied leader with the most in the radius.
        let (mut best, mut best_v) = (p2, 0);
        for k in 0..8 {
            if v.leader_flags(k) & 3 == 3
                && (k == p2 || v.is_ally(k, p2))
                && tally[k as usize] > best_v
            {
                best = k;
                best_v = tally[k as usize];
            }
        }
        let city = v.city_index();
        let founder = v.city_founder();
        let race = v.city_race();
        let mut taker = best;
        let mut ecx = city;
        let mut founded = false;
        if founder != who && founder != taker {
            ecx = 0x00e3_a390_i32.wrapping_add(taker.wrapping_mul(0x6eec));
            if v.is_ally(taker, founder) && v.leader_flags(founder) & 2 != 0 {
                taker = founder;
                founded = true;
            }
        }
        if !founded && race != who && race != taker {
            ecx = 0x00e3_a390_i32.wrapping_add(taker.wrapping_mul(0x6eec));
            if v.is_ally(taker, race) && v.leader_flags(race) & 2 != 0 {
                taker = race;
            }
        }
        let new = v.capture_city(taker, city, who, ecx);
        v.set_city_strength(taker, new, mine);
        return 1;
    }
    // The village arm.
    let new = v.swap_team(p2);
    if new < 0 {
        v.die();
        return 0;
    }
    let console = v.console_who();
    if who == console {
        v.play(0x86);
    }
    let console = v.console_who();
    if p2 == console {
        v.play(0x7c);
    }
    let console = v.console_who();
    if who == console || p2 == console {
        v.announce(new, p2);
    }
    v.activate_new(new, p2);
    v.close_old();
    v.mask_new(new, p2);
    1
}

/// A chain element of [`SimCapture`]: an object near the building, with the
/// link to the next object in its cell.
#[derive(Clone, Copy)]
struct Cand {
    obj: Obj,
    owner: i32,
    pos: Pos,
    next: Option<usize>,
}

/// [`CaptureView`] over the live [`Sim`]: `b` the building, `unit` the
/// captor.
pub(crate) struct SimCapture<'a> {
    s: &'a mut Sim,
    b: usize,
    c: usize,
    cands: Vec<Cand>,
    heads: BTreeMap<(i32, i32), usize>,
}

impl<'a> SimCapture<'a> {
    pub(crate) fn new(s: &'a mut Sim, b: usize, unit: usize) -> Self {
        let bp = s.buildings[b].pos;
        let c = s.buildings[b].city.unwrap_or(usize::MAX);
        let mut cands = vec![
            Cand {
                obj: Obj::Building(b),
                owner: i32::from(s.buildings[b].owner),
                pos: bp,
                next: None,
            },
            Cand {
                obj: Obj::Unit(unit),
                owner: i32::from(s.units[unit].owner),
                pos: s.units[unit].pos,
                next: None,
            },
        ];
        // The cells the walk can reach: the octagon is inside the square of
        // the ring's radius round the building's cell.
        let radius = if c == usize::MAX {
            0
        } else {
            s.tables.tuning.city_capture_radius
        };
        let reach = (radius.wrapping_mul(0xc0).wrapping_add(0x2ff) / 0x300).max(0);
        let home = bp.cell();
        let near = |p: Pos| {
            let q = p.cell();
            (q.x - home.x).abs() <= reach && (q.y - home.y).abs() <= reach
        };
        let mut chained: Vec<usize> = Vec::new();
        for (i, x) in s.units.iter().enumerate() {
            if !x.alive() || !x.on_map || !near(x.pos) {
                continue;
            }
            if i == unit {
                chained.push(1);
                continue;
            }
            cands.push(Cand {
                obj: Obj::Unit(i),
                owner: i32::from(x.owner),
                pos: x.pos,
                next: None,
            });
            chained.push(cands.len() - 1);
        }
        for (i, x) in s.buildings.iter().enumerate() {
            if !x.alive || !near(x.pos) {
                continue;
            }
            if i == b {
                chained.push(0);
                continue;
            }
            cands.push(Cand {
                obj: Obj::Building(i),
                owner: i32::from(x.owner),
                pos: x.pos,
                next: None,
            });
            chained.push(cands.len() - 1);
        }
        // Each cell's chain, in the order the objects were met.
        let mut heads: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        let mut tails: BTreeMap<(i32, i32), usize> = BTreeMap::new();
        for h in chained {
            let q = cands[h].pos.cell();
            let key = (q.x, q.y);
            match tails.insert(key, h) {
                Some(t) => cands[t].next = Some(h),
                None => {
                    heads.insert(key, h);
                }
            }
        }
        SimCapture {
            s,
            b,
            c,
            cands,
            heads,
        }
    }
}

impl CaptureView for SimCapture<'_> {
    type H = usize;
    fn eligible(&mut self) -> bool {
        self.s.capture_eligible(self.b)
    }
    fn inside_down(&mut self) -> i32 {
        if self.s.buildings[self.b].garrison.is_empty() {
            -1
        } else {
            0
        }
    }
    fn eject_pending(&mut self) {
        self.s.buildings[self.b].eject_pending = true;
    }
    fn owner(&mut self) -> i32 {
        i32::from(self.s.buildings[self.b].owner)
    }
    fn building(&mut self) -> usize {
        0
    }
    /// SEAM: the record's `0x20` flag has no counterpart here; every city
    /// building is a centre.
    fn centre(&mut self) -> bool {
        true
    }
    fn building_pos(&mut self) -> (i32, i32) {
        let p = self.s.buildings[self.b].pos;
        (p.x, p.y)
    }
    fn div3(&mut self, i: i32) -> i32 {
        i.div_euclid(3)
    }
    fn leader_id(&mut self, who: i32) -> i32 {
        who
    }
    fn leader_flags(&mut self, who: i32) -> i32 {
        match usize::try_from(who) {
            Ok(w) if w < self.s.territory.players.len() => {
                1 | if self.s.leaders.defeated.get(w).copied().unwrap_or(true) {
                    0
                } else {
                    2
                }
            }
            _ => 0,
        }
    }
    fn relation(&mut self, who: i32, other: i32) -> i32 {
        if self.s.allied_with(who as Player, other as Player) {
            2
        } else {
            0
        }
    }
    fn relation_const(&mut self, who: i32, leader: i32) -> i32 {
        if self.s.allied_with(who as Player, leader as Player) {
            2
        } else {
            0
        }
    }
    fn is_ally(&mut self, who: i32, other: i32) -> bool {
        match (u8::try_from(who), u8::try_from(other)) {
            (Ok(a), Ok(b)) => self.s.is_ally(a, b),
            _ => false,
        }
    }
    fn is_enemy(&mut self, who: i32, other: i32) -> bool {
        match (u8::try_from(who), u8::try_from(other)) {
            (Ok(a), Ok(b)) => self.s.is_enemy(a, b),
            _ => false,
        }
    }
    fn handle(&mut self, _who: i32, _idx: i32) -> usize {
        1
    }
    fn kind(&mut self, h: usize) -> i32 {
        match self.cands[h].obj {
            Obj::Unit(u) => i32::from(!matches!(
                self.s.units[u].kind.domain,
                crate::territory::attrition::Domain::Land
            )),
            Obj::Building(_) => 0,
        }
    }
    fn is_unit(&mut self, h: usize) -> bool {
        matches!(self.cands[h].obj, Obj::Unit(_))
    }
    fn decoy(&mut self, h: usize) -> bool {
        match self.cands[h].obj {
            Obj::Unit(u) => self.s.units[u].decoy,
            Obj::Building(_) => false,
        }
    }
    fn can_capture(&mut self, h: usize) -> bool {
        self.s.attack_of(self.cands[h].obj) != 0
    }
    fn missile(&mut self, h: usize) -> bool {
        self.s
            .profile(self.cands[h].obj)
            .has(crate::combat::mask::MISSILE)
    }
    fn in_use(&mut self, h: usize) -> bool {
        match self.cands[h].obj {
            Obj::Unit(u) => self.s.units[u].alive() && self.s.units[u].on_map,
            Obj::Building(b) => self.s.buildings[b].alive,
        }
    }
    fn player(&mut self, h: usize) -> i32 {
        self.cands[h].owner
    }
    /// **`Search::valid_filter(…, 8)`: only what is armed counts**
    /// (item 1099, `docs/CITIES.md` §7.2). The tally's loop asks the
    /// filter of every object before its distance, and entry 8 of the
    /// filter's jump table (`0067de47`, read off the PE's own table at
    /// `0067e57c`) answers, for a unit, `type->attack != 0 && (type->role
    /// & 0x10000)` — an armed combat type (`0067debf`–`0067deeb`) — and,
    /// for a building, `type->attack != 0`, not a city (`flags & 0x20`),
    /// finished (vslot `+0x4c`, `flags & 4`, `00472350`) and with hits
    /// left (vslot `+0x114`, `ObjectData::hits_left@006535c0`). A
    /// citizen, a scout, a house or a farm counts for neither side, and
    /// the defender's own buildings weigh 7 only when they can shoot.
    /// run347's game ends on it: the human's city falls on 5930 with
    /// eighteen AI soldiers round it against the human's five unarmed
    /// buildings, which this crate counted 35. Gaia is out of the tally
    /// (`world::PLAYER_SLOTS`): the original's local array has eight
    /// slots and nothing in the loop bounds the leader.
    fn valid_filter(&mut self, h: usize) -> bool {
        match self.cands[h].obj {
            Obj::Unit(u) => {
                let x = &self.s.units[u];
                !x.is_gaia()
                    && x.ty.is_some_and(|t| {
                        self.s.tables.unit_types[t].combat.attack != 0
                            && self.s.tables.unit_types[t].combat.combat_role
                    })
            }
            Obj::Building(b) => {
                let x = &self.s.buildings[b];
                x.ty.is_some_and(|t| self.s.tables.build_types[t].attack != 0)
                    && !self.s.building_is_city(b)
                    && x.active
                    && crate::cities::city::health_level(x.hits_now(), x.damage) <= 5
            }
        }
    }
    fn pos(&mut self, h: usize) -> (i32, i32) {
        (self.cands[h].pos.x, self.cands[h].pos.y)
    }
    fn value(&mut self, h: usize) -> i32 {
        match self.cands[h].obj {
            Obj::Unit(u) => self.s.unit_capture_value(u),
            Obj::Building(_) => 1,
        }
    }
    fn is_building(&mut self, h: usize) -> bool {
        matches!(self.cands[h].obj, Obj::Building(_))
    }
    fn garrison_weight(&mut self, h: usize) -> i32 {
        let Obj::Building(b) = self.cands[h].obj else {
            return 0;
        };
        let x = &self.s.buildings[b];
        let fort =
            x.ty.is_some_and(|t| crate::cities::build::is_fort(&self.s.tables.build_types, t));
        x.garrison.len() as i32 + if fort { 12 } else { 6 }
    }
    fn reveal(&mut self, h: usize, who: i32) {
        let Obj::Building(b) = self.cands[h].obj else {
            return;
        };
        let bit = 1u8.checked_shl(who as u32).unwrap_or(0);
        if self.s.buildings[b].visible & bit == 0 {
            self.s.buildings[b].visible |= bit;
            self.s.update_local_seen_build(b);
        }
    }
    fn city_stamp(&mut self) -> i32 {
        self.s.cities.cities[self.c].capture_stamp as i32
    }
    fn city_strength(&mut self) -> i32 {
        self.s.cities.cities[self.c].capture_strength
    }
    fn city_index(&mut self) -> i32 {
        self.c as i32
    }
    fn city_founder(&mut self) -> i32 {
        i32::from(self.s.cities.cities[self.c].founder)
    }
    fn city_race(&mut self) -> i32 {
        self.s.cities.cities[self.c].race.map_or(-1, i32::from)
    }
    fn frame(&mut self) -> i32 {
        self.s.frame as i32
    }
    fn city_capture_radius(&mut self) -> i32 {
        self.s.tables.tuning.city_capture_radius
    }
    fn unit_respond_range(&mut self) -> i32 {
        self.s.tables.tuning.unit_respond_range
    }
    fn valid_tile(&mut self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && x < self.s.world.width() && y < self.s.world.height()
    }
    fn get_down(&mut self, x: i32, y: i32) -> (bool, Option<usize>) {
        let head = self.heads.get(&(x, y)).copied();
        (head.is_some(), head)
    }
    fn tile_region(&mut self, x: i32, y: i32) -> u16 {
        self.s.world.region_of(Cell::new(x, y)).unwrap_or(0xffff)
    }
    fn next(&mut self, h: usize) -> Option<usize> {
        self.cands[h].next
    }
    fn capture_city(&mut self, taker: i32, _city: i32, owner: i32, _ecx: i32) -> i32 {
        self.s
            .capture_city(taker as Player, self.c, owner as Player)
            .map_or(-1, |n| n as i32)
    }
    fn set_city_strength(&mut self, _taker: i32, city: i32, v: i32) {
        if let Ok(n) = usize::try_from(city) {
            self.s.cities.cities[n].capture_strength = v;
        }
    }
    fn swap_team(&mut self, _who: i32) -> i32 {
        -1
    }
    fn die(&mut self) {}
    fn console_who(&mut self) -> i32 {
        -1
    }
    fn play(&mut self, _sound: i32) {}
    fn announce(&mut self, _new: i32, _who: i32) {}
    fn activate_new(&mut self, _new: i32, _who: i32) {}
    fn close_old(&mut self) {}
    fn mask_new(&mut self, _new: i32, _who: i32) {}
}

impl Sim {
    /// `Build::check_capture(B, o, who)` with an enemy unit as the would-be
    /// captor. Returns whether ownership changed. `docs/CITIES.md` §7.2;
    /// [`check_capture_steps`] over [`SimCapture`].
    pub fn check_capture(&mut self, b: usize, unit: usize) -> bool {
        // **A dead captor is no refusal** (item 5249, `docs/RECGAME.md`
        // §128): `Object::do_damage@0064a480:1319`–`:1322` hands the
        // attacker's own `+0xa`/`+0x9`, and the captor gate reads
        // `objects[who][o]` by its data alone (type domain, vslot `+0x18`,
        // the decoy bit, vslot `+0x120`, the type's `+0x1e4 & 0x8000000`)
        // and asks no vslot `+0xc`. So a round landing after its shooter
        // died still captures (run2439, row 88: who 0's capital `0/2000`
        // to `1/106` on 6157). The dead captor stays out of the cell chain
        // below, as theirs' removed object is. A city building with no
        // record behind it has nothing to capture; it still empties the
        // garrison first, as the test's own first two lines do.
        if self.buildings[b].city.is_none() {
            if self.capture_eligible(b) && !self.buildings[b].garrison.is_empty() {
                self.buildings[b].eject_pending = true;
            }
            return false;
        }
        let who = i32::from(self.units[unit].owner);
        let mut v = SimCapture::new(self, b, unit);
        check_capture_steps(&mut v, unit as i32, who) != 0
    }

    /// `UnitData::get_capture_value` for one figure.
    fn unit_capture_value(&self, i: usize) -> i32 {
        let u = &self.units[i];
        crate::cities::city::capture_value(u.kind.siege, u.squad_size, 1)
    }
}

impl Sim {
    /// The building record `Wall::swap_team@00640c00:18` makes a copy of
    /// `ty` by: `LeaderData::current_upgrade` of the new owner, so a Stable
    /// is an Auto Plant to an owner who holds one, a Dock a Shipyard two
    /// tiers on, and nothing is ever taken down a tier (item 5706, ledger
    /// A-20; `docs/CITIES.md` §7.5, 16 cells run). `ty` itself for a record
    /// outside the tree.
    pub(crate) fn newest_of_line(&self, who: Player, ty: usize) -> usize {
        let Some(t) = self.tables.build_types[ty].tree else {
            return ty;
        };
        let Some(p) = self.tech.get(who as usize) else {
            return ty;
        };
        let tree = &self.tables.tech_tree;
        let newest = tree.current_upgrade(&self.tables.setup, p, t);
        if newest == t {
            return ty;
        }
        self.build_record(newest).unwrap_or(ty)
    }

    /// `Build::swap_team` → `Wall::swap_team`'s copy of building `b` onto
    /// its new owner's `n`: what the hand-over carries across
    /// (`docs/CITIES.md` §7.5; moved here from `cities/city.rs`'s
    /// `swap_team` by item 4463, which added its last four arms).
    pub(crate) fn swap_team_copy(&mut self, b: usize, n: usize) {
        let old = self.buildings[b].clone();
        let bd = &mut self.buildings[n];
        bd.started = old.started;
        bd.active = old.active;
        bd.activated = old.activated;
        // `Wall::swap_team@00640c00:27` copies `build_masks` (`+0x60`) whole,
        // after `Build::clean_queue` has cleared `0x40` on an emptied queue:
        // every bit this crate keeps of it comes across (item 4871: the
        // sample's trainers `0/2008`, `0/2017`, `0/2025`, flagged
        // `regen_roads` by city 0's capture on 18137 and handed to who=3 by
        // the defeat walk, print 0x1100 as `3/2092`, `3/2094`, `3/2095` on
        // 18138 in the original and printed 0x1000 here).
        //
        // The mark (`0x4`) comes across with the word and its pair does not:
        // `Build::swap_team@00628210` writes neither `+0x7c` nor `+0x81`, so
        // the copy's first `do_attack` past its countdown finds nobody,
        // clears the bit and has not searched (item 5661, `docs/GROUPS.md`
        // §10.1).
        bd.ordered = old.ordered;
        bd.under_attack = old.under_attack;
        bd.queue.infinite = old.queue.infinite;
        bd.repeat_air = old.repeat_air;
        bd.regen_roads = old.regen_roads;
        bd.had_helpers = old.had_helpers;
        bd.gather_bumped = old.gather_bumped;
        bd.no_builder = old.no_builder;
        bd.jammed = old.jammed;
        bd.eject_pending = old.eject_pending;
        bd.job_counter = old.job_counter;
        bd.job_counter_2 = old.job_counter_2;
        bd.constr_time = old.constr_time;
        bd.construct_hits = old.construct_hits;
        bd.damage = old.damage;
        // Not `damage_frac`: `swap_team` copies `+0x24` and `+0x3a` and
        // leaves `+0x3b` the new record's 0 (`docs/AI.md` §230; run676's
        // Napata `1/2086`, captured at its ceiling with a fraction of 2,
        // prints 0).
        bd.founder = old.founder;
        bd.recharging = old.recharging;
        bd.clock = old.clock;
        // `Wall::swap_team@00640c00` copies `+0x62`/`+0x63` across: who has
        // ever seen it stays who had (item 2106: Napata `1/2086` reads 255
        // in the original on its capture frame, 2 here).
        bd.ever_seen = old.ever_seen;
        bd.ever_seen_completed = old.ever_seen_completed;
        // `Wall::swap_team@00640c00`, after the library: the flags byte is
        // the new record's `& 0x40` or'd with the old one's `& 0xbf`, and
        // `ObjectData::visible` (`+0x40`) is copied (item 4463: the Inca
        // capital `4/2000` taken on 3887 had shot the person, `visible` 8,
        // and was marked damaged, `0x10`; the copy read 0 and clear here).
        // Of the byte this crate keeps `0x10` and `0x80` as fields; `0x1`,
        // `0x2`, `0x4` are the copy's own and `0x20`, `0x40` the type's.
        bd.damage_marked = old.damage_marked;
        bd.attacking = old.attacking;
        bd.visible = old.visible;
        // `Build::swap_team@00628210:44`–`48`: the new building's `max_age`
        // is the larger of its own (its new owner's ages, `Build::init`)
        // and the old building's (item 4463).
        self.buildings[n].max_age_floor = self.build_max_age(b) as u8;
        // A non-flat gather building transfers its mining list in order.
        // Closing the old site must leave these tiles claimed by the copy.
        if self.walks_gather_tiles(b) {
            let tiles = std::mem::take(&mut self.buildings[b].gather_from);
            let mtn = std::mem::replace(&mut self.buildings[b].mtn, -1);
            let cliff = std::mem::replace(&mut self.buildings[b].cliff, -1);
            let new = &mut self.buildings[n];
            new.gather_from.extend(tiles);
            new.update_gather_capacity();
            new.mtn = mtn;
            new.cliff = cliff;
        }
        // `swap_team:75`–`81`, a farm (`TypeIndex` 0x1a1): the new building
        // takes the old one's `+0x78`, the `Farms` record is re-pointed at
        // it, and the old one's is −1, so its close frees nothing. The
        // record — crop cells, type, heights — is the same one, carried
        // across; `Build::init` made none for the copy (`param_6`), and
        // without this the activation's push gave it a new slot at the
        // list's end (item 4463).
        if let Some(slot) = self.cities.farm_order.iter().position(|&x| x == b) {
            self.cities.farm_order[slot] = n;
            self.buildings[n].farm = self.buildings[b].farm.clone();
        }
    }
}

impl Sim {
    /// The plunder of `Cities::capture_city` — `docs/CITIES.md` §8.3.
    pub(crate) fn plunder_on_capture(
        &mut self,
        a: Player,
        o: Player,
        c: usize,
        base: i32,
        was_capital: bool,
    ) {
        if base == 0 && !was_capital {
            return;
        }
        let old = &self.cities.cities[c];
        if old.unassimilated || (old.capture_stamp != 0 && self.frame - old.capture_stamp < 0x1195)
        {
            return;
        }
        let hero = self.cities.nation[a as usize].plunder_hero;
        // **A Russian victim steals only a city that is not its capital**
        // (item 5210, `docs/CITIES.md` §8.3): `capture_city@00733380:471`–
        // `:495` asks `has_tribe_bonus(O, 0xd)` and `RUSSIAN_PLUNDER_STEAL`,
        // then, on a game newer than `xpack_rtm_version` — every game this
        // crate plays, as `version_newer` answers — writes `local_30 == 0`,
        // `local_30` being the city's `flags & 0x10` read at `:151`. Both
        // arms below read that one flag (`local_2c`, `uVar26`). Row 95 of
        // the twenty-second: the French took the Russian capital on 3421,
        // and the original paid the French 500 of five goods.
        let russian = self.cities.nation[o as usize].russians
            && self.tables.tuning.russian_plunder_steal != 0
            && !was_capital;
        // **The first capital's arm** (`capture_city@00733380:653`–`:654`,
        // its `else` from `:833`): the loser's `leader_flags & 0x400000` clear, the
        // city a capital, and **`team_style != 3`**, which sends a capital
        // to the plain arm below unmarked (item 5239, `docs/RECGAME.md`
        // §118), and **no second capital of a Persian loser stands**
        // (`local_88`, item 5302, `docs/RECGAME.md` §161).
        let first_capital = was_capital
            && !self.cities.city_tally[o as usize].capital_plundered
            && self.ai.lobby.team_style != 3
            && !self.persian_keeps_a_capital(o, c);
        // Every arm walks the six goods (`BASE_GOODTYPES` while `< 6`) that
        // both leaders can use, **Knowledge skipped** (`capture_city@00733380`
        // lines 672-688, 754-772, 898-910, 982-995; item 4533).
        let knowledge = crate::economy::Resource::Knowledge.index();
        let usable: Vec<usize> = (0..crate::economy::RESOURCES)
            .filter(|&g| {
                g != knowledge
                    && self.economy.holdings[a as usize].available[g]
                    && self.economy.holdings[o as usize].available[g]
            })
            .collect();
        // The good `who` holds least of among them: the first strictly under
        // the 999999 seed, `BASE_GOODTYPES` (Food) when none is.
        let least = |sim: &Self, who: Player| {
            let mut best = (0, 999_999);
            for &g in &usable {
                let b = sim.economy.ledgers[who as usize].bucket[g];
                if b < best.1 {
                    best = (g, b);
                }
            }
            best.0
        };
        if !first_capital {
            let (take, steal) = if !russian {
                (
                    if hero {
                        self.tables.tuning.thedespot_plunder * base / 100
                    } else {
                        base
                    },
                    0,
                )
            } else {
                (if hero { base } else { 0 }, base)
            };
            if take != 0 {
                let g = least(self, a);
                self.economy.ledgers[a as usize].bucket[g] += take;
            }
            if steal != 0 {
                let g = least(self, o);
                self.economy.ledgers[o as usize].bucket[g] += steal;
            }
        } else {
            self.cities.city_tally[o as usize].capital_plundered = true;
            // **Team styles 1, 2 and 9 pay `CAPITAL_PLUNDER_ASSASSIN` per
            // defeated seat** (item 5239, `docs/RECGAME.md` §118;
            // `capture_city@00733380:834`–`:880`): the base is replaced, not
            // floored, by the constant times the seats whose `leader_flags
            // & 3 == 1` — seated with the live bit cleared, which only
            // `Leader::defeat` does — and never by less than one. The
            // constant is loaded from `CAPITAL_PLUNDER`'s own key
            // (`Constants::init@00569a90`, `+0x9b14` twice), so the two are
            // one value. Every other style floors the base at it.
            let base = if matches!(self.ai.lobby.team_style, 1 | 2 | 9) {
                self.tables.tuning.capital_plunder * self.defeated_seats().max(1)
            } else {
                base.max(self.tables.tuning.capital_plunder)
            };
            let (take, steal) = if !russian {
                (
                    if hero {
                        self.tables.tuning.thedespot_plunder * base / 100
                    } else {
                        base
                    },
                    0,
                )
            } else {
                (if hero { base } else { 0 }, base)
            };
            for &g in &usable {
                self.economy.ledgers[a as usize].bucket[g] += take;
                self.economy.ledgers[o as usize].bucket[g] += steal;
            }
        }
    }
}

impl Sim {
    /// **`capture_city@00733380`'s `local_88`** (`:153`–`:158`, item 5302,
    /// `docs/RECGAME.md` §161): written at the head, before the swap, when
    /// the loser `o` has tribe bonus `0x17` (the Persians) and the captured
    /// city `c` is a capital (`flags & 0x10`, `local_18`'s high half). It is
    /// `LeaderData::find_capital(o, skip c)`'s answer naming `o` itself: the
    /// search's first loop finds one of `o`'s own live (`flags & 1`) capitals
    /// other than `c` and writes `o`; its second loop — another leader's
    /// city once `o`'s capital — writes that leader, and finding nothing
    /// writes city −1, so neither sets it. Set, the capital takes the plain
    /// arm, and the loser is never marked `0x400000`. Row 131 of the
    /// thirtieth: who 6 took the Persians' capital on 3765 while their
    /// second stood, and the original paid 225 to one good and left who 1
    /// unmarked.
    pub(crate) fn persian_keeps_a_capital(&self, o: Player, c: usize) -> bool {
        self.cities.cities[c].capital
            && self.tables.tech_tree.has_tribe_bonus(
                &self.tables.setup,
                &self.tech[o as usize],
                0x17,
            )
            && self
                .cities
                .cities
                .iter()
                .enumerate()
                .any(|(k, x)| k != c && x.alive && x.owner == o && x.capital)
    }

    /// The seats whose `leader_flags & 3 == 1`: seated (bit 0) with the live
    /// bit (bit 1) cleared, which `Leader::defeat@006ecb00` alone does
    /// ([`Sim::leader_flag_words`]). An unseated slot holds neither bit.
    pub(crate) fn defeated_seats(&self) -> i32 {
        let seats = self
            .economy
            .ledgers
            .len()
            .min(crate::checksum::leaders::LEADER_SLOTS);
        (0..seats)
            .filter(|&w| self.leaders.defeated.get(w).copied().unwrap_or(false))
            .count() as i32
    }
}

impl Sim {
    /// **`Cities::capture_city`'s lines 1117–1131, `local_98`: every swapped
    /// building remasked, `Wall::mask_me(1, REGEN_SIMPLE)`** (item 4808,
    /// `docs/RECGAME.md` §7.1), after the closes and before `City::close`.
    /// A transfer's close is reason 5, which skips `Wall::close`'s unmask
    /// (`0063f6e0:86`), so the footprint was never cleared; but
    /// `BuildType::mask_me@006312a0`'s arms run again on the copy: a
    /// gatherer's footprint loses the road a neighbour's ring laid over it
    /// (`set_road_at(…, 0, 0, 0)`), and the ring is laid again
    /// ([`Sim::place_ring_roads`]). The sample's Farm `3/2066`, taken with
    /// city `0/2008` on 15968, clears the road on tiles (92, 181) and
    /// (93, 181), as theirs.
    pub(crate) fn remask_swapped(&mut self, masks: Vec<usize>) {
        for n in masks {
            if self.buildings[n].alive {
                self.mask_building(n, true);
                self.place_ring_roads(n);
            }
        }
    }

    /// `City::capture@00736c40:86`–`:88`: the new record's `city_flags` are
    /// the old one's `& 0xf13f`. Of what this crate holds, that carries the
    /// attack bits (`0x2`, `0x4`, `0x8`), `0x2000` (the army's no-muster
    /// mark), `0x8000` (once the founding capital) and `0x1000`, the border
    /// pass's near mark, which sits on the owner's half of the record
    /// ([`crate::ai::CityAi::near_border`]) and so moves to the taker's
    /// (item 4686: row 133's who=1 takes city 12 on 3619 at `city_flags`
    /// 0x110f in the original, 0x010f here before). `0x10` and `0x4000`
    /// are the capital arm's, after it; `0x100` is the caller's.
    pub(crate) fn capture_carry_flags(&mut self, newcity: usize, old: usize, a: Player) {
        let oldc = &self.cities.cities[old];
        let o = oldc.owner;
        let bits = (
            oldc.no_heal,
            oldc.attacking,
            oldc.ever_attacked,
            oldc.no_muster,
            oldc.was_founding_capital,
        );
        let nc = &mut self.cities.cities[newcity];
        (
            nc.no_heal,
            nc.attacking,
            nc.ever_attacked,
            nc.no_muster,
            nc.was_founding_capital,
        ) = bits;
        let near = self
            .ai
            .ai
            .get(o as usize)
            .and_then(|l| l.city_ai.get(old))
            .is_some_and(|r| r.near_border);
        if near && let Some(l) = self.ai.ai.get_mut(a as usize) {
            if l.city_ai.len() <= newcity {
                l.city_ai.resize(newcity + 1, crate::ai::CityAi::default());
            }
            l.city_ai[newcity].near_border = true;
        }
    }
}

/// `Sim::defeat`'s captor arm (`docs/LEADERS.md` §10.3), kept beside the
/// capture it drives.
impl Sim {
    /// `Leader::defeat_by@006d1c80:79`–`:209`, the captor arm: nothing
    /// without a captor. A city founded by the captor's ally, or of its
    /// race, goes to that ally **while the captor is in play** (`:95`,
    /// `:114` ask the captor's `leader_flags & 2`), itself defeated or not
    /// (item 5548, `docs/RECGAME.md` §217).
    pub(crate) fn defeat_captor_arm(&mut self, who: Player, by: Option<Player>) {
        let Some(by) = by else {
            return;
        };
        for c in 0..self.cities.cities.len() {
            if !self.cities.cities[c].alive || self.cities.cities[c].owner != who {
                continue;
            }
            let founder = self.cities.cities[c].founder;
            let race = self.cities.cities[c].race;
            let taker = if founder != who
                && founder != by
                && self.is_ally(by, founder)
                && self.leader_in_play(by)
            {
                founder
            } else if let Some(r) = race
                && r != who
                && r != by
                && self.is_ally(by, r)
                && self.leader_in_play(by)
            {
                r
            } else {
                by
            };
            self.capture_city(taker, c, who);
        }
        // `defeat_by@006d1c80`'s walk, captor arm only, over the loser's
        // objects by number from 2000; an active centre is the capture's (§10.3).
        let mut order: Vec<usize> = (0..self.buildings.len())
            .filter(|&b| self.buildings[b].alive && self.buildings[b].owner == who)
            .collect();
        order.sort_by_key(|&b| self.buildings[b].index);
        for b in order {
            if !self.buildings[b].alive || self.buildings[b].owner != who {
                continue;
            }
            if !self.buildings[b].active {
                self.die_building(b);
                continue;
            }
            // `6d1f95`: `ObjectTypeData::is_fort` (type vslot `0xfc`), then
            // `is(TOWER)` and `is(LOOKOUT)`, then `Object +0x8 & 0x20`: each
            // stands (item 4867, parked 4521a).
            let stands = self.buildings[b]
                .ty
                .is_some_and(|t| crate::cities::build::is_fort(&self.tables.build_types, t))
                || self.building_is(b, crate::cities::build::Ident::Tower)
                || self.building_is(b, crate::cities::build::Ident::Lookout)
                || self.building_is_city(b);
            if stands {
                continue;
            }
            // `:186`–`:205`: a military trainer (the root type's `0x40000000`)
            // outside the captor's cities dies; anything else, trainer or
            // not, is handed over, and dies only when the swap fails.
            let trainer = self.buildings[b].ty.is_some_and(|t| {
                crate::cities::build::is_military_trainer(&self.tables.build_types, t)
            });
            if trainer
                && self
                    .find_city_at_masked(by, self.buildings[b].pos)
                    .is_none()
            {
                self.die_building(b);
                continue;
            }
            if let Some(n) = self.swap_team(b, by) {
                self.activate(n, false, false);
                // `Leader::defeat_by@006d1c80:195`–`:200` (the listing,
                // `6d20e2`..`6d213b`): the old half closes with reason 0
                // (`0x150(0, −1, 0)`), which flags its cell and, unlike a
                // transfer's 5, unmasks its footprint (`Wall::close@0063f6e0:86`);
                // then `Wall::mask_me(new, 1, 1)` masks the new one, the push
                // `capture_city`'s remask makes (`735016`). The footprint is
                // the same; the order is not: a blocked tile clears its own
                // `BAD_PATH` and sets its neighbours', so the last column
                // walked keeps the bit off (item 5081: row 97's who=2 falls on
                // 20788, and its AutoPlant `1/266` and Factory `1/274` leave
                // (16, 179) and (27, 184) without it, and (15, 180) with it).
                self.close_building_for(b, 0);
                self.remask_swapped(vec![n]);
                continue;
            }
            self.die_building(b);
        }
    }
}
