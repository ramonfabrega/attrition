//! Damage and death: `Object::do_damage` and `take_damage`, plunder and refunds, `close`, `die` and the death pool (STRUCTURE §5, move 7).

use super::*;

/// A legacy caller can identify a projectile hit without having its graphic.
#[derive(Clone, Copy)]
pub(crate) enum HitSource<'a> {
    Direct,
    Round(Option<&'a combat::Projectile>),
}

/// Some deaths bypass the hit entirely. Their figures keep their current facing.
#[derive(Clone, Copy)]
pub(crate) enum CasualtyPose<'a> {
    Unarmed,
    Hit(HitSource<'a>, Angle),
}

impl CasualtyPose<'_> {
    /// The angle a figure at `at` turns to on a lethal turn: the blow's
    /// reverse for a direct hit, the landing's bearing for a round. `None`
    /// where nothing turns (an unarmed close, a round not retained).
    fn turned_to(self, at: Pos) -> Option<Angle> {
        let Self::Hit(source, angle) = self else {
            return None;
        };
        match source {
            HitSource::Direct => Some(Angle(angle.0.wrapping_add(i32::MIN))),
            HitSource::Round(p) => p.map(|p| find_angle(p.landing.x - at.x, p.landing.y - at.y)),
        }
    }

    fn apply(
        self,
        places: &mut [combat::Lie],
        turn: bool,
        art: &crate::units::anim::Art,
    ) -> Option<(i32, Single)> {
        let Self::Hit(source, angle) = self else {
            return Some((-1, Single::ZERO));
        };
        let round = match source {
            HitSource::Direct => None,
            HitSource::Round(p) => Some(p?),
        };
        // Object::take_damage turns each eligible figure before recording the
        // first figure's relative angle. Both positions are in map coordinates.
        if turn {
            for place in places.iter_mut() {
                place.angle = match round {
                    Some(p) => find_angle(p.landing.x - place.pos.x, p.landing.y - place.pos.y),
                    None => Angle(angle.0.wrapping_add(i32::MIN)),
                };
            }
        }
        let Some(p) = round else {
            return Some((-1, Single::ZERO));
        };
        let piece = if art.casualty_attachments.contains(&p.gpiece) {
            p.gpiece
        } else {
            -1
        };
        let relative = Angle(angle.0.wrapping_sub(places.first()?.angle.0));
        Some((
            piece,
            Single::from_i32(crate::movement::angle_to_degrees(relative)),
        ))
    }
}

impl Sim {
    // ------------------------------------------------------------------
    // Delivery
    // ------------------------------------------------------------------

    /// **The tail of `Object::do_damage@0064c1d8`: a city at its ceiling**
    /// (`docs/AI.md` §142). After `Build::check_capture` has answered no, a
    /// hit by another player's object on an active city building whose
    /// `damage` has reached `hits(0)` (1) has a computer leader's **siege**
    /// attacker, itself carrying `unit_masks & 0x40000` and sitting in an
    /// army, drag that army onto the city (`Army::charge`, an `ATTACK_TO`
    /// at the front of the queue), and (2) stamps the city's
    /// `reduce_stamp` — always on the hit that brought it to the ceiling
    /// (`fresh`, `local_70`), and once in 300 frames after. The
    /// notice, the sound and the text bubble that follow are the
    /// interface's and are not carried.
    pub(super) fn city_reduced(&mut self, attacker: Obj, b: usize, fresh: bool) {
        let who = self.owner_of(attacker);
        let bd = &self.buildings[b];
        if !self.building_is_city(b) || who == bd.owner || !bd.active || bd.damage < bd.hits_now() {
            return;
        }
        let Some(c) = bd.city else {
            return;
        };
        if let Obj::Unit(u) = attacker
            && self.ai_driven(who)
            && self.is_siege_unit(u)
            && self.unit_ai_bit(u)
            && let Some(slot) = self.army_of(u)
        {
            self.army_charge(who, slot, Obj::Building(b));
        }
        if !fresh && self.frame - self.cities.cities[c].reduce_stamp < 300 {
            return;
        }
        self.cities.cities[c].reduce_stamp = self.frame;
        // **The city lost and won** (item 4605, `0064c7xx`): `add_event`
        // at the building's point, `-6 - (striker is told)`, the striker's
        // neon, `ping_times` -1. The victim reads -6 and the striker -7;
        // an ally who sees the building is not carried (parked 4605b).
        let (at, vic) = (self.pos_of(Obj::Building(b)), self.buildings[b].owner);
        let tint = crate::observe::alerts::Tint::Neon(who);
        self.alert(-6, at, 1 << vic, tint, -1);
        self.alert(-7, at, 1 << who, tint, -1);
    }

    /// `Object::do_damage` (§7.1): computes, scales and delivers one hit from
    /// `attacker` to `target`. `count` is 8.8; `ammo` says a projectile
    /// delivered it; `splash` marks a fringe; `quiet` suppresses the
    /// target's opportunity response. Returns what `take_damage` did.
    #[allow(clippy::too_many_arguments)]
    pub fn do_damage(
        &mut self,
        attacker: Obj,
        target: Obj,
        angle: Angle,
        ammo: bool,
        count: i32,
        splash: bool,
        quiet: bool,
        frame: i64,
    ) -> Option<Taken> {
        let source = if ammo {
            HitSource::Round(None)
        } else {
            HitSource::Direct
        };
        self.do_damage_round(attacker, target, angle, source, count, splash, quiet, frame)
    }

