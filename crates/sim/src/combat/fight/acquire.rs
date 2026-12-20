//! Acquisition: `target_opportunity`, the melee and nearby target searches (`Build::find_target`) and `compare_target` (STRUCTURE §5, move 7).

use super::*;

impl Sim {
    /// A dead object is dropped from ammo in flight — what `close` does
    /// through `hold_frames` and `valid_target`.
    ///
    /// **Nor is a building's target** (item 1131): `Build::process`
    /// runs `do_attack` every frame `attack_ox`/`attack_whom` are set,
    /// and `do_attack`'s own `find_target` or `valid_target` replaces a
    /// dead one. run404's Radar `1/2007` still prints `attack_ox 6` on
    /// block 1007, after `0/6` was shot down on 1006, and fires at `0/7`
    /// on tick 1007; clearing it here left `do_attack` waiting for its
    /// 32-frame phase.
    ///
    /// **A unit's attack target is not dropped here, and that is the
    /// original's own behaviour** (item 502, `docs/COMBAT.md` §43.3).
    /// `Unit::do_attack@005f1b80` reads the target off the *order* — an
    /// `AttackOrder` **is** a `TargetOrder` — and nothing in the
    /// executable walks the object list clearing it when something dies.
    /// The order keeps `ox`/`whom`/`uid` where they are and
    /// `Object::valid_target` finds out at the next use, which is behind
    /// `Unit::fight`'s reload gate. run112's three bowmen carry the dead
    /// `1/8` on their `ATTACKORDER` from the block after it dies (684) to
    /// the block their reload opens (696), twelve frames — and that hold
    /// is what puts all three into `fight` on **one** frame, which is
    /// chapter two's word at 695.
    ///
    /// The same shape as item 463 one field along: `mandatory` outlives
    /// its target too. `Unit::do_attack@005f1b80` reads it off
    /// `TargetOrder +0x1c`, and run100's block 10233 still prints
    /// `ox 2004 whom 0 uid 4 mandatory 1` on `1/27` two blocks after the
    /// building `0/2004` left the dump. Clearing that sent a HOLD_FIRE
    /// raider into [`crate::Sim::do_attack`]'s stance arm, which returns,
    /// so the order it should have dropped stood for ever.
    ///
    /// A round's record keeps the pair it was aimed at
    /// ([`combat::Projectile::left`], item 4404): `forget` reads the
    /// object's `(o, who)` before it lets go.
    pub(crate) fn forget(&mut self, dead: Obj) {
        let pair = self.obj_o_who(dead);
        for p in &mut self.combat.projectiles {
            if p.target == Some(dead) {
                p.target = None;
                p.left = Some(pair);
            }
        }
    }

    /// `Unit::target_opportunity` (§12.4), reduced to the retaliation: a
    /// combat unit with no target, not holding fire, attacks whoever hit it;
    /// a non-combatant does nothing (it would flee).
    ///
    /// **The hit is answered by the victim's captain, never by the figure
    /// that took it.** `Unit::target_opportunity@005fffc0` opens with a
    /// `while (true)` whose body ends
    ///
    /// ```text
    ///     if (is_captain(this)) break;           // (ushort)o_up >> 15
    ///     param_3 = 0;
    ///     this = objects[who][this->o_up]->get_unit();
    /// ```
    ///
    /// — so every test below it, and the `add_attack_order` at its foot,
    /// runs on the head of the squad. `docs/COMBAT.md` §18.2 has the frame
    /// that measures it: the golden record's `1/6` strikes `0/7` on 616 and
    /// it is **`0/6`**, `0/7`'s captain, that carries the ATTACKORDER at the
    /// end of that frame, with `0/7` and `0/8` taking theirs a frame later.
    ///
    /// The loop's other arm, taken at each level of the captain walk — a
    /// group member whose type is *not* combat-role (`type +0x2c8 &
    /// 0x10000`) forwards to `Group::target_opportunity` — is built
    /// (item 1403, `docs/GOLDEN.md` §58): see [`Sim::target_opportunity_in`].
    pub(super) fn target_opportunity(&mut self, victim: usize, attacker: Obj, _frame: i64) {
        self.target_opportunity_in(victim, attacker, false);
    }

    /// [`Sim::target_opportunity`] with the original's `param_3`: `true`
    /// when `Group::target_opportunity` is the caller, which skips the
    /// group arm below (`005fffc0`'s `param_3 == 0` test).
    pub(crate) fn target_opportunity_in(&mut self, victim: usize, attacker: Obj, from_group: bool) {
        if std::env::var("RON_PROBE_5426").is_ok()
            && self.units[victim].owner == 4
            && self.units[victim].index == 42
            && (14300..=14320).contains(&self.frame)
        {
            eprintln!(
                "PROBE5426 f{} TOPP victim 4/42 attacker {:?} from_group {} action {:?}",
                self.frame, attacker, from_group, self.action_of(victim).map(|k| self.units[victim].orders[k].index())
            );
        }
        // **The head** (`5fffe1`..`60010b`): the diplomacy gate, the group arm
        // and the captain walk, `valid_target` and the hold-fire return, as
        // [`crate::orders::topp::target_opportunity_head`] over [`crate::orders::topp::SimTopp`]
        // (item 3348, swept). The gate and the group arm run at each level of
        // the walk, and `param_3` is zero from the second level on.
        let responder = match crate::orders::topp::target_opportunity_head(
            &mut crate::orders::topp::SimTopp { sim: self },
            victim,
            attacker,
            from_group,
        ) {
            crate::orders::topp::Head::Go(u) => u,
            _ => return,
        };
        let me = Obj::Unit(responder);
        let st = self.units[responder].combat;
        // `UnitData::is_fleeing@0046efa0` — `order_type() == FLEE_TO`
        // (`docs/ORDERS.md` §1.3). A unit already running does not answer
        // the hit again, and the test sits **above** everything below it
        // (`6002cf`).
        let front = self.units[responder].orders.front().copied();
        self.mark_contact(responder, attacker, front);
        if self.is_fleeing(responder) {
            return;
        }
        // **`param_3 = update_action(this)`** (`Unit::target_opportunity@005fffc0`,
        // `LAB_006002cf`, the decompile's line 138), the first thing past the
        // `is_fleeing` return and ahead of every gate below: a hit on a unit
        // that has not fled rewrites its `orders_x/y` and `dest_angle` from
        // where it stands and which way it faces *now*. Chapter 103's `0/10`
        // is struck on 935 after its own step snapped it a cell on and
        // turned it; the dump's `orders_y` 16008 and `dest_angle`
        // 1181417472 are this call's, not the step's start (`docs/GOLDEN.md`
        // §140). The air orders (`STRAFE`, `AIR_PATROL`, `AIR_ATTACK_GROUND`)
        // return above it in the original.
        if !front.is_some_and(|o| {
            matches!(
                o.body,
                crate::orders::Body::Strafe(_)
                    | crate::orders::Body::AirPatrol(_)
                    | crate::orders::Body::AirAttackGround(_)
            )
        }) {
            self.update_action(responder);
        }
        // A held attack that yields is killed and the arm ends in `goto
        // LAB_00600877` (`6004e7`..), **past** the flee arm and the on-duty
        // gate below: a decoy with no post, whose attack on a building
        // `Group::target_opportunity` overrides, takes the new target
        // (run954's `1/77` on 12155, item 3306).
        // The pair tested is `update_action`'s order's `+8`/`+0xc`
        // (`target_opportunity:138`–`:148`), never the unit's copy (item
        // 4797, `docs/RECGAME.md` §13.3).
        let held = self.action_attack_pair(responder);
        // **A cleared pair yields too** (item 4978, `docs/RECGAME.md` §17.4):
        // an attack whose `ox`/`whom` the uid test wrote −1 answers
        // `is_attack` (`:140`), misses the held-target block (`:148`, `-1 <
        // ox && -1 < whom`) and falls to `LAB_006004e7`.
        let cleared = held.is_none()
            && self.action_of(responder).is_some_and(|k| {
                matches!(
                    self.units[responder].orders[k].body,
                    crate::orders::Body::Attack(a) if a.target.is_none()
                )
            });
        let displaced = if held.is_some() || cleared {
            let Some(attack) = self.take_yielding_attack(responder, attacker) else {
                return;
            };
            Some(attack)
        } else {
            None
        };
        let yielded = displaced.is_some();
        if !yielded && self.counter_craft(responder, attacker, front) {
            return;
        }
        // **The flee arm** (`docs/COMBAT.md` §34), and it is reached only
        // with `local_c == 0` — the front order is not one of the seven
        // move kinds (`6002a0`'s `is_move(order_type())`).
        if !yielded
            && !front.is_some_and(|o| crate::orders::index::is_move_family(o.index()))
            && self.flee_from(responder, attacker)
        {
            return;
        }
        // **A busy unit that is not on duty does not answer the hit**
        // (item 1040, `docs/COMBAT.md` §70): every way past the flee arm
        // reaches `600863`, `call on_duty@005fff70; jne 600877`, then
        // `cmp %eax, -0x1c(%ebp)` — the front order's type, `local_20`,
        // stored at `600150` — `jne 600b16`, the return. So a unit with
        // any order retaliates only if it is on duty. The one way round it
        // is the action-is-an-attack arm (`600516`, `jmp 600877`), which
        // this crate carries as `yielded` above (a cleared attack yields
        // too, item 4978).
        //
        // **A ground attack is not that arm** (item 5037, `docs/RECGAME.md`
        // §24.2): the arm's test is the action's vslot `+0x18` (`6002f4`),
        // and `AttackGroundOrder::vftable@00b49f1c`'s `+0x18` is the thunk
        // `0048384b`, `sub ecx,[ecx-4]; jmp 0041bff0` — `xor eax,eax; ret`.
        // So an `ATTACK_GROUND` action falls to this gate as any order
        // does. Row 131's who=2 `2/108` (type 273) under its
        // `ATTACK_GROUND`, struck on 4469, adds no `ATTACK` in theirs.
        if !yielded && front.is_some() && !self.on_duty(responder) {
            return;
        }
        // `LAB_00600877`'s own gate — `type->attack != 0`, the base column.
        // The `obj_masks & CIVILIAN && max_range == 0` test that used to
        // stand here was this crate's **stand-in for the flee arm above**
        // and has no counterpart in the original's tail; with the arm in,
        // it would swallow the retaliation of an armed civilian that is
        // neither a worker nor idle.
        if self.profile(me).attack == 0 {
            return;
        }
        // **An action order holds a human's unit** (`LAB_00600877`,
        // `docs/COMBAT.md` §63.4): the attack is added only when the
        // action (`update_action`) is null or not flagged `ACTION`, when
        // the unit carries `unit_masks & 0x40000` ([`Sim::ai_driven`]),
        // or when the action is an `ATTACK_TO`, a `0x15` or a patrol
        // (vslot `+0x34`). A player's guard under its `GUARD` never
        // answers the hit: chapter eleven's `0/6` on 1091.
        if !self.ai_driven(self.units[responder].owner)
            && let Some(k) = self.action_of(responder)
        {
            let o = self.units[responder].orders[k];
            let free = matches!(o.index(), crate::orders::index::ATTACK_TO | 0x15)
                || matches!(o.body, crate::orders::Body::Patrol(_));
            if o.has(crate::orders::flag::ACTION) && !free {
                return;
            }
        }
        if self.order_type(responder) == crate::orders::index::NONE
            && self.step_away_from_sea(responder, attacker)
        {
            return;
        }
        // A defensive responder replaces its yielded attack and copies the
        // old defensive post to the new order (COMBAT §63.4, run1844) —
        // **only when the yield left no order** (item 4757, `docs/RECGAME.md`
        // §13.2): `LAB_00600877` asks `UnitData::order_type() == NONE` before
        // the `QUEUE_NEW` arm, and a list with an order left takes
        // `QUEUE_FIRST` (stance not HoldFire), which keeps the rest and its
        // path. run1847's 5499: who=1's `1/121` (TI 209) and `1/163` (TI
        // 171), defensive, yield their attacks to the barge `2/209` and keep
        // their `ATTACK_TO`s under the new attack in theirs, where `New`'s
        // `close_orders` killed them and their mirror hand-back flipped
        // `unit_masks & 2` (8720398 ours, 8720396 theirs).
        if st.stance == Stance::Defensive
            && self.order_type(responder) == crate::orders::index::NONE
            && let Some(old) = displaced
        {
            self.add_attack_order(
                responder,
                attacker,
                crate::orders::QueuePos::New,
                false,
                false,
            );
            if old.defensive
                && let Some(post) = old.def
                && let Some(crate::orders::Body::Attack(new)) = self.units[responder]
                    .orders
                    .front_mut()
                    .map(|o| &mut o.body)
            {
                new.def = Some(post);
            }
        } else if st.stance != Stance::HoldFire {
            // **The tail's last line** (`005fffc0:469`–`:472`): past the
            // `NONE` arm, `if (get_combat_stance() != 5) add_attack_order(
            // ox, who, QUEUE_FIRST, 0, 0)` — and nothing asks whether the
            // list already holds an attack. `Unit::add_attack_order@005e5410`
            // has no such test either: it builds the order (`new_ord` 1 at
            // `+0x20`) and links it in front. This crate only re-aimed a
            // unit holding an attack anywhere in its list, a stand-in from
            // the first reading (item 5037, `docs/RECGAME.md` §24.2): row
            // 131's who=1 Assault Infantry `1/100` (TI 104) on 4241, an
            // `ATTACK_TO` over sixteen more and an `ATTACK` on `2/29`, struck
            // by `2/76`, pushes an `ATTACK` on `2/76` in theirs (`orders.count`
            // 19 against 18).
            self.add_attack_order(
                responder,
                attacker,
                crate::orders::QueuePos::First,
                false,
                false,
            );
        }
    }

