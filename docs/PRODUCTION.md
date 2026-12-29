# Production: spending a price over time

`docs/COSTS.md` is what a thing is worth. This is what happens after you agree
to pay it.

A production queue in Rise of Nations is a fixed array of twenty-byte records
hanging off a building. Queueing an item charges its price **immediately**,
writes down what was charged, and starts a counter at zero. Every frame the
building runs, that counter climbs by a constant. When it reaches the item's
time, the building tries to hand the item over; if it can, the entry is
removed, and if it cannot, the entry sits at full progress and tries again next
frame.

That is the whole shape. Everything else is which constant, which time, and
what "tries to hand it over" means.

Not in it: the tech tree's prerequisites, which decide whether a type may be
queued at all; the market; and what a *building* under construction does, which
shares `BuildData::construct_time` with this document but is otherwise its own
mechanic. Those are surveyed at the end and specified elsewhere.

**How this was established.** Symbol names, struct layouts and field offsets
come from `game/sbl/rise.pdb`. Behaviour comes from reading the original with
Ghidra, with those symbols applied. Nothing is transcribed; see
`docs/DECISIONS.md` entry 7.

**Confidence.** High for the spine — the queue record's layout is the PDB's own
`QueueItem` rather than an inference, and the queue, charge, clock, completion
and cancellation paths are each read end to end at their consumers. High for
the time formula's base and ramp, which are confirmed against the designers'
own column comments in `unitrules.xml`. High for the four loading scales, each
read at its own loader line. **Lower for the modifier tail** on `train_time`,
which is one expression repeated about thirty times; the individual predicates
are enumerated rather than each separately derived. The one arm of it that is
**built** is the British — and that one is diff-backed twice over on run58's
Dock clock, which is a different standard from the rest of the tail. What
remains open is listed at the end.

A blind second reading (`docs/audit/2026-08-20-production.md`) doubly
confirmed every number above and overturned several of the *predicates* around
them — which building the parallel-slot rule belongs to, what a blocked head
lets through, and what completing the first of a unit type actually produces.
Those corrections are landed below and marked where they changed what an
earlier draft said. Where the decompile had to settle a devirtualised `is`
call whose argument Ghidra dropped, the audit did it from the raw bytes; this
document cites the audit for those.

**Where the implementation is.** `crates/sim/src/cities/production.rs`. Every constant
below is re-read from the user's own install by
`cargo run -p rondata -- <install>`, which fails if any has drifted.

---

## The queue record

`BuildData` carries two fields:

```
+0x82  uchar        queued        how many entries are live
+0x88  BuildQueue   build_queue
```

and `BuildQueueData` is a length and a pointer:

```
+0x00  int          queue_size    capacity
+0x04  QueueItem *  queue
```

`QueueItem` is twenty bytes and the PDB names every field of it:

```
+0x00  int       job_counter    progress, in hundredths of a frame
+0x04  short     type
+0x06  short[3]  good           resource indices, -1 for none
+0x0c  short[3]  cost           amounts actually paid
                                two bytes of tail padding
```

**Three pairs, for a price that has six slots.** `Type::load_cost` writes a
six-element array keyed by resource letter (`docs/COSTS.md`), and
`BuildQueue::set_queue` copies it into the entry by walking those six slots,
skipping any whose amount is zero, and **returning early once it has written
three**. Slots it does not reach are padded with `good = -1` and `cost = 0`.

So a queue entry remembers at most three of the six resources it cost. Nothing
in the shipped data spends four, which is why this is invisible in a stock
game and load-bearing in a modded one — and it decides exactly what a
cancellation gives back, because the refund path reads these three pairs and
nothing else.

