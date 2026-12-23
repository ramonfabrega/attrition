//! The pool and its seats: `Groups::push_group`, the open slot, `Group::kill`, `normalize`, `sort` and `get_num`, and the building groups (STRUCTURE §5, move 7).

use super::*;

impl Sim {
    // ------------------------------------------------------------------
    // Building a group (§3, §4)
    // ------------------------------------------------------------------

    /// **`CommandPackage::process_group@0094a0c0`'s write of
    /// `UnitData::play`** (`docs/ORDERS.md` §8.1, item 4113): for each
    /// object a player's `group` command lists that is alive, the object is
    /// recorded with its `uid` as the selection a later `num = 0` command
    /// repeats; and when it is a unit, `play` is written on it and down its
    /// `o_down` chain — every figure behind a captain. A unit number at or
    /// past the band's mark is the original's error report, and is skipped.
    /// Returns the recorded `(o, uid)` list (`last_objects_received`,
    /// `last_uids_received`).
    pub(crate) fn process_group_play(
        &mut self,
        who: Player,
        play: i8,
        objects: &[i16],
    ) -> Vec<(i16, u16)> {
        let mut received = Vec::new();
        for &o in objects {
            if o >= crate::units::unit::BUILD_BASE {
                if let Some(b) = self
                    .buildings
                    .iter()
                    .position(|b| b.owner == who && b.index == o && b.alive)
                {
                    received.push((o, self.buildings[b].uid));
                }
                continue;
            }
            // `:195`, the slot's bit (item 5431, the ledger's A-12).
            if let Some(u) = self.unit_by_o_open(who, o) {
                received.push((o, self.units[u].uid));
                self.write_play_down(u, play);
            }
        }
        received
    }

    /// `process_group`'s `num = 0` arm: the last list it recorded for this
    /// player, each object still alive **with the uid it had** re-added,
    /// and a unit's `play` written down its chain again. Returns the
    /// objects re-added, in the list's order: the group the command after
    /// it acts on.
    ///
    /// The uid test is the listing's (`94a2f8`–`94a306`): the remembered
    /// uid is read `movswl`, the live one `movzwl`, and the two are
    /// compared as 32 bits, so an object whose uid is `0x8000` or more is
    /// never re-added ([`short_form_uid_matches`]).
    pub(crate) fn process_group_play_repeat(
        &mut self,
        who: Player,
        play: i8,
        received: &[(i16, u16)],
    ) -> Vec<i16> {
        let mut kept = Vec::new();
        for &(o, uid) in received {
            if o >= crate::units::unit::BUILD_BASE {
                if let Some(b) = self.building_by_o(who, o)
                    && short_form_uid_matches(uid, self.buildings[b].uid)
                {
                    kept.push(o);
                }
                continue;
            }
            // `:144`-`:146`, the slot's bit and the uid (item 5431, A-12).
            if let Some(u) = self.unit_by_o_open(who, o)
                && short_form_uid_matches(uid, self.units[u].uid)
            {
                kept.push(o);
                self.write_play_down(u, play);
            }
        }
        kept
    }

    /// `+0xb6 = play` on `u` and on each unit down its `o_down` chain.
    fn write_play_down(&mut self, u: usize, play: i8) {
        let mut at = Some(u);
        let mut steps = 0;
        while let Some(x) = at {
            self.units[x].play = play;
            at = self.units[x].o_down;
            steps += 1;
            if steps > self.units.len() {
                break;
            }
        }
    }

    /// The army's one group (`docs/ARMY.md` §3.2).
    pub fn army_group(&self, who: Player, slot: usize) -> Group {
        Group {
            who,
            army: Some(slot),
            pushed: None,
            scratch: None,
            list: self.ai.armies[who as usize].list[slot].units.clone(),
        }
    }

    /// One installed [`Pushed`] slot as a [`Group`].
    pub(crate) fn pushed_group_at(&self, slot: usize) -> Option<Group> {
        let x = self.orders.pushed.get(slot)?;
        Some(Group {
            who: x.who,
            army: None,
            pushed: Some(slot),
            scratch: None,
            list: x.list.clone(),
        })
    }

    /// The record half of a seated group — the army's, or the pool
    /// slot's. `None` is a group with no seat at all: a stack group that
    /// was never pushed, or a player's selection, which is the original's
    /// `UnitData::group == -1`.
    pub(crate) fn gstate(&self, g: &Group) -> Option<&GroupState> {
        match (g.army, g.pushed) {
            (Some(s), _) => Some(&self.ai.armies[g.who as usize].list[s].group),
            (None, Some(i)) => self.orders.pushed.get(i).map(|x| &x.state),
            (None, None) => None,
        }
    }

    /// [`Self::gstate`], to write.
    pub(crate) fn gstate_mut(&mut self, g: &Group) -> Option<&mut GroupState> {
        match (g.army, g.pushed) {
            (Some(s), _) => Some(&mut self.ai.armies[g.who as usize].list[s].group),
            (None, Some(i)) => self.orders.pushed.get_mut(i).map(|x| &mut x.state),
            (None, None) => None,
        }
    }

    /// `Group::add(o, who, 0, 0)` (§4.1) — the entry point every caller in
    /// the simulation uses. A non-captain is refused and **its captain is
    /// added instead**, so asking for a figure gets you its squad.
    pub fn group_add(&self, g: &mut Group, u: usize) {
        self.group_add_keeping(g, u, false);
    }

    /// `Group::add(o, who, keep_captain, const)` (§4.1) whole.
    ///
    /// `keep_captain` is the original's `param_3`, and it flips the walk:
    /// with 0 a **non-captain** is replaced by its captain, and with 1 a
    /// **captain** is first killed out of the group so that re-adding it
    /// moves it to the end. The one caller that passes 1 is this function
    /// itself, on the subordinate chain — which is why a group built from
    /// captains still holds every figure, in `captain, o_down, o_down's
    /// o_down` order. A player's selection is exactly that, and it is why
    /// run31's twelve squads are **36** members and not 12
    /// (`docs/GROUPS.md` §12.2).
    ///
    /// **No liveness before the append** (item 5401, `docs/RECGAME.md`
    /// §195.2): `00714350:25`-`:79` asks the object's vslot `+0x18` alone,
    /// which a unit answers 1, so a closed member is appended too and
    /// `normalize` is what drops it. The slot's bit (vslot `+8`) is asked
    /// after the append (`:80`), and gates the walk to the next figure.
    pub fn group_add_keeping(&self, g: &mut Group, u: usize, keep_captain: bool) {
        // `:15`-`:17`: vslot `+4` first, which on a stack group (`id` −1,
        // so the normalize arm is skipped) is `Group::get_num@00714700`'s
        // prune: every listed member whose slot's bit is clear leaves,
        // last to first. A seated group's normalize prunes at least these.
        // `:21`-`:23`: a count of 0 hands the group to the adder's player
        // (item 5431, the ledger's A-12).
        g.list
            .retain(|&m| m < self.units.len() && self.units[m].open());
        if g.list.is_empty() {
            g.who = self.units[u].owner;
        }
        if self.units[u].owner != g.who && !g.list.is_empty() {
            return;
        }
        if !keep_captain && !self.units[u].captain {
            // The tail call: `add(unit +0x8e, who, 0, const)`.
            if let Some(cap) = self.units[u].o_up {
                self.group_add_keeping(g, cap, false);
            }
            return;
        }
        if keep_captain && self.units[u].captain {
            // `kill(o, who, 0, 0)` first, so the re-add appends.
            g.list.retain(|&m| m != u);
        }
        if g.list.contains(&u) || g.list.len() >= 128 {
            return;
        }
        g.who = self.units[u].owner;
        g.list.push(u);
        // `:80`-`:95`: the member's slot's bit, then `+0x90 >= 0` and its
        // `+8 & 1`: the next figure joins behind its captain, and with
        // `keep_captain = 1` so that it is not swapped back for one.
        if self.units[u].open()
            && let Some(sub) = self.units[u].o_down
            && self.units[sub].open()
        {
            self.group_add_keeping(g, sub, true);
        }
    }

    /// `Groups::push_group(who, g, force)` (§3.2), two rules of which are
    /// live without a pool: with `force == 0` a group of fewer than two is
    /// **not** installed and every member is left group-less; and an
    /// installed group **takes its members out of the group they were
    /// in** (§3.3). Returns whether the group took a slot.
    pub fn push_group(&mut self, g: &mut Group, force: bool) -> bool {
        // The original's own steps, [`push_group_steps`] (swept under the
        // emulator, `sweep::groups_push_group`): the gate's arm writes
        // `+0x80 = −1` on every active member and touches no list — the unit
        // stays wherever it was listed, naming nothing (§23); past it the
        // slot is chosen and every active member pointed at it.
        let n = g.num();
        let mut cx = (self, g);
        let s = push_group_steps(
            &mut cx,
            n,
            force,
            // vslot `+8`, the slot's bit (`70f9e0:22`-`:26`, `:49`-`:51`;
            // item 5431, the ledger's A-12).
            |(s, g), k| s.units[g.list[k]].open(),
            |(s, g)| i32::from(s.push_group_slot(g)),
            |(s, g), k| s.units[g.list[k]].group_ptr.map_or(-1, i16::from),
            // The port asks each member's named group before the copy, in
            // `unseat_group` ([`Sim::kill_from_named`], its whole squad),
            // where the original asks it here, after; so this walk's kill
            // is already done (and on the equal arm, none is owed).
            |_, _, _| {},
            |(s, g), k, slot| {
                s.units[g.list[k]].group_ptr = u8::try_from(slot).ok();
            },
            |(_, g)| g.num(),
        );
        s >= 0
    }

