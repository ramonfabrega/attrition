# The scout's explore target — `Unit::think_scout@005f6010`

*First reading, 2026-08-26, in the main thread on Opus, from the Ghidra
export (`~/ghidra-projects/decomp`), the PDB type records (`types.txt`),
the listing (`llvm-objdump`) wherever the decompiler dropped an argument or
inverted a branch, and **three draw-site traces that already contain the
mechanic**: `rontrace-run20.log`, `rontrace-fuzz-424242.log` and
`rontrace-run14.log` (`docs/ORACLE.md`, "The draw-site trace and function
coverage"). The reading was steered by the traces throughout: every claim
below about which branch runs is a branch a capture reached, and §10 is the
diff.*

**What this is.** `docs/QUEUE.md` carried, for four days, "the sim draws 15
fewer than the original at frame 0". Three of those four blocks closed on
2026-08-26 (`docs/SYNC.md` §4.2); the fourth is this one — **ten draws, at
`+0x436` ×4, `+0x458` ×2 and `+0x64c` ×4, on two unrelated maps**. This
document is what those ten are: an idle AI scout picking somewhere to
explore, by walking outward in rings around each city it knows and scoring
the unseen cells it finds.

It is also the answer to `docs/SYNC.md` §5's largest single window gap —
sim-frame 95 of run13, 6 against 23, recorded there as "the AI scout's
`think_scout` re-target — the sim has no seen map". The sim does have a seen
map (`World::seen2`, loaded from a `DUMP_ALL` dump since 2026-08-25); what
it did not have was this.

**Confidence.** The gate (§2), the ring walk (§5–§6) and the cell filter
(§7) are read line by line against the listing and then *checked against
three traces*, which between them pin the exact draw sequence on three maps;
high. **One line of §7 was wrong for four days and a fourth capture found
it** — the surface probe's tile, `(4x, 4y + 2)` where the listing reads the
cell centre; §7's own subsection has the misreading and what settled it, and
run33's frame 361 is now a diff (2026-08-30, item 76). Every frame-0 trace
had agreed with the wrong tile, because no candidate at frame 0 straddles a
shoreline. The score (§8) is read from the listing and was arithmetic no capture
separated — ~~the danger term is zero in every run on disk~~ and the goods
term needs a leader with exactly one city; **the danger term separated on
2026-09-17** and §8.2 is what it cost. The target's rejection
test (§9, `find_unit_ordered`) is read only as far as this mechanic reaches
into it. ~~The branch this document does **not** establish is the region
fallback's cell walk (§11);~~ **§11 landed 2026-08-31** (item 110) and is
diff-backed on run39's frame 1373 — three of its constants are still
reading-only and §13 item 1 names them. The goody-box head this document
deferred is `docs/GOODY.md` §7 as of 2026-08-31 (§13 item 2). **§11.1**,
the second caller, landed 2026-09-01 and is diff-backed on run54/run58's
frame 4313 — the whole 28-draw region scan, seed for seed.

**Naming.** Offsets are the PDB's: `struct /rise.pdb/UnitData`,
`LeaderData`, `WorldData`, `WData`, `Region`, `CityData`. A cell is 4 × 4
tiles; a tile is `0xc0` coordinate units, a cell `0x300`.

## 1. Shape of the mechanic

An idle unit that is a scout (or a spy) and is not in an army calls
`Unit::think_scout(0)`. In its main branch it does this:

1. Find the nearest friendly city (`find_city`) — that index becomes a
   **rotation offset** into the city list, so the scout's own nearest city
   is examined first.
2. Walk the eight leaders, starting at itself, and each one's cities.
3. Around each accepted city, walk **rings** of cells outward — ring 1 is
   the eight neighbours, ring 3 the twenty-four cells at distance 3, and so
   on. Two draws are spent at the head of every ring: a rotation and a
   phase.
4. Inside a ring, visit every `stride`th cell. A cell that is in the
   scout's own region, of the right surface, **not really seen**, and a
   valid location for this unit gets **one draw** and a score.
5. The lowest score wins. Stop scanning one ring past the ring the winner
   came from.
6. Put the scout in a one-member group and order it `EXPLORE_TO` the
   winning tile.

Everything else in the function is a fallback for when that produces
nothing good enough.

## 2. The gate — who reaches `think_scout`

`Unit::do_idle@0060dcd0` is `set_anim(CHAR_DEFAULT)`, `collide = 0`,
`check_idle`, `think`. The call this document is about is `Unit::think`'s
**tail**, at `005f7615` — the site the traces name `Unit::think+0x7da`
(that offset is the *return* address, `005f761a`):

```
if (!is_supply(this) && !is_hero(this)) {
    if ((type->role & 0x10) == 0 && !this->is(SPY, 0)) return;   // 0x3a = SPY
    if (Object::get_army(this) < 0) think_scout(this, 0);
    return;
}
add_to_army(this);
```

`role & 0x10` is the scout bit (`crate::ai_units`' `role::SCOUT`); `0x3a` is
`TypeIndex::SPY`. So **scouts and spies, not in an army**.

There is a **second** `think_scout(this, 0)` at `005f7392`-ish, inside the
block `Unit::think` enters when `leader_flags & 4` (the leader is human) or
the console's `ai off` is on; it is reached only when the unit's
`unit_masks & 0x100` is set. That block ends

```
if ((this->unit_masks & 0x40000) == 0) return;
```

and `unit_masks & 0x40000` is set at `Unit::init@00612100:586` exactly when
`(leader_flags & 0xc) != 4` — i.e. **on every unit of a leader that is not
a plain human**. So:

| the unit's leader | what happens |
| --- | --- |
| human, not AI-driven | enters the human block, does the spellcaster turn and the "scout is idle" message, then **returns** — `unit_masks & 0x40000` is clear |

| computer (or an AI-driven human) | skips the block entirely, falls through to the tail, and calls `think_scout` |

That is visible in run20's trace as it happens. Frame 0, in file order
(`report.py … draws 0`, and the interleaved `HIT` records):

```
758 HIT  Unit::do_idle
761 draw Guy::set_anim+0x97a < Unit::set_anim+0x56  < Unit::do_idle+0x7d
763 draw Guy::set_anim+0x97a < Unit::set_anim+0xb6  < Unit::do_idle+0x7d
765 HIT  Unit::think
768 HIT  Unit::think_spellcaster          <- the human scout, `0/0`
...
795 draw Guy::set_anim+0x97a < Unit::set_anim+0x56  < Unit::do_idle+0x7d
796 draw Guy::set_anim+0x97a < Unit::set_anim+0xb6  < Unit::do_idle+0x7d
797 HIT  Object::get_army                 <- the AI scout, `1/6`
798 HIT  Unit::think_scout
799 HIT  Unit::find_goody_box
800 …    the ten draws
```

(The human block's gate is `UnitData::is_special`, which the vtable
resolves to `unit_flags2 & 0x10` — `crate::ai_load`'s `uflags2::SCOUT`,
`is(SCOUT)`. So "special" here *means* scout, which is also why the block
ends with the `S_SCOUT_IDLE` sound.)

Two scouts, two figures each, four stands; the human's `think` stops at the
spellcaster turn and the AI's goes on. (`Unit::think_scout` is entered for
the first time in the frame at 798, which is what rules the human's scout
out: an `int 3` is one-shot per arming, so a *first* entry that late is
proof the earlier unit never called it.)

**And a gate this document did not carry until 2026-09-01: how *often*.**
Between the human block's `unit_masks & 0x40000` exit and the tail sits
`idle != 1 && ((o + frame) & 31) != 0 → return`, so a standing scout runs
this whole mechanic on its **first** idle frame and then once in thirty-two,
phased by `o` — not once in sixteen, which is the *other* gate, the one at
the head of `think`. `docs/ORDERS.md` §2.4 step 5 has both and which is
which. run56's scout is the observation: it goes idle on 2664, thinks, and
thinks next on 2688, 2720, 2752, … to the end of the capture.

## 3. `Unit::think_scout(this, param_1)` — the four branches

The call site passes `param_1 = 0`, so the **region-index branch** at the
head (`if (param_1 != 0)`, which picks a random cell out of a named
region's coordinate list) is dead from here. What is left:

```
if (type->domain == 0 && find_goody_box(this)) return 1;         // GOODY §7
if ((leaders[who].leader_flags & 4) == 0)                         // not human
    if (is_spellcaster) and think_spellcaster(this) return 1;
region = get_tregion(unit.tile);                                  // the scout's region
best = 99999999; max_ring = 12; budget = 0;
near = find_city(unit.pos, SEARCH_FRIENDLY, who, 0x200, FILTER_ALL);
if (near < 0) near = 0;
if ((this->unit_masks & 0x100) != 0
    || (type->type_index != PEASANTS && type->type_index != PEASANTSKOREAN
        && !this->is(SPY, 0) && type->domain != 1))
        goto CITY_LOOP;                                           // §5
goto REGION_SCAN;                                                 // §11
```

`UnitTypeData +0x4` is the type's own `TypeIndex`, and `0x32`/`0x33` are
`PEASANTS` and `PEASANTSKOREAN` — so a **citizen** takes the region scan and
a scout takes **CITY_LOOP**, which the three traces confirm: every frame-0
draw is at one of the city loop's three sites. A spy and a naval unit take
the region scan too.

After the city loop:

```
CITY_LOOP_DONE:
if (best > 199) goto REGION_SCAN;         // §11
if (best > 99999998) { mark the region scouted; think_civilian_transport } // §12
goto ISSUE;                               // §9
```

## 4. The circle tables — `circle_init@006817f0`

Three globals, filled once at startup by pure integer arithmetic and never
written again:

| symbol | address | what |
| --- | --- | --- |
| `circle_x` | `00cb7e90` | `char[0x3250]` — the x offset of each point |
| `circle_y` | `00cbb0e0` | `char[0x3250]` — the y offset |
| `circle_radius` | `00cbe330` | `int[0x41]` — cumulative point counts |

`circle_init` sweeps `r = 0 .. 0x40`; for each `r` it scans the square
`[-r, r]²` in `x`-major order and appends every `(x, y)` whose **octagonal
distance** is exactly `r`, then writes `circle_radius[r] = points so far`.
The distance is the engine's own `vector_dist` shape, inlined:

```
hi = max(|x|, |y|); lo = min(|x|, |y|);
d = hi == 0 ? 0 : (lo < 60000 ? lo*lo/(2*hi) + hi : (lo + 2*hi) >> 1)
```

So **ring `r` is the index range `[circle_radius[r-1], circle_radius[r])`**,
and the function reads the start through the base `00cbe32c`, which is
`circle_radius - 1` indexed by `r`. The first rings, re-derived:

| ring | start | end | size |
| --- | --- | --- | --- |
| 1 | 1 | 9 | 8 |
| 2 | 9 | 21 | 12 |
| 3 | 21 | 45 | 24 |
| 4 | 45 | 69 | 24 |
| 5 | 69 | 105 | 36 |
| 6 | 105 | 145 | 40 |
| 7 | 145 | 185 | 40 |

Ring 1 being the eight neighbours is the check that the sweep order is
right. The table stops at 12,873 points (`circle_points`), the cap being
`0x3248`.

## 5. The city loop

```
if (leaders[who].city_num == 0) goto REGION_SCAN;
for (i = 0; i < 8; i++) {
    L = (who + i) & 7;
    if ((leaders[L].leader_flags & 2) == 0) continue;
    if (leaders[L].reg_cities[region] == 0) continue;
    if (L != who && is_ally(leaders[L], who)) continue;
    n = leaders[L].city_mark;
    for (j = 0; j < n; j++) {
        c = cities[L][((L == who ? near : 0) + j) % n];
        if ((c->city_flags & 1) == 0) continue;              // not alive
        if (type->domain == 0 && c->reg != region) continue;
        if (c->scouted & (1 << who)) continue;               // CityData +0x4c
        <the ring walk, §6>
        if (ring == (L == who ? 12 : 8))                     // `ring` after the walk
            c->scouted |= 1 << who;                          // exhausted
        max_ring = 8;
        if (L != who) break;                                 // one foreign city only
    }
}
```

Four things there are worth naming.

- **`leaders[L].leader_flags & 2`** is the leader in play, and a defeat clears
  it (`Leader::defeat@006ecb00`) whatever cities the leader still holds: a
  defeated leader's cities get no ring and no draw. This crate asked for a live
  city or a live unit until item 5532. Diff-backed by run2867's draws on tick
  1828, where who 2's scout `2/0` walks the rings of 6, 7 and 0 and passes who
  5, defeated on 1801 with two cities standing. `Sim::leader_in_play` is the
  one spelling, and `Unit::process@00610bc0:289`'s carrier queue asks it too
  (one reading, and a unit test).
- **`leaders[L].reg_cities[region]`** (`LeaderData +0x125e`, `ushort[64]`)
  is the leader's city count *in the scout's own region*. A leader with
  nothing on this landmass is skipped whole.
- **`CityData +0x4c`** is a per-leader "I have finished exploring around
  this city" bitmask, set when the ring counter comes out of §6's loop
  equal to `(L == who) * 4 + 8` — 12 for one's own city, 8 for a foreign
  one. The counter is the ring *after* the last one walked, so it lands on
  12 only from `max_ring = 12` with `step = 1`, and on 8 only from
  `max_ring = 8` with `step = 1`. **An AI scout therefore never sets this
  bit**: `step` is 2 around its own city (final ring 13 or 9) and its
  foreign arm runs `max_ring = 3` (final ring 3). Only a plain human's
  scout can, and only on the first city it examines and on the foreign ones
  after that. That reads as an oversight in the original rather than a
  design, and it is transcribed as it stands. Nothing in the export clears
  the bit.
- **`max_ring` starts at 12 and drops to 8 after the first city examined.**
  It is *not* reset per city. So the first city gets the deep walk and
  every later one gets the shallow one.

`find_city`'s return (`near`) is the index **within its owner's city list**
of the nearest friendly city in the scout's region; used only as the
rotation offset for the scout's own leader.

## 6. The ring walk — the two draws at `+0x436` and `+0x458`

`cx`, `cy` are the city's cell (`CityData +0xc`/`+0x10`, `>> 8` then the
divide-by-three table). `step` is 2 when `unit_masks & 0x40000` **and** the
city is the scout's own leader's — i.e. an AI scout around its own city
skips the even rings; otherwise 1. A unit with `0x40000` looking at a
*foreign* city instead gets `max_ring = 3`, `best_ring = 3`, `step = 1`.

```
best_ring = max_ring;                       // lowered on every hit
for (ring = 1; ring < max_ring; ring += step) {
    phase  = ring / 4 + frame % 8;          // truncating divide
    stride = phase + 1;
    end    = circle_radius[ring];
    rot    = end > 1 ? rand() % end : 0;                        // +0x436
    idx    = phase >= 1 ? rand() % stride : 0;                   // +0x458
    start  = circle_radius[ring - 1];
    for (i = start + idx; i < end; i += stride) {
        k = start + (rot + i) % (end - start);
        wx = cx + circle_x[k];  wy = cy + circle_y[k];
        if (ring > best_ring + 1) goto NEXT_CITY;    // one ring past the hit
        <the cell filter, §7>
    }
}
```

Both draws are `Random::get(game_random, 0, 0xffff)` followed by a signed
`idiv`; the trace's `+0x436` and `+0x458` are the two return addresses.
Note the guards, which are the whole reason the two counts differ: the
rotation draw is skipped only when `circle_radius[ring] <= 1` (never, for
`ring >= 1`), and the phase draw only when `ring / 4 + frame % 8 == 0` —
**at frame 0, only for rings 1, 2 and 3**.

Note also that `rot` is taken modulo the *cumulative* count `end`, and the
cell index modulo the *ring size* `end - start`. That is not a typo in the
reading; it is what the listing does at `005f6424` and `005f6497`.

## 7. The cell filter — the draw at `+0x64c`

```
if (wx < 0 || wy < 0 || wx >= world.xs || wy >= world.ys) continue;
d = type->domain;
if (d != 2) {                                          // an aircraft takes anything
    if (wdata[wy*xs + wx].region != region) continue;
    surf = tdata[(4*wy + 2)*tile_xs + 4*wx + 2] & 0x30;   // the cell centre
    if (d == 0 ? surf == 0x20 : surf != 0x20) continue; // land wants not-ocean
}
if (++budget > 0x600) goto CITY_LOOP_DONE;             // 1536 cells, whole-call
owner = wdata[wy*xs + wx].who;  if (owner < 0) owner = who;
if (was_really_seen(2*wx + 1, 2*wy + 1, who)) {
    if (owner != who) continue;
    if (wdata[wy*xs + wx].<short at +0> >= 0) continue;
}
if (invalid_loc(4*wx + 2, 4*wy + 2, 0,0,0,0,0) != 0) continue;
score = vector_dist(|ux - wx|, |uy - wy|) * 8 + rand() % 8;      // +0x64c
<the score, §8>
```

`WorldData::was_really_seen@006b54f0` is **not** `was_seen`: it is the bare
fog read

```
who < 8 && reveal_map != 3 && !(leader_flags & 0x800) && leader.+0x59e4 == 0
    ? seen2[(2wx + 1) + fog_xs * (2wy + 1)] & leader.ally_mask
    : 1
```

with none of `was_seen`'s ally-territory shortcut. So an ally's *territory*
does not count as seen here, only the fog grid does — which is exactly what
makes this the mechanic that needs the seen map.

The escape when the cell **is** seen (`owner == who` and the cell's first
`short` is negative) lets a scout re-target onto its own unclaimed ground.
`WData +0` is `flags`, read as a *signed* short, so "negative" is bit
`0x8000` — `GOODY`, a cell carrying a goody box. Great Lakes has 22 of
them and none is ever a candidate in this capture, so the escape is a
seam here; it is named rather than unknown.

**The fog read is what this filter actually turns on**, and it is only as
good as `seen2`. Item 79 (2026-08-30) was a wrong *reveal* three hundred
frames upstream showing up here as a refused candidate: see §12's
`run33_s_scout_re_targets_at_482_on_the_original_s_ring`.

`vector_dist` is measured in **cells**, from the scout's cell to the
candidate's, and multiplied by 8; the `rand() % 8` (a signed
`& 0x80000007` fold) is a jitter that breaks ties between equidistant
cells.

