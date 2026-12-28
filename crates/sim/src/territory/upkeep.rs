//! Territory, supply and attrition on the `Sim`: the holdings, the borders,
//! the supply slots and a unit's attrition step (`docs/ATTRITION.md`,
//! `docs/SUPPLY.md`; `docs/STRUCTURE.md` §3, `territory/`).
//!
//! Moved out of `lib.rs` unchanged by item 4014 (`docs/STRUCTURE.md` §5, move 6).

use crate::*;

impl Sim {
    /// `Leader::calc_attrition@006cdea0`: the attrition this player's
    /// territory inflicts, from the leading run of `ATTRITION1..4` held
    /// ([`tech::Roles::attrition_preq`]) and the Colosseum, Russian and
    /// Kremlin scalings. The original calls it from `Leader::init`, from the
    /// head of `calc_unit_stats` on the `0x4000000` fold, and eagerly from
    /// `gain_tech` only in its Civic-4 epoch arm; here it runs from
    /// [`Sim::set_tribe`], [`Sim::start_techs`] and [`Sim::calc_unit_stats`]
    /// (item 4162; until then from [`Sim::apply_gained`], one frame early).
    ///
    /// **Unwired until item 552.** Phase 1 built [`attrition::strength`]
    /// and tested it against hand-set [`attrition::PlayerState`]s, and
    /// nothing ever wrote `strength` from the tech tree, so every war-zone
    /// refresh came out at the sentinel 0. Golden chapter four's Allegiance
    /// at 550 gave the original's squad a period of 48 on block 601 and
    /// this crate's 0. The Colosseum and Kremlin arms read the player's
    /// wonders since item 4162 (`docs/LEADERS.md` §5.3).
    ///
    /// Also called eagerly by `gain_tech`'s Civic-4 arm (item 4990,
    /// [`Sim::gain_tech`]'s caller in `tech/gain.rs`).
    pub(crate) fn calc_attrition(&mut self, who: Player) {
        let w = who as usize;
        if w >= self.territory.players.len() {
            return;
        }
        // `if give_att_disabled != 0: att = 0` (the original's
        // first test, `docs/LEADERS.md` §5.2, fault 4). Only a trigger
        // writes the flag.
        if self.territory.players[w].give_disabled {
            self.territory.players[w].strength = 0;
            return;
        }
        let steps = self
            .tables
            .tech_tree
            .roles
            .attrition_preq
            .iter()
            .take_while(|row| {
                row.is_some_and(|t| {
                    self.tables
                        .tech_tree
                        .has_tech(&self.tables.setup, &self.tech[w], t)
                })
            })
            .count();
        // The Colosseum and Kremlin arms, by `has_wonder` (`docs/LEADERS.md`
        // §5.3, fault 2, item 4162): the record diff parted on them, ours
        // 2 against 3 under a Colosseum (run1314b, block 3209) and 8
        // against 16 under a Kremlin (run762, block 4574).
        let wonders = self.wonders_held(who);
        let held = |k: usize| wonders & (1 << k) != 0;
        let mods = crate::territory::attrition::StrengthMods {
            colosseum: held(crate::tech::wonder::COLOSSEUM),
            russian: self.cities.nation.get(w).is_some_and(|n| n.russians),
            kremlin: held(crate::tech::wonder::KREMLIN),
            ..crate::territory::attrition::StrengthMods::default()
        };
        self.territory.players[w].strength =
            crate::territory::attrition::strength(&self.tables.tuning, steps, &mods);
    }

    /// Gives a dead unit's supply slot back — `Unit::close` — and takes it
    /// out of both collision indices, which is `Object::remove_from_world`
    /// (`docs/COLLISION.md` §2, §3). This is every death path's tail.
    pub(crate) fn close_supply(&mut self, unit: usize) {
        self.close_supply_in(unit, false);
    }

