//! The movement step: `process_movement`, the crew and the follower
//! (`docs/MOVEMENT.md`; `docs/STRUCTURE.md` §3, `movement/`).
//!
//! Moved out of `lib.rs` unchanged by item 4014 (`docs/STRUCTURE.md` §5, move 6).

use crate::*;

impl Sim {
    /// **A figure off the map still moves the bits** (item 5028,
    /// `docs/RECGAME.md` §20.5, `docs/COLLISION.md` §25.1):
    /// `Guy::move@005d9240`'s guy 0 ends in `Guy::set_new_location(its
    /// target, 0)` (`LAB_005d96cb`), and `Guy::set_new_location@005d86f0`
    /// gates `CollCheck::move_unit(old, new, coll_size)` on the domain,
    /// `guy_num < squad_size` and a unit-cell change, never on the unit
    /// being on the map. A unit that went inside in its own work has had its
    /// disc cleared by `remove_from_world` at guy 0's point, and its figures
    /// still take `Guy::process` that frame ([`Sim::process_unit`]'s inside
    /// arm): a figure a cell behind its unit steps onto it, and the set
    /// pass paints the new disc's far row, owned by no one after. Row 81's
    /// Supply Wagon `1/158` (TI 63, land) garrisons on 7683 with its figure
    /// at unit cell (639, 433) and its unit at (639, 434); theirs holds
    /// (637, 436), world record 1659, `block.body` byte 26 `0x10`.
    /// `from` is the figure's point before the frame's step.
    pub(crate) fn coll_follow_off_map(&mut self, u: usize, from: Pos) {
        let unit = &self.units[u];
        if !unit.alive() || unit.on_map || unit.coll_at.is_some() {
            return;
        }
        let to = unit.movement.body.pos;
        self.coll_move(u, from, to);
    }

    /// [`turning_of`] for a type this simulation holds.
    pub fn turning_for(&self, ty: usize) -> movement::Turning {
        turning_of(&self.tables.unit_types[ty])
    }

    /// The body's frame, `Guy::move` through `Guy::process`, which
    /// `Unit::process` reaches after the order step: the body lands on where
    /// the unit *now* is. The unit step itself is the move order's
    /// (`orders::do_move`), in the same frame and before this.
    pub(crate) fn process_movement(&mut self, i: usize) {
        let (guy_mark, squad, len) = self.guy_walk_counts(i);
        let mut stack = [0usize; 16];
        let mut n = 0usize;
        let mut overflow: Option<Vec<usize>> = None;
        for g in crate::units::anim::process_walk(guy_mark, squad, len) {
            if let Some(v) = &mut overflow {
                v.push(g);
            } else if n < stack.len() {
                stack[n] = g;
                n += 1;
            } else {
                let mut v = Vec::with_capacity(n + 8);
                v.extend_from_slice(&stack);
                v.push(g);
                overflow = Some(v);
            }
        }
        match overflow {
            Some(walk) => self.process_movement_on(i, &walk),
            None => self.process_movement_on(i, &stack[..n]),
        }
    }

