//! The actions: every `Group::action_*` (`CommandPackage::process_*`), from swarm and build to move, siege, guard, patrol, flight and attack (STRUCTURE §5, move 7).

use super::*;

impl Sim {
    // ------------------------------------------------------------------
    // The actions
    // ------------------------------------------------------------------

    /// `Group::action_swarm_around@0070fbe0` at **`QUEUE_NEW`** or
    /// **`QUEUE_LAST`** — the position a player's drop issues a build at
    /// (`Group::action_build@00707510`, `docs/GOLDEN.md` §26) and the one
    /// `finish_insert` re-issues a build or a repair at (§24). The two
    /// are one arm of the original: the member's approach is
    /// `add_move_facing_order` at the swarm's own position (`QVar16 =
    /// param_3`), so `QUEUE_NEW` clears each member's list first, and the
    /// order goes in behind it at `QUEUE_LAST` either way.
    ///
    /// The members are walked twice, land (`domain` 0) first and sea
    /// second; an air member is never taken. A citizen (`0x32`/`0x33`)
    /// gets the approach and the order ([`Sim::swarm_around_last`]).
    /// The approach is an `EXPLORE_TO` for a building under a computer
    /// (`local_40 = ~(leader_flags >> 1) & 2 | 1`) and a `MOVE_TO`
    /// otherwise.
    ///
    /// A member that can cast `0x293` (a Militia) is a builder too, and
    /// takes the Civilian between its approach and its order
    /// ([`Sim::swarm_around_last`], item 1167, `docs/GOLDEN.md` §49).
    ///
    /// SEAM, none reached by a capture on file: the non-builders, which
    /// the original gathers into a scratch group and sends `MOVE_TO` the
    /// site at `QUEUE_NEW`; a builder already inside a building
    /// (`count_inside`), which goes with them;
    /// the gather filter (`local_30`, the group's idle citizens, against a
    /// member whose action is a gather); and `is_busy`, a member mid-cast
    /// or boarding. `finish_insert`'s one reach on file is a goody box's
    /// one-member group whose member was just halted. **`QUEUE_FIRST`**
    /// is the original's re-entry (`set_up_insert`, `action_halt`, this
    /// arm at `QUEUE_NEW`, `finish_insert`), which a group command on file
    /// never passes; it is taken here member by member through
    /// [`Sim::swarm_around`], the shape `do_build`'s re-entry has.
    pub(crate) fn group_action_swarm_around(
        &mut self,
        g: &Group,
        b: usize,
        pos: QueuePos,
        body: Body,
        action: bool,
    ) {
        let Some(who) = self.buildings.get(b).map(|bd| i32::from(bd.owner)) else {
            return;
        };
        let order = if matches!(body, Body::Repair(_)) {
            crate::orders::index::REPAIR as i32
        } else {
            crate::orders::index::BUILD_AT as i32
        };
        let queue = match pos {
            QueuePos::First => 0,
            QueuePos::Last => 1,
            QueuePos::New => 2,
        };
        crate::groups::swarm_around_view::action_swarm_around_steps(
            &mut crate::groups::swarm_around_view::SimSwarm::new(self, g),
            b as i32,
            who,
            queue,
            order,
            i32::from(action),
        );
    }

    /// `Group::action_build@00707510` (`docs/GOLDEN.md` §26): a player's
    /// drop. The group must be on the map; the type must be available
    /// (`LeaderData::type_avail(t, 1) == 4`); then the site, the city
    /// limit and the price are [`Sim::place_building`]'s, in the
    /// original's order of refusal — `validate_build`'s snap,
    /// `blocked_site` and `can_afford`, the city limit, and the loop's
    /// snap, `blocked_site`, price and `Objects::init_build`. The loop
    /// runs once: `action_build` pushes one `PathData`, the first point,
    /// and nothing else pushes. A placed site is swarmed at the command's
    /// position with `BUILD_AT` and the action bit
    /// ([`Self::group_action_swarm_around`]). Returns the site.
    ///
    /// SEAM: the scenario's free-building semaphore, the feedback and
    /// the sounds, and `ignore_orders`; none is reached by a capture on
    /// file.
    pub fn group_action_build(
        &mut self,
        g: &Group,
        at: Pos,
        ty: usize,
        pos: QueuePos,
    ) -> Option<usize> {
        if !self.group_is_on_map(g) || !g.list.iter().any(|&u| self.units[u].alive()) {
            return None;
        }
        let tree = self.tables.build_types[ty].tree?;
        if self.type_avail(g.who, tree) != crate::tech::AVAILABLE {
            return None;
        }
        // `snap_center(.., who)` ahead of `blocked_site`, in
        // `validate_build` and in the loop alike (`00707834`): a Dock, Mine
        // or Woodcutter's Camp on a refused tile moves to the first spiral
        // tile the same test clears (item 4498).
        let at = self.snap_center_placed(ty, at, Some(g.who));
        let b = self.place_building(g.who, ty, at).ok()?;
        self.group_action_swarm_around(g, b, pos, Body::Build(b), true);
        Some(b)
    }

    /// `Group::set_up_insert@0070e520` (§6.2, §17): the **leader's**
    /// action-flagged orders, copied aside ahead of a halt. An attack copy
    /// carries its own `(ox, whom, uid)` and mandatory byte, which
    /// `finish_insert`'s case 10 re-issues (item 5042). A route's copy is
    /// null (`copy_order@0072f900`, item 5663). The original copies from the
    /// last order to the first, which is the order the pool is asked in.
    pub(crate) fn group_set_up_insert(&mut self, g: &Group) -> Insert {
        let mut saved = Vec::new();
        if let Some(l) = self.group_find_leader(g) {
            let orders = self.units[l].orders.iter().rev();
            for o in orders.filter(|o| o.has(flag::ACTION)) {
                saved.push(super::state::copy_order(o, &mut self.orders.patrols));
            }
        }
        saved.reverse();
        Insert { saved }
    }

    /// `Group::finish_insert@0070e620` (§6.2, §17): each copy
    /// [`Self::group_set_up_insert`] saved, re-issued as a **group**
    /// action at `QUEUE_LAST`. The dispatch is
    /// [`crate::groups::finish_insert_view::finish_insert`], swept against the
    /// original (item 3372); this crate's view over the copies is
    /// [`SimInsert`].
    pub(crate) fn group_finish_insert(&mut self, g: &Group, insert: Insert) {
        let Insert { saved } = insert;
        let seated = Self::seat_of_group(g).is_some_and(|seat| *self.seat_list(seat) == g.list);
        let mut v = SimInsert {
            sim: self,
            g: g.clone(),
            seated,
            saved: saved.into(),
            cur: None,
        };
        crate::groups::finish_insert_view::finish_insert(&mut v);
    }

    /// `Group::action_halt(mask)` (§7): the steps of [`crate::groups::halt_view`]
    /// over this simulation.
    pub fn group_action_halt(&mut self, g: &Group, mask: i32) {
        let mut view = crate::groups::halt_view::SimHalt {
            sim: self,
            g,
            command: false,
        };
        crate::groups::halt_view::action_halt_steps(&mut view, mask);
    }

    /// **`CommandPackage::process_halt@00949140`**'s one call,
    /// `Group::action_halt@0070d0c0(0)` on the package's group (item 5490,
    /// `docs/CLIENT_INPUT.md` §110): [`Self::group_action_halt`] with the
    /// member's `unit_masks & 0x100` cleared, so a unit that explores on
    /// its own stays where a person halts it.
    pub fn process_halt(&mut self, g: &Group) {
        let mut view = crate::groups::halt_view::SimHalt {
            sim: self,
            g,
            command: true,
        };
        crate::groups::halt_view::action_halt_steps(&mut view, 0);
    }

    /// **`Group::action_unitmask@006fcb90(mask, set)`** for the one mask a
    /// recording carries, `0x100` (item 4291, `docs/CLIENT_INPUT.md` §31.1,
    /// `docs/SCOUT.md` §13 item 8), and the air repeat's `0x200000` (item
    /// 5499, §110.5), which walks every live member, a plane too, and
    /// writes the bit alone; returns the members it toggled, and 0
    /// for any other mask, which this crate does not carry. `set` is never
    /// read. Over the live members, a plane (vslot `+0xc0`) skipped: the
    /// first member's bit decides (clear, it is set; set, it is cleared),
    /// and a member after one that cleared is cleared too. Each member then
    /// takes `flags |= 0x10` ([`crate::Unit::cant_reach`]), its path
    /// stack's length `+0xc0` to 0, `close_orders(0)`,
    /// `clear_partial_path` and `update_action`, whichever way its bit
    /// went. SEAM: `unit_masks &= ~0x4000000`, the human block's
    /// scout-idle message bit, is the console's and is not carried.
    pub fn group_action_unitmask(&mut self, g: &Group, mask: i32) -> usize {
        let mut set = true;
        let mut n = 0;
        if mask == 0x20_0000 {
            for &u in &g.list {
                // `:24`-`:26`: vslot `+8`, the slot's bit.
                if !self.units[u].open() {
                    continue;
                }
                set = set && !self.unit_repeats_air(u);
                self.units[u].repeat_toggled = set != self.unit_can_carry_air(u);
                n += 1;
            }
            return n;
        }
        if mask != 0x100 {
            return 0;
        }
        for &u in &g.list {
            if !self.units[u].alive() || self.is_plane(u) {
                continue;
            }
            set = set && !self.units[u].auto_explore;
            self.units[u].auto_explore = set;
            self.units[u].cant_reach = true;
            self.units[u].path.clear();
            self.close_orders(u);
            self.clear_partial_path(u);
            self.update_action(u);
            n += 1;
        }
        n
    }

    /// `Group::action_stance(s)` (§8). A negative `s` cycles: −1 forward,
    /// −2 back.
    pub fn group_action_stance(&mut self, g: &Group, s: i32) {
        if !self.group_is_on_map(g) {
            return;
        }
        let ty = self.group_stance_type(g);
        let n = ty.options();
        if n == 0 {
            return;
        }
        let cur = self.group_stance_option(g, ty);
        let s = if s >= 0 {
            s
        } else if s == -2 {
            if cur - 1 < 0 { n - 1 } else { cur - 1 }
        } else {
            (cur + 1) % n
        };
        for &u in &g.list {
            // `0070d440:95`: vslot `+0xc0` is `is_plane`, so a plane never
            // receives a stance. (The building arm's gate is `is_build` —
            // 1 for a Build and 0 for a Wall, so a wall never receives one
            // either; the simulation has no buildings group to reach it.)
            if !self.units[u].alive() || self.is_plane(u) || self.unit_stance_type(u) != ty {
                continue;
            }
            // `0070d440:117`: `+0xb1 = option`, one byte for **every**
            // panel, the combat stance included. This crate keeps the
            // combat half again as a [`Stance`] below, and wrote only that
            // half until item 530 — so a hoplite the army set to
            // `action_stance(1)` read `stance 0` against the dump's 1.
            self.units[u].stance = s.clamp(0, 255) as u8;
            // `0070d440:100`: `SubObjectData::flags |= 0x10` on every
            // member set, whatever the panel — the bit `Unit::think`'s
            // idle gate reads, so the member thinks on its next frame
            // (item 3962, `docs/AI.md` §406).
            self.units[u].cant_reach = true;
            if ty != StanceType::Combat {
                // The worker/caster/packer stances live elsewhere in the
                // simulation (`Unit::stance`); only the write is modelled.
                continue;
            }
            let Some(&st) = COMBAT_STANCES.get(s as usize) else {
                // Unreachable for a combat stance: it has six options.
                self.clear_orders(u);
                continue;
            };
            self.units[u].combat.stance = st;
            match s {
                0 | 3 | 4 => self.set_attack_mandatory(u, false),
                // 1, 2, 5 kill the current order — for a **human** leader
                // only (`leaders.list[who] & 4`, `docs/GROUPS.md` §8),
                // when it lacks the action bit and the action order does
                // too: `Unit::repath`, then `kill_current_order(0)`. No
                // army's leader is human; a player's stance button is
                // (item 2165, `docs/GOLDEN.md` §79): run835's `0/7` drops
                // the attack it found on the fishing boat on 681.
                1 | 2 | 5 => {
                    let human = self
                        .cities
                        .nation
                        .get(g.who as usize)
                        .is_some_and(|n| n.human);
                    if human
                        && self
                            .current_order(u)
                            .is_some_and(|o| !o.has(crate::orders::flag::ACTION))
                        && self.update_action(u).is_none_or(|a| {
                            !self.units[u].orders[a].has(crate::orders::flag::ACTION)
                        })
                    {
                        self.repath(u);
                        self.kill_current_order(u);
                    }
                }
                _ => {}
            }
        }
    }

    /// `Group::action_move_to` → `action_move_near` (§6) with `form` and
    /// `width` −1, which every simulation caller passes: the group's own
    /// formation and width ([`Self::group_action_move_formed`]).
    #[allow(clippy::too_many_arguments)]
    pub fn group_action_move_to(
        &mut self,
        g: &Group,
        to: Pos,
        queue: QueuePos,
        set_angle: bool,
        angle: Angle,
        kind: MoveKind,
        action: bool,
    ) {
        self.group_action_move_formed(g, to, queue, set_angle, angle, kind, action, -1, -1, false);
    }

