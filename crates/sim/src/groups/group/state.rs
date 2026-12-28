//! The group types: `Flight`, `Member`, the insert, `GroupState`, `Pushed`, `Seat`, `Group`, the stance types and `push_group_steps` (STRUCTURE §5, move 7).

use super::*;

/// The flight command's `orders` (`docs/ORDERS.md` §32): `MOVE_TO` (1),
/// home to one's own base, or `ATTACK` (10), at an enemy.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flight {
    Home,
    Strike,
}

/// Formation 9 — **Mob**, the tenth and last of `rules.xml`'s formations
/// (§6.4). It is a real index, not a sentinel: `GroupData::form`'s "no
/// formation" value is **−1**, and run29 carries live groups at both. What
/// 9 does mean is "lay nobody out": `action_move_near` treats it as one of
/// the disqualifiers for a `GroupMoveOrder` (§6.6 step 6) and for a
/// follower's intermediate waypoints (§6.7).
pub const FORM_MOB: i32 = 9;

/// What a group move does to one member (§6.5, §6.6).
///
/// The original decides it twice — the `QUEUE_NEW` clear loop at `70524f`
/// and the order loop at `7054c7` ask overlapping questions of the same
/// member — and the two loops straddle `compute_form`. Deciding once, up
/// front, is what lets the clear run in its own pass ahead of the layout
/// without asking the second loop to read state the first has wiped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Member {
    /// Left entirely alone: not orderable, or a shooting siege unit under a
    /// move that is not hurrying.
    Skip,
    /// Stabled in this city instead of marching (§6.5).
    Stable(usize),
    /// Cleared, then given its slot.
    Move,
}

/// What [`Sim::group_set_up_insert`] copies aside and
/// [`Sim::group_finish_insert`] re-issues (§6.2, §17). **A `None` is a null
/// copy** ([`copy_order`]): the list counts it and nothing is given for it.
pub(crate) struct Insert {
    pub(super) saved: Vec<Option<Order>>,
}

/// **`copy_order@0072f900`**: the copy `set_up_insert` adds to its list. Its
/// switch has no case for `TRADE_ROUTE` nor for `AIR_PATROL` (the table at
/// `72fcb0`, entries `0xf` and `0x11`), and the default answers null: a route
/// an order is inserted over is lost, `finish_insert`'s own case `0xf`
/// never reached (item 5663, `docs/RECGAME.md` §265).
///
/// The copy is an order of the pool's (`get_obj`), asked ahead of the switch:
/// a patrol's copy has the room its order kept, and an air patrol's null
/// copy loses the order it was handed ([`crate::orders::PatrolPools`]).
pub(super) fn copy_order(o: &Order, pools: &mut crate::orders::PatrolPools) -> Option<Order> {
    let mut copy = o.clone();
    match &mut copy.body {
        Body::Trade(_) => return None,
        Body::AirPatrol(_) => {
            pools.get(true);
            return None;
        }
        Body::Patrol(p) => p.size = crate::orders::patrol_size(pools.get(false), p.points.len()),
        _ => {}
    }
    Some(copy)
}

impl Insert {
    /// Nothing was copied: `action_form`'s `QUEUE_NEW` arm.
    pub(crate) fn is_empty(&self) -> bool {
        self.saved.is_empty()
    }
}

/// [`crate::groups::finish_insert_view::FinishInsertView`] over an [`Insert`]: the
/// copies are typed [`Order`]s, not the original's raw records, so a record's
/// words are what this crate stores of the order and an action reads the
/// current order's body where the record names a slot or a pair this crate
/// holds as one index (`docs/GROUPS.md` §12).
///
/// SEAM: the loop's case 8, a `BOARD_SHIP`, is given nothing: [`Body`] holds
/// no board order, and no command a player issues makes one
/// (`docs/audit/2026-11-05-item-3887.md`).
pub(super) struct SimInsert<'a> {
    pub(super) sim: &'a mut Sim,
    /// The group the copies are re-issued to. **A seated record is read
    /// afresh before each copy** (`seated`): the original's loop at
    /// `0070e620` passes `this`, the record, to every action, so the
    /// `Group::sort` the first copy's layout runs is the list the second
    /// copy is laid out over. Holding the list from before the sort, a
    /// later copy took the record for a stack copy and sorted that alone
    /// (item 5046: row 131's army 2/2 on 6013, `docs/RECGAME.md` §24.2.3).
    pub(super) g: Group,
    /// `g` was its seat's own list when the insert began, not a stack copy
    /// carrying the seat's `army`.
    pub(super) seated: bool,
    pub(super) saved: std::collections::VecDeque<Option<Order>>,
    pub(super) cur: Option<Order>,
}

