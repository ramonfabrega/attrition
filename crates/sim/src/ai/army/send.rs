//! The helpers of `docs/ARMY.md` §14 that move the army's group:
//! `Army::send_here` and `Army::charge`, and the claim `send_here` shares
//! with `do_forming` and `march_to_target` (item 4395). Moved here from
//! `ai/army.rs` by item 4395, whose claim grew that file past the
//! structure pin.

use crate::combat::Obj;
use crate::movement::{Angle, find_angle};
use crate::orders::{MoveKind, QueuePos};
use crate::world::Pos;
use crate::{Player, Sim};

impl Sim {
    /// `Army::send_here(x, y, order)`: the point and the muster cell move,
    /// and every group walks there.
    pub fn send_here(&mut self, who: Player, slot: usize, p: Pos, kind: MoveKind) {
        let w = who as usize;
        let p = self.restrict(p);
        let here = self.ai.armies[w].list[slot].pos;
        if p.x != here.x && p.y != here.y {
            self.ai.armies[w].list[slot].muster_angle = find_angle(p.x - here.x, p.y - here.y);
        }
        {
            let a = &mut self.ai.armies[w].list[slot];
            a.pos = p;
            a.muster = p.cell();
        }
        // `send_here@006f98a0:48`: each populated group's record takes the
        // army's id before the move ([`Army::adopted`]) — the index's
        // record, which may be a closed army's orphan
        // ([`Self::army_adopt_orphan`]).
        self.army_adopt_orphan(who, slot);
        if !self.ai.armies[w].list[slot].units.is_empty() {
            self.army_claim_record(who, slot);
        }
        let ang = self.ai.armies[w].list[slot].muster_angle;
        let g = self.army_group(who, slot);
        self.group_action_move_to(&g, p, QueuePos::New, true, ang, kind, true);
    }

    /// **A group record takes its army's id** (item 4395): `do_forming`,
    /// `march_to_target` and `send_here` each write the army's own id
    /// (`+2`) into a populated group record's `army` (`+8`), so an
    /// adopted record ([`Army::adopted`]) is the army's again and
    /// `Object::get_army@00649d70` answers it.
    ///
    /// **The write is the link too** (item 4906, `docs/RECGAME.md` §9.5):
    /// a record `Group::kill`'s `clear(-1)` left at −1 ([`GroupState::unlinked`])
    /// names the army again from here. The repair file's who=1 army 1 holds
    /// `1/30`–`1/32` on record 65 at `army` −1 from 6993, and its
    /// `send_here` on 7162 writes 1: run1914 prints `army` 1 on 7163.
    ///
    /// [`GroupState::unlinked`]: crate::groups::group::GroupState::unlinked
    pub(crate) fn army_claim_record(&mut self, who: Player, slot: usize) {
        self.army_adopt_orphan(who, slot);
        let a = &mut self.ai.armies[who as usize].list[slot];
        a.adopted = false;
        a.group.unlinked = false;
    }

    /// **The claim takes the index's populated orphan** (item 5150,
    /// `docs/RECGAME.md` §40, "4577, built"). The original has one record
    /// per index, and `send_here@006f98a0`'s loop (like `do_forming`'s and
    /// `march_to_target`'s) writes the army's id into the record at each
    /// index whose `num` (`+0xc`) is not 0, whichever army wrote it last.
    /// An unlinked army whose index holds a newer record a closed army left
    /// ([`Self::pool_army`] answers none, item 5143) therefore takes that
    /// record: its list and state become the army's, and the orphan's
    /// [`crate::groups::group::Pushed`] entry is freed. Row 40's who=7 army
    /// 2 (unlinked on slot 5 since 4459, army 6's orphan record 453 holding
    /// the Supply Wagon `7/93` since 4569) disbands on its 4576 tick:
    /// `send_here(46944, 7776, MOVE_TO)` moves 453 toward the capital, and
    /// `Army::close` writes it −1 again (run2301's 453 on 4577: `ox`, `oy`
    /// (46944, 7776), `order_num` 7). Returns whether it took one.
    pub(crate) fn army_adopt_orphan(&mut self, who: Player, slot: usize) -> bool {
        let a = &self.ai.armies[who as usize].list[slot];
        let Some(s) = a.group.pool.filter(|_| a.valid && a.group.unlinked) else {
            return false;
        };
        if self.pool_army(who, s).is_some() {
            return false;
        }
        let Some(e) = self
            .orders
            .pushed
            .iter()
            .position(|x| x.who == who && x.state.pool == Some(s) && !x.list.is_empty())
        else {
            return false;
        };
        let list = self.orders.pushed[e].list.clone();
        let state = self.orders.pushed[e].state.clone();
        self.retire_pushed_on(who, s);
        let a = &mut self.ai.armies[who as usize].list[slot];
        a.units = list;
        a.group = state;
        a.group.pool = Some(s);
        true
    }

    /// `Army::charge(o, who)`: a siege unit under attack drags its army
    /// onto the attacker.
    pub fn army_charge(&mut self, who: Player, slot: usize, target: Obj) {
        if !self.ai.armies[who as usize].list[slot].valid {
            return;
        }
        let p = self.pos_of(target);
        let g = self.army_group(who, slot);
        self.group_action_move_to(
            &g,
            p,
            QueuePos::First,
            false,
            Angle(0),
            MoveKind::AttackTo,
            true,
        );
        self.ai.armies[who as usize].list[slot].target = Some(target);
    }

    /// **An army's target is a number in its owner's row** (item 4920,
    /// `docs/RECGAME.md` §17.2): `ArmyData` keeps `target_o` and
    /// `target_who` (`+0x30`, `+0x34`) and no uid, and every reader goes
    /// through `objects[target_who][target_o]`. So a building that takes the
    /// number of a dead target becomes the army's target. This crate keys
    /// the target by the building's slot, so the new building `b` repoints
    /// every army whose target is a dead building with `b`'s owner and
    /// number. Row 58's army 2/3 kept the site `1/2040` (disbanded on 4177,
    /// item 4914) until a new `1/2040` stood. On its 4594 tick its muster
    /// walked halfway to the dead site's cell, (35, 19). The original's went
    /// to the new building's, (30, 19).
    pub(crate) fn armies_rebind_number(&mut self, b: usize) {
        let (owner, index) = (self.buildings[b].owner, self.buildings[b].index);
        for armies in &mut self.ai.armies {
            for a in &mut armies.list {
                let Some(Obj::Building(d)) = a.target else {
                    continue;
                };
                let dead = &self.buildings[d];
                if a.valid && d != b && !dead.alive && dead.owner == owner && dead.index == index {
                    a.target = Some(Obj::Building(b));
                }
            }
        }
    }
}