    /// [`Sim::process_movement`] on the figures `Guy::process` runs on, in
    /// [`anim::process_walk`]'s order.
    pub(crate) fn process_movement_on(&mut self, i: usize, walk: &[usize]) {
        // `Guy::process@005e0230:28`'s `guy_flags & 0xfffd`, after
        // `Guy::move`: the head stands for it because nothing in this
        // walk sets [`Movement::turned`] (item 4453). Its value is read
        // first: a push's `do_turn` since the last clear is half of the
        // bit `Guy::move` gates its standing turn on (below).
        let pushed = self.units[i].movement.turned;
        self.units[i].movement.turned = false;
        let unit = &self.units[i];
        let m = unit.movement;
        let facing = m.facing;
        let heading = m.heading;
        let pos = unit.pos;
        // `Guy::move`'s animation half runs on the body as it stood before
        // the follow: a body away from its destination starts the walk, one
        // standing on it a frame after arriving goes idle (`anim.rs`).
        let was_at_des = m.body.pos == pos;
        // `Guy::move@005d9240:44–50`'s head, on every figure `Guy::process`
        // runs: `last_x`/`last_y` and `last_angle` from the figure's point
        // and facing before this frame moves or turns it (the guys line's,
        // `docs/CHECKSUM.md` §16; nothing in the simulation reads them).
        //
        // **Each figure's head is its own**, run when `Guy::process` reaches
        // it in the walk, so a trackless crew figure after guy 0 is read
        // *after* guy 0's `Guy::move`: guy 0's turn there
        // (`turn_towards → Guy::do_turn@005d97a0`) writes the angle of
        // every crew figure with no track (`:37`), and the crew figure's
        // own head then copies that angle. Those take their `last` below,
        // once guy 0's turn is known (item 4260: run1597's Caravan `1/14`
        // on 10541, guys 1 and 2 `last_angle` 682461312 ours, 968792448
        // theirs, guy 0 682461312 on both).
        let mut seen_lead = false;
        let mut late: Vec<usize> = Vec::new();
        for &g in walk {
            let Some(guy) = self.units[i].guys.get_mut(g) else {
                continue;
            };
            if g == 0 {
                seen_lead = true;
            } else if seen_lead && g >= crate::units::anim::SQUAD_SIZE && guy.follow.is_none() {
                late.push(g);
                continue;
            }
            guy.last = Some(match guy.follow {
                Some(f) => (f.body.pos, f.facing),
                None => (guy.point(m.body.pos), guy.own_angle.unwrap_or(m.facing)),
            });
            guy.move_head_heights();
            if guy.follow.is_none() {
                guy.parked_move(m.body.pos);
            }
        }
        // `Guy::move:55`'s `des_angle == angle` — the heading against the
        // facing, read before this frame's turn. It decides both the
        // arrival's animation arm and whether the crew's destination is
        // rewritten below.
        let facing_settled = facing == heading;
        // The body's rate is mode 1: the base, always. It reads `last_speed`
        // — but **a body already standing on its unit reads a zero**, because
        // `Guy::move@005d9240:53` writes `last_speed = 0` at the head of its
        // at-des branch, ahead of everything else in it and so ahead of
        // `turn_towards`. That is not bookkeeping: `GuyData::turn_speed:29`
        // returns `0x80000000` — instant — for `last_speed == 0` on a foot or
        // mounted type (`guy_flags & 0x10`), so **a standing body swallows
        // whatever turn it is owed in one frame**, however large. The frame it
        // arrives on still reads the step it just took, so the turn is one
        // frame and not two: `docs/SYNC.md` §3.11's arrival pair, whose second
        // draw the third frame would have made a third.
        // **`guy_flags & 2` on entry**: set by every `Guy::do_turn` that
        // moved the angle since the last `Guy::process` cleared it — the
        // unit's own step this frame (the facing off `frame_facing`) or a
        // push by another unit ([`Movement::turned`]). The facing alone
        // misses a pair of pushes that cancel (item 5196,
        // `docs/RECGAME.md` §79): row 105's `4/0` (TI 272, land) is turned
        // 505123840 → 696011264 → 505123840 by two boat pushes after its
        // walk on 6483, both dumps print `guy_flags` 10 on 6484, and
        // `Guy::move@005d9240`'s standing `turn_towards` (`LAB_005d9362`)
        // is skipped on it.
        let turned = facing != m.frame_facing || pushed;
        let turning = movement::Turning {
            packed: self.units[i].combat.packed,
            ..m.turning
        };
        let rate = movement::turn_speed(
            &self.tables.tuning,
            &turning,
            if was_at_des { 0 } else { m.body.last_speed },
            m.body.avg_speed,
            movement::TurnMode::Body,
        );
        let mut follow = movement::body_follow(m.body, facing, pos, heading, turned, rate);
        if !self.world.accepts(follow.body.pos) {
            follow.body.pos = m.body.pos;
        }
        // `Guy::move:109`'s `turn_towards(des_angle, …, 1)`, which hands
        // `Guy::do_turn` the same override `move_step`'s two turn-in-place
        // arms do — so a standing guy owed a turn asks for its turn
        // animation here as well, and pays the idle roll if it has none
        // (`docs/ANIM.md` §4.8). The gate is the original's own: `guy_flags
        // & 2` clear, which is `turned`, and the body on its unit. It runs
        // inside guy 0's turn in `guys_follow`, before the crew's own
        // `Guy::move` (item 1429).
        let mut turn =
            (was_at_des && !turned && !facing_settled).then_some((facing, follow.facing, heading));
        // **Where a crew guy is told to be**, written before the figures
        // run because `Guy::move` writes it in guy 0's own step and
        // `Guy::process` runs the figures in slot order: a tracked figure
        // later in the array than guy 0 finds its destination already
        // rewritten (item 1510). The write is the one below, moved up; it
        // reads the unit's position and the frame's new facing, neither of
        // which a figure's animation touches.
        //
        // **The standing arm's write is the turn's, and the turn is gated**
        // (item 4846, `docs/RECGAME.md` §13.2): `Guy::move@005d9240`'s
        // at-des branch reaches the crew only through `turn_towards →
        // do_turn → Guy::set_angle`, behind `guy_flags & 2` clear
        // (`LAB_005d9362`), which is `turned` here. A body `move_step`'s
        // own `do_turn` already moved this frame keeps the crew where the
        // last loop of the frame left it: an arrival's `set_angle(mo->angle)`.
        // Row 53's Senator `1/14` (TI 353, land) on 10758: the arrival lays
        // its two crew at angle 0, theirs walk there; this write laid them
        // back on the step's bearing and they stood.
        if !was_at_des || (!facing_settled && !turned) {
            let pos = self.units[i].pos;
            self.crew_des(i, pos, follow.facing, false);
        }
        self.guys_follow_on(i, walk, was_at_des, &mut turn);
        // A helicopter's figure height (item 1048): `Guy::move:47`'s
        // `last_z = z` at its head, and the moving arm's
        // `Guy::set_new_location(·, 0)` (`:190`) climbs it at the body's
        // new point ([`Sim::helicopter_climb`]). SEAM: `:46`'s
        // `guy_flags & 0x40` exemption, and the write for other figures.
        if self.is_helicopter(i) {
            self.units[i].airframe.last_z = self.units[i].airframe.z;
            if !was_at_des {
                self.helicopter_climb(i, follow.body.pos);
            }
        }
        // A unit with no figure to walk keeps the turn's mark where it was.
        if let Some((was, to, heading)) = turn {
            self.mark(crate::units::anim::SITE_TURN_STAND);
            self.do_turn_anim(i, was, to, heading);
        }
        let unit = &mut self.units[i];
        unit.movement.facing = follow.facing;
        // The trackless crew's heads, after guy 0's turn (above). A turn
        // of guy 0's turned them with it (`Guy::do_turn@005d97a0:37`); a
        // figure guy 0 did not turn keeps its own angle (item 5201).
        let lead_turned = follow.facing != facing;
        for g in late {
            let guy = &mut unit.guys[g];
            if lead_turned {
                guy.own_angle = None;
            }
            let angle = guy.own_angle.unwrap_or(follow.facing);
            guy.last = Some((guy.point(m.body.pos), angle));
            guy.move_head_heights();
            // Its own `last_speed` (`Guy::move@005d9240`'s trackless arm,
            // `LAB_005d96cb`, or `:54`'s zero on its `des`): a parked
            // figure's remainder, else guy 0's own step this frame.
            let own_last = match guy.parked {
                Some(p) if p.at != p.des => {
                    crate::world::vector_dist(p.des.x - p.at.x, p.des.y - p.at.y)
                }
                Some(_) => 0,
                None => follow.body.last_speed,
            };
            // A parked figure's own `Guy::move` (item 5193): to the `des`
            // guy 0's crew loop wrote above, which is guy 0's point.
            guy.parked_move(pos);
            // And its own two speeds (`:187`, `:235`–`:236`, items 5469 and
            // 5488): a pair equal to guy 0's on guy 0's point is guy 0's
            // again ([`Guy::own_speed`]).
            if let Some(own) = guy.own_speed {
                let own = own.step(own_last);
                let lead = crate::units::anim::OwnSpeed::of(&follow.body);
                guy.own_speed = (guy.parked.is_some() || own != lead).then_some(own);
            }
        }
        // **`guy_flags & 2` is cleared here, after `Guy::move`**
        // (`Guy::process@005e0230:28`), not at the head of the unit's
        // process. `Guy::do_turn@005d97a0` sets it on any turn that moves
        // the angle, whoever calls it, so a push turned by a unit processed
        // earlier in the frame keeps the pushed body from taking its own
        // turn in `Guy::move:108` this frame, and one turned later in the
        // frame keeps it from the next. East Indies' General `1/138` on
        // 4336: the Catapult `1/124` pushes it one half-rate step before
        // its own process, and the body turns no further (item 3571,
        // `docs/AI.md` §310).
        unit.movement.frame_facing = follow.facing;
        // Guy 0's `Guy::move` has turned the crew with it, or there was
        // nothing to turn ([`Movement::crew_des`]) — **unless it stood on
        // its point already turned** (item 4929, `docs/RECGAME.md` §17.2):
        // the at-des branch reaches the crew only through `turn_towards →
        // do_turn` behind `guy_flags & 2` clear (`LAB_005d9362`), and the
        // moving arm only through `Guy::set_new_location`'s crew loop
        // (`005d86f0`, `+0x64` from guy 0's `+0x18`). A body `move_step`'s
        // own `do_turn` moved this frame takes neither, so an arrival's
        // `set_angle(mo->angle)` after that turn leaves every trackless
        // crew figure told the arrival's angle at the dump. Row 58's
        // Trebuchet `1/250` (TI 266, land) on 7026: its three crew hold
        // `des_angle` −1741029376 and walk, theirs'; this clear stood them.
        if !(was_at_des && turned) {
            unit.movement.crew_des = None;
        }
        unit.movement.body = follow.body;
        // `Guy::move`'s `Guy::set_new_location` is what moves the
        // collision disc (`CollCheck::move_unit`, its only caller): the
        // bits follow guy 0 here, not the unit's own step
        // (`docs/COLLISION.md` §16).
        self.coll_follow(i);
        self.coll_follow_off_map(i, m.body.pos);
        // **Where a crew guy is told to be**, and it is written twice
        // over — the two arms of `Guy::move` reach it by different
        // functions and both end in the same rotation:
        //
        // - **moving**: `Guy::set_new_location(des, 0)`, whose crew loop
        //   (`005d88da–005d89cc`) rewrites `des_angle` and `des` from guy
        //   0's own **new** position and facing. The snap flag is zero, so
        //   the crew is told where to be and not put there.
        // - **standing but still owed a turn**: `Guy::turn_towards →
        //   do_turn → Guy::set_angle(new facing, 0)`, whose crew loop
        //   (`005d90ad–005d9192`) is the same rotation about guy 0's
        //   position, with the angle it has just turned to. `do_turn` is
        //   called whether or not the facing actually moved.
        //
        // And **not written at all** on the third: a standing guy 0 whose
        // facing has reached the heading takes `Guy::move:55`'s settled
        // arm straight to the average, past the turn — so the crew keeps
        // the point it was last given and walks on toward it. That is the
        // whole of why a scout's dog is still walking four frames after
        // the man has stopped.
        //
        // Guy 0's position after either arm is the unit's own, so the two
        // are one expression here — written above, ahead of the figures
        // ([`Sim::guys_follow_on`] runs the tracked ones in their slots).
        // `Guy::process@005e0230:30–56`, right after `Guy::move`: a pivot
        // figure (`guy_flags & 0x100`, its type has `<RESTRICTION>` rows)
        // turns each turret toward where `set_all_pivots` last told it,
        // 15° a frame, snapping inside 15°, and sets the node's bit once
        // there (`docs/COMBAT.md` §55.3).
        if self.units[i]
            .ty
            .and_then(|t| {
                self.roster
                    .art
                    .pivots
                    .get(&self.tables.unit_types[t].type_index)
            })
            .is_some_and(|n| !n.is_empty())
        {
            for g in &mut self.units[i].guys {
                g.turret.step();
            }
        }
        // `Guy::process`'s own tail: the sixty-fourth-frame repaint of the
        // collision block (`docs/COLLISION.md` §2.2). It reads the body as
        // `Guy::move` has just left it, which for guy 0 is the unit's own
        // position.
        self.coll_repaint(i);
        // And the same block's last line, `Guy::process@005e0230:120`:
        // a standing guy on its sixty-fourth frame forgets the in-danger
        // mark `Unit::set_in_danger` gave it (`docs/ORDERS.md` §22).
        // The flag is guy 0's (`set_in_danger` sets no other), so guy
        // 0's gate is the whole clear: a crew figure has none to drop.
        if crate::movement::collide::repaint_due(
            self.frame,
            self.units[i].index,
            self.units[i].movement.body.avg_speed,
        ) {
            self.units[i].guy_flag_0x20 = false;
        }
    }