impl crate::groups::finish_insert_view::FinishInsertView for SimInsert<'_> {
    fn reseat(&mut self) {}

    fn pending(&mut self) -> bool {
        !self.saved.is_empty()
    }

    fn take(&mut self) -> bool {
        self.cur = self.saved.pop_front().flatten();
        if self.seated
            && let Some(seat) = Sim::seat_of_group(&self.g)
        {
            self.g.list = self.sim.seat_list(seat).clone();
        }
        self.cur.is_some()
    }

    fn kind(&mut self) -> i32 {
        let Some(o) = self.cur.clone() else { return 0 };
        match o.body {
            Body::Move(m) => match (m.kind, m.group.is_some()) {
                (MoveKind::MoveTo, false) => 1,
                (MoveKind::AttackTo, false) => 2,
                (MoveKind::ExploreTo, _) => 3,
                (MoveKind::FleeTo, _) => 4,
                (MoveKind::MoveTo, true) => 0x13,
                (MoveKind::AttackTo, true) => 0x15,
            },
            Body::Build(_) => 6,
            Body::Gather(_) => 7,
            Body::Attack(_) => 0xa,
            Body::Follow(_) => 0xb,
            Body::Guard(_) => 0xc,
            Body::Repair(_) => 0xd,
            Body::Cast(_) => 0xe,
            Body::Trade(_) => 0xf,
            Body::Patrol(_) => 0x16,
            Body::AttackGround(_) => 0x17,
            Body::Garrison { .. } => 0x1a,
            Body::Strafe(_) | Body::AirPatrol(_) | Body::AirAttackGround(_) | Body::Think => 0,
        }
    }

    fn word(&mut self, _slot: u32, off: u32) -> i32 {
        match self.cur.clone().map(|o| o.body) {
            Some(Body::Move(m)) => {
                let orig = m.group.map(|gm| gm.orig).or(m.orig);
                match off {
                    4 => m.dest.x,
                    8 => m.dest.y,
                    0xc => m.angle.0,
                    0x44 => orig.map_or(-1, |p| p.x),
                    0x48 => orig.map_or(-1, |p| p.y),
                    _ => 0,
                }
            }
            Some(Body::Build(b) | Body::Repair(b)) => {
                let bd = &self.sim.buildings[b];
                match off {
                    8 => i32::from(bd.owner),
                    0xc => i32::from(bd.index),
                    _ => 0,
                }
            }
            _ => 0,
        }
    }

    fn record(&mut self, _slot: u32) -> i32 {
        0
    }

    fn flags4(&mut self, _slot: u32) -> i32 {
        match self.cur.clone() {
            Some(o) if o.has(flag::ACTION) => 4,
            _ => 0,
        }
    }

    fn left_ecx(&mut self) -> i32 {
        0
    }

    fn give_obj(&mut self) {
        if let Some(o) = self.cur.take() {
            self.sim.orders.patrols.give(&o.body);
        }
    }

    fn action_move_near(&mut self, a: [i32; 11]) {
        // `a[2]` (`+0x14` of a group move's record) has no field here.
        let kind = match a[6] {
            2 => MoveKind::AttackTo,
            3 => MoveKind::ExploreTo,
            4 => MoveKind::FleeTo,
            _ => MoveKind::MoveTo,
        };
        self.sim.group_action_move_to(
            &self.g,
            Pos { x: a[0], y: a[1] },
            QueuePos::Last,
            a[4] != 0,
            Angle(a[5]),
            kind,
            a[7] != 0,
        );
    }

    // Cases 6 and `0xd`: the copy names a slot, not a building — the case
    // passes the order's `ox` and `whom` and no uid, and
    // `action_swarm_around` asks only that the slot's object be alive
    // (`docs/AI.md` §215); this crate holds the pair as the building index
    // and re-looks it up by its owner and number.
    fn action_swarm_around(&mut self, a: [i32; 5]) {
        let Some(Body::Build(b) | Body::Repair(b)) = self.cur.clone().map(|o| o.body) else {
            return;
        };
        let bd = &self.sim.buildings[b];
        let Some(now) = self.sim.building_by_o(bd.owner, bd.index) else {
            return;
        };
        let body = if a[3] == crate::orders::index::REPAIR as i32 {
            Body::Repair(now)
        } else {
            Body::Build(now)
        };
        self.sim
            .group_action_swarm_around(&self.g, now, QueuePos::Last, body, a[4] != 0);
    }

    /// Case 7 (`:114`): `action_gather(this, +8, QUEUE_LAST)`, the camp's
    /// number alone, so the building is looked up among **the group's own
    /// player's** (item 5665, `docs/RECGAME.md` §267).
    fn action_gather(&mut self, _a: [i32; 2]) {
        let Some(Body::Gather(o)) = self.cur.as_ref().map(|o| &o.body) else {
            return;
        };
        let ox = self.sim.buildings[o.building].index;
        if let Some(b) = self.sim.building_by_o(self.g.who, ox) {
            self.sim.group_gather(&self.g, b, QueuePos::Last);
        }
    }

    fn action_board_ship(&mut self, _a: [i32; 2]) {
        unreachable!("this crate has no board order");
    }

    /// Case 10 (`finish_insert@0070e620:124`): `action_attack(this,
    /// +8, +0xc, +0x1c, QUEUE_LAST, 0)` off **the copy itself** — its
    /// `(ox, whom)` and its mandatory byte, never the leader's own target.
    /// A cleared pair (`whom` −1) is refused by `action_attack`'s
    /// `whom >= 0`. Item 5042: a transport barge's queued attack, copied
    /// by `disembark_squad`'s insert, sends its Bowmen at the building
    /// when the barge itself holds no target (`docs/RECGAME.md` §25.2).
    fn action_attack(&mut self, _a: [i32; 5]) {
        let Some(Body::Attack(a)) = self.cur.as_ref().map(|o| &o.body) else {
            return;
        };
        let Some(t) = a
            .target
            .and_then(|(ox, whom, _)| self.sim.object_holding(whom, ox))
        else {
            return;
        };
        self.sim
            .group_action_attack_slot(&self.g, t, a.mandatory, QueuePos::Last, 0);
    }

    /// Case 11 (`:130`): the copy's `ox` and `whom`, the host a swapped
    /// follow rides and not its leader (item 5665).
    fn action_follow(&mut self, _a: [i32; 3]) {
        if let Some(Body::Follow(f)) = self.cur.as_ref().map(|o| &o.body) {
            self.sim
                .group_action_follow(&self.g, Some(f.target), QueuePos::Last);
        }
    }

    fn action_guard(&mut self, _a: [i32; 4]) {
        if let Some(Body::Guard(gd)) = self.cur.as_ref().map(|o| &o.body) {
            self.sim
                .group_action_guard(&self.g, gd.target, QueuePos::Last, false);
        }
    }

    /// Case 14 (`:146`): **`action_spell` takes no queue**. The craft goes in
    /// at `QUEUE_NEW`, or in front for one that casts first, so it is given
    /// over the inserted order and not behind it (item 5665).
    fn action_spell(&mut self, _a: [i32; 5]) {
        if let Some(Body::Cast(c)) = self.cur.as_ref().map(|o| &o.body) {
            self.sim
                .group_action_spell(&self.g, c.spell, c.target, c.at);
        }
    }

    /// Case 15 (`finish_insert@0070e620:146`), which no copy reaches: a
    /// route's is null ([`copy_order`], item 5663).
    fn action_trade(&mut self, _a: [i32; 5]) {
        unreachable!("a route's copy is null");
    }

    fn action_form(&mut self, a: [i32; 5]) {
        // `a[3]` is the leftover `ecx` (parked 3372f): the listing never reads it.
        let mut v = crate::groups::form_view::SimActionForm::new(&mut *self.sim, &self.g);
        crate::groups::form_view::action_form_steps(&mut v, a[0], a[1], a[2], a[4]);
    }

    fn redo_patrol_order(&mut self, _a: [i32; 2]) {
        if let Some(Body::Patrol(p)) = self.cur.clone().map(|o| o.body) {
            self.sim.group_redo_patrol_order(&self.g, p);
        }
    }

    /// Case 23 (`:190`): the copy's own point (item 5516).
    fn action_attack_ground(&mut self, _a: [i32; 3]) {
        if let Some(Body::AttackGround(a)) = self.cur.as_ref().map(|o| &o.body) {
            self.sim
                .group_action_attack_ground(&self.g, a.at, QueuePos::Last);
        }
    }

    /// Case 26 (`:201`): `action_garrison(+8, +0xc, QUEUE_LAST, 0)`, the
    /// copy's `search` dropped (item 5665).
    fn action_garrison(&mut self, _a: [i32; 4]) {
        let Some(Body::Garrison { building, .. }) = self.cur.clone().map(|o| o.body) else {
            return;
        };
        let bd = &self.sim.buildings[building];
        if let Some(b) = self.sim.building_by_o(bd.owner, bd.index) {
            self.sim.group_action_garrison(&self.g, b, QueuePos::Last);
        }
    }
}