    /// `push_group`'s slot (`70fa86`..`70fac6`): `equals_group` against the
    /// last pushed slot, else `get_open_slot` and `copy_group` into it —
    /// with the port's own bookkeeping of the record it lands in.
    pub(super) fn push_group_slot(&mut self, g: &mut Group) -> u8 {
        let last = self.orders.last_group[g.who as usize];
        // `Group::equals_group@00708000` opens by normalizing each side
        // whose `id` is not −1 — so the last pushed slot is pruned and its
        // speed reset to its leader's (`normalize`'s tail) on every push,
        // equal or not. French East Indies' go-to push on 10766 reads
        // slot 71's speed 28 on run630's 10767, 0 here before item 1457
        // (`docs/GROUPS.md` §36.2).
        //
        // Then it calls vslot `+0x4`, `Group::get_num@00714700`, on each
        // side (§36.2): on the last slot, an emptied record's `num < 1` arm
        // zeroes `ox`/`oy` (`+0x18`, `+0x1c`). On the minted game player 1
        // pushes into slot 65 while `last_group` is slot 67, emptied of
        // `1/39..1/41` since its move on 8171: run1597's record reads slot
        // 67's `ox`/`oy` 30552/21144 on 8205 and 0/0 on 8206 (item 4255).
        self.push_equals_last(g.who, last);
        // `equals_group@00708000:19`-`:20` runs `get_num` on the pushed
        // group too, past its `who` test (`:10`): a stack group loses its
        // closed members before the lists are compared and before
        // `copy_group` copies it (item 5431, the ledger's A-12). The
        // record's `who` reads 0 on an emptied record `clear` wrote
        // ([`GroupState::who_zero`]) and on a slot no seat holds, which
        // nothing has named since `Groups::clear` (item 5478, A-13).
        if self.last_record_who(g.who, last) == g.who {
            g.list
                .retain(|&m| m < self.units.len() && self.units[m].open());
        }
        let pool = self.pool_slot_for(g.who, &g.list);
        // `70fa3b`: `equals_group` against the player's **last pushed**
        // slot — the same owner and the same members in the same order —
        // and an equal group is **not copied**: `copy_group` runs only on
        // the fresh slot `get_open_slot` hands back. So a selection pushed
        // again keeps its record, `(ox, oy)`, `o_angle`, `facing` and the
        // slot bytes, which the next layout reads (`docs/GOLDEN.md` §22:
        // run210's `process_group, repeat` on 701 and 741). The second
        // walk then finds every member already pointing at the slot and
        // kills none.
        if pool == last
            && let Some(i) = self
                .orders
                .pushed
                .iter()
                .position(|x| x.who == g.who && x.state.pool == Some(pool) && x.list == g.list)
        {
            g.army = None;
            g.pushed = Some(i);
            return pool;
        }
        // **The equal arm reuses an army's record too** (item 5243,
        // `docs/RECGAME.md` §122): `equals_group` asks the record
        // `last_group` names (who, `get_num`, `buildings`, the list) and
        // never who holds it, so a push equal to an army's group is that
        // one record, uncopied and unstamped. Row 28's who=5 Scout `5/54`
        // (unit 3745), pushed alone onto army 10's emptied slot 13 on
        // 11805 (the army arm below), is pushed again by
        // `Unit::target_opportunity`'s move-to arm on 11889: run2456's
        // record 333 keeps `stamp` 11805 on 11890, where a second copy in
        // a `Pushed` entry read 11889. The twenty-fourth pass's group 15
        // row 9 built this arm for any holder and parted golden chapter 41
        // at 732 (before items 4746 and 4906 made an army's slot one
        // record); here the army's own list must be the push's, as the
        // `Pushed` arm above asks of its entry.
        //
        // **Of two armies on the slot, the record is the one
        // [`Self::pool_army`] answers** (item 5323, `docs/RECGAME.md` §174):
        // an unlinked army still lists the unit a linked army's push took
        // the record from, and the push's `order_num`, `(ox, oy)` and
        // `facing` land on that one record.
        let armies = &self.ai.armies[g.who as usize].list;
        let holds = |i: usize| {
            let a = &armies[i];
            a.valid && a.group.pool == Some(pool) && a.units == g.list
        };
        if pool == last
            && let Some(i) = self
                .pool_army(g.who, pool)
                .filter(|&i| holds(i))
                .or_else(|| (0..armies.len()).find(|&i| holds(i)))
        {
            g.army = Some(i);
            g.pushed = None;
            return pool;
        }
        self.unseat_group(g, pool);
        // `Groups::copy_group@006fa690` writes the stack group **into the
        // slot's own record** (§28): `who`, `num`, `ox`/`oy`, `o_dist`,
        // `o_angle`, `buildings`, `speed`, the list and its four offset
        // arrays and the angle bytes, and `stamp = game->frame` (run215's
        // slot 1 prints `stamp 621`, `docs/GOLDEN.md` §23). Everything
        // else — `form`, `order_num`, `facing`, `form_num`, `new_speed`,
        // `march` — is the previous occupant's. So the pool index is the
        // record's identity: an entry of [`Sim::pushed`] is the one slot
        // it names, and a push onto that index reuses it rather than any
        // entry whose members happen to be gone. East Indies' tick 20000
        // pushes `1/64`..`1/66` onto the slot army 1's closed group last
        // held, and the layout reads that group's `facing` (§28).
        let (slot, prev) = self.pool_record(g.who, pool);
        let state = GroupState::copied(prev, pool, self.frame, g.list.len());
        // `copy_group` wrote the **army's own record** when the slot is one a valid
        // army owns and has emptied but not recounted (`num_units` still set,
        // list empty — `get_open_slot` hands such a slot out): the army's
        // list now names the push, so the army's tick commands it. Golden
        // chapter ninety-four's Scout `1/0` joins army 0 this way on 846
        // and gets its `ATTACK_TO` to the muster on 1021 (`docs/GOLDEN.md`
        // §120). Only the empty case: the equal arm above is parked row 9's.
        //
        // **It is one record, the army's** (item 4746, `docs/RECGAME.md`
        // §14.4): the original has one `Group` on the slot, and its `army`
        // (`+0x8`) still names the army, so whatever the pusher writes next
        // — `action_move_near`'s `order_num`, `form_num`, `(ox, oy)` and
        // `o_angle` — lands on the record the army ticks and the dump
        // prints. Row 88's who=2 army 3 (slot 11, record 139) loses
        // Pikemen `2/80` and King's Longbowmen `2/106` on 4362, and the
        // Despot `2/150`'s push and move land there: run1846 prints
        // `order_num` 7, `form_num` 1, `(ox, oy)` (38952, 25752) on 4363,
        // where a second copy in a `Pushed` entry left the army's at 6, 2
        // and (0, 0). So no entry names the slot, and the group's handle is
        // the army's seat.
        //
        // **An army's group `Group::kill` emptied is the same record**
        // (item 4906, `docs/RECGAME.md` §9.5): `clear(-1)` writes its `army`
        // −1, so `Army::normalize@006f9b50`'s `remove_group` (which asks the
        // record to name the army) leaves it on the army's list with the
        // recount at 0, and `get_open_slot` hands the slot out. The repair
        // file's who=1 army 1 loses its Bowmen to `WOUND_FRAME`'s push on
        // 6920; on 6993 `1/30`–`1/32` are pushed onto its slot 1, and the
        // army's join on 6994 finds them listed and writes nothing:
        // run1914's record 65 keeps `stamp` 6993, where a second copy here
        // took the join's `Group::add` and read 6994.
        let w = g.who as usize;
        if let Some(i) = self.ai.armies[w].list.iter().position(|a| {
            a.valid
                && (a.num_units != 0 || a.group.unlinked)
                && a.group.pool == Some(pool)
                && a.units.is_empty()
        }) {
            if let Some(e) = slot {
                let x = &mut self.orders.pushed[e];
                x.state.pool = None;
                x.list.clear();
                x.builds.clear();
            }
            let a = &mut self.ai.armies[w].list[i];
            a.units = g.list.clone();
            // A copy writes the record but leaves its army link alone.
            a.group = GroupState {
                unlinked: a.group.unlinked,
                ..state
            };
            g.army = Some(i);
            g.pushed = None;
            return pool;
        }
        let entry = crate::groups::group::Pushed {
            who: g.who,
            list: g.list.clone(),
            state,
            builds: Vec::new(),
        };
        let slot = match slot {
            Some(i) => {
                self.orders.pushed[i] = entry;
                i
            }
            None => {
                self.orders.pushed.push(entry);
                self.orders.pushed.len() - 1
            }
        };
        g.army = None;
        g.pushed = Some(slot);
        pool
    }

    /// **A pool slot an army's group takes is one record, the army's**
    /// (item 4906, `docs/RECGAME.md` §9.5): `Army::add_group` writes the
    /// army's number into the record `push_group` handed back, so a
    /// [`crate::groups::group::Pushed`] entry on `s` is no seat from here,
    /// as `push_group_slot`'s army arm retires its own (item 4746). The
    /// repair file's who=1 Bowmen `1/24`–`1/26`, pushed onto slot 1 and
    /// joined to army 1 there on 6079, left a second copy the groups line
    /// printed once `WOUND_FRAME`'s push killed the army's three on 6920:
    /// record 65 `num` 3, `stamp` 6079, where run1914 reads 0 and 6920.
    pub(crate) fn retire_pushed_on(&mut self, who: Player, s: u8) {
        if let Some(e) = self
            .orders
            .pushed
            .iter()
            .position(|x| x.who == who && x.state.pool == Some(s))
        {
            let x = &mut self.orders.pushed[e];
            x.state.pool = None;
            x.list.clear();
            x.builds.clear();
        }
    }

    /// `push_group`'s second walk (`0070f9e0`), which the first reading
    /// left out: before a member's `+0x80` is pointed at the new slot,
    /// **the group it was in is asked to kill it** — `(*old->vtbl+0x10)
    /// (unit.o, unit.who, 0, 0)`, `Group::kill@00714110` through the
    /// vtable (`vtables.txt`) — whenever that group is not the slot being
    /// written. `Group::kill(o, who, 0, 0)` walks the squad chain exactly
    /// as `Group::add` does (§4.1): a non-captain is replaced by its
    /// captain, and a captain's `o_down` chain goes with it. So the unit
    /// that leaves is always a **whole squad**.
    ///
    /// An army's one group is its [`Army::units`] list (`docs/ARMY.md`
    /// §3.2), so a unit the simulation pushes into a stack group **leaves
    /// the army** — it stops being `Army::member`, it stops being counted
    /// by `Army::normalize`, and every later `Group::action_*` the army
    /// issues goes out without it. That is how Great Lakes' AI army is
    /// nine units and not fifteen from frame 8186 on: §12's probe pushes
    /// its pair, `Group::add` brings both squads, and the six leave
    /// (`docs/ARMY.md` §3.4). The group each member's `+0x80` names is
    /// asked first, and may be cleared ([`Sim::kill_from_named`]).
    pub(super) fn unseat_group(&mut self, g: &Group, pool: u8) {
        // **Only the group `+0x80` names is asked** (`Groups::push_group@
        // 0070f9e0`'s second walk: `+0x80 >= 0` and not the slot written,
        // then that group's vslot `+0x10`). A member still listed by a slot
        // its `+0x80` no longer names stays listed there until that slot's
        // own `normalize` prunes it. Row 105's who=1 unit `1/94` (type
        // 200), pushed onto slot 22 by `think_scout` on run1752's state
        // 4355: its `+0x80` named slot 9, so slot 20 (record 84) keeps it,
        // `num` 50 (item 4512). From item 465 to 4512 this crate also swept
        // every seat for the leaving squads, which the function never does.
        let touched = self.kill_from_named(g.who, &g.list, pool);
        for slot in touched {
            self.army_recount_after_kill(g.who, slot);
        }
    }

    /// `Army::normalize` (§3.3, `docs/ARMY.md`): drop the dead, recount, and the
    /// standard line, [`Sim::army_normalize_as`] with the prune.
    pub fn army_normalize(&mut self, who: Player, slot: usize) {
        self.army_normalize_as(who, slot, true);
    }

