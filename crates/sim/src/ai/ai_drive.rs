//! The production AI's driver over the simulation — `Leaders::strategy_all`,
//! `Leader::plan_strategy`'s cadence and `Leader::production_ai`'s step
//! machine, with [`crate::ai`]'s pure half doing the deciding.
//!
//! `docs/AI.md` §2.1–§2.5. What is wired today is the shape: every computer
//! leader takes the frame-0 sweep and the sweep on its own phase, the sweep
//! arms the step machine, and the machine runs one step a frame — the
//! script at step 1 (over [`crate::ai::ai_host`]), the goods picture at step 2,
//! and the producers as the seams they are until the census lands (§12.1
//! item 5). `compute_score` is [`crate::leaders::score`]; `diplomacy` is
//! [`crate::leaders::diplomacy`].

use crate::ai::{self, GoodsSetup, ScriptResult, Step, cadence};
use crate::{Player, Sim};

impl Sim {
    /// `Leader::init`'s AI tail for a computer leader (`docs/AI.md` §3
    /// item 1, §6): `prod_script_run = 1`, `random_personality`, then the
    /// script choice — [`ai::Leader::choose_script`]. `player_flags` is the
    /// lobby's per-player flags word (`GameInfo.player[i].flags`). Draws
    /// from the sync stream at the point `Setup::build_game` calls it.
    pub fn init_leader_ai(&mut self, who: Player, player_flags: u32) {
        let w = who as usize;
        let tribe = self.tech[w].tribe;
        // `random_personality`'s pass is over every other leader with
        // `leader_flags & 3 == 3` that is not an ally and not `& 0x10` — the
        // human included (corrected 2026-08-24 against the decompile; the
        // first reading said "computer leader"). The `0x10` test is
        // `random_personality@006cfd00:40`, the mark `init_tribes` sets on a
        // rolled seat (item 4894).
        let rivals: Vec<ai::Rival> = (0..self.territory.players.len())
            .filter(|&i| {
                i != w
                    && !self.leaders.defeated[i]
                    && !(self.leaders.allied[w][i] && self.leaders.allied[i][w])
                    && !self.leaders.random_tribe.get(i).copied().unwrap_or(false)
            })
            .map(|i| ai::Rival {
                tribe: self.tech[i].tribe,
            })
            .collect();
        let setup = ai::RollSetup {
            sea_map: self.sea_map(),
            rush_rules_off: self.ai.lobby.rush_rules == 8,
        };
        let pers = ai::Personality::roll(&mut self.rng, tribe, &rivals, &setup);
        let lakota = self
            .tables
            .tech_tree
            .has_tribe_bonus(&self.tables.setup, &self.tech[w], 0x13);
        let team = self.tech[w].team;
        let team_style = self.ai.lobby.team_style;
        let leader = &mut self.ai.ai[w];
        // `Leader::init`'s diplos loop stored `aggression` and `ally_mask`
        // before `random_personality` (`Sim::init_diplos`); the fresh record
        // keeps both (item 4340: the mask, run1578's leader 1).
        let aggression = leader.aggression;
        let ally_mask = leader.census.ally_mask;
        let (unseated_diplos, unseated_treaties) =
            (leader.unseated_diplos, leader.unseated_treaties);
        *leader = ai::Leader::new();
        leader.aggression = aggression;
        leader.unseated_diplos = unseated_diplos;
        leader.unseated_treaties = unseated_treaties;
        leader.census.ally_mask = ally_mask;
        leader.pers = pers;
        leader.player_flags = player_flags;
        leader.choose_script(&mut self.rng, player_flags, team_style, team, lakota);
    }

    /// `Leaders::strategy_all@006ed430`: every leader in play, every frame
    /// — `check_explore`, `plan_strategy`, `compute_score`, `diplomacy`.
    /// `plan_strategy` and `diplomacy` ([`crate::leaders::diplomacy`]) decide; the
    /// other two are recounts ([`crate::leaders::score`] for `compute_score`).
    ///
    /// **The human is swept too** (`docs/AI.md` §23.1, §169). The gate is
    /// `leader_flags & 3 == 3` and nothing more, and `Leader::production_ai`
    /// is where a human without computer assist bails — to a `default` that
    /// clears the step machine, so the sweep re-arms and runs on every phase
    /// frame. run58's `CITY` record shows the human's site picture filled
    /// from frame 1 and its `peasant_dist` moving on leader 0's own phase
    /// frame; an AI navy reads the human city's `ocean` when it scores it.
    pub fn strategy_all(&mut self) {
        for w in 0..self.territory.players.len() {
            if self.leaders.defeated[w] {
                continue;
            }
            let who = w as Player;
            if std::env::var("RON_PROBE_5248").is_ok() && w == 4 && self.frame > 15890 && self.frame < 15905 {
                eprintln!("P5248 sweep frame {} who {} human {} step {:?} ai_off {}", self.frame, w, self.cities.nation[w].human, self.ai.ai[w].step, self.ai.ai_off);
            }
            if cadence::explore_due(w, self.frame, self.ai.ai_speed) {
                self.check_explore(who);
            }
            if self.cities.nation[w].human {
                self.plan_strategy_human(who);
                // `compute_score(0)` runs for the human too (§18.2).
                self.compute_score(who, false);
                continue;
            }
            self.plan_strategy(who);
            // `compute_score(0)` (`crate::leaders::score`, `docs/LEADERS.md`
            // §18). `diplomacy` returns at its head for a human
            // (`leader_flags & 4`), so only here.
            self.compute_score(who, false);
            self.diplomacy(who);
        }
    }