    /// **The step-away from a sea attacker** (`Unit::target_opportunity@005fffc0`,
    /// `LAB_00600877`, the listing `6008d3`..`600a8f`; item 4832,
    /// `docs/RECGAME.md` §13.2). Past the tail's two gates, a responder with
    /// no order (the caller's `order_type() == NONE`) that cannot hit back
    /// walks away instead of attacking when all four hold:
    ///
    /// 1. its `max_range()` (vslot `+0x130`) is below the attacker's;
    /// 2. the attacker's type is sea (`+0x218 == 1`);
    /// 3. its own type is land (`+0x218 == 0`);
    /// 4. `find_attack_pos(this, o, who, 1, &x, &y, 1)` returns 0 — asked
    ///    first, because a melee asker's `find_melee_pos` writes the `+5`
    ///    to the target's `full` on its way out.
    ///
    /// Then `UnitType::find_nearby_spot(x, y, 0x600, −1, 0, find_angle(away
    /// from the attacker), FILTER_NOT_ME, o, who, 0, …)` round its own point
    /// (the return unread, so a failed sweep keeps the point), the squad
    /// `Group::add`ed and `push_group(who, g, 1)`, and the group's
    /// `action_move_to(x, y, QUEUE_FIRST, 0, 0, MOVE_TO, 0, −1, −1, 0)`.
    /// run1790's 6332: who=2's Phalanx squad `120`/`168`/`169` (TI 133,
    /// land), struck on the shore by the Dromon `1/154` (TI 324, sea), is
    /// group 131 on a `MOVE_TO`, where this crate added an `ATTACK`.
    ///
    /// A building attacker is not taken: what a `BuildData` holds at
    /// `+0x218` is not read (SEAM).
    pub(super) fn step_away_from_sea(&mut self, r: usize, attacker: Obj) -> bool {
        use crate::territory::attrition::Domain;
        let Obj::Unit(a) = attacker else {
            return false;
        };
        if self.max_range_of(Obj::Unit(r)) >= self.max_range_of(attacker)
            || self.units[a].kind.domain != Domain::Sea
            || self.units[r].kind.domain != Domain::Land
        {
            return false;
        }
        let here = self.units[r].pos;
        // `find_attack_pos(this, o, who, 1, &x, &y, 1)`: the last `1` is
        // `nocoll` (item 5190, `docs/RECGAME.md` §74).
        if self
            .find_attack_pos_nocoll(r, attacker, here, super::SITE_ATTACK_POS_OPPORTUNITY)
            .is_some()
            || !self.attack_pos_refused(r, attacker)
        {
            return false;
        }
        let there = self.units[a].pos;
        let away = crate::movement::find_angle(here.x - there.x, here.y - there.y);
        let spot = self.units[r]
            .ty
            .and_then(|ty| self.find_nearby_spot_type_for(ty, r, here, 0x600, -1, away))
            .unwrap_or(here);
        let mut g = crate::groups::group::Group::stack(self.units[r].owner);
        self.group_add(&mut g, r);
        self.push_group(&mut g, true);
        self.group_action_move_to(
            &g,
            spot,
            crate::orders::QueuePos::First,
            false,
            crate::movement::Angle(0),
            crate::orders::MoveKind::MoveTo,
            false,
        );
        true
    }

    /// `Group::target_opportunity@007107d0` for a hit its member `asker`
    /// took (`param_4 == 0`): a 15-frame cooldown on the group (`+0x38`,
    /// `think_frame`, `frame − last > 0xe`), then every member that is
    /// alive, on the map, a captain and combat-role takes **one of three
    /// arms** (`7108c8`..`710a69`, `docs/GOLDEN.md` §61):
    ///
    /// 1. the asker's own squad captain — `Unit::target_opportunity(member,
    ///    o, who, 1)`, no test on its orders (`71092e`..`710946`);
    /// 2. a member whose `get_action` is absent or whose action's vslot
    ///    `+0x10` (`get_type`) reads 0 (`NONE`), and whose `order_type` is
    ///    `NONE`, `ATTACK_TO` or `GROUP_ATTACK_TO` (`710950`..`710989`) —
    ///    its **own** `find_melee_target(member, min(dist(member, attacker)
    ///    + 0xc0, unit_respond_range × 0x240), NULL, 0, 1, 0)`, the order it
    ///    adds ([`Sim::find_melee_target_added_in`]);
    /// 3. any other — `Unit::target_opportunity(member, o, who, 1)` again.
    ///
    /// `from_think` is `param_4 == 1`, `Unit::think_attack`'s tail
    /// (`005f5da6`..): arm 1 never applies there.
    pub(crate) fn group_target_opportunity(
        &mut self,
        seat: crate::groups::group::Seat,
        attacker: Obj,
        asker: usize,
        from_think: bool,
    ) {
        let frame = self.frame;
        let probe = std::env::var("RON_PROBE_5426").is_ok()
            && self.units[asker].owner == 4
            && (14300..=14320).contains(&frame);
        if probe {
            let (ow, oi) = match attacker {
                Obj::Unit(i) => (self.units[i].owner, self.units[i].index),
                Obj::Building(b) => (self.buildings[b].owner, self.buildings[b].index),
            };
            let (_, st) = self.seat_parts(seat);
            let stamp = st.opportunity;
            let list: Vec<String> = self.seat_list(seat).iter().map(|&m| format!("{}", self.units[m].index)).collect();
            eprintln!(
                "PROBE5426 f{} GTO asker 4/{} target {}/{} from_think {} stamp {} members {:?}",
                frame, self.units[asker].index, ow, oi, from_think, stamp, list
            );
        }
        {
            let (_, st) = self.seat_parts(seat);
            if frame - st.opportunity <= 0xe {
                return;
            }
            st.opportunity = frame;
        }
        let asker_captain = self.squad_captain(asker);
        // **The walk is over the live array, by index** (item 4853,
        // `docs/RECGAME.md` §7.1): `710880` reads `+0x8cc[local_18]` and
        // `710a69` re-reads the count `+0xc` on every pass, so a member's
        // own search that prunes the group (`find_nearby_target`'s
        // `Group::normalize`, [`Sim::nearby_normalize`]) slides the later
        // members under the index, and the one that slides onto the
        // current slot is never asked. The 2017 sample's tick 17341
        // (run1857b's packet): `2/42`'s find prunes the dead `2/103` from
        // slot 10 of group 128, `2/87` slides from slot 18 to 17, and
        // theirs asks `2/99` next; a snapshot asked `2/87` too.
        let mut i = 0;
        while let Some(&m) = self.seat_list(seat).get(i) {
            i += 1;
            if self.units[m].alive()
                && self.units[m].on_map
                && self.units[m].captain
                && self.profile(Obj::Unit(m)).combat_role
            {
                if !from_think && m == asker_captain {
                    self.target_opportunity_in(m, attacker, true);
                    continue;
                }
                let no_action = self
                    .action_of(m)
                    .is_none_or(|k| self.units[m].orders[k].index() == crate::orders::index::NONE);
                if no_action
                    && matches!(
                        self.order_type(m),
                        crate::orders::index::NONE
                            | crate::orders::index::ATTACK_TO
                            | crate::orders::index::GROUP_ATTACK_TO
                    )
                {
                    let here = self.units[m].pos;
                    let there = self.pos_of(attacker);
                    let d = crate::world::vector_dist(
                        (here.x - there.x).abs(),
                        (here.y - there.y).abs(),
                    );
                    let range = (d + 0xc0).min(self.tables.tuning.unit_respond_range * 0x240);
                    self.find_melee_target_added_in(m, range);
                } else {
                    self.target_opportunity_in(m, attacker, true);
                }
            }
        }
    }

    /// **`Unit::target_opportunity@005fffc0`'s attack-action arm**
    /// (`600118`..`6004e7`, `docs/GOLDEN.md` §123): a unit whose action is an
    /// ATTACK on someone else drops it for the new attacker unless the
    /// order is mandatory, the held target is a combat-role unit, the new
    /// attacker is a building, the stance is Raid or Raze, or — when the
    /// held target is a unit and the attacker's type has an attack at all
    /// — the held target is in range or the attacker is not; a held
    /// building yields without the range tests (item 3306). Returns
    /// whether the old order is killed and
    /// the retaliation goes on to the tail.
    ///
    /// The anti-siege shield (`has_objmask(0x840002)`) is built since item
    /// 4619: it keeps a siege target from a non-siege unit attacker, and
    /// sends a shielded unit's held building through the range tests.
    ///
    /// Returns the old attack so its defensive post survives the replacement.
    pub(super) fn take_yielding_attack(
        &mut self,
        u: usize,
        attacker: Obj,
    ) -> Option<crate::orders::AttackOrder> {
        let k = self.action_of(u)?;
        let crate::orders::Body::Attack(attack) = self.units[u].orders[k].body else {
            return None;
        };
        // **A cleared pair** (`ox`/`whom` −1, the uid test's, item 4978):
        // `:148`'s block is skipped whole — the mandatory, shield, stance
        // and range tests are all inside it — and `LAB_006004e7` kills the
        // order. Row 98's Churchill `1/36` on run1921's 9763 takes `2/98`
        // with a fresh order, `in_range 0`, `ever_in_range 0`, `new_ord 1`.
        let Some((ox, whom, _)) = attack.target else {
            self.repath(u);
            self.kill_current_order(u);
            return Some(attack);
        };
        // The action order's pair and `+0x1c` (`:145`, `:149`; item 4797).
        let (ao, aw, _) = self.attack_target_id(attacker);
        if (ox, whom) == (ao, aw) || attack.mandatory {
            return None;
        }
        let held = self.object_holding(whom, ox)?;
        let me = Obj::Unit(u);
        // **The anti-siege shield** (`005fffc0:150`–`:166`, the listing's
        // `600340`..`6003c4`; item 4619, `docs/RECGAME.md` §14.2): a unit
        // with any of `0x840002` keeps its target only when that target's
        // type is siege (vslot `+0x10c`, `ObjectTypeData::is_siege`) and the
        // new attacker is neither siege nor a building (vslot `+0x20`). Every
        // other attacker goes on to the tests below. This crate refused on
        // the mask alone. Row 28's Bazookas (`TypeIndex` 139, land) carry
        // it: on 3955 `1/25`'s `think_attack` hands group 66 the Special
        // Forces `0/0`, and theirs' five members yield their chase of the
        // Citizen `0/7` (run1816's packet: `repath` from `+0x54d`,
        // `kill_current_order` from `+0x556`).
        let shield = crate::combat::mask::SIEGE
            | crate::combat::mask::BOMBARD
            | crate::combat::mask::EXPLOSIVE;
        let shielded = self.profile(me).has(shield);
        if shielded
            && !self.profile(attacker).siege
            && !matches!(attacker, Obj::Building(_))
            && self.profile(held).siege
        {
            return None;
        }
        if matches!(held, Obj::Unit(_)) && self.profile(held).combat_role {
            return None;
        }
        if matches!(attacker, Obj::Building(_)) {
            return None;
        }
        if matches!(self.units[u].combat.stance, Stance::Raid | Stance::Raze) {
            return None;
        }
        // **A held target that is not a unit yields at once**
        // (`target_opportunity@005fffc0:202`–`:209`, the listing's
        // `LAB_006004e7`): when the held object's vslot `+0x18` answers 0
        // and the unit has none of `0x840002`, the two range tests below
        // are never asked. A guard striking the human's city in range drops
        // it for a Citizen its group names: run954's `1/25`, `1/48` and
        // `1/51` on 12155, handed `0/5` by decoy `1/88`'s
        // `Group::target_opportunity` (item 3306, `docs/AI.md` §262).
        //
        // **A shielded unit's held building takes the range tests**
        // (`600440`..`600465`, item 4619): the jump to `LAB_006004e7` is
        // taken only when `has_objmask(0x840002)` answers 0, so a unit with
        // the mask falls through to the two tests below for a building too.
        //
        // **Both tests ask the slot, never the health** (item 4991,
        // `docs/RECGAME.md` §17.4): `:212`–`:226` call
        // `ObjectData::is_in_range@006486b0`, whose head reads the held
        // object's `flags & 1` alone. Row 98's Howitzer `1/123` (TI 271)
        // holds who=2's unfinished `2/2072` (`construct_hits` 19, `damage`
        // 180, health −161 here) in reach on 9936 and keeps it when the
        // Bazooka `2/68` strikes; the health-gated form yielded it.
        if (matches!(held, Obj::Unit(_)) || shielded)
            && self.profile(attacker).attack != 0
            && (self.is_in_range_struck(me, held) || !self.is_in_range_struck(me, attacker))
        {
            return None;
        }
        self.repath(u);
        self.kill_current_order(u);
        Some(attack)
    }

