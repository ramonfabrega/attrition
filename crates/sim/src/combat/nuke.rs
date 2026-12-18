//! The nuke's blast: `Nuke::add_nuke@0092ba30` at the landing and
//! `Nuke::do_damage@0092bc80` on every frame after it (item 1091,
//! `docs/PRODUCTION.md` "The nuke (item 1091)", `docs/GOLDEN.md` §46).
//!
//! A nuke's round does not strike what it lands on. The nuke arm of
//! `Ammo::do_damage@00678060` (`67846d`..`6785db`) stamps the shooter's
//! player (`nuke_stamp`, `nukes_used`), lays one effect into `nuke_effect`
//! — the landing point, the radius pair `(100, splash_area · 192)`, the
//! frame, the shooter — calls `Nuke::do_damage` at once, and closes the
//! round. `Objects::inc_time@0065db70` calls `Nuke::do_damage` first thing
//! on every frame after, and each call grows a ring over the effect's
//! first forty frames and strikes, once each, every unit and building the
//! ring has reached.
//!
//! **The ring is SSE float32 in the original, and a rational here.**
//! `r = (int)(max · f + (1 − f) · min)`, `f` 0 to `RING_HOLD` and `(t −
//! RING_HOLD) / RING_GROW` after (`divss`, `mulss`, `subss`, `addss`,
//! `cvttss2si` at `92bf3a`..`92bf8d`). With the nuke's own pair (100,
//! 1920) that is `100 + 1820 · (t − 10) / 30`, floored, on every frame
//! the ring lives: the executable's own function under the emulator
//! (`tools/emu/nuke_blast.py`) printed the forty radii, and
//! `the_ring_is_the_emulated_original_s_on_every_frame` pins them. The
//! struck fraction is integers in the original already: `0x100 − (d <<
//! 8) / (int)max`, the float `max` truncated to 1920.

use crate::combat::Obj;
use crate::movement::find_angle;
use crate::world::{Pos, vector_dist};
use crate::{Player, Sim};

/// `Nuke::add_nuke`'s third argument, the ring's first radius (`678500`,
/// `mov [eax], 0x64`).
pub const RING_MIN: i32 = 0x64;
/// The ring's last radius per unit of the type's `splash_area`: `add_nuke`'s
/// fourth argument is `splash_area · 3 << 6` (`6784f0`..`6784fc`), 1920 for
/// the nuke's 10.
pub const RING_PER_SPLASH: i32 = 0xc0;
/// `nuke_effect +0x104`, the frames the ring holds at `RING_MIN`
/// (`Nuke::init@0092c960`).
pub const RING_HOLD: i64 = 10;
/// `nuke_effect +0x108`, the frames it then grows over (`Nuke::init`). The
/// ring lives while `t < RING_HOLD + RING_GROW`.
pub const RING_GROW: i64 = 30;
/// `nuke_effect +0x110`, the effect's own frames (`NukeOut::init@0092c9a0`):
/// the frame the Armageddon counter moves.
pub const NUKE_FRAMES: i64 = 110;
/// The frames past `NUKE_FRAMES` before the effect is dropped (`0x140`,
/// `92bd..`'s first loop).
pub const NUKE_LINGER: i64 = 0x140;

/// One effect of `nuke_effect`'s parallel arrays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blast {
    /// `+0x40`, the landing point.
    pub at: Pos,
    /// `+0x5c`, the radius pair.
    pub min: i32,
    pub max: i32,
    /// `+0x88`, the frame it was laid.
    pub start: i64,
    /// `+0xa4` and `+0xc0`, the shooter's player and object.
    pub who: Player,
    pub shooter: Obj,
    /// `+0xdc` and `+0xf8`, what it has struck (`been_damaged_before`):
    /// **each object's number `(who, o)`, not the object** (item 5311,
    /// `docs/RECGAME.md` §169). `Nuke::been_damaged_before@00925c20`
    /// compares `o` in `+0xdc` and `who` in `+0xf8`, and both arms add the
    /// pair they struck, so a unit that takes a slot an earlier strike of
    /// the same effect emptied is passed over as struck.
    pub struck: Vec<(Player, i16)>,
}

