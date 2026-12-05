//! **The border pass** — `GameDaemon::check_borders@00732060` over
//! `World::compute_reg_territory@006b0bb0`, the frames a border fix takes
//! to reach the map (`docs/ATTRITION.md`, "Territory"; item 1106).
//!
//! A fix (`Regions::fix_all_borders@0067f7d0`, every [`Sim::sync_territory`])
//! resets each region's resume index (`Region +0x2c`) to 0 and changes no
//! cell. The daemon's pass, once a frame before the object loop, then walks
//! the land regions in slot order and, in each, the region's cell list
//! (`Region +0x7c`, `Regions::rebuild_coords`' row-major order) from its
//! index: every cell it reaches has its owner byte (`WorldData +0x134`,
//! `+0xf`) and runner-up (`+0x10`) rewritten from the sources as they stand.
//! **The frame's budget is 256 cells across every region**
//! (`GameDaemon::borders`, zeroed at the pass's head and bumped per cell,
//! `0xff < borders` ending a region's turn). A region that reaches its end
//! raises every live leader's economy flag `0x2000000`; the frame the last
//! one does, each leader's `territory` is summed again.
//!
//! This crate computes the owners the pass will write at the fix itself —
//! the sources change only through a fix, and a second fix restarts the pass
//! from 0 on a new target — and copies them onto the visible grid at the
//! pass's own pace. Until then a cell reads its old owner. East Indies'
//! citizen `1/14` finishes the AI's third city on tick 5517; its cell is
//! region 5's 113th, which the pass reaches on tick 5521, and the colonist
//! gate of `think_civilian_transport` reads that byte (`docs/AI.md` §84).

use crate::Sim;
use crate::world::{Owner, REGION_VERIFY_GATHER, Terrain};

/// The fixed pass's own state: the owners it writes and every region's
/// resume index.
#[derive(Clone, Debug, Default)]
pub struct BorderPass {
    /// `(who, who2)` of every cell as the fix's sources claim it.
    pub target: Vec<(Owner, Owner)>,
    /// `Region +0x2c`, by this crate's region index; sea regions never run.
    pub index: Vec<i32>,
    /// [`Sim::territory_won`] as the fix computed it: the city each cell's
    /// winning claim came from, whose `bordering` its runner-up marks.
    pub won: Vec<i32>,
}

/// `compute_reg_territory`'s budget: `if (0xff < game_daemon->borders)`.
pub const CELLS_PER_FRAME: i32 = 0x100;

impl Sim {
    /// Starts the pass on a new target: the visible owners are put back as
    /// they were before the wholesale recompute that produced it.
    pub(crate) fn start_border_pass(&mut self, before: Vec<(Owner, Owner)>) {
        if !self.in_play {
            // Setup's pass, before the first frame: wholesale, and any pass
            // an earlier setup fix left is superseded by this target.
            self.territory.border_pass = None;
            let target = self.world.owners();
            let won = self.territory.territory_won.clone();
            self.wholesale_bordering(&target, &won);
            self.wholesale_reg_terr(&target);
            self.update_territory_holdings();
            // **The start's walk leaves the oil to `compute_all_territory`**
            // (item 4397): the original's pre-play fix
            // (`Build::activate`'s) writes no cell, and its oil arm runs
            // only in `World::compute_reg_territory`'s per-cell scan, which
            // `Setup::build_cities@005ab910` reaches after the city's
            // `Object::update_seen(0)` — so a patch the new city's disc
            // reveals joins its leader's `oil_patches` first, through
            // `reveal_fog`'s oil arm ([`Sim::settle_borders`]). A start
            // installed from a capture claims here, as it always has.
            if !self.cities.walks_setup {
                self.claim_oil_from_owners();
            }
            return;
        }
        let target = self.world.owners();
        if std::env::var("RON_PROBE_5065").is_ok() {
            eprintln!("PROBE5065 fix on frame {}", self.frame);
            for (k, src) in self.territory.sources.iter().enumerate() {
                eprintln!("PROBE5065 src {} {k} {:?}", self.frame, src);
            }
            for (w, b) in self.territory.borders.iter().enumerate() {
                eprintln!("PROBE5065 borders {} {w} {:?}", self.frame, b);
            }
            for b in 0..self.buildings.len() {
                if let Some(si) = self.buildings[b].fort_source {
                    let ty = self.buildings[b].ty;
                    eprintln!(
                        "PROBE5065 fortb {} src {si} b {b} owner {} ident {:?} ty {:?} orig {:?} is_redfort {}",
                        self.frame,
                        self.buildings[b].owner,
                        self.building_ident(b),
                        ty.map(|t| self.tables.build_types[t].ident.clone()),
                        self.buildings[b].orig_ty,
                        self.building_is(b, crate::cities::build::Ident::RedFort)
                    );
                }
            }
            for i in [2451i32, 2447, 2446, 3039, 3098] {
                let w = self.world.width();
                let c = crate::world::Cell { x: i % w, y: i / w };
                let r = self.world.region_of(c);
                let lim = r.and_then(|r| self.world.region_territory_limits(r));
                let here = c.centre_tile();
                eprintln!("PROBE5065 cell {} {i} ({},{}) region {:?} limits {:?} owners {:?}", self.frame, c.x, c.y, r, lim, target.get(i as usize));
                for (si, src) in self.territory.sources.iter().enumerate() {
                    let d = crate::world::vector_dist(here.x - src.pos.tile().x, here.y - src.pos.tile().y);
                    let l = lim.map_or(src.limit, |l| src.limit_in(l));
                    if d > l + 30 { continue; }
                    let cost = crate::territory::cost(&self.tables.tuning, src.kind, crate::territory::contract(d), src.bonuses);
                    eprintln!("PROBE5065   src {si} owner {} {:?} d {d} limit {l} cost {:?}", src.owner, src.kind, cost);
                }
            }
        }
        self.world.set_owners(&before);
        let index = vec![0; self.world.region_count()];
        let won = self.territory.territory_won.clone();
        self.territory.border_pass = Some(BorderPass { target, index, won });
    }