    /// [`Sim::close_supply`], with `keep_disc` for `Object::close@00647160`'s
    /// `blocks_while_dead` arm: a combat death of a type that carries
    /// `uflags::BLOCKS_WHILE_DEAD` skips `remove_from_world`, and its
    /// occupancy disc stands (`docs/GOLDEN.md` §125).
    pub(crate) fn close_supply_in(&mut self, unit: usize, keep_disc: bool) {
        let owner = self.units[unit].owner as usize;
        if let Some(slot) = self.units[unit].supply_slot.take() {
            self.territory.supply[owner].list.close(slot);
        }
        // `Unit::close@0060ee50`'s own: the route goes back with the unit.
        if let Some(slot) = self.units[unit].caravan.take() {
            let who = self.units[unit].owner;
            self.close_caravan(who, slot);
        }
        // And the hero's and the special's slots, and a citizen's hold
        // doober (`docs/SCOUT.md` §16, `docs/ORDERS.md` §6.12).
        self.close_caster_slot(unit);
        // `Unit::close@0060ee50`'s merchant arm: the leader's `0x2000000`
        // for any merchant, and the footprint `cast_unpack` blocked given
        // back when the trader is deployed — neither packed nor packing
        // (`docs/MERCHANT.md` §3.2).
        if self.is_merchant(unit) {
            let who = self.units[unit].owner;
            self.economy_changed(who);
            let packing = matches!(
                self.units[unit].orders.front().map(|o| &o.body),
                Some(orders::Body::Cast(c)) if orders::spell::is_pack(c.spell)
            );
            if !self.units[unit].combat.packed && !packing {
                self.merchant_footprint(unit, false);
            }
        }
        // `Object::close@00647160`'s off-map arm: `remove_from_inside`
        // ahead of `remove_from_world` (item 4806).
        let in_building = self.units[unit].inside.is_some();
        self.splice_inside(unit);
        self.close_garrison_seat(unit);
        // **And its `add_to_world`, for a building's occupant as for a
        // boat's rider** (item 4944, `docs/COLLISION.md` §3.2):
        // `remove_from_inside@006480f0` splices any object inside
        // something out and ends in `add_to_world@0064d8c0`, which threads
        // it on its retained point's chain and paints its disc there,
        // allocating the null blocks it reaches; `remove_from_world`, below,
        // clears both. Row 58's 9916: the Siege `1/114` (TI 266) dies inside
        // its building, and world record 1526 holds an empty block in theirs.
        if in_building {
            self.close_inside_disc(unit);
            self.chain_add(unit);
        }
        if keep_disc {
            self.units[unit].coll_at = None;
            // The wreck stays on the whole chain of objects until
            // `DeathObj::clear_blocking` (`docs/COLLISION.md` §3.2).
            self.unit_chain_remove(unit);
        } else {
            self.coll_remove(unit);
            self.chain_remove(unit);
        }
    }

    /// Whether anything of `owner`'s supplies a unit standing at `at`.
    ///
    /// A source's liveness is resolved here rather than stored, exactly as the
    /// original resolves it: the supply record holds an index and nothing
    /// else, so a wagon that dies or boards a transport stops supplying with
    /// no bookkeeping anywhere.
    pub fn supplied_at(&self, owner: Player, at: Pos) -> bool {
        let upgrades = self.supply_upgrade_level(owner);
        self.territory.supply[owner as usize].supplies(&self.tables.tuning, upgrades, at, |u| {
            self.units.get(u).map(|w| crate::territory::supply::Wagon {
                pos: w.pos,
                active: w.alive(),
                on_map: w.on_map,
            })
        })
    }

    /// Copies the territory the border pass produced into the holdings the
    /// territory tax reads, and tells the world how much land there is.
    ///
    /// The original keeps both numbers itself — `LeaderData::territory` and
    /// `WorldData::land_size` — and the tax is their ratio. **The unit
    /// cancels**, so counting cells here where the original counts tiles gives
    /// the same wealth; what would not survive is counting one of them in one
    /// unit and the other in the other.
    ///
    /// Marks every player's economy dirty, since this is exactly the kind of
    /// change the original's flag exists for.
    pub fn update_territory_holdings(&mut self) {
        let mut land = 0;
        let mut owned = vec![0; self.territory.players.len()];
        for (region, terrain) in self.world.regions().collect::<Vec<_>>() {
            if terrain != Terrain::Land {
                continue;
            }
            for cell in self.world.cells_in(region) {
                land += 1;
                if let Some(p) = self.world.owner(cell).player() {
                    owned[p as usize] += 1;
                }
            }
        }
        for (who, holdings) in self.economy.holdings.iter_mut().enumerate() {
            holdings.territory = owned[who];
            holdings.land_size = land;
        }
        // `territory_high = max(territory_high, territory)` for every slot
        // with `leader_flags & 1` (`GameDaemon::check_borders` and
        // `World::compute_all_territory`, `docs/LEADERS.md` §20.2), the same
        // two moments `territory` is summed again.
        for (who, high) in self.territory.territory_high.iter_mut().enumerate().take(8) {
            if let Some(&t) = owned.get(who) {
                *high = crate::territory::fold_territory_high(*high, t);
            }
        }
        for l in &mut self.economy.ledgers {
            l.dirty = true;
        }
    }