/// `reversing@0092cf20` — "is this angular difference a turn-around?"
///
/// Nine lines in the original and the engine's own name for the test three
/// separate mirror decisions share: `compute_form`'s toggle (§6.3),
/// `Unit::set_angle`'s (§4.1), and the inversion
/// `Unit::kill_current_order` applies to a dying order's own flag. The
/// compare is unsigned on the wrapped difference — `d < 0x40000000` is
/// false and `d < 0xc0000001` is true — so **both bounds are inclusive**:
/// exactly 90° reverses and so does exactly 270°.
pub fn reversing(d: Angle) -> bool {
    (0x4000_0000..=0xc000_0000).contains(&(d.0 as u32))
}

/// The persistent half of an army's one `GroupData` (`docs/GROUPS.md` §1).
///
/// Nothing in the simulation reads these — they are the record, kept so a
/// later `GROUPDATA` diff has something to compare — except [`Self::form`],
/// which `get_form` would read if the formation were modelled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroupState {
    /// `+0x10`: the formation index the last move applied, −1 none.
    pub form: i32,
    /// `+0x2c`: bumped by every action that issues orders.
    pub order_num: i32,
    /// `+0x18`, `+0x1c`: where the last move was ordered from.
    pub o: Pos,
    /// `+0x24`: the formation angle of the last move.
    pub o_angle: Angle,
    /// `+0x20`: `Form::compute`'s leftover distance.
    pub o_dist: i32,
    /// `+0x48`: the formation's mirror flag.
    pub facing: bool,
    /// `+0x14`: the frame membership last changed.
    pub stamp: i64,
    /// `+0x44`: how many slots `Form::compute` last laid out —
    /// `compute_dests` opens by writing the group's `num` here, so it is
    /// the membership *at the time of the last move* and `update_positions`
    /// walks this many, not `num`.
    pub form_num: i32,
    /// `+0x4c`, `+0x24c`: per member, its formation offset **quantised by
    /// the floor divide by 48** (`docs/GROUPS.md` §6.4).
    pub off: Vec<(i32, i32)>,
    /// `+0x44c`, `+0x64c`: `Group::update_positions`' rotation of them by
    /// the leader's heading — what `do_group_move` adds to the leader's
    /// position each frame.
    pub curr: Vec<Pos>,
    /// `+0x84c`: per member, the eighth-turn its slot faces off the
    /// formation's own bearing.
    pub angles: Vec<i8>,
    /// `+0x40`: **the speed cap `UnitData::get_speed` applies to a member
    /// with no action order** (`docs/GROUPS.md` §14). A one-pass-lagged
    /// minimum, not the leader's speed and not this pass's minimum: see
    /// [`Sim::group_leader_report_speed`] and [`Sim::group_report_speed`].
    /// Zero is "not set" and caps nothing.
    pub speed: i32,
    /// `+0x3c`: the accumulator the **next** pass's [`Self::speed`] comes
    /// from. The leader's step moves this into `speed` and restarts it at
    /// its own uncapped speed, and every follower that reports lower drives
    /// both down.
    pub new_speed: i32,
    /// `+0x4b`: cleared by the leader's own report every frame it steps, and
    /// set only by the forced-march arm below it
    /// ([`Sim::group_set_march`]). It gates whether a follower reports its
    /// speed at all.
    pub march: bool,
    /// **Which of its player's 64 pool slots this record is** —
    /// `GroupData::id − who·64`, the number every member's `UnitData +0x80`
    /// holds and the dump prints as `group` (`docs/GROUPS.md` §19).
    /// `None` for a seat that never took one. It is what
    /// [`Sim::groups_process`]'s cursor selects on, so an army and a
    /// pushed group are reset on the frames the original resets them.
    pub pool: Option<u8>,
    /// `+0x38`: the frame `Group::target_opportunity` last ran on this
    /// group, which it gates at fifteen frames. `Group::clear` zeroes it
    /// and `copy_group` is taken to leave the previous occupant's.
    pub opportunity: i64,
    /// `+0x8 army` written −1 by `Group::clear(-1)@00713e80`: the record
    /// no longer names its army, so `Army::remove_group@006f8b50` (which
    /// asks `group.army == army.id`) cannot take it off the army's list,
    /// and `Army::add_unit`'s join goes through it rather than pushing a
    /// fresh one ([`Sim::army_add_unit`], item 4000). `add_group` writes
    /// the link on every push, so a pushed or copied record starts linked.
    pub unlinked: bool,
    /// **The army `+0x8` still names while another army holds the
    /// record** (item 5157, `docs/RECGAME.md` §45): an unlinked army whose
    /// index holds another army's populated record counts it at its own
    /// `Army::normalize@006f9b50` and takes it
    /// ([`Sim::army_take_index_record`]); the record names the army it was
    /// taken from until a claim (`march_to_target`, `send_here`,
    /// `do_forming`) writes the taker's number. `None` when the holder is
    /// linked or the record reads −1. **On a [`crate::groups::group::Pushed`]
    /// seat**, the army a record `Army::init` took over still names (item
    /// 5229, `docs/RECGAME.md` §109).
    pub names: Option<i16>,
    /// `+0x4a who` **reads 0**: `Group::clear@00713e80` wrote it, and
    /// neither `copy_group` nor a `Group::add@00714350` has written the
    /// owner since. `add` writes `who` whenever its opening `get_num` reads
    /// 0 (`:22`), so a cleared record a member joins names its player
    /// again, and a prune that later empties it (`Group::normalize`, which
    /// writes no `who`) leaves the player there. Not the army link
    /// ([`Self::unlinked`]), which an `add` leaves at −1 (item 4988,
    /// `docs/RECGAME.md` §18.3): row 86's who=2 slot 4 (record 132) is
    /// emptied of `2/184` and takes `2/182` on 8936, and `2/182`'s prune on
    /// 8964 leaves run1958's `who` 2 beside `army` −1.
    pub who_zero: bool,
    /// `+0x34 role`: **`Group::find_role@007081f0`'s word** — zeroed, then,
    /// for a group of units (`buildings` clear), the OR of every member's
    /// type `role` (`UnitType +0x2c8`, [`crate::ai::ai_load::UnitCols::role`])
    /// that is still in use (`docs/GROUPS.md` §3.4). Its writers are
    /// `Group::add`'s OR of the joiner's (`714350:84`, seen on a seated slot
    /// in the ground attack's hand-off alone, `Sim::refill_pushed`),
    /// `find_role` — run by `Group::normalize@00711540` and by
    /// `Groups::process@006fa210` on the cursor's slot — and
    /// `Group::clear@00713e80`'s zero; `copy_group` leaves it, so a pushed
    /// group keeps its slot's last word until the slot's next normalize
    /// (item 4116: run 1562's slot 2, pushed on 90, still reads 0 on 91
    /// beside a Citizen's `0x40300`). Read by the checksum's groups line
    /// (`docs/CHECKSUM.md` §19) and by `Army::add_group`'s OR into the
    /// army's role, which this crate does not carry.
    pub role: u32,
    /// `+0x49 buildings`: **the byte, not the members** (item 4419).
    /// `copy_group` copies the stack group's, so a push of buildings sets
    /// it and a push of units clears it; `Group::clear@00713e80` zeroes it
    /// (the short at `+0x48`, with `facing`). `Group::normalize@00711540`
    /// and `get_num` drop a dead building and leave it, so a building
    /// group emptied by a prune is a record of `num` 0 with the byte still
    /// set: the 2017 sample's slot 193 on 927, the person's Lookout
    /// `3/2008` deleted on 915 (`docs/GROUPS.md` §4.3).
    pub buildings: bool,
}