    /// **`find_melee_target@005ff9c0`'s stance refusal is an off-duty
    /// unit's** (item 5221, `docs/RECGAME.md` §99): `get_combat_stance() >
    /// 4` (`HOLD_FIRE`) answers −1 at `LAB_005ffbb2`, which a call whose
    /// `param_3` (`cavarch`) is 0 reaches only when [`Sim::on_duty`]
    /// answers 0 (`LAB_005ffba3`, `:92`–`93`, for a captain and for a
    /// follower whose captain's target fails alike). The cavalry archer's
    /// own call goes to the refusal straight. So a unit holding fire still
    /// searches while its activity is an `ATTACK_TO`, a patrol or a guard:
    /// row 123's who 5 Arquebusiers `5/48` (`TypeIndex` 98, land), stance
    /// 5 on both sides, took its army's `ATTACK_TO` on its first idle
    /// think on 21912 and, in theirs, the Citizen `2/20` above it.
    pub(crate) fn melee_search_held(&self, i: usize, cavarch: bool) -> bool {
        self.units[i].combat.stance == Stance::HoldFire && (cavarch || !self.on_duty(i))
    }

    /// **`Unit::on_duty@005fff70`**: a combat-role type (`+0x2c8 &
    /// 0x10000`) whose activity is an `ATTACK_TO`, a `PATROL` (5), a
    /// `GUARD`, a `GROUP_ATTACK_TO` or a `GROUP_PATROL` (2, 5, `0xc`,
    /// `0x15`, `0x16`, in the function's own order).
    ///
    /// The activity is `UnitData::get_activity@00608370`'s: the first
    /// order that is neither a move nor an attack (vslot `+0x1c`,
    /// [`crate::orders::Order::is_move_attack`]), and when every order is
    /// one, the last, answered only if it is an `ATTACK_TO` or a `0x15`.
    /// **A ground attack is the activity** (item 5037, `docs/RECGAME.md`
    /// §24.2): row 131's who=2 Rocket Artillery `2/108` (TI 273), struck by
    /// `1/137` on 4469 with an `ATTACK_GROUND` over its army's
    /// `GROUP_ATTACK_TO`, is off duty in theirs and adds no `ATTACK`.
    pub(crate) fn on_duty(&self, u: usize) -> bool {
        use crate::orders::index;
        if !self.profile(Obj::Unit(u)).combat_role {
            return false;
        }
        let orders = &self.units[u].orders;
        let activity = match orders.iter().find(|o| !o.is_move_attack()) {
            Some(o) => Some(o.index()),
            None => orders
                .back()
                .map(crate::orders::Order::index)
                .filter(|&k| k == index::ATTACK_TO || k == index::GROUP_ATTACK_TO),
        };
        matches!(
            activity,
            Some(
                index::ATTACK_TO | 5 | index::GUARD | index::GROUP_ATTACK_TO | index::GROUP_PATROL
            )
        )
    }

    /// **Struck while moving in contact** — `Unit::target_opportunity@005fffc0`,
    /// `600175`..`6002c8`, after the head and ahead of `is_fleeing`
    /// (`docs/AI.md` §309). The responder's front order is a move
    /// (`is_move@0046f050` of `order_type()`), the attacker is a unit
    /// (vslot `+0x18`), and `vector_dist` between them is inside the two
    /// types' `big_radius` (`+0x244`) summed: then `unit_masks |= 0x10`
    /// ([`crate::Unit::contact`]) — unless the responder's action is an
    /// `ATTACK` (`action_type@0060a850 == 10`) whose target (the
    /// `update_action` record's `+8`/`+0xc`) is inside twice that sum
    /// (`6002c6`, `jle`). The listing is the reading: the decompile's
    /// `is_move(unaff_EDI)` takes `order_type`'s answer in `ecx`
    /// (`600175`), and both distances are `vector_dist(|dx|, |dy|)` from
    /// the responder (`600211`, `6002b9`).
    pub(super) fn mark_contact(
        &mut self,
        u: usize,
        attacker: Obj,
        front: Option<crate::orders::Order>,
    ) {
        let Obj::Unit(a) = attacker else {
            return;
        };
        if !front.is_some_and(|o| crate::orders::index::is_move_family(o.index())) {
            return;
        }
        let at = self.units[u].pos;
        let reach = |p: crate::Pos| crate::world::vector_dist(at.x - p.x, at.y - p.y);
        let r = self
            .profile(Obj::Unit(u))
            .big_radius
            .wrapping_add(self.profile(attacker).big_radius);
        if reach(self.units[a].pos) > r {
            return;
        }
        if let Some(k) = self.action_of(u)
            && self.units[u].orders[k].index() == crate::orders::index::ATTACK
            && let Some(t) = self.action_attack_target(u).and_then(|(t, _)| t)
            && reach(self.pos_of(t)) <= r.wrapping_mul(2)
        {
            return;
        }
        self.units[u].contact = true;
    }

    /// `Unit::target_opportunity`'s **flee arm** — `6006f0`..`60085b`, the
    /// answer a non-combatant gives to being hit (`docs/COMBAT.md` §34).
    ///
    /// Returns whether it fired; the caller's retaliation is the `else`.
    ///
    /// The gate, in the listing's own order:
    ///
    /// ```text
    ///   ((has_objmask(CIVILIAN) && type->max_range == 0)
    ///        || type->attack == 0 || local_8)
    ///   && (is_worker(this) || is_idle(this))
    ///   && ((type->unit_flags & 4) == 0
    ///        || (!is_packing() && (unit_masks & 0x80000)))
    ///   && (!is_hero() || (unit_masks & 0xa000) == 0)
    /// ```
    ///
    /// then the radius — `0x600` for anything that is neither a hero nor
    /// a supply unit, and for those `0x180` when the attacker is a unit
    /// that answers vslot `+0x130` and `0x300` otherwise — and
    ///
    /// ```text
    ///   find_nearby_spot(type, x, y, &ox, &oy, radius, -1, 0,
    ///                    find_angle(x - ax, y - ay), FILTER_NOT_ME, o, who, …)
    ///   add_move_order(this, ox, oy, FLEE_TO, 0, QUEUE_FIRST, 0, …)
    /// ```
    ///
    /// **The bearing's arguments are the listing's, not the decompiler's**
    /// — Ghidra prints `find_angle(unaff_EDI, unaff_ESI)`. `6007e8`..
    /// `6007f2` builds `ecx = this->x − attacker->x` and
    /// `edx = this->y − attacker->y` and calls `0x92d130` fastcall, so the
    /// sweep's base bearing is **directly away from whoever hit it**.
    ///
    /// `find_nearby_spot` leaves its out-pair at the input point when it
    /// finds nothing (`docs/ORDERS.md` §10), so a failed sweep still
    /// issues a `FLEE_TO` — to where the unit already stands.
    ///
    /// **The hero and supply rings** (item 4005, `docs/COMBAT.md` §34.2,
    /// `6006e2`–`600785`): a hero (`+0xc4`, `unit_flags2 & 0x20`) or a
    /// supply unit (`+0xcc`, `& 0x40`) asks the attacker's vslot `+0x20`
    /// — the folded `Window::get_button` on a unit, answering 0, and
    /// `Buffer::is_pending_load` on a building — and then its `+0x130`,
    /// `max_range`: `0x180` from a unit that shoots, `0x300` from a
    /// building or a unit that does not. A hero in an Ambush or on a
    /// Forced March (`unit_masks & 0xa000`) does not flee at all.
    ///
    /// **The packer arm and its latch** (item 4860, `docs/RECGAME.md`
    /// §14.4; `600110`..`600130`, `60072c`..`600745`). A type that packs
    /// (`+0x2b8 & 4`) flees only when it is not packing (`is_packing`, the
    /// current order a pack cast) and is packed (`unit_masks & 0x80000`).
    /// The latch `local_8`, set at the head when the type packs,
    /// `get_packer_stance()` (vslot `+0x100`) is `PACKER_NEVER` and the
    /// unit is packed or packing, stands in for the `attack == 0` term, so
    /// an armed packer that will not unpack runs like a civilian. row 88's
    /// 5769 (run1808): who=1's fishing boat `1/63` (TI 317, `FISHERMEN`,
    /// sea, packed, its unpack refused that frame) is hit orderless and
    /// takes `FLEE_TO (15960, 3912)` in theirs, where this crate refused
    /// every packer.
    /// **The counter-craft arms** — `Unit::target_opportunity@005fffc0`,
    /// `60051b`..`60061e`, between the action block and the flee arm
    /// (`docs/AI.md` §366.2, item 3739). Returns whether the hit was
    /// answered here.
    ///
    /// ```text
    ///   action a cast (order type 0xe):                       return
    ///       spell 0x280, and the attacker's who AND o both differ
    ///       from the cast's target's:   spell_time /= 2 (signed short)
    ///   the front order a move (-0x8(%ebp), 600190):          go on
    ///   no action:
    ///     is(SPY):  a land unit attacker, Bribe's can_pay_cost,
    ///               is_valid_target, mana 0 or <= mana_left     -> 0x275
    ///     is(COMMANDO): the same with Sabotage                  -> 0x280
    ///     add_cast_order(who, o, my x, my y, spell, QUEUE_NEW, 1); return
    /// ```
    ///
    /// The halving needs both to differ (`600547`, `600550`: either equal
    /// jumps to the return), not either. A craft whose test fails falls
    /// through to the next, then to the flee arm.
    ///
    /// SEAM: `can_pay_cost` (vslot `+0x84` of `types[spell]`) is taken as
    /// yes: both crafts' shipped `COST` is empty.
    pub(super) fn counter_craft(
        &mut self,
        u: usize,
        attacker: Obj,
        front: Option<crate::orders::Order>,
    ) -> bool {
        use crate::orders::Body;
        let action = self.action_of(u).map(|k| self.units[u].orders[k]);
        if let Some(Body::Cast(c)) = action.map(|o| o.body) {
            if c.spell == 0x280 {
                let differs = match c.target {
                    Some(t) => {
                        self.owner_of(t) != self.owner_of(attacker)
                            && self.obj_number(t) != self.obj_number(attacker)
                    }
                    None => true,
                };
                if differs {
                    self.units[u].spell_time /= 2;
                }
            }
            return true;
        }
        if action.is_some()
            || front.is_some_and(|o| crate::orders::index::is_move_family(o.index()))
        {
            return false;
        }
        let Obj::Unit(v) = attacker else {
            return false;
        };
        if self.unit_domain_of(v) != crate::territory::attrition::Domain::Land {
            return false;
        }
        let who = self.units[u].owner;
        for (line, s) in [
            (crate::units::think::scout::SPY, crate::orders::spell::BRIBE),
            (COMMANDO, 0x280),
        ] {
            if !self.unit_line_is(u, line) {
                continue;
            }
            let Some(d) = self.spell(s) else {
                continue;
            };
            if !self.spell_valid_target(s, who, attacker)
                || (d.mana != 0 && d.mana > self.mana_left(u))
            {
                continue;
            }
            let at = self.units[u].pos;
            self.add_cast_order_on(u, s, Some(attacker), at, crate::orders::QueuePos::New, true);
            return true;
        }
        false
    }