    /// A Colosseum, Eiffel Tower or Tikal: the three wonders
    /// `compute_reg_territory` asks `has_wonder` for (item 2106), whose
    /// activation (`Build::activate@00623e20`, `LAB_00626ac1`) and close
    /// (`Build::close@00628980`, `0x628f80`; item 5066) fix the borders.
    pub(crate) fn is_border_wonder(&self, ty: Option<usize>) -> bool {
        let line = &self.tables.tech_tree.roles.wonder_line;
        let borders = [
            crate::tech::wonder::COLOSSEUM,
            crate::tech::wonder::EIFFEL_TOWER,
            crate::tech::wonder::TIKAL,
        ];
        ty.and_then(|t| self.tables.build_types[t].tree)
            .is_some_and(|t| borders.iter().any(|&k| line.get(k) == Some(&t)))
    }

    /// The per-player half of the border bonus, read from live state —
    /// `World::compute_reg_territory@006b0bb0`'s own opening loop, which
    /// rebuilds all eight rows on every pass.
    ///
    /// The Civic level is `data_encrypted->epoch[1] ^ 0x63187`, the same
    /// field `LeaderData::get_city_limit` reads, and it feeds both
    /// `CIVIC_UPGRADE_TERR` and the Russians' per-step flat bonus.
    ///
    /// **The gem term is live**, and it is the one of the four seams a
    /// capture ever reached: Great Lakes' AI has a Merchant on the map's
    /// one Gems deposit by frame 23,999 (run80), so its border is wider
    /// than a gem-less table's. `compute_reg_territory`'s arm is an
    /// inlined `LeaderData::has_rare(`[`economy::GEMS`]`)` over
    /// `rare | rare_conquest`, which is what [`Sim::has_rare`] answers.
    ///
    /// **The temple and fort border levels** are `1` plus the highest of
    /// `TEMPLEBORDERS2..4` / `FORTBORDERS2..4` held
    /// ([`tech::Roles::temple_borders_preq`]), since item 552: chapter
    /// four's Religion at 400 moved run132's border 296 → 327 and this
    /// crate's not at all while the level was a constant 1.
    ///
    /// **The three wonders are `has_wonder`'s** (item 2106): Tikal
    /// (`0x214`), the Colosseum (`0x212`) and the Eiffel Tower (`0x21c`),
    /// as [`Sim::wonders_held`] answers. Tikal read `Nation::tikal`, which
    /// nothing wrote, and the other two a constant `false`.
    ///
    /// **Still a seam**: the AI handicap allowance, which is unreachable in
    /// any game run here (`docs/ATTRITION.md`, "Territory").
    pub(crate) fn player_borders(&self, who: Player) -> territory::PlayerBorders {
        let w = who as usize;
        let civic = self.tech[w].epoch[tech::Line::Civic.index()].max(0);
        let roles = &self.tables.tech_tree.roles;
        let temple_level = 1 + self.bonus_level(who, &roles.temple_borders_preq) as i32;
        let fort_level = 1 + self.bonus_level(who, &roles.fort_borders_preq) as i32;
        let n = &self.cities.nation[w];
        let held = self.wonders_held(who);
        territory::PlayerBorders::new(
            &self.tables.tuning,
            civic as usize,
            temple_level,
            fort_level,
            &territory::Wonders {
                colosseum: held & (1 << tech::wonder::COLOSSEUM) != 0,
                tikal: held & (1 << tech::wonder::TIKAL) != 0,
                eiffel_tower: held & (1 << tech::wonder::EIFFEL_TOWER) != 0,
            },
            &territory::NationBonuses {
                roman: n.romans,
                russian: n.russians,
                gems: self.has_rare(who, economy::GEMS),
                civic,
            },
            0,
        )
    }

    /// Recomputes every border from scratch.
    ///
    /// Wholesale, which is what the original does at game setup and **not**
    /// what it does in play: there, `GameDaemon::check_borders` recomputes
    /// invalidated regions on a shared budget of 256 cells a frame, so a cell
    /// can carry stale ownership for up to `land cells / 256` frames after a
    /// city changes hands. In play this is the *target* a fix computes, and
    /// [`crate::territory::border_pass`] copies it onto the map at that pace (item 1106,
    /// `docs/ATTRITION.md`, "Territory").
    pub fn recompute_territory(&mut self) {
        let players = u8::try_from(self.territory.players.len()).expect("too many players");
        let by_source = territory::compute_all_territory_won(
            &mut self.world,
            &self.tables.tuning,
            &self.territory.sources,
            players,
        );
        let mut city_of = vec![-1; self.territory.sources.len()];
        for (c, city) in self.cities.cities.iter().enumerate() {
            if let Some(si) = city.source.filter(|&si| si < city_of.len()) {
                city_of[si] = c as i32;
            }
        }
        self.territory.territory_won = by_source
            .into_iter()
            .map(|si| usize::try_from(si).map_or(-1, |si| city_of[si]))
            .collect();
    }