    /// `Leader::plan_strategy@006b9620` for a human leader without computer
    /// assist (`leader_flags & 0xc == 4`). The sweep runs on the leader's
    /// phase as it does for a computer one, minus step 16's army seeding,
    /// whose gate is `(leader_flags & 0xc) != 4` (`:1642`), and arms the
    /// step machine; on the next frame `Leader::production_ai@006c1960:15`
    /// sends a human to its `default`, which disarms it having produced
    /// nothing (`docs/AI.md` §23.1, §169). The research tick between sweeps
    /// reads a make list only the script fills, and is not taken.
    fn plan_strategy_human(&mut self, who: Player) {
        let w = who as usize;
        if self.ai.ai[w].step != Step::Idle {
            self.ai.ai[w].step = Step::Idle;
            return;
        }
        if !cadence::sweep_due(w, self.frame, self.ai.ai_speed) {
            return;
        }
        self.census(who);
        self.compute_sites(who, false);
        self.ai.ai[w].step = Step::Script;
    }

    /// `Leader::plan_strategy@006b9620`'s head (`docs/AI.md` §2.2): a
    /// running step machine pre-empts everything; otherwise the sweep at
    /// frame 0 and on the leader's phase, which ends by arming the machine;
    /// and between sweeps, every 30 phase-frames, the cheap research tick
    /// off the make list's head.
    fn plan_strategy(&mut self, who: Player) {
        let w = who as usize;
        if self.ai.ai[w].step != Step::Idle {
            self.production_ai(who);
            return;
        }
        if !cadence::sweep_due(w, self.frame, self.ai.ai_speed) {
            if cadence::research_tick_due(w, self.frame, self.ai.ai_speed) {
                self.research_tick(who);
            }
            return;
        }
        // The sweep (§2.3), then its tail (§2.3 step 17).
        self.census(who);
        self.check_orphaned_buildings(who);
        self.compute_sites(who, false);
        self.ai.ai[w].step = Step::Script;
    }

    /// The cheap tick: buy the top research when it becomes affordable —
    /// the head must be an age or a tech, affordable, not had, not queued.
    ///
    /// "Affordable" is `Leader::can_pay(0)@006c9b90`, the slot's own test
    /// — `can_pay_cost(who, city, o, escrow) >= num` with **the slot's
    /// escrow flag** — the same [`Sim::can_pay_slot`] `make_stuff` asks, so
    /// an escrowed head is priced against the whole bucket rather than the
    /// bucket less its reservation (`docs/AI.md` §2.3).
    pub(crate) fn research_tick(&mut self, who: Player) {
        let w = who as usize;
        let head = *self.ai.ai[w].make_list.head();
        if head.t < 0 {
            return;
        }
        let t = head.t as usize;
        if t >= self.tables.tech_tree.types.len() || !self.tables.tech_tree.kind(t).is_tech() {
            return;
        }
        if !self.can_pay_slot(who, &head)
            || self
                .tables
                .tech_tree
                .has_tech(&self.tables.setup, &self.tech[w], t)
            || self.researching(who, t)
        {
            return;
        }
        self.make_this(who, 0);
    }