    /// `Group::action_move_to@0070fba0` → `action_move_near@00704990` (§6),
    /// the caller's `form` and `width` whole. `set_angle` and `disembark`
    /// are the caller's. **A player's move names its own formation**
    /// (item 4904, `docs/RECGAME.md` §9.5): `CommandPackage::process_move_to
    /// @009497c0` passes the command's `form` and `width` bytes, sign
    /// extended, and `action_move_near:346`–`357` takes them unless `form`
    /// is 9 or −1 (then `get_form`, clamped up to 0) and `width` −1 (then
    /// `get_form_mod_option`). The arms file's Move pick on 6860 sends
    /// Citizen `0/1` with `form` 0, and the group writes 0 where the
    /// Citizen's own `+0xaa` would give 9 (run1888, groups record 3).
    #[allow(clippy::too_many_arguments)]
    pub fn group_action_move_formed(
        &mut self,
        g: &Group,
        to: Pos,
        queue: QueuePos,
        set_angle: bool,
        angle: Angle,
        kind: MoveKind,
        action: bool,
        form: i32,
        width: i32,
        disembark: bool,
    ) {
        self.group_action_move_near(
            g, to, 0, queue, set_angle, angle, kind, action, form, width, disembark,
        );
    }

    /// `Group::action_move_near@00704990` with its third argument, the
    /// goal's `tolerance` (`:942`, `:1012`: `pPVar21->tolerance = param_3`
    /// on the group path's entry and on each member's own). Every move a
    /// player or the computer issues passes 0 through `action_move_to`;
    /// `Group::action_gather@00700b90`'s tail passes `0xc0` (item 5071,
    /// `docs/RECGAME.md` §26.5). The recursions carry it whole.
    ///
    /// `disembark` is its last argument, the flag `0x20` of every order the
    /// loop gives (item 5744, `docs/RECGAME.md` §115). The orders an insert
    /// gives again take 0 (`finish_insert@0070e620`).
    #[allow(clippy::too_many_arguments)]
    pub fn group_action_move_near(
        &mut self,
        g: &Group,
        to: Pos,
        tolerance: i32,
        queue: QueuePos,
        set_angle: bool,
        angle: Angle,
        kind: MoveKind,
        action: bool,
        form: i32,
        width: i32,
        disembark: bool,
    ) {
        if !self.group_is_on_map(g) || g.list.is_empty() {
            return;
        }

        // A selection can contain a squad that has already gone inside.
        // Its host takes a separate move group. Army groups keep their seat.
        if let Some((first, second)) = self.split_move_group(g, to) {
            // `704c6d`: push A, move it, push B, move it, clear the parent.
            // Both pushes take the parent's own `who` (`movzbl 0x4a(%esi)`
            // at `704c76` and `704ccd`), not a member's (GROUPS §6.1).
            for part in [first, second] {
                self.push_move_part(
                    g, part, to, tolerance, queue, set_angle, angle, kind, action, form, width,
                    disembark,
                );
            }
            if let Some(p) = g.pushed {
                let parent = &mut self.orders.pushed[p];
                parent.list.clear();
                parent.state.clear(self.frame);
            }
            return;
        }

        // §17 — **a group's `QUEUE_FIRST` is not a member's.** The arm at
        // `00704bfe` does not hand `QUEUE_FIRST` down to
        // `add_move_facing_order` at all: it copies the **leader's**
        // action-flagged orders aside (`set_up_insert`), `action_halt`s
        // every member, calls itself with `QUEUE_NEW`, and re-issues the
        // copies as group actions at `QUEUE_LAST` (`finish_insert`).
        //
        // So the walk a member was on is *dropped*, not stacked behind —
        // which is what run39's frame 825 shows: the scout's plain
        // `EXPLORE_TO` carries no action bit, so nothing is saved, and its
        // order list comes out of `Unit::get_goody_box` holding the new
        // explore alone (`docs/GOODY.md` §7.3).
        //
        // **And the re-issue reads the group as the move left it** (item
        // 3517): the original's `this` is the army's own record, and the
        // move's `Form::categorize` has just `Group::sort`ed it — a squad
        // listed by its follower killed and re-added whole at the end — so
        // `finish_insert`'s `action_guard` lays the escort out over the
        // sorted list. Great Sahara's Americans, frame 4478: army 1/0 listed
        // `1/21` and `1/24` (the tails of the squads `1/19` and `1/22`)
        // second and third, and the escort on `1/99` took its slots in the
        // stale order — every member's `GUARDORDER` `dx`/`dy` parted.
        if queue == QueuePos::First {
            let stack = Self::seat_of_group(g).is_some_and(|seat| *self.seat_list(seat) != g.list);
            let insert = self.group_set_up_insert(g);
            // `704ebe`: between `set_up_insert` and `action_halt` the arm asks
            // `this` for `get_num_cap` (vslot `+0x8`), and on a record with an
            // `id` and fewer than four members that is `normalize` whole —
            // the prune, `find_role` and the speed tail (`Group::get_num`'s
            // first arm, §23). So a slot `push_group` has just copied into
            // carries its role and its leader's speed by the time the move is
            // laid out (item 4231: the minted game's Scout `1/0`, pushed onto
            // slot 65 by `Unit::get_goody_box` on 2745, reads `role` 0x40110
            // and `speed`/`new_speed` 34 on run1588's packet; run1589's
            // `step4.py` watch names `action_move_near+0x531`). The recursion
            // then walks the pruned list, as the original's `this` does.
            // SEAM: the answer gates the leader's `+0x68 & 0x100` carry
            // across the halt; the crate keeps no such bit.
            let pruned;
            let g = match Self::seat_of_group(g) {
                Some(seat) if !stack => {
                    self.seat_get_num_cap(seat);
                    pruned = Group {
                        list: self.seat_list(seat).clone(),
                        ..g.clone()
                    };
                    &pruned
                }
                _ => g,
            };
            self.group_action_halt(g, 0);
            self.group_action_move_near(
                g,
                to,
                tolerance,
                QueuePos::New,
                set_angle,
                angle,
                kind,
                action,
                form,
                width,
                disembark,
            );
            let now = match Self::seat_of_group(g) {
                Some(seat) if !stack => Group {
                    list: self.seat_list(seat).clone(),
                    ..g.clone()
                },
                _ => g.clone(),
            };
            self.group_finish_insert(&now, insert);
            return;
        }

        // **A plane leads: nothing** (item 4481, `docs/CHECKSUM.md` §23.15).
        // Past the split arms and the `QUEUE_FIRST` arm, a group of units
        // (`buildings` clear) with a leader asks it vslot `+0xc0`
        // (`00704990:329`–`345`), `UnitData::is_plane` on every unit class,
        // and a plane returns before `form` is written (`:354`): no layout,
        // no orders, no `ox`/`oy`, `o_angle`, `form_num` or `order_num`. So
        // `Unit::go_to`'s push of a joining jet leaves the record as
        // `push_group` made it (run1469's record 65: `form` −1).
        if self.group_find_leader(g).is_some_and(|l| self.is_plane(l)) {
            return;
        }

        let to = self.restrict_pos(to);
        // A value that names a seat but holds another list is a group on
        // the stack carrying the seat's record — `action_siege_attack_to`'s
        // sub-group (§26, §27). Read before the clear, which can move the
        // seat's list.
        let stack = Self::seat_of_group(g).is_some_and(|seat| *self.seat_list(seat) != g.list);

        // §6.3: the formation angle. With `set_angle` the caller's stands;
        // without it, the direction from the group's own location to the
        // destination.
        //
        // **And which location depends on the queue position**
        // (`00704990:361`–`364`): a `QUEUE_LAST` move asks
        // [`Self::group_loc_to`] — where the leader will *end up* once the
        // orders already on its list are done — and every other position
        // asks [`Self::group_loc`], where it stands now. The two come apart
        // exactly when something is queued ahead, which is the case §12's
        // probe makes on every game: it queues an attack on a farm at
        // `QUEUE_NEW` and the walk home behind it at `QUEUE_LAST`, to the
        // leader's **own** position — so read from where the leader stands
        // the delta is zero and the formation has no bearing at all, and
        // read from the farm it is the length of the map (§17).
        let from = if queue == QueuePos::Last {
            self.group_loc_to(g)
        } else {
            self.group_loc(g)
        };
        let angle = if set_angle {
            angle
        } else {
            match from {
                Some(p) if p != to => find_angle(to.x - p.x, to.y - p.y),
                // The zero-delta arm, and it has two halves
                // (`707e3d`–`707e6d`): with the location different from the
                // group's own `(ox, oy)` — which is every group that has not
                // already been ordered to this very point — the angle is the
                // **leader's own heading** less its packed slot byte, the
                // same quantity [`Self::group_leader_faces_away`] measures.
                // Only a group standing where it was last sent falls through
                // to the record's `o_angle`.
                Some(p) if p != self.group_o(g) => self
                    .group_leader_bearing(g)
                    .unwrap_or_else(|| self.group_o_angle(g)),
                _ => self.group_o_angle(g),
            }
        };

        // §6.3: the formation index. Every simulation caller passes −1,
        // which takes the group's own (`get_form`), clamped up to 0 — so
        // an army's first move settles on form 0 and writes it to every
        // member, which is what `get_form` reads back next time. A 9 takes
        // the same arm (`:347`); any other value a player's command names
        // stands (item 4904).
        let form = if form == 9 || form == -1 {
            self.group_get_form(g).max(0)
        } else {
            form
        };
        // …and the same for the width: `param_10 == −1` takes
        // `get_form_mod_option`, which is 50 for an army and stays 50.
        let width = if width == -1 {
            self.group_form_mod_option(g)
        } else {
            width
        };
        // `action_move_near` writes `form` to the record here, ahead of
        // `compute_form` (`00704990:354` against `:460`), so a sort that
        // kills the list whole and `Group::clear`s the record leaves it −1
        // (run1555's slot 64 on 765, item 4000); `ox`/`oy` and `o_angle`
        // come after it ([`Self::record_move`]).
        if let Some(st) = self.gstate_mut(g) {
            st.form = form;
        }

        // §6.5: the AI branch. `hurry` is the army's, so a group with no
        // army never takes it — and "hurrying" and "found a city" are two
        // different facts, because the clear loop and the order loop do not
        // gate on the same one.
        let ai = self.ai_army_group(g);
        let hurry = ai && self.ai.armies[g.who as usize].list[g.army.unwrap_or(0)].hurry != 0;
        let hurry_city = if hurry {
            self.city_near(g.who, to)
        } else {
            None
        };

        // What the move does to each member, decided **before** the clear.
        // The original decides the same thing twice — once in the clear
        // loop at `70524f` and once in the order loop at `7054c7` — and the
        // second reading sees state the first has already wiped, which is
        // why a shooting siege unit that was cleared falls through and
        // takes the move like everyone else.
        let decide = |this: &Sim, u: usize| -> Member {
            if !this.group_member_orderable(u) {
                return Member::Skip;
            }
            if !ai {
                return Member::Move;
            }
            let shooting_siege = this.is_siege_unit(u) && this.order_type(u) == index::ATTACK;
            match hurry_city {
                Some(c)
                    if this.is_siege_unit(u) || this.is_supply_unit(u) || this.is_hero_unit(u) =>
                {
                    Member::Stable(c)
                }
                // The `QUEUE_NEW` clear at `70524f` gates on `hurry`
                // **alone**; the order loop at `7054c7` on `hurry && a
                // city was found`. So a siege unit that is already
                // shooting is left entirely alone by a move that is not
                // hurrying. A hurrying army that found no friendly city
                // clears its orders — and the order loop then re-reads
                // `order_type()`, which `Unit::close_orders` has left at
                // `NONE`, so the unit falls through and takes the move
                // like every other member. Only `QUEUE_NEW` clears; any
                // other queue position leaves it shooting and skipped.
                _ if shooting_siege && !(hurry && queue == QueuePos::New) => Member::Skip,
                _ => Member::Move,
            }
        };
        let plan: Vec<Member> = g.list.iter().map(|&u| decide(self, u)).collect();

        // §6.6's `QUEUE_NEW` clear, and **it runs before the layout**: the
        // loop at `70524f` clears every member's orders, and its
        // `Unit::clear_orders` at `70538d` is ahead of `compute_form` at
        // `7053ec` in the listing. That ordering is load-bearing rather
        // than incidental — the leader's dying move hands its own mirror
        // back to the group on the way out (§6.3), so the flag
        // `compute_form` reads a line later is the *last layout's* answer
        // and not whatever the march left behind.
        //
        // **A packer mid-pack keeps its pack** (`70524f`–`7053a0`, item
        // 3336): a member whose type packs (`+0x2b8 & 4`) and whose head is
        // a pack cast (`is_packing`) has that order lifted off the list,
        // the rest cleared, and the cast put back
        // ([`Self::clear_keeping_pack`]).
        //
        // **A stabled member is cleared too** (item 4874, `docs/GROUPS.md`
        // §6.5): the test at `00704990:395`–`405` clears whenever the army
        // hurries (`local_44`), city or none, so a siege, supply or hero
        // member a hurrying army stables has its orders killed here, ahead
        // of `compute_form` at `:460` — and its leader's dying group move
        // hands its mirror back before the layout reads it, not inside
        // `stable_in_city`'s add after it. Only `Skip` is left alone.
        if queue == QueuePos::New {
            for (&u, p) in g.list.iter().zip(&plan) {
                if *p != Member::Skip && !self.clear_keeping_pack(u) {
                    self.clear_orders(u);
                }
            }
        }

        // §6.4: the slot table. `facing` is the group's own mirror flag, and
        // `compute_form` **toggles it around the call** when the leader is
        // pointing more than 90° from the formation's bearing, toggling it
        // back after — so the mirror the layout uses is not the `facing` the
        // record keeps. run31 shows the two coming apart: two of its moves
        // carry `facing 1` and lay out unmirrored, the third carries
        // `facing 1` and mirrors (§6.3, §12.3).
        //
        // **The leader is found before the sort, the flag read after it**
        // (`compute_form@00707c80:37` finds the leader and its slot;
        // `Form::categorize`'s `Group::sort` runs at `:72`; the mirror test
        // reads `GroupData::facing` at `:103`). A sort that kills a
        // follower-first squad whole empties the list, and `Group::kill`'s
        // `Group::clear(-1)` zeroes the flag before it is read (item 4000,
        // `docs/GOLDEN.md` §190: chapter 128's `1/6..1/8` on 764).
        let away = self.group_leader_faces_away(g, angle);
        // `Form::compute` → `Form::categorize`, whose first statement is
        // `Group::sort@00708090` (§4.1, §23) — after the clear, before the
        // mirror test, the layout and the order loop, which
        // therefore walk the **sorted** list. A member the sort brought in
        // was not in the list the clear walked, so it is decided now, as
        // the order loop's own second reading would.
        //
        // **A stack group sorts its own list** (§27): the siege arm's
        // sub-group carries the parent's `army` so that it reads and writes
        // a record, but `Group::sort` runs on the stack copy and the army's
        // list is never touched. Sorting the seat here handed a one-anchor
        // sub-group the whole army whenever the army's list held a squad
        // follower ahead of its captain — East Indies 17402, army 1's
        // `[60, 69]`.
        let resorted = match Self::seat_of_group(g) {
            Some(_) if stack => {
                let mut ng = g.clone();
                self.stack_sort(&mut ng);
                (ng.list != g.list).then_some(ng)
            }
            Some(seat) => {
                let before = self.seat_list(seat).clone();
                self.seat_sort(seat);
                (*self.seat_list(seat) != before).then(|| self.seat_group(seat))
            }
            None => None,
        };
        let (g, plan) = match &resorted {
            Some(ng) => {
                let p: Vec<Member> = ng
                    .list
                    .iter()
                    .map(|&u| match g.list.iter().position(|&m| m == u) {
                        Some(i) => plan[i],
                        None => decide(self, u),
                    })
                    .collect();
                (ng, p)
            }
            None => (g, plan),
        };
        let facing = self.group_facing(g);
        let reverse = facing != away;
        let mut slots = self.form_compute(
            g,
            to,
            angle,
            form,
            width,
            reverse,
            false,
            &self.group_angles(g),
        );
        // §6.3's **second** test, and it is not a mirror: with the angle
        // supplied — every army call — `compute_form` measures its own
        // `find_angle(dest − group_loc)` against it, and when the two are
        // `90°` or more apart the tail negates every member's offsets on
        // both the `Form` and the group, leaving the destinations alone.
        // A group laid out this way walks to the slots it was given and
        // carries the opposite offsets, so `update_positions` puts every
        // follower on the far side of its leader.
        //
        // SEAM: the scenario-editor bit (`semaphore[1] & 8`) forces this
        // false with `facing`; nothing in this simulation sets it.
        if set_angle
            && let Some(p) = from
            && reversing(Angle(
                find_angle(to.x - p.x, to.y - p.y).0.wrapping_sub(angle.0),
            ))
        {
            slots.flipped = true;
            for off in &mut slots.off {
                *off = (-off.0, -off.1);
            }
        }

        // The layout records its leader's slot before the member walk
        // replaces any destination that would be inside an obstacle.
        let leader_offset = Self::form_leader_offset(&slots, to);

        // `action_move_near`'s `local_3c` and `local_18` across the member
        // walk (§6.6 step 4's same-region arm): the index of the last
        // captain the walk passed, and whether that captain was re-placed,
        // which carries its figures after it.
        let mut last_captain = 0usize;
        let mut carry = false;
        for (i, &u) in g.list.iter().enumerate() {
            match plan[i] {
                Member::Skip => continue,
                Member::Stable(c) => {
                    self.stable_in_city(u, c, angle);
                    continue;
                }
                Member::Move => {}
            }
            // §6.6 step 1: the formation index and its width twin, on
            // every member but the four citizen/scholar ids.
            // The exemption guards `form` (`+0xaa`) alone: the width's
            // store at `00705749` (`+0xab`) is outside the test, so a
            // citizen carries the group's `form_mod` like every other
            // member (run157's `1/1` on 990, §24).
            if !self.units[u].ty.is_some_and(|t| {
                self.tables.unit_types[t]
                    .cols
                    .is(crate::ai::ai_load::role::ROLE_CITIZEN)
            }) {
                self.units[u].form = form as i8;
            }
            self.units[u].form_width = width as i8;
            // §6.6 step 2, and it only means anything now that §6.7
            // plans: a `QUEUE_LAST` move turns the member's existing stack
            // over before the group's new legs are pushed on top, so that
            // the single invert at the end of §6.7 leaves the old segment
            // the right way up underneath the new one.
            if queue == QueuePos::Last {
                self.units[u].path.reverse();
            }
            // §6.6 step 3: the member's **own** slot, clamped into the
            // world — not the group's destination.
            //
            // **The clamp is written back into the table**
            // (`action_move_near@00704990:521`–`536`: the four stores are
            // to `param_9 + 0x514`/`+0x714` themselves), so §6.7's plan
            // — the leader's base, a member's translation and
            // `group_plan_each`'s own goal — reads the clamped slot. Greek
            // East Indies' Heavy Fire Raft `1/70` on 5626: its slot sat
            // at x 46259 on a map 46080 wide, and the raw one went on its
            // stack, so `find_path` pulled back off the map's edge onto
            // its own square where theirs, from (46079, 38109), stopped
            // at (45683, 37689) (item 3711, `docs/AI.md` §363.1).
            // `local_14`, read before the clamp (`705b0e` and before): a
            // captain resets the carry and becomes the walk's last captain;
            // a figure inherits the carry. Both the `i == 0` and the
            // different-region paths leave it as it is.
            let carried = if self.units[u].captain {
                last_captain = i;
                false
            } else {
                carry
            };
            carry = carried;
            let mut slot = self.restrict_pos(slots.to[i]);
            slots.to[i] = slot;
            // §6.6 step 4's **different-region** arm (`705a2a`..`705c9b`):
            // a member past the first whose slot's `get_tregion` — the
            // coastal-water `region2` arm, [`crate::world::World::tregion_alt`]
            // — is not slot 0's is re-placed by `find_nearby_spot` around
            // **slot 0's** point (`min 0, max −1`, step 0, bias
            // `0x55555555`, `FILTER_NOT_ME`), and failing that takes slot
            // 0's point itself. French East Indies' Hoplite `1/81` on
            // run630's 10766: its slot's tile is coastal water (region2 0)
            // and slot 0's is region 12, and its order aims at the group's
            // own point there (item 1458, `docs/GROUPS.md` §37).
            //
            // **The sweep asks a barge where slot 0 will not hold the
            // member** (`705c0f`–`705c9b`, item 3522): when `invalid_loc(1,
            // 1, 0, 0, 0)` refuses slot 0's tile to a land member and its
            // leader `can_transport`, the type swept is the leader's
            // `current_upgrade(TRANSPORTBARGE)`, so the ring's first
            // candidate — slot 0's own ocean point — stands. Russian East
            // Indies' army 1 on 4090: slot 0 is the Spy's, in the sea off
            // (8010, 2873), and a T34's own ring reached the shore at
            // (8664, 1368) where the original's whole army aims at
            // (8568, 984) (run1168's block 4091, `docs/AI.md` §304).
            // SEAM: a loaded boat's passenger type (a sea member with
            // `num_inside`).
            if i > 0 {
                let s0 = self.restrict_pos(slots.to[0]);
                if self.world.tregion_alt(slot.tile()) != self.world.tregion_alt(s0.tile()) {
                    // The type's sweep with `not_o`/`not_who` −1: nothing
                    // is exempt, the member itself included.
                    slot = self
                        .region_spot_type(u, s0)
                        .and_then(|t| {
                            self.find_nearby_spot_type(t, s0, 0, -1, 0, Angle(0x5555_5555))
                        })
                        .unwrap_or(s0);
                    // Written back into the table (`param_9 + 0x514`,
                    // `+0x714`), which §6.7's translation reads next.
                    slots.to[i] = slot;
                    // **The member names this group afterwards**: the arm
                    // writes `+0x80 = −1` before the search and
                    // `+0x80 = this->id` after it (`705a2a..705c9b`,
                    // decompile 653-655 and 716-718; twenty-fourth pass,
                    // group 15; A9 row 34), so a stale back-pointer is
                    // re-pointed. A group with no seat has no id to write.
                    self.repoint_member(g, u);
                } else if let Some(spot) =
                    self.same_region_spot(u, slot, s0, slots.to[last_captain], angle, carried)
                {
                    // §6.6 step 4's **same-region** arm, [`Sim::same_region_spot`].
                    // Written back into the table, which §6.7's translation
                    // reads next.
                    slot = spot.0;
                    slots.to[i] = slot;
                    carry = spot.1;
                } else {
                    carry = false;
                }
            }
            // §6.6 step 6: the order's angle is the formation's, **plus**
            // this slot's packed byte — an addition of a signed byte
            // shifted into the top of the word (`705f42`–`705f4d`), where
            // `compute_form` subtracts the same product back off the
            // leader's heading. And its `facing` is the mirror this layout
            // used, which is what the order hands back when it dies.
            let order_angle = Angle(angle.0.wrapping_add(i32::from(slots.angles[i]) << 24));
            // **The order loop's own keep** (`705e5d`–`705ed8`, item 3336):
            // under `QUEUE_NEW` a packer still packing keeps its cast at
            // the head once more, and its move is added `QUEUE_LAST`,
            // beneath it — Great Sahara's Cannon `1/125` on tick 20218
            // (run967g's block 20219: the `GROUPATTACKTOORDER` under the
            // `CASTORDER` `spell 651`, `spell_time` running on), so the
            // escort its army posts round it that tick reads it standing.
            let queue = if queue == QueuePos::New && self.clear_keeping_pack(u) {
                QueuePos::Last
            } else {
                queue
            };
            // §6.6 step 6's own gate (`705f00`–`705f61`): a **land
            // formation of two or more** walking a `MOVE_TO` or an
            // `ATTACK_TO` gets a `GroupMoveOrder`, and everything else a
            // plain move. The exemptions are modern infantry, a
            // `role & 0x10` type that is not AI-driven (a scout on land, a
            // bark at sea), a group of fewer than two, `unit_masks & 4`
            // ([`sim::Unit::in_danger`], carried since item 465 because
            // it is what the army line below was standing in for), a sea
            // type, and form 9.
            //
            // **The gate asks no seat**, of the group or of the member
            // (items 5291 and 5599, `docs/RECGAME.md` §156, §240): a stack
            // group's order carries its `id`, −1, and `do_group_move`'s
            // first line turns the order of a member whose own `group` is
            // −1 into the plain move once it is at the head. The two show
            // apart while another order lies over it: row 2024's MLRSs
            // `0/103` and `0/109`, killed out of their record by a
            // `siege_attack`, hold a pack cast over the `GROUP_MOVE`.
            //
            // ~~`g.army.is_some()`~~ until item 465, which cost Great
            // Lakes' probe its `GroupMoveOrder` for four months: the six
            // raiders it pushes out of the army on 8186 are `group 65` in
            // the dump and held no group at all here (`docs/ORDERS.md`
            // §16).
            let grouped = matches!(kind, MoveKind::MoveTo | MoveKind::AttackTo)
                && !self.is_modern_infantry(u)
                && !(self.units[u].ty.is_some_and(|t| {
                    self.tables.unit_types[t]
                        .cols
                        .is(crate::ai::ai_load::role::ROLE_SCOUT)
                }) && !self.ai_driven(g.who))
                && g.num() >= 2
                && !self.units[u].in_danger
                && self.group_domain(u) != Domain::Sea
                && form != 9;
            // **The order follows the Form's leader, not `find_leader`'s**
            // (item 4992, `docs/RECGAME.md` §18.3): `705f04`–`705f0e` read
            // `list[form+0x34]`, `Form::categorize`'s pick, into the order's
            // `oxx`. The two part when the destination is water: a land
            // member that may auto-transport is sized as the barge there, so
            // run1958's group 83 ties three members at the barge's category
            // and the first, `1/88`, leads, where `find_leader` keys on each
            // member's own type and answers the Light Tank `1/145`.
            if let (true, Some(leader)) = (grouped, slots.o) {
                let gm = crate::orders::GroupMove {
                    leader,
                    id: group_move_id(self.group_id(g), self.frame, self.group_order_num(g)),
                    form_id: i,
                    group_angle: order_angle,
                    in_group: false,
                    orig: to,
                };
                self.add_move_facing_order_grouped(
                    u,
                    slot,
                    kind,
                    queue,
                    action,
                    order_angle,
                    Some(reverse),
                    true,
                    Some(gm),
                    Some(to),
                    disembark,
                );
            } else {
                // `705f61`–`705f9b`: the plain arm hands
                // `add_move_facing_order` the click as its `orig`
                // (`param_1`, `param_2`), which `finish_insert` replays
                // to (`docs/GOLDEN.md` §24).
                self.add_move_facing_order_grouped(
                    u,
                    slot,
                    kind,
                    queue,
                    action,
                    order_angle,
                    Some(reverse),
                    true,
                    None,
                    Some(to),
                    disembark,
                );
            }
            // **Either arm takes the builder's mark off** (`705fe3`: `andl
            // $0xfffffbff, 0x68(%eax)`, after the member's order): a citizen
            // an army or a raid moves off its site is no longer "has been a
            // builder", and its next idle think does not search for a
            // build. run1370's `1/95` leaves its `BUILDORDER` for group 80's
            // move between 4001 and 4101 and its `unit_masks` loses 0x400;
            // ours kept it to 4841 and sent it to the unbuilt `1/2052`
            // (`docs/AI.md` §358.4, item 3710).
            self.units[u].was_builder = false;
        }
        // §6.7: the group's own path, planned once off the leader's slot
        // and handed to every member translated. It sits exactly here in
        // the original — after the order loop, before `order_num` — and it
        // is why the orders above are born `PATHED`.
        //
        // `from` is `get_loc`'s answer and is `None` only for a group with
        // no leader at all, which is the same condition that sends the plan
        // down its own no-leader arm; the destination stands in so that the
        // arm has a start to fall back on.
        // **`update_positions` runs here, off the Form's leader**
        // (`00704990:897`, item 4899, `docs/RECGAME.md` §7.1): after the
        // order loop and before the group's path, `this->list[form.o]`'s
        // head order is a move with a waypoint, so `θ` is
        // `find_angle(waypoint − leader)` and not the heading
        // (`713810`, [`Sim::group_update_positions`]). The record's `curr`
        // takes it at [`Sim::record_form`].
        let theta = slots.o.map(|u| self.group_positions_angle(u));
        if std::env::var("RON_PROBE_4899").is_ok()
            && let Some(u) = slots.o
        {
            let st = self.gstate(g).map(|st| (st.pool, st.off.clone()));
            eprintln!(
                "P4899 frame {} who {} leader {}/{} ti {} heading {} theta {:?} wp {:?} pos {:?} list {:?} pool+off {:?}",
                self.frame,
                g.who,
                self.units[u].owner,
                self.units[u].index,
                self.units[u]
                    .ty
                    .map_or(-1, |t| self.tables.unit_types[t].type_index as i64),
                self.units[u].movement.heading.0,
                theta.map(|a| a.0),
                self.current_move(u).map(|m| (m.has_waypoint, m.waypoint)),
                self.units[u].pos,
                g.list
                    .iter()
                    .map(|&m| self.units[m].index)
                    .collect::<Vec<_>>(),
                st
            );
        }
        self.group_plan_path(g, &slots, &plan, kind, form, from.unwrap_or(to), tolerance);
        self.bump_order_num(g);
        // The order matters and run31 settles it: `Form::compute`'s tail
        // writes `o_angle` and `o_dist` from the leader's slot, and then
        // `action_move_near` writes `o_angle` again — with the **formation
        // angle** — for a `QUEUE_NEW`/`QUEUE_LAST` move (`00704990:464`).
        // So the record's `o_angle` is the formation's bearing and its
        // `o_dist` is the leader's offset within the block, which is how
        // run31 measures §6.4's displacement.
        self.record_form(g, &slots, leader_offset, theta);
        self.record_move(g, to, angle, queue);
    }