    /// [`Self::do_damage`] for a round's blow, which also says whether the
    /// round's ammo piece burns ([`combat::Projectile::flame`]): `ammo` is
    /// `Object::do_damage`'s `param_5 >= 0`, and `flame` its
    /// `verify_ammo_flags(ammo[param_5].gpiece, 0x10)`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn do_damage_round(
        &mut self,
        attacker: Obj,
        target: Obj,
        angle: Angle,
        source: HitSource<'_>,
        count: i32,
        splash: bool,
        quiet: bool,
        frame: i64,
    ) -> Option<Taken> {
        let ammo = matches!(source, HitSource::Round(_));
        let flame = matches!(source, HitSource::Round(Some(p)) if p.flame);
        // **No test of the target at the head** (`Object::do_damage@0064a480
        // :133`–`:145`, item 5087, A19): `param_6 < 1`, then the decoy.
        // A target whose slot has closed — the Immortals' second blow
        // after its first killed (`Unit::fight@005fd4d0:787`–`:792`) —
        // runs the body: `get_damage`, the opportunity and its overkill
        // record, the blow's counters and the treaty bit, and
        // `take_damage`'s own `flags & 1` ([`Self::take_damage_typed`])
        // answers it with nothing. A unit off the map is struck too.
        if count < 1 {
            return None;
        }
        // The crate's own: a building with no combat columns neither
        // shoots nor is shot at, and no table prices a blow on it.
        if let Obj::Building(b) = target
            && self.buildings.get(b).is_none_or(|b| b.combat.is_none())
        {
            return None;
        }
        // **A decoy's blow is no blow** (`Object::do_damage@0064a480`'s head,
        // item 1522): after the `count < 1` return, an attacker whose
        // vtable `+0x18` answers 1 (a unit) and whose `unit_masks & 1` is
        // set returns at once — before `get_damage`, before the first-wound
        // draw, before any bookkeeping. A General's decoys fire (the launch
        // draws are spent and the round flies its whole arc) and every round
        // lands on nothing: run666's `1/96`, `1/95` and `1/106`, three
        // Bombard decoys (`mana_burn` counting, `unit_masks` 0x5100d, 0x5100d,
        // 0x5100f) struck `0/2000` for nothing where `1/139` and `1/84`
        // (0x5100e) struck it for 135.
        if let Obj::Unit(a) = attacker
            && self.units[a].decoy
        {
            return None;
        }
        // **A hit on another player's object marks both leaders' treaties**
        // (`Object::do_damage@0064a480:327`–`:332`, after the scaling and
        // before `take_damage`): `treaties[victim] |= 2` on the attacker's
        // leader and `treaties[attacker] |= 2` on the victim's — bit 1, the
        // "has struck" bit beside `meet`'s bit 0. Unconditional on what the
        // hit does, so a nuke's ring marks the struck leader's row.
        let (hit_by, hit_who) = (self.owner_of(attacker), self.owner_of(target));
        // **W1, the blow** (`do_damage@0064a480`, `64a8b3..64a91e`, just
        // ahead of the treaty test): `hits_current_frame[attacker] += s`,
        // `damage_current_frame[victim] += s`, `s = 5` for an `is_siege`
        // attacker type on a building, else 1 (`docs/LEADERS.md` §3.2).
        let siege_on_building = matches!(attacker, Obj::Unit(u) if self.is_siege_unit(u))
            && matches!(target, Obj::Building(_));
        self.note_blow(hit_by, hit_who, siege_on_building);
        if hit_by != hit_who {
            self.treaty_on(hit_by, hit_who, 2);
        }
        let ap = self.profile(attacker);
        let tp = self.profile(target);
        let at = self.attacker_side(attacker);
        let tt = self.target_side(target, attacker);
        let owner = self.owner_of(attacker) as usize;
        let pct = self.table_pct(attacker, target);
        let mut dmg = combat::get_damage(
            &self.tables.tuning,
            &ap,
            at,
            &tp,
            tt,
            self.attack_of(attacker),
            self.armor_of(target),
            pct,
            angle,
            splash,
            frame,
            &self.damage_mods(attacker),
        );
        if std::env::var_os("RON_PROBE_5572").is_some() && (7815..=7830).contains(&frame) && self.owner_of(target) == 2 {
            let id = |o: Obj| match o {
                Obj::Unit(u) => (self.units[u].owner, self.units[u].index, Some(self.units[u].type_index), self.units[u].pos, self.units[u].contact),
                Obj::Building(b) => (self.buildings[b].owner, self.buildings[b].index, None, self.buildings[b].pos, false),
            };
            eprintln!("P5572 f{frame} {:?} -> {:?} ammo {ammo} count {count} splash {splash} quiet {quiet} angle {} pct {pct} attack {} armor {} dmg {dmg}\n   ap {ap:?}\n   at {at:?}\n   tp {tp:?}\n   tt {tt:?}\n   mods {:?}",
                id(attacker), id(target), angle.0, self.attack_of(attacker), self.armor_of(target), self.damage_mods(attacker));
        }
        // Step 2: the target's captain reacts, and the overkill record.
        if let Obj::Unit(t) = target
            && !quiet
        {
            self.target_opportunity(t, attacker, frame);
            // `0064a5dd`: the **struck** unit's `unit_masks & 0x10` — which
            // [`Sim::mark_contact`] raises on the responder, the captain the
            // walk reached — doubles the blow.
            if self.units[t].contact {
                dmg = dmg.wrapping_mul(2);
            }
            let u = &mut self.units[t];
            if u.combat.damage_frame == 0
                || frame - u.combat.damage_frame >= i64::from(self.tables.tuning.overkill_frames)
            {
                u.combat.damage_frame = frame;
                u.combat.damage_o = at.captain;
                u.combat.damage_who = i32::try_from(owner).unwrap_or(-1);
            }
        }
        // `do_damage@0064a480:194`–`:198`: a live, non-missile attacker's
        // blow scrambles a base's fighter (item 3990).
        if let Obj::Building(b) = target
            && !ap.has(combat::mask::MISSILE)
            && self.obj_alive(attacker)
        {
            let at = self.pos_of(attacker);
            self.attempt_launch(b, at);
        }
        // Step 5: scale.
        let dealt = combat::scale(
            dmg,
            count,
            matches!(attacker, Obj::Unit(_)),
            ammo,
            ap.ammo_per_att,
            ap.uber_size,
        );
        // Step 6: `dtype`, which is the death animation's gate (§42.1).
        // `get_damage` leaves 2, or 3 for an EXPLOSIVE/BOMBARD attacker;
        // `do_damage` then overrides it to **4** for an ammo whose graphic
        // piece carries flag `0x10`, and to **1** for a Build-proper
        // target — the second test runs after the first, so a burning round
        // on a building is 1. The `0x10` piece is `effects_graphics.xml`'s
        // `flame="1"` (item 3580: run1202b's Fire Lances `1/31` kills the
        // Citizen `0/10` on 3030 with `Unit::close`'s three draws).
        let dtype = if tt.build_proper {
            1
        } else if ammo && flame {
            4
        } else {
            let shot_is_four = matches!(attacker, Obj::Building(b) if self.building_shot(b) == 4);
            combat::death_type(
                ap.obj_masks,
                !matches!(attacker, Obj::Unit(_)),
                shot_is_four,
            )
        };
        // `local_70` (`do_damage@0064a480`, `0064a8ac`): the struck city
        // building was still below its ceiling when the hit began.
        let fresh = matches!(target, Obj::Building(b)
            if self.building_is_city(b)
                && self.buildings[b].active
                && self.buildings[b].hits_now() > self.buildings[b].damage);
        // `local_20` (`do_damage@0064a480`, `64a806..64a828`), read before
        // the take: the target is alive, a Build proper and active — W2's
        // 5 against 2 (`docs/LEADERS.md` §3.2).
        let raze_active = matches!(target, Obj::Building(b)
            if self.buildings[b].alive && self.buildings[b].active);
        // `do_damage@0064a480`: the target's type, read before the take
        // (`score_combat`'s building arm prices it, `docs/LEADERS.md`
        // §18.2).
        let raze_type = match target {
            Obj::Building(b) => self.buildings[b].ty,
            _ => None,
        };
        // The city alarm, before the take (`0064a9f8`..`0064b2c4`).
        let alarm = self.city_alarm(attacker, target, ap.siege, dealt.whole, frame);
        // Step 7: take.
        let taken = self.take_damage_typed(
            target,
            dealt,
            attacker,
            frame,
            dtype,
            splash,
            Some((source, angle)),
        );
        let killed = matches!(taken, Taken::Died { .. });
        // **`Armies::emergency` is the CITY alarm's, and a unit never
        // reaches it** (`docs/ARMY.md` §15.8, item 399). The call at
        // `do_damage@0064a480:952` is
        // `if (local_30 != 0 && (leaders[param_2].leader_flags & 4) == 0)`,
        // after `take_damage`'s non-zero return has left the function (a
        // kill never reaches it), and `local_30` is [`Self::city_alarm`]'s
        // answer: a heavy hit on a city building, once in 300 frames
        // (item 2235, `docs/GOLDEN.md` §81).
        if alarm && !killed {
            let tw = self.owner_of(target);
            if (tw as usize) < self.ai.armies.len() {
                self.armies_emergency(tw);
            }
        }
        // **A Flamethrower's blow on a garrisoned building burns stand-in
        // citizens** (`do_damage@0064a480:953`–`:1050`, right after the
        // emergency and ahead of the capture check; `docs/COMBAT.md` §7.4).
        if !killed && let Obj::Building(b) = target {
            self.flame_garrison(attacker, b);
            // **A Sunkawakan's blow pays its owner the building's good**
            // (`do_damage@0064a480:1068`–`:1131`): after the flame arm, a
            // target that is not Build-proper has already returned.
            if tt.build_proper {
                self.sunkawakan_pay(attacker, b, dealt.whole);
                // **A dock struck by a Fire Raft or from the air defers
                // its ejection** (`:1136`–`:1154`, after the pay and ahead
                // of the capture check; `docs/COMBAT.md` §7.5).
                self.dock_struck_from_the_air(attacker, b);
            }
        }
        // **The builder spill comes before the capture** (item 5346,
        // `docs/RECGAME.md` §182–§183): `do_damage@0064a480` walks the
        // repairers (`:1155`–`:1300`, the nested `do_damage(…, 0, 1)` at
        // `:1284`) after the dock arm and ahead of the `is_city` test and
        // `Build::check_capture` (`:1306`–`:1322`), the reduce after both.
        // So a repairer struck by a blow that captures its city asks
        // `find_city_at` while that city is still its owner's: row 111's
        // `6/42` on 16,310 found city 13, bell up, where after the capture
        // it found city 16 and rang it.
        if !killed && let Obj::Building(b) = target {
            self.spill_onto_builders(attacker, b, angle, source, count, frame);
        }
        // Step 8 and 9 on a building: a kill by a non-air, non-splash,
        // non-allied attacker, unit or building, plunders it; a hit that did not kill a capturable
        // building by another player's unit is a capture attempt
        // (`docs/CITIES.md` §7.1, §8.3).
        if let Obj::Building(b) = target {
            let who = self.owner_of(attacker);
            let bowner = self.buildings[b].owner;
            if killed {
                // `buildings_razed[this's player] += 1` on any non-zero
                // take of a building, before and outside the plunder's
                // gate: an ally's or one's own building counts
                // (`docs/LEADERS.md` §2.2).
                self.note_raze(who);
                // **`score_combat`** (`do_damage@0064a480:917`–`:929`): the
                // attacker's player takes a fifth of the razed building's
                // kill value, its owner's count already without it; an
                // ally's (itself included) comes off, floored at 0.
                if let Some(r) = raze_type {
                    self.note_score_kill(
                        who,
                        crate::leaders::score::Victim::Building(r),
                        bowner,
                        true,
                    );
                }
                // **W2, the structure kill** (`64bbb5..64bbe3`), with no
                // unit, splash, air or ally gate: `k` 5 for a building
                // active before the take, else 2 (`docs/LEADERS.md` §3.2).
                self.note_rate_kill(who, hit_who, if raze_active { 5 } else { 2 });
                // **The attacker's kind is not asked** (item 4889,
                // `docs/RECGAME.md` §7.1): `do_damage@0064a480:931`–`:939`
                // gates on the attacker type's `domain` (`+0x218`, an
                // `ObjectTypeData` word a building's type carries too),
                // `param_7` (splash), the alliance and the target's vslot
                // `0x20`, so a building's arrow that razes plunders too.
                if !splash && !matches!(ap.domain, Domain::Air) && !self.is_ally(who, bowner) {
                    self.plunder_kill(b, who);
                }
            } else {
                let captured = if let Obj::Unit(u) = attacker
                    && who != bowner
                    && self.capture_eligible(b)
                {
                    self.check_capture(b, u)
                } else {
                    false
                };
                if !captured {
                    self.city_reduced(attacker, b, fresh);
                }
            }
        }
        self.combat.hits.push(combat::Hit {
            frame,
            attacker,
            target,
            damage: dmg,
            dealt,
            splash,
            killed,
        });
        // **Only a Flamethrower's blow breaks a trench** (`docs/COMBAT.md`
        // §7.4, item 5152): `do_damage@0064a480`'s `is(0x83, 0)` at
        // `64bc1b`..`64bc3d` jumps past both arms to `64beb7` for any
        // other attacker; on a unit target (vslot `0x18`) a set
        // `unit_masks & 0x2000000` is cleared with `unit_masks2 &=
        // 0xffffefff` and `&= 0xfffdffff` (`64bc61`..`64bc94`). Row 92's
        // `6/58` (a Marine Infantry entrenched since before 10981) took
        // `2/58`'s blow on 10982 and kept its trench in theirs.
        if !killed
            && let Obj::Unit(t) = target
            && ap.is(combat::role::IS_FLAMETHROWER)
            && self.units[t].combat.entrenched
        {
            self.units[t].combat.entrenched = false;
            self.units[t].unit_masks2 &=
                !(combat::umask2::ANTIPATER_TRENCH | combat::umask2::MARINE_TRENCH);
        }
        Some(taken)
    }

    /// **The city alarm** — `Object::do_damage@0064a480`'s building branch
    /// (`0064a9f8`..`0064b2c4`, the decompile's lines 428–735), run before
    /// the take, for a hit across owners on an active building that belongs
    /// to a city (`BuildData +0x72 >= 0`). Item 2235, `docs/GOLDEN.md` §81.
    ///
    /// ```text
    /// heavy = the attacker's type is_siege (UnitTypeData: unit_flags & 0x20000)
    ///      or damage + dealt >= hits / 10   (a fort or tower — type vslot +0x104,
    ///                                         ObjectTypeData::is_defense — or a city)
    ///                         hits / 4     (anything else)
    /// city c not the capital (city_flags & 0x10 clear):
    ///   heavy: alarm when frame − c.attack_stamp > 300;
    ///          c.attack_stamp = c.raid_stamp = frame
    ///   light: c.raid_stamp = frame
    /// the capital:
    ///   heavy: alarm when frame − victim.capital_stamp[attacker] > 300, and the
    ///          stamp takes the frame then; the city's own stamps are not written
    ///   light: c.raid_stamp = frame
    /// ```
    ///
    /// Answers the alarm, `local_30`, which gates `Armies::emergency`.
    ///
    /// **And the victim leader's stamps** (`docs/LEADERS.md` §4.2, item
    /// 4176), in the same block. `heavy` is computed for any active
    /// building, before the city test, so a city-less one keeps its own:
    ///
    /// ```text
    /// 1 capital, heavy:  frame − capital_stamp[att] > 300 → attack, raid and
    ///                    capital_stamp[att] = frame; then the ally step
    /// 2 city, heavy:     frame − c.attack_stamp > 300 → raid, attack[att] =
    ///                    frame; c.attack_stamp = c.raid_stamp = frame; then
    ///                    the ally step
    /// 3 city, light, or a worker gathering at one: frame − c.raid_stamp >
    ///                    300 → raid, attack[att] = frame; c.raid_stamp = frame
    /// 4 every blow:      the territory step ([`Self::territory_stamp`])
    /// ally step:         frame − ally_stamp[att] > 300 → ally_stamp[att] = frame
    /// ```
    ///
    /// Every leader row is the **victim's**, by the striker's owner byte;
    /// no arm has a console or alliance gate on a store. The notices and
    /// the sounds are not carried.
    pub(crate) fn city_alarm(
        &mut self,
        attacker: Obj,
        target: Obj,
        siege: bool,
        whole: i32,
        frame: i64,
    ) -> bool {
        let (att, vic) = (self.owner_of(attacker), self.owner_of(target));
        if att == vic {
            return false;
        }
        // `:334`: the slot's `flags & 1`, then a Build, then `is_active`.
        let heavy = match target {
            Obj::Building(b) if self.buildings[b].alive && self.buildings[b].active => {
                (matches!(attacker, Obj::Unit(_)) && siege) || {
                    let bd = &self.buildings[b];
                    let defense = bd.ty.is_some_and(|t| {
                        crate::cities::build::is_fort(&self.tables.build_types, t)
                            || crate::cities::build::is_tower(&self.tables.build_types, t)
                    });
                    let ceiling = if defense || self.building_is_city(b) {
                        bd.hits_now() / 10
                    } else {
                        bd.hits_now() / 4
                    };
                    bd.damage + whole >= ceiling
                }
            }
            _ => false,
        };
        let mut alarm = false;
        match target {
            Obj::Building(b) if self.buildings[b].alive && self.buildings[b].active => {
                if let Some(c) = self.buildings[b].city {
                    if !heavy {
                        self.light_city_stamps(att, vic, c, target, frame);
                    } else if self.cities.cities[c].capital {
                        let stamp = &mut self.ai.ai[vic as usize].capital_stamp[att as usize];
                        if frame - *stamp > 300 {
                            *stamp = frame;
                            self.stamp_raid_and_attack(vic, att, frame);
                            alarm = true;
                            // `0064ae20`: the capital's attack alert.
                            self.attack_alert(target, 1 << vic);
                        }
                        self.ally_step(vic, att, target, frame);
                    } else {
                        let city = &mut self.cities.cities[c];
                        alarm = frame - city.attack_stamp > 300;
                        city.attack_stamp = frame;
                        city.raid_stamp = frame;
                        if alarm {
                            self.stamp_raid_and_attack(vic, att, frame);
                            // `0064ab9c`: the city's attack alert.
                            self.attack_alert(target, 1 << vic);
                        }
                        self.ally_step(vic, att, target, frame);
                    }
                }
            }
            // **The worker arm** (`0064a9xx`, the decompile's lines 400–
            // 424): a struck worker (`ObjectData::is_worker`) whose action
            // (`UnitData::get_action@00608450`) answers `get_gather_order`
            // (order vslot `+0xe4`, by the PDB's method record) with an
            // active building of the victim's in a city raids that city —
            // always the light arm, `local_34` still 0. run437's citizens
            // gathering at the Farm `1/2001`, struck on 671, 672 and 690.
            Obj::Unit(t) if self.is_worker(t) => {
                let gather = self
                    .action_of(t)
                    .and_then(|i| match self.units[t].orders[i].body {
                        crate::orders::Body::Gather(g) => Some(g.building),
                        _ => None,
                    });
                if let Some(g) = gather
                    && let Some(bd) = self.buildings.get(g)
                    && bd.active
                    && bd.owner == vic
                    && let Some(c) = bd.city
                {
                    self.light_city_stamps(att, vic, c, target, frame);
                }
            }
            _ => {}
        }
        self.territory_stamp(att, vic, target, heavy, frame);
        alarm
    }

    /// §4.2 arm 3, the light arm on city `c`: the leader's two stamps on
    /// the city's own raid window, then the city's `raid_stamp` always.
    fn light_city_stamps(&mut self, att: Player, vic: Player, c: usize, target: Obj, frame: i64) {
        if frame - self.cities.cities[c].raid_stamp > 300 {
            self.stamp_raid_and_attack(vic, att, frame);
            // `0064b200`: the raided city's alert.
            self.attack_alert(target, 1 << vic);
        }
        self.cities.cities[c].raid_stamp = frame;
    }

    /// **§4.2 step 4, the territory step**, after the city arms on every
    /// blow: on the victim's own land (the signed `who` of the target's
    /// cell, `World::owner_at`), a building with `heavy` 0 (an inactive one
    /// included), a worker, a caravan (`UnitData::is_caravan`, slot `+0xd0`)
    /// or a merchant takes the raid branch; anything else the attack
    /// branch. An arm that just wrote the stamp leaves `frame − frame = 0`.
    fn territory_stamp(&mut self, att: Player, vic: Player, target: Obj, heavy: bool, frame: i64) {
        let land = self.world.owner_at(self.pos_of(target)).player();
        let raid = land == Some(vic)
            && match target {
                Obj::Building(_) => !heavy,
                Obj::Unit(t) => {
                    self.is_worker(t)
                        || self.units[t].ty.is_some_and(|r| {
                            self.tables.unit_types[r]
                                .cols
                                .flag2(crate::ai::ai_load::uflags2::FLAG2_CARAVAN)
                        })
                        || self.is_merchant(t)
                }
            };
        // `0064b5xx` and `0064b764`: the territory step's alert, told the
        // victim when the striker is not its ally. The attack branch's
        // scout arm (`ping_times` -1, `S_SCOUT_ATTACKED`) is not carried:
        // every one is laid at -7 (parked 4605b).
        if self.step_territory_stamp(vic, att, raid, frame) && !self.is_ally(att, vic) {
            self.attack_alert(target, 1 << vic);
        }
    }

    /// The ally step ([`Sim::step_ally_stamp`]) and its alert
    /// (`0064ac4c`, `0064af4c`): the victim's allies are told.
    fn ally_step(&mut self, vic: Player, att: Player, target: Obj, frame: i64) {
        if self.step_ally_stamp(vic, att, frame) {
            let told = self.allies_mask(vic);
            self.attack_alert(target, told);
        }
    }

    /// **The attack alert** (`ping` -10, `WHITE`, `ping_times` -7) at the
    /// struck object's point (item 4605).
    fn attack_alert(&mut self, target: Obj, told: u16) {
        let at = self.pos_of(target);
        self.alert(-10, at, told, crate::observe::alerts::Tint::White, -7);
    }

    /// **A hit on a building spills onto the hands at work on it**
    /// (`Object::do_damage@0064a480`'s tail, `64c10c`..`64c4e3`, item
    /// 1182, `docs/GOLDEN.md` §50). Reached for a building target only
    /// (`64bec5`, `is_build`) surviving `take_damage` (run1844, 12583). For each cell of `circle_x/y[..circle_radius[1]]` round the
    /// building's cell, its object chain, in chain order:
    ///
    /// ```text
    /// an enemy of the attacker's (Search::valid_search mode 3), active and
    ///   on the map, whose FRONT order is BUILD_AT or REPAIR (valid_filter
    ///   9, UnitData::order_type) and whose action's target is this
    ///   building (valid_filter 10);
    /// not a Korean's under KOREAN_BUILD_UNDER_FIRE (has_tribe_bonus 0x10);
    /// vector_dist(it, building) <= max(x_size, y_size) * 192;
    /// the attacker: air, none; sea and is_siege, none (`64c3b3`,
    ///   ObjectData::is_siege@0046ef90);
    ///   a land siege type: count / 4, no reach test;
    ///   else vector_dist(it, building) <= max(max_range * 192, 0x180):
    ///   count / 8;
    /// do_damage(attacker, it, angle, ·, ammo, count', splash 0, quiet 1)
    /// ```
    ///
    /// Both divisions are the sign-fixed shifts of the listing (`cdq; and
    /// edx, 3|7; add; sar`), toward zero. SEAM: `num_guys` (§7.1), which
    /// this crate's `do_damage` does not carry, is passed through there.
    pub(super) fn spill_onto_builders(
        &mut self,
        attacker: Obj,
        b: usize,
        angle: Angle,
        source: HitSource<'_>,
        count: i32,
        frame: i64,
    ) {
        let ap = self.profile(attacker);
        let bp = self.profile(Obj::Building(b));
        let at = self.owner_of(attacker);
        let centre = self.buildings[b].pos;
        let home = centre.cell();
        let circ = crate::ai::ai_place::circle();
        for k in 0..circ.radius[1] {
            let cell = crate::Cell::new(home.x + circ.x[k], home.y + circ.y[k]);
            if cell.x < 0
                || cell.y < 0
                || cell.x >= self.world.width()
                || cell.y >= self.world.height()
            {
                continue;
            }
            for u in self.cell_chain(cell) {
                let unit = &self.units[u];
                if !self.is_enemy(unit.owner, at) || !unit.alive() || !unit.on_map {
                    continue;
                }
                let front = unit.orders.front().map(|o| o.body);
                if !matches!(front, Some(crate::orders::Body::Build(x) | crate::orders::Body::Repair(x)) if x == b)
                {
                    continue;
                }
                if self.cities.nation[unit.owner as usize].koreans
                    && self.tables.tuning.korean_build_under_fire != 0
                {
                    continue;
                }
                let d = vector_dist(unit.pos.x - centre.x, unit.pos.y - centre.y);
                if d > bp.x_size.max(bp.y_size) * 192 {
                    continue;
                }
                let share = match ap.domain {
                    Domain::Air => continue,
                    Domain::Sea if ap.siege => continue,
                    Domain::Land if ap.siege => (count + ((count >> 31) & 3)) >> 2,
                    _ => {
                        let reach = (self.max_range_of(attacker) * 192).max(0x180);
                        if d > reach {
                            continue;
                        }
                        (count + ((count >> 31) & 7)) >> 3
                    }
                };
                self.do_damage_round(
                    attacker,
                    Obj::Unit(u),
                    angle,
                    source,
                    share,
                    false,
                    true,
                    frame,
                );
            }
        }
    }

    /// `Object::take_damage` (§7.2) on a unit figure or a building.
    #[cfg(test)]
    pub(super) fn take_damage(
        &mut self,
        target: Obj,
        hit: Sixteenths,
        by: Obj,
        frame: i64,
    ) -> Taken {
        // Every caller outside `do_damage` is a test or the attrition
        // path, and `Object::die`'s `dtype` there is 0 — the argument
        // `Sim::attrition_tick` and the scripting paths pass, and the one
        // value `Unit::close`'s arm refuses (§42.1).
        self.take_damage_typed(target, hit, by, frame, 0, false, None)
    }

    /// [`Self::take_damage`] with `Object::take_damage`'s own `dtype`
    /// argument, which it forwards to `T.die(dtype, gpiece, angle)` and
    /// which is the whole of the death draw's gate (§42.1).
    #[allow(clippy::too_many_arguments)]
    pub(super) fn take_damage_typed(
        &mut self,
        target: Obj,
        hit: Sixteenths,
        _by: Obj,
        _frame: i64,
        dtype: i32,
        splash: bool,
        source: Option<(HitSource<'_>, Angle)>,
    ) -> Taken {
        // `Object::take_damage@00652020:56`–`:58`, its head: a closed slot
        // (`flags & 1` clear) takes nothing and returns 0, before the log
        // line and every stamp below (item 5087, A19: `do_damage` itself
        // asks nothing of its target).
        if !self.slot_live(target) {
            return Taken::Alive { lost: 0 };
        }
        // `Object::take_damage@00652020:67-71`, first after the sixteenth
        // floor: a hit by anything but attrition (`param_5 == 0`), at
        // difficulty below 2, stamps the **struck object's owner's**
        // `frame_attacked` — human or computer, the leader of whatever was
        // hit. `Army::find_target`'s difficulty gate reads it for 7,200
        // frames (`docs/ARMY.md` §12, `docs/AI.md` §71).
        if self.ai_difficulty() < 2 {
            let owner = self.owner_of(target) as usize;
            if let Some(l) = self.ai.ai.get_mut(owner) {
                l.frame_attacked = _frame;
            }
        }
        // `Object::take_damage@00652020:306-311`, ahead of the accumulate:
        // a unit hit by anything but attrition (`param_5 == 0`) marks its
        // whole squad in danger. Attrition never comes through here.
        if let Obj::Unit(i) = target {
            self.set_in_danger(i);
            // `:330`–`:343`, after the share's division and before the
            // kill test: the Aztec slayer's mark on the victim's captain.
            if let Obj::Unit(k) = _by {
                self.mark_slain_by_aztec(i, k);
            }
        }
        match target {
            Obj::Unit(i) => {
                // **The threshold is the figure's share of the squad, not
                // the squad's own number** (§7.2 step 8, §7.3, §41.4).
                // `myhits` is written onto every figure of a squad and
                // `take_damage` divides it on the way in, so a hoplite of
                // `UBER_SIZE` 3 and `HITS` 120 falls at 40; this crate
                // passed the whole 120 and its figures absorbed a squad's
                // worth apiece. run112's `1/8` reached `damage` 51 on
                // block 685 still standing where the original's died on
                // 683 at its fortieth point, and `extra 1/8` was that.
                //
                // `health` stays the **complement** of the dump's
                // `damage` against the squad-sized `myhits`, which is what
                // item 484's row pinned on 245,679 field-frames; the
                // accumulated whole points therefore go into `take` as
                // `max_health - health` and the share beside them.
                let u = &self.units[i];
                let uber = self.profile(target).uber_size;
                let alone = self.takes_remainder_share(i);
                let share = combat::share(u.max_health, uber, alone);
                let u = &self.units[i];
                let (taken, _, frac) =
                    combat::take(u.max_health - u.health, u.damage_frac, share, hit);
                let lost = match taken {
                    Taken::Alive { lost } | Taken::Died { lost, .. } => lost,
                };
                let dies = matches!(taken, Taken::Died { .. });
                let u = &mut self.units[i];
                u.damage_frac = frac;
                let after = u.health - lost;
                if !dies {
                    u.health = after;
                }
                // `take_damage@00652020:619`: the whole points past the
                // figure's share, read before `die` — what a decoy's death
                // hands on to its captain below.
                let overflow = u.max_health - after - share;
                let decoy = u.decoy;
                // `take_damage@00652020:176`-`:214`: a Citizen struck rings
                // its city's bell before the kill arm (item 3984). **A
                // killing blow's victim is open through the bell** (item
                // 5213, `docs/RECGAME.md` §93): the bell's walk asks each
                // object on a cell for vslot `+0x8`, `SubObjectData::
                // is_active@0046cda0`, `flags & 1`, which only the kill
                // arm's `close` clears, so the struck Citizen takes its
                // own room. This crate reads that bit as `health > 0`, so
                // the health is written after the bell.
                self.peasant_alarm(i);
                self.units[i].health = after;
                if matches!(taken, Taken::Alive { .. }) {
                    self.struck_alive(i);
                }
                if matches!(taken, Taken::Died { .. }) {
                    let u = &mut self.units[i];
                    u.health = u.health.min(0);
                    self.caravan_killed(i, matches!(_by, Obj::Building(_)));
                    // **The kill and loss counters** (`docs/LEADERS.md`
                    // §2.2): on a countable death — the captain, alone,
                    // no decoy — `units_lost` for the victim, and
                    // `units_killed` for the attacker's player, which
                    // every call here carries (`param_7 >= 0`), with no
                    // ally or self test.
                    if self.countable_death(i) {
                        let (victim, by) = (self.units[i].owner, self.owner_of(_by));
                        self.note_unit_death(victim, Some(by));
                        // **`score_combat`** (`take_damage@00652020:531`–
                        // `:543`, `docs/LEADERS.md` §18.2): the killer's
                        // player takes a fifth of the victim's kill value,
                        // priced before `die` takes it off its owner's
                        // count; an ally's (itself included) comes off,
                        // floored at 0. No killer-kind or splash test.
                        // A transport (`unit_flags & 0x10`) is priced as
                        // the head of its `inside_down` (`:520`-`:528`),
                        // and an empty one scores nothing.
                        if let Some((r, o)) = self.score_victim(i) {
                            self.note_score_kill(
                                by,
                                crate::leaders::score::Victim::Unit(r),
                                o,
                                true,
                            );
                        }
                        // **W3** (`take_damage@00652020`, `653026`,
                        // `653033`): the same death steps the victim's
                        // `deaths_current_frame` and the attacker's
                        // `kills_current_frame` by one (`docs/LEADERS.md`
                        // §3.2). The decoy tail passes the victim's own
                        // `who`, so its owner takes both.
                        self.note_rate_kill(by, victim, 1);
                    }
                    // `take_damage@00652020:607`, before `die` (vslot
                    // `+0x158`): the kill's plunder (`docs/AI.md` §259).
                    // **Only a live killer plunders** (item 4671,
                    // `docs/AI.md` §259.1): the arm's first test is the
                    // killer's vslot `+0x8` (`Unit::vftable` `0xb417d8` →
                    // `0x46cda0`, `movzbl 0x8(%ecx)`, `and $1`), its own
                    // `ObjectData +0x8 & 1`, ahead of `param_9` and the
                    // ally test. A Fire Raft that rammed (`Sim::ram`) is
                    // closed before its round lands, and plunders nothing.
                    if !splash
                        && let Obj::Unit(k) = _by
                        && self.slot_live(_by)
                    {
                        self.unit_plunder(i, k);
                    }
                    self.inca_refund(i, _by);
                    // `Object::die` is `close()` — the draw arm below —
                    // and **then** the slot hold, which is not gated on
                    // the draw arm's `dtype` at all (§42.3).
                    let pose = source.map(|(hit, angle)| CasualtyPose::Hit(hit, angle));
                    self.close_count(i);
                    self.relink_squad(i);
                    let keep = self.keeps_disc(i, dtype);
                    self.close_unit(i, dtype, _frame, pose);
                    // **`close_orders` is `Unit::close`'s last call before `Object::close`**
                    // (`0060ee50:601`–`602`, item 4836, `docs/COLLISION.md` §27), and
                    // `kill_contents` is inside `Object::close` (`006471bc`): the host's
                    // orders are killed first, and the last kill's `update_action` puts its
                    // `orders_x/y` on its own point before its riders come out.
                    self.close_dead_orders(i);
                    self.kill_contents(i);
                    self.kremlin_spy_closed(i);
                    self.hold_dead_slot(i);
                    self.close_supply_in(i, keep);
                    self.forget(Obj::Unit(i));
                    self.clear_decoy_at_close(i);
                    // **A decoy's overflow strikes its captain**
                    // (`take_damage@00652020:619`–`631`, item 3393): after
                    // `die`, a figure that was a decoy (`unit_masks & 1`,
                    // read before `close` cleared it) with whole points
                    // past its share hands them to `get_captain` — the
                    // chain as `close` re-linked it — unless that is
                    // itself: `take_damage(overflow, 0, dtype, …, captain,
                    // who, 0)`, the captain its own attacker. A decoy's
                    // blow is `get_damage`'s step 17, so the squad goes
                    // down figure by figure on the one round. run1015b's
                    // packet: the tail `1/92` takes 13370, `1/90` the
                    // 13345 past its 39, `1/91` the 13327 past 1/90's.
                    if decoy && overflow > 0 {
                        let (c, who) = (self.units[i].combat.captain, self.units[i].owner);
                        let captain = (c != i32::from(self.units[i].index))
                            .then(|| {
                                self.units.iter().position(|u| {
                                    u.owner == who && i32::from(u.index) == c && u.alive()
                                })
                            })
                            .flatten();
                        if let Some(k) = captain {
                            let hit = combat::Sixteenths {
                                whole: overflow,
                                frac: 0,
                            };
                            self.take_damage_typed(
                                Obj::Unit(k),
                                hit,
                                Obj::Unit(k),
                                _frame,
                                dtype,
                                false,
                                source,
                            );
                        }
                    }
                }
                taken
            }
            Obj::Building(b) => self.damage_building(b, hit, Some(_by), _frame, false),
        }
    }

    /// **A struck unit that survives raises `0x10` on its captain**
    /// (`Object::take_damage@00652020:345`–`350`, item 3983, `docs/AI.md`
    /// §415): after the hit is accumulated, a unit whose whole points taken
    /// (`+0x24`) are still under its figure's share sets
    /// `SubObjectData::flags |= 0x10` on `get_captain` (vslot `+0xe4`) —
    /// the bit `Unit::think`'s idle gate reads, carried as `cant_reach`.
    /// Attrition comes through here too (`suffer_attrition`'s slot `0x16c`
    /// is this function), so [`crate::territory::suffer_view::SimSuffer`] calls it as
    /// well. A building's own arm (the same write on its captain, itself)
    /// is not carried: no building flag is compared.
    pub(crate) fn struck_alive(&mut self, i: usize) {
        let c = self.captain_of(i);
        self.units[c].cant_reach = true;
    }

    /// **The Despot's unit plunder** (`docs/AI.md` §259): `Object::take_damage
    /// @00652020`'s kill arm (`:520`–`:609`) and the EE arm of
    /// `Unit::plunder@00605b00` it calls, for a victim `v` killed by the unit
    /// `k`.
    ///
    /// The caller's gate: `v` is its squad's captain, the last figure of it
    /// (`curr_uber_size == 1`) and no decoy; the killer is a unit, the hit no
    /// splash (`param_9`), and the two leaders not allied. A victim that
    /// `is` a General, a caravan or a supply wagon plunders by its own
    /// constants; any other plunders only when `HeroesData::find_hero
    /// @0073a1b0` finds one of the killer's heroes of type THEDESPOT
    /// (`0x160`), else SPITAMENES (`0x16d`), active, on the map and within
    /// `get_radius × 0xc0` of the victim, and `THEDESPOT_UNIT_PLUNDER` is
    /// non-zero — and then `plunder(v, k, who, 0, 1)`.
    ///
    /// In `plunder` (`get_patch_version >= 9`, `00605f78`..): one
    /// `Random::get(0, 0xffff)` per good of the killer's leader available
    /// (`type_avail(g, 1)`), knowledge skipped, food to oil in order; the good
    /// whose `bucket + roll % 25` is least, first on a tie, takes
    /// `THEDESPOT_UNIT_PLUNDER`. `leaders +0x914` (the scenario's plunder
    /// scale, `-1.0` from `Leader::init` and written only by
    /// `ScenarioFuncSet::set_plunder_scale`) is negative and scales nothing.
    /// run943's Citizen `0/3`, killed on 10852 by `1/58` beside The Despot
    /// `1/46`: four draws (oil not yet available) and who=1's metal 44 → 59.
    ///
    /// **The Aztec slay arm** comes first (`:553`–`:555`, item 3657): a
    /// killer whose leader has tribe bonus 0 (the Aztecs) and whose type's
    /// trainer (`+0x40`) is **by equality** the Barracks (`0x1ab`), the
    /// Stable (`0x1ac`) or the Dock (`0x1b0`) calls `plunder(v, k, who, 1,
    /// 0)` whatever the victim, Despot or none. The pay is `(ages + 1) ×
    /// AZTEC_SLAY_BONUS` up to `AZTEC_SLAY_CAP`, in the good the same four
    /// draws pick; run1308b's Heavy Horse Archer `1/29` (a Stable type) kills
    /// the Citizen `0/13` on 2556 at Medieval (`ages` 2) and who=1's timber
    /// goes 12714 → 12759.
    ///
    /// The body is [`crate::combat::plunder::plunder_steps`] over [`crate::combat::plunder::SimPlunder`]
    /// (the original's whole function, swept against it in item 3356).
    ///
    /// A General, caravan or supply-wagon victim (`uflags2::FLAG2_GENERAL`,
    /// `CARAVAN`, `SUPPLY_OR_HERO`) plunders by its own constant, `p3` and
    /// `p4` both 0 (item 3788). The Inca refund is [`Sim::inca_refund`].
    ///
    /// **A transport answers for its cargo** (item 4631, `docs/RECGAME.md`
    /// §14.4): `take_damage@00652020` at `6530a5`..`6530ba` redirects a
    /// victim whose type carries `+0x2b4 & 0x10` (`uflags::FLAG_TRANSPORT`)
    /// to the head of its `inside_down` before the ally test and the
    /// General, CARA and SUPPLYWAGON `is` tests, and an empty one
    /// (`inside_down < 0`, `js 0x6533b2`) skips the plunder and the Inca
    /// refund whole. `Unit::plunder@00605b00` makes the same redirect for
    /// its hero, supply and caravan tests; the Despot search keeps the
    /// transport's own position. See [`Sim::plunder_victim`].
    /// The slayer test `take_damage@00652020` makes twice, at `0x652947`
    /// (the mark) and `:553` (the slay arm): the unit `k`'s leader has tribe
    /// bonus 0 (the Aztecs) and its type's trainer (`+0x40`) is **by
    /// equality** the Barracks (`0x1ab`), the Stable (`0x1ac`) or the Dock
    /// (`0x1b0`).
    pub(crate) fn aztec_slayer(&self, k: usize) -> bool {
        let who = self.units[k].owner;
        self.cities.nation[who as usize].aztecs
            && self.units[k]
                .ty
                .and_then(|t| self.trainer_ident(t))
                .is_some_and(|i| {
                    use crate::cities::build::Ident;
                    matches!(i, Ident::Barracks | Ident::Stable | Ident::Dock)
                })
    }

    /// **`take_damage@00652020`'s slay mark** (`0x652947`..`0x6529da`, item
    /// 4637, `docs/RECGAME.md` §14.6): on every hit to the unit `i` by a
    /// unit `k` that [`Self::aztec_slayer`] passes, the victim's captain
    /// takes `unit_masks |= 0x4000` ([`crate::Unit::slay_marked`]), ahead of
    /// the kill test and whatever the hit does. No ally test: the mark is
    /// the attacker's alone.
    pub(crate) fn mark_slain_by_aztec(&mut self, i: usize, k: usize) {
        if !self.aztec_slayer(k) {
            return;
        }
        let c = self.captain_of(i);
        self.units[c].slay_marked = true;
    }

    pub(crate) fn unit_plunder(&mut self, v: usize, k: usize) {
        use crate::ai::ai_load::uflags2;
        const DESPOT: i32 = 0x160;
        const SPITAMENES: i32 = 0x16d;
        let amount = self.tables.tuning.thedespot_unit_plunder;
        let victim = &self.units[v];
        if !self.is_captain(v) || victim.decoy || self.curr_uber_size(v) != 1 {
            return;
        }
        let at = victim.pos;
        let Some(r) = self.plunder_victim(v) else {
            return;
        };
        let vw = self.units[r].owner;
        let who = self.units[k].owner;
        if who == vw || self.is_ally(vw, who) {
            return;
        }
        if self.aztec_slayer(k) {
            crate::combat::plunder::plunder_steps(
                &mut crate::combat::plunder::SimPlunder { sim: self, v, r },
                k as i32,
                i32::from(who),
                1,
                0,
            );
            return;
        }
        let kind = self.units[r]
            .ty
            .map_or(0, |t| self.tables.unit_types[t].cols.unit_flags2);
        // `take_damage@00652020`'s `is(GENERAL)`/`is(CARA)`/`is(SUPPLYWAGON)`
        // arm (`LAB_0065332c`): `plunder(v, k, who, 0, 0)` — no Despot search,
        // the base constant in wealth (item 3788; run1461b's who=2 takes
        // `GENERAL_PLUNDER` 100 for who=1's Despot `1/28` on 1463).
        if kind & (uflags2::FLAG2_GENERAL | uflags2::FLAG2_CARAVAN | uflags2::SUPPLY_OR_HERO) != 0 {
            crate::combat::plunder::plunder_steps(
                &mut crate::combat::plunder::SimPlunder { sim: self, v, r },
                k as i32,
                i32::from(who),
                0,
                0,
            );
            return;
        }
        if amount == 0
            || !(self.hero_near(who, DESPOT, at, 0) || self.hero_near(who, SPITAMENES, at, 0))
        {
            return;
        }
        // `Unit::plunder(victim, k, who, 0, 1)`: the Extended Edition's arm,
        // over the crate's own buckets and draws.
        crate::combat::plunder::plunder_steps(
            &mut crate::combat::plunder::SimPlunder { sim: self, v, r },
            k as i32,
            i32::from(who),
            0,
            1,
        );
    }

    /// **The Inca refund** (item 3788, `docs/GOLDEN.md` §149.12):
    /// `Object::take_damage@00652020`'s `LAB_00653354` arm, reached by the
    /// kill arm's own gate — the victim `v` its squad's captain, the last
    /// figure (`curr_uber_size == 1`), no decoy, a killer — and run after
    /// the plunder block whether that block ran or not, so a building's
    /// kill and a splash kill refund too. When the victim's leader is not
    /// allied with the killer's (`is_ally` answers itself, so an own kill
    /// pays nothing), `INCA_REFUND` is non-zero and the victim's leader
    /// holds tribe bonus 2, it calls `Unit::plunder(v, v.index, v.who, 0,
    /// 0)`: `INCA_REFUND`% of the unit's price in each available good,
    /// added to the bucket uncapped. run1461b's who=2 (the Inca) takes
    /// `+16` food and `+11` timber on logger frame 860 and `+25` timber
    /// and `+25` metal on 864, the Bombard `2/23`'s death.
    pub(crate) fn inca_refund(&mut self, v: usize, by: Obj) {
        let victim = &self.units[v];
        if !self.is_captain(v) || victim.decoy || self.curr_uber_size(v) != 1 {
            return;
        }
        // The redirect `unit_plunder` makes (item 4631): an empty
        // transport refunds nothing, and a laden one is its cargo's.
        let Some(r) = self.plunder_victim(v) else {
            return;
        };
        let vw = self.units[r].owner;
        if self.tables.tuning.inca_refund == 0
            || self.is_ally(vw, self.owner_of(by))
            || !self.cities.nation[vw as usize].inca
        {
            return;
        }
        crate::combat::plunder::plunder_steps(
            &mut crate::combat::plunder::SimPlunder { sim: self, v, r },
            v as i32,
            i32::from(vw),
            0,
            0,
        );
    }

    /// The leader's per-type count at `+0x56fe + ti × 2` — the muster's
    /// count of type `ti` — non-zero: `has_general`'s early `return -1`.
    pub(crate) fn hero_counted(&self, who: Player, ti: i32) -> bool {
        self.unit_rec_of_index(ti)
            .and_then(|r| {
                self.roster
                    .muster
                    .get(who as usize)
                    .and_then(|m| m.by_type.get(r))
            })
            .is_some_and(|&n| n != 0)
    }

    /// **`HeroesData::find_hero@0073a1b0`** behind a leader's per-type count
    /// (`+0x56fe + ti × 2`, the muster here): one of `who`'s heroes of type
    /// `ti`, active and on the map, with `vector_dist(hero, at) − slack ≤
    /// get_radius × 0xc0`. `slack` is the caller's sixth argument: 0 for a
    /// unit's plunder, a building's footprint for its own
    /// ([`Sim::plunder_kill`], `docs/AI.md` §261).
    pub(crate) fn hero_near(&self, who: Player, ti: i32, at: Pos, slack: i32) -> bool {
        self.hero_counted(who, ti)
            && self.any_hero_unit_of(who, |h| {
                let x = &self.units[h];
                x.owner == who
                    && x.type_index == ti
                    && x.alive()
                    && x.on_map
                    && self.is_hero_unit(h)
                    && crate::world::vector_dist((x.pos.x - at.x).abs(), (x.pos.y - at.y).abs())
                        - slack
                        <= self.hero_radius(h) * 0xc0
            })
    }

    /// `SpellType::cast_sabotage@006720e0`'s unit arm for the Sniper
    /// (`0x281`, item 2971, `docs/GOLDEN.md` §115): the target figure
    /// `die`s with `dtype` 2, or 3 on a vehicle
    /// ([`Sim::sabotage_unit_dtype`], item 4843) — `Unit::die@0060eda0`
    /// through vslot `+0x158`, the combat death's tail without a wound.
    ///
    /// **`units_killed[caster] += 1`** when the target is a countable unit
    /// (the captain, alone, no decoy), read before the death; the victim's
    /// `units_lost` does not step (`docs/LEADERS.md` §2.2).
    ///
    /// **And W4** (`cast_sabotage@006720e0`, `67220a..672228`): on the same
    /// predicate, `deaths_current_frame` of the **target's** owner and
    /// `kills_current_frame` of the caster's step by one (`docs/LEADERS.md`
    /// §3.2).
    ///
    /// **And `score_combat[caster] += kill(t, o) / 5`** on the same
    /// predicate, with no ally test (`docs/LEADERS.md` §18.2).
    ///
    /// SEAM: the message and sound.
    pub(crate) fn cast_sniper_unit(&mut self, v: usize, dtype: i32, caster: Player) {
        if self.countable_death(v) {
            self.note_unit_kill(caster);
            self.note_rate_kill(caster, self.units[v].owner, 1);
            if let Some(r) = self.units[v].ty {
                let o = self.units[v].owner;
                self.note_score_kill(caster, crate::leaders::score::Victim::Unit(r), o, false);
            }
        }
        self.die_with(v, dtype);
    }

    /// The `die o,who` cheat on a unit (`run_cmd`'s `die` arm,
    /// `007dde60`–`007ddf1d`): vslot `+0x158` with `(0, −1, 0)`,
    /// [`Sim::die_with`] at `dtype` 0 — no death draw (item 3989,
    /// `docs/GOLDEN.md` §182).
    pub fn cheat_die_unit(&mut self, v: usize) {
        self.die_with(v, 0);
    }

    /// `Object::die(o, dtype, −1, 0)` on a unit, through `Unit::die`
    /// (vslot `+0x158`): the combat death's tail without a wound — the
    /// Sniper's kill ([`Sim::cast_sniper_unit`]) and a disband
    /// ([`Sim::disband_unit`], item 3914).
    pub(crate) fn die_with(&mut self, v: usize, dtype: i32) {
        let frame = self.frame;
        self.units[v].health = 0;
        self.close_count(v);
        self.relink_squad(v);
        let keep = self.keeps_disc(v, dtype);
        self.close_unit(v, dtype, frame, Some(CasualtyPose::Unarmed));
        self.close_dead_orders(v);
        self.kill_contents(v);
        self.kremlin_spy_closed(v);
        self.hold_dead_slot(v);
        self.close_supply_in(v, keep);
        self.forget(Obj::Unit(v));
        self.clear_decoy_at_close(v);
    }

    /// `Unit::close(dtype, −1, 0)` through vslot `+0x150`, with no wound
    /// and no killer: [`Sim::die_quietly`]'s `dtype` 0, and the
    /// Flamethrower's burned citizens' 4 ([`Sim::flame_garrison`],
    /// `docs/COMBAT.md` §7.4), whose close takes the three death draws and
    /// leaves a record. The disc is the death-animation arm's
    /// ([`Sim::keeps_disc`]), as on every other close.
    pub(crate) fn close_through_slot(&mut self, v: usize, dtype: i32) {
        let frame = self.frame;
        self.units[v].health = 0;
        self.close_count(v);
        self.relink_squad(v);
        let keep = self.keeps_disc(v, dtype);
        self.close_unit(v, dtype, frame, Some(CasualtyPose::Unarmed));
        self.close_dead_orders(v);
        self.kill_contents(v);
        self.kremlin_spy_closed(v);
        self.hold_dead_slot(v);
        self.close_supply_in(v, keep);
        self.forget(Obj::Unit(v));
        self.clear_decoy_at_close(v);
    }

    /// A unit's death by attrition: `Unit::suffer_attrition@005e1a10` calls
    /// the unit's `take_damage` (vslot `+0x16c`) with `dtype` **1**, not 0 —
    /// `(whole, sixteenths, 1, -1, 1, 0x55555555, ...)` — so `Object::die`
    /// runs the whole combat tail: the death animation's draw
    /// (`Unit::close+0xcb6`), the sound, and a Tank's disc left standing
    /// (`docs/GOLDEN.md` §135, run936: the original draws on 1890).
    ///
    /// The death branch's `units_lost` (`docs/LEADERS.md` §2.2) is read
    /// here, before the relink: attrition strikes through vslot `+0x16c`,
    /// so a countable death counts with no killer.
    pub(crate) fn die_by_attrition(&mut self, i: usize, frame: i64) {
        const ATTRITION_DTYPE: i32 = 1;
        self.caravan_killed(i, false);
        if self.countable_death(i) {
            self.note_unit_death(self.units[i].owner, None);
        }
        self.close_count(i);
        self.relink_squad(i);
        let keep = self.keeps_disc(i, ATTRITION_DTYPE);
        self.close_unit(i, ATTRITION_DTYPE, frame, Some(CasualtyPose::Unarmed));
        self.close_dead_orders(i);
        self.kill_contents(i);
        self.kremlin_spy_closed(i);
        self.hold_dead_slot(i);
        self.close_supply_in(i, keep);
        self.forget(Obj::Unit(i));
        self.clear_decoy_at_close(i);
    }

    /// `Object::close@00647160`'s `blocks_while_dead` arm: any death with a
    /// non-zero `param_1` (`dtype`) of a type carrying `x` leaves its
    /// occupancy disc standing until the death object's cull — a combat
    /// death or a Sabotage's boom alike (item 3228, `docs/GOLDEN.md` §130);
    /// attrition (`dtype` 1, `Unit::suffer_attrition`) keeps it like any other (item 3252, `docs/GOLDEN.md` §135).
    ///
    /// **`param_1` is the draw arm's, not the caller's** (item 4685,
    /// `docs/COLLISION.md` §3.2): `Unit::close@0060ee50` zeroes it
    /// (`:592`) whenever its death-animation arm does not run — a decoy
    /// (`unit_masks & 1`), a unit off the map, the unpacked merchant's
    /// arm — and passes what is left to `Object::close` (`:602`). So the
    /// gate is [`Sim::close_draws`], read where `close_unit` reads it:
    /// each caller takes this before [`Sim::close_unit`]. A decoy's wreck
    /// leaves the chain and its disc at its death, and holds no death
    /// record for a cull to clear it by.
    pub(super) fn keeps_disc(&self, i: usize, dtype: i32) -> bool {
        self.close_draws(i, dtype)
            && self.units[i].ty.is_some_and(|t| {
                self.tables.unit_types[t].cols.unit_flags
                    & crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD
                    != 0
            })
    }

    /// `SpellType::cast_sabotage@006720e0`'s building arm (item 2994,
    /// `docs/GOLDEN.md` §116): half the building's `hits_left`, floored at
    /// `COMMANDO_MIN_DAMAGE`, taken as `take_damage(dmg, 0, dtype 3, -1,
    /// attrition 1, ..)` — no attacker, so no latch and no first-wound
    /// draws. (The `this->field_4 == 0x4d / 0x4b` tests name a Type index
    /// no craft carries, so the Commando's floor stands.)
    ///
    /// A non-zero take credits `buildings_razed[caster]`
    /// (`docs/LEADERS.md` §2.2); the owner's `buildings_lost` steps in
    /// [`Self::damage_building`].
    ///
    /// The arm writes no combat rate: its only leader stores are `+0x818`
    /// and `+0x44`, and its take passes no attacker (`docs/LEADERS.md`
    /// §3.2, W4).
    ///
    /// A non-zero take also adds `kill(t, o) / 5` to the caster's
    /// `score_combat`, no ally test (`docs/LEADERS.md` §18.2).
    ///
    /// SEAM: the message and the sound; the dead-target refund arm.
    pub(crate) fn cast_sabotage_building(&mut self, b: usize, caster: Player) {
        let frame = self.frame;
        let dmg = (self.buildings[b].health / 2).max(self.tables.tuning.commando_min_damage);
        let taken = self.damage_building(
            b,
            Sixteenths {
                whole: dmg,
                frac: 0,
            },
            None,
            frame,
            true,
        );
        if matches!(taken, Taken::Died { .. }) {
            self.note_raze(caster);
            if let Some(r) = self.buildings[b].ty {
                let o = self.buildings[b].owner;
                self.note_score_kill(caster, crate::leaders::score::Victim::Building(r), o, false);
            }
        }
    }

    /// **A city building struck rings its city's bell** (item 4359) —
    /// `Object::take_damage@00652020:255`–`:282`, the `orw $0xe` arm's
    /// tail, the building twin of [`Sim::peasant_alarm`]:
    ///
    /// ```text
    /// leader_flags & 4 clear (a computer), leader_flags2 & 8 clear,
    /// get_diff > 1, (the type's vslot +0x90 || this's flags & 0x20),
    /// and c's flags & 0x40 (the bell) clear:
    ///   a group of c's building alone, pushed on who's groups, and
    ///   Group::action_alarm on it
    /// ```
    ///
    /// The 2017 sample's frame 2887: the person's three units (`3/14`,
    /// `3/17`, `3/20`, sent at 2747) strike computer 4's capital `4/2000`,
    /// its first wound, and the original enters `Group::action_alarm`,
    /// `Unit::do_garrison` and `find_garrison_build` for the first time
    /// that game (run1651's coverage); on 2888 a Citizen's walk to its
    /// garrison spends `Unit::do_move+0xe84`.
    ///
    /// **The type's vslot `+0x90` is `Type::is_gather_type`** (item 4726,
    /// `docs/RECGAME.md` §12.3; the PDB's `TypeOut` field list names
    /// offset 144, and `BuildTypeData::is_gather_type@00472bb0` is
    /// `build_flags & 0x40`, [`Sim::is_gather_type`]), asked of the struck
    /// building before the city flag: a gather building of the city rings
    /// the city's bell too, and the group is the city's building, not the
    /// one struck. run1784's 3753: who=2's `2/273` strikes who=1's
    /// gather building `1/2044` in the city of `1/2043`, bell clear; theirs
    /// seats `[1/2043]` in who=1's slot 3 (`last_group` `0x43`, `stamp`
    /// 3753, `buildings` 1) and the press's `0x2000000`, and finds no
    /// Citizen to garrison, so the bell stays clear. The group is pushed on
    /// the player's pool (`Groups::push_group(who, g, 1)`, `:279`) before
    /// the bell, as [`Sim::peasant_alarm`]'s (item 4440): the sample's 2887
    /// seats `[4/2000]` in slot 256, player 4's slot 0, a building group,
    /// with `last_group` slot 1.
    pub(crate) fn city_struck_alarm(&mut self, b: usize, c: usize) {
        let who = self.buildings[b].owner;
        if self.cities.nation[who as usize].human
            || self.ai_difficulty() < 2
            || !(self.is_gather_type(b) || self.building_is_city(b))
            || self.cities.cities[c].alarm
        {
            return;
        }
        let cb = self.cities.cities[c].building;
        self.push_building_group(who, cb);
        self.action_alarm(who, &[cb]);
    }

    /// The **first wound**'s draws (§7.2 step 3), spent before the
    /// accumulate and only on the combat path.
    ///
    /// `Object::take_damage@00652020` reaches `+0xe1` when `damage == 0`
    /// and the object's vtable slot `+0x1c` answers 1 — a `Build` or a
    /// `Wall`, never a unit — and takes one roll there whatever kind of
    /// building it is. Only if that roll is `% 100 < 5` does the
    /// fort/`TEMPLE`/`TOWN` test run, and only then, with a siege
    /// attacker, the second roll at `+0x18b` that sizes a flock of birds.
    ///
    /// The gate reads `damage`, the whole-hit count — a hit that moves
    /// only `damage_frac` leaves it at zero and the next hit draws again.
    pub(super) fn first_wound_draws(&mut self, b: usize, by: Option<Obj>, attrition: bool) {
        if attrition || self.buildings[b].damage != 0 {
            return;
        }
        self.mark(SITE_FIRST_WOUND);
        if self.rng.roll() % 100 >= 5 {
            return;
        }
        let Some(ty) = self.buildings[b].ty else {
            return;
        };
        let fortlike = crate::cities::build::is_fort(&self.tables.build_types, ty)
            || crate::cities::build::is(
                &self.tables.build_types,
                ty,
                crate::cities::build::Ident::Temple,
            )
            || crate::cities::build::is(
                &self.tables.build_types,
                ty,
                crate::cities::build::Ident::Town,
            );
        if !fortlike {
            return;
        }
        // `if (param_7 < 0) goto LAB_006522f2` — no attacker, no flock
        // and no war declaration either.
        let Some(by) = by else { return };
        if !self.profile(by).siege {
            return;
        }
        self.mark(SITE_FIRST_WOUND_FLOCK);
        // `Objects::add_flock(x, y, -1, roll % 2 + 3)` — three or four
        // birds over the building, from its tile (`div_3_table[v >> 6]`,
        // `6521ba`–`6521e3`) and with no player's stamp to wait on
        // (`crate::gaia::flock`, item 1293).
        let n = self.rng.roll() % 2 + 3;
        let at = self.buildings[b].pos.tile();
        self.add_flock(at, None, n);
    }

    /// `Object::take_damage@00652020`'s test before `BuildData +0x60 |= 0x30`
    /// (`:217`–`:243`), for a foreign blow `by` on building `b`: an attacker
    /// that is neither a Citizen nor `is(MILITIA)` marks; one that is marks
    /// only when the cell under `b` is its player's.
    fn struck_marks_under_attack(&self, b: usize, by: Obj) -> bool {
        let Obj::Unit(u) = by else { return true };
        let citizen = matches!(self.units[u].type_index, 0x32 | 0x33);
        if !citizen && !self.unit_is_index(u, crate::spells::cast::MILITIA) {
            return true;
        }
        self.world.owner_at(self.buildings[b].pos).player() == Some(self.owner_of(by))
    }

    /// `Object::take_damage` on a building (§7.2): the under-attack latch, a
    /// site's lost progress and the building-on-site quadrupling, the city
    /// clamp — a city never dies, it sits at zero — and death through
    /// `Build::close`. `attrition` is the building-side attrition's call
    /// (`docs/CITIES.md` §9.5), which latches nothing.
    pub(crate) fn damage_building(
        &mut self,
        b: usize,
        hit: Sixteenths,
        by: Option<Obj>,
        frame: i64,
        attrition: bool,
    ) -> Taken {
        if !self.buildings[b].alive {
            return Taken::Alive { lost: 0 };
        }
        let owner = self.buildings[b].owner;
        if !attrition
            && let Some(by) = by
            && self.owner_of(by) != owner
        {
            // **The latch's peasant arm** (item 5294, `docs/RECGAME.md`
            // §159; `00652020:217`–`:243`): a Citizen (`is_peasant`, the
            // type itself 0x32 or 0x33) or a unit that `is(MILITIA 0x42)`
            // marks the building under attack only from inside its own
            // territory — the owner byte of the cell under the struck
            // building is the attacker's player. Every other attacker, a
            // building among them, marks it. The city's `0xe` below is
            // written either way.
            if self.struck_marks_under_attack(b, by) {
                let bd = &mut self.buildings[b];
                bd.under_attack |= 0x3;
                bd.hit_frame = Some(frame);
            }
            // **`city_flags |= 0xe`** (`Object::take_damage@00652020`, the
            // `orw $0xe, 0x4(%eax)` at `00652561`; `docs/COMBAT.md` §69):
            // under the same `param_5 == 0 && who != param_8` as the latch,
            // and whatever the latch's peasant arm decided, a building that
            // belongs to a city (`BuildData +0x72 >= 0`) marks its city
            // under attack, attacking and ever attacked. The first of the
            // three is the city heal's veto.
            if let Some(c) = self.buildings[b].city {
                let cd = &mut self.cities.cities[c];
                cd.no_heal = true;
                cd.attacking = true;
                cd.ever_attacked = true;
                self.city_struck_alarm(b, c);
            }
        }
        self.first_wound_draws(b, by, attrition);
        let site = !self.buildings[b].active && self.buildings[b].ty.is_some();
        // **No quadrupling here** (item 5085): a building's blow on a site
        // is quadrupled once, in `ObjectData::get_damage@00644130`'s
        // `iVar8 << 2` (attacker vslot `0x20`, a `Build`; the target's too,
        // and its `flags & 4` clear), which `combat::damage` step 6
        // carries. `Object::take_damage@00652020` multiplies nothing. Row
        // 97's who=1 site `1/2128` (TI 446) on 23580 (run2088): a
        // building's blow of 70, theirs' `damage` 70 and the site alive;
        // ours quadrupled it again to 280 against 177 and closed it.
        let bd = &self.buildings[b];
        let share = bd.health;
        let (taken, _, frac) = combat::take(0, bd.damage_frac, share, hit);
        let lost = match taken {
            Taken::Alive { lost } | Taken::Died { lost, .. } => lost,
        };
        if site {
            // **The progress a site loses is the points the blow took,
            // carry and all** (item 1350): the listing rewrites `param_1`,
            // the blow's whole hits, as `whole + (frac + hit.frac) / 16`
            // at `0065230b`, and the `imul $0x32` at `0065239b` reads it
            // back. run514's Keep site, a blow of 4 whole and 5 sixteenths:
            // 200 off its `job_counter` on 706, and 250 on 738, where the
            // sixteenths carried. **An aircraft's blow costs nothing**
            // (`0065234e`–`0065237c`): an attacker in use whose type's
            // `domain` (`+0x218`) is 2 sets the skip, and so does
            // attrition (`param_5`, `00652341`). **The attacker must be in
            // use** (item 4688): `testb $0x1, 0x8(%eax)` at `00652367`
            // steps past the domain test when the attacker's slot has
            // `flags & 1` clear, so a dead aircraft's blow — a missile
            // that closed on its own impact — costs the site its
            // progress. Row 93's Nuclear Missile `2/106` on 3268.
            let air = by.is_some_and(|o| {
                self.obj_alive(o) && matches!(self.profile(o).domain, Domain::Air)
            });
            if !attrition && !air {
                let bd = &mut self.buildings[b];
                bd.job_counter = (bd.job_counter - combat_progress_lost(lost)).max(0);
            }
        }
        let city = self.building_is_city(b);
        let hangar = self.buildings[b].ty.is_some_and(|t| self.is_hangar(t));
        let bd = &mut self.buildings[b];
        bd.damage_frac = frac;
        bd.damage += lost;
        // **`hits(0) <= damage && !can_carry(AIR)` → `eject_contents(1,
        // -1, 0, 1)`** (`Object::take_damage@00652020`, the building arm,
        // ahead of the city clamp and on attrition's blow too; item 4447).
        // `hits(0)` reads `+0x54`, `construct_hits`. With every type
        // (`-1`), `Object::eject_contents@0064cd20` on a building only
        // sets `build_masks |= 0x4000` and returns: its gate is vslot
        // `0xbc`, the folded `return 1` on a `Build`, and it never reads
        // `inside_down`. So an empty building at its ceiling ejects too,
        // and `Build::process_ejection@006201e0` clears the bit on its
        // next `process`: run1722's city `0/2000` (the idle human's), 1200 of 1200 and
        // no garrison, holds `0x5030` on 4019 where ours held `0x1030`.
        if bd.construct_hits <= bd.damage && !hangar {
            bd.eject_pending = true;
        }
        let hits = bd.hits_now();
        if city && bd.active {
            // The clamp: a city never dies from damage. **It keeps the
            // fraction** (`Object::take_damage@00652020`, the `flags & 0x20`
            // arm: `damage = hits`, `flags |= 0x10`, and `+0x3b` untouched;
            // `docs/AI.md` §230): run866's capital at its ceiling steps
            // `damage_frac` 10, 15, 4, 9 … from 5161.
            if bd.damage >= hits {
                bd.damage_marked = true;
                bd.damage = hits;
            }
            bd.sync_health();
            return Taken::Alive { lost };
        }
        bd.damage_marked |= matches!(taken, Taken::Alive { .. });
        bd.sync_health();
        // **The site-abandon disband** (`Object::take_damage@00652020:345`–
        // `:361`, the alive arm; item 4914, `docs/RECGAME.md` §17.2): after
        // `flags |= 0x10`, a building (vslot `0x1c`) not yet active (vslot
        // `0x4c` zero) whose owner is a computer (`leader_flags & 4` clear),
        // with `hits(0) <= 2 * damage` (the damage this blow left) and
        // `build_masks & 0x2000` ([`crate::cities::Building::no_builder`],
        // "no builder could be found") is disbanded, `disband(this, 0)`,
        // and the call returns 1: the caller credits a raze, and no
        // `buildings_lost` steps, since `die` is not the path. Row 58's
        // `1/2040` (run1903): marked on 4176, its next blow on 4176 leaves
        // 410 against `hits(0)` 473, and theirs' builds line drops it.
        if matches!(taken, Taken::Alive { .. })
            && !bd.active
            && bd.no_builder
            && hits <= 2 * bd.damage
            && !self.cities.nation[owner as usize].human
        {
            self.disband_building(b, false);
            return Taken::Died { lost, overflow: 0 };
        }
        let bd = &mut self.buildings[b];
        if matches!(taken, Taken::Died { .. }) {
            bd.damage = hits;
            bd.sync_health();
            // `buildings_lost[owner] += 1` before `die`, on every caller —
            // combat, sabotage and the border's decay — with no attacker
            // test (`docs/LEADERS.md` §2.2). The city clamp returned above.
            self.note_building_lost(owner);
            self.die_building(b);
        }
        taken
    }

    /// **`Unit::close@0060ee50`'s two economy arms** (`:142`-`:170`), inside
    /// the active block, ahead of the count and ungated by the squad or the
    /// decoy bit, so a decoy's close ([`Sim::close_decoy`]) takes them as a
    /// death does. `:142`-`:155`: a Lakota unit the food term counts
    /// ([`Sim::lakota_food_unit`]) raises its leader's `0x2000000`, as its
    /// birth did — item 4916, `docs/AI.md` §401.7: the Mesa game's decoy
    /// Light Horse `1/67` closes on 16956 and theirs' leaders line carries
    /// the bit on 16957. `:157`-`:170`: an American Barracks unit that is
    /// not a scout raises it too (item 3384, `docs/AI.md` §292).
    pub(crate) fn close_economy_arms(&mut self, i: usize) {
        let Some(ty) = self.units[i].ty else { return };
        let who = self.units[i].owner;
        if self.lakota_food_unit(who, i, ty) {
            self.economy_changed(who);
        }
        if self.american_barracks_unit(who, i, ty) {
            self.economy_changed(who);
        }
    }

    /// **`Unit::close@0060ee50`'s count, at `0060f3db`** — the general
    /// death path's `track_unit_type(type, −1)`, with `control` and
    /// `active` beside it (`docs/AI.md` §232; parked 1092, 1328).
    ///
    /// The listing takes the count off only for the squad's head
    /// (`+0x8e < 0`) when no live figure follows it: a head whose next
    /// figure (`+0x90`) is active hands the squad down at `0060f679`
    /// instead, and the squad is still one unit. Then the gate
    /// [`Sim::counts_in_muster`] shares with `set_type`'s `+1` — a type
    /// with population, and `unit_masks & 1` (the decoy bit) clear. Called
    /// before [`Self::relink_squad`], which is `close`'s relink after it.
    /// run867's who=1 kept three shot-down Jet Fighters in `num_units`
    /// (7 against 4), and its next Fighter's ramp ran twelve frames long.
    ///
    /// **A government hero is counted off with no population** (item 3794,
    /// `docs/GOLDEN.md` §151.1): the gate's `control_cost == 0` arm
    /// (`0060f350`..`0060f3d9`) goes on to `0060f3db` when the unit
    /// `is(0x134)` or `UnitData::is_gov_hero@0046ce70` answers — the type's
    /// `+0x2b4 & 0x4000000`, `OBJ_MASK`'s hero digit, [`Sim::type_is_hero`].
    /// The Despot is `POP 0`: the first melee's who=1 kept its `1/28` in
    /// `num_units[302]` from its death on 1463 to the close.
    ///
    /// SEAM: the `is(0x134)` half of that arm is not read here, and answers
    /// no.
    pub(crate) fn close_count(&mut self, i: usize) {
        // `Unit::close` clears the slot's `flags & 1`: a swap's copy born
        // open past its hits (item 5247) is closed with the rest.
        self.units[i].open_past_hits = false;
        // `Unit::close@0060ee50:79` (`60eedb`), for an owner below 8:
        // `leader_flags |= 0x800000`, the score's units bit
        // (`docs/LEADERS.md` §18.2).
        self.score_units_dirty(self.units[i].owner);
        self.kremlin_spy_pop_returned(i);
        self.gov_hero_closed(i);
        // `Unit::close@0060ee50:142-170`, ahead of the count and ungated by
        // the squad ([`Sim::close_economy_arms`]).
        self.close_economy_arms(i);
        let u = &self.units[i];
        if u.o_up.is_some() || u.o_down.is_some_and(|d| self.units[d].alive()) {
            return;
        }
        // `Unit::close@0060ee50:287`-`:289`: the hotkey arm sits on the
        // squad gate alone, below the count's decoy and population tests,
        // and reaches `Build::replace_gather` (item 3989).
        if u.owner < 8 {
            self.replace_gather(i);
        }
        let u = &self.units[i];
        let Some(ty) = u.ty else { return };
        if self.tables.unit_types[ty].price.pop == 0 && !self.type_is_hero(ty) {
            return;
        }
        if u.decoy {
            self.last_unit_closed(u.owner);
            return;
        }
        // Gaia's animals carry population in some rows and hold no muster
        // here: this crate keeps one per player slot.
        let who = u.owner;
        if (who as usize) < self.roster.muster.len() && (who as usize) < self.ai.ai.len() {
            self.track_unit_type(who, ty, -1);
        }
        self.last_unit_closed(who);
    }

    /// **`Unit::close@0060ee50`'s squad relink** (`docs/COMBAT.md` §47.2),
    /// from the listing, `0060f28e`-`0060f758`. It sits above the death
    /// draw's `dtype` gate and under nothing but the slot's `flags & 1`, so
    /// it runs on every death.
    ///
    /// The dying figure is taken out of its chain and put back **at the
    /// tail**, where `Unit::repair_damage@0060de10` finds its slot to regrow
    /// a figure into:
    ///
    /// ```text
    /// if o_up >= 0:  above.o_down = this.o_down ; edi = 0
    /// if o_down >= 0:
    ///     below.o_up = this.o_up                 ; a dying head's -1
    ///     if below.flags & 1:  goto append
    /// if edi != 0:   the whole-squad arm         ; nothing left to lead
    /// append:
    ///     tail = walk o_down from this.o_down, or this if it has none
    ///     if tail != this:  tail.o_down = this ; this.o_down = -1 ; this.o_up = tail
    ///     else:             above.o_down = this ; this.o_down = -1 ; this.o_up = above
    /// ```
    ///
    /// So a dying tail leaves its captain's `o_down` where it was, and a
    /// dying **head** hands the squad to the figure below it, whose `o_up`
    /// is now the head's own −1: `UnitData::is_captain` is `o_up < 0`, and
    /// the new head is a captain from this frame. run112 prints both. After
    /// `0/11` dies on 729, `0/10` still carries `o_down 11`. After `1/6` dies
    /// on 743, `1/7` carries `o_up -1` and `o_down 8`, a chain of 7 → 8 → 6.
    ///
    /// This crate caches the captain in two places, [`crate::Unit::captain`]
    /// and [`combat::State::captain`], which the original reads live
    /// (`UnitData::get_captain@00610ab0` walks `o_up`). Both are re-pointed
    /// down the whole chain here, dead slots included, because a dead slot's
    /// `get_captain` walks to the new head as well.
    pub(crate) fn relink_squad(&mut self, i: usize) {
        let (up, down) = (self.units[i].o_up, self.units[i].o_down);
        let head = up.is_none();
        if let Some(a) = up {
            self.units[a].o_down = down;
        }
        let mut append = !head;
        if let Some(b) = down {
            self.units[b].o_up = up;
            append |= self.units[b].alive();
        }
        if !append {
            // The whole-squad arm (`Unit::close@0060ee50:292`-`316`): the last of the
            // squad dies, and every figure still linked below it — the dead
            // tail — has both links cleared, then this one. Only then is a
            // dead number a captain (`o_up < 0`) to `Objects::find_free`'s
            // reuse test; a dead tail of a live squad stays linked and its
            // number is held (`docs/AI.md` §324.2).
            //
            // With `o_up` cleared, `UnitData::get_captain@00610ab0` answers
            // each slot's own `o` (`+0xa`), so both caches follow the links
            // (item 4681, `docs/RECGAME.md` §13.3): row 93's Volksgrenadiers
            // `1/39`, `1/40` and `1/41` (captain 39) all die on 3055's tick,
            // and the round `1/39` loosed on 3054 lands on the Howitzer
            // `2/77` on 3057. Theirs' overkill record reads the dead shooter's
            // captain as 39; this crate's cache still held 41, the last
            // head the chain had been handed to.
            let mut at = down;
            for _ in 0..self.units.len() {
                let Some(n) = at else { break };
                at = self.units[n].o_down;
                self.units[n].o_down = None;
                self.units[n].o_up = None;
                self.units[n].captain = true;
                self.units[n].combat.captain = i32::from(self.units[n].index);
            }
            self.units[i].o_down = None;
            self.units[i].o_up = None;
            self.units[i].captain = true;
            self.units[i].combat.captain = i32::from(self.units[i].index);
            return;
        }
        let mut tail = i;
        let mut at = down;
        // Bounded by the list: a cycle would hang the original, and here it
        // stops rather than spins.
        for _ in 0..self.units.len() {
            let Some(n) = at else { break };
            tail = n;
            at = self.units[n].o_down;
        }
        if tail != i {
            self.units[tail].o_down = Some(i);
            self.units[i].o_up = Some(tail);
            // `o_up` set: no captain, `UnitData::is_captain` reads the link
            // live. A dying head keeps no flag of its own once it is the
            // tail, so `Group::sort` takes it for the follower it is (item
            // 5046: row 131's `2/60`, head of `2/64 → 2/73`, `docs/RECGAME.md`
            // §24.2.3).
            self.units[i].captain = false;
        } else if let Some(a) = up {
            self.units[a].o_down = Some(i);
        }
        self.units[i].o_down = None;
        if head && let Some(b) = down {
            self.units[b].captain = true;
            let c = i32::from(self.units[b].index);
            let mut at = Some(b);
            for _ in 0..self.units.len() {
                let Some(n) = at else { break };
                self.units[n].combat.captain = c;
                at = self.units[n].o_down;
            }
        }
    }

    /// **`Unit::set_in_danger(this, 0)@005fcfb0`** — the squad's
    /// in-danger mark (`docs/ORDERS.md` §22).
    ///
    /// It climbs `o_up` to the captain without asking whether a figure is
    /// alive, then walks `o_down`. Each figure it reaches gets
    /// `unit_masks |= 4` ([`crate::Unit::in_danger`]) and
    /// `guy_flags |= 0x20` on every guy ([`crate::Unit::guy_flag_0x20`]).
    /// The walk stops at the first figure whose slot is not active
    /// (`flags & 1`). The captain it starts from is marked unasked.
    pub(crate) fn set_in_danger(&mut self, u: usize) {
        let units = &self.units;
        // A figure that is its own squad (no `o_up`, no live `o_down`:
        // every unit, while a squad is one figure) is the walk's whole
        // answer, and is marked without the list the walk builds: a
        // list a unit struck, a frame, was 0.5 % of a held-out walk.
        if units[u].o_up.is_none() && units[u].o_down.filter(|&d| units[d].alive()).is_none() {
            #[cfg(test)]
            assert_eq!(
                crate::squad_walk(
                    u,
                    units.len(),
                    |i| units[i].o_up,
                    |i| units[i].o_down.filter(|&d| units[d].alive()),
                ),
                [u],
                "set_in_danger({u}): the lone figure against the squad's walk"
            );
            self.units[u].in_danger = true;
            self.units[u].guy_flag_0x20 = true;
            return;
        }
        let marked = crate::squad_walk(
            u,
            units.len(),
            |i| units[i].o_up,
            |i| units[i].o_down.filter(|&d| units[d].alive()),
        );
        for n in marked {
            self.units[n].in_danger = true;
            self.units[n].guy_flag_0x20 = true;
        }
    }

    /// **Whether `Unit::close@0060ee50`'s death-animation arm runs**: the
    /// gate [`Sim::close_unit`] documents below, and what is left of
    /// `param_1` when `Unit::close` hands it to `Object::close` (`:592`,
    /// `:602`), which [`Sim::keeps_disc`] reads (item 4685).
    pub(super) fn close_draws(&self, i: usize, dtype: i32) -> bool {
        let u = &self.units[i];
        dtype != 0
            && u.on_map
            && !u.decoy
            && !(self.profile(Obj::Unit(i)).is(combat::role::IS_MERCHANT)
                && !u.combat.packed
                && !self.is_packing(i))
    }

    /// **`Unit::close@0060ee50`'s death-animation arm** (`docs/COMBAT.md`
    /// §42.1) — one `Random::get(0, 0xffff)` per death, and the
    /// `DEATH_OBJS` record the dump then prints.
    ///
    /// The listing's gate, in its own order (`0060fa4c`-`0060fa8f`): the
    /// slot answers `SubObjectData::is_active` and `UnitData::is_on_map`,
    /// and `unit_masks & 1` — the decoy bit — is clear. Above it the
    /// function's own `local_1c`, which is set only on the arm that
    /// unblocks four tiles for a **Merchant**, a Dutch Merchant or a Fur
    /// Trapper (type index `0x3d`, `0x3e`, `400`) that is **unpacked** —
    /// `unit_masks & 0x80000` clear — and not packing
    /// (`UnitData::is_packing@0060aa60`), `Unit::close@0060ee50:170`–`:194`;
    /// that one takes no death draw. A packed merchant walking its route
    /// dies like any unit, with a draw and a record (item 4488: the
    /// sample's `1/18` on 3931, two `DEATH_OBJS` slots, `cur_anim` 18).
    /// And above everything, `dtype != 0`: the argument
    /// `Object::die` was called with, which combat always fills and the
    /// disband and scripting paths leave at zero.
    ///
    /// **`is_active` is the slot's allocation flag, not its health.** The
    /// object is still allocated and still on the map while `close` runs
    /// — it is `Object::close`, at the foot of this function, that takes
    /// it off — so the gate this crate applies is `on_map` and the decoy
    /// bit, and never [`crate::Unit::alive`], which the caller has
    /// already cleared.
    pub(crate) fn close_unit(
        &mut self,
        i: usize,
        dtype: i32,
        frame: i64,
        pose: Option<CasualtyPose<'_>>,
    ) {
        if !self.close_draws(i, dtype) {
            return;
        }
        self.mark(SITE_DEATH_ANIM);
        let roll = self.rng.roll() % 2;
        let mut cur_anim = combat::death_anim(dtype, roll);
        let mut scorched = None;
        if dtype == 4 {
            // The second draw replaces the first animation. The third is
            // the scorched alternative, `0xe − roll % 4` (`60fb55`; item
            // 4747, COMBAT §42.1), which only a figure whose piece has a
            // scorched body takes ([`Self::death_figures`]).
            self.mark(SITE_DEATH_ANIM_ALT);
            let alt = self.rng.roll() % 2;
            cur_anim = combat::death_anim(4, alt);
            self.mark(SITE_DEATH_ANIM_FACING);
            scorched = Some(0xe - self.rng.roll() % 4);
        }
        // **An aircraft shot down falls, and leaves no death object**
        // (item 1102, `docs/COMBAT.md` §81): `Objects::kill_guy`'s arm for
        // a guy of `CAT` Air that is not a missile.
        if self.crashes(i) {
            return;
        }
        // **A lethal turn re-lays the crew first** (item 4935): the turn is
        // `Object::take_damage@00652020`'s, ahead of `Unit::close`, and
        // `Guy::set_new_location` writes each crew figure's `x`/`y` on the
        // turned offset with no `CollCheck::move_unit` (a crew figure owns
        // no bits).
        let mut figures = self.death_figures(i, cur_anim, scorched);
        let turn = dtype == 3
            && self
                .profile(Obj::Unit(i))
                .has(combat::mask::FOOT | combat::mask::MOUNTED);
        let n = self.units[i].guys.len().min(usize::from(figures.n));
        let lead = pose
            .filter(|_| turn)
            .and_then(|p| p.turned_to(figures.place[0].pos));
        if let Some(lead) = lead {
            self.relay_crew_on_turn(i, &mut figures.place[..n], lead);
        }
        let relaid = lead.is_some();
        // **Every figure's own disc is cleared, the crew's too** (item
        // 3787, `docs/GOLDEN.md` §150.2). `Unit::close`'s two loops — the
        // squad's `0 .. guy_mark` and the crew's `squad_size .. guy_num` —
        // call `Objects::kill_guy@00659410` on each figure, and its last
        // arm clears `radius[coll_size]` around **that figure's** cell
        // unless the type's vslot `+0x120` (`blocks_while_dead`) answers.
        // `remove_from_world` below takes guy 0's again; a crew figure
        // standing a cell off its engine punches its own disc out of any
        // neighbour's block, and nothing puts it back but the neighbour's
        // sixty-fourth-frame repaint. **A re-laid crew figure clears about
        // the laid point** (item 4972, `docs/RECGAME.md` §17.4): `kill_guy`
        // reads the figure's `+0xc`/`+0x10`, which the turn wrote. Row 98's
        // Heavy Machine Gun `1/152` on 9730, crew at unit cell (5, 5) of
        // world cell 2066 and laid at (4, 3).
        if !self.units[i].ty.is_some_and(|t| {
            self.tables.unit_types[t].cols.unit_flags
                & crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD
                != 0
        }) {
            for k in 0..self.units[i].guys.len() {
                if relaid && k >= crate::units::anim::SQUAD_SIZE && k < n {
                    self.coll_kill_at(i, figures.place[k].pos);
                } else {
                    self.coll_kill_guy(i, k);
                }
            }
        }
        let impact =
            pose.and_then(|pose| pose.apply(&mut figures.place[..n], turn, &self.roster.art));
        let n_records = usize::from(figures.n);
        let life = (!self.units[i].guys.is_empty()
            && figures.life[..n_records].iter().all(|&l| l != i64::MAX))
        .then(|| figures.life[..n_records].iter().copied().max())
        .flatten();
        let u = &self.units[i];
        let (who, o) = (i32::from(u.owner), i32::from(u.index));
        self.combat.deaths.push(combat::Death {
            who,
            o,
            first_frame: frame,
            cur_anim,
            impact,
            life,
            figures,
        });
        // `Objects::kill_guy`'s `add_death`, one call a figure, in the
        // order `Unit::close`'s loops reach them.
        for k in 0..figures.n {
            self.add_death(combat::DeathSlot {
                who,
                o,
                first_frame: frame,
                figure: k,
            });
        }
    }

    /// The record a pool slot names if it is still live on `self.frame`,
    /// before this frame's `DeathObj::inc_time`: its [`combat::Death`]
    /// stands and that figure's life has not run out.
    pub(crate) fn live_death(&self, r: &combat::DeathSlot) -> Option<&combat::Death> {
        let age = self.frame - r.first_frame;
        self.combat.deaths.iter().find(|d| {
            d.who == r.who
                && d.o == r.o
                && d.first_frame == r.first_frame
                && r.figure < d.figures.n
                && age < d.figures.life[usize::from(r.figure)]
        })
    }

    /// `DeathObjData::blocking@008d4a90`: the type of the object holding
    /// the record's number answers vslot `+0x120`, `blocks_while_dead`.
    pub(super) fn death_slot_blocks(&self, r: &combat::DeathSlot) -> bool {
        self.unit_holding(r.who, r.o)
            .and_then(|u| self.units[u].ty)
            .is_some_and(|t| {
                self.tables.unit_types[t].cols.unit_flags
                    & crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD
                    != 0
            })
    }

    /// **`Objects::add_death@00653b60`'s slot** (item 3971, `docs/GOLDEN.md`
    /// §177): the pool is [`combat::DEATH_POOL`] slots and nothing grows
    /// it. The walk takes the first slot whose record is not valid; on the
    /// way it remembers the oldest record whose type does not block while
    /// dead — `first_frame < best`, `best` starting at `frame + 1`, so the
    /// lowest slot wins a tie — and when no slot is free that record is
    /// overwritten, or slot 0 when every record blocks. An overwritten
    /// record that blocks has its disc cleared first
    /// (`DeathObj::clear_blocking`); this crate leaves that to the cull
    /// below, the same frame, since only the all-blocking fallback can
    /// reach it.
    ///
    /// The evicted record ends where it stands: its figure's life is cut
    /// to its age, so it bumps its number no more
    /// ([`Self::death_objs_inc_time`]), and a [`combat::Death`] left with
    /// no live figure is culled this frame and leaves the dump's list.
    pub(crate) fn add_death(&mut self, rec: combat::DeathSlot) -> usize {
        if self.combat.death_pool.len() < combat::DEATH_POOL {
            self.combat.death_pool.resize(combat::DEATH_POOL, None);
        }
        let mut best = (0usize, self.frame + 1);
        let mut free = None;
        for k in 0..combat::DEATH_POOL {
            let Some(r) = self.combat.death_pool[k].filter(|r| self.live_death(r).is_some()) else {
                free = Some(k);
                break;
            };
            if !self.death_slot_blocks(&r) && r.first_frame < best.1 {
                best = (k, r.first_frame);
            }
        }
        let k = free.unwrap_or(best.0);
        if let Some(old) = self.combat.death_pool[k].filter(|r| self.live_death(r).is_some()) {
            let age = self.frame - old.first_frame;
            if let Some(d) = self
                .combat
                .deaths
                .iter_mut()
                .find(|d| d.who == old.who && d.o == old.o && d.first_frame == old.first_frame)
            {
                d.figures.life[usize::from(old.figure)] = age;
                let n = usize::from(d.figures.n).min(combat::Figures::MAX);
                let last = d.figures.life[..n].iter().copied().max().unwrap_or(age);
                d.life = (last != i64::MAX).then_some(last);
            }
        }
        self.combat.death_pool[k] = Some(rec);
        k
    }

    /// **`Object::close@00647160`'s contents arm on a unit** (item 3862,
    /// `docs/GOLDEN.md` §153.6): an object on the map (vslot `+0xbc`) that
    /// holds anything (`num_inside(1) != 0`) ejects it only when it cannot
    /// carry air **and** its vslot `+0x18` answers 0 — and a `Unit`'s
    /// `+0x18` is the folded `return 1` (`0041e0e0`), so a unit never
    /// ejects: it takes `Object::kill_contents@00645550`, which for each
    /// head of `inside_down` calls `Unit::come_out(p, 0)` and
    /// `Unit::die_uber(p, 0)` — `Object::die(p, 0, −1, 0)` on the squad,
    /// no death draw. A boat off the map (inside an oil platform) takes the
    /// `remove_from_inside` arm instead ([`Sim::boat_dies_into`]).
    ///
    /// **The rider comes out first** (item 4614, `docs/RECGAME.md` §14.4):
    /// `come_out(p, 0)` is [`Sim::rider_come_out`], the boat's ring for the
    /// captain and the captain's for each member, every tail run, and the
    /// squad then dies where it stands ashore. Only a `come_out` that
    /// refuses — no spot on the ring, as for a transport sunk in open
    /// water: run1483's Freighter `1/54` and the Elite Special Forces `1/0`
    /// aboard it — leaves a rider to die inside, through the off-map arm,
    /// [`Sim::close_inside_disc`] (item 4485). run1808's 2740: who=2's
    /// two Transport Barges `2/60` and `2/71` (TI 320) die with an Elite
    /// Longbowmen squad (TI 178, `2/20`..`2/22`) and a Peltast squad
    /// (TI 84, `2/38`..`2/40`) aboard.
    ///
    /// `die_uber` climbs to the captain, kills each `o_down` member in
    /// chain order, and the captain last (`Unit::die_uber@00606460`).
    pub(crate) fn kill_contents(&mut self, boat: usize) {
        if !self.units[boat].on_map {
            return;
        }
        let riders: Vec<usize> = (0..self.units.len())
            .filter(|&r| self.units[r].inside_unit == Some(boat) && self.units[r].alive())
            .collect();
        let bearing = self.units[boat].movement.heading;
        // **The host is still on the map while they come out** (item 4836,
        // `docs/COLLISION.md` §27): `Object::close` reaches here before
        // its `remove_from_world` and before the slot's `flags & 1` clears,
        // so `find_ordered_collision`'s chain walk still sees the boat and
        // its `orders_x/y`. run1855b's packet on 6397: who=2's Transport
        // Barge `2/144` (TI 320) refuses its captain `2/188`'s first
        // candidate (9240, 18408), its ordered unit cell three rows off,
        // and the Phalanx comes out at (9240, 18312).
        let outer = self.movement.closing_host.replace(boat);
        for r in riders {
            // The loop re-reads `inside_down`'s head after each squad: a
            // rider an earlier pass took out, or killed, is not a head.
            if !self.units[r].alive() || self.units[r].inside_unit != Some(boat) {
                continue;
            }
            self.rider_come_out(r, boat, bearing);
            self.die_uber_quietly(r, Some(boat));
        }
        self.movement.closing_host = outer;
    }

    /// `Unit::die_uber(p, 0)@00606460`: the captain's `o_down` chain in
    /// order, each alive member `Object::die(·, 0, −1, 0)`, then the
    /// captain. One still aboard `boat` (its `come_out` refused) closes
    /// through the off-map arm first; a building's rider (`None`, item
    /// 4873, [`Sim::kill_garrison`]) has come out or left the list.
    pub(crate) fn die_uber_quietly(&mut self, r: usize, boat: Option<usize>) {
        let mut captain = r;
        for _ in 0..self.units.len() {
            let Some(a) = self.units[captain].o_up else {
                break;
            };
            captain = a;
        }
        for _ in 0..self.units.len() {
            let Some(m) = self.units[captain]
                .o_down
                .filter(|&m| self.units[m].alive())
            else {
                break;
            };
            self.die_rider(m, boat);
        }
        if self.units[captain].alive() {
            self.die_rider(captain, boat);
        }
    }

    fn die_rider(&mut self, r: usize, boat: Option<usize>) {
        if boat.is_some() && self.units[r].inside_unit == boat {
            self.close_inside_disc(r);
            self.units[r].inside_unit = None;
            // **And it heads its retained cell's chain once more** (item
            // 4693, `docs/RECGAME.md` §14.4): `remove_from_inside`'s
            // `add_to_world` (`006480f0`, after the splice) threads it on
            // the point it boarded from, and `Object::close`'s
            // `remove_from_world` (`006471d6`) — [`Sim::close_supply_in`]'s
            // `chain_remove`, below — takes it off. The object it lay on
            // keeps `up_who` the rider's owner. run1846's 3716: who=2's
            // King's Longbowmen `2/88` (TI 178) dies aboard its sunk
            // Transport Barge `2/24`, its point on the Market `2/2041`'s
            // cell (47, 26), whose `up_who` reads 2 on 3717.
            self.chain_add(r);
        }
        self.die_quietly(r);
    }

    /// **`Object::close@00647160`'s off-map arm, on the occupancy index**
    /// (item 4485, `docs/COLLISION.md` §3.2). An object that closes while
    /// it is active (`+0x8 & 1`) and inside something (vslot `+0xbc`,
    /// `UnitData::is_on_map@0046ce30`, answers 0 while `inside_up` holds
    /// its host) takes `Object::remove_from_inside@006480f0`, which splices
    /// it out, writes `inside_up` −1 and ends in
    /// `Object::add_to_world@0064d8c0`. Its disc walk is gated on
    /// `is_active` and `is_on_map`, and both now answer 1, so it paints
    /// the disc at the figure's **retained** point, the one it boarded
    /// from, under §2's region gate, allocating each null block it
    /// reaches. Then `remove_from_world@00647970` clears the same disc. The
    /// bits come out clear and the blocks stay allocated until
    /// `process_coll_blocks` frees them. run1742's 3809: who=1's Citizen
    /// `1/11` (TI 50) dies aboard its sunk Freighter `1/61` (TI 322),
    /// and world cell (33, 47), holding its boarding point (543, 763),
    /// holds an empty block in theirs.
    pub(crate) fn close_inside_disc(&mut self, r: usize) {
        let at = self.units[r].movement.body.pos;
        self.coll_paint(r, at, true);
        self.coll_paint(r, at, false);
    }

    /// `DeathObj body_fade_end`, in frames: a land unit whose death piece
    /// has no skeleton lives its animation and this (`DeathObj::inc_time
    /// @008d5240`, `.rdata` `0002:378732`; `docs/GOLDEN.md` §127).
    pub(crate) const BODY_FADE_END: i64 = 135;
    /// `corpse_fade_end`, `.rdata` `0002:378740`: the same, for a piece
    /// with a skeleton (a corpse).
    pub(crate) const CORPSE_FADE_END: i64 = 627;

    /// How many frames the death object `close_unit` makes lives
    /// (`DeathObj::inc_time@008d5240`): the death piece's animation packet
    /// length for `cur_anim`, plus [`Self::CORPSE_FADE_END`] when the piece
    /// has a skeleton (`DeathObj +0x44`, `RData::unit_data +0x20`),
    /// [`Self::BODY_FADE_END`] when it has none, and nothing for a sea
    /// unit (`type +0x218 == 1`). `None` when the install does not name
    /// the piece's slot.
    ///
    /// One `DeathObj` per guy, each on its own `gpiece` (ch94's four-man
    /// crew prints four, `gpiece` 219, 12891, 25563, 38235): the unit's
    /// number is held by the last to end, and it is `None` when any
    /// record's piece is undescribed.
    ///
    /// One record's life: the frames of `anim` on `gpiece`, the record's
    /// own piece and animation ([`combat::Figures`]).
    pub(super) fn figure_life(&self, i: usize, gpiece: i32, anim: i32) -> Option<i64> {
        let anim = i8::try_from(anim).ok()?;
        let sea = self.units[i].kind.domain == crate::territory::attrition::Domain::Sea;
        if gpiece < 0 || !self.roster.art.piece_lengths().contains_key(&gpiece) {
            return None;
        }
        let frames = i64::from(self.slot_length(i, gpiece, anim)?);
        let fade = if sea {
            0
        } else if self.roster.art.piece_skeletons.contains_key(&gpiece) {
            Self::CORPSE_FADE_END
        } else {
            Self::BODY_FADE_END
        };
        Some(frames + fade)
    }

    /// **Every guy's record** (item 3784, `docs/GOLDEN.md` §149.10): the
    /// lives [`Self::death_objs_inc_time`] counts, one bump a record a frame.
    /// A record whose piece the install does not describe lives for good.
    ///
    /// **And each record's piece and animation** (item 4747, `docs/RECGAME.md`
    /// §13.5): on a burning death `scorched` is the third draw's `0xe −
    /// roll % 4`. `Unit::close@0060ee50`'s two figure loops hand it to a
    /// guy whose piece's `RData::unit_data +0x24` is not negative, and
    /// `Objects::kill_guy` passes it on (an animation in `0xb..0x15`);
    /// `DeathObj::init@008d4c60` then finds it below `0xf`, adds 4 and
    /// takes the scorched piece (`+0x24`) as the record's, whose own
    /// skeleton (`+0x20`) is `+0x44`. run1797's 3801: who=2's Assault
    /// Infantry `2/123` (TI 104) burns; third draw 53983, alternative 11,
    /// record `cur_anim` 15 on piece 60127 (`BIPED`), skeleton 60117.
    pub(super) fn death_figures(
        &self,
        i: usize,
        cur_anim: i32,
        scorched: Option<i32>,
    ) -> combat::Figures {
        let mut f = combat::Figures::one(None);
        let n = self.units[i].guys.len().clamp(1, combat::Figures::MAX);
        f.n = n as u8;
        for k in 0..n {
            let own = self.units[i].guys.get(k).map_or(-1, |g| g.gpiece);
            let scorch = self.roster.art.piece_scorches.get(&own).copied();
            let (gpiece, anim) = match (scorched, scorch) {
                (Some(alt), Some(body)) if alt < 0xf => (body, alt + 4),
                _ => (own, cur_anim),
            };
            f.life[k] = if k < self.units[i].guys.len() {
                self.figure_life(i, gpiece, anim).unwrap_or(i64::MAX)
            } else {
                i64::MAX
            };
            f.gpiece[k] = gpiece;
            f.anim[k] = anim;
            f.place[k] = self.death_lie(i, k);
        }
        f
    }

    /// **Where guy `k`'s record lies** (item 4191, `docs/RENDERER.md`
    /// §3.13): `Objects::add_death@00653b60` hands `DeathObj::init@008d4c60`
    /// the guy's own `x`, `y` and `angle`, and `init` takes `z` as 0 on a
    /// type of `+0x218 == 1` (the sea, as [`Self::figure_life`] reads it)
    /// and `TerrainOut::find_data_z` under the point otherwise.
    pub(super) fn death_lie(&self, i: usize, k: usize) -> combat::Lie {
        let (pos, angle) = self.figure_point(i, k.min(self.units[i].guys.len().saturating_sub(1)));
        combat::Lie {
            pos,
            z: self.death_z(i, pos),
            angle,
            turret_angles: self.units[i]
                .guys
                .get(k)
                .map_or([0; 4], |g| g.turret.angles),
        }
    }

    /// `DeathObj::init@008d4c60`'s `z`: 0 on a sea type, the ground under
    /// the point otherwise ([`Self::death_lie`]).
    fn death_z(&self, i: usize, pos: Pos) -> i32 {
        if self.units[i].kind.domain == crate::territory::attrition::Domain::Sea {
            0
        } else {
            self.world.data_z(pos.x, pos.y).0
        }
    }

    /// **A lethal turn re-lays the crew about guy 0** (item 4935,
    /// `docs/RECGAME.md` §17.4). `Object::take_damage@00652020:364`–`:438`
    /// turns each figure with `Guy::set_angle(guy, angle, 1)`, guy 0 first,
    /// and `Guy::set_angle@005d9010`'s loop, which runs on `guy_num` 0
    /// (`+0xa2`) alone, walks the crew (`squad_size` `+0x304` to `guy_num`
    /// `+0xe8`): each crew guy's `des` is guy 0's `x`/`y` plus its
    /// `track_dx`/`track_dy` turned by the new angle, clamped to the world
    /// when a track is non-zero, and `set_new_location(des, 1)` puts the
    /// figure on it — a trackless crew guy on guy 0's point. So the record
    /// `add_death` takes after it lies on the turned offset, and its `z` is
    /// read there. `apply` then turns each figure's own angle, a round's
    /// from the re-laid point.
    fn relay_crew_on_turn(&self, i: usize, places: &mut [combat::Lie], angle: Angle) {
        let Some(lead) = places.first().map(|p| p.pos) else {
            return;
        };
        let bound = Pos::new(
            self.world.width() * crate::world::UNITS_PER_CELL,
            self.world.height() * crate::world::UNITS_PER_CELL,
        );
        let squad = crate::units::anim::SQUAD_SIZE.min(places.len());
        for (k, place) in places.iter_mut().enumerate().skip(squad) {
            let piece = self.units[i].guys[k].gpiece;
            let pos = self.roster.art.tracks.get(&piece).map_or(lead, |&track| {
                crate::movement::follower_des(lead, angle, track, bound)
            });
            place.pos = pos;
            place.z = self.death_z(i, pos);
            place.angle = angle;
        }
    }

    /// **`Object::die@00647080`'s tail** — `hold_frames = max(hold_frames,
    /// 1, for every live ammo this object fired: nuke_effect[0x108] + 1 +
    /// total_time − cur_time)` (§11, §42.3). The slot is held until the
    /// dead archer's last arrow has landed.
    ///
    /// The ammo is matched on its **shooter**: `+0x3c`/`+0x40`, which
    /// `Ammo::init` fills from the firing object, and the same pair
    /// `Ammo::inc_time` reads for its own per-frame bump. `nuke_effect`'s
    /// term is [`Self::NUKE_SPREAD`], the 30 `Nuke::init` writes — on
    /// every ammo, not a nuke's alone (item 1594, `docs/AI.md` §165): the
    /// listing adds `[0xc0a888]` at `64710b` with no test of the round.
    ///
    /// **And the `hold_frames` it maxes against is already
    /// [`Self::CLOSE_HOLD`]** (§59.3): `die` calls `close` through vslot
    /// `+0x150` first, and `Unit::close` ends in `Object::close`, whose
    /// last write to an active object is `hold_frames = 0x1e`. So every
    /// death holds its number thirty frames, whatever `dtype` it carried —
    /// the transport that dies putting its passenger ashore
    /// ([`Sim::disembark`]), attrition, the upgrade's squad trim.
    pub(crate) fn hold_dead_slot(&mut self, i: usize) {
        // `Unit::close@0060ee50:79`'s `leader_flags |= 0x800000` is on
        // every close, ahead of the count's gates: a boat put ashore
        // ([`Sim::transport_dies`]), a missile, the upgrade's trimmed
        // follower raise the score's units bit as a kill does (item
        // 4159's residue: run912e's Merchant Fleet closed on 12610, and
        // the original's `score_units` 672 is the recount after it).
        self.score_units_dirty(self.units[i].owner);
        // The type's `+0x1fc` gate is a field this crate does not carry (no
        // shipped type with a round in flight is known to hold it zero), so
        // it is read as set; `die_hold_steps` takes it for the sweep.
        let (who, idx) = (self.units[i].owner, self.units[i].index);
        let ammo: Vec<DieAmmo> = self
            .combat
            .projectiles
            .iter()
            .filter(|p| p.shooter == Obj::Unit(i))
            .map(|p| DieAmmo {
                flags: 1,
                who: i32::from(who),
                idx: i32::from(idx),
                total: p.total_time,
                cur: p.cur_time,
            })
            .collect();
        let hold = die_hold_steps(
            u16::try_from(Self::CLOSE_HOLD).expect("0x1e"),
            who,
            idx,
            true,
            Self::NUKE_SPREAD,
            &ammo,
        );
        self.units[i].hold_frames = i32::from(hold);
    }

    /// **`Object::die@00647080`'s tail on a building** (item 4839,
    /// `docs/RECGAME.md` §14.4): the same walk as [`Sim::hold_dead_slot`]'s
    /// for every object `die` closes — `hold_frames = max(hold_frames, 1,
    /// nuke_effect[0x108] + 1 + total_time − cur_time)` over the live rounds
    /// whose `+0x3c`/`+0x40` name it — and a tower or a garrisoned city has
    /// rounds. The type's `+0x1fc` gate is read as set, as for a unit. No
    /// capture is known to reach it: built from the reading.
    pub(crate) fn hold_dead_building(&mut self, b: usize) {
        let (who, idx) = (self.buildings[b].owner, self.buildings[b].index);
        let ammo: Vec<DieAmmo> = self
            .combat
            .projectiles
            .iter()
            .filter(|p| p.shooter == Obj::Building(b))
            .map(|p| DieAmmo {
                flags: 1,
                who: i32::from(who),
                idx: i32::from(idx),
                total: p.total_time,
                cur: p.cur_time,
            })
            .collect();
        let held = u16::try_from(self.buildings[b].hold_frames.clamp(0, 0xffff)).expect("clamped");
        let hold = die_hold_steps(held, who, idx, true, Self::NUKE_SPREAD, &ammo);
        self.buildings[b].hold_frames = i32::from(hold);
    }

    /// **`Object::close@00647160`'s hold**: the last write it makes to an
    /// object that was active, after `Objects::remove`, is
    /// `hold_frames = 0x1e` — on both of its arms, so on every close
    /// (`docs/COMBAT.md` §59.3). `Objects::process_all` takes one off per
    /// frame, and `Objects::find_free` will not hand the number out until
    /// it is zero.
    pub(crate) const CLOSE_HOLD: i32 = 0x1e;

    /// **`nuke_effect +0x108`**, a nuke's spread time in frames:
    /// `Nuke::init@0092c960` writes `0x1e` to it (`92c987`, `0xc0a888`), and
    /// nothing in the simulation writes it again (`Nuke::registration`
    /// exposes it as a tuning variable). `Nuke::do_damage` reads it as the
    /// blast's growth after `+0x104`'s 10 frames, and `Object::die` adds it
    /// to every live round's remaining time when it holds a dead shooter's
    /// number (item 1594, `docs/AI.md` §165).
    pub(crate) const NUKE_SPREAD: i32 = 0x1e;

    /// **`Ammo::inc_time@0067d380`'s first statement**: every frame, a
    /// shot in flight whose shooter's slot is closed bumps the
    /// shooter's `hold_frames` (§42.3). On dead slots only, which is why
    /// the dump prints `hold_frames 0` on every living unit of every
    /// capture — the row `crate::diff::compare` now carries. The death
    /// objects' own bump is [`Self::death_objs_inc_time`], after the walk.
    ///
    /// **The slot's `flags & 1` alone, never `is_on_map`** (item 4680,
    /// `docs/RECGAME.md` §14.4): `67d3c4` is `testb $0x1, 0x8(%eax)` and
    /// `jne` past the `incw 0x32(%eax)`. A shooter that boarded a boat with
    /// its round in the air is live and off the map, and is not bumped:
    /// on run1840's 3112 who=1's Elite Javelineers `1/72` and `1/73` board
    /// `1/112` with rounds in flight, `hold_frames` theirs 0.
    ///
    /// **A building's slot too, and a landed round's** (item 4839,
    /// `docs/RECGAME.md` §14.4): the bump reads `objects[+0x3c][+0x40]`,
    /// whatever kind sits there, and it runs ahead of the `flags & 2` test,
    /// so a round that has landed bumps its shooter until its `+0x24`
    /// reaches 200 and the record is dropped. Row 88's city `2/2032`
    /// (Village, uid 148), closed on 4884, has one of its arrows on the
    /// list at `+0x24` 137 on run1858's packet at 4950 and `+0x32` 93,
    /// where `2/2037` (type 113), closed on the same frame, reads 0. So
    /// theirs' who=2 Village placed on 4952 takes 2037, and ours, with
    /// no bump on a building, took 2032.
    ///
    /// **The frame runs it inside the walk, one round at a time** (item
    /// 4985, `docs/RECGAME.md` §18.3): [`Sim::process_projectiles`] bumps
    /// each round's shooter at its own step. This is that bump alone over
    /// the whole pool, for a test that holds the bump without the flight.
    #[cfg(test)]
    pub(crate) fn hold_frames_tick(&mut self) {
        for k in 0..self.combat.projectiles.len() {
            // A crash round bumps its own plane's slot in its step
            // ([`Sim::process_projectiles`]).
            if self.combat.projectiles[k].crash.is_some() {
                continue;
            }
            self.bump_dead_shooter(self.combat.projectiles[k].shooter);
        }
    }

    /// `Ammo::inc_time`'s `incw 0x32` on its shooter's slot when the
    /// slot's `flags & 1` is clear — a unit's or a building's.
    pub(crate) fn bump_dead_shooter(&mut self, shooter: Obj) {
        if self.slot_live(shooter) {
            return;
        }
        match shooter {
            Obj::Unit(s) => self.units[s].hold_frames += 1,
            Obj::Building(b) => self.buildings[b].hold_frames += 1,
        }
    }

    /// **`DeathObj::inc_time@008d5240`'s first statement**: every frame, a
    /// death object bumps its own object's `hold_frames`, and then ends at
    /// its life ([`Self::cull_deaths`]).
    ///
    /// **After the ammo walk, not before it** (item 3873, `docs/GOLDEN.md`
    /// §156.1): `Objects::inc_time@0065db70` runs every `Ammo::inc_time`
    /// (line 74) and then every live record (line 86), so a ship a round
    /// sinks gets its record's first bump on its own frame. The hold it
    /// keeps while the record lives is then 31, not 30 — run1496's packet
    /// at 1539 reads the dead Carrier `1/18`'s `+0x32` at 2 where the
    /// bump ahead of the walk left 1, and the Jet that ours put into 18 on
    /// tick 1539 takes 41 in theirs.
    pub(crate) fn death_objs_inc_time(&mut self) {
        for k in 0..self.combat.deaths.len() {
            let (who, o) = (self.combat.deaths[k].who, self.combat.deaths[k].o);
            // **One bump a record** (item 3784, `docs/GOLDEN.md` §149.10):
            // `DeathObj::inc_time`'s first statement is on each guy's
            // record, and `process_all` takes one off a frame — so a dead
            // Bombard's four records hold its number long past their cull.
            let bumps = self.combat.deaths[k]
                .figures
                .live(self.frame - self.combat.deaths[k].first_frame);
            // The object in the slot, dead or not: `unit_by_o` finds only
            // the living, and this bump is on the dead (§59).
            if let Some(u) = self.unit_holding(who, o) {
                self.units[u].hold_frames = self.units[u].hold_frames.saturating_add(bumps);
            }
        }
        self.cull_deaths();
    }

    /// **The death object's end** (`DeathObj::inc_time@008d5240`, item
    /// 3205, `docs/GOLDEN.md` §127): its counter, one per call and zero at
    /// `init`, reaches `life`, the record is zeroed and — for a type whose
    /// `blocks_while_dead` kept the disc — `clear_blocking` takes the disc
    /// out of the occupancy index. The bump above has already run, as the
    /// listing's first statement does.
    pub(super) fn cull_deaths(&mut self) {
        let frame = self.frame;
        let mut k = 0;
        while k < self.combat.deaths.len() {
            let d = self.combat.deaths[k];
            let ended = d.life.is_some_and(|l| frame - d.first_frame + 1 >= l);
            if !ended {
                k += 1;
                continue;
            }
            self.combat.deaths.remove(k);
            if let Some(u) = self.unit_holding(d.who, d.o) {
                let blocks = !self.units[u].alive()
                    && self.units[u].ty.is_some_and(|t| {
                        self.tables.unit_types[t].cols.unit_flags
                            & crate::ai::ai_load::uflags::BLOCKS_WHILE_DEAD
                            != 0
                    });
                if blocks && self.units[u].coll_at.is_none() {
                    self.coll_remove(u);
                }
                // `DeathObj::clear_blocking@008d4ac0` ends in
                // `Object::remove_from_world`: the wreck leaves the whole
                // chain of objects (`docs/COLLISION.md` §3.2).
                if blocks {
                    self.object_chain_remove(combat::Obj::Unit(u));
                }
            }
        }
    }
}