    /// **The recount of an army whose group `Group::kill` shortened**, and
    /// the record's `role` (`+0x34`) left as it was. `Group::kill@00714110`
    /// shifts the list, stamps and runs the speed tail, and calls no
    /// `find_role` (`docs/GROUPS.md` §3.4). The army's recount here is
    /// this crate's (item 350), so the record keeps the word the leaving
    /// squad's bits are still in until its next normalize. Row 103's who=2
    /// army 1 (slot 3, record 131) loses an Infantry to `disembark_squad`'s
    /// push on 2556 and reads 0x150d00 on 2557 on run1783 where ours
    /// re-roled it to 0x50500 (item 4551). **And through `Army::add_unit`'s
    /// push** (item 4948, `docs/RECGAME.md` §18.2): row 46's Phalanx `1/212`
    /// (TI 133, land) leaves who=1's army 2 (slot 0, record 64) for the
    /// empty army 3 on 11412, and run1938's record reads `role` 0x150d0f on
    /// 11413 where ours re-roled it to 0x150d0d.
    ///
    /// **Nor does the kill prune the list** (item 5026, `docs/RECGAME.md`
    /// §20.4): `Group::kill@00714110` takes the leaving squad out and
    /// nothing else, so a dead member, or one whose `+0x80` names another
    /// slot, stays listed until the record's own normalize. The recount
    /// counts over the live members it names and leaves the list whole.
    /// Row 41's who=2 Phalanx squad `2/32`, `2/93`, `2/98` (TI 133) steps
    /// away from a sea attacker on 10292 and leaves army 0's group (slot
    /// 1, record 129); run2004's record lists the dead `2/260` still on
    /// 10293 (`num` 91), where ours pruned it (90).
    ///
    /// **Nor does it recount the army** (item 5235, `docs/RECGAME.md`
    /// §114): neither `Group::kill` nor `Groups::push_group@0070f9e0` calls
    /// into `Army`, so `ArmyData`'s `role` (`+0xc`) and its four counts
    /// (`num_units` `+0x10`, `num_captains`, `num_standard`, `num_decoys`)
    /// stay as the army's last `Army::normalize@006f9b50` wrote them.
    /// `Armies::init_army@006f36a0` reads `num_units` for the fewest. Row
    /// 53's who=6 Phalanxes `6/158`, `6/197`, `6/224` (TI 133) are pushed
    /// out of army 11's record 419 onto record 392 on 9812; on 9813 unit
    /// `6/43` takes over army 9 in theirs, army 11 still counting four,
    /// where ours' recount had left it one and the tie went to 11.
    pub(crate) fn army_recount_after_kill(&mut self, who: Player, slot: usize) {
        let w = who as usize;
        let a = &self.ai.armies[w].list[slot];
        let kept = (
            a.group.role,
            a.role,
            a.num_units,
            a.num_captains,
            a.num_standard,
            a.num_decoys,
        );
        self.army_normalize_as(who, slot, false);
        let a = &mut self.ai.armies[w].list[slot];
        (
            a.group.role,
            a.role,
            a.num_units,
            a.num_captains,
            a.num_standard,
            a.num_decoys,
        ) = kept;
    }

    /// `push_group`'s second walk (`0070f9e0`), the kill half, **on the
    /// group each member's `+0x80` names** when that is not `pool`, the
    /// slot being written (`docs/GROUPS.md` §30). `Group::kill@00714110`
    /// takes the member's squad out of that record's list and writes its
    /// `stamp = frame` — or, when the list empties, runs `Group::clear(-1)`
    /// on it, so the slot's next occupant inherits `order_num 0`, `facing
    /// 0` and `form −1` rather than the last one's counts. run45's who=1
    /// slot 65 reads exactly that on block 239, when `think_scout` repushes
    /// `1/0` onto 64, and run233's slot 64 on 17157, when `1/60` leaves
    /// army 0's orphan for army 1's fresh group on 71. Returns the army
    /// slots of `who` it took members from, for their `normalize`.
    pub(crate) fn kill_from_named(&mut self, who: Player, list: &[usize], pool: u8) -> Vec<usize> {
        // **Per member, through the seat's own `Group::kill`** (item 1171,
        // `docs/GROUPS.md` §30). `kill@00714110` shifts all six parallel
        // arrays down over the leaving index — `list +0x8cc`, `angles
        // +0x84c`, and `off_x`/`off_y`/`curr_x`/`curr_y` from `+0x4c` in
        // steps of `0x200` — so a member that stays keeps its own offset
        // at its new index. A retain on the list alone left the offsets
        // where they were: Great Sahara's army group 64 lost `1/28`–`1/30`
        // and `1/65`–`1/67` to group 68 on frame 14586, and `1/52`, now
        // listed fifth, walked to the fifth *old* slot, `1/47`'s.
        let frame = self.frame;
        let mut touched = Vec::new();
        for &m in list {
            let Some(s) = self.units[m].group_ptr else {
                continue;
            };
            if !self.units[m].alive() || s == pool {
                continue;
            }
            // **The index's record is the seat that lists the member**
            // (item 5268, `docs/RECGAME.md` §147): `push_group@0070f9e0`'s
            // second walk kills the member off `groups[+0x80]`, the one
            // record of the index. This crate keeps a seat per army and per
            // push, and an unlinked army on the index with an empty list
            // answers [`Self::pool_seat`] first; the kill then finds nobody
            // and the record that lists the member keeps it. Row 106's who=5
            // `5/129` (TI 58), alone on record 323 (pushed, its army 5 gone
            // on the same tick), is pushed onto record 322 on 10218: theirs
            // empties and clears 323 (`stamp` 10218, `num` 0), ours kept it
            // `num` 1 behind armies 1 and 5's empty seats on index 3.
            let Some(seat) = self.pool_seats(who, s).into_iter().find(|&seat| {
                let mut l = self.seat_list(seat).clone();
                l.sort_unstable();
                self.seat_kill_reaches(&l, m)
            }) else {
                continue;
            };
            let before = self.seat_list(seat).len();
            self.seat_kill(seat, m, false, false);
            let (l, st) = self.seat_parts(seat);
            if l.len() < before {
                // `num == 0` runs `clear(-1)` where a survivor stamps.
                if l.is_empty() {
                    st.clear(frame);
                }
                if let Seat::Army(_, a) = seat
                    && !touched.contains(&a)
                {
                    touched.push(a);
                }
            }
        }
        touched
    }

    // ------------------------------------------------------------------
    // The pool's numbering and its per-frame pass (§19)
    // ------------------------------------------------------------------

    /// A closed army's group, kept in the pool on its own index
    /// (`Army::close@006f8ea0` writes only its `army` to −1; `docs/ARMY.md`
    /// §22). It takes a [`Pushed`] entry whose members are all gone, as
    /// `push_group` does, else a new one; its record and list are the
    /// army's, and [`Sim::groups_process`] prunes it from then on.
    pub(crate) fn seat_orphan(&mut self, who: Player, list: Vec<usize>, state: GroupState) {
        // The entry is the pool index's own record (§28): the orphan
        // replaces whatever stale entry named its index, and never an entry
        // that names another — that entry is another slot's record, which
        // a later `copy_group` into that slot reads.
        let at = self
            .orders
            .pushed
            .iter()
            .position(|x| x.who == who && x.state.pool == state.pool);
        let entry = crate::groups::group::Pushed {
            who,
            list,
            state,
            builds: Vec::new(),
        };
        match at {
            Some(i) => self.orders.pushed[i] = entry,
            None => self.orders.pushed.push(entry),
        }
    }

    /// The group a closed or taken-over army leaves on its pool index
    /// (`docs/ARMY.md` §22): `Army::close@006f8ea0` and `Army::init@006f9000`
    /// free no group, so the record stays as it stands — **an empty one
    /// too**, its `stamp` and counts unwritten — and moves to the index's
    /// own [`crate::groups::group::Pushed`] seat. A list with no live member
    /// defers to a push stamped at or after the record: that push's
    /// `copy_group` wrote the slot's one record while the army still named
    /// it, as `remove_group`'s arm reads (item 5022). Row 57's who=1 army 0,
    /// emptied by `Group::kill` on 12832, closes on 13053, and run2062's
    /// record 66 keeps `stamp` 12832 where ours printed `Groups::clear`'s 0.
    ///
    /// **And to another army's seat stamped at or after it** (item 5331,
    /// `docs/RECGAME.md` §178): that army's push or clear wrote the one
    /// record. Row 57's who=5 army 4, unlinked on index 4 since 12004,
    /// closes on 15844 after army 0's push cleared the record on 15840.
    pub(crate) fn seat_closed_group(
        &mut self,
        who: Player,
        list: Vec<usize>,
        state: crate::groups::group::GroupState,
    ) {
        if state.pool.is_none() {
            return;
        }
        let live = list.iter().any(|&u| self.units[u].alive());
        let newer = |pool, stamp| pool == state.pool && stamp >= state.stamp;
        let pushed = !live
            && (self
                .orders
                .pushed
                .iter()
                .any(|x| x.who == who && newer(x.state.pool, x.state.stamp))
                || self.ai.armies[who as usize]
                    .list
                    .iter()
                    .any(|a| a.valid && newer(a.group.pool, a.group.stamp)));
        if !pushed {
            self.seat_orphan(who, list, state);
        }
    }

    /// The record pool slot `s` of `who` holds now — the army whose group
    /// sits on it, else the [`Pushed`] entry that names it — as what
    /// `copy_group` leaves behind (§28), with the entry to overwrite.
    pub(crate) fn pool_record(&self, who: Player, s: u8) -> (Option<usize>, GroupState) {
        let entry = self
            .orders
            .pushed
            .iter()
            .position(|x| x.who == who && x.state.pool == Some(s));
        let army = self
            .pool_army(who, s)
            .map(|a| self.ai.armies[who as usize].list[a].group.clone());
        let prev = army
            .or_else(|| entry.map(|i| self.orders.pushed[i].state.clone()))
            .unwrap_or_default();
        (entry, prev)
    }

    /// **The army whose record pool slot `s` of `who` is** (item 5131,
    /// `docs/RECGAME.md` §37.2). The original has one record per index, and
    /// its `army` (`+0x8`) names the army `Army::add_group@006f8c00` wrote
    /// last; an army whose record `Group::kill`'s `clear(-1)` unlinked still
    /// lists the index (`Army::remove_group@006f8b50` asks the record to
    /// name it), so when `Army::add_unit@006f9f40`'s push hands that index
    /// to another army, this crate holds two armies on it. The linked one is
    /// the record; the unlinked one only lists it. Row 92's who=5: army 0's
    /// group 334 emptied of `5/64`, `5/65`, `5/67` by 10437, army 4's push
    /// of the Howitzer `5/1` took it on 10437 with the AA Battery `5/71`,
    /// and the Special Forces `5/90`'s move push finds 334 held and takes
    /// 337 (run2270).
    ///
    /// **An unlinked army defers to a newer record on its index** (item
    /// 5143, `docs/RECGAME.md` §39): when the army whose push took the
    /// index closes, `Army::close@006f8ea0` writes the record's `army` −1
    /// and leaves its list and every member's `+0x80`, so the index's one
    /// record is that army's, seated here as a [`Pushed`] orphan
    /// ([`Self::seat_closed_group`]). The unlinked army still lists the
    /// index, but its own state is older than the orphan. Row 92's who=5
    /// army 4 closes on 10468 with 43 members on 334; theirs' 334 keeps
    /// them, and the next push takes 335 (run2270).
    pub(crate) fn pool_army(&self, who: Player, s: u8) -> Option<usize> {
        let list = &self.ai.armies.get(who as usize)?.list;
        let on = |i: &usize| list[*i].valid && list[*i].group.pool == Some(s);
        let on_s: Vec<usize> = (0..list.len()).filter(on).collect();
        let first = *on_s.first()?;
        if let Some(&linked) = on_s.iter().find(|&&i| !list[i].group.unlinked) {
            return Some(linked);
        }
        // An unlinked army that took another's record holds the index
        // (item 5157, [`Self::army_take_index_record`]).
        let first = on_s
            .iter()
            .copied()
            .find(|&i| list[i].group.names.is_some())
            .unwrap_or(first);
        let newer = self.orders.pushed.iter().any(|p| {
            p.who == who && p.state.pool == Some(s) && p.state.stamp >= list[first].group.stamp
        });
        (!newer).then_some(first)
    }