/// The nuke's state: the live effects, and what a nuke writes on its
/// shooter's leader and silo.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Nukes {
    pub blasts: Vec<Blast>,
    /// `LeaderData +0x7b4 nuke_stamp` (`6784bb`), by player; 0 unset.
    pub stamp: Vec<i64>,
    /// `LeaderData +0x7bc nukes_used` (`6784c8`), by player.
    pub used: Vec<i32>,
    /// `Game::armageddon` (`+0x6e0`), the world's Armageddon count (item
    /// 5129, `docs/RECGAME.md` §37.1): one for every effect that reaches its
    /// `NUKE_FRAMES`th frame ([`Sim::nuke_do_damage`]), two off when a
    /// leader gains the Missile Shield, floored at 0 (`gain_tech@006dcb60`,
    /// [`Sim::armageddon_turned_back`]); `Game::clear` zeroes it. Read
    /// against [`Sim::get_armageddon`] by `create_units`' nuke arm and the
    /// silo's strike.
    pub armageddon: i32,
}

impl Nukes {
    /// A player's `nuke_stamp`.
    pub fn stamp_of(&self, who: Player) -> i64 {
        self.stamp.get(usize::from(who)).copied().unwrap_or(0)
    }

    /// A player's `nukes_used`.
    pub fn used_of(&self, who: Player) -> i32 {
        self.used.get(usize::from(who)).copied().unwrap_or(0)
    }
}

/// The ring's radius on frame `t` of an effect, or `None` once it is spent
/// (`t < 0` or `t ≥ RING_HOLD + RING_GROW`). See the module's note: the
/// original's float32, carried as this floor, which the emulated original
/// agrees with on every frame of the nuke's pair.
pub const fn ring_radius(t: i64, min: i32, max: i32) -> Option<i32> {
    if t < 0 || t >= RING_HOLD + RING_GROW {
        return None;
    }
    if t <= RING_HOLD {
        return Some(min);
    }
    let grown = (max - min) as i64 * (t - RING_HOLD) / RING_GROW;
    Some(min + grown as i32)
}

/// The struck fraction, 8.8: `0x100 − (d << 8) / max`.
pub const fn struck_count(d: i32, max: i32) -> i32 {
    0x100 - (d << 8) / max
}

impl Sim {
    /// **`Game::get_armageddon@00594020`**, the count at which the world
    /// ends: `ARMAGEDDON_PER_TEAM × num_sides + ARMAGEDDON_PER_NATION ×
    /// num_nations + ARMAGEDDON`, tripled under `STARTING_RESOURCES` 7,
    /// doubled under 5, 6, 11 and 12, and at least 100 under 8 (the
    /// emulator's sweep `game_get_armageddon` holds the arithmetic).
    /// `num_sides` is `Game::init_teams@0058ae70`'s: the lobby teams 0 to 3
    /// that hold a seat, plus every seat on no team (`:147`, `:695`).
    /// `num_nations` is the seats, as [`crate::economy::Holdings`] reads it.
    /// Row 92 of the eighteenth (East Indies, eight seats on four teams,
    /// `STARTING_RESOURCES` 7): `(2 × 4 + 1 × 8 + 4) × 3 = 60`.
    pub fn get_armageddon(&self) -> i32 {
        let t = &self.tables.tuning;
        let seats = self.territory.players.len().min(8);
        let mut teams = [false; 4];
        let mut teamless = 0;
        for s in 0..seats {
            match self.leaders.team.get(s).copied().unwrap_or(8) {
                k @ 0..=3 => teams[k as usize] = true,
                _ => teamless += 1,
            }
        }
        let sides = teams.iter().filter(|&&b| b).count() as i32 + teamless;
        let v =
            t.armageddon_per_team * sides + t.armageddon_per_nation * seats as i32 + t.armageddon;
        match self.ai.lobby.starting_resources {
            7 => v * 3,
            5 | 6 | 11 | 12 => v * 2,
            8 => v.max(100),
            _ => v,
        }
    }