    /// `Leader::production_ai@006c1960` — one step a frame (`docs/AI.md`
    /// §2.4).
    fn production_ai(&mut self, who: Player) {
        let w = who as usize;
        // **`ai off`'s first reader** (`docs/INPUT.md` §11).
        // `production_ai@006c1960:15` bails to the switch's `default` arm
        // — `field_0x788 = 0`, the step machine cleared, and return —
        // when any of three hold, and `*GameAccess::ai_off != 0` is the
        // middle one. So the cheat does not stop `plan_strategy`'s sweep
        // (`census`, `check_orphaned_buildings`, `compute_sites` keep
        // their draws, which is why the golden record's frame 0 is
        // unchanged by it); it stops everything the sweep arms.
        if self.ai.ai_off {
            self.ai.ai[w].step = Step::Idle;
            return;
        }
        let unlimited = self.ai.lobby.resources_unlimited();
        self.ai.ai[w].effective_pop = self.queued_units(who) + self.roster.muster[w].control + 1;
        if std::env::var("RON_PROBE_5248").is_ok() && (self.frame % 500 == 0 || (who == 4 && self.frame > 14000)) {
            eprintln!("P5248 call frame {} who {} eff {}", self.frame, who, self.ai.ai[w].effective_pop);
        }
        if std::env::var("RON_PROBE_5248").ok().and_then(|v| v.parse::<i64>().ok()).is_some_and(|f| (f - 400..=f + 5).contains(&self.frame) && who == 4) {
            eprintln!("P5248 frame {} who {} eff {} control {}", self.frame, who, self.ai.ai[w].effective_pop, self.roster.muster[w].control);
            for (b, bd) in self.buildings.iter().enumerate() {
                if bd.owner != who || bd.queue.items.is_empty() { continue; }
                for (k, item) in bd.queue.items.iter().enumerate() {
                    let u = &self.tables.unit_types[item.ty];
                    let avail = u.tree.map(|t| self.type_avail(who, t));
                    eprintln!("P5248  b {} ty {:?} alive {} active {} k {} item.ty {} tech {:?} disband {} tree {:?} avail {:?} pop {}", b, bd.ty, bd.alive, bd.active, k, item.ty, item.tech, item.disband, u.tree, avail, u.price.pop);
                }
            }
        }
        self.ai.ai[w].enter(unlimited);
        match self.ai.ai[w].step {
            Step::Idle => {}
            Step::Script => {
                let name = self.ai.ai[w].script.clone();
                let step = self.ai.ai[w].script_step;
                let rush = self.ai.ai[w].pers.rush;
                // `(who + 1, ref step, pers.rush + 2, num_loops = 5)`.
                let r = match name {
                    Some(n) => match self.run_script(who, &n, step, rush + 2, 5) {
                        Ok((ret, back)) => {
                            self.ai.ai[w].script_step = back;
                            ScriptResult::Returned(ret)
                        }
                        Err(_) => ScriptResult::Failed,
                    },
                    None => ScriptResult::Failed,
                };
                self.ai.ai[w].after_script(r);
            }
            Step::Setup => {
                let setup = self.goods_setup(who);
                let leader = &mut self.ai.ai[w];
                ai::goods_picture(leader, &mut self.economy.ledgers[w], &setup);
                if !unlimited {
                    self.market_speculation(who);
                }
                self.ai.ai[w].make_list.clear();
                self.ai.ai[w].after_producer();
            }
            Step::Cities
            | Step::Research
            | Step::Upgrades
            | Step::Units
            | Step::Buildings
            | Step::Units2 => {
                match self.ai.ai[w].step {
                    Step::Cities => self.found_cities(who),
                    Step::Research => self.research_techs(who),
                    Step::Upgrades => self.upgrade_units(who),
                    Step::Units | Step::Units2 => self.create_units(who),
                    _ => self.create_buildings(who),
                }
                self.ai.ai[w].after_producer();
                // The tail: the unlimited lobby buys after every producer.
                if unlimited {
                    self.make_stuff(who);
                    self.ai.ai[w].make_list.clear();
                }
            }
            Step::Make => {
                let bought = self.make_stuff(who);
                self.ai.ai[w].after_make(bought, unlimited);
            }
            Step::Buildings2 => {
                self.create_buildings(who);
                self.ai.ai[w].after_second_pass();
            }
            Step::Make2 => {
                self.make_stuff(who);
                self.ai.ai[w].after_second_pass();
            }
        }
    }

    /// The inputs `production_ai_setup` reads (`docs/AI.md` §2.5): the
    /// difficulty, the next age's price per good, the goods available and
    /// their caps.
    fn goods_setup(&self, who: Player) -> GoodsSetup {
        let w = who as usize;
        let p = &self.tech[w];
        let next_age = usize::try_from(p.ages)
            .ok()
            .and_then(|a| self.tables.tech_tree.ages.get(a).copied().flatten());
        GoodsSetup {
            city_num: self.city_num(who),
            difficulty: self.ai.lobby.difficulty,
            resources_unlimited: self.ai.lobby.resources_unlimited(),
            lakota: self
                .tables
                .tech_tree
                .has_tribe_bonus(&self.tables.setup, p, 0x13),
            next_age_cost: next_age.map(|t| self.tech_price(who, t)),
            available: self.economy.holdings[w].available,
            cap: std::array::from_fn(|g| self.mod_resource_cap(who, g)),
        }
    }
}

#[cfg(test)]
mod tests;