    /// **An unlinked army's normalize takes the record on its index**
    /// (item 5147, `docs/RECGAME.md` §39.1). `Army::normalize@006f9b50`
    /// walks the army's group slots into the groups table and counts the
    /// record it finds there; it never asks the record's `army`. When the
    /// army whose push took the index has closed, that record is the
    /// closed army's ([`Self::seat_closed_group`]), and this army, which
    /// still lists the index, counts its members as its own: every later
    /// `Army::set_stance@006f8750` and order reaches them. Here the record
    /// moves from its [`crate::groups::group::Pushed`] seat to the army's,
    /// still unlinked, so the groups line images it as before (`army` −1).
    /// Only when [`Self::pool_army`] defers to that record, and never a
    /// building group, which `normalize` removes from the army instead.
    /// Row 92's who=5 army 0 (index 14, record 334) ticks on 10477 and
    /// stamps stance 0 on army 4's 39 members (run2270).
    pub(crate) fn army_take_index_record(&mut self, who: Player, slot: usize) {
        let w = who as usize;
        let a = &self.ai.armies[w].list[slot];
        let Some(s) = a.group.pool else { return };
        if !a.valid || !a.group.unlinked {
            return;
        }
        if self.pool_army(who, s).is_some() {
            return;
        }
        let Some(i) = self
            .orders
            .pushed
            .iter()
            .position(|p| p.who == who && p.state.pool == Some(s))
        else {
            return;
        };
        let p = &self.orders.pushed[i];
        if p.state.buildings || !p.builds.is_empty() || p.state.stamp <= a.group.stamp {
            return;
        }
        let p = self.orders.pushed.remove(i);
        let a = &mut self.ai.armies[w].list[slot];
        a.units = p.list;
        a.group = crate::groups::group::GroupState {
            unlinked: true,
            ..p.state
        };
    }

    /// **An unlinked army takes the record another army holds on its
    /// index** (item 5157, `docs/RECGAME.md` §45). `Army::normalize@006f9b50`
    /// counts the record at each listed index whatever its `army` (`+0x8`)
    /// names, so two armies listing one index both count its members, and
    /// whichever ticks orders them. This crate holds one copy: the army
    /// that normalizes takes the members and the record, which still names
    /// the army it came from ([`GroupState::names`]) until this army's claim
    /// writes its own number; the other army keeps listing the index,
    /// unlinked and empty. Only a populated unit record, and only while
    /// this army's own list holds no live member on the index. Row 120's
    /// who=5 army 2 (status 18, its own list empty, unlinked since army 5's
    /// push took index 0 on 11325) ticks on 11496, counts army 5's
    /// `[79, 105, 106]` and marches them: run2331's record 320 reads
    /// `army` 2, `order_num` 26 and `(ox, oy)` (15571, 36394) on 11497.
    ///
    /// [`GroupState::names`]: crate::groups::group::GroupState::names
    ///
    /// **At the claim alone, the `+0x8` write** ([`Self::army_claim_record`]):
    /// before it the army counts and stances the record in place (item
    /// 5158's [`Self::record_group`]). Taken at every normalize, it moved
    /// row 40's wagon record off army 7/6 on 4478 and parted row 40 on 4577;
    /// taken at the tick's head, it moved row 132's who=6 army 7's three on
    /// 5338, where run2332's packet shows the original reading army 10's
    /// record in place and writing no group.
    pub(crate) fn army_take_held_at_claim(&mut self, who: Player, slot: usize) {
        let a = &self.ai.armies[who as usize].list[slot];
        let Some(s) = a.group.pool else { return };
        if !a.valid || !a.group.unlinked {
            return;
        }
        if let Some(held) = self.pool_army(who, s).filter(|&h| h != slot) {
            self.army_take_held_record(who, slot, held, s);
        }
    }

    fn army_take_held_record(&mut self, who: Player, slot: usize, held: usize, s: u8) {
        let w = who as usize;
        let list = &self.ai.armies[w].list;
        let (me, h) = (&list[slot], &list[held]);
        if h.units.is_empty() || h.group.buildings {
            return;
        }
        if me.units.iter().any(|&u| {
            u < self.units.len() && self.units[u].alive() && self.units[u].group_ptr == Some(s)
        }) && self.linked_record_holds_own(who, slot, s) != Some(held)
        {
            return;
        }
        let names = if h.group.unlinked {
            h.group.names
        } else {
            Some(h.army)
        };
        let units = std::mem::take(&mut self.ai.armies[w].list[held].units);
        let group = self.ai.armies[w].list[held].group.clone();
        {
            let h = &mut self.ai.armies[w].list[held];
            h.group.unlinked = true;
            h.group.names = None;
        }
        let a = &mut self.ai.armies[w].list[slot];
        a.units = units;
        a.group = crate::groups::group::GroupState {
            unlinked: true,
            names,
            ..group
        };
    }

    /// **A push's `Army::add_group@006f8c00` unlinks every other army on
    /// its index** (item 5144, `docs/RECGAME.md` §40): it writes army
    /// `slot`'s number into index `s`'s one record, so an army that still
    /// lists `s` — its members died, `Group::normalize` pruned them and
    /// wrote no link, and `remove_group` waits on its own `normalize` —
    /// lists a record that does not name it, as one `Group::kill`
    /// unlinked does. Row 40's who=7 army 6 pushes the Supply Wagon `7/93`
    /// onto army 2's emptied slot 5 on 4459: run2301's record 453 reads
    /// `army` 6, `[93]`, `stamp` 4459, where army 2's empty record stood.
    pub(crate) fn unlink_others_on(&mut self, who: Player, slot: usize, s: u8) {
        for (i, a) in self.ai.armies[who as usize].list.iter_mut().enumerate() {
            if i != slot && a.valid && a.group.pool == Some(s) {
                a.group.unlinked = true;
            }
        }
    }

    /// `Army::add_unit@006f9f40`'s seated arm: `Group::add` on
    /// `groups[+0x54]`, then the army's own counts (`+0x10` by the record's
    /// change, `+0x14` by one). Returns the index the unit is set to.
    ///
    /// **The record is the index's, not the army's** (item 5133,
    /// `docs/RECGAME.md` §37.3): an army whose group `Group::kill`
    /// unlinked still lists its index after another army's push took it,
    /// so its join lands in the linked army's record ([`Self::pool_army`]);
    /// the counts stay this army's. Row 92's who=5 army 0 puts the captain
    /// `5/67` into army 4's record 334 on 10438 (run2270: `[1, 71, 67]`).
    pub(crate) fn army_join_record(&mut self, who: Player, slot: usize, u: usize) -> u8 {
        let w = who as usize;
        let group = &self.ai.armies[w].list[slot].group;
        let s = group.pool.expect("a live group has a slot");
        let into = self
            .pool_army(who, s)
            .filter(|_| group.unlinked)
            .unwrap_or(slot);
        let before = self.ai.armies[w].list[into].units.len() as i32;
        self.seat_add(Seat::Army(who, into), u, false, false);
        let grew = self.ai.armies[w].list[into].units.len() as i32 - before;
        let a = &mut self.ai.armies[w].list[slot];
        a.num_units += grew;
        a.num_captains += 1;
        s
    }

    /// `Unit::add_to_army@005f7740`'s walk target: after `Army::normalize`,
    /// `num_units != 0` and `ArmyData::get_unit(0)`, a live unit.
    ///
    /// **An unlinked army reads the linked army's record on its index**
    /// (item 5141, `docs/RECGAME.md` §37.4): `Army::normalize@006f9b50`
    /// counts the record at each index and `get_unit(0)@006f9df0` walks
    /// that record's `list`, so an army whose group `Group::kill` unlinked
    /// counts the members of the army whose push took its index
    /// ([`Self::pool_army`]). Row 92's who=5 army 0 reads army 4's record
    /// 334 (`[1, 71]`) on 10438: `5/67` walks to `5/1`, and `go_to_unit`
    /// pushes the squad `[64, 65, 67]` as record 339 (run2270).
    pub(crate) fn army_walk_target(&self, who: Player, slot: usize) -> Option<usize> {
        let w = who as usize;
        let index = self.ai.armies[w].list[slot].group.pool;
        let linked = index
            .filter(|_| self.ai.armies[w].list[slot].group.unlinked)
            .and_then(|s| self.pool_army(who, s))
            .filter(|&o| o != slot);
        match linked {
            Some(o) => self.ai.armies[w].list[o]
                .units
                .iter()
                .copied()
                .find(|&m| self.units[m].alive() && self.units[m].group_ptr == index),
            None => (self.ai.armies[w].list[slot].num_units != 0)
                .then(|| self.army_get_unit(who, slot, 0))
                .flatten()
                .filter(|&f| self.units[f].alive()),
        }
    }

    /// Whether the record of the pool slot a pushed group sits in names an
    /// army in its `army` field (`GroupData +0x8`).
    ///
    /// `Group::action_move_near@00704990` (`706178`..`70619f`) asks that
    /// field alone, `cmpl $0x0, 0x8(%eax)`, and sets the pathfinder's `army`
    /// mode around the leader's `find_wpath` when it is `>= 0`. `copy_group@006fa690`
    /// never writes it (§28), so a push reads the number the record's last
    /// occupant left, [`Sim::pool_record_army`]. Golden chapter ninety-four's
    /// Scout `1/0` on 846 is pushed onto army 0's emptied group 64 and its
    /// explore search prices every `NEARBLOCK` cell at `base << 5`
    /// (`docs/GOLDEN.md` §119); row 57's Fire Lancer `6/89` on 20381 is pushed
    /// onto record 402, which `Army::init`'s takeover left naming army 14
    /// with no army on it (item 5339, `docs/RECGAME.md` §181).
    ///
    /// Until item 5339 this asked for a valid army on the slot whose
    /// `num_units` was non-zero, an assumption from before the groups line
    /// printed `+0x8`; the record's own field answers chapter sixty-two's
    /// Scout too.
    pub(crate) fn slot_keeps_army_link(&self, g: &Group) -> bool {
        let Some(i) = g.pushed else { return false };
        let Some(pool) = self.orders.pushed.get(i).and_then(|e| e.state.pool) else {
            return false;
        };
        self.pool_record_army(g.who, pool) >= 0
    }