    /// One half of `action_move_near`'s split, built as `Group::add@00714350`
    /// builds it: the first entry fixes the kind (`+0x49`) and the owner
    /// (`+0x4a`), and an entry of the other kind or another owner is dropped.
    /// The half is pushed under the parent's `who` and moved; a half of
    /// buildings takes the push alone, since `action_move_near`'s body is
    /// the units arm (`+0x49 == 0`) and has no other.
    #[allow(clippy::too_many_arguments)]
    fn push_move_part(
        &mut self,
        g: &Group,
        part: Vec<Obj>,
        to: Pos,
        tolerance: i32,
        queue: QueuePos,
        set_angle: bool,
        angle: Angle,
        kind: MoveKind,
        action: bool,
        form: i32,
        width: i32,
        disembark: bool,
    ) {
        // The parent's `facing` is read **behind** each push (`:195`, `:199`):
        // the push kills the half out of the parent, and a parent killed
        // empty is cleared, so the half that empties it takes 0 (item 5707,
        // `docs/RECGAME.md` §282).
        match part.first() {
            Some(&Obj::Building(first)) => {
                let owner = self.buildings[first].owner;
                let mut hosts = Vec::new();
                for carrier in part {
                    if let Obj::Building(b) = carrier
                        && self.buildings[b].owner == owner
                        && !hosts.contains(&b)
                    {
                        hosts.push(b);
                    }
                }
                self.push_buildings_group(g.who, &hosts);
                let facing = self.group_facing(g);
                let last = self.orders.last_group[g.who as usize];
                if let Some(seat) = self.pool_seat(g.who, last) {
                    self.seat_parts(seat).1.facing = facing;
                }
            }
            Some(&Obj::Unit(_)) => {
                let mut units = Group::stack(g.who);
                for member in part {
                    if let Obj::Unit(u) = member {
                        self.group_add(&mut units, u);
                    }
                }
                // `push_group(this->who, …)`: the slot is the parent's
                // player's whoever the first member belongs to.
                units.who = g.who;
                self.push_group(&mut units, true);
                let facing = self.group_facing(g);
                if let Some(state) = self.gstate_mut(&units) {
                    state.facing = facing;
                }
                self.group_action_move_near(
                    &units, to, tolerance, queue, set_angle, angle, kind, action, form, width,
                    disembark,
                );
            }
            None => {}
        }
    }