    /// **The crew loop**, which is the same eight lines in three places
    /// and belongs to guy 0 in all of them: `Guy::set_angle@005d9010`
    /// (`005d90ad`–`005d9192`), `Guy::set_new_location@005d86f0`
    /// (`005d88da`–`005d89cc`) and `Unit::init`'s seating. Every guy past
    /// `squad_size` is told an angle and a point — `des_angle = angle`,
    /// `des = from + rotate(track, angle)`, each axis clamped into the
    /// world — and nothing else about it is touched.
    ///
    /// `from` is guy 0's own `x` / `y`, which is the unit's position on
    /// every frame the unit's step was taken.
    ///
    /// **`snap` is the callers' `param_3`**, and where it is set the crew
    /// is not told the point but *put* on it: the loop then runs
    /// `set_angle(crew, des_angle, 1)` and `set_new_location(crew, des,
    /// 1)`, which write the figure's facing and its body outright. Only
    /// the two teleporting callers carry it —
    /// `Unit::set_new_location(…, 1, …)`, which is `Unit::init`'s seating
    /// and `resolve_unit_collision`'s cell-centre snap
    /// (`docs/COLLISION.md` §6 step 6) — and `Unit::set_angle(…, 1)`,
    /// which `Unit::do_cast`'s turn to its target is (item 3920,
    /// [`Sim::unit_set_angle_as`]). Every other `Unit::set_angle` call this
    /// crate makes, and `Guy::move`'s, pass zero.
    pub(crate) fn crew_des(&mut self, u: usize, from: Pos, angle: movement::Angle, snap: bool) {
        let bound = Pos::new(
            self.world.width() * world::UNITS_PER_CELL,
            self.world.height() * world::UNITS_PER_CELL,
        );
        for (g, guy) in self.units[u].guys.iter_mut().enumerate() {
            // A parked trackless figure is told guy 0's point (`:81–82`,
            // a zero track) and, on a snap, put there (item 5193).
            if let Some(p) = &mut guy.parked {
                p.des = from;
                if snap && g >= crate::units::anim::SQUAD_SIZE {
                    guy.parked = None;
                }
            }
            let Some(f) = &mut guy.follow else {
                // **A trackless crew figure takes the snap's `last_angle`
                // too** (item 5159, `docs/RECGAME.md` §48): the loop
                // runs from `squad_size` whatever the track, and its
                // `set_angle(crew, des_angle, 1)` writes `+0x1c` beside
                // `+0x18`. Its facing is the unit's here, so nothing else
                // is held. Row 112's German Artillery `7/182` (TI 270),
                // born on 11887 facing 1547173888: guys 1 and 3 print
                // that `last_angle` in theirs (run2236), where ours kept
                // the seat's `INITIAL`.
                if snap && g >= crate::units::anim::SQUAD_SIZE {
                    guy.last = guy.last.map(|(point, _)| (point, angle));
                    // `set_angle(crew, des_angle, 1)` writes its `+0x18`
                    // (item 5201).
                    guy.own_angle = None;
                }
                continue;
            };
            let track = f.track;
            f.des_angle = angle;
            f.des = movement::follower_des(from, angle, track, bound);
            if snap {
                f.facing = angle;
                f.body.pos = f.des;
                // Guy::set_angle snaps last_angle too. Run1827's Senator
                // has two crew with different incoming angles on 10206.
                guy.last = guy.last.map(|(point, _)| (point, angle));
            }
        }
    }