    /// The seat whose record pool slot `s` of `who` is — the army whose
    /// group sits on it, else the [`Pushed`] entry that names it.
    pub(crate) fn pool_seat(&self, who: Player, s: u8) -> Option<Seat> {
        if let Some(a) = self.pool_army(who, s) {
            return Some(Seat::Army(who, a));
        }
        self.orders
            .pushed
            .iter()
            .position(|x| x.who == who && x.state.pool == Some(s))
            .map(Seat::Pushed)
    }

    /// Every seat of `who` on pool slot `s`, [`Self::pool_seat`]'s first:
    /// then each valid army on the index and each pushed entry naming it,
    /// in their order (item 5268).
    pub(crate) fn pool_seats(&self, who: Player, s: u8) -> Vec<Seat> {
        let mut seats: Vec<Seat> = self.pool_seat(who, s).into_iter().collect();
        let armies = self.ai.armies[who as usize]
            .list
            .iter()
            .enumerate()
            .filter(|(_, a)| a.valid && a.group.pool == Some(s))
            .map(|(k, _)| Seat::Army(who, k));
        let pushed = self
            .orders
            .pushed
            .iter()
            .enumerate()
            .filter(|(_, x)| x.who == who && x.state.pool == Some(s))
            .map(|(i, _)| Seat::Pushed(i));
        for seat in armies.chain(pushed) {
            if !seats.contains(&seat) {
                seats.push(seat);
            }
        }
        seats
    }

    /// Whether [`Self::seat_kill`] of `o` takes anything off a list whose
    /// members are `sorted`: the squad's root captain, up `o_up`, or any
    /// member below it (`seat_kill` walks a follower up and then the
    /// captain's `o_down` chain while each is alive).
    pub(crate) fn seat_kill_reaches(&self, sorted: &[usize], o: usize) -> bool {
        let mut top = o;
        let mut n = 0;
        while !self.units[top].captain
            && let Some(up) = self.units[top].o_up
            && n < 256
        {
            top = up;
            n += 1;
        }
        let mut k = Some(top);
        let mut n = 0;
        while let Some(u) = k
            && n < 256
        {
            if sorted.binary_search(&u).is_ok() {
                return true;
            }
            k = self.units[u].o_down.filter(|&d| self.units[d].alive());
            n += 1;
        }
        false
    }

    /// The live members of whichever seat of `who` holds pool slot `s` —
    /// an army's group or a pushed one — in join order.
    ///
    /// "Live" is what `Group::get_num` answers after the `normalize` it
    /// opens with: alive, and still pointing at this slot. A unit that has
    /// joined an army since it was pushed points at the army's slot
    /// (`Unit::set_group@00605220` writes `+0x80` and leaves the old list
    /// alone), so it no longer counts for the slot it left — and since
    /// item 557 the test is the pointer itself ([`Unit::group_ptr`]), for
    /// an army's list as for a pushed one.
    pub(crate) fn pool_members(&self, who: Player, s: u8) -> Vec<usize> {
        let live = |l: &[usize]| -> Vec<usize> {
            l.iter()
                .copied()
                .filter(|&u| self.units[u].alive() && self.units[u].group_ptr == Some(s))
                .collect()
        };
        let w = who as usize;
        self.ai.armies[w]
            .list
            .iter()
            .filter(|a| a.valid && a.group.pool == Some(s))
            .map(|a| live(&a.units))
            .chain(
                self.orders
                    .pushed
                    .iter()
                    .filter(|p| p.who == who && p.state.pool == Some(s))
                    .map(|p| live(&p.list)),
            )
            .find(|l| !l.is_empty())
            .unwrap_or_default()
    }

    /// **The record of army `slot`'s pool index, when another seat holds
    /// it** (item 5158, `docs/RECGAME.md` §46). The original keeps one
    /// record per index, and an army that names the index counts and
    /// stances that record whichever army's units it lists
    /// (`Army::normalize@006f9b50`, `Army::set_stance@006f8750`): row 132's
    /// who=6 armies 7 and 10 name group 415 on run2332's packet at 5338,
    /// army 7 lists nobody, and its recount reads army 10's 3 standard,
    /// `release_mustering` lets it go, and `do_transporting`'s
    /// `find_target` draws 11. This crate keeps a record on each seat, so
    /// when the army's own list holds no live member of the index, the
    /// record is the other seat's that does: another valid army of `who`
    /// on the index, else a pushed units group. A pushed group of
    /// buildings is none (the original's `normalize` removes it before it
    /// counts). `None`: the army's own group is the record.
    pub(crate) fn record_group(&self, who: Player, slot: usize) -> Option<Group> {
        let a = &self.ai.armies[who as usize].list[slot];
        let s = a.group.pool?;
        let live = |u: usize| {
            u < self.units.len() && self.units[u].alive() && self.units[u].group_ptr == Some(s)
        };
        if let Some(h) = self.linked_record_holds_own(who, slot, s) {
            return Some(self.army_group(who, h));
        }
        if a.units.iter().any(|&u| live(u)) {
            return None;
        }
        let other = self.ai.armies[who as usize]
            .list
            .iter()
            .enumerate()
            .find(|&(k, x)| {
                k != slot && x.valid && x.group.pool == Some(s) && x.units.iter().any(|&u| live(u))
            })
            .map(|(k, _)| self.army_group(who, k));
        other.or_else(|| {
            self.orders
                .pushed
                .iter()
                .position(|x| {
                    x.who == who
                        && x.state.pool == Some(s)
                        && !x.state.buildings
                        && x.list.iter().any(|&u| live(u))
                })
                .and_then(|i| self.pushed_group_at(i))
        })
    }

    /// The seat [`Self::record_group`] names, when it names another's
    /// (item 5260, `docs/RECGAME.md` §139).
    pub(crate) fn record_seat(&self, who: Player, slot: usize) -> Option<Seat> {
        let g = self.record_group(who, slot)?;
        match (g.army, g.pushed) {
            (Some(k), _) => Some(Seat::Army(who, k)),
            (None, Some(i)) => Some(Seat::Pushed(i)),
            (None, None) => None,
        }
    }

    /// **Two armies listing live members on one index count the linked
    /// one's record** (item 5258, `docs/RECGAME.md` §137). The original
    /// keeps one record per index, and `Army::normalize@006f9b50:34`–`:40`
    /// counts it whatever its `army` (`+0x8`) names. This crate keeps a list
    /// on each army, and a push that takes an index another army lists
    /// unlinks that army ([`Sim::unlink_others_on`]) and leaves its list as
    /// it stood: a stale copy of part of the record. So an unlinked army
    /// whose live members on `s` are all on the linked army's list is that
    /// record's, as the original's is: it counts the nine, and its march's
    /// claim (`march_to_target@006f4d80:91`, `do_forming@006f43c0:39`)
    /// takes them ([`Sim::army_take_held_at_claim`]). Row 46's who=6 army 1
    /// lists the squad `[57 59 63]` on pool slot 7 from 5509; army 0's
    /// equal push takes the slot on 5510 and grows it to nine; on the tick
    /// from 5606 theirs' army 1 marches all nine, and run2465's record 391
    /// reads `army` 1 and `form_num` 9 on 5607. `Some(h)`: the linked army.
    pub(crate) fn linked_record_holds_own(&self, who: Player, slot: usize, s: u8) -> Option<usize> {
        let list = &self.ai.armies[who as usize].list;
        let a = &list[slot];
        if !a.group.unlinked {
            return None;
        }
        let h = self.pool_army(who, s).filter(|&h| h != slot)?;
        let held = &list[h];
        if held.group.unlinked || held.group.buildings {
            return None;
        }
        let live = |u: usize| {
            u < self.units.len() && self.units[u].alive() && self.units[u].group_ptr == Some(s)
        };
        let mut own = a.units.iter().copied().filter(|&u| live(u)).peekable();
        own.peek()?;
        own.all(|u| held.units.contains(&u)).then_some(h)
    }

    /// The group army `slot`'s `Army::set_stance` acts on (item 5158):
    /// [`Sim::record_group`], else the army's own.
    pub(crate) fn army_record(&self, who: Player, slot: usize) -> Group {
        self.record_group(who, slot)
            .unwrap_or_else(|| self.army_group(who, slot))
    }

    /// The group slots `do_forming` and `march_to_target` walk (`+0x96`):
    /// one when the record the army counts, its own or the one another
    /// seat holds on its index, lists anyone (items 5158, 5157).
    pub(crate) fn army_record_groups(&self, who: Player, slot: usize) -> i32 {
        i32::from(!self.army_record(who, slot).list.is_empty())
    }

    /// **The members the army's group record lists** (item 5260,
    /// `docs/RECGAME.md` §139): the army's own list, or, when it lists no
    /// live member of its index, the record another seat keeps there
    /// ([`Sim::army_counted`]). `Army::count`, `Army::normalize`'s record
    /// and `use_generals`, `use_spies` and `use_scouts` all read it: the
    /// original walks the record its slot names (`+0x54` -> `+0x8cc`). Row
    /// 86's who=7 army 3, its own list empty, takes its turn on group 455
    /// on run2466's 6396, and theirs offers the record's two heroes the
    /// hero coin and resets the record's speed pair to its leader's 24.
    pub(crate) fn army_members(&self, who: Player, slot: usize) -> Vec<usize> {
        let own = self.ai.armies[who as usize].list[slot].units.clone();
        self.army_counted(who, slot, own)
    }

    /// The members army `slot`'s `Army::normalize` counts (item 5158): the
    /// live members [`Sim::record_group`] answers, else `own`.
    pub(crate) fn army_counted(&self, who: Player, slot: usize, own: Vec<usize>) -> Vec<usize> {
        let s = self.ai.armies[who as usize].list[slot].group.pool;
        match self.record_group(who, slot) {
            Some(g) => g
                .list
                .into_iter()
                .filter(|&u| self.units[u].alive() && self.units[u].group_ptr == s)
                .collect(),
            None => own,
        }
    }