    /// One unit's attrition for one frame — the refresh, the supply veto, and
    /// the damage.
    pub(crate) fn process_attrition(&mut self, i: usize, frame: i64) -> Option<Tick> {
        let phase = self.units[i].phase(frame);

        // The refresh. `process_attrition` clears the period on entry, so an
        // exempt unit comes out of it with nothing pending.
        if phase % ATTRITION_REFRESH_FRAMES == 0 {
            let outcome = self.attrition_for(i);
            // **`attrition_stamp`'s peace and assassin arms**
            // (`Unit::process_attrition@005e11a0`, `docs/LEADERS.md` §5.2):
            // past every exemption, a bleed assigned by either arm is the
            // one that ignores supply, and it stamps the unit owner's slot.
            if let crate::territory::attrition::Outcome::Period {
                ignores_supply: true,
                ..
            } = outcome
            {
                self.note_attrition_arm(self.units[i].owner, frame);
            }
            // **The arms' meeting** (`Unit::process_attrition@005e11a0:251`,
            // `:283`, `:315`; item 5138, `docs/VISION.md` §6.2): past every
            // exemption, the peace arm, the assassin arm and the generic arm
            // under `get_attrition() != 0` each call `Leader::meet(owner,
            // ground)` unless the owner's `treaties[ground] & 1` is already
            // set — the raw bit, with no defeated test. A bleed on another
            // player's ground is first contact (run2265: seat 7's Citizen
            // on seat 6's ground on 5956).
            if let crate::territory::attrition::Outcome::Period { .. } = outcome
                && let Some(o) = self.world.owner_at(self.units[i].pos).player()
            {
                let owner = self.units[i].owner;
                let met = self
                    .leaders
                    .treaties
                    .get(owner as usize)
                    .and_then(|r| r.get(o as usize))
                    .is_some_and(|t| t & 1 != 0);
                if o != owner && !met {
                    self.meet(owner, o);
                }
            }
            let unit = &mut self.units[i];
            // `Unit::process@00610bc0:453`, the refresh's clear of the
            // veto's mark (item 4554).
            unit.unit_masks2 &= !crate::combat::umask2::SUPPLIED;
            match outcome {
                crate::territory::attrition::Outcome::Exempt(_) => {
                    unit.attrition = 0;
                    unit.attrition_mark = false;
                    unit.ignores_supply = false;
                }
                crate::territory::attrition::Outcome::Period {
                    frames,
                    ignores_supply,
                } => {
                    unit.attrition = frames;
                    unit.attrition_mark = frames != 0;
                    unit.ignores_supply = ignores_supply;
                }
            }
        }

        let unit = &self.units[i];
        if unit.attrition == 0 || phase % i64::from(unit.attrition) != 0 {
            return None;
        }
        // Supply gets first refusal — `Unit::process_supply`. A unit inside a
        // friendly supply radius takes no attrition at all, which is the whole
        // reason an army can campaign abroad. The two refusals before the
        // search are the interesting ones: a peace or assassin bleed gives up
        // immediately, and militia and supply units are never sheltered.
        let sheltered = !unit.ignores_supply
            && unit.kind.shelterable()
            && self.supplied_at(unit.owner, unit.pos);

        if sheltered {
            // `:535`: the vetoed tick ORs the mark into `unit_masks2`, the
            // word the units walk prints (item 4554).
            self.units[i].unit_masks2 |= crate::combat::umask2::SUPPLIED;
            return None;
        }
        Some(self.suffer_attrition(i, frame))
    }

