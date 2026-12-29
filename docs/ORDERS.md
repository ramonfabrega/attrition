# Orders

How a unit is told what to do, what it keeps while it does it, and how one
frame of "doing it" runs. The eleventh mechanic, and the one every earlier
mechanic was secretly waiting for: movement's `move_step` is called from a
move order, the construction clock from a build order, `fight` from an attack
order, the gatherer count from a gather order — and until now the simulation
reached each of them through a stub (`Job`, `movement.dest`, `combat.target`)
rather than through the thing the original has, which is a **per-unit order
list** with three enqueue modes, one order stepped per frame, and a lifecycle
every mechanic above hangs off.

**Scope.** The `UnitOrder` hierarchy and the 27 live order kinds; the order
list, its orientation, the three `QueuePos` modes, adding, killing, clearing;
where in the unit's frame the current order is stepped and what an idle unit
does instead; the move order end to end — the destination snap, the path
stack, the planning decision tree, the two arrival tests, the facing on
arrival, the straight-line verifier — with the pathfinder as a named seam; the
build, repair and garrison orders and how a builder gets to its site; the
gather order — a registration on the building, the walk, the farm and the
wood/ore choreography; the attack order and the part of `fight` that manages
it; the guard, follow, patrol and attack-move orders; the group move and what
a multi-unit right-click produces; the start of a game — what exists at frame
0 and which orders the starting units carry; the spatial queries every walk
ends in; what the gamelog writes for all of it.

**Not in it.** `PathFinder` itself (`astar_path` and the three grids — the next
mechanic; §4.6 gives its interface and what a stand-in gets wrong); the
formation geometry (`Form::compute`); the AI that issues orders (`Leader::
plan_strategy`, `Group::action_*` as the AI's callers — phase 5); transports,
boarding and the civilian-transport request (`BoardOrder`, `AwaitBoardOrder`,
`think_civilian_transport`, surveyed only); casting, trade routes, strafing,
air patrols and the special-animation order (named, not read); the unit's body
(`Guy::move`, `docs/MOVEMENT.md`); the construction clock, the garrison gates
and the attack step themselves (`docs/CITIES.md`, `docs/COMBAT.md`).

**How this was established.** Symbol names, struct layouts and field
offsets from `game/sbl/rise.pdb`; behaviour from the decompile export under
`~/ghidra-projects/decomp` (`tools/ghidra/`). Seven readers took one
sub-area each and read their functions in full; four claims were settled in
the PE bytes or the listing (`get_starting_citizens`' jump table,
`add_move_order`'s register-passed `find_angle` arguments, the `QueuePos`
values in `add_move_facing_order`, and `MoveOrder::log_data`'s twenty keys,
which also settle the `this[-1]` offset shift, §1.1), and two real gamelogs
at `UNITS=3` confirmed the list orientation, the log format, the citizen's
first moving frame and a 327-frame build trace. **The function-by-function
inventory of what each reader read is in `docs/JOURNAL.md`, 2026-08-29.**
Nothing is transcribed; see `docs/DECISIONS.md` entry 7.

**Status.** First reading, implementation, blind second reading and all
seven adjudications are landed: the verdicts and the counts are in
`docs/audit/2026-08-21-orders.md`, the story and the reports' location in
`docs/JOURNAL.md` (2026-08-21). What the implementation leaves as inputs
is §13.

**Confidence.** High for the structures, the list's orientation and the three
enqueue modes, the dispatch and its place in the frame, `do_move`'s planning
tree and both arrival rules, `find_path`'s contract, `do_build`/`do_repair`/
`do_garrison`'s decision trees, the gather registration and `num_gatherers`'
three terms, `do_gather`'s branches and the non-flat machine's timers,
`do_attack`'s five branches and what `fight` writes to the order, the
`CommandPackage` entry and the group-vs-plain predicate, the start-of-game
sequence and the id scheme, and the log format — and, after the second
reading, the `OrderIndex` values (the PDB enum), `check_build_order`'s cursor
walk (the listing), and `flags & 4`'s meaning. Medium for the collision
branches of `do_move` and `resolve_unit_collision` (read once, summarised),
`go_around_building`'s geometry (**raised to high 2026-08-26**: §4.6.1 was
re-derived and pinned against the original's own path stack),
`think`'s cadence table (several bodies
lost), the group speed's effect on the leader, `Leader::produce_building`'s
scoring (read in shape — take the starting sites from the dump, do not
reimplement). Low for the semantics of `UnitOrder::flags` bits
`0x8/0x10` beyond their writers, and the `0x28b` cast block in `work`
(not credible as decompiled).

**What it changed elsewhere.** `docs/COMBAT.md` §10 calls `GameAccess::rnd` "a
second, unsynchronised stream"; it is `Random::get(game_random, 0, 0xffff) % n`
— the sync stream (§6.4). `docs/CITIES.md` §6.5's "`go_inside` clears a
squad's orders on entering a building" is the *transport* case: the clear is
gated on the container being a unit (§5.8). `docs/DATALAYER.md`'s "citizens
walk to the pre-placed sites" is right and its mechanism is not a build
order: the sites are complete at frame 0 and the citizens carry gather orders
(§9). `docs/DATALAYER.md`'s block-nesting rule mis-files `ox/whom/uid` under
`UNITORDER` (§11). `docs/ORACLE.md`'s open "order stream" item closes:
`COMMANDMANAGER=1` logs every click (§8.1, §11.3). `docs/MOVEMENT.md`'s open
question on the facing a walking unit logs is flagged, not changed (§4.5).

---

## 1. The order system

### 1.1 `UnitOrder`, and the virtual base every order shares

`UnitOrder` (`types.txt:19204`, size 8) is `{ +0 vptr, +4 char flags }` and
nothing else. **Every concrete order derives from it virtually**; MSVC lays a
derived order out as `vbptr`, its own fields, a 4-byte `vtordisp`, then the
`UnitOrder` sub-object at the tail. Two consequences, both traps:

- `types.txt` lists an unnamed 0xc-byte tail on every order struct that is
  *not* a field (`TargetOrder +0x14..+0x1f` is the vtordisp, the base's vptr
  and `flags`).
- Methods compiled with `this` at the virtual-base sub-object
  (`MoveOrder::*`, `GatherOrder::log_data`/`clear`, `TargetOrder::*`) print
  every field in the export as `this[-1].<wrong name>`: a `MoveOrder` field
  printed as `this[-1].X` is the real field at `offset(X) − 8`; a
  `GatherOrder::log_data` field is shifted by two. The log keys read back
  from the PE settle the real order (§11). Calibrate on `TargetOrder::
  log_data@0047f3a0`: `this[-1].whom + 4` is the vbptr dereference, so
  `this = A + 0x18` and `this[-1].uid` is really `ox`.

The hierarchy, from the constructors (each writes `…::vftable_for_…` or calls
its base by name):

```
UnitOrder                                  (virtual base of everything; {vptr, flags})
├─ TargetOrder      {+0x8 ox, +0xc whom, +0x10 uid}                           size 0x20
│  ├─ AttackOrder   {+0x14 def_x, +0x18 def_y, +0x1c mandatory, +0x1d defensive,
│  │                 +0x1e in_range, +0x1f ever_in_range, +0x20 new_ord}       size 0x30
│  │  ├─ StrafeOrder        : AttackOrder, AirOrder                            size 0x54
│  │  └─ GroupAttackOrder   : AttackOrder, GroupOrder  — never constructed (§7.9)
│  ├─ GuardOrder    {+0x14 dx, +0x18 dy, +0x1c guard_x, +0x20 guard_y, +0x24 idle, +0x28 retry}
│  ├─ FollowOrder   {+0x14 oxx, +0x18 whose, +0x1c uid2}
│  ├─ GatherOrder   {+0x14 tx, +0x18 ty, +0x1c build_type, +0x20 wait, +0x24 goto_build,
│  │                 +0x25 non_flat_gather, +0x26 dist_mod, +0x27 been_there}  size 0x34
│  ├─ TradeOrder    {+0x14 oxx, +0x18 whose, +0x1c started, +0x20 loaded, +0x24 uid2}
│  ├─ BuildOrder, RepairOrder, BoardOrder, AwaitBoardOrder  (no fields of their own)
│  ├─ GarrisonOrder {+0x14 search}                                             size 0x24
│  └─ CastOrder     {+0x14 x, +0x18 y, +0x1c paid, +0x20 spell}
├─ MoveOrder        {+0x4 x, +0x8 y, +0xc angle, +0x10 dest, +0x14 tolerance, +0x18 pause,
│                    +0x1c retry, +0x20 attempts, +0x24 timer, +0x28 facing, +0x2c dest_x,
│                    +0x30 dest_y, +0x34 last_x, +0x38 last_y, +0x3c coll_x, +0x40 coll_y,
│                    +0x44 orig_x, +0x48 orig_y, +0x4c off_x, +0x4e off_y (shorts)}  size 0x5c
│  ├─ AttackToOrder, FleeToOrder, ExploreToOrder  (no fields of their own)
│  ├─ FormOrder     {+0x50 newform, +0x54 delay}
│  └─ GroupMoveOrder : MoveOrder, GroupOrder {+0x54 oxx, +0x58 whose, +0x5c id,
│                      +0x60 form_id, +0x64 group_angle, +0x68 in_group}      size 0x78
│     └─ GroupAttackToOrder : GroupMoveOrder
├─ PatrolOrder      {+0x4 x_pos, +0x20 y_pos (SimpleArray<Coord>), +0x3c waypoint}
│  └─ GroupPatrolOrder : PatrolOrder, GroupOrder
├─ AttackGroundOrder {+0x4 att_x, +0x8 att_y, +0xc accuracy, +0x10 attack_unit}
├─ GroupOrder       {+0x4 oxx, +0x8 whose, +0xc id, +0x10 form_id, +0x14 group_angle}
├─ AirOrder         {+0x4 oxx, +0x8 whose, +0xc cruising_alt, +0x10 sharp_turn, +0x14 old, +0x18 returning}
└─ ThinkOrder       (the base and nothing else)
```

Constructor defaults that matter: `TargetOrder` `ox = whom = −1`, `uid =
0xffff`; `AttackOrder` everything 0 except `def_x = def_y = −1` and
**`new_ord = 1`**; `MoveOrder` everything 0 except `facing = −1`;
`GatherOrder` `goto_build = 1`, the rest 0/−1; `GarrisonOrder` `search = 0`
(its `clear` writes −1, but every adder writes the field). `clear()` (vslot
`+0x4`) is the constructor's twin — `OrdersMemManager::get_obj` calls it on
every recycled order. (An earlier draft claimed `MoveOrder::clear` was an
exception that left `orig_x/orig_y` alone; the second reading found the
constructor does not write them either — `clear` and
`MoveOrder::MoveOrder@00488a10` write the identical 18 slots. R1.)

**The vtable** (`UnitOrder::vftable @ 00b474f0`, 74 slots): `+0x4 clear`,
`+0x8 walk_data`, `+0xc log_data`, **`+0x10 get_type() → OrderIndex`** (pure
in the base — there is *no per-frame virtual*; the step is `Unit::do_job`'s
switch, §2.3), `+0x14 is_move`, `+0x18 is_attack`, `+0x1c is_move_attack` (=
the previous two or-ed), `+0x20 is_targeted`, `+0x24 is_pathed` (`flags & 1`),
`+0x28 is_fleeing` (`flags & 2`), `+0x2c is_group`, `+0x30 is_air`, `+0x34
is_patrol`, `+0x38 print_details`, then the down-casts in two banks. The
first bank is the **`update_*_order`** set (non-`const`): `+0x3c
update_target_order`, `+0x40 update_move_order`, `+0x44/+0x48/+0x4c`
attack-to/explore-to/flee-to, `+0x50 update_attack_order`, … `+0x60 build`,
`+0x6c gather`, `+0x70 repair`, `+0xac garrison`, `+0xb0 think`. The second
bank, `+0xb4`–`+0x124`, is the **`get_*_order`** `const` twins (`+0xb8 move`,
`+0xe4 gather`, `+0xcc attack`). The twins are *not* uniformly `+0x78` apart:
the `get_*` bank declares `patrol` (`+0xc8`) before `attack` (`+0xcc`) where
the `update_*` bank has `attack` (`+0x50`) before `patrol` (`+0x5c`), so
attack's twin is `+0x7c` higher and patrol's `+0x6c` — settled from the PDB's
own `UnitOrder` field list (`LF_FIELDLIST 0x1A0D7`, each `LF_ONEMETHOD`
carrying its `vftable offset`; audit R1-14, third pass 2026-08-23). Every
`get_*_order`/`update_*_order` returns the order's own address, which is
why consumers read `ox/whom/uid` at `+8/+0xc/+0x10` of whatever came back. A
slot that prints as `Window::get_button` is the COMDAT fold of `return 0`,
and a slot that prints another class's method (`StrafeOrder::is_air` at a
`MoveOrder` `+0x14`) is the fold of `return 1`.

### 1.2 `OrderIndex` — the 27 live kinds

**The enum is in the PDB** — `llvm-pdbutil dump --types
--type-index=0x1E22 game/sbl/rise.pdb` enumerates all 28 values outright
(`QueuePos` is `0x216F`). The table below was originally rebuilt from three
places that agree — the `switch` in `OrdersMemManager::get_new_order@00730550`
(case number → constructor and `malloc` size), every class's `get_type` body,
and the names Ghidra prints for the `OrderIndex` comparisons in
`Unit::work`/`do_job` — and pinned by the dump (`type 1` precedes every
`MOVEORDER`, `3` every `EXPLORETOORDER`, `6` every `BUILDORDER`, `7` every
`GATHERORDER`); **the second reading then found the enum itself and every
value matched** (`docs/audit/2026-08-21-orders.md` R1). The pool
`OrdersMemManager::order_lists` is `SafeRecycler<UnitOrder>[28]`, one per
value.

| value | name | class | size |
|---|---|---|---|
| 0 | `NONE` | — | `do_job` → `do_idle`; `close_orders` stops on it |
| 1 | `MOVE_TO` | `MoveOrder` | 0x5c |
| 2 | `ATTACK_TO` | `AttackToOrder` | 0x5c |
| 3 | `EXPLORE_TO` | `ExploreToOrder` | 0x5c |
| 4 | `FLEE_TO` | `FleeToOrder` | 0x5c |
| 5 | (`PATROL`) | `PatrolOrder` exists, **never constructed**: `get_new_order` has no case 5, `do_job` none, `add_patrol_order` asks for `GROUP_PATROL` | — |
| 6 | `BUILD_AT` | `BuildOrder` | 0x20 |
| 7 | `GATHER` | `GatherOrder` | 0x34 |
| 8 | `BOARD_SHIP` | `BoardOrder` | 0x20 |
| 9 | `AWAIT_BOARD` | `AwaitBoardOrder` | 0x20 |
| 10 | `ATTACK` | `AttackOrder` | 0x30 |
| 11 | `FOLLOW` | `FollowOrder` | 0x2c |
| 12 | `GUARD` | `GuardOrder` | 0x38 |
| 13 | `REPAIR` | `RepairOrder` | 0x20 |
| 14 | `CAST_SPELL` | `CastOrder` | 0x30 |
| 15 | `TRADE_ROUTE` | `TradeOrder` | 0x34 |
| 16 | `STRAFE` | `StrafeOrder` | 0x54 |
| 17 | `AIR_PATROL` | `AirPatrolOrder` | 0x68 |
| 18 | `CHANGE_FORM` | `FormOrder` | 0x64 |
| 19 | `GROUP_MOVE` | `GroupMoveOrder` | 0x78 |
| 20 | `GROUP_ATTACK` | `GroupAttackOrder` — never constructed (§7.9) | 0x54 |
| 21 | `GROUP_ATTACK_TO` | `GroupAttackToOrder` | 0x78 |
| 22 | `GROUP_PATROL` | `GroupPatrolOrder` | 0x64 |
| 23 | `ATTACK_GROUND` | `AttackGroundOrder` | 0x20 |
| 24 | `AIR_ATTACK_GROUND` | `AirAttackGroundOrder` | 0x48 |
| 25 | `SPECIAL_ANIM` | `SpecialAnimOrder` | 0x2c |
| 26 | `GARRISON` | `GarrisonOrder` | 0x24 |
| 27 | `THINK` | `ThinkOrder` | 8 |

The **move family** — what `kill_current_order`, `work`, `repath` and
`resolve_unit_collision` treat together — is `{1, 2, 3, 4, 18, 19, 21}`: the
classes with a `MoveOrder` base. `NONE = 0`, `PATROL = 5` and
`NUM_UNIT_ORDERS = 28` are the enum's own names; `ATTACK_TO = 2` and
`FLEE_TO = 4` are pinned by it, and corroborated three further ways —
`UnitData::is_fleeing@0046efa0` tests `get_type() == 4`,
`add_move_facing_order@005e55c0:66` maps its kind argument 2 →
`get_obj(ATTACK_TO)` and 3 → `get_obj(EXPLORE_TO)`, and the `get_new_order`
jump table. **No behavioural check is needed** (second reading, R1).
`crates/sim` does not have one class per value; which values it can produce,
and the ones a dump can hold that it cannot, are §1.7.

### 1.3 `UnitOrder::flags`

One byte. From its writers and readers:

| bit | meaning | evidence |
|---|---|---|
| `0x01` | **pathed** — "the top segment of the unit's path stack is this move's" | `MoveOrder::is_pathed`; set by `do_move` after planning, cleared on the final waypoint; `add_move_facing_order` takes it from its 5th argument (`Group::action_move_near` passes 1, `check_target_path` 0); `kill_current_order` pops the path segment only if `is_move && is_pathed` |
| `0x02` | **dead** — nothing writes it | `MoveOrder::is_fleeing@004889a0` really is `flags & 2`, but **no code in the image writes the bit** and nothing calls vslot `+0x28`. The live predicate is `UnitData::is_fleeing@0046efa0` = `order_type() == FLEE_TO`, read by `PathFinder::calc_cost` and `Unit::target_opportunity`. Two adjudicators reached this independently (R1, R2); R2 adds that the only `or byte ptr [reg+4], 0x2` sites in the image are in `Ammo::init*` |
| `0x04` | **the action bit** — this order is an intent, not a transit leg | `UnitData::get_action@00608450` / `Unit::update_action@0060a870` walk past a move order *only if it lacks this bit* (§3.3); set from the last argument of every `add_*_order` — `CommandPackage::process_move_to` passes 1 for every player move, `Group::action_attack` 1 for every player attack, `add_think_order`/`add_spec_anim_order`/`add_guard_order`/`add_follow_order`/`add_patrol_order` set it unconditionally, while the engine's own inserted transit moves (`fight`'s chase, `do_gather`'s walk, `do_guard`, `do_follow`, `go_to`) pass 0; `Unit::work` lets a recharging melee unit step only an order carrying it, and clears `unit_masks & 0x100` on one; `do_repair` repairs a building under attack only under one. The dump: the AI's opening `BUILDORDER` has `flags 4`, the starting citizens' Setup `GATHERORDER` `flags 0`, the gather step's inserted `MOVEORDER` `0` then `1` |
| `0x08` | a DEFENSIVE unit's "this move is my post" | set by `fight` on the move that sends a DEFENSIVE unit back; `UnitData::find_def_pos` reads it (§7.2) |
| `0x10` | an attack order's "re-target requested" | toggled by `fight` when the chase cell it chose is not the unit's own; read on entry as "bad target" → `find_new_target` (§7.2) |
| `0x20` | `MoveToCommand.disembark` → `add_move_facing_order`'s 11th argument | **Two** readers, not one: `move_step@005faf30:333, :387` (the flyer branch — carrying passengers, it unloads them on the final waypoint and kills the order) **and** `PathFinder::astar_path@00683770:447`. ~~Not modelled~~ Set and read by the path since item 5744 (`docs/RECGAME.md` §115); the flyer branch is not carried |
| `0x80` | an attack-ground order has fired | cleared by `add_attack_order`/`add_attack_ground_order`, set by `do_attack_ground` |

The three first readers named `0x04` three ways — "forced", "automatic/
engine-inserted", "explicit player action" — from three sets of callers.
The mechanics are one: the bit makes the order *the action* in
`get_action`'s walk, and it is carried by orders issued as intents (a player's
click, the AI's `Group::action_*`, a think) and absent from the transit legs
the engine inserts in front of them.

**Second reading (R1) — this reading confirmed, by a reader nobody had
cited.** `Group::set_up_insert@0070e520:25` is the cleanest statement of the
bit's meaning in the whole image: a group insert copies **only** the orders
that carry it. `Unit::land_plane@005e9950:69` is a clearer. The blind reader
arrived at "explicitly ordered" from `do_repair`'s under-attack abandon,
which is the same claim from the other end. Bit `0x80`'s setter is
`do_attack_ground@005f1410:204`; ~~a **reader** for it is still missing~~
its reader is the same function's recharging arm: a set bit holds the
unit still through the reload (§26, item 621).

### 1.4 The list — `OrderList` at `UnitData+0xc8`

`OrderList : LinkListBase<UnitOrder*, uchar, RecycledOrderNode>` (size 0x1c):
`+0xc8` vptr, `+0xcc current_data`, `+0xd0 current_metric`, `+0xd4
current_node`, `+0xd8 length`, `+0xdc head_node`, `+0xe0 ordered` (zeroed,
never otherwise written). `Unit` has no fields of its own (`Unit` and
`UnitData` are both 0x158), so every `field_0xcc..0xdc` the decompiler prints
on a `Unit*` is one of these. Nodes are `RecycledOrderNode {next, prev, data,
metric}` from a global recycler; `metric` is written 0 on `add`, logged,
serialised, and never read.

**The list is a circular doubly-linked ring whose `head_node` is the newest
order and whose current order is `head->prev`, the oldest.**
`LinkListBase::add@0046d5a0` splices the new node before `head` and makes it
`head`; every accessor (`Unit::update_order@006179d0`, `UnitData::get_order`,
`order_type`, `get_action`, `update_action`, `work`, `kill_current_order`,
`close_orders`) first sets `current_node = head->prev`. `remove_current@
0046d620` unlinks the cursor's node, advances the cursor to `next`, and if the
removed node was `head`, `head = head->next`. (One clause so a
re-implementation does not have to re-derive it: the cursor is left on
`head_node`, **not** on the successor, and every caller re-runs the tail
positioning before reading again. R1.) `length` is what `do_move`/
`move_step` test as "this move is the only order" (`== 1`).

So in execution order the queue is `head->prev, head->prev->prev, …, head`;
`add` appends to the *back* of the queue; and the front is rotated by moving
`head` one step along `next`.

## 1.5 `QueuePos` — the three enqueue modes

Values settled in the listing of `Unit::add_move_facing_order@005e55c0`
(`cmp eax,2 / jne` guards the clearing path; the decompile prints that clear
as unconditional and cannot be right), names from the decompile, the UI
mapping from `Options::picked_spot@00721c40`:

| value | name | UI | effect |
|---|---|---|---|
| 0 | `QUEUE_FIRST` | ctrl-click | `add`, then **`head = head->next`** — the new order is now `head->prev`, the current one; the old current resumes when it is killed. (`add_think_order` does this unconditionally, ignoring its argument.) |
| 1 | `QUEUE_LAST` | shift-click | `add` — runs after everything queued |
| 2 | `QUEUE_NEW` | plain click | `unit_masks &= ~0x4000000; path.length = 0; close_orders(0); clear_partial_path(); update_action();` then `add` — everything is killed, oldest first, with each kind's teardown (§3.2), and the new order is alone |

The engine's own inserted orders use `QUEUE_FIRST` almost everywhere (22 of
the 25 `add_move_order` call sites) — a transit leg in front of the intent —
and `QUEUE_NEW` where it means to replace the intent. `QUEUE_LAST` is the
player's shift-click, `come_out`'s rally orders and `find_gather_spot`'s.
`Group::action_swarm_around` and `action_move_near` implement `QUEUE_FIRST`
for a *group* differently: detach the list (`set_up_insert`), `action_halt`,
recurse with `QUEUE_NEW`, re-append the old list (`finish_insert`) — the new
orders go in front of everything that was queued.

## 1.6 The pool — `OrdersMemManager`

One global, `ordmgr`, 28 `SafeRecycler<UnitOrder>`, each a clean and a dirty
stack. `get_obj(kind)@00730ac0` pops the kind's clean pool (calling `clear()`)
or `get_new_order`s; every `add_*_order` starts here. `give_obj@00730bb0`
clears and pushes on the dirty pool; `kill_current_order` ends here.
`cycle@00730e20` moves dirty to clean **once a frame, from `Game::do_frame`
after `frame++`** — an order freed this frame is reusable next frame, never
this one. `init` pre-allocates 30 of each. An allocation detail with one
observable: an order's fields are whatever `clear()` leaves, which is why
every `clear` was read beside its constructor.

---

## 1.7 The two kind spaces — the original's and this crate's (2026-09-06)

`OrderIndex` is a **class** identity: `get_type()` is a vslot every order
class overrides with a constant, so the value names which of the 28 classes
the object is. `crates/sim` does not have 28 order types — it has ten
`Body` variants and a `MoveKind` — so `Order::index()` is a *function* of the
crate's state rather than a stored tag, and the two spaces only agree if that
function is written to answer what `get_type()` would.

The crate can produce fourteen of the values. For twelve of them the mapping
is the identity; the other two are the whole of the difference, and they hid
a comparison defect for as long as the comparison existed (item 237):

| the original | this crate | evidence |
|---|---|---|
| `MoveOrder`, `get_type` → `MOVE_TO` (1) | `Body::Move`, `MoveKind::MoveTo`, `group: None` | §1.2 |
| `AttackToOrder` → `ATTACK_TO` (2) | …`MoveKind::AttackTo`, `group: None` | §1.2 |
| `GroupMoveOrder` → `GROUP_MOVE` (**19**) | …`MoveKind::MoveTo`, `group: Some` | `GroupMoveOrder::get_type@00485a10` |
| `GroupAttackToOrder` → `GROUP_ATTACK_TO` (**21**) | …`MoveKind::AttackTo`, `group: Some` | `GroupAttackToOrder::get_type@004825b0` |

A grouped move is a **different class** in the original, not a move with a
group beside it: `Group::action_move_near` asks the pool for a
`GroupMoveOrder`/`GroupAttackToOrder`, and `ungroup_move_order@005fd140`
swaps the object for a plain `MoveOrder`/`AttackToOrder` — which is why the
dump's block header changes on the ungroup frame and its `type` line with it
(run76, frame 6861: `GROUPATTACKTOORDER` → `ATTACKTOORDER`, `21` → `2`).
`Option<GroupMove>` is this crate's stand-in for that class, so
`Order::index()` reads it, and only there. There is no grouped explore or
flee: `action_move_near`'s own gate is `MOVE_TO`/`ATTACK_TO`.

**What follows for a caller.** A predicate over "is this a move" must be over
the **family** — `{1, 2, 3, 4, 18, 19, 21}`, `index::is_move_family` — and
never over the four plain kinds, because a grouped move now answers 19/21
where it used to answer 1/2 by accident. The four sites that were the four:
`Unit::resolve_unit_collision@005f9d30:261` and `:381` (both list all seven),
`detect_unit_collision@00617060:366` (the gated seven of §4.3's soft
collision), and `UnitData::get_action@00608450`, whose walk is `is_move() &&
!(flags & 4)`, **or** `get_type() == CHANGE_FORM` whatever the flags.

**What the crate cannot spell.** `index::is_modelled` is the domain of
`Order::index()`: `{0, 1, 2, 3, 4, 6, 7, 10, 12, 13, 14, 15, 19, 21, 23, 26,
27}`. Everything else in §1.2's table is an order the simulation has no
representation for, and the fifty captures the suite reads hold exactly two
of them — ~~`GUARDORDER` (12; run17's 2,987 and run80's 280)~~, spelt
since item 567 as `Body::Guard` (§24), and
~~`ATTACKGROUNDORDER` (23; run44's 94)~~, spelt since item 621 as
`Body::AttackGround` (§26; run44's 94 and run146's 83). `FORMORDER` (18) is in none. It is
the one that also matters *inside* a predicate, because it is in the move
family: every `is_move_family` test here is six-sevenths of the original's.
`crate::diff`'s comparison answers an unmodelled kind with its own row
(`OrderMismatch::Unspellable`) rather than a `Kind`, so a tally can tell a
hole in the crate from a disagreement about the state; both score.

**Coverage.** Diff-backed: the four rows of the table above, on every order
of every unit of every frame of **run76** — `OrderMismatch::Kind` compares
`Order::index()` against the dump's `type`, and since 2026-09-06 the two are
the same quantity. The `GROUPORDER` row beneath it (`oxx`, `whose`, `id`,
`form_id`, `group_angle`, `in_group`) is diffed on the same frames; five of
the six agree on all 630 grouped unit-frames and `id` is the stand-in of
`crate::sim::group_id`, reported and not scored. run76 is the **only**
capture whose grouped orders reach the comparison: run79 carries 453 more
`GROUPATTACKTOORDER` records and run31 945 `GroupMoveOrder` ones, and
neither is run through the order differ yet. Reading-only: that no *other* class's `get_type` disagrees with
§1.2's table — **twenty** of the twenty-seven classes have a `get_type`
body in the export and every one returns §1.2's value; the seven the
compiler folded onto other slots (`MoveOrder`, `AttackToOrder`,
`ExploreToOrder`, `BoardOrder`, `PatrolOrder`, `StrafeOrder`,
`AirAttackGroundOrder`) rest on §1.2's own three-way agreement. The dump
states the kind **twice** — the block's name and the `type` line beside it —
and `OrderMismatch::Header` now compares those two against each other, which
is what catches the positional pairing sliding.

---

## 2. The unit's frame, and the step

### 2.1 `Game::do_frame@00591ef0`

In order: `GameLog::begin_frame` (the `[Start Frame]` dump at the current
`frame`); player speed; the scenario script (the general-powers half only
from frame 1); **`Leaders::process_all`** (income first —
`docs/ECONOMY.md`); **`NetDaemon::process_all`** (the command stream is
applied here, before any object moves); the rush-rule message;
`NetDaemon::process_all` **twice**; **`Leaders::strategy_all`** (the AI,
unless `semaphore[1] & 8`); `GameDaemon::process_all` (halves `repaths`,
§4.6); `Armies::process_all`; `NetDaemon::process_all` again;
**`Objects::process_all`** (every unit's order step, `move_step`, `fight`,
attrition, the building clocks); `Objects::inc_time`;
`GraphicEvents::process`; `NetDaemon::process_all` a fifth time;
`Leaders::end_process_all`; `Achieve::capture_data`;
`Leader::process_event_frame`; **`frame = frame + 1`**;
`OrdersMemManager::cycle`; `Roads::scan_and_kill_stray_roads`; `frame %
15 == 0 → tick++`; the auto-save (`frame != 0`); **`GameLog::end_frame`**
(the `[End Frame]` dump).

**Second reading (`docs/audit/2026-08-21-orders.md`, F1, F3).** The first
`NetDaemon::process_all` is **before** the rush-rule message, not after, and
there are **five** calls in the frame, not two — the points at which a click
or an AI `Group::action_*` reaches a unit. The only `frame == 0` branches in
`do_frame` itself are the general-powers script and the auto-save.

`Objects::process_all@0065dce0` walks players in the order `(frame + i) % 10`
for `i = 0..9` — **the player processed first rotates with the frame** — and
within a player the unit array in index order, then buildings (`≥ 2000`),
then walls (`≥ 3000`); dead objects only have `hold_frames` decremented.

**Frame numbering in the gamelog.** `GameLog::check_accept@009309a0` opens a
`FRAME n` block with `game->frame`, and `end_frame` runs *after* the
increment. So the `[Start Game]` dump is the state after `Setup::build_game`
and before any `do_frame` (frame 0), and **`FRAME n` under `[End Frame]` is
the state after n passes of `do_frame`**, the n-th pass having run with
`game->frame == n − 1`.

### 2.2 `Unit::process@00610bc0` — where the order is stepped

Per alive unit, in order, with the gates:

1. Countdowns: `recharging`, `full`, `waiting`, `healing` each decrement if
   non-zero.
2. The decoy / caster / aircraft upkeep (a decoy's `suffer_attrition(frame % 7
   == 0)` — `docs/ATTRITION.md`'s second entry; aircraft fuel and heal; a
   caster's spells and mana).
3. A carrier unit's own training queue.
4. `process_healing` — unconditionally.
5. **If not inside anything** (`inside_up < 0`): every 16 frames phased by `o`
   `process_cloak`; every 32 frames `process_attrition`; if `attrition != 0`
   and `(frame + o) % attrition == 0`, `process_supply` or `suffer_attrition(1)`
   — `docs/ATTRITION.md`'s cadence block, unchanged; then **`work()`** (vslot
   `0x188`) — the order step; then `Guy::process` for every body.
   **Else** (garrisoned or boarded): clear the moving/fighting masks; every 32
   frames phased by `who` an AI citizen inside a city may `come_out`; **no
   order is stepped while inside** — a garrisoned unit's orders are frozen,
   not killed.

So the ordering `docs/MOVEMENT.md` states — healing, cloak, attrition, the
supply check and the bleed, *then* the order step, then the bodies — is what
the function does, and what this reading adds is that **every order, not only
movement, is stepped at that one point**: a build order's clock tick, an
attack's strike, a gather's walk all run after the unit has bled for the
frame.

### 2.3 `Unit::work@0060d180` → `do_job@00617a10` — the step

`work`, in order:

1. `order = update_order()` (the oldest); `type = order ? get_type() : NONE`.
2. Every 32 frames phased by `o`: `visible = 0` unless `SubObjectData.flags &
   0x80`; `unit_masks &= ~4` (the "pathing to a unit" bit `go_to_unit` sets on
   a squad).
3. If `type != ATTACK`: `SubObjectData.flags &= 0x7f`; if `unit_masks & 0x100`
   and the order has the action bit and is not `EXPLORE_TO`, clear `0x100`;
   and a **recharging melee unit** (`recharging != 0`, `type.max_range == 0`,
   not `unit_flags & 0x400`) **returns here** unless the order has the action
   bit — it finishes a player's move but not an engine-inserted leg.
   `unit_flags & 0x400` is the **melee-and-ranged** flag: `UnitType::init@
   0061ab50:359` zeroes the range field `+0x1fc` when it is set and reports
   "Improper use of melee-and-ranged unitflag", which also confirms `+0x1fc`
   as the range (second reading, R1).
4. Caravan bookkeeping (a caravan off its route → `end_trade_route`).
5. Move-family pre-step: a `MOVE_TO` with `unit_masks & 0x4000000` is removed
   and re-added as `EXPLORE_TO` (the deferred conversion `add_move_facing_order`
   set up for `role & 0x10` types) — and it is **stepped as an `EXPLORE_TO` in
   the same frame**: the listing at `0x60d712` re-runs `update_order` and
   `get_type` into the locals `do_job` is then called with (R1, which also
   settles that `do_job`'s second argument is always the current order, never
   the action); unless the unit is an unpacked merchant
   kind, **every 16 frames phased by `o`**: `action = update_action()`, and if
   it `is_targeted` and is not `AWAIT_BOARD`: a `GUARD` repaths every 64,
   any other targeted action → `check_target_path@005e22d0` (which re-paths
   only to *unit* targets ~~— a building target is left alone~~ — and to
   a building a `GARRISON` is `adjacent_to`, §29). Then an
   action-bit move that is the only order: if within `block_radius`
   (`ptype+0x240`) of its target object the move is reset to the unit's
   position and, if the unit's tile equals the target's, killed; else a cast
   of `0x28b` is queued (the decompiled flow here is not credible — §14).
6. ~~Non-move orders~~ An order of any type with `SubObjectData.flags & 8` (~~the
   "freshly ordered" bit~~ the idle latch `check_idle` sets): merchants, fur
   trappers and fishermen set the leader's `0x2000000`; clear the bit. The type
   is the one step 5 left at the head (`60d710`–`60d733`). Step 5's kill in the
   unit's own cell returns above this line (`60d94d`) and keeps the bit (item
   5586, `docs/RECGAME.md` §233).
7. An open path search (`openlist`) on a non-move order → `clear_partial_path`.
8. **Target liveness**: `action = update_action()`; if targeted: `(ox, whom)`
   through `get_target_order`; `ATTACK` → `set_in_danger` on self and a unit
   target; **if the target's `uid` (`ObjectData+0x30`) differs from the
   order's** — it died or its slot was reused — `STRAFE` resets its target,
   an `is_attack` action that is current clears its target, and then
   **`repath(); kill_current_order(0)`** — a build order whose site was
   replaced, a gather order whose building died, dies here before its `do_*`
   ever runs. A `TRADE_ROUTE` action tests its second endpoint the same way.
9. `do_launch` if carrying air; `safe--`.
10. **If `type != NONE`: `idle = 0`** (`UnitData+0xb0`); the `0x1000` mask for
    `unit_flags & 0x40000` types.
11. A recent collision (`collide_frame` within 4 frames) on a non-move order
    → `detect_boat_collision`.
12. **`do_job(type, order)`** — a `switch` on `OrderIndex`, one call per case:
    `NONE → do_idle` (vslot `0x184`); `MOVE_TO, FLEE_TO → do_move`; `ATTACK_TO
    → do_attack_to`; `EXPLORE_TO → do_explore_to`; `BUILD_AT → do_build`;
    `GATHER → do_gather`; `BOARD_SHIP → do_board`; `AWAIT_BOARD →
    do_await_board`; `ATTACK → do_attack`; `FOLLOW → do_follow`; `GUARD →
    do_guard`; `REPAIR → do_repair`; `CAST_SPELL → do_cast`; `TRADE_ROUTE →
    do_trade`; `STRAFE → do_strafe`; `AIR_PATROL → do_air_patrol`; `CHANGE_FORM
    → do_form_change`; `GROUP_MOVE → do_group_move`; `GROUP_ATTACK →
    do_group_attack`; `GROUP_ATTACK_TO → do_group_attack_to`; `GROUP_PATROL →
    do_patrol`; `ATTACK_GROUND → do_attack_ground`; `AIR_ATTACK_GROUND →
    do_air_attack_ground`; `SPECIAL_ANIM → do_spec_anim`; `GARRISON →
    do_garrison`; `THINK → do_think_order`. The `GROUP_ATTACK` and
    `AWAIT_BOARD` arms, the group-order family's blind rows, are read in
    `docs/AI.md` §382 (item 3877).
13. Post-step: the stacking separation for `unit_flags & 0x20` types (push two
    same-type units within `0x180` apart by half their separation each);
    `unit_masks &= ~0x10`.

**One order is stepped per unit per frame, and it is the one at the front
when `work` starts.** When a `do_*` kills its order, the next one is not
started until the following frame's `work`; when a `do_*` inserts a move
`QUEUE_FIRST` (the gather walk, the chase), that move runs from the *next*
frame. Two `do_*` are the exception and call `do_move` on the move they just
inserted, in the same frame: `do_guard` and `do_follow` (§7.5, §7.6). An
order applied from the command stream, by contrast, is stepped in the **same
frame** it arrives — `NetDaemon::process_all` runs before `Objects::
process_all` — so a player's move order steps, and the position logged at the
end of that frame already carries the first step (§4.8).

### 2.4 Idle — `do_idle`, `check_idle`, `think`

`Unit::do_idle@0060dcd0` (the `NONE` case): `set_anim(CHAR_DEFAULT)` unless a
hero mid-attack-animation; `collide = 0`; **`check_idle()`; `think()`**. So
`think` runs every frame the list is empty; its own cadence is inside.

Run1844 shows the hero exception on tick 13634. General 3/27 has
finished Forced March and its order list is empty. The three figures
keep animation 12 and advance to its second frame. The idle call still
updates the unit's idle counter and runs its normal decision logic.
[Recorded figures and animation controls](journal/2026-11-25-item-4705.md)

**The idle counter** — `UnitData::idle` (`+0xb0`, a byte) — `Unit::check_idle@
006032c0`: `0xff → 1`; if `idle > 1` and `(o + frame) & 15 != 0` leave it;
else `idle += 1`. `work` zeroes it whenever an order exists. So from the frame
the list empties: 0 → 1 → 2 on two consecutive frames, then +1 every 16
frames phased by `o`. Side effects on it: the entrench (`americans_marine_
entrench`), cloak particles, and on the first idle frame `SubObjectData.flags
|= 0x18` (the "freshly idle" bits; `0x8` is what `work` step 6 reads), setting
the leader's `0x2000000` for fishermen/merchants/fur trappers.

**`Unit::think@005f6e40`** (343 lines; the branch conditions are legible,
several bodies are dropped by the decompiler).

**The global cadence gate, found by the second reading (R1) and missing from
the first.** Before everything below except the captain mirror and the
citizen mask-clear, `think@005f6e40:87` returns when

```
(SubObjectData.flags & 0x10) == 0 && idle > 2 && ((o + frame) & 15) != 0
```

— so **from the third idle frame on a unit thinks once in sixteen**, phased
by `o`, and only the "could not reach" bit (§6.3) restores every-frame
searching. This changes when an idle citizen re-picks a job and when an idle
soldier runs its target search, and it was a live divergence in
`crates/sim/src/orders.rs` until it was landed. Then, in order:

1. A non-captain whose captain's action is `ATTACK` with a valid target:
   `add_attack_order(target, QUEUE_NEW, …)` — squads follow the captain's
   fight.
2. Citizens (`PEASANTS`/`PEASANTSKOREAN`): `unit_masks &= 0x87ffffff`, leader
   flags `|= 0x80000`.
3. **Auto-attack** (unless `unit_masks & 0x100`): on `idle == 1` or every 32
   frames phased by `o`, a captain with a remembered `near_o/near_who` that is
   alive and in range → `add_attack_order(near, QUEUE_NEW, 0, 0)`; then for
   fighting kinds `think_attack` (`docs/COMBAT.md` §8.1) or `think_merchant`.
4. **Workers** (`ObjectData::is_worker`): **`think_peasant(0)`** — §5.9;
   nonzero **ends the think** (`005f7195`), so a citizen just given a job
   never reaches 5.
5. Caravans → `think_caravan`; rare collectors — merchants *and* fishing
   boats — ~~(AI only)~~ **for a human** (`leader_flags & 4`, the same bit
   `Leader::new_rare@006d9e70` reads; `docs/MERCHANT.md` §4) on `idle == 1`
   or every 32 frames → `do_gather(search)` and then
   `unpack_merchant(this, 4)`; AI specials → `think_spellcaster`,
   `think_scout`; everyone on `idle == 1`/32: fishermen → `think_fish`;
   merchants on `idle == 1`/128 → `think_merchant` (`docs/MERCHANT.md`);
   carriers → `think_carry`;
   then the tail (`005f7615`): a supply wagon or hero → `add_to_army`, a
   scout or spy with no army → `think_scout`, anything else returns
   (`docs/SCOUT.md` §2).

**The "everyone on `idle == 1`/32" in step 5 is a gate of its own, and it is
the second of two.** It stands between the human block's `unit_masks &
0x40000` exit and `think_fish`, and it returns:

```
if (idle != 1 && ((o + frame) & 31) != 0) return;
```

So the whole of step 5 from `think_fish` down — the tail included — runs on a
unit's **first** idle frame and then once in thirty-two, phased by `o`. The
mod-16 gate above only decides whether the function is entered at all; this
one decides the tail, and the two are not the same period. A unit on its
*second* idle frame passes the first (`idle > 2` is false) and fails this one.

**That one frame was East Indies' word.** This crate carried only the mod-16
gate until 2026-09-01, so run56's AI scout — which arrives, goes idle on 2664
with `idle == 1` and takes a whole `think_scout` both sides agree on — ran a
*second* whole `think_scout` on 2665, where the original runs none: with
`o == 0` the original's next think is 2688, and then 2720, 2752, … exactly.
Nineteen draws that were nobody's. `scout::tests::an_idle_scout_thinks_on_
its_first_frame_and_then_once_in_thirty_two` is the guard, and it fails on the
old code with the scout thinking on every frame of `idle <= 2` and then every
sixteenth.

So an idle soldier does its target search on its first idle frame and every
32 frames after, phased by `o`; an idle citizen runs `think_peasant(0)` every
frame, with its own gate on `idle` (§5.9) — `think_peasant` sits at
`LAB_005f7179`, **above** the tail's gate, which is why the citizen keeps its
own cadence and the scout does not. For a unit nobody orders and nothing
approaches, the observable per-frame writes are `idle` and `collide = 0`.

**`ThinkOrder`** exists for one reason: `Unit::do_gather` queues one (three
sites) when a gather order cannot proceed — `kill_current_order(0);
add_think_order()` — and `Unit::add_think_order@005e3df0` (argument ignored:
`flags |= 4`, `add`, `head = head->next`) makes it current. `do_think_order@
005e5bf0` kills it; if the list is now non-empty that order runs next frame;
else a citizen or scholar runs **`think_peasant(1)`** — the forced job search,
without waiting for the idle timer. The fall-through set is the four type
indices `0x32..0x35` (`PEASANTS, PEASANTSKOREAN, SCHOLARS, SCHOLARSKOREAN`);
note that `think`'s own citizen branch above is `0x32`/`0x33` **only** (R1).
`check_idle` has one more effect worth recording: at `idle == 4` it re-faces
an entrenched unit.

---

## 3. Adding, killing, and the action

### 3.1 `Unit::add_*_order` — one shape, 21 functions

Read in full for `add_move_facing_order@005e55c0` and confirmed by grep on the
rest — **with two exceptions the second reading found (R1, R3), because the
grep behind "21" matched the `QUEUE_NEW` prologue rather than the
`QUEUE_FIRST` tail**:

- **`add_repair_order@005e4ff0` has no `QUEUE_FIRST` branch at all.** After
  the list add at `0x5e51f0` come only `update_action` and `ret 0x10`, where
  `add_build_order` has an explicit `cmp [ebp+0x10],0` → `clear_partial_path;
  head = head->next`. It also overwrites its own `where` slot at `0x5e50e7`,
  so no later test is possible. No caller passes `QUEUE_FIRST`, so nothing
  observable turns on it — but a re-implementation should not invent the
  branch.
- **Six sites bypass the `add_*` façade entirely** and call
  `OrdersMemManager::get_obj` directly: `fight@005fd4d0:556`
  (`ATTACK_GROUND`), `unpack_merchant@006038e0:26`, and
  `check_meet_ship@00604550:239, :285, :324` (`MOVE_TO`).

The common shape, then:

1. If `queued == QUEUE_NEW`: `unit_masks &= ~0x4000000; path.length = 0;
   close_orders(0); clear_partial_path(); update_action()`.
2. `get_obj(kind)`, down-cast, fill the fields, `LinkListBase::add`.
3. If `queued == QUEUE_FIRST`: `clear_partial_path()`, `head = head->next`.
4. `update_action()`.

Adding never touches the current order's state except through
`clear_partial_path` and `update_action` — a `QUEUE_FIRST` insert suspends the
current move with its path intact (`flags & 1` stays) and it resumes when the
inserted order is killed. `add_build_order`/`add_repair_order` also set
`unit_masks |= 0x400` ("has been a builder"; `think_peasant` reads it) and,
like `add_gather_order`, request a civilian transport (`unit_masks |=
0x800000`) when the target's tile region differs from the unit's and the
player's transport level allows it.

### 3.2 `Unit::kill_current_order(silent)@005e2cb0`

Tears down the current order. `silent != 0` is reached from **exactly one
call site** — `Unit::close@0060ee50:601`, under `SubObjectData.flags & 1` —
i.e. only when the unit is being destroyed (R1). `unit_masks &= ~0x20000`;
then per kind:

- **move family**: `facing = mo->facing` — and `MoveOrder::facing` **does**
  have a reader, here: `kill_current_order@005e2cb0` fetches it through the
  order vtable slot `+0xb8` (`0x5e3018 mov eax,[eax+0x28]`), which is why a
  grep for the field name finds nothing (R2). If `facing ≥ 0 && !silent &&
  playing`: set or clear `unit_masks & 2` by it (`reversing()` is asked
  `unit->angle − order->angle`) and,
  if the unit leads a group, write it to the group's `+0x48` — the "face the
  way you were told" carry-over (`docs/MOVEMENT.md`'s reversed bit).
  **This paragraph was right, and it sat here unjoined to
  `docs/GROUPS.md` §6.3 for a day while that document called the mirror's
  predicate its sharpest open question** (2026-08-26). What was missing
  was the *ordering*: the `QUEUE_NEW` clear that fires this runs **before**
  the next `compute_form`, so this write is not a carry-over into some
  later frame — it is the flag the very next layout reads.
  `Sim::hand_back_facing` implements it.
- **`GATHER`**: leader flags `|= 0x2000000` (the economy's re-plan hint); if
  playing and the target is a live building of the same owner,
  **`Build::remove_gatherer(build, o)`** — killing a gather order is what
  removes the unit from the building's chain (§6.1); `unit_masks &=
  0x87ffffff`; a citizen's hold-doober removed.
- **`TRADE_ROUTE`**: `end_trade_route`. **`CAST_SPELL`**: a paid cast refunds
  (`unpay_cast_costs`, `mana_burn −= min(mana_burn, MANA)`) unless
  `silent`; `do_cast` clears `paid` before its own closing kill
  (`005ece96`), so only an interrupted cast is refunded — built by item
  1302 (`docs/AI.md` §99.14), which also carries `Unit::work`'s reset of
  `spell_time` under any order that is not a cast (`0060d180:285-296`). A
  Merchant's dying **pack** also redraws it: `Unit::update_gpiece` after the
  teardown, `silent` or not (item 5621, `docs/RECGAME.md` §247).
  **`SPECIAL_ANIM`** type 1: leave the building's `launching` list.

Then: reposition, `remove_current`; if the removed order `is_move && is_pathed`
→ `kill_current_path` (pop the path stack until an entry with `flags & 1` is
popped); `give_obj`; `clear_partial_path`; `update_action`.

The path-only operation is exposed as `Unit::discard_current_path_segment`.
A natural shutdown call and boundary-flag mutations compare it with the original
without a world or renderer; scope and evidence are recorded in
`docs/lab/2026-09-09-natural-path-capsule.md`.

`close_orders(silent)@005e37f0` is `while (head && current->get_type() != NONE)
kill_current_order(silent)` — it empties the list oldest first, so every
teardown fires in queue order. `clear_orders@005e3860` is the `QUEUE_NEW`
clear without the add (29 callers: death, capture, garrison, the group
halt). `reset_move_orders` writes every move's `orig_x/y = x/y`;
`modify_group_order(id, …)` and `kill_group_order(id)` are the group's (§8.4).

### 3.3 `update_action` / `get_action` — "what am I doing" vs "where am I going"

`Unit::update_action@0060a870` writes `orders_x/y` (`UnitData+0x70/+0x74`) =
the unit's position and `dest_angle` (`+0x58`) = `angle`; then walks from the
current order forward over every **plain move** — `is_move()` and without the
action bit — and every `CHANGE_FORM`, copying each move's `x, y, angle` into
`orders_x, orders_y, dest_angle` as it goes, and stops at the first order
that is neither, returning it (or `NULL` when the queue is moves only).
**The terminating order also writes** `orders_x/orders_y/dest_angle` when it
`is_move()` and either it is the last node or it carries the action bit
(`update_action@0060a870:47`) — without that clause the mechanism could not
produce the `dest_angle` the gamelog shows for a player's move, which is how
the second reading caught it (R1). `crates/sim/src/orders.rs` already does
this.
`UnitData::get_action@00608450` is the same walk without the writes.

**An animal never runs it from `Unit::work`.** `Animal::work` is
`Unit::do_job` on the front order and the herd's sighting bits, nothing of
`Unit::work` around it, so a gaia animal keeps `Unit::init`'s `orders_x/y` —
its birth cell's centre — and `dest_angle` (`0x55555555`). The crate's `work`
skips the call for a gaia unit (item 4109, `docs/CHECKSUM.md` §17).

So `orders_x/y` is the final destination of the leading run of transit moves
(what the UI flags, what `check_target_path`'s range test uses), `dest_angle`
the last such move's angle — the log shows `dest_angle` equal to the queued
move's `angle` on the frame the move is queued, before the unit has turned —
and **the action** is the first intent: an `ATTACK` behind its chase, a
`BUILD_AT` behind its approach, a `GATHER` behind its walk, a move that
carries the action bit. It runs at the end of every `add_*`, every kill, and
at several points inside `do_move`.

---

## 4. The move order

## 4.1 The fields, from their writers and readers

All `Coord`s are position units (192 a tile, 768 a world cell); angles are
`docs/MOVEMENT.md`'s binary angle.

**Diffed, 2026-08-26.** This table was read off the PE and compared with
nothing for two days. `run29_s_move_orders_match_the_field_table_row_for_row`
in `rondata::diff` now walks **every move order of run29's four states** —
79 of them — and asserts the rows that claim a shape: the destination is
snapped to its 48-unit cell centre; `off_x`/`off_y` are `x mod 0x300`,
`y mod 0x300` (the offset *inside the world cell*, and **not** a formation
slot — the name collision with `GroupData::off_x` has misled a reader
before); `tolerance`, `pause`, `retry`, `attempts` and `timer` are 0
throughout; `dest_x/dest_y` is the path stack's **top** whenever `dest` is
1; the bottom of the stack carries the goal flag; the `pathed` bit is set
exactly when the unit has a stack at all; and `orders_x/orders_y` is the
current move's own `x, y`. `coll_x/coll_y` is the one row with no
invariant — 17 of the 79 carry a blocker's position, which is
`detect_unit_collision` working.

| field | what it is |
|---|---|
| `x, y` | the destination, **snapped to the centre of its 48-unit cell**: `add_move_facing_order` takes `UCoord`s and stores `u*0x30 + 0x18`; `add_move_order@00616ed0` converts a `Coord` with `div_3_table[v >> 4]` (`= v/48`). The log confirms: a scout's `x 45048 = 938*48+24`, a citizen's `x 4008 = 83*48+24`. |
| `angle` | the facing to apply on arrival. `add_move_order` computes `find_angle(x − pos.x, y − pos.y)` — the direction from the unit to the target *at order time* (register-called; settled in the listing at `00616ed6..616f21`). `Group::action_move_near` passes the formation angle with a per-slot byte in the top byte. Consumed by `move_step` on the final waypoint when the move is the only order (or the action is `GATHER`), and by `update_action` as `dest_angle`. |
| `dest` | **"I have a current waypoint"**: 1 when `do_move` takes the stack top into `dest_x/dest_y`; 0 on arrival (`move_step`), on `go_around_building` failure, after `resolve_unit_collision`, on a collision at `coll_x/coll_y`, and from `ungroup_move_order`. |
| `tolerance` | **never written** except by `clear`/`operator=`; `UnitData::tolerance (+0x60)` is the live one. Logged 0 throughout. |
| `pause` | frames to stand still: `resolve_unit_collision` sets `Random::get(0,0xffff) % 9 + 1` on a mutual collision; `do_attack_to_pause` sets 15; `do_move` decrements and does not step while non-zero. |
| `retry`, `attempts` | the modern-infantry pack/entrench wait: every 128 frames (phase `o*0x11 + frame`) a modern-infantry unit with no general sets `retry = guy0+0x78`, `attempts = −3`; each later frame `retry--`, at 0 `attempts += 3`; `attempts` then counts down one a frame. While `retry != 0` the unit does not step. Zero for everything else. |
| `timer` | a self-destruct: `do_move` decrements it and at 1 kills the order and re-runs `work` the same frame. Set by `do_guard`'s reposition leg (`0x1e × max(1, Manhattan in 768s)`, §24.4); else zero. |
| `facing` | the caller's (−1 from `add_move_order`; the formation's `reverse` from `action_move_near`); read by `kill_current_order` (§3.2). Not used by the step. |
| `dest_x, dest_y` | **the current waypoint — what `move_step` walks toward.** Initialised to `x, y`; rewritten from the stack top each time `dest` goes 0 → 1; moved by `find_path`'s pull-back and by `resolve_unit_collision`'s side-step. |
| `last_x, last_y` | the position at which the last straight-line plan was made (`find_path` after a successful detour); −1 when a fresh target is taken; a stack top equal to `last` (and not final) is popped before re-planning. |
| `coll_x, coll_y` | **the refused step point**, not the blocker's (run10 frame 123) and not `astar_path`'s: `detect_unit_collision@00617060` writes it. `do_move` re-probes it every other frame while a search runs. `docs/COLLISION.md` §4.3. |
| `orig_x, orig_y` | the un-snapped point the caller asked for (`action_move_near` passes the click, `add_move_order` −1, −1). Not reset by `clear`. Replayed to (§31). |
| `off_x, off_y` | `x mod 0x300`, `y mod 0x300`, truncating (−120 is −120; `docs/RECGAME.md` §246) — the destination's offset inside its world cell; `go_around_building` and `find_tpath` use `off % 0xc0` (inside the *tile*) to place detour waypoints off-centre. |

`ExploreToOrder`, `FleeToOrder`, `AttackToOrder` are `MoveOrder` with no extra
fields; their `log_data` opens their own block and delegates. `do_job` sends
`MOVE_TO` and `FLEE_TO` to `do_move`, `EXPLORE_TO` to `do_explore_to`,
`ATTACK_TO` to `do_attack_to` (§7.4), which share everything from planning on.

## 4.2 The unit-side state

| `UnitData` | role |
|---|---|
| `+0x58 dest_angle`, `+0x70 orders_x`, `+0x74 orders_y` | `update_action`'s outputs (§3.3) |
| `+0x60 tolerance` | the **current waypoint's** tolerance, copied from its `PathData` when taken; raised on collision. The arrival radius. |
| `+0x68 unit_masks` bit `8` | "**a straight line to `dest_x/dest_y` has been verified, go**" — set by `find_path == 0`, cleared when a new waypoint is taken, when `move_step` enters a tile that turns out invalid, and by `go_around_building` failure. The switch between the planning half and the stepping half of `do_move`. (The log's `unit_masks 0x1000000A` on the citizen's first moving frame is this bit, plus `2` from `set_angle`'s quarter-turn toggle.) |
| `+0x88 collide` | a collision counter: reset when a probe of `coll_x/y` comes back clear, `++` per resumed search and in `resolve_unit_collision`; chooses between `find_tpath` and `find_upath` (§4.4). |
| `+0xaf path_recursion` | `find_path`'s recursion depth: zeroed before each `find_path`, `++` per call (saturating 255), `go_around_building` refused at 10. Logged `1` after one straight-line check. |
| `+0xb8 Stack<PathData> path` | `{list, size, length, increment}`, 10 slots to start. **The top is `list[length−1]`**; `peek` on an empty stack returns `list[0]` — stale; callers guard with `length`. |
| `+0x104..0x114 openlist, openlistrefs, closedlist, validlist, blocklist` | a *suspended* A\* search; `openlist != 0` means one is pending; `clear_partial_path@005e3920` returns them and zeroes the search scratch. |
| `+0x120 avoid_x/y` | −1,−1 before each `move_step`; `find_path` writes the point it could not reach. |

`PathData` (`types.txt:40517`): `{Coord to_x, to_y; int tolerance; int flags}`.
Flags: `1` = **the final waypoint of an order's segment** (the goal); `2` = a
collision side-step; `4` = **turn in place before walking to this one**
(`move_step`, per `docs/MOVEMENT.md`; set on the goal when it lies in a
different terrain region) — and it **also relaxes `invalid_loc`**, letting the
leg cross terrain the unit would otherwise refuse; `8` = a
`go_around_building` mid-detour point, which **suppresses the collision test
entirely** (both R2); `0x10` = a block to
`resolve_block` (~~a building's tile: own → mark, allied → a diplomacy bit,
enemy → `add_attack_order`~~ an armed walker's tile plan across another
player's footprint, `docs/GOLDEN.md` §51); `0x20` = a caravan road waypoint.

## 4.3 Lifecycle

**Created** by `Unit::add_move_facing_order@005e55c0` — the only constructor
path; `add_move_order@00616ed0` is a thin wrapper that snaps the destination
and takes the angle **to the point it was handed, not to the snap of it** —
the listing subtracts the unit's position from the *arguments* and only then
indexes `div_3_table`, so an unsnapped point (every farm cell, every pasture
walk) gives a heading up to 24 units an axis off the destination
(`docs/SYNC.md` §3.12). It fills `x, y, angle, dest = 0, dest_x/y = x/y, last = −1, off_x/y,
orig, facing, pause = retry = timer = 0`, the `flags` bits `1/4/0x20` from
three arguments; two side rules: a `QUEUE_LAST` `MOVE_TO` for a **`role & 0x10`** type
(`UnitTypeData +0x2c8` — *not* `unit_flags2`, as §2.3 step 5 already had it
right; R1 — and the bit is `is(SCOUT)` on land, `is(BARK)` at sea:
`docs/GROUPS.md` §6.6 step 6) becomes `EXPLORE_TO` and sets
`unit_masks |= 0x4000000`; and a
`QUEUE_NEW` attack-move (`mode == 2`) while the current order is `ATTACK`
re-adds that attack `QUEUE_FIRST` after the move, so an attack-move issued
mid-fight keeps the fight. The second reading corrects that last rule twice
(R2): there is **no liveness test** on the target, and air targets are
**kept** only under `has_objmask(0x80000000)`.

The player's right-click reaches it through `CommandPackage::process_move_to`
→ `Group::action_move_to@0070fba0` → `action_move_near@00704990`, which for a
group of one calls `add_move_facing_order(ux, uy, angle, MOVE_TO, pathed = 1,
queue, action = 1, form.reverse, click, disembark)` and for a larger land group
`add_group_move_order` (§8). `Unit::go_to@005f7a50` (used by `go_to_unit`/
`go_to_city` when farther than `0x480`) builds a one-unit group and goes
through the same `action_move_to` with `QUEUE_NEW` and action = 0. The
in-engine transit legs — `check_target_path`, `do_attack`, `do_gather`,
`do_garrison`, `do_trade`, `do_cast`, `fight`, `repair_damage`,
`target_opportunity`, `come_out`, `check_meet_ship`, `do_non_flat_gather` —
call `add_move_order`, all with `QUEUE_FIRST`, most with `pathed = 0`.

**Stepped** by `do_move@005f7b30` once a frame while it is current.
**Finished** by `kill_current_order(0)` — from `move_step` on the final
waypoint, from `do_move` on a dead or unreachable goal, from `repath` when a
target order decides its transit legs are stale.

## 4.4 `Unit::do_move@005f7b30` — the per-frame step

`mo = order->get_move_order()`. Each frame, in order:

**Before planning.**

1. Fire on the move (`cavarch_fight`, ~~every 32 frames~~ `docs/AI.md`
   §134).
2. **A suspended search** (`openlist != 0`): an `ATTACK` action retargets
   every 4 frames; a `GATHER` action within `vector_dist < 0x120` parks the
   unit (`avoid_x/y` = the move's `x/y`, gather reset, move dies;
   COLLISION §15); else
   every other frame from 4 on, the quick `detect_unit_collision(coll_x,
   coll_y) == 0` (COLLISION §18) → `dest = 0; clear_partial_path; flags |= 1;
   collide = 0; return 0` (the blocker has gone); otherwise `collide++` and `dest =
   0` **every frame** (the increment is outside the `& 0x80000003` test, which
   guards only `repaths[who]++`; run90's `collide` counts 1 → 9 one a block,
   `docs/COLLISION.md` §8.8), then `PathFinder::find_upath_restore` resumes
   the A\* with limit `300 / repaths²`. **No step while a search is pending.**
3. **`timer`**: `> 0`: at 1 → `kill_current_order(0); work(); return 0`; else
   `timer--`.
4. **The action under the move** (`get_action()`): if `ATTACK`, the target
   alive on the same `uid`, and **the attacker's `max_range` non-zero** —
   `005f7b30:212`, `ObjectTypeData +0x1fc`, the arm's gate (item 405,
   `docs/COMBAT.md` §25) — a non-building, non-flank, in-range target (**less
   `+0x90` unless mandatory**, ~~§35.3~~ §36), no collision at its own spot →
   `kill_current_order`; every 16 frames `find_melee_target` may take a closer
   in-range unit; a building target in range, valid, no collision → kill. A
   non-mandatory `ATTACK` action every 4th frame under `repaths` budget →
   `find_new_target(0, 1)` (§12.4 there). A target gone and the unit within
   `0x481` of its point → `repath(); return 0`. A `TRADE_ROUTE` with negative
   endpoints → kill.

**The entrench wait.** `if (retry != 0) { if (--retry == 0) attempts += 3;
return 0; }`; the 128-frame modern-infantry check (§4.1); `if (attempts != 0)
attempts--`.

**Planning — the first time, or with an empty stack.**

```
if (!mo->is_pathed() || path.length == 0) {
    push { mo->x, mo->y, tol 0, flags 1 }                       // the goal, final
    r = PathFinder::find_wpath(&path, pos, who, o)              // §4.6
    if (r < 1) { re-push the goal if it is gone;
                 r = PathFinder::find_tpath(&path, pos, who, o); re-push if gone }
    flags |= 1                                                   // pathed
    if (path.length > 10) return 1                              // a long path: step next frame
}
```

So **every fresh move calls `find_wpath` exactly once**; on open ground within
two world cells it returns with the stack still `[goal]`.

**Taking a waypoint** (`dest == 0`):

```
top = path[length−1]
dest = 1; unit_masks &= ~8; dest_x/y = top; UnitData::tolerance = top.tolerance
if (top.flags & 1 or the action is TRADE_ROUTE) and get_tregion(top tile) != get_tregion(unit tile):
        pop; push top with flags |= 4, tolerance = 0                  // turn; shore (AI §90)
c = detect_unit_collision(top, …)
if c: if (top.flags & 1) and the action is TRADE_ROUTE/GATHER/ATTACK/BUILD_AT → kill the order
      else if the collider's order is not a move: t = collider.type.big_radius * 3;
           if UnitData::tolerance < t: tolerance = t; pop; push top with tolerance t    // give up short of a parked unit
if vector_dist(dest − pos) <= UnitData::tolerance:                                    // already there (Euclidean)
    dest = 0; pop; if !(flags & 1) return 1
    if orderlist.length == 1: set_angle(mo->angle, 0)
    flags &= ~1; kill_current_order(0); return 0
if (top.flags & 0x10) and resolve_block(): return 1
```

**Second reading (R2) — the region check's guard was inverted.** The first
reading had it run for a *non*-final waypoint; it runs for the **goal**, or
for a `TRADE_ROUTE` leg, and it also zeroes the tolerance. The turn-in-place
is what a unit does before crossing into a different terrain region at the
*end* of a leg, not in the middle of one.

**The collision test is the block's teeth, and it is diff-backed** (item 63).
It is `detect_unit_collision`'s third call site — the only one that runs
*before* a step — and it fires **once per leg**, on the frame `dest` goes
0 → 1. Its kill arm is why a worker whose destination is taken
stands still; run10's frames 199–201 are the case, and
`docs/COLLISION.md` §5.1 and §8 carry it.

**The speed, and the straight-line check.** `speed = get_speed(pos, 0)`, `×
ai_speed` if > 1, `× 5/4` truncating toward zero for modern infantry — exactly
as `docs/MOVEMENT.md` states. Then:

```
if !(unit_masks & 8):
    path_recursion = 0
    r = find_path(dest_x, dest_y)                                  // §4.5
    if r == 0: top = peek; if top == pos: masks &= ~8
               else: masks |= 8; dest = 1; dest_x/y = top; tolerance = top.tolerance
    elif r == 2: return 1
    if masks & 8: goto STEP
    // the straight line is not enough: ask the pathfinder
    if invalid_loc(tile of mo->x,y, 1,0,0,0,1) and orderlist.length > 1: ~~kill twice~~ kill, return 1
    n = Random::get(game_random, 0, 0xffff)                        // *** the sync RNG ***
    thr = n%5==2 ? 0x600 : n%5==0 ? 0x1800 : 0xf00  // 2, 8 or 5 world cells, Manhattan
    if |dest − pos|_manhattan > thr:
        r = find_wpath(&path, who, o)   (from the unit's position); wflag = 1
    else:
        top = peek; if !(top.flags & 1) and top == last_x/y: pop
        if collide == 0: pop while !(top.flags & 0x21) and 0 < top.tolerance <= 0x60 (0x5f8ad2);  r = find_tpath(&path, who, o)
        else:            r = find_upath(&path, who, o, 0)
        wflag = 0
    (r > 0 with the length unchanged counts as 0)
    if r == 0:
        if path.length == 0: goto TAKE
        top = peek
        if !(top.flags & 1): pop (and flag the next for a turn-in-place if needed); dest = 0; return 1
        pop; flags &= ~1; fallthrough to KILL
    elif r != −1:
     TAKE: last_x/y = −1; dest = 1; top = peek
        if (top.flags & 0x10) and resolve_block(): return 1
        path_recursion = 0; r2 = find_path(top)
        if r2 == 0: masks |= 8  elif r2 == 2: return 1
        if !(masks & 8): if wflag: return 1; resolve_block(); return 1
        top = peek; dest_x/y = top; tolerance = top.tolerance; goto STEP_IF_MOVING
     KILL: kill_current_order(0); if the order beneath is ATTACK or BUILD_AT: kill it too; return 1
```

Read as a rule: a goal farther than the drawn threshold (2, 5 or 8 world
cells, Manhattan — **one `Random::get` from the sync stream on the first
`do_move` of any move `find_path` refuses**) is planned on the **world-cell
grid** (`find_wpath`, step `0x300`), a nearer one on the **tile grid**
(`find_tpath`, `0xc0`) unless the unit has been colliding, when it is planned
on the **48-unit grid** (`find_upath`, `0x30`). `−1` (goal off the map) kills
the order and, if the order beneath is an `ATTACK` or `BUILD_AT`, that too. A
`0` with a non-final top drops that waypoint and tries again next frame. A
positive result, or `0` on an empty stack, takes the top as the new target
and verifies the straight line to it with `find_path` **the same frame** — the
unit steps on the frame the path is computed.

**Stepping.**

```
if (unit_masks & 8):
    if pause != 0: pause--; (idle animation for an unarmed attack-move); return 1
STEP: avoid_x/y = −1,−1; return move_step(mo, speed)
```

`do_move` returns 0 for "nothing to do this frame" and 1 for "did something"
(stepped, killed, re-planned); `do_group_move` reads the value.

## 4.5 Arrival — the handoff into `move_step@005faf30`

`move_step(mo, step)` reads `mo->dest_x/dest_y` as the target and the stack
top's `tolerance`/`flags` by index (the top is not popped), calls
`set_angle(find_angle(dest − pos), 0)` first — so `UnitData::angle` is
written with the heading every step — does the turning and the step exactly
as `docs/MOVEMENT.md` gives them, and then:

- **Partial step** (`step < manh`): after moving, if `|dest − pos|_manhattan >
  UnitData::tolerance` → `return 1` (still going). Else **arrived**: `dest = 0;
  pop`; a popped entry that is not final → `return 1` (next frame `do_move`
  takes the next waypoint and, `masks & 8` being clear, `find_path` re-checks
  the new leg); final: `if orderlist.length == 1: set_angle(mo->angle, 0)`;
  `flags &= ~1`; (the air-unload case); **`kill_current_order(0); return 1`**.
- **Full step** (`manh ≤ step`, the Manhattan snap): `detect_unit_collision
  (dest)`; if clear and the tile valid: `set_anim`, `set_new_location(dest)`;
  `dest = 0; pop`. **The leg is popped even when the destination turns out to
  be occupied** (R2) — the unit does not keep re-aiming at a taken cell. Not final → `return 1`. Final: `if orderlist.length == 1 or
  the action is GATHER: set_angle(mo->angle, 0)`; `flags &= ~1`;
  `kill_current_order(0); return 1`.
- A step into a tile `invalid_loc` says is blocked: `unit_masks &= ~8; return
  0` — next frame `do_move` re-plans. A collision on a partial step with
  `tolerance` already raised: `tolerance = 2 × manh`, the arrival test,
  **no step** (COLLISION §17), else `resolve_unit_collision`.

**Two arrival tests, two metrics.** Before stepping, `do_move` tests the
Euclidean `vector_dist(dest − pos) ≤ tolerance`; after a partial step
`move_step` tests the Manhattan `|dx|+|dy| ≤ tolerance`. With tolerance 0
(every goal, every tile/48-grid waypoint's last entry) only the exact snap
arrives; a world-cell waypoint (`0x180`) or a tile waypoint (`0x60`) is
"reached" when the unit passes within that Manhattan distance — how a pathed
unit cuts its corners.

**The facing on arrival** is `mo->angle` — the direction from the start point
to the goal *at order time* — applied only when the move was the unit's only
order or the action beneath is a gather; a unit with a second order queued
keeps its heading — and **the two arms differ by exactly that gather
clause**, which is diff-backed on run10's frames 110 and 116
(`docs/SYNC.md` §3.12). `UnitData::angle` is the heading and `GuyData::
angle` the facing, `do_turn` the only writer of the second
(`docs/MOVEMENT.md`, "Two angles"); `set_angle(mo->angle, 0)` passes **0**
for the snap flag, so it moves the heading and not the facing, and the body
swings onto the order's angle over the frames after the unit stops.

## 4.6 `Unit::find_path@005fb910` — the straight-line verifier, and the pathfinder seam

Called with a waypoint and returns **0 = walk straight (or a detour was
pushed and verified)** or **1 = cannot/do not — plan**. A third value, `2`
("abort this frame"), is written in the body but **cannot be returned**: the
sole `mov eax,2` at `0x5fc345` sits downstream of the `cmp eax,2` on the
*recursive* call at `0x5fc127`, so nothing produces it at the base case and
`do_move`'s two `r == 2` arms are **dead code** (second reading, R2; the
first reading documented `2` as live).

```
the domain is not 2 (air) → 0        // the gate is `domain != 2`, not a flyer test (R2)
if invalid_loc(my tile, 1,0,0,0,0): find_nearby_spot; set_new_location(there, 1, 0); return 1   // off a bad tile
if (x,y) == pos: return 0
if cell-Manhattan(pos, goal) > 4 and !invalid_loc(goal tile, 1,1,0,0,0): return 1          // far and reachable: the pathfinder's
ang = find_angle(goal − pos); spd = max(get_speed(pos,0), 3); sx = sinx(ang, spd); cy = cosx(ang, spd)
path_recursion++
while invalid_loc(goal tile, 0,0,0,0,0): pull the goal back toward us by (sx, cy), rewriting mo->dest_x/y and the stack top if they are it
air → 0;  goal == pos → avoid_x/y = goal; return 1
if manh(goal − pos) <= spd: return 0                                       // the loop is never entered
march, while spd < manh(goal − pos):                                        // (third reading, 2026-08-23)
    if manh grew since the previous iteration: return 0
    ang = find_angle(goal − pos)                    // RECOMPUTED EVERY STEP from the current remainder
    sx = sinx(ang, spd); if |dx| < |sx|: sx = dx    // each axis CLAMPED to its remainder — no overshoot
    cy = cosx(ang, spd); if |dy| < |cy|: cy = −dy
    pos += (sx, −cy)
    if the step enters a new tile and invalid_loc(tile, 0,0,0,0,0):
        if path_recursion < 10: go_around_building(last good point, ang, spd)       // pushes 1–3 detour waypoints
            if it did not give up: w = the first detour point; if w is not pos/last/the goal: r = find_path(w)
                if r == 0: re-push the detour, last = pos, masks |= 8; return 0
                if r == 2: return 2
        return 1                                                                     // blocked, no detour: plan
    recompute dx, dy; if |dx| <= |sx| and |dy| <= |cy|: return 0   // within one ACTUAL step, both axes (<=)
return 0
```

**On open, flat ground** (every tile the march crosses returns `invalid_loc ==
0`), `find_path` returns 0 for any goal within 4 world cells (Manhattan, on
the cell grid `div_3_table[v >> 8]`) and 1 beyond. That is the whole reason a
near move never touches `PathFinder`.

**The pull-back is not a detail, and it was the simulation's last unimplemented
line here (2026-08-26).** `while invalid_loc(goal tile, 0,0,0,0,0)` walks the
*goal* back toward the unit one `(sinx, cosx)` step at a time — each component
only ever clamped down to its own remainder, never re-aimed — and rewrites
`mo->waypoint` and the path stack's top wherever they are the goal, so the
pulled-back point is what the unit is really walking to from then on. It is
what puts a **woodcutter at the edge of the forest** rather than inside it:
forest refuses `invalid_loc`, so a citizen ordered at a forest tile is
silently re-aimed at the last open point short of it, and the march that
follows never enters a tile that would ask `go_around_building` for a detour.
Without it the sim marched into the forest, gave up, and paid `do_move`'s grid
draw (`docs/SYNC.md` §6, item 28) on a walk the original planned for free.
Two further exits belong to the same block and are now modelled: the goal
walking all the way back onto the unit sets `avoid = goal` and returns 1, and
the loop breaks when both components have been clamped to zero.

`crates/sim/src/orders.rs`, `Sim::find_path` — which now takes the move order
by `&mut` for this reason, and the goal by value, because the
detour's recursive call passes a waypoint of its own rather than
`mo->dest_x/dest_y`. `go_around_building@005fc350`, which the pull-back
cannot stand in for, is §4.6.1 and landed 2026-08-26.

**The march has no fixed point, and the two things that stop it having one
are transcription rules** (settled 2026-08-23 by the pathfinder reading,
`docs/PATHFINDER.md` §9; the story is the journal's). `find_angle` is
recomputed from the *current* remainder on every iteration — never hoisted
out of the loop — and each component is clamped to its own axis' remainder
(`|sinx| > |dx| → step_x = dx`), so an axis that closes stays closed and the
next angle points wholly along the other. The exit tests: loop only while
`spd < manh`; return 0 when `manh` grew; return 0 when the remainder is
within one **actual clamped step** on both axes (`<=`). With `spd >= 3` the
dominant component is ≥ 2 after truncation, so a no-progress step is
unreachable and the original needs no guard.
`go_around_building@005fc350` is §4.6.1; its trigger — an invalid
tile on the straight line — open ground never has.

## 4.6.1 `Unit::go_around_building@005fc350` — the detour, and how `find_path` accepts it

**Established 2026-08-26 from the decompile, and confirmed against the
original's own path stack**: run20's unit `1/1` at frame 1 ends with
`[{(41640, 39384), tol 0, flags 1}, {(40644, 39036), tol 0, flags 0}]`, and
the simulation now produces those two entries exactly — coordinates,
tolerances and flags. The second is this function's output, and the `36`
that separates `40644` from the tile centre `40608` is the `off % 0xc0 / 2`
skew below, so a detour placed at the tile centre fails that check.
Confidence: **high** for the geometry and the pushes, which the dump pins;
**medium** for the diagonal case and the give-up exits, which no capture on
disk reaches. It supersedes the first reading's "medium — geometry" (§0).

`go_around_building(last good point, ang, spd)` is called from the march
(§4.6) when the next step would enter an invalid tile and
`path_recursion < 10`. It returns nothing: **`path_recursion == 10` on
return is the refusal**, and the caller reads it.

It **recomputes the blocked point itself** as `last + (sinx(ang, spd),
−cosx(ang, spd))` — *unclamped*, where the march clamps each component to
its remainder, so the two need not be the same point. That is the
original's, not a slip.

The step that failed crossed a tile edge, so the unit has a **lane** (the
row or column it is still standing in, from `last`'s tile) and a **blocked
lane** (the one the blocked point is in). Which axis the walk runs along:

- `ltx == btx` and `lty != bty` (a vertical crossing) → walk **horizontally**,
  `step = (sign(sx), 0)`.
- `ltx != btx` and `lty == bty` (a horizontal crossing) → walk **vertically**,
  `step = (0, sign(sy))`.
- Both differ (a diagonal). `|Δtx| + |Δty| > 2` gives up. Otherwise, if the
  corner `(ltx, bty)` is clear the walk is vertical; if it refuses but
  `(btx, lty)` is clear the walk is horizontal; if both refuse and
  `spd > 1`, **recurse with `spd − 1`** — a shorter step may land
  orthogonally instead — and at `spd == 1` fall back on the dominant
  component, `|sx| < |sy|` choosing the vertical walk.

Then the same walk runs **both ways** from the blocked point, one tile
(`0xc0`) at a time. At each offset it asks two tiles: `A`, the unit's own
lane at that offset, and `B`, the blocked lane at it. Off the map is that
direction's failure. `A` refusing stops the walk, and the direction
succeeds only if `B` is clear there; otherwise the walk continues while `B`
refuses and stops successfully the moment it does not.

Of the two results: the one that succeeded, or, if both did, the one whose
Manhattan distance to `mo->dest_x/dest_y` is smaller — forward on a tie.
Either is discarded in favour of the other if it resolves to the **unit's
own tile centre**. Neither succeeding gives up, and so does a winner more
than `0x300` from `last` in either axis.

The pushes, bottom first, are one or three:

- Only when the unit's own lane **refuses at the found offset**: the
  **turn-in point**, the found tile in the blocked lane; then a
  **`flags 8` midpoint**, the mean of the turn-in centre and the centre of
  the tile one step *back* along the walk in the unit's own lane, biased
  one unit down on each axis where the turn-in centre is the larger.
- Always: **the target**, in the unit's own lane — at the found offset when
  the lane was clear there, one tile back along the walk when the turn-in
  pair was pushed.

Every one of them is placed at `tile*0xc0 + 0x30 + (off % 0xc0) / 2` rather
than the tile centre `tile*0xc0 + 0x60`, from the order's own `off_x/off_y`
(§4.1), signed — so a formation's units do not all aim at the same point.

Giving up is `mo->dest = 0; unit_masks &= ~8; path_recursion = 10`.

**What `find_path` does with what was pushed**, and it is half the mechanic.
The stack length is taken before the call. On return with
`path_recursion != 10` the pushed entries are lifted off one at a time into
a scratch stack; an entry that lands exactly on the unit is **dropped** and
the next one down becomes the candidate. Six degenerate cases then refuse
without recursing: the candidate or the entry below it being the unit's
position or `mo->last_x/last_y`, the unit already standing where it last
planned, and a candidate equal to the (pulled-back) goal.

Otherwise **`find_path` recurses on the candidate**. A non-zero return
refuses — and the lifted entries are simply discarded, so the stack is back
where it started and `do_move` pays the grid draw. A zero return, with
`unit_masks & 8` still clear (an inner detour may already have set it),
puts them back in their original order, each entry's **`flags & 4`
recomputed against the one that will sit above it**: set when exactly one
of the two tiles is ocean (`(mask & 0x30) == 0x20`), cleared otherwise, so
a leg crossing the shore turns in place before it walks. Then
`mo->last = the unit's position`, the new top gets the same treatment
against the unit's own tile, and `unit_masks |= 8`.

`crates/sim/src/orders.rs`: `Sim::go_around_building`, `edge_walk`,
`detour_mid`, `detour_gave_up`, `detour_verified`, `shore_flagged`. The
checks are `diff::tests::run20_s_frame_1_spends_the_farm_s_ambience_pair`
(the original's own stack, entry for entry) and, without the install,
`cities_tests::a_line_that_clips_a_building_detours_instead_of_re_planning`
and `a_wall_with_no_way_round_gives_up_and_pays_the_grid_draw`. Both were
made to fail on purpose before landing — the first by neutering the
function to give up, the second by pinning the skew at `0x30`, which moves
the run20 waypoint from `(40644, 39036)` to `(40608, 39072)`.

**What it does not establish.** No capture on disk reaches the diagonal
case, the `spd − 1` recursion, the turn-in pair (run20's walk finds its own
lane clear), the `0x300` cut-off, or the shore's `flags & 4` — those are
read, not diffed. The check that would settle the first three is a
`UNITS=3` window on a game with a unit ordered diagonally into a building
corner; the shore one wants a walk along a coast.

**The pathfinder's interface** (the internals are the next mechanic). All
entries share the global `pathfinder` (`PathFinderData`: `pathing_unit,
sx/sy` = the unit's tile, `offx/offy`, `army, iroquois, worker, limit, saving,
scouting`) and take the unit's own `Stack<PathData>`: **they pop the goal off
its top and push back what the unit should walk, top first**; the return is
the stack length, `0` for "no path" (the goal is popped and not returned
unless final — then `−(flags & 1)` in `find_wpath`'s A\* case), `−1` for "goal
off the map" (stack emptied).

| entry | grid / `astar_path` step | before A\* |
|---|---|---|
| `find_wpath(Stack*, x, y, who, o)@00688fc0` (4-arg wrapper `@00688e10` from the unit's position) | world cells, `0x300` | same cell or flyer → push the goal back, return length. Else (leaders without flag 4: walk from the goal toward the start in `0x180`/`0x30` steps until `get_tregion` matches and, for sea, `invalid_loc(…,0,1,1,1,0)` is clear; flag-4 leaders: a `was_seen` fog walk) → push goal; **cell-Manhattan < 3 → return length**. Else push `{goal cell centre, tol 0x180, flags 0}`, `{start cell centre, tol 0}`, set `scouting`/`army`/`worker`; `astar_path(0x300, 0)`; 0 → pop, return `−(flags & 1)`; else length. |
| `find_tpath(Stack*, x, y, who, o)@006897d0` (wrapper `@00688e60`) | tiles, `0xc0` | same tile or flyer → push goal (tol 0), return. A non-transport (AI §163) walks the goal toward the start until `get_tregion` matches and `valid_tcoord`; within `0x60` on both axes without that and not final → 0. Tile-Manhattan < 2 → push goal, return; else push goal, `{goal tile centre, tol 0x60 (0x180 kept), flags 0}`, `{start tile centre, tol 0}`; `offx/offy = mo->off % 0xc0 − 0x60`; `astar_path(0xc0, 0)`; on failure pop a non-final top. |
| `find_upath(Stack*, x, y, who, o, anti)@00682f30` (wrapper `@00688eb0` sets `limit = 500 / repaths[who]²`, halved with `anti`) | 48-unit cells, `0x30` | same 48-cell → push goal, return; walk on the 48-grid with `get_tregion` + `valid_ucoord`; within `0x18` → 0 unless final; 48-Manhattan < 2 → push goal; else goal, goal 48-centre, start 48-centre; `astar_path(0x30, anti)`; on failure pop a non-final top **and kill the unit's current order** unless a move with `retry != 0`; on success with more than three entries drop a top equal to the unit's position and compact collinear `flags & 2` side-steps. |
| `find_upath_restore(Stack*, who, o)@00688f40` | `saving = 1`, `limit = 300 / repaths²` | resumes the suspended search |
| `find_wpath_army@00683730`, `find_road@00688a40` | | the group's; the caravan's |

`repaths[who]` (`GameDaemon`) is a per-player pressure counter: halved each
frame (to 0 below 3), incremented per pathfinder call under collision, and it
shrinks `find_upath`'s node limit quadratically.

**What a straight-line stand-in must return to be faithful on open flat
ground.** For a goal in the unit's own world cell or within two cells
(cell-Manhattan < 3), `find_wpath` leaves the stack `[goal{flags 1, tol 0}]`
and returns 1 — a stub that does exactly that is *exactly* right, and since
`find_path` then verifies the line and takes over, the pathfinder is not
consulted again. Beyond two cells it pushes `{goal-cell centre, tol 0x180}`
and whatever `astar_path` adds between the start-cell centre and it — on open
ground presumably the chain of cell centres, each with tolerance `0x180`,
which the unit reaches by passing within 384 Manhattan of each; a stub that
returns `[goal]` makes the unit walk the straight line instead, which is the
same path only when the line passes within 384 of every centre A\* would pick
(it does not in general — the chain hugs the grid — and even the first step
differs, since the first leg is toward the *next cell centre*, not the goal).
The stub must still leave the **`Random::get` draw** in place — it happens on
the `do_move` side whenever `find_path` returns 1, pathfinder or not. And it
gets wrong the `find_tpath` refinement on the nearer branch (tile centres,
tolerance `0x60`), the `find_upath` branch under collision, `tregion`
crossings (flag 4), and the `−1`/kill exits.

## 4.7 Collision — see `docs/COLLISION.md`

`detect_unit_collision@00617060` and `resolve_unit_collision@005f9d30` have
their own document. Three call sites touch this one: `move_step`'s per-step
probe (§4.5, `COLLISION` §5), `do_move`'s waypoint test (§4.4, `COLLISION`
§5.1), and the recovery, which only ever *pushes* waypoints and writes
`dest`/`dest_x/y`/`pause` — the next `do_move` handles the rest.

## 4.8 The worked example — the dump's citizen

A citizen ordered to a point on open ground, 25 position units a frame
(`gamelog-run4`, citizen `who 0 o 1`). At the end of frame 3 it stands at
`(4248, 28680)` with `[MOVE_TO x 4008 y 28296 dest 0 flags 0]` queued in front
of its gather order, an empty path stack, `idle 1`, `dest_angle` already the
move's angle and `angle` still `0x55555555`. At the end of frame 4 it is at
`(4234, 28659)` — a step of `(−14, −21)`, `vector_dist 25` — with `angle =
dest_angle = −381943808` (`= find_angle(−240, −384)`, turned instantly from a
standstill per `docs/MOVEMENT.md`), `dest 1`, `dest_x/y 4008/28296`, `UnitOrder
flags 1`, `unit_masks 0x1000000A`, `path_recursion 1`, and the stack
`[{4008, 28296, tol 0, flags 1}]`. The goal is 240 × 384 units away — in the
adjacent world cell: `find_wpath` returned with `[goal]`; `find_path` marched
the line in 25-unit steps, every tile valid, returned 0; `masks |= 8`; from
then on each frame is `do_move → move_step(goal, 25)`, a straight line at
`find_angle`'s quantised heading with the `sinx/cosx` components (`−14, −21`,
Manhattan 35 for a Euclidean 25), until `manh ≤ 25` snaps it onto `(4008,
28296)` exactly (frame 20 in the log); that frame pops the final entry,
applies `set_angle(mo->angle)` because the action is `GATHER`, clears `flags &
1`, kills the move — and the gather order is current again the same frame and
runs its own step the *next*. No `PathFinder` call, no RNG draw, no waypoint
but the goal. The move was queued by `do_gather` at the end of frame 3
(§6.3) — an order inserted inside the step runs the next frame — which is
the three quiet passes `docs/DATALAYER.md` saw.

---

## 4.9 The row, the jump, and what a diff now backs (2026-08-31)

**The whole `MOVEORDER` row is compared** (`OrderMismatch::Move` in
`rondata::diff`), field for field against every dumped move of both maps.
Until this item only `coll_x/coll_y` was, and the cost of that is the
lesson: East Indies' `1/4` was booked for three days as an order-list
*length* at frame 168, because the two sides had picked different farm
tiles on **167** and no comparison read the field that said so. §4.1's
table had been diff-backed since 2026-08-26 for run29's four states; this
is the same table asserted on every frame of a 1,850-frame capture.

Three of the row's fields are **reported and do not score**, each for a
stated reason, exactly as `UnitOrder::flags` is:

- `dest` — the original clears it on arrival, on a `go_around_building`
  failure, after `resolve_unit_collision` and on a collision at
  `coll_x/coll_y`. Three of the four are the pathfinder seam's own timing.
  `dest_x/dest_y` is compared on the frames `dest` says it is live, and the
  path stack scores outright.
- `last_x/last_y` — written only by a *successful detour*, the same seam.
- `facing` — the formation mirror, whose sign is an open question
  (`docs/GROUPS.md` §6.3).

**`goto STEP` lands past the pause check**, and it is worth stating as a
rule rather than leaving in §4.4's pseudocode. The straight-line check's
success jumps to `STEP`; the re-plan's `TAKE` goes to `STEP_IF_MOVING`
(`LAB_005f8c60`), **which is past the check too** (the export's
`do_move:699` → `:743`; the check at `:729` is the `else` of the whole
`masks & 8 == 0` block). Only a unit that *already* held `unit_masks & 8`
at entry reaches the check at all. So **a unit that re-verifies its line
this frame, or re-plans and verifies the new top, steps this frame, and
its collision `pause` does not tick.** The re-plan half was first read
the other way and is struck: East Indies' Supply Wagon `1/153` on frame
16009 re-plans with `pause` 15, steps (here a turn in place) and leaves
`pause` 15 with no stand draw (item 1383, `docs/AI.md` §101).

run10's `1/2` is the worked example, and the dump carries every field of
it. Frame 572: `resolve_unit_collision` writes `pause 3`, `coll_x/coll_y
40752/17630` and `dest 0`, and the unit stands at `(40728, 17640)`. Frame
**573**: `dest` is 1 again, `pause` is **still 3**, and the unit has moved
to `(40728, 17615)` — the fresh waypoint was verified and stepped in the
same frame. Frames 574, 575, 576: `pause` 2, 1, 0 with the position
unchanged, the three still frames. 577 steps.

**`coll_x/coll_y` is written into the order by the probe, not by the
step**, and `move_step` goes on writing its own fields through the same
pointer afterwards — so a port that steps on a copy has to take the pair
back or its next store undoes the probe. The arm that shows it is the
blocked stand while a turn is still owed (`docs/COLLISION.md` §4.3, §5),
and it was worth Great Lakes' whole order score: 791 → **1374**, with the
tick score and every unit's parting frame unmoved (item 115).

Ticking the pause on 573 costs one frame for the rest of that walk, and it
was worth **209 frames of the headline**: Great Lakes' ticks 572 → 781 and
its player 1 573 → 782, East Indies' 536 → 1373 orders. Both maps' tick
scores now sit one frame past their own word parting, which is what a
capture that holds position for exactly as long as it holds the stream
looks like.

---

## 5. Build, repair, garrison — and what a citizen does next

## 5.1 The structures

`BuildOrder`, `RepairOrder`, `BoardOrder`, `AwaitBoardOrder` are bare
`TargetOrder`s (`ox, whom, uid`; `get_type` differs); `GarrisonOrder` adds
`search`. `uid` is the target's `ObjectData::uid` at order time (`0xffff` if
either index is negative) — the liveness key `work` step 8 compares.

| adder | callers → `(pos, action)` |
|---|---|
| `Unit::add_build_order@005e5210(o, who, pos, action)` | `Group::action_swarm_around` (`QUEUE_LAST`, passed through), `check_build_order` (`QUEUE_FIRST, 1`), `Wall::process`'s AI recruiter (`QUEUE_NEW, 0`), `come_out` (`QUEUE_LAST, 0`) |
| `add_repair_order@005e4ff0` | `Group::action_repair`, `action_swarm_around`, `come_out` (`QUEUE_LAST, 0`) |
| `add_garrison_order@005e4080(o, who, search, pos, action)` | `Group::action_garrison`, `do_garrison`'s redirect (`QUEUE_FIRST`, `search = 1`), `come_out` (`QUEUE_LAST, 0`, `search = 0`) |

## 5.2 `Unit::do_build(order)@005eebf0`

`T = objects[whom][ox]`:

```
1  o < 0 or who < 0 or T not alive:
       kill; if a next order exists (type != NONE): return
       build_done(o, who, UNIT_GATHER_RESPOND_RANGE × 192); return
2  T already active (finished before I arrived):
       kill; if order_type() != NONE: check_build_order(); return
       if not OILPLATFORM and (AI-controlled (unit_masks & 0x40000) or worker_stance ∉ {0,1}): build_done; return
       if who != my owner: build_done; return
       if not T.type.is_gather_building or T is UNIVERSITY: build_done; return
       add_gather_order(o, QUEUE_NEW, 0); deselect; group = −1; return
3  not adjacent_to(o, who) (§10) or (my tile is inside T's footprint and T is not a FARM):
       f = order.flags & 4; kill
       Group{me}.action_swarm_around(o, MY OWN who, QUEUE_FIRST, BUILD_AT, f); return   // §5.4: the walk
4  set_anim(FARM ? CHAR_SOW : CHAR_BUILD); face the site
   unit_masks & 1 → return
5  amount = ACCEL_CONSTRUCT (100); T under attack and not (Koreans with KOREAN_BUILD_UNDER_FIRE): amount /= 4
   done = T.wall.do_construct(amount)                                                    // docs/CITIES.md §3.3
   if not done: return
6  kill; rest = order_type()
   if rest != NONE:
       if not gather building or UNIVERSITY or group < 0: check_build_order(); return
       Group::normalize(group); if count(COUNT_PEASANTS) < 2: check_build_order(); return
   if (OILPLATFORM or (not AI and stance ∈ {0,1})) and same owner and gather building and not UNIVERSITY:
       add_gather_order(o, QUEUE_NEW, 0); deselect; group = −1; return                  // the finished farm gets its builder
   if rest == NONE: build_done(o, who, UNIT_GATHER_RESPOND_RANGE × 192); return
   check_build_order()
```

`worker_stance` = `UnitData::get_worker_stance@006109f0` → `stance`
(`UnitData+0xb1`) if the type has one, else 0; **1 and 2 build and repair, 0
and 1 gather** (1 is the normal citizen).

**Steps 2 and 6 are `not AI`, and this crate read them as stance alone.**
Both gather arms here — and §5.6's — are `OILPLATFORM or
(`unit_masks & 0x40000` clear and worker_stance ∈ {0,1})`: **only a human
builder adopts the site it has just finished.** The AI's goes back through
`build_done`, whose own arm (§5.5) searches afresh and need not pick that
site at all. What hid it for a month is in the journal. run10's
frame 167 is the case that tells the two apart: the AI's `1/1` finishes a
farm and the original sends it to the Woodcutter's Camp instead.
**Diff-backed 2026-08-27** (item 47) — the building, the tile `(212, 93)`
and `dist_mod 4` all agree on the frame.

**The walk is not the order's.** `BuildOrder` owns no `MoveOrder` and calls no
`go_to`: a non-adjacent `do_build` kills itself and `action_swarm_around`
re-queues `[ExploreTo(spot) → BuildOrder]` in front of everything (§5.4); the
move runs to completion by its own rule, then the build order is current
again and re-tests adjacency. A move that falls short swarms again.

## 5.3 `Unit::check_build_order@00603470` — the queue of sites after one finishes

Walks the queue **with a cursor** while the order is `BUILD_AT` or `MOVE_TO`.
A move is **stepped over, not removed** — `current_node = current_node->prev`
— and the walk stops on a move that carries the action bit or is the newest
node. (The first reading hedged this as "the decompile's loop variable is
stale in one branch; medium"; the hedge is wrong and is withdrawn. The
listing is unambiguous: `0x6036df test byte ptr [ecx+eax+4], 4; jne` then
`0x6036e6 cmp eax,[esi+0xdc]; je`, then the advance at `0x6036fd`, with no
call between. The two arms differ only in which node the advance starts
from — the cursor for a move, the re-tailed head after a kill — which is what
made the decompiler's locals look stale. R3 C2.) Because the loop's own gate
is `BUILD_AT || MOVE_TO`, a swarm's **`EXPLORE_TO` ends the scan**. Every `BUILD_AT` reached is popped (`repath; kill`), and **the pop is the
front's**: `Unit::repath@005e29b0` kills every move-family order off the front (kinds 1, 2, 3, 4, `0x12`, `0x13`,
`0x15`), the stepped-over moves among them, and `Unit::kill_current_order@005e2cb0` re-points the cursor at the list's
first node (`+0xd4 = +0xdc->next`) before `remove_current`. So a stepped-over move outlives the scan only when it
breaks before any kill, and the build reached is the front when it dies (item 4555, diff-backed by run1786's units on
6669: the person's Citizen `3/55`, `[BUILD_AT 2041 finished, MOVE_TO, BUILD_AT 2042]`, ends with one order on 2042;
the crate killed at the scan's index, which the move's removal had left past the end, and collected 2042 twice) — its liveness test is
the **full** `target_exists`, `ox ≥ 0 && whom ≥ 0 && obj->flags & 1 &&
obj->uid == order.uid`, the `uid` included, unlike `do_build`'s (R3 C3) — and
if the target still exists and is not active its `o` is collected. Collection
stops after a site that is a city or answers two unresolved type slots, and
**the site it stops on does not get killed**: the `break` jumps out before
the `repath; kill`, so that site ends the pass with its original order still
queued *and* a fresh one re-added — a duplicate the next `do_build` disposes
of through its "already finished" branch (R3 C5, a finding neither reading
made). Then: one site → `add_build_order(site, QUEUE_FIRST,
1)`; several → `Objects::find_units(SEARCH_FRIENDLY, UNIT_BUILD_RESPOND_RANGE ×
192, FILTER_BUILDREPAIR)`, count per site the friendly units whose action is
`BUILD_AT` on it — **excluding the counting unit itself** (`:132`
`this_00->o != this->o`; `find_build_spot`'s otherwise identical count does
*not* exclude self — R3 C6, F2) — swap the least-crowded site to the front, re-add all with
`QUEUE_FIRST, 1` in reverse — least-crowded first, then original order, all
with the action bit, all ahead of whatever else was queued.

## 5.4 `Group::action_swarm_around(o, who, pos, BUILD_AT|REPAIR|GATHER, action)@0070fbe0`

Per member (land and sea in two passes; **an air member gets nothing at
all** — not a plain move, as the first reading had it): skip a busy member;
**a carrier of peasants is kept, not skipped** (the first reading inverted
this); and — for a gather building under `BUILD_AT` — one already gathering
is skipped **only when `spare != 0`**. The legal `what` values are
`BUILD_AT` and `REPAIR` **only**: a `GATHER` reaches
`Error::report("ILLEGAL SWARM AROUND ORDER")`. All four are the second
reading's (`docs/audit/2026-08-21-orders.md` R3 S3–S5, S8), and each was a
clause the first reading had backwards. `R = min(x_size, y_size) × 0x60 + 0x30` (the footprint
from `BuildType +0x234/+0x238`; a dead target uses the unit type's), **halved
for a FARM** under `BUILD_AT`; `find_nearby_spot(site, R, …, FILTER_NOT_ME)`
(§10) → a free spot around the site, and for `BUILD_AT` the spot is pushed
`0x30` further from the site's centre on each axis and re-validated with
radius 0; `add_move_facing_order(spot, angle, mode = BUILD_AT ? 1 | (human ? 0
: 2) : 1, pathed 0, pos, action…)` — in the dump the order this creates is an
**`EXPLORETOORDER`** (type 3). **That `angle` is `find_angle(site − spot)`,
from the spot the ring returned and *before* the `BUILD_AT` nudge** — the
builder arrives facing what it will build — and **not** the ring's own sweep
bearing, `find_angle(unit − site)`. The decompiler prints both calls with the
same locals (the pair travels in `ecx`/`edx`); the listing settles it
(`7103f3`, `710415`, `71021a`). Diffed, §4.9; for `pos == QUEUE_LAST` on a member whose
action is `GATHER` with `action != 0`, the pos becomes `QUEUE_NEW` (the gather
is pre-empted); then `add_build_order(o, who, QUEUE_LAST, action)` (or
`add_repair_order`), and for `BUILD_AT` the site's `build_masks &= ~0x2000`.

Four additions from the second reading (R3 S1, S6, S9, S10): a `QUEUE_FIRST`
swarm is a **re-entry that halts the group first**; a barge or a carried unit
has its footprint substituted (built: `docs/AI.md` §151); the scratch group closes with an
`action_move_to`; and the members' spots deconflict **through
`find_nearby_spot`'s own occupancy test**, not through any geometric
spreading — which is why two builders never need a formation.

## 5.5 `Unit::build_done(o, who, range)@00603bf0` — what a builder does next

```
if length > 1: return                                     # more orders queued: they run
AI (unit_masks & 0x40000): find_build_spot() or find_repair_spot() or (starting_resources != 8 and find_gather_spot(range)); return
stance ∈ {1,2} and find_build_spot(): return
stance ∈ {0,1}: if find_gather_spot(UNIT_GATHER_RESPOND_RANGE × 192): group = −1; deselect; return
stance ∈ {1,2} and find_repair_spot(): return
if o ≥ 0 and who == me and T is a gather building, not UNIVERSITY, not OILPLATFORM, and num_gatherers(T) < gather_max:
    add_gather_order(o, QUEUE_NEW, 0)
```

**`find_build_spot@00603e20`** (§5.10 is the two searches it makes): range
`UNIT_BUILD_RESPOND_RANGE × 192`, `× 384` on `get_worker_stance` 1 or 2 —
a type with no worker stance type reads 0 and never doubles;
`find_builds(SEARCH_FRIENDLY, range, 0x200, FILTER_CONSTRUCT)`; keep own
sites whose `build_masks & 0x20` is clear; if any: count the builders on
each from a second search, `find_units(…, range, 0x200,
FILTER_BUILDREPAIR)`, keeping a unit whose **action** is a `BUILD_AT` on
one of them and counting it once (the scan `break`s on its first match);
take the fewest — ties → first, the min-search being a strict `<` up from
index 0 — and `swarm_around(site, QUEUE_LAST, BUILD_AT, 0)`; return 1.
**The two passes meet on numbers** (item 5092): the kept list is each
site's `+10` (`o`), and a unit counts when its action's target (`+0xd8`)
holds that number at `+8` and the builder's owner at `+0xc`. No `uid` is
read, so a `BUILD_AT` on a dead site counts on the newer site that took its
number. Diff-backed: run2095's `2/39`, `2/43` and `2/53` hold `(2032, uid
85)` on 5019 where 2032 is a fresh site of uid 243, and theirs sends `2/9`
to 2041; row 67 of the sixteenth comes whole on all 6,071 states with it.

**The tail reads `o`'s slot dead or alive** (item 5240, `docs/RECGAME.md`
§119): no vslot `+0xc` is asked between `o ≥ 0` and `add_gather_order`, so
`do_build`'s dead-site arm, which calls `build_done` with the dead site's
`o`, hands the builder a gather on the corpse. Diff-backed: the
twenty-fifth's row 28, who 0's Citizen `0/4` on its Oil Well `0/2012`, dead
on 5401, `GATHER` with `goto_build` on 5402 (run2446).

`find_repair_spot@00604320` is §5.10 too; `find_gather_spot` is §6.6.

## 5.6 `Unit::do_repair(order)@005ee420`

`set_anim(CHAR_REPAIR)`; then:

```
T.damage == 0 → kill; not AI: (same owner, no next order, stance < 2, T a gather building, not UNIVERSITY*) → add_gather_order(o, QUEUE_NEW, 0); AI: find_repair_spot(); return
who != me and not mutual allies → as above
not a building → kill;  not active (unfinished) → kill
under attack and not (order.flags & 4) → kill;  tile territory owner ∉ {nobody, who, ally} → kill
not adjacent_to → f = flags & 4; kill; Group{me}.action_swarm_around(o, who, QUEUE_FIRST, REPAIR, f); return
unit_masks & 1 → return
period, helpers++, amount, the price, T.repair_damage(amount)        — exactly docs/CITIES.md §9.3
```

(\*the `is(…)` literal is lost in the decompile; UNIVERSITY by analogy with
`do_build` — one listing look.)

**A closed site reads `damage == 0`** (item 5070): `T` is the slot
`objects[who].list[o]` (`local_1c`), dead or alive, and its `+0x24` is
`ObjectData::damage` (`types.txt`). `Object::close@00647160` writes
`damage = 0` at `LAB_006471f6`, on every close, so a repairer whose site has
closed takes the first line — kill, then `find_repair_spot` for an AI unit —
and never reaches the `+0x1c`/`is_active` kill below it. This crate had kept
a closed building's `damage` at its hits and took the bare kill;
`Sim::close_building_for` now zeroes it (`health`, this crate's own figure,
stays 0). Row 97's who=2 Citizen `2/133`, holding a `REPAIR` of the Tikal
`2/2030` closed on 5028, takes `MOVE_TO` (2520, 32904) and `REPAIR` `2/2011`
on 5034 as theirs does. *Diff-backed*
(`row_97_s_repairer_of_a_closed_tikal_finds_the_next_repair_on_run2055`;
`print_ranges` on run2055 reads 0 ranges over 5033..=5279). **Not
established**: the same write zeroes a closed unit's `damage`; whether
ours' dead units read 0 to every reader is not checked, and no reader of a
dead unit's has parted (5070a).

## 5.7 `Unit::do_garrison(order)@005e6b80`, `kill_garrison_order`

The gates are `docs/CITIES.md` §6.4 verbatim. The order-side facts it does not
state: the helicopter/AIRBASE branch kills the garrison order and adds a
strafe (`QUEUE_FIRST`) or, if the airbase is full, a `MoveOrder` to it.
**Not adjacent**: `add_move_order(spot, 1, 0, QUEUE_FIRST, 0, …)` with the spot
from `find_nearby_spot` on the ring `min(x_size, y_size) × 0x60 + 0x30` (a
DOCK: `0x1b0..0x330`), retried with `ignore_units` 1 (built, item 4937); **the garrison order stays in the
list behind the move** — no swarm, no re-add; no spot → kill. **Admitted**:
`go_inside(captain, o, who, 0)`, then `kill_garrison_order(captain, 0)@
005e2bd0` — from the captain down the `o_down` chain, each unit whose action
is `GARRISON` is `repath`ed and killed. **Full**: with `search != 0` and a city
whose `city_flags & 1` is set, `find_garrison_build(city, who)@00605040` (the
city's building chain, active, with room for `num_inside + control_cost`,
`can_garrison`, nearest by `vector_dist`) → kill and `add_garrison_order(b,
who, search = 1, QUEUE_FIRST, action)`; else kill.

## 5.8 `go_inside`, and `come_out`'s rally orders

`Unit::go_inside(o, who, chain)@0061a2e0`: climb to the captain; `Object::
insert_inside`; deselect; **if the container `is_unit` and `uber_size > 1`: a
`QUEUE_NEW`-style clear of the orders** — a squad boarding a *transport* drops
its orders; `docs/CITIES.md` §6.5 says "entering a building", and the gate is
the container being a unit (the vslot at `+0x18`; a `Build`'s is the folded
`return 0`). Followers recurse with `chain = 1`.

`Unit::come_out(chain)@00617c10`: placement per `docs/CITIES.md` §6.5 — for a
unit inside nothing (the starting citizens, §9), `find_nearby_spot` around its
own position with `min = block_radius` (`ObjectTypeData+0x240`), `max =
block_radius + UNIT_DISEMBARK_DISTANCE`, `FILTER_NOT_ME`, and `set_new_location`
there: **the citizen steps off the building's footprint to the nearest free
spot beside it** (§10 for the candidate order). An AI unit that is not a
citizen/scholar/plane then clears its orders. Then the **rally point** (the
building's `GatherPointList`, §6.1 — `action 3` = an object `(o, who)`, else a
point): for each point, `B = find_any_building_at(tile, FILTER_SEEN)`:

- a **citizen** and `B` a building: not active and same owner →
  `add_build_order(B, QUEUE_LAST, 0)`; `damage == 0`, an object-kind point, `B`
  active, a gather building, not UNIVERSITY, same owner →
  `add_gather_order(B, QUEUE_LAST, 1)`; damaged → `add_repair_order(B,
  QUEUE_LAST, 0)`;
- a **scholar**: object-kind, `B` active, a gather building and UNIVERSITY,
  same owner → `add_gather_order(B, QUEUE_LAST, 1)`;
- a **caravan** and `B.is_trade` and not enemy → `add_trade_order`;
- otherwise `B` alive, a building, active, ally, `garrison_limit > 0`,
  `can_garrison`, object-kind → `add_garrison_order(B, 0, QUEUE_LAST, 0)` for
  me and my `o_down` chain;
- an enemy `B` and I can attack → attack orders (`QUEUE_LAST, 1, 1`) for me
  and the chain; a scout → a move; a type that cannot attack it →
  `ATTACK_TO`/a move;
- no building: an enemy unit at the point → attack; else `MOVE_TO`, or
  `ATTACK_TO` when the tile holds a `0x1ab`/`0x1ac`/DOCK type.

A point that yields no task becomes a `move_facing_order(QUEUE_LAST)` and the
loop continues — the waypoint chain. At the end an AI unit is `add_to_army`
on a frame chosen by `game_random`; a land citizen leaving an OILPLATFORM is
put into a fresh `TRANSPORTBARGE` first.

## 5.9 The idle citizen — `think_peasant`

`Unit::think@005f6e40` → `is_worker` → **`think_peasant(0)@005f5760`**:

```
T = AI ? 1 : by LeaderOptions[who] +0x8: 1→7, 2→12, 3→17, 4→32, 5→62, else 2       # the per-player idle-citizen option
if idle < T: return 0;  if idle != T and (idle − 2) % 5 != 0: return 0
AI (0x40000) and TypeIndex 0x32/0x33 — the base type, so no scholar: think_civilian_transport(1); 1 → return 1
not a scholar and (unit_masks & 0x400 or stance ∈ {1,2}) and find_build_spot(): return 1
stance ∈ {0,1} (or no stance type and 0): find_gather_spot(AI ? −1 : UNIT_GATHER_RESPOND_RANGE × 192) → deselect; human: group = −1; return 1
not a scholar: human with (0x400 or stance ∈ {1,2}) and find_repair_spot(): return 1
unit_masks &= ~0x400
AI: SCOUT §11.1's tail; find_repair_spot()
```

~~With the default option the gate passes at `idle == 2` — the third idle
frame — then every fifth increment (80 frames, phased by `o`).~~ **`T` is
the table's answer, not its index** (494, §21): option 2 selects **12**;
`else 2` is the out-of-range arm. `think_peasant(1)` from a `THINK` order
has no gate. An AI-controlled citizen (`unit_masks &
0x40000`) uses `T = 1` and an unlimited gather range; both landed
2026-08-30, `docs/SYNC.md` §3.16. The colonist line landed
2026-09-01, word 3978 (`docs/TRANSPORT.md` §7, SYNC §3.23). **The
human's repair line returns ahead of the clear**, so a human builder that
finds a damaged building keeps `0x400`; it landed with item 4859, the 2017
sample's Citizen `3/178` on 17679 (`docs/RECGAME.md` §7.1). *Diff-backed*
on run1844's ranges. **Not established**: every split here is the unit's
`0x40000`, and ours' `think_peasant` asks the leader's `ai_driven`; the two
part only for a defeated computer's citizens, which no capture has shown
idle (4859a).

`Wall::process@00640450`: every 32 frames phased by `o` an unfinished AI
~~site~~ **wonder or undamaged fort** wants `max(4, helpers)` builders and
recruits the nearest not-busy citizen (a gatherer is not busy) →
`add_build_order(site, QUEUE_NEW, 0)`: `docs/AI.md` §69, item 715. It then
resets `helpers` and `build_masks & 0x800` (`docs/CITIES.md` §3.3).

---

## 5.10 The searches a builder makes — `find_builds`, `find_units`, `find_repair_spot`

**The two searches, read 2026-09-03** (item 194).
`Objects::find_builds@0065a120` and `Objects::find_units@0065a620` each have
two paths and pick between them on cost: `n = (range + 0x2ff) / 0x300` — the
range in **cells**, rounded up, a cell being four tiles — and the circle path
runs while `circle_radius[n]` is no more than `game->num_def_builds` for the
one and `game->total_units` for the other. `num_def_builds` is a flat **200**
(`Game::init_data@0058dca0`, beside `num_def_units = 200`; it is the
per-player object-array size, which is why a building's `o` is `2000 + i`),
and `total_units` is the live count `Unit::init`/`Unit::close` keep — **for an
owner below nine only** (`Unit::init@00612100:379`, `Unit::close@0060ee50:69`:
the players and the animals, never an owner-9 flock bird or farm beast; item
1544, `docs/AI.md` §148). So the build search is always the circle for any
range a citizen uses, and the unit search is not: `circle_radius[3]` is 45 and
`circle_radius[6]` is 145, against 59 live units on run69's frame 2803 and 134
on run672's block 690.

The circle path walks `circle_x`/`circle_y` out to `circle_radius[n]` around
the searcher's own cell, takes each cell's object chain (`+8`/`+10` the head's
`(o, who)`, then `+0x2c`/`+0x2e` — the same `down`/`down_who` the dump
prints), and applies `Search::valid_search` and `Search::valid_filter`. **It
has no distance test at all**; the list path, which walks the per-leader
object arrays instead, keeps a candidate when `vector_dist − R <= range`, R
its `push_size` at sea and its `big_radius` otherwise, walking by leader and
object number (`65aa72..65aaa6`; twenty-fourth pass, group 9). The `0x200` flag is the
region gate. ~~The cell's `+4` against the query point's — and on the list
path `find_units` computes the query cell as `div_3_table[pos >> 6]`, a
**tile** coordinate indexed into the cell grid, where every other site uses
`>> 8`. That is the original's own arithmetic and is not reproduced here.~~
In `find_builds` it is the cell's `+4` against the query point's cell, on the
circle path per cell and on the list path per building. In `find_units` it is
`WorldData::get_tregion` at `div_3_table[pos >> 6]` — a **tile** region, the
coastal cell's `region2` for its water — of **each candidate unit** against
the query point's, on **both** paths: the circle walks every cell of the ring
and gates per unit, never per cell. Item 1563 built the circle arm
(`docs/AI.md` §155); item 1544 had built the list arm (§148).

`FILTER_CONSTRUCT` is arm 5 of `Search::valid_filter@0067dbb0`'s jump table
(the index is `filter − FILTER_TYPE`; the table is at `0067e57c` and the arm
at `0067dd54`, read from the PE because the decompiler prints the dispatch as
an indirect jump): `vtable+0xc` on the object, then `vtable+0x40` for what
`vtable+0x4c` is asked, **negated** — an object that is not active, which for
a building is a site still under construction. The polarity is settled by arm
6 next door, `FILTER_DAMAGED`, which is the same pair un-negated plus
`+0x24 damage != 0`. The `FilterIndex` enum is the PDB's:
`FILTER_ALL = 0`, `FILTER_TYPE = 1`, … `FILTER_CONSTRUCT = 6`,
`FILTER_DAMAGED = 7`, … `FILTER_BUILDREPAIR = 10`, … `NUM_FILTER = 24`.

**`find_repair_spot@00604320`**: a human
(`leader_flags & 4` set — `LeaderData::is_human@006ec170` is literally
`return leader_flags & 4`, which also settles §14's flag question) always
searches, at `UNIT_BUILD_RESPOND_RANGE × 192`, doubled to `× 384` on worker
stance 1 or 2; an AI searches at `× 192` flat and **only when its effective
difficulty ≥ 2** (per-leader in network mode, the lobby's otherwise), else
return 0 — the gate and the branch shape per audit R3 F3, third pass
2026-08-23. Then `find_any_building(SEARCH_FRIENDLY, range, FILTER_DAMAGED,
FILTER_NOT_UNDER_ATTACK)` whose tile's territory owner is nobody, me or a
mutual ally; `swarm_around(b, QUEUE_LAST, REPAIR, 0)`. ~~**Both read the number
under my own `who`**, never `find_who`, so an ally's find names my object of
that number, and with none alive the swarm refuses and the answer is 1
(item 5199, `docs/RECGAME.md` §77).~~ **`SEARCH_FRIENDLY` keeps my own
buildings alone** (item 5228, `docs/RECGAME.md` §108): `Search::valid_search@0067daa0`
is asked with the candidate's owner as `this` and `SEARCH_FRIENDLY = 1` as the
search, and that arm (`67daca`) answers 0 unless the owner is the searcher. So
the find is always mine, and reading it under my own `who` is no lookup.

### 5.10 `UnitData::stance` — the byte that means four things

`UnitData +0xb1` is one signed byte and §5.5, §5.9 and §6.6 all gate on it,
but it is not one quantity: **what it indexes depends on the type carrying
it**. `GroupData::get_stance_option@0070bab0` sizes the option array from the
same enum — six options for a combat unit, four for a worker, two each for a
caster and a packer — so a stance is always an index into a list whose length
its type fixes, and comparing the byte across two types is meaningless.

`StanceTypes` is the PDB's enum, whole:

```
STANCE_COMBAT = 0   STANCE_WORKER = 1   STANCE_CASTER = 2
STANCE_PACKER = 3   NUM_STANCE_TYPES = 4   STANCE_NONE = -1
```

**Which kind a type carries** — `UnitTypeData::get_stance_type@0061d350`.
The order is the whole of it, and it is not the order the names suggest:

```
role & 0x10000 (military):  unit_flags2 & 4 ? PACKER : COMBAT
TypeIndex 0x32..0x35:       WORKER          # the citizen/scholar four
(unit_flags2 & 6) == 2:     CASTER
otherwise:                  NONE
```

The military arm's return is written as arithmetic —
`-(uint)((unit_flags2 & 4) != 0) & STANCE_PACKER` — which is a **mask, not a
conditional**: a military type that does not pack falls out at `0`,
`STANCE_COMBAT`, and never reaches `NONE`. And because the military test is
first, the caster arm only ever sees civilians.

**The byte a new unit is born with** — `Unit::init@00612100:282–309`:

```
COMBAT:  leader_options[who].buildings
WORKER:  (leader_flags & 4) == 0 ? (game.info.starting_resources == 8) + 1
                                 : leader_options[who].peasants
CASTER:  ~(leader_options[who].flags[0] >> 4) & 1
PACKER:  ~(leader_options[who].flags[0] >> 3) & 1
NONE:    0
```

`leader_flags & 4` is `LeaderData::is_human@006ec170`, which this document
already leans on above. So the worker arm is **inverted from what the name
suggests**: the human takes their own `peasants` option and the *AI* takes
the lobby's `(starting_resources == 8) + 1`. `Unit::init` reads
`game->info.starting_resources` raw and not `get_starting_resources(who)`, so
the asymmetric-teams row under `GAME_RULES == 8` never reaches it.

**`LeaderOption`** is `LeaderOptions::list[who]`, 0x20 bytes, ten slots, and
`LeaderOptions::log_data@006f1480` prints four of its fields under the
executable's own names (`0xae1628`, `0xae1630`, `0xae156c`, `0xae1668`, all
UTF-16): `who +0x0`, `peasants +0x4`, `peasants_wait +0x8` (the idle option
this document tabulates below), `buildings +0xc`, then a `BitMask` whose
inline storage is `+0x1c`. `LeaderOptions::init@006f1d40` lays down
`peasants 0`, `peasants_wait 2`, `buildings 0`, and a mask cleared and then
given **bits 1 and 3**. Bit 4 stays clear, which is why a caster is born at 1
and a packer at 0 out of two adjacent bits of one byte. The only writers are
`CommandPackage::process_leader_options@009441d0` — a player's click — and
`ScenarioFuncSet::set_auto_peasant_level@009ff620`, which bounds the value to
`0..3`, writes `peasants`, and pushes it onto every `0x32`/`0x33` unit and
every `WORKER`-kind building the player already owns — the *local* player's
alone, and only on a change (§42.1).

**And then the trainer overwrites it** — `Build::train@0062f9b0:86–101`:

```
if get_stance_type(new unit) == get_stance_type(this building):
    Unit::set_stance(new unit, this->stance, 0)
```

A building carries its own stance at `Build +0x7e`, from
`Build::init@00629740:92–113`, which is the switch above with two arms
rewritten:

```
WORKER:  ((leader_flags & 4) == 0 && starting_resources == 8) ? 2
                                                             : leader_options[who].peasants
CASTER:  1                       # flat, not the complemented bit
```

`BuildTypeData::get_stance_type@006396c0` gives the building's kind: a
building that trains nothing is `NONE`; a city is `WORKER`, a fort `CASTER`,
`SIEGEFACTORY`/`FACTORY` (`0x1ae`/`0x1af`) `PACKER`, `MARKET`/`UNIVERSITY`/
`AIRBASE` (`0x1b4`/`0x1a4`/`0x1bf`) and `MISSILESILO` (`0x208`) `NONE`, and
every other trainer `COMBAT`. The city and fort tests walk `FROM`
(`is_city` = `is(VILLAGE, 0)`, `is_fort` = `is(FORTX, 0)`); the five type
indices are tested by **identity** and do not.

**That one difference between the two worker arms is the whole finding.** An
AI's *starting* citizens go through `Unit::init` alone and are born at **1**;
every citizen it *trains* comes out of a city, whose kind is also `WORKER`,
and takes the city's **0**. A human's are 0 either way. Two captures print
exactly that, on two maps:

| block | `0/1..0/5` | `1/1..1/5` | `0/0`, `1/0` | `who 8` |
| --- | --- | --- | --- | --- |
| run68 and run69, frame 0 | 0 | **1** | 1 | 0 |
| run68, frame 6595 (`1/6..1/15` trained) | 0 | 1 | 1 | 0 → and the trained ones **0** |

The scouts at `0/0` and `1/0` are the caster arm (`TypeIndex 0x45`,
`unit_flags2 & 6 == 2`) and gaia's objects are the `NONE` arm. run69's leader
flags say which player is which: leader 0 is `176160775` (`…111`, bit 2 set)
and leader 1 `176160787` (`…10011`, clear).

**Coverage.** The unit and building switches, the two stance-type functions
and `Build::train`'s override are **diff-backed**: `init_stance` is asserted
against every unit of both maps' first blocks
(`init_stance_is_the_original_s_on_both_maps_first_blocks`) and the trained
half against run68's 135-block window, where `stance` is now one of the
compared fields. Not established: what `buildings +0xc` is named for, since
`Unit::init` reads it for a **combat unit**; which option bit is which beyond
3 and 4; the `starting_resources == 8` arms of both switches, which no lobby
on disk reaches; and the two writers, neither of which is modelled — give the
sim either one and `Sim::build_stance`'s computed byte must become a stored
field.

---

## 6. The gather order

## 6.1 A registration, not a carry loop

Rise of Nations has no gatherer carrying a load back. Income is paid by the
economy from the building's **gatherer chain**: `BuildData+0x70 gather_down`
(the head, −1 empty) → `UnitData+0x92 gather_down` → … . `Unit::add_gather_
order` pushes the unit onto that chain **the moment the order is issued**,
`kill_current_order` pops it when the order dies, and the economy counts the
chain — `BuildData::calc_gather@0062d360` calls **`num_gatherers(this, 1, 1)`**,
which is: `count_inside(PEASANTS)` for an OILPLATFORM and `count_inside(
SCHOLARS)` for a UNIVERSITY (garrisoned gatherers), plus every chain member for
which `is_gathering_at(this, arrived = 1)` holds — a citizen/scholar on the
map whose **action** is a `GATHER` on this building **with `been_there`
set** — skipping decoys (`unit_masks & 1`).

**`is_gathering_at@00608880` matches on `get_action()`** — §3.3's walk —
not on the front of the list, and it is load-bearing. `do_gather` and `do_non_flat_gather` insert their walks as
`QUEUE_FIRST` moves *without* the action bit, so during every walk-out and
walk-back leg the front order is a `MOVE` and only `get_action` still finds
the `GATHER`. Under the "first order" shorthand a woodcutter would stop
counting the moment it set off — and be **pruned out of its own chain by
`check_gatherers`**. Two further details: the
inside-the-building match is **scholar-only** (`ptype[4] ∈ {0x34, 0x35}`;
G17), and `num_gatherers`' second argument is both the decoy filter **and** a
`count_inside` mode selector, `COUNT_TYPE + 2` (G13). This is `Site::gatherers`' real
source in `docs/ECONOMY.md`; the count is **`|{u in chain : u.first_order is
GATHER(this) and u.been_there and not a decoy}| + inside(PEASANTS on a
platform / SCHOLARS in a university)`**. ~~Every UI/AI caller uses
`num_gatherers(0, 0)`.~~ — **corrected 2026-09-03 (196): all but
`Animal::think_farm_animal`, which asks `(1, 0)`** (`docs/SYNC.md` §3.6).

The chain: `Build::add_gatherer@0062f640(o, who)` — same owner;
`num_gatherers(0,0) < gather_max` (`BuildData+0x80`); the unit exists, is on
the map, is one of `PEASANTS 0x32, PEASANTSKOREAN 0x33, SCHOLARS 0x34,
SCHOLARSKOREAN 0x35` — four **literal** type-index comparisons, not a lineage
`is`, so a modded citizen-alike outside those four indices can never join a
chain (R4 G9) — not already in the chain → `check_gatherers()` then
**push-front**. The capacity test runs **before** the prune, so a chain full
of stale entries refuses a new gatherer until something else prunes it
(R4 G10). `remove_gatherer@0062f8d0(o)`: unlink (walking stops at the
first dead unit); its second parameter is unread, and unlike
`check_gatherers` it clears the removed unit's `gather_down` in **both**
arms — `check_gatherers` clears it only on a head drop, so
`UnitData::gather_down` is not a reliable "am I registered" field; only the
walk is (R4 G11, G12). `check_gatherers@0062f710`: prune every member that is dead,
not `is_gathering_at(this)` or off the map. `is_gathered_by(o)`: membership.
`all_gathering@0062f570`: `check_gatherers`, then every member's first
order is a gather with `goto_build == 0` and `wait ≥ 0`; an empty chain is
true. A death leaves the chain (`Unit::close`'s `close_orders`, GOLDEN §52). `gather_max` comes from `BuildTypeData::max_gatherers@0063c430` — **1 for
a flat type** (`build_flags & 0x10000000`), else `calc_gather`'s slot output
(`docs/ECONOMY.md`'s open item).

**The chain is intrusive: one link a unit** (item 4505). The head is
`BuildData::gather_down` (`+0x70`) and every other link is the member's own
`UnitData::gather_down` (`+0x92`), an object number. Its writers are four:
`UnitData::UnitData@00606670` and `Unit::init@00612100:280` write −1,
`add_gatherer` writes the old head (`0062f6d6`–`0062f6e9`), and
`remove_gatherer` and `check_gatherers` splice. Nothing unlinks a unit from
a chain that still links to it, so a unit pushed onto a second building's
chain carries the first chain's walk into the second's, and the first
building's next prune drops every member not gathering there, the moved
unit's link left as it is. On the 2017 sample's 4247, computer 1's Citizen
`1/11`, behind `1/13` in `#2001`'s chain, was pushed onto `#2009`'s: the
units line's `1077 11 gather_down` reads theirs 8, `#2009`'s next, where a
list a building gave 12 (run1726, `SAMPLE_RANGES_1726`). Diff-backed there;
`Sim::gather_chain` is the walk. **Not established**: a link to a dead
number. The original resolves the link by object number, so a number
reused by a newborn makes the walk go through the newborn, whose own link
`Unit::init` reset; this crate links by slot and reads the dead occupant.
No capture has shown a chain across a reused number.

`gather_from` (`BuildData+0x98`, a `MiningList`) is filled once, at building
creation, by `Build::find_gather_tiles@00623350` — and **shuffled off the
sync stream** as it is. Specified, with its draw count, in
`docs/ECONOMY.md`, "The gather list, and its shuffle";
`do_non_flat_gather` ranks tiles by `i >> 2`, so that ordering is the order
the ground is worked in.

**`GatherPoint`/`GatherPointList` (`BuildData+0xb8`) are the rally point**, not
gathering slots: `GatherPoint {x, y, action}`, `action 3` = an object `(o,
who)`; written by `Group::action_gather_point`, `action_city_gather`,
`ScenarioFuncSet::set_rally`, `Build::train`; read only by `come_out` (§5.8).
Logged as `GATHERPOINT { X, Y, ACTION }` inside `BUILDDATA`.

## 6.2 `Unit::add_gather_order@0061a5c0(o, pos, action)`

1. `QUEUE_NEW` → the clear (§3.1). `unit_masks &= ~0x400`.
2. `get_obj(GATHER)`: `ox = o, whom = who`, `uid = objects[who][o].uid`,
   `build_type = its TypeIndex`, `tx = ty = −1`, `non_flat_gather = dist_mod =
   0`.
3. **If the target's type `is_gather_type`** (BuildType vslot `0x90`,
   `build_flags & 0x40`): **`Build::add_gatherer(this.o, this.who)` — the unit
   joins the chain now, before it has moved**. Then if the type is not flat
   (vslot `0x94`) and not a UNIVERSITY: `non_flat_gather = 1`, `dist_mod = MINE
   ? 10 : 4`. (`non_flat_gather` is write-only: set here, logged, never read.)
4. `flags` bit 4 ← `action`; the civilian-transport request if the regions
   differ; `orderlist.add`; `update_action`.

Callers: `Setup::build_units` `(site, QUEUE_NEW, 0)` (§9); `Unit::build_done`,
`do_build` step 2/6, `do_repair` `(o, QUEUE_NEW, 0)`; `come_out` `(rally_o,
QUEUE_LAST, 1)`; `find_gather_spot` `(best, QUEUE_LAST, 0)`; `Group::
action_gather` `(o, QUEUE_LAST or QUEUE_NEW, 1)` (the UI and the AI).

## 6.3 `Unit::do_gather(order)@005ef2a0` — the walk, the arrival, the stand

Shorthand: `b` the building, `n = b.num_gatherers(0,0)`, `max = gather_max`,
"kill" = `kill_current_order(0)`, "think" = `add_think_order()`, "move(x, y)"
= `add_move_order(x, y, 1, 0, QUEUE_FIRST, 0, …, −1, −1)` — acted on the next
frame.

```
go.whom != who                                → kill; return
b not a live building, or not activated       → kill; return
if !go.been_there and !b.is_gathered_by(u.o):                  # the retry for a unit refused at issue
    if n < max: (OILPLATFORM or a sea unit → arrival check); b.add_gatherer; if still not in → FAIL
    else FAIL
    FAIL: kill; think; if b is flat and !b.covers_tile(u.tile): move(b.x, b.y); return
if build_type == FARM: b.city < 0 → FAIL; farm = b[+0x78]
if build_type ∈ {MINE, WOODCUTTER}:
    every 128 frames phased by o*4: if n > max → kill; think; return
    do_non_flat_gather(go); return                                 # §6.4
if build_type != FARM:                                              # university, oil well, oil platform, …
    if !adjacent_to(ox):
        d = min(x_size, y_size)*0x60 + 0x30
        same domain (or cannot transport): find_nearby_spot(b, d, −1, 0, angle, NOT_ME, …) fails → kill; flags |= 0x10; return
        else (a boat): aim at the platform itself
        if !b.is_gathered_by(u.o) and not OILPLATFORM → been_there = 0; return
        move(spot); return
else (FARM):
    if !b.covers_tile(u.tile):
        regions differ and cannot transport → kill; flags |= 0x10; return
        n > max → kill; flags |= 0x10; return
        land unit and !b.is_gathered_by(u.o) → been_there = 0; return
        move(b.x, b.y); return                                     # the farm's centre, 48-snapped by the adder
ARRIVED:
if !been_there:
    n > max → kill; flags |= 0x10; return
    been_there = 1; leader_flags |= 0x2000000                      # the economy's dirty flag
    scholar → go_inside(ox, whom, 0); check_gatherers; kill; return
    citizen at an OILPLATFORM → (a carried citizen arrives as its barge) go_inside; kill; return
    otherwise check_gatherers                                       # and stay
every frame from here:
    AI citizen, every 256 frames phased by (o + frame + who), diff > 1, b damaged, not under attack, in a city
        → add_repair_order(ox, whom, QUEUE_NEW, 0); return
    build_type != FARM (the OILWELL): one worker a frame bumps b.recharging (build_masks & 0x800, docs/CITIES.md §1.3);
        set_anim(CHAR_FARM); face 0x40000000; set_new_location(b.x + 0x120, b.y, 1, 1); return
    FARM: §6.5
```

The two gates are the object's alive bit and `WallData::is_active`: an
unfinished or dead building kills the order. `SubObjectData::flags |= 0x10`
marks "could not reach" (`think` reads it). A unit that joined but is not in
the chain by the time it arrives (someone pruned it) gets `been_there = 0` and
waits without moving. University and oil platform gatherers **garrison** and
the order ends; `num_gatherers` then counts them through `count_inside`.
`wait, tx/ty, goto_build, dist_mod` are the non-flat machine's; nothing here
reads them.

## 6.4 `Unit::do_non_flat_gather@005f0170(go)` — wood and ore

Two sides, by `goto_build`. `W = is(WOODCUTTER)`; `rnd = Random::get
(game_random, 0, 0xffff)`.

```
if been_there: one worker a frame bumps b.recharging
u.group = −1
goto_build == 0:                                                   # out at / heading to the tile
    unit_masks &= ~0x78000000; if !been_there: been_there = 1; dirty
    if wait < 0:                                                   # "return to the camp"
        find_nearby_spot(b, d = min(x_size,y_size)*0x60+0x30, …) fails → set_anim(CHAR_CHOP_WOOD); wait = 20; return
        set_anim(CHAR_DEFAULT); move(spot); goto_build = 1; wait = 32; unit_masks |= W ? 0x8000000 : 0x20000000; return
    a = guy0.cur_anim; a == 0x1d → return                          # mining: nothing at all
    a == 0x19: wait--; if wait != 0 → return;  wait = all_gathering() ? −1 : 300 + rnd % 100; return   # chopping
    T = (tx*0xc0 + 0x60, ty*0xc0 + 0x60)                           # the tile centre
    if vector_dist(u, T) < 0x140:                                  # arriving at the tile
        wait--; if wait == 0: all_gathering() → wait = −1; return  # LAB_005f0ef1, before the facing
                             else wait = 100 + rnd % 50
        face T; add the tree/ore effect if none; set_anim(W ? CHAR_CHOP_WOOD : CHAR_MINE_ORE); return
    set_anim(CHAR_DEFAULT)
    find_nearby_spot(T, 0xc0, 0x100, 2, angle, NOT_ME, …) fails, or the spot is u.pos or avoid_x/y:
        tx = ty = −1; goto_build = 1; wait = −1; if dist_mod: dist_mod--; return          # give the tile up
    !b.is_gathered_by(u.o) → been_there = 0; return
    move(spot); unit_masks |= W ? 0x10000000 : 0x40000000; return
goto_build == 1:
    wait ≥ 0:
        adjacent_to(ox): wait--; been_there = 1 (+dirty); wait < 0 → return; face the camp; set_anim(W ? CHAR_DUMP_WOOD : CHAR_DUMP_ORE); return
        !b.is_gathered_by(u.o) and land → been_there = 0; return
        regions differ and can transport → move(b.x, b.y); return
        find_nearby_spot(b, d, …) ok → move(spot); return
        !been_there and vector_dist(u, b) > 0x600: find_nearby_spot(b, 0x600, …) fails → kill; return; move(spot); return
        wait = −1; return
    wait < 0: choose a tile
        if !been_there: been_there = 1; dirty
        set_anim(CHAR_DEFAULT)
        if tx < 0 or ty < 0 or !has_gather_access(tx, ty, who, 1, 0):
            dm = dist_mod; if mtn ≥ 0 and count < MTN_TINY_SIZE: dm = min(dm, 3)  # 620
            best = 9999999
            for i in 0..count: (x, y) = gather_from[i]
                if tdata[y][x].mask & 0x4000 and has_gather_access(x, y, who, 1, 0):
                    score = max(3, vector_dist(|x − b.tx|, |y − b.ty|)) * dm + (i >> 2)
                    if score < best: best, pick = score, i
            nothing → return
            move pick to the back of gather_from; go.tx, go.ty = pick
        wait = 400 + rnd % 200; goto_build = 0
        !W: unit_masks |= 0x40000000; wait = 1000000; return                                  # a miner stays out
        unit_masks |= 0x10000000; return
```

In plain terms: a woodcutter alternates 400–599 frames at a tile
(re-rolling 300–399 on the chop branch until every peer is out) with a walk
back to the camp for a 32-frame dump animation; a miner walks out once and
stays; `all_gathering` staggers the return trips. **Three sync-stream
draws** — `% 100 + 300` at `+0xcc3`, `% 50 + 100` at `+0xdad`, `% 200 + 400`
at `+0x54b`. `WorldData::has_gather_access@
006b4e50(tx, ty, who, 1, 0)`: the tile has `mask & 0x8000`, and at least one
orthogonal neighbour is neither terrain class `(mask & 0x30) == 0x20` nor
itself a resource tile (`& 0x4000`) **and stands in a cell whose `wdata`
owner is −1/`who`/an ally**. ~~its `wdata` owner is −1/`who`/an ally~~ — that
is the `param_4 = 0` arm (`total_gather_access`'s); with `param_4 = 1` the
tile's own cell is never asked (`006b4e50`'s `param_4 != 0 ||` short-circuits
it) and the owner test moves to each neighbour (item 4824, run1848: row 48's
Citizen `0/6` on 11623 held (183, 176), whose one open neighbour (183, 175)
lay in who=1's cell; theirs gave it up and took (186, 177), as ours now does,
`Sim::has_gather_access_to_stand`). Diff-backed by row 48, whole to 12,001.

**Five lines the implementation has drifted from, each caught by a
differential check and never by a reading** (`docs/JOURNAL.md`, 2026-08-26,
2026-08-27, 2026-08-30 and 2026-08-31). As rules:

- **`guy0.cur_anim` is read before the tile is, and it decides the
  frame.** The two wait branches above are not one branch: the chopping
  guy's is `% 100 + 300` at `+0xcc3` and it is where a woodcutter spends
  every reroll after its first frame at the tile; the arrival's is
  `% 50 + 100` at `+0xdad` and run39 does not reach it once in 1,850
  frames. Merging them and rolling the arrival's formula puts a
  woodcutter's clock at a third of the original's, and **a draw count
  cannot see it** — both sites draw exactly once. A miner's `CHAR_MINE_ORE`
  returns before everything, so its `wait` never moves at all.

- **The camp arrival** is `wait--`, `been_there`, `wait < 0 → return`, face,
  `CHAR_DUMP_*`, and no third `set_anim` — the listing at
  `5f0b5e`–`5f0b89` holds the two dumps and nothing else.
- **`set_anim(CHAR_DEFAULT)` runs before** the tile approach's
  `find_nearby_spot` (`+0xfd4`).
- **`unit_masks & 0x78000000` is what a carrying walk is**, and the four
  `|=` above are its only writers (`Unit::think:82` and
  `kill_current_order:107` clear it). Reading `goto_build` instead makes a
  citizen's first walk to its camp a `WALK_WITH_WOOD` and costs the
  arrival stand at the end of it — `docs/ANIM.md` §4, step 4.
- **A walk goes in *front* of the order that issued it, and the order is
  still the order.** The function holds `go` for its whole body, so the
  `goto_build = 1` / `wait = 32` written after `add_move_order(…, 1, …)`
  land on the gather order, not on the move now ahead of it.
- **The tile choice's filter is not optional** (`005f0575`): a candidate is
  scored only if it still carries `mask & 0x4000` *and* `has_gather_access`
  holds for it, and when nothing passes, the function returns before
  `wait = 400 + rnd % 200` — no tile, and no draw. Without it a woodcutter
  is sent to the tile in the middle of its own forest, which has no
  orthogonal neighbour to stand on; the `else` arm re-chooses on the same
  test, so a held tile that loses its access is given up too (`005f0655`).

The three `CHAR_DEFAULT` sites are marked (`anim::SITE_STAND_GATHER`
`+0x10f`, `SITE_STAND_TILE` `+0xfd4`, `SITE_STAND_RETURN` `+0xb99`) and so
are the three draws (`SITE_TILE_WAIT` `+0x54b`, `SITE_WORK_WAIT` `+0xcc3`,
`SITE_ARRIVE_WAIT` `+0xdad`). The order's whole row — `tx`, `ty`, `wait`,
`goto_build`, `been_there`, `dist_mod` — is diffed against the dump's on
every frame (`OrderMismatch::Gather`), which is what makes the next drift a
failure rather than a reading.

Two diffs stand on this section.
`run39_s_woodcutters_reroll_on_the_chop_branch_not_the_arrival_s` is the
sharper: every rise in a dumped `wait` over run39's 1,850 frames must be
produced by the value the trace's draw on that frame returned, **under that
site's own formula** — 24 rerolls, 19 at `+0x54b` and 5 at `+0xcc3`, none
at `+0xdad` — and then the whole row against the record, ~~16,152 fields
to frame 897~~ **26,094 to 1,686** (2026-08-31; items 106 and 109 each
walked past that wait without touching it). It needs no simulation for its
first half, so it names the sites from the original alone.

The dump's woodcutter citizen (§4.8): frame 1 — `goto_build 1, wait 0`,
adjacent, `wait → −1`, `been_there = 1`; frame 2 — a tile (`wait = 400 +
rnd % 200`, `goto_build = 0`); frame 3 — outside `0x140` of the tile
centre, `find_nearby_spot(T, 0xc0, 0x100)`, `move(spot)`; frame 4 — the
move steps. That is its `(4008, 28296)`.

## 6.5 The farm (`do_gather`, FARM, arrived)

`ft` is `FarmStruct+0xbd` — 1 is the **pasture**, which grows no crop, is
skipped by `Farms::inc_time` and carries five animals of owner 9
(`docs/SYNC.md` §3.6).

```
ft = FarmsData::get_farm_type(farm)                    # farm_type & 1
ANIMAL_FARM: set_anim(CHAR_SOW); every 256 frames phased by (o*7 + frame + who):
    move((cx + 1 + GameAccess::rnd(xs/2)) * 0xc0 + 0x60, (cy + 1 + GameAccess::rnd(ys/2)) * 0xc0 + 0x60); return
dx, dy = u.tile − b.tile_corner(); out of the footprint → dx = dy = 1
state = farms.farm_data[farm].status[dx][dy]           # NOT [dy][dx] — see below
0: guy0.cur_anim != '$' → as 1;  else → new tile
1: set_anim(CHAR_SOW); Farms::grow(farm, dy, dx); return
2: guy0.cur_anim != '#' → set_anim(CHAR_REAP); Farms::snip(farm, dy, dx); return;  else → new tile
3: set_anim(CHAR_REAP); return
new tile: move((cx + GameAccess::rnd(xs)) * 0xc0 + 0x60, (cy + GameAccess::rnd(ys)) * 0xc0 + 0x60)
```

**`guy0.cur_anim` is the guy's live byte, and it is what decides the
switch** (2026-08-31, item 84). The test is
`*(char *)(**(int **)&this->field_0xf4 + 0x9c)` at `005eff5e` and
`005eff8a` — `UnitData::guys[0]`, then `GuyData +0x9c cur_anim`, named by
the type record. It is not a flag this branch keeps: **anything at all**
that plays an animation on the farmer between two farm frames changes what
the switch reads. A walk, an idle, and — the case that pays — the blocked
stand `Unit::move_step+0x823` plays before its give-up tests
(`docs/COLLISION.md` §5), which sets the byte **without the body moving a
unit**.

That is the whole of run33's word from 780 to 986. The AI's `1/4` stands
on farm cell 7 reaping it; `Farms::inc_time` decays the cell to empty
under it on 777; on 778 it is an empty cell under a reaper, so the switch
sends it to a new tile; on 779 its walk is blocked and the stand replaces
the reap. On 780 the original's cell 0 arm reads a byte that is no longer
`'$'` and sows. A model that remembers "this farmer was reaping" until it
takes a step re-picks that cell for ever — two draws every other frame,
and a farm that never falls under `Farms::inc_time`'s five-empty gate
(`docs/SYNC.md` §3.3), so a seventh farm draw a frame on top. Both
symptoms are one byte.

**The modulus is the type's own footprint** — `ObjectType::x_size`
(`+0x234`) and `y_size` (`+0x238`), 4 and 4 for the farm, lost by the
decompiler because `GameAccess::rnd` takes it in `ecx`. All four loads are
in the listing: `005efff9`/`005f0004` for the crop, `005efdd8`/`005efde5`
for the pasture, which halve each — so the herder gets one of the *inner*
four tiles, hence its `+ 1`, and the farmer any of the sixteen. run13 had
measured 4 off the dump's goals first (`docs/SYNC.md` §4.1).

**`GameAccess::rnd@0043cca0(n)` is `Random::get(game_random, 0, 0xffff) % n`**
— the sync stream, and `n ≤ 1` answers 0 *without a draw*; `docs/COMBAT.md`
§10 calls it unsynchronised and is wrong. `Farms::grow@008d91c0` sets `state = 1` and adds **`0.005f` to a
`float[4][4] percent`** until it reaches `1.0f`, then `state = 2`; `snip`
turns 2 into 3; what regrows 3 → 0 (`Farms::process`, presumably) was not
read, so a float accumulator sits upstream of the sync RNG.

**The clock is 101 frames, not 200** (`docs/SYNC.md` §3.3).
`Farms::inc_time@008d8600` adds a *second* `0.005f` to every growing cell
each frame, so a farmed cell takes two adds a frame, and `0.005f` in single
precision first passes `1.0f` on the **201st**: `grow`'s add on frame 100
is that one, the cell ripens under a still-sowing farmer, and the next
frame is the "new tile" above with its two draws. `'#'` is the **sow** animation
(index 35, the one every farmer shows) and `'$'` the reap, so case 2's
"not `'#'`" is *not sowing*; regrowth from 3 is `−0.01f` a frame, 101
frames to empty. The clock is `farms.rs`, and a **pasture has
none**: `inc_time` skips it, so a herder run through the crop switch would
reach the ripening on the two hundredth frame rather than the hundredth.

**The cell is `status[dx][dy]`, index `dx·4 + dy`, not the transpose.**
`FarmStruct` holds `float[4][4] percent` at `+0x8` and `uchar[4][4]
status` at `+0xac`, and three addressings name the same byte:
`do_gather`'s switch at `005eff54` reads `(dx + farm·0x30)·4 + 0xac + dy`;
`Farms::grow(farm, dy, dx)@008d91c0` — note the argument order — writes
`(farm·0x30 + dx)·4 + 0xac + dy`, and `snip` the same; `inc_time` sweeps
`4·dx + dy`, `dx` inner. The dump prints them in that order too.

**Coverage**, all diff-backed. The animation byte:
`an_empty_farm_cell_is_sown_unless_the_guy_is_still_reaping` (two sims
differing in that byte alone, made to fail on the flag it replaced) and
`run33_s_long_trace_says_where_the_word_parts`, whose word moves 780 →
986 with it. The cell index and the clock:
`run12_and_run13_s_farm_records_are_the_original_s_cell_for_cell` (every
cell of run12's frames 1–3 and run13's 95–104 against `Farms::log_data`)
and `run14_s_frames_match_the_trace_draw_for_draw` (every re-target of
that capture — 101, 199, 201, 211, 217, 218, 220, 241 — draw for draw).
The pasture arm: `a_pasture_herder_walks_only_on_its_own_256_frame_phase`
against run39's record — 42 dumped steps in four runs, each opening the
frame after a phase frame, and all seven phase frames spending the pair in
the trace (`docs/SYNC.md` §3.15).

## 6.6 `Unit::find_gather_spot(range)@005f5170`

Walk the owner's buildings: keep those that exist, are active, `is_gather_
type`, not neutralised, university-iff-scholar, with `num_gatherers(0,0) <
gather_max` **or `is_gathering_at` this building already** (the unit's own
action, not membership of the gatherer chain), in the unit's `tregion`; a
citizen standing in a city skips a building of *another* city when its own
city's population is `< 2`, **or** when `mypop <= otherpop + 2` — i.e. it
crosses to the other city's building only when its own city is more than two
more crowded than that one (`find_gather_spot@005f5170:108`; `CityData
+0x5a free` plus `+0x5c gatherers` is AI bookkeeping and an input to
`crates/sim`); within `range` if `> 0` — **a scholar ignores `range`
entirely**, the caller's value being kept only `if (!bVar2)` where `bVar2` is
the `SCHOLARS`/`SCHOLARSKOREAN` test (R4 G42) — score as below; take the max
with a **strict** `best < score` from a starting `0`, so the first maximum
wins a tie and a building scoring zero or less is not a candidate at all; if
not already gathering there → `add_gather_order(best, QUEUE_LAST, 0)`.
Integer division throughout.

**The score is cap headroom, not rate** — read as "the leader's per-good
rate" here until 2026-08-29, and it is not:

```
value = 0
for g in the six goods:                      # iVar7 = 0x30, 0x34 … 0x44
    if not type_avail(g, 1):        continue
    if not building.is(best_gather_type(g)): continue
    if over_cap[g] != 0:            continue # +0x4c, key 0x8932
    value += resource_cap[g] - income[g]     # +0x30 key 0x1281, +0x94 key 0x90236
    if has_tribe_bonus(0x16) and g != KNOWLEDGE:
        value += 0x640                       # dutch_interest_cap × 16, a literal here
score = value * 500 / (dist / 0xc0 + 2)
```

The three fields are `LeaderDataEncrypt`'s, all written by
`Leader::do_gather` (`docs/ECONOMY.md`), the first two in sixteenths — so
the term is **the unused part of the commerce cap** for the good this
building gathers, and the citizen goes to whichever good the player is
furthest from maxing out. `over_cap[g]` is nonzero only where that good's
income was clamped this frame, which drops an already-maxed good's buildings
out of the search rather than merely scoring them low. `dist / 0xc0` buckets
by the tile, so ties are the common case and the numerator decides them.
The story is in `docs/JOURNAL.md`, 2026-08-29.

## 6.7 How a gather order ends

`kill_current_order` on a `GATHER` (§3.2) → `Build::remove_gatherer`. The chain
also self-prunes: `check_gatherers` on every `add_gatherer` and on arrival;
`num_gatherers` ignores a member whose first order is no longer a gather at
this building, so a citizen re-tasked without a kill stops counting at once.
Building destroyed: `do_gather` kills on `!exists || !is_active`; `work` step
8 kills on a `uid` mismatch once the slot is reused. Full: `add_gatherer`
refuses; `do_gather` kills and queues `THINK` → `think_peasant(1)` →
`find_gather_spot`.

---

## 6.8 `Unit::think_fish@005f4c60` — where an idle fishing boat goes

Established 2026-09-01 from the decompile, the listing and the PE, and
**diff-backed on three frames of run54/run58** — 4462, 4871 and 4948, the
whole life of the AI's first Fisherman `1/14`. It is the head of `think`'s
tail (§2.4 step 5) and nothing below it had ever been built; it is what
East Indies' word sat on at 4462.

`Unit::think` reaches it at `+0x6a6` behind `is(0x13d, 0)` — the
`FISHERMEN` lineage — after the mod-32 tail gate, and a `1` back ends the
think. Everything below (`think_merchant`, `think_carry`, `add_to_army`,
the scout tail) is therefore unreachable for a fishing boat.

**The head, and who skips it.** If the type packs (`unit_flags2 & 4`) and
the unit is **not** packed (`unit_masks & 0x80000`) — `calc_gather` is
§6.10:

```
if ((o + frame) & 0x3ff) != 0: return 0            # once in 1,024, phased by o
r = calc_gather(…, &n, …)
unit_masks = n ? unit_masks | 0x20 : unit_masks & ~0x20
if r != 0: return 0                                # it can still gather here
```

A **packed** boat skips the whole block and searches every time it is
called. That matters more than it looks: `Unit::init@00612100:376` gives
`unit_masks |= 0x80000` to every type with `unit_flags2 & 4`, so a
Fisherman is **born packed** and searches on its first idle frame — run58's
`1/14` comes out of the Dock on 4461 and searches on 4462, where the
1,024-frame gate would have refused it (`14 + 4462` is not a multiple of
1,024).

**The walk.** `region = get_tregion(unit.tile)` — the *alternate* one, so a
boat on a coastal half-land cell answers its **sea** region — then the 289
offsets of `move_x/move_y[0 .. 0x121]` around the unit's own **cell**
([`crate::world::MOVE_289`]), in table order. A candidate is kept when all
three hold:

- `WData.flags & 0x100 == 0` — not a coastal half-land cell;
- `WData.land` is 1 or 2 (`SANDY` or `OCEAN`);
- `WData.region == region` — the raw field, against the unit's `get_tregion`.

Then, per kept cell, in this order:

```
good = find_good_at(cell, who, 0, 0)               # the cell's chain terminator
if good >= 0 and WData.down >= 0 and WData.down_who < 8 and WData.down != o:
    continue                                       # somebody else's claim; no draw
num  = good >= 0 ? 1_000_000 : 0
dist = max(1, |cx − x| + |cy − y|)                 # Manhattan, in cells
score = num / dist + rnd(60) + i                   # `i` is the ring index itself
if best_score < score: best, best_score = i, score
```

Three things in that line are load-bearing and all three are diff-backed:

- **`+ i`.** With no good anywhere every numerator is zero, so the score is
  `rnd(60) + i` and the *last* accepted index all but always wins. That is
  frame 4462: 54 accepted cells, 54 draws, and the winner is index **288**.
- **`move_y[288]` is `−16`.** The last entry of ring 8 is stored with the
  wrong `y` — `(−8, −16)` where the square wants `(−8, −7)` — so an empty
  sea sends a fishing boat sixteen cells north, out of the square it just
  searched. `1/14` is at cell (57, 55) on 4462 and its move order is to
  (49, 39). `rondata::pe` checks the whole table against the executable.
- **`OIL` is excluded, twice.** `find_good_at` refuses `TypeIndex::OIL` by
  name, and `Objects::init_good@00653f30` never wrote an oil patch into a
  cell's chain in the first place — it returns before the terminator write.
  On 4871 the boat is at (49, 39) with a Fish at (46, 37), distance 5, and
  an **Oil** at (44, 39), distance 5 too and at a *higher* ring index; if
  oil counted, the `+ i` term would have sent it to the oil. It goes to the
  fish.

**The answer.** `(dx, dy) = move[best]`. If it is `(0, 0)` — the unit's own
cell, which wins whenever the unit is standing on a good, since `dist`
floors at 1 and `1_000_000` beats every jitter — then a packed boat casts
`add_cast_order(−1, −1, −1, −1, 0x28c, QUEUE_FIRST, 0)` and returns 1, and
an unpacked one returns 0. Otherwise it is a **`QUEUE_NEW` move** to the
target cell's centre, exactly `add_move_order`'s shape: the angle from the
unsnapped centre, the destination snapped to the quarter-tile
(`cell × 768 + 408`), `tolerance 0`, `facing −1`, and the `PATHED`/`ACTION`
flags cleared. run58's block 4463 prints it field for field.

**The unpack is renamed on the way in.** `add_cast_order@005e4a60` rewrites
`0x28c` before it builds the order: `is(MACHINEGUN)` → `0x28e`; the exact
ids `MERCHANT`/`MERCHANTDUTCH`/`FURTRAPPER` → `0x290`; `is(FISHERMEN)` →
**`0x292`**; otherwise it stands. run58's block 4949 prints `spell 658`,
which is `0x292`. (`0x28b`, the pack, has the mirror-image rewrite to
`0x28d`/`0x28f`/`0x291` and no caller here.)

**The unreachable half.** After the loop the listing tests
`cmp edx, 0x121` on the best *index* and, if it is greater, replaces it
with `rnd(0x79) + 0x19`. `edx` is initialised to **0** at `5f4d2b` and only
ever assigned a loop index, so nothing can reach that draw. It is dead code
in the shipped build, and it is why `think_fish` has one draw site rather
than two.

### 6.8.1 Coverage

| claim | backed by |
| --- | --- |
| the cadence gates, the accept predicates, the score, `+ i`, the winner | **diff** — run58 frames 4462 (54 draws, `Unit::think_fish+0x27a`), 4871 (177) and 4948 (161), and the move orders and cast the dump prints on 4463, 4872 and 4949 |
| the head's `calc_gather` gate | **diff** — run54's frame 5106, four draws to this crate's 165 before it landed (§6.10) |
| `WData.down` is the live chain's head, not a snapshot | **diff** — run54's frame 5285, 177 accepted cells against this crate's 178 |
| `move_x`/`move_y[0 .. 0x121]`, the typo at 288 | **the PE**, checked on every run (`rondata::pe::tests`) |
| a packing type is born packed | reading (`Unit::init:376`) — and the 4462 search is only possible with it |
| `0x28c` → `0x292` | **diff** — run58 block 4949, `spell 658` |
| oil is in no cell's chain | reading (`Objects::init_good`), and the 4871 choice is what a wrong answer would have moved |
| the `best > 0x120` fallback is dead | the listing (`5f4d2b`, `5f4f0f`) |

**What is not established.**

- ~~**`UnitData::calc_gather@00609180`**~~ — the head's "can I still gather
  where I stand" test. **§6.10 since 2026-09-01.** run54's boat reaches the
  head on frame **5106**, standing on its fish: the original spends four
  draws there and this crate spent 165, walking a 17 × 17 it had no business
  walking. With the head answering the word went **5106 → 5285**, and with
  the claim test below it **5285 → 5376**.
- ~~**What the cast does.**~~ §6.9, and it moved East Indies' word from
  4950 to 4988.
- **The chain, whole.** `find_good_at` walks the cell's object chain in the
  original; here the terminator is a field, which is exact only because
  `Objects::init_good` is the only writer of one (`docs/COLLISION.md` §3
  and item 48's chain remain the general case). The **claim** half of the
  same chain is landed: `WData.down`/`down_who` is now the live unit chain's
  head, falling back to the loaded snapshot for the buildings and goodies
  this crate does not thread. run54's frame **5285** is what named it — a
  deployed boat *is* its cell's `down`, so the second Fisherman's search
  must refuse the fish the first is sitting on, and with the snapshot alone
  it accepted 178 cells where the original accepted 177. The word went
  **5285 → 5376**.
- **The second Fisherman's route.** Both boats' *sea* paths part from the
  original's on the frame they are planned — 4464 and 4870 — two cells
  north over the first half of a nineteen-cell staircase. That is the
  pathfinder, not this; `run58_s_five_thousand_frames_stand_where_the_
  original_s_do` pins both frames.

---

## 6.9 `Unit::do_cast@005ebfe0` — the craft table, and the deploy

Established 2026-09-01 from the decompile and `craftrules.xml`, and
**diff-backed on run58's whole 5,200 frames**: the AI Fisherman `1/14`'s
`spell_time` climbing 1 … 39 on frames 4950 … 4988, its `unit_masks`
`786440 → 262152` on 4989, and its `mylos` `4 → 6` on the same frame. It is
what East Indies' word sat on at 4950; §6.8 is what queues the order.

### The table

`craftrules.xml` is `GameAccess::spelltypes`: **55 `CRAFT` records**, in
file order, at `TypeIndex` `0x275 … 0x2ab`. `TypeData::is_spell_type` is
that range and nothing else, and a craft index outside it makes `do_cast`
substitute `0x296` (`Morph`) for the *job time* while keeping the real one
for the cast. The columns this crate reads:

| column | what reads it |
| --- | --- |
| `JOB_TIME` | `SpellTypeData::get_job_time@00675800`, in frames |
| `FLAGS` | letters `a`..`m` as bits `0..12`; `& 0xe` (`b` units, `c` buildings, `d` an area) is what makes a craft **targeted** |
| `FROM` / `FROM2` | the caster lineages, already read for `is_castable`'s head and for the caster bit (`docs/DATALAYER.md`) |

The four pack rows and the four unpack rows are the pairs `add_cast_order`
rewrites into (§6.8, "The unpack is renamed on the way in"), and their job
times are the deploy's whole cost:

| pair | `FROM` | `JOB_TIME` |
| --- | --- | --- |
| `0x28b` / `0x28c` | Catapult | 80 |
| `0x28d` / `0x28e` | Machine Gun | 50 |
| `0x28f` / `0x290` | Merchant | 148 |
| `0x291` / **`0x292`** | Fishermen | **40** |

`get_job_time` adjusts **nine** of the fifty-five ~~and none of them is one
this crate issues~~ — the siege pair's three type arms and the machine
gun's one are built by item 1608 (`Sim::cast_job_time`, `docs/AI.md` §170): `0x27d` Entrench takes the French tribe bonus and
Antipater's rate; `0x275` Bribe and `0x27f` Informer halve under
`SPIES_CRAFT_FASTER`; `0x28b`/`0x28c` take the Turkish bonus, Napoleon's, a
half for two type masks and a quarter for a third; `0x28d`/`0x28e` halve
for one mask; `0x280`/`0x281` halve under a tribe bonus and flatten to 10
for one (built by item 5303, `docs/RECGAME.md` §164: the bonus is the
Spanish, `has_tribe_bonus(9)`, and the type `is(0x177, 1)`, Paoli). `0x28a` and `0x292` are named by no arm, so the record's own field
is the answer — which is why run58's deploy is exactly forty frames.

### The untargeted arm, in the order it spends its frame

`do_cast`'s first branch is `spell_flags & 0xe`; a craft that carries none
of the three takes this half. Then:

1. `SpellType::pay_cast_costs`, once per order, on the order's own `+0x1c`
   ("paid"). Refused, the order dies. Every craft issued here has empty
   `COST`, `COST2` and `MANA`.
2. **On the first frame only** (`spell_time == 0`) the animation, and the
   state test that goes with it. `is_pack` → the caster must **not** be
   packed (`unit_masks & 0x80000`) or the order dies here, then
   `set_anim(CHAR_PACK, 0, 1)`; `is_unpack` → it must **be** packed, then
   `set_anim(CHAR_UNPACK, 0, 1)`; anything else → `CHAR_DEFAULT`, which is
   the transport's. One call site, so all three chains are the trace's
   `Guy::set_anim+0x97a < Unit::do_cast+0xc89`.

   **A rare collector unpacking is re-seated in between**
   (`005eca9c`–`005ecb0d`), and it is three calls in this order:

   - `UnitData::good_merchant_spot(tile)` on the caster's **own** tile —
     the same two-by-two and `calc_gather` §3.1's ring walk uses. A `0`
     kills the order, plays `S_INVALID_ORDER` to its owner and returns.
   - `Unit::set_new_location(div_3_table[(x ^ 0x63637) >> 4] * 0x30 + 0x18,
     …, 1, 1)` — the **unit-cell** centre of where it stands, 48 units to a
     side. A merchant walks to a tile corner and stops on a cell centre, so
     the point is usually the one it already holds; what the call is *for*
     is its third argument, which teleports every tracked crew figure onto
     its offset with the driver's facing (`docs/MOVEMENT.md`, "Who writes
     it, and when", last row). **And its fourth** (`5ecbbb`/`5ecbbd` push
     1 and 1; item 5017, `docs/RECGAME.md` §20.4): `param_4` opens the guy
     half with `Guy::set_angle(guy 0, heading, 1)`, which **writes guy 0's
     angle to the heading outright** before the crew is laid, so a caster
     still turning when its unpack starts stands on its heading at once.
     Row 41's Merchant `1/88` (TI 61) on 4309, run1988: a plain seat left
     it at 1002159104 of a turn to 942342144, and laid its crew there.
   - `Unit::set_angle(guy 0's angle)` — the unit's **heading** set to its
     own facing, which also rewrites the crew's `des` from that angle.
     After the seat that facing is the heading, so this changes nothing for
     a rare collector.

   `UnitData::is_rare_collector@0046fae0` is the gate, and it is
   `is_merchant`'s three ids — `MERCHANT`, `MERCHANTDUTCH`, `FURTRAPPER` —
   with `is(FISHERMEN)` behind them, so a **fishing boat takes this path
   too**: run58's `1/14` deploy passes `good_merchant_spot` on its own
   ocean tile.
3. On that same frame, and **for `0x28a` alone**, the shore test:
   `find_nearby_spot` for a barge within `unit_board_distance`, and no
   water means the order dies (`docs/TRANSPORT.md` §6).
4. `spell_time += 1`; below `get_job_time` it returns and the order stands.
5. `SpellType::cast@00676ce0` — a switch behind an `is_castable` that has
   to answer **3**. For `0x28c`/`0x28e`/`0x290`/`0x292` that is
   `is_map_unit` and the packed bit still set; for `0x28a` it is
   `can_transport`.
6. `kill_current_order` — **for every craft but `0x28a`**. The transport is
   the exception because `cast_transport` has already moved the order list
   onto the new boat, and the boat kills the cast there.

### `SpellType::cast_unpack@006709c0`

For a caster whose `TypeIndex` is not `0x3d`, `0x3e` or `400` — the two
merchants and the fur trapper — it is one state change and its
consequences: `unit_masks &= ~0x80000`, then `update_los` (`+0x160`),
`update_speed` (`+0x174`), `Unit::update_gpiece` and a `set_new_location`
on the unit's own position. The merchant arm ahead of it is a different
thing: `good_merchant_spot`, a snap to the tile corner, `set_blocked_at` on
the four tiles under the trader and `leader_flags |= 0x2000000`.

**The line of sight is the visible half.** `Unit::update_los@0060e4d0`
clamps a packed unit to four tiles — `if (mylos > 3) mylos = 4` at
`0060e638`, gated on the type's `unit_flags2 & 4` **and** either
`unit_masks & 0x80000` or `UnitData::is_packing@0060aa60` (the current
order is a cast whose spell `is_pack`). A caster that fails that gate falls
through to the merchants' fixed `epoch + 4` rather than skipping both. This
crate recomputes `mylos` on every read, so clearing the bit *is* the
update, and run58's `4 → 6` on frame 4989 is `LOS 4` plus one Science
epoch's `SCIENCE_LOS 2` with the clamp lifted.

### 6.9.1 Coverage

| claim | backed by |
| --- | --- |
| `0x292`'s `JOB_TIME` is 40, and the clock is one step a frame | **diff** — run58's `spell_time` 1 … 39 on 4950 … 4988, and `unit_masks 786440 → 262152` on 4989 |
| the order survives the wait, and dies after the cast | **diff** — the same forty frames, and `1/14` idle again from 4990 |
| `cast_unpack` clears `0x80000` | **diff** — `run58_s_five_thousand_frames_stand_where_the_original_s_do` compares the bit on **94,935** unit-frames, none wrong |
| the packed `mylos` clamp | **diff** — the same test, 94,338 unit-frames with the one known cache row (item 35) |
| the 55 rows are `0x275 … 0x2ab` in file order | the file, and `0x292`'s `FROM Fishermen` against §6.8's `add_cast_order` rewrite |
| `is_castable` must answer 3, and its pack/unpack cases | reading (`00675bc0`) — and the 4989 cast is what a wrong answer would have moved |
| the pack arm, and `CHAR_PACK` | **diff** since item 1370 — run544's Bombard `1/132`, §6.9.2 |
| the rare collector's re-seat, and that it snaps the crew | **diff** — run75's block 6145 has `1/24`'s crew figure on `(40706, 14716)` at its driver's angle the frame the unpack starts, four frames before it could have walked there, and the re-seat took Great Lakes' word 6151 → **6463** (item 210) |
| `good_merchant_spot` gating that re-seat | reading — no capture has it refuse; run58's Fisherman and run53's Merchant both pass it |

**What is not established.**

- ~~**The targeted half**, everything behind `spell_flags & 0xe`: the range
  walk, `is_valid_target`, the `find_nearby_spot` approach and the
  `add_move_order(QUEUE_FIRST)` it issues, the cloak and the message
  window. Nothing here issues one, and `do_cast` kills such an order rather
  than pretending. *Capture:* a spy craft, which needs a Spy.~~ **§37**
  (item 790): the Informer on an enemy building, run245, diff-backed on
  its whole window. The other crafts' arms stay open there.
- **`pay_cast_costs`**, which is modelled as "never refuses". True for
  every craft with empty `COST2` and `MANA`, which is the two this crate
  issues; a `MANA` craft would need the mana pool, and nothing keeps one.
- **The general's step.** Between 4 and 5 a caster whose type answers
  `+0x10c` and which `has_general(0, 0x162)` takes an **extra**
  `spell_time += 1` and bumps every guy's `+0x74` against its `+0x78`. It
  halves a pack's wait in practice and no capture has a general.
- **The captain give-back** for `0x28a`: a figure whose captain is itself
  casting hands the frame back. Every unit here is its own captain.
- **`update_speed`** moves no number on run58 (`myspeed 38` on both sides
  of the deploy). ~~And `update_gpiece` is item 152 — the boat's guy
  carries no piece at all.~~ **`update_gpiece` is modelled since
  2026-09-01** (`docs/ANIM.md` §3.4): the boat is born on its `-PACKED`
  piece, which is the entry carrying `CHAR_UNPACK`, and
  `Unit::update_gpiece@005e2920` swaps it for the plain one — the entry
  carrying `CHAR_PACK` — the moment `cast_unpack` clears the bit. Giving
  the deploy's animation a length is what let the wrap on 4988 be spent,
  and the word went **4988 → 5106**.
- ~~**The merchant arm of `cast_unpack`**, and with it `good_merchant_spot`
  and the four `set_blocked_at` calls. *Capture:* a Merchant on a rare,
  which needs a rare in reach of the AI.~~ **Built and diffed, item 629**
  (`docs/MERCHANT.md` §3.2): run159's AI Merchants sit on their tile
  corners, and the blocked square turns a sheep's walk.
- **The non-spell-type arm** of `do_cast` — `LeaderData::current_upgrade`
  then `set_type`, and a `go_inside`/`come_out` pair when the unit stands
  on a `tile_mask & 3 == 3` cell with a friendly building. No craft index
  reaches it; it is what an order carrying a *unit* type in its spell slot
  would do, and nothing issues one.

### 6.9.2 `Unit::work`'s pack arm, and `SpellType::cast_pack` (item 1370, 2026-09-30)

Established from the listing (`0060d440`–`0060d626`) and the decompile
of `cast_pack@00670be0`, `add_cast_order@005e4a60` and
`is_castable@00675bc0`, and **diff-backed on run544's whole window**
(blocks 15857..16113). It is what East Indies' second-pair word sat on at
15883.

**Where it sits.** `Unit::work`, for a move-family head order
(`MOVE_TO`, `ATTACK_TO`, `EXPLORE_TO`, `FLEE_TO`, `CHANGE_FORM`,
`GROUP_MOVE`, `GROUP_ATTACK_TO`), tests at `0060d440` whether the type
packs (`+0x2b8 & 4`) and the unit is **unpacked** (`unit_masks & 0x80000`
clear). Either fails → the sixteen-frame review of `docs/COMBAT.md` §36
(`0060d635`). Both hold → the review is skipped and one of three arms
runs, in this order:

1. **Held** (`0060d45d`–`0060d5a3`): the head carries the action bit
   (`flags & 4`), it is the only order (`+0xd8`, the order list's
   `length`), and `vector_dist` from the unit to the order's point
   (`get_move_order`, vslot `+0xb8`, `+4`/`+8`) is under the type's
   `block_radius` (`+0x240`). The order's point, waypoint (`+0x2c`) and
   `last` (`+0x34`) become the unit's own position and its `tolerance`
   (`+0x14`) 0; then, when it is pathed (vslot `+0x24`) and the path
   stack is not empty, legs are popped down to the first `FINAL`
   (`flags & 1`), which is popped too and replaced by the unit's
   position carrying that leg's tolerance and flags. The move then runs.
   **The offset stays** (item 4809, diff-backed by run1799): the arm's
   stores are `+0x4`, `+0x8`, `+0x2c`, `+0x30`, `+0x34`, `+0x38`
   (`0060d4e1`–`0060d519`) and none at `+0x4c`/`+0x4e`, so `off_x`/`off_y`
   keep the cell centre's offset `add_move_facing_order` wrote with the
   point. Row 93's MG42 `1/29` on 6651: point (19396, 4251), `off`
   (216, 408). Every writer of the pair writes it beside `x`/`y` when the
   order is made, so this crate stores it then (`MoveOrder::off`), and
   `astar_path`'s `toff` reads the stored pair.
2. **Killed** (`0060d5a8`–`0060d5fa` → `0060d94d`): the unit stands in
   the point's 48-unit cell (`div_3_table[x >> 4]`, both axes):
   `kill_current_order(0)` and `work` returns.
3. **Packing** (`0060d600`): `add_cast_order(−1, −1, −1, −1, 0x28b,
   QUEUE_FIRST, 0)`, then `update_order` (`0060d710`), so the cast's first
   frame is this frame's `do_job` and plays `CHAR_PACK` (§6.9 step 2).

`add_cast_order` re-aims `0x28b` with the unpack's three tests: the
machine-gun lineage `0x28d`, the three merchant ids `0x28f`, the
`FISHERMEN` lineage `0x291`. On the cast's last frame `is_castable`
answers for `0x28b`/`0x28d`/`0x28f`/`0x291` when the unit is a map unit
**not** packed, and `cast_pack` runs: for a merchant the four tiles under
it are released (`set_blocked_at(…, 0)`, `cast_unpack`'s order) and the
leader's `0x2000000` goes up; then `unit_masks |= 0x80000`,
`announce_frame = −1`, `update_los` (`+0x160`), `update_seen(0)`
(`+0x174`), `update_gpiece`, and `set_new_location` on the unit's own
position. Built as `Sim::pack_before_move` and `Sim::cast_pack`.

**What run544 shows.** who=1's Bombard `1/132` (type 267) stands deployed
at (42031, 40399) when army 0's march (`GROUPATTACKTOORDER` to (7224,
4200)) reaches it on 15868. Block 15869: a `CASTORDER` `spell 651` over
the march, `spell_time 1`, every crew figure on `cur_anim 23`
(`CHAR_PACK`), `end_time 80`, `stopped 1`, one path leg; group 71's
`speed` stays 25, because a packing member is not in formation and
reports nothing (`docs/GROUPS.md` §14). The cast runs 79 blocks; block
15948 prints the bit (`unit_masks` 9175040), `mylos` 4 where it stood at
14 through the cast, and the packed piece (`gpiece` 217 → 6553). The
march resumes on 15949. This crate had no arm: the Bombard turned
(`cur_anim 22`) and walked on 15868, reported 23 to the group, and on
15883 spent three walk wraps the original did not. Every `1/132` row and
group 71's `speed` now agree to the window's end; only the `group.id`
stand-in remains (`rondata::diff::order`, it does not score).

| claim | backed by |
| --- | --- |
| arm 3, the cast on top and the march under it | **diff** — run544, blocks 15869..15947 |
| `cast_pack`'s bit, `mylos` clamp and packed piece | **diff** — run544, block 15948 |
| the packing member reports no speed to its group | **diff** — group 71's `speed` 25 on 15869 |
| arms 1 and 2 | reading — the listing; the unit test `an_unpacked_packer_s_short_move_dies_or_holds` |
| the pack rewrites (`0x28d`, `0x28f`, `0x291`) | reading — `add_cast_order@005e4a60`; no capture packs a machine gun, a merchant or a fishing boat |
| `cast_pack`'s merchant arm | reading — `00670be0`; no capture packs a merchant |

**What is not established.**

- **`get_job_time`'s `0x28b`/`0x28c` arms** (§6.9): the Turkish
  `turk_pack` percentage and Napoleon's `napoleon_pack` behind a general
  (`get_job_time@00675800`). ~~A half for two lineages and a quarter for a
  third; this crate reads the raw `JOB_TIME`~~ — built by item 1608 with
  the machine gun's half (`docs/AI.md` §170); run544's Bombard still waits
  exactly 80.
- **The order's `tolerance`** (`MoveOrder +0x14`), which arm 1 zeroes,
  is not a field this crate's move carries.
- **The MOVE_TO re-add above it** (`0060d36a`, `unit_masks & 0x4000000`),
  which runs before the pack test for a `MOVE_TO` head, is not this
  item's.
- `announce_frame` and `options->rebuild`, which feed the interface.

---

## 6.10 `UnitData::calc_gather@00609180` — may I stay where I am?

Established 2026-09-01 from the decompile and the listing, and **diff-backed
on run54/run58's own word**: it is the head of §6.8 and the whole of
`Unit::do_gather@005fce20`, and it is what East Indies' long capture parted
on at **5106**.

It answers three things at once. Two are fields of the unit and both are in
every `UNIT` record the log prints:

- **`UnitData::rare`** (`+0x54`, the union with `air_alt` and
  `former_type`) — the `TypeIndex` of the good it found, `−1` when it looked
  and found none. `Unit::init@00612100:90` starts it at **0**, so "never
  asked" and "asked and failed" are different values.
- **`UnitData::good_obj`** (`+0x94`) — the `circle_x`/`circle_y` index the
  good was found at, in **tiles** from the unit's own. `Unit::init:281`
  starts it at `−1`.

The third is the return value, and it is not "there is a good": it is
**"there is a good and nobody else of my kind is sharing it"**.

**Who calls it.** Three gameplay callers. The first two are exclusive on the
packed bit and pass `param_7 = 1`; the third is the economy's and passes
**zero**, which turns on three things the other two never see (below):

- `Unit::think_fish@005f4c60`'s head — an **unpacked** packing type, once in
  1,024 frames (§6.8). A `1` back ends the think where it stands.
- `Unit::think@005f6e40:179` → `Unit::do_gather@005fce20` — a **packed** AI
  `is_rare_collector@0046fae0` (a merchant by id, or the `FISHERMEN`
  lineage), on `idle == 1` or once in 32. `do_gather` is nothing but this
  function plus the `unit_masks & 0x20` write, and its arm also bumps
  `idle` and, on a `1`, tries `unpack_merchant(4)`.

- `Leader::calc_gather@006ceee0` **step 6** → the same
  `Unit::do_gather@005fce20`, with `param_7 = 0`, `param_8 = 0` and the three
  outputs live: the six rates, the `BitMask<44>` of rares owned and a per-good
  tally. This is the income path, and it is specified in `docs/ECONOMY.md`
  (step 6, whole). `param_7 = 0` also turns on `calc_gather`'s **first** test,
  which the other two do not have: a packed fisherman or merchant answers 0
  before anything else happens.

The first two pass `param_7 = 1`, `param_8 = 1` and `(−1, −1)` for the
position, so what follows is that call and no other.
(`Unit::find_merchant_spot@00603ab0` passes a *probe* position;
`Options::describe` and `IFaceSelected::draw_unit_text` pass `param_7 = 0` and
are the interface.)

**The radius.** `ObjectTypeData::upgrade_level@00661090` walks the type's
`FROM` chain and counts the ancestors still in the starting type's own
lineage — equality, then the `is_list`, then `is_slow`, which is
`TechTree::is`. Then

```
r = merchant-by-id or is(FISHERMEN) ? level * 4 + 4 : level + 2
```

in **tiles**. The shipped `Fishermen` has `<FROM>none</FROM>`, so a fishing
boat searches `circle_radius[4]` — one cell each way.

**The two walks, both in tiles.** Both use the octagonal spiral
`circle_x`/`circle_y` (`circle_init@006817f0`, [`crate::ai_place::circle`])
around the unit's own **tile**, and both take the **first** tile that
answers rather than the nearest good — which is the same thing, since the
spiral is ordered by ring.

A tile qualifies on two tests and nothing else:

- the **surface field**: `(TData & 0x30) == 0x20` (ocean) for anything that
  is not a merchant by id, and `!= 0x20` for one that is. There is no third
  arm — the only non-merchant caller is the fishing boat, and fish are in
  the sea.
- `TData & 0x200`, [`crate::world::tile::AS_BUILDING`] — the bit the good's
  own object sets on the tiles it covers.

The good is then looked up in that tile's **cell**,
`ObjectsData::find_good_at@0065bec0(tx >> 2, ty >> 2, who, 0, 0)`. **That
mismatch of scales is why a boat standing on its fish answers ring 1 rather
than ring 0**: the fish marks its own tiles, the boat is on a different tile
of the same cell, so index 0 fails the `0x200` test and index 1 — the
spiral's first neighbour — carries it. run58's `1/14` prints `good_obj 1`
on every frame from 4992 to the end of the capture.

- **Block A** (`00609289`..`0060934e`) retries the remembered `good_obj`, on
  its own, before anything else. A hit keeps the index; a miss on a tile
  that passed the surface test clears it to `−1`; a tile of the *wrong*
  surface leaves it alone.
- **Block B** (`0060937d`..`00609585`) is the spiral, and it writes the
  index it stopped at.

**The crowd count, and the return value** (`LAB_00609573`, `006095b0`..
`0060985a`). Having found a good it walks the object chains of the
`circle_radius[2]` cells — **cells** now, not tiles — around the unit, and
counts the owner's other objects that are all of: live (`is_active`, vtable
`+0x8`), on the map (`is_on_map`, `+0xbc`), in the unit's own lineage
(`ObjectData::is` falls through to the type's `is(this->type, 0)`), not the
unit itself, and **not packed** — except that with `param_8 = 1` a packed
unit that `UnitData::is_unpacking@0060a4b0` accepts (its head order is a
craft whose spell `is_unpack`) counts anyway. The distance test is

```
vector_dist(|dx|, |dy|) < (their r + my r) * 0xc0
```

— the listing at `609761`..`609824`, where `0xc0` is 192, the tile.

Then:

```
if count == 0: return 1
n = count + 1
for i in 0..6: rates[i] /= n
if param_7 != 0: return 0        # both gameplay callers
*param_2 = 1; return 1
```

So the six gather rates `LeaderData::calc_rare@006e08d0` filled are shared
out among everyone standing on the good, and **a crowded gatherer is told to
move**: one other boat within eight tiles turns "stay" into "go", and
`think_fish` walks its 17 × 17 again.

**`unit_masks & 0x20` can never be set by either gameplay caller.**
`*param_2` is zeroed at the top and written `1` only after the `param_7`
test, which both callers fail. `think_fish` clears the bit outright;
`do_gather`'s wrapper sets it from the same always-zero out-parameter. No
`unit_masks` value in run33, run39, run53, run54 or run58 carries the bit,
which is what a grep of every dumped record says.

### 6.10.1 Coverage

| claim | backed by |
| --- | --- |
| the head's return value, and that a boat on its fish stays | **diff** — run54's long word: frame 5106 spends 165 draws here and **4** in the original, and with this the word passes it |
| the tile walk's scale, and `good_obj 1` for a boat on its own fish | **diff** — run58's `UNIT` record, `good_obj 1` on 210 frames from 4992 |
| `rare` is the good's `TypeIndex`, `−1` for a failed look | **diff** — the same 210 frames at `rare 6`, and 120 at `rare −1` from 4872 |
| `unit_masks & 0x20` is never set **by the `param_7 = 1` callers** | **the dumps** — no `unit_masks` in any of the five long captures carries it |
| the `param_7 = 0` form: the packed refusal, the rates, the rare mask | **diff** — run63's `myspeed 38 → 45` on frame 5552 and run59's two incomes (`docs/ECONOMY.md`, step 6) |
| the radius, `upgrade_level × 4 + 4` | reading (`00661090`), and the file's `<FROM>none</FROM>` on Fishermen |
| the crowd count and its distance test | the listing (`609761`..`609824`); no capture has two boats on one fish |
| `param_8`'s unpacking arm | reading (`0060a4b0`) |

**What is not established.**

- ~~**The rates.**~~ Landed 2026-09-02: `LeaderData::calc_rare@006e08d0`, the
  ally-territory flag that scales them (block A takes
  `LeaderData::is_ally@006edb50`; block B inlines a team comparison) and the
  division by `count + 1` are all in `crates/sim/src/economy/rares.rs`, reached by the
  third caller above — the two named here really do discard the array.
  `docs/ECONOMY.md` step 6 is the specification, and run59's census is the
  diff: the AI's `income[food]` and `income[wealth]` were 160 sixteenths short
  apiece for 250 frames, and 160 is `10 × 16` — Fish's own two `BONUS_NUM`s.
- **The other two writers of `rare` and `good_obj`.** run58's `1/14` gets
  `rare −1` on **4872** — `Unit::think`'s rare-collector arm, which this
  crate does not model at all, including its `idle += 1` — and `rare 6,
  good_obj 1` on **4992**, which is the gather job (`Unit::do_job@00617a10`
  → `Unit::do_gather@005ef2a0`) and not this call. So the two fields are
  right *here* and cannot yet be compared against the dump end to end; the
  widening is booked with the arm.
- **The chain, whole.** The crowd count walks this crate's unit chain, where
  the original threads buildings and goodies through the same list
  (`docs/COLLISION.md` §3, item 48). Neither can be counted — the walk keeps
  only the owner's units of its own lineage — so the shape differs and the
  answer does not.
- **The `0x200` writer.** The tile bit arrives from a start dump's own
  `TData` and nothing in this simulation sets it when a good is placed by
  hand; a fixture must mark the tile itself.

## 6.11 A gather building's `recharging`: four bumps, and the carrying walk's (item 4097)

`BuildData::recharging` (`+0x7a`, a `short`) on a gather building counts
the frames it was worked. **Four writers bump it, each by one and each
under the frame's latch `build_masks & 0x800`** — the writer tests the
bit, adds one, sets the bit, and `Build::process@0061edf0` clears it at
the building's own turn, after every unit has run (this crate's
`gather_bumped`, cleared in `Sim::tick`'s building pass). So a building
gains at most one a frame, whoever reaches it first:

1. `Unit::do_gather@005ef2a0`, the arrived non-farm arm (§6.3);
2. `Unit::do_non_flat_gather@005f0170`'s head, for a `been_there` order
   (§6.4);
3. `Wall::do_construct@006434d0`, on a site (`docs/CITIES.md` §3.3);
4. **`Guy::move@005d9240`'s carrying-walk arm**, below — not ported
   until this item.

It is zeroed by the constructor, `Build::init@00629740` and
`Build::activate@00623e20`, and copied by `Build::swap_team@00628210`.
Its other writers are other types' (the towers' `do_attack`, the
anti-air arm of `Wall::inc_time@0063fb60`, the Kremlin and the
Terracotta Army in `Build::process`, the launches; `docs/COMBAT.md`
§84.1). Nothing decays it on a gather building and nothing caps it but
the `short`.

**The arm** (`Guy::move:113–172`, the moving arm: the figure's body is
not on its `des`), ahead of the moving arm's walk request and of its
plane and pack test:

```
if unit_masks & 0x78000000:                  # the four carry bits (the walk slot's own test)
    a = UnitData::get_action()                # past transit moves and type 0x12
    if a and a.get_type() == GATHER (7):
        g = Unit::update_action().vslot+0x6c  # update_gather_order: the GatherOrder
        if g and g.ox >= 0 and g.whom >= 0:
            b = objects[g.whom][g.ox]
            if b.vslot+0x10                   # SubObjectData::is_active@0046cda0: flags & 1, alive
               and b.ptype.vslot+0x90         # is_gather_type
               and g.been_there (+0x27):
                if !(b.build_masks & 0x800): b.recharging += 1; b.build_masks |= 0x800
```

- **Which guy**: every figure `Guy::process` runs `Guy::move` for whose
  body moves this frame; per figure, but the latch makes every figure
  after the first write nothing.
- **Which unit**: one carrying a gather bit — `do_non_flat_gather` sets
  `TO_WOOD`/`TO_ORE` on the walk out to the tile and `WITH_WOOD`/
  `WITH_ORE` on the walk back (§6.4), so woodcutters and miners, on both
  legs, while the order is the action under the inserted move.
- **Which building**: the gather order's own — the camp it works, not a
  drop-off chosen apart from it.
- **How often**: every frame the figure moves; never on a frame its body
  stands on its `des` (the standing arms return above it).
- **What else it writes**: `Unit::update_action@0060a870` rewrites
  `orders_x/y` and `dest_angle` from the order list, as every caller's
  does; on an unchanged list it writes what is already there.

**Its readers**, on a gather building: none in the simulation.
`Wall::inc_time`'s comparisons are the anti-air types' (`has_objmask
(0x80000000)`), and `units/think/work_gate.rs` reads the *unit's*
`recharging` (`UnitData +0xae`). The renderer reads it:
`WallOut::draw@00641930` and `GraphicPieces::draw_scaffold@00907420`
draw a gather type other than `UNIVERSITY` and `OILPLATFORM` with
`cur_time = recharging × 200 / 3` (plus `graphic_dt` under `build_masks
& 0x400`) — a camp's work animation runs on the frames it was worked.
And the checksum's builds line folds it (`docs/CHECKSUM.md` §14).

**Why this crate did not run it.** `docs/COMBAT.md` §84.1 listed the
field's writers by offset and put `Guy::move`'s `+0x7a` on `UnitData`,
"a different field"; the write is through the building's vslot `+0xac`
(the `BuildData`), not the unit (amended there). And no comparison could
see the drift: every `BUILDDATA` record prints `recharging`, and
`gamelog::BuildDump` does not parse the key.

**Ported** in `Sim::carrying_walk_bump` (`crates/sim/src/units/anim.rs`),
called from `Sim::guy_follow_anim`'s moving arm where the listing has it.

**The value diff** (run1561a, the original's playback of the minted file,
which prints `recharging` on every building of 299 frames;
`rondata::diff::checksum_lines::every_building_s_recharging_is_the_original_s_on_every_frame_of_the_playback`):
before the arm ours parted on the two Woodcutter's Camps alone — the
human's `0/2001` held at 2 on frames 4..10 (theirs 3..9), the British
`1/2001` held at 2 on 4..26 where theirs climbs every frame but 16 (14
on 15 and 16); 7 and 22 frames short, carried to frame 91 as 83 and 67
against 90 and 89. With the arm, all 4,394 pairs (frame, building) are
the original's, the British camp's held frame 16 among them: nothing
bumps it there on either side (4094's probe counted no carrying move of
its gatherer on 16).

| frame | `0/2001` ours before | after | theirs | `1/2001` ours before | after | theirs |
|---|---|---|---|---|---|---|
| 4 | 2 | 3 | 3 | 2 | 3 | 3 |
| 16 | 8 | 15 | 15 | 2 | 14 | 14 |
| 91 | 83 | 90 | 90 | 67 | 89 | 89 |
| 299 | 291 | 298 | 298 | 275 | 297 | 297 |

### 6.11.1 Coverage

| claim | backed by |
| --- | --- |
| the arm's count, per frame, on both camps of the minted game | **diff** — run1561a, 299 frames, every building |
| the latch: one a frame whoever reaches it | **diff** — the same frames, with `do_non_flat_gather`'s head bumping beside the arm |
| the carry-bit, `GATHER` and `been_there` predicates | **diff** on the frames the arm writes and the one it is silent (the British camp's 16); reading for which predicate silences it |
| the alive and gather-type tests, `ox`/`whom ≥ 0`, `get_action`'s type-0x12 skip | reading (`Guy::move:121–169`, `get_action@00608450`) |
| `update_action`'s rewrite is idempotent here | **diff** — every floor held with the call in place (item 4097's journal) |
| the renderer's clock, the `short` | reading |

**What is not established.**

- A miner's camp, a carrying walk on any lobby but the minted game's, and
  a carrier with more than one figure.
- The `short`: the original's count wraps past 32,767 frames worked; this
  crate's `recharging` is an `i32`.
- A carrier whose action is not its gather order (an order queued in
  front of it with the action bit): the arm writes nothing then, as read.

## 6.12 The hold doober's slot: `UnitData +0x86` on a woodcutter (item 4113, 2026-11-10)

**What it is.** A woodcutter or miner standing at its tile holds a prop —
a *hold doober* — and the prop's index in the global `doobers` table is
the value of the union at `UnitData +0x86` while it holds it. The prop is
the renderer's; its **slot** is the simulation's, because the table
decides which slot the next holder takes, and the units line of the
checksum folds the index (`docs/CHECKSUM.md` §18). This crate called the
doober cosmetic until item 4113 (`crate::economy::gather_tile`'s note,
struck there).

**The table** (`Doober::doober_hold_fade`, one `int` a slot; the type and
the point beside it are drawing state): a slot is free exactly when its
fade is 0.

- `Doober::add_hold_doober` takes the **first slot whose fade is 0**, else
  appends one, and writes fade 1. (The name it is handed picks the prop's
  piece, wood or ore; it does not touch the choice of slot.)
- `Doober::remove_hold_doobers@00846cd0` writes fade −255 (`0xffffff01`);
  an index past the table is an error report and writes nothing.
- `Doober::inc_time`, called by `Objects::inc_time@0065db70` after
  `Farms::inc_time` and before `Surf::inc_time`, steps every slot in order:
  a negative fade climbs by 10, and one that would reach 0 is 0 — and, when
  it is the last slot, every free slot at the end is dropped; a positive
  fade climbs by 10 to 255. So a removed slot is free on the 26th
  `inc_time` after its removal.

**Every writer of `+0x86` and every caller of the two table functions**
(grepped by offset, by `field_0x86`, through a `UnitData *`, and by name;
each read whole). Besides `Unit::init`'s −1, the caravan's, the herd's and
the caster slots (`docs/SCOUT.md` §16):

| site | when | what |
|---|---|---|
| `Unit::do_non_flat_gather@005f0170:212`–`:256` | the arrival frame: within `0x140` of the tile, not yet in the chop or mine loop, not ended by `all_gathering`, and `+0x86 < 0` | `add_hold_doober`, its index stored; between the facing and the work animation |
| `do_non_flat_gather:296`–`:347` | the approach finds no spot (none, the unit's own point, or its `avoid` point), and `is_worker` | removed, −1 |
| `do_non_flat_gather:512`–`:530` | the tile choice, for a citizen type (`0x32..=0x35`) | removed, −1 |
| `Unit::do_move@005f7b30:130`–`:138` | the `GATHER` park (`docs/COLLISION.md` §15), for `is_worker` | removed, −1, before the move dies |
| `Unit::kill_current_order@005e2cb0:110`–`:117` | a `GATHER` order dies, for a citizen type | removed, −1 (the passenger's, where the gatherer's type has `unit_flags & 0x10` and carries one: not modelled) |
| `Unit::close@0060ee50:133`–`:139` | death, for a citizen type | removed, −1 |
| `Doober::clear`, `close`, `walk_data` | the game's reset and load | the whole table |

`is_worker` is `TypeIndex` in `0x32..=0x35`, the same four. So the rule is
closed: `crate::units::slots::HoldDoobers` (`Sim::add_hold_doober`,
`Sim::remove_hold_doober`, `Sim::hold_doobers_inc_time` at the end of the
frame), and `crate::Unit::doober` for the index.

**Values.** Run 1562's frame 91: the woodcutters `0/2` and `1/2` read 0 and
2; every other citizen −1. Slot 1 was taken and given back before frame 91
— by the builder `0/1`, a woodcutter until the minted `build` order of
frame 90 killed its `GATHER` (its fade still climbing on 91). Run1100's
frame 5408: seventeen citizens of three players hold slots 0 to 16, each
index once; the rest −1.

**How it was established.** The writers by grep and reading. The values
**diff-backed** on all 52 units of frame 91 by the units line, the two
holders' indices with them; run1100's spread is consistent with one global
table (no two holders share an index) and not checked further.

**Not established.** The fade's timing against a frame on disk: no frame
holds a slot freed and taken again, so the 26-frame wait and the trim rest
on the reading. A miner's doober (`MINE_ORE`'s arm takes the same site),
and a gatherer whose type is not a citizen.

**Against every widening on disk, the slot parts** (item 4118, parked
4118a). The dumps' `hero`/`special` keys print this short, and comparing
them in `widen_block` against the checksum's union turned 7 tests red, on
24 units. Six melee windows part on their first block: run1450's 2601,
where the original's idle citizens (`idle 1`, type 50) `0/1`, `0/2`, `0/6`
and `0/7` read −1 and ours still hold slots 11, 2, 3 and 0. The earliest is
run1066's 2333, where slot 3 is ours on `1/99` and the original's on `1/100`
four frames later. So a holder that goes idle or walks off gives the slot
back somewhere this section does not name, and the table's order of issue
differs. The compare was reverted and the key stays owed
(`diff::coverage`).

---

## 7. The attack order

## 7.1 `AttackOrder` — the fields, what writes them

- `ox/whom/uid` — the target; `fight` compares `uid` with the live object's on
  entry and **treats a mismatch as no target** — a recycled index does not
  inherit the order.
- `mandatory` — `add_attack_order@005e5410`'s 4th argument: a player's attack
  click (`CommandPackage::process_attack` hard-codes 1); cleared for targets
  the unit found itself (`find_nearby_target`'s path passes it only for AI
  siege on a city, `docs/COMBAT.md` §12.2).
- `defensive`, `def_x/def_y` — set when the unit's combat stance is DEFENSIVE
  (1) and the order is *not* the explicit kind: `UnitData::find_def_pos@
  00608560` fills the post from an existing DEFENSIVE attack's, else from the
  head move's `x/y` if it carries flag 8, else the unit's own quarter-tile
  centre (`div_3_table[x >> 4] * 0x30 + 0x18`). A player's attack: `defensive
  = 0, def = −1`.
- `in_range`, `ever_in_range` — written only by `fight`: `in_range =
  is_in_range(…)` after its range test, and `ever_in_range = 1` when in range.
  Read in one place: a **packer** type (`unit_flags2 & 4`) that is not packed,
  out of range now but `ever_in_range` — its target walked out of its reach
  once it had it — **drops the order** rather than chasing. Bookkeeping for
  every other type.
- `new_ord` — 1 at creation; cleared by `fight` the first time it actually
  strikes. On entry a `recharging` non-cavalry-archer **returns at once if
  `new_ord == 0`**; only the first frame of a fresh order proceeds past the
  reload gate — to turn and set the animation — and then also returns. "Has
  not struck yet."

## 7.2 `Unit::do_attack@005f1b80` and what `fight` does to the order

`do_attack`, every frame: a carrier (every 16th frame, strafes its planes at
a unit target, kills on a building); an unarmed transport barge sails to
`find_attack_pos` (`add_move_order(QUEUE_FIRST, action = 1)`); an unarmed
member of a group walks to `r = (group's max range + 2) × 0xc0` behind the
army and kills the order; cavalry-archer bookkeeping; then **the seam**:
`fight(ox, whom, mandatory, 0, 0)` — once per frame per attack order — with
the cavalry-archer STAND_GROUND twist (`max_range = second_max_range` around
the call, `docs/COMBAT.md` §8.5).

`Unit::fight@005fd4d0`'s order-management half, in the order met
(`docs/COMBAT.md` §8.2 owns the strike):

- **Entry.** `uid` mismatch → no target. "Bad target" = `unit_flags2 & 1`
  clear, invalid, or the order has flag `0x10`. A `recharging` unit with a
  good target returns 0 unless `new_ord` (§7.1). `set_new_location` to the
  quarter-tile centre.
- **Invalid target** (`valid_target == 0`): first **the capture approach**
  (`005fd8d1`–`005fda9b`, `Sim::capture_approach`, item 3528): the out-word
  set, a mandatory order or `unit_masks & 0x40000`, a land unit with
  `get_capture_value` or a computer's siege unit, beyond
  `city_capture_radius × 0xc0` → `add_move_order(find_nearby_spot(midpoint,
  0, 0x180), QUEUE_FIRST, 0)` over the attack (siege: `Army::charge`),
  return. Otherwise a mandatory order on a unit tries
  the target's **captain** — valid → the order's `ox` is rewritten and the
  function continues (a squad member died, the squad lives). Otherwise: if
  `waiting < 5` and the owner's "targets lost this frame" counter (`leaders
  +0x9f4`) is over 10 → `waiting += 2`, return (a throttle — the army does not
  re-search on one frame); else **`find_new_target(0, 0)`** (rewrites or kills
  the order), `+0x9f4 += 1`.
- **Opportunity check** (`docs/COMBAT.md` §8.2 step 0): an AI captain rolls;
  `check_target` fails → kill, `find_melee_target(−1)`.
- **The 1/5 re-search** (not mandatory, not recharging, captain, unit
  target): ~~`Random::get % 5 == 0` or flag `0x10` → `find_new_target`~~ —
  **the polarity was inverted** (item 329). `005fde80`-`005fde99`: the draw
  is spent first, and `% 5 == 0` **or** the current order's `0x10`
  *suppresses* the search. See §7.10 for what that bit is.
- **Range.** `in_range = is_in_range(…)`; in range → `ever_in_range = 1`. Out
  of range: the packer rule. In range and a packed packer: `add_cast_order
  (UNPACK 0x28c, QUEUE_FIRST)`, return — unless an entrenched siege unit's
  target out-ranges it and `find_attack_pos` finds better, then
  `add_move_order(pos, QUEUE_NEW)`. In range, unpacked siege, a unit target:
  `ATTACK_GROUND` inserted `QUEUE_FIRST` at the target's ~~cell~~ own
  position (`accuracy = (domain == sea)`, `attack_unit = 2`), ~~`do_idle`~~
  `Unit::work` (vslot `+0x188`), return 0 (§26).
- **Out of range, DEFENSIVE** (stance 1, not mandatory): a `defensive` order
  with a post, the unit at least `max(unit_defensive_respond_range,
  max_range()) × 0xc0` from it → `find_new_target(0, 0)`; if the head is still
  this order and not recharging → kill, and if nothing is left →
  `add_move_order(def_x, def_y, MOVE_TO, QUEUE_NEW, 0)` with **flag 8**.
- **Out of range, otherwise — the chase.** `find_attack_pos(o, who, 0, &x, &y,
  0)` (a legal cell within range of the target; not read); none, or a
  STAND_GROUND unit not `on_duty`, or `unit_masks & 0x2000000` without
  `unit_masks2 & 0x20000` → `find_new_target` and, if the head is still this
  order, kill (+ the DEFENSIVE post move). Found → **`add_move_order(x, y,
  MOVE_TO, QUEUE_FIRST, 0)`** — the chase is a plain `MoveOrder` rotated above
  the attack; next frame `do_job` runs `do_move`, and the attack order is
  reached again when the move ends (arrival → `kill_current_order`) or
  something rotates it out. ~~If the chosen cell is not the unit's own, the
  **action's** flag `0x10` is toggled and `do_idle` runs~~ — wrong slot and
  wrong effect; §7.10 has it. While chasing, `do_move`
  itself runs the every-4th-frame `find_new_target(0, 1)` (§4.4).
- **The strike** sets `new_ord = 0` right after `set_attacking`; returns 1.

**When the order ends**: `kill_current_order` from `do_attack` (carrier/
building, unarmed member, barge with no target), from `fight` (the
`check_target` failure, the packer rule, DEFENSIVE out of range, no attack
position, `find_new_target` with nothing found — it kills the order itself),
and from the generic paths (`die`, `close_orders` on any `QUEUE_NEW`, `Group::
action_halt`). The target's death does not touch the attacker's order: it
finds out on its next `fight` through `valid_target`; out of sight likewise
(`is_seen`).

## 7.10 The chase runs in the frame it is ordered (item 329, 2026-09-17)

`fight`'s chase does **not** leave the unit standing until the next frame.
`005fd4d0`'s tail, immediately after the `add_move_order` at `005fe390`:

```
005fe395  x == this->x ?  je out          ; both coordinates, so
005fe3a6  y == this->y ?  je out          ; matching EITHER returns
005fe3b9  eax = update_action(this)
005fe3c0  test  0x10, [eax+4]
005fe3c4  je    set-and-call
          ;   set:  eax = update_action(this); andb ~0x10, [eax+4]; return
005fe3da  set-and-call: eax = update_action(this); orb 0x10, [eax+4]
005fe3e7  call  [this->vtable + 0x188]     ; Unit::work@0060d180
```

`Unit::vftable +0x188` is **`Unit::work`**, not `do_idle` — `+0x184` is
`do_idle`, and the earlier reading was one slot out. So the new move is
dispatched, planned and (when the plan is short enough) walked on the same
tick, and the bit at `+0x10` on the **action** order is nothing but the
recursion guard: set on the way in, cleared only by a nested `fight`, which
the ordinary path never reaches because the nested `work` dispatches the
*move*. It therefore **stays set** while the chase runs, which is what the
other two readers of it see (§7.2's entry test, and the one-in-five
suppression above). `crates/sim` calls it `flag::FIGHT_REENTRY`.

**The value diff.** run19's block 8187 — the end of Great Lakes sim-frame
8186, the frame `Army::find_target`'s probe orders six units to chase a
farm — carries all six with **full path stacks** (43, 43, 43, 94, 47, 46
entries) and the attack order's `UNITORDER flags 20` = `ACTION | 0x10`.
Without the re-entry this crate planned nothing until 8187 and stepped on
8188, a frame behind on every chase in the game.

## 7.11 `fight`'s entry puts the unit on its cell centre (item 336, 2026-09-17)

`Unit::fight@005fd4d0`'s **first statement**, `LAB_005fd648`, before the
target check, the one-in-five re-search, the range test and §7.10's chase:

```
LAB_005fd648:
  set_new_location(this, div_3_table[x >> 4] * 0x30 + 0x18,
                         div_3_table[y >> 4] * 0x30 + 0x18, 1, 0)
```

`x >> 4` then `div_3_table` is `x / 48` for a non-negative coordinate, so both
axes become `(v / 48) * 48 + 24` — the **48-unit cell centre**, the same point
`resolve_unit_collision` step 6 snaps to (`docs/COLLISION.md` §6). The fourth
argument is 1, so the figures are carried with it.

**The gate**, reading the entry block whole:

| `recharging` | reached | what happens |
|---|---|---|
| `0` | always | snap, then the function continues |
| non-zero, `bVar7` set | always | snap, then the function continues |
| non-zero, type `unit_flags & 0x400` (melee-and-ranged, `k`) | always | snap, then continues |
| non-zero, neither | never | the animation housekeeping arm, then `return 0` |

`bVar7` is `type +0x2b8 & 1` **and** (the target is invalid **or** the action
order carries `0x10`, §7.10's re-entry latch). Every one of the four call
sites — `do_attack@005f1b80` twice, `do_group_attack@005e75a0` twice — passes
`param_5 = 0`, which is the argument the whole block is conditioned on, so the
snap is live on every ordinary attack.

**The value diff.** run19's blocks 8186 and 8187 are the two sides of the one
frame `Army::find_target`'s probe hands six units a mandatory attack order
(§7.10). Three of the six were standing on their cell centre already and do
not move; the three that were **walking** cross onto the grid in that frame:

| unit | block 8186 | block 8187 | `(v / 48) * 48 + 24` |
|---|---|---|---|
| `1/40` | (39133, 21131) | (39144, 21144) | (39144, 21144) |
| `1/41` | (36915, 23248) | (36936, 23256) | (36936, 23256) |
| `1/42` | (36883, 23073) | (36888, 23064) | (36888, 23064) |

Six coordinates, six exact. None of the three is a step: `1/42` had been
walking at 26 units a frame on a heading of `-1599012864`, and its move here is
10 units **back** along it, with `angle` unchanged.

Without the snap each walker kept a constant offset — `1/42`'s was
`(−5, +9)` — for the rest of the capture, and the draw stream noticed
fifteen frames later. Great Lakes' long word 8201 → 8272
(`docs/journal/2026-09-17-item-336.md`).

**What this does not establish.** The two widening arms of the gate are read,
not diffed: ~~nothing on disk has a **recharging** unit enter `fight`~~ —
run100's blocks 10231–10239 have six, and §7.12 is what they say — but neither
`bVar7` nor the cavalry-archer arm has been observed *acting*, because all six
take the fourth row, ~~and `crates/sim` models the `recharging == 0` row alone —
a recharging cavalry archer does not snap here where the original's would~~ —
the latch row is built by item 3540 (§7.12), the `0x400` row by item 3568
(`docs/AI.md` §308). Nor
is it established what the snap is *for*: the 48-grid searches downstream
(§7.10's chase, `find_upath`) all start from a cell, which is the obvious
reading, but no run has been made to fail by starting one off-centre.

## 7.12 A dead target outlives its order by the reload (item 463, 2026-09-21)

**`Unit::do_attack` never asks whether the target still exists** — not for a
unit that can attack. The function tests the target object's `flags & 1` in
exactly two places, and both sit inside blocks gated on
`*(int *)(ptype + 0x1e8) == 0`, which the type record names **`attack`**:

```
do_attack@005f1b80
  iVar4 = order->get_target()                 ; +0x50, the TargetOrder
  if (this->is(...))                          ; the strafe/air arm
      if (objects[whom][ox]->flags & 1) { … }  else goto LAB_005f2149
  if (ptype->attack == 0) {                   ; +0x1e8
      if (this->is(0x140, 0)) { valid_target → find_attack_pos → add_move_order
                                else goto LAB_005f2149 }
  }
  if (ptype->attack == 0 && this->group >= 0) {
      … if (objects[whom][ox]->flags & 1) { the group-range walk }
      goto LAB_005f2149                        ; kill_current_order
  }
  if (order->mandatory) goto LAB_005f2224      ; the unconditional fight()
  …
LAB_005f2224:
  fight(this, order->ox, order->whom, order->mandatory, 0, 0)
```

So an archer with a live `attack` falls through both blocks to `fight`, and
the question is `fight`'s: `Object::valid_target` at `005fd4d0:196`. **The
recharging arm of §7.11's table returns at `:102`, before it.** A unit whose
target has just died therefore keeps the order, the order's `ox`/`whom`/`uid`
and its `mandatory 1`, and stands, for exactly as long as its reload runs.

When the reload does end, the invalid target walks `fight`'s own arm: no
substitute object (`vfunc +0xe4` returns the same `ox`), `next_action_type()`
is neither `NONE` nor `ATTACK_TO` nor `GROUP_ATTACK_TO`, and the branch ends
at `LAB_005fe0e5` — `kill_current_order(this, 0); return 0`.

**Two things this crate had the wrong way round.** `Sim::do_attack` asked
`valid_target` *before* the reload gate; and `Sim::forget` cleared the
attacker's `mandatory` along with its target, which is a property of the
**order** (`TargetOrder +0x1c`) and not of the object that died — with it
cleared, a HOLD_FIRE raider then returned at the stance arm and never dropped
the order at all.

**The value diff.** run100, Great Lakes. The human's building `0/2004` (uid 4,
400 hits, `damage 395`) is in the dump on block 10230 and gone on 10231. Six
of the AI's raiders hold a `GROUP_MOVE` home over an `ATTACKORDER` on it, and
every one keeps `ox 2004 whom 0 uid 4 mandatory 1 in_range 1` until its own
`recharging` reaches nought:

| unit | `recharging` on 10230 | order dropped | `orders_x/y` before → after |
|---|---|---|---|
| `1/42` | 25 | **10231** (its turn came after the building died) | `2568, 31320` → the group move's |
| `1/28` | 3 | **10233** | `4776, 30168` → `39048, 21288` |
| `1/27` | 9 | **10239** | `4584, 29784` → `39000, 21192` |
| `1/29` | 26 | past run100's window | — |

`1/40` and `1/41` are the other two, on 47- and 12-entry go-home stacks they
do not walk while the order stands. This crate dropped all six on 10231–10232,
and the three whose freed group move had somewhere to go then walked: 44, 43
and 44 `find_wpath` entries at `tolerance 384` against the original's single
`flags 1` goal. Great Lakes' long word **10232 → 10233**.

**And `recharging` was in no comparison until this item.** It is dumped on
every `UNITDATA` block and `rondata::diff` read none of it, which is why two
items read this as formation pathing; with the field in, it agrees on every AI
unit of all 909 blocks of the widening's window, and that agreement is what
makes the per-unit drop frame above a measurement rather than a coincidence.

**What this does not establish.** The order's own `mandatory` is still read
off `Unit::combat` here rather than off the `AttackOrder`, which is right only
while nothing else writes it; `AttackOrder` carries no `mandatory` field.
`fight`'s invalid-target arm is modelled as `kill_current_order` plus
`find_melee_target`, and the three predicates that route *to* it — the
substitute-object vfunc `+0xe4`, `next_action_type`'s three-way test, and the
`local_28` "walk to where it stood" branch under a mandatory order — are read,
not diffed: on this frame all three take the path that reaches the kill, and
no capture has one take another. And the frame **after** the kill is a
divergence of its own: the original spends it doing nothing and plans its
route on the next, where this crate plans and steps at once (`1/28` on block
10234, `1/27` on 10240).

**Item 3540**: an emplaced type (`unit_flags2 & 1`) on an invalid target sets
`fight`'s `local_1c` and skips the reload gate (`docs/AI.md` §305).
**Item 4632**: so does one on a **valid** target whose head order
(`UnitData::get_order@0060b030`) carries `flags & 0x10`, the re-entry
flag: `:92`–`100` clears the latch only when the target is valid *and*
that bit is clear. Diff-backed by row 133's Flamethrower `1/115` on 2439
(`docs/RECGAME.md` §13.5): it turns at its target while recharging.

## The other combat orders (§7.3 – §7.9)

### 7.3 `ATTACK_GROUND` — `do_attack_ground@005f1410`

`can_attack_ground` else kill; a cell at peace with me and `attack_unit == 0`
→ kill. Facing = `find_angle` to the cell, ±90° for a `GUN` broadside. Not in
range and `attack_unit == 0`: the spot at `dist − big_radius` clamped into
`[min_range × 0xc0 + 0x90, max_range × 0xc0 − 0x30]` toward the cell, `find_
nearby_spot`, in range from there → `add_move_facing_order(spot, angle,
MOVE_TO, QUEUE_FIRST, 0)`; else kill. Recharging → idle animation. `attack_unit`
2 → 1 and fire; 1 → kill and ~~`do_idle`~~ `Unit::work`, so the order
beneath runs the same frame (the siege-at-unit insert fires once; §26).
`set_attack(−1, −1)`; `unit_masks |= 0x11000`; flag `0x80`; `fire_ammo(−1, −1)`
if `fire_proj` (`docs/COMBAT.md` §9).

### 7.4 `ATTACK_TO` — `do_attack_to@005f2320`

`do_move(order)` first (a full move step). Then, if the head is still this
order and `(o + frame) % 15 == 0`: an armed non-supply unit →
`find_melee_target(−1, 0, 0, 1, 0)` — which adds an attack order
`QUEUE_FIRST` above the attack-move when it finds one (`docs/COMBAT.md`
§12.4); under an army flag a unit more than 6 units from its slot skips the
search. Unarmed/supply → `do_attack_to_pause`: a group member whose group
`is_attacking_near` sets `pause = 15` (built, §24.9). The attack-move is a move that looks
around every 15 frames; the engagement is an ordinary `AttackOrder` stacked on
top, and when that dies the attack-move resumes.

### 7.5 `GUARD` — `do_guard@005e5c70`

*Built by item 567 (§24), which reads the post's arithmetic off the listing
and corrects one clause below: the timer's unit is the world cell, 768.*

Created by `add_guard_order@005e3e40(ox, whom, dx, dy, queue, …)`: target and
`uid`, `guard_x/guard_y` = the target's position now, `dx/dy` = the offset
asked (`Group::action_guard` passes −1, −1 for a player's click — every
member gets its own `GuardOrder` on the same target), `idle = retry = 0`,
action bit. Per frame, on an active unit target: `retry` counts down. A
target off the map or idle (`is_moving == 0`): **every 16th frame `(o + frame
+ 8) & 0xf == 0` → `find_melee_target(−1, 0, 0, 1, 0)`** (the guard's own
engagement, limited to `unit_guard_respond_range` of the post) and return;
every 16th frame `(o + frame) & 0xf == 0` → `idle += 1` and return. A
building target: within `attack_dist ≤ 0x600` nothing; farther, a one-unit
group `action_move_near(spot near it, QUEUE_NEW, MOVE_TO)`. A unit target: the
guard point is the target's position plus `dx` rotated by the target's facing
(`sinx/cosx`, reversed if its `unit_masks & 2`), validated with `invalid_loc`,
else `find_nearby_spot(0xc0..0x180, 0x60)` or the target's cell; `guard_x/y`
updated; facing = the target's when it moves, else `find_angle` to it. **Not
on that quarter-tile** → `idle = 0`, `add_move_facing_order(quarter-tile,
facing, ATTACK_TO kind, QUEUE_FIRST, 0)`, the new move's `timer = 0x1e ×
max(1, ~~tile~~ world-cell Manhattan)` (§24.4), then **`do_move` this same frame**; if still guarding
afterwards, idle animation and `retry = Random::get % 3 + 6` — **one
sync-stream draw per reposition**. On the tile: turn if needed, `idle += 1`; a
packed packer with auto-stance unpacks after `idle ≥ 0x1e`/`0x46`. An inactive
target → kill. A guard is a follow-with-offset whose engagement is the
periodic `find_melee_target`; it never calls `fight` itself.

### 7.6 `FOLLOW` — `do_follow@005e65d0`

*Built by item 714 (§28), which reads the listing and corrects two clauses
below: `oxx/whose/uid2` is the target itself unless it is inside something,
and the first fallback is the point behind the target.*

`add_follow_order@005e3f60`: `ox/whom/uid` the target, `oxx/whose/uid2` ~~its
transport if inside one~~ the target again, or its container if it is inside
one; action bit. Per frame: a followed object inside
something swaps to follow the container (and back when the original
reappears by `uid`); not seen → kill; `d = vector_dist`; the standoff `s =
clamp(los × 0x180 − k, 0x180, 0x600)` with `k = los × 0x60` if the target is
slower else `los × 0x300 / 5`, doubled if it `is_moving`; `d > s + 0xc0` →
project from the target toward me by `s`, `find_nearby_spot` (fallbacks: ~~the
projected point~~ the point `s` behind the target's heading, a ring
`s..s + 0xc0` at the target's heading, its own place),
`add_move_facing_order(spot, the target's facing, MOVE_TO, QUEUE_FIRST, 0)`
and **`do_move` this frame**; else idle animation.

### 7.7 `GROUP_PATROL` — `do_patrol@005f1910`

`add_patrol_order@005e4560(x1, y1, x2, y2, id, leader, …, queue)` creates a
**`GroupPatrolOrder`** (`PatrolOrder` alone is never instantiated) with two
waypoints (`[0]` here, `[1]` the click; further clicks append), `waypoint =
0`, `id = (group.id + frame × 10) × 100 + group.order_num`, action bit. Per
frame: a unit **not in a group**: `waypoint = (waypoint + 1) mod count` and an
`ATTACK_TO` move `QUEUE_FIRST` to it — a patrol is a loop of attack-moves,
each leg engaging what it meets (§7.4); the **leader** of a group does the same
through `Group::action_move_to(group, next waypoint, QUEUE_FIRST, …,
ATTACK_TO)`; a **follower** idles (its legs come from the leader's group move). Built, and
diffed on run184, in §27 (item 693): the leader's `QUEUE_FIRST` rebuilds
every member's patrol through `Group::redo_patrol_order@00706d90`.

### 7.8 A building's attack order

`Build::add_attack_order@00622ce0` is not an order object: it writes
`attack_ox (+0x7c)`, `attack_who (+0x81)` and sets/clears `build_masks & 4`;
`Build::do_attack` (`docs/COMBAT.md` §8.6) reads them. The simulation's
`order_building_attack` is already this.

### 7.9 `GroupAttackOrder` is dead

`OrdersMemManager::get_obj(GROUP_ATTACK)` has no caller in the export; only
`do_group_attack@005e75a0` steps it, and the only other references are
comparisons and the `OrderNames` table. A group's attack is N `AttackOrder`s
(§8.3).

---

## 8. The command stream and the group orders

## 8.1 The entry — `CommandPackage::process_*` → `Group::action_*`

A player's command arrives as a `Command` packet processed by `CommandPackage::
process_all`; the selection first, as a `GroupCommand {num, who, list[]}` →
`process_group@0094a0c0` builds a `Group` of those units (captains only); the
order packets that follow apply to it:

| packet | handler → | logged at `COMMANDMANAGER=1` |
|---|---|---|
| `MoveToCommand {to_x, to_y, set_angle, angle, orders, queued, form, width, disembark}` | `process_move_to@009497c0` → `Group::action_move_to(g, x, y, queued, set_angle, angle, orders, **1**, form, width, disembark)` | `to_x to_y queued set_angle angle orders disembark` + `form width` |
| `MoveNearCommand {…, tolerance}` | `process_move_near` → `action_move_near` | same |
| `AttackCommand {ox, whom, ignore, queued}` | `process_attack@00949c30` → `Group::action_attack(g, ox, whom, mandatory = **1**, queued, ignore)` | `ox whom ignore queued frame` |
| `SiegeAttackCommand`, `AttackGroundCommand`, `GuardCommand`, `FollowCommand`, `PatrolCommand`, `FormCommand`, `HaltCommand` | `action_siege_attack` (attack for the siege half, guard for the rest), `action_attack_ground`, `action_guard` → `add_guard_order(−1, −1)` per member, `action_follow`, `action_patrol`, `action_form`, `action_halt` → `close_orders(0)` per member | |

**`process_group` also writes `UnitData::play` (`+0xb6`)** (item 4113): for
each listed object that is alive and a unit of the package's leader, the
package's player is stored in `play` on the unit and on every unit down its
`o_down` chain; with `num = 0` it repeats the last list it recorded
(`last_objects_received`), each object only while its `uid` is the one
recorded. `Unit::init@00612100:558`'s −1 is the field's only other writer
in the export, and nothing reads it — the interface's selection
(`SelectGroup`, the console's `play`) is a different field. A package whose
`who` is not its player's leader writes nothing. `crate::Unit::play`;
`Sim::process_group_play`, called from `rondata::input::Stream` on every
`group` command. **Diff-backed** on frame 91 of run 1562 (`0/0` and `0/1`,
named by the minted file's `move_to` and `build`, read 0; the Village's
`queue_up` names a building and writes nothing; every other unit −1) and
consistent with run1100, whose commands are console lines and no `group`
(all 101 units −1). Not established: the `num = 0` repeat (no capture on
disk sends one), and a multiplayer package whose player and leader differ.
**Every golden chapter parts on it** (item 4118, parked 4118b): compared
in `widen_block`, `play` turned 93 tests red, on 526 units. Ours is −1
throughout; the original's is 0 for seat 0 and 1 for seat 1. The earliest
is chapter fifty-three's 608, `1/8`; corpse melee run1542 parts at 614
(`0/14`) and run1075 at 1114 (`0/6`). The rule is applied only where
`rondata::input::Stream` plays a `group` command. A golden line is issued
by `golden::Script::pump` without it, so these partings are the harness's
wiring, not this rule. ~~Which golden line sends the original a `group`
package, and with which list, is not read.~~ **Read (item 4900)**: every
manager issuer the DLL's verbs reach calls `CommandPackage::add_group
@0094bb60` ahead of its command, but `issue_come_out@00942c90` and the two
`issue_unqueue` overloads (`@00942c40`, `@00942ce0`); `add_group` lists the
live captains the line names, which the DLL's refusal 3 has already
required. `golden::issue` now makes the write on those names, with the
seat's `play` (`console->play`, which `be` moves with `->who`), before the
command acts (`golden::group_play`). Diff-backed on four packets' units
lines (`docs/CHECKSUM.md` §23.16): `0/6`'s `play` ours −1 → 0, theirs 0.
~~The `widen_block` compare was reverted at item 4118 and the key stays owed
(`diff::coverage`); the chapters it turned red are not re-run with it.~~
**Compared (item 4909)**: `play` stands in `widen_block` beside
`recharging`, on or off the map, and left `UNREAD_UNIT_FIELDS_OWED`; 351
golden tests and 625 `widen` tests agree, and the row turned 130 golden
tests red when ours was perturbed by one. **Diff-backed** with it: the
seat's `play` on a reseated lobby (writing 0 for seat 1 turns 11 chapters
red, chapter forty-eight's `1/6`..`1/8` on 608 first, ours 0 theirs 1), and
the `@key` options' group for `OPTION_PEASANT_ALARM` (dropping the options
arm's write turns chapter one hundred and thirteen red: Citizens `0/6` on
624 and `0/1` on 644, ours −1 theirs 0). Not established: the other six
bound options' lists (recall, scramble, queue, return, disband, gather all),
where dropping the write parts nothing (why is not read), so they stay a
reading.

**This is where an order stream enters**: a recorded game is a sequence of
these packets, and the `GLOG_COMMANDMANAGER` lines of a gamelog (detail 1:
`COMMANDMANAGER=1` in `gamelog.ini`) are the same stream in text. `orders` in
`MoveToCommand` is the `OrderIndex` kind (`MOVE_TO` for a right-click,
`ATTACK_TO` for an attack-move, `EXPLORE_TO` for auto-explore); `queued` is
the `QueuePos`; the `1` is the action bit on every resulting order. The
scripted `cheat select` + right-click path (`docs/ORACLE.md`) goes through the
very same `MoveToCommand` as a one-member group; `Unit::go_to` builds a
one-unit group and calls `action_move_to` with `0` for the action bit.

## 8.2 `Group::action_move_near@00704990` — who gets which order

For a `MoveToCommand` (tolerance 0; `action_move_to` forwards). In order: the
scenario's `ignore_orders` filter; clamp the click into the world; **split the
group by domain** (land vs sea/air; units inside a transport count as the
transport) and recurse on each half; `QUEUE_FIRST` via detach/halt/`QUEUE_NEW`/
re-append; an air leader of domain 2 returns. **The formation**: `form` from
the packet or the group's current (9 = "no formation"), `form_mod` (width);
`QUEUE_NEW` clears every member's orders; `Group::compute_form@00707c80` → a
`Form` that finds the leader (`GroupData::find_leader`), decides the formation
angle (`find_angle(centre → click)`, or the leader's facing when already there,
with the reverse flip past 90°), runs `Form::categorize`/`compute` (not read)
and leaves **one destination per member** in `to_x[128]/to_y[128]` and the slot
offsets in `off_x/off_y`. **Per member** `i`: the slot destination clamped; a
member whose slot is in a different `tregion` from slot 0 is taken out of the
group and re-slotted by `find_nearby_spot` near slot 0; a non-captain takes
its captain's slot nudged; an invalid slot → `find_nearby_spot(0xc0, 0x480)`
around slot 0. Then:

```
if (orders == MOVE_TO || orders == ATTACK_TO) && !is_modern_infantry(u)
   && !( (u.type.role & 0x10 && !(u.unit_masks & 0x40000)) || group.num < 2 || (u.unit_masks & 4)
         || u.type.domain == 1 /* sea */ || form == 9 )
     add_group_move_order(u, tile(to_x[i]), tile(to_y[i]), angle | (group.angles[i] << 24),
          id = (group.id + frame*10)*100 + group.order_num, slot = i, leader, kind = orders,
          queue, action = 1, facing = form.reverse, orig = click, disembark)
else add_move_facing_order(u, tile(to_x[i]), tile(to_y[i]), angle | …, kind = orders, pathed = 1,
          queue, action = 1, facing = form.reverse, orig = click, disembark)
```

So **a group of two or more land units that are not modern infantry, not
`role & 0x10` types (~~workers, caravans~~ — **a `SCOUT` on land or a
`BARK` at sea**, settled by the type record in `docs/GROUPS.md` §6.6
step 6) and not in form 9 each receive a `GroupMoveOrder`** (`GROUP_MOVE`,
or `GROUP_ATTACK_TO` for an attack-move) — one per unit, a shared `id`, the
same leader, each its own slot and destination. A lone unit, a boat, modern
infantry, a scout, or a "no formation" group get plain `MoveOrder`s to their
own slots. Then `update_
positions(leader)` fills `GroupData::curr_x[i]/curr_y[i]` — the slot offsets
rotated by the leader's move angle — and (in outline) **the leader's path is
computed once** (`find_wpath` from the leader's cell to slot 0) **and copied
to every member translated by its slot offset**, each waypoint re-validated;
the group paths once and offsets.

**A computer's newborn squad in a pushed group on its army's index walks
plain** (item 4389, run1679, one reading and the dump; **built by item
4391**, diff-backed on 7162 and 7163, below). The gate
above holds on both sides; what parts is `unit_masks & 4` going into it.
Slot 1's Longbowmen `1/30` (captain), `1/31` and `1/32` (`TypeIndex` 127,
land) are born on 6993 in pool group 65. Group 65 is army 1's index, and
the `play` 1 package of 6920 had moved the army's Bowmen out of it, to 64.
In theirs, `get_army@00649d70` answers −1 for them, because group 65's
`army` is −1. So `think_attack`'s `add_to_army@005f7740` runs on each
32-frame edge of the captain's. `normalize` counts group 65 through the
index, `get_unit(0)` answers the squad's own captain, and
`go_to_unit@005f78c0` marks the squad (no walk, the distance 0).
`add_unit` then finds the captain already in group 65 (`Army::member@006f8de0`)
and does nothing. The captain's `work@0060d180` clears its own bit on the
same edge, so the bit is on all three on 7162. The army's tick on 7162
moves the index's group, and the gate sends each member a plain
`ATTACK_TO`. Ours seats the joiner on the army (`docs/GOLDEN.md` §77, the
arm kept for a joiner the record already lists), so `army_of` answers
army 1 from 6995 on. Nothing re-marks, and the same tick issues
`GROUP_ATTACK_TO`. The value diff and its reading are in
`docs/journal/2026-11-18-item-4389.md`.

**Built (item 4391).** The seating arm stays, so the army's tick acts on
the record as the original's does on its index. It now also marks the army
`adopted` (`crates/sim/src/ai/army.rs`, `Army::adopted`), and it first
walks to the record's first live member, so `go_to_unit` marks the squad
on the first join too. `army_of` answers `None` while the mark stands,
which is `get_army`'s −1. So `add_to_army` re-runs on each edge, `go_to_unit`
re-marks the squad, and the seated `add_unit` finds the joiner listed and
adds nothing. `Army::add_unit`'s own push arm clears the mark, because
`Army::add_group` writes the record's `army` back. On block 7162 ours carries
the mark on all three. On 7163 each heads a plain `ATTACK_TO`, as theirs
does (`a_pushed_group_s_member_answers_no_army_on_both_sides`).

**Built (item 4395): the army's own moves claim the record.** Three
writers of the army's id into a group record's `army` (`+8`) stand
beside `Army::add_group`. `Army::do_forming@006f43c0:39` writes
`*(short *)(this + 2)` into each populated record it walks.
`Army::march_to_target@006f4d80:91` and `Army::send_here@006f98a0:48` do
the same. So the forming tick on 7162 that sends the squad its plain
`ATTACK_TO` also ends the −1. `get_army` answers army 1, `add_to_army`
stops re-running, and each member's own 32-frame edge in `work` clears
`unit_masks & 4`. In theirs it goes down on 7170 (`1/31`, `1/32`) and
7171 (`1/30`) and stays down. Ours kept re-marking each edge to the
take's end. So on the next tick, 7418, the gate gave ours plain
`ATTACK_TO`s, each pathed onto the member's own raw slot, which is where
it already stands. All three arrived and were killed in `do_move` on the
frame they were laid. Theirs' followers took the group order. Its
degraded move to each one's own snapped slot is in the dump on 7419:
`orig` equals `dest` per member, (30888, 21192) for `1/31` and
(30936, 20952) for `1/32`, against the 7163 move's `orig` (30919, 21067),
the click. In ours, all three claims are `Sim::army_claim_record`, which
clears `Army::adopted`. The forming's is the one the walk reaches:
`the_army_s_forming_claims_the_adopted_record_on_both_sides` reads
block 7200, where the mark is down on all three on both sides and ours
answers army 1. `REPAIR_WALKED` is whole, (8500, 8500, 1600, 0). The
march's and `send_here`'s arms are one reading each; no walk on file
tells them apart from the forming's.

## 8.3 `GroupMoveOrder` per frame — `do_group_move@005e79a0`

`G` = the order: a `MoveOrder` plus `oxx/whose` = the leader, `id`, `form_id` =
my slot, `group_angle`, `in_group`.

- `group == −1` → `ungroup_move_order(id, 0)`.
- **The leader**: if my action is `ATTACK` and every 32nd frame its target is
  within `0x900` → `Group::kill_group_move(group, id)` (the whole group drops
  the group move for its attacks). Else **`do_move(G)`** — the leader moves
  exactly like a lone `MoveOrder` — and if still going: `group.new_speed =
  get_speed(x, y, 1)`, `group.speed = old new_speed`, `update_positions`.
  `do_move` returned 0: an attack-context collision → `kill_group_move` then
  `Group::distribute_attack(target)`; else `ungroup_move_order`.
- **A follower**: sanity on the leader (exists, on the map, in my group, has a
  group order with my `id`); my index in `group.list` is rewritten to
  `form_id` every frame. Leader lost and I am more than `0x5ff` from its cell
  → `Group::refresh_group_order@00713a50(id, me)` — **I become the leader**
  (offsets re-based on my slot, every member's order rewritten to name me via
  `modify_group_order`); else `ungroup`. My action is `ATTACK` with its
  target in range → kill. Otherwise my target this frame is **`leader.pos +
  group.curr_x[form_id]/curr_y[form_id]`**, pushed as a one-entry path: the
  slot reached (the leader's distance to it within `0x60` of mine, or I am
  within `0x180`) → `in_group = 0`, `ungroup`; else heading = `find_angle(me →
  slot)`; within 60° of the leader's heading → walk to the slot (`in_group =
  1`); else if the leader has a path → its next waypoint plus my offset; else
  the midpoint. **Speed**: heading agrees: `group.speed = group.new_speed =
  min(group.speed, UnitData::speed(me))` — the group's speed becomes the
  slowest reporting follower's — then `v = get_speed(x, y, 1) + min(v / 3, 9)`
  — **a follower walks up to a third faster (capped +9) to hold its slot**;
  heading disagrees: `v = get_speed(x, y, 0) / 2`. An invalid slot within
  `0x300` Manhattan may add a flock of birds (**one sync-stream draw**) and
  `ungroup`. **`move_step(this, G, v)`** — the seam into `docs/MOVEMENT.md`'s
  unit step with the speed passed in — and **its return value is the
  formation's end condition**: `move_step` answers `0` from exactly three
  places, all of them a step it did *not* take (blocked and still owing a
  turn, blocked and handed to `resolve_unit_collision`, and a tile
  `invalid_loc` refused), and on any of them the head order is re-read and
  the squad `ungroup`s — or takes the attack-context hand-off, when the
  action is `ATTACK`/`GROUP_ATTACK` or the order is `GROUP_ATTACK_TO`,
  `collide != 0`, and `collide_o/collide_who` is a valid target
  (`Group::action_attack` for a grouped `GROUP_ATTACK_TO`,
  `kill_current_order` otherwise). **The first reading read that zero as
  "arrived"**, which is the one thing it never means — arrival returns 1
  — and it is struck: `docs/COLLISION.md` §5.3 has the three sites and
  the run that pins them (item 236, 2026-09-06). The leader's tail off
  `do_move`'s own 0, three bullets up, is the same tail.

`ungroup_move_order@005fd140(id, sub)`: finds the group order with that `id`
and **replaces it in place with a plain `MoveOrder`** (`GROUP_MOVE → MOVE_TO`,
`GROUP_ATTACK_TO → ATTACK_TO`) copied field-for-field, `dest = 0`, `orig =
x/y`, flag 1 cleared and `kill_current_path` unless I was the leader; then the
same for every subordinate down `o_down`. So a group move *degrades* into N
independent moves to the same slot destinations, one unit at a time.
`kill_group_move(id)`: every move with that `id` (not `GROUP_ATTACK_TO`) loses
flag 1, its path, and is killed. `Groups::process@006fa210` runs once a frame
for one slot of each player's 64 group slots, purging dead members and
resetting `group.speed = new_speed = UnitData::speed(leader)`. `UnitData::
get_speed(x, y, 0)` caps a unit **with no action** at `group.speed`; a
player's group move carries the action bit so the cap does not apply to it —
the formation holds by the follower's boost, and the leader is not slowed
(medium: `find_leader` unread).

## 8.4 N independent moves plus an offset — the verdict for v1

Almost — the engine itself degrades to exactly that through `ungroup_move_
order`. Right with no extra work: the destinations (one per unit, from the
formation's slot table, its own sub-area), the path (one, offset per unit),
the end condition per unit, and every case the original already treats as N
plain moves (a single unit, boats, modern infantry, workers, form 9). Wrong
per frame for a land formation of two or more: followers track the leader's
*current* position plus a rotated offset, not the destination (the formation
bends around corners and re-forms when he stops); the follower speed boost
and the cutting-corner halving; leader loss and hand-over; the attack-move
interaction; and the flock draw on an invalid slot. For the harness: the
per-frame positions of followers in a group move will not match under the
N-moves model; the arrival positions will; the RNG stream diverges on the
first invalid-slot flock. A faithful `GroupMoveOrder` is one struct and one
function on top of the `MoveOrder`/`move_step` the simulation has; the
genuinely new inputs are `GroupData` (`curr_x/y`, `speed/new_speed`, `list`,
`march`) and `Form::compute`'s slot table.

## 8.5 `Group::action_attack@00712490` — N attack orders

A building group sets the three `Build` fields per building (§7.8). Unit
groups: `QUEUE_FIRST` via detach/halt/recursion; a capturable city →
`check_capture` and a group move to it; then per member (three passes by
domain, skipping the `ignore` mask's kinds): a plane gets a strafe; a unit
whose action is already a mandatory `ATTACK` on this target with fewer than
three orders queued and not in range keeps it; a packing packer clears,
casts `UNPACK`/`PACK` if the range says so, then `add_attack_order(o, who,
QUEUE_LAST, mandatory, 1)`; a unit that cannot attack a building target gets
a move to its cell + `check_capture`; and the main path: **`add_attack_order
(unit, o', who', queue, mandatory, action = 1)`**, where `o'` is the clicked
target unless `mandatory == 0`, in which case `find_melee_target(min(dist +
0xc0, unit_respond_range × 0x240), …)` picks something nearer and the click is
the fallback. `group.order_num += 1`. **A right-click attack with ten units
selected is ten `AttackOrder`s, each stepping `do_attack → fight` on its own**,
with no coordination beyond `Group::distribute_attack@00713390` when a group
move ends on a target: members whose head order `is_attack` and in range of
`(o, who)` are counted, the rest have their target cleared; fewer than two in
range → every attacking member gets kill + `add_attack_order(o, who,
QUEUE_FIRST, first member's mandatory, first member's action bit)`.

**The verdict stands, and it now has a record to be diffed against**
(2026-08-26). run31 is the first dump holding `GroupMoveOrder`s
(`docs/GROUPS.md` §12.1): the order the simulation stands in for with a
plain `MoveOrder` is on disk, with its slot destination, the click it came
from, the leader it was laid out around and the member's slot index. What
the seam costs is therefore measurable now rather than argued, and the
~~thing to measure first is step 6's `angle + (angles[i] << 24)` against the
`MOVEORDER` base's own `angle`.~~ **First thing measured, 2026-08-26.** The
order's `angle` is the formation's own to the bit on all 945 of run31's
order blocks, and its `facing` (`MoveOrder +0x28`) is the mirror the layout
used — which turned out to be a *live input* rather than a record:
`Unit::kill_current_order` hands it back to the group when the order dies,
and that is the flag `compute_form` reads at the next click
(`docs/GROUPS.md` §6.3). The simulation carries both now —
`Sim::add_move_facing_order` puts the formation's bearing plus the slot's
packed byte into the order, and `MoveOrder::facing` carries the mirror out
with it — so what is left of this seam is the per-frame follower, not the
order. **The `pathed` argument left it too, 2026-08-26**: the group's
adders pass 1 (the table in §1.3), and now that `Group::action_move_near`
plans the whole chain itself (`docs/GROUPS.md` §6.7) the simulation passes
it too — so a group's move order is born with `flag::PATHED` set and a
stack under it, and `do_move` no longer re-plans it a frame later. The `angles[i] << 24` term is still all-zero in every run on disk (a
Line leans nowhere), so the byte's **sign** rides on the listing alone
(`docs/GROUPS.md` §13).

## 8.6 `GroupMoveOrder`, landed — 2026-09-04

§8.4's verdict is overturned for an **army's** group: see §15.

---

## 9. The start of a game

## 9.1 The sequence — `Game::run@00584590`

`GameLog::init`; `game_random->random_seed = info.seed` (the lobby seed —
`SEED` in `-config`, `Seed` in `rise.ini`); **`Game::init_rules_and_teams@
00589bb0`** — inside, in order: randomised `starting_technology == 9`,
`Map::set_map`, **`init_starting_resources`** (§9.4), `Leaders::init`,
`num_nations/num_players`, `init_teams`, `init_handicaps`, `init_tribes` (a
random tribe is `rand % 24`, from `game_random`); `init_console`,
`init_type_backup`; **`Game::init(0, is_scenario, 0)`** → `init_data`,
`World::init`, **`Setup::build_game`**, then `Setup::reinit_game_units` (every
alive object's `z` re-read from the terrain); `clock_init`, `solo_init`
(hotkey housekeeping); `playing = 1`; **`GameLog::begin_game`** — the `[Start
Game]` dump at `frame == 0`, **the state after `build_game` and before any
`do_frame`**; then `Game::loop` → `do_frame` (§2.1). There is no simulation
pass between `build_game` and `begin_game`.

## 9.2 `Setup::build_game@005ac190` — the world, then one empire per player

`random_seed = info.seed` again; **`frame = tick = 0`**; `world_pop/cities/
villages/total_units = 0`, the market tables (`market[k] = 0x32`, flux 15);
`Objects::clear`, `Groups::clear`; `world->seed = rand % 0xffff + 1`. The
random-map path: `Map::new_map` → `game_map->make(num_nations, …)` (the
map-maker places the start cells into `world->start_x/start_y` with
`game_random` draws, at least 5 then 3 cells from the edge), `Terrain::init`,
`mark_forest`. **The start-slot order**: `Game::start_list[k]` is the player
indices — a random permutation when the map randomises starts (`rand & 7`,
re-drawn until fresh), else identity; `Leader::init(who, tribe, who)` for every
active player; then **`build_empire(who, slot)`** for each, `start_index[who]
= k`; then `World::analyze_map`, **`compute_all_territory`**, `Herd::
create_units`, scripts. (The scenario path runs `ScenarioRead::import`
instead; CtW its own setup; out of scope.)

**Second reading (`docs/audit/2026-08-21-orders.md`, S1, S5).** Two
additions. `build_game` **re-seeds `game_random` from `info.seed`** at its
head, so `init_starting_resources` and the tribe roll (inside
`init_rules_and_teams`, §9.1) and the map, the permutation and every
`place_unit` draw are **two separate walks of the same seed**, not one
stream. And in a team game, unless `world +0x30 == 0x16`, **each player's
teammates are placed immediately after it**, at consecutive start
positions — which start cell a player gets is not `start_list` order alone.

**Counted (2026-08-24, run11's checksum trace — `docs/ORACLE.md`, "The
setup path's checksum trace is the RNG state").** On the harness's lobby
(seed 12345, Great Lakes, Small, two players): the random nation 1 draw;
the world seed 1; the map maker 3 + 5,568 + 1,016 + 3 + 1,824 + 231 +
2,920 inside `Map::make` and 173 in `make_rivers`, none in `Terrain::init`;
**the start permutation 8**; the AI's `Leader::init` 20 (the personality)
and the human's 0; **the two `build_empire`s 1,293**; `Herd::create_units`
44; nothing after. The state entering frame 0 is the trace's last record,
and `build_sim` installs it rather than modelling the walk.

**`build_empire@005abb80(who, slot)`**: `city = build_cities(who, slot,
starting_town)`, then `build_units(who, slot, city, starting_town)`; Spanish →
`leader_flags |= 0x1000`. **`build_cities@005ab910`**: `home_reg` = the start
cell's region; `starting_town == 0` or a CtW nomad → `−1` (no city); else
`o = find_free(who, 2000, 3000, &build_mark, −1)` (= 2000 on a fresh table),
`snap_center` of `VILLAGE` at `(start_x × 0x300, start_y × 0x300)`, **`Build::
init(who, VILLAGE, o, x, y, 0)`** (Chinese with the bonus → `TOWN`), **`Build::
activate(0, 0, 0)`** (`captured = 0, announce = 0, counted = 0`, `docs/CITIES.md`
§4) — **the starting city is a finished, active city at frame 0**;
`cities_built++` by hand; `compute_all_territory`; `starting_town == 3` →
`large_city_buildings`, `== 2` → `small_city_buildings`, then
`build_civ_specific`.

**The pre-placed buildings — `small_city_buildings@005aae10(who, city)`**,
each a `Leader::produce_building(leader, type, city.o, 0)`, in this order:
`WOODCUTTER`; then **Americans** with `AMERICANS_STARTING_FARMS > 0` → that
many `FARM`, else **Lakota** → none, else **three `FARM`**; then `LIBRARY`.
So the default is **`2001` woodcutter, `2002–2004` farms, `2005` library**.
`large_city_buildings`: `WOODCUTTER`, five `FARM` — **none for Lakota**, and
no American override on this list — four `TOWER`, `LIBRARY`. `build_civ_
specific@005ab760` adds a `MARKET` for Nubians or Dutch, `UNIVERSITY` for
Greeks (`GREEK_UNIVERSITY_EARLY > 1`), `TEMPLE` Koreans, `GRANARY` Egyptians,
`LUMBERMILL` French, `SENATE` Iroquois, each behind its power constant.

**Second reading (C2, C3).** The small list's tests nest Americans *outside*
and Lakota *inside* — no tribe holds both powers, so the order is not
observable, but the code's is as written above. The Large Town's five farms
are inside the Lakota exemption, which the first reading omitted (its §9.3
already subtracts the matching five citizens).

**Who chooses the site: `Leader::produce_building@006e1400` — the AI's own
placer, with `frame == 0` special cases.** Not the map-maker, not an offset
table. In shape: the anchor is the city's tile; a spiral over `circle_x/
circle_y[1 .. circle_radius[(get_radius(city) + 2) / 4])`; per cell in bounds,
`wdata.flags & 0x4000` clear, `check_building_wcoord`, `buildings_allowed`,
`is_ocean` matching the type's domain, `blocked_site` at the snapped centre
(`docs/CITIES.md` §2.6); **score: `FARM`/`MINE` → `find_friends` adjacent
same-type count `n` → `(n+2) × 1000`, else `4000/dist + rand % 500`** (a
sync-stream draw per candidate); **`WOODCUTTER` at frame 0: 1000 if `dist ≤
3`, 500 if 4, 250 beyond, times the cube of the forest count `blocked_site`
returned**; best wins; a second pass jitters within a 2 × 2 box with
`rand % 100` per unblocked sub-position (the woodcutter instead scans for the
most forest, no draw). **At frame 0 the creation is `Objects::init_build(who,
type, x, y, 0, −1)` then `Build::activate(0, 1, 0)` — the starting buildings
are complete and active, not construction sites.** (`frame != 0` is the AI's
live path: pay, `init_build`, pick the nearest idle citizen, `action_swarm_
around(BUILD_AT)`.) **The starting sites depend on the seed and the map; the
harness takes them from the dump and does not reimplement the placer.**

## 9.3 `Setup::build_units@005aafc0(who, slot, city, starting_town)` — the units and their orders

The start tile `(sx, sy) = (start_x[slot], start_y[slot])`, centre `(sx ×
0x300 + 0x180, …)`. **How many citizens**: `get_starting_citizens@005aaf50` is
a four-way jump table the decompiler could not recover; the PE bytes at
`0x5aaf50–0x5aafa6` settle it: `(n, ordered)` = **`(3, 0)` for Nomad, `(4, 0)`
for a city only, `(5, 2)` for a Small Town, `(10, 5)` for a Large Town**;
`starting_town ≥ 4 → 0, 0`. Then `starting_resources == 7 → n += 8`; `== 8 → n
+= 12`; Americans with `AMERICANS_STARTING_FARMS > 3` and a Small Town → `n +=
farms − 3`; Lakota `−3`/`−5`; Koreans `+ KOREAN_CITIZENS[0]`.

**The scout first** (`starting_town != 0`): `SCOUT` (or the tribe's graft),
`current_upgrade`, **`place_unit(who, city, type, centre)`**; Spanish:
`SPANISH_EXTRA_SCOUT` more, **plus one further scout when `info.reveal_map >
1`**; Dutch: two `MERCHANTDUTCH`; Greeks (and only with a city):
`GREEK_START_SCHOLARS` scholars, each `go_inside` the nearest own
`UNIVERSITY` if one exists. **`place_unit@005abca0`** — the scattered
placement: up to 60 tries (500 for a Nomad): `idx = rand % circle_radius[r]`
(a sync-stream draw per try) with **`r = 2` on a start with a city, and on a
Nomad start `r = 8` for the first unit, `r = 0x18` (24) once
`LeaderData::active != 0`**; the cell = the city's tile + `(circle_x[idx],
circle_y[idx])`; accept if in bounds, **same `region` as the anchor**,
`wdata.flags & 0x30 == 0`, land, `flags & 0x100` clear, **`wdata.down < 0`
(no object on the cell)**, the `tdata` word's bit 14 clear and low two bits
not 3, `flags` bit 15 clear → `Objects::init_unit(who, type, cell centre,
−1, −1, −1)` — **and return, with no `come_out`**. After 60 failures: no
city → `init_unit` at the point + `come_out(0)` (the only `come_out` path);
a city → `Build::train(city, type)`. **No order is given**: the scout, and
every Nomad/City-only citizen, starts idle.

**Second reading (U4, U6, U8, U15).** The ring radius above is the
correction: the first reading gave `circle_radius[2]` for every start, which
is right with a city and wrong for a Nomad. `come_out` is the exhausted
no-city path only. And under a Nomad start (`starting_town == 0` with no
city) **`has_tribe_bonus` returns 0 for every power** — a Nomad Greek gets no
scholars, a Nomad Spaniard no extra scouts, a Nomad Korean no extra citizens.

**The citizens**, `n` of them, index `i`, farm cursor `k` from 0:

- `starting_town < 2` → `place_unit` (scattered, idle).
- `starting_town ≥ 2`, in four steps, the first match winning:
  1. **`i < ordered` → `2001` unconditionally** — the woodcutter, with *no*
     type or capacity test; the only gate is `2001 < build_mark` and the
     object's alive bit at creation. **A dead `2001` sends the citizen to
     `place_unit` (idle), not to the farm scan.**
  2. `i ≥ ordered` → scan `t = 2002 + k, …`, stepping while the slot is
     alive and not a `FARM`, and stopping at the first `FARM`, the first
     dead slot, or `build_mark`; the cursor advances past it.
  3. **The stopping object** — the farm, or, when the scan found none, the
     last building it looked at — is accepted if it `is_active`,
     `is_gather_type` and is **not** a `UNIVERSITY`. That last guard is
     live, not vacuous: `UNIVERSITY` *is* a gather type, and the Greek one
     is produced last, so a citizen beyond the farm count (Koreans,
     `starting_resources == 7`) would otherwise be put to work in it.
  4. Otherwise `2001` again, behind the full four-way guard (`is_active`,
     `is_gather_type`, not a `UNIVERSITY`, `num_gatherers < gather_max`);
     else `place_unit` (idle).

  **For a target `t`: `o = Objects::init_unit(who, citizen, t.x, t.y, −1,
  −1, −1)` — created at the building's centre; `Unit::come_out(u, 0)` —
  steps off the footprint to the nearest free spot beside it (§5.8, §10);
  then, unless `starting_resources == 8`, `Unit::add_gather_order(u, t,
  QUEUE_NEW, 0)`** — which also `Build::add_gatherer`s it at once (§6.2).

  **Second reading (U10, U11).** Steps 1 and 3 are the corrections. The
  first reading read step 1 as "2001 if alive, else scan", which would send
  a citizen to a farm when the woodcutter is dead; and it read step 3 as
  applying only to a farm found, making the university guard look vacuous.
  Both readings got the *default* Small/Large outcome right — the last
  building on those lists is a `LIBRARY`/`SENATE`/`TEMPLE`, none a gather
  type, so the fallback is what fires — and both misdescribed the rule.

**Measured past the farm list** (item 1496, run651, `starting_resources == 7`: thirteen citizens, `docs/AI.md` §129): the
first two at `2001`, the next three at farms `2002..2004`, and **the following four at `2001` again** — step 4's guard, the
woodcutter's `num_gatherers < gather_max` (six) — and the last four idle (`flags 9` in the dump, no order): block 1's
`filled_gather_slots[timber]` is 6 and `[food]` 3 on both leaders.

So for the default Small Town: citizens `1, 2` are created at the woodcutter
`2001` with `GATHER 2001`; `3, 4, 5` at farms `2002, 2003, 2004` with a `GATHER`
on each; the library `2005` and the city `2000` get nobody; Large Town: `1..5`
on the woodcutter, `6..10` on farms `2002..2006`. **That gather order is the
only thing in each citizen's list at frame 0**, and its first step (§6.3,
§6.4) is what moves the dump's citizens on frames 2–4 without anyone issuing
anything. The AI's scout carries no order; it moves because the AI orders it
on an early frame — an AI order, not a scripted start; `ai off` in the
console would pin it still.

**Second reading (F4) — the mechanism, corrected.** The first reading
attributed the scout's first move to `Leaders::strategy_all` on frame 0.
`strategy_all` does run then, and `Leader::plan_strategy` does skip its
cadence early-out at frame 0 and run the full sweep — but that sweep
**issues no order** (it contains no `action_*` or `add_*_order` call; it ends
in `check_orphaned_buildings`, `compute_sites(0)`, `production_step = 1`),
and the decision half `production_ai` only begins at frame 1, behind its own
human gate. The scout's first order comes from the **idle path**,
`Unit::think → think_scout` (§2.4). The observation stands; the attribution
does not.

**The id scheme.** `Objects::clear@0065d740` sets per player `unit_mark = 0`,
`build_mark = 2000`, `wall_mark = 3000`; `Objects::find_free@0065ad60(who,
base, limit, &mark, want)` with `want < 0` reuses a dead slot in `[base, mark)`
or allocates at `*mark` and increments. `init_unit` calls `find_free(who, 0,
2000, …)`, `init_build` `find_free(who, 2000, 3000, …)`. On a fresh table the
first unit is `o 0`, the first building `o 2000`, per player — scout `0`,
citizens `1..5`, city `2000`, the five buildings `2001..2005` in production
order. `init_unit` creates `uber_size` `Unit`s per call chained by
`o_up/o_down`; the captain is placed exactly at `(x, y)` by `Unit::init`
(`set_new_location`), followers `find_nearby_spot`-placed; each fresh
`Unit::init` does `close_orders(0); clear_partial_path; update_action` — **a
fresh unit's order list is empty**. A citizen's `uber_size` is 1.

## 9.4 `Game::init_starting_resources@0058a500`

For each of the six goods: `starting_resources == 12` → replaced by `rand %
12` first; `base = Constants::starting_goods[i]` (`+0x234`), or
`starting_goods[0]` for every good but **knowledge** when the setting is 7;
the lobby
row `starting_resources.list[setting]` gives `lo` (`+0x3c`) and `hi` (`+0x40`):
`lo == 0 → base / 2`; else `lo × base + (span × base > 1 ? rand % (span × base)
: 0)` — **a sync-stream draw per good whenever the row has a spread**; setting
8 → 99999. `Leader::init@006e3930:881–897` pays it: `bucket_add(t, starting[t])`
for every `type_avail` good; Barbarians' defenders `× (starting_resources2 +
1)`; a CtW nomad `× ctw_nomad_starting_res_x`; then **Persians** scale FOOD by
`(PERSIANS_BONUS_FOOD + 100)/100` and **Greeks** with `GREEK_DELAY_KNOWLEDGE`
have KNOWLEDGE zeroed. The lobby's start *age* is `docs/TECH.md`'s.

**Second reading (R2, R3).** The exempt good under setting 7 is index **3,
`KNOWLEDGE`** (`if (setting == 7 && i != 3)`), not wealth (index 2) — the
first reading named the wrong good. The constant is
`ctw_nomad_starting_res_x`, and the Persian and Greek terms were missing.

---

## 10. The spatial queries — `find_nearby_spot`, `invalid_loc`, `adjacent_to`, `covers_tile`

Every walk an order makes ends at a point `UnitType::find_nearby_spot@0061de70`
returns, and the function is **deterministic and RNG-free** (no `Random::get`
on the path, nor in the collision helpers). Settled in the disassembly where
the decompiler dropped the angle arithmetic and the `project` call.

**`find_nearby_spot`** — `this` is the unit *type*; returns **0 = found**
(`out` = the spot) or 1 (`out` = the input point). The parameter names are
the original's, from `llvm-pdbutil dump --symbols` (R7 N2):
`(x, y, to_x, to_y, min_radius, max_radius, radius_step, bias_angle, filter,
not_o, not_who, ignore_units, uber_unit, ox, whom, reg)`. Note that
**`Unit::find_nearby_spot` drops its `ox`/`whom`** — `come_out` passes a pair
into those dead slots (R7 N13).

- **Defaults**: `(min > 0 && max == 0) || max < 0` → `max = min + 4 ×
  big_radius` (`min + 0x240` when `big_radius == 0` and not `unit_flags &
  0x10`; a **squad** placement — `uber_unit != 0` — is instead
  `min + 0xc0 + 4 × (((uber_size − 1) × guy_spacing) / 2 + big_radius)`,
  which the first reading understated as "half a formation": it misses both
  the `× 4` and the `+ 0xc0`. R7 N3); `max < min → max =
  min`; `step ≤ 0 → (max − min) / 8` (truncating), at least 1. `min == 0 &&
  max == 0` is *not* a default: one ring of radius 0, one candidate — "is
  this exact point free", how the swarm's `+0x30` nudge is re-validated.
- **The candidate sequence**: rings `r = min, min + step, …, max` (the last
  clamped to `max` and searched); on each ring with `r > 0`, **31 bearings
  in the order `k = 0, 1, −1, 2, −2, …, 15, −15`** at `angle + k/16 turn`,
  plus a thirty-second when `|k| ≥ 8` — the fifteen sixteenths `0, ±1/16 …
  ±7/16`, then the odd thirty-seconds with `17/32` twice, `1/32` never and the
  direct opposite never; the point is `(x + sinx(a, r), y − cosx(a, r))`
  (`docs/MOVEMENT.md`'s table), **snapped to the centre of its 48-unit
  quarter-tile** (`div3(v >> 4) × 0x30 + 0x18`). A ring with `r == 0` has the
  one candidate `(x, y)`. The first candidate that passes wins.
  **Read off the listing, not the decompiler** (2026-09-04, item 223): the
  bearing counter's own feedback — `k ← 1 − k` for `k ≤ 0` and `k ← −k`
  otherwise, at `61e085`–`61e094`, then the tail's `inc`/`cmp $0x10` at
  `61e3ab`–`61e3ba` — is what generates `0, 1, −1, 2, −2, …, 15, −15` and
  ends the ring at 16; the tail's radius arm at `61e3c0`–`61e3dc` is what
  makes the sweep **radius-major**, all 31 bearings before `r` advances. The
  half turn is `61e017`–`61e023`: `lea 0x7(%ecx)`, `cmp`, `sbb`, `and
  $0x8000000` — set for `k > 7` *and* for `k < −7`, since `k + 7` goes
  unsigned-huge. The decompiler prints the counter's post-mutation value
  and reorders the `project` call, which reads as a different list; the
  listing settles it, and it is the list above.
- **The test, in order**: on the map; `region` (if asked) — the cell's
  `WData.region`, or `region2` for an ocean tile of a coastal cell; not a
  `0x4000` tile (air exempt); **not on `bo`'s footprint** (the corner exactly
  as `tile_corner`; a FARM is exempt for a citizen type — a peasant may stand
  anywhere on a farm); terrain class by domain — sea needs ocean (a warship
  also `!(T & 0x2400)`), land needs *not* ocean (**forest, road, mountain,
  cliff all pass here** — `invalid_loc` is the stricter predicate, and
  `find_path` later teleports a unit off a tile it rejects); collision —
  `nocoll` accepts anything; else `FILTER_NOT_ME`/`CAN_COLLIDE` with a real
  `(o, who)` — **the pairwise pair, `docs/COLLISION.md` §5.2** — use
  `Objects::find_collision` (land: `CollCheck::collide_here`
  with `new_block_radius` in quarter-tiles) **and** `find_ordered_collision`
  (a 9-cell walk against other units' `orders_x/y` — a spot another own unit
  is walking to is taken); any other filter uses `find_unit_with_radius`
  (reject iff `vector_dist ≤ other.big_radius + r_coll`) and the own-player
  ordered variant. A building's `new_block_radius` is 0, so only `0x4000`
  tiles and the footprint test keep units off it.
- **A squad placement never takes the pairwise pair** (2026-09-07, item
  250). The `uber_unit` test is `61df3e`, and `bVar17` is written in the
  arm it does **not** take (`61df5f`–`61df7c`: filter 3 or 5, `not_o ≥ 0`,
  then `bVar17 = not_who ≥ 0`), so `uber_unit != 0` goes down the general path whatever
  its filter says — `ObjectsData::find_unit_with_radius@00659890` over
  every player's positions, and, because `not_who` is a real player there,
  `ObjectsData::find_unit_ordered_with_radius@00658ef0` beside it: one
  player's own units, only those whose current order is one of the seven
  move kinds (`658fad`–`658fce`), measured to `orders_x/orders_y`
  (`658fdc`) against the same `big_radius + r_coll` disc. And `r_coll` is
  not the plain block either: `61df42`–`61df58` adds
  `((uber_size − 1) × guy_spacing) / 2 + 0x30` to it, so a squad asks for
  the room it will stand in. Both halves matter — `Unit::go_to`
  (`docs/ARMY.md` §4.3) is this crate's one `uber_unit` call site, and
  with the pairwise pair it answers a ring two steps in from the
  original's.
**The ocean the ring could stand in (2026-09-01).** The terrain-class test
above was **not implemented** — `find_nearby_spot` asked `World::accepts`,
which is a cell-bounds test the sweep's own bounds check has already made —
so a land unit was free to take a spot on an ocean tile. It cost nothing
until a swarm ring was drawn around a *coastal* site. run56 frame 2977:
player 1's citizen `o 11` is sent to build the AI's Dock at
`(44160, 41856)`, `R = 4 × 0x60 + 0x30 = 0x1b0`, base bearing
`find_angle(me − site) ≈ 311°`; the sweep's `k = 0` is refused by the
footprint and `k = +1` lands on tile `(228, 215)`, whose mask is `0x420` —
surface `0x20`, ocean. The original refuses it and takes `k = −1`, one
bearing later in the `0, 1, −1, 2, −2, …` order. With the test in place
this crate takes `k = −1` too, and unit `1/11` walks the original's own
line for the whole of run56. `docs/AI.md` §21; the reason it took until now
is that no capture on disk had ever put a swarm ring on a coast.

- **The `(-1, -1)` form** (2026-09-01): `Unit::do_cast` and
  `SpellType::cast_transport` are the two sites that pass `FILTER_NOT_ME`
  with `not_o = not_who = -1` — nobody is exempt, and the block, the
  domain and the radius defaults are the **type's** rather than a unit's.
  The bias is `0x55555555` and the radius `constants.unit_board_distance`,
  and what they are asking is "is there water a barge could be born on"
  (`docs/TRANSPORT.md` §6.1). `find_nearby_spot_type` in `orders.rs`.
  **And its collision half is not the pairwise pair** (2026-09-02): the
  flag that selects `find_collision`/`find_ordered_collision` is set at
  `0061deb0` only when `not_o` and `not_who` are *both* non-negative, so
  this form falls to `find_unit_with_radius` — reject iff `vector_dist <=
  other.big_radius + r_coll`, with `r_coll` the asking type's `+0x240` —
  and its ordered sibling is skipped outright because that one is guarded
  on `not_who >= 0`. `docs/COLLISION.md` §5.2.1 has the predicate and what
  reading it as the pairwise pair cost: East Indies' long word, 5819 →
  **6164**.
- **The base bearing** at every build/repair/gather/garrison call site is
  **`find_angle(me − target)`** (asm-confirmed at the swarm, garrison and
  gather sites): the sweep starts on the unit's own side of the target.
  `come_out` uses south (`0x80000000` — the literal is at `617c33`, into
  the slot `6184cc` pushes; the first reading could not find the write and
  called the bearing diff-backed), `find_path`'s teleport and `go_to`
  `0x55555555` (a third of a turn — arbitrary, not a sentinel), and
  `init_unit` the **captain's** angle for the squad members it creates —
  which for a freshly built squad is `Unit::init`'s own `0x55555555`. **`Animal::do_idle`'s far wander is `0x55555555`
  too** (2026-08-31, item 102), which is the one place the difference has
  been measured: reading it as the animal's facing put run39's `8/3` 180°
  out and cost 125 frames of East Indies' word — `docs/SYNC.md` §3.19,
  `docs/ANIM.md` §7. Where a call site's bearing is a literal it is worth
  reading as one; the natural reading is the wrong one at three of the six
  sites here.

| caller | centre | min | max | step | `bo` |
|---|---|---|---|---|---|
| `action_swarm_around` (build/repair/gather approach) | the site | `min(x_size, y_size) × 0x60 + 0x30` (halved for a FARM under `BUILD_AT`) | 0 → default | −1 → `/8` | the site (footprint refused) |
| the `+0x30` nudge | the nudged point | 0 | 0 | 0 | the site |
| `do_garrison` | the target | `size × 0x60 + 0x30` (a wider `+0x1b0..+0x330` ring for one type — the `is(…)` literal is lost) | −1 | 0 | — (then retried with `nocoll 1`) |
| `do_gather` | the building | `size × 0x60 + 0x30` | −1 | 0 | — |
| `do_non_flat_gather`: the camp; the tile | the camp; the tile centre | `d`; `0xc0` | −1; `0x100` | 0; `2` | — |
| `come_out`, no host | own position | `block_radius` | `block_radius + UNIT_DISEMBARK_DISTANCE` | 0 | — (then `nocoll 1`) |
| `come_out`, **unit** host | the host's position | the **host's** `block_radius` | that `+ UNIT_DISEMBARK_DISTANCE` | 0 | — (then `nocoll 1`); bearing is the **host's** `angle`, not south (`docs/TRANSPORT.md` §6.4). A **squad member** reaches this arm too: `618022`–`618044` replaces its host with `get_captain()` (`docs/CITIES.md` §6.5.1) |
| `come_out`, building host | the host's position | the training ring, `0` while it dies | `+ (MAX − ) DISTANCE` | 0 | — (`docs/CITIES.md` §11) |
| `Animal::do_idle`, the far wander (`docs/ANIM.md` §7) | the herd centre | `0xc0` | −1 | 0 | — |

**`UnitData::invalid_loc(tx, ty, terrain_only, ignore_unseen,
ignore_buildings, pathfinder, ignore_domain)`** — the PDB's own names
(R7 V1) — a *tile* predicate,
**0 = valid**, 1 off the map, 2 terrain, 3 a warship on a `0x2400` tile, 4 a
`0x4000` structure tile (an enemy structure's tile counts as valid for an
armed unit under `c`). The five flags, by effect: `a` skip the structure test
(the "my own tile" checks); `b` fog-respecting for humans (the pathfinder);
`c` the enemy-structure rule; `d` the pathfinder's mode (a transport may
cross land, a `unit_masks & 0x800000` land unit may cross ocean, forced by
the path top's flag 4); `e` the same two gates without the rock/mountain
cell rule. A land unit gets 2 on ocean, forest (unless `unit_masks2 &
0x4000`), mountain and cliff tiles; **on an open flat map away from water,
forest, mountains and buildings it is always 0.**

**`Object::adjacent_to(o, who)`**: both active; `attack_dist(o, who, my x, y)
< 0x60` — 96 units, half a tile, edge to edge on the quarter-tile grid
(`docs/COMBAT.md` §13.1) — except a caller that is sea-domain, **`is_unit()`** and without
`unit_flags & 0x10`, which uses `BOAT_GARRISON_MAX_DISTANCE` (`+0x180` if
its `new_block_radius < 4`). The `is_unit()` gate is what keeps a
**sea-domain building** — a Dock is domain 1 — on the ordinary `< 0x60`
rule; without it the first reading's "sea-domain caller" would have loosened
it (R7 D2). **`WallData::covers_tile(tx, ty)`**: `tile_corner`
and `cx ≤ tx < cx + x_size && cy ≤ ty < cy + y_size` — `docs/CITIES.md` §2.2.
**`Unit::detect_unit_collision(x, y, …)`** returns 0/1 from
`CollCheck::collide_here` at `new_block_radius` then an order-aware 9-cell
scan; a handful of well-spaced units on open ground never trip it.

A correction for `docs/ATTRITION.md`: `WData.down/down_who` is the head of
the per-cell object chain (`ObjectData +0x2c/+0x2e` links) that every
collision query walks — a spatial index, not a territory claim.

---

## 11. What the gamelog writes

### 11.1 The order list, at `UNITS=3`

`UnitData::log_data@0060b070` opens detail 3 after the object base, writes
`angle, dest_angle, trench_angle, tolerance, orders_x, orders_y, …, idle,
unit_masks, unit_masks2, path_recursion, gather_down, …`, and at its end
`Stack<PathData>::log_data(&path)`, **`OrderList::log_data(&orderlist)`**, then
the guys. No order's `log_data` calls `set_detail`, so **the whole order list
appears at `UNITS=3`** and nothing of it below.

```
   BEGIN STACK<TYPE>              Stack<PathData>::log_data — only when length != 0
    size 10
    length 3
    increment 10
    BEGIN PATHDATA                 bottom of the stack first
     to_x 45024
     to_y 19680
     tolerance 0
     flags 1                       <- the goal (final), pushed first
    BEGIN PATHDATA … tolerance 384 flags 0
    BEGIN PATHDATA … to_x 45048 to_y 18168 tolerance 384 flags 0     <- the top = current waypoint
   length 1                        OrderList::log_data: the list length (no BEGIN of its own)
   type 3                          per order: get_type()
   metric 0                        the node's metric byte
   BEGIN EXPLORETOORDER            the order's own log_data (EXPLORETOORDER/FLEETOORDER wrap MOVEORDER)
    BEGIN MOVEORDER
     BEGIN UNITORDER
      flags 1
     x 45048
     y 19704
     angle 1913782272
     dest 0 … tolerance 0 pause 0 retry 0 attempts 0 timer 0 facing 0
     dest_x 45048 dest_y 19704 last_x -1 last_y -1 coll_x 0 coll_y 0 orig_x 45024 orig_y 19680 off_x 504 off_y 504
   length 2                        <- PtrArray<Guy>
```

**The orders are listed newest first — the last block printed is the order
being executed.** (`OrderList::log_data@00730070` positions the cursor on the
tail and steps `next` before printing each; `walk_data` goes the other way.)
Six reader traps. **No block is ever closed by an `END` line** — `Log::end`
emits only for a non-empty name and every order passes the empty string, so
the nesting is *indentation only* (R7 L5). **The array templates disagree on
key order**: `Stack<PathData>` writes `size, length, increment`, while
`PtrArray<Guy>` and `SimpleArray<Coord>` write `length, size, increment`
(R7 L7). **Six kinds emit `UNITORDER` twice** — the multiple-inheritance
orders call both bases' `log_data` and both chains end at the shared virtual
base (R7 L13). And, as before: an empty stack writes only
`BEGIN STACK<TYPE>` and the next `length` line is the order list's; `STACK<TYPE>` is a template name shared
with every `Stack<T>` (the guys' `size/length/increment` follow the orders);
and each `log_data` closes its block before the parent writes its own fields,
which the text shows only by indent — `ox/whom/uid` sit one level shallower
than `flags`, so **a field shallower than the open block's own indent closes
it**; `docs/DATALAYER.md`'s "a field belongs to the innermost open block
regardless of indent" mis-files them under `UNITORDER`.

The blocks, by class (names upper-cased except `GroupMoveOrder`,
`GroupAttackOrder`, `GroupPatrolOrder`, which the binary keeps mixed).

**A seventh reader trap, and this one had teeth.** The mixed-case three
are the only order blocks whose names do not end in `ORDER` in caps, so a
case-sensitive `ends_with("ORDER")` walk drops them — and because the
`type`/`metric` pair before each body is matched to it **by position**,
dropping one body slides every later `type` onto the wrong order. Nothing
caught it for five months because no dump had a `GroupMoveOrder` in it;
run31 does. `crate::gamelog`'s walk upper-cases the name now, and
`a_group_move_order_carries_both_bases_and_names_its_leader` fails on the
old form.

| block | fields (after its bases' blocks) |
|---|---|
| `UNITORDER` | `flags` |
| `TARGETORDER` | `UNITORDER`, then `ox whom uid` |
| `THINKORDER`, `BUILDORDER`, `REPAIRORDER`, `BOARDORDER`, `AWAITBOARDORDER`, `FOLLOWORDER`, `ATTACKTOORDER`, `EXPLORETOORDER`, `FLEETOORDER`, `GROUPATTACKTOORDER`, `AIRPATROLORDER` | label only, then the bases |
| `MOVEORDER` | `UNITORDER`, then `x y angle dest tolerance pause retry attempts timer facing dest_x dest_y last_x last_y coll_x coll_y orig_x orig_y off_x off_y` (read back from the PE at the cited addresses; the dump's order) |
| `ATTACKORDER` | `TARGETORDER`, then `mandatory defensive in_range ever_in_range new_ord def_x def_y` (~~no dump has one yet~~ **181 of them in run29**, 2026-08-26, and the row is exactly as read back from the PE — the parser reads all seven and `a_units_3_record_is_read_whole_orders_included` pins them) |
| `GATHERORDER` | `TARGETORDER`, then `tx ty build_type wait goto_build non_flat_gather dist_mod been_there` |
| `GARRISONORDER` | `TARGETORDER`, then `search` |
| `GUARDORDER` | `TARGETORDER`, then `dx dy guard_x guard_y idle retry` |
| `ATTACKGROUNDORDER` | `UNITORDER`, then `att_x att_y accuracy attack_unit` |
| `GROUPORDER` | `UNITORDER`, then `oxx whose group_angle id form_id` (~~spelling open~~ **confirmed by run31**, 2026-08-26: the row is exactly this. `oxx` is the **leader's object**, `id` is shared by every member's order, and `form_id` is the member's index into the group's own parallel arrays — `docs/GROUPS.md` §12.1) |
| `GroupMoveOrder` | `MOVEORDER`, `GROUPORDER`, then `in_group`. **Observed in run31** — the order §6.6 step 6 adds, which no earlier dump held. Its `MOVEORDER` base carries the member's **slot destination** in `x`/`y` and the **click** in `orig_x`/`orig_y`, which is what makes `docs/GROUPS.md` §6.4's `to`/`off` asymmetry readable |
| `PATROLORDER` | `UNITORDER`, then `x_pos`/`y_pos` as **flat key lines with no `BEGIN`** (`length, size, increment, flags`, then one `list[scan]` line per entry), then `waypoint`. `SimpleArray<Coord>::log_data` writes **nothing at all** for an empty array, so an unstarted patrol looks like one with no arrays (R7 L11) |
| `FORMORDER` | `MOVEORDER`, then `newform delay` |
| `CASTORDER` | `x y paid spell`; `TRADEORDER` `oxx whose started loaded uid2`; `AIRORDER` `oxx whose cruising_alt sharp_turn old returning`; `SPECIALANIMORDER` `type started frames data1..data4 ox whom`; `STRAFEORDER` `xx yy` |

A worked block (the AI's builder, frame 2): `length 2 / type 6 / metric 0 /
BUILDORDER { TARGETORDER { UNITORDER { flags 4 } ox 2006 whom 1 uid 12 } } /
type 3 / metric 0 / EXPLORETOORDER { MOVEORDER { UNITORDER { flags 1 } x 41784
y 15816 … } }` — the explore-to is current, the build order behind it.

### 11.2 The building side

`BuildData::log_data@0062e810` writes, **by detail tier**: 4 `city` and
`GATHER_DOWN` (the chain head); 6 up to `orig_type`; and **7**
`MiningList::log_data` (`gather_from` — the wood/ore tile list), the
`GATHERPOINT` list and `BUILDQUEUE`. One parser trap: the `GatherPoint`
list's `type` key is a **hardcoded literal 0**, not the element's
`get_type()`, so a reader that keys on `type` will read it as `ORDER_NONE`
(R7 L14, L15).

**A `BUILDS=7` dump has now been captured** (`gamelog-run6-ancient-nubian-
builds7.txt`, `docs/ORACLE.md`) and it corrects the shape above. `BUILDQUEUE`
*is* a `BEGIN` block; **`MiningList` and the `GatherPoint` list are not** —
like `PATROLORDER`'s `SimpleArray<Coord>` (§11.1) they write no `BEGIN` of
their own, so what follows `mtn`/`cliff` on `BUILDDATA`'s own field indent is

```text
  length 82        <- the mining list's header, then size/increment/flags
  size 160
  increment -1
  flags 0
  tx 20            <- one tx/ty pair per tile, `length` of them
  ty 146
  …
  length 0         <- the GatherPoint list, empty here
```

Nothing else at that indent writes `tx`, so the pairs are unambiguous;
`rondata::gamelog::BuildDump::gather_from` reads them that way. The tile list
is what §6.4's machine needs and could not have, and with it a woodcutter's
citizen walks: `gamelog-run6`'s `0/1` matches the original's position **and
its whole order list for all 432 logged frames**.

`UnitData::log_data` writes the unit's `GATHER_DOWN` link.
To diff "how many are gathering here" follow `BUILDDATA.GATHER_DOWN →
UNITDATA.GATHER_DOWN` and read each unit's `GATHERORDER.BEEN_THERE`.
`LeaderData::gatherers` and the per-region arrays, and `CityData::gatherers`,
are the **AI's** tallies, not the economy's count — the economy has no stored
count; it walks the chain.

### 11.3 The command stream

`GLOG_COMMANDMANAGER` at detail 1 (`COMMANDMANAGER=1` in `gamelog.ini`):
`process_move_to` writes `to_x to_y queued set_angle angle orders disembark`
and `form width`; `process_attack` writes `ox whom ignore queued frame`. With
it on, a played game's every click is in the text log — the order stream the
harness needs without a recorded-game parser.

---

## 12. Constants

| name | used as | where |
|---|---|---|
| `ACCEL_CONSTRUCT` | the per-builder contribution, 100 | §5.2, `docs/CITIES.md` §3.3 |
| `UNIT_GATHER_RESPOND_RANGE`, `UNIT_BUILD_RESPOND_RANGE` | tiles, `× 0xc0` at use (`× 0x180` for stance 1/2 in the spot searches) | §5.5, §5.9, §6.6 |
| `UNIT_DISEMBARK_DISTANCE` | `come_out`'s ring outer radius | §5.8 |
| `BOAT_GARRISON_MAX_DISTANCE` | the sea `adjacent_to` | §10 |
| `KOREAN_BUILD_UNDER_FIRE`, `KOREAN_REPAIR` | §5.2, §5.6 | |
| `unit_defensive_respond_range`, `unit_guard_respond_range`, `unit_respond_range`, `city_capture_radius` | §7.2, §7.5, §8.5 | |
| `americans_marine_entrench`, `aircraft_heal_rate`, `memnon_regen_rate`, `decoy_time` | `Unit::process`'s upkeep | §2.2 |
| `starting_goods[6]`, `starting_resources.list[].lo/hi`, `ctw_starting_res_x` | §9.4 | |
| `AMERICANS_STARTING_FARMS`, `KOREAN_CITIZENS`, `SPANISH_EXTRA_SCOUT`, `GREEK_START_SCHOLARS`, `GREEK_UNIVERSITY_EARLY`, `KOREAN_TEMPLE_UPGRADES`, `EGYPTIAN_GRANARY_EARLY`, `FRENCH_LUMBERMILL_EARLY`, `IROQUOIS_SENATE` | §9.2–§9.3 | |
| `LeaderOptions +0x8` `peasants_wait` | the idle-citizen delay **option index** (1–5 → 7, 12, 17, 32, 62; out of range → 2). `init` writes the index **2**, so the wait is **12** | §5.9, §21 |
| `LeaderOptions +0x4` `peasants`, `+0xc` `buildings`, `+0x1c` the mask | the stance options, all 0 at `init` bar the mask's bits 1 and 3 | §5.10 |
| `MTN_TINY_SIZE` | the miner's `dist_mod` cap | §6.4 |

Literals, all position units unless said: the 48-unit snap (`0x30`, centre
`+0x18`); `0x60` = half a tile (adjacency, the tile waypoint tolerance);
`0xc0` = a tile; `0x180` = the world-cell waypoint tolerance; `0x300` = a
world cell; the planning thresholds `0x600/0xf00/0x1800` (2/5/8 cells);
`find_path`'s 4-cell rule; `0x140` = the working-the-tile radius; `0x120` =
the oil-well stance offset; `0x600` = 8 tiles (the non-flat return; the guard
and follow standoffs); the non-flat timers `300 + rnd%100`, `100 + rnd%50`,
`400 + rnd%200`, 32, 20, 1,000,000; the farm's `0.005f` per grow; the idle
cadences 16/32/64/128/256; the swarm ring `min(xs, ys) × 0x60 + 0x30`, halved
for a farm, nudged `+0x30`; `repaths` limits `500/r²`, `300/r²`, the 16
threshold; the guard's `retry = rnd%3 + 6`, `timer = 0x1e × tiles`; the follow
standoff `clamp(los × 0x180 − k, 0x180, 0x600)`; the group follower's `v/3`
capped 9, the 60° cone `0x55555555`, the `0x900` attack radius.

---

## 13. What `crates/sim` models, and how

`crates/sim/src/orders.rs` replaces three stubs — `Unit::job`, `movement.dest`
as an order, `combat.target` as the attack order — with the thing the
original has (what is listed as modelled is implemented and under test;
what is listed as an input is stated as such in the code):

- **`Order`** — one enum variant per kind this session implements: `Move`
  (with a `MoveKind` of `MoveTo`/`ExploreTo`/`AttackTo`/`FleeTo` and the
  `MoveOrder` fields that are live on open ground: `x, y, angle, dest,
  dest_x, dest_y, last, pause, timer`), `Build`, `Repair`, `Garrison{search}`
  (each a `Target {o, uid}`), `Gather` (`Target` plus `tx, ty, wait, goto_build,
  dist_mod, been_there`), `Attack` (`Target` plus `mandatory, defensive, def,
  in_range, ever_in_range, new_ord`), `Think`; each with `flags` (`PATHED`,
  `ACTION`, `POST`, `RETARGET`). `OrderKind::index()` gives the `OrderIndex`
  value for the log. Guard, follow, patrol, attack-ground, the group orders,
  board/await-board, cast, trade, strafe, air and special-anim are documented
  above and not implemented — each is stated in §14.
- **`do_explore_to`'s tail** (2026-08-31, item 106) — §4.1 has `do_job`
  sending `EXPLORE_TO` to `do_explore_to`, and that function is `do_move`
  **plus a mechanic**: one frame in fifteen, phased by `o`, a captain
  (`o_up < 0`) whose order list still heads with *this* order runs
  `Unit::find_goody_box@005f2540` and may re-aim the whole walk at a goody
  box it has seen. No draw, and `docs/GOODY.md` §7 is the whole of it.
- **`OrderList`** — a `VecDeque<Order>` whose **front is the current order**
  (the ring's `head->prev`); `add(order, QueuePos)`: `Last` → `push_back`;
  `First` → `push_front`; `New` → `close_orders` then `push_back`.
  `kill_current` does the per-kind teardown (the gather chain removal, the
  move's facing carry-over) and pops the front; `close_orders` kills from the
  front until empty; `update_action` walks the plain moves and writes
  `orders_x/y`, `dest_angle`, returning the action's position in the deque.
- **The path stack** — `Vec<PathData>` on the unit; `find_path` is the
  straight-line verifier of §4.6, with the march as the settled third
  reading has it and `invalid_loc` implemented over the tile masks
  (`crates/sim/src/movement/path.rs`). ~~`find_wpath` is the **stub**~~ **The three
  grid planners are real as of 2026-08-23** (`docs/PATHFINDER.md`): a far
  move is planned into the chain of cell centres at order time, a near one
  still leaves `[goal]`, and the RNG-thresholded re-plan branch only draws
  when `find_path` refuses a line — so on open ground no move draws, which
  is the original's behaviour, not a divergence.
- **`do_move`** — §4.4's planning half on open ground (the fresh-move push,
  the waypoint take with both arrival tests, the 48-snap of the destination
  and `angle = find_angle` at order time in `order_move`), the step through
  `movement::move_step`, the arrival facing (`length == 1` or the action is
  a gather), the kill, **the waypoint take's own collision test** (§4.4:
  the probe, the kill under a `GATHER`/`ATTACK`/`BUILD_AT` action, the
  parked collider's `big_radius × 3` tolerance), and
  **`go_around_building` whole** (§4.6.1, 2026-08-26:
  the edge walk, the pick, the one-or-three pushes with their `off % 0xc0 / 2`
  skew, the give-up, and `find_path`'s acceptance with the recursive verify
  and the shore's `flags & 4`), and **the grid the re-plan runs on**
  (`field_0x88`, 2026-09-03, item 204): a unit that has not been colliding
  drops its loose near waypoints and plans on the tile grid, one that has
  keeps them and plans on the 48 grid, and the length a positive return is
  compared against is read *after* the pops, per arm.
  ~~What is not modelled: the waypoint take's
  region check (the turn-in-place before a leg ending in another terrain
  region) and its `TRADE_ROUTE` arms,~~ The waypoint take's region check
  and its `TRADE_ROUTE` arm are built (item 1143, §4.4). What is not
  modelled: suspended searches, `resolve_block`, the entrench wait.
- **`do_build`/`do_repair`/`do_garrison`** — §5.2, §5.6, §5.7 on the existing
  `do_construct`/`repair_*`/`garrison` seams, with adjacency = `attack_dist <
  96` (replacing the tile-based stand-in), the swarm ring (`ExploreTo` to the
  §10 spot, re-queued in front with the same action bit), `check_build_order`,
  `build_done` with **its own AI arm** and the stance rules (§5.2's note)
  and **`find_build_spot` whole** (§5.5, 2026-09-03: the doubled range on
  worker stance 1/2, `find_builds`' circle over cells with the `0x200`
  region gate, `FILTER_CONSTRUCT`, the caller's own-and-not-under-attack
  pair, the builder tally and the strict-`<` minimum) — `find_repair_spot`
  is the seam left inside it — `come_out`'s citizen/scholar rally rules.
- **`do_gather`** — the chain on the building (`gatherers: Vec<usize>`,
  push-front, the prune), `num_gatherers(arrived, skip_decoys)` — the count
  the economy should read; **`economy::Site::gatherers` is still an input**,
  because a `Building` does not yet name the resource it gathers, so the
  wiring from the chain into `calc_gather` is the next step — §6.3's arrival
  for farms (walk to the centre, `covers_tile`) and the flat/other types (the
  §10 ring), `been_there` and the dirty flag, the oil-well stance, the
  university/platform `go_inside`, the §6.4 wood/ore machine with its three
  draws **given the building's `gather_from` list** (an input — the original
  fills it from terrain the simulation does not model, and a `BUILDS=7` dump
  carries it, so a woodcutter's citizen walks the original's walk for 432
  frames, §11.2), the §6.5 farm stand on the full clock (`farms.rs`: the
  farmer re-targets on the log's frame 102 as the original does; the tile is
  two sync-stream draws, right only on the traced stream),
  and `find_gather_spot` **whole** (§6.6, 2026-08-29): the `tregion` gate,
  the city-crossing rule, `is_gathering_at` as the room exemption, the
  strict maximum from zero, and the cap-headroom numerator off
  `ledgers[who]`. The Dutch `0x640` is arithmetically there and untested —
  nothing pays that bonus yet.
- **`do_attack`** — the order wraps `combat::State`'s target; `fight` is
  called once a frame with `mandatory`; **a recharging unit returns at once
  unless `new_ord`** (the reload gate — previously the stub chased while
  recharging); the chase is an inserted `MoveTo` (`QUEUE_FIRST`, no action
  bit) to the target's position (the straight-line stand-in for
  `find_attack_pos`, as before) and `do_move` kills it when the target comes
  in range; `new_ord`, `in_range`, `ever_in_range` are written; the captain
  hand-over, the `waiting` throttle and the DEFENSIVE post move are not
  (stated). A target the unit finds itself (`think`, `target_opportunity`)
  becomes an attack order in front of what it was doing.
- **Idle** — `idle`'s counter, `think`'s auto-attack on `idle == 1`/32 through
  the existing `find_melee_target`, `think_peasant`'s gate and
  `find_gather_spot`. §5.9's **build arm** — `not a scholar and
  (unit_masks & 0x400 or worker_stance ∈ {1,2}) and find_build_spot()`,
  ahead of the gather search — **landed 2026-09-03**, with §5.10. It had
  been written and taken back out twice: it is `worker_stance` that decides
  who asks, and while this crate wrote a flat 1 every citizen asked, which
  put run69's `1/6` off the original's point on **103**. `Unit::init` and
  `Build::train` between them make an AI's *trained* citizen 0, so the arm
  now asks who the original asks and neither map's word moved.
  `find_repair_spot` needs `FILTER_DAMAGED` and the difficulty gate and is
  still absent.
- **The group orders** — **landed 2026-08-25** as `crates/sim/src/groups/group.rs`
  (`docs/GROUPS.md`), which reads the layer §8 only entered: the record and
  the pool, membership, and `action_move_to`/`action_move_near`,
  `action_siege_attack_to`, `action_attack`, `action_stance`,
  `action_halt`, `Groups::push_group`. §8.4's verdict stands unchanged — a
  multi-unit order is N independent ones — and `Form::compute`'s slot table
  is the declared seam, so every member takes the group's own destination.
  §8.2 was **incomplete**: `action_move_near` has an AI branch keyed on
  `!human && group.army >= 0` and then on the army's `hurry`, read in
  `docs/GROUPS.md` §6.5.
- **Not implemented** (documented above, stated here):
  ~~`ATTACK_TO` as an order kind of its own~~, ~~`GUARD`~~ (§24, item
  567), `FOLLOW`,
  `PATROL`, ~~`ATTACK_GROUND`~~ (§26, item 621), ~~`GroupMoveOrder` (§8.3, §8.4)~~,
  board/await-board, ~~cast~~, ~~trade~~, strafe, air, special-anim,
  `CHANGE_FORM`/`FormOrder`
  — the strikes are the docs-versus-code pass's **R7** (2026-09-05),
  taken with item 237: `ATTACK_TO` is `MoveKind::AttackTo`, the group
  move landed 2026-09-04 (§15) and cast and trade are `Body` variants
  with their own steps. **§1.7 is the authoritative list**, as
  `index::is_modelled`, and it is checked by a comparison rather than
  stated here. `check_target_path`'s 16-frame re-path;
  `find_nearby_spot`'s **general** collision path — `FILTER_ALL` and a
  squad placement, whose `find_unit_with_radius` circle is
  `docs/COLLISION.md` §9's last entry (~~the collision half of
  `find_nearby_spot`~~ is otherwise **done**, item 66: the pairwise pair
  runs as the sweep's last test, and `Sim::find_nearby_spot_coll` names
  which half a call site wants);
  ~~`resolve_unit_collision`~~ (done, items 46 and 64 —
  `docs/COLLISION.md` §6), suspended searches, the
  entrench wait; `come_out`'s rally orders (its placement is now the
  original's two arms, `docs/CITIES.md` §11); `Wall::process`'s AI
  recruiter; the gamelog emission of the
  list (the harness reads the dump's, it does not yet write its own).
- **The start of a game** — **done 2026-08-21** (`docs/DATALAYER.md` §3):
  `rondata::diff::build_sim` adds the pre-placed buildings `2001..`
  (complete and active, typed by the §9.2 production order when the dump
  carries no type) and gives each starting citizen its `GATHER` on the
  building it stands beside by the §9.3 rule (`ordered = 2` on `2001`, the
  rest on successive farms); `check_start_orders` compares every derived
  target against the `GATHERORDER` the original logged, and **all ten
  citizens agree**. `BuildData::log_data@0062e810:269` puts `gather_from`,
  the `GATHERPOINT` list and `BUILDQUEUE` behind `set_detail(7)` — tier 4
  is `city`/`gather_down`, tier 6 stops at `orig_type` — so **`BUILDS=7`**
  is the dump that carries a camp's tile list. The farmers re-target on the
  original's own frames, and the whole farm record is diffed (§6.5).
- **The log** — **done 2026-08-21** (`docs/DATALAYER.md` §3.1):
  `rondata::diff::compare_orders` walks both lists front first — the log's
  reversed, because §11.1 writes it newest first — and the path stacks
  bottom first, and reports the kind, the action bit, the `flags` byte, the
  target's `whom`/`ox`, the stack's depth and each segment's goal. `flags`
  is reported without scoring (`0x8`/`0x10` have no reader); the path stack
  scores (2026-08-23, `docs/PATHFINDER.md` §10).

`Sim::tick` is unchanged in shape: income, buildings, then per unit attrition
→ **the order step** (`work`: the liveness check, `idle`, `do_job`) →
movement. The one-order-per-frame rule and the next-frame rule for inserted
moves fall out of dispatching once on the front at the top of `work`.

---

## 14. What is not established, and the checks

- **§5.10's list paths, and the chain's order inside a cell.** The build
  search always takes the circle at a citizen's ranges and the unit search
  need not, so `find_units`' list path — all units by leader and number,
  `vector_dist − R <= range` (`collide.rs`, group 9), and the
  `div_3_table[pos >> 6]` region compare that indexes the cell grid
  with tile coordinates — is modelled as a plain distance-and-region scan
  rather than reproduced. It feeds a **count that breaks ties** between
  build sites, nothing else. And the circle path's within-cell order is the
  object chain's, which is push-front by `Object::add_to_world`: this crate
  threads only units into `chain_heads` (`docs/QUEUE.md` 48), so
  `find_construct_sites` takes descending slot order there instead. Neither
  has a capture behind it; two of a player's sites in one four-tile cell,
  with equal builder counts, is what would tell them apart.
- **`check_build_order`'s crowd count by number** (§5.3; parked 5092a):
  `SimCheckBuild::found_target` hands back the order's building slot, where
  `find_build_spot`'s count (§5.5) now meets on the site's number. Whether
  `00603470`'s count reads `+8` as `find_build_spot`'s does is unread; no
  first parting names it.
- **`find_repair_spot` is still absent**, on all four of its arms
  (§5.5, §5.6, §5.9). It needs `FILTER_DAMAGED` and the difficulty gate,
  and it only ever runs when the build search comes back empty.
- ~~**`get_army` on a member of a pushed group the army's index names**
  (§8.2, item 4389): the original answers −1 and re-joins every 32 frames,
  and ours answers the army. Not built; parked 4389a.~~ **Built by item
  4391** (§8.2, "Built"): `army_of` answers `None` on an adopted army.
  ~~Still not established: which other writers of the record's `army`
  word clear the mark. Only `Army::add_unit`'s push is modelled.~~
  **Answered by item 4395** (§8.2, "Built (item 4395)"): `do_forming`,
  `march_to_target` and `send_here` write it too. Only the forming's is
  diff-backed (run1679, 7162 to 7200). `Army::remove_group@006f8b50:35`
  writes −1, and what that does to a record the army still holds is not
  read.
- **A closed unit's `damage`** (§5.6, item 5070; parked 5070a): `Object::close`
  zeroes it on a unit as on a building; only the building's is built.

**Not established — the order system**

- `UnitOrder::flags` bits `0x8/0x10` beyond their writers (§1.3). `0x20`'s
  two readers and `0x80`'s setter are now named (R1); a **reader** for `0x80`
  is still missing, and `0x02` is settled as dead.
- The `0x28b` cast block in `Unit::work` step 5 — not credible as decompiled
  (an unconditional cast on every frame of every action-bit solo move); the
  listing around `0x60d6e0–0x60d710` settles it. Only an action-bit move whose
  target is an object reaches it — not the harness's state.
- `metric` — written 0, logged, never read. If a writer turns up the FIFO
  claim needs the priority re-checked.
- **From the second reading, still open** (`docs/audit/2026-08-21-orders.md`;
  the third pass of 2026-08-23 settled four of the six `FABLE:` rows — see
  that audit's closing section): ~~the order vtable's `+0x50 ↔ +0xcc`
  const-twin spacing (R1)~~ — **closed**, the PDB's own `vftable offset`s,
  §1.1; ~~whether `find_upath` kills the current order on failure (R2 O2)~~ —
  **closed, confirmed as §4.6 states it**: `is_move` (`+0x14`) and the
  `MoveOrder`'s `retry` (`+0x1c`) guard the `kill_current_order`;
  ~~`LeaderData::flags & 4` (R3 F3)~~ — **closed**, `is_human`, §5.5;
  ~~`process_all`'s network padding (R6 48)~~ — **closed, confirmed**:
  `Random::get(0,2)` padding and the seed-derived XOR only under the network
  semaphore bit, from a local `Random`, not the sim stream.
  ~~`BuildTypeData::find_gather_tcoords@0063bdc0` (R4, matters only when the
  harness builds a camp itself)~~ — **closed for the timber branch**, read
  and implemented 2026-09-01: the tile list is re-derived from the map and
  checked against run39's own (`docs/ECONOMY.md`, "The gather list, and its
  shuffle"). Still open: `do_move`'s attack-retarget block (R2 O1, nothing
  in `crates/sim` depends on it), and R4's **metal** branch, which walks a
  mountain range rather than the circle — both still marked `FABLE:` in the
  adjudication with the check that would settle them.
- ~~`OrderIndex` 0 and 5's names; `ATTACK_TO 2` vs `FLEE_TO 4`~~ —
  **closed** (`docs/audit/2026-08-21-orders.md` R1): the enum is in the PDB,
  `--type-index=0x1E22`. `NONE = 0`, `PATROL = 5`, `NUM_UNIT_ORDERS = 28`,
  and every value the table carries is confirmed. No dump needed.
- `UnitData::order_type` on an empty list (a lost jump table; callers guard).
- ~~The `leaders & 4` flag that switches `find_wpath`/`invalid_loc` onto
  `was_seen`~~ — **closed** (R7): `leader_flags & 4` is
  `LeaderData::is_human@006ec170`, so the fog-respecting path is the **human**
  one, as the first reading guessed.

**Not established — the move**

- What `astar_path` pushes on open ground beyond two cells (the chain and its
  tolerances) — the next mechanic; §4.6 says what the stub gets wrong.
- ~~What fills `coll_x/coll_y`~~ — **closed** (R2):
  `detect_unit_collision@00617060` writes them, not `astar_path`. What sets a
  search to `saving` is still inside `astar_path`.
- `MoveOrder::tolerance` (+0x14) has no writer; `MoveOrder::timer` no writer
  for a plain move.
- The group's packed top byte in `angle` on arrival for a single unit.
- The heading-vs-facing question for `docs/MOVEMENT.md` (§4.5).
- The command stream's delay from click to applied frame.

**Not established — build, gather, the start**

- `do_repair`'s lost `is(…)` literal (UNIVERSITY by analogy); `check_build_
  order`'s move-skip rule; `BuildType +0xfc/+0x100` (its stop rule); the
  worker-stance names; `unit_masks & 1` (decoy) and `& 0x400` ("was a
  builder") by bit name; which AI call issues the opening `flags 4`.
- The `UnitAnim` codes `'%' 0x19 0x1d` (they gate `wait` countdowns);
  `Farms::process`; what reads the four
  `unit_masks 0x78000000` bits; `BuildTypeData::max_gatherers`/`calc_gather`'s
  slot count (`docs/ECONOMY.md`'s open item, unchanged).
- `Leader::produce_building`'s scoring line by line (read in shape; the
  harness takes the sites from the dump); `init_teams`/`init_handicaps`
  (skimmed); the lobby labels for `starting_resources` rows 7 and 8;
  ~~whether `Build::activate(0, 1, 0)`'s `counted = 0` skips
  `gather_slots`~~ — **partly closed by the second reading**
  (`docs/audit/2026-08-21-orders.md`, C6): `counted = 0` skips
  `cities_built++` and the whole first-of-kind `do_bonus` block, which is
  *also* gated on `frame != 0`, so no starting building yields a founding
  bonus; `gather_slots` itself was not re-read and stays open. `uber_size`
  for the scout (assumed 1) — data, answered by `rondata`'s loaded `SCOUT`
  row (`UnitType +0x308`) or a `UNITS=3` start dump.
- Whether `OrderList::log_data` reaches the file at `UNITS=3` — confirmed by
  the dumps cited here (it does).
- **§6.6's ~~two unexercised gates~~ one unexercised gate.** ~~`is_neutralized` is not modelled at all
  (nothing in `crates/sim` infiltrates), and~~ `is_neutralized` is `return 0` in every
  building's vtable and never acts (run, `docs/RECGAME.md` §283). The Dutch `0x640` is in the
  arithmetic but no run pays that bonus, so it has never been executed.
  It would fall out of a capture with `has_tribe_bonus(0x16)` in the lobby.

**Not established — combat and group**

- ~~`Form::compute`/`categorize`~~ — read in shape and a **declared seam**
  (`docs/GROUPS.md` §6.4, §13); ~~`action_move_near`'s leader-path copy in
  detail~~ — read (`docs/GROUPS.md` §6.7: the offset, the area-id guard and
  the follower's `0x600` rule); `do_form_change`; `find_attack_pos` (two
  overloads, called, not read); ~~`GroupData::find_leader`~~ — read
  (`docs/GROUPS.md` §4.4), less `FormData::type_cat`, which is what it
  sorts by; `is_attacking_near`; `pause = 15`'s effect.
- ~~The spelling of the `ATTACKORDER`/`GROUPORDER`/`GUARDORDER` log keys~~ —
  **closed** (R7): read as UTF-16 out of the PE, exactly as §11.1 lists them.

**Behavioural checks, each a logged run (`UNITS=3 BUILDS=6`, and
`COMMANDMANAGER=1` where a click is involved; the recipe in
`docs/ORACLE.md`).** `BUILDS=6` carries everything the eight checks below
need; **`gather_from`, the `GATHERPOINT` list and `BUILDQUEUE` need
`BUILDS=7`** (R7 L14), and the order list needs `UNITS=3`.

1. **The rotation and the cadence.** Select a citizen, shift-click two moves,
   ctrl-click a third: `length 3`, the `type` sequence newest-first shows
   `QUEUE_FIRST`'s rotation; the frame `length` drops shows one order per
   frame, the next the frame after; ~~`idle`'s 0, 1, 2, +1/16 on a unit
   left alone~~ — **answered by run100's `0/5`, §21.2: 0, 1, 2 and then
   every sixteenth phased by `o`, across a 150-frame wait.**
2. **Orders at frame 0.** `[Start Game] UNITS=3`: units `1..5` each with one
   `GATHER` on `2001, 2001, 2002, 2003, 2004`, the scout with none; and the
   `resource` console echo at frame 0 against §9.4 for the seed; `ai off`
   before frame 0 pins the scout still.
3. **The far-move chain and the RNG draw.** Order a citizen 10+ cells across
   open ground: the `PATHDATA` entries on the first moving frame (the
   tolerance-384 chain, whether the first step points at the next cell
   centre); two seeds for a move between 2 and 8 cells should switch between
   cell-centre and tile-centre waypoints.
4. ~~**Arrival facing.** One move, no others: `angle` on arrival equals
   the order's `angle`; with a second order queued, it does not.~~
   **Answered by run100's `0/5` on 10294, §21.1** — both halves, on one
   unit: the second order was this crate's and the original's arrival
   faced its order's angle.
5. **The stream lag.** `cheat select` + right-click at a known frame; the
   first frame with `dest 1` is the applied frame and the step is on it.
6. **The swarm ring.** A citizen to a site from behind an obstacle: `orders_x/
   y` and the `EXPLORETOORDER` destination against `min(xs, ys) × 96 + 48
   (+48)`; two shift-queued sites, finish the first → `check_build_order`'s
   re-sort and the `flags 4` it writes; a fresh citizen beside an unfinished
   own site with no order picks up a `BUILDORDER` at `idle == 2`; the
   `MOVEORDER` in front of a `GARRISONORDER`, and `search` after a "full"
   redirect.
7. **The gather count and the timers.** Two citizens to one farm: `BUILDDATA.
   GATHER_DOWN` lists both from the issue frame and the food rate steps only
   on the frame after the first `BEEN_THERE` flips; one citizen on a camp:
   `WAIT` 400–599 on the walk-out frame, 32 on the walk-back, the `GOTO_BUILD`
   flips, and the draw order against a seed-pinned combat stream; a farmer's
   frames between `CHAR_SOW` and the first re-target (200 or 201 grows); a
   miner's `WAIT` reads 1000000.
8. **Group and attack.** Two land units right-clicked: one `GroupMoveOrder`
   block per unit with the same `id`, `form_id` 0 and 1, `orders 1` in the
   command line; an attack-move pins `ATTACK_TO` and `ATTACKTOORDER`; a
   right-click attack shows the `ATTACKORDER` keys, `mandatory 1`, `new_ord
   1` then `0` after the first strike; a guard's `retry` in `6..8` after each
   reposition.

## 14.1 The docs-versus-code pass, 2026-09-05

`docs/audit/2026-09-05-orders-vs-code.md` (Opus reader, Opus adjudication).
About 300 stated rules traced to the code that implements them; eighteen
disagree, all eighteen confirmed, none struck. §9 and §11 got a lighter
pass because both live in `crates/rondata`, and the audit file says so
rather than letting its count imply coverage it does not have.

**Three are this document lagging the code**, and are the lane's to
correct: §13's "not implemented" list is stale — `GroupMoveOrder`, the cast
and the trade route are all implemented; §12 calls the group follower's
cone 60° where §15 and the code both make it 120°; and §7.2's 1-in-5
re-search predicate is stated **inverted**, settled in the export.

**One is a field this crate writes and never reads.**
`AttackOrder::ever_in_range` is written once and read nowhere: every other
mention is a constructor setting it false, the dump parser, or the diff's
scene builder. §6.9's packer drop rule, which consumes it, is not
implemented. It is the mirror of `rondata::writers`' own check — a compared
field the simulation never writes — and the cheaper half, because it needs
no dump.

**Three are blind**, cited here and entered by none of the 68 traces:
§6.3's squad-member-follows-captain's-fight arm, §6.3's remembered
`near_o`/`near_who` auto-attack, and the garrison approach ring's `DOCK`
case with its relaxed retry.

**The rest are stated, unimplemented, and reached as functions if not as
arms.** §6.1's `work` liveness gate matches `Build`, `Repair`, `Garrison`
and `Gather` and falls through on everything else, so an `ATTACK` action
whose target is already dead is not killed before the step — the plainest
consequence in the list. Then: the chase move's missing `0x481` distance
gate and its kill ungated on attacker type or collision; `invalid_loc`'s
refusal not clearing the verified-line bit — the same bit
`docs/MOVEMENT.md`'s pass measured at 335 wrong in 450 unit-frames; a
swarm's approach move always `EXPLORE_TO` where the original makes it
`MOVE_TO` for a human builder and every repairer; the arrived gatherer's AI
repair arm; the tile approach ignoring `avoid_x/y`; ~~the tile score's
`MTN_TINY_SIZE` `dist_mod` clamp~~ (built by item 620, §6.4); `add_gather_order` not clearing the "has
been a builder" bit; ~~`adjacent_to`'s missing sea arm, with
`BOAT_GARRISON_MAX_DISTANCE` unused~~ (built by item 2368, §10); and a re-plan returning 0 with an
empty stack killing the order instead of taking the top (left marked
`UNSURE:`).

## 15. `GroupMoveOrder`, landed — 2026-09-04

~~§8.4's verdict~~ — **overturned for an army's group**, and the score is
what overturned it. Great Lakes' word sat at 6650 because the original
spends **one** `Unit::do_move+0xe84` for a marching squad and this crate
spent three: N independent moves means N `do_move`s, and the original runs
`do_move` for the **leader alone**. So `GroupMoveOrder` is now a real
order, and `Unit::do_group_move@005e79a0` is its per-frame half.

**Where the line is.** A group's membership here is the **army's**
(`docs/GROUPS.md` §1) — there is no group pool, and every unit in every
capture on disk dumps `group −1` unless it is in an army. That is not a
gap in the port so much as the original's own first line:
`do_group_move`'s opening test is `if (this->group == −1)
ungroup_move_order(...)`, which turns the order back into a plain move on
the spot. (**The test is the member's own `group`**, not the moving
group's seat: a stack group's member seated in a pool record keeps the
order — item 5291, `docs/RECGAME.md` §156.) ~~So a **player's selection keeps §8.4's model**~~ — every group of
two takes real group orders (item 5599, `docs/RECGAME.md` §240). §8.2's
own exemptions (modern infantry, a non-AI `role & 0x10` type, fewer than
two, `unit_masks & 4`, sea, form 9) sit on top of that; `unit_masks & 4`
is `Unit::set_in_danger@005fcfb0` and is a seam here.

**The order** (`Unit::add_group_move_order@005e4710`) is
`add_move_facing_order`'s record plus five fields — `oxx`/`whose` the
leader, `id`, `form_id`, `group_angle` — and `in_group`, which the adder
does **not** write: the order comes out of the pool cleared, so it starts
0. `id` is `(group.id + frame × 10) × 100 + group.order_num`; this crate
has no group pool, so the army's slot stands in for `group.id`.

**The per-frame half**, and the listing corrects the outline §8.3 was
written from in three places:

- **The leader** (`5e7a10`): the attack hand-off every 32nd frame, then
  `do_move`. Still going and still holding the same order →
  `Group::update_positions`. Gave up → the attack hand-off, else ungroup.
- **`Group::update_positions@00713810` does not rotate by the leader's
  heading.** `713844` loads `UnitData::angle` as the *default*, and
  `7138e1`–`71390f` replaces it with `find_angle(order.waypoint −
  leader.pos)` whenever the leader's head order is a move that **has** a
  waypoint (`MoveOrder +0x10 dest`). The block points where the leader is
  *going*, not where it is *facing*, and the two come apart on every frame
  of a turn.
- **The follower** (`5e7c8c`). The leader must be alive, on the map, in my
  group and holding a group order with my `id`; `form_id` is rewritten
  from `list` every frame. Lost, and **more than `0x5ff` from the order's
  own destination** — my slot, `5e7ef2` reads `MoveOrder +0x4`/`+0x8`, not
  the leader's cell — → `refresh_group_order`; otherwise ungroup.
- **The formation's end** is not "the slot reached". `5e80fc` unwinds my
  path to its `FINAL` entry and compares two distances: `d_goal − d_slot ≤
  0x60`, or `d_goal ≤ 0x180`. So the formation dissolves when my slot buys
  me almost nothing over walking straight at the goal, or the goal is
  close — and each member then finishes as a plain move. On an empty stack
  the goal is the last path's bottom entry (`docs/RECGAME.md` §250).
- **Where to walk**: straight to my slot when the leader is my own captain
  (`ObjectData::get_captain`, `5e812e`) or when the bearing to the slot is
  within **a third of a turn** of the bearing to the **goal** (`5e8167`'s
  `0x55555555`, and the fold is a `not`, so the window is one unit wider
  on one side); else, with `in_group` already set and the leader holding a
  path, the leader's next waypoint plus my offset; else the midpoint of
  slot and goal.
- **The speed**: agreeing, `get_speed(x, y, 1) + min(v / 3, 9)`;
  disagreeing, `get_speed(x, y, 0) / 2`. The group's `speed`/`new_speed`
  pair is still a seam — `UnitData::get_speed`'s group cap is one here
  already, so the pair has no reader.
- **A slot the world refuses is not walked into**: `5e838a`'s
  `invalid_loc` on the target ungroups instead of stepping. The flock of
  birds an invalid slot within `0x300` of an ocean cell adds — **one
  sync-stream draw** — and `cavarch_fight` are seams.

`ungroup_move_order@005fd140` walks **up to the captain and back down every
subordinate**, so one member's ungroup is its whole squad's; a member that
is not the leader also loses `flag::PATHED` and its path, so the group's
shared plan dies with the formation.

**And one thing outside this document had to move with it.**
`docs/COLLISION.md` §4.3's **group** arm — two members of one group
walking a `GROUP_MOVE`/`GROUP_ATTACK_TO` are a *nudge*, not a collision —
was a seam for want of a `UnitData::group` to ask about. With one, it is
`Sim::same_group_soft`, and without it the squad stood blocked on its own
leader at 6716.

**What it is worth.** Great Lakes 6650 → **6736**, and 6939 → 7148 of
24,000 frames draw for draw. What stands at 6736 is 6612's question again:
six draws opening with `Guy::init_real+0x52`, another three-object unit
arriving that this crate does not make.

### 15.1 The march, and it is none of the four seams (2026-09-06, item 219)

With the birth closed (§6.5.1 of `docs/CITIES.md`, item 227), what was left
of Great Lakes 6848 was the walk: run76's captain `1/27` steps
`26, 13, 26, 26, 13` out of frame 6651 and this crate stepped **26 flat**,
so the squad ran 154 units of x and 142 of y ahead by 6840 and reached the
standing citizen `1/13` about 1.1 tiles early.

**It is not the speed, and it is not the group cap.** Both were the
obvious readings and both are wrong:

- `do_group_move`'s speed pair — agreeing `get_speed(x, y, 1) + min(v/3, 9)`,
  disagreeing `get_speed(x, y, 0) / 2` — is the **follower's**, and the
  frames that halve are the **leader's**, which spends a plain `do_move`.
- The group cap in `UnitData::get_speed@00608720` reads `groups[g] + 0x40`
  and is gated on `param_3 == 0 && group >= 0 && `**`action_type == 0`** —
  the *action*'s order type, zero only when `get_action` returns nothing.
  A marching Archer has an action, so a squad never reaches the cap at all.
  What the leader arm at `5e7a94`–`5e7ab6` writes is a two-slot pipeline —
  `new_speed = old speed; speed = get_speed(x, y, 1)` — and each agreeing
  follower lowers **both** to its own `UnitData::speed` when that is
  smaller (`5e845e`), which is `Group::compute_speed`'s job done inline.
  Modelled here as a seam still: no capture reaches the cap's own gate.

**It is `unit_masks & 0x100000`, and it belongs to collision.**
`move_step@005faf30`, at `005fb1f4`–`005fb219`:

```
if owed < 0x20000000 / slow:
    if unit_masks & 0x100000:  step /= 2;  unit_masks &= ~0x100000
else:
    step /= 2
```

The bit is set by `detect_unit_collision@00617060` at `00617817`, the end of its
nine-cell sweep whenever anything in the way was **soft** — a squadmate
above all (`docs/COLLISION.md` §4.3's group arm). So the price of squeezing
past your own formation instead of standing blocked on it is the next
frame's half step, and it is paid on the arm that owes *less* than 45°: the
hard-turn arm halves anyway and leaves the bit alone.

The dump prints it. run76's `1/27` carries `unit_masks 0x140008` at the end
of 6651 and 6654 and `0x40008` on every other frame of the march, and its
step is 13 on exactly 6652 and 6655.

**What it is worth.** All three Archers walk the original's own points from
6652 to **6861**, and run53's word moved 6848 → **6862** — where the squad
reaches `1/13`.

**And 6861 is the end of the formation, not a stand** (item 236,
2026-09-06). What looked like a missing `Guy::set_anim+0x97a <
Unit::move_step+0x823` was a squad that should no longer have existed:
`1/28` is squeezed onto its own cell centre by `resolve_unit_collision`,
`move_step` answers **0**, and §8.3's follower tail **ungroups** all
three. `1/29`, processed after the ungroup in the same frame, plans a
fresh nine-entry `find_wpath` path — 768 apart, `tolerance 384` — and
steps the full 26 to `(42968, 24407)` where this crate, still in
formation, stepped 22 to `(42971, 24409)`. The dump names every part of
it: the order kind goes `GROUPATTACKTOORDER` → `ATTACKTOORDER` on 6861
for all three, `1/28` loses `PATHED` and its whole path stack, and the
leader keeps its stack and loses `dest`. Great Lakes 6862 → **6982**;
`docs/COLLISION.md` §5.3.

**And run79 is the second sample, taken the same day.** Great Lakes
`[6910, 7250)`, the same game: a squad of three **Longbowmen** born at 6994
out of the same Barracks, and 256 frames of its march. Its captain `1/31`
carries the bit on seven frames of that walk, and the step after each of
them is 13, 14, 15 — or, once, **0**, because 7020 is a turn-in-place, and
`move_step` returns from that arm *before* the halving block, so the bit
survives the frame and is spent on 7021. The converse holds too: those six
are the only steps in the whole march between 13 and 15, so the flag is not
one explanation among several. `rondata::diff`'s
`run79_s_window_is_the_half_step_s_second_sample` asserts both halves, and
it was made to fail on a neighbouring bit.

**What §15 still has not established.** The other three seams stand: the
`unit_masks & 4` exemption `Unit::set_in_danger@005fcfb0` writes, the flock
of birds an invalid slot near an ocean cell adds, and `cavarch_fight`. The
speed pair above is read and not modelled, and the group cap's gate is
unreached by any capture on disk — a claim only a run whose grouped unit
has no action would falsify.

## 16. The probe's group, and the frame a re-seat costs (item 465, 2026-09-21)

Great Lakes' long word was 10233 and the half of it item 464 left was
`1/28`'s `Unit::do_move+0xe84`, spent a frame early. §7.12's closing
paragraph named the frame; 464 named a mechanism for it. The mechanism
was wrong and the frame was right, for the third time on this frame.

### 16.1 The widening, and what `oxx 40 → 28` actually is

464 read `1/28`'s own record across blocks 10233 and 10234, found three
fields changed and named one of them: the `GROUP_MOVE`'s `oxx`, 40 → 28.
"It becomes its group's leader on the frame it stands still, and
`do_group_move` plans for the leader alone."

Reading the **whole cast** on the same two blocks says otherwise. Every
member of group 65 changes `oxx` on 10234, not just `1/28`:

| block | `1/27` | `1/28` | `1/29` | `1/40` | `1/41` | `1/42` |
|---|---|---|---|---|---|---|
| 10233 | 40 | 40 | 40 | 40 | 40 | 40 |
| 10234 | 28 | 28 | 28 | 28 | 28 | 28 |

So it is not `1/28` promoting itself. It is the group's order being
**re-seated** on every member at once — `Group::refresh_group_order`,
whose last third is `modify_group_order` per member (§6.8 of
`docs/GROUPS.md`). And the second half of 464's reading fails on the same
data: `1/27`'s own order dies during frame 10238 and it plans and steps
on **10239**, with no dead frame at all, while `oxx` names `1/28` and not
`1/27`. A follower plans. The leader-alone rule would have predicted a
dead frame there too.

Three hypotheses have now been written for this one frame — 456's
formation pathing, 463's order-death delay, 464's leadership promotion —
and each was read off one unit's value diff and each was wrong. The
frame was right every time. `docs/DECISIONS.md` 42.

### 16.2 What the frame really is, from `do_group_move`

`Unit::do_group_move@005e79a0` splits on `order->oxx == this->o` (`5e79fe`).
The leader arm calls `do_move` — which is where the `+0xe84` grid roll is
spent. The **follower** arm asks whether the leader is still usable, in
four tests at `5e7cb4`–`5e7e7a`: alive, on the map, in my group, and
holding a move order carrying **my** group order's id (or a
`CHANGE_FORM`). Failing any of them sets `local_28`, and then:

```
LAB_005e7ee2:
  if (this->group >= 0 && vector_dist(dest - me) > 0x5ff) {
      Group::refresh_group_order(group, order->id, this->o, this->who);
      return;                      /* ← the frame, spent */
  }
  ungroup_move_order(this, order->id, 0);
  return;
```

On frame 10233 `1/28`'s leader is `1/40`, whose front order is still the
`ATTACKORDER` on the dead building (§7.12) — not a move, not a
`CHANGE_FORM`. So `1/28` re-seats the block onto itself and **returns
without moving**. On 10234 it is the leader, takes `do_move`, and plans.
On 10239 `1/27`'s leader is `1/28`, which is alive and holding the same
group move, so `1/27` goes down the follow path and steps the same frame.
Every row of the table above and every plan frame in the window follows
from those two arms and nothing else.

### 16.3 The defect was ours: an invented gate

None of that ran here, because this crate's `1/28` held a plain
`MOVE_TO`. `Group::action_move_near`'s §6.6 step 6 decides which, and the
original's gate is at `705f00`–`705f61`:

```
if ((kind == MOVE_TO || kind == ATTACK_TO) && !is_modern_infantry(u)) {
    if ( ((type->role & 0x10) && !(u->unit_masks & 0x40000))   /* 0x10 type, not AI-driven */
         || group->num < 2                                      /* +0xc */
         || (u->unit_masks & 4)                                 /* in danger */
         || type->+0x218 == 1                                   /* sea */
         || form == 9 )
        goto plain;
    add_group_move_order(…)
}
```

There is **no army test in it**. This crate carried one —
`g.army.is_some()` — with a comment calling it "this crate's own line
rather than the original's", and it is the whole of the defect: an
invented predicate, not a misread one. Great Lakes' probe
(`docs/ARMY.md` §12) pushes six raiders **out of** army 1 on frame 8186,
so at the moment their go-home move is issued the group has no army, and
all six got plain moves.

The frame is not a guess. The dump's own `GroupMoveOrder` carries
`id 8192502`, and `add_group_move_order`'s id is
`(group.id + frame × 10) × 100 + group.order_num` (§8.3): 8192502 is
**group 65, frame 8186, order_num 2** — this crate's own frame for the
same call, to the frame.

### 16.4 The pool, and the bit that was standing in for it

Two things had to be carried.

**A pushed group has to survive.** `Groups::push_group` installs a stack
group into a pool slot and every member's `UnitData +0x80` points at it;
the dump carries the probe's six on `group 65` for two thousand blocks
after the army that bore them is closed. This crate had a single slot and
no record for it, and the scout's `go_to` overwrote it **eleven times**
between 8186 and the word. `Sim::pushed` is a `Vec` of slots now, each
with the same `GroupState` an army's group carries, recycled the way
`Groups::get_open_slot` recycles — a slot whose members are all dead is
taken before a new one is appended. `Sim::group_of` asks the army first
and the pool second; the two are exclusive, because `push_group` takes
its members out of both.

**And `unit_masks & 4` is what the original exempts a `go_to` group by.**
Dropping the army line alone collapses the word to **6994** — the second
squad's walk to the army, which is a `Unit::go_to`. The reason the
original's is a plain move is the bit:
`Unit::go_to_unit@005f78c0` sets `unit_masks |= 4` over the **whole
squad** — the loop at `5f78ec` starts at the captain and walks `o_down`
— one line above the distance test, so even a squad too close to walk is
marked. `Unit::work@0060d180` drops it again on the unit's own 32-frame
tick (`0060d19d`, inside the same `(frame + o) & 31 == 0` that clears
`ObjectData::visible`), which is why the same six raiders are unmarked by
8186 and marked again by 10233 — the dump's `unit_masks 266254` has bit
`4` set.

`crates/sim`'s [`Unit::in_danger`] is that bit, written by `go_to_unit`
and cleared by `Sim::work`'s tick.

### 16.5 What it moved

**Great Lakes' long word 10233 → 10234.** The value diff is block 10234,
where `1/28`'s **fifteen** rows go to none:

| field | this crate, before | dump | this crate, after |
|---|---|---|---|
| `pos` | `(4801, 30176)` | `(4776, 30168)` | `(4776, 30168)` |
| `path:length` | 43 | 1 | 1 |
| `tolerance` | 384 | 0 | 0 |
| `g.cur_anim` / `g.stopped` | 7 / 0 | 0 / 1 | 0 / 1 |
| `heading` | 1260584960 | −1348206592 | −1348206592 |

The word's own block is now item 464's three `0/5`/`0/2001` rows alone,
and the widening's window goes **655 → 440** parted keys.

Three floors moved with it, each re-pinned with the item's number:
`ORDER_RESIDUE_RUN97` **53,622 → 81,534**, every row of which is a field
that was never compared before (`Kind` 6,978 → 0, and the move's `angle`,
`x`, `y`, `off_x`, `off_y` and the group's `group_angle` visible for the
first time); and Great Lakes' endpoint **off 48 → 49, unlinked 10 → 9,
build_diverged 10 → 8**, 13,767 frames past the word.

**What 10234 is.** The record agrees on it and the draw stream does not:
the original spends **204** draws there, ~~`PathFinder::calc_road_cost+0x46`
over and over, and this crate spends six for a 43-node route of its own.~~
**Struck in part by item 475**: the count is right and the owner is not.
198 of the 204 are a *road* search — `astar_caravan_road < find_road`, by
their own `ebp` chain — and `1/28`'s whole route costs the original one
draw. §18.
~~`1/28` reopens one block later, on 10235, where the two routes are 240
apart in `x` — `order:move.off_x ours 120 theirs 648` — which is the
formation **slot table**, `Form::compute`'s own seam and the successor
this item leaves.~~

**Struck by item 471, and the frame was right again while the mechanism
was not.** `off_x` is `x mod 0x300` — the destination said twice — so that
row was never a slot of its own, and the whole cast says so: all six
members part on `order:move.x/y`, on block **9340**, 895 blocks before the
frame this paragraph names. The slot table is the original's; the **angle**
it is turned by is not, and that is decided upstream of `Form::compute`
entirely, in which of two location functions `action_move_near` asks. §17.

### 16.6 Coverage

**Diff-backed**: §16.1's table (run100, blocks 10233 and 10234, all six
members); §16.2's plan frames for `1/28`, `1/27` and `1/29`, and the
absence of a dead frame for the latter two; §16.3's frame 8186, twice
over — the id arithmetic and this crate's own call; §16.4's pool, through
the fifteen rows §16.5 closes, and the bit, through Great Lakes' word
holding at 6994 rather than collapsing to it. All of it in
`run100_s_word_block_is_every_record_the_dump_carries` and
`run53_s_24000_frames_put_the_ceiling_where_run33_did`.

**Listing-backed**: the gate at `705f00`–`705f61`; `do_group_move`'s
follower tests at `5e7cb4`–`5e7e7a` and `LAB_005e7ee2`; `go_to_unit`'s
squad loop at `5f78ec`; `Unit::work`'s clear at `0060d19d`.

**Not established.** `Unit::set_in_danger`'s other two writers —
`Object::take_damage@00652020` on a unit that is hit, and `Unit::work`'s
own call on an attacker and its target — are **not** carried, so a group
ordered within 32 frames of a fight marches in formation here where the
original's would not; nothing else in the engine reads the bit, and no
capture on disk separates the two. The pool's slot **numbers** are not
the dump's (this crate's armies do not sit in the same pool, so `group`
is still uncompared). `Group::refresh_group_order`'s trigger is modelled
from the four follower tests and its effect from §6.8; the
`CHANGE_FORM` arm of those tests is unmodelled. ~~And the probe group's
`group_angle` is `0` where the dump's is `890830848`, which is the same
slot-table seam §16.5 names.~~ **Closed by item 471**: it is `find_angle`
from where the leader *ends up*, and §17 reproduces it to the bit.

## 17. The group's location for a queued move is where the leader *ends up* (item 471, 2026-09-21)

Item 465 moved Great Lakes' long word to 10234 and left one successor:
`1/28` reopens on 10235, where the two routes are 240 apart in `x` and the
order carries `off_x ours 120 theirs 648`. 465 read that as
`Form::compute`'s slot table. The slot table is not the defect; the
**formation angle handed to it** is, and it is upstream of the layout
entirely.

## 17.1 The widening: it was never `1/28`'s row

The item's own row is the one 465 named, and the first thing to do with it
was to stop looking at `1/28`. Every member of group 65 parts on the same
two fields, and all six part on the window's **first** block — 9340, 895
blocks before the frame the item is about:

| unit | `form_id` | `order:move.x/y` ours | theirs | `off_x` ours | theirs |
|---|---|---|---|---|---|
| `1/27` | 0 | 39144, 21288 | 39000, 21192 | 744 | 600 |
| `1/28` | 1 | 39288, 21288 | 39048, 21288 | 120 | 648 |
| `1/29` | 2 | 39000, 21288 | 38952, 21048 | 600 | 552 |
| `1/40` | 3 | *agrees* | 39144, 21144 | — | — |
| `1/41` | 4 | 39288, 21144 | 39192, 21288 | 120 | 24 |
| `1/42` | 5 | 39000, 21144 | 39096, 21000 | 600 | 696 |

**`off_x` is `x mod 0x300` — the destination said twice** (§4.1). So the
row item 471 was booked on is not a field of its own at all: the whole of
it is in the `x` above it, and `1/28`'s 120 is a consequence of the group's
destination rather than a slot of its own. The item's title named a unit
and a field where the record named a group and neither.

**A derived field that looks independent is the shape that has cost this
frame run five wrong mechanisms.** The comparator prints `off_x` beside
`x` with nothing to say they are one number; a reader who takes them for
two sees a slot table where there is only a destination. Before a row is
made a mechanism, ask what writes it — and `crates/rondata/src/diff/
order.rs` already said so in the comment directly above the row.

**And the cause was 895 blocks upstream of the block the item names.**
The comparator keys on the block a field **first** parts on, so a number
wrong since the order was born never shows up where its consequence does:
this item was booked on 10235 and every one of its rows is at 9340. That
is the furthest "the frame is right, the mechanism is not" has yet gone on
this frame run, and it is worth being precise about the sense in which the
frame was right — 10235 was a true symptom and a true place to look, and
it was nine hundred frames downstream of anything that could be fixed. A
residue item's frame locates the *consequence*. Widen first, read the
whole window, and let the first-parting block say where the cause is.

And the two tables are the same six points. This crate's are a clean
3×2 grid on 144 — `x ∈ {39000, 39144, 39288}`, `y ∈ {21144, 21288}`, three
abreast and two deep. The original's are that grid **rotated**: its second
moment about its own centre is 112,512 against this crate's 114,048, a
Procrustes fit of the two puts the rotation at 72.1°, and the group order's
own `group_angle` is **890830848** — 74.67° — the difference being the
quarter-tile snap the destinations are laid on. This crate's `group_angle`
is **0**, which is why its block is axis-aligned. One number, not a table.

## 17.2 The angle is `find_angle` from the *farm*, and it is exact

`Group::compute_form@00707c80` picks it (`docs/GROUPS.md` §6.3): with no
caller-supplied angle, a non-zero `dest − loc` takes `find_angle` of the
delta, and a zero delta takes the leader's own heading less its packed slot
byte. This crate reached the zero-delta arm — its `group_loc` answers the
leader's own position, and `docs/ARMY.md` §12's probe orders the group **to
that very position** — and then fell through both halves of that arm to the
record's `o_angle`, which for a group freshly pushed is nought.

The leader's heading is not the answer either. run19's window covers the
issuing frame, and its block 8186 carries all six of this crate's positions
to the unit and `1/40`'s heading to the bit — `-1512964096`, where the order
wants `890830848`, and no packed byte spans the difference, which is not a
multiple of `1 << 24`.

**The location is the defect.** `Group::action_move_near` does not ask
`get_loc` at all for this move (`00704990:361`–`364`):

```
if (param_4 == QUEUE_LAST) GroupData::get_loc_to(this, &x, &y, tol);
else                       GroupData::get_loc   (this, &x, &y, 0);
```

and `GroupData::get_loc_to@0070c5d0` answers with
`UnitData::get_final_loc@00608040` — where the leader will be when the
orders already on its list are done — rather than where it stands. **The `(ox, oy)` override is measured from the leader's own position,
not from that final point** (`0070c6cc`–`0070c702`, item 1528, `docs/AI.md` §142.4): a leader still far from `(ox, oy)` gets its final
location back, and the delta it lays a formation out by is from there.
`docs/ARMY.md` §12's
probe queues `action_attack(farm, QUEUE_NEW)` and then the walk home at
**`QUEUE_LAST`**, so at the moment the move is laid out the leader `1/40` is
standing at the destination but is *going* to a farm at the other end of the
map, and the delta is the length of Great Lakes.

**And the probe concealed the defect it exercises, which is a finding
about the harness rather than about the mechanic.** `docs/ARMY.md` §12's
probe is the one call in any scored window that takes this branch, and the
shape of it — an attack queued at `QUEUE_NEW`, the walk home behind it at
`QUEUE_LAST`, aimed at the leader's own feet — is precisely the shape that
makes `get_loc`'s wrong answer *look* like a legitimate zero delta rather
than like a missing call. A capture whose only witness to a branch is a
case that disguises it is not a witness. This is the fifth instrument
defect on this frame run, and the general form is: when the sole exerciser
of a path is degenerate, the path is untested however many frames agree.

The farm is `0/2004`, at `(2112, 31296)` in run19's own block 8187, and

```
find_angle(39133 − 2112, 21131 − 31296) = 890830848
```

**to the bit**, through this crate's own integer `find_angle`. Every other
point in reach of the call misses it by a quarter-degree or more: the
leader's own trailing move order gives 897122304, `1/27`'s 910229504,
`1/42`'s 887881728. One candidate is exact and the rest are not close.

## 17.3 `get_final_loc`, and what it walks

~~`get_final_loc` walks the order list **from the head**~~ (item 2055,
`docs/AI.md` §206): it climbs from the ring's **bottom**, `orderlist
+0x14`, and stops at the first order that names a point — the deepest:

- a **move** order (vslot `+0x14`) hands back `+0xb8`'s `(+4, +8)`, the
  order's own `x`/`y` and not its live waypoint;
- an order carrying a **`TargetOrder`** (vslot `+0x20`) hands back
  `+0xb4`'s `(o, who)` — the target **object's** position — provided that
  object is still `flags & 1`. Note the test: `flags & 1` alone, with
  nothing asked about the map or about combat, which is weaker than every
  other liveness test in the family. **A `CastOrder` is one** (item 4831,
  `docs/RECGAME.md` §7.1): `CastOrder@00486390` installs the `UnitOrder`
  vtable `0xb4976c`, whose `+0x14` is `xor eax, eax`, whose `+0x20` is the
  folded `return 1` (`0x41e0e0` through the thunk `0x47ef96`) and whose
  `+0xb4` is `TargetOrder::get_target_order@0047ff40`, read off the PE. A
  cast on an object answers that object's point; one with `oxx` −1 is
  walked past. *Diff-backed*: the 2017 sample's shift-move of 17072;
- an order naming neither is walked past, and the loop is bounded by the
  list's own length.

Then the answer is checked with `invalid_loc(unit, tile, 1, …)` — the `1` is
*buildings ignored*, which is the whole reason a farm's own cell can be the
answer — and a point that fails it, or a list that named nothing, is
replaced by the unit's own position.

`crates/sim`'s [`Sim::unit_final_loc`] is that walk and
[`Sim::group_loc_to`] the wrapper, whose `(ox, oy)` override is the same
`0x180` window `get_loc` uses but measured from the **final** point rather
than from the unit (`0070c634`).

## 17.4 The zero-delta arm, which was also missing

The arm this crate fell through is real and it is now written, because the
same call reaches it whenever nothing is queued ahead. From the listing at
`707e3d`–`707e6d`:

```
if (dx == 0 && dy == 0) {
    if (loc != (group.ox, group.oy))
        angle = leader.angle − ((signed char)group.angles[slot] << 24);
    else
        angle = group.o_angle;
}
```

The first half is the quantity `compute_form` computes once at `707ea8` and
uses twice — the mirror test at `707e7e` compares the same `%esi` — so
[`Sim::group_leader_bearing`] is one function here and
`group_leader_faces_away` now reads it rather than recomputing it.

**It is not what closed this frame**, and saying so is the point: with only
this arm the probe's angle becomes `-1512964096` instead of `0`, which is
wrong in a new direction. It is landed because the listing has it and this
crate did not, and it is asserted separately.

## 17.5 What it moved

**The word did not move: Great Lakes holds at 10234.** What parts there is
the draw stream and not the record — the original spends **204** draws at
`PathFinder::calc_road_cost+0x46` where this crate spends **6** — and that
was already true before this item (§16.5 names it).

**Item 475 struck the clause under this one, not this one.** The 204 is a
true measurement on an aligned stream — Great Lakes' draw word *is* 10234
— but 198 of the 204 belong to a **road** search (`astar_caravan_road <
find_road`, on every one of them), so they are not `1/28`'s route's and
never were; its whole route costs the original one draw. §18.

The value diff beside
the word is 10235, and it is most of the block:

| field | this crate, before | dump | this crate, after |
|---|---|---|---|
| `order:move.dest_x` | 5496 | 6024 | 6024 |
| `path:length` | 44 | 43 | 43 |
| `path[1..42].to` | 240 out in `x`, every node | — | all 42 agree |
| `heading` | 1372520448 | 1252851712 | 1252851712 |
| `g.des_x/g.des_y` | 4799, 30180 | 4800, 30175 | 4800, 30175 |
| `pos` | (4799, 30180) | (4800, 30175) | (4801, 30175) |

**Sixty rows to three**, and the whole 43-node route is the original's, node
for node. What is left is `1/28` one unit east in `x` — `pos ours (4801,
30175) theirs (4800, 30175)` — and its two guy rows saying the same thing.
Across the widening's window the parted keys go **440 → 322**.

## 17.6 A second oracle for the word, 2,000 frames earlier ~~(read this first)~~

> **Closed by item 899**: the twenty-two were `find_wpath`'s `army` mode, off for a walk home planned under an `ATTACK` (PATHFINDER §29).

> **Struck by item 475: this section's first falsifier fired.** Its claim
> — that the word and `PROBE_PLAN_PARTED` are one residue standing in two
> places — is false. `calc_road_cost` belongs to the road search, it is
> not called on the frame the twenty-two waypoints are planned on, and it
> could not reach a unit path if it were. **Read §18 instead.** What
> survives here is the description of the twenty-two, which is accurate
> and still unexplained, and the second and third falsifiers, which
> remain the right tests for whoever takes them.

**Whoever is hunting Great Lakes' long word should read §18 first.** The
word has stood at 10234 since item 465
and what holds it is not a record at all: the whole dumped record agrees
and the **draw stream** does not, 204 draws at
`PathFinder::calc_road_cost+0x46` against six. A draw count is an
expensive oracle — it says a cost function was called a different number
of times and nothing about what it computed.

This item turned up a second witness to the same thing, and it is cheaper
in every way. `great_lakes_8186_plans_the_probe_s_route_the_original_s_way`
doubled its own width here: it had been comparing 47 entries against the
original's 94 and stopping at the common tail, because this crate held no
queued leg at all; with the leg held, both sides are 94 and the return leg
came under comparison for the first time. Twenty-two of its entries part,
pinned as rows in `rondata::diff::harness`'s `PROBE_PLAN_PARTED`, and the
**shape** of those twenty-two is the claim:

- every one shares the original's `x`, to the unit;
- every one sits **768 or 1536 south** of the original's `y` — one or two
  cells, never a fraction and never more;
- they fall in three stretches, each of which **re-converges** within a
  dozen waypoints onto the original's own line;
- the route's start, its end, and its every `x` agree, and so do the
  `tolerance` and `flags` stamped on the parted waypoints themselves.

A leg planned to the wrong cell but stamped right, that re-joins the
original's line three times without being steered back, is a **cost**
answer: the two routes are tying and the tie is being broken differently.
~~That is `calc_road_cost` and it is what the word's 204 draws are.~~ **It
is not `calc_road_cost`** — that function is the road search's and block
8186 never enters it (§18.1). The reading that a tie is being broken
survives; the function it named does not.

~~**So the hypothesis is that these are one residue, not two** — and the
same item closes both.~~ **They are two** (§18). It is worth running against the 22 rather than
against the word, because the rows are twenty-two integers on a single
frame at 8186, they name *which* cells the two sides disagree about, and
they cost a third of a second to measure against a 169-second widening.

**What would falsify it**, stated so nobody has to guess:

- ~~a change that moves the word's 204-against-6 draw count and leaves
  `PROBE_PLAN_PARTED` at twenty-two, or empties `PROBE_PLAN_PARTED` and
  leaves the draw count where it is, says they are two residues and this
  section is wrong;~~ **this one fired, and needed no change at all** —
  the call chain settled it (§18.1);
- a parted entry that differs in `x`, or by a `y` that is not a whole
  number of cells, says the 22 are not a tie-break at all and belong to
  whatever chooses the *direction* of a leg;
- a parted entry carrying a `tolerance` or `flags` that is not the
  original's says a different call made the leg, not a different cost
  inside the same one — which is why that assertion is kept separate and
  kept at zero.

## 17.7 Coverage

**Diff-backed**: §17.1's table (run100, block 9340, all six members, both
directions); §17.2's exactness, through the route in §17.5 — a
one-in-2³² coincidence is not what makes 42 path nodes land together;
§17.3's walk, through the same rows. All of it in
`run100_s_word_block_is_every_record_the_dump_carries`.

**Dump-backed, outside run100**: run19's block 8186 for the six positions
and `1/40`'s heading, its block 8187 for the order as written
(`group_angle 890830848`, `oxx 40`, `orig (39133, 21131)`, `id 8192502` =
group 65, frame 8186, order_num 2), and `0/2004`'s position.

**Falsified**: §17.6's identification of the word's draws with
`PROBE_PLAN_PARTED`'s twenty-two — item 475, §18.

**Listing-backed**: the `QUEUE_LAST` branch at `00704990:361`–`364`;
`get_loc_to@0070c5d0`'s `get_final_loc` call and its `0x181` window;
`get_final_loc@00608040`'s two arms, its `flags & 1` test and its
`invalid_loc` fallback; `compute_form`'s zero-delta arm at
`707e3d`–`707e6d`.

**Not established.** `get_final_loc`'s target arm reads the **order's** own
`TargetOrder` in the original and this crate's target lives on the unit
(`docs/GROUPS.md` §12), so a list holding two attack orders answers with the
live target for both; a gather order out at a resource **tile** answers with
its camp. `get_loc_to`'s `buildings` seat and its `get_inside` hop for a
garrisoned leader are unmodelled — no group this simulation builds reaches
either. §17.4's arm is landed from the listing and **no capture on disk
exercises it**: every `QUEUE_NEW` group move in the window has a non-zero
delta, so the arm is asserted against a built scenario and not against a
dump. And `order_num` is still `1` here where the dump's is `2`: `copy_group
@006fa690` copies `ox`, `oy`, `o_dist` and `o_angle` into the pool slot but
**not** `order_num`, and `push_group` skips the copy altogether when
`equals_group` matches the pool's last slot — so the original's 65 is
carrying a count from an earlier push that this crate's fresh slot does not.
It changes the order's `id` and nothing else that any comparison reads; it
is the successor this item leaves.

## 18. The word is a road search this crate never runs (item 475, 2026-09-21)

Item 475 was booked on §17.6's reading: that Great Lakes' long word and
`PROBE_PLAN_PARTED`'s twenty-two entries were **one** residue standing in
two places, a tie inside `PathFinder::calc_road_cost@00686300` broken one
way by the original and another by this crate. §17.6 stated three
falsifiers before the item ran. **The first one fires**, so the reading is
struck and this section replaces it.

It fired without a single line of simulation changing, on three
measurements that between them cost under a minute.

### 18.1 The three measurements

**One. `calc_road_cost` has exactly one caller in the executable.**
`PathFinder::astar_caravan_road@00685990` — and that has exactly one of
its own, `PathFinder::find_road@00688a40`, reached from
`Caravan::process@0073e000`, `Caravan::build_road@0073db10` and
`BuildType::place_roads@0063c580` and from nothing else. **No unit path
can enter it.** `find_upath`, `find_wpath` and `astar_path` price their
nodes elsewhere entirely.

**Two. The word's own draws say the same, by their own `ebp` chain.**
run53 and run100 agree to the draw on frame 10234:

```
198  calc_road_cost+0x46 < astar_caravan_road+0x52b < find_road+0x3a8
  3  Surf::inc_time+0x4b
  2  Army::find_target+0x7df
  2  Guy::set_anim+0x97a < Guy::inc_time+0x271
  1  Guy::set_anim+0x97a < Unit::set_anim+0x56 < Animal::do_idle+0x19
  1  Unit::do_move+0xe84 < Unit::do_group_move+0x148 < Unit::do_job+0xf3
```

`1/28`'s whole route costs the original **one** draw, the last line. The
198 are a road search — ~~one search, spanning 10234 (198 nodes) and 10235
(73)~~ — **two** searches, one per frame, and then nothing at that site
for 2,300 frames. They are `0/2006`'s and `0/2005`'s, each on its own
sixteen-frame rotation slot; item 478 measured it and §19 has the
schedule.

**Three. The frame the probe's route is planned on spends none of them.**
Block 8186 is where `Group::action_move_near@00704990` plans the group's
one world path, and it prices **zero** road nodes. Its draws are
`find_attack_pos` ×48, `find_target` ×4, `Surf`, `set_anim`, `Farms`. The
nearest road searches are 8127 (before) and 8235 (after).

So the twenty-two parted waypoints cannot be `calc_road_cost`'s tie-break:
the function is not called on the frame that plans them, and could not
reach a unit path if it were. **They are two residues.** §17.6 is struck.

### 18.2 What the word actually is, and the trap under it

The reading was wrong about the **owner** of the draws. It was right about
the number, and about the stream being aligned — and the correction is
worth stating flatly, because the first reader of this section got it
backwards and lost an hour to it.

**Great Lakes' draw word is 10234.**
`run53_s_24000_frames_put_the_ceiling_where_run33_did` prints it:

```
run53: word parts at 10234, sequence at 10234 of 24000
  frame 10234: ours 6 theirs 204 — at 4,
    ours   Guy::set_anim+0x97a < Guy::inc_time+0x271
    theirs PathFinder::calc_road_cost+0x46
```

Count **and** sequence agree on every one of the 10,234 frames below it.
The two sides share the frame's first four draws and part on the fifth,
which is the road search's first node. This is not a count taken below a
parting; it is the parting.

> **The trap.** `rondata::diff::FLOORS[1].word` is `1850` for Great Lakes
> and that is **not** this number. `FLOORS` is the *scored* captures'
> scoreboard, those runs are 1,850 frames long, and `first_count` is
> computed with `unwrap_or(last)` — so `1850` there means "never parted
> inside the capture", not "parted at 1850". The long captures' words are
> pinned separately, by `the_handoff_s_long_capture_words_are_the_long_
> tests_floors` against the handoff's `Long captures:` line. Read the
> wrong row and 10234 looks like it sits 8,384 frames inside an unaligned
> stream, which would make every draw comparison there meaningless. It
> does not and they are not.

So, in one sentence a later reader cannot miss: **the word is held by a
road search the original runs on 10234 and this crate does not run at
all.** That is a *missing* behaviour rather than a divergent one, which is
a different and usually cheaper kind of hunt than the tie-break §17.6
proposed — and it has a precedent of the same shape. Item 334 closed East
Indies' word at 8193 where the direction was reversed: **this** crate ran
a `place_roads` search of 200 nodes the original did not, and the cause
was a gate (`WallData::is_active@00472350`) rather than anything inside
the cost function. It is named here as a shape, not as a mechanism: which
of `find_road`'s three callers runs here, and why this crate runs none, is
item 478's to establish and nothing in this section says.

> **Item 478 established both, and the shape was the right one.** The
> caller is `BuildType::place_roads`, from `Build::process`'s deferred
> `build_masks & 0x100` arm — the same mechanism as East Indies 8193, and
> not a caravan at all. What this crate was missing is one call:
> `City::regen_roads` has two writers and this crate had only
> `Build::activate`'s, so no building was ever flagged. §19 has the frame,
> the cause and the numbers; `docs/ROADS.md` §1.2 is the mechanic's own.

### 18.3 The successors

Three items come out of the word's two blocks. They are named by **frame
and row only**. Eight hypotheses have now died on this map with their
frames intact, and this item is the one that proved why.

- ~~**478 — the headline.** f10234: `calc_road_cost` draws **ours 0, theirs
  198**; first parting draw index **4**; call chain `astar_caravan_road <
  find_road`. This is the word's own parting, so the AI headline sits on
  it.~~ **Closed 2026-09-21**; §19.
- **476.** f10234, from the value diff: `0/5 order:length` ours 2 theirs
  1; `0/5 orders.len` ours 2 theirs 1; `0/2001 gather:gather_down[-1]`
  ours 5 theirs 2.
- **477.** f10235: `1/28 pos` ours `(4801, 30175)` theirs `(4800,
  30175)`, with `g.x[0]` and `g.des_x[0]` saying the same — one world unit
  in `x`.

### 18.4 The audit: what the false attribution actually cost

The commander asked for one bounded pass: of the items that cited "204
draws against six … for `1/28`'s 43-node route", which **changed code on
the strength of it** and which merely **cited** it. The answer is clean —
**none changed code, and it selected exactly one item, which is this
one.**

| item | what it cited | verdict |
|---|---|---|
| 464 | "on 10234 the original spends 204 draws to this crate's 5", inside a *beside the word* accounting paragraph explaining why counts rose past the word | **cited**. Its change is `Unit::think`'s military bit and `target_opportunity`'s flee arm (`docs/COMBAT.md` §34); nothing in it reads a draw count. |
| 465 | the attribution in full, and §16.5 carries it | **cited, and steered away from**. Its own words: the next item should be "not the pathfinder's draw count, which is a much larger and older hole". Its change is the pushed group's pool slot and the `unit_masks & 4` gate. |
| 471 | the same, and built §17.6's reading on it | **cited**. Its change rests on `group_angle 890830848` reproducing to the bit through `find_angle` from the farm — a value diff, not a draw count. What the attribution produced was the *selection* of item 475. |
| 475 | was booked on it | **chosen by it**, and falsified it. No simulation code changed. |

Nothing pinned rests on it either: `LONG_WORD_GREAT_LAKES` is
`first_count` as run53 measures it, which is independent of whose draws
they are.

So the cost of the false attribution was one item's brief, and that item
is the one that closed it. The lesson is narrower than "a false frame
steered the loop" and worth keeping for that reason: **a draw count names
a site, and a site names a call chain — read the chain before naming the
caller.** `report.py … sites` prints it beside every fold and it was
there, unread, from the day the number was first written down.

### 18.5 Coverage

**Diff-backed**:
`great_lakes_s_word_draws_are_a_road_search_and_8186_spends_none` — the
road-search schedule between 8186 and 10247 as a list of frames, 8186's
absence from it, the chain on every one of the word's 198 draws, and the
parting draw's index. Made to fail on purpose both ways before it landed
(a frame that does price road nodes in place of 8186; one bit off the
`astar_caravan_road` return address). Read from run53's trace alone, in
half a second.

**Dump-backed**: the word's value rows, from
`run100_s_word_block_is_every_record_the_dump_carries` with
`RON_DEBUG_ROWS=10230-10240` — §18.3's 476 and 477.

**Trace-backed, outside this test**: `run53: word parts at 10234, sequence
at 10234 of 24000` and its `ours 6 theirs 204 — at 4` line, from
`run53_s_24000_frames_put_the_ceiling_where_run33_did`; run100's trace
agreeing with run53's to the draw on 10234.

**Listing-backed**: the call graph in §18.1, read from the decompile
export's own callers of `calc_road_cost`, `astar_caravan_road` and
`find_road`.

**What this does not establish.** It says nothing about what *does* break
the twenty-two waypoints' ties — only that `calc_road_cost` does not, and
`PROBE_PLAN_PARTED` keeps them pinned as rows meanwhile. It says nothing
about which of `find_road`'s three callers runs on 10234, nor why this
crate runs none: no capture on disk carries a proxied call there, and the
trace's `cover` was off for run53, so the caller is not on this disk.
§17.6's second and third falsifiers were not reached — the first one
settled it, and they remain the right tests for whoever takes the
twenty-two.

~~It says nothing about which of `find_road`'s three callers runs on
10234, nor why this crate runs none: no capture on disk carries a proxied
call there, and the trace's `cover` was off for run53, so the caller is
not on this disk.~~ **Both were wrong, and neither needed a capture.**
run53 *was* taken with `cover=1` and carries a first-entry frame for 6,936
functions — which is how §19 ruled `Caravan::process` out of the whole
24,000-frame game in ten seconds — and the caller itself is named by the
**dump**, not by the trace: `build_masks & 0x100` is printed on every
building of every block, and the bit that clears between 10234 and 10235
is `0/2006`'s. §19.

## 19. The word is a building's death, four frames upstream (item 478, 2026-09-21)

§18 named the word's draws correctly — a road search the original runs on
10234 and this crate runs not at all — and left two questions: which of
`find_road`'s three callers runs, and why this crate runs none. Both are
answered, **and no capture was needed for either**. run117 was reserved
and approved for the first; it was not taken, and the reason is worth the
paragraph in §19.4.

### 19.1 The caller is a building, and the dump names it

`BuildType::place_roads`, from `Build::process@0061edf0`'s **last**
statement — the deferred replan `docs/ROADS.md` §1 has described since it
was written:

```
if (build_masks & 0x100 && (game->frame + o) % 16 == 0) {
    build_masks &= ~0x100;
    place_roads(..., REGEN_FORCE);
}
```

The identity is not read out of the draw chain, which stops three frames
deep at `find_road`. It is read out of **`WallData::build_masks`**, which
the original prints for every building of every block from `BUILDS=1`.
run100's own blocks:

```
10230  who0 0x100: []
10231  who0 0x100: [2000,2001,2002,2003,2005,2006]
10234  who0 0x100: [2000,2001,2002,2003,2005,2006]
10235  who0 0x100: [2000,2001,2002,2003,2005]
10236  who0 0x100: [2000,2001,2002,2003]
10238  who0 0x100: [2000,2001,2002]
10239  who0 0x100: [2000,2001]
10240  who0 0x100: [2000]
10241  who0 0x100: []
```

`0/2006` loses the bit across 10234 and `0/2005` across 10235. Those are
the word's two frames, and every one of the six clears on the frame
`12_240 - o` names. **So the two frames are two buildings, not one search
carried over**, and §18.1 is corrected in place.

`Caravan::build_road` and `Caravan::process` were ruled out before that,
in ten seconds, off run53's own coverage records: the run was taken with
`cover=1` and carries the frame each of 6,936 functions was **first**
entered on. `Caravan::process@0073e000` is **not in the list at all** — it
never runs in the whole 24,001-frame game.

### 19.2 The cause is a death on 10230

`build_masks & 0x100` is set by `City::regen_roads@00738aa0`, whose two
in-game callers are `Build::activate` and **`Build::remove_from_city`**.
On sim-frame 10230 the human's Farm `0/2004` — `(2112, 31296)`, raided
from block 9452, `damage 395/400` at 10230 — dies, and
`remove_from_city` splices it out of the `city_down` chain (`0/2003`'s
goes `2004 → 2005` on the same block) and flags what is left of the city.

**This crate had only `Build::activate`'s call.** `Sim::remove_from_city`
unlinked the building and stopped, so nothing was ever flagged, no
building ever replanned, and the search simply never happened. The whole
change is one line, and `crates/sim/src/cities/city.rs` carried a comment saying
`Build::activate` "is the only writer a traced game reaches" — struck
there now, with this frame beside it.

### 19.3 What it moved

| | before | after |
|---|---|---|
| Great Lakes long word, sequence | 10234 | **10237** |
| Great Lakes long word, count | 10234 | **10244** |
| f10234 draws, ours / theirs | 6 / 204 | **204 / 204** |
| f10235 draws, ours / theirs | 5 / 78 | **78 / 78** |
| run100 widening, keys parted `[9340, 10247]` | 328 | **297** |
| Great Lakes endpoint `off` / `unlinked` | 44 / 11 | 51 / 7 |
| East Indies endpoint `off` / `unlinked` / `build_*` | 64 / 10 / 0 / 32 | 63 / 11 / 1 / 28 |

The value diff beside the move is the replan flag's own schedule, which
is now this crate's on every one of the six buildings and both
directions — `docs/ROADS.md` §1.2 has the table and the two guards.

**The two words have separated, and the sequence's is not a simulation
disagreement.** 10237 and 10242 both spend seven and eight draws on both
sides and part on a *label*: the original's trace names the draw
`678cb9` — `Ammo::do_damage@00678060+0xc59` — and
`rondata::trace::SITES` does not carry that address, so this crate's
unattributed `projectiles` phase label stands against a raw hex string.
~~Until that site is named the sequence cannot pass 10237 however the
simulation behaves. Naming it belongs with `docs/COMBAT.md` and is not
taken here.~~

> **Item 483 named it, and the two words met again at 10244** — no
> simulation line changed. The pair is `Ammo::do_damage+0xc59`/`+0xc7e`,
> the puncture point of a shot that hit nothing, and both sides take it
> on exactly 10237, 10242 and 10249 of the 24,000 frames and nowhere
> else. All three agree draw for draw now and no other frame's
> attribution moved. `docs/COMBAT.md` §39 has the listing, the numbers
> and the guard that came out of it; ~~what stands at 10244 is a real
> disagreement, four draws against three parting on
> `Unit::move_step+0x823`'s blocked stand.~~
>
> **Item 487 closed 10244 and both words moved together to 10277**
> (§20). The blocked stand was `1/27` walking into a `1/29` this crate
> held still; the two mechanisms are `Unit::ungroup_move_order`'s
> re-head and `do_move`'s `vector_dist < 0x481` gate on the dead-target
> re-path. **`docs/COMBAT.md` §39.2.1's successor paragraph reads the
> `order:kind` row backwards** and is corrected in §20.1, not there —
> that document was another lane's when this landed.

### 19.4 The capture that was not taken, and the field that was never parsed

run117 was reserved for "which caller fires on 10234". Four reads on the
disk answered it first, in this order and at this cost:

1. **run53's coverage** — `report.py … functions`, ten seconds — killed
   both caravan arms.
2. **run100's `BUILDDATA`, block by block** — three seconds of streaming
   — named `0/2006` and `0/2005` and gave the rotation exactly.
3. **run100's roster diff across 10230** — the same pass — named the
   death and the `city_down` splice.
4. **`Build::remove_from_city` in the decompile** — one file — gave the
   gate and the call order.

So the capture was not needed and was not taken, and the lane's screen is
free. The rule that produced that is CLAUDE.md's "grep the disk before
booking a capture", one level up: **grep the disk before booking the
capture somebody else already approved.**

The sharper lesson is the fourth read's. `BuildDump::build_masks` has
been in the reader since the `BUILDDATA` block existed, and it was
parsed with `b.int("build_masks")` — off the **`BUILDDATA`** block, where
the record writes it at **`WALLDATA`**'s indent. So it was `None` on
every capture ever taken, `crate::ledger` listed it as uncompared for
weeks, and the bit that held the headline word was printed on every
building of every block on the disk and could not be read. It is a
`WALLDATA` field now, it is compared on every linked building-frame on
every capture, and `build_masks_is_the_wall_s_field` pins the indent with
a decoy at the outer one so the old reading cannot pass by accident.

"When the original dumps a record, diff the whole record" has now failed
twice in the same direction on the same record. The first time the field
was parsed and uncompared; this time it was neither, and nothing said so
except a ledger row nobody had read.

## 20. The ungroup is a promotion, and a dead target's walk survives distance (item 487, 2026-09-22)

§19's tail left Great Lakes' word at **10244**, four draws against three,
parting on `Guy::set_anim+0x97a < Unit::move_step+0x823` — the blocked
stand. `docs/COMBAT.md` §39.2.1 read the block beside it and found the
draw stream and the dump naming the same unit unprompted: `1/27` is
colliding in this crate (`collide_o 29`) and not in the original, and the
thing it collides with is `1/29`.

That much survives. **The mechanism 483 named for `1/29` does not**, and
the widening killed it before a line was written.

### 20.1 What the widening said, against what 483 read

483 wrote: "`1/29` drops its move order on block 10241 — `order:kind`
ours 10 theirs 1, `path:length` ours 0 theirs 43 — and stands 28 units
short in `x` of where `1/27` is about to be."

Read the row the other way and it says the opposite. Kind **10** is
`ATTACK` and kind **1** is `MOVE_TO`
(`sim::orders::index`), and `UnitDump::orders_front_first` is the log's
list reversed — the **last** block logged is the current order. So the
row is *this crate still holding an `ATTACK`* where the original is
already on the plain move underneath it. And this crate's `1/29` does not
"stand 28 units short": it **never takes a step at all**. Eleven blocks
of `RON_DEBUG_UNIT=1/29@10237-10248` put it at `(4680, 29928)` on every
one of them, orders `[Attack, Move]`, path empty, while the original's
walks 28 in `x` and 8 in `y` a frame from 10242.

The raw records say it in four lines. run100's own `UNITDATA` for `1/29`,
the order stack as the log writes it:

```
block 10240   length 2   [ GroupMoveOrder(19) … , ATTACKORDER(10) ]
              path length 1, to (38954, 21030)
block 10241   length 2   [ ATTACKORDER(10) , MOVEORDER(1) x 38952 y 21048 ]
              path length 43, orig_x/y (39133,21131) → (38952,21048)
block 10242   x_internal 4708  y_internal 29936      (it is walking)
```

Two orders on both blocks, the same two, and the **order between them has
swapped**: the group move has become a plain move *and moved in front of
the attack*. That is the whole finding, and the rest of this section is
its two halves.

### 20.2 `Unit::ungroup_move_order@005fd140` re-heads the order it makes

The `GROUP_MOVE` arm (`005fd2e2`-`005fd3a6`) does not rewrite the order in
place. It builds a new one and puts it at the front:

```c
pMVar7 = OrdersMemManager::get_obj(MOVE_TO);   // a fresh plain MoveOrder
MoveOrder::operator=(pMVar7, group_order);     // copy the move's fields
if (!leader) pMVar7->flags &= ~PATHED;         // the low bit
pMVar7->dest   = 0;
pMVar7->orig_x = pMVar7->x;
pMVar7->orig_y = pMVar7->y;
LinkListBase<UnitOrder *, …>::remove_current(&this->orders);
OrdersMemManager::give_obj(the old node);
LinkListBase<UnitOrder *, …>::add(&this->orders, pMVar7);
if (!leader) kill_current_path(this);
```

and `LinkListBase<UnitOrder_*,unsigned_char,RecycledOrderNode>::add@0046d5a0`
**prepends** — `this->head_node = new` on both arms, with `current_node`
following it. So the conversion is also a **promotion**: whatever was
current before the ungroup is now one place back. The `ATTACK_TO` arm
(`get_type() == 0x15`) does the same thing through the same two calls.

In place and at the head are the same thing for a unit whose group move
is already its head order — which is every unit in every capture on disk
until run100's `1/29`. That one carries an `ATTACK` above its group move,
on the human farm `0/2004` that died on sim-frame 10230 (§19.2), and
`do_attack`'s reload gate returns before `fight`'s validity kill for as
long as `recharging` is non-zero — 20 at block 10236, still 8 at 10248.
So the order that should have been displaced stays current, and the move
underneath it is never dispatched.

`Sim::ungroup_one` removes the converted order and pushes it to the front
now, which is `add`'s prepend in a `VecDeque`;
`an_ungroup_puts_the_plain_move_at_the_head_of_the_list` pins it and was
made to fail by restoring the in-place rewrite.

**SEAM**: `orig_x`/`orig_y` (`MoveOrder +0x44`/`+0x48`), which the same arm
sets to the order's own `x`/`y`, are neither held by this crate nor
compared by `crate::diff::order` — `1/29`'s go `(39133, 21131)` →
`(38952, 21048)` across the ungroup and nothing on either side reads them.

### 20.3 `do_move`'s dead-target re-path is gated on the distance left

With the move promoted, `Unit::work` dispatches it — and this crate then
killed it on the same frame. `do_move`'s `action->type == 10` block falls
out of its valid-target arm when the object is gone (a negative `o`/`who`,
`flags & 1` down, or a `uid` that no longer matches), and what the
original does there is **not** an unconditional re-path:

```
5f8221: eax = this->y ^ 0x63637 ; eax -= [edi+0x8]   ; |dy| to the move's y
5f822f: eax = this->x ^ 0x63637 ; eax -= [edi+0x4]   ; |dx| to the move's x
5f8247: call vector_dist
5f824c: cmp  eax, 0x480
5f8251: jg   0x5f82c1                                 ; → the planner
5f8256: test $0x10, 0x2b4(ptype)                      ; unit_flags, a sea transport
5f825d: jne  0x5f82c1                                 ; → the planner
5f8261: call Unit::repath
```

`edi` is the `MoveOrder` the function opened with — `5f7b4b`'s vfunc
`+0x40` on the order argument, stashed at `[ebp-0x18]` — and `+0x4`/`+0x8`
are `x`/`y` by the type record (`MoveOrder`, size `0x5c`). So the
octagonal distance from the unit to **where it was walking** decides it:
within `0x480` the walk is pointless and `repath` pops the transit legs;
beyond it the unit keeps the order and falls through to the planner, dead
target and all. `unit_flags & 0x10` is `uflags::TRANSPORT`, the second
exemption.

This crate re-pathed at any distance. `1/29`'s move is to `(38952, 21048)`
from `(4680, 29928)` — some 28,000 units out, sixty times the gate — so
the original plans the 43-node route home on 10240 and this crate popped
the order and stood still. `a_dead_target_s_move_is_repathed_only_within_
0x480_of_its_destination` pins both arms and both were made to fail on
purpose.

**And the arm is reached only on those three tests** (item 1074,
`docs/COMBAT.md` §77): this crate entered it on `valid_target`, whose
`is_seen` sent a living target out of sight here too; `5f7ece`–`5f7f11`
asks `o`/`who`, `flags & 1` and the `uid`, and nothing else.

### 20.4 What it moved

| | before | after |
|---|---|---|
| Great Lakes long word, **count** | 10244 | **10277** |
| Great Lakes long word, **sequence** | 10244 | **10277** |
| run53 frames on the original's count, of 24,000 | 11,922 | **12,059** |
| run53 frames draw for draw | 10,509 | **10,651** |
| Great Lakes endpoint `off` / `unlinked` | 51 / 7 | **42** / 7 |
| run100 widening, keys parted | 297 over `[9340, 10247]` | **313** over `[9340, 10290]` |

That last row is not a like-for-like: the window's ceiling moved with
the word, so 43 blocks nobody had compared came into scope, and item
484's hit-point row landed on the base underneath this one and added
56,956 comparisons to every block. It is here because the widening's
own bounds are part of what this item changed, not as a score.

The two words moved **together**, which is what §19.3's separation was
about: since item 483 named `Ammo::do_damage`'s puncture pair there has
been one number, and it is still one.

**The value diff beside the move.** The block the word left — 10245 —
held item 483's eleven rows of `1/27` and now holds **none**; it is
pinned empty in
`run100_s_word_block_is_every_record_the_dump_carries` beside 10162,
10234, 10235 and 10238. `1/29` leaves the window's standing position
residue entirely (six keys to five) and has no row anywhere in
`[9340, 10290]`. `1/27` keeps a position row at 10242 — one world unit,
opened before the word — and nothing else until 10289.

**The new word is the same shape one raider over.** 10277 spends **seven**
draws against six and parts at index 4, ours
`Guy::set_anim+0x97a < Unit::move_step+0x823` against the original's
`Guy::inc_time+0x271` wrap; block 10278 names `1/40`, colliding with
`1/41` (`collide_o 41`, `collide_who 1`) and stopped on an animation one
frame old where the original's is ten frames into a walk. Seventeen rows,
sixteen of them `1/40`'s and one `1/41`'s.

The seventeenth is the successor's first thread and is **a row, not yet a
mechanism**: the original sets `unit_masks & 0x100000` — the soft-collision
one-shot of `docs/COLLISION.md` §4.3 — on **both** `1/40` and `1/41` on
this block, and this crate sets it on neither. ~~Which way the arrow runs
between that bit and `1/40`'s hard `collide_o 41` is what the successor
has to establish~~ — **item 489 established it, and the two are not two
things**: the flag is what §4.3's scan raises when it calls a collision
*soft*, so a block that raises it on both units is a block on which
neither hard-collides, and all seventeen rows are one arm declining.
`Sim::same_group_soft` asked `army_of` where the original asks
`UnitData +0x80`, and a **pushed** group's members are in no army —
which, since item 465, is every raider of this probe. `1/41`'s own row
came free with `1/40`'s: with `1/40` standing it was out of `1/41`'s
sweep entirely. `docs/COLLISION.md` §11; the word went 10277 →
**10294**, and 10278's seventeen rows to none.

For the method, this is the fourth item in the chain where the frame
survived and the mechanism did not — except that here the frame survived
and the mechanism, written deliberately as a row, turned out to be the
answer. `docs/DECISIONS.md` 42 is about which of the two a title may
assert, not about which one is usually right.

### 20.5 Coverage

**Diff-backed**: §20.4's rows, from
`run100_s_word_block_is_every_record_the_dump_carries` over
`[9340, 10290]` (952 blocks, 2,429,026 record rows) and
`run100_s_word_frame_is_the_original_s` over the same window. The word
itself is `run53_s_24000_frames_put_the_ceiling_where_run33_did` and the
endpoint `great_lakes_endpoint_is_pinned`; all four were red before the
change and are the numbers above after it.

**Listing-backed**: §20.2's `add`/`remove_current` pair, read from the
decompile export (`Unit::ungroup_move_order@005fd140`,
`LinkListBase<UnitOrder_*,unsigned_char,RecycledOrderNode>::add@0046d5a0`),
and §20.3's gate, read from `riseofnations.exe` with `llvm-objdump` at
`0x5f8218`–`0x5f8253`. `MoveOrder +0x4`/`+0x8` are the type record's, not
the surrounding code's.

**Unit-tested, each made to fail on purpose**:
`an_ungroup_puts_the_plain_move_at_the_head_of_the_list` (restore the
in-place rewrite → `[10, 1]` instead of `[1, 10]`) and
`a_dead_target_s_move_is_repathed_only_within_0x480_of_its_destination`
(the gate forced true kills the far move; forced false keeps the near
one).

**What this does not establish.**

- **Where the ungroup was called from.** `Sim::ungroup_one` is reached
  through `ungroup_move_order`'s captain-and-subordinates walk, so
  `1/29`'s conversion is some squad-mate's decision; which of
  `do_group_move`'s six ungroup sites fired on 10240 is not measured
  here, and nothing in §20 depends on it.
- **`vector_dist`'s second exemption.** `unit_flags & 0x10` is modelled
  from the type's own column, but no capture on disk has a sea transport
  reach this arm, so that half is reading alone.
- **`orig_x`/`orig_y`**, §20.2's seam: written by the original on every
  ungroup, held by neither side of the comparison.
- **The arms above the re-path.** The unit-target kill's flank clause and
  its `Objects::find_collision` conjunct are still unmodelled
  (`crates/sim/src/orders.rs`, `do_move`'s own note); this item touched
  neither.

---

## 21. The human's idle wait is the option's *index*, not the option (item 494, 2026-09-22)

§20 left Great Lakes' word at **10294** — one draw against the original's
two, parting at index 0, the extra `Guy::set_anim+0x97a <
Unit::do_idle+0x7d` — and block 10295 holding six rows, every one of them
the human's citizen `0/5`. Item 489 booked the frame and the draw delta
and deliberately named no mechanism (`docs/DECISIONS.md` 42). It was right
to: `Unit::do_idle` is not the mechanism, is not wrong here, and needed no
reading. **Nothing this crate does on frame 10294 is a defect. The defect
is that the citizen was put back to work on frame 10234, and it is one
number.**

`Unit::think_peasant@005f5760:16` gates a human's job search on the
player's idle-citizen option, and the option is an **index into five
waits** rather than a wait:

```
switch (leader_options->list[who] +0x8) {        // LeaderOptionData::peasants_wait
  case 1: T = 7;   case 2: T = 0xc;   case 3: T = 0x11;
  case 4: T = 0x20; case 5: T = 0x3e; default: T = 2;
}
```

`Unit::think_caravan@005f5650:10` repeats those six lines verbatim.
`LeaderOptions::init@006f1d40` writes `peasants_wait = 2` for all ten
slots, and every capture on disk that prints the record prints
`peasants_wait 2` — so **the wait every human in every run measured has
had is twelve frames**, and this crate used the index, 2. The two numbers
are the same digit in different roles, which is why §5.9's own pseudocode
has carried the table correctly since it was written while the sentence
under it, and the implementation that followed the sentence, had the
wrong one.

### 21.1 The chain from 10234 to 10294

`0/5` is attacked by the AI's raider `1/27` on 10233 (`damage_frame
10233`, `damage_who 1`, `damage_o 27`), its gather order ends, and it goes
idle. On **10234** `check_idle` steps `idle` 1 → 2 and `Unit::think` falls
through to `think_peasant`, and there the two sides part:

| | the original | this crate, before 494 |
| --- | --- | --- |
| gate at `idle == 2` | `2 < 12`, return | `2 >= 2`, search |
| order list after 10234 | `[FleeTo (792, 31800)]` | `[FleeTo (792, 31800), Gather(building 2)]` |

Sixty blocks of the flight then agree field for field — the flight's
destination, bearing and frame are the original's (`docs/COMBAT.md` §34)
— because `orders_x/y` and `dest_angle` follow the **leading transit
move**, which is the flight on both sides. The extra order is invisible
to every field but `orders.len`, and that is the row the widening had been
printing on 10234 since item 464 and nobody had followed.

On **10294** the flight arrives, and the queued order collects its
interest twice:

- `move_step@005faf30:329` faces the unit along the finished order's own
  angle — `if (orderlist.length == 1) set_angle(order->angle)`, §4.5's
  arm, already modelled here as `Sim::arrive`. With two orders the gate
  is false, so this crate kept the bearing of its last step
  (`-1320157184`) where the original took the order's (`-1334771712`).
  That is block 10294's four rows: `heading`, `dest_angle`,
  `angle:Heading` and `g.des_angle[0]`. **The arm was right; it was
  never reached.**
- `update_action` then finds a second order where the original finds
  none, so this crate never goes idle at all. That is block 10295's six:
  `orders_x`/`orders_y` `(4056, 28776)` against `(792, 31800)`, `idle` 0
  against 1, and the facing and the stand behind them — and it is the
  frame the original spends in `do_idle` and this crate spends walking
  away, which is the draw the word was.

### 21.2 What the dump says the original does instead

Nothing, for a hundred and fifty frames, and then **exactly what this
crate did**. run100's `0/5`, block by block:

| block | `idle` | `orders_x/y` | `gather_down` |
| --- | --- | --- | --- |
| 10294 | 0 | (792, 31800) | −1 |
| 10295 | 1 | (792, 31800) | −1 |
| 10296 | 2 | (792, 31800) | −1 |
| 10300, 10316, 10332, … 10428 | 3 … 11 | (792, 31800) | −1 |
| **10444** | **12** | (792, 31800) | **2** |
| 10445 | 0 | **(4056, 28776)** | 2 |

The destination and the building are the ones this crate chose on 10295.
The original is not making a different decision; it is making the same one
when its own counter says it may.

The cadence is `Unit::check_idle@006032c0`, which this crate already had:
`idle` steps on consecutive frames while it is `<= 1`, and thereafter only
when `((short) o + game->frame) & 0x8000000f == 0` — a signed modulo 16
phased by the unit's own slot. For `o == 5` that is `frame ≡ 11 (mod 16)`,
and the dump's block number is `frame + 1`: 10300, 10316, … 10444, which
is the table above to the frame.

### 21.3 What it moved

| | before | after |
| --- | --- | --- |
| Great Lakes long word, count and sequence | 10294 | **10303** |
| blocks 10234 / 10294 / 10295, keys parted | 3 / 4 / 6 | **0 / 0 / 0** |
| run100 widening over `[9340, 10307]` | 320 | **288** |
| `run100_s_word_frame_is_the_original_s` standing order residue | 18 units | **17** |
| Great Lakes endpoint `off` / `unlinked` / `build_diverged` | 50 / 8 / 8 | **49** / **8** / **9** |

East Indies' word is unchanged at 9711 and the golden record's at
626/683; the human's idle wait does not reach either. run53's
printed-not-pinned pair moved the other way — 12,059 frames on the
original's count → 11,954, draw-for-draw 10,555 → 10,539 — and both are
13,700 frames past the parting, where the stream is nobody's
(`docs/DECISIONS.md` 36's reasoning, applied to the numbers that are
printed rather than pinned).

The successor is a frame and a draw delta and no mechanism: **10303**
spends three draws here against the original's four, parting at index 3,
and the extra is `Guy::set_anim+0x97a < Guy::inc_time+0x271`. Block 10304
names the unit unprompted — two rows, both `1/51`'s animation clock,
`g.cur_time` 30 against 0 and `g.last_time` 29 against −1.

### 21.4 How it was established, and what it has not

**Diff-backed**, and these are the claims with teeth:

- The wait is 12 and the re-task is the same job:
  `run100_s_citizen_waits_twelve_idle_frames_for_the_same_job` compares
  `idle`, `orders_x` and `orders_y` block for block over `[10291,
  10450]` — the whole wait, its counter and its end — and made to fail
  on purpose with the wait back at 2 it parts on 10295.
- The three blocks the chain wrote on are pinned empty in
  `run100_s_word_block_is_every_record_the_dump_carries`, 10234 beside
  10294 and 10295, so the cause cannot come back quietly behind the
  headline.
- The table itself is `stance::tests::peasants_wait_is_an_index_into_
  five_waits`, which asserts the five arms, both out-of-range ends, and
  that the **default option is arm 2 and not the default arm**.
- **That the option is 2 in run100's own game** — run34's start dump and
  run53's function coverage, above.

**Reading alone:**

- **`think_caravan`'s half.** The same six lines, moved to the same
  helper because the listings are the same, and no capture on disk has a
  human caravan. Nothing here is measured.
- ~~**That `peasants_wait` is 2 because nothing ever writes it.**
  `CommandPackage::process_leader_options@009441d0` and
  `ScenarioFuncSet::set_auto_peasant_level@009ff620` are the only
  writers and no capture issues either, so the value read out of run12's
  `LEADEROPTION` record is taken to hold for run100, which does not dump
  the category. A capture that enables it on Great Lakes would settle it
  outright; the cost is one `gamelog.ini` line.~~ **Settled off the disk
  on 2026-09-22, item 506, and no capture was needed.** Two greps:
  `gamelog-run34-greatlakes-dumpall-start.txt` is **this game** — map 14,
  seed 12345, `GAME INFO` identical to run53's and run100's field for
  field — and its start dump prints `peasants_wait 2` on all **eight**
  leader-option records, player 0's included; and
  `report.py rontrace-run53.log functions` puts
  `CommandPackage::process_leader_options` at frame **−1**, the setup
  path, with `ScenarioFuncSet::set_auto_peasant_level` absent from all
  6,937 functions the 24,000-frame trace ever enters. So the value is
  measured on this map at frame 0 and the only writer that runs at all
  runs before frame 0 and never again. Stronger than the capture the
  question asked for, because the coverage list is the *whole* game.

**What is not established:**

- **Which of the five waits a player actually sees**, and where the
  option lives in the UI. ~~`OptionsWinGame::do_save@0082c520` writes it
  and `Options::describe@00724460` names the arms; neither was read.~~
  `do_save` is read (§42.1): it sends the option as a command, and one of
  its boxes can give only 0 or 2. ~~Which controls the window lays out is
  still open.~~ The slider's six, 0 to 5, sent as they are (§42.5).
- **Whether the gate's `(idle − 2) % 5` tail is right above 12.** The
  citizen here re-tasks on its *first* pass of the threshold, so the
  window measured never exercises a retry. The expression is §5.9's and
  unchanged by this item.
- **The other half of block 10234.** `0/2001 gather:gather_down ours 5
  theirs 2` closed with the order rows, but this item did not read the
  camp's chain: it is the consequence of a `GATHERORDER` that is no
  longer issued, not a separate claim.

## 22. A squad in danger marches alone, looks around, and stands to reload (item 530, 2026-09-22)

Golden chapter one's word stood at **774** after item 445
(`docs/COMBAT.md` §48). The draw was `Guy::set_anim+0x97a`, which the
original spends first on 774 and this crate did not spend at all. The
first record parting under it was **765**. There the army's march gave
`1/7` and `1/8` an `ATTACK_TO` with `stance 1` each, and this crate gave
them a `GROUP_ATTACK_TO` pair with `stance 0`. The item named no
mechanism. Its own kill condition for "the order kind is the cause" fired:
with the kind right on both units, the word stayed on 774. The frame was
right and the named mechanism was one link of four. **The word moved 774 →
900, run105's trace end.** No draw parts on any frame of chapter one, and
no word does.

### 22.1 The widening was blind to the answer

`chapter_one_s_word_frame_is_widened_whole` compared 88 keys and not one
of them could see the cause. This item added four, reading each off a
record the dump already printed:

- `in_danger`, which is `unit_masks & 4` on every `UNITDATA`. The key was
  parsed but no row read it.
- `g.flags&0x20`, which is `guy_flags & 0x20`. It is on run110's clock
  blocks only.
- `group:*`, the army group's `facing`, `order_num`, `form`, `speed` and
  `new_speed`. They come off run110's `GROUPDATA` pool, matched on
  `(who, army)` and never on the slot.
- `g.ox`/`g.whom`, what a figure last swung at. It was newly parsed, so
  two keys leave the coverage pin on both `GUY` paths.

The first three parted on **617**, 148 frames under the booked frame,
and on all six hoplites. The `stance` row closed as an instrument row.
`Group::action_stance@0070d440:117` writes `UnitData +0xb1` for every
stance panel. This crate wrote the combat stance only into its own
`Stance` field, so a hoplite set to `action_stance(1)` read `stance 0` on
the byte the dump prints. It now writes both, and the army's
`Defensive` was right all along.

### 22.2 The four links

1. **The in-danger mark**, `Unit::set_in_danger(this, 0)@005fcfb0`. It
   climbs `o_up` to the captain, then walks `o_down` for as long as the
   slot is active. Each figure it reaches gets `unit_masks |= 4`, and
   each of its guys gets `guy_flags |= 0x20`. It has two callers this
   crate lacked:
   - `Object::take_damage@00652020:306-311` marks a unit that is hit,
     unless the hit is attrition (`param_5`).
   - `Unit::work@0060d180:283-313` marks, every frame, a unit whose action
     is an `ATTACK` with a target, and the target's squad when the target
     is a unit (vslot `+0x18`, `Buffer::is_pending_load` on the `Unit`
     vtable against `Window::get_button` on `Build`'s, folded). The mark
     precedes the `uid` test, so a stale target is marked too.

   The unit's bit is cleared on its 32-frame `Unit::work` tick, and the
   guy's bit on a standing guy's 64-frame `Guy::process` tick
   (`005e0230:120`). `Group::action_move_near`'s §8.2 gate gives a member
   carrying the bit a **plain** move. So on 765, `1/7` and `1/8` each
   take their own `ATTACK_TO` and their own 54-waypoint path.
2. **The group's mirror.** `Unit::fight@005fd4d0:724` turns through
   `Unit::set_angle@00605400`. A turn of 90° or more there toggles
   `unit_masks ^ 2`, and when the unit is its group's leader it toggles
   `GroupData::facing` (§8.2, `docs/GROUPS.md` §6.3). This crate wrote
   the heading bare, so group 64 kept `facing 0` where run110 flips it to
   1 on 617. The march on 765 then laid `1/8`'s slot out mirrored:
   `off (360, 168)` against the dump's `(168, 360)`.
3. **The attack-move's look**, `Unit::do_attack_to@005f2320` (§7.4),
   which this crate had never implemented. It runs one frame in fifteen,
   phased by `o`, while the head is still this order. An armed unit that
   is not supply calls `find_melee_target(−1, NULL, 0, 1, 0)`.
   `Object::find_nearby_target@00648da0`'s add arm then stacks the find
   `QUEUE_FIRST` under an `ATTACK_TO`, `mandatory` 0. A follower takes its
   captain's `ATTACK` target instead (`005ff9c0:32-91`). One gate is read
   off the listing (`005f23ca`–`005f243f`): an AI-driven unit whose army
   is hurrying (`ArmyData +0x2c hurry`) skips the look when it is more
   than 6 by `vector_dist` from the army's muster cell. On 773, `(7 +
   773) % 15 == 0`, and `1/7` finds `0/8`.
4. **The reloading stand**, `Unit::fight@005fd4d0:100-127`. A recharging
   unit returns, and **it does not turn**. On a fresh order (`new_ord`)
   whose target guy 0 is not aimed at (`GuyData +0x8e ox`, `+0x9f whom`,
   which `Unit::set_attack@005fce70` writes on every strike), and whose
   guy 0 is not on a slot below 4, it first asks for
   `Unit::set_anim(CHAR_DEFAULT, 1, 1)`. The trace names that draw
   `5dac7a` under `Unit::fight+0x169`, and it is the word. The first
   reading had the unit turn toward its target and return. That dated
   from the order list's first landing and was never diffed.
   **"Its target" is the order's** (item 4779, `docs/RECGAME.md`
   §13.3): `:111`–`:121` read the attack order's data (vslot `+0xcc`),
   `+0x8` (`o`) against `+0x8e` and `+0xc` (`whom`) against `+0x9f`.
   This crate tested `combat.target`, the step's copy, which a retarget
   that rewrote the order leaves behind; run1799's flak `1/109` (TI 283)
   on 4811 is the witness. *Diff-backed*:
   `row_93_s_flak_rolls_the_reload_idle_on_its_order_s_target_on_run1799_s_ranges`.

And a fifth link, the one that closed the rest of the map:
`Unit::work:283` runs `update_action` **unconditionally**, every frame
and before the dispatch, so `orders_x/y` and `dest_angle` are rewritten
whatever the order. With it, all nine `dest_angle` rows standing since
item 445 (618–652) close, the three birth `orders_x/y` rows on 611 close,
and so does `1/8`'s one-frame lag on 794.

### 22.3 The value diff

| block 765 | dump | before 530 | after |
|---|---|---|---|
| `1/7`, `1/8` order | `ATTACK_TO` | `GROUP_ATTACK_TO` | **`ATTACK_TO`** |
| `1/7`, `1/8` `stance` | 1 | 0 | **1** |
| `1/7`, `1/8` `unit_masks & 4` | 4 | 0 | **4** (since 617) |
| `1/8` pos | `1189, 8067` | `1179, 8056` | **`1189, 8067`** |
| `1/8` `orders_x, orders_y` | `38568, 13416` | `38760, 13224` | **`38568, 13416`** |
| `1/8` path | 54 entries from `(38544, 13407)` | 2, formation | **the dump's 54** |

On block 774, `1/7` holds `ATTACK` on `0/8` (`defensive 1`, `new_ord 1`)
above its `ATTACK_TO`, with `near_o 8` and `orders_x/y` on its own cell.
On 775 its heading is still `446169088`. All of these agree now. The map
fell from 88 keys to 46. The ones that stand are
`chapter_one_s_word_frame_is_widened_whole`'s families, and none of them
spends a draw in the capture.

### 22.4 Coverage

- **Diff-backed**, by run105 and run110 over the whole of chapter one:
  - the mark's two writers, and the squad walk, which marks all six
    hoplites on 617 on both sides;
  - `stance` as one byte, and the group's `facing` toggle on 617;
  - `do_attack_to`'s look on 773, its `QUEUE_FIRST`, and the attack under
    the march;
  - the reloading stand's idle roll on 774;
  - `update_action`'s every-frame rewrite, by the nine `dest_angle` rows.
  
  Each of the first four was made to fail once, and the unit tests are
  `a_hit_on_the_tail_marks_the_whole_squad_in_danger`,
  `an_attack_order_marks_both_squads_on_its_own_work`,
  `the_attack_move_looks_around_one_frame_in_fifteen` and
  `a_reloading_unit_asks_for_the_idle_and_does_not_turn`. Great Lakes
  holds at 11185 and East Indies at 9711, both unmoved.
- **Reading only**:
  - the hurry gate on the attack-move;
  - the follower arm of `find_melee_target`, and its entrenchment half,
    where the listing's `unit_masks & 0x2000000` stands in for
    [`combat::State::entrenched`];
  - the guy flag's 64-frame clear. It is diff-backed only as far as
    run110's `[610, 630)` shows it set.

### 22.5 What is not established

- **The build and gather orders' reuse test's place in `Unit::work`.** The
  original's is the one uid test at `:319`, below the caravan, explore and
  review blocks; this crate's sits at the head of `Sim::work`, above them.
  No row parts on it (parked 4802a; the countdown below it moved, item
  4802).
- ~~**`do_group_attack_to@005e74e0`'s own look.** Neither is
  implemented, and a marching army group still never looks.~~ Built by
  item 1012 (`docs/COMBAT.md` §66), on Great Lakes 4605 at Toughest.
- ~~`do_attack_to_pause`, the unarmed arm.~~ Built by item 569 (§24.9).
  ~~`find_melee_target`'s `flags`
  argument, from the type's vslots `+0x10c`/`+0x110`.~~ Built by item
  997 (`docs/COMBAT.md` §64). The naval refusal
  in the add arm. And `Unit::move_step`'s cavalry-archer write of the
  guy's aim.
- **The reload gate on an order with no target** (item 4779). The gate
  reads the order's `o`/`whom` whatever they hold; this crate's
  `AttackOrder::target` is `None` for a cleared target, and the gate
  then asks for nothing. What the original's words hold there is not
  read.
- **The guy's aim at stand-up.** The dump prints it, but the stand-up
  has no slot map yet, so a capture opened mid-fight starts every guy
  un-aimed.
- ~~`unit_masks & 2`, `Unit::set_angle`'s own mirror bit, is not carried.
  Only the group half of that write is.~~ Carried since item 711
  (`sim::Movement::mirror`, `docs/GROUPS.md` §25).
- The army group's `speed`/`new_speed`, 0 against 25 from 616. That is
  `Group::add`'s `compute_speed` for a group with an id. It spends no
  draw here.
- `Unit::work@0060d180`'s uid test on an attack (built by item 4662,
  `docs/RECGAME.md` §14.4) marks the object now holding `(whom, ox)`
  and clears a stale current attack to `(−1, −1, uid)`. ~~Its `STRAFE`
  arm (`0x10`, vslot `+0x88`)~~ — built by item 5004 (`docs/RECGAME.md`
  §19.6: `ox`/`whom` −1, `uid` kept, `returning` set, no return). The
  trade route's arm after it, and a mandatory order's search on a cleared
  pair, are not built.
- ~~**The uid test's non-attack arm is not built** (item 5073, parked 5073a):
  an action that `is_targeted` (vslot `+0x20`) and is not `is_attack`
  (`+0x18`) takes `LAB_0060d948` on a mismatch: `repath`, then
  `kill_current_order(0)`, then return.~~ Its `GUARD` arm is built by item
  5075 (`Sim::work`, killer
  `reused_target_tests::a_guard_on_a_reused_number_drops_its_attack_to_and_itself`):
  neither `GuardOrder` nor `TargetOrder` overrides `is_attack` in the PDB,
  and row 81's army 2 on run2059 drops `[ATTACK_TO, GUARD 1/18]` on 23014 as
  theirs does. The arm is not gated on the current order, unlike the attack's.
  ~~`FOLLOW`, `REPAIR`, `GARRISON` and `CAST` are not read, and they are not built.~~
  **`FOLLOW` and `CAST` take it** (item 5088, killer
  `reused_target_tests::a_follow_or_a_cast_on_a_reused_number_drops_its_attack_to_and_itself`),
  read off the PE: the constructors install `UnitOrder` vtables `0xb49a40`
  (`FollowOrder@00486cb0`, `486d4d`) and `0xb4976c` (`CastOrder@00486390`,
  `48642d`), whose `+0x20` is the folded `return 1` (`0x41e0e0`, through
  thunks `486c2e` and `47ef96`), `+0x18` is `xor eax, eax` (`0x41bff0`),
  `+0x10` answers 0xb and 0xe, and `+0x3c` is
  `TargetOrder::get_target_order@0047ff40`. A ground cast (`ox` −1) fails
  `:301`'s `-1 < ox` and is not tested. `REPAIR` and `GARRISON` reach the
  same label through this crate's head-of-`work` reuse test (5062's B 3.2,
  3.3 read them agreeing). *One reading* (the PE's bytes): no capture on
  file parts on a follow's or a cast's reused number.

## 23. A human's fishing boat deploys itself, above `ai off` (item 543, 2026-09-22)

Golden chapter five's word stood at **664** (`docs/COMBAT.md` §50.4). On
664 the original spends `Guy::set_anim+0x97a < Guy::inc_time+0x271`, 28
draws against 27, and block 665's only rows are the fisher `0/7`'s: its
orders gone, the packed bit cleared, `mylos` 4 → 6. On its birth block,
621, the original gives it two orders and this crate none (§49.5 there).
**The cast is an order**, the deploy of §6.9, so it is written here. It is
the gather system's deploy, not its economy, and the economy it opens
onto (`calc_gather`, `crate::rares`, `calc_rare`) was already modelled
and run54/run58-backed for the computer's boats.

**The hypothesis, and what would have killed it.** "The missing birth
`CASTORDER` is the cause." Killed if the original's fisher reached 664's
animation end by idling without the cast, or if the cast's length did not
account for 621 → 664. Neither: the draw on 664 is the unpack ending, and
the length is exact (below).

### 23.1 What the dump prints

`0/7` on block 621 prints `idle 1`, `unit_masks 524288` (`0x80000`,
packed, from `Unit::init:376`), `rare 6`, `good_obj 67`, and the order
list `CASTORDER` (`spell 658` = `0x292`, the Fishermen's unpack, `uid
65535`, untargeted) then `MOVEORDER` to (11736, 35352), `angle
−541917184`. The print order is the reverse of the run order
(`docs/MERCHANT.md` §3.1), so it runs `[MOVE_TO, CAST]`. Then:

| blocks | `0/7` |
|---|---|
| 622–624 | walking, `unit_masks` 524298 |
| 625 | at (11736, 35352), `spell_time 0` |
| 626–664 | `spell_time` 1 … 39 |
| 665 | no orders, `spell_time 0`, `unit_masks 10`, `mylos 6` |

Four frames of walk and forty of cast, which is the Fishermen `Deploy`'s
`JOB_TIME` of 40 in `craftrules.xml`, the same forty run58's AI boat
spends (§6.9). `mylos` 4 → 6 is the packed clamp lifting
(`crate::vision`, run58's frame 4989). The draw on 664 is the deploy's
animation ending.

### 23.2 Who issues it: `Unit::think@005f6e40:163`–`199`

Not `think_fish`. That sits in the tail, below the computer block's exit
at `:206`–`264`, which a human's unit without `unit_masks & 0x40000`
never passes when `ai off` is on (`docs/INPUT.md` §11). The order comes
from the arm between `think_caravan` and that block:

```text
if is_rare_collector(this) && (leader_flags & 4) && (unit_masks & 0x80000):
    if idle != 1 && ((o + frame) & 31) != 0: skip
    if (unit_masks & 0x100) == 0 || is_merchant(this):
        if do_gather(this, rates, 0, 0, 1, 1, -1, -1):
            if unpack_merchant(this, 4): return
            (console's own unit, idle == 1: a message and S_INVALID_ORDER)
        idle += 1
```

`leader_flags & 4` is **human** (`docs/MERCHANT.md` §4). So a human's
packed merchant or fishing boat deploys itself where it can. A
computer's never enters this arm; its boats deploy through `think_fish`
and its merchants through `think_merchant`. `Unit::do_gather@005fce20` is
`UnitData::calc_gather` with `param_7`/`param_8` set and a write of
`unit_masks & 0x20` from its answer. That is [`Sim::calc_gather`], the
form `think_fish`'s head already asks. `unpack_merchant(4)` is
`crate::merchant` §3's, at ring 4 (81 tiles) where `think_merchant` asks
ring 3. For the fisher it answers the tile two west and two north of the
one it stands on, and the move is to that tile's snapped centre.

`Sim::think` carries the arm in the original's place, and the rest was
already in the crate: `unpack_merchant`, `do_cast`'s rare-collector
re-seat, `cast_unpack`, and the packed clamp.

### 23.3 What moved

| | before | after |
|---|---|---|
| golden chapter five, **word** / sequence | 664 | **739** |
| values | 665 | 740 |
| rows at or under the word, standing families aside | 13, all `0/7`'s | **0** |
| rows on the word's blocks | `0/7 mylos`, `0/7 packed` | **none** |

**The value diff on the frame it moved.** Block 621: `0/7`'s
`orders_x/y` (11736, 35352), `dest_angle −541917184` and two orders, on
both sides. Block 625: the arrival at (11736, 35352). Block 665: no
orders, `packed` clear, `mylos 6`, on both sides. The leader's food and
wealth rows, which part from 673 without the arm (the deployed boat's
pay), agree through the word.

The widening (`chapter_five_s_word_frame_is_widened_whole`) was made to
fail once with the arm switched off. The word fell to 664, all fifteen of
the fisher's rows came back, and so did the leader rows from 673. The unit
tests `a_human_s_packed_boat_on_its_fish_walks_and_casts_with_ai_off` and
`a_human_s_packed_boat_with_no_fish_bumps_its_idle` fail the same way.

**The new word, 739.** This crate spends `Guy::set_anim+0x97a <
Guy::inc_time+0x1ed`, an attack running out, and the original spends none
(7 draws against 6). No dumped record parts on 739 or 740. This crate's
`1/6` is in `CHAR_ATTACK3` (`anim 13`) with `end_time 3`, where every
swing before it played `CHAR_ATTACK2` (`anim 12`) for forty frames. The
first row is `1/6 ammo[0]`, which the dump holds alone on 742. That is
737 + 5, the first release of a full-length swing (`docs/COMBAT.md`
§50.1). **Hypothesis only**: the variant roll gave this crate's Trireme
an `ATTACK3` slot that is three frames long here, and the original a
full-length swing. GUYS=2 does not print the original's slot.

### 23.4 What is not established

- **`unit_masks & 0x100`**, "ordered recently" (`docs/MERCHANT.md` §7).
  This crate does not keep it, so a boat is always taken as not recently
  ordered. A human who has just moved a packed boat by hand would skip the
  arm in the original and not here. No capture issues a human move to a
  boat.
- **The arm's `idle += 1`** when nothing deploys. It is the listing's, and
  it is modelled, but run127's fisher deploys on its first idle frame, so
  no capture has exercised this path.
- ~~**A human's merchant.** The same arm with `is_merchant`, and the
  merchant's own `cast_unpack` arm (the four-tile footprint, `0x2000000`)
  is still a SEAM (`crate::transport`). No capture has a human merchant.~~
  **run492 has one** (item 1268, `docs/GOLDEN.md` §54): who=0's Merchant
  `0/6`, added packed three tiles from a Dye, takes `[MOVE_TO, CAST 656]`
  on its birth frame, walks to 613, casts to 761 and stands on its corner
  (7296, 30912); every field of it agrees on every block, and the Dye's bit
  is lit on the leader from 768. The footprint arm was built by item 629
  (`docs/MERCHANT.md` §3.2).
- **`leader_flags & 4` is taken as `nation.human`.** An AI-driven human
  (`& 8`) and auto-manage are not distinguished, as elsewhere
  (`crate::scout`'s `ai_driven`).

### 23.5 Coverage

- **Diff-backed** by run127: the arm's reach for a human's packed boat
  under `ai off` on its birth frame; `unpack_merchant(4)`'s spot, move
  point and angle; the `[MOVE_TO, CAST]` order; the forty-frame deploy;
  `packed` and `mylos` on 665; and the deployed boat's pay in the leader
  rows from 673.
- **Reading only**: the cadence's one-in-thirty-two branch; the
  `0x100`/`is_merchant` conjunct; and `idle += 1`.

## 24. An army's wagon is escorted: `GUARD`, built (item 567, 2026-09-23)

Golden chapter four's word was 1277 (`docs/GOLDEN.md` §8, run133). On that
block the original's hoplite squad `1/6..1/8` holds a `GUARDORDER` on its
Supply Wagon `1/10` over an `ATTACKTOORDER` to a point beside it. This
crate's squad kept the `AttackTo` it had marched under since 1021. `GUARD`
was on §1.7's list of kinds this crate cannot spell. It is built now, and
the word ~~is **1416**~~ went to 1416. Item 569 took it to **1500**, the
capture's end, which closes chapter four: the wagon's own two seams
(§24.9, `docs/PATHFINDER.md` §25).

### 24.1 What the dump said, before any reading

- **The switch is on 1277 itself**, all three figures in one block. The
  squad's earlier changes are on 765 and 1021, so all three are 256 frames
  apart: the army's cadence (`docs/ARMY.md` §5).
- **The target is the wagon**: `ox 10 whom 1 uid 16`, in the squad's own
  group (`group 64`). On the same block the wagon's own order becomes an
  `ATTACKTOORDER` on the army's target (38664, 13320), the squad's old
  destination, and that half already agreed in this crate.
- `dx`/`dy` are (0, 264), (144, 264) and (−144, 264): one rank of three,
  behind a reserved rank. `guard_x`/`guard_y` equal the `ATTACKTO`'s
  point. `timer` is 419, 389, 419: 30 × 14 − 1 and 30 × 13 − 1, a leg
  already stepped once.

The candidates the brief named, each killed by the disk: a dead or
departed target (the old order is on a point, nothing dies);
invalidation under the border or bleed rules (it would switch each figure
on its own grid, not three in one block); an expired timer (the old one is
0). The fourth, "a wagon rule recalls the squad", is right in outline and
wrong in owner: it is the army's rule.

### 24.2 The chain

`Army::process` → `Army::do_forming`/`march_to_target` →
`Group::action_siege_attack_to@0070d830` (`docs/GROUPS.md` §9). An AI
army with no siege takes its **first supply wagon** as the sub-group and
the anchor, sends it on with `ATTACK_TO`, and gives the rest
**`Group::action_guard(anchor, who, QUEUE_NEW, 1)@006fcd30`**. This crate
stopped at that call. The guard runs through `Unit::add_guard_order@005e3e40`
and then, in the same frame's unit loop, `Unit::do_guard@005e5c70`.

### 24.3 `Group::action_guard`, for a unit target

- `action_begin`, the scenario filter, and `GroupData::form = −1`
  (`+0x10`).
- **The target becomes its squad's captain.** Vslot `+0x18` on an object
  is `return 1` for a unit (COMDAT-folded onto `Buffer::is_pending_load`)
  and 0 for a building. A unit takes `get_captain` (`+0xe4`). A building
  gives every member `add_guard_order(o, who, −1, −1)` instead.
- **The escort** is a stack group of the members that are active, on the
  map, not a plane (`+0xc0`), and of the target's domain. A helicopter
  (`unit_flags & 0x20`) is admitted anyway, and so is a sea transport
  (`& 0x10`) beside a land target. The call's last argument drops siege
  (`ptype +0x10c`), and the target itself is left out. A human leader
  also sweeps its other units already guarding the target into the
  escort, **ahead of the members**: every captain by object number, on
  the slot's bit and the domain alone (built by item 5583,
  `docs/RECGAME.md` §231).
- **A guard cycle is broken** on patch versions above 3: if the target
  holds a `GUARD` on any member, its orders are cleared.
- **The layout is `compute_form` at the target**: formation
  `leader_flags >> 2 & 1` (0 for an AI), width `0x32`, `set_angle` 1 with
  angle 0, and the guard flag, which injects the phantom artillery rank
  (`docs/GROUPS.md` §6.4) and suppresses the reverse negation. Each
  member's `Form +0x914/+0xb14` (`off_x/off_y`, unquantised) is its guard
  `dx/dy`: rewritten in place on a `GUARD` it already holds on this
  target (`update_guard_order@005e3220`), else a fresh
  `add_guard_order(target, who, dx, dy, queue)`.

`add_guard_order` is the generic `QUEUE_NEW` clear. It zeroes `UnitData
+0xc0`, which is the path stack's `length`, and clears `unit_masks &
0x4000000`, ~~which this crate does not carry~~ which is `explore_queued`
here, cleared by `Sim::close_orders`. It then records the target,
the post at the target's position, `idle = retry = 0` and the action bit.

### 24.4 `Unit::do_guard`, one frame

In order: a target whose slot is free → idle stand and kill. `retry` > 0
counts down and returns. Beside a target that is not moving
(`is_active && is_on_map && is_moving`), `(o + frame + 8) % 16 == 0`
looks for a fight and `(o + frame) % 16 == 0` counts `idle`, each
returning. Then **the post**, from the listing's fastcall pairs
(`5e6022`–`5e6061`; the decompile prints `unaff_EDI/ESI`):

    gx = tx + sinx(a, dy) + cosx(a, dx)      a = the target's heading
    gy = ty − cosx(a, dy) + sinx(a, dx)      dx negated if its unit_masks & 2

The result is snapped to its 48-unit cell centre. An `invalid_loc` cell
searches `find_nearby_spot` around it (`0xc0`–`0x180` step `0x60`), then
around the target (`|d|` to `|d| + 0x180`), then falls back to the unit's
own position. A sea transport off water skips the search. The **facing**
is the target's heading when it moves, else `find_angle(post − target)`
(`5e626f`). A guard beside a still target faces **outward**. An AI-driven
siege engine, wagon or hero faces the target's heading either way.

Off the post's cell: `idle = 0`, and `add_move_facing_order(post,
facing, ATTACK_TO, QUEUE_FIRST, action 0)`. The leg's **`timer` is 0x1e ×
max(1, Manhattan distance in world cells)**, the cells being
`div_3_table[v >> 8]`, 768 units. Then `do_move` **this frame**. If the
leg ended at once and the head is `GUARD` again: idle stand and
`retry = Random::get % 3 + 6`, the one draw (`Unit::do_guard+0x8fb`). On
the post: turn to the facing if the target is still, `idle += 1`, the
packer's unpack after `0x1e`/`0x46`, and the idle stand.

### 24.5 The review's sixty-four-frame arm

`Unit::work`'s sixteen-frame review (`0060d4a0`) has a `GUARD` branch of
its own. If the action is a `GUARD` and `(frame + o) % 64 == 0`, it
`repath`s and jumps to the head re-read. The leg goes, and `do_guard`
issues a fresh one that frame.

### 24.6 What it moved

The word went **1277 → 1416**. The value diff on 1277, the squad's
order against the original's:

| figure | kind, `dx/dy` | ours: post, `timer` | the original's |
|---|---|---|---|
| `1/6` | `GUARD` on `1/10` over `ATTACK_TO`, (0, 264): **agree** | (8184, 31560), 419 | (8376, 32136), 419 |
| `1/7` | the same, (144, 264): **agree** | (8184, 31704), 419 | (8520, 32232), 389 |
| `1/8` | the same, (−144, 264): **agree** | (8136, 31416), 389 | (8280, 32040), 419 |

The post is the wagon's position plus the offset, and **this crate's wagon
is 700 units from the original's on 1277**. It has stood apart since 1102
(its birth path, parked since item 552). Given the original's own wagon
(block 1276: (8211, 32341), heading 535429120), the model gives all three
posts, the angle and all three timers exactly
(`a_guard_off_its_post_walks_to_it_on_a_timed_leg_the_same_frame`). No
`guard.dx`, `dy`, `idle` or `retry`, `order:kind`, `length` or `action`
row parts anywhere under 1416.

**The bleed and the shelter now agree on every block of run133**,
601–1500. Item 552's first bleed row, `1/7 attrition` on 1338, came from
this crate's squad marching off owned ground. The escort keeps it beside
its wagon, as the original's is kept.

**1416** is +1, 32 draws against 31. The original's wagon holds `pause
15` on block 1416, ~~a collision wait~~ with the escort at its heels, and on
the next frame spends three `do_move+0x11cf` stands (three guys). This
crate's wagon holds 0 and spends none, and the gaia bird `9/6` spends five
bird coins where the original spends one. ~~No mechanism is named.~~ The
pause is `do_attack_to_pause`'s, not a collision's (§24.9), and the bird's
coins were downstream of the missing stands: with the stands spent, the
coins agree draw for draw.

### 24.7 What is not established

- ~~**The wagon's own walk**~~, which §24.6 left 700 units apart: it was
  `find_wpath`'s `is_supply` arm (`docs/PATHFINDER.md` §25).
- **The building-target arm** of `action_guard` and `do_guard`
  (`attack_dist ≤ 0x600`, the captain's one-unit `move_near`). Nothing
  here guards a building, and the arm returns.
- ~~**`QUEUE_FIRST`'s insert dance** in `action_guard`, taken as `QUEUE_NEW`.~~ Built
  (item 5665, `docs/RECGAME.md` §267).
- ~~**The human leader's sweep** over the player's other guards.~~ Built,
  and held by row 2026 (item 5583, `docs/RECGAME.md` §231).
- **`Group::sort` inside `Form::compute`** on the stack group. A no-op on a
  list `group_add` has just built captain-first, and not run.
- ~~**The target's `unit_masks & 2`** mirror of `dx`. Not carried: run133's
  wagon has the bit clear.~~ Built by item 711: run196's Despot carries
  it on 15095 (`docs/GROUPS.md` §25).
- **The idle-target engagement**, `find_melee_target(−1, 0, 0, 1, 0)`. It
  is stood in for by `find_melee_target`'s idle radius and a
  `QUEUE_FIRST` attack. The original's own guard range
  (`unit_guard_respond_range` of the post) is not read. Run133's wagon
  is always moving, so the arm is never reached.
- ~~**The packer's unpack** on the post.~~ Built by item 1608: the coverage
  pair's Advanced Machine Gun `1/74` casts on 2868 at `idle 30` (`docs/AI.md` §170).

### 24.8 Coverage

- **Diff-backed** by run133 (`chapter_four_s_word_frame_is_widened_whole`,
  every block): the frame and the cadence; the target and its captain;
  the escort's membership; the offsets from `compute_form` with the guard
  flag; the order stack `[ATTACK_TO leg, GUARD]` and its flags; `idle` and
  `retry` at 0 through 1416; `1/6`'s timer. The arithmetic of the post and
  timer is backed by the original's own numbers in the unit test above,
  and live on the capture once the wagon agrees.
- **Reading only**: the review's sixty-four-frame arm; the cycle break;
  the `retry` roll; the on-post turn and `idle` count beside a still
  target; the `invalid_loc` fallbacks; and everything in §24.7.

### 24.9 The wagon waits for its escort: `do_attack_to_pause` (item 569)

After §24 the word was 1416. On that block the original's wagon holds
`pause 15` and ours 0. Every position on the block agrees, so this is a
decision on the same input. No draw marks where the pause is written, so
the write is a constant. The one writer of `MoveOrder +0x18 = 0xf` in
the export is `Unit::do_attack_to_pause@005f22a0` (`5f2303`). §7.4
already named it as `do_attack_to`'s unarmed arm, and this crate carried
it as a seam.

**The gate**, `do_attack_to@005f2320`: once `do_move` has run, if the
head is still this order (the same object: AI §135) and `(o + frame) % 15 == 0`, an armed unit whose
raw `is_supply` (`unit_flags2 & 0x40`) is clear looks for a fight (§22).
Every other unit takes `do_attack_to_pause`. The wagon, `o` 10, is on
that phase on frame 1415, and block 1416 carries the pause.

**`do_attack_to_pause`**: the unit's group (`+0x80`) must hold it,
active: `GroupData::member(o, who, 1)@0070f8f0`. Then
`Group::is_attacking_near(x, y)@00710e40` at the unit's position sets
`pause = 15`. The decompile prints `unaff_EDI/ESI` for the `vector_dist`
pair and for the order type, so this was read from the listing,
`710e40`–`711061`:

    normalize()
    for each member: active, on the map, is_captain, type attack ≠ 0,
                     not is_supply (& 0x40), not is_hero (& 0x20):
        if vector_dist(|x − ux|, |y − uy|) <= 0x600:
            near += 1
            t = order_type()            # the head's type
            if !is_move(t) && t ≠ 0 && t ≠ GUARD: attacking += 1
    return near ≠ 0 && attacking >= near / 2

`is_move@0046f050` is 1–4, `0x12`, `0x13` and `0x15`, and it leaves
`ecx` holding the type, which is what the two tests after it read.
**One armed captain near and none fighting is a yes**, because `1 / 2`
is 0. Two near and neither fighting is a no. So a wagon with a single
escort squad's captain inside `0x600` waits fifteen frames on every
phase. On 1415 the escort's captain `1/6` is at its heels.

**The stand**, `do_move@005f7b30:734`–`741`: while `pause` counts down,
a unit whose order type is `ATTACK_TO` or `GROUP_ATTACK_TO` and whose
type's attack is 0 is given `set_anim(CHAR_DEFAULT, 0, 1)`
(`5f8cfa`, pushes 1, 0, 0). That is one `Guy::set_anim+0x97a` draw per
figure per frame, `SITE_PAUSE_STAND`. These are the original's three
draws on 1416.

**Named on both sides.** The trace printed the stand bare as `5dac7a`,
and this crate spent it unmarked (`unit 1/10`), so a site sequence could
not compare them. `do_guard`'s three stands had the same problem (`unit
1/7` against `5dac7a` on 1464). Their return addresses are `5e6464`
(`+0x7f4`, the idle on the post), `5e6550` (`+0x8e0`, before the `retry`
roll) and `5e6596` (`+0x926`, a dead target's). All four are in
`rondata::trace`'s chain table and marked in the simulation.

**What it moved**: with `docs/PATHFINDER.md` §25, **1416 → 1500**, the
trace's end. The draw count, the site sequence and every dumped value
agree on every block of run133. The value diff on 1416: the wagon at
(9610, 29508) with `pause` 15, and on 1417 at the same point with 14,
on both sides. Before, this crate's wagon stepped on to (9625, 29489).

**Not established.** The `QUEUE_FIRST` attack a nearby captain's fight
would raise. No captain fights in run133, so `attacking` is never
non-zero here, and the `≥ near / 2` side is backed only by the unit test
`an_unarmed_attack_mover_waits_on_its_phase_for_a_captain_at_its_heels`.
`GroupData::member`'s flag test (`objects +0x8 & 1`) is taken as
`alive()`. ~~The packer's arm on the post (`idle ≥ 0x1e`/`0x46` with
`unit_masks & 0x80000` → `add_cast_order(0x28c)`, `5e63df`–`5e6449`) is
read and not built. Hoplites never take it.~~ Built by item 1608
(`docs/AI.md` §170).

**Coverage.** Diff-backed by `chapter_four_s_word_frame_is_widened_whole`,
which fails with the pause write reverted (`1416 1/10 order:move.pause`
returns), and by `chapter_four_holds_to_the_golden_word`, whose
sequence parts at 1416 and then 1464 without the site names.
Listing-backed: `is_attacking_near`'s arithmetic and the four sites.

## 25. A dock's warship keeps off the dock's water, and joins the navy (item 579, 2026-09-23)

East Indies' long word was **10232**. Ours spent 33 draws against the
original's 34, and the original's extra draw was `Unit::do_move+0xe84`.
576 read the rows as "`1/32` is born elsewhere on 10187". No mechanism
was named.

### 25.1 The birth, walked back

run99 (`docs/RUNS.md`) prints the whole birth. `1/32` is **Trireme type
340** (`attack 200`, `domain` sea, `block_radius 336`). Dock `1/2010`,
at (44160, 41856), trains it on sim-frame 10186 on both sides. Its queue
agrees on every block (576's fix), and `births.py` finds no other object
near. The ring from `Unit::come_out` (`docs/CITIES.md` §11) is **1008**
on both sides, measured from the snapped centre (44184, 41880):

- the original: due **east**, (45192, 41880);
- this crate: due **south**, (44184, 42888).

The original's `angle` on the birth block is still `Unit::init`'s
`0x55555555`. So the gather-point block did not turn the bearing. No unit
stands within fourteen tiles of the ring. The first block any input of
the ship parts on is the birth itself, and the leader record, which
run99 does not print, decides only *what* is trained. The item's
journal writes out the five readings and what would kill each.

### 25.2 Two refusals the original makes and this crate did not

**`find_nearby_spot@0061de70`'s warship clause.** When the type's
`domain` (`+0x218`) is 1 **and** its `attack` (`+0x1e8`, named in the
type record) is non-zero, or it strictly `is(AIRCRAFTCARRIER, 1)`
(`0x15f`), an ocean candidate is also refused on `mask & 0x2400` (the
test at `61e3a1`). `0x2400` is `BAD_PATH` plus `0x400`, the bit
`World::set_coastal` writes. **`UnitData::invalid_loc@00607c30`** makes
the same test on the same predicate and answers **3**, before any flag
is read. Both were stated seams. `Sim::is_warship` is now the one
predicate, and `orders::WARSHIP_REFUSES` is the pair of bits.

**`BuildType::mask_me@006312a0`'s `is(DOCK)` arm** runs after the
footprint walk. For every tile of the footprint grown by **three** on
every side (`[corner − 3, corner + size + 3)`) whose surface is ocean,
it calls `World::set_bad_path`, which sets the bit on mask and clears it
on unmask. An unmask then calls `Docks::remask_docks@00740c90`, which
lays every other live dock's margin again. This crate had only the
blocked footprint's own eight-neighbour halo (`Sim::mask_dock_water`).

With the clause alone, `1/32` came out on the ring's third bearing,
(44568, 42792), a plain ocean tile inside the margin. With the margin as
well, the first candidate of the sweep that clears it is due east, the
original's point.

### 25.3 The navy, and the draw

`create_units@006c40a0:823` seeds a navy in its warship arm. The listing
is `6c5a52`–`6c5aa3`. The arm reads the dock's sea from the **tiles** of
its footprint (`WallData::tile_corner`, `x` outer and `y` inner). The
first ocean tile of a column answers `get_tregion` with the coastal
`region2`, and a sea region ends the walk. Around that tile's centre it
asks two things:

- `Armies::find_army(who, x, y, −1, ·, −1)`, any army of mine in the
  point's region;
- `ObjectsData::find_city(x, y, SEARCH_FRIENDLY, who, ·, 0, FILTER_ALL)`,
  the nearest city of mine anywhere. The flag word is 0. The fifth
  argument is whatever `ecx` held after `find_army` returned, and
  `find_city` never reads it.

With no army and a city, `Armies::init_navy` is `init_army` plus
`navy = 1` and `reg = the sea`. This crate walked the region grid from
the centre cell (576's parked 582) and never seeded the navy.
`Armies::find_army` now also reads `get_tregion` with the refinement, as
the original's first call does. A ship on a coastal cell's ocean tile is
in the sea.

So `1/32` joins the navy on 10187 (group 68 here, 66 there: a
numbering). On 10232 the navy's first tick orders it to the muster, cell
(56, 42) as in run26. Its straight line runs through its own dock's
margin, `invalid_loc` refuses it, and the original pays the grid draw
`Unit::do_move+0xe84` and gives up. On 10233 the ship has no order and
`idle 0`. **That was the word.**

### 25.4 What it moved

**East Indies' word, 10232 → 10398.** The old word's block, 10233, has
no row. The new word's block is 10399, run99's last:

- ours 4 draws against 5, parting at index 0, where the original spends
  `Guy::set_anim+0x97a < Unit::do_idle+0x7d` first;
- the Bark `1/34` is trained on 10323 and walks to the navy. From its
  first step on 10325 it is a few units behind the original's
  (`avg_speed` 5 against 10). It arrives on 10398, still moving here
  and idle there. The seated Scholar `1/24` changes animation on the
  original's side alone.

The floor under the word is 242 keys. Item 579 took five (`1/32`'s
position) and added 28: `1/33`'s seated birth record and `1/34`'s walk.

### 25.5 What this has *not* established

- ~~**`1/34`'s first step.** `avg_speed` is 5 against 10 on 10325, and
  its path is 11 legs against 10 on 10327. It may be the Bark's own
  birth or the navy's group move. This is the next item's frame.~~
  Neither: `do_move`'s waypoint probe raised the one-shot half step, and
  the original never scans for a ship there (`docs/COLLISION.md` §13).
- **The aircraft-carrier half** of the warship predicate is implemented
  strictly (`is(0x15f, 1)`, the graft) and no capture has a carrier.
- **`SEARCH_FRIENDLY` in the navy's `find_city`** is taken as own
  cities only, as the census's `census_find_city` does. Allies' cities
  are a seam.
- **`remask_docks`' candidate set** is read as live, started docks of
  every player. The original tests `flags & 1` on the build list, and
  an unstarted site is not distinguished here.
- **The margin's effect on the pathfinder**: `BAD_PATH` also moves a
  cell's `bad` count and the path cost (`docs/PATHFINDER.md` §5).
  Nothing in run99 parts on it.

### 25.6 Coverage

Diff-backed:

- `run99_s_word_frame_is_widened_whole`. It pins `1/32`'s birth point on
  10187 (no position row), the old word's block 10233 empty, and the
  new word's eight rows on 10399.
- `run54_s_24000_frames_are_where_the_second_map_s_word_now_parts` at
  10398.

Unit:

- `cities_tests::a_warship_keeps_off_its_dock_s_margin_and_a_fishing_boat_does_not`
  covers the margin's extent, the spot and the hazard for a warship,
  and neither for a boat without an attack. It was made to fail on
  purpose with `WARSHIP_REFUSES` set to 0.

Read from the listing: the `find_city` argument, `6c5a83`. Read from the
decompile only, and owed a blind second reading: `mask_me`'s dock arm,
`remask_docks`, and the footprint walk's order.

## 26. `ATTACK_GROUND`, built (item 621, 2026-09-23)

`Body::AttackGround` is the original's `AttackGroundOrder` (`OrderIndex`
23, a `UnitOrder` with no target base): `+0x4 att_x`, `+0x8 att_y`, `+0xc
accuracy` (the point is at sea, so the round takes no scatter), and `+0x10
attack_unit`. The dump prints all four, and the harness compares them as
`order:ground.*` (`rondata::diff::order`). `flags` is read **signed**,
because `UnitOrder::log_data` prints the byte that way and the fired bit
reads `-128`.

**Who issues it here.** Only `Unit::fight`'s siege arm, for an unpacked
siege packer in range of a unit. It is pushed `QUEUE_FIRST` with the fired
and action bits clear, at the target's own position, with `attack_unit 2`,
and `Unit::work` runs it on the same frame. A player's ground click
(`CommandPackage::process_attack_ground@009494a0`, `attack_unit 0`) is
carried since item 5499 (`docs/CLIENT_INPUT.md` §110.5).

**Its life** is `do_attack_ground`'s (§7.3, corrected there). It fires on
its first frame, so `attack_unit` becomes 1, and sets `flags |= 0x80` and
`recharging = recharge() + 1`. It holds while the reload runs. On the
ready frame it dies and re-enters `Unit::work`, so the attack beneath runs
in that frame. That attack either pushes the next ground order or, for a
target that has walked inside the minimum range, dies to `fight`'s
packer rule. That rule is new here as well (`docs/COMBAT.md` §57.3).

The reading, the diff and the coverage are `docs/COMBAT.md` §57.


## 27. The ground patrol, built (item 693, 2026-09-24)

`Body::Patrol` is the original's `GroupPatrolOrder` (`OrderIndex` 22,
`GroupPatrolOrder::get_type@00482d80`). It is a `PatrolOrder` and a
`GroupOrder`: `GroupPatrolOrder::GroupPatrolOrder@00481fe0` runs the base's
`PatrolOrder::PatrolOrder@00483720`, which builds the two empty
`SimpleArray<Coord>`s. **`PatrolOrder` is never constructed alone** (§5's
table, §7.7), so the census's `PatrolOrder` row is entered through this
base.

**What it holds**, as `GroupPatrolOrder::log_data@00482cf0` prints it. It
writes the label, then `PatrolOrder::log_data@004841f0`, then the
`GROUPORDER` row:

- `x_pos` and `y_pos`: two points each, as flat `SimpleArray` runs;
- `waypoint`: the point the current leg walks to;
- `oxx`/`whose`: the leader;
- `id`: `(group.id + frame × 10) × 100 + order_num`;
- `form_id`.

The harness compares every field as `order:patrol.*`. Each point is stored
on the 48-unit grid, `div_3_table[v >> 4] × 0x30 + 0x18`.

**Who issues it.** A player's patrol command:

1. `CommandManager::issue_patrol@00941800` (`docs/GOLDEN.md` §18) builds
   it.
2. `CommandPackage::process_patrol@00949380` hands it to
   `Group::action_patrol@007030c0` on the pushed group
   (`rondata::input::group_patrol` → `Sim::group_action_patrol`).
3. `action_patrol` takes the group's location as the first point and the
   click as the second.
4. It gives **every** orderable, not-busy member one order through
   `Unit::add_patrol_order@005e4560`, with the member's own index as
   `form_id`.

The AI never issues one: no AI class reaches `action_patrol`.

**Its life** is `Unit::do_patrol@005f1910` with the patrol at the head:

- **The leader** steps `waypoint` modulo two and calls
  `Group::action_move_to(point, QUEUE_FIRST, ATTACK_TO, action 0)`. So the
  leg is an attack-move with no action bit: `flags 1` in the dump.
- A group's `QUEUE_FIRST` goes through `set_up_insert`, halt,
  `QUEUE_NEW` and `finish_insert` (§8.2; `group_action_move_to`'s §17).
  `finish_insert`'s case `0x16` is `Group::redo_patrol_order@00706d90`:
  every member that is on the map, not a plane and not a missile gets the
  saved patrol again at `QUEUE_LAST`, with the leader's points, id, leader
  and **`form_id`**, and the leader's `waypoint` written in.
- **A follower** with its patrol at the head only calls
  `set_anim(CHAR_DEFAULT)`.
- A group of one is a group too: `process_group` forces the push, so a lone
  chariot leads itself, and its leg is a plain `ATTACKTOORDER`.
- **A unit in no group** (`+0x80 < 0`, asked first) steps its own `waypoint`
  and lays one `ATTACKTOORDER` at the head of its own list, whoever the
  patrol's leader is. No command makes one; a boarding does (`docs/RECGAME.md`
  §236).

**Diff-backed** (run184, `chapter_ten_s_word_frame_is_widened_whole`,
605–1249, every record both directions):

- the points, `waypoint`, leader and `form_id` of every patrol;
- the legs, both the chariot's `ATTACKTOORDER` and the squad's
  `GroupAttackToOrder`s and their degrade to plain moves;
- the one block each turn spends with the patrol alone at the head;
- the chariot's four turns and the squad's three.

The ids stand at the pushed group's `id` (parked 689).

The checksum's walk of the order, the same fields and the arrays' capacity, is diff-backed by run2876 on 2,501 to 2,751
(item 5546, `docs/RECGAME.md` §215.6), the leader's step and `redo_patrol_order`'s copy of `waypoint` with it.

**Resting on the reading alone, and not built** (each a named seam in
the code):

- ~~the arm for a unit in no group, which pushes its own bare `ATTACK_TO`;~~ built by item 5590 and diff-backed
  (`docs/RECGAME.md` §236): `cast_transport` moves a patroller's list onto a boat in no group;
- the tail's scramble, an Aircraft Carrier's (`is(0x15f)`) with a passenger: the seam `patrol_carrier_scramble`;
- ~~`action_patrol`'s air hand-off to `action_air_patrol`;~~ built by items 3911 and 3967 (`docs/GOLDEN.md`
  §158, §173): a plane leader or an alive plane member (`count(COUNT_DOMAIN, 4)`, vslot `+0xc0`) — a Helicopter
  is no plane and takes the land arm; its split of a mixed group by item 5559 (`docs/RECGAME.md` §220);
- ~~the `QUEUE_LAST` shift-click append that makes a third point (and
  `redo_patrol_order`'s copy of it);~~ built by item 5574 (`docs/RECGAME.md` §228), diff-backed;
- the off-map member's plain move;
- `is_busy`'s two spell-type questions and its entering-or-exiting arm.
  Here `is_busy` is a head `CastOrder`.

## 28. The follow, built (item 714, 2026-09-24)

`Body::Follow` is the original's `FollowOrder` (`OrderIndex` 11,
`FollowOrder::get_type@00486c20`). It is a `TargetOrder`:
`FollowOrder::FollowOrder@00486cb0` runs the base and then sets the
three fields of its own, which the PDB names `oxx`, `whose` and `uid2`, to
−1. `FollowOrder::log_data@00486ba0` writes the label and then
`TargetOrder::log_data`, so the dump prints `flags`, `ox`, `whom` and
`uid` and nothing of the three. The harness compares the target through
`ox/whom` as for the guard.

**Who issues it.** A player's follow command:

1. `CommandManager::issue_follow@00941e70` (`docs/GOLDEN.md` §20) builds
   it, 13 bytes behind the group.
2. `CommandPackage::process_follow@009479c0` hands `ox`, `whom` and
   `queued` to `Group::action_follow@006fd510` on the pushed group
   (`rondata::input::group_follow` → `Sim::group_action_follow`).
3. `action_follow` returns for a buildings group or a negative `ox` or
   `whom`, **makes its insert at `QUEUE_FIRST`**, sets the group's `form`
   to −1, and only then asks the leader `is_valid_unit`, `is_on_map` and
   not `is_plane` (vslots `+0x8`, `+0xbc`, `+0xc0`): a dead leader at the
   head still halts the group and gives its orders again (item 5680,
   `docs/RECGAME.md` §273).
4. Every member asked the same three, and not the leader's own
   `get_captain` (vslot `+0xe4`) of the same player, gets one
   `Unit::add_follow_order@005e3f60(ox, whom, queued)`. **There is no
   `is_ally` test.**

The AI never issues one: no AI class reaches `action_follow`.

**Its life** is `Unit::do_follow@005e65d0` with the follow at the head
(`005e65d0`–`005e6b7c`):

- **The kill.** A leader not active and on the map, and inside nothing,
  ends the order; so does one `UnitData::is_seen@00607a60(who, 0)`
  refuses, which answers 1 for the follower's own player.
- **The standoff.** `d = vector_dist` from the follower to the leader
  (`5e6847`). `k = los × 0x60` when the follower's `UnitData::speed@
  0060aae0` is the greater (`5e686b`), else `los × 0x300 / 5`, truncated
  toward zero (`5e6887`–`5e689b`). `k` doubles when the leader
  `is_moving` (vslot `+0xd8`, `5e68ab`). `s = clamp(los × 0x180 − k,
  0x180, 0x600)`, `los` the follower's (`UnitData::los@006100c0`).
- **Standing.** `d ≤ s + 0xc0`: `set_anim(CHAR_DEFAULT, 0, 1)` at
  `5e68f5` and return. That is the draw `SITE_FOLLOW_STAND`, `5dac7a` via
  `5e68fa`.
- **Trailing.** Farther: `find_angle` from the leader to the follower,
  `project` by `s`, `find_nearby_spot(0, −1, 0, 0x55555555,
  FILTER_NOT_ME)`. Failing that, the same from the point `s` behind the
  leader's heading (`+0x50` less `0x80000000`). Then a ring `s .. s +
  0xc0`, step `0x30`, on the leader's heading. Then the leader's own
  place. `add_move_facing_order(spot, the leader's heading, MOVE_TO, 0,
  QUEUE_FIRST, 0, …)`, then `update_order` and **`do_move` this frame**
  (`5e6b1c`–`5e6b29`). The leg has no action bit and no timer.

**Diff-backed** (run204, `chapter_twelve_s_word_frame_is_widened_whole`,
605–1150, every record both directions):

- one `FOLLOWORDER` a member, on the leader, with the action bit, and
  the pushed groups' ids;
- a faster follower's standoff clamped at `0x600`: the chariot's 24
  one-tile legs on the wagon's first walk, each issued past 1,728, its
  rest at d 1,612 and its trail after the turn;
- a slower follower's `k` doubled by a walking leader: the hoplites' first
  legs at d ≈ 790, against 1,575 standing;
- the stand's draw, on every block the four followers stand.

**Resting on the reading alone, and not built** (each a named seam in
the code):

- ~~the container swap at the head and its tail's swap back through
  `Unit::work` (vslot `+0x188`), with `oxx/whose/uid2`;~~ built by item
  4965 (`docs/RECGAME.md` §18.3, run1949's 2763), a unit host only;
- the swap onto a **building** host, where `get_inside` stops: ours'
  `FollowOrder::target` names a unit, so that follow is still killed
  (parked 4965a);
- ~~`action_follow`'s `QUEUE_FIRST` insert (`set_up_insert`,
  `action_halt`, `finish_insert`), taken as `QUEUE_NEW`~~ (built by item
  5665, `docs/RECGAME.md` §267), and the scenario's `ignore_orders` sweep;
- `is_seen`'s fog and stealth arms for another player's leader, carried
  as `target_is_seen`;
- the ring and the leader's-place fallbacks, which no capture reached.


## 29. The garrison command and the Eject, entered (item 718, 2026-09-24)

`Body::Garrison` is the original's `GarrisonOrder` (`OrderIndex` 26,
`GarrisonOrder::get_type@004847e0`): a `TargetOrder` and `search`.
`GarrisonOrder::log_data@004846f0` writes the label, then
`TargetOrder::log_data`, then `search`. The order, `do_garrison`,
`go_inside`, `come_out` and the deferred ejection were written from §5.7
and `docs/CITIES.md` §6 long before a player's command reached them.
Chapter thirteen (`docs/GOLDEN.md` §21, run208) is the first capture to
hold one, and it corrected four things.

**Who issues it.** A player's garrison command:

1. `CommandManager::issue_garrison@00941a70` builds it, 13 bytes behind
   the group.
2. `CommandPackage::process_garrison@00948760` hands `ox`, `whom` and
   `queued` to `Group::action_garrison@00700490` with `search` 0, when the
   building is alive (`rondata::input::group_garrison` →
   `Sim::group_action_garrison`).
3. `action_garrison` returns unless the building is the group's player's
   or a mutual ally's, active, with a garrison limit, and not an
   unassimilated city.
4. Every member that is active, on the map and not a plane, and **whose
   type `can_garrison` the building's**, gets
   `Unit::add_garrison_order@005e4080(b, whom, 0, QUEUE_NEW, 1)`. A member
   that cannot gets nothing.

The Eject: `CommandManager::issue_eject_all@00941ca0` on a group of
buildings, `CommandPackage::process_eject_all@00947fe0` →
`Group::action_eject_all@00710b40` (`group_eject_all` →
`Sim::action_eject_all`). With `who < 0` each building that holds a squad
and is no hangar gets `Object::eject_contents@0064cd20`, which defers:
`build_masks |= 0x4000`, and `Build::process_ejection@006201e0` takes one
squad a frame from the head.

**What run208 corrected.**

- **The door is cut on the review, not at the leg's end.**
  `Unit::check_target_path@005e22d0`, on `Unit::work`'s every-16-frames
  step phased by `o` (§2.3 step 5), has an arm for action type `0x1a`: a
  building target that is on the map and `Object::adjacent_to` the unit
  (vslot `+0x170`) is `repath`ed, which pops the leg. The head re-read
  then runs `do_garrison` in the same frame. run208's chariot is inside
  on 699 ~140 short of its leg's point, and the squad on 761 ~35 short,
  each on its phase.
- **The door is `adjacent_to`**: `attack_dist < 0x60`, edge to edge.
  This crate had a ring of tiles round the footprint.
- **`Unit::kill_garrison_order@005e2bd0` walks the captain's `o_down`
  chain**, repaths each unit whose action is a GARRISON and kills it
  once. The member that reached the door was not always the captain, and
  the others kept their walks inside.
- **`Unit::come_out@00617c10` keeps the unit's angles.**
  `set_new_location` moves only the position, and a member takes its
  captain's heading and facing (`docs/CITIES.md` §6.5.1's open question).
  The captain's `orders_x/y` and `dest_angle` are its new place on the
  block it leaves; a member's follow on its next `work`.

**Diff-backed** (run208, `chapter_thirteen_s_word_frame_is_widened_whole`,
605–1000, every record both directions):

- one `GARRISONORDER` a member, on the building, with the action bit and
  `search 0`, under its own plain leg to the 432 ring;
- the chariot's door on 699 and the squad's, whole, on 761, with every
  stack empty inside;
- the Eject: the chariot on 902, the squad on 903, their places and
  angles.

**Not carried, and pinned**: the squad's `group` on 903. `come_out` gives
a unit whose type's `+0x308` exceeds 1, leaving a building, a fresh group
(`Group::add`, `Groups::push_group(…, 1)`). run208's squad takes pool slot 3
behind the eject's own building group in slot 2. This crate pushes
neither (parked 689's family). Every trained AI squad on the long captures
takes that push.

**Resting on the reading alone, and not built** (each a named seam in
the code): `action_garrison`'s `QUEUE_FIRST` insert, its editor arm
(`Game::semaphore` bit `0xb`), a worker's `QUEUE_FIRST`, a packing type's
arms, `search`'s `find_garrison_build` from the command, and
`is_entering_or_exiting`; ~~`action_eject_all`'s `back_to_work` filter~~ (built,
`docs/CLIENT_INPUT.md` §131.3), ~~its
`eject_o`/`eject_who` arm~~ (built, `docs/CLIENT_INPUT.md` §152), and the two types that die when emptied;
`adjacent_to`'s sea arm.

## 30. The formation command, entered: no order of its own (item 723, 2026-09-25)

`docs/GOLDEN.md` §22 is the chapter and run210 the capture.
`CommandManager::issue_form@00941580` appends a `group` and a 13-byte
`form` (type `0x03`, `[form][rotate][queued]`, `docs/COMMANDS.md` §3).
`CommandPackage::process_form@00949d90` hands it to
`Group::action_form@00707220`.

**There is no `FormOrder` to enter.** `FormOrder::FormOrder@00485f20` has
one caller, `get_new_order@00730550`. That is reached from
`OrdersMemManager::get_obj`, and nothing asks `get_obj` for `CHANGE_FORM`.
It is also reached from the save loader and from `copy_order@0072f900`,
which copies an order that exists. So `CHANGE_FORM` (§3.3's `0x12`) is a
save-game class in this build, and `finish_insert`'s case `0x12` replays
an order that nothing makes. run210 holds no `FORMORDER` on any block.

**The action** (`Sim::group_action_form`, `crates/sim/src/groups/form.rs`):

- **The gates.** It returns early for a group that is off the map or holds
  buildings, or that is empty, leaderless or led by a plane.
- **With an explicit formation and `QUEUE_NEW` or `QUEUE_FIRST`:**
  1. The group's `form` is set to −1.
  2. `set_up_insert` copies the leader's action-bit orders aside.
  3. `action_halt(0)`.
  4. The function recurses: `QUEUE_NEW` when nothing was copied,
     `QUEUE_FIRST` when something was.
  5. `finish_insert` replays the copies.
- **The recursion** writes `unit +0xaa = form` on every member that is no
  plane, figures and citizens included. Then, at `QUEUE_NEW` or
  `QUEUE_LAST` only, it calls `action_move_to(get_loc_to, QUEUE_LAST,
  set_angle, angle, MOVE_TO, action 0, form −1, …)`.
- **With `rotate`**, the angle is set: the group's `o_angle` when the
  point is its own `(ox, oy)`, else the leader's heading, plus `rotate`.
  The insert dance is factored out of `group_action_move_to`'s
  `QUEUE_FIRST` unchanged (`Sim::group_set_up_insert`,
  `Sim::group_finish_insert`).

**Two fixes the widening named under it**, each with the value diff on
run210's own blocks:

- **`Groups::push_group@0070f9e0` keeps an equal group's slot and
  record.** It compares the pushed group with **the player's last pushed
  slot** by `Group::equals_group@00708000`: the same owner, the same
  members in the same order. `copy_group` runs only on a fresh slot from
  `get_open_slot`. This crate already numbered the slot that way
  (`pool_slot_for`), but it wrote a fresh `GroupState` over it on every
  push. So the right-click on 701 laid Envelop out from `o (−1, −1)` and
  no slot bytes. The original's `process_group, repeat` kept the standing
  layout's `(ox, oy)` (2424, 16248) and the leader's slot byte −0x20.
  Its bearing, 75° + 45° − 7°, reverses, so the layout **mirrors**:
  `order:move.facing` 1 against this crate's 0 on every member on 702,
  with every slot mirrored. The word moved 740 → 764.
- **`finish_insert`'s case `0x13` replays to `orig`.**
  `Unit::add_group_move_order@005e4710` stores the group's own point at
  `MoveOrder +0x44`/`+0x48` beside the member's slot. The replay takes it
  when non-negative, else `x`/`y`. This crate replayed the leader's slot
  (2760, 11976), where the original's anchor is (2976, 12000), and every
  Line slot on 742 was offset by (216, 24). `GroupMove::orig` carries it.
  The word moved 764 → 1150, closed.

**What the equal-group fix did elsewhere**, all in the non-scoring
formation mirror, parked 275's family. Both long words hold.

- **Gone**:
  - the scout `1/0`'s `facing` on 847 in ten golden widenings (767 and
    991 in chapters four and six-b) and in the two AI-on controls;
  - on the long captures, East Indies' `1/0` (run88's 101 rows) and the
    row in every Great Lakes widening from run136 to run211, run78's
    15800 and run94's 8002 among them. run94's `1/0` now parts nowhere in
    its window.
- **Moved earlier on Great Lakes, not closed**:
  - `1/0`'s mirror now parts on 6864 (run83), where run79's clean window
    carries 29 rows on 6910..6938, until its 6939 push takes a fresh
    slot;
  - run99's first rows move 8481 → 7969 for `1/0` and 9945 → 9815 for
    `1/29`, and `1/22` gains one on 7993.

Every scout push on who=1 before 6939 is the same forced one-member list
into slot 1, so the reuse is the original's rule. What the kept record
carries wrong is the rest of 275: `Unit::set_angle`'s toggle or the dying
order's hand-back, which a fresh record used to mask.

**Diff-backed** (run210, `chapter_fourteen_s_word_frame_is_widened_whole`,
605–1150, every record both directions):

- the byte on all nine members on 622 and 742;
- the standing re-form's plain moves to the Envelop slots round the
  leader, without the action bit, and their arrival 631–684;
- the right-click's mirrored Envelop `GroupMoveOrder`s on 702;
- the halt and replay in Line to `orig` on 742, under a new id, and the
  arrival 905–926.

**Not carried, and pinned**:
- the group move's `id` on 702 (701101 against this crate's 707501),
  because this crate numbers a pushed group `64 +` its seat (parked 689);
- each staged unit's birth `form`, the standing family.

**Resting on the reading alone, and not built** (named seams in the
code):
- the three negative formations: −1 and −3 step `get_form_option@0070beb0`
  through the five buttons, and −2 is `Options::do_rotate@0071dfd0`'s,
  which keeps the leader's formation, sets the group's `form` to −2 and
  skips the insert dance;
- `action_begin`'s scenario sweep;
- ~~a plain move's `orig`, which the replay takes as its `dest`~~ —
  carried since item 738 (§31).

## 31. A plain move's `orig`, carried: the replay goes to the click (item 738, 2026-09-25)

`docs/GOLDEN.md` §24's chapter sixteen parted on **838**. The player's
explore sends the chariot `0/6` past a goody box; `get_goody_box@005f7690`
pushes a one-member group and moves it `QUEUE_FIRST`, and the group's
`QUEUE_FIRST` arm copies the leader's action-flagged orders aside, halts,
issues the box leg and re-issues each copy through
`Group::finish_insert@0070e620`. Cases 1–4 (`MOVE_TO`, `ATTACK_TO`,
`EXPLORE_TO`, `FLEE_TO`) call `action_move_near(orig_x, orig_y, 0,
QUEUE_LAST, 1, the copy's angle, kind, 1, −1, −1, 0)` when both halves of
`orig` are non-negative, and fall back to the copy's `x, y` otherwise
(`finish_insert:85–103`).

**`orig` is the click.** `action_move_near`'s plain arm (`705f61`) hands
`add_move_facing_order@005e55c0` its own `param_1, param_2` as the 9th
and 10th arguments, which land at `MoveOrder +0x44/+0x48`
(`piVar6[0x11]`, `[0x12]`); the group arm does the same through
`add_group_move_order@005e4710`. `add_move_order` passes −1, −1. So the
replay is laid out round the point the player clicked, and its plan ends
there: run219's chariot stands on (2400, 17280), its click, where its
first explore's point was the snap (2424, 17304); the squad's replay on
804 re-lays its slots round (12672, 14976), keeping each member's first
point.

**This crate** carried `orig` on a group move only (`GroupMove::orig`,
item 723's replay to `orig`, §30) and replayed a plain move to its
snapped `dest`. The chariot's replay planned to (2424, 17304), arrived a
frame late, and missed the original's two idle rolls on 838.

**Built.** `MoveOrder::orig`, `Some(click)` from `group_action_move_to`'s
plain arm, `None` (the −1 pair) from `add_move_order`, `Some(dest)` from
the ungroup arm (run100's `1/29`, `(39133, 21131)` → `(38952, 21048)`),
and a stood-up order's dump value. `group_finish_insert` replays to
`group.orig`, then `orig`, then `dest`. `crate::diff::order` does not
compare `orig_x`/`orig_y` yet: on the whole suite it adds two rows past
Great Lakes' word to run218's widening (`1/0`'s explore on 16470, whose
point has already parted), and that widening was fenced this tranche.

**What it moved**: chapter sixteen **838 → 1250**, run219's trace end,
sequence 1250, no value part; the widening over run219 whole leaves the
births' `form` and the pool's `speed` rows (§24).
`grouppath::tests::a_copied_plain_move_replays_to_its_click_not_its_slot`
fails with the replay's `.or(m.orig)` removed.

**Diff-backed**: the replay's point for `EXPLORE_TO` (run219, 685 and 804).
**Reading only**: cases 1, 2 and 4 on a plain move — no capture puts a
player's plain move, attack-move or flee behind a group `QUEUE_FIRST`.


## 32. The flight command, entered: a strafe home, and the strike's re-point (item 746, 2026-09-25)

`docs/GOLDEN.md` §25 is the chapter and run223 the capture.
`CommandManager::issue_flight@00941d40` appends a `group` and a 25-byte
`flight` (type `0x1c`, `[ox][whom][shift][ctrl][alt][orders]`,
`docs/COMMANDS.md` §3's row, as the emulator's bytes confirm).
`CommandPackage::process_flight@00947db0` hands it to
`Group::action_flight@006fb260`, which makes the player's only air order.

**The class is `StrafeOrder` (type 16), never a bare `AirOrder`.**
`AirOrder` has no `OrderIndex`. It is the second base of `StrafeOrder :
AttackOrder, AirOrder` (§1.1), of `AirPatrolOrder` and of
`AirAttackGroundOrder`, and the dump prints it as the `AIRORDER` block
inside those records. `Unit::add_strafe_order(ox, whom, home_o, home_who,
mandatory, queue, action)@005e48c0` writes:
- the target `ox/whom/uid` at `+0x8/+0xc/+0x10`;
- `mandatory` at `+0x1c`;
- the `AirOrder`'s home `oxx/whose` at `+0x28/+0x2c`;
- `cruising_alt` 0x640 at `+0x30`;
- `returning` at `+0x3c`: 1 exactly when there is no target;
- the strafe's own `xx/yy` at `+0x40/+0x44`: the target's point, −1
  without one;
- the action bit as asked.

`sharp_turn` and `old` stay at the constructor's 0. The `QUEUE_NEW` head
is the generic one (§7.5's).

**`action_flight`'s gates.**
- The target must be live (`+8 & 1`).
- `MOVE_TO` (a right-click on one's own base) must name the group's own
  base, which `can_carry(AIR)`. Each member needs room,
  `MAX_AIRCRAFT_PER_AIRBASE` 10, and must not be `is(FIGHTERBOMBER 0x134)`
  unless the base is its `home_base`.
- Per member, to `group.num`:
  - **On a `STRAFE` already**, the order is re-pointed and nothing is
    added. `ATTACK` writes the target, its uid and point, then, with fuel
    left, `returning 0`, `mandatory 1` and the action bit. `MOVE_TO`
    writes the base as home, no target, `returning 1`, `mandatory 1` and
    the action bit.
  - **Otherwise** the member's "inside" is an `AIR_PATROL`'s or
    `AIR_ATTACK_GROUND`'s home (`is_air@0046f000`: 16, 17, 24), else
    `ObjectData::get_inside@00651a80`, its `inside_up`. **An `ATTACK`
    needs that inside**, so an aircraft `add` placed on the ground takes
    no strike and no feedback (run223's block 622). `MOVE_TO` gives
    `add_strafe_order(−1, −1, base, who, 1, QUEUE_NEW, 1)` unless the
    member already stands in that base.

**Built** (`Sim::group_action_flight`, `crates/sim/src/groups/group.rs`;
`Sim::add_strafe_order` and `Body::Strafe`, `crates/sim/src/orders.rs`;
`rondata::input::group_flight`).
- The two gates, the re-point, the flight home, and the unbased strike's
  skip.
- The dump's `STRAFEORDER` row is compared whole: the target, `mandatory`,
  the `AIRORDER` row and `xx/yy`. It agrees on run223's 642 and 662.
- Tests: `group::tests::a_flight_home_is_one_strafe_with_no_target_going_home`,
  `an_unbased_aircraft_on_the_ground_takes_no_strike` and
  `a_strike_re_points_a_flying_strafe`. Each fails with its arm changed.

**The flight** (`docs/GOLDEN.md` §25 has what run223 shows). Pieces 1
to 3 are **built for a flight home by item 759, §33**; 5 by item 763,
§34, to the bomb's release, and its round by item 770, §35; 4 is
not. In the
original it flies through `Unit::do_air_physics@005e86d0`:
1. **Every eighth frame, a non-bomber redraws its `cruising_alt`** as
   `(r % 7 + 13) · 100` (`Random::get` at `+0xba`, chapter seventeen's
   word 642). A Bomber holds 0x640.
2. **The climb and the step**: `pitch_aircraft`, the bank this crate has
   for the bird (`crate::air`), the projected step and the edge coin.
3. **The way home**: `Unit::check_fuel@005e9be0`'s approach to the base's
   point less 0xc0. At 1.5 steps `Unit::land_plane@005e9950` clears the
   strafe and adds a `SpecialAnimOrder` that ends in `go_inside` within the
   same frame. No `SPECIALANIMORDER` is ever dumped; `0/6` is inside on 722.
4. ~~**The tank**: `mana_burn` one a frame outside and refilled 2 a frame
   inside (`Unit::process@00610bc0`). This crate carries no fuel, so the
   empty-tank arms here and in `check_fuel` are seams.~~ Built by item
   836, §38.1.
5. **A dead or unseen target becomes an `AirPatrolOrder` over its point**
   (`do_strafe`'s `valid_target == 0` arm; run223's 666). The patrol's own
   search then takes the target once seen, as a `QUEUE_FIRST` strafe with
   `mandatory 0` and no action bit (777 and 778), and bombs it.

**SEAMs in the command**, none reached by run223:
- a strike's non-air members split into `action_attack`;
- the `NUCLEARMISSILE` arm and the missile arm of each gate;
- the `FIGHTERBOMBER` `home_base` gate, and a carrier as the base;
- ~~an air patrol's home as the "inside"~~ (item 5499);
- ~~**a strike from inside a base**, whose `valid_target`,
  `MISSILE_DEFENSE_BONUS`, reach (`dist ≤ mana · vslot 0x17c`) and war
  tests are not built: such a member takes no order here.~~ Built by
  item 836, §38.2 (`valid_target` and the reach; the other two stay
  SEAMs) — and item 3968 found all three a missile's alone (§38.2).

## 33. The flight home, flown (item 759, 2026-09-25)

`docs/GOLDEN.md` §25 is the chapter and run223 the capture. §32 entered
the command; this is the flight a `StrafeOrder` home is, pieces 1 to 3 of
§32's list, built in `crate::air` (`Sim::plane_air_physics`,
`bank_plane`, `pitch_plane`, `home_approach`, `land_plane`) and entered
from `Sim::do_strafe`. Read from the listings (`llvm-objdump` of
`0x5e86d0`–`0x5ea420` and of `do_strafe`), since the decompiler drops the
register arguments of `find_angle`, `vector_dist`, `project` and the sine
calls throughout; every float is a `Single` by its bits.

**How it was established, and how confident.** Built alongside the
reading and diffed. On run223, every aircraft agrees whole on 642 — the
Fighter's point (11664, 16262), heading, figure, path point (11424,
15089), bank 10, pitch 2 and altitude 2 — and the Fighter agrees on every
compared field of every block through its landing on 722 and inside to
807; the pair agree through their flight home, 662–665. Every redraw
642–714 agrees on the draw stream. **Diff-backed**: §33.1 to §33.5 on the
arms a flight home to a building takes. **Reading only**: every SEAM
below.

### 33.1 `do_strafe` and the redraw

A strafe with `returning` set (`+0x3c`) goes straight to
`do_air_physics(order, −1, −1)` (`0x5eb0ae`). On a 1 back, a non-bomber
whose target is not valid sets `CHAR_WALK` again (`0x5eb0cd`), and a
single order returns at `0x5eb62b`. `do_air_physics` then:
- on `(o + game->frame) & 7 == 0`, a type not on the `0x130` (Bomber)
  line, not an animal and not a helicopter draws `Random::get(0, 0xffff)`
  at `+0xba` and writes `cruising_alt = (r % 7 + 13) · 100`; a Bomber
  writes `0x640` and draws nothing (run223: no redraw on `0/7`, `0/8`);
- empties the path stack (`field_0xc0 = 0`);
- calls `check_fuel` (§33.2), clamps the point into the world, and takes
  the speed `get_speed(x, y, 1)` — the Fighter's 75;
- lands (§33.5) when the Manhattan distance to the point is under
  `speed · 3 / 2` and the point was not clamped;
- pushes the point as the one `PATHDATA`;
- aims at `find_angle(dx, dy)`, keeping the heading when more than 45° is
  owed within `0x300` (a returning order's radius is 0, not the type's
  `min_range · 0xc0`), and a quarter turn off it while `sharp_turn`
  stands;
- banks (§33.3), pitches (§33.4), sets guy 0's angle, projects the step,
  runs the edge coin as a bird's (`sharp_turn` is now carried on the
  order and compared), `set_new_location(x, y, 0, 1)`, and sets
  `CHAR_WALK` unless `recharging`.

### 33.2 `check_fuel@005e9be0`'s approach, a building home

The landing point is the base's `(x − 0xc0, y)` at its ground `z`. The
**approach** is `0` (north-bound, `−y`) unless the base's `y` exceeds
`height · 0x240`, then `0x80000000`. With `d` the folded angle between
the approach and the plane's bearing to the landing point:
- `d ≤ 0x15555555` (30°): the push is `vector_dist / 2`;
- else the push is the distance to a point `0xc00` behind the landing
  point along the reverse approach, plus `0x300`;
- a push over `0xc0` with `d < 0x55555555` (120°), capped at `0xc00`,
  is projected from the landing point along the reverse approach — the
  point in memory is still the landing point at `0x5ea2cf`, whichever
  arm ran; otherwise the point is the landing point itself (small push)
  or the `0xc00` point (wide angle).

The altitude handed back is the base's ground plus half the distance from
the landing point to the (clamped) point. The plane so chases a point
half its distance out, and flies the last `0xc0` at the landing point:
run223's path point 15089, 15097, 15104… and 13920 from 714.

### 33.3 `bank_aircraft@005e9520`, returning

As a bird's (`crate::air`'s header), with the arms a returning order
opens: the bank wanted is **doubled** before the upper clamp at 55; after
the turn, a **second turn** by the same rate is taken when it brings the
heading closer, and within 3° (`0x2222220`) the heading is set outright;
and a plane with a non-zero bank flies at **three quarters** of its
speed, toward zero. The guy's `bank`/`last_bank` (`+0x44/+0x48`) are
stored negated, so a settled bank is `−0.0` (`0x80000000`), as the dump
prints. Run223's 642: the first turn and the second each take the
half-degree floor, 120° → 119°.

### 33.4 `pitch_aircraft@005e8de0`, returning

- `ahead` is the tile height `0x240` along the new heading, clamped
  into the world.
- With `dist = vector_dist(dx, dy)` to the point, the altitude wanted is
  `max(ahead + 100, aim + (dist / speed) · 25)`, and **the speed is
  halved inside `0x600`**. The Fighter chases a point half its distance
  out, so it flies at `75 · 3/4 / 2 = 28` banked and `37` level (run223).
- It is capped by `cruising_alt + ahead` and floored at the ground here
  plus 50 (200 for a non-returning order).
- `extra` is −20 when the target is under the ground plus 500.
- `rate = (((target − z) / 25) · 20) / max(dist / speed, 1)`, all
  truncating.
- The pitch steps 2 toward it (`rate − (extra + pitch)` beyond ±1),
  inside ±40, and is set to `−extra` when level and within 1.
- A non-zero `extra + pitch` moves the altitude by `cvttss2si((extra +
  pitch) · 25 / 20)`, `last_z` taking the old.
- A pitch over 20 cuts the speed to `(40 − |p|) · (s/2) / 20 + s/2`.
- `last_pitch`/`pitch` are written last; the carrier's speed test
  (`local_2c`) is never set for a building.

### 33.5 `land_plane@005e9950` and the inside frame

The strafe home has no target, so it goes (`clear_orders` for a mandatory
one); for a base that is not a unit the path and orders are closed; the
`SpecialAnimOrder` it adds is run by the `work` at its tail, and
`do_spec_anim`'s landing arm is `go_inside` and a kill — which is why no
dump prints one. The plane keeps its point, altitude, bank and pitch.
`Unit::process@00610bc0` then runs `Guy::process` whether or not the work
put the unit inside: the figure takes `Guy::move`'s standing arm once
(run223's 722: `last_speed 0`, `stopped 1`). From the next frame the
inside arm writes `last_z = z` for each figure (723). This crate gives
that one frame to an aircraft alone (`Sim::process_unit`).

### 33.6 What is not established

- ~~**A strike, flown**: a strafe with a target (`returning 0`) is held
  where it stands. Its `do_strafe` arms — the target-ahead doubling
  (`local_20`), the sixteenth-frame re-target, **the dead or unseen
  target turned `AirPatrolOrder` (run223's 666, the chapter's next
  frame)**, the release — are §32's piece 5, unbuilt.~~ Flown by item
  763, §34, to the release; the target-ahead doubling and the escort's
  re-target are §34.7's.
- ~~**The tank** (§32 piece 4): `mana_burn` is not carried, so a flight
  with a target never turns for home on an empty tank (`check_fuel`'s
  first arm), and the refill inside is not modelled.~~ Built by item
  836, §38.1.
- SEAMs: ~~a helicopter (hover arms at `0x20`); a home that is dead, full or
  missing (the nearest-base search, and the out-of-fuel death);~~ the
  helicopter's flight home and the re-home and death built by item 3990
  (`docs/GOLDEN.md` §183); a helicopter's flight with a point; a carrier
  as home (the `+0x100000` mark, `local_2c`, the carrier's landing
  point); ~~the `0x400000` type arm of the pitch~~ (§39.1, item 842); a Gull (`0x193`).
- **A squad garrisoning in its own `work`** is owed `Guy::process` on
  that frame by the same reading of `Unit::process`; this crate still
  returns for it, and no capture has measured that frame.

### 33.7 Coverage

The widening (605, 807) compares every field above on every block, both
sides, and the figure's `bank`, `last_bank`, `pitch`, `last_pitch`
(parsed by their `*((dword*) &name)` tags) and, for an aircraft, `z` and
`last_z`. Tests: `group::tests::a_fighter_s_first_frame_home_is_run223_s_642`,
`only_a_non_bomber_redraws_its_altitude_and_only_on_its_eighth_frame`,
`a_plane_inside_a_step_and_a_half_of_its_point_lands_in_its_base` and
`a_flight_home_is_flown_to_its_base_and_lands`, each made to fail with its
arm changed.

## 34. The strike flown, and the patrol it becomes (item 763, 2026-09-25)

`docs/GOLDEN.md` §25 is the chapter and run223 the capture. §33 flew a
strafe home; this is §32's fifth piece, a strafe with a target: the
dead-or-unseen arm that turns it into an `AirPatrolOrder`, the patrol's
flight and its search, and the strike that search pushes, to the bomb's
release. Built in `crate::orders` (`Body::AirPatrol`,
`Sim::add_air_patrol_order`, `do_strafe`'s strike arms) and `crate::air`
(`plane_air_physics` with a point, `do_air_patrol`,
`find_new_bomber_target`). Read from the listings of `do_strafe`,
`do_air_patrol`, `pitch_aircraft`, `find_new_bomber_target` and
`ObjectData::is_in_range@00648d70`, since the decompiler drops their
register arguments.

**How it was established, and how confident.** Built alongside the
reading and diffed. On run223 every compared field of both bombers agrees
on every block 666–822: the patrol's class, point, home and flags on 666
and its step in the same frame; the whole climbing, turning flight;
the searches' strikes on 777 and 778 with `orders_x/y`; `0/8`'s release
on 805 (the draw, `recharging 31`, `CHAR_ATTACK2`). **Diff-backed**:
§34.1, §34.2's unseen arm, §34.3's release, §34.5's search and reveal,
§34.6. **Reading only**: the rest, listed in §34.7.

### 34.1 `Unit::add_air_patrol_order@005e4350`

For a plane: `unit_masks &= ~0x4000000`, the path emptied,
`close_orders`, `clear_partial_path`, `update_action`, and one
`AirPatrolOrder` (type 17) appended: both point arrays of length 1 at
`(x, y)`, `waypoint 0`, home `oxx/whose`, `cruising_alt` 0x640,
`sharp_turn`, `old` and `returning` 0, the action bit from `param_5`. The
queue argument is not read on this arm. A home that is a unit (vslot
`+0x8`) stores the point relative to it; a helicopter gets a move.

### 34.2 `do_strafe`'s strike: the target it may not take

With `returning 0` and a target that is not an ally, `do_strafe` asks
`Object::valid_target@00648ba0`. Refused, and not a missile or a
helicopter:
- with another order behind it (`orders > 1`), the strafe is killed,
  `set_anim(CHAR_WALK, 1, 1)`, and `work` runs again;
- alone, with `xx/yy` on the map, it is killed and becomes
  `add_air_patrol_order(xx, yy, home, action)`, and **`work` (vslot
  `+0x188`) runs in the same frame**, so the patrol flies at once. The
  action argument is the `UnitOrder` base's slot `+0x2c`, which the PE's
  vtable at `0xb47b08` names `0x41bff0`, `xor eax, eax`: the patrol has
  flags 0 (run223's 666);
- with no point left, it turns for home (`returning 1`, target −1).

run223's pair are refused on 665 because the Barracks is **unseen**:
`build_is_seen` wants its `ever_seen` bit, which only the fog under the
footprint grows, and the pair are 28 tiles off. Diplomacy and the
building's life stand from 616 to 1080; only the planes move.

### 34.3 The strike it may take, and the release

A valid target is flown at: `do_air_physics(order, x, y)` at the
target's point (a flying target's lead is not built). Then, not
reloading and still valid:
- **the leash**: not `mandatory`, a target that does not fly, and an
  `AirPatrolOrder` behind — the strike dies when the **target** is more
  than `AIRCRAFT_RESPOND_RANGE · 0x100` from the patrol's last point
  (`0x5eb22a`);
- **the release**: `is_in_range` from the plane's own point (the angle
  argument is not read; `param_6` is 0), and the target within 15°
  (`0xaaaaaaa`) of the heading — 60° for the `0x127` line. A Bomber
  plays `set_anim(CHAR_ATTACK2, 0, 1)` (the draw at `do_strafe+0x9d0`)
  and reloads `recharge() + 1`; `BOMBING_MANA_COST` is 0 in the rules.
  **A strafer (`w`) plays `CHAR_ATTACK2` too** (`5eb47b`..`5eb485`); only a
  plane that is neither, with an ammo piece (`type +0x2cc`), takes
  `fire_ammo`. **`is_in_range` refuses a plane over a wood**: its
  world-cell test reads the tile under the point asked from and asks no
  domain (item 1200, `docs/GOLDEN.md` §50, the Biplane's 839).

Reloading, or refused: a target within 30° of the heading (90° for
`0x127`), or any Bomber, skips the `CHAR_WALK`.

### 34.4 The tail, `0x5eb62b`

A strike that is not alone and not `mandatory` is **killed, with
`CHAR_WALK`, when its type's tank (`type +0x2ec`) has `mana_left` 0, when
its target index is below zero or when it flies home** (`5eb642`..`5eb673`
to `5eb395`; item 1200, the Biplane's 1108). Otherwise, on `(frame + 2·o)
& 31 == 0`, it asks the order behind it: an `AirPatrolOrder`'s search at
its last point — `find_new_bomber_target` for a Bomber,
`find_new_air_target(x, y, −1, −1)` for any other (`5eb7a3`, item 1200,
the Biplane's re-point on 852) — re-points the strike (`ox/whom/uid`,
`returning 0`) at a valid answer, or kills it.

### 34.5 `Unit::do_air_patrol@005ea620` and the search

Not returning, the patrol flies at `list[waypoint]` through §34.6, then:
- **the arrival**: inside `0x240` of the clamped point after the step,
  the waypoint steps on, or at the last one a patrol with an order behind
  it is killed; alone it flies on;
- **the search**, `(o + frame) & 15 == 0`: a Bomber asks
  `Unit::find_new_bomber_target@005eb960` at the last point. Its
  `param_3 = −1` arm: nothing if the plane is more than
  `BOMBER_RESPOND_RANGE · 0x3c0` from the point; else, of the enemy
  buildings within `BOMBER_RESPOND_RANGE · 0xc0` of the point that
  `valid_target` passes, the best `compare_target(t, 1, 0) / (dist /
  0xc0 + 1)`. A valid answer at the last waypoint (or a flying one) is
  pushed `add_strafe_order(t, home, 0, QUEUE_FIRST, 0)`;
- **the look**, `(o + frame) & 31 == 0`: an enemy building on the
  waypoint's tile whose `ever_seen` (`BuildData +0x62`) holds this
  player's bit is pushed the same way with `mandatory 1`.

Two things this crate lacked, each named by the diff:
- **a plane lights the fog**: `do_air_physics` steps through
  `Unit::set_new_location@005f8d20`, whose half-cell test calls
  `update_seen(param_3 == 0)` — the ring pass. Without it the Barracks
  stayed unseen until the pair flew over it (840); with it the search
  refuses on 760/761 and takes it on 776/777, as the original;
- **`add_strafe_order`'s `QUEUE_FIRST` takes no `update_action`**
  (`0x5e4a2b`: `clear_partial_path` and the rotate), so `orders_x/y`
  and `dest_angle` keep what `work` wrote before the step.

### 34.6 `do_air_physics`, `bank_aircraft`, `pitch_aircraft` with a point

Not returning: `check_fuel` returns at once (the tank aside) and hands on
altitude 0; no landing test; the keep-heading radius is `min_range ·
0xc0 + 0x300`. **The bank** of a player's plane wants 0 while `|guy.z −
find_tcoord_z| ≤ 199` (`0x5e9700`), else the bird's want clamped at 55,
with none of the returning arms. **The pitch** wants `cruising_alt` over
the ground ahead (half of it for a strafing type on a strike, §39.1),
is floored at the ground here plus 200, takes `extra` 0 and no halving, and divides its rate by `0x240 / speed`: the
listing's `[ebp−0x18]` keeps the `0x240` handed to `project`, since only
the returning arm overwrites it with the distance (`0x5e8fae`). run223's
`0/7` on 666: bank 40 → 30, pitch 8 → 10, `z` 24 → 36.

**A flying target under the nose hands the bank its sign** (item 4740,
`do_air_physics@005e86d0` at `0x5e8a0c`–`0x5e8b6a`, pushed at `0x5e8c00`).
`local_20` is 0 unless all of these hold: the flight is not returning
(`AirOrder +0x18`), its front order is a strike (`is_attack`, vslot
`+0x18`), the plane is no helicopter, and the target's type flies
(`+0x218 == 2`, a helicopter included). `valid_target` must also take the
target, `vector_dist(|dx|, |dy|) < min_range · 0xc0`, and
`fold(find_angle(dx, dy) − heading) < 0x4000_0000`. When all hold it is 1.
`bank_aircraft@005e9520` reads it as `param_3`, the turn's sign, and only a
0 is replaced by the sign of `des − heading` (`005e9573`). So a plane on top
of a flying target banks the `+` way whichever side the target is on. The
doubled want is the order's own `returning`, which `bank_aircraft` reads
itself through vslot `0xfc`. *Diff-backed* on run1797: on 3789 the Jet
Fighter `2/116` (TI 295) sits 106 behind the Attack Helicopter `1/34` (TI 311),
7.6° off its nose. Its bank goes −0.0 → −10.0 and its heading `0x3daa0000` →
`0x3e0505b0`, the original's, where the sign of `des` gave +10.0 and
`0x3d4efa50`.

### 34.7 What is not established

- ~~**The bomb's round.** The release is an animation; the bomb is the
  `Ammo` its event fires (`Guy::execute_events`), which this crate's
  `guy_release_events` (`crate::anim`) fires for an `ATTACK` or
  `ATTACK_GROUND` front order only. So no round, no damage: chapter
  seventeen's word, 821.~~ Released, and diff-backed on run235, by
  item 770: §35.
- **Reading only**: the leash (run223's target is its patrol's point),
  ~~§34.4's re-target (it runs on 784 and 816 and re-points the strike at
  the Barracks it holds)~~ (diff-backed on run404 by item 1131: `0/7`'s and
  `0/6`'s strikes stay on the Barracks through every re-target to their
  deaths, once `compare_target` gives an armed building's ×5 to a computer
  alone, `docs/COMBAT.md` §12.3), the look (never reached before the strike),
  the arrival, the refused strike with an order behind it, ~~the escort's
  ally arm~~ (built, item 976: `docs/GOLDEN.md` §42, run358's four planes
  on `0/1` from 2307, their positions diff-backed to 2336; the escort's
  search stays reading only), a flying target's lead and ~~`local_20`'s
  doubled bank~~ (`local_20` is the bank's turn sign, not a doubling;
  diff-backed on run1797 by item 4740, §34.6).
- SEAMs: ~~a non-bomber's `find_new_air_target`~~ (built for the patrol by
  item 1182 and the tail by item 1200; the escort's stays) and the
  `semaphore & 2` fallback; the `FIGHTERBOMBER` and carrier-relative points;
  `find_new_bomber_target`'s `param_3 ≥ 0` arm and its `0x40000` arm;
  ~~`find_builds`' ring order, taken here as building order~~ (built by
  item 5003, `docs/RECGAME.md` §19.6: the circle walk breaks run1970's
  tie); ~~the
  `0x400000` pitch arm (the Bomber has only `h`)~~ (§39.1: the Fighter
  line's `w`); the tank (§32 piece 4).

### 34.8 Coverage

The widening, (605, 823), compares every field above on every block,
both sides, and since this item a building's `damage`/`damage_frac`
(the shared instrument's building row, parked 728), which part on 822. Tests in `group::tests`:
`a_strike_it_may_not_take_is_a_patrol_flown_the_same_frame` (run223's
665 → 666 for `0/7`, field for field),
`the_patrol_s_search_pushes_its_strike_first_without_update_action`,
`a_bomber_releases_in_range_and_on_its_nose` and
`a_flying_plane_lights_the_fog_it_crosses`; eight mutations, each
failing its test on an assertion.

## 35. The strafe's round: the release, the bays and the fall (item 770, 2026-09-25)

`docs/GOLDEN.md` §25 is the chapter. run223 is its capture, and run235
is the same game at `AMMO=5` to 1100 (`docs/RUNS.md`). §34 flew the
strike to the bomb's release on 805. This section covers the round that
release makes, and the round's landing on 821. Built in `crate::anim`
(`guy_release_events`), `crate::fight` (`fire_ammo_aim`'s Bomber arm),
`crate::combat` (`fall_time`) and `crate::launch` (`Bay`).

**How it was established, and how confident.** It was read from the
listings of `Guy::execute_events@005d99c0`, `Ammo::init@0067bbf0` and
`Ammo::do_damage@00678060`, and from the PE's vtable at `0xb47b08`. The
bays were **measured** on run235 and diffed.
- **Diff-backed**: run235's 49 bombs agree field for field on every
  block of 800–1100. That covers `sx sy sz ex ey ez total_time angle
  accuracy splash_area num_guys flags v1z` and the pool slot.
- run223's Barracks agrees on `damage` and `damage_frac` on every block
  to its death, and its draw stream agrees to 1400.
- **Reading only**: the SEAMs below.

### 35.1 The release under a strafe

`Guy::execute_events`' `+0xdc` arm asks the front order's vslot `+0x18`,
then `+0x2c`. In `StrafeOrder`'s `UnitOrder` vtable (`0xb47b08`) they
are `0x41e0e0` (`mov eax, 1`) and `0x41bff0` (`xor eax, eax`). So
`+0x3c`, `get_strafe_order` (`this − 0x4c`), hands over the `AttackOrder`
part's own `ox/whom/uid`, which is the target `add_strafe_order` writes
at `+0x8/+0xc/+0x10`.
- `+0x54` is `0x41bff0` too, so the `CHAR_ATTACK2` tail's `uid` test
  applies.
- A strafe home (`ox −1`) releases nothing.

~~§34.7: "`guy_release_events` fires for an `ATTACK` or `ATTACK_GROUND`
front order only"~~. It now fires under a `Body::Strafe` too, with the
order's own target, not `combat.target`.

### 35.2 Where it leaves: the height and the bays

**The height.** The package carries the figure's own `z` (`GuyData
+0x14`, `Guy::execute_events:29`), so a plane's round leaves from its
altitude (`Airframe::z`), not the ground's.

**The bays.** `GraphicPieces::get_position@0090b750`'s non-pivot arm
turns the node's model vector by `(int)` of `fast_angle_to_degrees`.
That is a table filled at `angle << 24` steps, and on run235 it is **the
angle's top byte, to the nearest whole degree**. Each axis is truncated
toward zero. `crate::launch::Bay` does this in integers, with a pinned
`cos(d°)·2^30` table checked against the host in a test.
- Piece 254's `CHAR_ATTACK2` drops ten `BomberBomb`s. `node 0` fires on
  frames 1, 5, 10, 16 and 21, at ~~right −71.064 and forward 67.455~~
  right −70.896 and forward 67.418. `node 1` fires on 2, 8, 13, 18 and
  24, at ~~right 67.610 and forward −16.464~~ right 67.650 and forward
  −16.399. Both are 19 under the figure.
- ~~These values are the centres of the regions that reproduce all 49 of
  run235's launch points to the unit.~~ Run235's centres missed 53 and
  20 of the 361 headings by a unit (item 5001, `docs/RECGAME.md` §19.6:
  row 96's Bomber at 35° on 3604). The values are now the centres of the
  regions that reproduce all 361 headings of run1968's sweeps, and they
  still hold run235's 49. Neither node moves with the event's frame.
- The planar `(bearing, radius)` rows `crate::launch` keeps for archers
  miss 17 of the 25 points of `node 0`.

### 35.3 `Ammo::init`'s Bomber arm, and the fall

`is(0x130)` (`[ebp − 0x30]`, `0x67c289`) takes a Bomber's round past the
whole accuracy-and-scatter block. That means no accuracy, no scatter
draw, no near-face aim and no lead.
- **The landing** is the launch point `project`ed `0xc0` along the
  shooter's heading. The listing's `ecx` is `UnitData +0x50` and its
  `edx` is `0xc0`, both registers the decompiler dropped. It is then
  `restrict`ed, with `ez` taken from `find_data_z` there, unclamped. On
  run235, `ex − sx` is 191 and `ey − sy` is −19 at 83°, on both sides.
- **The time** is `(int)sqrtf((float)(2(ez − sz)) / GRAV_Z)`
  (`0x67d24b`–`0x67d26f`; `0x41e6f0` is `(float)sqrt((double)x)`, a
  correctly rounded single). `combat::fall_time` computes it exactly in
  integers, checked against the host over every drop to 40,000. Every
  bomb takes 17 frames, and 17 holds for any drop from 1516 to 1698.
- `BomberBomb` is `missile="0"`, so `ammo_flags & 8` is clear and there
  is no spline. The arm sets no rolling flag.

**The landing, unchanged.** The round lands through `Ammo::do_damage` as
any other.
- A bomb inside the 4×4 footprint hits (45 + 14/16).
- A bomb outside it is a splash on the building. Its count's
  `vector_dist(max(0, |Δx| − x_size·0xc0), max(0, |Δy| − y_size·0xc0))`
  now has both axes confirmed by the listing (`cmovns`, `0x67890c` and
  `0x678916`), not only by symmetry (`docs/COMBAT.md` §9.3). The fringe
  is what the bays' offset moved.

### 35.4 What is not established

- ~~**The half-way bytes.** A top byte ≡ 16 (mod 32) (22.5°, 67.5°, …) is
  taken to the even degree. No measured heading sits on one.~~ Answered by
  item 2304 (`docs/GOLDEN.md` §83): it rounds up, `fast_angle_to_degrees` of
  the angle less a half turn; run835's Bark `0/7` faces byte 80.
- **`accuracy`.** The arm writes no `+0x6`, so a recycled slot keeps its
  last round's value. Here it is 0, which run235 prints on every bomb.
  Only a unit target's hit test reads it.
- **A dead target on a round in flight.** The original keeps it until
  the landing. `Sim::forget` clears it, which is chapter three's
  standing family, read by no landing.
- **Another nation's or age's bomber piece**, a Fighter's release and a
  helicopter's figure `z`. A helicopter keeps the ground's height here.
- **The height guard.** The landing's `find_data_z` reads corners the
  ground guard cannot pin (`GROUND_INEXACT`: 34 per replay). Every such
  bomb takes 17 frames with `ez` one either side.

### 35.5 Coverage

- Tests:
  - `group::tests::a_strafe_releases_a_bomb_that_falls_a_tile_ahead`;
  - `combat::tests::fall_time_matches_the_float_expression`;
  - `launch::tests::run235_s_bomb_bays_are_reproduced_to_the_unit` and
    `the_whole_degree_table_is_the_cosine`;
  - `rondata`'s `run235_s_bombs_are_the_original_s_record_for_record`
    and `chapter_seventeen_s_word_frame_is_widened_whole`, on run223
    whole.
- Three mutations fail the first test: the strafe dropped from the gate
  (no round), the ground's height for the plane's (`sz`), and the
  scatter arm kept for a Bomber (two draws).

## 36. The build command, entered: a human's builder walks under a move (item 779, 2026-09-25)

**What it is.** `CommandManager::issue_build@00941c30` appends a `build`
(type 0x19, `[x][y][x2][y2][type][queued]`) behind a `group`, and the
turn pump's `CommandPackage::process_build@00948110` hands it to
`Group::action_build@00707510`. The AI never reaches it: its builders come
through its planner (`crate::ai_place`, §5.4's `QUEUE_NEW` swarm on one
citizen). `docs/GOLDEN.md` §26 is the chapter; run241 is its capture.

**`action_build`**, in order, each refusal giving nothing:
1. the group on the map; `GroupData::validate_build@00708620` — the snap,
   `blocked_site` clear, the price affordable; `num_valid > 0`;
2. for a city type other than the Forbidden City, the city limit;
3. `action_begin` (`+0x28 = 0`), then `LeaderData::type_avail(type, 1)
   == 4`;
4. its `PathData` stack, **one push, one pop**: `snap_center`,
   `blocked_site`, the price (`+0x84` can-afford, `+0xd4` pay) unless the
   scenario builds free, and `Objects::init_build(who, type, x, y, 0,
   −1)`;
5. `action_swarm_around(site, who, queued, BUILD_AT, 1)`.

Only the first point is read; `x2`/`y2` ride in the command unused.

**`action_swarm_around` at `QUEUE_NEW`** is the `QUEUE_LAST` arm (§5.4)
with the command's position passed to the approach: each citizen's
`add_move_facing_order(spot, facing, local_40, 0, QUEUE_NEW, 0, …)` clears
its list, and `add_build_order(site, who, QUEUE_LAST, 1)` goes behind it.
**The approach's class is `local_40`**, 1 (`MOVE_TO`) unless the swarm is
`BUILD_AT` for a computer, when it is 3 (`EXPLORE_TO`): `~(leader_flags
>> 1) & 2 | 1`, with `leader_flags & 4` the human bit. The `QUEUE_FIRST`
arm re-enters at `QUEUE_NEW` with the same `local_40`, so `do_build`'s
re-swarm and `find_build_spot`'s help (§5.5) walk a human's builder
under a `MOVEORDER` too. The approach carries neither the action bit nor
the path bit when it is laid; its first step sets the path bit.

**In this crate.**
- `rondata::input::group_build` is the command's entry: the group,
  forced into the pool as `process_group` does, then
  `Sim::group_action_build`. The `@build` issuer line of
  `crate::golden::Script` reaches it (`TypeIndex − 0x19e` is the building
  record).
- `Sim::group_action_build` is steps 1–5, with the site, the city limit
  and the price in `Sim::place_building`.
- `Sim::group_action_swarm_around` takes `QUEUE_NEW` and `QUEUE_LAST`
  through `Sim::swarm_around_last`, now given the position; `QUEUE_FIRST`
  goes member by member through `Sim::swarm_around`.
- `Sim::swarm_around`, the one-unit arm, now asks whose builder it is:
  `MOVE_TO` for a human, `EXPLORE_TO` otherwise.

**Diff-backed** (run241, `chapter_eighteen_s_word_frame_is_widened_whole`,
run241 whole, both directions):
- each citizen's `MOVEORDER` and `BUILDORDER` on 622 and 642, the ring
  spots (6840, 34440), (6840, 37032), (6840, 36792) and (7128, 37320);
- the price once: timber 241 → 121 on 622, timber 122 → 62 and metal
  100 → 40 on 642;
- the walks, the first frames of construction on 709 and 721,
  `construct_hits` on every block, the completions on 948 and 1141;
- `0/8`'s help on 1097: a `MOVEORDER` to (7176, 34632) and a
  `BUILDORDER` with flags 0.

**Not established.** The scratch group a non-citizen member goes into,
`is_busy`, the gather filter (`local_30`) for a gather building, the
city-limit and cannot-afford refusals, and the free-building semaphore:
none is reached by run241. **A computer's `REPAIR` swarm** is `MOVE_TO`
in the original (`local_40` is set only for `BUILD_AT`) and an
`EXPLORE_TO` in this crate's one-unit arm. The AI repairs on both long
captures, so it is left for an item that measures both words with it.

**Tests.**
- `a_human_s_build_drop_gives_each_citizen_a_move_then_the_build` fails
  with the group's approach fixed at `EXPLORE_TO`, and with `QUEUE_NEW`
  passed as `QUEUE_LAST` (the stale order survives).
- `a_human_s_one_unit_swarm_walks_under_a_move` fails with the one-unit
  kind fixed at `EXPLORE_TO`.
- `chapter_eighteen_holds_to_the_golden_word` pins 1450, closed.

## 37. The targeted cast: a player's Informer, walked, held and cast (item 790, 2026-09-25)

**What it is.** `CommandManager::issue_spell@00941b80` appends a `spell`
(type 0x17, `[ox][whom][type][x][y]`) behind a `group`, and
`CommandPackage::process_spell@00948340` hands it to `Group::
action_spell@006fe1a0` when the target is `(−1, −1)` or active. For a
craft that is neither a unit type nor `TRANSPORT`, `action_spell` lays a
`CastOrder` (`CastOrder::get_type@00486340`, 14) on each member that may
cast it, and `Unit::do_cast@005ebfe0`'s **targeted half** — §6.9's
untargeted arm is the other — runs it. `docs/GOLDEN.md` §27 is the
chapter; run245 its capture; run246's packet the emulator's first frame.

The recording pump dispatches a spell through this same group action.
On run1824, player 3's Forced March on frame 8522 clears group 198's
formation from 0 to −1 before the simulation ticks. Dispatching the spell
alone restores the unit order but leaves the old formation in place.
[Item 4643](journal/2026-11-24-item-4643.md)

**`action_spell`'s default arm** (`GroupOut::validate_spell@007095e0`
again first: the Informer, `DOUBLE_AGENT`, refuses an object its player
has already infiltrated, and an Entrench is refused with no General of the
group on the seat's or an ally's ground, `docs/RECGAME.md` §274):
1. a craft carrying `m` (0x1000) — ~~the Spy's three~~ nine castable crafts:
   the Spy's three, the General's Create Decoys, Ambush, Forced March and
   Entrench, and the Commando's Sabotage and Sniper (`craftrules.xml`; reader
   E's E2 of the pass of 2026-12-29, morning) — goes to the one
   member with the most `mana_left` among those that are not casting it and
   are `is_castable` (the head's lineage test: `FROM`/`FROM2`).
   **`UnitData::is_casting@0060a530` asks no order**: it is `unit_masks &
   0x2000` for the Ambush, `& 0x8000` for the Forced March and 0 for every
   other craft (item 5740), so a Spy at an Informer is picked for a second
   one, and is re-aimed, while a General in ambush is passed over. With
   nobody to pick, every member is asked, and so is every one where the
   leader's "use craft as group" bit is set (`+0x1c & 1`, `:111`; run, E1): ours
   does not read it, a reserve of a battery (the ledger's A-28);
2. per member: `mana_left` plus the `MANA` of the cast that is the unit's
   **action**, capped at the pool, must reach the craft's `MANA`;
   `can_pay_cost`; `SpellTypeData::is_valid_target@006763c0`; not busy. The
   action (`UnitData::get_action`, asked twice at `:468` and `:475`) is the
   first order that is no leg, so a caster on its way to a target has its
   craft's mana back as one that stands there has (item 5740).
   **The second call of `is_casting`** (`006fed45`, `:559`) refuses nobody:
   a yes adds one to the refusals and one to the busy count (`006fed4e`,
   `006fed4f`) and falls through to `is_busy` (`006fee3b`). The epilogue
   reads the two only where no member took the order (`006fefe6`) and only
   for the console's own player (`006feffb`), and past the target's, the
   cost's and the mana's counts it plays `S_INVALID_ORDER`, with a line for a
   pack or an unpack alone. A member the call says yes of has the order laid
   unless `is_busy` stops it, so in the simulation the call does nothing;
3. the target onto the unit — `cavarch_o`/`cavarch_who`/`cavarch_uid`
   (`+0xa2`/`+0xa8`/`+0xa6`), `spell_time` zeroed when it changes — and
   `Unit::add_cast_order@005e4a60(ox, whom, x, y, craft, queue, 1)`:
   `QUEUE_NEW`, or for a `g` (0x40) craft a kill of the head casts and
   `QUEUE_FIRST`. The order carries the action bit.

**`do_cast`'s targeted half**, one frame:
1. `SpellType::pay_cast_costs@00676c40` once (`paid`): `can_pay_cost`,
   `Type::pay_cost@006681f0`, and the craft's `MANA` onto `mana_burn`.
   run246's packet has `pay_cost` rewrite every bucket unchanged for the
   Informer although its row prints `COST 20g/20w`, and run245's buckets
   never fall;
2. the target re-read — the captain of a squad member, the container of
   an object inside — and `is_valid_target` again, or the order dies;
   Bribe's territory refusal; the target onto the unit again;
3. **out of range**: `SpellTypeData::get_range@00676a80` (the row's tiles
   × 192; the Informer's halved on a building) plus the target's radius —
   a building's `(x_size + y_size) × 48`, a unit's `big_radius`. Beyond
   it, `find_nearby_spot(target, r − 0xc0, r − 0x30, bearing to the
   caster)` and `add_move_order(spot, MOVE_TO, 0, QUEUE_FIRST, …)` ahead
   of the cast, whose seventh argument `add_move_order@00616ed0` never
   pushes on; the order stands;
4. **in range**, for an enemy target: `is_seen(who, 0)` or the order
   dies; `flags |= 0x80`; `visible |= 1 << whom`; `Unit::set_angle(angle,
   target, 1)`, whose third argument makes `Guy::set_angle@005d9010`
   write guy 0's `angle` and `last_angle` outright — the figure stands
   facing the target on the first frame; then, every frame, `set_anim` —
   for a spy Bribe `CHAR_ATTACK3`, the Informer `CHAR_ATTACKWALK`, any
   other craft `CHAR_ATTACK2` on a spy and `CHAR_ATTACK1` otherwise;
   `unit_masks |= 0x20000` once, with the messages; the cloak
   (`0x11000`) unless the craft carries `l` (0x800);
5. `spell_time += 1`; on `get_job_time` `SpellType::cast@00676ce0`, which
   for the Informer is `SpellType::cast_double_agent@00673a80`: the
   target's `infiltrated |= 1 << who`, its `update_seen(0)`; then
   `kill_current_order@005e2cb0`, which clears 0x20000.

**Mana.** `Unit::init@00612100` starts a spy at half its pool;
`Unit::process@00610bc0` gives a caster one point back a frame while
`unit_masks & 0x2a000` is clear, so the pool stands still from the first
frame in range to the cast.

**The record.** `CastOrder::clear@00486350` resets the target to `(−1,
−1)` with uid 0xffff and zeroes the point, the craft and `paid`;
`CastOrder::log_data@004860f0` prints `CASTORDER` behind the
`TARGETORDER` base, with `x y paid spell`. The dump lists a unit's orders
in the order they were laid, so a cast with an approach pushed ahead of it
prints before the move it waits behind.

**In this crate.**
- `rondata::input::group_spell` is the command's entry: the group, forced
  into the pool as `process_group` does, the target resolved, then
  `Sim::group_action_spell`. The `@spell` issuer line of
  `crate::golden::Script` reaches it.
- `crate::groups::action_spell_view` holds `action_spell`'s default arm,
  the walk its sweep runs against the original: `Sim::group_action_spell`
  asks the refusals ahead of it and runs it over a `Sim` (`SimSpell`, item
  5740). `crate::cast` holds the targeted half of `do_cast`, `is_valid_target` and `get_range` as far as the Informer
  reaches them, the Informer's cast and the mana's recovery.
  `Sim::do_cast` hands a targeted craft to it.
- The craft row carries its range, mana and caster lineages; a unit type
  its `MANA`; a unit its `mana_burn`, its target and the started bit; a
  unit or building its `infiltrated`.

**Diff-backed** (run245, `chapter_nineteen_s_word_frame_is_widened_whole`
and `run245_s_cast_is_the_original_s_field_for_field`, run245 whole, both
directions):
- the `CASTORDER` (flags 4, its target, point, craft and `paid`) and the
  head `MOVEORDER` to (14232, 15528) on 622;
- `mana_burn` on every block — 988 on 622, 854 from 756 to 795,
  recovering from 796;
- the walk, the arrival on 755, the figure standing on 756,
  `spell_time` 1 … 39, the started bit across 756–794, `visible` from 756
  to 827, `cavarch_o`/`cavarch_who` throughout;
- the Barracks' `infiltrated` from 795.

**Run in the original, on two Spies** (item 5740; run1857b's packet, seat
3, `mana_burn` poked, `~/Library/Caches/attrition/pass-1243/reader-a/spies.py`;
the tests are `a_second_informer_re_aims_the_first_spy` and
`a_walking_caster_gets_its_mana_back`):

| cell | the burns | before | theirs, and ours now | ours before |
|---|---|---|---|---|
| 3: a second Informer, at b | 0, 200 | [cast a], [march] | [cast b], [march] | [cast a], [cast b] |
| 8: the same, ~~the first has paid~~ `mana_burn` alone poked, the order's `paid` clear | 500, 800 | [cast a], [march] | [cast b], [march] | refused |
| 4: an `attack`, `ignore` 1, at the head | 0, 200 | [cast a], [march] | [a new cast a], [march] | [cast a], [cast a] |
| 6: an Informer at b, a leg ahead of the first | 900 | [leg, cast a] | [cast b] | refused |

Both sides refuse cell 6's Spy with no craft held, and both lay it with the
cast at the head. **The mana is counted by `action_spell` and given back by
the kill** (`kill_current_order@005e2cb0`), of a paid order alone: with `paid`
set too, cell 8's burn goes 500 to 0 in the original (E5, run), and in ours
(`a_re_aimed_caster_has_its_paid_mana_back`, item 5750). `is_casting` itself is swept, 300 rows, and the walk
2,000. **The sweep of `is_casting` writes the two options itself** from the
row's flag word, so it holds the function, which craft asks which bit, and
cannot fail on the claim that the two `Option`s are the two bits: that is a
reading of their writers (`cast_ambush@00671610`, `cast_march@00671500`, E3).

**What is not established.**
- **An Ambush pressed with one General in ambush** goes to the other: the
  mask bit is swept and the pick is swept, and no packet has run the two
  together.
- **Every other craft's arms**: Bribe's and Counterintelligence's
  `is_valid_target` cases (refused here; run246 has both refuse a
  Barracks), `cast_bribe`, `cast_counterintel`, Bribe's territory
  refusal, the spy upgrades' ranges, Sabotage's and Pilfer's cases, and a
  non-spy caster's animations.
- **Why the Informer's `COST` is not charged.** `TypeData::get_cost` tests
  `LeaderData::has_spell` first; the packet's answer is zero, and the
  reason is not read.
- **The target's re-reads** (~~a squad member's captain~~, an object inside)
  and the infiltrator's plane. *The captain is built by item 4765*
  (`docs/RECGAME.md` §12.3, diff-backed by run1784's 4154): at
  `5ec151`..`5ec182` a dead target's `get_captain` takes the order's `o`
  and `uid`, its liveness left to `is_valid_target`. The inside arm
  (`is_on_map`, then `get_inside`, `5ec19f`..`5ec209`) is not built: `update_seen` lighting the target's line
  of sight for every player in `infiltrated` (`World::set_seen2`) is not
  carried, and no capture has read the fog after a cast.
- **`flags & 0x80`**, which the caster takes on 756 and loses on 796, and
  ~~`cavarch_uid`~~ (carried since item 4476, `docs/AI.md` §134.3) and the
  order's uid: this crate carries neither the flag nor the order's uid.
- **The AI's casts.** `Unit::think_spellcaster@005f27a0` — a human spy's
  own Counterintelligence on a valid target in range, and a computer's
  Bribe and Counterintelligence — is still a seam (`docs/SCOUT.md` §13).


## 38. The launch line: a strike from inside a base, the launch and the tank (item 836, 2026-09-26)

`docs/GOLDEN.md` §31 is the chapter and run265 the capture: chapter
seventeen's Fighter, inside its Airbase since 722, struck at the Barracks
on 766 with its tank at 24. Built in `crate::air` (`strike_from_inside`,
`do_launch`, `exit_at_airbase`, the empty-tank arm and `land_plane` for
any air order) and `crate::cast` (the tank), entered from
`Sim::group_action_flight`'s `Flight::Strike` arm, `process_building` for
a hangar, and `come_out`'s tail. It builds parked 761 and 765.

**How it was established, and how confident.** Read from the decompile
of `Group::action_flight@006fb260`, `Object::do_launch@0064f3b0`,
`Unit::process@00610bc0`, `Unit::check_fuel@005e9be0` and
`Unit::land_plane@005e9950`, and from the listings where a register
argument or a slot needed it (`action_flight`'s reach, `6fbc6b`–`6fbd3a`;
`do_spec_anim`'s EXIT at an Airbase, `5e59cb`–`5e5ad7`); built, then
diffed on run265 whole. **Diff-backed**, by the widening and
`run265_s_launch_is_the_original_s_field_for_field` (39,793 rows): the
strike's record on 768, the tank on every block of every aircraft, the
inside state, every base's `launch_frames`, and the launch's whole record
on 778. **Reading only**: every SEAM below.

### 38.1 The tank

`Unit::process`'s air arm, taken for a type of domain 2 (and never the
caster's, which a plane is not): **on the map** (`inside_up < 0`) the
plane burns one a frame while `mana_left@00609a30` is above 0; **inside**,
it refills `AIR_UNIT_MANA_RECHARGE` (2) a frame, floored at 0. The tank's
size is the type's `MANA` (`UnitData::mana@00609a50`): 400 for the
Fighter, 600 for the Bomber. run223 and run265: the Fighter's 1 on 611,
the block after its `add`; 112 on its landing; 0 on 778; 400 on 1178.

`check_fuel`'s first arm: a type with a tank, not a missile, whose
`mana_left` is 0 sets `returning` on the order it flies, which turns a
strike or a patrol for home — run223's pair on 1212 and 1214, run265's
Fighter on 1178. Its flight home is §33's.

**`land_plane`** clears `returning` on whatever air order it holds, and
only a strafe with no live target goes: run265's Fighter comes home under
the `AirPatrolOrder` its dead target left (§34), and is inside on 1385
with the patrol on its stack. The patrol has no action bit, so the next
full tank would see `do_launch` kill it (§38.3). **The order survives
only under a repeating base** (item 842, the listing's tail of
`005e9950`): the home's vslot `0xf0` is `WallData::has_repeat_air
@00472410`, `build_masks & 0x80`. When it is set, the order stays with its
action bit cleared (`flags &= ~4`). When it is clear, `close_orders`,
the partial path and `update_action` follow. run265's Airbase reads 4232,
whose bit 7 is set. ~~This crate closes the orders always
(`Building` carries no `build_masks`, `cities/building.rs`), which is the widening's
one order on 1385 and 1489. Parked.~~ Built by item 854, §40:
`Building::repeat_air`, and the rows agree.

### 38.2 `action_flight`'s inside arm

For a member not already on a strafe, its "inside" is
`ObjectData::get_inside@00651a80`. **The gates below are a missile's
alone** (item 3968, `docs/GOLDEN.md` §174; this paragraph read them as
every plane's until then): `6fbba8 testl $0x8000000, 0x1e4; je 6fbf6c`
sends a type without the missile bit past all of them to `6fbe61`, so
a Fighter or a Bomber inside takes the strike on a target unseen or
out of its reach (run1539's `0/6` on 742, the Barracks unseen until
762). A missile's `ATTACK` needs, in order:
- `Object::valid_target@00648ba0`: the target seen (a building's
  `ever_seen`), and an air-domain attacker is not refused a building;
- the target's leader without `MISSILE_DEFENSE_BONUS`, unless it is one's
  own;
- **the reach**, `vector_dist(base − target) ≤ mana · get_speed(x, y, 1)`,
  the missile's own point;
- not a `NUCLEARMISSILE`, or `can_nuke` (once a call).

Then every member that came through, missile or plane: `is_ally ||
war_allowed` (built, item 5516).

It gives `add_strafe_order(target, base, 1, QUEUE_NEW, 1)`: a strafe on
the target, home the base, `mandatory 1`, the action bit, `returning 0`,
`xx/yy` the target's point. **The plane stays inside**: `Unit::process`
runs no `work` for a unit inside anything.

### 38.3 `Object::do_launch`

Called from `Build::process@0061edf0` for `build_masks & 8`, a hangar. The
whole of it sits under `inside_down ≥ 0`, **the counter included**: an
empty base's `launch_frames` stands (run265: 0 from 778 on; the chapter's
reading had put the increment outside, and falsifier 4 said otherwise).
Then `launch_frames` counts up, and once it was at
`FRAMES_BETWEEN_LAUNCHES` (15, the PE's `.data` at `0xc06248`) it
saturates there and the chain is walked:
- no order, or **`mana_burn ≠ 0`**: passed over. **The tank gates the
  launch**: run265's strike, laid on 767, waits inside to 778, the block
  the tank first reads 0 (units are processed before buildings, so the
  refill and the launch share it);
- the front order's action bit (or the base's vslot `0xf0`,
  `has_repeat_air`, `build_masks & 0x80`, §38.1 and §40; this arm is
  still a SEAM here, parked 844): a
  targeted strike whose target is invalid and whose point is off the
  world is killed; a patrol's ~~`returning`~~ `waypoint` (`+0x3c`, `64f6a0`; item 947, `docs/GOLDEN.md` §41) is set 0; the plane joins
  `launching` (`+0x44`), and the first of the call is `come_out(0)` and
  `launch_frames` 0;
- no action bit: `kill_current_order`, and out of `launching`.

The chain appends at its tail, as the garrison list does here: run265's
`0/7`, landing behind `0/6` on 1489, prints `inside_up` 6.

### 38.4 The EXIT at an Airbase

`come_out`'s tail (`619fe2`) hands an EXIT to `do_spec_anim` (§30), and at
an `AIRBASE` it is the launch: `Unit::set_angle(0, ·, 1)`,
`Unit::set_new_location(base.x − 0xc0, base.y, 1, 1)`, guy 0's
`Guy::set_new_z(TerrainOut::find_data_z(base.x, base.y), 1)` (`z` and
`last_z` both), the figure's bank and pitch moved to `last_*` and zeroed,
the kill (out of `launching`), then **`work`** — the strike's first step
in the same call. Nothing resets the figure's `avg_speed`, which this
crate's `come_out` placement rebuilds from rest: it is handed back.
run265's 778: the figure on (11424, 13920) at `last_z` 157, `last_bank`
and `last_pitch` 0.0, `avg_speed` 25, the unit one step north at (11424,
13845), and the redraw `(6 + 778) & 7 == 0` the word was.

### 38.5 What is not established

- ~~**The climb out of the base**: run265's 798, `pitch` 40.0 here against
  38.0 there, the first value parting and the cause of chapter
  twenty-two's word at 923 (the release a frame apart). `pitch_aircraft`'s
  non-returning arm from the ground has never been read against a dump.~~
  The strafer's half altitude: §39.1, item 842.
- ~~**A Fighter's round**: `do_strafe`'s `fire_ammo` for a non-bomber, the
  36 rounds run265 prints from 924. Not built.~~ A Fighter strafes (`w`),
  so `do_strafe` plays `CHAR_ATTACK2` and the release events fire, as a
  Bomber's do. Its round is exact (§39.2). Its second gun and the
  landing's walk are §39.3, parked.
- SEAMs: `MISSILE_DEFENSE_BONUS`, ~~`war_allowed`~~ (item 5516), the `NUCLEARMISSILE`
  arm and a missile silo's `do_missile_launch`; the base's vslot `0xf0`
  in `do_launch` (in `land_plane` it is built, §40);
  a strafe home to another, full base turned `AirPatrolOrder`; ~~two planes
  launched from one base in one call (`launching` holding the second)~~
  (a launch ends the walk, §41.3);
  a helicopter's EXIT (two draws, 200 over the ground); the heal inside
  (`aircraft_heal_rate`); a carrier's launch from `Unit::work`.
- ~~**Trained aircraft** leave an Airbase through the same EXIT. No
  capture has trained one; the long captures have no Airbase in their
  word windows.~~ **They do not leave**: `Build::train`'s `CARRY_AIR` arm
  calls no `come_out`, and the plane waits inside with no order (run308,
  item 915, `docs/PRODUCTION.md` "The trained aircraft").

## 39. The strafer: half the altitude on a strike, and an exact round (item 842, 2026-09-26)

`docs/GOLDEN.md` §31 is the chapter and run265 the capture. Built in
`crate::air` (`Sim::strafes`, `Sim::strike_altitude`, `pitch_plane`) and
`crate::fight` (`fire_ammo_aim`'s scatter); the flag is
`ai_load::uflags::STRAFES`. It closed chapter twenty-two, 923 → 1500.
Item 853 built §39.5, the second gun and the walk, in `crate::fight`
(`Sim::strafe_walk`), `crate::launch` (`GUNS`) and
`rondata::artdata::piece_releases`; it closed the chapter's `damage`
floor on 928.

**How it was established, and how confident.**
- Found by reading run265's Fighter whole on 776..931, both sides.
  Our inputs to `pitch_plane` agreed through 797. The original's 797 →
  798 → 799 pitches (40, 38, 36) fit only a rate divisor of 23 at 1600,
  or the listing's halved altitude at the divisor 7 this crate already
  had.
- Then read from the listing: `pitch_aircraft` `0x5e9001`–`0x5e920b`,
  `Ammo::init` `0x67c33a` and `0x67c9b2`–`0x67cb1a`, `execute_game_events`
  `0x8e48e0`.
- The vtables are resolved from the PE: `StrafeOrder`'s `UnitOrder`
  `+0x18` is `mov eax, 1`, and its `+0xb4` is `get_attack_order`
  (`this − 0x4c`). Slot `+4` of the object that returns is
  `TargetOrder::target_exists@0072ff10`. `AirPatrolOrder`'s `+0x18` is
  `xor eax, eax`.
- **Diff-backed** on run265 whole: `0/6`'s record agrees on every block
  of the climb and the strike, and the draw stream agrees to 1500.
- **Diff-backed since item 853**: §39.5 on every Fighter round of
  run265, record for record
  (`run265_s_rounds_are_the_original_s_record_for_record`).
- **Reading only**: the flying-target arm (§39.1); every predicate's
  refusing side (by `air::launch_tests`, not a capture); §39.3.

### 39.1 `pitch_aircraft`'s strike arm

Not returning, the altitude wanted is `cruising_alt` over the ground
`0x240` ahead. **A type with `unit_flags & 0x400000`** (flag `w`,
`unitrules.xml`'s "Unit 'strafes' targets", which the Fighter line
carries and the Bomber does not) wants **`cruising_alt / 2`** over the
ground instead, toward zero (`cdq; sub; sar`), when all of these hold:
- the front order `is_attack` (a strafe; a patrol is not);
- its target `target_exists`: `ox, whom ≥ 0`, the object's `flags & 1`,
  and the `uid` unchanged;
- it is no ally's (`LeaderData::is_ally`);
- `fold(heading − find_angle(dx, dy)) ≤ 0x40000000`: the point the plane
  flies at is within 90° of the nose;
- the target's `ObjectTypeData +0x218` domain is not 2.

The `min` with `cruising_alt + ahead` and the rest of the arm are §34.6's.

**A flying target** (domain 2) wants the target figure's own `z` instead,
plus or less `min(300, max(0, (0x600 − dist)·5))`. The side is by the
order of the two objects' numbers: the lower `o` climbs, and on equal
`o` the lower `who`. It is **not built** (SEAM): such a plane flies on
the whole `cruising_alt`.

### 39.2 `Ammo::init` for a strafer

A unit shooter (vslot `+0x18`) whose type has `0x400000` takes a scatter
radius of 0. That means no near-face aim and none of the two draws a
land shot spends (`combat::scatter`'s `exact`). run265's 923: the
original spends `set_anim` and the farms, and no `Ammo::init`.

**`do_strafe`'s release for a strafer is the animation** (`0x5eb4c3`),
not `fire_ammo`. `Object::fire_ammo` is the arm for a type with neither
`w` nor the Bomber's `is(0x130)`, and with an ammo piece (`+0x2cc`). No
capture reaches that arm.

### 39.3 What is not established

- ~~**The second gun and the walk** (parked)~~: built, §39.5 (item
  853).
- ~~**The landed patrol** (§38.1): `has_repeat_air`, a `build_masks` bit
  that `Building` does not carry. Its writer is unread.~~ Built, §40
  (item 854): `Build::init` is the writer.
- The flying-target arm of §39.1.

### 39.4 Coverage

`pitch_aircraft@005e8de0` and `Ammo::init@0067bbf0` were executed in
earlier traced games, and run265's dump backs both arms named here.
~~The two guns and the walk rest on `unit_graphics.xml` and the listing.
They are fitted to run265's `AMMO` records by hand, not by a test.~~
Since item 853 they are built and diff-backed (§39.5).

### 39.5 The second gun and the walk (item 853, 2026-09-26)

**The row it closed**: the Barracks' `damage` on 928, 571 + 8/16 here
against 572 + 0 there. Both sides are now 571 + 8/16 on 927 and
572 + 0 on 928.

**Two rounds a frame.** Every `<RELEASEEVENT>` is its own
`GraphicEvent` (`init_unit_events@008e2520`), and
`execute_game_events@008e48e0` fires each one the clock crosses. So
`FIGHTER`'s eight frames on node 0 and the same eight on node 1 are two
rounds a frame. `piece_releases` now keeps every event as
`(frame, node, harmless)`, in the file's order, which is the order the
walk takes.

**A `do_damage="0"` round flies and does nothing.** Three `<AMMO>` names
carry it (`NoDamage Tracer`, `NoDamage ArcherArrow`, `ThrowingDagger`):
- `GraphicPieces::init_ammo_piece_ranges@008f6140` reads the attribute
  with a default of 1 and keeps a zero as `ammo_flags & 0x80`;
- `Ammo::init` sets the round's flag `0x10` from it (`init:151`);
- `Ammo::inc_time@0067d380:260` closes a `0x10` round at its end instead
  of calling `Ammo::do_damage`: no damage, no splash, no puncture draw.
  The round still takes its pool slot and its `Ammo::init` draws.

This crate carries it as `Projectile::harmless`. The harness compares
`flags & 16` on every `AMMO` walk. SEAM: the flag's other writer,
`init:226`, a roll against the target type's `+0x250`/`+0x254`, is not
built.

So the install's 54 pairs repeated at one node, each pairing a damaging
round with a harmless one or two harmless, fire both rounds.
`FIGHTERBOMBER`'s sixteen a swing are ten damaging and six harmless, as
in the original.

**The node reaches two places:**
- **the launch point.** `get_position(node)` is measured as a `Bay` per
  node for piece 239 (`launch::GUNS`): right −74.245 and 73.441, forward
  39.501 and 39.521, one unit over the figure, refitted by item 4930 on
  run1579's sweep of all 361 headings (`docs/RECGAME.md` §17.4). The
  eleven headings' fit, −74.266/73.493 and 39.505/39.462, held 349 and
  337 of them. All 36 rounds of run265 are reproduced to the unit
  (`run265_s_fighter_rounds_leave_from_its_two_guns`);
- **the package's `angle`**, which `Ammo::init` reads for the side.

**`Ammo::init`'s walk** (`0x67c9b2`–`0x67cb1a`, the listing). It runs
after the scatter and `ez` and before the world's clamp, when all of
these hold:
- the shooter is a unit whose type has `0x400000`;
- the target is not flying (`+0x218` domain 2). A round with no target
  object is walked;
- guy 0's `UnitAnimCat[cur_anim]` is 12, the attack category.

The landing is then `project`ed twice:
1. along `UnitData +0x50` (the heading) by
   `cvttss2si(((f32)cur_time / (f32)end_time − 0.3f) · 6.0f · 192.0f)`,
   guy 0's clocks, as `divss`, `subss`, `mulss`, `mulss`. The constants
   are read from the PE: `0x3e99999a`, `0x40c00000`, `0x43400000`. It is
   done in `single::Single`, the original's arithmetic to the bit. An
   exact rational agrees at 0, 1, 4, 9 and 30 of 30, the boundaries a
   Fighter's swing reaches, but it is not the arithmetic, and nothing
   has shown it agrees at every `end_time`;
2. then `0x30` along `heading + 0x40000000` for an even node and
   `− 0x40000000` for an odd one (`test byte [package+0x1c], 1`).

run265's first pair, at 1 of 30, is −307 along and lands on
(20816, 16440) and (20853, 16351).

**Measured** (item 853's journal has the table):
- `run265_s_rounds_are_the_original_s_record_for_record`: 562 rounds on
  each side, and every field of every Fighter round agrees.
- What stands is the Bombers' own seams: a bomb's `accuracy`, which the
  slot keeps from the round before (§35.3), and 1080's cleared targets.
- The chapter's widening falls 15 → 13 rows.

**The reach.** 18 unit graphs gain a round, and 13 of them are the
Fighter line's eight a swing. The rest are `ADVFIGHTER`,
`STRATEGICBOMBER` (both styles), `ADVANCEDBATTLESHIP` and
`MISSILECRUISER`. No other capture on this disk fires one. The walk
reaches every type with `w`. A Bomber's releases do not change: its
nodes sit on distinct frames.

**Not established:**
- the other Fighter-line pieces' guns. They launch from the figure,
  since only piece 239 is measured;
- `init:226`, `0x10`'s second writer (above);
- the walk against a flying target, which is refused, and against an
  attack-ground order. Both rest on the listing alone.


## 40. The landed patrol: a repeating base keeps the order (item 854, 2026-09-26)

`docs/GOLDEN.md` §31 is the chapter and run265 the capture. §38.1 read
the tail of `Unit::land_plane@005e9950` and left the base's side unbuilt.
This builds it: `Building::repeat_air` (`lib.rs`), set by `init_build`
(`city.rs`), and the gate in `crate::air`'s `land_plane`. It closes
chapter twenty-two's standing rows on 1385 and 1489.

**How it was established, and how confident.**
- **The writer**, by grepping every store to `WallData +0x60`
  (`types.txt`: `build_masks`, a `short`) in the export.
  `Build::init@00629740:280` ors in `0x88` for every building that
  `ObjectData::can_carry(AIR)`: the hangar bit `0x8` and repeat air
  `0x80`, together. `Wall::init` zeroes the word first.
- **Its only gameplay clearer** is the player's repeat-orders toggle.
  `Options::set_air_repeat@0071c740` issues `GroupOut::issue_buildmask(0x80)`
  for a building selection, and `Group::action_buildmask@006fc9a0` flips
  the bit on each member that `WallData::valid_buildmask` passes (`0x80`
  needs `can_carry(AIR)`). The other writers are scenario functions and
  `UnitBalance::next`, both out of v1. `Wall::swap_team` copies the word.
- **The disk**: all 201 dumps (the kept logs and every golden run).
  `0x80` is on the five Airbases alone (type 447: `0/2007` in ch6b,
  ch17, ch17-ammo and ch22, and ch6b's `1/2006`), and each reads
  `& 0x88` = 136
  from `BEGIN GAME` to its last block. The bit is loaded, never written, on
  every capture. Neither long capture has an Airbase.
- **Diff-backed**: the harness compares `build_masks & 0x80` against
  `repeat_air` on every building of every block, beside `0x100`; and
  run265's widening agrees whole on both landings.
- **Reading only**: the toggle and a base with the bit clear. No capture
  holds one.

### 40.1 `land_plane`'s tail, `005e9a43`

After `returning` is cleared and a strafe with no live target goes
(`clear_orders` for a mandatory one, else `kill_current_order`), the
home's vslot `0xf0` is asked. For a building that is
`WallData::has_repeat_air@00472410`, `build_masks & 0x80`. For a unit
home it is `UnitData::has_repeat_air@0046cec0`, `unit_masks & 0x200000`
(a carrier, not built).
- **Clear**: `unit_masks &= ~0x4000000`, the path emptied,
  `close_orders`, `clear_partial_path`, `update_action`.
- **Set**, and the strafe did not go: `update_order(this)->flags &= ~4`.
  The order stays with its action bit cleared, and so does the path.
- **Set**, and the strafe went: nothing more. The order behind it keeps
  its flags.

The `SpecialAnimOrder` and `go_inside` follow either way (§33.5).

**The value diff, both sides** (the order record on its block):
- 1385, `0/6`: one `AIRPATROLORDER`, flags 0, `oxx` 2007, point
  (21120, 16512), waypoint 0, `cruising_alt` 1400, `sharp_turn` 0,
  `returning` 0, `inside_up` 2007. Before this item ours had no order.
- 1489, `0/7`: the same order with `cruising_alt` 1600 and `inside_up` 6.

Both patrols were already flags 0 (§34.2's refused strike gives
`action` 0), so the kept bit is not visible on these rows. The
`cruising_alt` of 1400 is the redraw's (§33.1), not a fresh patrol's
`0x640`, so the order is the one kept, not a new one.

### 40.2 What would kill the reading, run as mutations

Each ran on the built tree against
`chapter_twenty_two_s_word_frame_is_widened_whole`, restored from git:

| reading | mutation | fired? |
|---|---|---|
| the bit is the gate | `repeat_air` never set | **yes**: 1385 and 1489 part again, and `build:repeat_air` parts on 607 |
| another test in `land_plane`: the order type | keep a patrol whatever the bit, bit never set | **no**: the rows close; only the new compare parts. The capture cannot split this from the bit, and the listing does: `005e9a43` is the one branch to `close_orders` |
| another test in `land_plane`: the strafe arm | no strafe kill | **yes, on 722, not the rows**: run223's strafe home lands with `mandatory 1` and the stack goes (`orders.len` 1 against 0), and on 768 its `cruising_alt` |
| the patrol's later handling | `do_launch` returns after 1300 | **no**: the widening is unchanged, since the tank is not full before 1500 |

### 40.3 What is not established

- ~~**`do_launch`'s side of the bit** (§38.3; parked 844). With the bit
  set, a plane whose front order has no action bit is launched, not
  killed. So run265's patrols would fly out again at a full tank, about
  1585 for `0/6`, past the capture. This crate still kills them there.~~
  Built by item 867 (§41.2); its kill half is diff-backed on run281.
- ~~The toggle, `Group::action_buildmask`~~ (entered by item 867, §41.1),
  and `Wall::swap_team`'s copy of the word (a captured Airbase gets
  `init_build`'s value here).
- A carrier home's `unit_masks & 0x200000`.

### 40.4 Coverage

`build_masks` was already compared (its `0x100`); its `0x80` is compared
from this item. Tests in `air::launch_tests`:
`a_plane_landing_at_a_repeating_base_keeps_its_order_unflagged` and
`a_killed_strafe_home_leaves_the_order_behind_it_flagged`, each made to
fail with its arm changed.

## 41. The repeat button, entered: a toggle, and `do_launch`'s repeat arm (item 867, 2026-09-26)

`docs/GOLDEN.md` §32 is the chapter and run281 the capture: the Airbase's
repeat toggled off on 1440, between chapter twenty-two's two landings.
This enters the command and builds the arm §40.3 left: `Sim::action_buildmask`
and `do_launch`'s bit, in `crate::air`; `rondata::input::group_buildmask`
and the harness's `@buildmask`.

**How it was established, and how confident.**
- **The issuer under the emulator** (`tools/explore/command_oracle.py`'s
  fixture): `CommandManager::issue_buildmask@00941f80` appends a 5-byte
  `group` and a 9-byte `buildmask` (type 0x21, `[mask i32][set i32]`);
  `set` is the constant 1 (`941fa6`), whatever the third argument.
  run281's own package grew 10 → 24 on the DLL's call.
- **The toggle, under the emulator and the listing**:
  `Group::action_buildmask@006fc9a0` never reads its `set` (`[ebp+0xc]`),
  and 4232 → 4104 → 4232 on two calls with `set` 1 and 0 alike.
- **The capture**: run281's `build_masks` 4232 → 4104 on 1442; `0/7` and
  `0/8` inside with no order on 1489 and 1513; `0/6`'s kept patrol killed
  on 1585. No falsifier of §32 fired.
- **Diff-backed**: the toggle (the harness's `build_masks & 0x80` against
  `repeat_air`), both landings off the non-repeating base, and the kill
  at a full tank; **and the launch under the bit**, by run308 (item 915,
  `docs/GOLDEN.md` §38). **Reading only**: ~~the launch under the bit (no
  capture has a repeating base at a plane's full tank), and~~ the toggle
  on more than one member.

### 41.1 `Group::action_buildmask`

Reached from `CommandPackage::process_buildmask@00947680` with the
package's group, which `process_group` builds and pushes (`Group::add@
00714350` sets `buildings` from the member's vslot `0x1c`). Only on a
group whose `buildings` byte is set. For each member that is active and
that `WallData::valid_buildmask@0063e2a0` admits (`0x40`: vslot `0x20`
and `BuildData::can_infinite`; `0x80`: `can_carry(AIR)`): **set** the
mask if the member lacks it and every admitted member before it was set;
otherwise **clear** it, and clear every admitted member after it. The
`0x40` toggle adds a message and a sound for the console's player.

Built for `0x80` alone, on `Building::repeat_air`; any other mask writes
nothing (SEAM: the infinite queue is not carried). Test:
`air::launch_tests::the_repeat_button_toggles_off_the_first_member`, made
to fail with the bit set whatever it held (which also re-parts run281's
1442, 1489 and 1513) and with a clear not carried to later members.

**The pool.** The command's `process_group` pushes the building group
(`Groups::push_group@0070f9e0`, called at `0x94a6cf`, force 1): run281's
who=0 slot 0 holds `[2007]`, `buildings 1`, from 1442. This crate's pool
holds units only, so the slot is a standing row. Its reader is
`Groups::get_open_slot@006fa460`, which counts a slot with `buildings`
set as open to the next push; no push follows on run281.

### 41.2 `do_launch`'s repeat arm

`Object::do_launch@0064f3b0` (decompile line 113): a plane with an order
and `mana_burn` 0 stays in the launch when `has_repeat_air() || flags &
4`, and is `kill_current_order`ed otherwise. Built as the base's
`repeat_air` beside the action bit. run281's `0/6`, whose patrol
`land_plane` kept with flags 0 under the bit on 1385, loses it on 1585,
the block its tank first reads 0, and stays inside. Test:
`air::launch_tests::a_full_tank_launches_an_unflagged_patrol_only_under_the_bit`,
made to fail with the kill unconditional and with the bit read as always
set; the second also launches run281's `0/6` on 1585 (22 keys part there,
and the draw stream by 1616).

### 41.3 What is not established

- ~~The launch half: an unflagged order flown out of a repeating base at a
  full tank. run265 ends at 1500, before `0/6`'s tank fills.~~ **Measured
  by run308** (item 915, `docs/GOLDEN.md` §38): `0/6`, `0/7` and `0/8`
  each fly out on the block their tank first reads 0 (1585, 1789, 1813),
  the kept patrol on the stack with flags 0 and `returning` 0, and the
  widening agrees whole on all three.
- **The walk ends at a launch** (item 915, under the emulator and from the
  listing): `do_launch` reads the chain's next link from the launched
  plane's own `inside_down` (`64f806`) after `come_out`, and
  `Object::remove_from_inside` has stored −1 there, so no plane behind a
  launch is walked on that call — not killed, not added to `launching`.
  Built; `air::launch_tests::a_launch_ends_the_walk_along_the_base_s_chain`
  fails with the walk carried on. No capture has two planes full on one
  call, so no diff backs it.
- The toggle on a selection of several buildings, and a unit selection's
  `0x200000` (a carrier's repeat, `UnitData::has_repeat_air@0046cec0`).
- The building group's pool slot (§41.1), and whether a later push reuses
  it.


## 42. The never-entered functions: readings, captures owed, residue proposed (item 3413, 2026-10-21)

*Item 3413, Opus 5.5, a `reading` item (DECISIONS 84, 86). No capture, packet or emulator run: the decompile, the
listing (`llvm-objdump`), a reference scan of the PE (every `E8`/`E9`/`0F 8x` in `.text` and every absolute pointer
in every section), and the coverage of the 21 traces `blind::TRACES` pins. **Everything here is reading-only.***

**The list.** `blind::NEVER` against this document's `name@address` cites on `3477eb7a`: **20**, five accepted
`RESIDUE`, so **15**. Seven are cited by this document alone.

- **Swept, not re-read, 9**: the crate's emulator sweeps back each function's arithmetic against its port. So each
  row below gives only the predicate that keeps a trace out, and the capture that would enter it. The nine are
  `UnitData::has_repeat_air@0046cec0` (item 1705), `Unit::add_think_order@005e3df0` (2314),
  `do_think_order@005e5bf0` (2287), `Unit::check_build_order@00603470` (3372), `GroupData::get_form_option@0070beb0`
  (2782), `Group::distribute_attack@00713390` (3381), `CommandPackage::process_attack_ground@009494a0` (2953),
  `Unit::do_group_attack@005e75a0` and `Unit::check_meet_ship@00604550` (3410; GOLDEN §144.4 proposes the second for
  residue).
- **Read by GOLDEN §144, pointed at, 4**: `GroupData::get_stance_option@0070bab0`, `Options::set_air_repeat@0071c740`,
  `Options::do_rotate@0071dfd0` and `Options::picked_spot@00721c40` (§144.2's rows, §144.3's captures).
- **Read here, 2**: `OptionsWinGame::do_save@0082c520` and `ScenarioFuncSet::set_auto_peasant_level@009ff620`.

### 42.1 The two read

**`ScenarioFuncSet::set_auto_peasant_level@009ff620`** (§5.10's writer, amended here). The PE has one reference to it,
an absolute pointer in `ScenarioFuncSet::init_funcs` (`9d2d0c`, the script host's table). In the install it is called
by `scenario/Tutorial2/tut2.bhs`, `Tutorial3/tut3.bhs` and `Tutorial4/tut4.bhs`, and by no other script. The predicate,
by line:
- `:16`: under `semaphore.ptr[0] & 4` it returns −1 and writes nothing.
- `:20`: the value must be in `0..3`.
- `:21`: the player is **`console->who`**, the local seat. It is not an argument, so a script cannot set another
  player's option.
- `:22`: the push runs **only when the value differs** from `LeaderOptions::list[who].peasants` (`+0x4`).
- `:26`–`:35`: the push itself: `Unit::set_stance(u, v, 0)` on every active unit of type index `0x32`/`0x33`.
- `:37`–`:61`: then every active object from index 2000 whose type's vslot `0x138` answers 1 gets `Build +0x7e = v`.
- `:63`: `peasants` is written whatever the push did.

§5.10's "every `WORKER`-kind building" is that vslot-`0x138`-equals-1 test; the name is not settled here. The crate
does not port it.

*Falsifier*: a Tutorial 2 load at `cover=1` whose script call leaves a `0x32` unit's `stance` (`UNITS=3`) unchanged
while `peasants` changes. No random-map capture can reach it.

**`OptionsWinGame::do_save@0082c520`** (§21's open question, struck there). Its one reference is an `.rdata` vtable slot
(`b355ac`), so it runs when the in-game Options window saves. It has two arms on `gamec->playing`:
- **Not playing** (`:103`–`:200`): it writes only the profile's `prefs`.
- **Playing** (`:205`–`:306`): it writes the same controls into the staging record `MiscAccess::my_leader_option`, and
  `LeaderOptionOut::update` (`006f1a60`, entered by every pinned trace) sends that record as a command. It is sent
  only while the record's `who` is the −1 staging sentinel; any other `who` raises the "called outside of
  my_leader_option" error. **So the simulation's `LeaderOptions::list` changes only through
  `CommandPackage::process_leader_options` on the command's frame, never inside `do_save`.**

The playing arm's fields:
- **`peasants`**: the `+0xc` value of the first checked radio in control group `0x19014`.
- **`peasants_wait`**: the `+0x298` value of control `0x19028`. Control `0x19064`, when the window has it, then
  **overwrites** it with `checked × 2`, so that box can only give 0 or 2.
- **`buildings`**: from control group `0x19050`.
- **The mask's bits 1, 3, 4, 0 and 5**: one checkbox each.

Which of these controls the shipped window lays out was not read, so §21's "which of the five waits a player sees"
stays open on that one point. *Item 3445 read the layout, `Data/optionswin.xml`'s `GAMEPANE`: an Auto Citizen group
of four `auto_peasants` checkboxes (Idle `id 3`, Build 2, Gather 0, Build and Gather 1), an Auto Citizen Delay slider
`auto_peasants_timing` (0–5), and six `building_stances` boxes. Which of these is control `0x19014`, `0x19028` or
`0x19064` was not traced.*

*Falsifier*: `[Misc Logging] COMMANDMANAGER=1`'s `process_leader_options` line on the frame after a mid-game Options
save, with a full dump's leader-option record (`peasants`, `peasants_wait`, as run34's start dump prints them) agreeing
with the window. A `peasants_wait` change on the save's own frame, before the command, kills the bold claim.

*Run (item 3445, run1065).* The save was made through the Game Menu at 702, with Idle checked and OK pressed (the
clicks are `@after` lines, `tools/trace/README.md`). It enters `OptionsWinGame::do_save@0082c520` on 702, inside
`OptionsWin::do_save@00829d30`. That walks all six panes' `+0x4ec` slot (`OptionsWinPlayer::do_save` ran too) and
then `PlayerProfile::save`. The record agrees with the window: who=0's `peasants` is 0 in the whole dumps on 700 and
701 and **3** (Idle) on 712 and 713, and `peasants_wait` is 2 throughout. **Not settled**:
- `COMMANDMANAGER=1` prints no `process_leader_options` line at all, so the command's frame is not on the dump.
- No whole dump falls between 702 and 712, so a change on the save's own frame is neither seen nor excluded.

A whole dump on 703 (`@dumpall`), or a `window=` cover cfg that dates `process_leader_options`, would settle it
(parked 3445b).

### 42.2 Why no trace enters the rest (the predicate, read at its caller)

| function | the gate that keeps it out | read at |
|---|---|---|
| `UnitData::has_repeat_air@0046cec0` | No direct call; six `.rdata` vtable slots. It is vslot `0xf0` of a **unit** home in `land_plane`'s tail (§40.1). `Unit::land_plane` is entered (run318, run326, run336, run365), but only ever onto a building, so the asked slot is `WallData`'s | the PE; §40.1 |
| `Unit::add_think_order@005e3df0`, `do_think_order@005e5bf0` | The three calls are all in `Unit::do_gather` (`5ef3a6`, `5ef4e8`, `5f009b`), and `do_think_order`'s one call is `do_job`'s `THINK` arm (`617b88`). The three arms, by `do_gather` line: (1) the gatherer arrives first (`been_there` 0) at an own building already at its cap (`num_gatherers ≥ +0x80`, `:89`–`:113`); (2) a Farm (`0x1a1`) with `+0x72 < 0` (`:141`–`:147`); (3) a Woodcutter's Camp or Mine (`0x1a2`/`0x1a3`) over its cap on the gatherer's 128-frame phase (`:157`–`:171`). In 21 traces no gatherer meets any of the three | `do_gather@005ef2a0` |
| `Unit::check_build_order@00603470` | `do_build`'s tail (`5eedae`, §5.2 steps 2 and 6) needs **another order behind the finished site** (`order_type() != NONE`). Entered by run1019 on 193 (item 3420, a computer's builder) and run1071 on 861 (item 3448, a human's) | §5.2 |
| `GroupData::get_form_option@0070beb0` | `Group::action_form`, entered only in run323, calls it only for form −3 (previous) and −1 (next) (`:53`, `:81`). Its other callers are UI: `Options::describe` (entered, run16, run47–49, along an arm that does not ask) and `IFaceOptions::setup_button` | `action_form@00707220` |
| `Group::distribute_attack@00713390` | `do_group_move`'s leader arm (`:108`–`:137`): the group move is current, `collide != 0` and `collide_o` a valid target, and the **action beneath is `ATTACK` or `GROUP_ATTACK`**, so the group move must lack the action bit: every command's move passes action 1 (`process_move_to`, `process_move_near`, `finish_insert`), and only `action_gather`'s non-gatherers, `do_guard`, `Build::init` and the transports pass 0 (item 3448; run1070 enters it). A computer army's `GROUP_ATTACK_TO` with `ATTACK_TO` actions returns at `:126`–`:129` before the call. Its other caller is `do_group_attack` | `do_group_move@005e79a0` |
| `CommandPackage::process_attack_ground@009494a0` | Only `CommandPackage::process`'s dispatch calls it (`94a939`). Its issuers are `CommandManager::issue_attack_ground` (no reference in the image, GOLDEN §144.2) and the button's inline twin `GroupOut::issue_attack_ground`, which no trace enters | the PE |
| `Unit::do_group_attack@005e75a0`, `check_meet_ship@00604550` | GOLDEN §144.3, §144.4 | — |

### 42.3 Captures owed (the forty-eighth pass books from this table)

All are at `cover=1`. `CM` is `[Misc Logging] COMMANDMANAGER=1`; `U3` is `[End Frame] UNITS=3`.

| # | function | lobby | action · frame | ini category · field |
|---|---|---|---|---|
| 1 | ~~`has_repeat_air`~~ | a lobby with a human Carrier and a Fighter based on it (GOLDEN §144.3's carrier row) | the plane strikes and lands on the carrier; entered by run1066 on 831 (item 3446, GOLDEN §147), the carrier's `Object::do_launch` before the strike's launch; the plane does not land by 1300, so the landing arm stays unread (parked 3446a) | `U3` the plane's `unit_masks & 0x4000000` and its order on the landing frame (§40.1's clear/set arms) |
| 2 | ~~`add_think_order`, `do_think_order`~~ | the golden start | ~~`@gather` one more Citizen~~ entered by run1069 on 621 and 622 (item 3448): eight Citizens `@gather`ed onto `0/2001` on 620, the three past its cap on their first `do_gather` | `U3`: `0/6`..`0/8` hold `THINKORDER` flags 4 on 622 and an empty stack on 623, `idle` 0 then counting: `think_peasant(1)` gave no order |
| 3 | ~~`check_build_order`~~ | §14's check 6, the golden start with a Library | ~~two `@build` sites~~ entered by run1071 on 861 (item 3448): a Lookout, then `@buildadd` a Siege Factory | `U3` on 862: `0/6`'s `[BUILD 2007, MOVE, BUILD 2008]` is one `BUILDORDER 2008` flags 4 (the stepped-over move went too, parked 3448a); on 863 `do_build` re-swarms |
| 4 | ~~`get_form_option`~~ | GOLDEN §22, chapter fourteen | ~~the formation key's next/previous (form −1, −3), not a named form~~ entered by run1057 on 800 (item 3442, GOLDEN §146): OPTION_FORM's key, form −1 (no key reaches −3: option `0x14` is button-only) | `CM` `process_form -1 0 2 801`; `GROUPS` group 0's `form` 3 → 4 on 802 |
| 5 | ~~`distribute_attack`~~ | GOLDEN §23, chapter fifteen | ~~a right-click attack~~ entered by run1070 on 686 (item 3448). A player's attack makes no group move, and a player's move carries the action bit (§42.2): the cast `@gather`ed onto a camp (`action_gather:462`, action 0), then `@attackadd` on `1/6` | `U3` on 687: all six drop the group move and keep `ATTACKORDER` `ox 6 whom 1`; the leader `0/9` reads `collide_o 9`, `collide_who 1`, a Supply Wagon |
| 6 | `process_attack_ground` | GOLDEN §7, chapter three | a new `@attackground`, or the button (GOLDEN §144.3) | `CM` `process_attack_ground to_x to_y queued` |
| 7 | ~~`do_save`~~ | any lobby with a human, driven | ~~Options → save mid-game with the idle option changed~~ entered by run1065 on 702 (item 3445, chapter seventy-four's lobby, the Game Menu's Options, Idle, OK) | §42.1's falsifier: the record agrees (`peasants` 0 → 3), and the command's frame is not dated |
| — | `do_group_attack`, `check_meet_ship`, `get_stance_option`, `set_air_repeat`, `do_rotate`, `picked_spot` | GOLDEN §144.3 | as there | as there |

### 42.4 Residue proposed

| function | why no capture can enter it |
|---|---|
| `ScenarioFuncSet::set_auto_peasant_level@009ff620` | It is reached only through the script host's table, and only the three tutorials call it. Scenarios are cut from v1. A Tutorial 2 load at `cover=1` would enter it if that scope changes |

### 42.5 The window's OK, run (item 5735)

*Run: `pass-1243/runner-5/opts2.py`, `OptionsWinGame::do_save` whole on run1923b's packet and run1629's, a control at a time, in a solo
game, a playback and a network game. Built as `rondata::prefs::LeaderOption::issue` and `client`'s `optionswin.rs`; the bytes are held by
`driven::modal::the_options_window_s_ok_sends_the_leader_s_options`.*

- **One `0x49` whatever was changed**, where the Game tab was laid since the window opened, after `TurnControl::issue_speed_set`'s `0x34`, **which goes only where the slider
  is not the clock's own speed** (`OptionsWinGame::do_save@0082c520` :192; run, reader H's H1 and H5 of the pass of 2026-12-29, morning). Ours sends both each time. Fifteen of the Game tab's controls are in it.
- `peasants` is the `id` of the box set among Auto Citizen's four, `buildings` among the stances' six.
- **`peasants_wait` is the slider's own 0 to 5**, never folded: `0x19028` is `auto_peasants_timing`, and `0x19064`, the box that gives
  only 0 or 2 (§42.1), is not in the layout. The frame-0 order folds the profile's to 0 or 2 (§26.1 of `docs/CLIENT_INPUT.md`).
- The mask: bit 0 `craft_as_group`, 1 `auto_transport`, 3 `auto_deploy`, 5 `auto_all_clear`; bit 4, `auto_cast`, has no control. Its
  `flags` word is 0 with bit 5 set and 2 without.
- **The simulation's record changes on the order's frame and not before**, ours held by the same test (`peasants` 0 → 3).
- A `0x49` past frame 0 is in no scored game; ~~a reserve of the forty-sixth battery's~~ a term of the forty-seventh's (DECISIONS 221).

**What this has *not* established.** ~~Which controls the in-game Options window lays out (§42.1).~~ §42.5. Whether a `0x49` past frame 0 does
all the original's does (`peasants_wait` past 2, the push over the units): no scored game holds one. Whether
vslot `0x138` is the stance type. Rows 1, 2 and 5's lobbies are not on disk.

**Coverage.** Every claim of §42, and of the amendments it made to §5.10 and §21, is reading-only.