### The surface tile is the cell centre — and how it was read wrong

~~`4*wx`, not `4*wx + 2`~~. This document carried the `x` uncentred for
four days, and it was a **decompiler fold read as a field offset**. Ghidra
prints the probe as

```
*(byte *)(world->tdata + 4 + ((wy*4 + 2) * world->tile_xs + wx*4) * 2) & 0x30
```

and the `+ 4` looks exactly like the `+ 4` two lines above it, which really
is a field offset — `wdata[...]` has stride `0x1c` and `WData::region` at
`+0x4`. But `TData` is **`size 0x2` with `mask` at `+0`**, so four bytes is
**two elements**, and the listing says so plainly:

```
005f652e  leal 0x2(,%edi,4), %eax      ; 4·wy + 2
005f6535  imull 0x18(%ebx), %eax       ; × tile_xs
005f6539  leal (%eax,%esi,4), %ecx     ; + 4·wx
005f653c  movl 0x138(%ebx), %eax       ; tdata
005f6542  movb 0x4(%eax,%ecx,2), %al   ; tdata[ecx + 2].mask
```

The canonical accessors through the same array carry no constant at all —
`WorldData::is_cliff_at@0046f8c0` and `is_tocean_slow@006b2400` are both
`tdata[(tile_xs·ty + tx) * 2]` — which is the second thing that settles it.

So the surface tile is `(4x + 2, 4y + 2)`, **the same tile `invalid_loc` is
handed four lines later**, and the asymmetry the note was written to explain
never existed.

**What it cost, and what the diff says.** On run33's frame 361 the AI scout
`1/0` re-targets. Cell `(48, 23)` carries ocean at tile `(192, 94)` and land
at `(194, 94)`; with the uncentred probe the candidate was refused, the call
spent **twenty-six** draws where the original spends twenty-seven, and the
scout went to `(48, 20)` instead. With the centre tile the two agree draw
for draw and the scout takes the original's cell —
`rondata::diff`'s `run33_s_scout_re_targets_at_361_on_the_original_s_cell`
is that frame as a sequence and as a destination, and the headline went
**362 → 436** (2026-08-30, item 76).