    /// The seat `u`'s back-pointer names — what the original reaches as
    /// `groups[unit->+0x80]`, and so what every reader of a unit's group
    /// asks (§23).
    ///
    /// The original has one record per pool index; this crate keeps an
    /// army's record on the army and a pushed one in [`Sim::pushed`], and
    /// may hold a stale seat beside a live one on the same index. So the
    /// seat that **lists** `u` is preferred, army first; a unit its own
    /// seat does not list — `1/62` and `1/63` on Great Lakes between
    /// 11424 and 11512 — is answered by the seat on that index that still
    /// has a live member, which is the one the original's record is.
    pub(crate) fn seat_of(&self, u: usize) -> Option<Seat> {
        let s = self.units[u].group_ptr?;
        let who = self.units[u].owner;
        let w = who as usize;
        let armies = || {
            self.ai
                .armies
                .get(w)
                .into_iter()
                .flat_map(|x| x.list.iter().enumerate())
                .filter(|(_, a)| a.valid && a.group.pool == Some(s))
        };
        let pushed = || {
            self.orders
                .pushed
                .iter()
                .enumerate()
                .filter(|(_, p)| p.who == who && p.state.pool == Some(s))
        };
        // **Of two armies on the index that both list `u`, the record is
        // the one [`Self::pool_army`] answers** (item 5323,
        // `docs/RECGAME.md` §174): the index has one record, and a linked
        // army's push took it from the unlinked one still listing it.
        if let Some(a) = self.pool_army(who, s)
            && self.ai.armies[w].list[a].units.contains(&u)
        {
            return Some(Seat::Army(who, a));
        }
        if let Some((a, _)) = armies().find(|(_, a)| a.units.contains(&u)) {
            return Some(Seat::Army(who, a));
        }
        if let Some((i, _)) = pushed().find(|(_, p)| p.list.contains(&u)) {
            return Some(Seat::Pushed(i));
        }
        let live = |l: &[usize]| l.iter().any(|&m| self.units[m].alive());
        if let Some((a, _)) = armies().find(|(_, a)| live(&a.units)) {
            return Some(Seat::Army(who, a));
        }
        pushed()
            .find(|(_, p)| live(&p.list))
            .map(|(i, _)| Seat::Pushed(i))
    }

    // ------------------------------------------------------------------
    // A seated group's own list, as `Group::add`/`kill`/`normalize`/`sort`
    // leave it (§4, §23)
    // ------------------------------------------------------------------

    /// The seat a [`Group`] value was built from, if it has one.
    pub(crate) fn seat_of_group(g: &Group) -> Option<Seat> {
        match (g.army, g.pushed) {
            (Some(a), _) => Some(Seat::Army(g.who, a)),
            (None, Some(i)) => Some(Seat::Pushed(i)),
            (None, None) => None,
        }
    }

    pub(crate) fn seat_list(&self, seat: Seat) -> &Vec<usize> {
        match seat {
            Seat::Army(w, a) => &self.ai.armies[w as usize].list[a].units,
            Seat::Pushed(i) => &self.orders.pushed[i].list,
        }
    }

    pub(super) fn seat_who(&self, seat: Seat) -> Player {
        match seat {
            Seat::Army(w, _) => w,
            Seat::Pushed(i) => self.orders.pushed[i].who,
        }
    }

    pub(crate) fn seat_parts(&mut self, seat: Seat) -> (&mut Vec<usize>, &mut GroupState) {
        match seat {
            Seat::Army(w, a) => {
                let x = &mut self.ai.armies[w as usize].list[a];
                (&mut x.units, &mut x.group)
            }
            Seat::Pushed(i) => {
                let x = &mut self.orders.pushed[i];
                (&mut x.list, &mut x.state)
            }
        }
    }

    /// The seat as a [`Group`] value, for the queries that take one.
    pub(super) fn seat_group(&self, seat: Seat) -> Group {
        let who = self.seat_who(seat);
        match seat {
            Seat::Army(_, a) => self.army_group(who, a),
            Seat::Pushed(i) => Group {
                who,
                army: None,
                pushed: Some(i),
                scratch: None,
                list: self.orders.pushed[i].list.clone(),
            },
        }
    }

    /// Drop list index `i` and the per-member arrays' entry with it — the
    /// shift `Group::kill` and `normalize` both do over all five arrays.
    pub(super) fn seat_remove_at(list: &mut Vec<usize>, st: &mut GroupState, i: usize) {
        list.remove(i);
        if i < st.off.len() {
            st.off.remove(i);
        }
        if i < st.curr.len() {
            st.curr.remove(i);
        }
        if i < st.angles.len() {
            st.angles.remove(i);
        }
    }

    /// `speed = new_speed = UnitData::speed(find_leader)`, or 0 — the tail
    /// `compute_speed`, `kill` and `normalize` share (§18.1).
    pub(crate) fn seat_set_speed(&mut self, seat: Seat) {
        let g = self.seat_group(seat);
        let v = self.group_compute_speed(&g);
        let (_, st) = self.seat_parts(seat);
        st.speed = v;
        st.new_speed = v;
    }

    /// `Group::normalize@00711540` on a seated group (§4.3): last to first,
    /// drop a member whose slot is closed or whose `+0x80` does not name this
    /// slot (`priority` is 0 and `id >= 0` for every seat here), then
    /// `find_role` and the speed tail. **The slot's bit, not hit points**
    /// (item 5382, `docs/RECGAME.md` §194): the test is `+8 & 1`, so a
    /// member open past its hits ([`crate::Unit::open`]) stays.
    pub(crate) fn seat_normalize(&mut self, seat: Seat) {
        let (list, st) = self.seat_parts(seat);
        let pool = st.pool;
        let list = list.clone();
        self.seat_prune_builds(seat);
        for i in (0..list.len()).rev() {
            let u = list[i];
            if !self.units[u].open() || self.units[u].group_ptr != pool {
                let (l, st) = self.seat_parts(seat);
                Self::seat_remove_at(l, st, i);
            }
        }
        self.seat_normalize_tail(seat);
    }

    /// The prune's building half (`Group::normalize@00711540`, `get_num`):
    /// a member whose object is no longer in use (`+8 & 1` clear) leaves,
    /// and the slot arrays shift with it; a live building stays, because
    /// `Build`'s vslot `+0x20` answers 1 (`Buffer::is_pending_load`'s
    /// folded `return 1`), so the back-pointer half never reaches it.
    /// `+0x49` stands ([`GroupState::buildings`]). The 2017 sample's slot
    /// 193 empties on 926's push this way, where this crate waited for the
    /// slot's `Groups::process` turn (item 4419).
    ///
    /// **The member is its object number, not the building that held it**
    /// (item 5306, `docs/RECGAME.md` §163): `normalize` reads
    /// `objects[who][list[i]]` (`+0x8cc`, a short) and tests that object's
    /// `+8 & 1` with no uid, so a number a later building took since the
    /// join names the new one, which is in use and stays. This crate holds
    /// a [`Sim::buildings`] index, so a closed member whose number has gone
    /// to a live building of its owner is rebound to that building. Row 31
    /// of the thirtieth: who 3's Small City `3/2115` (VILLAGE, TI 414) joins
    /// slot 2 (record 194) on 10,760 and closes on 10,905, and a Farm (TI
    /// 417) takes 2115 on 10,935; the slot's turn on 10,946 keeps it in
    /// run2508 (`num` 1, `list[0]` 2115), where the index's prune read 0.
    pub(crate) fn seat_prune_builds(&mut self, seat: Seat) {
        let Seat::Pushed(p) = seat else { return };
        let base = self.orders.pushed[p].list.len();
        for i in (0..self.orders.pushed[p].builds.len()).rev() {
            let b = self.orders.pushed[p].builds[i];
            if self.buildings[b].alive {
                continue;
            }
            let (who, o) = (self.buildings[b].owner, self.buildings[b].index);
            if let Some(nb) = self.building_by_o(who, o) {
                self.orders.pushed[p].builds[i] = nb;
                continue;
            }
            let x = &mut self.orders.pushed[p];
            x.builds.remove(i);
            let k = base + i;
            let st = &mut x.state;
            if k < st.off.len() {
                st.off.remove(k);
            }
            if k < st.curr.len() {
                st.curr.remove(k);
            }
            if k < st.angles.len() {
                st.angles.remove(k);
            }
        }
    }

    /// The seat's `num` (`+0xc`): its units and its buildings.
    fn seat_num(&self, seat: Seat) -> usize {
        let b = match seat {
            Seat::Army(..) => 0,
            Seat::Pushed(p) => self.orders.pushed[p].builds.len(),
        };
        self.seat_list(seat).len() + b
    }

    /// `Group::normalize@00711540`'s tail on a seated group, after its
    /// prune: `Group::find_role@007081f0` ([`GroupState::role`]), then the
    /// speed pair ([`Sim::seat_set_speed`]).
    pub(crate) fn seat_normalize_tail(&mut self, seat: Seat) {
        let role = self.group_find_role(self.seat_list(seat));
        let (_, st) = self.seat_parts(seat);
        st.role = role;
        self.seat_set_speed(seat);
    }

    /// `Group::get_num` (vslot `+0x4`): with **fewer than four** members
    /// and an `id`, it is `normalize` whole; otherwise only the inactive
    /// are dropped: `+8 & 1` clear, [`crate::Unit::open`] false, never hit
    /// points (item 5382, `docs/RECGAME.md` §194; row 29's who 4 `o` 42,
    /// open at `health` -10 after its rescale on 14,237, stays in group 259). It is the first thing `Group::add` does, which is why
    /// a squad joining a small group can lose its own head (§23).
    ///
    /// **An empty group is tested first** (`Group::get_num@00714700`:
    /// `num < 1` → `num = 0; oy = 0; ox = 0; return`, twenty-fourth pass,
    /// group 14; A9 row 12): no `normalize`, so its speed pair stands, and
    /// its origin is zeroed.
    pub(super) fn seat_get_num(&mut self, seat: Seat) -> usize {
        if self.seat_num(seat) == 0 {
            let (_, st) = self.seat_parts(seat);
            st.o = Pos::new(0, 0);
            return 0;
        }
        if self.seat_num(seat) < 4 {
            self.seat_normalize(seat);
        } else {
            self.seat_prune_builds(seat);
            let list = self.seat_list(seat).clone();
            for i in (0..list.len()).rev() {
                if !self.units[list[i]].open() {
                    let (l, st) = self.seat_parts(seat);
                    Self::seat_remove_at(l, st, i);
                }
            }
        }
        self.seat_num(seat)
    }

    /// `Group::get_num_cap@007145c0` on a seat: an empty group answers zero
    /// untouched; one of fewer than four members is `normalize`d whole, a
    /// larger one only loses its dead; the answer is the captains standing.
    pub(super) fn seat_get_num_cap(&mut self, seat: Seat) -> usize {
        if self.seat_list(seat).is_empty() {
            return 0;
        }
        self.seat_get_num(seat);
        self.seat_list(seat)
            .iter()
            // `007145c0:34`-`:57`: `+8 & 1`, then vslot `+0xe8` (item 5401,
            // `docs/RECGAME.md` §195.2).
            .filter(|&&u| self.units[u].open() && self.is_captain(u))
            .count()
    } // twin of Group::get_num_cap