    /// Every city's `bordering` back to zero — `compute_reg_territory:92`,
    /// which every land region's first call makes (its resume index at 0)
    /// **before** its budget test, so the last region to start wins.
    fn clear_bordering(&mut self) {
        for leader in &mut self.ai.ai {
            for c in &mut leader.city_ai {
                c.bordering = 0;
            }
        }
    }

    /// `compute_reg_territory:595`–`607`, at a cell it has just written: the
    /// winner's city (`local_1c`) takes the winner's and the runner-up's
    /// bits in its `bordering` (`+0x65`) when both are players and either
    /// declares war on the other (`diplos == 0` on a side). A fort's win, a
    /// runner-up that is none or `Ambiguous`, or the same player twice, marks
    /// nothing. The `city_flags & 0x1000` arm beside it (a cell within four
    /// cells of the city) is [`crate::ai::CityAi::near_border`], carried to
    /// the taker by a capture (item 4686).
    fn mark_bordering(&mut self, who: Owner, who2: Owner, won: i32, cell: crate::world::Cell) {
        let (Some(p), Some(q)) = (who.player(), who2.player()) else {
            return;
        };
        let Ok(c) = usize::try_from(won) else {
            return;
        };
        if p == q || !(self.at_war_with(p, q) || self.at_war_with(q, p)) {
            return;
        }
        let owner = self.cities.cities[c].owner as usize;
        let bits = (1i32 << (p & 31)) | (1i32 << (q & 31));
        let at = self.cities.cities[c].pos.cell();
        let near = (cell.x - at.x).abs() + (cell.y - at.y).abs() < 5;
        if let Some(a) = self.ai.ai.get_mut(owner) {
            // A human's leader never sweeps, so its table starts short.
            if a.city_ai.len() <= c {
                a.city_ai.resize(c + 1, crate::ai::CityAi::default());
            }
            let rec = &mut a.city_ai[c];
            rec.bordering = (rec.bordering | bits) & 0xff;
            // `compute_reg_territory@006b0bb0:612`: a marked cell within
            // Manhattan distance four of the city sets `city_flags &
            // 0x1000`, which nothing in the pass clears.
            if near {
                rec.near_border = true;
            }
        }
    }

    /// Every leader's `reg_known_rares[r]` back to zero —
    /// `compute_reg_territory@006b0bb0:78`–`101`, the same block as
    /// [`Self::clear_bordering`]: while region `r`'s resume index is 0 its
    /// call zeroes the slot **before** the budget test, so a region the
    /// pass has not yet reached is zeroed again on every frame until its
    /// first cell is written. A census that falls inside the pass — the
    /// leaders' sweep runs before `check_borders` in the frame — is undone
    /// for every region still waiting (`docs/AI.md` §318.1; East Indies'
    /// who=1 on tick 5575, run1241). The block's third write, the
    /// leader's `ushort` at `+0x145e + 2r`, is [`Self::zero_reg_terr`],
    /// gated on the live bit where this one is not.
    fn zero_region_rares(&mut self, r: u16) {
        for leader in &mut self.ai.ai {
            if let Some(slot) = leader.census.reg_known_rares.get_mut(usize::from(r)) {
                *slot = 0;
            }
        }
    }