    /// The two partitions of `Group::action_move_near@00704990` (GROUPS
    /// §6.1), `Some((A, B))` when one splits a player's selection.
    ///
    /// Pass 1 (`:155`–`:205`): a sea unit stands for itself in B, a unit in
    /// a container is represented in B by its outermost host, and the other
    /// live figures are A. Pass 2 (`:206`–`:252`) runs when B is not empty
    /// and pass 1 did not split, onto a destination tile that is not ocean
    /// (`& 0x30 != 0x20`): a type with `+0x2b4 & 0x10` (the transport flag)
    /// stands for itself in A, a carried unit is represented in A by its
    /// host, and every other live figure is B. Either splits only when both
    /// halves hold an entry and the group is no army's (`+0x8 < 0`).
    fn split_move_group(&self, g: &Group, to: Pos) -> Option<(Vec<Obj>, Vec<Obj>)> {
        if g.army.is_some() || g.list.len() < 2 {
            return None;
        }
        let host_of = |u: usize| {
            let mut at = u;
            for _ in 0..self.units.len() {
                match self.units[at].inside_unit {
                    Some(host) => at = host,
                    None => {
                        return self.units[at]
                            .inside
                            .map(Obj::Building)
                            .or_else(|| (at != u).then_some(Obj::Unit(at)));
                    }
                }
            }
            None
        };
        let live: Vec<usize> = g
            .list
            .iter()
            .copied()
            .filter(|&u| self.units[u].alive())
            .collect();
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for &u in &live {
            if self.group_domain(u) == Domain::Sea {
                b.push(Obj::Unit(u));
            } else if let Some(host) = host_of(u) {
                b.push(host);
            } else {
                a.push(Obj::Unit(u));
            }
        }
        if b.is_empty() {
            return None;
        }
        if !a.is_empty() {
            return Some((a, b));
        }
        if self.world.is_tocean(to.tile()) {
            return None;
        }
        let transport = |u: usize| {
            self.units[u].ty.is_some_and(|t| {
                self.tables.unit_types[t].cols.unit_flags
                    & crate::ai::ai_load::uflags::FLAG_TRANSPORT
                    != 0
            })
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for &u in &live {
            if transport(u) {
                a.push(Obj::Unit(u));
            } else if let Some(host) = host_of(u) {
                a.push(host);
            } else {
                b.push(Obj::Unit(u));
            }
        }
        (!a.is_empty() && !b.is_empty()).then_some((a, b))
    }

    /// The type `action_move_near`'s different-region arm sweeps for member
    /// `u` round slot 0's point `s0` (`705c0f`–`705c9b`): the member's own,
    /// unless slot 0's tile is `invalid_loc(1, 1, 0, 0, 0)` for it and its
    /// type is of the land domain (`+0x218 == 0`) under a leader that
    /// `can_transport` — then the leader's `current_upgrade(TRANSPORTBARGE)`.
    pub(crate) fn region_spot_type(&self, u: usize, s0: Pos) -> Option<usize> {
        let own = self.units[u].ty?;
        let who = self.units[u].owner;
        if self.tables.unit_types[own].combat.domain == Domain::Land
            && self.invalid_loc(u, s0.tile(), true, true, false, false, false) != 0
            && self.transport_level(who) != crate::ai::transport::TransportType::None
        {
            return self.barge_type(who).or(Some(own));
        }
        Some(own)
    }

    /// §6.6 step 4's **same-region** arm of `Group::action_move_near@00704990`
    /// (`705b0e`..`705b9b`, then `LAB_00705ba0`; decompile 550-650), for
    /// member `u` whose slot is `slot`, slot 0's point `s0` and the walk's
    /// last captain's slot `captain_slot`. `None` when the member keeps its
    /// slot; else the new slot and the carry the walk takes on.
    ///
    /// The arm is entered when the carry stands (`local_14`: the last
    /// captain was re-placed, so its figures follow it unasked), or when
    /// the member is a player's (`unit_masks & 0x40000` clear) and its
    /// slot's tile is `invalid_loc(0, 0, 0, 0, 0)` while slot 0's is not.
    /// Then:
    ///
    /// - **A figure** (`is_captain` clear) is placed round the last
    ///   captain's slot by its type's `find_nearby_spot`, rings
    ///   `guy_spacing` to four times it, the default step, the formation's
    ///   angle turned +90° when its `o_up` is its captain (vslot `+0xe4`)
    ///   and −90° otherwise, `FILTER_NOT_ME` against itself, no squad
    ///   argument. The carry stays as it was.
    /// - **A captain** is placed round slot 0's point, rings `0xc0` to
    ///   `0x480`, the default step, the formation's angle, `FILTER_NOT_ME`
    ///   against itself and `uber_unit` 1, a squad placement. The carry is
    ///   set.
    ///
    /// A sweep that finds nothing hands back its centre (`find_nearby_spot`
    /// returns 1 with `out` the input point, and the arm writes `out`
    /// either way).
    ///
    /// The person's Ashigaru Spearmen `3/27` in the 2017 sample on 2699,
    /// the middle figure of the three-figure squad its captain `3/26`
    /// heads: its slot (39070, 30774) is refused, slot 0's (39192, 30696)
    /// is not, and theirs' order and path aim at (39048, 30648) (item 4432,
    /// `docs/GROUPS.md` §6.6).
    pub(crate) fn same_region_spot(
        &self,
        u: usize,
        slot: Pos,
        s0: Pos,
        captain_slot: Pos,
        angle: Angle,
        carried: bool,
    ) -> Option<(Pos, bool)> {
        let unit = &self.units[u];
        let enter = carried
            || (!self.unit_ai_bit(u)
                && self.invalid_loc(u, slot.tile(), false, false, false, false, false) != 0
                && self.invalid_loc(u, s0.tile(), false, false, false, false, false) == 0);
        if !enter {
            return None;
        }
        if unit.captain {
            let spot = self
                .find_nearby_spot_squad(u, s0, 0xc0, 0x480, -1, angle)
                .unwrap_or(s0);
            return Some((spot, true));
        }
        let ty = unit.ty?;
        let turn = if unit.o_up == Some(self.captain_of(u)) {
            0x4000_0000
        } else {
            0xc000_0000_u32 as i32
        };
        let gs = self.tables.unit_types[ty].combat.guy_spacing;
        let spot = self
            .find_nearby_spot_type_for(
                ty,
                u,
                captain_slot,
                gs,
                gs * 4,
                Angle(angle.0.wrapping_add(turn)),
            )
            .unwrap_or(captain_slot);
        Some((spot, carried))
    }

    /// `Group::action_move_near@00704990`'s keep (`:410`–`440`, `:727`–
    /// `752`, item 3336): a member whose type packs and whose head order is
    /// a pack cast (`UnitData::is_packing`) has that order taken off the
    /// list (`LinkListBase::remove_current` — not killed), the rest
    /// cleared (`Unit::clear_orders`), and the cast added back, then
    /// `update_gpiece`. False, and nothing done, for any other member.
    pub(crate) fn clear_keeping_pack(&mut self, u: usize) -> bool {
        let packs = self.units[u]
            .ty
            .is_some_and(|t| self.tables.unit_types[t].combat.packs);
        if !packs || !self.is_packing(u) {
            return false;
        }
        let Some(cast) = self.units[u].orders.pop_front() else {
            return false;
        };
        self.clear_orders(u);
        self.units[u].orders.push_front(cast);
        self.update_gpiece(u);
        true
    }

    /// `Group::action_siege_attack_to(x, y, ·, ·, angle)` (§9).
    pub fn group_action_siege_attack_to(&mut self, g: &Group, to: Pos, angle: Angle) {
        if g.list.is_empty() {
            return;
        }
        // The sub-group: every siege member, else the first supply wagon,
        // else the first hero.
        let mut sub = Group {
            who: g.who,
            army: g.army,
            pushed: g.pushed,
            scratch: None,
            list: Vec::new(),
        };
        // `0070d830`'s loops ask vslot `+8` (the slot's bit) and `+0xbc`,
        // never hit points (item 5398, `docs/RECGAME.md` §195).
        for &u in &g.list {
            if self.units[u].open() && self.units[u].on_map && self.is_siege_unit(u) {
                self.group_add(&mut sub, u);
            }
        }
        // A **human** leader skips the widening and the anchor scoring and
        // takes the sub-group's own leader (`0070dabd`). No army's leader
        // is human, so this arm is the player's siege-attack command.
        if self
            .cities
            .nation
            .get(g.who as usize)
            .is_some_and(|n| n.human)
        {
            // The anchor is only read by `action_guard`, which is the seam;
            // whether the sub-group has a leader is what chooses the arm.
            let escort = self.group_find_leader(&sub).is_some();
            let it = if escort { &sub } else { g };
            self.group_action_move_to(it, to, QueuePos::New, true, angle, MoveKind::AttackTo, true);
            return;
        }
        if sub.list.is_empty()
            && let Some(&u) = g
                .list
                .iter()
                .find(|&&u| self.units[u].open() && self.units[u].on_map && self.is_supply_unit(u))
        {
            self.group_add(&mut sub, u);
        }
        if sub.list.is_empty()
            && let Some(&u) = g
                .list
                .iter()
                .find(|&&u| self.units[u].open() && self.units[u].on_map && self.is_hero_unit(u))
        {
            self.group_add(&mut sub, u);
        }

        // The anchor: the sub-group member with the smallest total
        // Manhattan distance to the whole group, in 1024-unit steps.
        let anchor = self.siege_anchor(g, &sub);
        let Some(anchor) = anchor else {
            self.group_action_move_to(g, to, QueuePos::New, true, angle, MoveKind::AttackTo, true);
            return;
        };
        // The area test: the anchor and the destination must share a
        // region (the sim's stand-in for §9's area id).
        let same =
            self.world.tregion_alt(self.units[anchor].pos.tile()) == self.world.tregion(to.tile());
        if !same {
            self.group_action_move_to(g, to, QueuePos::New, true, angle, MoveKind::AttackTo, true);
            return;
        }
        // **The sub-group's record is its own** (§26): `Group::clear(-1)` on
        // the stack, then the parent's `id` and `army` and `stamp = 0`
        // (`0070d830:60–66`). Its layout reads that record's `facing`, 0,
        // and writes that record, which the original discards on return.
        // This crate keys a group's record by its seat, so the parent's is
        // set aside while the sub-group moves and put back after it.
        let stack = GroupState {
            stamp: 0,
            pool: self.gstate(&sub).and_then(|st| st.pool),
            ..GroupState::default()
        };
        let parent = self.gstate_mut(&sub).map(|st| std::mem::replace(st, stack));
        // The parent is set aside where a member's own writes can find it:
        // the clear inside the layout kills each member's head order, and a
        // dying move's hand-back goes to the unit's real group (`docs/AI.md`
        // §212) — run820's Supply Wagon `1/205`, the army's leader, wrote its
        // 1 into the stack record on 4082 and the layout read it.
        self.orders.set_aside = parent.map(|p| (sub.who, sub.army, sub.pushed, p));
        self.group_action_move_to(
            &sub,
            to,
            QueuePos::New,
            true,
            angle,
            MoveKind::AttackTo,
            true,
        );
        let parent = self.orders.set_aside.take().map(|(.., p)| p);
        // The sub-group's own list as its layout walked it: `Group::sort`
        // runs on the stack record in place, and the record's tables are
        // indexed by the sorted list.
        let mut walked = sub.clone();
        self.stack_sort(&mut walked);
        let mine = match (parent, self.gstate_mut(&sub)) {
            (Some(p), Some(st)) => Some(std::mem::replace(st, p)),
            _ => None,
        };
        // **The copy-back** (`0070de..0070dfa0`): for each member of the
        // parent that the sub-group holds, the sub-group's slot — `off`,
        // `curr`, `angles` at the member's index in the sub-group — is
        // written into the parent's table **at the member's index in the
        // parent**, and `Unit::replace_form_id@005fd420` re-points every
        // group order the member holds at that index. So a siege unit past
        // the parent's `form_num` carries its slot in the parent's tail,
        // where `refresh_group_order` reads it (item 1493, `docs/AI.md`
        // §128: 1/141's `off` (23, 0) at index 62).
        if let Some(mine) = mine {
            for (k, &m) in g.list.iter().enumerate() {
                if !(self.units[m].open() && self.units[m].on_map) {
                    continue;
                }
                let Some(j) = walked.list.iter().position(|&x| x == m) else {
                    continue;
                };
                if let Some(st) = self.gstate_mut(&sub) {
                    // The arrays are the member count long once a member
                    // has been added through the seat; a record built
                    // before that is brought up to the list's length.
                    let n = g.list.len();
                    if st.off.len() < n {
                        st.off.resize(n, (0, 0));
                    }
                    if st.curr.len() < n {
                        st.curr.resize(n, Pos::new(0, 0));
                    }
                    if st.angles.len() < n {
                        st.angles.resize(n, 0);
                    }
                    if let Some(&o) = mine.off.get(j) {
                        st.off[k] = o;
                    }
                    if let Some(&o) = mine.curr.get(j) {
                        st.curr[k] = o;
                    }
                    if let Some(&o) = mine.angles.get(j) {
                        st.angles[k] = o;
                    }
                }
                for o in &mut self.units[m].orders {
                    if let Some(gm) = o.move_mut().and_then(|mv| mv.group.as_mut()) {
                        gm.form_id = k;
                    }
                }
            }
        }
        // `action_guard(anchor, who, QUEUE_NEW, 1)` on the parent: the
        // rest escort the anchor while it walks in (`docs/ORDERS.md` §24).
        // Golden chapter four's word, 1277: an AI army with a Supply Wagon
        // and no siege, whose three hoplites take a `GUARDORDER` on the
        // wagon on the army's own tick.
        self.group_action_guard(g, anchor, QueuePos::New, true);
    }

    /// `Group::action_guard(o, who, queue, no_siege)@006fcd30`
    /// (`docs/ORDERS.md` §24), for a **unit** target.
    ///
    /// `action_begin`, and the group's `form` goes to −1. The target is
    /// replaced by its squad's **captain** (`get_captain`, vslot `+0xe4`;
    /// the building test at vslot `+0x18` answers 1 for every unit). A
    /// stack group then gathers the members that can escort it: active, on
    /// the map, not a plane, of the target's domain — or a helicopter, or
    /// a sea transport beside a land target — not siege when `no_siege`,
    /// and not the target itself. On patch versions above 3 a target that
    /// is itself guarding one of the members has its orders cleared, so
    /// two units never guard each other. The escort is laid out by
    /// `compute_form` **at the target**, on bearing 0, width `0x32`, with
    /// the guard flag set — which reserves an artillery rank for the target
    /// and keeps the reverse negation off — and each member is given its
    /// slot's `off_x/off_y` as the guard offset: rewritten on a `GUARD`
    /// it already holds on this target, else a fresh `add_guard_order`.
    ///
    /// **A person's guard re-forms the target's whole escort** (item 5583,
    /// `docs/RECGAME.md` §231): with the leader's flag 4 up, every captain
    /// of the player's, by object number, that already guards the target
    /// and is not of the group is laid out too, ahead of the members, and
    /// takes its new spot. The sweep asks the slot's bit and the domain
    /// alone: neither the map, nor `is_plane`, nor the siege filter.
    ///
    /// **At `QUEUE_FIRST` the guard is inserted** (`006fcd30:73`; item 5665,
    /// `docs/RECGAME.md` §267), past the target's own slot and map tests:
    /// the leader's orders copied, a halt, the guard at `QUEUE_NEW` with the
    /// siege filter off, and the copies given behind it.
    ///
    /// SEAM, none reached by a capture on file: the building-target arm (every member
    /// `add_guard_order(o, who, −1, −1)`; this returns instead); and
    /// `Group::sort` inside `Form::compute`, a no-op on a list
    /// [`Self::group_add`] has just built captain-first.
    pub fn group_action_guard(
        &mut self,
        g: &Group,
        target: usize,
        queue: QueuePos,
        no_siege: bool,
    ) {
        if g.list.is_empty() {
            return;
        }
        // `006fcd30:70`-`:72`: the target's vslot `+8` (the slot's bit) and
        // `+0xbc`, never hit points (item 5401, `docs/RECGAME.md` §195.2).
        if !(self.units[target].open() && self.units[target].on_map) {
            return;
        }
        if queue == QueuePos::First {
            let insert = self.group_set_up_insert(g);
            self.group_action_halt(g, 0);
            self.group_action_guard(g, target, QueuePos::New, false);
            self.group_finish_insert(g, insert);
            return;
        }
        if let Some(st) = self.gstate_mut(g) {
            st.form = -1;
        }
        let whom = self.units[target].owner;
        if !self.is_ally(g.who, whom) || self.is_plane(target) {
            return;
        }
        let cap = self.top_captain(target);
        let dom = self.group_domain(cap);
        let mut local = Group {
            who: g.who,
            army: None,
            pushed: None,
            scratch: None,
            list: Vec::new(),
        };
        let admitted = |s: &Self, m: usize| {
            let flag = |f: u32| {
                s.units[m]
                    .ty
                    .is_some_and(|t| s.tables.unit_types[t].cols.flag(f))
            };
            flag(uflags::FLAG_HELICOPTER)
                || s.group_domain(m) == dom
                || (flag(uflags::FLAG_TRANSPORT) && dom == Domain::Land)
        };
        let human = self
            .cities
            .nation
            .get(g.who as usize)
            .is_some_and(|n| n.human);
        if human {
            // `:137`-`:177`, the loop whose foot is `006fd17c`.
            let mut held: Vec<usize> = (0..self.units.len())
                .filter(|&u| {
                    self.units[u].owner == g.who
                        && self.units[u].open()
                        && self.units[u].captain
                        && u != cap
                        && self.update_guard_order(u, cap).is_some()
                        && !g.list.contains(&u)
                        && admitted(self, u)
                })
                .collect();
            held.sort_unstable_by_key(|&u| self.units[u].index);
            for u in held {
                self.group_add(&mut local, u);
            }
        }
        for &m in &g.list {
            // `:187`-`:191`: vslot `+8`, `+0xbc`, `+0xc0` (item 5401).
            if !(self.units[m].open() && self.units[m].on_map) || self.is_plane(m) {
                continue;
            }
            if !admitted(self, m) || (no_siege && self.is_siege_unit(m)) {
                continue;
            }
            if m == cap && g.who == whom {
                continue;
            }
            self.group_add(&mut local, m);
        }
        // `Game::get_patch_version() > 3`: break a guard cycle.
        if self.order_type(cap) != index::NONE
            && g.list
                .iter()
                .any(|&m| self.update_guard_order(cap, m).is_some())
        {
            self.clear_orders(cap);
        }
        // `get_num_cap` (`:232`): the captains whose slot's bit is set
        // (`Group::get_num_cap@007145c0`, `+8 & 1`; item 5401).
        if !local
            .list
            .iter()
            .any(|&m| self.units[m].open() && self.units[m].captain)
        {
            return;
        }
        if self.group_find_leader(&local).is_none() {
            return;
        }
        // `compute_form(local, target, leader_flags >> 2 & 1, 0x32, ·, 1,
        // &0, loc, 1)`: formation 0 for an AI, the caller's angle of zero
        // standing, and the guard flag. The stack group's `facing` is the
        // `clear`ed zero, so the mirror is the leader toggle alone; the
        // reverse negation is skipped because the guard flag is set.
        let form = i32::from(human);
        let tp = self.units[cap].pos;
        let reverse = self.group_leader_faces_away(&local, Angle(0));
        let slots = self.form_compute(&local, tp, Angle(0), form, 0x32, reverse, true, &[]);
        for (k, &m) in local.list.iter().enumerate() {
            if m == cap || self.top_captain(m) == cap {
                continue;
            }
            let (dx, dy) = slots.off.get(k).copied().unwrap_or((0, 0));
            match self.update_guard_order(m, cap) {
                Some(i) => {
                    if let Body::Guard(x) = &mut self.units[m].orders[i].body {
                        x.dx = dx;
                        x.dy = dy;
                    }
                }
                None => self.add_guard_order(m, cap, dx, dy, queue),
            }
        }
    }

    /// `Group::action_follow(ox, whom, queue)@006fd510` (`docs/ORDERS.md`
    /// §28), reached from `CommandPackage::process_follow@009479c0` with
    /// the command's leader and queue position.
    ///
    /// `action_begin`, then a group of buildings returns. The group's
    /// `form` goes to −1. The leader must be active, on the map and not a
    /// plane (vslots `+0x8`, `+0xbc`, `+0xc0`). Every member that is the
    /// same, and is not the leader's own captain of the same player
    /// (`get_captain`, vslot `+0xe4`), gets one
    /// [`Sim::add_follow_order`]. **There is no `is_ally` test**: a player
    /// may follow anyone's unit.
    ///
    /// **At `QUEUE_FIRST` the follow is inserted** (`006fd510:40`; item 5665,
    /// `docs/RECGAME.md` §267), ahead of every test of the target:
    /// `set_up_insert`, `action_halt`, the follow at `QUEUE_NEW`,
    /// `finish_insert`. A target that is refused still halts the group and
    /// gives the copies again.
    ///
    /// `target` is `None` for a number no unit holds, a dead unit's or a
    /// building's (item 5680, §273): `process_follow@009479c0` tests nothing
    /// before the call, so the insert runs for it, and past the insert the
    /// `form` is cleared and `is_valid_unit` refuses it. The one test ahead
    /// of both, `ox` and `whom` not negative, is the caller's.
    ///
    /// SEAM, none reached by a capture on file: the scenario's
    /// `ignore_orders` sweep; a buildings group, which the command's
    /// `process_group` cannot build from units.
    pub fn group_action_follow(&mut self, g: &Group, target: Option<usize>, queue: QueuePos) {
        if queue == QueuePos::First {
            let insert = self.group_set_up_insert(g);
            self.group_action_halt(g, 0);
            self.group_action_follow(g, target, QueuePos::New);
            self.group_finish_insert(g, insert);
            return;
        }
        if let Some(st) = self.gstate_mut(g) {
            st.form = -1;
        }
        let Some(target) = target.filter(|&t| self.group_member_orderable(t)) else {
            return;
        };
        let whom = self.units[target].owner;
        let cap = self.top_captain(target);
        for &m in &g.list {
            if !self.group_member_orderable(m) || (m == cap && g.who == whom) {
                continue;
            }
            self.add_follow_order(m, target, queue);
        }
    }

    /// `Group::action_garrison(ox, whom, queue, search)@00700490`
    /// (`docs/ORDERS.md` §29), reached from
    /// `CommandPackage::process_garrison@00948760` with the command's
    /// building and queue position, and `search` 0.
    ///
    /// `action_begin`; the group's `form` goes to −1. The building must be
    /// the group's player's or a mutual ally's, alive, with a garrison
    /// limit, and not an unassimilated city. Then every member that is
    /// active, on the map and not a plane gets one
    /// [`Sim::add_garrison_order`] with the action bit — **if its type
    /// `can_garrison` the building's**; a member that cannot gets nothing.
    /// A member whose action is already a GARRISON is `repath`ed and has
    /// its head killed first.
    ///
    /// The walk is [`crate::groups::garrison_view::action_garrison_steps`], swept
    /// against the original (item 3376); the SEAMs are
    /// [`crate::groups::garrison_view::SimGarrison`]'s, none reached by a capture on
    /// file.
    pub fn group_action_garrison(&mut self, g: &Group, b: usize, queue: QueuePos) {
        self.group_action_garrison_search(g, b, queue, false);
    }

    /// [`Self::group_action_garrison`] with its fifth argument, `search`,
    /// which the City's alarm passes as 1 (item 1167, `docs/GOLDEN.md`
    /// §49): each member is sent to `Unit::find_garrison_build@00605040`'s
    /// building of the city when it finds one, the building `b` otherwise,
    /// and the order carries `search`. At `QUEUE_NEW` a **worker**
    /// (`ObjectData::is_worker@0046fa10`: `0x32`..`0x35`) takes its order
    /// at `QUEUE_FIRST`, in front of what it holds, with the same `search`
    /// (`00700a05`..`00700a13`: `edx` is still `param_4` from `007008c4`
    /// or `00700909`).
    pub fn group_action_garrison_search(
        &mut self,
        g: &Group,
        b: usize,
        queue: QueuePos,
        search: bool,
    ) {
        let queue = match queue {
            QueuePos::First => 0,
            QueuePos::Last => 1,
            QueuePos::New => 2,
        };
        let who = i32::from(self.buildings[b].owner);
        let mut view = crate::groups::garrison_view::SimGarrison { sim: self, g };
        crate::groups::garrison_view::action_garrison_steps(
            &mut view,
            b as i32,
            who,
            queue,
            i32::from(search),
            0,
        );
    }

    /// `ObjectData::is_worker@0046fa10`: the type is `0x32`..`0x35` — the
    /// Citizen, its tribe's, and the two Scholars.
    pub(crate) fn is_worker(&self, u: usize) -> bool {
        (0x32..=0x35).contains(&self.units[u].type_index)
    }

    /// **`Group::action_siege_attack(ox, whom, queued)@00706ff0`** (item
    /// 5530), reached from `CommandPackage::process_siege_attack@00949ae0`
    /// alone: the group's siege attacks and the rest guards it. Last member
    /// first, each siege unit on the map leaves the group's own record
    /// ([`Self::seat_kill`]) for a group on the stack. With one that has a
    /// leader, that group takes the attack and what is left of `g` guards
    /// its leader (the siege filter off); with none, the whole group
    /// attacks, a plain [`Self::group_action_attack`].
    ///
    /// SEAM: the scenario's `ignore_orders`.
    pub fn group_action_siege_attack(&mut self, g: &Group, target: Obj, queue: QueuePos) {
        let mut sub = Group::stack(g.who);
        let mut rest = g.clone();
        for &u in g.list.iter().rev() {
            if self.units[u].open() && self.units[u].on_map && self.is_siege_unit(u) {
                if let Some(seat) = Self::seat_of_group(g) {
                    self.seat_kill(seat, u, false, false);
                }
                rest.list.retain(|&m| m != u);
                self.group_add(&mut sub, u);
            }
        }
        if self.group_find_leader(&sub).is_none() {
            self.group_action_attack(g, target, true, queue, 0);
            return;
        }
        self.group_action_attack(&sub, target, true, queue, 0);
        if let Some(leader) = self.group_find_leader(&sub) {
            self.group_action_guard(&rest, leader, queue, false);
        }
    }

    /// `Group::action_eject_all(back_to_work, who, eject_o, eject_who)
    /// @00710b40` (`docs/ORDERS.md` §29), reached from
    /// `CommandPackage::process_eject_all@00947fe0` on a group of
    /// buildings. With `who < 0`, or `eject_who < 0` and `who` the group's,
    /// every building of the group, last first, that is alive, holds a
    /// squad and is no hangar gets `Object::eject_contents(0, −1, 0,
    /// back_to_work == 0)`, which for a building on the map defers:
    /// [`Sim::eject_contents`], one squad a frame from the head.
    ///
    /// **With `back_to_work` 1** (item 5577, `docs/CLIENT_INPUT.md` §131.3)
    /// it is `eject_contents(0, PEASANTS, 0, 0)`, the all-clear's own call:
    /// the Citizens and Militia out at once with their orders kept
    /// ([`Sim::eject_citizens_now`]), everyone else left inside.
    ///
    /// Before the walk the arm writes −1 over the group's `form` (`:32`,
    /// item 5628, `docs/RECGAME.md` §253): `copy_group@006fa690` leaves the
    /// field alone, so the slot's last group's stood until here.
    ///
    /// The `eject_o`/`eject_who` arm, which pulls one player's units out of
    /// another's building, is [`Sim::action_eject_from`]. A group of one boat, with
    /// the two types (`0x140`, `0x13e`) that die when emptied, is
    /// [`Sim::boat_eject_all`] (item 3521).
    pub fn action_eject_all(
        &mut self,
        back_to_work: i32,
        who: Player,
        buildings: &[usize],
        eject_who: i32,
        cmd_who: i32,
    ) {
        if !eject_all_own_arm(i32::from(who), eject_who, cmd_who) {
            return;
        }
        if let Some(st) = self.pushed_buildings_state_mut(who, buildings) {
            st.form = -1;
        }
        for &b in buildings.iter().rev() {
            let bd = &self.buildings[b];
            if !eject_all_wants(
                bd.alive,
                || !bd.garrison.is_empty(),
                || bd.ty.is_some_and(|t| self.is_hangar(t)),
            ) {
                continue;
            }
            match eject_all_terms(back_to_work) {
                (ty, _) if ty < 0 => self.eject_contents(b, false),
                _ => self.eject_citizens_now(b),
            }
        }
    }

    /// **The other arm of `Group::action_eject_all@00710b40`** (item 5660,
    /// `docs/CLIENT_INPUT.md` §152): `who`'s units out of building `b`,
    /// another slot's. The chain is asked from its head for the first
    /// object of `who`'s, which takes `Unit::come_out(0)` in this call, its
    /// orders kept, and then from the head again; the holder's stay. The
    /// group it is called on is not read, and its `form` stands.
    ///
    /// **Ours**: a `come_out` that refuses ends the walk. The original asks
    /// the same unit again and never returns.
    ///
    /// SEAM: a container that is a unit, one's own aboard an ally's boat.
    pub fn action_eject_from(&mut self, who: Player, b: usize) {
        for _ in 0..self.units.len() {
            let chain = &self.buildings[b].garrison;
            let Some(&u) = chain.iter().find(|&&u| self.units[u].owner == who) else {
                return;
            };
            if !self.come_out(u) {
                return;
            }
        }
    }

    /// `Group::action_patrol@007030c0` (`docs/ORDERS.md` §27), reached from
    /// `CommandPackage::process_patrol@00949380` with the command's point
    /// and queue position.
    ///
    /// The point is clamped into the world and a `QUEUE_FIRST` taken as
    /// `QUEUE_NEW`; the group's `form` goes to −1. The patrol's first point
    /// is the group's location ([`Self::group_loc`], the leader's position
    /// unless the group stands on its own order point), and every member
    /// that is on the map, not a plane and not busy gets a
    /// `GroupPatrolOrder` from it to the click, with the group's id, its
    /// own index and the leader. `order_num` steps once after the loop.
    ///
    /// A plane leader or any plane member hands the whole call to
    /// `action_air_patrol` ([`Self::group_action_air_patrol`]).
    ///
    /// **Under shift the leader is asked first** (`:85`-`:95`, `:152`; item
    /// 5574, `docs/RECGAME.md` §228). Where it holds a patrol, a member
    /// that holds one too has the click appended to it as clicked, and one
    /// that does not takes a new patrol; where the leader holds none, every
    /// member takes a new one, one already patrolling too. A new one goes
    /// from [`Self::group_loc_to`], last in the queue.
    ///
    /// SEAMS, none of which a player's command on land units reaches: a member off the map with type flag `0x20` gets a
    /// plain move; the scenario's `ignore_orders` filter; a buildings
    /// group. `UnitData::is_busy@0060a370` is [`Self::is_busy`]: a head pack
    /// or unpack, never another cast — and a lone member's alone, since a
    /// group's leader halts every member in `do_patrol`'s `QUEUE_FIRST`
    /// move the same frame (item 3988, `docs/GOLDEN.md` §181).
    pub fn group_action_patrol(&mut self, g: &Group, to: Pos, queue: QueuePos) {
        let to = self.restrict_pos(to);
        let queue = if queue == QueuePos::First {
            QueuePos::New
        } else {
            queue
        };
        if let Some(st) = self.gstate_mut(g) {
            st.form = -1;
        }
        let Some(leader) = self.group_find_leader(g) else {
            return;
        };
        // `count(COUNT_DOMAIN, 4)`: param 4 counts vslot `+0xc0`, `is_plane`,
        // over the alive members — a Helicopter is not counted, so a group
        // with one and no plane takes the land arm (item 3967, `docs/GOLDEN.md`
        // §173).
        if self.is_plane(leader)
            || g.list
                .iter()
                .any(|&m| self.units[m].alive() && self.is_plane(m))
        {
            self.group_action_air_patrol(g, to, queue);
            return;
        }
        let from = if queue == QueuePos::Last {
            self.group_loc_to(g)
        } else {
            self.group_loc(g)
        };
        let Some(from) = from else {
            return;
        };
        let appends = queue == QueuePos::Last && self.update_patrol_order(leader, None).is_some();
        let id = group_move_id(self.group_id(g), self.frame, self.group_order_num(g));
        for (i, &m) in g.list.iter().enumerate() {
            if !self.group_member_orderable(m) {
                continue;
            }
            let busy = self.is_busy(m);
            if busy {
                continue;
            }
            if appends
                && let Some(at) = self.update_patrol_order(m, None)
                && let Body::Patrol(p) = &mut self.units[m].orders[at].body
            {
                p.push(to);
                continue;
            }
            self.add_patrol_order(m, (from, to), id, i, leader, queue);
        }
        self.bump_order_num(g);
    }

    /// **`Group::action_air_patrol(x, y, queue)@007029d0`** (item 3911,
    /// `docs/GOLDEN.md` §158), which [`Self::group_action_patrol`] hands a
    /// group with a plane leader or an air member. The point is clamped
    /// into the world, and every member that is a plane (`is_plane`: domain
    /// 2, not a helicopter), not busy and not a missile (`type +0x1e4 &
    /// 0x8000000`) takes `add_air_patrol_order(x, y, home, 1)`: the home is
    /// the front air order's (a `STRAFE`, `AIR_PATROL` or
    /// `AIR_ATTACK_GROUND`, `+4`/`+8`), else `get_inside`, and a plane with
    /// neither takes nothing. The adder's queue argument is the constant 1,
    /// not the command's. run1505's Fighter `0/6`, flying home on its strafe:
    /// one `AIRPATROLORDER` over (7680, 11520), home `0/2007`, on 682.
    ///
    /// **A group with a member that is no plane is split** (item 5559,
    /// `docs/RECGAME.md` §220): each open member is `Group::add`ed to one of
    /// two groups on the stack, the planes' and the others' (`702b48`,
    /// `702be4`), which carry this group's `id` and `facing` ([`Scratch`])
    /// and an otherwise cleared record. The planes' runs this function
    /// again, the others' takes `action_move_to(x, y, queue, 0, 0, MOVE_TO,
    /// 0, −1, −1, 0)`, and the `facing` that move leaves on its copy is
    /// written back: the group's own, or 0 where the move split again and
    /// cleared the copy. run2884's 7,901 and run2885's 6,701.
    ///
    /// **Under shift a plane whose current order is an `AIR_PATROL` has the
    /// point appended to it** (`:203`, item 5574): the plane's own head is
    /// asked, not the leader's list; the point is stored relative to a home
    /// that is an open Carrier, and the action bit is set.
    ///
    /// SEAMS: the empty-tank feedback is the interface's alone; the
    /// scenario's `ignore_orders` filter.
    pub fn group_action_air_patrol(&mut self, g: &Group, to: Pos, queue: QueuePos) {
        let (mut planes, mut rest) = (self.split_half(g), self.split_half(g));
        for &m in &g.list {
            if self.units[m].open() {
                let to = if self.is_plane(m) {
                    &mut planes
                } else {
                    &mut rest
                };
                self.group_add(to, m);
            }
        }
        if !rest.list.is_empty() {
            self.group_action_air_patrol(&planes, to, queue);
            let facing = !self.move_clears(&rest, to) && self.group_facing(&rest);
            let kind = MoveKind::MoveTo;
            self.group_action_move_to(&rest, to, queue, false, Angle(0), kind, false);
            if let Some(st) = self.gstate_mut(g) {
                st.facing = facing;
            }
            return;
        }
        let to = self.restrict_pos(to);
        for &m in &g.list {
            if !self.units[m].alive() || !self.is_plane(m) {
                continue;
            }
            let busy = self.is_busy(m);
            if busy || self.profile(Obj::Unit(m)).has(crate::combat::mask::MISSILE) {
                continue;
            }
            if queue == QueuePos::Last
                && let Some(Body::AirPatrol(p)) = self.current_order(m).map(|o| &o.body)
            {
                let home = p.home.map(|h| self.home_holder(h));
                let deck = home.and_then(Obj::unit).map(|c| &self.units[c]);
                let from = match deck {
                    Some(c) if c.open() => Pos::new(to.x - c.pos.x, to.y - c.pos.y),
                    _ => to,
                };
                if let Some(o) = self.units[m].orders.front_mut()
                    && let Body::AirPatrol(p) = &mut o.body
                {
                    p.push(from);
                    o.flags |= flag::ACTION;
                }
                continue;
            }
            let home = match self.current_air(m) {
                Some(a) => a.home,
                None => self.host_of(m),
            };
            if home.is_some() {
                self.add_air_patrol_order(m, to, home, true);
            }
        }
    }

    /// An empty group on the stack that carries `g`'s `id` and `facing`: one
    /// half of the splits of [`Self::group_action_air_patrol`] and
    /// [`Self::group_action_flight`], and of no other. A siege attack's and
    /// a guard's stack groups carry an `id` of -1.
    fn split_half(&self, g: &Group) -> Group {
        Group {
            scratch: Some(Scratch {
                id: self.group_id(g),
                facing: self.group_facing(g),
            }),
            ..Group::stack(g.who)
        }
    }

    /// A move of the stack group `g` to `to` splits it again and clears the
    /// copy, its `facing` with it (item 5559).
    fn move_clears(&self, g: &Group, to: Pos) -> bool {
        self.group_is_on_map(g) && self.split_move_group(g, to).is_some()
    }

    /// **`GroupData::is_in_air_range(o, whom)@0070b6b0`** (item 3911,
    /// `docs/GOLDEN.md` §158): `Console::execute_at_cursor@007c6630:3116`'s
    /// test for a right-click on an enemy with a selection that carries
    /// planes. Whether the target object is within `mana × get_speed(·, 1)`
    /// of a plane, the listing's arithmetic (`0070b6b0`–`0070b9d0`):
    ///
    /// - **a building selection** (`+0x49`): each live member that
    ///   `can_carry(AIR)` measures `vector_dist(target − member)` once, and
    ///   any plane in its `inside_down` chain whose `UnitData::mana` times
    ///   its speed at its own point (vslot `+0x17c`, flag 1) reaches it
    ///   answers 1;
    /// - **a unit selection**: each live member that is off the map and a
    ///   fixed-wing plane measures from the host `get_inside` names.
    ///
    /// run1505b's Airbase `0/2007` with the Fighter `0/6` inside, on
    /// `1/2006`: 1, and the click issued the launch on 807.
    ///
    /// SEAM: `can_carry(AIR)` is [`Self::is_hangar`] here (an Airbase or a
    /// Missile Silo); a carrier selected is the unit arm's host, not
    /// reached.
    pub fn is_in_air_range(&self, buildings: &[usize], units: &[usize], target: Obj) -> bool {
        let at = self.pos_of(target);
        let reach = |u: usize| self.unit_mana(u) * self.get_speed(u, 1);
        for &b in buildings {
            let bd = &self.buildings[b];
            if !bd.alive || !bd.ty.is_some_and(|t| self.is_hangar(t)) {
                continue;
            }
            let d = crate::world::vector_dist(at.x - bd.pos.x, at.y - bd.pos.y);
            if bd.garrison.iter().any(|&u| d <= reach(u)) {
                return true;
            }
        }
        for &u in units {
            let un = &self.units[u];
            if !un.alive() || un.on_map || !self.is_plane(u) {
                continue;
            }
            let Some(host) = un.inside else {
                continue;
            };
            let h = self.buildings[host].pos;
            if crate::world::vector_dist(at.x - h.x, at.y - h.y) <= reach(u) {
                return true;
            }
        }
        false
    }

    /// **`Group::action_air_attack_ground(x, y, queue)@00703d80`** (item
    /// 3911, `docs/GOLDEN.md` §158), which `Group::action_attack_ground@
    /// 00704520:119-168` hands a group whose leader is a plane or carries
    /// `AIR`. The point is clamped into the world, and each live member that
    /// is a plane and not busy takes `add_air_attack_ground_order(x, y,
    /// home, queue, 1)`: the home is the front air order's (a `STRAFE`,
    /// `AIR_PATROL` or `AIR_ATTACK_GROUND`), else `get_inside`, and a plane
    /// with neither takes nothing. run1505b's Bomber `0/7`, on its patrol
    /// over the Barracks' point: one `AIRATTACKGROUNDORDER` there, home
    /// `0/2007`, on 682.
    ///
    /// **The missile's arms** (item 5520, `docs/CLIENT_INPUT.md` §110.7, a
    /// reading): one its host's `launching` holds is passed over
    /// (`703f14`); a group with a member of the `NUCLEARMISSILE` line asks
    /// that line alone (`704010`); once a missile is sent no later member
    /// is asked, a plane included (`70404e`); and a missile goes only where
    /// [`Self::missile_may_strike_ground`] lets it. A refused one ends
    /// nothing, so the next is asked.
    ///
    /// SEAMS, none of which run1505b reaches: the empty-tank and the
    /// refusals' feedback is the interface's (5516b); the scenario's
    /// `ignore_orders` filter.
    pub fn group_action_air_attack_ground(&mut self, g: &Group, at: Pos, queue: QueuePos) {
        const NUKE: crate::tech::TypeId = crate::air::airbase::NUCLEARMISSILE;
        let at = self.restrict_pos(at);
        let nukes = g
            .list
            .iter()
            .any(|&m| self.units[m].open() && self.air_line_is(m, NUKE));
        for &m in &g.list {
            if !self.units[m].alive() || !self.is_plane(m) {
                continue;
            }
            let missile = self.profile(Obj::Unit(m)).has(crate::combat::mask::MISSILE);
            if missile && self.is_launching(m) {
                continue;
            }
            let busy = self.is_busy(m);
            if busy || nukes && !self.air_line_is(m, NUKE) {
                continue;
            }
            let home = match self.current_air(m) {
                Some(a) => a.home,
                None => self.host_of(m),
            };
            let Some(home) = home else {
                continue;
            };
            if missile && !self.missile_may_strike_ground(m, home, at) {
                continue;
            }
            self.add_air_attack_ground_order(m, at, Some(home), queue, true);
            if missile {
                return;
            }
        }
    }

    /// Whether `u`'s host holds it in `launching` (`+0x44`).
    fn is_launching(&self, u: usize) -> bool {
        self.host_of(u).is_some_and(|h| match h {
            Obj::Building(b) => self.buildings[b].launching.contains(&u),
            Obj::Unit(c) => self.units[c].launching.contains(&u),
        })
    }

    /// `Group::action_air_attack_ground@00703d80`'s questions of a missile
    /// (item 5520, `docs/CLIENT_INPUT.md` §110.7), in its order: war is
    /// allowed, whoever owns the point (`704180`); the point's owner
    /// ([`Self::ground_owner_for_a_missile`]), when another player, holds
    /// no Missile Shield (`704294`) and is not at peace with the sender
    /// (`704307`); and the home is within `mana × get_speed(·, 1)` of the
    /// point (`70436a`), what the tank has burnt not asked.
    fn missile_may_strike_ground(&self, u: usize, home: Obj, at: Pos) -> bool {
        if !self.war_allowed() {
            return false;
        }
        let who = self.units[u].owner;
        if let Some(l) = self.ground_owner_for_a_missile(at.cell())
            && l != who
            && (self.missile_defense_held(l) || self.is_peace(who, l))
        {
            return false;
        }
        let h = self.pos_of(home);
        let d = crate::world::vector_dist(h.x - at.x, h.y - at.y);
        d <= self.unit_mana(u) * self.get_speed(u, 1)
    }

    /// Whose ground a missile's point is (`7041ae`..`704276`): the cell's
    /// owner, and for an ocean cell the first of `move_x/y[1..=120]`'s
    /// cells that is on the map, no ocean and owned.
    fn ground_owner_for_a_missile(&self, c: crate::world::Cell) -> Option<Player> {
        if !self.world.is_ocean(c) {
            return self.world.owner(c).player();
        }
        crate::world::MOVE_289[1..=120]
            .iter()
            .map(|&(dx, dy)| crate::world::Cell::new(c.x + dx, c.y + dy))
            .filter(|&n| self.world.contains(n) && !self.world.is_ocean(n))
            .find_map(|n| self.world.owner(n).player())
    }

    /// **`Group::action_recall@006fa7e0`**, the `recall` command's (byte
    /// 0x23, `CommandPackage::process_recall@00947bd0`) group action: a
    /// leader whose type is domain 2 hands the call to
    /// [`Self::group_action_return`] (item 3911, `docs/GOLDEN.md` §158),
    /// which writes no `form`.
    ///
    /// Any other group, of units or of buildings, has its `form` (`+0x10`)
    /// set to −1 (`:87`) and every plane homed on a member called home or
    /// kept in: a Carrier's recall (item 5586). `clear_gather` ahead of it
    /// asks for a building. The harness reaches a building selection by
    /// [`Self::group_action_recall_buildings`] (item 3912).
    pub fn group_action_recall(&mut self, g: &Group) {
        if g.list.is_empty() {
            return;
        }
        if let Some(leader) = self.group_find_leader(g)
            && self.group_domain(leader) == Domain::Air
        {
            self.group_action_return(g);
            return;
        }
        if let Some(st) = self.gstate_mut(g) {
            st.form = -1;
        }
        let hosts: Vec<Obj> = g.list.iter().map(|&m| Obj::Unit(m)).collect();
        self.recall_homed_planes(g.who, &hosts);
    }

    /// **`Group::action_return@006fad40`** (item 3911, `docs/GOLDEN.md`
    /// §158): each member that is not a missile and stands on the map takes
    /// its front air order's home: the order's `cruising_alt` and
    /// `sharp_turn` are kept, its orders are closed (`unit_masks &=
    /// ~0x4000000`, the path emptied, `close_orders`, `clear_partial_path`,
    /// `update_action`), and `add_strafe_order(-1, -1, home, 0, QUEUE_NEW,
    /// 0)` lays a strafe home, which takes `returning` 1 for having no
    /// target; the two kept fields are written back into it. run1505's
    /// Bomber `0/8`, on its strafe at `1/2006`: on 854 one `STRAFEORDER`,
    /// target −1, `mandatory 0`, home `0/2007`, `cruising_alt` 1600,
    /// `returning 1`, the patrol behind it gone.
    ///
    /// SEAMS, none of which run1505 reaches: a helicopter (`+0x2b4 & 0x20`)
    /// on the map is closed and given a strafe with no home, flying home;
    /// a plane inside a host is closed and cut from the host's
    /// `launching` list (`+0x44`), which this crate does not carry; a front
    /// `SPECIALANIMORDER` (a landing) gives its own air order; the
    /// scenario's filter of units that ignore orders.
    pub fn group_action_return(&mut self, g: &Group) {
        for &m in &g.list {
            if !self.units[m].alive() || !self.is_plane(m) {
                continue;
            }
            if self.profile(Obj::Unit(m)).has(crate::combat::mask::MISSILE) {
                continue;
            }
            if self.host_of(m).is_some() {
                continue;
            }
            let Some(air) = self.current_air(m) else {
                continue;
            };
            self.units[m].path.clear();
            self.close_orders(m);
            self.clear_partial_path(m);
            self.update_action(m);
            self.add_strafe_order(m, None, air.home, false, QueuePos::New, false);
            self.set_cruising_alt(m, air.cruising_alt);
            self.set_sharp_turn(m, air.sharp_turn);
        }
    }

    /// `Group::redo_patrol_order@00706d90`, `finish_insert`'s case `0x16`
    /// (`docs/ORDERS.md` §27): after a group `QUEUE_FIRST` has halted every
    /// member, each one that is on the map, not a plane and not a missile
    /// (`obj_masks & 0x8000000`) is given the saved patrol again at
    /// `QUEUE_LAST` — its points, its id, its leader and **its
    /// `form_id`, the leader's** — and then the saved `waypoint` is
    /// written into the new order (`update_patrol_order(id)`). run184's
    /// squad carries `form_id 0` on all three patrols from its first leg.
    pub(crate) fn group_redo_patrol_order(&mut self, g: &Group, p: crate::orders::PatrolOrder) {
        let mut v = crate::groups::redo_patrol_view::SimRedoPatrol::new(self, g, p);
        crate::groups::redo_patrol_view::redo_patrol_order_steps(&mut v);
    }

    /// §9's anchor score.
    pub(super) fn siege_anchor(&self, g: &Group, sub: &Group) -> Option<usize> {
        let mut best: Option<(i32, usize)> = None;
        for &c in &sub.list {
            let p = self.units[c].pos;
            let mut total = 0;
            for &u in &g.list {
                // `0070d830:193`-`:194` gates every summed member on
                // vslot `+8` (the slot's bit) and `+0xbc`, so a garrisoned
                // or carried member does not drag the anchor towards
                // itself, and one open past its hits does (item 5401).
                if !self.units[u].open() || !self.units[u].on_map {
                    continue;
                }
                let q = self.units[u].pos;
                total += ((p.x - q.x).abs() + (p.y - q.y).abs()) >> 10;
            }
            if best.is_none_or(|(bt, _)| total < bt) {
                best = Some((total, c));
            }
        }
        best.map(|(_, c)| c)
    }

    /// `Group::action_flight(ox, whom, orders, shift, ctrl, alt)@006fb260`
    /// (`docs/ORDERS.md` §32): the flight command's one call, and the
    /// only maker of a player's `StrafeOrder`. `kind` is the command's
    /// `orders`: [`Flight::Home`] for `MOVE_TO`, a right-click on one's
    /// own base, and [`Flight::Strike`] for `ATTACK`, one on an enemy.
    ///
    /// The target must be live (`+8 & 1`); a flight home must name one of
    /// the group's own Airbases (`can_carry(AIR)`). Then, per member
    /// (the loop's bound is `group.num`):
    /// - **a member already on a `STRAFE`** has that order re-pointed and
    ///   gets no new one. A strike writes the target and its point, then
    ///   `returning 0`, `mandatory 1` and the action bit; a flight home
    ///   writes the base as its home, no target, `returning 1`,
    ///   `mandatory 1` and the action bit;
    /// - **any other member**'s "inside" is its `inside_up`, or under an
    ///   `AIR_PATROL` or an `AIR_ATTACK_GROUND` that order's home, where a
    ///   missile takes nothing (item 5499, `docs/CLIENT_INPUT.md` §110.5).
    ///   A strike needs it; a flight home gives `add_strafe_order(−1, −1, base,
    ///   who, 1, QUEUE_NEW, 1)` unless the member already stands in that
    ///   base.
    ///
    /// So **an aircraft on the ground outside a base takes no strike at
    /// all**, and no feedback beyond the console's: run223's block 622.
    ///
    /// **A strike on a mixed group splits first**: the planes are flown by
    /// this call on a group of their own, and the rest take
    /// `action_attack(o, whom, mandatory 1, QUEUE_NEW)` (item 3991,
    /// `docs/GOLDEN.md` §184). Both halves carry the group's `id` and
    /// `facing`, and the `facing` the walkers' call leaves is written back.
    /// **The group's `form` goes to -1 behind the split** (`:180`): a strike
    /// of planes alone and a flight home past its gates clear it, and a
    /// strike with a walker in it keeps it (item 5574, `docs/RECGAME.md`
    /// §228). **A flight home asks `can_carry` of each
    /// member**, which counts the base's homed planes in the air too.
    ///
    /// SEAMs, none reached by run223: the `NUCLEARMISSILE` arm, the missile arm of each gate, the empty-tank
    /// arms (this crate carries no fuel, so a tank is never empty), the
    /// `FIGHTERBOMBER` `home_base` gate and a carrier as the base. A strike
    /// from inside a base is [`Sim::strike_from_inside`]: a missile's three
    /// gates, a plane's none (item 3968), and the war test of both.
    pub fn group_action_flight(&mut self, g: &Group, target: Obj, kind: Flight) {
        let live = match target {
            // `action_flight@006fb260:103`-`:104`, `+8 & 1` (item 5431,
            // the ledger's A-12).
            Obj::Unit(i) => self.units.get(i).is_some_and(|u| u.open()),
            Obj::Building(b) => self.buildings.get(b).is_some_and(|b| b.alive),
        };
        if !live {
            return;
        }
        let base = match (kind, target) {
            (Flight::Home, Obj::Building(b))
                if self.buildings[b].owner == g.who
                    && self.buildings[b].ty.is_some_and(|t| {
                        crate::cities::build::is(
                            &self.tables.build_types,
                            t,
                            crate::cities::build::Ident::Airbase,
                        )
                    }) =>
            {
                Some(b)
            }
            (Flight::Home, _) => return,
            (Flight::Strike, _) => None,
        };
        // **The split** (`6fb3f9`..`6fb53f`, item 3991, `docs/GOLDEN.md`
        // §184): a strike whose live members are not all planes
        // (`UnitData::is_plane`, vslot `+0xc0`: a helicopter is no plane)
        // hands the planes to this call again on a group of their own, and
        // the rest to `action_attack(o, whom, 1, QUEUE_NEW, 0)` — or
        // `action_guard` on an ally's target — and returns.
        if kind == Flight::Strike {
            let (mut air, mut rest) = (self.split_half(g), self.split_half(g));
            for &u in &g.list {
                // `:133`-`:136`, vslot `+8` (item 5431, A-12).
                if !self.units[u].open() {
                    continue;
                }
                if self.is_plane(u) {
                    self.group_add(&mut air, u);
                } else {
                    self.group_add(&mut rest, u);
                }
            }
            if !rest.list.is_empty() {
                self.group_action_flight(&air, target, Flight::Strike);
                let whom = self.owner_of(target);
                let mut cleared = false;
                if whom < crate::world::PLAYER_SLOTS && self.is_ally(g.who, whom) {
                    // SEAM: `action_guard` on an ally's building, which
                    // this crate's guard does not take.
                    if let Obj::Unit(t) = target {
                        self.group_action_guard(&rest, t, QueuePos::New, false);
                    }
                } else {
                    // The attack marches on a city at zero health alone.
                    cleared = matches!(target, Obj::Building(b) if self.capture_eligible(b))
                        && self.move_clears(&rest, self.pos_of(target));
                    self.group_action_attack(&rest, target, true, QueuePos::New, 0);
                }
                let facing = !cleared && self.group_facing(&rest);
                if let Some(st) = self.gstate_mut(g) {
                    st.facing = facing;
                }
                return;
            }
        }
        if let Some(st) = self.gstate_mut(g) {
            st.form = -1;
        }
        let point = self.pos_of(target);
        for &u in &g.list {
            // `:189`, `+8 & 1` (item 5431, A-12).
            if !self.units[u].open() {
                continue;
            }
            // `MOVE_TO`'s gate (`6fb5f0`..`6fb67b`): `ObjectData::can_carry`
            // on each member, whose room counts every plane homed on the
            // base, flying or standing (`num_aircraft_here(0)`, item 3991).
            if let Some(b) = base
                && self.is_air_unit(u)
                && !self.base_can_carry(b, u)
            {
                continue;
            }
            if let Some(o) = self.units[u].orders.front_mut()
                && let Body::Strafe(ref mut sf) = o.body
            {
                match kind {
                    Flight::Strike => {
                        sf.target = Some(target);
                        sf.at = Some(point);
                        sf.returning = false;
                    }
                    Flight::Home => {
                        sf.home = base.map(Obj::Building);
                        sf.target = None;
                        sf.at = None;
                        sf.returning = true;
                    }
                }
                sf.mandatory = true;
                o.flags |= flag::ACTION;
                continue;
            }
            // A building, or the Carrier it rides (item 5515).
            let inside = self.host_of(u);
            // `6fba3b`'s `is_air` of the member's order: under an
            // `AIR_PATROL` or an `AIR_ATTACK_GROUND` a missile takes
            // nothing, and any other plane's "inside" is that order's home
            // (item 5499). A `STRAFE` was re-pointed above.
            let air = self.current_air(u);
            if air.is_some() && self.profile(Obj::Unit(u)).has(crate::combat::mask::MISSILE) {
                continue;
            }
            match kind {
                // A strike from inside a base: `crate::air`'s inside arm
                // (`docs/ORDERS.md` §38.2, item 836).
                Flight::Strike => {
                    if let Some(b) = air.map_or(inside, |a| a.home) {
                        self.strike_from_inside(u, b, target);
                    }
                }
                Flight::Home => {
                    let base = base.map(Obj::Building);
                    if inside != base {
                        self.add_strafe_order(u, None, base, true, QueuePos::New, true);
                    }
                }
            }
        }
    }

    /// `Group::action_attack(o, whom, mandatory, queue, ignore)` (§10):
    /// three passes by domain, the `ignore` mask, and the `mandatory == 0`
    /// melee retarget — **as the steps of [`crate::groups::attack_view`]** (item
    /// 3362), which the sweep holds to the original call for call; this is
    /// the crate's view over them ([`crate::groups::attack_view::SimAttack`]).
    ///
    /// The one line that is the crate's own is the target's liveness: the
    /// original asks only `whom >= 0` (this crate's callers other than
    /// `finish_insert` are held to the live; [`Self::group_action_attack_slot`]
    /// is case 10's, item 5200). **A unit is live off the map too** (item 4949, `docs/RECGAME.md`
    /// §18.3): `Group::action_attack@00712490` asks the group's
    /// `is_on_map` and `whom >= 0` and nothing of the target's place, so a
    /// player's attack on a garrisoned unit is issued and the member's
    /// `do_attack` answers it. Asking [`Sim::struck`] (`on_map`) dropped
    /// row 106's order on 1802 and left the move before it standing.
    pub fn group_action_attack(
        &mut self,
        g: &Group,
        target: Obj,
        mandatory: bool,
        queue: QueuePos,
        ignore: i32,
    ) {
        // A city at zero health is still on the map. This order can
        // enter the capture arm and send the group to its centre.
        let live = match target {
            Obj::Unit(i) => self.units.get(i).is_some_and(|u| u.alive()),
            Obj::Building(_) => self.struck(target),
        };
        if !live {
            return;
        }
        self.group_action_attack_slot(g, target, mandatory, queue, ignore);
    }

    /// **`Group::finish_insert@0070e620`'s case 10**: the copied attack
    /// re-issued by its `(ox, whom)` alone, **a dead unit's slot
    /// included** (item 5200, `docs/RECGAME.md` §80).
    /// `Group::action_attack@00712490` asks `whom >= 0` and reads the
    /// slot's object without asking whether it lives. Row 65's army 4 of
    /// who 6 charges on 6582 with its leader `6/14` holding `ATTACK 1/46`
    /// (uid 323, dead): theirs re-issues it, group 387's `order_num` 51 →
    /// 52 and its 83 members' head `ATTACK`. Only a slot past the units
    /// held, and a building [`Sim::struck`] refuses, are refused here.
    pub(crate) fn group_action_attack_slot(
        &mut self,
        g: &Group,
        target: Obj,
        mandatory: bool,
        queue: QueuePos,
        ignore: i32,
    ) {
        let held = match target {
            Obj::Unit(i) => i < self.units.len(),
            Obj::Building(_) => self.struck(target),
        };
        if !held {
            return;
        }
        let (whom, wwho) = crate::groups::attack_view::obj_key(self, target);
        let q = match queue {
            QueuePos::First => crate::groups::attack_view::QUEUE_FIRST,
            QueuePos::Last => crate::groups::attack_view::QUEUE_LAST,
            QueuePos::New => crate::groups::attack_view::QUEUE_NEW,
        };
        let mut v = crate::groups::attack_view::SimAttack {
            sim: self,
            g,
            builds: &[],
            target,
            insert: None,
        };
        crate::groups::attack_view::action_attack_steps(
            &mut v,
            whom,
            wwho,
            i32::from(mandatory),
            q,
            ignore,
        );
    }

    /// [`Self::group_action_attack`] on the group of buildings just pushed
    /// ([`Self::push_command_buildings`]; item 5653, `docs/GROUPS.md`
    /// §10.1): every one takes the mark `Build::do_attack@006228f0` reads.
    /// `mandatory`, `queued` and `ignore` are behind the arm, so no caller
    /// states them. The target is asked its open slot alone
    /// (`CommandPackage::process_attack@00949c30:53`, `+8 & 1`).
    pub fn group_action_attack_buildings(
        &mut self,
        who: crate::Player,
        buildings: &[usize],
        target: Obj,
    ) {
        if !self.slot_live(target) {
            return;
        }
        let (whom, wwho) = crate::groups::attack_view::obj_key(self, target);
        let mut v = crate::groups::attack_view::SimAttack {
            sim: self,
            g: &Group::stack(who),
            builds: buildings,
            target,
            insert: None,
        };
        let q = crate::groups::attack_view::QUEUE_NEW;
        crate::groups::attack_view::action_attack_steps(&mut v, whom, wwho, 1, q, 0);
    }
}