impl GroupState {
    /// `Groups::copy_group@006fa690` of a fresh stack group into pool slot
    /// `pool`, whose record was `prev`: the stack group's own `(ox, oy)`,
    /// `o_dist`, `o_angle`, `speed` and offset arrays, `stamp = frame`, and
    /// everything else — `form`, `order_num`, `facing`, `form_num`,
    /// `new_speed`, `march`, `role` — the previous occupant's (§28, §30). The
    /// arrays are the stack group's `n` entries, each zeroed by its
    /// `Group::add` (`00714350:71–75`) and copied whole (`copy_group`'s
    /// `memcpy`s): run1555's pushes 66 and 67 on 642 print three zero
    /// slots each (item 4000).
    pub fn copied(prev: GroupState, pool: u8, frame: i64, n: usize) -> GroupState {
        GroupState {
            pool: Some(pool),
            stamp: frame,
            // The stack group's own: `Group::Group@007140c0`'s
            // `Group::clear(-1)@00713e80` zeroes `ox`/`oy` (`+0x18`,
            // `+0x1c`) and `Group::add` never writes them, so the copy is
            // (0, 0) — not the record default's (−1, −1). French East
            // Indies' come-out push on 10765 reads 0/0 on run630's 10766,
            // and the standing `group:73.ox/oy` on every French window
            // from 9772 (item 1457, `docs/GROUPS.md` §36.1).
            o: Pos::new(0, 0),
            o_dist: 0,
            o_angle: Angle(0),
            speed: 0,
            off: vec![(0, 0); n],
            curr: vec![Pos::new(0, 0); n],
            angles: vec![0; n],
            unlinked: false,
            // **`copy_group` leaves `+0x8 army`** (item 5337,
            // `docs/RECGAME.md` §180): it writes no army byte, so the number
            // a record kept (an army `Army::init` took over, item 5229) is
            // still the record's after a push copies into it, until
            // `Army::add_group` writes its own ([`Sim::army_add_unit`]
            // clears it there). Row 57's who=6 Corvette `6/68` is pushed
            // onto record 402 on 19683, which named army 14: run2524 prints
            // `army` 14 on 19684, where `None` printed −1.
            names: prev.names,
            who_zero: false,
            buildings: false,
            ..prev
        }
    } // twin of Groups::copy_group