/// One live record of `GameAccess::objects`' array as `Object::die@00647080`
/// reads it: the flag byte (`+4`), the shooter pair (`+0x3c` owner, `+0x40`
/// slot) and the two times (`+0x24` current, `+0x28` total).
#[derive(Clone, Copy)]
pub struct DieAmmo {
    pub flags: u8,
    pub who: i32,
    pub idx: i32,
    pub total: i32,
    pub cur: i32,
}

/// **`Object::die@00647080`'s tail** after the `close` it calls through
/// vslot `+0x150` (which leaves `hold`): when the type's `+0x1fc` is set,
/// every record with `flags & 3 != 0` whose shooter pair is this object
/// raises the hold to `nuke + 1 + (total - cur)` (32-bit wrapping, compared
/// signed); the hold is at least 1, and is stored as a short.
pub fn die_hold_steps(
    hold: u16,
    who: u8,
    idx: i16,
    gate: bool,
    nuke: i32,
    ammo: &[DieAmmo],
) -> u16 {
    let mut v: i32 = 1;
    if gate {
        for a in ammo {
            if a.flags & 3 != 0 && a.idx == i32::from(idx) && a.who == i32::from(who) {
                let t = nuke
                    .wrapping_add(1)
                    .wrapping_add(a.total.wrapping_sub(a.cur));
                v = v.max(t);
            }
        }
    }
    v = v.max(i32::from(hold));
    v as u16
}