    /// `create_units@006c40a0:526`–`:532`: the nuke arm offers a nuke only
    /// while `mine` (my [`Sim::get_nukes`]) and the world's count stay under
    /// `get_armageddon() − 1`.
    pub(crate) fn nuke_arm_open(&self, mine: i32) -> bool {
        mine + self.combat.nukes.armageddon < self.get_armageddon() - 1
    }

    /// `Object::do_launch@0064f3b0:445`–`:449`: a silo whose head is a nuke
    /// orders nothing once the world's count reaches `get_armageddon() − 2`.
    pub(crate) fn silo_may_launch(&self) -> bool {
        self.combat.nukes.armageddon < self.get_armageddon() - 2
    }

    /// `gain_tech@006dcb60:505`–`:513`: a leader gaining the bonus's
    /// prerequisite — the Missile Shield, whose bonus reads "Armageddon clock
    /// turned back by 2" (`rules.xml`) — takes two off the count, floored at 0.
    pub(crate) fn armageddon_turned_back(&mut self, t: crate::tech::TypeId) {
        if self.missile_shield() == Some(t) {
            let n = &mut self.combat.nukes.armageddon;
            *n = (*n - 2).max(0);
        }
    }

    /// Whether a unit is of the nuke's line (`is(0x13b)`).
    pub(crate) fn is_nuke(&self, o: Obj) -> bool {
        matches!(o, Obj::Unit(u) if self.air_line_is(u, crate::air::airbase::NUCLEARMISSILE))
    }

    /// **`Ammo::do_damage@00678060`'s nuke arm** (`67846d`..`6785db`),
    /// after the shield's read: the shooter's player stamped, the effect
    /// laid (`Nuke::add_nuke@0092ba30`), and its first frame struck at once
    /// (`Nuke::do_damage`, `6785db`). No `hit_target`, no splash walk.
    ///
    /// `Nuke::add_nuke`'s tail is the crater
    /// ([`Sim::terraform_for_nuke`], item 5063): `nuke_hits` and the
    /// heights, before the reveal and the first strike.
    ///
    /// SEAM: the achievement, the sounds and the message.
    pub(crate) fn nuke_land(&mut self, p: crate::combat::Projectile, frame: i64) {
        let who = usize::from(p.owner);
        let n = &mut self.combat.nukes;
        if n.stamp.len() <= who {
            n.stamp.resize(who + 1, 0);
            n.used.resize(who + 1, 0);
        }
        n.stamp[who] = frame;
        n.used[who] += 1;
        let max = self.profile(p.shooter).splash_area * RING_PER_SPLASH;
        self.combat.nukes.blasts.push(Blast {
            at: p.landing,
            min: RING_MIN,
            max,
            start: frame,
            who: p.owner,
            shooter: p.shooter,
            struck: Vec::new(),
        });
        // The crater writes no unit's stored height (item 5104,
        // `crate::units::stored_z`).
        let before = self.height_snapshot();
        self.terraform_for_nuke(p.landing);
        self.hold_heights(before);
        self.nuke_reveal(p.landing, self.profile(p.shooter).splash_area);
        // `Ammo::do_damage:288` (item 4605): the blast's alert, `add_event`
        // -1, `WHITE`, at the landing, told every console.
        {
            use crate::observe::alerts::{EVERYONE, Tint};
            self.alert(-1, p.landing, EVERYONE, Tint::White, -1);
        }
        self.nuke_do_damage(frame);
    }