    /// `Guy::set_new_location(…, 1)`'s `param_3` copy for every figure of
    /// unit `u` (`005d86f0:66–70`): `last_x`/`last_y` become the point it
    /// was just put on and `last_z` its new `z`, which the guys line reads
    /// off that point. `Unit::set_new_location@005f8d20` hands its own
    /// `param_3` to each squad figure (`:162`, `:234`) and guy 0's crew
    /// loop hands `1` to each crew figure, so the copy reaches them all.
    /// This copy keeps the angle written by [`Sim::guy_set_angle`] or a
    /// tracked figure's [`Sim::crew_des`] snap.
    /// Item 4449: a computer's captain re-seated from its trainer's exit to
    /// its gather point's spot (`Unit::come_out@00617c10:1069`) kept
    /// `last` on the exit, run1724's Citizen `3/6` on 107.
    pub(crate) fn guys_last_on_point(&mut self, u: usize) {
        let m = self.units[u].movement;
        for g in &mut self.units[u].guys {
            g.parked = None;
            let (at, facing) = g
                .follow
                .map_or((m.body.pos, m.facing), |f| (f.body.pos, f.facing));
            let angle = g.last.map_or(facing, |(_, a)| a);
            g.last = Some((at, angle));
            g.seat_heights();
        }
    }