The lesson generalises and is now in `docs/audit/README.md`: **a constant
byte offset inside a decompiled array index is a field offset only if the
element is wide enough to hold one.** Check the record's size before
reading it as one.

## 8. The score

```
if (L != who && (L < 0 || (leaders[who].treaties[L] & 3) == 0)) {
    score *= 2;
    if ((leaders[L].leader_flags & 4) == 0) score *= 2;   // a computer's city
}
score += danger[who][(wy >> 1) * reg_xs + (wx >> 1)];
score += (owner != who) ? 4 : 0;
if      (leaders[who].city_num == 0 && (goods(wx, wy) & 0x02)) score /= 2;
else if (leaders[who].city_num == 1 && (goods(wx, wy) & 0x10)) score /= 2;
if (score >= best) continue;
if (find_unit_ordered(<same basic type, mine, not me, headed within 0x600>) >= 0) continue;
best = score; target = (4*wx + 2, 4*wy + 2); best_ring = min(best_ring, ring);
```

Read down it: **near beats far** (the `dist * 8`), **one's own ground beats
a neighbour's** (the `+4`, and the `× 2`/`× 4` around a city of a rival
**not yet met**: `treaties` bit 0 is the met bit, §8.3), **a computer
stranger is worth twice a human one**, and **a cell with the right
good on it is worth double** while the leader is still small. `score /= 2`
is the arithmetic halving (`cltd; sub; sar`), rounding toward zero.

`danger` is `WorldData +0x13c`, an `int *[8]` at half the cell resolution
(`reg_xs = world +0x24`). ~~It is zero in every capture on disk at the
frames this mechanic has been observed at.~~ It is not: §8.2.

`find_unit_ordered` is what stops two scouts converging: a unit of the same
`basic_type`, of the scout's own leader, that is not the scout, **headed**
within `0x600` (two cells) of the candidate's centre — its `orders_x`/
`orders_y`, not its body (§8.1) — rejects the candidate outright.
**`basic_type` is the lineage's root, and the simulation tested the exact
type until item 3857** (`docs/GOLDEN.md` §153.4): the type's vslot `+0xe4`
is `ObjectTypeData::basic_type@006619e0` — `from` (`TypeData +0x3c`)
followed to the type whose `from` is negative, and that type's own index.
The fourth melee's Fluyt (`TI` 332) and Aegis Cruiser (`TI` 330) both root
at the Bark (323) on run1487's packet, so the cruiser bound for a cell
refuses it to the Fluyt; diff-backed by `sea_melee_first_parting`.
**The sibling is asked `is(that root, 0)`** (`67dbf5`, item 5593,
`docs/RECGAME.md` §238), not for its own root: a nation's rung that grafts
the root (the Scout 70 on the Scout 69) answers it too, and the root's line
does not answer for the graft. That half is a reading; no capture has it.

### 8.2 The danger term was routed to zero, and Great Lakes paid a hundred frames for it

The line above stood from the day this document was written: the term is in
the formula, the grid is `world +0x13c`, and every capture read had it zero,
so `Sim::scout_danger` returned `0` and said so in its own doc comment —
"keyed differently from `World::danger`, so it is not routed there".

**Both halves of that sentence were wrong.** `World::danger_half(who, c)` is
`(c.y / 2) * reg_xs + (c.x / 2)` on a non-negative cell, which is the
listing's shift **exactly**; and the grid behind it is not a stand-in but a
rebuild diffed value for value — all 7,200 of them — against run64's own
`danger[who][scan]` at frame 6167, where 58 of each leader's cells are
non-zero (`docs/DANGER.md` §8). The seam was the *routing* and nothing else.

The listing says the two scans read it the same way twice, which is worth
recording because the decompiler renders them as two unrelated pointer
walks: `sarl` on each cell coordinate, `imull 0x24(%ecx)` for `reg_xs`, the
row at `0x13c(%ecx,who,4)`, then the load and the `addl` that carries the
not-mine four with it — `005f66d2` in the city loop
(`Unit::think_scout+0x6c2`) and `005f6b45` in the region scan (`+0xb35`).
The region scan's is unreachable for an AI scout (`local_74`, §11), so the
city loop's is the one that matters.

**What separated it was Great Lakes 8030, and it was a value, not a
stream.** Frame 8001 is the AI scout `1/0` arriving at its explore target
and taking the next one, and both sides spend the **same 38 draws, entry
for entry** — eleven ring rotation/phase pairs and five `+0x64c` cell
jitters. The five candidates ring the *human's* city at cell `(4, 40)` and
score, with the same rolls on both sides:

| cell | ring | `dist × 8 + roll % 8` | score without danger | half-cell |
| --- | --- | --- | --- | --- |
| (3, 41) | 1 | 29 | **62** | (1, 20) |
| (3, 42) | 2 | 38 | 80 | (1, 21) |
| (4, 42) | 2 | 33 | 70 | (2, 21) |
| (5, 42) | 2 | 32 | **68** | (2, 21) |
| (2, 41) | 2 | 35 | 74 | (1, 20) |

With the term at zero the nearest cell `(3, 41)` wins at 62 and the scout is
sent to `(2808, 31992)`. run94's block 8002 says the original goes to
**`(4344, 32760)`** — cell `(5, 42)`, the 68 — which needs
`danger[1][(1, 20)] ≥ danger[1][(2, 21)] + 7`: the half-cell over the human's
city is more dangerous to the AI than the one south-east of it, which is what
a danger map is for. Routing the term reproduces the original's destination
and its `dest_angle` exactly, and Great Lakes' word moved **8030 → 8031**.

A hundred frames of the word had been sitting behind a seam whose own
comment said it could not be closed. The lesson is the comment: a seam that
names a reason should have the reason re-read before it is believed, because
the reason here was a claim about *this* crate's own code, not about the
original's.

### 8.1 `find_unit_ordered`, read rather than named

The paragraph above stood for a fortnight on the function's *name*. Read
out of `ObjectsData::find_unit_ordered@0065bc40` (2026-09-01) it carries
**three** more predicates, and two of them are what the name is actually
about:

- **The unit must have an order.** `UnitData +0xdc` is the order list, and
  a unit whose list is empty is skipped before anything else is asked of
  it. A scout parked with nothing to do is not "ordered" anywhere.
- **That order must be in the move family.** The accepted `get_type()`
  values are `{1, 2, 3, 4, 0x12, 0x13, 0x15}` — `MOVE_TO`, `ATTACK_TO`,
  `EXPLORE_TO`, `FLEE_TO`, `CHANGE_FORM`, `GROUP_MOVE`, `GROUP_ATTACK_TO`,
  which is exactly `docs/ORDERS.md` §1.2's move family. A gather, a build
  or a garrison never rejects a cell.
- **`0x600` has a companion argument, and it is a flag rather than a
  second radius.** The call passes `0x600, 0x200`; the function reads
  `0x200` as "same region", taking `WData +4` at the *target's* cell once
  at the head and comparing it against `WData +4` at each candidate unit's
  own cell. It is the plain cell region, not `get_tregion`.

The distance test is last and is `<= 0x600` against the running best, so
the function answers the *nearest* qualifying unit rather than the first.
**And it is measured to where the unit is going** (item 1156, 2026-09-29):
the listing at `0065be35` loads `UnitData +0x70/+0x74` — `orders_x`/
`orders_y`, `types.txt`'s own names — off the unit list (`0xc0aec0`) and
subtracts the candidate's centre; the object's XOR-ed position
(`+0x10/+0x14` under `0x63637`, off `0xc0ab84`) is read only for the
`0x200` region test above. The decompiler prints the call as
`vector_dist(unaff_EDI, unaff_ESI)`, which is how this stood as the body's
distance for four weeks; `Sim::merchant_refused` had read the same listing
right (`docs/MERCHANT.md` §2.2.1).

Corrected in `scout_unit_near` on 2026-09-01, and its distance on
2026-09-29. ~~**It moves no number**: on every capture on disk the only
unit that ever shares a scout's type is the scout, so the whole predicate
is vacuous there and all 175 diff assertions are unchanged.~~ It is not
vacuous: `think_peasant` sends every AI citizen down the region scan, and
East Indies' AI citizen `1/28`, idle at (29568,24192) on 6576, scanned 26
cells and took (37,32) at 38, because the only sibling it asked about was
`1/22`'s body at (27221,25195), more than `0x600` from that cell's centre.
Measured to `1/22`'s `orders_x/y`, (27384,25080), the same sibling
rejects (37,32) and the row-31 cells beside the goody box, and the scan
takes (34,29) at 128; `do_explore_to`'s look re-aims it onto the box on
6587 on both sides (`docs/GOODY.md` §7), from where the original was.
`1/28`'s walk agrees on run420, and the second pair's East Indies word
moved 6609 → 6743 (`docs/AI.md` §93). What it removes is a standing-unit false positive that no
capture has yet reached —
`a_sibling_blocks_a_cell_only_while_it_is_ordered_into_that_region` is
the guard, and it was made to fail first.

### 8.3 The multiplier is the met bit, not war (item 1014, 2026-09-27)