    /// **The blast lights the ground it lands on for everyone**
    /// (`Ammo::do_damage@00678060:268`–`:287`, after `Nuke::add_nuke` and
    /// before `Nuke::do_damage`). The landing point is taken to its tile
    /// (`div_3_table[x >> 6]`, 192 units), and the first
    /// `circle_radius[splash_area + 1]` points of the `circle_x`/`circle_y`
    /// spiral round it — offsets in tiles, the ring index clamped to
    /// 0..=0x40 — that lie on the map (`0 ≤ t < field_0x18/0x1c`, the tile
    /// counts) each call `World::set_seen2(t >> 1, t >> 1, 0xff, 0)`: all
    /// eight players' bits, in **both** planes, so the destroyed city's
    /// ground is seen to the shooter now and to its neighbours' next
    /// `check_ever_seen` (`docs/VISION.md` §6).
    ///
    /// The original's other two writes, `World +0x168` and the cell
    /// record's `+0x14`, are [`crate::world::World::set_seen`]'s own
    /// (`docs/VISION.md` §12).
    fn nuke_reveal(&mut self, landing: Pos, splash: i32) {
        if !self.world.has_fog() {
            return;
        }
        let c = crate::ai::ai_place::circle();
        let n = c.radius[(splash + 1).clamp(0, 0x40) as usize];
        let (tx, ty) = (landing.tile().x, landing.tile().y);
        let (tw, th) = (
            self.world.width() * crate::world::TILES_PER_CELL,
            self.world.height() * crate::world::TILES_PER_CELL,
        );
        for i in 0..n {
            let (x, y) = (c.x[i] + tx, c.y[i] + ty);
            if x >= 0 && y >= 0 && x < tw && y < th {
                self.world.set_seen(x >> 1, y >> 1, 0xff);
            }
        }
    }

    /// **`Nuke::do_damage@0092bc80`**, once a frame from the head of
    /// `Objects::inc_time@0065db70` and once from the landing:
    /// - an effect whose frame is past `NUKE_FRAMES + NUKE_LINGER` (or
    ///   before its start) is dropped, the last moved into its place;
    /// - on `t == NUKE_FRAMES` (`do_damage@0092bc80:118`: `(t − 1) / 110 < 1 ≤ t / 110`, the
    ///   floats exact on these integers) the Armageddon count
    ///   ([`Nukes::armageddon`]) takes one, unless `STARTING_RESOURCES` is 8,
    ///   when the game has more than one nation (item 5129; the other half
    ///   of that `or` is in the last paragraph);
    /// - while the ring lives ([`ring_radius`]), every unit of the eight
    ///   players (`find_units`' last argument 1: `who < 8`, item 1591)
    ///   that is active, on the map, not a nuke and not struck before by
    ///   this effect, at
    ///   `vector_dist ≤ r` from the point, takes `Object::do_damage` of
    ///   [`struck_count`] when it is above 0 — `num_guys` 1, `ammo` −1,
    ///   `splash` 1, `quiet` 0 (`92c618`..`92c650`) — and every active
    ///   building whose footprint-shrunk distance (`|dx| − x_size · 0x60`,
    ///   floored at 0, each axis) is `< r` takes it when it is not below
    ///   0, with `num_guys` 0 (`92c35f`..`92c3ab`). Each is struck once.
    ///
    /// The buildings are struck in the original's order (item 4377): the
    /// cells of [`Sim::nuke_ring_cells`] outward from the point's, each
    /// cell's chain head first, its next link read after the strike.
    ///
    /// The units are struck in `Objects::find_units`' order (item 4478,
    /// [`Sim::nuke_find_units`]), the whole list taken before the first
    /// blow, as `92c03d` takes it.
    ///
    /// SEAM: a struck player at peace declaring war (`92c502`, `92c71e`),
    /// the rush rules' early-age exemption, and `semaphore[0] & 4`, the
    /// other half of the Armageddon count's `or`, which a one-nation game
    /// reads clear.
    pub(crate) fn nuke_do_damage(&mut self, frame: i64) {
        let mut i = 0;
        while i < self.combat.nukes.blasts.len() {
            let start = self.combat.nukes.blasts[i].start;
            if frame < start || frame >= start + NUKE_FRAMES + NUKE_LINGER {
                self.combat.nukes.blasts.swap_remove(i);
            } else {
                i += 1;
            }
        }
        let world_counts = !self.ai.lobby.resources_unlimited() && self.territory.players.len() > 1;
        for i in 0..self.combat.nukes.blasts.len() {
            let t = frame - self.combat.nukes.blasts[i].start;
            if t == NUKE_FRAMES && world_counts {
                self.combat.nukes.armageddon += 1;
            }
            let (at, min, max, shooter) = {
                let b = &self.combat.nukes.blasts[i];
                (b.at, b.min, b.max, b.shooter)
            };
            let Some(r) = ring_radius(t, min, max) else {
                continue;
            };
            for u in self.nuke_find_units(at, r) {
                let o = Obj::Unit(u);
                // `Objects::find_units(…, 1)`: the last argument set walks
                // the eight players' units alone (`who < 8` on both its
                // arms, `0065a620`), so the ring never strikes an animal.
                if self.units[u].owner >= 8
                    || !self.active(o)
                    || !self.units[u].on_map
                    || self.nuke_struck_before(i, o)
                    || self.is_nuke(o)
                {
                    continue;
                }
                let pos = self.units[u].pos;
                let d = vector_dist(pos.x - at.x, pos.y - at.y).max(0);
                let count = struck_count(d, max);
                if d > r || count <= 0 {
                    continue;
                }
                let angle = find_angle(pos.x - at.x, pos.y - at.y);
                let key = (self.owner_of(o), self.obj_number(o));
                self.do_damage(shooter, o, angle, false, count, true, false, frame);
                self.combat.nukes.blasts[i].struck.push(key);
            }
            let cells = self.nuke_ring_cells(at, r);
            for cell in cells {
                let s = (cell.y * self.world.width() + cell.x) as usize;
                let mut next = self.terrain.object_heads[s];
                while let Some(o) = next {
                    // `LAB_0092c507`: the next link is read off this object
                    // after its strike, so a blow that takes it off the
                    // chain ends the cell's walk there, as theirs does.
                    self.nuke_ring_strike(i, o, at, r, max, shooter, frame);
                    next = self.chain_words(o).below;
                }
            }
        }
    }