    /// `compute_reg_territory`'s zero block for `reg_terr` (§20.2 step 2):
    /// while region `r`'s cursor is 0, every slot with `leader_flags & 1` —
    /// every seated player, defeated or not — has its count there zeroed.
    fn zero_reg_terr(&mut self, r: u16) {
        let seats = self.territory.players.len().min(8);
        for row in self.territory.reg_terr.iter_mut().take(seats) {
            if let Some(slot) = row.get_mut(usize::from(r)) {
                *slot = 0;
            }
        }
    }

    /// `compute_reg_territory`'s count (§20.2 step 4): a tile the pass gives
    /// a player adds one to its `reg_terr` there, wrapping as a `ushort`.
    /// No claim (−1) and an ambiguous winner (−2) count for nobody.
    fn count_reg_terr(&mut self, who: Owner, r: u16) {
        let Some(p) = who.player().map(usize::from) else {
            return;
        };
        let regions = self.world.region_count();
        let Some(row) = self.territory.reg_terr.get_mut(p) else {
            return;
        };
        if row.len() < regions {
            row.resize(regions, 0);
        }
        if let Some(slot) = row.get_mut(usize::from(r)) {
            *slot = slot.wrapping_add(1);
        }
    }

    /// `World::compute_all_territory@006b5700`'s `reg_terr` (§20.2): every
    /// live slot's 64 counts zeroed, then every sized land region counted
    /// from its first tile with the budget unlimited.
    fn wholesale_reg_terr(&mut self, target: &[(Owner, Owner)]) {
        let seats = self.territory.players.len().min(8);
        for row in self.territory.reg_terr.iter_mut().take(seats) {
            row.iter_mut().for_each(|x| *x = 0);
        }
        let lands: Vec<u16> = self
            .world
            .regions()
            .filter(|&(_, t)| t == Terrain::Land)
            .map(|(r, _)| r)
            .collect();
        for r in lands {
            if self.world.region_size(r) == 0 {
                continue;
            }
            for c in self.world.region_coords_strided(r, 0, 1) {
                let i = (c.y * self.world.width() + c.x) as usize;
                if let Some(&(who, _)) = target.get(i) {
                    self.count_reg_terr(who, r);
                }
            }
        }
    }

    /// Setup's `compute_all_territory`: every land region in slot order,
    /// each clearing every city's `bordering` and then marking its own
    /// cells.
    fn wholesale_bordering(&mut self, target: &[(Owner, Owner)], won: &[i32]) {
        let lands: Vec<u16> = self
            .world
            .regions()
            .filter(|&(_, t)| t == Terrain::Land)
            .map(|(r, _)| r)
            .collect();
        for r in lands {
            self.clear_bordering();
            for c in self.world.region_coords_strided(r, 0, 1) {
                let i = (c.y * self.world.width() + c.x) as usize;
                if let (Some(&(who, who2)), Some(&w)) = (target.get(i), won.get(i)) {
                    self.mark_bordering(who, who2, w, c);
                }
            }
        }
    }

    /// Finishes a pass at once — the wholesale recompute the original makes
    /// at setup, before the first frame, and what a test that wants a fix
    /// visible on the same frame asks for.
    ///
    /// **Before the first frame it is setup's `World::compute_all_territory`
    /// itself** (`Setup::build_cities@005ab910` after each city's
    /// `update_seen_ally`, and `Setup::build_game@005ac190` after
    /// `analyze_map`): a pre-play fix has already written the owners
    /// wholesale ([`Self::start_border_pass`]), and what is left of the
    /// call is its per-cell goods scan's rares' half,
    /// [`Sim::claim_rares_from_owners`] (item 4093), run over the `seen2`
    /// the setup steps have written so far.
    pub fn settle_borders(&mut self) {
        let settled = if let Some(pass) = self.territory.border_pass.take() {
            self.world.set_owners(&pass.target);
            self.wholesale_bordering(&pass.target, &pass.won);
            self.wholesale_reg_terr(&pass.target);
            self.update_territory_holdings();
            self.claim_oil_from_owners();
            true
        } else {
            false
        };
        // Before the first frame, the call's oil arm over the owners as they
        // stand (item 4397): a no-op where the fix already claimed, the
        // whole claim on the start's walk.
        if !settled && !self.in_play {
            self.claim_oil_from_owners();
        }
        if settled || !self.in_play {
            self.claim_rares_from_owners();
        }
    }