The pseudocode above has always read `treaties[L] & 3`, and the code read
`diplos` instead: `at_war_with`, with a comment calling the two the same.
They are different fields. `005f6688` loads from `0xe3a424`, indexed by the scout's
leader and `L`, and `0xe3a424` is leader 0's `+0x94`. The PDB names `+0x94` **`treaties`**
and `+0x74` `diplos` (`LeaderData`, `types.txt`). Bit 0 of `treaties` is
the met bit, which `Leader::meet` sets through `treaty_on` (`docs/VISION.md`
§6.2), and nothing in a game clears it. So the rule is: a **stranger's**
city is doubled (a computer stranger's four times), and **once the two
leaders have met, a rival's city is scored like anyone's**. War has
nothing to do with it.

**The frame, from the disk and the packet.** Great Lakes' second word was
frame 4618, where ours spent 94 draws against the original's 4. Ours idled
the AI scout `1/0` on arrival there. The original's scout was still
walking.
- The target parted on tick 4506, when both scouts choose with the same
  draws, entry for entry, from (4320, 28896). Ours took cell (2, 40) at 116
  over (3, 42) at 125. run360's block 4507 prints the original's target,
  (2808, 32760), which is cell (3, 42).
- Every input on the disk agreed. The AI sets each human building's
  `ever_seen` bit on the same block on both sides, and the danger map the
  packet holds at 4506 is this crate's exactly: `danger[1]` at (1, 20),
  (1, 21) and (2, 20) reads 44, 31 and 60.
- `think_scout` run under unicorn on run360's packet
  (`~/ron-data/lab-experiments/2026-09-27-item-1014/scout_probe.py`)
  prints each candidate's terms. The human's cells come out as `dist × 8
  + roll` with no doubling, e.g. (4, 41) = 38 + 60 + 4. The two had met on
  4456, the frame the AI first saw building `0/2001`.
- Undoubled, ours scores (4, 41) 97, (2, 40) 82 and (3, 42) **80**, which
  is the original's choice.

**Why the first pair never showed it.** In every capture of the first pair
where a scout reaches a rival city, the two leaders have not yet met, so
the two readings agree. run94's 8001 (§8.2) is one such frame. Its
arithmetic doubles, and it still does.

**The killer.** `a_rival_s_cell_is_doubled_until_the_two_have_met`
(`scout.rs`) holds both leaders at war and scores one cell four ways:
unmet human ×2, unmet computer ×4, met either ×1. With `at_war_with` put
back, it fails on its first assertion (54 against 2 × 27), and run347's
walk falls back to 4618.

## 9. The order

```
Group g = Group::clear(-1);
Group::add(&g, this->o, who, 0, 0);
slot = Groups::push_group(who, &g, 1);          // force = 1: a one-member group installs
Group::action_move_to(&groups[slot],
                      target.x * 0xc0 + 0x60, target.y * 0xc0 + 0x60,
                      QUEUE_NEW, 0, 0, EXPLORE_TO, 0, -1, -1, 0);
```

The target is in tiles and is converted to the **tile centre**, which is
half a tile past the cell centre the scan actually scored. `EXPLORE_TO` is
the move kind the pathfinder reads for its unseen-cell preference
(`docs/PATHFINDER.md`, `crate::path`'s `scouting`).

`push_group` is called with `force = 1`, which is the one case
`docs/GROUPS.md` §3.2 names where a group of fewer than two installs.

## 10. The frame-0 fold — what the traces say

The whole mechanic is ten draws at frame 0 on run20 and on the fuzzer's
control map, and twenty-four on run14's Great Lakes. Folded by site and
then read in file order:

| capture | `+0x436` | `+0x458` | `+0x64c` | the sequence |
| --- | --- | --- | --- | --- |
| run20 (East Indies) | 4 | 2 | 4 | `436 436 436 458 64c×4 436 458` |
| fuzz 424242 | 4 | 2 | 4 | the same |
| run14 (Great Lakes) | 6 | 2 | 16 | `436 436 436 458 64c 436 458 436 64c×5 436 64c×10` |

Read run20's against §6 with `frame % 8 == 0`, `step = 2`, `max_ring = 12`:

| ring | `phase` | `+0x436` | `+0x458` | cells accepted |
| --- | --- | --- | --- | --- |
| 1 | 0 | 1 | — | 0 — the city's own neighbours are all seen |
| 3 | 0 | 1 | — | 0 |
| 5 | 1 | 1 | 1 | **4**, `stride = 2` so 18 of the ring's 36 are visited |
| 7 | 1 | 1 | 1 | 0 — `best_ring = 5`, so `7 > 5 + 1` breaks at the first cell |

The step of 2 is what puts both `+0x458` draws on rings 5 and 7 rather than
one on ring 4; a step of 1 gives `436 436 436 458`, which is not what any
of the three traces shows. That is the observation that identified
`unit_masks & 0x40000` as the AI-unit bit rather than the amphibious one
`crate::path` had guessed.

Run14 splits into **two cities**, which is why its shape is different: the
first (the scout's own, `max_ring = 12`, `step = 2`) gives rings 1, 3, 5, 7
with one hit on ring 5 and the ring-7 break; the second is a **foreign**
city, so `unit_masks & 0x40000` sends it down the `max_ring = 3`,
`step = 1` arm — rings 1 and 2, no phase draw at either, five hits and then
ten. Nothing else in the function produces two consecutive `+0x436`s with
no `+0x458` between them.

### The simulation against those three, seed for seed

The count is not the check. Every draw record carries the **seed it was
taken on**, so the whole sequence can be replayed: install the seed of the
trace's first `think_scout` draw in the harness's own scout and run
`Sim::think_scout`. On all three captures it comes out exact — the same
number of draws, at the same sites, in the same order, and the seed left
standing is the one the trace's last draw carries.

| capture | the trace's first draw | ours | the sites |
| --- | --- | --- | --- |
| run20 | `0x9c59_1b2b` | **10** | 4 / 2 / 4, ring 7's rotation on `0xa358_e033` — the trace's draw 32 |
| fuzz 424242 | `0x242c_b7ed` | **10** | 4 / 2 / 4, ring 7's rotation on `0x5d72_1535` — its draw 32 |
| run10/run14 | `0x15fe_bc41` | **24** | **6 / 2 / 16**, and the split is the two cities of the paragraph above: 4 / 2 / 1 then 2 / 0 / 15 |

The third row is the one worth reading twice. The Great Lakes map exercises
the *foreign*-city arm — `max_ring = 3`, `step = 1`, rings 1 and 2 with no
phase draw at either — and the harness reproduces its five hits and its ten
without being told anything about them.

### And the seed was not the frame's own — which is how the swap was priced

Run on the frame's own stream rather than the trace's, the harness reached
`think_scout` **two draws early**. It spent a stand in the unit loop for
each gathering citizen where the original spends none and wraps the same
figures in phase 7 instead (`docs/SYNC.md` §4.2, §6). That defect had been
recorded as **zero-sum** — "no count will ever catch it". It stopped being
zero-sum the moment this mechanic landed, because `think_scout`'s own draw
count depends on the stream it runs on: the rotation decides which cells of
a ring are visited and the fog decides how many of those are taken.

| | run20 | the fuzzed map |
| --- | --- | --- |
| before this mechanic | 165 / 175 | 185 / 195 |
| after, on the frame's own stream | **175 / 175** | **196** / 195 |
| after, on the trace's seed | 175 / 175 | **195 / 195** |
| **with the swap closed** (2026-08-26) | **175 / 175** | **195 / 195** |

Run20 landed on 175 either way — its ring 5 gives four cells on both
streams. The fuzzed map gave five on the harness's stream and four on the
original's, and that one cell was the visible price of the stand/wrap
swap. The swap is closed: the sim's camp-arrival stand was an invention of
its own, the original's branch there is a two-way `CHAR_DUMP_*`, and
removing it put the wraps back as well (`docs/SYNC.md` §6). ~~A `GUYS=4`
frame-0 capture is the check that settles it.~~ It was settled by the
whole-frame sequence check instead (`docs/SYNC.md` §5.1), and the capture
was never booked — the scout's own seed-anchored check is what made that
possible, because it held while the stream reaching it was still wrong.

## 11. The region fallback

When the city loop leaves `best > 199` — no city in the scout's region, or
nothing near enough — the function falls into a second scan over the
scout's **whole region**, `005f68e3`:

```
n = regions[region].size;                                 // Region +0x14
stride = max(1, (n + 99) / 100) + frame % 8;
i = stride > 1 ? rand() % stride : 0;                     // +0x941, one draw
for (; i < n; i += stride) {
    (wx, wy) = regions[region].coords[i];                 // Region +0x7c
    if (was_really_seen(2wx+1, 2wy+1, who)) continue;      // inlined, not called
    if (invalid_loc(4wx+2, 4wy+2, ...) != 0) continue;
    if (domain == 2) accept;
    else if (domain == 0 || get_inside(this) >= 0) { if (surface != 0x20) accept; }
    else if (is_ocean(wx, wy)) accept;
    accept:
        score = vector_dist(|ux - wx|, |uy - wy|) * 16 + rand() % 8;   // +0xaba
        owner = wdata[xs·wy + wx].who; if (owner < 0) owner = who;
        if (local_74 == 0) score += danger[who][(wy>>1)·reg_xs + (wx>>1)]
                                  + (owner != who ? 4 : 0);
        else {
            if (!is_ally(leaders[who], owner)) score /= 4;
            if (tdata[(4wy+2)·tile_xs + 4wx + 2].mask & 0x100) score /= 2;
        }
        score *= 2;                                        // 005f6bb9
        if (score < best && find_unit_ordered(<as §8>) < 0) {
            best = score; target = (4wx + 2, 4wy + 2);
        }
}
```

Four things in it are not the city loop's, and each is checked below.

- **The distance is scaled by 16**, not 8, so a region-scan cell is priced
  at twice the city loop's rate before anything else happens — and then
  **the winner is stored doubled** (`leal (%ecx,%ecx), %eax`), so it has to
  come in at a quarter of a city-loop score to take the frame. That is what
  makes this a fallback rather than a competitor.
- **`local_74`** is the switch between the two halves of the score, and its
  sense is the opposite of what it looks like. It is zeroed at the head of
  the function and stored 1 at `005f68dc`; the branch at `005f6888` skips
  the store when the leader **is** human, and the three tests below it each
  jump *to* the store. So it is set for an AI leader's **spy, "special"
  (`unit_flags2 & 0x10`, the scout bit) or naval** unit — which is every
  scout in every capture — and it is the *danger* arm, not the quartering
  one, that is unreachable from here.
- **The surface probe is the cell centre**, `(4x + 2, 4y + 2)`, by the same
  decompiler fold §7's is: `movb 0x4(%eax,%ecx,2)` at `005f6a88` over
  `ecx = (4y + 2)·tile_xs + 4x`, and `TData` is two bytes wide. The `0x100`
  read four lines later is a `testw` on the same tile — `CITY_RADIUS`.
- **The fog read is inlined**, not a call to `was_really_seen`, and it is
  the same four gates: `who < 8`, `reveal_map != 3`, `!(leader_flags &
  0x800)`, `LeaderData +0x59e4 == 0`, then `seen2[(2wy+1)·fog_xs + 2wx+1] &
  ally_mask`.

### `Region.coords` is the cell grid's own order

This branch was carried for five days as "read, not implemented", on the
ground that it iterates `Region.coords` (`Region +0x6c`, a `WCoordList`
whose data pointer is `Region +0x7c`) in the order the map generator's
flood fill built it, and no dump carries that list.

**It is not the flood fill's order.** `Regions::find_all@0067eff0` does
append coordinates as it floods, and merges regions, and sorts them — and
then, in its last four statements, **frees the list and calls
`Regions::rebuild_coords@0067f800`**, which is the only other writer and
the one whose result survives. That function is:

```
for (y = 0; y < world.ys; y++)
    for (x = 0; x < world.xs; x++) {
        r = wdata[world.xs·y + x].region;                 // WData +0x4
        coords[r][count[r]++] = (x, y);
    }
```

a plain **row-major sweep of the cell grid**, with a per-region counter and
an `Error::report` if any region overruns its `size`. So the order needs no
dump at all: it is the grid's, and the per-cell region map the `WORLD` dump
already loads is enough to rebuild every list exactly.
`crate::world::World::region_coords_strided` is that sweep, returning only
the entries a strided walk will visit.

The lesson is `docs/audit/README.md`'s, in a new shape: **grep the writers
of every field you call unrecoverable.** One `grep -l rebuild_coords` over
the export was the whole cost of five days of "no capture would help".

### 11.1 The second caller — `Unit::think_peasant`'s AI tail

`think_scout` has more than one caller, and until 2026-09-01 this document
carried only `Unit::think`'s tail (§2). The other live one is
**`Unit::think_peasant@005f5760`**, and its draws are this section's, not
§5's: a citizen takes the region scan by §3's branch, so a `think_peasant`
frame spends `+0x941` once and `+0xaba` once a scored cell and never the
city loop's `+0x436`/`+0x458`/`+0x64c`.

Below the job search, at `LAB_005f5920`:

```
if (type_index != 0x34 && type_index != 0x35) {            // not a scholar
    if ((unit_masks & 0x40000) == 0                        // a human's
        && ((unit_masks & 0x400) || stance == 2 || stance == 1)
        && find_repair_spot(this)) return 1;
    unit_masks &= ~0x400;
    if ((unit_masks & 0x40000) != 0) {                     // an AI's
        region = get_tregion(unit.tile);                   // 006b52e0
        if (leaders[who].reg_cities[region] == 0) {        // LeaderData +0x125e
            for (i = 0; i < 10; i++)
                if (sites[i].val != 0 && sites[i].reg == region) break;
            if (i == 10) return think_scout(this, 0);      // no site wants it
            if (idle > 6) return think_scout(this, 0);     // waited long enough
        }
        if (find_repair_spot(this)) return 1;
    }
}
return 0;
```

Four readings that the decompiler does not hand over:

- **`sites`** is `LeaderData +0x6e34`, a `Sites` — which the type record
  gives as `Array<Site>`, whose `+0x10` is the `Site *`. The listing walks
  from `*(LeaderData +0x6e44) + 0xc`, which is `list[0].reg`, and steps
  six ints; `Site` is `{wx, wy, val, reg, dist, rank}` at `0x18` bytes, so
  the two fields read are **`val` and `reg`**. These are the ten of
  `docs/AI.md` §2.7. The walk stops at **ten** whether or not the array
  holds that many — there is no length test.
- **The tile.** The decompiler prints `div_3_table[(x ^ 0x63637) >> 6]`
  (the same fold `ObjectData::count_inside@0064dda0:187` prints); it is
  `x / 0xc0`, the unit's tile, and `get_tregion@006b52e0` proves the scale
  by shifting its own arguments right by 2 to index `wdata`.
- **`idle` is `UnitData +0xb0`**, the same byte the function's head gates
  on — so the six is six *idle frames*, not six thinks.
- **A scholar skips the `unit_masks &= ~0x400` clear**, because the whole
  tail sits inside the `!= 0x34 && != 0x35` test. It is the one worker
  that keeps "has been a builder" across a failed search.

**The two call sites are distinguishable in a trace, and which one fires is
the whole of the mechanic** (2026-09-02). `Unit::think_peasant+0x2ac` is the
loop-exhausted call at `005f5a07` — *no site claims this region* — and
`+0x2ca` is the one at `005f5a25`, behind `testl %edx,%edx; js` and `cmpb
$0x7, 0xb0(%esi); jb`, i.e. *a site does claim it and I have been idle seven
frames*. So the caller offset in a `report.py … sites` line says which of the
two the original took, and therefore what its **site list** held at that
moment — a fact no dump on disk carried until run63.

That is what East Indies' word at **5592** turned out to be. The AI citizen
`1/15` walks to the target this section's scan gave it on 5455 and arrives on
5592, position for position with the original for all 137 frames. The
original then stands there for **seventy-three** and re-targets on 5666 with
`+0x2ca`; this crate re-targeted on its first idle frame with `+0x2ac`. The
difference is one site: on 5577 the original's tenth slot becomes
`(34, 33) val 9728 dist 2` — the citizen's own cell, scored the moment it
stands there — and this crate scored every cell of that region zero, because
`compute_site_stats`' step 2 zeroes the base on a refused
`blocked_site(TOWN, …)` and `blocked_location` refused every one of them with
`COLONIZE 0x1c`. `COLONIZE_BONUS` is a **technology's** prerequisite —
`rules.xml`'s fourth `TECHBONUS`, Coinage — and this crate had it as a nation
flag nothing ever set (`docs/CITIES.md` §2.6.1). The AI's library takes its
Coinage job on 5177, so the bonus lands inside run63's window and nowhere
earlier. With the gate on the technology the word is **5669**.

**The `idle` byte is not a per-frame counter, and run63 is where that shows.**
The original's `1/15` reads `idle 1` on 5593, `2` from 5594, then `3` from
5602, `4` from 5618, `5` from 5634, `6` from 5650 and `7` on 5666 — one step
every sixteen frames after the first two. `crate::orders`' clock already
agrees with it frame for frame over the whole wait; what it had never been
measured against is a wait this long.

**The diff.** East Indies' word stood at **4313** for one item, booked as
the scout's re-think. It is not the scout's: the trace's caller chain on
that frame is `Unit::think_scout+0xaba < Unit::think_peasant+0x2ac <
Unit::think+0x362`, twenty-eight draws where this crate spent none. The AI's
citizen `1/15` finished its walk on 4312 at tile (158, 138) — cell (39, 34),
region 8, where leader 1 has no city and none of its ten sites has `reg 8` —
went idle on 4313 and scanned the region: 100 cells, `frame % 8 == 1` so
`stride = 2`, 50 visited, 27 scored, and the winner is tile (162, 138), which
run58's block 4314 holds as its `EXPLORE_TO`. With this arm the word is
**4461**, and the 27-draw scan agrees seed for seed.

## 12. What the simulation carries, and what checks it

`crates/sim/src/units/think/scout.rs`:

- `scout::circle::table()` — `circle_init` re-derived, built once behind a
  `OnceLock`. The tables live in `.bss` and are filled at startup, so there
  is nothing in the executable to transcribe: this is the loader, and ring
  1 coming out as the eight neighbours is what says the sweep order is
  right.
- `Sim::think_scout` — §3's head, §5's city loop, §6's ring walk, §7's
  filter, §8's score, §9's order, and since 2026-08-31 (item 110) §11's
  region fallback and the tail that chooses between them. Public, so the
  harness can drive one call on a chosen seed.
- `Sim::scout_region_scan` — §11 whole, over
  `World::region_coords_strided`. Its two draw sites are
  `scout::SITE_REGION_STRIDE` and `SITE_REGION_CELL`; before it existed
  the stride draw carried **no mark of its own**, so `mark_sites` gave it
  the previous label and East Indies' frame 1373 read as a seventh ring
  rather than a fallback. A draw without a mark is not a neutral omission:
  it is a mislabelled draw, and it sent item 110 to the wrong mechanic.
- `Sim::scout_danger` — §8's danger term, `World::danger_half` since
  2026-09-17 (item 319) and a returned `0` before it. Its **only**
  reachable caller is `Sim::scout_cell`: `Sim::scout_region_scan` keeps the
  call on its non-quartered arm, which no AI scout takes (§11's `local_74`).
  What checks it is `run94_s_window_is_great_lakes_scout_repath` — the
  destination the term decides, on the block it is written.
- `Sim::was_really_seen` — §7's fog read; the sibling of
  `crate::ai_sites`' `site_was_seen`, which is `was_seen` and is a
  different function with one word between their names. **The grid it
  reads is no longer frozen** (2026-08-27): `crate::vision` writes `seen2`
  as units move, so a scout that has walked for a hundred frames filters
  its candidate cells against what it has actually seen. `docs/VISION.md`.
- `Sim::think_peasant`'s tail, in `crates/sim/src/orders.rs` — §11.1's
  second call site, landed 2026-09-01 (item 143), which took East Indies'
  word 4313 → 4461. `find_repair_spot` is a seam on both of its arms, so
  what the crate carries is the scholar exemption, the `was_builder`
  clear, the `reg_cities` gate, the ten-site walk and the `idle > 6`
  cut-off.
- `Sim::scout_thinks` and `Sim::unit_is_scout` — §2's gate, wired into
  `Sim::think`'s tail in `crates/sim/src/orders.rs`, where it is exclusive
  with `think_join_army` as it is in the original. **The other arm caught
  up 2026-08-29** (item 68): `think_join_army` was joining any attacker,
  where §2's listing joins a supply wagon or a hero and nothing else, so
  the AI's woodcutters were being conscripted and marched off. This
  section had the listing right; `docs/ARMY.md` §4 did not.

§7's `invalid_loc` is not a new entry point: `crate::path`'s
`Sim::invalid_loc` already carries `UnitData::invalid_loc` and this call
site is its all-flags-zero case. **One seam of it closed with this
mechanic** — `WorldData::is_cliff_at@0046f8c0` is exactly
`(TData.mask & 3) == 1`, so `crate::world::tile::OBJECT_CLIFF` is named and
the land arm refuses a cliff as the original does (`docs/PATHFINDER.md`
§11).

§5's `CityData +0x4c` is **not** carried, and it is a deliberate omission:
the only writer is the mark at the end of §5, which an AI scout can never
reach (its ring counter comes out at 13 or 9, never 12 or 8), and no
human's scout reaches this function at all. The simulation reads it as
always clear and `debug_assert!`s that the mark is unreachable, so a future
change that makes it reachable fails loudly rather than quietly.

The checks:

- `sim::scout`'s own tests: `circle_init`'s first rings and its eight
  neighbours; the ring walk alone, on a world where everything is seen, at
  its six rotations and four phases; a world where everything is unseen,
  where ring 1 is taken whole and ring 3 breaks at its first cell; §2's
  gate from both sides; and the `city_num == 0` fall-through to §11's
  stride draw. Four deliberate breakages, each made to fail before it
  landed: `step` 1 instead of 2, the early exit removed, the phase guard
  relaxed to `>= 0`, and the fog gate short-circuited.
- `rondata::diff`'s
  `run20_s_ai_scout_draws_ten_at_frame_0_in_four_rings` — the whole ten as
  a **sequence**, not a count. It reads `rontrace-run20.log` through
  `rondata::trace`, filters it to the draws `think_scout` took itself
  (`scout::CODE`, the function's address range), and compares site for
  site against the harness's own marks (`scout::SITE_ROTATION`,
  `SITE_PHASE`, `SITE_CELL`, expanded by `diff::mark_sites`). Plus the
  frame-0 count (175 against 175) and §9's `EXPLORE_TO` at ring 5 of the
  AI's city. Made to fail by transposing two of the three marks, which
  leaves the count at ten and the sequence wrong — the case a total cannot
  see.
- `rondata::diff`'s
  `run33_s_scout_re_targets_at_361_on_the_original_s_cell` (2026-08-30) —
  the one call in the corpus where the **cell filter** decides something.
  Three hundred frames into run33 the AI scout `1/0` re-targets, and the
  original spends twenty-seven draws there over seven rings; this compares
  the whole sequence and the destination the dump prints for the order the
  call issues, on a stream the simulation **reaches** rather than has
  installed. Made to fail by putting §7's surface probe back on `4*wx`,
  which is the defect it was written for: twenty-six draws against
  twenty-seven, and the wrong cell.
- `rondata::diff`'s
  `run33_s_scout_re_targets_at_482_on_the_original_s_ring` (2026-08-30) —
  the same scout's *next* re-target, a hundred and twenty frames later, and
  what it pins is §7's **fog** read rather than its surface read. The
  original scores three cells in the first city's ring 7 where this
  simulation scored two: cell `(56, 28)` was seen here and not there,
  because `Object::update_seen` had been throwing the scout's vision disc
  along the guy's eased facing instead of `UnitData::angle`, the unit's own
  heading (`docs/VISION.md` §3), and on frame 168 the scout was mid-turn
  with thirty-one degrees between them. The trace cannot say *which* cell,
  since every accepted cell draws at the same site — §8's arithmetic can:
  of the five cells this refuses in that ring, `(50, 26)`, `(48, 20)` and
  `(48, 24)` score 48, 0 and 32 against the winner's 76 and would have
  taken the frame, so only `(56, 28)` and `(58, 28)` are consistent with
  the destination the dump prints, and only `(56, 28)` was revealed on a
  frame the scout was turning. The word went 482 → **571**.
- `rondata::diff`'s `a_scout_with_no_city_near_scans_its_whole_region`
  (2026-08-31, item 110) — run39's frame 1373, the one frame in the corpus
  that reaches §11. Six ring pairs and **no** `+0x64c` (every cell within
  twelve of the AI's city has been seen by then), then `+0x941` once and
  `+0xaba` five times; the sequence and the destination the dump prints on
  1374, `dest 37368, 33528` for cell `(48, 43)`. Made to fail three ways:
  the stride draw's mark removed, the coordinate sweep transposed to
  column-major (**one** accepted cell instead of five), and the surface
  probe put back on `4x` (four instead of five). East Indies' word went
  1373 → **1570** and its ticks 1374 → **1477**.
- **§11 has a second corroboration, and it is not a test** (2026-09-01,
  item 140). On run54's frame **4005** the AI scout `1/0` — just ashore on
  a new island — runs the fallback on region 6: `size` 151, stride
  `(151 + 99)/100 + 4005 % 8 = 7`, start `60673 % 7 = 4`, and of the
  twenty-two cells that walk strides through **ten** pass the fog, the
  location test and the surface test. Ten is exactly what the original
  spends. Sweeping the other seven phases of the same walk gives 47, 32,
  26, 19, 17, 11 and 11, so the count is unique to the frame's own phase —
  which says the fog map, `invalid_loc` and the coordinate list all agree
  with the original's, not merely their total. The winner is cell
  `(48, 30)`, and the scout arrives there on **4110** — the very frame
  run54's trace throws its next `+0x941` and its next ten `+0xaba`. It is
  not pinned as an assertion because the frame is past the newest
  full-detail dump's own length; item 141's capture is where it can
  become one.
- `rondata::diff`'s
  `run63_s_window_is_where_the_ai_s_colony_site_appears` (2026-09-02) —
  §11.1's **gate**, over the 271 frames either side of East Indies' word.
  It compares every dumped unit's position on every frame of the window and
  the ten `SITE`s of both leaders field for field, 27,000 of them, which is
  the first time that record has been compared on this map at all. The
  tenth slot — `(34, 33) val 9728 dist 2` from 5577 — now agrees; 7,122
  fields do not, and they are the four sites the AI has carried since long
  before the window (`compute_site_stats`' arithmetic, booked). Two units
  part on position before the word and both are new ground: `1/18` is five
  frames ahead of the original on the same order and the same row, and
  `1/17` turns three frames late on the same line. Both are pinned.
- `run20_s_pasture_grows_nothing_and_its_five_animals_draw_six`, whose
  frame-0 row moves from 165/175 to **175/175** with this.
- `rondata::diff`'s
  `run39_s_sixth_farm_lights_the_cells_its_scout_then_paths_around`
  (2026-08-31, item 99) — which is **not** this mechanic and is here
  because the frame it pins looked exactly like it. East Indies parts at
  413 with two `do_idle` anims and this call's nine draws missing, and the
  cause is three cells of fog three hundred frames upstream: a building
  lights its own disc when it finishes (`docs/VISION.md` §2.1), nothing
  here did, and the scout's `EXPLORE_TO` path therefore ran through
  ground the original could see and priced accordingly. The scan itself
  was never wrong; the scout was twelve frames late to run it. The word
  went 413 → **576**.
- `crate::no_float` and `crate::soak` as everywhere else.

## 14. The explore path through a city its owner has not seen (item 647, 2026-09-23)

*run157, chapter seven-b's control (`docs/GOLDEN.md` §11). Opus 5.5.*

**The word.** On 1187 the AI scout `1/0` spends 10 draws against 9. Its
explore path, built on frame 1076, parts on block 1077: 47 nodes against
48. Both paths agree from the goal to `path[40]`, cell (46,30). From
there the original's walks south to (46,31) and east along row 32. This
crate's cut diagonally to (47,31) and east along row 31. The target
agrees (`orders_x/y` 45816, 10488 on both sides), and so does the
scout's own position until 1116. So the choice of target in §3–§9 was
never in question; the path was.

**What would have killed each reading**, written before the code was
read (`docs/GOLDEN.md` §3, point 5):

- *The same target, pathed differently*: dies if the target parts on
  or before 1077 (block 1077, `orders_x/y` and `path[0]`). It does not.
- *Different targets*: dies if the targets agree through 1137. They do,
  so this reading is dead.
- *A blocker or a tile state differs under the path*: dies if every
  step the 1076 search priced answers the same on both sides. It fires
  on the first shared `calc_cost` key that answers differently.

**The instrument was already on disk.** run157's `rontrace.cfg` carries
`callwin=0-1200`, so the original's `astar_path` and `calc_cost` are
proxied across the whole capture (`docs/PATHFINDER.md` §17's harness).
On 1076 the original priced 945 steps and this crate 969. They share
587, and **nine are priced apart**. Every one of the nine steps into cell
(48,31) or (47,31). The original's answer is 304 straight and 312
diagonal: 128 for seen ground to a scout, 20 × 9 for blocked tiles, − 4
for own ground, and + 8 for a diagonal. This crate's answer is 1 and 9,
the price of *unseen* ground to a scout (`docs/PATHFINDER.md` §5). The
step into (48,30) is 304/312 on both sides.

**Whose ground.** The two cells are the south half of the Small City
`1/2007`'s footprint: 7 × 7 at (36960, 23904), tiles 189–195 × 121–127,
half-cells 94–97 × 60–63. The AI placed it on 1069, and it is
unfinished (`mylos 0`). Every `mylos` and every position of who=1's
agrees with the dump up to 1116, and this crate's discs still left those
half-cells dark. So no line of sight of who=1's covered them, and
something other than a disc lit the footprint in the original's
`seen2`.

**The writer is `Wall::start@0063e810`.** Between `mask_me` and
`check_ever_seen` it walks the footprint, `x_size × y_size` (not grown,
as `update_local_seen`'s rectangle is), and for every tile on the map
ors `1 << who` (the `SubObject`'s own `who` byte, `+0x9`) into `seen2`
at `(tile >> 1)` and into the cell's `WData +0x14`. It is a raw byte
write, not `set_seen`, so no rare's reveal or contact follows from it.
`docs/VISION.md` §6.1 had carried it as a seam, on the reading that the
ground is the owner's own and its line of sight covers it. That holds
for a building a citizen stands beside. It does not hold for one the AI
places out of its own sight, which is what this capture reaches.

**With the write**, the 1076 search is 945 steps on both sides, all 945
shared and every one priced alike. The path is 48 nodes, and
`GOLDEN_WORD_CHAPTER_SEVEN_B_CONTROL` goes **1187 → 1200**, the capture's
end, with no value parting. The scout's eighteen rows under the old word
go, and only `1/1`'s group id on 990 stands (§11's own row, not this
mechanic's).

**What checks it**:

- `chapter_seven_b_s_control_scout_search_is_priced_as_the_original`:
  the search, key for key, against the proxy. Its floor commit
  (`33952d3`) pinned the nine keys before the fix was judged.
- `chapter_seven_b_s_word_frame_is_widened_whole`, over the capture
  whole.
- `chapter_seven_b_s_control_holds_to_the_golden_word`.

**Not parked 635.** The scout `facing` row on run146's 847, which stands
in run156 and as run157's first-block `order:move.facing`, is untouched.
It is an order field on the explore move, and this is the fog under the
path.

## 15. The spy, and the lineage test that was a seam (item 664, 2026-09-23)

*run171, chapter eight (`docs/GOLDEN.md` §12). Opus 5.5.*

**The word.** On 617, the Spy `1/9`'s birth frame, the original spends
80 draws and this crate 9, parting at draw 3. The original's 71 are one
`+0x941` and seventy `+0xaba`, all under the chain `Unit::think+0x7da <
Unit::do_idle+0x94`: one region scan (§11). The Spy is guy type 58,
which is `0x3a`, `SPY` itself. On 618 it holds an `EXPLORETOORDER` to
(4344, 10488), which is tile (22, 54) = (4·5 + 2, 4·13 + 2): cell
(5, 13)'s centre, the region scan's target shape. Group 66 is first held
on 618, by the Spy alone.

**What would have killed each reading**, written before the listing was
read (`docs/journal/2026-09-23-item-664.md`):

- *The tail routes the Spy to `think_scout`*: dies if the listing's
  predicate does not test `is(0x3a, 0)`, or if the widening's first row
  on 618 is another unit's. Neither fires.
- *`think_scout` seats the Spy in group 66* (§9's `push_group(force =
  1)`): dies if group 66 is held on 617 or before. It is not.
- *The 71 are one search*: dies if `+0x941` is drawn twice on 617. It
  is drawn once.

**The listing.** The tail at `005f75dd`–`005f7615` tests `type->role &
0x10` (`+0x2c8`), then pushes `0, 0x3a` and calls the type's own
`is` through its vtable's `+0x60`, as `ObjectData::is@00653790` forwards.
A non-zero answer, then `Object::get_army@00649d70 < 0`, calls
`think_scout(this, 0)`. §3's branch at `005f688e` makes the same call,
and a spy takes the region scan straight away with `best` untouched. So
§2 and §3 were read right. **This crate carried the test as a seam
answering false**, because no spy stood in any capture before run171.
`Sim::unit_is_spy` is now `unit_line_is(u, SPY)`, the lineage test
`army.rs`'s `come_out_join_army` already used.

**The loop the count rests on.** The stride is computed at
`005f68e3`–`005f6931`: `max(1, (Region +0x14 + 99) / 100)` plus
`Game::frame % 8` (the signed `and 0x80000007` fold). The draw at `+0x941`
is taken only when the stride is above 1 (`005f6937`). The loop steps
`i += stride` at `005f6c4b` and runs while `i < Region +0x14`
(`005f6c53`, `jl`). So one scan spends one `+0x941` and one `+0xaba` a
cell it accepts. On 617, `617 % 8 = 1`.

**With the test**, the Spy takes the scan on its birth frame and draws
all 71 in the original's order. On 618 it holds the original's order,
path, group and `form_mod` 50, and its nine rows under the old word are
gone. `GOLDEN_WORD_CHAPTER_EIGHT` goes **617 → 659**. The new word is
the first blow's frame, and no spy draws on it.

**What checks it**:

- `a_computers_spy_explores_by_the_region_scan`, in `sim::scout`: the
  gate takes the computer's spy with no scout bit and refuses a human's.
  The spy spends one offset draw and one per accepted cell, even with its
  own city in the region. Made to fail twice: with the seam put back, and
  with the spy dropped from §3's branch, which spends the city loop's 10
  draws where the scan spends 101.
- `chapter_eight_holds_to_the_golden_word` and
  `chapter_eight_s_word_frame_is_widened_whole`, the second now over
  605–660.

**What 617 does not establish.** `think_spellcaster` is still a seam
(§13 item 10). On 617 the Spy spends no draw before `+0x941`, and the head
does not return. That is consistent with the seam, not a reading of it.
A spy with a target in range would be the capture that reads it.

## 13. What is not established

0. **`think_scout(1)`'s redraw and re-entry** (§17): the redraw is read and not
   seen on a trace; the re-entry's depth of 64 is ours, not the original's.

1. ~~**The region fallback's cell walk** (§11). It needs `Region.coords` in
   the generator's order and no dump carries it. *Capture:* none would
   help; a `REGIONS` dump detail that printed the coordinate list would.~~
   **Read and implemented 2026-08-31** (item 110): the order is not the
   generator's, it is `Regions::rebuild_coords@0067f800`'s row-major sweep
   of the cell grid, and §11 is now diff-backed on run39's frame 1373.
   What that frame does **not** separate, and what therefore rests on the
   listing alone: the `× 16` distance scale, the `score *= 2` at
   `005f6bb9`, and the sense of `local_74`. Each was inverted in turn and
   East Indies' word held at 1570 — the five cells order the same way
   either way, and `best` is still 99,999,999 when the scan starts, so no
   capture yet compares a region score against a city one. *Capture:* a
   frame where the city loop wins a cell at a score between 200 and 799
   and the region scan then runs, which is the only shape that reads the
   doubling; and a **human-led AI** or a naval scout for `local_74`.
1b. ~~**The `best > 99999998` tail** (`005f6d74`) … unread and
   unmodelled.~~ **Read and implemented 2026-09-01** (item 134): a
   non-air unit sets `Region.scouted`'s bit for its leader on its own
   region and clears `Region +0x3c`; a naval unit goes to `add_to_army`
   (~~still a seam~~ **built by item 1297**, below); a citizen
   (`0x32`/`0x33`) that is not exploring and has no city in its region
   returns 0; everything else calls `Unit::think_civilian_transport(0)`,
   which is `docs/TRANSPORT.md` §7. East Indies **does** reach the tail
   with nothing found — run54's frame 3584, the AI scout `1/0`, and the
   island it then sails to is what the word parts on at 3608.

   **The naval arm, from the listing and a diff (item 1297,
   2026-09-30).** At `5f6db5`, after the mark (`cmpl $2, 0x218(type)` at
   `5f6d7a` skips it for air): `cmpl $1, 0x218(type); jne 5f6dd7`, then
   `call Unit::add_to_army@005f7740` and `setns` — the call's answer is
   whether the returned army slot is `≥ 0`. For a sea unit
   `add_to_army` asks `Armies::find_army` with no range and no unit, and
   a found army's first member is walked to by `go_to_unit`: a
   `go_to(…, 2 = ATTACK_TO, 0, 0x300)` when the unit is more than `0x480`
   away (`docs/ARMY.md` §4.3). **Diff-backed** on East Indies at Toughest:
   run346's Caravel `1/35` (`TypeIndex` 325; the second pair's word
   11549) arrives at its explore target on 11523, its region scan spends
   one `+0x941` and scores nothing, and on run490's block 11524 it stands
   in army 3's group 72 (4 → 5 members, the group's `stamp` 11523) with an
   `ATTACK_TO` to (43128, 32808) and a 24-step path. This crate held the
   arm as a seam: the Caravel stood idle, thought again on 11549 with that
   frame's stride and found six cells to explore. Built as
   `Sim::think_scout`'s sea tail calling `Sim::add_to_army`; the unit
   test is `a_sea_scout_with_nothing_to_see_joins_the_nearest_sea_army`,
   and the arm is held by the walk (with the seam back, East Indies parts
   at 11549 again), by run490's widening and by that test.
2. ~~**`Unit::find_goody_box`** — the very first thing `think_scout` does
   for a land unit, and it returns 1 (and skips everything here) when it
   finds a goody box to walk to. Not read; the simulation treats it as
   always failing.~~ **Read and implemented 2026-08-31** (item 106):
   `docs/GOODY.md` §7 is the 49-cell sweep, its two fog gates and the
   `EXPLORE_TO` it issues. It is still true that no capture *accepts* at
   this call site — the one that fires on East Indies is
   `Unit::do_explore_to`'s fifteen-frame look, and by the time a scout is
   idle beside a box the box is taken.
3. ~~**The score's danger term** (§8). Zero in every capture. *Capture:* a
   window at a frame where `GameDaemon::calc_danger` has written a non-zero
   figure near a scout, with the scout's chosen target in the same window.~~
   **That capture was taken and it is run94** (2026-09-17, item 319): the
   window [7754, 8045) holds the AI scout's whole explore leg on Great
   Lakes, block 8002 carries the destination the term decides, and §8.2 is
   the answer. The term is routed to `World::danger_half` and diff-backed.
4. **The goods halving** (§8) needs `city_num` to be 0 or 1; every capture
   has the AI at exactly one city at frame 0, so the `& 0x10` arm is live
   and the `& 0x02` arm is not. Which good bits those are is not read.
5. **`find_unit_ordered`'s filter chain** (§8/§9). The simulation
   implements the predicate the call site asks for — same basic type (the
   `FROM` root since item 3857, §8; diff-backed), mine,
   not me, within `0x600` — and not `Search::valid_search`'s
   leader-visibility layer, which for a search of one's *own* units is
   believed to be a no-op. *Capture:* two scouts of one AI leader within
   two cells of the same candidate.
6. **`CityData +0x4c` is never written by an AI scout, and never
   cleared.** The mark's constant is `(L == who) * 4 + 8` and the ring
   counter that meets it can only be 12 or 8, which `step = 2` and the
   foreign arm's `max_ring = 3` both miss — so the bit is unreachable from
   here for a computer's scout, and nothing in the export clears it. Read
   as an oversight in the original and transcribed as it stands; the
   simulation does not carry the field and asserts the mark unreachable
   (§12). *Capture:* a long window with a **human's** scout on the
   `unit_masks & 0x100` call site, which is the only path that can set it.
7. **The `short` at `WData +0`** (§7), the second arm of the seen escape.
   Unnamed in the type record; the simulation reads it as the cell's
   first field and the harness's worlds leave it 0, so the escape never
   fires there.
8. ~~**The `think_scout` call site inside the human block** (§2), gated on
   `unit_masks & 0x100`. Not modelled.~~ **Modelled and diffed** (item
   4291, `docs/CLIENT_INPUT.md` §31.5; run1627). The issuer is the AUTO
   EXPLORE button's `unitmask(0x100, −1)` (item 4288), which
   `Group::action_unitmask@006fcb90` toggles into
   `Unit::auto_explore`. **Its one other writer is built too** (item
   4973, `docs/RECGAME.md` §19.1): `Unit::work@0060d180:73`–`:77` clears
   it on a frame whose front order is not `ATTACK`, carries the action
   bit and is not `EXPLORE_TO` — a person's move ends the exploring
   (row 16's Scout on 12001). The readers built:
   - `think`'s head skips the off-phase `near_o` arm, the Dutch merchant's
     and the auto-attack for the bit;
   - the human block calls `think_scout(this, 0)` on every think the
     mod-16 gate lets in, then returns;
   - `think_scout` sends the unit down the city loop whatever its type,
     and the citizen's early `return 0` is skipped for it;
   - a plain human's unit (`0x40000` clear) walks every ring (step 1) to
     12, then 8, around any city; a city whose `CityData::scouted` holds
     the leader's bit is passed over, and the bit is set when the walk
     comes out at `(leader == who)·4 + 8`.

   run1627 plays the minted file to 7500, and our walk agrees on every
   frame's draws and all 700 records of 6800..7499. Slot 0's Scout keeps
   the original's path on six frames read, from (4399, 32004) on 6821 to
   (3552, 34526) on 7499. **Not established**: whether `scouted` is set
   inside that window (the take prints no `CITIES`), `reveal_fog`'s
   goody box, `work`'s clear, `think_civilian_transport`'s `EXPLORE_TO`,
   and `action_move_near` carrying the bit. None of the four is built
   (parked 4291a). (It was "the second call site" here until 2026-09-01;
   there are **three**, and the one a capture does reach is §11.1's.)
8b. **The order's destination is refined a frame later, and by what is
   not read.** §9 issues the move at the **tile centre**, `4·cell + 2`
   scaled to `tile·0xc0 + 0x60`. Run33's dump prints `1/0`'s new order
   first on frame 362 with `dest 37368, 18168` — the centre plus 24 on
   both axes, which the simulation reproduces — and on frame 363 with
   `dest 37344, 18144`, the centre exactly. So something between the two
   frames takes the offset back off and this crate does not do it; the
   harness's order diff holds for `1/0` to 483 regardless, so no score
   sees it yet. *Capture:* a `UNITS=3` window over the two frames after
   any `EXPLORE_TO`, with `GROUPS=1` to say whether the group's own slot
   layout is what writes it.
9. ~~**The upstream stream, not this mechanic.** On the frame's own stream
   the harness reaches `think_scout` two draws early (§10), so the target
   it picks is not the original's on any map where the rotation matters.
   Everything in §5–§9 is checked on the trace's seed and nothing here is
   checked on the frame's; closing the stand/wrap swap is what would join
   the two. *Capture:* a frame-0 `GUYS=4` window (`docs/SYNC.md` §6).~~
   **Closed 2026-08-26** (`docs/SYNC.md` §5.1, §6): the swap was one line
   of `do_non_flat_gather`, the two streams are now the same one on both
   traced maps, and this mechanic's ten draws are reached at the
   original's own word without installing it. The capture was not needed.
10. ~~**`Unit::think_spellcaster`** at the head of §3, which an AI scout
    calls on every one of these frames and which draws nothing in any
    capture. Unread; the simulation skips it. *Capture:* a window with a
    caster whose spell is off cooldown.~~ **Read and built for the
    computer's arm** (`docs/AI.md` §80.5, item 971): it draws nothing on
    Easiest because its arm returns below difficulty 2, and at Toughest a
    special unit throws a coin there on frame 0 (run346, run347). Its
    target searches, the hero arm and the human arm stay seams.

## 16. The special's slot: `UnitData +0x86` on a scout (item 4113, 2026-11-10)

**What it is.** A unit whose type carries `unit_flags2 & 0x10`
(`UnitData::is_special`, the scout line — §2's gate) is born into a slot
of its leader's **specials list**, and the slot's index is the value of
the union at `UnitData +0x86` for the rest of its life. The units line of
the checksum folds it (`docs/CHECKSUM.md` §18); nothing in this crate
reads it back. The list's record is a `Caster` (a special's spell state),
which this section does not model: only the index is carried.

**Its writers** (every store to `+0x86` in the export, grepped by offset,
by `field_0x86` and through a `UnitData *`; each read whole):

| writer | what it stores | reached here |
|---|---|---|
| `UnitData::UnitData` | 0, the constructor | overwritten by `Unit::init` before any read |
| `Unit::init@00612100:275` | −1 | every birth |
| `Unit::init:405`–`:460` | the union's arm: a **hero** (`unit_flags2 & 0x20`) `Heroes::init_hero`'s slot; else a **land caravan** `Caravans::init_caravan`'s (`docs/CARAVAN.md` §2); else, for a type whose `TypeIndex` is not `0x32..=0x35` (the citizens), a **special** `Specials::init_special`'s | the scouts' births |
| `Specials::init_special@007401c0` | the first record below the leader's mark (`LeaderData +0x43c`) whose in-use bit (`+0x28 & 1`) is clear, else the mark itself, the array grown when the mark is its length; the mark becomes `max(mark, slot + 1)` | every scout |
| `Specials::close_special` (from `Unit::close:396`–`:404`) | clears the bit and walks the mark down past every free record at the top | a scout's death |
| `Heroes::init_hero@0073a330`, `Heroes::close_hero` (from `Unit::close:360`–`:369`) | the same shape on the heroes list, `LeaderData +0x420` | a general's birth and death |
| the caravan's, the herd's, the hold doober's | `docs/CARAVAN.md` §2, `Herd::create_units`, `docs/ORDERS.md` §6.12 | their own units |
| `Object::eject_contents`, `ScenarioEditor::add_unit` | a caravan's slot handed from a carrier; the editor's | no |

`Specials::init_special` has one caller (`Unit::init`) and
`close_special` one (`Unit::close`); the same holds for the heroes. So the
rule is a slot table and nothing else: `crate::units::slots::SlotList`,
taken at `Sim::add_unit` (`Sim::init_caster_slot`) and given back on the
death path's tail (`Sim::close_caster_slot`).

**Values.** Run 1562's frame 91: the two scouts `0/0` and `1/0` read 0,
each its leader's first special. Run1100's frame 5408: the three scouts
`0/0`, `1/0`, `2/0` read 0. No general stands on either frame.

**How it was established.** The writers by grep and reading; the value
**diff-backed** on both scouts of frame 91 by the units line
(`diff::checksum_lines::the_units_line_is_the_original_s_range_by_range`),
and consistent with run1100's three.

**Not established.** A second special for one leader, a slot reused after
a death, and every hero: no frame on disk holds one, so the list's reuse
and the mark's walk rest on the reading. A unit both hero and special
(`Unit::close` would close both lists at one index) is not modelled; no
shipped type is known to be both. The `Caster` record's spell state is
not this section's.

**Across every dump on disk** (item 4118): 35,161,317 unit records in
1,173 dumps print `hero` equal to `special` on every one, because both print
this one short. A slot (≥ 0) is printed on player units of types 54, 57, 59,
60, 69 to 81 and 318, 319, 352 to 357, which never print −1; types 50 and 51
(citizens: a hold doober's slot, `docs/ORDERS.md` §6.12) print both; every
gaia animal prints its herd. Comparing the union in `widen_block` parted
7 tests on 24 units. The ones whose types were read are citizens holding a
doober (run1450's 2601). The earliest is a slot issued to a different unit
(run1066's 2333, `1/99` against `1/100`; its type not read). Parked 4118a;
the key stays owed (`diff::coverage`).

## 17. `think_scout(1)`: the random cell (item 4957, 2026-12-01)

**What it is.** `Unit::think_scout@005f6010` takes one parameter, and only
`Unit::think_civilian_transport@005f40d0` passes 1: its refusal arm
(`5f41a2`..`5f41bd`) and its no-island tail both call `think_scout(1)` when the
unit's `unit_masks & 0x100` is set, the AUTO EXPLORE bit (item 4291;
`docs/TRANSPORT.md` §7). Every other caller passes 0, and §3 is that call.

**The arm** (decompile `:115`–`:155`, listing `5f6104`..`5f61f4`), after the
goody box, the spellcaster offer and the region read, and before the city loop:

1. The unit's region's `size` (`Region +0x14`). At 5 or fewer the arm does
   nothing and the body runs as for 0. Its `param_1` is overwritten with the
   region's record offset, but the body reads it only as a best tile's seed,
   which any best overwrites.
2. Above 5, `i = get(0, 0xffff) % size` (call `5f6130`, return `+0x125`; no
   draw for a size of 1, which this arm cannot see) and the cell `coords[i]`
   (`+0x7c`, 8 bytes a cell, §11's row-major order).
3. While that cell's `WData.flags & 0x70` (`World +0x134`, byte 0 of the
   `0x1c`-byte record) is set, a redraw (call `5f61aa`, return `+0x19f`),
   counted; past fifteen (`cmpl $0xf` at `5f61d1`, so after the sixteenth
   redraw, whose cell is not tested) it returns 1 with no order.
4. Otherwise `LAB_005f6c70`: §9's one-member group, `push_group(force 1)`,
   and `action_move_to` the tile `4x + 2, 4y + 2`'s centre, `EXPLORE_TO`.

**The re-entry.** At 5 or fewer the body can reach §3's tail again, whose
`think_civilian_transport(0)` refuses or finds no island and calls
`think_scout(1)` once more. The original recurses until a pass finds a cell (a
region scan's offset draw can visit other cells) or the stack gives out. Ours
counts the re-entries on one think and answers 0 past
`scout::PARAM_REENTRY_MAX` (64), a SEAM.

**How it was established.** The decompile and the listing, read end to end
(the redraw cap off `5f61d1`). Item 4953 named the arm on row 46's trace frame
11979 (`docs/RECGAME.md` §18.2): the human's exploring Scout `0/0` draws there
at `think_scout+0x125 < think_civilian_transport+0xf2 < think_scout+0xe0a`.
Tests: `scout::tests::an_exploring_scout_with_nothing_left_draws_a_random_cell_of_its_region`,
`think_scout_one_redraws_sixteen_times_and_then_sends_nothing`,
`a_five_cell_region_falls_through_and_the_reentry_stops`.

**Not established.** Which bits of `0x70` the map maker sets on which cells is
`docs/FORMATS.md`'s and the cell loader's, not this section's; the redraw has
not been seen on a trace. The re-entry's depth is a stand-in for a stack the
original does not bound.