    /// **`Objects::find_units@0065a620(at, SEARCH_ALL, −1, r, 0, FILTER_ALL,
    /// 0, 0, r, 1)`'s list**, the call `Nuke::do_damage@0092bc80:141` makes
    /// before its unit loop (item 4478, `docs/RECGAME.md` §10.3). Two walks,
    /// picked by `circle_radius[(r + 0x2ff) / 0x300] <= game->total_units`
    /// (`:50`):
    ///
    /// - **the circle**: the ring's cells in `circle_x`/`circle_y` order
    ///   round the point's cell (`div_3_table[x >> 8]`), each cell's unit
    ///   chain from its head (`WData +0x8`/`+0xa`, then the object's
    ///   `+0x2c`/`+0x2e`), no distance test;
    /// - **the lists**: leader by leader, each one's units in `o` order,
    ///   kept when `vector_dist − R <= r` ([`Sim::find_units_reach`]).
    ///
    /// On both, `who < 8` (the last argument) and the object's vslots `+0x8`
    /// and `+0xbc`; the caller's own tests ([`Sim::nuke_do_damage`]) follow.
    /// run1721's two Citizens `0/11` and `0/3`, struck on 2755, are the
    /// circle's order: the nearer cell first, where the unit list holds
    /// `0/3` first.
    pub(crate) fn nuke_find_units(&self, at: Pos, r: i32) -> Vec<usize> {
        let circle = crate::ai::ai_place::circle();
        let ring = Self::ring_index(r);
        let mut out = Vec::new();
        if circle.radius[ring] <= self.total_units() {
            let c0 = at.cell();
            for i in 0..circle.radius[ring] {
                let c = crate::world::Cell::new(c0.x + circle.x[i], c0.y + circle.y[i]);
                out.extend(
                    self.cell_chain(c)
                        .into_iter()
                        .filter(|&o| self.units[o].owner < 8),
                );
            }
        } else {
            let mut order: Vec<usize> = (0..self.units.len())
                .filter(|&o| self.units[o].owner < 8)
                .collect();
            order.sort_by_key(|&o| (self.units[o].owner, self.units[o].index));
            for o in order {
                let p = self.units[o].pos;
                if vector_dist(p.x - at.x, p.y - at.y) - self.find_units_reach(o) <= r {
                    out.push(o);
                }
            }
        }
        out
    }