    /// `Group::clear(-1)@00713e80` on a pool record, for the fields this
    /// record carries: `form −1`, `order_num`, `facing`, `form_num`,
    /// `new_speed`, `speed`, `march`, `(ox, oy)`, `o_dist` and `o_angle`
    /// zeroed, and `stamp = game->frame`. The pool index stays. It is what
    /// `Group::kill@00714110` runs when its list empties (`docs/GROUPS.md`
    /// §30), so the next `copy_group` into the slot inherits zeros, not the
    /// last occupant's counts.
    pub fn clear(&mut self, frame: i64) {
        *self = GroupState {
            o: Pos::new(0, 0),
            stamp: frame,
            pool: self.pool,
            unlinked: true,
            who_zero: true,
            ..GroupState::default()
        };
    }

    /// `Group::kill@00714110`'s tail on the member that empties a seated
    /// list: `Group::clear(-1)@00713e80` on the record itself. It sets
    /// `form` −1 and zeroes `ox`/`oy`, `o_dist`, `o_angle`, `order_num`,
    /// `think_frame`, both speeds, `form_num`, the march bit and
    /// **`facing`** (`+0x48`, a short with `buildings`), and stamps the
    /// frame. The slot arrays are `kill`'s own shift's, and the pool slot
    /// is the seat's, so both stand. Item 4000 (`docs/GOLDEN.md` §190):
    /// `Group::sort` kills a follower-first squad whole, so the mirror the
    /// move's layout reads a line later is 0 (run1555's slot 64 on 765:
    /// `form` −1, `facing` 0).
    pub fn emptied(&mut self, frame: i64) {
        self.form = -1;
        self.form_num = 0;
        self.o = Pos::new(0, 0);
        self.o_dist = 0;
        self.o_angle = Angle(0);
        self.order_num = 0;
        self.opportunity = 0;
        self.speed = 0;
        self.new_speed = 0;
        self.march = false;
        self.facing = false;
        self.unlinked = true;
        self.names = None;
        self.who_zero = true;
        self.role = 0;
        self.buildings = false;
        self.stamp = frame;
    }