    /// **`Army::add_unit`'s push arm, after `push_group`** (item 4242,
    /// `docs/GROUPS.md` §3.4): `push_group`'s member loop points every live
    /// member's `+0x80` at the slot before it returns, and
    /// `Army::add_group@006f8c00` then calls the record's vslot `+0x8`,
    /// `Group::get_num_cap` (`6f8dae`, `this` the record), after writing its
    /// `army` — so a group of fewer than four is `normalize`d whole,
    /// `find_role` and the speed tail. The minted game's Longbowmen
    /// `1/24..1/26`, pushed into army 1/1 on 6780, read `role` 0x150c00 and
    /// speed 26 on theirs (run1592).
    pub(crate) fn army_add_group_get_num_cap(
        &mut self,
        who: Player,
        slot: usize,
        chain: &[usize],
        s: u8,
    ) {
        for &f in chain {
            // `push_group:49`-`:58`, vslot `+8` (item 5431, A-12).
            if self.units[f].open() {
                self.units[f].group_ptr = Some(s);
            }
        }
        self.seat_get_num_cap(Seat::Army(who, slot));
    } // part of Army::add_group

    /// `Group::add(o, who, keep_captain, const)@00714350` on a seated group,
    /// whole (§4.1, §23). Unlike [`Sim::group_add_keeping`], which builds a
    /// stack group (`id −1`, never normalized), every step here opens with
    /// `get_num` unless `konst` — so a figure whose `+0x80` does not name
    /// this group is dropped by the very recursion that adds the next one.
    /// It writes no back-pointer.
    pub(crate) fn seat_add(&mut self, seat: Seat, o: usize, keep_captain: bool, konst: bool) {
        if !konst {
            self.seat_get_num(seat);
        }
        // `:22`: an add whose `get_num` reads 0 writes `who` (`+0x4a`), so a
        // record `Group::clear` zeroed names its player again (item 4988).
        let (list, st) = self.seat_parts(seat);
        if list.is_empty() {
            st.who_zero = false;
        }
        // The captain arms ask vslot `+0x18` of the object, which a unit
        // answers 1 dead or alive (`Buffer::is_pending_load@0041e0e0`, a
        // folded `return 1`): a dead follower still climbs to its captain.
        // Only the role and the subordinate below ask `is_active` (`+0x8`,
        // `flags & 1`). Row 131's dead `2/60`, behind `2/64 → 2/73`, is the
        // follower `Group::sort` re-adds on 6013, and the squad comes back
        // at the end of army 2/2's list (item 5046, `docs/RECGAME.md`
        // §24.2.3).
        // `:80`, vslot `+8`, the slot's bit (item 5401, §195.2).
        let active = self.units[o].open();
        if !keep_captain && !self.units[o].captain {
            // The tail call: `add(unit +0x8e, who, 0, const)`.
            if let Some(up) = self.units[o].o_up {
                self.seat_add(seat, up, false, konst);
            }
            return;
        }
        if keep_captain && self.units[o].captain {
            self.seat_kill(seat, o, false, false);
        }
        let frame = self.frame;
        // `Group::add`'s in-use arm ORs the new member's type `role`
        // (`UnitType +0x2c8`) into the record's `+0x34` as it lists it —
        // not only `find_role` writes it (`docs/GROUPS.md` §3.4, item
        // 4258). Army 1/1's 18 Longbowmen on the minted game take three
        // Hoplites (TI 132) on 9809, no normalize: 0x150c00 → 0x150c03.
        let added_role = if active {
            self.group_find_role(&[o])
        } else {
            0
        };
        let (list, st) = self.seat_parts(seat);
        if list.contains(&o) || list.len() >= 128 {
            return;
        }
        st.role |= added_role;
        // The four offset arrays and the angle byte are zeroed at the new
        // index — where the arrays reach it.
        let n = list.len();
        if st.off.len() == n {
            st.off.push((0, 0));
        }
        if st.curr.len() == n {
            st.curr.push(Pos::new(0, 0));
        }
        if st.angles.len() == n {
            st.angles.push(0);
        }
        list.push(o);
        st.stamp = frame;
        if active
            && let Some(d) = self.units[o].o_down
            && self.units[d].open()
        {
            self.seat_add(seat, d, true, konst);
        }
        self.seat_set_speed(seat);
    }

    /// `Group::kill(o, who, keep_captain, const)@00714110` on a seated group
    /// (§4.2): a non-captain kills its captain instead and returns; a
    /// captain's subordinate goes first; then `o` leaves the list, and its
    /// `+0x80` is cleared **only if it names this group**.
    pub(crate) fn seat_kill(&mut self, seat: Seat, o: usize, keep_captain: bool, konst: bool) {
        if !keep_captain && !self.units[o].captain {
            if let Some(up) = self.units[o].o_up {
                self.seat_kill(seat, up, false, konst);
            }
            return;
        }
        // `Group::kill@00714110:38`-`:43`: `konst`, or the next figure's
        // slot's bit (item 5431, the ledger's A-12).
        if let Some(d) = self.units[o].o_down
            && (konst || self.units[d].open())
        {
            self.seat_kill(seat, d, true, konst);
        }
        let frame = self.frame;
        let (list, st) = self.seat_parts(seat);
        let Some(i) = list.iter().position(|&m| m == o) else {
            return;
        };
        let pool = st.pool;
        Self::seat_remove_at(list, st, i);
        st.stamp = frame;
        if list.is_empty() {
            st.emptied(frame);
        }
        if self.units[o].group_ptr == pool {
            self.units[o].group_ptr = None;
        }
        self.seat_set_speed(seat);
    }

    /// `Group::sort@00708090` — `Form::categorize`'s first statement, so it
    /// runs on every formation a seated group lays out (§4.1, §23).
    ///
    /// Walk the list keeping the last captain seen; a follower whose own
    /// top captain (`UnitData::get_captain`, up `o_up` to the root) is not
    /// that one — or that comes before any captain — is `kill`ed (which
    /// takes its whole squad out, clearing each `+0x80` that names this
    /// group), the group is `normalize`d, and the follower is re-`add`ed
    /// with `const = 1`, which brings the squad back whole at the end of
    /// the list **and writes no pointer**. Repeat until a pass is clean.
    ///
    /// On Great Lakes 11512 this is the whole of `1/64`'s exit: the army's
    /// list holds `1/64` without its captain (§23), the sort kills and
    /// re-adds the squad, and `1/64` comes back listed and naming nothing.
    ///
    /// The original loops until clean; a re-add the list refuses would
    /// loop it forever, so this stops after 256 passes, twice the most a
    /// list can hold.
    pub(crate) fn seat_sort(&mut self, seat: Seat) {
        for _ in 0..256 {
            let list = self.seat_list(seat).clone();
            let mut last: Option<usize> = None;
            let mut bad = None;
            for &m in &list {
                if self.units[m].captain {
                    last = Some(m);
                    continue;
                }
                match last {
                    Some(l) if self.top_captain(m) == l => {}
                    _ => {
                        bad = Some(m);
                        break;
                    }
                }
            }
            let Some(m) = bad else { return };
            self.seat_kill(seat, m, false, false);
            self.seat_normalize(seat);
            self.seat_add(seat, m, false, true);
        }
    }

    /// `Group::sort@00708090` on a group **on the stack** (§27): the same
    /// walk as [`Self::seat_sort`], over the value's own list. The `kill`
    /// takes the follower's whole squad out and the `add` brings it back
    /// whole at the end.
    ///
    /// SEAM: the stack group carries its parent's `id`, so the original's
    /// `kill` clears `+0x80` on a squad member that names it, and its
    /// `normalize` prunes by that id. Neither is written here. No capture
    /// has a sub-group that needs sorting: every siege arm on file has one
    /// anchor, and one member sorts to itself.
    pub(crate) fn stack_sort(&self, g: &mut Group) {
        for _ in 0..256 {
            let mut last: Option<usize> = None;
            let mut bad = None;
            for &m in &g.list {
                if self.units[m].captain {
                    last = Some(m);
                    continue;
                }
                match last {
                    Some(l) if self.top_captain(m) == l => {}
                    _ => {
                        bad = Some(m);
                        break;
                    }
                }
            }
            let Some(m) = bad else { return };
            let cap = self.top_captain(m);
            let before = g.list.len();
            g.list.retain(|&x| self.top_captain(x) != cap);
            self.group_add(g, m);
            if g.list.len() < before {
                // A re-add the list refused: stop rather than loop.
                return;
            }
        }
    }

    /// `UnitData::get_captain` (vslot `+0xe4`): up `o_up` (`+0x8e`) to the
    /// figure that has none.
    pub(crate) fn top_captain(&self, u: usize) -> usize {
        let mut f = u;
        for _ in 0..self.units.len() {
            match self.units[f].o_up {
                Some(up) => f = up,
                None => break,
            }
        }
        f
    } // twin of UnitData::get_captain

    /// `Unit::set_group(unit, g, 0)@00605220`: up the squad chain to its
    /// captain, then `+0x80 = g` on the captain and every **active**
    /// figure down its `o_down` chain. `Army::add_unit`'s last act, and
    /// the only writer that points a unit **at** an army's group.
    pub(crate) fn set_group(&mut self, u: usize, s: Option<u8>) {
        let units = &self.units;
        let walked = crate::squad_walk(
            u,
            units.len(),
            |i| units[i].o_up,
            // `Unit::set_group@00605220:13`-`:21`: the next figure's
            // `+8 & 1` (item 5431, the ledger's A-12).
            |i| units[i].o_down.filter(|&d| units[d].open()),
        );
        for f in walked {
            self.units[f].group_ptr = s;
        }
    }

    /// The `+0x4a who` of the record `last_group[who]` names, as
    /// `Group::equals_group@00708000:10` reads it: 0 on a record
    /// `Group::clear` emptied and nothing has named since, else `who`.
    ///
    /// **A slot no seat holds reads 0** (item 5478, the ledger's A-13):
    /// `Groups::clear@00713f20` runs `Group::clear@00713e80` on every
    /// record, whose `:14` writes `who` 0, and only `copy_group` and
    /// `Group::add` write it back; this crate seats a record at its first
    /// copy or add and moves it rather than drop it, so a seatless slot is
    /// one nothing has named since the game began. A player's first push
    /// meets it on `last_group`'s initial slot 0.
    fn last_record_who(&self, who: Player, last: u8) -> Player {
        let zero = match self.pool_seat(who, last) {
            Some(Seat::Army(w, a)) => {
                let a = &self.ai.armies[w as usize].list[a];
                a.units.is_empty() && a.group.who_zero
            }
            Some(Seat::Pushed(i)) => {
                let x = &self.orders.pushed[i];
                x.list.is_empty() && x.state.who_zero
            }
            None => true,
        };
        if zero { 0 } else { who }
    }

    /// **`Group::equals_group@00708000`'s side effects on the last pushed
    /// slot** (`docs/GROUPS.md` §36.2), which every `Groups::push_group`
    /// runs before it chooses a slot, equal or not: `normalize` (its `id`
    /// is never −1), then vslot `+0x4`, `Group::get_num@00714700`, whose
    /// empty arm zeroes `num`, `ox` and `oy`. Every caller of `push_group`
    /// takes it: a selection's push ([`Sim::push_group_slot`]), a
    /// building group's ([`Sim::push_buildings_group`]) and
    /// `Army::add_unit@006f9f40:37`'s stack group (item 4473).
    ///
    /// **Behind `equals_group`'s `who` test** (item 5478, the ledger's
    /// A-13): `:10` returns 0 on a `+0x4a` mismatch ahead of both
    /// `normalize` calls and both `get_num`, so a last record that reads
    /// another player's `who` is neither normalized nor counted.
    pub(crate) fn push_equals_last(&mut self, who: Player, last: u8) {
        if self.last_record_who(who, last) != who {
            return;
        }
        if let Some(seat) = self.pool_seat(who, last) {
            self.seat_normalize(seat);
            self.seat_get_num(seat);
        }
    }