    /// One frame of the pass (`check_borders`' region loop): up to
    /// [`CELLS_PER_FRAME`] cells, land regions in order, each from its
    /// resume index.
    pub(crate) fn advance_border_pass(&mut self) {
        if let Some((lo, hi)) = std::env::var("RON_PROBE_5065").ok().and_then(|v| {
            let (a, b) = v.split_once('-')?;
            Some((a.parse::<i64>().ok()?, b.parse::<i64>().ok()?))
        }) && (lo..=hi).contains(&self.frame)
            && let Some(pass) = &self.territory.border_pass
        {
            let mut twin = self.clone();
            twin.sync_territory();
            let fresh = twin.territory.border_pass.as_ref().map(|p| p.target.clone());
            let w = self.world.width();
            let mut diff = Vec::new();
            if let Some(fresh) = fresh {
                for (i, (a, b)) in pass.target.iter().zip(fresh.iter()).enumerate() {
                    if a != b {
                        diff.push((i, i as i32 % w, i as i32 / w, *a, *b));
                    }
                }
            }
            let idx: Vec<(usize, i32)> = pass
                .index
                .iter()
                .enumerate()
                .filter(|(r, _)| self.world.region_size(*r as u16) > 0)
                .map(|(r, &a)| (r, a))
                .collect();
            eprintln!(
                "PROBE5065 frame {} width {w} index {:?} held-vs-fresh {} cells: {:?}",
                self.frame,
                idx,
                diff.len(),
                &diff[..diff.len().min(12)]
            );
        }
        let Some(mut pass) = self.territory.border_pass.take() else {
            return;
        };
        let mut budget = 0;
        let mut finished_one = false;
        let lands: Vec<u16> = self
            .world
            .regions()
            .filter(|&(_, t)| t == Terrain::Land)
            .map(|(r, _)| r)
            .collect();
        let mut open = false;
        for r in lands {
            let size = self.world.region_size(r);
            let Some(at) = pass.index.get_mut(r as usize) else {
                continue;
            };
            if size == 0 || *at >= size {
                continue;
            }
            if *at == 0 {
                self.clear_bordering();
                self.zero_region_rares(r);
                self.zero_reg_terr(r);
            }
            if budget < CELLS_PER_FRAME {
                let cells = self
                    .world
                    .region_coords_strided(r, *at, 1)
                    .into_iter()
                    .take((CELLS_PER_FRAME - budget) as usize);
                for c in cells {
                    let i = (c.y * self.world.width() + c.x) as usize;
                    let (who, who2) = pass.target[i];
                    self.world.set_owner(c, who, who2);
                    if let Some(&w) = pass.won.get(i) {
                        self.mark_bordering(who, who2, w, c);
                    }
                    self.count_reg_terr(who, r);
                    if let Some(p) = who.player() {
                        // `compute_reg_territory`'s per-cell goods scan: an
                        // oil patch on a cell it has just given away joins
                        // the owner's `oil_patches` (`docs/AI.md` §133).
                        self.claim_cell_goods(c, p);
                    }
                    *at += 1;
                    budget += 1;
                }
            }
            if *at >= size {
                // `compute_reg_territory`'s tail: `leader_flags |= 0x2000000`
                // on every live leader, the economy's recompute flag.
                finished_one = true;
                // And `compute_reg_territory@006b0bb0:280`–`282`: the region
                // that has just been walked to its end takes `flags |= 0x80`
                // and `|= 0x20`, so its gather buildings verify their lists
                // in the objects that follow and re-walk on the next frame,
                // once the daemon's cycle has traded the bit for `0x10`
                // (`docs/ECONOMY.md` §17.2; item 4475). `0x80` feeds only
                // `Borders::add_border_region`, which is not carried.
                self.world.or_region_flags(r, REGION_VERIFY_GATHER);
                for l in &mut self.economy.ledgers {
                    l.dirty = true;
                }
            } else {
                open = true;
            }
        }
        if open {
            self.territory.border_pass = Some(pass);
        } else if finished_one {
            // `check_borders`' tail: every region done, so `territory` is
            // the sum of the regions' counts again.
            self.update_territory_holdings();
        }
    }
}

#[cfg(test)]
mod tests;