    /// `Group::refresh_group_order@00713a50`'s middle third — **slide the
    /// whole table so that member `i` sits on the origin** (`docs/GROUPS.md`
    /// §6.8).
    ///
    /// This is the second thing that writes `off`, and until run31 nobody
    /// had looked for one: `compute_dests` puts the anchor at `(0, 0)`, and
    /// then, whenever the unit the group order names can no longer serve as
    /// the anchor, the member that notices re-origins the block onto
    /// **itself** and rewrites everyone's order. The subtraction is over the
    /// **quantised** offsets — the record's own numbers — and it runs over
    /// `form_num` entries, not `num`.
    pub fn reorigin(&mut self, i: usize) {
        let Some(&by) = self.off.get(i) else {
            return;
        };
        self.reorigin_by(by);
    }

    /// [`Self::reorigin`] by the slot the caller read — `refresh_group_order`
    /// reads it at the taker's own `form_id`, which need not be its place
    /// in the list once `normalize` has shifted the arrays.
    pub fn reorigin_by(&mut self, (dx, dy): (i32, i32)) {
        let n = (self.form_num.max(0) as usize).min(self.off.len());
        for slot in &mut self.off[..n] {
            slot.0 -= dx;
            slot.1 -= dy;
        }
    }
}

impl Default for GroupState {
    fn default() -> GroupState {
        GroupState {
            form: -1,
            // `Group::clear`'s own initialiser, and [`Sim::group_o`]
            // reads it as "this group has never moved" (§6.3): either
            // coordinate negative and `get_loc` hands back the leader's
            // position rather than the record's point.
            order_num: 0,
            o: Pos::new(-1, -1),
            o_angle: Angle(0),
            o_dist: 0,
            facing: false,
            stamp: 0,
            form_num: 0,
            off: Vec::new(),
            curr: Vec::new(),
            angles: Vec::new(),
            // `Group::clear@00713e80` zeroes both, and zero is what
            // `UnitData::get_speed`'s cap reads as "no cap".
            speed: 0,
            new_speed: 0,
            march: false,
            pool: None,
            opportunity: 0,
            unlinked: false,
            names: None,
            who_zero: false,
            role: 0,
            buildings: false,
        }
    }
}