    /// **`Unit::suffer_attrition@005e1a10`**: one tick's damage, for the
    /// period's bleed above and a detected decoy's
    /// ([`Sim::recover_mana`]). Its argument gates the graphic alone.
    pub(crate) fn suffer_attrition(&mut self, i: usize, frame: i64) -> Tick {
        // The walk is [`suffer_view::suffer_attrition_steps`], the swept one
        // (item 3372): the damage is sixteenths of a hit point per figure,
        // carried through a fractional accumulator the way
        // `Object::take_damage` carries it (a lone figure loses one whole
        // point a tick, a figure in a squad of four one every fourth tick),
        // **and the squad is counted, not stored** (item 552): the view asks
        // `curr_uber_size`, which walks up to the captain and counts down the
        // chain, and a figure falls at its share of the squad's hit points
        // (`docs/COMBAT.md` §7.2 step 8, `docs/GOLDEN.md` §135, run936).
        let mut view = crate::territory::suffer_view::SimSuffer {
            sim: self,
            frame,
            unit: i,
            outcome: None,
        };
        let killed = crate::territory::suffer_view::suffer_attrition_steps(&mut view, false);
        let (sixteenths, lost, _) = view.outcome.expect("the hurt call is always made");
        if killed {
            // `Object::take_damage`'s `die` with `dtype` 1 — the whole combat
            // tail, `Unit::close`'s draw and orders and the thirty-frame hold
            // on the number (`docs/COMBAT.md` §59.3, `docs/GOLDEN.md` §135).
            self.die_by_attrition(i, frame);
        }
        Tick {
            unit: i,
            frame,
            sixteenths,
            lost,
            killed,
        }
    }

    pub(crate) fn attrition_for(&self, i: usize) -> crate::territory::attrition::Outcome {
        let unit = &self.units[i];
        let ground = self.world.owner_at(unit.pos);
        // **The aged-up arm's two ages** (item 4543; `docs/ATTRITION.md`
        // §3): `UnitData::get_attrition@00608fd0` reads each leader's
        // `ages` word, `*(leaders[p] +0x6eb8) +0xdc ^ 0x62766`, the ground
        // owner's less the unit owner's ([`tech::PlayerTech::ages`]). The
        // record never held an age of its own.
        //
        // **And a defeated ground owner bleeds nothing** (item 5232,
        // `docs/RECGAME.md` §111): `Unit::process_attrition@005e11a0:64`–`:69`
        // returns 0 when the owner's `leader_flags` lacks bit 0 (seated) or
        // bit 1 (alive; `Leader::defeat` clears it). Every slot here is
        // seated, so [`PlayerState::active`] is the defeat's complement, read
        // at the call (row 103's 15424: who 7 falls to who 6 and theirs ends
        // Flamethrower 6/161's period 12).
        let aged = |p: Player| crate::territory::attrition::PlayerState {
            age: self.tech.get(p as usize).map_or(0, |t| t.ages),
            active: !self
                .leaders
                .defeated
                .get(p as usize)
                .copied()
                .unwrap_or(false),
            ..self.territory.players[p as usize]
        };
        let victim = &aged(unit.owner);
        // `get_attrition`'s Foraging arm asks `UnitData::is_idle@0046fa40`:
        // an empty order list (item 4159's third residue). The worker arm's
        // `is_gathering` and `non_flat_gather` are the unit's orders of the
        // moment, never its type's (item 4615: run1848's 5940, who=2's
        // Citizen walking back to its own Woodcutter, exempt in theirs).
        let kind = crate::territory::attrition::UnitKind {
            idle: unit.orders.is_empty(),
            gathering_non_flat: self.gathering_non_flat(i),
            ..unit.kind
        };
        let at_war = ground
            .player()
            .is_none_or(|o| self.leaders.at_war[unit.owner as usize][o as usize]);
        // Check 6, `Unit::process_attrition@005e11a0`'s `diplos` pair: the
        // victim's `diplos[ground]` (`LeaderData +0x74`, read at
        // `0xe3a404 + victim * 0x6eec + ground * 4`, `leaders.list` being
        // `0xe3a390`) and the ground's `diplos[victim.who]` both 2: an
        // alliance both ways, `LeaderData::is_ally` (item 4429: the sample's
        // computer 2's Citizen on its ally 0's ground on 2111).
        let mutual_treaty = ground
            .player()
            .is_some_and(|o| o != unit.owner && self.is_ally(unit.owner, o));
        // Check 13's other arm (`:265`–`:268`, item 5607, `docs/RECGAME.md`
        // §244.1): under `team_style` 2 the ground of an enemy who is not
        // the unit owner's target.
        let assassin = self.ai.lobby.team_style == 2
            && ground
                .player()
                .is_some_and(|o| self.leader_target(unit.owner) != o);
        let situation = crate::territory::attrition::Situation {
            ground,
            in_free_zone: false,
            mutual_treaty,
            at_war,
            in_war_grace: false,
            assassin,
            conquest_exempt: false,
        };
        crate::territory::attrition::process(
            &self.tables.tuning,
            &kind,
            unit.owner,
            victim,
            &situation,
            aged,
        )
    }
}