    /// `UnitData::get_packer_stance@00610970() == PACKER_NEVER` (1): the
    /// unit's `stance` byte, sign-extended, when its stance type is
    /// `STANCE_PACKER`, and `PACKER_NEVER` otherwise
    /// ([`crate::units::stance::get_stance`]).
    fn packer_never(&self, u: usize) -> bool {
        let holds = self.unit_stance_type(u) == crate::groups::group::StanceType::Packer;
        crate::units::stance::get_stance(
            holds,
            self.units[u].stance,
            crate::units::stance::StanceType::Packer,
        ) == 1
    }

    /// The object's own number, `o`: a unit's index, a building's.
    pub(crate) fn obj_number(&self, o: Obj) -> i16 {
        match o {
            Obj::Unit(v) => self.units[v].index,
            Obj::Building(b) => self.buildings[b].index,
        }
    }

    pub(super) fn flee_from(&mut self, u: usize, attacker: Obj) -> bool {
        let me = Obj::Unit(u);
        let p = self.profile(me);
        let civilian = p.has(mask::CIVILIAN) && self.max_range_of(me) == 0;
        let packed = self.units[u].combat.packed;
        let packing = self.is_packing(u);
        if !civilian && p.attack != 0 && !(p.packs && self.packer_never(u) && (packed || packing)) {
            return false;
        }
        if self.worker_of(u) == crate::orders::Worker::None && !self.is_idle(u) {
            return false;
        }
        if p.packs && (packing || !packed) {
            return false;
        }
        let hero = self.is_hero_unit(u);
        if hero && (self.units[u].ambushing.is_some() || self.units[u].marching.is_some()) {
            return false;
        }
        let ring = if !hero && !self.is_supply_unit(u) {
            0x600
        } else {
            match attacker {
                Obj::Unit(_) if self.max_range_of(attacker) != 0 => 0x180,
                _ => 0x300,
            }
        };
        let here = self.units[u].pos;
        let from = self.pos_of(attacker);
        let angle = find_angle(here.x - from.x, here.y - from.y);
        let spot = self
            .find_nearby_spot(u, here, ring, -1, 0, angle, None)
            .unwrap_or(here);
        self.add_move_order(
            u,
            spot,
            crate::orders::MoveKind::FleeTo,
            crate::orders::QueuePos::First,
            false,
        );
        true
    }

    // ------------------------------------------------------------------
    // The search
    // ------------------------------------------------------------------

    /// `Unit::find_melee_target(range, …)` (§12.4): the idle radius for
    /// `range == −1`, then `find_nearby_target`.
    pub fn find_melee_target(&mut self, i: usize, range: i32) -> Option<Obj> {
        self.find_melee_target_with(i, range, 0)
    }

    /// [`Sim::find_melee_target`] with the caller's own `flags` word, its
    /// sixth argument. Every caller in this crate passes 0 but
    /// `Group::action_attack`'s retarget (`00712490:456`–`470`, item 1012,
    /// `docs/COMBAT.md` §66), which passes **1 when the group's target is
    /// a unit and 2 when it is a building** (the target's vslot `+0x1c`),
    /// so a member sent at a city takes a building, never a passing unit.
    /// [`Sim::melee_search_flags_with`] keeps the word or rewrites it.
    pub fn find_melee_target_with(&mut self, i: usize, range: i32, word: u32) -> Option<Obj> {
        self.find_melee_target_as(i, range, word, false)
    }

    /// [`Sim::find_melee_target_with`] with the original's third argument,
    /// `cavarch` (`Unit::find_melee_target@005ff9c0`'s `param_3`), which
    /// it hands on to [`Sim::find_nearby_target_as`]. Its head is the
    /// one a captain takes (a non-captain's `cavarch` jumps to
    /// `LAB_005ffbb2`, past the squad mirror), so the radius and the
    /// `flags` word are the same here.
    ///
    /// **A fire-on-the-move type's search that finds nothing resets every
    /// figure's pivots** (`Guy::reset_pivots(0)`, `:245`–`262`, for every
    /// caller): each turret's `des` goes to its rest angle
    /// ([`Sim::reset_pivots`]). The Dragoon's rest is 0, which its figures
    /// already held on run657's `1/80` (17165); item 1829's run783 is the
    /// first with a turret aimed away from it when a search fails (`0/6`
    /// on 793, `des` 0 on the next block).
    pub(crate) fn find_melee_target_as(
        &mut self,
        i: usize,
        range: i32,
        word: u32,
        cavarch: bool,
    ) -> Option<Obj> {
        let me = Obj::Unit(i);
        let st = self.units[i].combat;
        if self.melee_search_held(i, cavarch) {
            return None;
        }
        let r = self.max_range_of(me);
        let t = &self.tables.tuning;
        let radius = if range == -1 {
            if st.stance == Stance::Defensive {
                (if r == 0 { 0x120 } else { r * 0xc0 }).max(t.unit_defensive_respond_range * 0xc0)
            } else {
                // **The AGGRESSIVE bonus is inside the `r != 0` arm**, and
                // the respond floor has a second, larger rung.
                // `find_melee_target@005ff9c0`'s tail reads
                //
                //     if (r == 0) d = 0x120;
                //     else { d = (r + 1) * 0xc0; if (stance == 0) d += 0x180; }
                //     d = max(d, unit_respond_range * 0xc0);
                //     if (unit_masks & 0x40000) d = max(d, unit_respond_range * 0x180);
                //
                // — so a melee type (`r == 0`) gets a flat `0x120` whatever
                // its stance, where this crate added `0x180` to it, and an
                // AI-driven unit searches half again as far as a human's.
                let mut d = if r == 0 {
                    0x120
                } else {
                    (r + 1) * 0xc0
                        + if st.stance == Stance::Aggressive {
                            0x180
                        } else {
                            0
                        }
                };
                d = d.max(t.unit_respond_range * 0xc0);
                // **The word is the unit's `0x40000`** (item 5261,
                // `docs/RECGAME.md` §140): `5ffd79: testl $0x40000,
                // 0x68(%esi)`, `%esi` the unit from `5ff9cc`, so
                // [`Sim::unit_ai_bit`], which `Leader::defeat`'s unit walk
                // clears. A defeated leader's surviving units search at
                // the human's radius: row 103's who 5 Flamethrower `5/59`
                // took 4/1586 at 0x1200 on 16949 where theirs, at 0x900,
                // took nothing. The golden record has the bit exactly —
                // who=1's hoplites carry `unit_masks 262144` and who=0's
                // carry 0.
                if self.unit_ai_bit(i) {
                    d = d.max(t.unit_respond_range * 0x180);
                }
                d
            }
        } else {
            range
        };
        let flags = self.melee_search_flags_with(i, word);
        let found = self.find_nearby_target_as(me, radius, flags, cavarch);
        if found.is_none() {
            self.reset_pivots_on_no_find(i);
        }
        found
    }

    /// **`find_melee_target@005ff9c0:245`–`262`, the arm on a search's
    /// −1**: a type that fires on the move (`unit_flags & 0x200000`) puts
    /// every figure's pivots back to rest ([`Sim::reset_pivots`]). The
    /// −1 is `find_nearby_target`'s, and its add refuses a find with one
    /// too ([`Sim::nearby_add_refuses_air`]), so that refusal runs this
    /// as well (item 4851, `docs/RECGAME.md` §13.5).
    pub(crate) fn reset_pivots_on_no_find(&mut self, i: usize) {
        if !self.fires_on_move(i) {
            return;
        }
        let n = self.units[i].guys.len().min(crate::units::anim::SQUAD_SIZE);
        for g in 0..n {
            self.reset_pivots(i, g);
        }
    }

    /// **`Guy::reset_pivots@005d8a80(0)`**: every node's `des` angle is
    /// the middle of its restriction, `degrees_to_angle((lo + hi) / 2)`
    /// (the signed halving, `cltd; sub; sar`), plus half a turn when
    /// `hi < lo` — the wrapped arc. `param_1 == 0` leaves the turret's own
    /// angle and both node-flag words alone; the turret walks back by
    /// [`crate::units::anim::Turret::step`].
    pub(crate) fn reset_pivots(&mut self, i: usize, g: usize) {
        let Some(ty) = self.units[i].ty else {
            return;
        };
        if g >= self.units[i].guys.len() {
            return;
        }
        for (k, a) in self.pivot_rests(ty) {
            self.units[i].guys[g].turret.des[k] = a;
        }
    }

    /// **Each turret's rest**, `(k, angle)` for every restricted node
    /// `4 + k` of type `ty` below four: `Guy::reset_pivots@005d8a80`'s
    /// `degrees_to_angle((lo + hi) / 2)`, plus half a turn when `hi < lo`
    /// (the wrapped arc). Empty for a type with no `<RESTRICTION>` rows.
    pub(crate) fn pivot_rests(&self, ty: usize) -> Vec<(usize, i32)> {
        let Some(nodes) = self
            .roster
            .art
            .pivots
            .get(&self.tables.unit_types[ty].type_index)
        else {
            return Vec::new();
        };
        (4..4 + nodes.len() as i32)
            .filter_map(|node| {
                let (lo, hi) = nodes.get(&node).copied().unwrap_or((0, 0));
                let mut a = crate::movement::degrees_to_angle((lo + hi) / 2).0;
                if hi < lo {
                    a = a.wrapping_add(i32::MIN);
                }
                usize::try_from(node - 4)
                    .ok()
                    .filter(|&k| k < 4)
                    .map(|k| (k, a))
            })
            .collect()
    }

    /// **The search's `flags` word, which `find_melee_target` derives from
    /// the searcher's own head order** (`docs/COMBAT.md` §64.1; the listing
    /// `005ffc6a`–`005ffcde`). Every caller in the executable but
    /// `do_move`'s passes 0; the word is rewritten only when the head
    /// order is an `ATTACK_TO` (`== 2`) or `order_type` answers
    /// `GROUP_ATTACK_TO` (`== 0x15`):
    ///
    /// ```text
    ///   type->is_siege (+0x10c)  → 0x20002, or the caller's 0 for a
    ///                              human leader (`leader_flags & 4`)
    ///   else !type->is_tank (+0x110) → 0x20010, else the caller's 0
    ///   stance == RAZE (vslot +0xf4 == 4) → 0x20, whatever came above
    /// ```
    ///
    /// So an attack-move's look passes over an unarmed building: a
    /// Woodcutter's Camp the human left standing is no reason for a
    /// Hoplite on its way to the city to stop (item 997, Great Lakes 4555).
    ///
    /// `do_move`'s own call (`005f7b30`) passes 1 or 2 as the caller's
    /// word through [`Sim::find_melee_target_with`] (§37.2, item 3355).
    #[cfg(test)]
    pub(crate) fn melee_search_flags(&self, i: usize) -> u32 {
        self.melee_search_flags_with(i, 0)
    }

    /// [`Sim::melee_search_flags`] over the caller's `word`: the word
    /// stands unless the head is an attack-move, and survives that for a
    /// human's siege (`cmovne` at `005ffcab`) and for a tank (`cmove` at
    /// `005ffcc6`) — the two arms that read "the caller's word" above.
    pub(crate) fn melee_search_flags_with(&self, i: usize, word: u32) -> u32 {
        use crate::orders::index;
        let head = self.current_order(i).map(crate::orders::Order::index);
        if !matches!(head, Some(index::ATTACK_TO | index::GROUP_ATTACK_TO)) {
            return word;
        }
        let cols = self.units[i].ty.map(|t| self.tables.unit_types[t].cols);
        let mut flags = if cols.is_some_and(|c| c.flag(uflags::FLAG_SIEGE)) {
            if self.ai_driven(self.units[i].owner) {
                search::BUILDINGS | search::ARMED
            } else {
                word
            }
        } else if cols.is_some_and(|c| c.flag(uflags::TANK)) {
            word
        } else {
            search::ARMED | search::HALVE_NON_UNITS
        };
        if self.units[i].combat.stance == Stance::Raze {
            flags = search::HALVE_NON_BUILDS;
        }
        flags
    }

    /// `Object::find_nearby_target(max_dist, …)` (§12.2): the ring scan, the
    /// range gate, the distance shaping, the ranking, and the `targeted`
    /// bump on the winner. `max_dist == 0` is unlimited.
    pub fn find_nearby_target(&mut self, attacker: Obj, max_dist: i32) -> Option<Obj> {
        self.find_nearby_target_with(attacker, max_dist, 0)
    }