/// An installed stack group — one slot of the original's `Groups` pool
/// (§3), which until item 465 this crate had exactly one of and kept no
/// record for.
///
/// The pool matters because a **pushed group outlives the army** its
/// members came from: Great Lakes' probe (`docs/ARMY.md` §12) pushes six
/// raiders out of army 1 on frame 8186 and the dump carries them on
/// `group 65` for the next two thousand frames, holding the
/// `GroupMoveOrder` that group issued. With the group gone the moment the
/// next `push_group` ran, `do_group_move` could not run on them at all
/// (`docs/ORDERS.md` §16).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pushed {
    /// `GroupData::who`.
    pub who: Player,
    /// `GroupData::list`, in join order.
    pub list: Vec<usize>,
    /// The record half, the same one an army carries.
    pub state: GroupState,
    /// A **building group**'s members, as indices into [`Sim::buildings`]
    /// (`GroupData::buildings`, `+0x49`): the AI scripts' `train_unit*`
    /// and `research_tech_with_cost` push the producing building before
    /// `Group::action_queue_up` (§28.4). Empty for a group of units.
    pub builds: Vec<usize>,
}

/// Where a group's record lives: an army's slot, or an entry of
/// [`Sim::pushed`] — [`Sim::seat_of`]'s answer for a unit's `+0x80`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat {
    /// The army of `who` in slot `.1`.
    Army(Player, usize),
    Pushed(usize),
}

/// One `Group` as an action sees it: the members, the owner, and which
/// seat holds its record — an army's (`GroupData::army`, the switch §6.5
/// turns on) or a pool slot's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub who: Player,
    /// `GroupData::army`, `None` for a group on the stack or a player's
    /// selection. The simulation only ever builds the first and the third.
    pub army: Option<usize>,
    /// The [`Pushed`] slot this group was installed in, if any. A group
    /// has at most one seat: `push_group` takes its members out of the
    /// army and out of any other slot, which is the original's
    /// `UnitData +0x80` pointing at one place.
    pub pushed: Option<usize>,
    /// A group on the stack that carries another's `id` ([`Scratch`]).
    /// `None` on every other.
    pub scratch: Option<Scratch>,
    /// `GroupData::list`, in join order.
    pub list: Vec<usize>,
}