**A slot past `queued` keeps the bytes the last entry there left** (item
4222). `Build::unqueue@006207c0` calls `BuildQueue::un_queue@00630ad0` only
when the slot is not the last (`:169`), and `un_queue` is one `memcpy` of
the entries above it down by a slot; then `queued` drops. Nothing clears
the vacated slot: the old last entry stays there, twice when it was copied
down, until `set_queue` lays the next entry at `queued`. One write comes
first: `Build::unqueue` zeroes the removed slot's `job_counter` after the
cancel's skip-forward, so a removed **last** entry leaves its bytes with
`job_counter` 0 (run1583's `0/2000` on 987, a lone Citizen finished). Only
`BuildQueue::walk_data@006305f0` reads past `queued`, since it walks every
slot of the array: the checksum's builds line. Diff-backed by run1581's
packet: the minted game's AI Town Center `1/2000` holds Citizens at 25, 26
and 27 food, finishes the first on 99, and on 100 its slots read 26, 27
and 27 with `queued` 2. In the crate the slots are `Queue::vacated`, every
lay goes through `Queue::lay`, and `Sim::checksum_builds` walks them
(`docs/CHECKSUM.md` §24.3).

**A cleaned queue copies nothing down** (item 5532). `Build::clean_queue@00620b60`
is a body of its own: each round it takes entry `queued − 1`, zeroes that
slot's `job_counter`, takes the counts down, repays the price when asked and
lowers `queued`. Its `memcpy` wants an entry above the one removed, and there is
none, so every slot keeps its own type and price. Nor can the refund's
skip-forward move, since it starts at `queued`. `build_masks & 0x40` clears on the
way out, an empty queue's too. Diff-backed by run2867: who 4, defeated on 1801 with
Citizens at 31 and 32 queued at `4/2000`, leaves 31 in slot 0 and 32 in slot 1.

---

## Queueing charges the price

`Build::queue_up(type, flag)` returns 0 on success and 1 on refusal, and sets
`BuildData::queue_fail` to say why.

**Research is queued at one library.** Before anything else, if this building
is a library and is not `LeaderData::get_first_library`, the entire call is
forwarded to that first library. Every research job in the game therefore lives
on one building's queue, no matter which library the order was given to.
`Build::unqueue` forwards the same way, and `Build::do_queue` returns at once
for a library that is not the first — so a non-first library's own queue never
advances, and **the parallel-slot rule below is a rule about that one
building.** `get_first_library` walks the owner's building list from its
lowest index and returns the first library that is active, stands in a city
and is not unassimilated; a library queue_up with no such building refuses
outright.

Then two gates, in this order:

- **`can_pay_cost`** — the type's own affordability check, described in
  `docs/COSTS.md`. Failing sets `queue_fail = QUEUE_COST`.
- **`BuildData::could_queue(type)`**, which sets `queue_fail = QUEUE_SUCCESS`
  and then:
  - `can_make(type, 1)` — can this building make this at all. Failing sets
    `QUEUE_CANT_TRAIN`.
  - `queued < queue_size`. Failing sets `QUEUE_FULL`.
  - one special case: a **University** (`0x1a4`) queueing a **Scholar**
    (`0x34`/`0x35`) refuses when its **existing** queued scholars plus
    current gatherers exceed six, also as `QUEUE_FULL`. Six admits one more;
    seven refuses before charging (item 1445). (An earlier draft called
    this a dock's six-fishing-boat rule; the `is` argument is `0x1a4` and the
    type test is `0x34 || 0x35`, which by position in the shipped files are the
    University and the Scholar.) Implemented by `unit_queue_has_room`, shared
    by admission, AI city offers, producer selection and the script gate.

Note what is **not** here: the population cap. A player at the cap can queue
freely. What the cap stops is further down, at completion.

`queue_size` is decided in `Build::init`: **20** for a building whose
`build_flags` say military trainer or training building, **10** for one with
`build_flags & 0x08000000`, **2** for everything else, and `BuildQueue::init`
accepts only those three. ~~`crates/sim/src/cities/production.rs` still takes the
capacity as an input, because the flags that choose it are a building-type
system the simulation does not have.~~ **The flags exist now**
(`docs/DATALAYER.md`, "The derived words no column carries"): all three are
derived at load and checked against the program's own values, so
[`sim::build::queue_capacity`] answers this exactly and `City::init_build`
calls it. `production.rs` still takes the number as an argument, which is now
only a parameter rather than a seam.

Past the gates:

```
if game.semaphore bit 11: cost = [0, 0, 0, 0, 0, 0]    # the scenario editor
else:                     cost = type.pay_cost(...)     # charges the stockpile

slot = queued
queued += 1
set_queue(slot, type, cost, 0)      # zeroes job_counter, records ≤3 pairs
num_queued[type] += 1
```

`pay_cost` both debits the six resources and reports what it debited, and that
report is what lands in the entry. **The price is charged on queue.** This
closes the question `docs/COSTS.md` left open: not on start, not on
completion — on queue, and the entry remembers the amount rather than the
recipe.

A handful of counters move alongside: per-production-building tallies used by
the AI, `ages_queued` and `epochs_queued` on the leader, and — for a queue that
was empty — an extra zeroing of slot 0's counter.

---

## The clock

`Build::process` calls `do_queue(0)` **once, every frame the building is
processed** — it returns before the call only for a building that is not
`is_active`~~, or, in the subclasses, one that is neutralized~~ (none ever is:
`docs/RECGAME.md` §283). There is no
phasing modulo here, unlike the per-unit upkeep in `docs/ATTRITION.md`, and no
gating on the building's index. The head of every live queue in the game
advances on every frame. (An earlier draft said "unconditionally"; the two
gates above are the only conditions, and both readings agree on "every frame
the building is processed".)

`Build::do_queue(i)` then returns at once in two cases, and otherwise does four
things.

**The two early returns.** A library that is not the player's first library
returns (unless the entry is `DISBAND`), which is the other half of the
forwarding above. And a **missile silo** (`is(0x208, 1)`) whose `inside_down`
is non-negative and whose entry is a unit type with the availability bit set
returns without advancing — a silo with a missile already garrisoned does not
build the next one. ~~Neither is modelled; the second is recorded under what is
not established.~~ The second is built (item 2412, `Sim::advance_slot`, `docs/AI.md`
§222: run853's `1/2018` holds its second ICBM at 0 while the first is inside).

**It picks an accelerator**, by what kind of thing the entry is:

| entry | constant |
| --- | --- |
| a building type, or `DISBAND` | `ACCEL_CONSTRUCT` |
| a unit type whose availability bit is set | `ACCEL_TRAIN` |
| anything else — research, and the first of a unit type | `ACCEL_RESEARCH` |

All three ship as `1/1` and load as **100**. They are debug knobs; the
designers say so in the file, in a comment that ends "for main line game adjust
times individually -- BR". A global `ai_speed` above 1 multiplies the chosen
accelerator, which is a game-speed control and a cheat, and is noted in
`docs/MOVEMENT.md` as a possible desync of exactly the same kind.

**It advances the counter**, comparing before it adds:

```
target = ObjectData::train_time(this, type)
done   = target <= job_counter          # evaluated on the OLD counter
job_counter = min(job_counter + accel, target)
```

Because `done` is read before the increment, an item takes one extra frame past
the one on which its counter first reaches the target: the frame that lands on
the target sets it, and the next frame observes it. A `train_time` of exactly 1
is special-cased to complete immediately.

**At a library — and only at a library — it recurses into the next slot**,
when `i + 1` is below both `queued` and `LeaderData::get_building_cities()`.
That function counts how many of your cities contain a **library**. This is
the parallel-research rule: with the whole research queue living on the first
library, the number of library-holding cities is the number of that queue's
slots that advance at once. One library, one tech at a time. Four libraries,
four. The recursion happens before the handover below, so a deeper slot
completes in the same frame before the head does.

**But after the slot's own clock is read** (item 3329): `train_time` at
`do_queue:100`, the done test and the new counter at `:283`–`290`, and only
then the recursion at `:344`. So a deeper entry that completes on the frame
changes nothing a shallower one reads until the next: run963c's Library
`1/2005` finishes Electricity (slot 1, the Science epoch that shortens an
age by 10%) on 22935 and still advances the Industrial Age (slot 0) from
95300 to 95400 under the old target, finishing it on 22936. The crate reads
every slot's `(target, accel)` forward and then advances them in reverse
(`Sim::slot_plan`); **diff-backed**, the Dutch word 22935 → 23782
(`docs/AI.md` §267).

(An earlier draft stated the recursion unconditionally, and the implementation
applied it to every building — a barracks owned by a player with four library
cities advanced four entries at once. The recursion sits inside `do_queue`'s
third `is(0x1b3, 0)` branch, the library test; the audit settled the dropped
argument from the bytes. **Every other building advances slot 0, and slot 0
only** — with the one exception below, which is not a fan-out but a redirect
when the head is stuck.)

**And when the counter is done, it hands the item over** — the next section.

---

## Time

`ObjectData::train_time(type)` is the price document's `get_cost` with the
units changed: a base, a ramp against how many you already have, then a long
tail of national, wonder, government and technology modifiers. It returns
`max(1, t)`.

### The base, and the research step

Two virtuals, chosen by one bit:

```
if type is a unit type and the leader's availability bit for it is CLEAR:
    base = type.research_time(player)
else:
    base = type.time(player)
```

and those are:

```
TypeData::time(player)          = job_time * 100
TypeData::research_time(player) = time(player) * RESEARCH_TICK_PREMIUM >> 8
UnitTypeData::research_time(p)  = TypeData::research_time(p)
                                    * research_premium_time >> 8
```

This is the mechanic every Rise of Nations player knows without having a name
for it. **The first one of a unit type you build is a research job**, and it is
a research job in both senses at once: it takes `RESEARCH_PREMIUM_TIME` longer,
and — because `do_queue` tests the same availability bit — it advances at
`ACCEL_RESEARCH` rather than `ACCEL_TRAIN`. Every one after it is a train job.
The same bit drives both, so the two can never disagree.

`RESEARCH_PREMIUM_TIME` ships as `2` for 356 of the 364 unit records, and as 1,
3, 4 or 5 for the other eight. So researching a unit usually costs twice its
build time.

The `time` path has one branch of its own: a spell type the leader does not yet
have returns `res_time * 100` instead, which is the same "research it first"
idea for spells.

### The ramp

For a unit type whose availability bit is set — that is, everything past the
first — three lines:

```
t   = UNIT_RATE_BASE * t / 100
cap = t * 3
t   = num_units[type] * job_extra_time * UNIT_RATE_PROGRESSION + t
t   = min(t, cap)                       # with both terms guarded non-negative
```

`num_units` is the leader's live count of that unit type. It is reached as
`leader + 0x56fe + type * 2`, which is not a separate array: `num_units` is
`ushort[352]` at `+0x5762`, unit type ids start at `0x32`, and
`0x56fe + 0x32 * 2 = 0x5762`. The compiler folded the subtraction into the base
pointer. This identifies the first of the two per-type count arrays
`docs/COSTS.md` listed as unknown; the second, at `+0x5a22`, is `num_queued`,
`ushort[806]`, which `queue_up` increments and `unqueue` decrements.

**And only the first of the two appears here.** The price ramp sums
`num_units + num_queued`, so ordering five hoplites at once makes each one
dearer than the last. The time ramp reads `num_units` alone, so those five all
take the same time. Order five and you pay a rising price for a flat wait;
build them one at a time and you pay the same rising price for a rising wait.
Nothing in the data suggests that asymmetry is deliberate, and it is the
original's arithmetic either way — `docs/DECISIONS.md` entry 15.

**The ramp is inside the availability branch, and that matters more than it
looks.** `UNIT_RATE_BASE` is applied here and nowhere else, so a *research*
job — the first of any unit type — is not scaled by `6/5` at all. A Citizen's
first costs `JOB_TIME` doubled by `RESEARCH_PREMIUM_TIME`, a flat hundred
frames, and produces no citizen (see "Completion"); the first one *trained*
costs `JOB_TIME` stretched by a fifth with nothing yet owned, sixty; the next,
ramped once for the one standing, sixty-seven and a half. The twenty percent
every trained unit pays does not apply to the one that unlocks it. (An earlier
draft had the second order at sixty-seven and a half, because it also had the
research entry delivering a unit.)

`UNIT_RATE_BASE` ships as `6/5` and `UNIT_RATE_PROGRESSION` as `3/4`, both
scaled by 100, so 120 and 75. `job_extra_time` is the `JOB_EXTRA_TIME` column,
`1/10tsx` for 360 of 364 records and `0/10tsx` for four, loaded as 10 and 0.

So for a Citizen, whose `JOB_TIME` is 50:

| | hundredths | frames | seconds at 15 fps |
| --- | --- | --- | --- |
| base × `UNIT_RATE_BASE` | 6000 | 60 | 4.0 |
| per citizen already owned | +750 | +7.5 | +0.5 |
| ceiling, 3× the base | 18000 | 180 | 12.0 |
| citizens at which the ceiling binds | | | 16 |

The ceiling is the same shape as the price ramp's four ceilings and a good deal
blunter: one multiplier, three, for everything. Build time at most triples.

### The tail

Roughly thirty modifiers follow, all of the same three shapes —
`t = t * 100 / (K + 100)` to speed up by K percent, `t = K * t / 100` to scale
directly, and a plain `t * num / den` for the handful written as shifts. Which
of them apply depends on the tech tree, the wonder list and the nation roster,
none of which the simulation models yet, so `crates/sim/src/cities/production.rs`
takes the tail as an ordered list of those three shapes rather than as thirty
predicates — the same call `docs/MOVEMENT.md` made for `speed`. They are
enumerated here rather than each derived:

- **Nations.** Japanese barracks and carriers, Chinese citizens (with an
  `_INSTANT` variant that returns 1 outright), British ships, archers and
  anti-air, French siege and special units, German aircraft and submarines,
  Roman legions, Mongol stables, Greek research, Lakota razing.
- **Wonders.** Angkor Wat on research, Statue of Liberty on ground units,
  Porcelain Tower on ships, Space Program on aircraft, and the
  **Supercollider** — wonder `0x21d` — which zeroes research time entirely for
  everything that is neither a unit nor a building. (An earlier draft named
  `0x21d` the Pyramids; by position in `buildingrules.xml` the Pyramids are
  `0x20e` and `0x21d` is the Supercollider, whose whole point in the shipped
  game is free research.)
- **Governments and technologies.** Monarchy at two levels, Socialism,
  `TROOPS_FASTER` and `RESEARCH_FASTER` as a three-quarters multiplier,
  `SPIES_GENERALS_CREATED_FASTER` as a half, `INSTANT_UNIT_BONUS` returning
  `ACCEL_TRAIN * 5 - 1` so the item completes in five frames.
- **Rares and upgrades.** Cotton, wool, uranium, relics, and the ship, troop
  and vehicle speed upgrade counts as a `(10 - n)/10` factor. Cotton takes
  `COTTON_CREATION_SPEED` (25%) off a unit whose trainer is the Barracks, the
  Stable or the Dock by equality, after the speed-upgrade step — built,
  diff-backed on the Barracks arm (`docs/AI.md` §256).
- **Generals.** "The President" on both buildings and units.
- **Lobby and handicap.** The tech-cost setting as 2/3 or 3/2, a handicap as
  `(200 - h)/200`, and the Conquer-the-World Great Thinker card, applied once
  per card in a loop.
- **A catch-up discount on ages and epochs**, which is the interesting one:
  the game counts how many other players are ahead of you, weighting an
  opponent double and a teammate single, and scales the time by
  `(2N - ahead + 2) / (2N + 2)`. Falling behind in ages makes catching up
  cheaper in time, automatically. The Greek research bonus is applied after
  this, and only on this path.
- **A catch-up discount on ordinary technologies** too, which the earlier
  draft omitted: for a tech that is neither an age nor an epoch,
  `n = TypeData::count_discovered()` — how many players already have it — and
  if `n > 0`, `t = (P - n + 1) * t / (P + 1)` with `P` the player count. The
  Greek bonus does not apply here.
- **A science speedup**, `TECH_SCIENCE_SPEEDUP` percent per level of science
  above the tech's own level — `t -= (epoch[3] - level) * TECH_SCIENCE_SPEEDUP
  * t / 100`, written as the `-0x51eb851f` magic multiply *added* to `t`, so
  it is a truncated term subtracted rather than a `(100 - pct)` scale. Three
  things separate it from the price side's `calc_science_discount`, and each
  is worth stating because two of them look like the other function and are
  not: the constant is `TECH_SCIENCE_SPEEDUP`, a second `Tuning` entry that
  merely ships at the same ten; `level` is the tech's `AGE` column **raw**,
  with none of the price side's plus-one for a plain tech; and it is gated on
  `level < epoch[3]`, so falling behind costs nothing in time where the price
  side turns the same distance into a surcharge. For a **unit or building**
  research job — a type whose availability bit is clear — `level` is not the
  type's own, since only a tech record has an `AGE`, but its first
  prerequisite's: `TypeData +0x30` is `preq[0]`, `TechTypeData +0x1c8` is the
  column, and a negative `preq[0]` reads as level zero.
  `crates/sim/src/cities/production.rs`'s `science_speedup`, and **diff-backed** —
  see "The record, diffed".
- **An unassimilated-city penalty** at the very end, applied to everything:
  a building in a city whose owner's race is not the player's, while the
  assimilation flags say so, takes `t = t * 5 / 4`. Then the `max(1, t)`.
  A Disband's time takes it twice, on the inner call and on the outer
  (`docs/RECGAME.md` §288).

**The tail is partitioned, and the partition is load-bearing.** `train_time`
reaches the research-only block — `RESEARCH_FASTER`, Angkor Wat, relics, the
Great Thinker loop, the handicap, the lobby tech-cost setting, the science
speedup, the Supercollider zero — only when the type is a technology or a unit
or building type whose availability bit is **clear**; a train job jumps over
it to the common tail. The train-only block — `UNIT_RATE_BASE`, the ramp, the
national unit bonuses, `TROOPS_FASTER`, the speed-upgrade counts, cotton, wool,
`SPIES_GENERALS_CREATED_FASTER`, Monarchy, Socialism, the unit wonders,
Kremlin and `INSTANT_UNIT_BONUS` — is reached only with the bit set. Since
`crates/sim/src/cities/production.rs` takes the tail as an ordered input, **the
caller must never feed a research-only modifier to a train job or a train-only
one to a research job.** The full order, spot-checked against the decompile, is
in `docs/audit/2026-08-20-production.md` §3 O7.

### The tail's first caller: the British arm (2026-09-01)

`Sim::queue_target` now builds a train tail as well as a research one, and
the partition above is what it obeys — a researched type gets the national
block and no science speedup, a research entry the reverse.

**Only the British arm of the national block is built**, and that is a scope
claim rather than an omission. `ObjectData::train_time@006508c0` runs ten
national arms in a fixed order; nine of them belong to nations no capture on
disk plays, so each would be a predicate nothing could falsify — and the
audit's standing lesson is that the predicates, not the arithmetic, are
where a reading goes wrong. The British arm is the exception: **player 1 is
British on both East Indies captures** (`tribe 11` in run38's `PLAYER`
block), and it is what the AI's Dock clock is measured against.

The arm is three tests inside one `has_tribe_bonus(0xb)`, in this order:

```
if domain == 1 (sea):    t = t * 100 / (BRITISH_SHIP_SPEED + 100)
if is(0xaa)   (Bowmen):  t = t * 100 / (BRITISH_ARCHER_SPEED + 100)
if is(0x119)  (AA gun):  t = t * 100 / (BRITISH_AA_SPEED + 100)
```

`domain` is `UnitTypeData +0x218` — the same field the German air arm reads
as 2 and `LeaderData::get_ships_speed_upgrade` reads as 1. The two lineage
roots are `TypeIndex` ids, not names: `0xaa` is **Bowmen**, the Archers
line's root, and `0x119` the **Anti-Aircraft Gun**. `BRITISH_SHIP_SPEED` and
`BRITISH_AA_SPEED` both ship as **33**; `BRITISH_ARCHER_SPEED` ships as
**0**, so that middle test is live and inert at once — `t * 100 / 100`. The
anti-air constant is one constant with two readers: this one and
`Wall::update_construct_time@0063d560`, which `crates/sim/src/cities/build.rs`
already had.

**Starting the tail at the British arm is exact here rather than
approximate.** Everything the original applies before it is absent from this
game: the lobby handicap is `0` on both players in run38's dump, and The
President, the Mongol stable, the Japanese barracks and carrier and the
Chinese citizen are all other nations' powers, gated by the same
`has_tribe_bonus` this player fails. What comes *after* it — the rares, the governments, the unit wonders — is
unbuilt and listed under what is not established; the speed-upgrade counts
are built (below), and `TROOPS_FASTER` is exact by absence.

**The speed-upgrade step** (item 1365, 2026-09-30). Two steps after the
British arm — past the French, German and Roman arms, other nations'
powers — `TROOPS_FASTER` takes three-quarters off a type whose `role` has
`0x10000`; its one prerequisite is `Disable` in the shipped `TECHBONUSES`
(row 105), so no player holds it and skipping it is exact. Then, off the
listing (`00650f74`–`0065104b`), one `if`/`else if` chain:

```
if domain == 1 (sea):                 n = get_ships_speed_upgrade()
elif obj_masks & 0x20  (F, foot):     n = get_troops_speed_upgrade()
elif obj_masks & 0x1000 (M, mounted): n = get_troops_speed_upgrade()
elif obj_masks & 0x200000 (V):        n = get_vehicle_speed_upgrade()
else: skip
t = (10 - n) * t / 10                 # 0065102d, the 0x66666667 divide, truncating
```

`obj_masks` is the type's `+0x1e4`, the `OBJ_MASK` letters
(`docs/COMBAT.md` §3); the domain is `+0x218`, the British arm's. Each
counter (`LeaderData::get_ships_speed_upgrade@006da800`,
`get_troops_speed_upgrade@006da850`, `get_vehicle_speed_upgrade@006da8a0`)
walks three bonuses and counts **every** one `has_preq` answers — not a
leading run — and the `BUY_SELL` arm each carries compares that bonus
against types its loop never reaches, so it is dead. In the shipped
`TECHBONUSES` the troops' ladder is rows 58–60 (Herbal Lore, Medicine,
Pharmaceuticals — the same three as the line-of-sight ladder, rows 61–63,
`docs/VISION.md` §2), and the ships' and the vehicles' are rows 64–66 and
76–78 (Forage, Supply, Logistics both). **A Citizen is foot** (`FCWP`), so
a Citizen trains a tenth faster per level, exactly as a Barracks unit
does. A sea type that carries `F` takes the ships' ladder and no other.

`crates/sim`'s `Sim::train_tail` carries the step and `Roles::ships_speed_preq`,
`troops_speed_preq` and `vehicles_speed_preq` the ladders.
**Diff-backed, the troops' arm only** (run547): who=1 takes Herbal Lore on
9782, and its next trained Citizen — `1/2022`'s, queued at 38 owned, at the
ramp's ceiling of 18,000 — completes at **16,200**, on frame 10144; block
10144's `queue[0].job_counter` is 16200 and block 10145's queue is empty.
Without the step it ran to 18,000, the Citizen `1/89` was born eighteen
frames late, and the third map's word at Toughest stood at 10144. The
ships' and vehicles' arms are the same arithmetic on a predicate no
capture on disk has been shown to reach.

---

## Completion, and what the population cap actually stops

When `do_queue` sees `done`, it pins the counter to the target, calls
`Build::finished(type)` and reads the sign of the answer.

```
if type is a unit type and the availability bit is SET:
    if pop_cap < type.control_cost + leader.control:   return 0
    if it is a caravan and count >= caravan limit:      return -1
    if it is an aircraft and the pad is full:           return -1
    train(type)
    return 1
if type is a spell the leader has:   cast it;            return 1
if type is a building type:          (the construction path)
otherwise:
    Leader::gain_tech(type, x, y, 1, 1)                  # sets the bit
    return 1
```

**The first of a unit type completes as a technology, and trains nothing.**
A unit-type entry whose availability bit is clear falls past every branch
above to `Leader::gain_tech`, which sets the bit — `BitMask::set` on the
leader's `tech` mask at `+0x6c0c`, the bit this whole document turns on — and
returns 1. No unit is placed. The pop-cap, caravan and aircraft checks are
inside the bit-set branch, so a research entry is subject to none of them
either. The player then queues again, and *that* entry is the first train job:
`ACCEL_TRAIN`, `UNIT_RATE_BASE`, the ramp. (An earlier draft was silent on
this and the implementation spawned a unit from the research entry, so the
first order of a type yielded both the bit and a unit. It yields the bit.)

`Build::train` itself is short. `Objects::init_unit` places the unit at the
building's own position and returns its index, or a negative on failure;
`Unit::go_inside` then puts it *into* the building, so every unit is born
garrisoned and leaves by the ejection path — **except a scholar trained at a
university, which stays in it** (`docs/CITIES.md` §6.5.2: the exit block's
`is(0x1a4)` arm re-reads the trained type's `is_scholar` and compares
`gather_max` against `num_inside(1)`). Stance and gather-point orders are
applied on the way out. `finished` returns 1 whether or not `init_unit`
succeeded, so a placement failure still removes the entry.

The caller reads the sign, and what it does with it differs between the
library and everything else.

**At a non-library building:**

- **positive** — `Build::unqueue(i, 0)` removes the entry, with no refund. If
  the entry was a train job and the building's `build_masks & 0x40` — the
  **infinite-queue** flag — is set, the bit is cleared, `queue_up(type, 0)` is
  tried, and the bit is set back on success; `unqueue` clears it when the
  queue empties. ~~Not modelled.~~ Built and diff-backed: "The infinite
  queue" below (item 877, run285).
- **zero or negative, at any slot but 0** — nothing. The entry stays at full
  progress and the attempt repeats next frame.
- **zero or negative, at slot 0** — the entry stays, and the building looks
  for a *different* slot to advance this frame instead. First
  `BuildQueueData::get_next_non_unit`: the lowest slot from 1 up whose entry
  is not a unit type, or is a unit type whose bit is clear — **the first
  research entry**, or a Disband, which is no unit type (`docs/RECGAME.md`
  §291) — and if there is one, `do_queue` runs on it. Only if there
  is none, the queue holds at least two, and the answer was **negative**, the
  building tries `get_next_helicopter` (at an Airbase, `is(0x1bf, 0)`) or
  `get_next_non_caravan` (anywhere else), and runs `do_queue` on that. A
  redirected slot that is itself done and refused does nothing further, by the
  "any slot but 0" rule.

**Built for the Airbase's arm** (item 1905, `docs/AI.md` §198, run790's `1/2011` on
3767): `Advanced::Limited` is the negative answer, and `Sim::process_queue`
runs the first Helicopter behind a head the pad refuses. ~~The non-Airbase
`get_next_non_caravan` is not modelled.~~ Built by item 2107 (`docs/AI.md`
§211, run834's Market `1/2019` from 2996), with the caravan arm of
`finished`.

(An earlier draft said zero means "nothing happens" and that "a pop cap blocks
the whole queue". It blocks every *train* entry behind it; a research entry
behind it advances, one frame per frame, and completes. The negative case's
non-caravan / helicopter search is a second fallback after the research
search, not the first response.)

**At the first library:** `finished()`, then `unqueue(i, 0)` if the answer is
non-zero and the building's `+0x8 & 1` is set. There is no redirect — the
library's parallelism is the `get_building_cities` recursion above, which runs
whether or not the head is done. Note the quirk: a *negative* answer at a
library removes the entry too. With shipped data a library queues only
technologies, whose answer is always 1, so the quirk is unreachable.

**This is what the population cap does.** `docs/COSTS.md` asked what stops the
queue rather than the spawn, and observed that `check_population` has no
queue-aware variant. It does not need one. `do_queue` calls
`LeaderData::check_population` too, but only to raise a message and bump a
counter — the accelerator it picks afterwards is `ACCEL_TRAIN` either way, so
**progress runs to completion at the cap and then stalls there**, at 100%,
paid for, indefinitely. The unit appears on the frame after a citizen dies or
a house goes up. Which is exactly what the interface shows a player.

The distinction between 0 and -1 is still worth keeping: both let a research
entry through, but only -1 — a caravan or aircraft limit — goes on to let a
non-caravan or a helicopter through as well.

---

## Cancelling refunds exactly what was paid

`Build::unqueue(i, refund)`.

With `refund` set — which is the player cancelling, as opposed to the item
completing — it first **walks forward while the next entry has the same type**.
Cancelling one of a run of five identical items therefore removes the fifth,
not the first, so the one in progress keeps its progress. Then:

```
job_counter = 0
num_queued[type] -= 1                 # and the category counters
if refund: unpay_cost(i)
un_queue(i, queued)                   # memcpy the tail down one slot
queued -= 1
```

`Build::unpay_cost(i)` adds each of the three stored `(good, cost)` pairs
straight back into the stockpile, skipping any whose good is -1. Not a
recomputed price — the recorded one.

Completion calls `unqueue(i, 0)`, so it neither refunds nor skips forward.

Two consequences. **A discount that arrives while an item is queued cannot be
harvested by cancelling**, because the refund is the number that was paid.
And a cost with four or more non-zero resources would be partly non-refundable,
by the three-pair limit above.

---

## Science re-prices the queue in place

`Build::refund_cost(i)` has exactly one caller: `Leader::gain_tech`, and a
narrow one. When the tech just gained is an **epoch** whose `techtype` category
is 3 — the science line — and the game is past frame 0 and the player has a
first library, `gain_tech` walks **that library's queue** and re-prices every
entry that is a tech type other than the one just gained, where it sits,
handing the difference back. (An earlier draft said "every queued item"; unit
entries in a barracks are never re-priced, and `refund_cost` reads the tech
type's age at `+0x1c8`, so it is only meaningful for a tech entry anyway.)

For each of the three stored pairs, with `d` the number of science levels
above the tech's own level:

```
base = cost * 100 / (100 - TECH_SCIENCE_DISCOUNT * d)     # undo the old discount
new  = base - (d + 1) * TECH_SCIENCE_DISCOUNT * base / 100  # apply one more
stockpile += cost - new
cost = new                                                # remember the new price
```

`TECH_SCIENCE_DISCOUNT` is 10 percent. The entry's stored `cost` is updated in
place, so a later cancellation refunds the *new* price, and a second science
level re-prices from there.

This is the sharper half of the answer to `docs/COSTS.md`'s question about
discounts arriving mid-queue. Cancelling cannot profit from one. Sitting still
can, and does, automatically.

---

## Four scales in one mechanic

`docs/DECISIONS.md` entry 14 says a constant's scale is a fact about the one
line of the loader that reads it, established one constant at a time. This
mechanic is the strongest evidence for that rule so far, because it uses four
different conventions at once and the file does not distinguish them.

| constant | loader | `1/1` arrives as |
| --- | --- | --- |
| `ACCEL_TRAIN`, `ACCEL_CONSTRUCT`, `ACCEL_RESEARCH`, `UNIT_RATE_BASE`, `UNIT_RATE_PROGRESSION` | `get_fraction(name, 100)` | 100 |
| `RESEARCH_PREMIUM`, `RESEARCH_TICK_PREMIUM` | `get_fraction(name, 0x100)` | 256 |
| `TECH_SCIENCE_DISCOUNT`, `TECH_SCIENCE_SPEEDUP` | `get_item` | as written |
| `JOB_EXTRA_TIME` (per unit record) | parsed by hand | 100 |

The last is not in `Constants::init` at all and does not go through
`String::fraction` either. The unit-type loader reads the text, runs `_wtoi` up
to the `/`, runs `_wtoi` after it, treats a missing slash as a denominator of
1, and computes `(numerator * 100) / denominator` inline. `1/10tsx` becomes 10.
`RESEARCH_PREMIUM_TIME`, two lines away in the same loader and two integers
apart in the same struct, goes through `String::fraction(s, 0x100)` and becomes
512 for the `2` that 356 records carry.

Nothing about how a value is *written* predicts any of this. Only the consumer
does.

`sim::tuning::Slot` gains a `Ratio100` variant for the first row, and adding it
turned up a bug in how the existing one was checked. The drift check used to
rescale through `Fx`, dividing a Q16.16 value by 256 to reach 8.8. That is
exact for `3/2` and for every other denominator `Ratio256` happens to use, and
it is not exact in general: `6/5` is 78643 raw, `78643 * 100 / 65536` is 119,
and the original computes `6 * 100 / 5` as 120. A fifth is not a dyadic
rational, so no binary fixed-point representation carries it.

`Scalar::fraction(scale)` now reproduces `String::fraction` directly —
`num * scale / den`, denominator one when the value is written without a
slash — and both slots go through it. The check was one constant away from
reporting a false drift for twenty years' worth of tuning, and it reported one
the first time it was asked a question with a five in the denominator.

---

## The record, diffed (2026-08-30)

Until this date every claim in this document rested on a reading plus one
hand-transcribed frame. The dump carries the whole thing —
`BuildQueue::log_data` writes `queue_size` and then all `queue_size` slots,
each as `type`, `job_counter`, `cost[0..2]`, `good[0..2]`, under a
`BUILDQUEUE` block inside `BUILDDATA`, with `BuildData::queued` beside it —
and nothing parsed it.

It is parsed now (`rondata::gamelog::QueueItemDump`) and diffed whole:
`run39_s_build_queues_are_the_original_s_clock` compares every building of
both players on every one of run39's 1,851 frames, `queued` and then the
first `queued` slots' every field. **33,631 fields, of which 21 disagreed** —
four times further than the sync word reaches on that map. So the clock (the
accelerator, the compare-before-add, the cap at the target), the charge, the
per-entry price ramp and the handover are the original's on the record, not
merely on the reading.

**The 21 were the science speedup, and are now 1.** They were twenty
consecutive frames of `1/2005: queued ours 1 theirs 0` — the AI's library,
holding an entry the original had already finished. The AI queues Written
Word and City State at frame 2 and both are `JOB_TIME 200`, so both start at
20,000 hundredths. Written Word is itself the Science epoch, so while it is
being researched `epoch[3]` is zero against its own level of zero, the gate
`level < epoch[3]` is false, and it takes the full 20,000 and lands on 201.
From 202 the player is a Science level ahead of City State's own zero, so
City State's target is 18,000 and it lands on **382**. This simulation
applied no speedup, charged the second entry 20,000 too, and emptied the
queue on 403.

That is what makes the speedup diff-backed rather than read: the twenty
frames are not a coincidence of magnitudes, they are exactly ten per cent of
one `JOB_TIME 200` entry, on the frame the level arrives, in a record that
pins the counter to the hundredth. The one field still disagreeing is on
frame 1851 — the capture's last — at `1/2000`, and is unrelated.

The floor is pinned in `rondata::diff`: `first >= 1851`, `wrong.len() <= 1`.

### On every capture (2026-09-01)

The loop above lived inside its own test for two days, so the record was
compared against **one** dump — run39's, which is 1,851 frames. It is
`diff::compare`'s now, which means every capture the harness reads gets the
queue, and the ledger `docs/QUEUE.md` item 87 asks for should count captures
as well as fields.

The first thing that bought was the headline. run58 is the same game at
5,200 frames and had never had its queues looked at: **109,435 fields**, of
which the earliest wrong one is the AI Dock `1/2010`'s `job_counter` on
frame 4461 — ours 8,500 where the original caps at 8,481, followed by
twenty-eight frames of `queued ours 1 theirs 0`. Everything before it
agrees, hundredth for hundredth, from the frame the job is queued. That is
what says the divergence is the **target** and not the decision or the
accelerator, and it is the whole of what "diff the whole record" is for:
nobody had to guess which of the three it was.

The assertion is scoped to before the word, as run58's other two are —
past it the two streams are running on draws that are nobody's, and the
238 fields that disagree there are all `1/2010`'s and all downstream of
`Unit::think_fish`.

## The infinite queue (item 877)

`WallData::build_masks & 0x40`, the player's repeat-production button
(`Options::exec@007188c0`'s option 0x40 on a selection of buildings →
`GroupOut::issue_buildmask@00708820` → `CommandManager::issue_buildmask@
00941f80` → `CommandPackage::process_buildmask@00947680` →
`Group::action_buildmask@006fc9a0`). `docs/GOLDEN.md` §33 is the chapter
and run285 its capture; every clause below is diff-backed there unless it
says otherwise.

**The gate.** `WallData::valid_buildmask@0063e2a0` admits 0x40 on a
member whose `BuildData::can_infinite@0062d4d0` answers: the building is a
training building (`BuildTypeData::is_training_building`, `build_flags &
0x80000000` on the root type) and **a train job is queued there**, an
entry whose type is a unit type with its availability bit set. A research
entry, a technology and an empty queue do not admit it (under the
emulator; run285's second press, on an empty queue, leaves 4096).
`action_buildmask` then **toggles** the bit off the first admitted
member's state, whatever the command's `set` (`docs/GOLDEN.md` §32).

**The re-queue.** In `Build::do_queue@0061e410`, once `finished` answers
> 0 for slot `i`:

```
was_train = the entry was a unit type with its bit set before `finished`
word      = build_masks                      # 61ec24, before the unqueue
unqueue(i, 0)                                 # clears 0x40 if queued -> 0
if was_train and word & 0x40:
    build_masks &= ~0x40
    if queue_up(type, 0) == 0:                # paid; appended at the end
        build_masks |= 0x40
```

So the finished unit's type goes to the **end** of the queue at its
current price, the bit survives the queue emptying under it, and a
re-queue the stockpile refuses leaves the bit off with the queue as it
is. run285: the Bowmen out on 1060 and re-queued at 0, 46 timber and 56
wealth, 4160; out again on 1272, refused on 19 wealth, the queue empty and
4096. A research entry's completion (`gain_tech`) never re-queues.

**A closing first Library hands its queue on** (item 3969, `docs/GOLDEN.md`
§175, run1540): `Build::close` cleans every other building's queue, but a
Library that was its owner's first at entry appends its queue to the next
`get_first_library` answer, progress and price kept and no count moved,
and refunds it only when none is left. `clean_queue` takes each entry's
`num_queued` off by its own type, a technology's at its `TypeIndex`.

**The other clears**: `Build::clean_queue@00620b60` (a closed, captured
or defeated building's queue) clears the bit when it empties, reading-only;
`Build::action_unqueue@00620280`, the player's cancel, clears it first,
and for a single cancel returns without removing the entry — the first
cancel on an infinite queue only turns it off. **Diff-backed by run292**
(item 884, "The player's cancel" below): 4096 and the entry kept on 842. No AI function reads or writes the bit, and no dump before
run285 holds it on any building.

**The command that fills the queue** is `CommandPackage::process_queue_up@
00948230` → `Group::action_queue_up@006fdbb0(type, num)`: the members are
sorted by `queued`, least first, then `num` times over each live, finished
member gets `Build::queue_up(type, 1)`, whose answer is not read (a missile
silo asks `can_carry(type)` first). Diff-backed on two Barracks by run304 ("The command on a selection of
buildings" below). The research arm — a unit type whose
bit is clear, or a technology — goes through `LeaderData::researching` and
one building with an empty queue first; ~~it is read and not built~~ built
and staged in "The player's research" below (item 883).

**In the code**: `production::Queue::infinite` is the bit, and
`Queue::unqueue` clears it on the empty queue; `Sim::can_infinite`,
`Sim::requeue_infinite` and `Sim::action_queue_up` are in
`crates/sim/src/cities/production.rs`; the 0x40 arm of `Sim::action_buildmask`
is in `air.rs`; `do_queue`'s read-before-unqueue is `Sim::advance_slot`'s
`Handover::Trained` arm. The harness compares the bit beside 0x80.

## The player's cancel (item 884)

`CommandPackage::process_unqueue@009466f0` → `Build::action_unqueue@
00620280(p)`. The command is `CommandManager::issue_unqueue@00942c40(b,
p)`, 15 bytes `[who][o][p][uid]` and **no `group`**, so it seats nothing
in the pool (`docs/COMMANDS.md` §3). `docs/GOLDEN.md` §34 is the chapter;
every clause below is read off the listing and run under the emulator, and
says when a capture backs it. **run292 backs every arm but −5 and −10**:
a slot inside a run (702), a slot across two types (762), a single cancel
on an infinite queue (842), and −1 on a two-type queue (1002), each on
its block with the refund of the recorded pairs, and no pool seat on any.

```
forward to the first library, as `unqueue` does, unless slot p is DISBAND
if queued == 0: return                         # the bit too is left
if build_masks & 0x40:
    build_masks &= ~0x40                       # and the console's feedback
    if p >= -1: return                         # a single cancel: nothing removed
if p <= -10:   while queued: unqueue(queued - 1, 1)
elif p <= -5:  repeat min(queued, 5): unqueue(queued - 1, 1)
else:          unqueue(p if p >= 0 else queued - 1, 1)
```

The interface's `p` is `Options::exec@007188c0`'s option 0xa6 `object`:
a slot, or −5 and −10 (`~PAPYRUS`) under its two modifiers.
`unqueue(i, 1)` is "Cancelling refunds exactly what was paid" above: the
walk over the run, the recorded pairs refunded, `num_queued` and the AI
tallies taken down (neither below 0), `queued` less one and the tail
copied down; a slot past the end is nothing.

**In the code**: `Sim::action_unqueue` in `crates/sim/src/cities/production.rs`
over `Sim::cancel`; `input::unqueue` is the command's entry, and the
recorded stream's `Unqueue` goes through it (no kept stream carries one).

## The player's research (item 883)

`CommandPackage::process_queue_up@00948230` → `Group::action_queue_up@
006fdbb0(type, num)` for a type that is not a train job: a technology, a
unit type whose availability bit is clear, or a building type with
`build_flags & 4`. `docs/GOLDEN.md` §35 is the chapter; the arm below is
read off the listing and run under the emulator with `Build::queue_up`
stubbed. **run296 backs it** on who=0's Library: one entry on an idle
Library (622), a second press refused by `researching` (642), the second
pass behind a busy head (652), a held technology refused by `can_make`
(852), the Science re-price and the cancel of the re-priced entry (1023,
1042), and the same technology queued again at the science discount
(1062). ~~The `num` clause and a two-member group are the emulator's alone.~~
**run300 backs the unit arm** (item 901, `docs/GOLDEN.md` §36) on who=0's
Barracks: Javelineers laid once at 80/80 with `num` 2 (622), and a second
press refused (642). A unit research is not refused by
`BuildData::can_make@0062db10`, which asks `researching` for a technology
only, and the price would have paid for a second entry. So both blocks
split their readings, and **the `num` clause is diff-backed** there. A
two-member group is still the emulator's alone. The finish's queue loop is
`docs/TECH.md` "The queue loop".

```
sort the members by queued, least first          # as the train arm
if LeaderData::researching(type, -1, 0, 0):      # 6fde39
    the console's player hears add_feedback; return
for pass in 0, 1:                                # num's slot, 6fe08a
    for each member, alive (+0xc) and finished (+0x4c):
        if pass == 0 and member.queued != 0: continue      # 6fe135
        if Build::queue_up(type, 1) == 0: return           # 6fe16b
```

So a research lands **once**, whatever `num` says (the train arm lays
`num` per member), on an idle member if one takes it and else on the
least-queued that does; a refusal goes on to the next member, and a
technology forwards to the first Library inside `queue_up` as every
research does. `researching` walks the player's buildings from 2000, each
whose `+0x4c` answers, and each entry of its queue: the type itself, or —
for a unit type, `param_4` 0 — an entry of a unit type `u` with neither
bit set and `type.is(u, 0)`. `queue_up`'s `can_make` then refuses a
technology already held (`has_tech`, the bit) or researching; the price
is asked before it (`can_pay_cost` at `vslot 0x84`, then `could_queue`).

**In the code**: `Sim::action_queue_research` (a technology) and
`Sim::action_queue_up`'s research arm (a unit type whose bit is clear),
over `group_queue_up::action_queue_up_steps` (swept, item 3330) and
`Sim::researching_unit`, in `crates/sim/src/cities/production.rs`; `Sim::queue_tech` carries `can_make`'s
held and researching refusals; `input::group_queue_up` maps a
technology's `TypeIndex`. A building type's arm is not mapped.

## The command on a selection of buildings (item 888)

A player's command on two or more buildings — a unit's button, the
infinite-queue button — reaches every selected building through one
`Group`. `docs/GOLDEN.md` §37 is the chapter and **run304 backs every
clause below** on two Barracks; the listing and the emulator came first.

```
process_group:  add each listed live object (Group::add; a repeat dropped),
                push_group(who, g, 1) once          # 0x94a6cf
action_queue_up(type, num), a train job:
    sort the members by queued (+0x82, unsigned), least first:
        for i < n-1, a pivot alive and finished:
            for j > i: swap if queued[j] < queued[pivot]   # 6fdd46, jbe
    repeat num times:                                        # 6fdf20
        for each member, alive (+8&1), finished (+8&4):
            queue_up(type, 1)            # the answer is not read, 6fe056
action_buildmask(mask):
    all_set = 1
    for each admitted member: set if it lacks the bit and all_set,
                              else clear it and all_set = 0
```

So `num` is laid **one entry a member a pass**, from the least-queued
member, and every entry raises the next one's price: run304's `num` 3 on
`[2007 (1 queued), 2008 (0)]` laid 53/41 at 2008, 56/45 at 2007, 60/50 at
2008 and 65/56 at 2007, the fifth refused on 9 timber (642). A member at
the sort's slot that is not finished is not a pivot but can be swapped
forward, and is never called (the emulator alone: no cheat leaves a
building unfinished). The toggle on `[on, off]` clears both (722).

**The pool.** The command's group is one record, `buildings 1`, listing
the buildings **in the command's order**, `speed` 0, and nothing is
written on a building. `Group::equals_group@00708000` compares the member
lists in order against `last_group`'s record: an equal group seats nothing
and keeps its stamp (762); the same two in the other order take a new
slot (742). A building-group slot is open to the next push
(`Groups::get_open_slot@006fa460`), so the squads trained after took
slots 0 and 1 from the two-member records (825, 876).
`CommandPackage::add_group@0094bb60`'s own reuse test is an ordered
compare too: 760's press sent the three-byte reuse.

**In the code**: `group_queue_up::action_queue_up_steps`'s sort and passes
and `Sim::action_buildmask`'s rule were already the reading's;
`Sim::push_command_buildings` (`garrison.rs`) and
`Sim::push_buildings_group` (`group.rs`) seat the group, and
`push_building_group`, the AI's one-building push, goes through it.

## The trained aircraft: an Airbase keeps it (item 915)

`Build::train@0062f9b0` asks the **trainer's** type for `CARRY_AIR`
(`obj_masks` `J`, `+0x1e4 & 0x200`, at `62fac0`) before any exit, and that
arm calls no `Unit::come_out@00617c10`. `J` is on two building types, the
Airbase and the Missile Silo (`buildingrules.xml`, `GJ` both), which is
this crate's `Sim::is_hangar`. `docs/GOLDEN.md` §38 is the chapter and
**run308 backs it**: a Biplane trained at `0/2007` on 1746 is inside the
base, behind `0/8` in its chain (`inside_up 8`), with no order and
`mana_burn` 0, and stays so to 2069; `do_launch` passes it over on every
block.

```
train(type):   init_unit at the building's point; go_inside(this)
    if trainer's type & CARRY_AIR:                       # 62fac0
        options.rebuild = 1
        gather points (+0xcc) == 0:                      # 62fadf
            if unit.is(HELICOPTER 0x136): come_out(0)    # no limit test: item 1019
            (else: nothing -- the unit stays inside)
        else, the unit not a missile and not unit_flags & 0x20:
            each gather point: add_air_patrol_order(point, this, who, 1)
                               (or a waypoint on the order it has)
        else: the first point -- a strike on an enemy building there,
              or a patrol over it
    else: the ordinary exit (gather_inside, the scholar's arm, come_out)
    unit_masks &= ~0x4000000                             # 62fc17
```

**Under the emulator first** (a scratch script on `tools/emu/callfn.py`,
the unit and type through stub vtables): with `CARRY_AIR` and no gather
point, `init_unit`, `go_inside(2007)`, `is(0x136, 0)` and no `come_out`;
with one gather point, `add_air_patrol_order(x, y, 2007, 0, 1)` — the
action bit — and no `come_out`; without `CARRY_AIR`, `come_out(0)`.
~~A helicopter over the base's limit comes out~~ Any helicopter trained
with no point comes out: the limit test is the invalid point's alone
(item 1019, "The Helicopter and the missile under a point").

~~**The gather point's arm is not built** (SEAM): its writers are
`Build::add_gather_point` and `Build::clear_gather`, reached from the
player's `issue_gather_point`, `Options::do_clear_gather`,
`Group::action_city_gather` and the scenario functions. No capture issues
one, so every building on disk has none. run312 issues five, on two
Barracks and a City (§ "The gather point", below), and none at an Airbase,
so this arm is still unreached.~~ **The gather point's arm is built**
(item 947, `docs/GOLDEN.md` §41, run344): § "The gather point", "The
Airbase", below. The helicopter's over-the-limit arm and the missile's
and helicopter's first-point arm are not.

**What stands**: the Biplane's birth point, (11640, 13944) there against
the base's own (11616, 13920) here — `Unit::init@00612100`'s seat, parked
646, and the plane never leaves the base to read it.

**In the code**: `Sim::build_train` (`cities/queue.rs`), the hangar test before the
exit. Test: `air::launch_tests::an_aircraft_trained_at_an_airbase_stays_inside_with_no_order`,
made to fail with the arm dropped, which also re-parts run308 on 1745.

## The gather point (item 928)

The player's rally point. `docs/GOLDEN.md` §39 is the chapter, and
**run312 backs every arm below that says so**. The emulator's table is
there, and the capture's in `docs/RUNS.md`.

**The command.** `CommandManager::issue_gather_point@00941b20` appends
`16 [x][y][action][add_to_end]` behind a group of buildings.
`CommandPackage::process_gather_point@00948510` hands it to
`Group::action_gather_point@006ff1b0`. The action is 0 on the ground, 1
on a friendly object's point, 2 an enemy's, and 3 an object by
`(o, who)`. The Clear button is −1, −1, 0, 0. A member is live and
neither a University nor a Missile Silo. It takes the point when it
trains (`build_flags & 0x80000000`), has a garrison limit, or is a
Terracotta Army, Kremlin or Senate.

```
action_gather_point(x, y, action, add):
    x < 0 or y < 0: clear_gather on every member; done
    clamp (x, y) to the world
    add &= no member's head point is "inside"
    every member a City centre (COUNT_TYPE VILLAGE), action != 3:
        forest tile (& 0x30 == 0x30) -> the nearest own Woodcutter
        mountain (& 3 == 2)          -> the nearest own Mine
        find_building(…, 0x600): (x, y) = that building's point     # action kept
    building tile (& 3 == 3), !add, a member covers it:
        Terracotta/Kremlin/Senate: clear_gather(first member); done
        else inside = true
    each member (not an Airbase under action 3):
        add_gather_point(inside ? (-1, -1, 0), NEW : (x, y, action), add ? LAST : NEW)
```

**The snap's search** (item 5014, `docs/RECGAME.md` §20.1) is
`ObjectsData::find_building@0065d260(x, y, SEARCH_FRIENDLY, who, 0x600,
0, FILTER_TYPE, id, 0)`. ~~"within 0x600" world units~~: the radius picks
the ring, `(0x600 + 0x2ff) / 0x300` = 2, and the call walks the chains of
`circle_radius[2]`'s cells round the point's cell (`div_3_table[v >> 8]`),
measuring `vector_dist` of the **tile** offsets (`div_3_table[v >> 6]`),
which 0x600 never bounds; the later of two at one distance wins (`<=`).
~~Friendly~~ `SEARCH_FRIENDLY` is `Search::valid_search@0067daa0`'s case 1,
**the owner alone**, no ally; and the camp must be in use and finished
(vslots `+0xc`, `+0x4c`). run1974's capital rally on 15,602 snaps to
`0/2011` (8, 5) tiles off, 1,725 world units. A ring past 9 takes the
list arm, which no caller here asks for (`SEAM` in
`Sim::nearest_friendly_building`).

`Build::add_gather_point@00622e70` clears the list under `QUEUE_NEW` and
appends; `Build::clear_gather@00623180` empties it. The list is
`BuildData +0xb8`, with the count at `+0xc8`, and the dump prints it at
`BUILDS=7` as a second `length`, then `type`, `metric` and a
`GATHERPOINT` per point. **run312**: 2007 (1344, 12096, 0) on 618; the
City's forest click (3936, 28128) stored as its Woodcutter's (4224,
28608) on 652; 2008's click on itself (−1, −1, 0) on 702; 2007's point
replaced by (4224, 14208, 1) on 902 and emptied by the Clear on 1102.

**The trained unit.** `Build::train@0062f9b0`'s ordinary arm first asks
`BuildData::gather_inside@0046f180`, whether the head point is "inside".
If it is, the unit has room (`num_inside ≤ get_garrison_limit`, 10 when
the limit is 0), and it is not an Aircraft Carrier, it **stays in**. Then
`Unit::come_out@00617c10`:

- **the gather block** (`6181a3`..`618377`): for a captain whose host has
  points, not "inside", `UnitType::find_nearby_spot(head point, 0,
  0x600, 0x55555555)` finds the spot (`FILTER_NOT_ME` for a type with a
  `block_radius`). `find_angle(spot − building)` is stored in the unit's
  `angle` (`+0x50`) and in the exit sweep's bias, in place of south;
- **the routing** (`618b22`..`619fe2`), for a captain with no order,
  after the members' exits and 882's push of the squad. With one point,
  the last:
  - a building at the point (`find_any_building_at`, `FILTER_SEEN`):
    - a citizen builds it (its own, unfinished), repairs it (damaged), or
      gathers there (a gather building of its own, not a University,
      `action` ≠ 0);
    - then a friendly building with room the type can garrison, `action`
      ≠ 0, takes a `GARRISONORDER` down the squad (`QUEUE_LAST`);
  - otherwise a move: `ATTACK_TO` for an armed type (`+0x1e8`) whose
    stance is not 5 and that is made at a Barracks, Stable or Dock
    (`TypeData::where`, `+0x40`); `MOVE_TO` otherwise. A squad with a
    group goes through `Group::action_move_to(the free spot nearest the
    gather spot, QUEUE_LAST, set_angle, find_angle(target − exit),
    action)`, and a lone unit through `add_move_facing_order(the gather
    spot, …, QUEUE_LAST, action)`.

A member's own angle is `Unit::set_angle(host->angle)`, whose `reversing`
test flips its mirror past 90°. The captain's is the bare store, which
flips nothing.

**The two re-seats** (item 945). Before it orders anything, the routing
may sweep the captain round its trainer's **land** exit ring again
(`UNIT_TRAIN_DISTANCE` to `UNIT_TRAIN_MAX_DISTANCE`, step 0, no boat arm,
no dying-building zero) under `FILTER_ALL`, and
`Unit::set_new_location@005f8d20(·, spot, 1, 1)` moves it there. The
members stay where the exit seated them.

- **At a building point** (`61923e`..`619381`): when `find_any_building_at`
  finds a building at the last point, whatever it goes on to order. The
  bias is `find_angle(that building − trainer)`, the register pair at
  `6192e4`/`61930b`, and **not** the gather block's bearing to the free
  spot beside it.
- **In the lone move arm** (`619ea2`..`619f86`): the bias is
  `find_angle(the gather spot − trainer)` (`619ee5`/`619efa`). That is
  the exit's own bearing, so a lone unit the first re-seat moved is put
  back.

`FILTER_ALL` takes `find_nearby_spot`'s general path
(`ObjectsData::find_unit_with_radius@00659890` and its ordered twin,
`docs/COLLISION.md` §5.2.1), `orders::Coll::All` here. ~~Its seeker is
exempted **as an untested assumption**~~: **the seeker counts** (item
955, run338). `FILTER_ALL` skips `Search::valid_filter` (`659a1a`), the
only reader of `(not_o, not_who)`, and the search argument is never read
(`Search::valid_search(·, 0, …)` answers 1, `6599d4`): every player's
live, on-map unit is a candidate, the one asking too. A re-seat whose
first candidate is the spot the unit stands on moves it one candidate on.

**run312**, on the units they move:
- the Bowmen `0/17` (point on 2008): the exit's bearing is 0x4a590000,
  and the exit puts the captain at (3336, 14376), where its members are
  seated. The re-seat's bearing is due east, and it puts the captain at
  (3384, 14232) on 1060, as the original does;
- the Citizen `0/10` (point on the Woodcutter): put back at (3576,
  29976) on 760 by the lone arm's re-seat.

The reading 928 booked was that the original refuses the whole first
ring. It is dead: under the agreed bias, theirs is the sweep's 61st
candidate, on open ground.

**run312**, each on its birth block:
- the Hoplites `0/11`..`0/13` out north-west on 856, each a
  `GROUPATTACKTOORDER` under one group to (1368, 12120);
- 2008's Hoplites kept inside from 953;
- the Bowmen `0/17`..`0/19` out east on 1060, each a `GARRISONORDER` on
  2008, inside on 1079;
- the Citizen `0/10` out north-east on 760 with a plain `MOVEORDER` to
  the Woodcutter's spot (4248, 28632) and no gather order: the snapped
  point keeps action 0. It gathers of its own accord from 984.

**An object as the first gather point (item 4646).** Player 3's factory
2045 has a type-3 node naming unit 27. When trainee 34 leaves on 9601,
the exit search starts from the named object's current position. The final
routing still has the node's original pair of numbers and the free point
found by that search. In the original, the trainee emerges at
(10872,20760) and receives a move to (8952,21240). Replacing the node
with a ground point at unit 27's position produces the same destination
but puts the trainee 240 units south of the original exit. All eleven
lines of run1824 match through 10000 with the object node preserved.
[Factory rally comparison](journal/2026-11-24-item-4646.md)

**The other arms** (item 955, `docs/GOLDEN.md` §40, run338):
- **The list is walked from its head** (`618c10`..`61918f`).
  `add_gather_point` under `QUEUE_LAST` appends at the tail and the head
  stays the first point (the emulator), so the exit and `gather_inside`
  read the first. Every point after the head is replaced by its own free
  spot (`find_nearby_spot(point, 0, 0x600, 0, 0x55555555, FILTER_NOT_ME)`,
  `618c3d`), and a point with none is passed over. Every point but the
  last is a waypoint, `MOVE_TO`, `QUEUE_LAST`: a squad through
  `Group::action_move_to` to its own free spot round it (`619091`,
  `6190ce`), a lone unit through `add_move_facing_order` (`619129`). Each
  leg's angle is from its origin: the exit, then each waypoint's target
  (`61912e`..`61913e`). run338's 2008 squad: a `GROUPMOVEORDER` to (5208,
  12696), then a `GROUPATTACKTOORDER` to (5016, 11160), on 953.
- **The third re-seat**: at a last point ~~with no building~~ with no
  building, or after the building arm while the routing is still open
  (`come_out:1441` → `LAB_00619aa7`; item 4921, `docs/RECGAME.md` §17.1),
  `find_unit_with_radius(point, ·, who, 1, ·, FILTER_SEEN, who, 0)`
  (`619ab2`) finds a unit whose body covers the point (of several, the first
  of the point's own cell's chain: `docs/RECGAME.md` §249), and the captain is
  swept round the ring from `find_angle(that unit − trainer)` (`619b6b`/
  `619b92`). run338's `0/13`, its point on the Chariot `0/10`: (2376,
  14808) on 858. An armed captain and an enemy found take attack orders
  down the squad instead of the move (read, not built).
- **An unseen unit at the point** (item 4641). The lookup tests whether
  the trainee's owner currently sees the candidate. In run1822 the original
  returns no unit for player 3 at (14731,7289). With the filter open it
  returns Merchant 4/16, 53 units from the point with a body radius of 96.
  Skipping that extra placement leaves 3/23 on its first exit spot when the
  lone move searches again. The trainee itself occupies that spot, so it
  finishes at (12552,10584), exactly as recorded in run1786.
- **A re-seat's spot is the leg's origin**: the building arm's and the
  third re-seat's outputs are copied into `[esp+0x2c]/[esp+0x54]`
  (`61936d`, `619bf6`), so a squad's move angle is measured from where
  the captain now stands.
- **A squad's target is a squad placement**: `Unit::find_nearby_spot(spot,
  0, −1, …, 0, 1)` (`619e5c`), `uber_unit` 1, whose default span is `min +
  0xc0 + 4 × ((uber − 1) × guy_spacing / 2 + big_radius)`
  (`find_nearby_spot`'s decompile, lines 52–54). Beside the Chariot,
  run338's `0/13` is sent to (2424, 15672). With nothing near the point
  (run312's Hoplites) it is the unit placement's spot.
- **A citizen's gather and build arms, measured**: run338's `0/12` (its
  point on the Woodcutter, action 1) takes a `GATHERORDER` on `0/2001`,
  flags 4, and `0/16` (its point on a Lookout site) a `BuildOrder` on
  `0/2009`, flags 0, each on its birth block and alone on the stack.

**The Airbase** (item 947, `docs/GOLDEN.md` §41; **run344 backs every
arm here**). Under `build_masks & 8` and `is(0x1bf)`,
`Build::add_gather_point` re-orders every live air unit of the owner homed
at the base (`UnitData::home_base@00609dc0`: the building it is in, or its
air order's home) from the whole list on every press: the first point
`add_air_patrol_order(point, base, 1)`, the action bit, the rest appended
to the patrol's arrays, an action-3 point a strike; the old air order's
`cruising_alt` and `sharp_turn` go into the patrol when either is
non-zero. `QUEUE_NEW` and the Clear run `clear_gather`'s half first: a
plane on the map is sent home (`add_strafe_order(−1, −1, base, 0,
QUEUE_NEW, 0)`), one inside loses its orders and leaves `launching`.
`Build::train`'s `CARRY_AIR` arm gives a plane trained there the same
patrol and leaves it inside for `do_launch`. The patrol walks its points
(`do_air_patrol`, ORDERS §34.5). run344: `0/6`, `0/7`, `0/8` on P1 with
flags 4 on 1602, `[P1, P2]` on 1702 with `0/6`'s 1800 carried, `0/6`'s
waypoint 1 on 1741, the Biplane on `[P1, P2]` from its birth on 1746 and
out on 1747, the strafes home on 1852. In the code: `Sim::add_gather_point`,
`clear_gather`, `home_base`, `Sim::build_train`, `AirPatrolOrder`'s points
and `do_air_patrol`; five tests in `air::launch_tests`.

**In the code**: `crate::rally` (`Sim::action_gather_point`,
`add_gather_point`, `clear_gather`, `gather_inside`, `gather_exit`,
`gather_route`, `gather_reseat`), with `Building::gather`; `Sim::come_out` and
`come_out_place` (`garrison.rs`); `Sim::build_train`'s "inside" arm
(`lib.rs`). The entry is `rondata::input::group_gather_point`, and
`input::Stream` applies a recorded one (run7's, 1184). Seven tests in
`cities_tests`, each made to fail by a mutation of its arm.

**What stands on run312**:
- ~~the Bowmen's exit point~~: the building point's re-seat, above
  (item 945);
- the group move's id (parked 676's first) and `Unit::init`'s seat and
  `form` (parked 646).

**Not established, and reading only**:
- ~~a list of more than one point: the waypoints before the last, and
  whether `gather_inside` and `come_out` read the head or the tail after
  a `QUEUE_LAST` (`add_gather_point` moves `+0xcc` back to the old tail)~~:
  "The other arms" above (item 955, run338); ~~a waypoint with `action` ≠ 0
  stays reading only~~: its verdict is built (`Sim::gather_waypoint`,
  `docs/GOLDEN.md` §162, item 3915), and run1509 diffs one arm of it — a
  Citizen's gather end at a camp with room; the others are read only;
- ~~action 3 (the Airbase's strike: `action_gather_point`'s own loop, then
  `Group::action_flight` → `Group::action_launch_flight@006fbfb0` for the
  building group)~~ ~~and the Airbase's arm of `add_gather_point` /
  `clear_gather` under `build_masks & 8`~~ (built and captured, item 947,
  "The Airbase" above): ~~run under the emulator, not built and not
  captured; so is a point after an action-3 one, appended to a patrol the
  strike has closed~~ — "The launch commands" below (item 976): a point
  after an action-3 one is a fresh patrol that ends the strike;
- ~~an enemy at the point (the attack arms)~~ — **an enemy's building at
  the last point is built** (item 4557, `Sim::gather_enemy_building`,
  `come_out@00617c10` `61994e`..`619a9f`): an armed trainee (`+0x1e8`)
  ends the routing there. With the point's `action` 0, stance 5 sends
  the squad's group (or a lone trainee) to the point under `MOVE_TO`,
  any other stance under `ATTACK_TO` unless the type `is_siege` (the
  type's vslot `+0x10c`); either is `QUEUE_NEW`, `set_angle` 0 and no
  action bit, to **the point itself** (the pushes at `619a04`), never
  its free spot. A siege type, a lone trainee of a squad type, or any
  `action` ≠ 0 takes `add_attack_order` on the building down the
  `o_down` chain. **Diff-backed** on the group arm by run1786: the
  2017 sample's Bushi `3/15`, `3/16`, `3/28` (`TI` 158) out of the
  person's Barracks `3/2041` on 6927, whose point (4433, 30955) is on
  player 2's `2/2010`: the group `263 197`'s `ox`/`oy` on 6928 is the
  point (ours had been the squad sweep's 48-grid centre, 4440/30936),
  and the members' orders carry flags 1. The stance-5, lone, siege and
  attack-order arms are one reading. **Not established**: an enemy
  **unit** at the point (`619c10`..`619d6f`), the caravan's trade arm,
  and `find_any_building_at`'s seen filter (an unseen enemy building is
  found here);
  ~~the third re-seat (`619aa3`..`619be7`: a unit found at a ground
  point)~~ (built, item 955), ~~with the lone arm's second sweep~~ (built,
  item 945);
- ~~whether `FILTER_ALL` exempts the seeker: a lone unit trained under a
  ground point is the capture that tests it~~: it counts (item 955,
  run338's three Citizens);
- a citizen's repair arm (read and built, not captured); ~~its build and
  gather arms~~ (captured, run338);
- the Terracotta Army and the Kremlin beside the Senate (wonders with no
  ident here), and `find_building`'s own metric (the nearest here).

On a successful training exit the trainee's queued-exploration flag
clears after its rally orders are built. The single scout 3/136 on
run1844 retains the explore order and starts it normally. This is a
write at the end of training. The scout's ordinary shift-queued moves
still set the flag. [Training exit](journal/2026-11-26-item-4715.md)

## The launch commands (item 976)

`docs/GOLDEN.md` §42 is the chapter and run358 its capture. A selection
of buildings that holds an Airbase turns the player's two air orders into
orders for **the planes standing inside**:
- **a right-click on the ground** is a **launch patrol**, not a gather
  point: `WorldMap::on_right_up@008c7050:240` and `Console::
  execute_at_cursor@007c6630:3230` issue `CommandManager::
  issue_launch_patrol@00941860(group, x, y, queue, shift, ctrl, alt)` for
  a selection holding an `AIRBASE` or a `MISSILESILO`, and
  `CommandPackage::process_launch_patrol` hands it to
  `Group::action_launch_patrol@00703580`;
- **a right-click on an enemy in air range** (or on another base) issues
  `CommandManager::issue_flight@00941d40` on the building group itself,
  and `Group::action_flight@006fb260`'s `buildings` arm is
  `Group::action_launch_flight@006fbfb0`. There is no
  `issue_launch_flight` in the executable.

**The choice.** Both walk each member's `inside_down` chain, the planes
in the order they came in, and pick **one** plane unless shift (or
`QUEUE_LAST`, for the patrol) takes every one:
- skipped: a plane not air, busy (`UnitData::is_busy@0060a370`, a head
  cast here), a missile (the patrol), outside the ctrl/alt filter (alt
  keeps the Biplane line, ctrl the Bomber line), and **without shift, one
  still refuelling** (`mana_burn != 0`); a strike also skips one that
  cannot reach (`get_speed(x, y, 1) · mana` under the distance);
- the distance is **the base's** to the point or the target, **÷ 10 for
  the Biplane line** on a patrol (÷ 4 for the Helicopter line), **÷ 4 for
  the line the target calls for** on a strike (the Bomber line for an
  enemy building, the Biplane line for a unit or a target of one's own or
  a mutual ally), and **× 200 for a plane with an order**; the least wins,
  the first of equals;
- the patrol is `add_air_patrol_order(point, base, 1)`, with the action
  bit; the strike is `action_flight(o, whom, ATTACK, 0, 0, 0)` on a
  group of the chosen, §31's strike from inside a base or a strike's
  re-point.

**A strike while the rush rules bar war orders nothing, whoever owns the
target** (item 5528, `action_launch_flight:294`-`:302`): the `ATTACK` arm
inlines `Game::war_allowed` ahead of `valid_target`, with no `is_ally`
beside it, so every plane is passed over, for one's own and an ally's unit
too, with shift or without. `action_flight`'s own test (`6fbe61`), which
does exempt an ally's, is never reached from a building then. Run on the
original: `RUSH_RULES` 7 at age 6, the player's own target, shift 0 and 1,
`action_flight` never; at age 7, or with no rule, once. `MOVE_TO` asks
nothing.

**Action 3 at an Airbase** (`Group::action_gather_point@006ff1b0`,
`6ff34d`..`6ffa71`): each member that `is(0x1bf)` takes the point
`(captain, who)` — `QUEUE_LAST` under shift — and its hangar walk gives
every homed plane `add_strafe_order(o, who, base, 1, QUEUE_NEW, 0)`;
then `action_flight(o, who, ATTACK)` runs on the Airbases as a group, so
one plane inside is re-pointed with the action bit. A later point in the
list is a fresh patrol whose `close_orders` ends the strike (the walk's
patrol pointer is empty after a strike); `[P1, A3, P2]` writes P2 into
the dead patrol and leaves the strike. **A strike on one's own unit is an
escort** (`Unit::do_strafe@005eab00`'s ally arm, ORDERS §34.7).

**Under the emulator** (a scratch script on
`tools/emu/callfn.py`'s machine, out of git). `action_launch_patrol`,
`action_flight` → `action_launch_flight`, `action_gather_point` and
`Build::add_gather_point` ran unchanged on chapter thirty-two's hangar
(Airbase `0/2007`, `build_masks` 0x1088; the chain `0/8`, `0/7` Bombers,
`0/6` Fighter, `0/9` Biplane); `is_busy`, `mana`, `order_type`,
`GroupData::count`, `count_inside`, `valid_target`, the vtables' `is`,
`Group::clear`/`add`, the adders, `clear_orders`, `home_base`,
`get_order` and `make_valid` were hooked on a model of each plane:

| the call | what it did |
| --- | --- |
| launch patrol (11520, 7680), `QUEUE_NEW`, all four fuelled, no orders | `add_air_patrol_order` to `0/6` alone (÷ 10) |
| the same, `0/8` and `0/7` refuelling; or `0/8` on a patrol; or all four on patrols | `0/6` |
| the same, all four refuelling | nothing |
| `QUEUE_LAST` and shift, `0/8` and `0/6` refuelling | all four |
| `QUEUE_LAST`, no shift, the same | `0/7` and `0/9`: the fuelled |
| ctrl; alt | `0/8` (the Bombers); `0/6` |
| `action_flight(2006, 1, ATTACK)` on `[2007]`, an enemy building, all fuelled | `action_flight` on `[8]` |
| the same, `0/8` refuelling; both Bombers refuelling; the Bombers on strikes | `[7]`; `[6]`; `[6]` |
| the same, the chain `6, 9, 8, 7` | `[8]` (÷ 4 over the chain) |
| `action_flight(3, 0, ATTACK)`, a unit of one's own | `[6]` |
| shift | `[8, 7, 6, 9]` |
| `action_flight(2008, 0, MOVE_TO)`, a second base; `0/8` refuelling; shift | `[8]`; `[7]`; all four |
| `action_gather_point(3, 0, 3, 0)` on `[2007]` (`add_gather_point` and `action_flight` hooked) | `add_gather_point(3, 0, 3, QUEUE_NEW)`, then `action_flight` on `[2007]`, `buildings` 1, `(3, 0, ATTACK)`; `add_to_end` 1: `QUEUE_LAST` |
| the chain unhooked: A3 on `0/3`, then P2 appended | A3: each plane `clear_orders` and `add_strafe_order(3, 0, 2007, 0, 1, QUEUE_NEW, 0)`, `action_flight` on `[6]`; P2: each plane the strike, then `add_air_patrol_order(P2, 2007, 0, 1)`, closing it: a patrol over P2 alone |
| P1, then A3 appended, then P2 appended | each: a patrol over P1, then the strike closing it; P2 is written into the dead patrol, and the strike stands |
| A3 NEW with `0/6` on the map | `0/6` sent home first (`add_strafe_order(−1, −1, 2007, 0, 0, QUEUE_NEW, 0)`), then its strike |

The issuers under `tools/explore/command_oracle.py`'s fixture:
`issue_launch_patrol` appends a fresh group `[2007]` and a 25-byte
`launch_patrol` (type `0x0b`, `[x][y][queued][shift][ctrl][alt]`), 30
bytes in all; `issue_flight` on the same group a 25-byte `flight` with
`orders` 10.

**The listing settled the rest** (910, 964, 933):
- `action_launch_patrol` reads `alt` (`[ebp+0x1c]`) before `ctrl`
  (`[ebp+0x18]`): `is(0x11f)` then `is(0x130)` (`7036fc`..`70373f`). The
  fuel test is `shift == 0 && mana_burn != 0` (`703745`..`703763`), before
  the distance. The ÷ 10 is `0x66666667` and `sar 2` (`7037f0`), the ÷ 4
  of the Helicopter line `sar 2` with the sign's round (`703835`). The pick
  is `dist < best`, strict (`70389b`). `QUEUE_LAST` is 1 (`7038af`).
- **The distance is the base's, not the plane's** (`703775`..`7037b9`,
  `6fc3cb`..`6fc4a3`): the chain member's building at `-0x3c` and `-0x48`.
  So every plane in one base ties, and only the line's divisor and the
  order's multiple separate them. `action_launch_flight`'s is `vector_dist`
  inlined, to the unsigned `>> 1` of the `hi + lo/2` arm.
- `action_launch_flight`'s line (`6fc5b2`..`6fc661`): the target's owner
  equal to `leaders[who].who` (`+0x8`, the PDB's field list), or both
  `diplos` 2, asks `is(0x11f)`; else the target's vslot `0x18` —
  `Buffer::is_pending_load` (1) on a unit's vtable,
  `Window::get_button` (0) on a Build's — picks `0x11f` or `0x130`.
- The reach is the plane's own `get_speed(x, y, 1)` (vslot `0x17c`, the
  plane's point) times `UnitData::mana` (`6fc53e`..`6fc57e`).
- `add_strafe_order`'s fifth argument is `mandatory` (`+0x1c`) and its
  seventh the action bit: the hangar walk's strike is `mandatory 1`,
  flags 0 (`62304b`..`623078`); `action_flight`'s re-point writes
  `returning 0`, `mandatory 1` and the action bit (ORDERS §32).
- The escort's arm is taken when the target's owner is not negative and
  `is_ally` (vslot `0x30` is `Window::get_button`, 0).

**The other arms, under the emulator** (item 1009, `docs/GOLDEN.md`
§43; a scratch script on `tools/emu/callfn.py`'s machine, out of git).
`action_launch_patrol` and `action_launch_flight` ran unchanged on
chapter thirty-two's hangar with a Helicopter (`+0x2b4 & 0x20`, tank 0)
behind the four, a Missile Silo, V2s and a nuclear missile; the callees
hooked as 976's were, with `can_carry`, `valid_target`, `count_inside`,
`num_inside` and `current_age` added:

| the call | what it did |
| --- | --- |
| launch patrol, the fighters refuelling, the Helicopter full | the Helicopter: `close_orders`, `clear_partial_path`, `update_action`, a `MOVE_TO` to (13464, 9624) — the point's 48-unit cell centre — facing `find_angle(1824, −4320)`, the point less the plane's own position, flags 4, appended (÷ 4 beats the Bombers' ÷ 1) |
| the same, every plane refuelling but the Helicopter | the Helicopter's move |
| `QUEUE_LAST` and shift | a patrol each for the four, the move for the Helicopter |
| ctrl; alt; the Helicopter alone full | nothing; nothing |
| a V2 alone full | nothing (the missile skip) |
| ctrl and alt together | `0/6`: alt is asked first |
| launch strike alt, on a building | `[6]`; `0/6` refuelling: `[9]` |
| ctrl | `[8]`; the fighters refuelling: `[8]`; both Bombers refuelling: nothing |
| ctrl on `[2009, 2007]`, a Barracks beside the Airbase | `[8]` (the filter asks the group's `AIRBASE` count, not the member) |
| the Helicopter alone full | nothing: `mana` 0, reach 0; with a tank of 450, `[10]` |
| a silo of two V2s | `[11]`; not a valid target: nothing; the first with a live order: `[12]`; the first refuelling: `[11]` (no fuel gate for a missile); the first out of reach: `[12]`; shift: `[11, 12]` |
| a V2 and a nuclear missile, either order | `[12]`, the nuke: a base whose every active member holds one narrows to `is(0x13b)` |
| an Airbase holding the four and a V2 | `[11]`: a missile inside narrows the choice to missiles |
| launch patrol at the silo, a V2 | nothing |
| `action_flight(2008, 0, MOVE_TO)`, a second Airbase | `[8]`; `0/8` refuelling: `[7]`; the Helicopter alone full: `[10]` (no reach test); `can_carry` 0: nothing; alt: `[6]`; ctrl: `[8]`; shift: all four |
| `MOVE_TO` a Missile Silo with a V2 inside | nothing: `is(MISSILESILO)` and `num_inside` set both missile flags, and the arm refuses missiles |

**The listing** (910, 964):
- the Helicopter's move (`7038d1`..`703a49`, and `703aeb`..`703c49` for
  the one plane): `find_angle(x − plane.x, y − plane.y)` on the point as
  clicked (`7038e5`..`703928`), the destination `div_3_table[v >> 4] ·
  48 + 24` (`70396e`..`703982`), `+0x4c`/`+0x4e` the destination mod
  0x300, `+0x10`, `+0x18`, `+0x1c`, `+0x24` 0 and `+0x28`, `+0x34`,
  `+0x38`, `+0x44`, `+0x48` −1, flags `& ~1 | 4 & ~0x20`, `unit_masks &=
  ~0x4000000`, `+0xc0 = 0`. The patrol's sixth argument is the plane's
  own pointer (`703c64`), which `add_air_patrol_order` never reads.
- `action_launch_flight`'s flags (`6fc0bd`..`6fc203`): on `ATTACK`, each
  active member's `count_inside(NUCLEARMISSILE 0x13b)` sets the nuke
  flag, and a member without one clears the all-nukes flag and asks
  `count_inside(V2ROCKET 0x139)`; on any other order, a target that
  `is(MISSILESILO 0x208)` with anything inside sets both. Either flag
  sends a non-missile to the next plane (`6fc3ac`) and skips the ctrl/alt
  and fuel gates.
- the strike's `valid_target` (`6fc517`) refuses only under the V2 flag;
  a missile with a live order is passed over (`6fc681`..`6fc6ce`); the
  line's ÷ 4 and the × 200 are the planes' alone.
- the `MOVE_TO` arm (`6fc797`..`6fc80c`): not a missile, `can_carry`
  (`6483c0`: a Helicopter only into an Airbase; a plane not into a
  silo, and into a carrier (`0x15f`) exactly when it is of the
  `FIGHTERBOMBER` line (`0x134`); then its own home, or room under
  `num_aircraft_limit`), and `dist > best` from
  −1 (`6fc7f4`, `jle`).

**Built, and run358 backs it** (item 976, `docs/GOLDEN.md` §42):
`crate::airbase` — `Sim::group_action_launch_patrol`,
`group_action_launch_flight` and `gather_launch`, action 3's arm, which
`Sim::action_gather_point` calls for the group's Airbases — and
`do_strafe`'s escort (`crate::orders`). The entries are
`rondata::input::group_launch_patrol` and `group_launch_flight`. run358:
the Bomber `0/8` struck the Barracks on 2262, the Biplane `0/9` patrolled
P1 on 2282 with the Bomber `0/7` fuelled beside it, `0/7` and the
refuelling `0/6` patrolled P2 on 2297, all four struck `0/1` with `0/6`
alone flagged on 2307, and all four patrolled P3 alone on 2337; chapter
thirty-three closed at 2740. Four tests in `airbase::tests`, each failing
under its arm's mutation (§42's table).

**Built, and run362 backs it** (item 1009, `docs/GOLDEN.md` §43):
`Sim::launch_move`, `action_launch_flight`'s `MOVE_TO` arm, and ctrl and
alt through both entries (`rondata::input` passes the command's bytes).
run362: ctrl's patrol sent the Bomber `0/8` where the Fighter's ÷ 10
would have sent `0/9` (2262); alt's strike sent `0/9` where the Bomber
line's ÷ 4 would have sent `0/7` (2277); the right-click on `0/2008` sent
`0/7`, the first of two full planes, home there (2307, `returning` 1,
`mandatory` 1, flags 4), and it landed on 2474; ctrl's strike with only a
fighter full sent nothing (2314); the ground point re-ordered the three
homed at `0/2007` and not `0/7` (2322); `[P1, A3, P2]` left the strikes
standing (2352); alt at `0/2008` with a Bomber alone full there sent
nothing (2602). Chapter thirty-four closed at 2850.

**The approach home reads the base's height at 0 or above.**
`home_approach` stood for `check_fuel`'s `+0xc`, the base's `z_internal`,
with `find_tcoord_z` of the base's tile; but the `z_internal` a building is
born with is `SubObject::init@00662300`'s call, which pushes the fourth
argument 1 (`662369`), and `find_tcoord_z` answers 0 for a negative height
under it. `0/2008` stands on a tile of −42 and prints `z_internal` 0;
without the clamp `0/7`'s descent to it rolls −4 where the original holds
−2, on 2399. `pitch_aircraft`'s own ground reads push 0 (`5e8f17`) and keep
the negative height. A building's height is read the same way in
`crate::fight`'s targets (`z: tile_z(bd.pos.tile())`); no capture puts a
target building on ground under 0.

**The Helicopter's launch move is built from the emulator alone**
(`Sim::launch_one`): no capture holds a Helicopter (§43: who=0 has no
wealth or oil on this cast, and the interpreter does not apply the
`resource` verb).

**Not established, and reading only**: the Helicopter's flight after its
launch (item 1019 stages it: "The Helicopter and the missile under a
point"); the missile arms (`NUCLEARMISSILE`, `V2ROCKET`), whose narrowing
is emulated above and not built, and the rush rules; shift on `MOVE_TO`;
the × 200 for a plane with an order (a plane inside with an order is
refuelling on every block of these casts); the escort's search
(`find_new_bomber_target`'s ally arm and `find_new_air_target`, the
bomber's point search and nothing here); and `0/6`'s `mirror` on run358's
2314, whose writer is not read.

## The Helicopter and the missile under a point (item 1019)

`docs/GOLDEN.md` §44 is the chapter. The issuers are §43's, by their
`INDEX.tsv` rows; the arm is `Build::train@0062f9b0` (row 10495) and its
block `BuildData::get_first_gather@0046f140` (row 3910).

**`Build::train`'s CARRY_AIR arm for the two types the gather loop leaves
out** (the listing, `62fac0`..`62ff94`):

```
CARRY_AIR (62fac0): options.rebuild = 1
  the list empty (+0xcc 0, 62fadf → 62ff59):
      is(0x136), the Helicopter line → come_out(0)           # 62ff8f → 62feea: no limit test
  neither a missile (type +0x1e4 & 0x8000000, 62fb02) nor unit_flags & 0x20 (62fb0f):
      the num_gather loop ("The gather point", item 947)
  else (62fc47): the FIRST point (x, y)
      not is_valid (62fc6f → 62fe91): is(0x136) and num_aircraft_here(0) > limit → come_out(0)
      b = find_building_at(x / 192, y / 192, SEARCH_ALL, −1, FILTER_ALL, 0), its owner at objects +0x200
      b ≥ 0 and not the trainer (62fcb3, 62fcc7):
          is_enemy(owner) (62fce5):
              a missile, and the owner has_preq(MISSILE_DEFENSE_BONUS): return (62fd07, 62fd26)
              add_strafe_order(b, owner, this, who, 1, QUEUE_NEW, 1)   # a strike, the action bit
          can_carry(b, unit), b's vslot 0x10, not a missile (62fdff, 62fe1d, 62fe38):
              add_strafe_order(−1, −1, b, owner, 1, QUEUE_NEW, 1)      # a flight home to b
      not a missile (62fe68): add_air_patrol_order(x, y, this, who, 1)
  come_out answering non-zero → the unit dies, −1 (62fefa)
unit_masks &= ~0x4000000 (62fc17)                              # the defended return skips it
```

**Under the emulator** (`tools/emu/train_arm.py`, `hooks.py`'s harness:
every callee and vtable slot answered, the Airbase `0/2007`, the unit `0/10`):

| the list | a Helicopter | a missile |
| --- | --- | --- |
| empty, under or over the limit | `come_out(0)` | nothing |
| empty, `come_out` refusing | `die`, −1 | nothing |
| a ground point, or two | `add_air_patrol_order(x, y, 2007, 0, 1)`, the first point alone | nothing |
| a point on the trainer | the patrol | nothing |
| an invalid point, over the limit; under | `come_out(0)`; nothing | nothing |
| an enemy building | `add_strafe_order(2006, 1, 2007, 0, 1, 2, 1)` | the same |
| the same, the enemy defended | the strike | nothing; `62fc17` skipped, `unit_masks` keeps `0x4000000` |
| a base that carries it | `add_strafe_order(−1, −1, 2008, 0, 1, 2, 1)` | nothing |
| a base, `can_carry` or vslot `0x10` 0 | the patrol | nothing |

A Fighter under the same lists takes the gather loop: a patrol over each
point, an enemy building's included. **item 915's pseudocode was wrong
on the empty list**: its limit test is the invalid point's alone, and a
Helicopter trained with no point comes out at once. This crate kept it
inside (`Sim::build_train`'s SEAM).

**Every entry to each block** (`llvm-objdump` over `.text`, 965's rule):
`62fc47` — the `jne` at `62fb02` and `62fb0f` only, `62fc42`'s `jmp`
ending the block before it (1011); `62feea` — `62ff8f`'s `jmp` and the
fall from `62fee1`; `62fe91` — `62fc6f` alone; `62fdc6` — `62fce5` alone;
`62fd9c` — `62fd07` and `62fd26`. `Build::do_missile_launch@00622670`
(row 10428) has one call, `Object::do_launch@0064f3b0`'s at `64f454`,
taken while the building's `recharging` is not 0. The image's other two
calls to `get_first_gather` are `ScenarioFuncSet`'s, cut from v1.

**The silo's launch** (`Object::do_launch`, read; the emulator did not
run it): a missile whose order carries the action bit joins `launching`
(`ObjectData +0x44`) and sets the silo's `recharging` (`BuildData +0x7a`)
to the silo type's `+0x1f4`, RECHARGE, 30; `launch_frames` goes to 0.
While `recharging` is not 0, `do_launch` is `do_missile_launch` alone:
`recharging − 1`, and at 0 the first of `launching` leaves it,
`come_out(0)` and `Unit::process@00610bc0` (vslot `0x9c`) in the same
call. So the missile comes out on the thirtieth frame after the one its
order is launched on. The Missile Silo's `ATTACK` is 0 (type `+0x1e8`),
so `Build::do_attack`'s own decrement of the field never runs for it.

**The Helicopter's exit** (`Unit::do_spec_anim@005e5880`'s EXIT at an
`AIRBASE`, `5e59cb`..): two draws, `x` plus `rand % 11 − 197` and `y`
plus `rand % 11 − 5`, and its figure 200 over the ground.

**The writers and readers, counted by offset** (823, 869):
- the missile flag (`type +0x1e4 & 0x8000000`, in both the decompiler's
  spellings, by offset and by word): read in 47 functions of the export,
  written by the loader;
- `unit_flags & 0x20`: §43's count, 73 readers and the loader;
- `recharging` (`+0x7a`): written by `do_launch`, `do_missile_launch`,
  `Build::do_attack`, `Build::init`, `Build::activate` and two wonders'
  timers in `Build::process`; read by `do_launch` and `do_attack`.
  `BUILDS=7` prints it;
- `launching` (`+0x44`): `do_launch`, `do_missile_launch`, `clear_gather`,
  `Object::attempt_launch`, the constructor and `close`. ~~Not printed.~~
  Printed as the silo `OBJECT`'s `list[scan]` while a missile waits
  (run371, 2672..2701).

**The booking's mutations** (918): the gather loop's missile and
Helicopter exclusion in `Sim::build_train` dropped, and the launch
patrol's missile skip (`group_action_launch_patrol`) dropped: **1,121 of
1,121 sim tests pass** each time. No test holds either.

**Not reached by the emulator**: the flights after either arm — the
Helicopter's (`do_air_physics`'s `unit_flags & 0x20` arms, and
`bank_aircraft`, `pitch_aircraft`, `check_fuel`, `land_plane` and
`do_strafe`'s), and the missile's flight and blast; `do_missile_launch`,
read above. **And two callees the emulator hooked**, whose listing
corrects the rows above: a Helicopter's `add_air_patrol_order`
(`5e4363`..`5e43c5`) is `add_move_facing_order(x / 48, y / 48,
find_angle(point − here), 2, 0, QUEUE_NEW, action)` — kind 2 is
`ATTACK_TO` (ORDERS §1.2) — with no home; and a missile's
`add_strafe_order` is `add_air_attack_ground_order` at the target's point
(`005e48c0`'s head). Read after §44 was committed.

**A Missile Silo holds one missile at a time.** `Group::action_queue_up@006fdbb0`
asks a member that `is(0x208)` for `ObjectData::can_carry(type)@00645e00`
before each `queue_up` (`6fdfa2`..`6fe025`) and skips it on a refusal; at a
silo that is `UnitTypeData::is_missile@0061d430` and not
`ObjectData::has_nuke@00643d40`, which answers for a missile type in the
queue, and for a live missile of the player inside the silo or on a
`STRAFE` homed at it. `queue_up`'s own aircraft-limit test only warns;
`do_queue`'s silo return (the clock held while a missile is garrisoned,
"The two early returns") is a second gate, ~~and still not modelled~~ built by item 2412
(`docs/AI.md` §222).

**Built, and run371 backs it** (item 1019, `docs/GOLDEN.md` §44):
`Sim::build_train`'s empty list for a Helicopter, `exit_at_airbase`'s two
draws and 200 over the ground, `Sim::train_first_point` (the block at
`62fc47`), `add_air_patrol_order`'s Helicopter arm, and
`Sim::silo_takes`/`has_nuke` in `action_queue_up`. run371: the silo queued
one V2 of two (2227); the first Helicopter came out at its birth, 189
west of the base with its two draws (2445); the second, under P_h, took
the `ATTACK_TO` to (5784, 12312) with flags 4 (2659) and flew there.
Chapter thirty-five's word went 2445 → 2675, open. Five tests in
`airbase::tests`; §44 has the mutations.

**Not built, and run371 holds it** (parked with the word): ~~the
Helicopter's walk on its `ATTACK_TO` — its figure stands a frame before
it walks (2675) — and an idle Helicopter's drift~~ (built by item 1048,
"The Helicopter's flight" below: both are the separation); ~~the V2's strike from
the silo (the missile narrowing of `action_launch_flight`, the air attack
on the ground, `recharging` 30 and `do_missile_launch`) and its round, a
spline of 120 frames onto the target~~ (built by item 1050, "The missile's
launch and round" below); the round's blast on `1/2006` (2821).

## The Helicopter's flight (item 1048)

`docs/GOLDEN.md` §44 is the chapter; run371's `0/11` and `0/12`,
2674..2701, are the evidence. A type that **flies like a helicopter**
(`UnitTypeData +0x2b4 & 0x20`, `ai_load::uflags::HELICOPTER`) walks as a
ground unit does — `do_move`, `move_step`, `Guy::move` — with three
differences, each read off the listing and each diff-backed.

**A straight path.** The three planners return at a Helicopter's type
before they plan:
- `Unit::find_path@005fb910`: `testb $0x20, 0x2b4(type)` / `jne 5fbf4c`
  at `5fb96f`, the `xor eax, eax` return — straight, with no
  walkability test and no `path_recursion`;
- `PathFinder::find_wpath@00688fc0`: `same cell || +0x2b4 & 0x20` at
  `689110`, the goal pushed back as it was;
- `PathFinder::find_tpath@006897d0`: the same at `68990d`, tolerance 0.

So a Helicopter's move is its goal alone, and `move_step` flies it 75 a
frame along the bearing: run371's `0/12` (−55, −51) from 2677.

**The separation, `Unit::work@0060d180`'s tail** (`60dadd`..`60dc9f`,
after `do_job` on every path that reaches it):

```
unit_flags & 0x20, +0x8 & 1, inside_up < 0
  and the front order none or not is_air (UnitOrder vslot +0x30:
      `mov eax, 1` on the air orders, Window::get_button's 0 on the base)
v = find_unit(x, y, SEARCH_ALL, −1, 0x180, 1, FILTER_TYPE, type, 0,
              FILTER_NOT_ME, o, who)                 # is(type, 1); the nearest, ties last
(dx, dy) = project(find_angle(me − v), 0x30)          # ECX the angle, EDX 48
me → restrict(me + (dx, dy) / 2)   set_new_location(·, ·, 1, 1)   # sar: toward 0
v  → restrict(v − (dx, dy))        set_new_location(·, ·, 1, 1)
unit_masks &= ~0x10
```

**The search is for the type itself, not its line** (item 5593, `docs/RECGAME.md` §238, diff-backed by rows 2029 and
2027): `FILTER_TYPE`'s arm asks `is(type, 1)`, so a Helicopter and an Attack Helicopter pass and two of one type part.

Units work in `o` order, and the exit's own `work` runs inside
`come_out`, so on 2674 `0/12` steps and pushes `0/11`; on 2675 `0/11`
pushes `0/12` and `0/12` pushes back; on 2676 once more, and at 368
apart once more; at 515 they are out of reach. Every one of the dump's
twelve coordinates on 2675..2677 is the arithmetic's. The teleport puts
guy 0 on the unit (`param_3`) and its facing on the unit's (`param_4`):
that is why `0/12`'s figure stands on its unit on 2675 and takes
`Guy::move:59`'s arrival draw, and why `0/11` drifts (parked 1049).

**The figure's climb**, `Guy::set_new_location@005d86f0`
(`5d880b`..`5d884a`): for an air type with the flag, `z +=
clamp(find_data_z(x, y, 0) − z + 1000, −30, 30)`, then with `param_3`
`last_z = z` (`5d8859`). `Guy::move` writes `last_z = z` at its head
(`:47`) and ends its moving arm in `set_new_location(·, 0)` (`:190`), so a
Helicopter climbs 30 a frame walking and 30 a push: `0/12` 188, 248, 308
… to 727 over a lake bed at −273, `0/11` 158 → 278 over its three pushes.

**Built** (item 1048): `Sim::find_path`'s return, `find_wpath_from`'s
and `find_tpath`'s flyer arms, `Sim::helicopter_spread` at `Sim::work`'s
tail, and `Sim::helicopter_climb` in `set_new_location`'s guy half and
`process_movement`. Five tests in `airbase::tests`, three on run371's
own numbers.

**The push's angle** (item 4522, diff-backed by run1739's 4880): the
`param_4` arm is `Guy::set_angle(guy 0, +0x50, 1)` (`005f8d20:156`),
which writes the figure's `angle` and `last_angle` to the heading and
never the unit's `dest_angle` (`+0x58`). This crate snapped through
`Movement::set_facing`, which wrote `dest_angle` and left `last_angle`
mid-turn; `spread_to` is `set_new_location_turning` now. Row 10's
Attack Helicopter `1/140`: `dest_angle` −1956511744 kept, `last_angle`
555024384, the heading.

**Not established**: `find_unit`'s by-cell walk for a ring past one
(the separation's `0x180` is ring 1, and only two Helicopters are on any
capture); the separation between a Helicopter and one of an *upgraded*
type (`is(type, 0)`, the lineage); `Guy::move:46`'s `guy_flags & 0x40`
exemption from `last_z = z`, and the `last_z` write for every other
figure on a teleport; the tail's `unit_masks &= ~0x10` (`60dc9f`, on every
path), not modelled here; a Helicopter on an air order (the gate), which no
capture has.

## The missile's launch and round (item 1050)

`docs/GOLDEN.md` §44 is the chapter; run371's V2 `0/10` and silo
`0/2009`, 2670..2703, are the evidence. A missile's strike is one order,
a countdown at the silo, and one call that launches, flies, fires and
ends it. Every step below is read off the listing and diff-backed.

**The order.** The silo's `@launchstrike` on `1/2006` reaches
`Group::action_flight@006fb260`'s inside arm (`6fbbb0`..`6fbea0`), which
takes a missile on `ATTACK`:
- a valid target;
- the target's owner not the player and holding `MISSILE_DEFENSE_BONUS`
  refuses;
- the reach, `mana · get_speed`;
- a nuke's `can_nuke`.

It then calls `add_strafe_order(target, silo, 1, QUEUE_NEW, 1)`. That
adder's head (`5e48c0`..`5e4919`) turns a missile type with a valid
target into `Unit::add_air_attack_ground_order@005e41c0` at the target's
point. `mandatory` is dropped there. The order:
- the ground order's point, `accuracy` and `attack_unit` 0;
- the `AirOrder`'s home, `cruising_alt` 0x640, `returning` 0;
- the action bit.

run371 on 2672: `att` (13824, 14976), `oxx` 2009, flags 4.
`orders_x/y` keep the unit's own point.

**The countdown.** `Object::do_launch@0064f3b0` for a building with
something inside:
- while `BuildData::recharging` (`+0x7a`) is not 0, the call is
  `Build::do_missile_launch@00622670` and nothing else
  (`64f3e0`..`64f40f`), so `launch_frames` stands;
- otherwise the walk as for planes. The launch of a missile sets
  `recharging` to the building type's `+0x1f4`, `RECHARGE`, 30 at a
  Missile Silo, where a plane comes out. It zeroes `launch_frames` all
  the same (`64f73b`..`64f7a8`).

`do_missile_launch`, at a building that `is(MISSILESILO)`:
- `launching` empty zeroes `recharging`;
- else one off a frame. At 0 the first of `launching` leaves it,
  `Unit::come_out(0)`, and `Unit::process` (vslot `0x9c`) in the same
  call.

run371: `launch_frames` 15 → 0 and `recharging` 30 on 2672 (the press's
own frame, 2671). Then 29, 28 … 1 on 2701, and on 2702 0 with
`launching` empty and `0/10` gone.

**The exit, the step and the shot.**
- `come_out` skips its whole gather-point and ring block for a missile
  (`type +0x1e4 & 0x8000000`, `617f0e`). It puts the unit on the host's
  own `x`/`y` and its figure's `+0x40` at 90.0. The tail's EXIT is an
  Airbase's alone.
- `Unit::do_air_attack_ground@005ea420`:
  - `do_air_physics` flies one step at the point: 115 along the V2's
    120° heading, (9984, 12288) → (10083, 12346);
  - `+0xae` (`recharging`) and the order's `returning` (`+0x2c`) gate
    it;
  - `ObjectData::is_in_range@0064e4a0` is passed: a missile not inside
    skips the whole test;
  - the facing test is a non-missile's;
  - `set_attack(−1, −1)`, then `fire_ammo(−1, −1)`;
  - a missile then dies, `Object::die(this, 0, −1, 0.0)`. `dtype` 0
    takes no death draw. `Object::die`'s tail holds the number for the
    round's frames and one: 121.

**The round, `Ammo::init@0067bbf0`'s missile arm.**
- **The launch point** is the unit's point plus `graphic_events
  +0xc8..+0xd0` (`67c1d5`..`67c263`). `GraphicEvents::init@008e5390`
  reads it from `<MISSILEOFFSET x="-109" y="1" z="388"/>` in
  `effects_graphics.xml` (`sim::air::MISSILE_OFFSET`; the install is
  re-read by `the_missile_offset_is_the_install_s`). `sz` is the unit's
  `z_internal` plus 388.
- **The order is read as a ground order** (`local_38`, `AIR_ATTACK_GROUND`
  beside `ATTACK_GROUND`):
  - the accuracy is against the plain distance to the point:
    `300 − 3 · (4662 / 192)` = 228;
  - the scatter is the land formula, 11;
  - it is **doubled for a missile that is not a nuke** (`67c64b`), 22.
- **The landing** is `point − s/2 + roll % s` on each axis. The two
  draws are `Ammo::init+0xae8` and `+0xb25`. `ez` is `find_data_z` at
  the point, never under 0.
- **The flight is a spline** (`traj` 2). `Spline::calc_nuke_spline@00913ad0`
  sets `+0x60` to `0x780003` (degree 3, `depth` 120) on both its arms,
  `generate_bspline` lays `depth + 1` points, and `total_time` is the
  points less one: **120 frames** at any distance
  (`sim::air::MISSILE_FLIGHT`). run371's round prints `length 121` and
  `depth 120`.
- `v1z` and `dx` are every round's formulas over the time: 626.016663
  and 38.885948.

run371's 2702: `sx sy sz` 9974 12347 466, `ex ey ez` 13834 14969 78,
`angle` 1482031104, `accuracy` 228, the trace's seed `0x14e73b8f` giving
rolls 62369 and 56984.

**The draws are the whole frame's first.** The silo's `Build::process`
runs before gaia, so the two scatter draws lead 2701's four.

**Built** (item 1050):
- `Sim::add_air_attack_ground_order` and `add_strafe_order`'s head, and
  `Body::AirAttackGround`;
- the inside arm's missile, `strike_from_inside`;
- `do_launch`'s head and its missile arm, and `Sim::do_missile_launch`;
- `come_out`'s missile arm;
- `Sim::do_air_attack_ground`, `Sim::missile_round` and
  `Sim::missile_dies`.

Three tests in `airbase::tests`, one on run371's own numbers;
`chapter_thirty_five_s_v2_is_counted_out_and_fired_field_for_field`
(220 rows, none parting). Chapter thirty-five's draw stream agrees to
run371's end, 3260.

**The blast** (item 1077, `docs/COMBAT.md` §73). The round lands on 2820
at (13834, 14969), on the Barracks `1/2006`, and the dump's Barracks
(1,200 hits, damage 0) is gone on 2821. `Ammo::do_damage@00678060`'s
missile arm:
- the territory owner's `MISSILE_DEFENSE_BONUS` stops it (the shield);
- a V2 is not a nuke, so it plays `S_NUKE_HIT` and counts leader
  `+0x7c0`;
- then it takes the general `hit_target`/`check_hit` and the splash walk.

The round has no target, so `check_hit` names the building under its
landing tile (`find_building_at`), and the walk strikes that one with
`splash` 0: attack 150 at the table's 1075% less armor 3, **1610**,
past 1,200. `Object::do_damage` needed nothing new.

This crate's `check_hit` compared the tile against the building's point
and never found it. So the Barracks took the fringe's 25%, **400**, and
stood. `Sim::building_under` is the fix, and
`chapter_thirty_five_s_v2_blast_is_compared_field_for_field` compares
2818..2822 both directions (261 rows, none parting).

**Not established.**
- ~~**The blast.**~~ Built, above (item 1077). What stands of the
  missile arm is the list below: the nuke, the shield, and `+0x7c0`
  with `S_NUKE_HIT`, which no dump prints.
- ~~`do_air_physics`' redraw for a missile, `(o + frame) & 7 == 0` and vslot
  `0x30`: not on run371's frames.~~ Read and emulated, "The missile's other
  arms (item 1078)"; chapter thirty-six stages it.
- A nuke: no scatter, the spline's other arm, `can_nuke`, and
  `Nuke::add_nuke`. Item 1078 dropped it from chapter thirty-six (below).
- ~~`MISSILE_DEFENSE_BONUS` on either side.~~ Both gates read, below;
  chapter thirty-six stages each.
- ~~A second missile in `launching`.~~ A silo holds one missile
  (`has_nuke`), and a second strike during the countdown passes it over,
  below.
- `do_launch`'s head at a building that is not a silo with `recharging`
  set: its call does nothing and the head still returns.
- ~~The missile's `unit_masks &= ~0x4000000` under `QUEUE_NEW`.~~
  Unreachable for a missile, below.


## The missile's other arms (item 1078)

`docs/GOLDEN.md` §45 is the chapter. Item 1050's list above named five
arms; each is read here off the listing, two run under the emulator.

**A silo holds one missile.** `ObjectData::has_nuke@00643d40` answers 1
for a missile in the queue, a missile of the player's whose air order is
homed on the silo, or one inside it; `action_queue_up` asks it. So a
second entry in `launching` cannot be trained into one silo.

**A second strike during the countdown finds nothing.**
`Group::action_launch_flight@006fbfb0` walks each member building's
chain. A silo holding a nuke (`count_inside` of `0x13b`) or a V2 (`0x139`)
narrows the choice to missiles, which skip the ctrl/alt and tank gates
(`6fc3cb`, entered from `6fc378` and `6fc38e`; the missile bit read at
`6fc3bb`). After `is_busy`, `valid_target` and the reach, the missile
block `6fc681`..`6fc6ef` (entered only from `6fc5a2` and `6fc5ac`) walks
the unit's order list to its current order and asks vslot `0x10`, its
type: non-zero passes the missile over (`6fc6ce`). Under the emulator
(`tools/emu/launch_arm.py`, the executable's own function with its
callees answered):

| the missile inside | shift | `action_flight` |
| --- | --- | --- |
| a V2, no order | 0 | called, the V2 added |
| a V2 on its `AIR_ATTACK_GROUND` | 0 | not called |
| a V2 on its `AIR_ATTACK_GROUND` | 1 | not called |
| a V2, `valid_target` 0 | 0 | not called |
| a V2 out of reach | 0 | not called |
| a nuke, no order | 0 | called |
| a nuke on its `AIR_ATTACK_GROUND` | 0 | not called |

`action_flight`'s own loop skips a missile on an air order a second time
(`is_air`: `0x10`, `0x11`, `0x18`). This crate's
`group_action_launch_flight` multiplies the distance by 200 and still
chooses it, and `strike_from_inside` lays the order again.

**The altitude redraw on a missile's one step.**
`Unit::do_air_physics@005e86d0`, on a frame `(o + frame) & 7 == 0`
(`5e871f`..`5e872c`): `is(0x130)` (the Bomber line) holds 1600 and draws
nothing; else the draw block `5e8778` is entered only through `5e876c`,
from vslot `0x30` answering 0 (`5e8761`) or type `0x193` (`5e876a`), then
`unit_flags & 0x20` clear. **Every `Unit`'s vslot `0x30` is
`Window::get_button@0041bff0`**, a folded `return 0` (the vtable at
`0xb417d0`, slot `0x30` = `0x41bff0`), so the ±200 arm (`5e87af`) is
dead for a unit, and a missile, which is neither a Bomber nor a
Helicopter, draws. Under the emulator (`tools/emu/redraw_arm.py`, the
real vtable, a roll of 40000):

| unit | `(o + frame) & 7` | draw | `cruising_alt` |
| --- | --- | --- | --- |
| V2 Rocket (`0x139`, FLAGS `h`) | 0 | yes | 1500 |
| Nuclear Missile (`0x13b`) | 0 | yes | 1500 |
| a Bomber | 0 | no | 1600 |
| a Helicopter (`unit_flags & 0x20`) | 0 | no | 1600 |
| type `0x192` | 0 | yes | 1500 |
| any of them | 1 | no | 1600 |

`Sim::plane_air_physics` already draws for every non-Bomber, missiles
included, so the arm is this crate's already; chapter thirty-six stages
it for the draw's place ahead of the round's two.

**`MISSILE_DEFENSE_BONUS`, twice** (the `push` of its index at `6fbbe9` and `678343`).
- **At the order**, `Group::action_flight`'s inside arm (`6fbbd7`..
  `6fbbfb`): a target owned by the player passes; otherwise
  `LeaderData::has_preq@006db810` of the *target's owner* for the bonus
  refuses a missile. `rules.xml` gives the bonus Missile Shield.
- **At the blast**, `Ammo::do_damage@00678060`'s missile arm: the
  territory owner of the landing cell (`world+0x134`, a cell's `+0xf`;
  over ocean, the first owned cell of a ring). None (`678337`), not
  holding the bonus (`678355`), or the shooter's own player (`678363`) goes
  on to the nuke and the general arms; otherwise the round is closed with
  no damage (`67845d`: `Ammo::close@006791a0`, return 0), after a message
  and a sound for the console's player.

Both are built (below): the tree's `missile_defense_preq` role,
`TECHBONUSES` row 9 on the `0x2ac` base the fishermen use ("Enemy
missiles will not explode in your territory", preq Missile Shield).

**`unit_masks &= ~0x4000000` is unreachable for a missile.** The bit's one
setter in `.text` is `Unit::add_move_facing_order@005e55c0`'s
`QUEUE_LAST` arm for a kind-1 move on a type with `role & 0x10` (`5e56cc`,
the only `or` of `0x4000000` on `+0x68`; the decompile's other `|
0x4000000` are the leaders' and the roads'). A missile is never given a
move: `MOVE_TO` refuses it at a silo (§44), and outside a silo it lives
one call. The clearing is a no-op on every missile.

**A fired missile leaves `num_units`.** `Unit::close@0060ee50` takes a
unit that is no squad follower (`+0x8e < 0`) and whose type has
population (or is `is(0x134)` or a governor-hero) out of the count, with
`Leader::track_unit_type(type, −1)` at `0060f3db`. This crate's
`missile_dies` did not, so a dead V2 stayed counted and the next V2 was
priced a step up the ramp: run390's `0/2010` charged 100 and 100 on
2722, this crate 120 and 120. **This crate's general death path never
calls it either**; only the missile's is built here (item 1078), and the
general one is the commander's to book.

**Built** (item 1078, chapter thirty-six, `docs/GOLDEN.md` §45):
- `Sim::group_action_launch_flight`'s missile arm: the narrowing
  (`holds_line` of `NUCLEARMISSILE` and `V2ROCKET`), the missile's own
  gates, and the pass-over of a missile on a live order;
- `Sim::missile_dies`' `track_unit_type(·, −1)`;
- `Sim::missile_defense_held` and `strike_from_inside`'s refusal;
- `Sim::land`'s missile arm, the shield's close (`crate::fight`);
- `crate::tech::Roles::missile_defense_preq`, loaded by `rondata`.

Four unit tests (`airbase::tests`: the pass-over, the count, the order
gate; `fight::tests`: the blast gate), each made to fail by its mutation.
run390's value diff and the word, 3111 → 3169 → 3420: §45.

**Not established.**
- ~~The nuke. Its type is a research job at the silo in this crate
  (`Handover::Researched`: about 1,800 frames that place nothing, then
  about 720 to train). The original's availability rule for it is not
  read. Its blast, `Nuke::add_nuke@0092ba30` and `Nuke::do_damage@0092bc80`
  (every frame from `Objects::inc_time`, floats), is unread.~~ Read, run
  and built: "The nuke (item 1091)", below.
- ~~Whether chapter thirty-six's V2s are `0/14` and `0/15` in the
  original.~~ They are (run390, 2926 and 2931).
- `UnitData::is_busy` in the launch's chain walk, a shield over ocean
  (the owner a ring's first owned cell), and a missile's shift press.


## The nuke (item 1091)

`docs/GOLDEN.md` §46 is the chapter, run397 its capture. Every arm below
is read off the listing; the launch and the blast run under the emulator.

**Its availability is a research job at the silo.** The record (type
315, `0x13b`, `unitrules.xml`): `PREQ0` Modern Age, `PREQ1`
Nation-in-Arms (a Library tech of `AGE` 5), `WHERE` Missile Silo,
`JOB_TIME` 600, `RESEARCH_PREMIUM_TIME` 3 and `_COST` 2, and **empty
`FLAGS`**. A unit whose flags carry `h` (`unit_flags & 0x80`) is granted
by `Leader::gain_tech`'s cascade with its prerequisite (`docs/TECH.md`,
"Unit flags the tree reads"): the V2 has it, the nuke does not. So its
availability bit stays clear, the first `@queueup` at a silo lays a
research entry ("Time", the premium), and only its completion lets a
second train one. No wonder gates it; `LeaderData::can_nuke@006d53c0` is
`get_units(0x13b) != 0`, the nuke itself. This crate's walk: the
research charged 1000k/1200o on 616 and done on 2236 with nothing
placed; the train 500k/600o, born on 3021.

**The rules' global counts.** `rules.xml`'s `ARMAGEDDON` 4,
`_PER_NATION` 1, `_PER_TEAM` 2: `Game::get_armageddon@00594020` is `4 +
nations + 2 · sides`, 10 in a two-player game, and the counter moves once
a nuke, 110 frames after it lands (below). `NUKE_EMBARGO_*` are the
market's (`LeaderData::get_nuke_embargo@006d52c0`'s callers are
`use_market`, `action_buy` and `action_sell`): a player who has nuked
cannot trade for `900 + 900 · nukes_used` frames past its `nuke_stamp`.
Nothing gates a launch.

**The launch's nuke arm.** `Build::do_missile_launch@00622670`, on the
frame `recharging` reaches 0, for a missile on `AIR_ATTACK_GROUND`
(`6226e4`) that `is(0x13b)` (`62272c`..`62274c`): `visible` (`+0x40`)
`0xff` (`622756`) and vslot `0x164`, `Wall::update_local_seen@0063ed50`
(`62275a`), which lays the silo's footprint into every player's seen
cells; then the message and `S_NUKE_LAUNCHED`. The shield is not asked
here: a target whose owner took Missile Shield after the press is struck
all the same (the blast's own read is of the landing cell's owner).
Under the emulator (`tools/emu/nuke_launch.py`: the executable's own
`Build` vtable, the missile's type asked through `ObjectData::is`):

| the missile | order | `+0x40` | vslot `0x164` | sound |
| --- | --- | --- | --- | --- |
| a nuke | `AIR_ATTACK_GROUND` | `0xff` | ran | 81 |
| a V2 | `AIR_ATTACK_GROUND` | 0 | no | 291 |
| a nuke | none | 0 | no | none |

**Its round has no scatter.** `Ammo::init@0067bbf0` zeroes a missile's
scatter when it `is(0x13b)` and doubles a V2's (`67c64b`); `s − 1 < 1`
takes neither `Random::get`. The spline is `calc_nuke_spline`'s other arm
(its fourth argument is `(float)is(0x13b)`), the points differing and the
120 frames the same.

**The landing is the nuke arm of `Ammo::do_damage@00678060`**
(`67846d`..`6785db`), after the shield's read of the landing cell's
owner: the achievement; `S_ATTACK`; `nuke_stamp` (`LeaderData +0x7b4`)
the frame (`6784bb`) and `nukes_used` (`+0x7bc`) + 1 (`6784c8`);
`Nuke::add_nuke@0092ba30` with the point, the radius pair `(0x64,
splash_area · 0xc0)` — (100, 1920) for the nuke — the shooter's player
and object (`678500`..`678516`); `World::set_seen2` over a circle of
`splash_area + 1`; a message; `Nuke::do_damage` at once (`6785db`); and
the round closed. No `hit_target`, no `check_hit`, no splash walk.
`add_nuke` also plays a sound through the sound generator's own `Random`
and lays the crater (`TerrainOut::terraform_for_nuke`, the terrain's
heights, which the simulation's `find_data_z` reads).

**The crater, `TerrainOut::terraform_for_nuke@00869ca0`** (item 5063;
`Sim::terraform_for_nuke`, `crates/sim/src/world/terrain.rs`), the tail of
`add_nuke` before the reveal and the first strike. The landing's tile
(`div_3_table[v >> 6]`) and the first `radius[nuke_crater_size]` entries of
`move_x`/`move_y`, walked `<`: `nuke_crater_size` is `.data` `0003:0656`,
shipped 3 (registered 1 to 10 for the debug window), so 49, the 7 × 7 in
the spiral's order. A tile is taken when it is on the tile grid, off its
first row and column and off x = `xs − 1`, y = `ys − 1` (the far edge
measured against the **cell** counts, a quirk ported as is); its mask's
object bits are 0 (`!= 3`, `!= 2`, then `WorldData::is_cliff_at@0046f8c0`'s
`== 1`); its cell's `land` is 0; and `nuke_hits` (`Terrain +0x4bd4`, the
world line's section 13) does not hold `x + 4·xs·y` yet (`find`, then
`add`). Each taken tile lowers its corners `(x, y)`, `(x + 1, y)`, `(x, y +
1)`, `(x + 1, y + 1)` of `master_land_heights` by `nuke_crater_depth`
(`0003:0652`, 30.0): `subss`, then written only when `comiss` finds it above
0 (`869e1c`..`869ed8`). The second walk, `radius[size + 4]`, is normals,
tangents and `invalidate_wcoord`, the renderer's; `Terrain::refresh_good_z`
after it is the goods' and items' heights, which this crate reads live off
the grid. **Diff-backed** (run2050, row 97 of the thirteenth): who=1's nuke
lands at (7392, 36576) on the tick to 4519 and both sides hold the same
fifteen tiles in the same order, the 7 × 7 ring less its east side (the
town's footprints, killed by the strike after, refuse the interior); two
earlier blasts (4131, 4259) lay none on either side; world agrees on 4519
and units on 4530, where a unit first reads the lowered ground; 0 ranges
over 4515 to 4769 (`row_97_s_nuke_leaves_its_crater_in_nuke_hits_on_run2050`).
The edge quirk and the `find` on a second nuke's overlap are the reading's
alone: no take holds a crater at the far edge or two that overlap.

**The blast, `Nuke::do_damage@0092bc80`**, the first statement of
`Objects::inc_time@0065db70` on every frame, and once from the landing:
- an effect is dropped once `frame ≥ start + 110 + 0x140` (the
  constants `nuke_effect +0x110` = 110, set by `NukeOut::init@0092c9a0`,
  and `0x140`);
- `Game +0x6e0` (Armageddon) + 1 on the frame `(t − 1)/110 < 1 ≤ t/110`,
  t = 110, unless the lobby's resources are 8 or the game has one
  nation and no semaphore bit 2;
- while `t < +0x104 + +0x108` (10 + 30, `Nuke::init@0092c960`), the ring
  `r = (int)(max · f + (1 − f) · min)` with `f` 0 to t = 10 and `(t −
  10) / 30` after: SSE scalar float32 throughout (`92bf3a`..`92bf8d`);
- every unit `Objects::find_units` returns (active, on the map; a cell
  circle or the players' lists by `total_units`), not struck before by
  this effect (`Nuke::been_damaged_before@00925c20`) and not `is(0x13b)`,
  at `vector_dist ≤ r`, takes `Object::do_damage(angle, 1, −1, count, 1,
  0)` with `count = 0x100 − (d << 8) / (int)max` when above 0
  (`92c618`..`92c650`);
- every building on the cell ring of `radius[min(r / 8 + 1, 10)]`, active,
  not struck before, at the octagonal distance of `|dx| − x_size · 0x60`
  and `|dy| − y_size · 0x60` (each floored at 0) `< r`, takes the same
  with `num_guys` 0 when `count ≥ 0` (`92c35f`..`92c3ab`);
- a struck player at peace with the shooter declares war (`92c502`,
  `92c71e`), and the rush rules exempt an early age.

Under the emulator (`tools/emu/nuke_blast.py`: the executable's own
function, one effect laid in `nuke_effect` at `0xc0a780`, the radius read
off the `find_units` it calls, the count off `Object::do_damage`):

| t | 0..10 | 11 | 12 | 13 | 17 | 20 | 26 | 30 | 38 | 39 | 40 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `r` | 100 | 160 | 221 | 282 | 524 | 706 | 1070 | 1313 | 1798 | 1859 | none |

| d | 0 | 100 | 101 | 518 | 1039 | 1804 | 1859 | 1860, 1870, 1920 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| first t struck, count | 0, 256 | 0, 243 | 11, 243 | 17, 187 | 26, 118 | 39, 16 | 39, 9 | never |

Armageddon moved on t = 110 alone of 109..111; the effect was dropped on
t = 430 and not on 429. **The ring never reaches `max`**: 1859 on its last
frame, so a unit at 1860..1920, inside the nominal radius, is never
struck.

**The floats, carried as integers.** The ring's radius is the one float
of the blast that reaches the simulation (the pair is two integers
converted, and `(int)max` is 1920 exactly). `sim::nuke::ring_radius`
carries it as `min + (max − min) · (t − 10) / 30`, floored, which equals
the float32 expression on every frame for the nuke's pair (the emulated
table above; `the_ring_is_the_emulated_original_s_on_every_frame`). The
oracle is the executable's own SSE instructions under unicorn rather
than `tools/recomp/lift.py`'s native twin: the function's callees need
the game's objects, which the harness answers and a lift would have to
carry. For another pair the floor is not shown to agree, and no other
type reaches `add_nuke`.

**Built** (item 1091, chapter thirty-seven):
- `sim::nuke`, new: `Nukes` (the effects, `nuke_stamp`, `nukes_used`,
  the shown silos), `ring_radius`, `struck_count`,
  `Sim::nuke_land` and `Sim::nuke_do_damage`;
- `Sim::land`'s nuke arm (`crate::fight`, granted), after the shield;
- the per-frame call at the head of `Objects::inc_time`'s place in the
  frame (`crate::lib`, granted), and `Sim::nukes`;
- `Sim::missile_round`: a nuke's scatter 0;
- `Sim::do_missile_launch`: a nuke's launch shows its silo.

Four unit tests, each made to fail by its mutation: `nuke::tests`' ring
and fraction against the emulated original and the ring on chapter
thirty-seven's geometry through the round's own landing, and
`airbase::tests`' launch (the silo shown, no scatter draw).
**Diff-backed by run397** (`docs/GOLDEN.md` §46): the research done
with nothing placed, the launch through a shield given after the press,
the silo's `visible` −1, the round on the point with no draw, the ring
striking its probes on t = 17, 26 and 39 and F on 39, 1870 never. The
word 3081 → 3490, closed; the value diff, both sides (ours before,
bracketed): 3082, the round on (23040, 34560) [off it]; 3201, F at
damage 0 [destroyed]; 3218, `0/6` gone [alive]; 3240, `0/8` at 56 and
4/16 [0].

**Not established.**
- ~~The order of several struck on one frame: `find_units`' (a cell circle
  or the players' lists, by `total_units`) and the cell ring's; here each
  list's index order. Chapter thirty-seven strikes one unit a frame.~~
  The units' order is built by item 4478 (`docs/RECGAME.md` §10.3,
  diff-backed by run1721's circle walk on 2755); the list walk is built from
  the reading alone, no capture having entered it with two struck.
- `action_declare` on a struck player at peace; the rush rules' exemption.
- `World::set_seen2` and `update_local_seen`'s seen cells. ~~The crater's
  heights (`terraform_for_nuke`), which a figure standing in it after the
  blast would read.~~ Built by item 5063 (the crater, below).
- The crater's far-edge test against the cell counts and a second crater's
  overlap (`find`), the listing's alone (parked 5063a).
- The ring for any pair but (100, 1920).
- `nuke_stamp` and `nukes_used`: `LEADERS=2` does not print them, so
  this crate's are read by nothing (`sim::nuke::Nukes`); the market's
  embargo, which reads them, is not built.
- The spline's other arm: run397's round differs from a V2's only at the
  three apex knots, which the simulation does not read.
- **`Object::die`'s hold reads `nuke_effect +0x108`** (`0xc0a888`,
  `647105`..`64710b`: `+0x108 + 1 + total_time − cur_time` for each round
  the dead object fired), **30 in a live game**: run400's packet (logger
  frame 5066, `~/ron-data/lab-captures/2026-09-28-run400`) holds `+0x104`
  10, `+0x108` 30 and `+0x110` 110, `Nuke::init`'s and `NukeOut::init`'s
  values. This crate takes the term as 0 (`fight.rs`, `hold_dead_slot`,
  and `missile_dies`: 121 for run371's V2 where the original holds 151).
  No dump prints a dead unit's hold, and no capture on disk reuses such a
  slot inside the thirty frames; not built (item 1091), parked.
- The Armageddon counter (`Game +0x6e0`, one a nuke on t = 110): not
  carried, since no dump prints it and the game's end at
  `get_armageddon` is not built.

## What is not established

- **A dump-seated walk's vacated slots** (item 4222, parked 4222a): a seat installs the live entries, and
  the dump prints no slot past `queued`, so a seated building's `Queue::vacated` starts empty.
- **`set_queue`'s partial writes** (item 4222, parked 4222b): with a null cost array the slot keeps its stale
  `good`/`cost` pairs, and with `param_4` set its `job_counter`; `Queue::lay` overwrites the whole slot.
- **The never-entered functions this document cites (item 3414).** Four are in `blind::NEVER` on the base
  `6d3ffc37`, and none is read again here. `ObjectData::is_in_range@0064e4a0` is accepted residue.
  `LeaderData::get_vehicle_speed_upgrade@006da8a0` is read in `docs/NATIONS.md` §9.1, and its capture is in §9.2:
  a `0x200000` unit queued with one `VEHICLES_FASTER` held. ~~Never entered~~: run1016 enters it on frame 582 (item 3417,
  `docs/AI.md` §297). `GroupOut::issue_buildmask@00708820` and
  `WorldMap::on_right_up@008c7050` are read in `docs/GOLDEN.md` §144.2, with captures in §144.3: the Airbase's
  repeat button, and the minimap's right-click.
- **Nine of `train_time`'s ten national arms**, and everything after them.
  The British arm is built and diff-backed (see "The tail's first caller");
  the handicap, The President, the Mongol stable, the Japanese barracks and
  carrier, the Chinese citizen, the French siege and special, the German air
  and submarine and the Roman legion are read here and implemented nowhere,
  as are the rares, ~~Monarchy, Socialism~~ (built, item 2293, `docs/AI.md`
  §217; Socialism diff-backed on the successor pair's Airbase), the unit
  wonders, ~~the Kremlin~~ (built, item 3527, `docs/AI.md` §304:
  `Sim::kremlin_trains_fast`, diff-backed on the Russian pair's Redoubt)
  and ~~`INSTANT_UNIT_BONUS`~~ (built, item 5187, `docs/RECGAME.md` §71:
  `Sim::instant_units_held`, Artificial Intelligence, diff-backed on
  run2347's who=7 at 7232). Each is inert in every capture on disk.
  ~~`TROOPS_FASTER` and the ship/troop/vehicle speed-upgrade counts~~ —
  built, the troops' arm diff-backed (item 1365; "The tail's first
  caller", "The speed-upgrade step"). The Chinese
  arm is the one whose *predicate* is not settled: the decompiler prints its
  final test as `extraout_ECX[0xae] & 8` on a pointer it lost, and the
  listing is what would settle which flag of which record that is.

- ~~**`BuildQueue::init` and where `queue_size` comes from.**~~ Closed by the
  second reading: `Build::init` chooses 20, 10 or 2 from the building type's
  flags (see "Queueing charges the price"), and `BuildQueue::init` accepts
  only those. `crates/sim/src/cities/production.rs` still takes the capacity as an
  input, because the flags are a building-type system the simulation lacks.
- ~~**`BuildData::can_make`**, the first gate in `could_queue`.~~ Read by the
  second reading: active; unless the scenario-editor semaphore or
  `DISBAND`/`DEPOPULATE`, not neutralized and not unassimilated;
  `BuildTypeData::queue_here(type)`; `type_avail(type, p) != 0`; a tech is
  refused if already held or already researching; a unit with the bit set and
  `build_flags & 0x10` clear returns `type_avail` itself. `queue_here` and
  `type_eligible` are the tech tree's — **now read, in `docs/TECH.md`**: a
  building queues what its lineage (`is(where, 0)`) makes, and eligibility is
  the tribe mask, the ending age, obsolescence and the jump rule. The unit
  arm of `Sim::queue_up_with` lacked the `queue_here` gate until item 3966
  (`docs/GOLDEN.md` §172): a group press on a Barracks and a Stable laid a
  Hoplite at the Stable.
- ~~**What sets the availability bit at `leader + 0x6c18`.**~~ It is the
  `tech` bitmask — `BitMask<806>` at `LeaderData + 0x6c0c`, whose pointer
  sits at `+0x6c18` — and `Leader::gain_tech` sets it, for a unit type exactly
  as for a technology (see "Completion"). `LeaderData::type_avail` reports 2
  for a type whose prerequisites are met but whose bit is clear and 4 once it
  is set.
- ~~**`game.semaphore` bit 3**, which makes everything free at queue time.~~
  It is bit 11 of the `BitMask<256>` (byte 1, bit 3 — same predicate, the
  earlier draft named it by the byte), set by `ConsoleWin::run_cmd` on
  entering the **scenario editor** and cleared on leaving. It also skips
  `can_make`'s neutralized/unassimilated gate and makes `can_pay_cost` return
  10.
- ~~**`BuildData::construct_time`.**~~ Closed by `docs/CITIES.md` §3.2: the
  stored base at `+0x50` is written once, at placement, by
  `Wall::update_construct_time` (`job_time × 100` through the nation, wonder
  and speed-tech factors and the nomad's first-city ×3), and the four per-call
  clauses are the Americans' free first wonder, the Hanging Gardens, the
  President and the Iroquois' first senate. It is the foundation clock that
  `Wall::do_construct` compares `job_counter` against; implemented in
  `crates/sim/src/cities/build.rs`.
- ~~**The build-time analogue of the price ramp's four ceilings.**~~ There is
  exactly one cap in `train_time`, the `×3`, and the second reading found no
  other. Closed.
- **Whether any two of the tail's thirty modifiers can apply at once in an
  order that matters.** The full order is now recorded (audit §3 O7) and the
  research/train partition is stated above; which pairs can coincide is a
  balance question, not a fidelity one.
- ~~**`TECH_SCIENCE_SPEEDUP` is loaded and never applied.**~~ Applied, both
  sides, 2026-08-30. The **time** side is `ObjectData::train_time`'s own
  inline step and is enumerated under "Time" above; it is
  `crates/sim/src/cities/production.rs`'s `science_speedup`, reached from
  `Sim::tech_time` for a technology and from `Sim::queue_target` for a unit
  research job, and it is **diff-backed** — see "The record, diffed". The
  **price** side is `LeaderData::calc_science_discount@006da630`, which
  returns `value − ahead × TECH_SCIENCE_DISCOUNT × value / 100` with `ahead`
  the decrypted `epoch[3]` less the tech's own level — the `AGE` column plus
  one unless the type is an age (`0x220..0x226`) or an epoch
  (`0x227..0x242`); it is `crates/sim/src/economy/cost.rs`'s `science_discount`,
  reached from `Sim::tech_price` through `Modifiers::science_ahead`, and it
  is **reading-only**: no traced capture queues anything but the two epochs
  `0x227` and `0x235`, for which `ahead` is zero. `docs/COSTS.md`
  §"The discounts" carries the price side's own record.
- **The AI counters** at `leader + 0xa10` through `+0xa24`, moved by both
  `queue_up` and `unqueue`. ~~They are per-production-building tallies and
  nothing in the simulation reads them yet.~~ They are `barracks_queued`,
  `stable_queued`, `factory_queued`, `combat_queued`, `dock_queued` and
  `air_queued` (`types.txt`). All but `combat_queued` are
  `Muster::queued_by_group`, the price ramp's group count
  (`docs/COSTS.md`, "The count"). Every decrement is guarded against zero,
  as `num_queued`'s is (`Sim::untrack_queued`; `docs/TECH.md`, "The queue
  loop", item 1243). `combat_queued`, which barracks and stable types both
  move, is not carried.
- **Not modelled, by choice, and recorded so nobody looks for it:** ~~the
  caravan-limit and aircraft-pad refusals (`finished` returning -1) and the
  `get_next_non_caravan` / `get_next_helicopter` fallback that follows them,
  because the simulation has neither caravans nor aircraft~~ (built: the pad
  and `get_next_helicopter` by item 1905, `docs/AI.md` §198; the caravan
  limit and `get_next_non_caravan` by item 2107, §211); ~~the missile-silo
  gate in `do_queue`~~ (built by item 2412, `docs/AI.md` §222); ~~the infinite-queue flag~~ (built, "The infinite
  queue"); ~~the University's six-scholar
  rule~~ (implemented by item 1445, "The university admission limit"); the library quirk that removes an entry on a negative answer. Each is
  named where it belongs above and each is a small addition once the thing it
  depends on exists.
- **Which building is a library** is, in the simulation, a flag on the
  building (`Building::is_library`) set by `Sim::add_library`, and "the first
  library" is the lowest-indexed such building the player owns — the same
  order `get_first_library` walks. That is the smallest honest stand-in for a
  building-type system, and it is what `docs/PRODUCTION.md`'s two library
  rules — forwarding and the parallel fan-out — are keyed on.

---

## Second reading (2026-08-20) — landed

A blind second derivation and its adjudication are in
`docs/audit/2026-08-20-production.md`. The queue record, the 3-of-6 pair
recording, charge-on-queue, every loader scale, the accelerator choice,
done-before-increment, the base and research-time shifts, the ramp on
`num_units` only, the age/epoch catch-up, `finished`'s sign semantics and the
cancel walk with exact refund are **doubly confirmed**. Seven disagreements,
six resolved against the earlier draft of this document, all landed above and
in `crates/sim` (`production.rs`, `lib.rs`, `harness_tests.rs`) on the same
day; each place that changed says so inline. The three that changed observable
behaviour: the parallel-slot fan-out belongs to the first library and to no
other building; a blocked head lets the first research entry behind it
advance; and the first of a unit type completes through `gain_tech` and trains
nothing. The one point resolved for the earlier draft: frames-to-complete as
written here (the second reader's `ceil(T/a)` is off by one). Every open
question the second reading closed is struck above with its answer.


## The university admission limit (2026-10-02, item 1445)

`BuildData::could_queue@0062da50` reads the current queue count of the
Scholar lineage and `num_gatherers(0,0)` after ordinary capacity. For a
University receiving a Scholar, their sum **greater than six** refuses.
The new request is not included in that sum. Gatherers includes the seated
scholars and those already assigned but still walking; decoys are not
filtered. The simulation uses its loaded Scholar worker role for both
scholar forms and the existing gatherer counter, in integer arithmetic.
No production clock or completion condition changes.

French East Indies frame 7176 admits an eighth Scholar at university
1/2016 here: the decision probe reads seven gatherers, zero queued.
run603 block7351 already shows the original's seven-member garrison chain
21 → 27 → 33 → 31 → 42 → 39 → 34, each type52, and queued **0** where the
simulation had **1**. By 7357 the simulation alone held unit1/45 and
scholars **13/12**, active/control **47/46**. Refusing that admission moves
the word **7356 → 8182**, with the queue, extra birth and census differences
removed. run603's differing keys fall **120 → 108**. This is a differential
check of the live refusal arm; no independent audit is claimed. Unit tests
cover the boundary, queued-plus-seated sum, unchanged stockpile/counters
on refusal, producer/worker exclusions and ordinary capacity. Original-run
coverage of every excluded type and the in-transit boundary remains open.