    /// [`Sim::find_nearby_target`] with the original's fifth argument, the
    /// `flags` word ([`search`]; `docs/COMBAT.md` §64). A building's own
    /// search (`Build::find_target@00622c80`, `622c88`) passes 0, and so
    /// does every unit's but [`Sim::find_melee_target`]'s on an attack-move.
    pub fn find_nearby_target_with(
        &mut self,
        attacker: Obj,
        max_dist: i32,
        flags: u32,
    ) -> Option<Obj> {
        self.find_nearby_target_as(attacker, max_dist, flags, false)
    }

    /// [`Sim::find_nearby_target_with`] with the original's fourth
    /// argument, `cavarch` — the fire on the move's search
    /// ([`crate::combat::cavarch`]). `00648f42`'s first arm takes it with a unit
    /// that is not a unit (`param_4 != 0`): `local_54` (on duty) 0,
    /// `local_24` (must reach) 1 and `local_2c` (guarding) 0, so neither
    /// the guard's post nor the computer's packed-siege shortcut is
    /// asked; and `check_target`'s seventh argument skips both its
    /// region-and-stance head (`:35`) and its `poor_target` tail
    /// (`:130`). The near pair and the `targeted` bump are written as for
    /// any search.
    pub(crate) fn find_nearby_target_as(
        &mut self,
        attacker: Obj,
        max_dist: i32,
        flags: u32,
        cavarch: bool,
    ) -> Option<Obj> {
        if self.attack_of(attacker) == 0 {
            return None;
        }
        let ap = self.profile(attacker);
        let at = self.pos_of(attacker);
        let mut rings = if max_dist == 0 {
            32
        } else {
            (max_dist + UNITS_PER_CELL - 1) / UNITS_PER_CELL
        };
        if matches!(attacker, Obj::Building(_)) {
            rings += 1;
        }
        if ap.has(mask::ANTI_AIR) {
            rings += 1;
        }
        let stance = match attacker {
            Obj::Unit(i) => self.units[i].combat.stance,
            Obj::Building(_) => Stance::Aggressive,
        };
        if stance == Stance::Raid {
            rings += 1;
        }
        let rings = rings.min(32);
        // `local_50` (`:65`–`:71`): a unit searcher of a melee-and-ranged
        // type, read off the type's flags and not the live bracket; with
        // the cavalry archer's call it reads nothing (`:328`).
        let melee_and_ranged = !cavarch
            && match attacker {
                Obj::Unit(i) => self.units[i].ty.is_some_and(|t| {
                    self.tables.unit_types[t]
                        .cols
                        .flag(uflags::MELEE_AND_RANGED)
                }),
                Obj::Building(_) => false,
            };
        // **`local_24`: the searchers that must reach what they take**
        // (`docs/COMBAT.md` §60, the listing `64911b`–`64918d`). A unit in
        // STAND_GROUND, an entrenched one without `unit_masks2 & 0x20000`,
        // and an **unpacked packer**. The gate below tests their
        // candidates with `is_in_range` and skips any it fails, so an
        // unpacked catapult's idle search never takes a target inside its
        // minimum range. This crate had the flag read the other way round,
        // as "takes anything".
        // **`local_5c`, and the computer's packed siege engine**
        // (`find_nearby_target@00648da0:203-205`, twenty-fourth pass, group
        // 10; A6 row 14): a non-EASIEST computer's packed siege type sets
        // `local_24` **and** `local_5c` before `get_army`, so an engine
        // whose army shortcut failed is still range-tested — an
        // out-of-range unit is skipped, an out-of-range non-unit kept only
        // if it attacks or is a wonder — and scored as out of range.
        let packed_ai_siege = !cavarch
            && match attacker {
                Obj::Unit(i) => {
                    let who = self.units[i].owner;
                    ap.packs
                        && self.units[i].combat.packed
                        && ap.siege
                        && self.ai_driven(who)
                        && !self.search_ai(who)
                }
                Obj::Building(_) => false,
            };
        let must_reach = packed_ai_siege
            || cavarch
            || match attacker {
                Obj::Unit(i) => {
                    let c = self.units[i].combat;
                    c.stance == Stance::StandGround
                        || self.hard_trench(i)
                        || (ap.packs && !c.packed)
                }
                // **A building must reach what it takes** (item 4004,
                // `docs/COMBAT.md` §60.2, `docs/GOLDEN.md` §192): vslot
                // `+0x18` answers 0 for a non-unit, so `64911b`'s first arm
                // sets `local_24` to 1 and `local_5c` stays 0, and the range
                // gate skips every candidate out of range. Ours kept an
                // armed or unit one untested; run1545's capital `0/2000`
                // held the departing `1/14` over `1/12` on 911 and cleared.
                Obj::Building(_) => true,
            };
        let minr = ap.min_range * 0xc0;
        let maxr = self.max_range_of(attacker) * 0xc0;
        // **`local_2c`: a searcher whose activity is a `GUARD`**
        // (`find_nearby_target@00648da0:176`–`184`, `docs/COMBAT.md`
        // §63.3). It scans the rings round its **post**, the guard order's
        // `+0x1c/+0x20` (`:240`–`250`), hands `check_target` its guarding
        // argument, so every candidate is leashed to the post
        // ([`Sim::guard_leash`]) before `near` is written, and it must
        // reach a candidate that is unarmed (`:346`–`352`).
        //
        // The cavalry archer's call (`param_4`) is never guarding
        // ([`Sim::find_nearby_target_as`]).
        let guard = match attacker {
            Obj::Unit(i) if !cavarch => self.guard_activity(i).map(|g| (i, g)),
            _ => None,
        };
        let centre = guard.map_or(at, |(_, g)| g.guard).cell();
        // `local_54`, `Unit::on_duty` of a unit searcher (`006490b6`):
        // `check_target`'s third argument.
        let duty = match attacker {
            Obj::Unit(i) => !cavarch && self.on_duty(i),
            Obj::Building(_) => false,
        };
        // **`local_40`, computed once before the rings** (`00648e6e`), off
        // the *searcher's* own leader and not the candidate's. It is
        // `compare_target`'s fourth argument and nothing else here reads
        // it.
        let ai = self.search_ai(self.owner_of(attacker));
        // **And the same arm drops a units-only word** (item 5114,
        // `docs/COMBAT.md` §33.7): `648fe5`–`648ff6` read `xor ecx, ecx;
        // cmp [ebp+0x18], 1; cmovne ecx, [ebp+0x18]` into `local_30`, the
        // word every filter below reads, so a computer's search that asks
        // for units alone (`do_move`'s chase look, the group's) walks
        // every object, buildings with them; off that arm the word stands.
        // Row 12's 12279: who 6's `6/25` chasing the Transport Barge
        // `5/46` keeps who 2's `2/2009`, 936 off, as its `near_o`, where
        // ours refused the building and wrote the Barge at 1296.
        let flags = if ai && flags == search::UNITS {
            0
        } else {
            flags
        };

        // **The buildings a cell's walk can meet.** A cell's objects come
        // off the world cell's whole chain below, units and buildings in
        // the chain's own order; this is the filter its buildings pass.
        // A city at its ceiling is still on the chain, and the ring
        // search's `valid_target` call is a capture attempt
        // (`docs/CITIES.md` §7.1's fourth caller, item 1535). **And no
        // building leaves the chain for its hit points** (item 4833,
        // `docs/COMBAT.md` §94): the walk asks `valid_target`, which reads
        // the slot's `flags & 1` and none, so a site whose `damage` passed
        // its `construct_hits` is still found ([`Sim::struck`]).
        let building_on_walk = |sim: &Self, o: Obj| match o {
            Obj::Building(b) => o != attacker && (sim.struck(o) || sim.capture_eligible(b)),
            Obj::Unit(_) => false,
        };
        let mut best: Option<(i32, Obj)> = None;
        // **`ObjectData::near_o`/`near_who`, and it is not `best`**
        // (`docs/COMBAT.md` §37.1). `00649527`-`0064953f` keeps the
        // nearest candidate by `check_target`'s own out-distance —
        // `attack_dist` from the searcher's own position — in a local
        // seeded at `9999999`, writes the pair every time that local
        // falls, and does it **above** the `max_dist` gate and above the
        // whole of the scoring. On the way out (`006498de`, and again
        // when the ring table is empty) it clears both to `-1` unless the
        // nearest one it saw is inside `0xf00`.
        let mut near: Option<(i32, Obj)> = None;
        let mut unit_candidates = 0;
        let mut here: Vec<Obj> = Vec::new();
        'rings: for r in 0..=rings {
            // The ring's offsets from the table, in the order the walk of
            // the square met them ([`combat::ring_cells`]).
            for &(dx, dy) in combat::ring_cells(r) {
                {
                    let cell = crate::Cell::new(centre.x + dx, centre.y + dy);
                    if !self.world.contains(cell) {
                        continue;
                    }
                    // **The cell's own `down` chain, head first** — the
                    // order `Object::find_nearby_target@00648da0` walks
                    // (`docs/COMBAT.md` §12.2, and §18.1's measurement of
                    // it). Until item 462 this walked the unit **index**,
                    // which agrees with the chain only when nothing on the
                    // cell ties; chapter two's slinger squad is three
                    // identical hoplites on one cell, two of which tie
                    // exactly, and index order hands the tie to the
                    // oldest where the chain hands it to the newest.
                    // **And the buildings in their place on it** (item
                    // 5050, `docs/RECGAME.md` §24.2.4): the walk is the
                    // whole chain ([`Sim::object_chain`]), not the units'
                    // with the cell's buildings after them, because the
                    // ten-unit stop below can end the rings inside a cell.
                    // Row 131's 8718: who 2's `2/2067` heads cell (22, 29)
                    // above who 2's `2/248` and `2/17`, and the search of
                    // who 1's `1/236` stops at `2/17`, its eleventh unit;
                    // theirs scored the building and took it.
                    //
                    // The cell's list is built in one buffer the search
                    // keeps, link by link ([`Sim::object_head`], each
                    // object's `below`), where each cell allocated a
                    // chain and a filtered copy of it. It is whole before
                    // the first candidate is asked, as it was:
                    // `valid_target` can write (a capture attempt).
                    let on_walk = |sim: &Self, o: Obj| match o {
                        Obj::Unit(_) => o != attacker && sim.active(o),
                        Obj::Building(_) => building_on_walk(sim, o),
                    };
                    here.clear();
                    let mut next = self.object_head(cell);
                    while let Some(o) = next {
                        next = self.chain_words(o).below;
                        if on_walk(self, o) {
                            here.push(o);
                        }
                    }
                    #[cfg(test)]
                    assert_eq!(
                        here,
                        self.object_chain(cell)
                            .into_iter()
                            .filter(|&o| on_walk(self, o))
                            .collect::<Vec<Obj>>(),
                        "find_nearby_target: the cell's list against the chain's copy"
                    );
                    for &o in &here {
                        if std::env::var("RON_PROBE_5426").is_ok()
                            && matches!(attacker, Obj::Unit(i) if self.units[i].owner == 4 && (self.units[i].index == 42 || self.units[i].index == 43))
                        {
                            let (ow, oi, uid) = match o {
                                Obj::Unit(i) => (self.units[i].owner, self.units[i].index, self.units[i].uid as i64),
                                Obj::Building(b) => (self.buildings[b].owner, self.buildings[b].index, -1),
                            };
                            eprintln!(
                                "PROBE5426 f{} by{:?} r{} cand {}/{} uid {} valid {} admits {} dist {} max {} flags {:#x} rings {}",
                                self.frame, attacker, r, ow, oi, uid,
                                self.valid_target_const(attacker, o),
                                self.search_admits(o, flags),
                                self.attack_dist(attacker, o),
                                max_dist, flags, rings
                            );
                        }
                        if !self.valid_target(attacker, o) {
                            continue;
                        }
                        // **The `flags` filter** (`00649430`–`00649515`),
                        // above `check_target` and so above `near`.
                        if !self.search_admits(o, flags) {
                            continue;
                        }
                        // **`local_50`: a melee-and-ranged searcher takes
                        // nothing of the sea** (item 5220, `docs/RECGAME.md`
                        // §95; `find_nearby_target@00648da0:65`–`71`,
                        // `:328`–`:331`). A unit searcher whose type carries
                        // `unit_flags & 0x400` ([`uflags::MELEE_AND_RANGED`],
                        // the three Mahouts) skips a candidate whose type's
                        // domain (`+0x218`) is 1, before `check_target` and
                        // so before `near` is written. The cavalry archer's
                        // own call (`param_4`) is exempt. Row 63's 7275:
                        // ours' Culverin Mahout `3/109` took the Man o' War
                        // `2/57` on its first idle search, theirs nothing.
                        if melee_and_ranged && self.profile(o).domain == Domain::Sea {
                            continue;
                        }
                        // **`check_target`'s head** (§86): a candidate
                        // in another region, or any for a defensive unit
                        // off duty with an order, must be in range.
                        if let Obj::Unit(i) = attacker
                            && !cavarch
                            && !self.check_target_reaches(i, o, duty)
                        {
                            continue;
                        }
                        // `check_target`'s guarding arm, above its tail:
                        // out of the leash is refused before `near_o` is
                        // written, and the captain's own target answers 1
                        // there, before `poor_target` is asked.
                        let leash = guard.map(|(i, g)| self.guard_leash(i, &g, o));
                        if leash == Some(Leash::Out) {
                            continue;
                        }
                        // **`check_target`'s tail**, `use_poor` 1
                        // (`00649e00`, `docs/COMBAT.md` §61): a futile
                        // chase is refused before `near_o` is written, and
                        // an unarmed plane's search of a plane is futile.
                        if leash != Some(Leash::Captain)
                            && !cavarch
                            && self.poor_target(attacker, o)
                        {
                            continue;
                        }
                        let mut dist = self.attack_dist(attacker, o);
                        let is_unit = matches!(o, Obj::Unit(_));
                        // `00649527`'s conjunct: one of the two ends has
                        // to be a unit, so a building's search of another
                        // building records no incumbent.
                        if (matches!(attacker, Obj::Unit(_)) || is_unit)
                            && near.is_none_or(|(d, _)| dist < d)
                        {
                            near = Some((dist, o));
                        }
                        if max_dist > 0 && dist > max_dist {
                            continue;
                        }
                        // The range gate (`006495c2`–`0064963b`). A unit
                        // that need not reach is deemed in range untested.
                        // One that must is tested, and a candidate out of
                        // range is skipped: `local_5c`, the one exception,
                        // is a computer's packed siege engine, which this
                        // crate does not flag (§60.4). A building must
                        // reach (item 4004).
                        // A guard deems in range only an armed candidate,
                        // and under `unit_masks & 0x40000` only one without
                        // `ANTI_AIR` (`:346`–`352`); the rest it must reach.
                        let guard_reach = guard.is_some()
                            && (self.attack_of(o) == 0
                                || (self.ai_driven(self.owner_of(attacker))
                                    && self.profile(o).has(mask::ANTI_AIR)));
                        // The slot, never the health (item 4833, as
                        // `fight`'s own test; [`Sim::is_in_range_struck`]).
                        let in_range = if must_reach || guard_reach {
                            if !self.is_in_range_struck(attacker, o) {
                                let wonder = matches!(o, Obj::Building(b)
                                    if self.buildings[b].ty.is_some_and(|t| self.tables.build_types[t].wonder));
                                if !(packed_ai_siege
                                    && !is_unit
                                    && (self.attack_of(o) != 0 || wonder))
                                {
                                    continue;
                                }
                            }
                            false
                        } else {
                            true
                        };
                        if matches!(attacker, Obj::Unit(_)) {
                            if minr == 0 && maxr != 0 && dist + 0x180 < maxr {
                                dist /= 2;
                            }
                            if minr != 0 && dist < minr {
                                dist = minr + (maxr - dist);
                            }
                        }
                        let targeted = match o {
                            Obj::Unit(u) => self.units[u].combat.targeted,
                            Obj::Building(b) => self.buildings[b].targeted,
                        };
                        dist += (targeted + 8) * 0x30;
                        let value = self.compare_target(attacker, o, in_range, ai);
                        let mut score = value / (dist / 0xc0 + 1);
                        // **The `flags` preferences** (`00649766`–
                        // `006497b2`): `0x10` halves what is not a unit,
                        // else `0x20` what is not a `Build` (a wall
                        // answers vslot `+0x20` with 0). A signed `/ 2`
                        // (`cltd; sub; sar`), before the clamp below.
                        let halve = if flags & search::HALVE_NON_UNITS != 0 {
                            !is_unit
                        } else if flags & search::HALVE_NON_BUILDS != 0 {
                            !matches!(o, Obj::Building(b) if self.buildings[b].index < crate::WALL_BASE)
                        } else {
                            false
                        };
                        if halve {
                            score /= 2;
                        }
                        // `local_44` counts a unit candidate here, above the
                        // bearing's skip (`0064979a`), and the ten-unit stop
                        // below is reached only by one that was scored.
                        if is_unit {
                            unit_candidates += 1;
                        }
                        // **The fire on the move looks ahead** (`param_4`,
                        // `006497b4`–`00649869`; item 3385, `docs/AI.md`
                        // §293): the bearing to the candidate,
                        // `find_angle(o.x − x, o.y − y)` off the two raw
                        // points (the listing's `ecx`/`edx`; Ghidra prints
                        // `unaff_EDI, unaff_ESI`), less the searcher's own
                        // `UnitData +0x50`, folded at a half turn. Within
                        // 30° the score is quadrupled, within 60° doubled;
                        // past 135° the candidate is passed over (`ja
                        // 006498a1`), and past 90° a signed tenth.
                        // **`+0x50` is `UnitData::angle`, this crate's
                        // `heading`, not the figure's facing** (item 3530,
                        // `docs/AI.md` §305): the Armored Car `1/23`'s body
                        // lags its heading by 30° on run1155b's 3016, which
                        // puts the Citizen `0/11` at ×2 where facing put it
                        // at ×4, and theirs keeps `0/3`.
                        if cavarch && let Obj::Unit(me) = attacker {
                            let to = self.pos_of(o);
                            let bearing = find_angle(to.x - at.x, to.y - at.y);
                            let mut off =
                                bearing.0.wrapping_sub(self.units[me].movement.heading.0) as u32;
                            if off > 0x8000_0000 {
                                off = !off;
                            }
                            if off < 0x1555_5555 {
                                score <<= 2;
                            } else if off < 0x2aaa_aaaa {
                                score *= 2;
                            } else if off > 0x6000_0000 {
                                continue;
                            } else if off > 0x4000_0000 {
                                score /= 10;
                            }
                        }
                        if score == 0 && value != 0 {
                            score = 1;
                        }
                        if std::env::var("RON_PROBE_5426").is_ok()
                            && matches!(attacker, Obj::Unit(i) if self.units[i].owner == 4 && (self.units[i].index == 42 || self.units[i].index == 43))
                        {
                            let (ow, oi) = match o {
                                Obj::Unit(i) => (self.units[i].owner, self.units[i].index),
                                Obj::Building(b) => (self.buildings[b].owner, self.buildings[b].index),
                            };
                            eprintln!(
                                "PROBE5426 f{} by{:?} SCORE {}/{} dist+t {} targeted {} in_range {} ai {} value {} score {} best {:?} units {}",
                                self.frame, attacker, ow, oi, dist, targeted, in_range, ai, value, score,
                                best.map(|(b, _)| b), unit_candidates
                            );
                        }
                        // `local_70`, seeded at 0 (`find_nearby_target@00648da0:232`) and taken past
                        // `jle` (`64987d`): a score of 0 — a candidate
                        // `compare_target` answered 0 for — is never the
                        // winner, even the first (item 2001).
                        if score > best.map_or(0, |(b, _)| b) {
                            best = Some((score, o));
                        }
                        if unit_candidates > 10 && best.is_some() {
                            break 'rings;
                        }
                    }
                }
            }
        }
        // **The bump is here and nowhere else.** `00649ba6`, on the way
        // out with a winner: `if (target->targeted < 100) target->targeted++`.
        // Every other write to `ObjectData +0x3d` in the executable is
        // `Object::init`'s zero or the `/4` decay in `Unit::process` /
        // `Wall::process` — `add_attack_order` does not touch it, so a
        // squad handed its captain's target through the mirror adds
        // nothing, and a unit that drops a target subtracts nothing.
        // This crate bumped on the *order* instead, which counted a
        // three-figure squad three times and never let the count fall.
        // `docs/COMBAT.md` §33.
        if let Some((_, o)) = best {
            self.bump_targeted(o, 1);
        }
        // `006498de`: the pair survives only if the nearest candidate the
        // rings saw is inside `0xf00`, and is cleared otherwise — so an
        // empty search *overwrites* a good incumbent rather than leaving
        // it standing. A building carries the pair too, and
        // `Build::process` reads it ([`Sim::process_building_combat`],
        // item 1415).
        let near = near.filter(|&(d, _)| d <= 0xf00).map(|(_, o)| o);
        match attacker {
            Obj::Unit(me) => self.units[me].near = near,
            Obj::Building(b) => self.buildings[b].near = near,
        }
        best.map(|(_, o)| o)
    }

    /// **`Object::compare_target`'s building-class arm** (`0064e79b`–
    /// `0064e9e2`; item 3615, `docs/AI.md` §326): the weight a finished
    /// Build-proper target (vslot `+0x4c`, `WallData::is_active`, and vslot
    /// `+0x20`, which a wall answers 0) takes on its `cost × 4` before the
    /// threat formula. `None` is the arm's `return 100`.
    ///
    /// - `param_4` (the search's `ai`, [`Sim::search_ai`]) first: `× 10`.
    /// - Then, for a searcher **not raiding** (`bVar17`) whose own leader
    ///   is **not human** (`leader_flags & 4`, `0064e836`), by the target's
    ///   class, the first that answers:
    ///   - a **city** (`SubObjectData::flags & 0x20`): `return 100` under
    ///     `ai`, else `× 5`;
    ///   - **defensive** (`WallData::is_defensive@00473650`) and not
    ///     ANTI_AIR (`local_20`, the target's objmask `0x80000000`): `× 4`,
    ///     and `× 40` under `ai` (`× 4 × 5 × 2`, `0064e8ae`–`0064e8be` →
    ///     `0064e9e2`);
    ///   - a **military trainer** (`BuildTypeData::is_military_trainer`):
    ///     `× 3`; without `ai`, a Missile Silo (`is(0x208, 0)`) with
    ///     `queued` (`BuildData +0x82`) non-zero or something inside
    ///     (`inside_down`, `+0x28`, `>= 0`) is `× 15`; and a raiding
    ///     (`bVar3`, `bVar16`) computer ship with SIEGE (`0x148(0x40000)`)
    ///     takes `× 5000` more **on a dock alone** — the target type's
    ///     vslot `+0x108` is `ObjectTypeData::is_dock` (vftable offset
    ///     264 in `rise.pdb`'s field list, item 3642), not
    ///     `is_build_type` (item 5166, `docs/RECGAME.md` §53). Row 92's
    ///     raiding Battleship `4/79` (TI 349) on 15732 weighs who=5's
    ///     Auto Plant `5/2018` (TI 429) at 480 × 3 × 384 → 5530, where
    ///     `× 5000` wrapped the product to the ceiling 100,000.
    ///   - a **training building** (`BuildTypeData::is_training_building`):
    ///     `× 2`.
    ///
    /// run1268's packet (logger frame 3347): the Elite Javelineers `1/27`'s
    /// guard search scores the Market `0/2006` at `320 × 2 × 11` → 71 and
    /// the Library `0/2005` at `240 × 11` → 27, so the Market's 17 beats
    /// the Library's 9 where this crate tied them at 9 and kept the first.
    pub(crate) fn building_class_weight(
        &self,
        attacker: Obj,
        b: usize,
        raiding: bool,
        ai: bool,
    ) -> Option<impl Fn(i32) -> i32> {
        let ai_mul: i32 = if ai { 10 } else { 1 };
        let human = self
            .cities
            .nation
            .get(self.owner_of(attacker) as usize)
            .is_some_and(|n| n.human);
        let mut class: i32 = 1;
        if !raiding && !human {
            let bd = &self.buildings[b];
            let ty = bd.ty;
            let types = &self.tables.build_types;
            if self.building_is_city(b) {
                if ai {
                    return None;
                }
                class = 5;
            } else if ty.is_some_and(|t| crate::cities::build::is_defensive(types, t))
                && !self.profile(Obj::Building(b)).has(mask::ANTI_AIR)
            {
                class = if ai { 40 } else { 4 };
            } else if ty.is_some_and(|t| crate::cities::build::is_military_trainer(types, t)) {
                class = 3;
                if !ai
                    && ty.is_some_and(|t| {
                        crate::cities::build::is(types, t, crate::cities::build::Ident::MissileSilo)
                    })
                    && (!bd.queue.items.is_empty() || !bd.garrison.is_empty())
                {
                    class = 15;
                }
                if let Obj::Unit(i) = attacker
                    && self.units[i].combat.stance == Stance::Raid
                    && self.unit_ai_bit(i)
                    && matches!(self.profile(attacker).domain, Domain::Sea)
                    && self.profile(attacker).has(mask::SIEGE)
                    && ty.is_some_and(|t| crate::cities::build::is_dock(types, t))
                {
                    class *= 5000;
                }
            } else if ty.is_some_and(|t| crate::cities::build::is_training_building(types, t)) {
                class = 2;
            }
        }
        Some(move |v: i32| v.wrapping_mul(ai_mul).wrapping_mul(class))
    }

    /// Whether the search's `flags` let a candidate through
    /// (`Object::find_nearby_target`, `00649430`–`00649515`; `docs/COMBAT.md`
    /// §64.2). The candidate's own virtuals, as the PDB's tables name them:
    /// `+0x8` answers for a unit (`SubObjectData::is_active`) and 0 for a
    /// building or wall; `+0x1c` answers 1 for a building **or a wall**;
    /// `+0x120` is its `attack`; `+0x2c` `BuildData::is_wonder`.
    ///
    /// - `& 1`: units only.
    /// - else `& 2`: buildings only, and under `& 0x20000` only an armed
    ///   one, a wonder, or a military trainer.
    /// - else `& 0x20000`: a building must be armed.
    ///
    /// SEAM: `BuildData::attack`'s garrison arm (a general, Antipater,
    /// the Obsidian bonus, §4.1) is read through [`Sim::attack_of`], which
    /// has none of it; no capture on disk garrisons a building an
    /// attack-move passes.
    pub(crate) fn search_admits(&self, o: Obj, flags: u32) -> bool {
        let building = matches!(o, Obj::Building(_));
        if flags & search::UNITS != 0 {
            return !building;
        }
        if flags & search::BUILDINGS != 0 {
            let Obj::Building(b) = o else { return false };
            if flags & search::ARMED == 0 || self.attack_of(o) != 0 {
                return true;
            }
            let bd = &self.buildings[b];
            return bd.index < crate::WALL_BASE
                && bd.ty.is_some_and(|t| {
                    self.tables.build_types[t].wonder || self.is_military_trainer(t)
                });
        }
        !(flags & search::ARMED != 0 && building && self.attack_of(o) == 0)
    }

    /// `Object::compare_target(o, who, in_range, ai)` (§12.3), the skeleton the
    /// simulation can evaluate.
    ///
    /// **`ai` is the searcher's leader, and it inverts the damage weight**
    /// — `docs/COMBAT.md` §33.2. `0064ef4b` reads
    /// `if (ai == 0) v = v * dmg; else { if (dmg == 0) return 0; v = v /
    /// dmg; }`, so a human's search is drawn to what it kills fastest and
    /// a computer leader's to what it kills *slowest*, cost and fragility
    /// carrying the pick instead. It is computed once per search by
    /// [`Sim::search_ai`] and not per candidate, exactly as
    /// `00648e6e`-`00648e8d` computes `local_40` before the rings.
    ///
    /// `ai`'s other arms, the building-class multipliers (`0064e79b`–
    /// `0064e9e2`), are [`Sim::building_class_weight`]'s (item 3615).
    pub fn compare_target(&self, attacker: Obj, target: Obj, in_range: bool, ai: bool) -> i32 {
        let ap = self.profile(attacker);
        let tp = self.profile(target);
        let is_build = matches!(target, Obj::Building(_));
        let aa = is_build && tp.has(mask::ANTI_AIR);
        let mut v: i32 = tp.cost.wrapping_mul(4);
        // **A wonder's worth is a twenty-fifth** (`0064e783`–`0064e799`, the
        // target's vslot `+0x2c`, `BuildData::is_wonder`): `cost × 4 / 25`,
        // signed, ahead of every multiplier below.
        if matches!(target, Obj::Building(b)
            if self.buildings[b].ty.is_some_and(|t| self.tables.build_types[t].wonder))
        {
            v /= 25;
        }
        // **The RAID arm** (`0064e6b6`–`0064e742`, `docs/COMBAT.md` §68.1):
        // `bVar17`, the attacker's own stance 3, qualified for an AI-driven
        // (`bVar3`, `unit_masks & 0x40000`) ship (`bVar16`, type `+0x218 ==
        // 1`), which raids only without the SIEGE objmask. It reweights
        // every candidate below and waives the range test's `/5`.
        //
        // SEAM: `has_stance_type`'s refusal (a type with no stance type is
        // never raiding) is not read; a stance this crate sets is RAID only
        // on a type that has one.
        //
        // **`bVar3` is the unit's own bit, not its leader's** (item 5359,
        // `docs/RECGAME.md` §186; `compare_target@0064e5c0:67`–`:75`, `testl
        // $0x40000, 0x68(unit)`): [`Sim::unit_ai_bit`], which a defeat
        // clears (item 5261), so a computer's unit without it weighs a
        // peasant at the human's `+9,000,000`. Row 114's Hoplites `5/61`
        // (TI 132, land, RAID, `unit_masks` `0x1108c`) re-search on 23831
        // and take the Citizen `1/195` beside them, where `+900,000` let the
        // wounded `1/197` (6 of 50 hit points) outweigh the distance.
        let (raiding, ai_raider) = match attacker {
            Obj::Unit(i) if self.units[i].combat.stance == Stance::Raid => {
                let ai_raider = self.unit_ai_bit(i);
                let sea = matches!(ap.domain, Domain::Sea);
                (!(sea && ai_raider && ap.has(mask::SIEGE)), ai_raider)
            }
            _ => (false, false),
        };
        // **A computer's raiding ship leaves a building alone**
        // (`0064e7a5`–`0064e81f`, item 2001, `docs/AI.md` §203). Under
        // `iVar5 && iVar4` — a finished (`WallData::is_active`, `flags &
        // 4`) Build-proper target (vslot `+0x20`; a wall answers 0) —
        // `bVar3 && bVar16`, the raid stance on an AI-driven unit
        // (`unit_masks & 0x40000`) of the sea domain, returns 0 when the
        // ship fires on the move (`unit_flags & 0x200000`, `v`), and
        // otherwise when the target is a **dock** and the ship lacks
        // SIEGE. A zero is never taken (`find_nearby_target`'s `local_70
        // < score`, from 0), though `near_o` is already written. run810's
        // packet: the Aegis Cruiser `1/113` returns 0 at `64e7e5` for
        // `0/2000`.
        //
        // **The second test is `is_dock`, not `is_build_type`** (item
        // 3642, `docs/AI.md` §335.2): `64e7ff`–`64e804` call vslot
        // `+0x108` on the target's type (`+0x18`), which the PDB's
        // `ObjectTypeData` field list names `is_dock` (`is_build_type` is
        // `TypeData`'s `+0x14`), and `BuildTypeData::is_dock@00472a70` is
        // `is(DOCK, 0)`. run1303: the computer's raiding Frigate `1/29`
        // takes the human's Farm `0/2004` on its first idle frame, 3859.
        if let Obj::Unit(i) = attacker
            && let Obj::Building(b) = target
            && self.units[i].combat.stance == Stance::Raid
            && self.unit_ai_bit(i)
            && matches!(ap.domain, Domain::Sea)
            && self.buildings[b].index < crate::WALL_BASE
            && self.buildings[b].active
            && (self.fires_on_move(i)
                || (self.buildings[b]
                    .ty
                    .is_some_and(|t| crate::cities::build::is_dock(&self.tables.build_types, t))
                    && !ap.has(mask::SIEGE)))
        {
            return 0;
        }
        if let Obj::Building(b) = target
            && self.buildings[b].index < crate::WALL_BASE
            && self.buildings[b].active
        {
            match self.building_class_weight(attacker, b, raiding, ai) {
                Some(w) => v = w(v),
                None => return 100,
            }
        }
        let t_attack = self.attack_of(target);
        let left = self.hits_left(target);
        // **The gate is the type record's attack, the factor the object's**
        // (item 5024, `docs/RECGAME.md` §20.4; `64e9f9`: `cmpl $0,
        // 0x1e8(type)`, then `64ea9b`'s `call *0x120`, `UnitData::attack`).
        // A Dutch Merchant Fleet's type carries no attack and its object
        // ten (`ObjectData::attack@006469f0`'s Dutch term), so the original
        // never weighs its hit points. run1992's packet at 6909: row 41's
        // raiding Bark `1/36` values `2/162` (96 hp) and `2/92` (57 hp) both
        // at 152,320, and the scan's first, 162, keeps the tie.
        if tp.attack != 0 && left != 0 && !aa {
            // A raider looks at an active building's worth, not its threat:
            // `iVar5 == 0 || !bVar17 || iVar4 == 0` takes the formula, and
            // the one case left takes `/ 20` (`0064ea57`–`0064ea7a`).
            //
            // **`iVar5` is `WallData::is_active`, the finished bit** (item
            // 4590, `docs/COMBAT.md` §68.1): vslot `+0x4c` is `flags & 4`,
            // and `iVar4` (`+0x20`) answers for a `Build` proper, never a
            // wall. An unfinished building takes the threat formula even
            // from a raider. run1803's packet: row 93's raiding Bazooka
            // `1/31` scores the unfinished Small City `2/2027` (flags
            // `0x23`) at 1613, where `/ 20` made it the floor 15 and lost
            // it to the Oil Well `2/2032` at 138.
            if raiding
                && matches!(target, Obj::Building(b)
                    if self.buildings[b].index < crate::WALL_BASE && self.buildings[b].active)
            {
                v /= 20;
            } else {
                v = v.wrapping_mul(t_attack).wrapping_mul(100) / left;
                if is_build {
                    v = v.wrapping_mul(10);
                }
            }
        }
        // **The held target is an object number, not a slot** (item 5054,
        // `docs/RECGAME.md` §20.5.3; `64eaf1`..`64eb29`): the arm compares
        // the building's `attack_ox` (`+0x7c`) and `attack_who` (`+0x81`)
        // with the candidate's `o` and `who`. A unit that leaves the map and
        // is made again under its number takes a new slot here, and is
        // still the current target there. Row 81's city `2/2042` held the
        // Fusiliers `1/83` from 13110 and searched on 13127 with them re-made
        // (slot 1227 → 1228 on 13119): run2030's packet values them at
        // 58,888, the ÷2 taken, and the Musketeers `1/116` win at 12,135.
        if let Obj::Building(b) = attacker
            && self.buildings[b]
                .target
                .is_some_and(|held| self.obj_o_who(held) == self.obj_o_who(target))
        {
            // `get_base_garrison_arrows` and the squads inside, as
            // `do_attack` counts them (item 3970).
            let arrows = combat::garrison_arrows(
                self.attack_of(attacker),
                self.base_garrison_arrows(b),
                ap.most_shots,
                self.buildings[b].garrison_attack + self.garrison_attack_sum(b),
            );
            if arrows < 2 {
                v = v.wrapping_mul(2);
            } else {
                v /= 2;
            }
        }
        // **A building's three target arms read the target's own
        // object** (item 4565, `docs/COMBAT.md` §12.3; the listing
        // `64eb6e`..`64ebc6`): `cmpl $0, 0x24(%ecx)` is `ObjectData::damage`
        // of the target, unit or building, not its health against the
        // type's hits; `call *0xd8` is `UnitData::is_moving`, the head
        // order a move ([`Sim::is_moving`]), not a destination held; and
        // `call *0xcc`, `UnitData::is_supply`. A building answers both
        // slots with `Window::get_button`'s fold, zero. Row 43's Village
        // `2/2010` held the wounded Spearmen `1/46` (damage 4, its
        // `myhits` 126 over the type's 120) over `1/49`, whose head order
        // is a move and which held no destination, on run1787's 3298.
        if matches!(attacker, Obj::Building(_)) {
            let damaged = match target {
                Obj::Unit(u) => self.units[u].max_health != self.units[u].health,
                Obj::Building(b) => self.buildings[b].damage != 0,
            };
            if damaged {
                v = v.wrapping_mul(3) / 2;
            }
            if let Obj::Unit(u) = target {
                if self.is_moving(u) {
                    v /= 4;
                }
                if tp.is(role::IS_SUPPLY) {
                    v = v.wrapping_mul(5000);
                }
            }
        }
        let dmg = {
            let at = self.attacker_side(attacker);
            let tt = self.target_side(target, attacker);
            let pct = self.table_pct(attacker, target);
            // **The real bearing, not `find_angle(0, 0)`** (§46.5). The
            // decompiler prints the call with two zero arguments because
            // `find_angle@0092d130` takes its pair in `ecx`/`edx`, and the
            // listing loads them at `0064ebe7`–`0064ec00` as the target's
            // position less this object's. So the flank sector
            // `get_damage` step 19 reads is the attacker's own, and two
            // otherwise equal candidates at different bearings rank apart.
            let (from, to) = (self.pos_of(attacker), self.pos_of(target));
            // `splash` and `check_overkill` both 0 (`0064ebce`–`0064ebdf`):
            // the ranking never discounts a target another shooter has
            // just hit (item 601, `docs/COMBAT.md` §53).
            combat::get_damage_checked(
                &self.tables.tuning,
                &ap,
                at,
                &tp,
                tt,
                self.attack_of(attacker),
                self.armor_of(target),
                pct,
                find_angle(to.x - from.x, to.y - from.y),
                false,
                false,
                self.frame,
                &self.damage_mods(attacker),
            )
        };
        // **`0064ef4b`, both arms.** A human multiplies; a computer
        // leader on the lobby's own difficulty divides, and a candidate it
        // cannot hurt at all scores zero rather than dividing by nothing.
        if ai {
            if dmg == 0 {
                return 0;
            }
            v /= dmg;
        } else {
            v = v.wrapping_mul(dmg);
        }
        if is_build {
            // **Armed buildings, a computer's weight** (`0064f124`–`0064f1ed`,
            // item 1131, `docs/COMBAT.md` §12.3): `param_4` is the target
            // type's `attack`, zeroed for an ANTI_AIR target of an attacker
            // not of the air domain. Then `testb $0x4,
            // leader_flags` on the **attacker's** leader: a human (`jne`)
            // skips it, and a computer takes `+1,000,000` with the SIEGE
            // mask, else `×5`. Siege against armed adds `+100,000` for any
            // owner. A raider jumps past all of it (`if (bVar17) goto
            // LAB_0064f1ed`).
            let armed = t_attack != 0 && !(aa && !matches!(ap.domain, Domain::Air));
            // **A city takes the computer's weight only with someone
            // inside** (`64f171`–`64f199`, item 3615): a target whose
            // object flags carry `0x20` (a city) asks `num_inside(0)`, and
            // an empty one jumps to `64f1d1` past the `×5` and the
            // `+1,000,000`, keeping SIEGE's `+100,000`. It is the other
            // half of the class arm's city `×5` ([`Sim::building_class_weight`]):
            // with both, run1268's packet values the empty city `0/2000` at
            // 2787 for `1/27` where this crate read 2785; with the arm alone
            // the city counted `×25`, and the gate alone moved Great Lakes'
            // second game off its close (5930 → 5158, `1/9`'s strike).
            let empty_city = matches!(target, Obj::Building(b)
                if self.building_is_city(b) && self.num_inside(b) == 0);
            if armed && !raiding {
                let human = self
                    .cities
                    .nation
                    .get(self.owner_of(attacker) as usize)
                    .is_some_and(|n| n.human);
                if !human && !empty_city {
                    if ap.has(mask::SIEGE) {
                        v = v.wrapping_add(1_000_000);
                    } else {
                        v = v.wrapping_mul(5);
                    }
                }
                if ap.has(mask::SIEGE) {
                    v = v.wrapping_add(100_000);
                }
            }
        } else {
            if tp.combat_role {
                v = v.wrapping_mul(20);
            }
            // **A caster is weighed by what it is doing** (`0064ec6f`–`0064ed7b`,
            // `docs/COMBAT.md` §12.3, item 3142): a unit target whose type is
            // a spellcaster (`unit_flags2 & 2`) with no cast in its action
            // (`get_action`, order index `CAST_SPELL`) is `+6,000,000` if it
            // is a Spy; with a cast as its action it is `×20`, and `+10,000,000`
            // more when that cast's target is this very attacker. Run920's
            // Commando `0/7` sabotaging the Tank `1/7` outranks every decoy.
            if let Obj::Unit(u) = target
                && self.units[u].ty.is_some_and(|t| {
                    self.tables.unit_types[t].cols.unit_flags2 & crate::ai::ai_load::uflags2::CASTER
                        != 0
                })
            {
                let action = self.action_of(u).map(|i| &self.units[u].orders[i]);
                match action.map(|o| (o.index(), o.body)) {
                    Some((crate::orders::index::CAST_SPELL, crate::orders::Body::Cast(c))) => {
                        v = v.wrapping_mul(20);
                        if c.target == Some(attacker) {
                            v = v.wrapping_add(10_000_000);
                        }
                    }
                    _ => {
                        if self.unit_line_is(u, 0x3a) {
                            v = v.wrapping_add(6_000_000);
                        }
                    }
                }
            }
            // **The raid weights** (`0064edc4`–`0064eff9`): a raider wants
            // the economy. A peasant — exactly `PEASANTS`/`PEASANTSKOREAN`,
            // `ObjectData::is_peasant`, type `0x32`/`0x33` — or a caravan is
            // worth `+900,000` to a computer's raider and `+9,000,000` to a
            // human's; a computer's also takes a combat-role unit at
            // `+10,000`; anything else is worth a tenth.
            //
            // **A computer's raiding ship has its own arm** (`bVar3 &&
            // bVar16`, `0064edd8`–`0064ef64`; item 3662, `docs/AI.md` §342),
            // and a peasant is worth nothing extra in it:
            //
            // - a **Fireship** (`is(FIRESHIP)`, `0x150`) returns 0 for a
            //   fishing boat (`is(FISHERMEN)`, `0x13d`) and takes a tenth of
            //   a target that fires on the move (`unit_flags & 0x200000`);
            // - any other ship that fires on the move takes a Fireship at
            //   `+1,000,000`;
            // - otherwise a transport (`unit_flags & 0x10`) is `+900,000`, a
            //   fishing boat `+100,000`, a military role (`+0x2c8 &
            //   0x10000`) `+10,000`, and anything else stands.
            //
            // run1326's packet runs who=1's Galley `1/21` on 4567: its
            // re-search scores the Citizens `0/3` and `0/10` at 512 and 596,
            // where the land arm's `+900,000` made them 9512 and 9596 and
            // took the nearer.
            let peasant = matches!(target, Obj::Unit(u) if self.is_peasant(u));
            let sea_raider = raiding && ai_raider && matches!(ap.domain, Domain::Sea);
            if sea_raider {
                let line = |o: Obj, t: crate::tech::TypeId| matches!(o, Obj::Unit(u) if self.unit_line_is(u, t));
                let flags_of = |o: Obj| match o {
                    Obj::Unit(u) => self.units[u]
                        .ty
                        .map_or(0, |t| self.tables.unit_types[t].cols.unit_flags),
                    Obj::Building(_) => 0,
                };
                let moving_fire = |o: Obj| flags_of(o) & uflags::FIRES_ON_MOVE != 0;
                if line(attacker, FIRESHIP) {
                    if line(target, crate::units::think::fish::FISHERMEN) {
                        return 0;
                    }
                    if moving_fire(target) {
                        v /= 10;
                    }
                } else if moving_fire(attacker) && line(target, FIRESHIP) {
                    v = v.wrapping_add(1_000_000);
                } else if flags_of(target) & uflags::FLAG_TRANSPORT != 0 {
                    v = v.wrapping_add(900_000);
                } else if line(target, crate::units::think::fish::FISHERMEN) {
                    v = v.wrapping_add(100_000);
                } else if tp.combat_role {
                    v = v.wrapping_add(10_000);
                }
            } else if raiding {
                if peasant || tp.is(role::IS_CARAVAN) {
                    v = v.wrapping_add(if ai_raider { 900_000 } else { 9_000_000 });
                } else if ai_raider && tp.combat_role {
                    v = v.wrapping_add(10_000);
                } else {
                    v /= 10;
                }
            } else if tp.combat_role {
                v = v.wrapping_add(1_000_000);
            } else if tp.is(role::IS_SUPPLY) {
                v = v.wrapping_add(if matches!(attacker, Obj::Building(_)) {
                    4_000_000
                } else {
                    100_000
                });
            } else {
                v = v.wrapping_add(100_000);
            }
            if matches!(ap.domain, Domain::Land)
                && ap.has(mask::SIEGE)
                && !matches!(tp.domain, Domain::Sea)
                && !tp.has(mask::SIEGE)
            {
                v /= 10_000;
            }
            // **A Bark weighs ships by their line** (`0064f04f`–`0064f0fe`,
            // item 2205, `docs/GOLDEN.md` §80): a sea attacker of the Bark
            // line (`is(BARK)`, `0x143`) against a sea target takes a
            // four-hundredth of a Trireme-line one (`is(TRIREME)`, `0x154`;
            // `imul 0x51eb851f; sar 7`, a signed `/ 400`) and forty times a
            // transport (`unit_flags & 0x10`, `lea; shl 3`). Every human or
            // computer Bark, raiding or not: the arm sits past the raid
            // weights' join. run835's `0/7` takes the Bark `1/8` at 2,082
            // units over the Trireme `1/6` at 768 on 634.
            //
            if matches!(ap.domain, Domain::Sea)
                && matches!(tp.domain, Domain::Sea)
                && ap.is(role::IS_BARK)
            {
                if tp.is(role::IS_TRIREME) {
                    v /= 400;
                } else if let Obj::Unit(u) = target
                    && self.units[u].ty.is_some_and(|t| {
                        self.tables.unit_types[t].cols.unit_flags & uflags::FLAG_TRANSPORT != 0
                    })
                {
                    v = v.wrapping_mul(40);
                }
            }
            // **The target's `full + 1`** (`0064f107`–`0064f11b`, item
            // 3385): every unit target's score, Bark or not, is divided
            // by its [`crate::Unit::full`] plus one, `idiv` toward zero.
            if let Obj::Unit(u) = target {
                v /= i32::from(self.units[u].full) + 1;
            }
        }
        if v < 0 {
            v = 9_999_999;
        }
        // **`in_range` is the caller's permission to test, not its verdict.**
        // `0064f1ed` reads `param_3 != 0 && !raiding` and then calls
        // `is_in_range` *itself*; a candidate the search deemed in range
        // without testing (every candidate of a non-guarding unit that is
        // not STAND_GROUND) is the one this arm actually measures. Reading
        // it the other way round made the golden record's three candidates
        // score equal — see `docs/COMBAT.md` §18.
        //
        // **And the test is the slot's, never the health's** (item 5264,
        // `docs/RECGAME.md` §143): `compare_target@0064e5c0:519`–`:524`
        // calls the eight-argument `ObjectData::is_in_range@006486b0` from
        // its own point with no margin, whose head tests `flags & 1` alone
        // ([`Self::is_in_range_struck`]). Row 26's Cruiser `3/209` (TI 330)
        // re-searches on 7772 with its target, the site `2/2076`, at
        // `damage` 15 over `construct_hits` 11: theirs keeps it at 20,
        // where the health term divided it by five to the floor 15 and
        // `2/2054` took the search.
        if in_range && !raiding && !self.is_in_range_struck(attacker, target) {
            v /= 5;
        }
        v = v.wrapping_add(99) / 100;
        if v > 100_000 {
            v = 100_000 + (v - 99_996) / 5;
        }
        if v < 15 {
            v = 15;
        }
        // **A detected decoy is worth 1** (`64f2c1`..`64f2f9`, item
        // 4717, `docs/RECGAME.md` §12.3): after the floor, a unit target
        // (vslot `+0x18`) with `unit_masks & 1` that
        // `UnitData::is_detected@0060a630` answers for the searcher's own
        // leader returns 1, ahead of the air arm below. run1845's packet
        // (row 83, logger frame 3715): the Anti-tank Rifle `2/125` scores
        // the decoy Light Tank `1/38` at 1, where this crate's wrapped
        // threat product made it 376,354, and takes the real `1/24` at
        // 104,679.
        if let Obj::Unit(u) = target
            && self.units[u].decoy
            && self.unit_detected(u, self.owner_of(attacker))
        {
            v = 1;
        }
        if matches!(tp.domain, Domain::Air) && !ap.has(mask::ANTI_AIR) {
            v = 2;
        }
        v
    }
}