/// The two words a stack group takes from the group it was split off
/// (`Group::action_air_patrol@007029d0`, item 5559): the rest of its
/// record is what `Group::clear@00713e80` leaves, zeroes and a `form` of
/// -1, and what a move writes on it is dropped with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scratch {
    /// `GroupData +0x4`.
    pub id: i32,
    /// `GroupData +0x48`.
    pub facing: bool,
}

impl Group {
    /// A group on the stack — `Group::clear(-1)` then `add` (§4.1).
    pub const fn stack(who: Player) -> Group {
        Group {
            who,
            army: None,
            pushed: None,
            scratch: None,
            list: Vec::new(),
        }
    }

    /// `GroupData::num`.
    pub fn num(&self) -> i32 {
        self.list.len() as i32
    }
}

/// `StanceTypes` — how many options a stance has (§8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StanceType {
    None,
    Combat,
    Worker,
    Caster,
    Packer,
}

impl StanceType {
    /// The option count the cycle wraps at.
    pub(super) const fn options(self) -> i32 {
        match self {
            StanceType::Combat => 6,
            StanceType::Worker => 4,
            StanceType::Caster | StanceType::Packer => 2,
            StanceType::None => 0,
        }
    }
}

/// The six combat stances, in the option order `action_stance` writes
/// (`docs/COMBAT.md`).
pub(super) const COMBAT_STANCES: [Stance; 6] = [
    Stance::Aggressive,
    Stance::Defensive,
    Stance::StandGround,
    Stance::Raid,
    Stance::Raze,
    Stance::HoldFire,
];

/// `add_group_move_order`'s `id` (`705f10`):
/// `(group.id + frame × 10) × 100 + group.order_num`, shared by every
/// member's order and the key `do_group_move` and `ungroup_move_order`
/// match on.
pub fn group_move_id(group_id: i32, frame: i64, order_num: i32) -> i64 {
    (i64::from(group_id) + frame * 10) * 100 + i64::from(order_num)
}

/// The combat stance an option byte `+0xb1` reads as —
/// `get_combat_stance`'s answer, `None` past the six options.
pub(crate) fn combat_stance_of(option: u8) -> Option<Stance> {
    COMBAT_STANCES.get(option as usize).copied()
}

/// The option index of a stance — `action_stance`'s `s`.
pub fn stance_option(s: Stance) -> i32 {
    COMBAT_STANCES
        .iter()
        .position(|&x| x == s)
        .expect("every Stance is in COMBAT_STANCES") as i32
}

/// `Groups::push_group@0070f9e0(who, g, force)`'s own steps (§3.2), the
/// callees answered by the caller: with `force == 0` a group of fewer than
/// two (`+0xc`, signed) is not installed — every member `in_use` is `seat`ed
/// at −1 and the answer is −1; else `slot` (`equals_group` against
/// `last_group[who]`, else `get_open_slot`, `copy_group` and the
/// `last_group` write) names the slot, and every member `in_use` whose
/// `+0x80` (`seat_of`) names another group (`>= 0`, `!=` the slot) is
/// `kill`ed from it (`(*old->vtbl+0x10)(o, who, 0, 0)`) before it is
/// `seat`ed at the slot. Answers the slot.
///
/// **The member walk re-reads `+0xc` after the slot** (`num_after`):
/// `equals_group@00708000:19`-`:20` ran `get_num` on the pushed group,
/// which on a stack group prunes its closed members (item 5431, the
/// ledger's A-12).
#[allow(clippy::too_many_arguments)]
pub(crate) fn push_group_steps<C: ?Sized>(
    cx: &mut C,
    n: i32,
    force: bool,
    mut in_use: impl FnMut(&mut C, usize) -> bool,
    mut slot: impl FnMut(&mut C) -> i32,
    mut seat_of: impl FnMut(&mut C, usize) -> i16,
    mut kill: impl FnMut(&mut C, i16, usize),
    mut seat: impl FnMut(&mut C, usize, i32),
    mut num_after: impl FnMut(&mut C) -> i32,
) -> i32 {
    if !force && n < 2 {
        for k in 0..n.max(0) as usize {
            if in_use(cx, k) {
                seat(cx, k, -1);
            }
        }
        return -1;
    }
    let s = slot(cx);
    for k in 0..num_after(cx).max(0) as usize {
        if in_use(cx, k) {
            let old = seat_of(cx, k);
            if old >= 0 && i32::from(old) != s {
                kill(cx, old, k);
            }
            seat(cx, k, s);
        }
    }
    s
}