    /// One object the building arm's walk meets
    /// ([`Self::nuke_ring_cells`]).
    #[allow(clippy::too_many_arguments)]
    fn nuke_ring_strike(
        &mut self,
        i: usize,
        o: Obj,
        at: Pos,
        r: i32,
        max: i32,
        shooter: Obj,
        frame: i64,
    ) {
        // `Nuke::do_damage@0092bc80`'s building arm walks each cell's
        // object chain and asks only `been_damaged_before` and vslot
        // `+0xc`: nothing about hit points, so a city building at its
        // ceiling (`health` 0) takes the blow, its hit points unmoved
        // (item 4159's residue, 4177a: run855's 4777 and run1405b's 3494,
        // theirs one blow more). The slot is `Build::vftable`'s
        // `0x46cda0`, `flags & 1`, and `Unit::vftable`'s `0x41bff0`,
        // `xor eax, eax` (the PE, item 4377; the export names both by
        // folded functions): a unit in the chain never enters.
        let Obj::Building(b) = o else {
            return;
        };
        if self.nuke_struck_before(i, o) || !self.struck(o) {
            return;
        }
        let tp = self.profile(o);
        let pos = self.buildings[b].pos;
        let dx = ((pos.x - at.x).abs() - tp.x_size * 0x60).max(0);
        let dy = ((pos.y - at.y).abs() - tp.y_size * 0x60).max(0);
        let d = vector_dist(dx, dy);
        let count = struck_count(d, max);
        if d >= r || count < 0 {
            return;
        }
        let angle = find_angle(pos.x - at.x, pos.y - at.y);
        let key = (self.owner_of(o), self.obj_number(o));
        self.do_damage(shooter, o, angle, false, count, true, false, frame);
        self.combat.nukes.blasts[i].struck.push(key);
    }

    /// **`Nuke::been_damaged_before@00925c20(who, o, effect)`**: whether
    /// effect `i` has struck the number `o` holds (item 5311, `docs/RECGAME.md`
    /// §169). It asks the pair, never the object. run2498's `6/92`, uid 128,
    /// is struck and killed by blast 3 on 4,542, and uid 263 takes the slot
    /// on 4,548 inside the ring: the original passes it over on 4,553, and
    /// it stands at `damage` 59 of 180.
    pub(crate) fn nuke_struck_before(&self, i: usize, o: Obj) -> bool {
        let key = (self.owner_of(o), self.obj_number(o));
        self.combat.nukes.blasts[i].struck.contains(&key)
    }
}

impl Sim {
    /// **The building arm's cells** (`Nuke::do_damage@0092bc80`,
    /// `92c0b5..92c556`; item 4377, `docs/LEADERS.md` §8.2): the ring
    /// `k = ⌊r / 8⌋ + 1` (the `sar 3` of `r` rounded toward zero), capped
    /// at 10; the cells `move_x/move_y[0 ..= radius[k]]`
    /// ([`crate::world::MOVE_441`], one entry past the square) round the
    /// point's own cell, in that order, those off the map skipped. Each
    /// cell's object chain is walked head first, and only its buildings
    /// can be struck ([`Sim::nuke_do_damage`]).
    pub(crate) fn nuke_ring_cells(&self, at: Pos, r: i32) -> Vec<crate::Cell> {
        let k = ((r + ((r >> 31) & 7)) >> 3) + 1;
        let k = if k > 10 { 10 } else { k };
        let centre = at.cell();
        (0..=crate::world::move_radius(k))
            // Entry 441 is the word past the array: off any map.
            .filter_map(|i| crate::world::MOVE_441.get(i))
            .map(|&(dx, dy)| crate::Cell::new(centre.x + dx, centre.y + dy))
            .filter(|c| {
                c.x >= 0 && c.y >= 0 && c.x < self.world.width() && c.y < self.world.height()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