    /// The slot `Groups::push_group@0070f9e0` hands a group of `who`, and
    /// the `last_group` it leaves behind (§3.1, §3.2):
    ///
    /// - the group **equals** the seat `last_group[who]` names — same
    ///   members in the same order — and that slot is reused;
    /// - otherwise `Groups::get_open_slot@006fa460`'s first rule: the
    ///   lowest of `0..46` whose seat is empty and which is not
    ///   `last_group[who]`.
    ///
    /// `last_group` starts at each player's slot 0 (`Groups::clear@00713f20`
    /// writes `who·64`), which is why a player's first push lands in slot 1.
    ///
    /// SEAM: `get_open_slot`'s two fallbacks — the oldest one-captain
    /// group, and past it the "UH OH, NEED MORE GROUPS!" pass — are not
    /// modelled; they need 46 live groups at once, and no capture has more
    /// than four. A full pool answers slot 45.
    pub(crate) fn pool_slot_for(&mut self, who: Player, list: &[usize]) -> u8 {
        let w = who as usize;
        let last = self.orders.last_group[w];
        let s = if !list.is_empty() && self.pool_members(who, last) == list {
            last
        } else {
            self.open_slot(who)
        };
        self.orders.last_group[w] = s;
        s
    }

    /// `Groups::get_open_slot@006fa460` (§3.1, §28): the slot a group that
    /// does not equal `last_group` is copied into, with its tail's
    /// eviction. `last_group` is the caller's to write.
    pub(super) fn open_slot(&mut self, who: Player) -> u8 {
        let last = self.orders.last_group[who as usize];
        // **One pass, as `Groups::get_open_slot@006fa460` walks it**
        // (twenty-fourth pass, group 13; A9 row 15): `get_num` on every slot
        // it reaches — each normalises a slot of one to three members — and
        // an open slot (`get_num == 0`, or a building group) that is not
        // `last_group` ends the walk; past a non-open slot the stamp arm
        // calls `get_num_cap`, which normalises it again, while its stamp
        // is no later than the best so far, and takes it when it holds
        // exactly one captain. The last of equal stamps wins; failing all of
        // them the last slot not `last_group`.
        let mut best: Option<u8> = None;
        let mut stamp = self.frame;
        let mut open = None;
        for s in 0..46u8 {
            let seat = self.pool_seat(who, s);
            let n = seat.map_or(0, |seat| self.seat_get_num(seat));
            if (n == 0 || self.pool_is_building_group(who, s)) && s != last {
                open = Some(s);
                break;
            }
            if let Some(seat) = seat
                && self.pool_record(who, s).1.stamp <= stamp
                && self.seat_get_num_cap(seat) == 1
                && s != last
            {
                stamp = self.pool_record(who, s).1.stamp;
                best = Some(s);
            }
        }
        crate::seam!("pool_full", open.is_none() && best.is_none());
        let s = open.or(best).unwrap_or(if last == 45 { 44 } else { 45 });
        // `get_open_slot`'s tail (§3.1): unless the slot holds a
        // building group, every unit of `who` whose `+0x80` names it
        // is cleared before the new group moves in. What this reaches
        // is a pointer its list dropped — the stale half §23 is about.
        if !self.pool_is_building_group(who, s) {
            for x in &mut self.units {
                if x.owner == who && x.group_ptr == Some(s) {
                    x.group_ptr = None;
                }
            }
        }
        s
    }

    /// Does slot `s` of `who` hold a building group now? The record's own
    /// `buildings` byte (`+0x49`), which `Groups::get_open_slot@006fa460`
    /// reads off the groups table with no army in the question: the record
    /// the slot holds is [`Sim::group_slot_record`]'s, the one the dump
    /// prints.
    ///
    /// **A building group pushed onto a slot an army still names is
    /// open** (item 5321, `docs/RECGAME.md` §172). Row 57's who 2 pushes
    /// building 2000 onto slot 18 on 10979, whose record army 8 held empty;
    /// army 8 still names the slot, and this crate asked whether *any*
    /// valid army named it and answered no. The original's walk read
    /// `+0x49` = 1 and seated the second of three pushes on 10982 there.
    pub(super) fn pool_is_building_group(&self, who: Player, s: u8) -> bool {
        self.group_slot_record(who, s)
            .is_some_and(|(st, _, _)| st.buildings)
    }

    /// `Groups::push_group(who, g, 1)` for the one-building group the AI
    /// scripts' `train_unit*` and `research_tech_with_cost` build before
    /// `Group::action_queue_up` (§28.4): [`Sim::push_buildings_group`] of
    /// one building.
    pub(crate) fn push_building_group(&mut self, who: Player, b: usize) {
        self.push_buildings_group(who, &[b]);
    }

    /// `Groups::push_group@0070f9e0(who, g, 1)` for a group of buildings
    /// (`docs/PRODUCTION.md`, "The command on a selection of buildings"):
    /// `list` in the order `Group::add@00714350` took them. A group equal to `last_group`'s record —
    /// `Group::equals_group@00708000`: the same members **in the same
    /// order** — reuses it and writes nothing; otherwise `get_open_slot`
    /// and `copy_group` seat it, and it takes every later push's slot
    /// first. A building's own `+0x80` is not carried: the member walk
    /// writes a unit's alone (vslot 8).
    pub(crate) fn push_buildings_group(&mut self, who: Player, list: &[usize]) {
        let w = who as usize;
        let last = self.orders.last_group[w];
        // `Group::equals_group@00708000` opens by normalizing the last
        // pushed slot (its `id` is never −1), equal or not, as
        // [`Sim::push_group_slot`] does for a group of units: so a building
        // push prunes the slot and writes its `role` and speed pair. The
        // minted game's `queue_up` on 60 pushes building 2000 while
        // `last_group` is the Scout's slot 1, which reads `role` 0x40110 and
        // speed 34 from 61 in the original (run1580; item 4222), where this
        // crate waited for `Groups::process`' turn on 65.
        // Its `get_num` on the same slot follows (§36.2), as there.
        self.push_equals_last(who, last);
        // `equals_group` reads the slot's one record and asks no army: an
        // army that names the slot with no member left (its group emptied,
        // a building pushed onto it) holds no record there, as
        // [`Sim::checksum_groups`]' image reads it (item 5120, row 92's
        // record 456 on 6978).
        let equal = self.orders.pushed.iter().any(|x| {
            x.who == who && x.state.pool == Some(last) && x.builds == list && x.list.is_empty()
        }) && !self.ai.armies[w]
            .list
            .iter()
            .any(|a| a.valid && a.group.pool == Some(last) && !a.units.is_empty());
        if equal {
            return;
        }
        let pool = self.open_slot(who);
        self.orders.last_group[w] = pool;
        let (slot, prev) = self.pool_record(who, pool);
        let state = GroupState {
            buildings: true,
            ..GroupState::copied(prev, pool, self.frame, list.len())
        };
        let entry = crate::groups::group::Pushed {
            who,
            list: Vec::new(),
            state,
            builds: list.to_vec(),
        };
        match slot {
            Some(i) => self.orders.pushed[i] = entry,
            None => self.orders.pushed.push(entry),
        }
    }

    /// The pool slot `u` points at, as the dump prints it — `who·64 + s`,
    /// or −1 for a unit in no group. For a probe and the diff harness.
    pub fn pool_group_of(&self, u: usize) -> i64 {
        let who = i64::from(self.units[u].owner);
        self.units[u]
            .group_ptr
            .map_or(-1, |s| who * 64 + i64::from(s))
    }

    /// The record half of `who`'s pool slot `s` — an army's or a pushed
    /// group's, whichever [`Sim::pool_list`] would list — for a widening
    /// that compares the dump's `GROUPDATA` whole (`docs/GOLDEN.md` §23).
    pub fn pool_state(&self, who: Player, s: u8) -> Option<&GroupState> {
        let w = who as usize;
        let army = self
            .ai
            .armies
            .get(w)
            .into_iter()
            .flat_map(|x| x.list.iter())
            .find(|a| a.valid && a.group.pool == Some(s))
            .map(|a| &a.group);
        army.or_else(|| {
            self.orders
                .pushed
                .iter()
                .find(|p| p.who == who && p.state.pool == Some(s) && !p.list.is_empty())
                .map(|p| &p.state)
        })
    }

    /// Every record this crate holds on `who`'s pool slot `s` — an army's
    /// group first, then each [`Pushed`] entry naming it, stale or not —
    /// with its members as object numbers. The original has one record per
    /// index; this crate can hold a closed army's orphan and a later push
    /// on the same one (`docs/GROUPS.md` §28). For a widening.
    pub fn pool_records(&self, who: Player, s: u8) -> Vec<(&GroupState, Vec<i16>)> {
        let names = |l: &[usize]| l.iter().map(|&u| self.units[u].index).collect();
        let w = who as usize;
        let armies = self
            .ai
            .armies
            .get(w)
            .into_iter()
            .flat_map(|x| x.list.iter())
            .filter(|a| a.valid && a.group.pool == Some(s))
            .map(|a| (&a.group, names(&a.units)));
        let pushed = self
            .orders
            .pushed
            .iter()
            .filter(|p| p.who == who && p.state.pool == Some(s))
            .map(|p| (&p.state, names(&p.list)));
        armies.chain(pushed).collect()
    }

    /// The member list of the seat on `who`'s pool slot `s`, as object
    /// numbers in list order — what the dump's `GROUPDATA` prints under
    /// `id who·64 + s`. Empty for a slot nothing holds. For the diff
    /// harness; nothing in the simulation calls it.
    pub fn pool_list(&self, who: Player, s: u8) -> Vec<i16> {
        let w = who as usize;
        // The index's record, as [`Self::pool_army`] answers it: the linked
        // army where two list it (item 5144).
        let army = self
            .pool_army(who, s)
            .map(|a| self.ai.armies[w].list[a].units.clone());
        let list = army.or_else(|| {
            self.orders
                .pushed
                .iter()
                .find(|p| p.who == who && p.state.pool == Some(s) && !p.list.is_empty())
                .map(|p| p.list.clone())
        });
        list.unwrap_or_default()
            .into_iter()
            .map(|u| self.units[u].index)
            .collect()
    }
}

/// `process_group`'s short-form uid test (listing `94a2f8`–`94a306`): the
/// remembered uid sign-extended against the live one zero-extended, as 32
/// bits. Equal below `0x8000`; never equal from it up.
pub(crate) fn short_form_uid_matches(remembered: u16, live: u16) -> bool {
    i32::from(remembered as i16) == i32::from(live)
}