    /// One crew guy's own frame — `Guy::process → Guy::move` for a guy
    /// with a track offset, which runs after guy 0's and reads the `des`
    /// guy 0 has just written.
    ///
    /// The two arms are `Guy::move`'s own. Standing on its destination it
    /// writes `last_speed = 0` and turns toward `des_angle` — its
    /// `guy_flags & 2` is never set by anything else, because
    /// `Guy::do_turn@005d97a0:37` recurses only into the crew that has
    /// *no* track, so the turn is never skipped. Walking, it is
    /// [`movement::follower_step`]. `docs/MOVEMENT.md`, "The follower's
    /// destination".
    pub(crate) fn process_follower(&mut self, i: usize, g: usize) {
        let Some(f) = self.units[i].guys[g].follow else {
            return;
        };
        // `Guy::move:203` — `GuyData::get_speed`, which is the unit's
        // `get_speed(x, y, 1)` asked at **this figure's** point: the
        // order scale and the slow ground, never the group cap
        // (`docs/MOVEMENT.md`, "The crew's speed"). The type's base
        // speed stepped a guarding computer's crew a quarter slow.
        // Its `+9` for a squad figure on a group order is
        // [`orders::guy_speed_steps`]'s; `g` is this figure's `guy_num`.
        let speed = orders::guy_speed_steps(
            &mut (),
            g as i32,
            |_| self.get_speed_at(i, f.body.pos, 1),
            |_| crate::units::anim::SQUAD_SIZE as i32,
            |_| !self.units[i].orders.is_empty(),
            |_| self.current_order(i).is_some(),
            |_| {
                matches!(
                    self.order_type(i),
                    orders::index::GROUP_MOVE
                        | orders::index::GROUP_ATTACK_TO
                        | orders::index::GROUP_PATROL
                )
            },
        );
        let at_des = f.body.pos == f.des;
        self.guy_follow_anim(i, g, at_des, f.facing == f.des_angle);
        // A tracked crew guy's rate is [`movement::CREW_TURN_SPEED`] and
        // nothing else: `GuyData::turn_speed` returns it before the
        // instant-from-a-stop test, so neither the type's `TURN_SPEED`
        // nor a zero `last_speed` is read for this guy at all.
        let rate = movement::CREW_TURN_SPEED;
        let mut next = f;
        if at_des {
            next.body.last_speed = 0;
            if next.facing != next.des_angle {
                // `Guy::move:109` again, and for this guy in its own right
                // (`docs/ANIM.md` §4.8): the standing arm's
                // `turn_towards(des_angle, ..., 1)` hands `Guy::do_turn`
                // the same override guy 0's does. The gate `guy_flags & 2`
                // is always open here — the only writer is `do_turn`, and
                // `do_turn@005d97a0:37` recurses into the crew that has
                // **no** track, never this one — so a tracked crew figure
                // of a packing type asks for a turn animation it has not
                // got and pays the idle roll.
                let was = next.facing;
                next.facing = movement::turn_towards(next.facing, next.des_angle, rate).0;
                self.mark(crate::units::anim::SITE_TURN_STAND);
                self.guy_do_turn_anim(i, g, was, next.facing, next.des_angle);
            }
            next.body.avg_speed = (next.body.avg_speed * 3 + next.body.last_speed) / 4;
        } else {
            let (facing, body) = movement::follower_step(f.body, f.facing, f.des, rate, speed);
            next.facing = facing;
            if let Some(mut body) = body {
                if !self.world.accepts(body.pos) {
                    body.pos = f.body.pos;
                }
                next.body = body;
                self.units[i].guys[g].stopped = false;
            }
        }
        self.units[i].guys[g].follow = Some(next);
    }
}
