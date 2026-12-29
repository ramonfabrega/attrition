# CHECKSUM — the original's sync checksum, its oracle and its instrument

Item 4060, the first item of step 5 (`docs/TRACKS.md`, "The milestone";
`docs/DECISIONS.md` entry 119). It changes no simulation code. It builds
what every later checksum item diffs against: a reader for the record the
original prints, an instrument that re-runs the original's own walks on a
packet and prints every byte they hand over, and the ledger of those bytes.

**Confidence.** The arithmetic, the fifteen lines and the pairing of a
packet with its record are **diff-backed**: on run1100's packet the
instrument reproduces all fifteen printed lines of record 3502, and on
run 1562's — the minted game's playback, item 4088 — all fifteen of
record 3201. On both it parts, as it should, from the record one tick
later (§3). The ledger's field names come from the type records
(`types.txt` in the decompile export, and the PDB's own field lists
where the export's record is incomplete). Its byte counts are measured
on those two frames (§4). The first state line ported, items, agrees
byte for byte on run 1562's frame (§11), and so does the second, cities
(§12), and so does the third, goods (§13, item 4093), once the built
start runs setup's goods scan. ~~Goods is held out on one byte, good 15's
`ever_seen` (§13).~~ Builds (§15), guys (§16) and units (§18, item 4113)
agree byte for byte too. What
rests on a reading alone is listed in §10.

## 1. What the checksum is

- **A walk folded by Adler-32.** A checksum is a `DataWalk` whose fold,
  `CheckSum::walk_function@00936ff0`, takes each byte range a
  `walk_data` hands it, adds its length to `size` and folds its bytes into
  `accum` with the original's Adler-32, `adler32@00a46830` (zlib's: modulus
  65521, the sum seeded from `accum`). Order matters, and every byte of
  each range goes in raw. That includes padding, and it would include a
  pointer or a float if a range spanned one (§9).
- **One walk, one figure, outside the fold too.** `CheckSums::check_groups@00937530`
  folds eight words through zlib's own `adler32@005089d0` after its walk.
  They are copied to a stack local, so they never reach the fold. The
  instrument's first run parted from the original's `groups` sum on
  exactly those 32 bytes (§3).
- **Fifteen lines.** `CheckSums::check_all@00936560` resets `accum` to 1
  before each of units, builds, walls, ammo, deaths, groups, guys,
  leaders, cities, items, goods, world, rules, scenario data and script
  run time. It logs each line through `SyncLogger::logToMemory<unsigned_long_&>@00463930`,
  and their wrapping sum as `total`. The first twelve are the simulation's
  state; rules is the data layer's; the last two are the scripting
  machine's image (DECISIONS 119).
- **Two records a frame, inside a `DUMP_ALL` window only.**
  `Game::do_frame@00591ef0` calls `GameLog::begin_frame@00932a70`, runs
  the tick, then calls `GameLog::end_frame@009329d0`. Each calls
  `GameLog::full_dump@00930380`, which, with the dump-all flag set, prints
  `GameLog::say_checksum@00930b30`'s record before the dump. So a windowed
  frame `n` prints a **begin record** (the first child of `BEGIN FRAME n`)
  and an **end record** (beside the block, after the tick).
- **A packet at logger frame `n` is the end record's state.** The packet's
  boundary is `GameLog::end_frame` entry, before `full_dump`
  (`tools/explore/frame_snapshot.py`). The end record of frame `n` is
  computed on exactly the state the packet copies. That is diff-backed
  (§3): the instrument on run1100's packet (logger frame 5408) reproduces
  record 3502, frame 5408's end record. It parts from 3503, frame 5409's
  begin record, on the six lines frame 5409's tick moves.

## 2. The record, and its reader

`rondata::checksum` (`crates/rondata/src/checksum.rs`) reads every
`CHECKSUM n` record of a log whole: its number, `FILE`, `LINE`, then every
labelled line in print order — a prefix of `RECORD_LABELS`'s 64 labels
(the eleven subsystem lines with the sixteen `World` lines among them,
`Rules`, `game_random seed`, `Game`, and level 16's 34). `Record::get`
gives a line by label (`World` is the sixteenth, the whole world);
`Record::fifteen` gives `check_all`'s fifteen in its order.

Each record is placed by the hook that printed it: `Setup` (any `FILE`
other than `gamelog.cpp`), `Game` (`begin_game`'s, before the first frame
block), `Begin(n)` (the line before is `BEGIN FULL DUMP` and the one
before that `BEGIN FRAME n`), `End(n)` (any other windowed record after
`BEGIN FRAME n`). It reads lines, not the block tree: a frame's end record
sits beside its block, and a window the tracer's `@dumpall` opens mid-frame
prints that record with no `BEGIN FULL DUMP` above it at all (run1100's
3502), so the tree has no one place for it. Labels are matched in print
order, so a `label value` line past a record's last line is not taken
into it.

**The hook is where the record printed, not which half of the tick it
is.** An `@dumpall` window holds two records: the first is the
packet's state, the second is one tick later (§3, on both pairs). Where
the frame's block is already open when the window starts, the first
prints beside it and reads `End(n)` (run1100's 3502). Where nothing
else prints in the frame, the first opens the block and reads
`Begin(n)` (run 1562's 3201, under `BEGIN FRAME 91`; its second, 3202,
reads `Begin(92)`). A packet at logger frame `n` reproduces the first
windowed record of frame `n` either way, and
`checksum::tests::the_instrument_reproduces_the_printed_record` takes it
so.

`gamelog::Log::frame_seeds` reads the begin record's seed and calls it
engine frame `n − 1`'s; the reader agrees with it on run1100 (its test,
`run1100_s_records_are_read_whole`). The reader is not one of
`diff::oracle`'s `SCHEMA_SOURCES`, so editing it writes no oracle-cache
generation.

Its tests: a synthetic log (all four hooks, a level-14 setup record, a
label out of print order); a changed line that parts on that line alone;
run1100's two records, each 64 lines, its quiet lines (`searcher`,
`scene`, `message_win`, `storm`, `Ammo`, `Walls`, `Deaths`) reading 1 and
its busy ones not — a reader that defaulted to 1 would pass the first half
and fail the second — and the seed held against `frame_seeds`; and the
instrument's values (§3). All four were red first under a stubbed reader.

## 3. The instrument

`tools/recomp/checksum.py <exe> <packet> [--gamelog F --record N]
[--stream] [--ledger] [--values]` enters `CheckSums::check_all@00936560`
on a packet under unicorn, the way `tools/recomp/step4.py` enters any
function (`docs/EMULATOR.md` §8): the capturing thread's TEB as `fs:`, a
fresh stack, the clock and heap imports stubbed (plus `strrchr`). Its two
sync-logger calls are answered in Python, and each value-carrying one
ends a line and carries the original's `accum`. The fold
(`CheckSum::walk_function@00936ff0`) and both Adler-32s are hooked at
entry and left to run, and each range is recorded before it is folded:
line, owner (the function of the call site, and its `this` when that
function is the innermost live walker frame), site, address, length,
bytes. The tool's own Adler over the stream is a second sum, held against
the original's line by line. It takes 8–18 s.

**Reproduced on run 1562** (item 4088; the minted game's playback,
packet `~/ron-golden/run1562/map-14/frame-snapshot.bin`, logger frame
91; record 3201 of its `gamelog_p.txt`, archived as
`gamelog-run1562-greatlakes-playback-of-minted-packet-91.txt`; 9.2 s):

| line | printed (3201) | instrument | ranges | bytes |
|---|---|---|---|---|
| units | 27230589 | 27230589 | 1084 | 19,642 |
| builds | 2869973639 | 2869973639 | 519 | 4,923 |
| walls | 1 | 1 | 0 | 0 |
| ammo | 1 | 1 | 0 | 0 |
| deaths | 1 | 1 | 0 | 0 |
| groups | 3941922214 | 3941922214 | 556 | 37,010 |
| guys | 2502350161 | 2502350161 | 368 | 9,308 |
| leaders | 2813959641 | 2813959641 | 267 | 58,343 |
| cities | 1233128295 | 1233128295 | 6 | 228 |
| items | 1548048405 | 1548048405 | 110 | 484 |
| goods | 1939436390 | 1939436390 | 180 | 792 |
| world | 3643872705 | 3643872705 | 7994 | 294,769 |
| rules | 314192132 | 314192132 | 251160 | 997,846 |
| scenario_data | 404497739 | 404497739 | 4082 | 8,453 |
| script_run_time | 3867914385 | 3867914385 | 1307 | 31,530 |

15 of 15, the stream's own sum equal to the original's on every line;
`total` 3631689818. Against 3202, one tick later, 10 of 15: units
1527086071, builds 978539139, guys 2918305641, leaders 1852546327 and
world 2695435849 printed part from the packet's. The rules line is
run1100's 314192132 again (§10).

**Reproduced on run1100** (item 4060; packet `~/ron-golden/run1100/map-14/frame-snapshot.bin`,
logger frame 5408; record 3502 of its `gamelog.txt`, archived as
`gamelog-run1100-greatlakes-team-herd-packet-5408.txt`):

| line | printed (3502) | instrument | ranges | bytes |
|---|---|---|---|---|
| units | 2947883129 | 2947883129 | 2262 | 41,193 |
| builds | 3850321411 | 3850321411 | 1518 | 14,355 |
| walls | 1 | 1 | 0 | 0 |
| ammo | 1 | 1 | 0 | 0 |
| deaths | 1 | 1 | 0 | 0 |
| groups | 3519151140 | 3519151140 | 556 | 37,010 |
| guys | 357023178 | 357023178 | 727 | 19,033 |
| leaders | 867664653 | 867664653 | 399 | 87,517 |
| cities | 1678386672 | 1678386672 | 31 | 630 |
| items | 3751690511 | 3751690511 | 80 | 352 |
| goods | 109026513 | 109026513 | 230 | 1,012 |
| world | 3084183382 | 3084183382 | 8103 | 300,441 |
| rules | 314192132 | 314192132 | 251160 | 997,846 |
| scenario_data | 3465681875 | 3465681875 | 4085 | 8,463 |
| script_run_time | 1667663035 | 1667663035 | 1307 | 36,016 |

15 of 15, and the stream's own sum equals the original's on every line.
`total` is 4138031154. The first run's stream sum parted on `groups`
(2145712412 against 3519151140): that run hooked only the fold, and
`check_groups`' eight words go through zlib's Adler. Both Adlers are
hooked now.

**The comparison parts where it should.**

- *The same packet against record 3503* (frame 5409's begin record, one
  tick later): 9 of 15 agree. Six lines part: units 3427215241, builds
  2673950517, guys 1295434655, leaders 2952299625, goods 1211997648,
  world 670623352 printed, against the packet's values above.
  `rondata::checksum`'s test pins that list.
- *run1420's packet (logger frame 4586, another game) against 3502*: 2 of
  15 agree, walls and ammo, both empty in both games (Adler 1). Deaths
  parts at 307509077 against 1. So does rules, at 1227894240 against
  314192132: the rules line differs between these two games, and §10
  says what that leaves open.

The stream, the ledger and the values file stay outside git under
`~/ron-data/lab-experiments/2026-11-10-item-4060/run1100/` and
`…/run1562/`, since they are the original's memory.

## 4. The ledger: the twelve state lines on run 1562's frame 91 and run1100's 5408

Per line: elements walked, ranges, bytes, the walker, the layout's
pointers and floats. The per-range detail is §6–§8, and the classes of
byte (pointers, floats, padding, locals) are §9.

**Run 1562, logger frame 91** (item 4088; the score's frame, §5), the
minted game one frame after its last order:

| line | elements | ranges | bytes | pointers | floats |
|---|---|---|---|---|---|
| walls | 0 walls | 0 | 0 | — | — |
| ammo | 0 shots in flight | 0 | 0 | — | — |
| deaths | 0 deaths | 0 | 0 | — | — |
| cities | 2 cities, 0 caravan links | 6 | 228 | none | none |
| items | 22 items | 110 | 484 | none | none |
| goods | 36 goods | 180 | 792 | none | none |
| builds | 15 buildings, 100 queue items, 143 mining tiles | 519 | 4,923 | none | none |
| guys | 54 guys in 52 units | 368 | 9,308 | none | 5 per guy |
| units | 52 units, 54 guys, 4 path nodes, 13 orders | 1084 | 19,642 | none | 5 per guy |
| groups | 512 group slots, 6 in use | 556 | 37,010 | none | none |
| leaders | 8 slots, 2 walked whole | 267 | 58,343 | none | 2 per leader |
| world | 3,600 cells, 25 collision blocks, 692 terrain coords | 7994 | 294,769 | none | none |
| **the twelve** | | 11,084 | **425,499** | **none** | **the same 7 fields** |

The same seven floats and no pointer, by the same type records. Walls,
ammo and deaths are empty here too, so they are not counted on this
frame (`docs/DECISIONS.md` entry 120 §2).

**Run1100, logger frame 5408** (item 4060):

| line | walker | elements | ranges | bytes | pointers | floats |
|---|---|---|---|---|---|---|
| walls | `CheckSums::check_walls@00937360` | 0 walls | 0 | 0 | — | — |
| ammo | `CheckSums::check_ammo@009374e0` | 0 shots in flight | 0 | 0 | — | — |
| deaths | `CheckSums::check_deaths@00936bb0` | 0 deaths | 0 | 0 | — | — |
| items | `CheckSums::check_items@00937790` | 16 items | 80 | 352 | none | none |
| cities | `CheckSums::check_cities@00937600` | 5 cities, 4 caravan links | 31 | 630 | none | none |
| goods | `CheckSums::check_goods@00937710` | 46 goods | 230 | 1,012 | none | none |
| builds | `CheckSums::check_builds@00937290` | 39 buildings, 282 queue items, 516 mining tiles | 1518 | 14,355 | none | none |
| guys | `CheckSums::check_guys@00937430` | 111 guys in 101 units | 727 | 19,033 | none | 5 per guy |
| groups | `CheckSums::check_groups@00937530` | 512 group slots, 6 in use | 556 | 37,010 | none | none |
| units | `CheckSums::check_units@009371d0` | 101 units, 111 guys, 87 path nodes, 47 orders | 2262 | 41,193 | none | 5 per guy |
| leaders | `CheckSums::check_leaders@009375a0` | 8 slots, 3 walked whole | 399 | 87,517 | none | 2 per leader |
| world | `World::walk_data@006b5cf0` (part −1) | 3,600 cells, 79 collision blocks | 8103 | 300,441 | none | none |
| **the twelve** | | | 13,906 | **501,543** | **none** | **7 fields** |

**No walked range of the twelve holds a pointer** on this frame, by the
type records. Each walker stops short of its record's pointers: a
`SubObject`'s `ptype` at +0x18, an `ObjectData`'s `launching` at +0x44, a
guy's `curr_bbox` and `last_good_river`, a `WData`'s `block` at +0x18, the
arrays' `list`, a unit's path-finding trees at +0x100 on. **Seven float
fields are walked raw**: `GuyData` `turret_inc`, `bank`, `last_bank`,
`pitch`, `last_pitch` (+0x40..+0x54, in both guys and units), and
`LeaderData` `anti_att` (+0x7f4) and `plunder_scale` (+0x914). So a port
that emits these lines must hold those seven as the original's exact
IEEE-754 bit patterns. That is the residue's question, and §10 states it;
~~for the five figure floats~~ they are `+0.0` on every figure of both
frames and constant on this game's figures, emitted as bits (§16).

**Cheapest first, on run 1562's frame 91** (item 4088), the order the
items after 4088 follow. The three empty lines are not counted there
and are named last; by bytes:

1. cities (228; ported, §12) · 2. items (484; ported, §11) · 3. goods
(792; ported, §13) ·
4. builds (4,923; ported, §14, §15) · 5. guys (9,308; ported, §16) ·
6. units (19,642; it walks the
guys again; ~~held out on three fields, §17~~ ported, §17, §18) · 7. groups (37,010; ported, §19) · 8. leaders (58,343;
held out on its long range and the spell bits, 4,313 bytes agreeing, §20) ·
9. world (294,769; held out by section, 83,249 bytes agreeing in ten whole
sections, §21) · then walls, ammo and deaths (0 each), counted on a
frame that holds one.

Cities and items swapped places against run1100's frame (630 and 352
there). Goods is the record items is, over another array; ~~its one
parting byte is a setup writer our built start does not run~~ its one
parting byte was a setup writer our built start did not run, and runs
since item 4093 (§13).

*On run1100's frame 5408* (item 4060), by the bytes there, with the
three empty lines first:

1. walls (0) · 2. ammo (0) · 3. deaths (0) · 4. items (352) ·
5. cities (630) · 6. goods (1,012) · 7. builds (14,355) ·
8. guys (19,033) · 9. groups (37,010) · 10. units (41,193; it walks
the guys again) · 11. leaders (87,517) · 12. world (300,441).

Two orderings are not bytes alone. Guys before units, because the
units line contains the guys line's whole per-guy walk. Groups'
36,864 bytes are 512 slots of one 72-byte range, so it is cheaper than
its size. The empty lines are free on this frame and not established on
any other: run1420's packet walks 4 deaths, 300 bytes (§8).

## 5. The score

The queue's `Checksum:` line is `rondata::diff::floors::checksum_line`
of `checksum::CHECKSUM_REPRODUCED` (the instrument's lines reproduced, of
fifteen), `CHECKSUM_PACKET` (run 1562, logger frame 91, record 3201;
item 4060's was run1100, 5408, 3502) and `CHECKSUM_STATE` (the state
lines our simulation emits equal to the original's, of twelve, and the
bytes of the twelve walks ours reproduces, of 425,499 on that frame):

    Checksum: instrument 15 of 15 lines (run1562 f91) · state 6 of 12 lines, 35,377 of 425,499 bytes

Item 4088 moved it from `instrument 15 of 15 lines (run1100 f5408) ·
state 0 of 12 lines, 0 of 501,543 bytes`: the pair moved to the minted
game, and items is ported (§11). Item 4091 moved it from `state 1 of 12
lines, 484 of 425,499 bytes`: cities is ported (§12), and goods is held
out on one byte (§13). Item 4093 moved it from `state 2 of 12 lines, 712
of 425,499 bytes`: goods is ported (§13). Item 4094 left it at `state 3
of 12 lines, 1,504 of 425,499 bytes`: builds is held out on three fields
of the two camps, 516 of its 519 ranges and 4,845 of its 4,923 bytes
agreeing, which `CHECKSUM_STATE` does not count (§14). Item 4097 left it
there too: builds is held out on one `up_who`, 518 of 519 ranges and
4,889 bytes agreeing. Item 4098 moved it from `state 3 of 12 lines,
1,504 of 425,499 bytes`: builds is ported, every byte (§15). Item 4104
moved it from `state 4 of 12 lines, 6,427 of 425,499 bytes`: guys is
ported, every byte (§16). Item 4109 left it at `state 5 of 12 lines,
15,735 of 425,499 bytes`: units is held out on three fields of six units,
1,078 of its 1,084 ranges and 18,976 of its 19,642 bytes agreeing, which
`CHECKSUM_STATE` does not count (§17). Item 4113 moved it from `state 5
of 12 lines, 15,735 of 425,499 bytes`: units is ported, every byte (§18).
Item 4116 moved it from `state 6 of 12 lines, 35,377 of 425,499 bytes`:
groups is ported (§19). Item 4150 moved it from `state 7 of 12 lines,
72,387 of 425,499 bytes`: the world is ported, every byte (§21).

`floors::tests::the_handoff_s_checksum_line_is_the_pinned_counter` holds
the queue's line against it. `checksum::tests::the_instrument_reproduces_the_printed_record`
holds the 15 against the instrument's values file and the archive's
record, the twelve state lines' bytes against `CHECKSUM_STATE`'s whole,
and run1100's pair beside it (it skips, saying so, on a machine without
them). `diff::checksum_lines` holds each ported line's bytes and its
share of `CHECKSUM_STATE`. An item that ports a line re-pins
`CHECKSUM_STATE`. The driver writes the queue's line.

Step P's clause, the lines on every packet on disk, is §23.5's
`PACKETS_SCORE`: `packets 107 of 108 · lines 147 of 1,058` (item 4188).

## 6. Ledger: units and guys

Offsets are in the walked object's record. A local is a value the walker
computes into its stack and folds (§9).

**Units** (`CheckSums::check_units@009371d0`): per active leader, the
objects list at `objects +0x1e8`, units with `flags & 1`, each through
its `vtable +0x7c`, i.e. `Unit::walk_data@0060cf40`. It sets the walk's
flags to −1 itself, so path, orders and guys are all walked. Per unit,
in walk order:

| walker | range | record and fields | ×, bytes |
|---|---|---|---|
| `SubObject::walk_data@006621d0` | [+0x8, +0x9) | `SubObjectData` `flags` | 101, 101 |
| | [+0x9, +0x18) | `who`, `o`, `z_internal`, `x_internal`, `y_internal` (stops before `ptype`) | 101, 1,515 |
| | 4-byte local | (site 00662287) | 101, 404 |
| `Object::walk_data@00647830` | [+0x20, +0x42) | `ObjectData` `myhits`..`launch_frames`, 19 fields (stops before `launching`) | 101, 3,434 |
| | 1-byte local | ~~`Object::must_walk@00647930`~~ `launching != 0` (site 00647910; corrected by item 4109, §17) | 101, 101 |
| `Unit::walk_data@0060cf40` | 1-byte local | (site 0060cfae) | 101, 101 |
| | [+0x48, +0xb7) | `UnitData` `collide_frame`..`play`, 49 fields, two int/short unions (+0x54 `rare`/`air_alt`/`former_type`, +0x86 `hero`/`cara`/`doober`/`special`/`herd`) | 101, 11,211 |
| | 1-byte locals ×2 | `Unit::must_walk@0060d040` (site 0060d07f) | 202, 202 |
| `Stack<PathData>::walk_data@0046d8b0` | [+0xb8 +4, +0xb8 +0xd) | `Stack<PathData>` `size`, `length`, `increment` (`list` skipped) | 101, 909 |
| | elements, 16 B | `PathData` `to_x`, `to_y`, `tolerance`, `flags` | 87, 1,392 |
| `OrderList::walk_data@00730270` | 4-byte local | the order count | 101, 404 |
| | per order: 4-byte local, node byte | the order's type (its `vtable +0x10`), the node's byte +0xc | 47, 188 + 47 |
| `GatherOrder::walk_data@00486e60` | [+0x8, +0x12) | `TargetOrder` `ox`, `whom`, `uid` (PDB) | 37, 370 |
| | [+0x14, +0x28) | `tx`, `ty`, `build_type`, `wait`, `goto_build`, `non_flat_gather`, `dist_mod`, `been_there` | 37, 740 |
| | 1 byte | `UnitOrder` `flags` (the virtual base, +0x2c) | 37, 37 |
| `AttackToOrder::walk_data@00482e70` | [+0x4, +0x50) | `MoveOrder` `x`..`off_y`, 19 fields (PDB) | 8, 608 |
| `TargetOrder::walk_data` (a `BUILD_AT`; item 4109, §17) | 1 byte, [+0x8, +0x12) | `UnitOrder` `flags`; `TargetOrder` `ox`, `whom`, `uid` | 0 here; 2, 2 + 20 on run 1562 |
| | 1 byte | `UnitOrder` `flags` (+0x54) | 8, 8 |
| `TradeOrder::walk_data@00483260` | [+0x8, +0x12), [+0x14, +0x26) | `TargetOrder` `ox`, `whom`, `uid`; `oxx`, `whose`, `started`, `loaded`, `uid2` | 2, 20 + 36 |
| | 1 byte | `UnitOrder` `flags` (+0x2c) | 2, 2 |
| `PtrArray<Guy>::walk_data@0046df30` (+0xe4) | locals and header | count (4), size (4), [+0xc, +0xe) of the array, flags masked `& 0xbf` (1), then after the per-guy locals [+0x8, +0xe) (the stream's order, §16) | 101, 1,717 |
| | per guy: 1-byte local | (site 0046e199) | 111, 111 |
| `GuyData::walk_data@005e0210` | [+0x8, +0xa3) | `GuyData` `type`..`guy_num`, 42 fields, **5 floats** (§4) | 111, 17,205 |
| `AnimalData::walk_data@005d7ea0` | 1-byte local; [+0x150, +0x155) | `AnimalData` `ox`, `whom`, `aid` (55 of the 101 are animals) | 55, 55 + 275 |

*Corrected by the stream* (item 4109, run 1562's frame 91; §17 has the
order): the two `Unit::must_walk` bytes are the vcalls of `SubObject`'s and
`Object`'s walkers — the first after `flags`, the second before the
`ObjectData` range — and an order's 1-byte `flags` comes **before** its
fields, the type local and node byte before both.

The `TargetOrder` and `MoveOrder` fields are absent from the export's
records for these orders (multiple inheritance with a virtual base). The
PDB's field lists name them (`llvm-pdbutil dump --types`): `TargetOrder`
holds its `vfptr` at +0, its `vbptr` at +4, and `ox`, `whom`, `uid` at
+0x8, +0xc, +0x10; `MoveOrder` holds its `vbptr` at +0 and `x`..`off_y`
at +0x4..+0x50. The walk is entered on the `UnitOrder` virtual base, which
sits at +0x2c of a `GatherOrder` or `TradeOrder` and at +0x54 of an
`AttackToOrder`.

**Guys** (`CheckSums::check_guys@00937430`): per active leader, per unit,
the same `PtrArray<Guy>::walk_data@0046df30` as above: its header and
locals (101 × 17 bytes) and each guy's 1-byte local and
`GuyData::walk_data@005e0210` range (111 × 156). That is 19,033 bytes,
all of them also inside the units line.

## 7. Ledger: builds, groups, leaders

**Builds** (`CheckSums::check_builds@00937290`): per active leader, the
list at `objects +0x1ec`, each building through `vtable +0xac` into
`BuildData::walk_data@0062f270`. Per building (39): `SubObject` as for
units (1 + 15 bytes and a 4-byte local) and a 2-byte `Object::must_walk`
pair. Then `Object` [+0x20, +0x42) (34) with its 1-byte local, and
`WallData::walk_data@00642510` [+0x48, +0x66), `job_counter`..`demolition`
(30), with its 1-byte local. Then `BuildData` [+0x6c, +0x70)
`orig_type`, [+0x70, +0x86) `gather_down`..`infiltrate2` (22, one
`fort`/`dock`/`oil_well`/`farm` short union), [+0x7f, +0x80) `founder`,
[+0x83, +0x84) `max_age`, [+0xb4, +0xb6) of `gather_from` (`mtn`,
`cliff`), and a 1-byte local. Then `BuildQueue::walk_data@006305f0`:
[+0x0, +0x4) `queue_size`, then 18 of each `QueueItem`'s 20 bytes
(`job_counter`, `type`, `good[3]`, `cost[3]`; 282 items, 5,076 bytes; the
record's last two bytes are not walked). Then the `gather_from`
`Array<TCoordData>` (516 tiles × 8, 4,128, with its header) and the
`GatherPointList` count local.

*Corrected by the stream* (item 4094, run 1562's frame 91; §14 has the
table): `founder` and `max_age` come **first**, before the sub-object;
the "2-byte `must_walk` pair" is **four** one-byte `must_walk` locals, at
`SubObject`'s and `Object`'s vcalls and inlined by `WallData` and
`BuildData` at their own sites; `orig_type` comes **last**, after the
gather points' count; the queue walks **`queue_size`** slots (the array's
allocation, 2, 10 or 20), not the live entries; and the tile array hands
over its `length` (4), and when it is not 0 its `size` (4, a local),
`increment` (2) and `flags & 0xbf` (1, a local) before the tiles.

**Groups** (`CheckSums::check_groups@00937530`): as many slots of the
groups array as its count at +0x4 says (512 here), `Group::walk_data@00708400` [+0x4, +0x4c) — `GroupData`
`id`..`march`, 21 fields, 36,864 bytes. For each slot whose `num` is not
0 (6 here, each `num` 1): `num` entries of ~~`off_x`, `off_y`, `curr_x`,
`curr_y` (4 bytes each), `list` (2) and `angles` (1)~~ `list` (2), then
`off_x`, `off_y`, `curr_x`, `curr_y` (4 bytes each) and `angles` (1), one
range an array, in that order (the stream, item 4116; §19). Then the eight
ints of the array the groups object points to at +0x3c — ~~unnamed~~
`GroupsData::last_group`, the pointer being `&groups + 0x1c` (§19) —
folded by zlib's Adler from a stack copy (32 bytes; §1).

**Leaders** (`CheckSums::check_leaders@009375a0`, the same loop as
`check_all`'s): every slot of the `leaders` array to 0xe71af0, through
`LeaderData::walk_data@006d6750`. Each of the 8 slots hands over
[+0x0, +0x8), `leader_flags` and `leader_flags2` (64 bytes). The 3 slots
walked whole (here the leaders at 0x00e3a390, 0x00e4127c, 0x00e48168)
also hand over:

- [+0x8, +0x692a): `who`..`ally_mask`, 276 leaves, 26,914 bytes,
  among them **`anti_att` (+0x7f4) and `plunder_scale` (+0x914), floats**,
  and two uncovered runs, +0x606e..+0x6070 (after `num_queued[806]`) and
  +0x6922..+0x6924 (after `num_ctw_rate_bonuses[6]`), zero in all three.
- `dip[0..8]`, eight `Diplomacy` records of 92 bytes; `pers`, the
  `Personality`, [+0x6dd4, +0x6e34), 24 ints.
- Nine `BitMask`s: each one's `bits` and `size` (8 bytes), then its
  `size` bytes of the inline `ptr` array (the rare three come after the
  string, not with the rest: the stream, item 4121, §20). `tech`,
  `tech_at_start` and
  `obs_flags` take 101 bytes each; `conquest_wonders`,
  `conquest_wonders_in_game` and `conquest_racial_powers` take 3; `rare`,
  `rare_owned` and `rare_conquest` take 6. Despite its name, `ptr` is a
  `uchar[]` inside the record, not a pointer.
- `sites` (`Array<Site>`, 30 × 24), `make_list` (`Array<MakeObject>`,
  33 × 40), `mil_trainers`, `new_rares`, `oil_patches`
  (`SimpleArray<int>`), each with its header (a `SimpleArray<int>`'s
  elements are one range, the stream, §20).
- `prod_script`, a `String` (`String::walk_data@00a1b2d0`): its length as
  a 4-byte local, then its characters (two leaders, 16 bytes each).
- `data_encrypted` through `LeaderDataEncrypt::walk_data@006d9900`: the
  decrypted values as 4-byte locals, 62 words a leader. ~~That is six at
  each of nine sites (the six-resource arrays), four at one, and one at
  each of four more.~~ The encrypted words are not walked; their plain
  values are. They go good by good, nine words a good, then `resource_cap[6]`, the four `epoch` words, `ages`,
  `epochs` and `discovered` (§20).

## 8. Ledger: cities, items, goods, the world, and the three empty lines

**Cities** (`CheckSums::check_cities@00937600`): per active leader, per
`City` with `flags & 1`, [+0x4, +0x6) `city_flags` and [+0x6, +0x72)
`city`..`ter` (108 bytes; `vfptr` at +0 and the two `String` names at
+0x90 and +0xa4 are skipped — an input walk alone takes them). Then
**that city's own** `vans` (`Array<CaravanLink>` at +0x74) through
`Array<CaravanLink>::walk_data@00489040` — per city, not once after
the last, as the recon read it (the stream settles it, item 4091): its
length as a 4-byte local; with links, its size (a 4-byte local, 10 on
every link array read), `increment` [+0xc, +0xe) (−1), the flags byte
`& 0xbf` (a 1-byte local) and 8 bytes a link, `cara` and `who`. An
empty array is its length alone. 5 cities and 4 links on run1100's
frame (31 ranges); 2 cities and no link on run 1562's (6 ranges, 228
bytes; §12).

**Items** (`CheckSums::check_items@00937790`) and **goods**
(`CheckSums::check_goods@00937710`): each live record (`flags & 1`, the
matching vtable) hands over [+0x20, +0x21) `ever_seen`, then `SubObject`
[+0x8, +0x9) `flags`, `SubObject::must_walk@006623a0`'s 1-byte local,
[+0x9, +0x18) `who`..`y_internal` and a 4-byte local, in that order
(the stream's; §11 names the locals): 22 bytes a record, so 16 items
make 352 bytes and 46 goods make 1,012.

**World** (`World::walk_data@006b5cf0` with part −1, so every section).
The walker reads its world from the global at 0x00c06188, not from
`ecx`. The record is `WorldData`, at +0 of `World`. This map, Great Lakes,
has 60 × 60 cells, 240 × 240 tiles, 120 × 120 fog cells and 900 regions.
Section by section:

| section | range | bytes |
|---|---|---|
| 1 | [+0x0, +0x8) `xs`, `ys` | 8 |
| 2 | `start_x`, `start_y`, `start_city_x`, `start_city_y` (`SimpleArray<WCoord>`): each one's count and size locals, `increment`, flags local, then its elements; two arrays of 12 and two of 3 | 120 + 44 |
| 3 | `oil_x`, `oil_y`: both empty here, so each is its zero count alone (the record's 524289, the Adler-32 of 8 zero bytes) | 8 |
| 4 | [+0x8, +0x80) `size`..`seed`, 30 ints | 120 |
| 5 | each `WData` cell, [+0x0, +0x15) of its 0x1c: `flags`..`was_seen`, ~~17~~ 16 fields (stops before `block`; item 4131) | 3,600 × 21 = 75,600 |
| 6 | `tdata`: `tile_size` × 2 (`TData` `mask`); `seen`, `seen2`, `seen3`: `fog_size` bytes each | 115,200 + 43,200 |
| 7 | `wcoord_seen`: `size` bytes | 3,600 |
| 8 | `danger[0..8]`: `reg_size` × 4 each | 28,800 |
| 9 | each cell's collision block: a 4-byte presence local, then for each of the 79 blocks [+0x0, +0x8) and [+0xc, +0xc + its size) | 14,400 + 632 + 7,584 |
| 10 | the terrain's `Array<WCoordData>` at +0x4b80 | 693 × 8 = 5,544, header 11 |
| 11–13 | the terrain's `SimpleArray<int>`s at +0x4b9c, +0x4bb8, +0x4bd4 | two of 693 ints, one empty: 5,544, headers 26 |

Those total 300,441. The record's sixteen `World` lines are sections 0
to 14 alone, then all of them — on run 1562's frame 91 too, where each
section's Adler over the stream is its printed line (item 4131, §21). There
the start arrays are two of 2 and two of 8, the terrain's lists
(`TerrainData`'s `halfland_locs`, `halfland_types`, `halfland_subtypes`,
`nuke_hits`) 692 entries of size 1,024, and 25 blocks; a block's head is its
`BitMask<768>`'s `bits` 768 and `size` 96. The walker has no block for section 0
or 14, so both print 1. Section 13, an empty `SimpleArray<int>`, prints
262145, the Adler-32 of its 4-byte zero count.

**The three empty lines.** `CheckSums::check_walls@00937360` walks each
wall (objects list +0x1f0, `flags & 1`) through `vtable +0x7c` into
`WallData::walk_data@00642510`. `CheckSums::check_ammo@009374e0` walks
each shot in flight through `vtable +0` into `AmmoData`'s walker.
`CheckSums::check_deaths@00936bb0` walks each death record of 0xa4 bytes
whose first word is not 0: 4 bytes, then [+0x4, +0x4b). None of the
three has an element on run1100's frame. On run1420's packet the deaths
line walks 8 ranges of 300 bytes in all, which is consistent with 4 × (4 + 71). The
wall record shape rests on the recon's reading alone (§10). Item 4355
emitted all three only when empty. Items 4363 and 4365 extend the deaths
and ammo lines to the occupied records below.

**Item 4355 compared the three empty lines** (DECISIONS 140 §1). The hook's walls, ammo and deaths read 1, the Adler
of no bytes, on all 24,004 of run1578's sets and 124 of run1577's. Our walk's count of each at the moment the other
lines are taken (`held`: live buildings at `index >= WALL_BASE`, `combat.projectiles`, `combat.deaths`, §8's three
walkers) reads none on 24,000 of 24,000 frames and 120 of 120 (`EMPTY_HELD`, minted at 0, red first). The count can
part: on the classical melee it reads a shot from 642 and a death object from 692 (`MELEE_HELD`), and the original item 4355 emitter
refused both there; the walls arm is held by a building moved into the 3000 band, since no walk on disk holds a wall.
The three then join `EMITTED` through `empty_walk`, never `our_lines`' three `Line::default()`s, which read 1 whatever
the walk holds. **The twelve state lines agree on every frame of the minted game.** Its limits: one game, no combat
in it, and the three record shapes unexercised (no emitter walks a wall, a shot or a death record; §8's walls and ammo
shapes rest on the recon's reading alone).

**Occupied deaths (item 4363).** The original walks the valid slots in pool
order. A single unit can occupy several slots. Each contributes its four-byte
valid flag and the 71 bytes from `first_frame` through `unit_crew`, inclusive.
The latter includes the figure's unmasked position, facing and four pivot
angles at death. The clock is the number of death-object updates. The final
three bytes are the node flags and the crew index (−1 for the squad figure,
0 for its first crew member). `DeathObjData` in the shipped type record names
the fields. The original's checksum stream at state 8408 of the long window
recording is the byte comparison (RECGAME §10).

The skeleton piece is the unit graphic's named entry in the install's
skeleton table. That table starts after the shadow pieces
(`GraphicPieces::init_piece_ranges@008f70e0`, `GraphicPieces::init@008ffcc0`).
A disband has ammo piece −1 and zero ammo angle. Its two records agree
through their separate removals. Chapter 94 at state 846 also matches
eight death records, all 600 bytes (Adler 1073114359), following cast
orders against two artillery units. On run1420, treating four combat deaths as
unarmed reproduces 294 of 300 bytes. The six differing bytes are all in the
ammo angles. Their original values are 16, 193, 201 and 0 degrees. A damage
path with unknown impact inputs leaves the whole deaths line unavailable.

Item 4365 emits ordinary ammo sprites in pool-slot order. Each contributes a
flags byte, 99 bytes from `rolling` through `start_roll_angle`, and a zero
path byte. Pool slots are reused. The graphic index counts insertions, and
the horizontal display speed retains its initial value when the endpoint
changes. Guided paths and ~~falling aircraft~~ still have no emitter (a falling aircraft's round has one: §18.4, item 4523). Direct
hits without a projectile pass an absent graphic and zero degrees into the
existing casualty record. Unknown impact sources still refuse the line.

On window A, the full comparison covers 8,472 ammo ranges and 3,870 casualty
ranges through state 11720. Both match on every byte. Six Longbowman animation
rows measured over all whole degrees put the sprites at the original integer
coordinates (COMBAT §22.5). The packet census gains 43 whole ammo lines and
six whole deaths lines, from 500 to 549 of 1,053. Frame 91 stays 8/12.

Item 4366 closes the two remaining window A lines. The shared object flag byte
includes a unit's existing attack latch in bit 7. An ordinary building which
survives a hit keeps bit 4. An active city returns early and sets that bit
only when its damage reaches its hit ceiling. Repair changes damage without
clearing the flag. These flags take the full-file score to twelve lines on
all 11,721 states, and the independent packet score to 562 of 1,053.

On an independent lobby seed, the remaining 359 differing ammo states
came from another sprite's coordinates. With its full heading sweep
(RECGAME §10.2) all twelve lines agree on all 14,438 states of window B.
The two occupied pools cover 3,417 and 3,882 original ranges respectively.

Item 4368 measures the two casualty fields at byte offsets 32 and 36.
The figure retains the round’s graphic when the ammo piece has flag 1.
The angle is stored independently, in whole degrees relative to the first
figure’s facing at close. The game converts the circular difference to
degrees before encoding it as a single. Direct hits carry (−1, 0).
In run1420 all four figures lack an attachment, yet their measured angles
are 16, 193, 201 and 0. All 300 bytes match. Run1361 mixes piece 60157
at 343 degrees and a direct hit at zero. All 150 bytes match. Across the
107 packets, 22 further casualty lines agree and 176 fewer ranges differ.

Item 4369 reads the attachment by graphic index. The two chapter 65 packets
keep building graphic 60149 at 179 degrees. An attrition figure has the
absent graphic and zero degrees, as measured on run1487. For a type-3
animation on a foot or mounted figure, the final facing is taken from
the figure to the round’s endpoint. A direct hit turns the figure half
a turn from the supplied bearing. The relative angle uses that final
facing. Both directions on run1185 and the single figures on run1320b
and run1496 agree with the original at the full 32-bit angle precision.
The same check closes run1166's five figures. All 39 occupied packets
now emit the entire cast, and 35 are byte-exact. On two of the other
four the only differing word is a turret angle. The other two have
different slot orderings among figures created on the same frame.

The final three turret words (item 4370) come from model node 4 on pieces
142 and 234. Each model's static pivot offset matches the original at
361 of 361 whole headings. The three records then agree in full, taking
the casualty score to 37 of 39 and the overall score to 592 of 1,053.
This closes all 29 previously unreported casts. The two remaining casts
already had partial emitters. On run785, four figures in two same-frame
pairs occupy different slots. On run865, seven figures in two pairs and
one triple do. Both original casts and their frame boundaries are known.

## 9. Pointers, floats, padding and locals

- **Pointers: none walked**, in any of the twelve on this frame (§4).
  Every range was mapped onto its record's leaves (`tools/recomp/checksum.py
  --ledger`, nested records and arrays expanded). No pointer-typed leaf
  overlaps a walked range: the `ptr` of a `BitMask` and the `list` of a
  `PathData` stack are named so, but the first is an inline array and the
  second is skipped.
- **Floats: seven fields**, named in §4. The original holds them as `f32`
  and folds their bytes. `docs/DECISIONS.md` entry 16 keeps floats out of
  the simulation, so a line that walks one is exact only if those bits
  can be derived from integers the port does hold. ~~That is open
  (§10).~~ For the five of a figure it is answered (§16): `+0.0` on every
  figure of both frames, emitted as bits; ~~the leaders' two stay open
  (§10)~~ of the leaders' two (§20), `plunder_scale` has one writer,
  `Leader::init`'s −1.0, and is emitted as its bits; `anti_att` is
  computed by `Leader::calc_anti_attrition` from state a game moves, and
  stays out by name.
- **Unions: four**, `UnitData` +0x54 and +0x86 and `BuildData` +0x78, all
  int or short members, and `String`'s +0x0 (skipped).
- **Padding inside a walked range: 4 bytes a leader**, the two runs in
  §7, zero here. Every other range ends on its last field. A walker that
  stops two bytes short of its record (`QueueItem`, `WData`, `City`'s
  +0x72) leaves the padding out.
- **Locals.** A walker often folds a value it computes rather than a
  field: an array's count and size, its flags masked `& 0xbf`, a
  `must_walk` answer, an order's type, a leader's decrypted resources, a
  cell's collision-block presence. They are on the stack, so the stream
  marks them `stack`. Their bytes are the original's, and a port must
  compute the same value.

## 10. How it was established, and what it has not established

**Diff-backed** (the instrument against the printed record, and the
reader's tests): the fold, the two Adlers, the fifteen lines and their
order, which bytes each walk hands over on this frame (the stream sums to
the printed value on all fifteen lines), and the packet ↔ end-record
pairing. Also the begin-record ↔ `frame_seeds` agreement, and the
reader's hook placement on run1100.

**From the type records and the PDB, held against the stream's bytes:**
the field names of §6–§8, the pointer and float census of §9, and the
order records' base fields.

**On a reading alone:** the hooks' order in `Game::do_frame@00591ef0`
(begin, tick, end), and what each `must_walk` local and each order-type
local means. Also the walls walker's record shape (no element on any
frame read; the ammo's and the deaths' are diff-backed since items 4363
to 4367, §8), and `say_checksum`'s labels beyond the fifteen. Four
branches no record on disk enters (items 4366 to 4370; DECISIONS 142
§1): an active city's early return on the building's hit bit and the
repair's; the casualty attachment forwarded on overflow; the looping of
a multi-figure unit with a moving crew; and which figures take the
type-4 third draw's alternate animation (`docs/COMBAT.md` §42.1).

**Not established:**

- ~~Whether the minted file's playback prints the windowed record at all,
  and whether its record is the 67-line one. No `DUMP_ALL` playback was
  taken; this item's frame came from run1100, which was on disk.
  Run 1562, reserved for that, was not taken.~~ It does, and it is:
  run 1562 (item 4088, `docs/RUNS.md`) prints records 3201 and 3202,
  `CHECKSUM n`, `FILE`, `LINE` and 64 labelled lines each, and the
  packet reproduces the first (§3).
- ~~Any frame but 5408 of run1100.~~ Two frames now, run1100's 5408 and
  run 1562's 91 (§4); the order of the twelve is re-measured on the
  second. Deaths, walls and ammo are empty on both: their record shapes
  stay a reading, and their lines are not counted until a frame holds
  one.
- ~~Whether the seven floats' bits follow from integers the simulation
  holds.~~ The five of a figure: one bit pattern, `+0.0`, on every
  figure of both frames, constant on this game's figures, and on an
  aircraft's guy 0 the singles `air::Airframe` holds (§16). ~~The leaders'
  `anti_att` and `plunder_scale` are still open.~~ The leaders' two (item
  4121, §20): `plunder_scale` is `Leader::init`'s constant, emitted as bits;
  `anti_att` is class 3, out.
- Why the rules line differs between run1100 and run1420 (314192132
  against 1227894240). The recon read it as static, and it is static
  across run1100's two records. Run 1562, another lobby (the harness
  lobby's two seats, tribes 4 and 11), prints run1100's 314192132 again. Whether it varies with the lobby (tribes
  and their bonuses) is open.
- Atomicity: the packet is not atomic across threads. It reproduces
  every line here, which argues that nothing the walks read moved during
  the copy.
- Whether a field the simulation does not hold stands in any line. That
  is each later item's finding: for example the world's fog bytes
  (`seen`, `seen2`, `seen3`, `wcoord_seen`, `was_seen`), the danger maps,
  and a unit's collision and path-finding state (~~a unit's~~ *for units*,
  item 4109, §17: no walked range holds the path-finding trees, which
  start at `+0x100`; two fields were not held and are carried now, `uid`
  and the birth cell `los_x`/`los_y`; and three ~~stand unheld, holding the
  line out~~ stood unheld, holding the line out until item 4113 (§18) —
  `play`, the `+0x86` union of a special or a woodcutter, and
  `unit_masks & 0x8`). *For builds* (item 4094,
  §14): three fields were not held and are carried now (`uid`,
  `frame_started`, `build_masks & 0x400`); `WallData::gpiece` is art the
  data layer hands in; and two stood unheld, holding the line out — ~~a
  camp's `recharging`, short of `Guy::move`'s bump~~ (held since item
  4097, `docs/ORDERS.md` §6.11), and ~~one `up_who`, the object chain's
  history of a building~~ (held since item 4098 with the chain's other
  three words, `docs/COLLISION.md` §3.2; §15). *For groups* (item 4116,
  §19): one field was not held and is carried now, a group's `role`
  (`docs/GROUPS.md` §3.4).

## 11. The items line, ported (item 4088)

`sim::checksum` (`crates/sim/src/checksum.rs`, traced as
`ChecksumSync`) emits a line's byte image from this crate's state:
ranges in the original's order and at its widths. `Sim::checksum_items`
is the first. `rondata::diff::checksum_lines` walks the minted game's
built start under the pump to frame 91 (`docs/RECGAME.md` §9) and holds
the image against the instrument's stream of run 1562's packet, range by
range, then reads the Adler against record 3201's `Items`.

**The record, per live goody box** (`CheckSums::check_items@00937790`,
the items array's order, `flags & 1` and the `Item` vtable), five ranges
and 22 bytes, in walk order — the stream settles it: `must_walk`'s byte
comes third, before the range (§8 listed it last until this item).

| # | range | ours | on run 1562's frame |
|---|---|---|---|
| 1 | `ItemData::ever_seen` (+0x20), 1 | `GoodyItem::ever_seen` | 0 on all 22 |
| 2 | `SubObjectData::flags` (+0x8), 1 | 1: only a live box is walked, and no other bit is held | 1 on all 22 |
| 3 | `SubObject::must_walk@006623a0`'s byte, a local | 1 | 1 on all 22 |
| 4 | `who`..`y_internal` (+0x9..+0x18), 15 | 255; the box's index as `o`; `z`, `x`, `y`, each `^ 0x63637` | `o` 0..21 in order |
| 5 | `SubObject::walk_data@006621d0`'s 4-byte local (site 00662287) | `BASE_ITEMTYPES`, 0x21f | 543 on all 22 |

**The two locals.** `must_walk`'s byte is 1 when the walk is not an
input walk and the object has a `ptype` or `flags & 1`, so 1 for every
walked box. The 4-byte local is `ptype +4` or 0 without a `ptype`: the
type's `TypeIndex`. It reads 543 = `BASE_ITEMTYPES` on every item of
both packets. On the goods line it reads the good's own type (5 for
oil, 6 for fish, and 10, 15, 17 … for the rares on this frame), the
same field.

**`z` is `refresh_good_z`'s, not `SubObject::init`'s.** The first image
took the ground as `SubObject::init@00662300` writes it,
`find_tcoord_z` of the tile (`World::object_z`), and parted on 20 of 22
boxes, `z` alone: 180 against 156 on box 0, 31 against 28 on box 16,
96 against 116 on box 20; boxes 13 and 21 agreed.
`Terrain::refresh_good_z@00850b60` runs at the map's close
(`docs/MAPGEN.md`, the 894 → 933 span) and after a building's terraform
(`cities/city.rs`, `Wall::init`'s arm). It rewrites every
live good's and item's `z` to `TerrainOut::find_data_z@00866560` at the
object's point with the fourth argument 1 (`pushl $0x1` at `00850bfa`):
`World::data_z`, the cell's two-triangle interpolation, with 0 on an
ocean tile and below zero.
With that, all 22 agree. Every one of the 22 reads only corners known
to be the original's own singles (the test pins it).

**The value diff**: 110 of 110 ranges and 484 of 484 bytes equal,
record by record and field by field. Ours sums to 1548048405, the
printed `Items`. On box 0: `ever_seen` 0, `flags` 1, `must_walk` 1,
`who` 255, `o` 0, `z` 156, `x` 36480, `y` 22656, type 543, both sides.
The test prints all 22.

**Made to fail**: an empty image parts on all 110 ranges (red first,
before the port). One perturbed byte of ours, box 3's `x`, parts on
that range alone (range 18, record 3, `who..y_internal`), and the Adler
with it. The first image's `z` was the measured parting above.

**Goods does not ride along.** It is the same record over the goods
array, but its first byte is `GoodData::ever_seen` (+0x20), which
`world::Good` does not hold: one good of 36 reads 2 on this frame
(leader 1 has seen it), the rest 0. Holding it needs a reading of that
field's writers, which items did not, so it is the next goods item's.
~~Not read~~ — read by item 4091 (§13): the crate holds the field as
`territory.good_seen_bits`, and the one parting byte is a setup writer
our built start does not run.
The rest of the record — `flags` 1, `who` 255, `o`, `z` by the same
`refresh_good_z`, `x`, `y` and the type local — is what items already
emits.

**How it was established, and how confident.** Diff-backed: every
byte of the line on one frame, against the stream, and the Adler against
the printed record. On a reading, held by that diff on this frame: that
`refresh_good_z` is the last writer of an item's `z` (its callers were
read, not traced), that a box's flags hold no bit but the live one
(`SubObject::init` ORs in 0x20 when the type's vtable +100 answers
nonzero; the dump and the stream print 1),
and that a box's index is its `o` (the built start lays the boxes in
the original's order, and the stream agrees here).

**Not established**: any frame but 91; an `ever_seen` other than 0 on
the items line (every box reads 0 here, so that byte agrees by default
on this frame: a later frame, after the scout has seen a box, is the
check); a box taken (`flags` 0, not walked) or one whose ground a later
terraform moved, which `refresh_good_z` follows and this crate's boxes
read live; a box on an ocean tile or below zero.

## 12. The cities line, ported (item 4091)

`Sim::checksum_cities` (`crates/sim/src/checksum.rs`) emits
`CheckSums::check_cities@00937600`'s image from this crate's state, and
`rondata::diff::checksum_lines::the_cities_line_is_the_original_s_range_by_range`
holds it against the instrument's stream of run 1562's packet the way
§11 holds items: on the minted walk's frame 91, range by range, then
every field decoded on both sides, then the Adler against record 3201's
`Cities`.

**The line, per active leader in slot order, per live city in that
leader's list** — 3 ranges a city with no link, 114 bytes:

| # | range | ours |
|---|---|---|
| 1 | `CityData::city_flags` (+0x4), 2 | the word from the city's own bits and its building marks (below) |
| 2 | `city`..`ter` (+0x6..+0x72), 108 | the table below |
| 3 | `vans.length`, a 4-byte local | the caravan links ending at the city; with links, §8's four more ranges |

`city_flags` is built bit by bit (`docs/CITIES.md` §1.4): `0x1` alive,
`0x2`/`0x4`/`0x8` the attack stages, `0x10` capital, `0x40` alarm,
`0x100` unassimilated, `0x2000` no muster, `0x4000` founding capital,
`0x8000` was founding capital, all on the city record; `0x80`, `0x200`,
`0x400` and `0x800`, an active Temple, Granary, Lumbermill and Market
in the city, read off its building chain (`Sim::city_has`); `0x1000`,
the owner's `CityAi::near_border`. **The human's city reads `0x4811`
and the British `0x4011`**: the `0x800` is the human's Market, which
ours holds in the city (it is the bit run1031's `CITIES=5` row
recorded, `docs/RUNS.md`). Bit `0x20` is not held; no frame read sets
it.

**The 108 bytes, as the type record names them** (`types.txt`,
`CityData`, size 0xb8; `sim::checksum::CITY_FIELDS`, which a test holds
to tile +0x6..+0x72 exactly). "Holds" is a field of this crate's;
"derives" is computed from state it holds; "zero" is a field no writer
here keeps, written as the constant `City::init@00737050` leaves.

| field | offset, width | ours | city 0 (who 0) | city 1 (who 1) |
|---|---|---|---|---|
| `city` | +0x6, 2 | derives: the city's place in its owner's list | 0 | 0 |
| `o` | +0x8, 2 | holds: the city building's `index` | 2000 | 2000 |
| `reg` | +0xa, 2 | derives: `City::reg` in the original's numbering (`World::region_number`) | 1 | 1 |
| `x`, `y` | +0xc, +0x10, 4 each | holds: `pos`, **plain** (`City::init` unmasks the building's `Coord`s) | 3168, 30816 | 42336, 16224 |
| `attack_stamp`, `raid_stamp`, `reduce_stamp`, `capture_stamp`, `assimilation_timer` | +0x14..+0x28, 4 each | holds | 0 each | 0 each |
| `capture_strength` | +0x28, 4 | holds | 0 | 0 |
| `traded_with[8]` | +0x2c, 4 each | holds | 0 each | 0 each |
| `scouted` | +0x4c, 2 | holds the scouting player bits (run1786, item 4639) | 0 | 0 |
| `in_port`, `peasant_dist` | +0x4e, +0x50, 2 each | holds (`CityAi`, the owner's copy) | 0, 1 | 0, 1 |
| `trade_val` | +0x52, 2 | holds | 0 | 0 |
| `conquest_node` | +0x54, 2 | zero: −1, `City::init`'s `0xffff` (Conquer the World, cut) | −1 | −1 |
| `granary`, `lumber_mill`, `smelter`, `refinery` | +0x56..+0x5a, 1 each | derives: `City::calc_gather@00737c60`'s four bytes (`Sim::city_holdings`), the fourth an unconditional 0 | 0 each | 0 each |
| `free`, `busy`, `gatherers` | +0x5a..+0x5d, 1 each | holds (`CityAi`) | 0, 5, 5 | 0, 5, 4 |
| `pop` | +0x5d, 1 | holds | 1 | 1 |
| `who`, `race`, `founder` | +0x5e..+0x61, 1 each (`char`) | holds (`race` −1 when `None`) | 0, 0, 0 | 1, 1, 1 |
| `plundered` | +0x61, 1 | zero (`City::init`; `Build::process@0061edf0` counts it down every 200 frames; its setter not read) | 0 | 0 |
| `ocean`, `land`, `filled`, `bordering`, `ocean_filled`, `dock_tile` | +0x62..+0x68, 1 each | holds (`CityAi`) | 0, 77, 38, 0, 0, 0 | 0, 82, 40, 0, 0, 0 |
| `was_capital_flags` | +0x68, 1 | holds | 0 | 0 |
| `space[3]` | +0x69, 1 each | holds (`CityAi`) | 45, 45, 39 | 53, 53, 42 |
| `ter[6]` | +0x6c, 1 each | holds (`CityAi`) | 1, 2, 0, 1, 2, 0 | 1, 2, 0, 1, 2, 0 |

Every value in the last two columns is the same on both sides.

**The value diff**: 6 of 6 ranges and 228 of 228 bytes equal; every
field of both cities equal (`city_flags` and the 52 fields above, both
sides decoded by the same table); ours sums to 1233128295, the printed
`Cities`. The original prints the same values in frame 91's `CITY`
records (`CityData::log_data@004895c0`), which `diff::harness` already
compares on every capture that dumps them, which is why the AI's half
agreed on the first image.

**Made to fail**: the empty image parted on all 6 ranges (red first,
before the port). One perturbed byte of ours, the second city's `land`,
parts on that range alone (range 4, `city..ter`), and the Adler with
it.

**How it was established, and how confident.** Diff-backed: every byte
of the line on one frame, against the stream, and the Adler against the
printed record; the walk's order (each city's `vans` after its own two
ranges) is the stream's. From the type record: every field name,
offset and width. On a reading, held by that diff on this frame: what
`City::init` writes to `scouted`, `conquest_node` and `plundered`, and
the shape of a non-empty `vans` array (run1100's stream, not ours).

**Not established**:

- Any frame but 91, and any lobby but the minted game's.
- **Agreeing by default on this frame** (the same constant on both
  cities, so the diff cannot tell a held field from a written zero):
  every stamp and `capture_strength`; `traded_with[8]`; `scouted`,
  `in_port`, `trade_val`; `conquest_node` (−1); the four enhancer
  bytes; `free`; `plundered`; `ocean`, `bordering`, `ocean_filled`,
  `dock_tile`, `was_capital_flags`; `ter[2]` and `ter[5]`; and city
  flags `0x2`, `0x4`, `0x8`, `0x20`, `0x40`, `0x80`, `0x100`, `0x200`,
  `0x400`, `0x1000`, `0x2000`, `0x8000`. Run1786 later sets
  `scouted` to 8 in two cities one tick after Scout 3/0 takes `unit_masks`
  bit `0x100` (item 4639). The witness for `plundered` is still owed.
- ~~**A city with a caravan link.** The image emits §8's shape with `size`
  10, `cara` the caravan's slot in its owner's list and `who` that
  owner, in owner-then-slot order. Each of those is an assumption: no
  link stands on the scored frame, and the array's growth and add order
  are not read.~~ Diff-backed by item 4592 (`docs/RECGAME.md` §13.4):
  run1802's cities ranges hold every link of row 113's eight cities,
  byte for byte, on 3994 to 3996, with `size` 10, `cara` the slot and
  `who` the owner. **The order is the order the links were made**:
  `ArrayBase<CaravanLink>::add@0046e550` appends, `do_trade` its one
  caller, and `Array<CaravanLink>::remove@0046e4e0` keeps the rest in
  order, `end_trade_route` its one caller. Ours stamps a link when it is
  made (`Caravan::linked_at`). Still an assumption: `size` past ten
  links (`VANS_SIZE.max(len)`; no city read holds more than four), and
  a link `end_trade_route` leaves standing because its end has closed,
  which theirs keeps and ours' walk drops.
- A leader whose list holds a dead slot before a live one, or a captured
  city. `city` is the city's place among its owner's live cities, and
  the original's is its slot in the leader's `PtrArray<City>`. The two
  agree until a slot dies.
- Which leaders are "active": the walk takes every owner of a live city
  in slot order, and the original takes `leaders.list & 1`.

## 13. The goods line, ported (item 4093; held out on one byte at item 4091)

`Sim::checksum_goods` is §11's record over the goods array, per live good
in `World::goods`' order (`o` its index): `ever_seen`, `flags` 1,
`must_walk` 1, `who` 255, `o`, `z` as `refresh_good_z` last wrote it,
`x`, `y`, and the type local, the good's own `TypeIndex`.
`rondata::diff::checksum_lines::the_goods_line_is_the_original_s_range_by_range`
holds it against the stream (item 4091's
`the_goods_line_is_held_out_on_good_15_s_ever_seen` turned into it).

**`GoodData::ever_seen` (+0x20), and its writers.** The type record names
it a `uchar`, a bit per leader. `Good::log_data@0066e610` prints it, and
its one reader is `GoodData::is_seen@0066e4c0` (`ever_seen & ally_mask`
first). Every writer in the export:

1. `Good::init@0066da20`: zero.
2. `World::reveal_fog@006b3d30:87`, the rare arm: `|= 1 << who` right
   after `Leader::new_rare@006d9e70`, on a fog cell `World::set_seen`
   newly revealed whose tile carries a good's footprint (`0x200`).
3. `World::compute_reg_territory@006b0bb0:651`, the per-cell goods
   scan: `|= 1 << who` beside `new_rare`, on a cell the pass gives
   `who`, where the cell's first live good is not oil and `who` or an
   ally has seen its second half-cell each way.
4. `Leader::plan_strategy@006b9620:337`, the census's step 9: `|= 1 <<
   who` on every good of the leader's own `new_rares` that it has
   explored. `new_rare` hands a good to every ally as well as the finder
   (`diplos` 2 both ways), so this arm adds a bit only in an alliance.
   Outside one, the leader's `new_rares` holds only goods arms 2 and 3
   put there, and each set the same bit.
5. `Animal::work@005d7330:53`, the herd arm: every 16 frames, phased by
   the animal's `o`, an animal of a herd whose `HerdData::good_o` names
   a good sets the bit of every slot `0..8` that `WorldData::is_seen`
   the animal's fog cell. ~~every live leader~~: the listing
   (`5d73a0`–`5d73b1`) tests `leaders[animal.who].flags & 1`, the
   animal's own owner's leader, on every pass, never slot `i`'s (item
   4229). On Great Lakes the herds name goods 19 and 24..35.

This crate holds the field as `territory.good_seen_bits`, written by
`Sim::mark_good_seen` from arms 2 and 3 (items 1555 and 3332), from
arm 3 at setup since item 4093 (`Sim::claim_rares_from_owners`), and
from arm 5 since item 4229 (`Sim::herd_sighting`, after the animal's
work; `gaia::Herd::good_o`, filled by the built start and from the
dump's `HERD good_o`). `Sim::good_ever_seen_byte` reads it for the
image. Arm 4 is not modelled.

**The value diff, ported (item 4093)**: 180 of 180 ranges equal, and
792 of 792 bytes. Every good's nine fields agree. One good of 36 has a
bit on the frame, on both sides:

| good | type | point | `ever_seen` ours | theirs |
|---|---|---|---|---|
| 15 | 17 (`AMBER`) | (40320, 14208) | 2 (leader 1) | 2 (leader 1) |

Ours sums to **1939436390**, the printed `Goods`. Made to fail: good 15's
byte at the unported 0 parts on range 75 alone, and the Adler with it;
good 3's `x` perturbed parts on range 18 alone; the empty image parts on
all 180. The frame-0 line beside it: run9's `[Start Game]` prints 35 of
the 36 goods' `ever_seen` (the first record lost its head lines in the
print), and the built start's agree on all 35, good 15 at 2
(`diff::start_walk::the_built_start_s_goods_ever_seen_is_the_start_dump_s`).
Leader 1's `new_rares` is `[15]` from frame 0 (ours; no dump prints the
list), and on frame 91 its `known_rares` is 1 on both sides.

**The value diff at item 4091, and the byte held out**: 179 of 180 ranges equal, and
791 of 792 bytes. Every good's `flags`, `must_walk`, `who`, `o`, `z`,
`x`, `y` and type agree, and every `ever_seen` agrees but one:

| good | type | point | `ever_seen` ours | theirs |
|---|---|---|---|---|
| 15 | 17 (~~the SILK~~ `AMBER`: `TypeIndex` 17, and run9's `GOOD` prints `Amber`) | (40320, 14208) | 0 | **2** (leader 1) |

Ours sums to 1878881124 against the printed 1939436390. With that one
byte at the original's 2, a substitution made only in the test, ours
sums to 1939436390. So the rest of the line is the original's.

**Why ours lacks it.** The good stands on a cell leader 1 owns (cell
(52, 18)), and leader 1's `seen2` holds that cell's half-cell (fog
(105, 37) reads 2). The cell is seen through the starting city's
`Object::update_seen_ally@006537a0`, which writes `seen2` directly and
never calls `reveal_fog`, so arm 2 does not fire. The original's
setup `compute_all_territory` then runs arm 3 on the cell: `new_rare`,
then the bit. Its frame-91 `LEADERDATA` prints leader 1's `known_rares 1`,
the census's count of that list. Our built start's wholesale setup pass
(`start_border_pass` before play, and `settle_borders`) runs only the oil
half of the scan (`claim_oil_from_owners`), so on frame 91 ours holds
`new_rares[1]` empty, `known_rares` 0 and no bit. Our first in-play
border pass gives the same cell to leader 1 through `claim_cell_goods`
on **frame 387**, and from then on ours reads 2 (probed on the walk:
`new_rares[1]` `[15]` from 387, `[15, 17]` by 2000).

So the byte is not a field the simulation lacks. It is a writer the
built start does not run: setup's goods scan, and with it the AI's
`new_rares` and `known_rares` for the first 296 frames. ~~Porting it is
not this line's to do. It changes the AI's state on the minted walk
(its merchant reads `new_rares`), which is a mechanic under its own
document (`docs/ECONOMY.md`, "The rares a leader has seen"), with every
floor run against it. **The goods line is held out on good 15's
`ever_seen`**, and the test pins it so, both ways: a setup pass that
sets the bit turns it red, and so does any other byte that parts.~~
Ported by item 4093 under that document ("Setup's goods scan"), with
every floor that walks a built start run against it and none moved
(the value diff above).

~~**Made to fail**: the empty image parts on all 180 ranges. One more
perturbed byte of ours, good 3's `x`, parts on its own range as well as
good 15's, and on no other. The held-out byte is itself the measured
parting.~~ The line's own made-to-fail is in the value diff above.

**The items line is not touched by this reading.** An item's
`ItemData::ever_seen` (+0x20) has its own writers: `Item::init` and
`reveal_fog`'s goody arm (`:148`), which `GoodyItem::ever_seen` carries
(item 3335). None of the five above writes an item. All 22 boxes read 0
on both sides, and items stays 110 of 110.

**How it was established, and how confident.** Diff-backed: all 792
bytes of the line on frame 91 (item 4093; 791 and the one parting byte
at item 4091), and every printed good's `ever_seen` at frame 0. On a reading: the five writers (found by grepping the export
for every `|= 1 << who` and every store at +0x20 of a goods-list
pointer, then read with their callers), and arm 4's redundancy outside
an alliance. Probed on our walk: the frame ours sets the bit.

**Not established**:

- Any frame but 91. After frame 387 ours holds good 15's bit. Whether
  the line then agrees depends on arm 5: a leader that sees a herd
  animal sets its good's bit in the original and not in ours. On frame
  91 every herd good (19, 24..35) reads 0 on both sides, so those
  goods agree by default here.
- Arm 4 in an alliance (no allied lobby is read).
- The order of `new_rares` ~~when the setup scan is ported~~ that setup
  leaves. The scan is ported (item 4093) and appends in the pass's
  region-and-cell order (`docs/ECONOMY.md`, "Setup's goods scan"), but
  on this lobby each leader meets one rare at most, so no diff has
  tested the order.
- A dead good (`flags` 0, not walked), and a good a terraform moved.

## 14. The builds line, ported (items 4094, 4097; whole since item 4098, §15)

`Sim::checksum_builds` (`crates/sim/src/checksum/builds.rs`) emits
`CheckSums::check_builds@00937290`'s image from this crate's state, and
`rondata::diff::checksum_lines::the_builds_line_is_the_original_s_range_by_range`
(until item 4098 `the_builds_line_is_held_out_on_one_up_who`) holds it against the instrument's stream of run 1562's packet the way §11
to §13 hold theirs: on the minted walk's frame 91, range by range, every
range decoded field by field on both sides (ours by our range names,
theirs by each row's call site), then the Adler against record 3201's
`Builds`. ~~**The line is held out on three fields of the two
Woodcutter's Camps, then on one field, the British camp's `up_who`**~~ **The
line is whole since item 4098** (§15): the camps' `recharging` agree
since item 4097 (below), and the camp's `up_who` since the chain of
objects is held (`docs/COLLISION.md` §3.2).

**Which buildings, in which order.** Per leader whose `leaders.list & 1`
is set, in slot order; per slot of that leader's object array from
`obj_base[1]` (2000) to its count (`objects +0x1ec`), the object behind
vtable `+0xac` whose `flags & 1` is set, walked through its vtable `+0x7c`
(`BuildData::walk_data@0062f270`). So: per owner, every live building in
`o` order. On frame 91 that is the human's eight (`0/2000..0/2007`) and
the British seven (`1/2000..1/2006`).

**One building's ranges, in walk order** — the stream settles it (the
record names come from `types.txt`; what each local is, from the
walkers):

| # | site | range | bytes | what |
|---|---|---|---|---|
| 1 | `0062f28c` | `BuildData::founder` (+0x7f) | 1 | |
| 2 | `0062f2a0` | `BuildData::max_age` (+0x83) | 1 | |
| 3 | `006621fe` | `SubObjectData::flags` (+0x8) | 1 | `SubObject::walk_data@006621d0` |
| 4 | `00647965` | a local | 1 | `Object::must_walk@00647930`'s byte, through `SubObject`'s vcall `+0x78` |
| 5 | `0066221c` | `who`..`y_internal` (+0x9..+0x18) | 15 | `z`, `x`, `y` under the `Coord` mask |
| 6 | `00662287` | a local | 4 | the type's `TypeIndex` (`ptype +4`), the type it is **now** |
| 7 | `00647965` | a local | 1 | `must_walk` again, `Object::walk_data@00647830`'s vcall |
| 8 | `00647885` | `ObjectData` `myhits`..`launch_frames` (+0x20..+0x42) | 34 | 19 fields (`OBJECT_FIELDS`) |
| 9 | `00647910` | a local | 1 | `launching != 0`; a non-null `launching` walks its `SimpleArray<int>` after it |
| 10 | `00642570` | a local | 1 | `WallData::walk_data@00642510`'s inlined `must_walk` |
| 11 | `00642586` | `WallData` `job_counter`..`demolition` (+0x48..+0x66) | 30 | 11 fields (`WALL_FIELDS`) |
| 12 | `0062f2fc` | a local | 1 | `BuildData::walk_data`'s inlined `must_walk` |
| 13 | `0062f316` | `BuildData` `gather_down`..`infiltrate2` (+0x70..+0x86) | 22 | 15 fields (`BUILD_FIELDS`); +0x78 the union |
| 14 | `0063061b` | `BuildQueueData::queue_size` (+0x88) | 4 | `BuildQueue::walk_data@006305f0` |
| 15 | `00630653` | each of `queue_size` `QueueItem`s, 18 of 20 bytes | 18 each | `job_counter`, `type`, `good[3]`, `cost[3]` |
| 16 | `0062f336` | `MiningList::mtn`, `cliff` (+0xb4) | 2 | |
| 17 | `00471c66` | a local | 4 | the mining list's `length`, `Array<TCoordData>::walk_data@00471c30` |
| 17a | `00471cc7` | a local | 4 | its `size`, when `length` is not 0 |
| 17b | `00471cd5` | `ArrayBaseMaster::increment` (+0xc of the array) | 2 | when `length` is not 0 |
| 17c | `00471ced` | a local | 1 | its `flags & 0xbf`, when `length` is not 0 |
| 17d | `00471df3` | each `TCoordData` (`tx`, `ty`) | 8 each | when `length` is not 0 |
| 18 | `004708c1` | a local | 4 | the gather points' count (`PtrLinkListAbstract<GatherPoint,unsigned_char>::walk_data`); with points, a 4-byte 0, the node's byte and 9 of each `GatherPoint` |
| 19 | `0062f35a` | `BuildData::orig_type` (+0x6c) | 4 | |

Eighteen ranges a building and one per queue slot, and four more and one
per tile for a building with a mining list: 15 × 18 + 100 + (4 + 82) +
(4 + 61) = 519 ranges, 4,923 bytes, the stream's count. The four
`must_walk` bytes are each 1 on a live building (`flags & 1`). **The
queue walks `queue_size` slots, not `queued`**: the array's allocation
(2, 10 or 20, the only sizes `BuildQueue::init@006307d0` accepts). The two
two-row sites of the tile array (17a, 17b, 17c) are the two camps', the
only buildings with a list.

**What ours emits for each field.** "Holds" is a field of this crate's;
"derives" is computed from state it holds; "carried" is new at this item;
"init's" is the value the original's initialiser writes and nothing here
changes.

- **Sub-object**: `flags` derives — `0x1` alive, `0x2` started
  (`Wall::start`), `0x4` active, `0x20` a city's type (`SubObject::init`
  ORs it in when vtable `+100`, `BuildTypeData::is_city`, answers),
  `0x80` attacking. The human's city reads 39, a finished building 7, the
  British farm under way 3, the human's just-placed farm 1. `who`, `o`,
  `z`, `x`, `y` hold. The type local derives: `0x19e` plus the build
  type's index.
- **`ObjectData`**: `myhits`, `damage`, `hold_frames`, `healing`,
  `infiltrated`, `damage_frac`, `mylos`, `targeted`, `visible`,
  `launch_frames` hold; `near_o`/`near_who` derive from `near`;
  `inside_down`/`inside_down_who` derive from the garrison (the last
  captain to enter, and the owner when empty — `Object::init@00647750`
  writes `who` there). **`uid` is carried** (below). `up`, `down`,
  `down_who` and `up_who` are the world cell's object chain
  (`Object::add_to_world@0064d8c0`), ~~which this crate threads with units
  only: `up` derives as the bottom unit of the building's cell, `down` −1,
  `down_who` 0, `up_who` that unit's owner or −1. One of them parts
  (below)~~ **held** since item 4098, buildings threaded and the stale
  words kept (`docs/COLLISION.md` §3.2; §15).
- **`WallData`**: `job_counter`, `job_counter_2`, `constr_time`,
  `construct_hits`, `ever_seen`, `ever_seen_completed`, `helpers` hold.
  `gpiece` is the renderer's piece (`GraphicPieces::get_build_gpiece
  @0090bce0`), which the simulation does not load: the data layer hands it
  in (`rondata::free::placed_buildings`, the walk the renderer's K of M
  already holds to every dumped `gpiece`). **`frame_started` is
  carried**. `build_masks` derives from the bits this crate keeps (`0x4`
  since item 5661, `docs/GROUPS.md` §10.1, `0x10`, `0x20`, `0x40`, ~~`0x88`~~ `0x8` and `0x80`, `0x100`, `0x800`, `0x1000`,
  `0x4000`; `0x88` was listed as one bit and is two: `Build::init@00629740` sets both on a building that can carry aircraft and
  the repeat button clears `0x80` alone; ours takes `0x8` from the type since item 5674, `docs/RECGAME.md` §272), and
  **`0x400` is carried**. `demolition` is init's 0 (`Wall::init@0063e9b0`
  zeroes `+0x64`'s two bytes; no writer is read).
- **`BuildData`**: `gather_down` derives (the newest gatherer), `city` (the
  city's place in its owner's list) and `city_down` (the next building of
  the city's chain, `city_chain`) derive. Since item 4262, `wonder`
  carries its owner's list slot after activation and otherwise reads −1.
  The union at +0x78 derives (a farm's place in
  `Farms`' list, a dock's slot, a fort's or oil installation's slot in
  its owner's list, else −1). Item 4372 checks this against every byte of
  220 affected original bodies across 107 packets. The held oil slots
  range from 0 to 10 and fort slots from 0 to 2. A well still awaiting
  activation on run1359 reads −1. `recharging` holds (~~and
  **parts**~~ — agrees since item 4097);
  `attack_ox`/`attack_whom` derive from `target`; `stance` derives
  (`Sim::build_stance`, `BuildTypeData::get_stance_type@006396c0`'s
  switch); `founder`, `gather_max` hold; `queued` is the live entries;
  `max_age` derives (the owner's ages: `Build::init` writes the owner's
  age, `Leader::gain_tech` every building's); `infiltrate`,
  `infiltrate2` are init's 0.
- **The queue**: each live entry from the queue (`type` the unit's
  `TypeIndex`, a technology's `0x220` plus its distance from the first
  age in the tree, `DISBAND` 0x29a); a slot past the live ones is
  `BuildQueue::init`'s: zero, slot 0's `type` −1, until an entry has
  sat there.
  `BuildQueue::un_queue@00630ad0` shifts without clearing, so a slot a
  finished or cancelled entry vacated keeps the old last entry's bytes;
  ~~this crate does not keep them (none had been vacated on frame 91:
  every slot past the live ones reads init's zeros on both sides)~~ kept
  since item 4222 (`Queue::vacated`, `docs/PRODUCTION.md` "The queue
  record"): the minted game's builds line parted on 100 for it (§24.3).
- **The mining list**: the tiles hold (`gather_from`); `mtn`/`cliff` −1
  (no mine stands on the frame); `size` derives as the least 5·2ᵏ not
  below `length` — an empty list reports 5 on every record of the
  frame-91 dump, and `ArrayBaseSimpleCopy<WCoordData>::increase_size
  @004225c0` with `increment` −1 doubles; `MiningList::clear@00471160`
  keeps the allocation, so this assumes the list never held more than it
  does; `increment` −1, `flags` 0.

**Three fields carried into the simulation** (one writer each, already
ported, a few lines; nothing in the simulation reads them):

| field | writer | ours |
|---|---|---|
| `ObjectData::uid` (+0x30) | `Object::init`: the owner's counter at `Objects +0x1d4 + 2 who`, post-incremented by every object the player inits, unit or building | `Building::uid`, `Marks::uid`, `Sim::next_uid` from `add_unit`, `add_building` and `init_build` |
| `WallData::frame_started` (+0x5c) | `Wall::init` −1; `Wall::start@0063e810` the game frame, beside `flags \|= 2` | `Building::frame_started`, written in `Sim::wall_start` |
| `build_masks & 0x400` | `Wall::process@00640450`: set when `helpers` is nonzero, cleared when zero, `helpers` zeroed | `Building::had_helpers`, beside this crate's `helpers = 0` |

Before them the image parted on 18 ranges: `uid` on 13 buildings (ours 0;
theirs 1..6 and 13 for the human, 1..5 and 12 for the British), the
British farm's `frame_started` (−1 against 17) and `build_masks` (0
against 1024), and two technology entries (below).

**A technology's `TypeIndex` is not its tree id.** The British Library's
two entries read 550 and 564 on our first image, 551 and 565 on theirs:
the tree has no entry for the goody box's 0x21f, so a tech's id is one
below its `TypeIndex`. `docs/` says the tree index *is* the `TypeIndex`
(`ids.rs`); that holds for goods, units and buildings only.

**The ~~three fields~~ field the line is held out on** (the two
`recharging` rows were ranges 50 and 339, ours 83 and 67 against 90 and
89; struck at item 4097):

| range | building | field | ours | theirs | what writes it |
|---|---|---|---|---|---|
| 334 | `1/2001` | `ObjectData::up_who` (+0x3f) | −1 | 1 | `Object::add_to_world`; left behind by `Object::remove_from_world@00647970` |

*`recharging`* — **answered by item 4097, `docs/ORDERS.md` §6.11**: on
a gather building it counts the frames a gatherer worked it, the first
of `Unit::do_gather@005ef2a0`, `Unit::do_non_flat_gather@005f0170`,
`Wall::do_construct@006434d0` and `Guy::move`'s carrying walk to reach
it each frame adding one under `build_masks & 0x800`. The fourth is
ported; with it every building's `recharging` is run1561a's on all 299
of its frames, and the camps read 90 and 89 here. ~~`recharging` has
readers (`Wall::inc_time@0063fb60` compares it, and this crate's
`units/think/work_gate.rs`), so porting the arm changes behaviour~~: on
a camp it has no reader in the simulation — `Wall::inc_time`'s arm is
the anti-air types', and the work gate reads the *unit's* `+0xae`; its
reader is the renderer's work-animation clock (§6.11). ~~No dump
compares it~~: the dump **prints** it on every `BUILDDATA`, and
`gamelog::BuildDump` does not parse it (§6.11 has the hand-back).

*`up_who`.* ~~The British camp's cell has had a British unit above it on
its object chain, which moved off: `remove_from_world` sets the
building's `up` back to −1 and leaves `up_who`. This crate does not
thread buildings on the chain (`Sim::cell_chain` is units only), so it
holds no such history.~~ **Answered by item 4098** (§15,
`docs/COLLISION.md` §3.2): the reading held — a British unit stood above
the camp and stepped off, the head arm of `remove_from_world` wrote `up`
−1 and left `up_who` — and with buildings threaded at their init and the
four words held, ours reads 1.

**The value diff**: ~~516 of 519 ranges equal, and 4,845~~ **518 of
519 ranges equal, and 4,889** of 4,923 bytes in the ranges that agree
(item 4097); every field of all 15 buildings, their 100 queue slots and
143 tiles agrees but the one above. Ours sums to ~~3593622376~~
3506852741 against the printed **2869973639**; with the field at the
original's value (1, a substitution made only in the test) the image is
the stream's, range for range, and sums to 2869973639. Two
values on both sides, for a reader: the human's city `myhits` 1200,
`constr_time` 180000, `gpiece` 51339, `city_down` 2001, `queued` 1, its
queue slot 0 `(3100, 50, [0, −1, −1], [25, 0, 0])`; the British farm
`1/2006` `uid` 12, `job_counter` 7400, `construct_hits` 197,
`frame_started` 17, `build_masks` 1024, `up` 1, the union 6.

**Made to fail**: the image before the carried fields parted on 18 ranges
(above), and the empty image on all 519. One perturbed byte more, the
fourth building's `x`, parts on its range beside the held one, and on
no other.

**How it was established, and how confident.** Diff-backed: every byte
of the line on one frame but the one held out, against the stream, and
the whole line's Adler with it substituted; `recharging` on every
building of 299 frames, against run1561a's dump. From the type
records: every field name, offset and width; the union's members are the
dump's names. From the walkers: the order and the locals; the stream
agrees on all 519. On a reading, held by that diff on this frame: what
`Object::init`, `Wall::init`, `Build::init`, `BuildQueue::init` and
`Wall::start` write, the `0x400` latch, and the held-out field's
writer.

**Not established**:

- Any frame but 91, and any lobby but the minted game's.
- **Agreeing by default on this frame** (the same value on every
  building, or a field no writer here keeps): `damage`, `inside_down`
  and `inside_down_who` (no garrison stands), `down`/`down_who`,
  `hold_frames`, `near_o`/`near_who`, `healing`, `infiltrated`,
  `damage_frac`, `targeted`, `visible`, `launch_frames`, the `launching`
  local, `helpers`, `demolition`, `wonder`, `attack_ox`/`attack_whom`,
  `stance`, `max_age`, `infiltrate`, `infiltrate2`, `mtn`/`cliff`, the
  gather points (none set), and `build_masks` bits `0x10`, `0x20`,
  `0x40`, `0x80`, `0x8`, `0x100`, `0x800`, `0x4000`.
- ~~`0x8` of `build_masks` is emitted with `0x80` (`Build::init` sets both
  for a hangar); only the player's toggle clears `0x80`, and whether it
  clears `0x8` is not read.~~ It does not (`docs/RECGAME.md` §272).
- ~~A building whose cell held a unit before it was placed (its `down`
  would be that unit), a building on a good's or a box's cell, and~~ (the
  chain is held, §15; still no capture) a garrisoned building (which end
  of the garrison `inside_down` names).
- A queue slot vacated by a finished or cancelled entry (the original
  keeps its bytes; ours writes zeros).
- A mining list that shrank or a slot reused by a larger list (`size`),
  a mine's `mtn`/`cliff`, a non-null `launching` (its array's ranges),
  and a building with gather points (the `GatherPoint`'s `x`/`y` are
  emitted plain; whether they are stored masked is not read).
- That every `Object::init` of the original is one of `add_unit`,
  `add_building` and `init_build` here: a wall, or a unit the original
  re-inits where this crate does not, would advance the original's
  counter alone.

## 15. The builds line, whole (item 4098)

**The line is the original's on run 1562's frame 91**: 519 of 519
ranges, 4,923 of 4,923 bytes, every field of the fifteen buildings, their
100 queue slots and 143 tiles, and the Adler **2869973639**, the printed
`Builds`, with no substitution.
`diff::checksum_lines::the_builds_line_is_the_original_s_range_by_range`
holds it, and `CHECKSUM_STATE` counts it: 4 of 12 lines, 6,427 of
425,499 bytes (§5).

**What moved it.** The last parting field (§14's range 334) was the
British Woodcutter's Camp `1/2001`'s `ObjectData::up_who`, ours −1 and the
original's 1. It is one of the four words of the world cell's chain of
objects, which this crate now threads with buildings and holds as the
original writes them — `up_who` and `down_who` left stale by both
`Object::add_to_world@0064d8c0` and `Object::remove_from_world
@00647970`, a building threaded at its `Object::init@00647750` on its own
point's cell, a number's two `who`s kept across a re-init
(`docs/COLLISION.md` §3.2). The camp's four words on both sides: `up` −1,
`down` −1, `down_who` 0, `up_who` 1. The emitter reads `Building::chain`;
it derived the words from the units on the building's cell before.

**The units' four words**, which stand in every unit's walked range of
the units line (§6, `ObjectData` `myhits`..`launch_frames`): all 52 units
agree on `up`, `down`, `down_who` and `up_who`
(`the_units_four_chain_words_are_the_original_s`, reported; the units line
is not ported). The chain alone of units gave 52, 31, 28 and 50.

**Made to fail**: the camp's `up_who` back at the derived −1 parts on
range 334 alone and moves the Adler; one perturbed byte (the fourth
building's `x`) parts on its own range alone; the empty image on all
519. Mutating `remove_from_world`'s head arm to clear the `up_who` of the
object below turns both tests red.

**Not established**: the frames after 91 (a building's close, a wreck, a
reused number: `docs/COLLISION.md` §3.2), and everything §14 lists but
the chain.

## 16. The guys line, ported (item 4104)

**The line is the original's on run 1562's frame 91**: 368 of 368
ranges, 9,308 of 9,308 bytes — 52 units, 54 figures, every one of the 42
fields — and the Adler **2502350161**, the printed `Guys`, with no
substitution. `Sim::checksum_guys` (`crates/sim/src/checksum/guys.rs`)
emits it; `diff::checksum_lines::the_guys_line_is_the_original_s_range_by_range`
holds it range by range and field by field; `CHECKSUM_STATE` counts it:
5 of 12 lines, 15,735 of 425,499 bytes (§5).

**Which units, in which order.** `CheckSums::check_guys@00937430` is the
units line's loop: per leader whose `leaders.list & 1` is set, in slot
order, per unit of that leader's band with `flags & 1`, in `o` order —
the human's seven, the British seven, then gaia's 38 herd animals (owner
8: four sheep, `TypeIndex` 0x198, and 36 fish, 0x19b) on frame 91. **Slots 0 to 8
only**: the loop stops at `0xe789dc`, `leaders` (`0xe3a390`) plus nine `0x6eec` records,
though `Leaders::list` holds ten, so a bird (slot 9, `gaia::BIRD_OWNER`) is never walked
(item 4226, §24.3; `checksum::units::WALKED_SLOTS`).

**One unit's ranges, in walk order** (`PtrArray<Guy>::walk_data@0046df30`;
the stream settles it, and corrects §6's order):

| # | site | range | bytes | what |
|---|---|---|---|---|
| 1 | `0046df67` | a local | 4 | `length` (`+0x4`), the figure count; an empty array stops here |
| 2 | `0046dfc8` | a local | 4 | `size` (`+0x8`), the allocation |
| 3 | `0046dfd6` | `increment` (`+0xc`) | 2 | 1 on every unit of both frames |
| 4 | `0046dfee` | a local | 1 | `flags & 0xbf` (`+0x14`), 0 |
| 5 | `0046e199` | a local, one a figure | 1 | the figure's pointer is not null: 1 |
| 6 | `0046e220` | `size`, `increment` (`+0x8..+0xe`) | 6 | again, from the array |
| 7 | `005e0228` | each figure's `GuyData` `+0x8..+0xa3` | 155 | `type`..`guy_num` (`GuyData::walk_data@005e0210`) |

52 × 5 + 54 × 2 = 368 ranges; 52 × 17 + 54 × 156 = 9,308 bytes. Fifty
units have one figure and two have two (the scouts and their dogs); on
run1100's frame 93 have one, six two and two three, `size` equal to the
count on all 101. **`size` is emitted as the count**: `Unit::init@00612100`
grows the array to the crew it needs and never shrinks it, so a number
re-inited with a smaller crew would keep the larger allocation —
~~not read here~~ §23.10. A `GuyData` `Coord` is stored **plain**:
`Guy::set_new_location@005d86f0` writes the value it is handed, where a
`SubObjectData`'s is masked.

**The 42 fields** — values first (the stream decoded per figure, ours
beside it from the minted walk on frame 91), then the port:

| field | ours | first image | now |
|---|---|---|---|
| `type`, `o`, `who`, `guy_num` | the unit's `type_index`, `index`, owner; the figure's slot | 54 | 54 |
| `x`, `y`, `angle`, `last_speed`, `avg_speed` | the body: guy 0's `Movement::body`/`facing`, a tracked crew's `Follow` | 54 | 54 |
| `z` | derives, by domain (below) | 54 | 54 |
| `des_x`, `des_y`, `des_angle`, `track_dx`, `track_dy` | guy 0: the unit's point and `heading`; a crew: `Follow` | 54 | 54 |
| `turret_angles[4]`, `des_turret_angles[4]`, `node_flags`, `des_node_flags` | `Turret` (zero on every figure here) | 54 | 54 |
| `cur_time`, `end_time`, `last_time`, `cur_anim`, `stopped`, `hold_attack`, `queued_attack` | the figure's clock (`Guy`) | 54 | 54 |
| `ox`, `whom` | `Guy::aim` (−1, −1 on every figure here) | 54 | 54 |
| `guy_flags` | derives: `init_real`'s `0x8`, `0x10`, `0x40`, `0x80`, `0x100` and `set_in_danger`'s `0x20` (16 on every figure here); `do_turn`'s `0x2` after a late push, §23.11 | 54 | 54 |
| `variation`, `off_x`, `off_y` | `Guy::clear@005db590`'s 0; no writer read | 54 | 54 |
| the five floats | bits (below) | 54 | 54 |
| `gpiece` | **derives** for a gaia type (below) | 14 | 54 |
| `last_x`, `last_y`, `last_angle` | **carried**: `Guy::last` | 49, 51, 53 | 54 |
| `last_z` | derives from `last` by domain | 49 | 54 |

So 37 of the 42 agreed on all 54 figures from the first image; one was
held with another value (`gpiece`, on the 40 herd figures); four were
not held (`last_x`, `last_y`, `last_angle`, `last_z`). The first image
parted on 45 ranges and summed to 2626631255.

- **`gpiece`** — ours −1, theirs 60063, 60064, 60065, 60063 on the four
  sheep and 60072..60074 on the fish: this crate's herd figure keeps no
  piece. It is `GraphicPieces::get_unit_gpiece@0090c030`'s gaia arm,
  `first_bird_piece + 3·(type − 0x192) + (seed + o) % 3` (`docs/ANIM.md`
  §3; `first_bird_piece` 0xea8d), which the emitter derives; the
  figure's own `gpiece` is left as it is, so no reader meets anything new.
- **`last_x`, `last_y`, `last_angle`** — `Guy::move@005d9240:44–50`
  copies `x`, `y` and `angle` at its head, before anything in it moves or
  turns the figure; `Guy::set_angle@005d9010`'s snap and
  `Guy::set_new_location`'s seat write them too, and `Guy::clear` zeroes
  them. Carried as `Guy::last` (`docs/ANIM.md` §1), written at the head of
  `Sim::process_movement_on` for every figure the frame walks, and read
  only by this line. **A trackless crew figure after guy 0 in the walk
  takes its angle after guy 0's turn** (item 4260): each figure's head is
  its own, and guy 0's `turn_towards → Guy::do_turn@005d97a0` has already
  written that crew figure's angle (`:37`). **`Unit::set_type`'s seating
  writes `last` on the point** (item 4263): its `NORMAL` tail is
  `Guy::set_new_location(guy i, x, y, 1)`, so a unit upgraded on a frame
  it walked ends it with `last` on its point and its `last_angle` kept;
  guy 0's call seats the crew with `set_angle(crew, angle, 1)`. Before it, ours was the figure's own point: the five
  moving figures parted — the scout `0/0` and its dog (5554 against
  5520, 5506 against 5472), the citizen `0/1` (4023, 28316 against 4008,
  28296), the British scout `1/0` and its dog (45082, 19586 against
  45100, 19556; 45189, 19594 against 45206, 19565), the dog's
  `last_angle` −1785069568 against −1750794240 (its tracked body turned
  this frame). **Every `set_new_location(…, 1)` writes `last` on the
  point** (item 4449, diff-backed on run1724): `Unit::set_new_location@
  005f8d20` hands its `param_3` to each figure's `Guy::set_new_location`
  (`:66–70`), and `Unit::come_out@00617c10:518` places with `(1, 1)`
  (`Sim::guys_last_on_point`). The sample's Inca Citizen `4/4`, out of
  its building on 3878, parted `last` 10152, 10104, 332 against 10488,
  10968, 304 before it. **A plane's step snaps `last_angle` with its
  `angle`** (item 4725, diff-backed on run1799):
  `Unit::do_air_physics@005e86d0:219` calls `Guy::set_angle(guy 0,
  heading, 1)` on every step, so a launch, whose first step is taken in
  the base's `come_out` after the figures ran, ends its frame with both
  on the new angle. Before it, ours wrote the angle alone: who=2's Fighter
  `2/141` (TI 293), out of its Airbase on 4219, parted `last_angle` 0
  against 0x01830000.
- **`z` and `last_z`** — `Guy::set_new_location` writes `z` by the type's
  domain: an aircraft's climb, a ship's 0, and the ground under the point
  otherwise (`TerrainOut::find_data_z(x, y, 0)`, `World::data_z`). The 36
  fish read 0 for that reason. `last_z` is the `z` `Guy::move`'s head
  copies, the ground under `last` (373 against 379 on `0/0` before).

**The five floats** (`turret_inc`, `bank`, `last_bank`, `pitch`,
`last_pitch`, `+0x40..+0x54`) — **one bit pattern, `0x00000000`, on every
figure of both frames**: 54 of 54 on run 1562's frame 91 (citizens,
scouts, the sheep, the fish), 111 of 111 on run1100's frame 5408 (a team
game fighting: citizens 38, `TypeIndex` 61 six, caravans six, scouts six,
`0x197` four, fish 51). Their writers, every one in the export and the
listing (the names, each `+0x40..+0x50` store through a figure, and the
image's references):

| writer | stores | reached by |
|---|---|---|
| `Guy::clear@005db590` | all five 0 | every figure's birth |
| `Guy::init_real@005db6b0` | `bank`..`last_pitch` 0 (`param_1 == 0`) | every figure's init |
| `Unit::do_spec_anim@005e5880` | `pitch`, `bank` 0, the old value to `last_*` | a special animation |
| `Unit::bank_aircraft@005e9520` | `bank` ← a computed single, `last_bank` ← `bank` | an aircraft or a bird's flight |
| `Unit::pitch_aircraft@005e8de0` | `pitch` ← a computed single or 0, `last_pitch` ← `pitch` | the same |
| `Unit::come_out@00617c10` | guy 0's `turret_inc` ← `0x42b40000` (90.0, at `618003`, the image's one store of it to `+0x40`) | a missile (`type +0x1e4 & 0x8000000`) leaving its silo |
| `Unit::swap_team@006118d0` | `turret_inc` copied from the old figure | a conversion |
| `Guy::set_bank`, `Guy::set_pitch`, `Guy::set_elev_angle`, `Guy::copy_data` | a single | **nothing**: no call and no pointer in the image (a PE scan for each address, item 4104; `docs/audit/2026-11-06-territory-object-1.md`, `rondata::blind::RESIDUE`) |

Their readers are the renderer's (`GuyData::get_render_bank` and
`GuyData::get_render_pitch`, named and not entered by any trace) and the
dump. So, by DECISIONS
entry 120 §3, **all five are constant on this game's figures** and are
emitted as their bits: `+0.0`, the store of `Guy::clear` and
`init_real`. That is narrower than constant: on an **aircraft** or a
**bird** (`bank`, `last_bank`, `pitch`, `last_pitch`) the bits follow
from integers and singles this crate already holds — `air::Airframe`,
software floats by their bits (`num::single::Single`) — and the emitter
writes guy 0's from there; on a **missile** `turret_inc` is 90.0's bits
(`come_out_view::MISSILE_FIGURE_90`), ~~which the emitter does not yet
write~~ held as `Turret::inc` and kept by the object number's next
occupant (item 4420, §23.9). No float enters the simulation.

**Made to fail**: a herd's `gpiece` back at −1 parts on its range
alone and moves the Adler; the first moving figure's `last_x` at its
own `x` parts on its range alone; a `-0.0` bank (the sign bit) parts on
its range alone; the empty image on all 368.

**How it was established, and how confident.** Diff-backed: every byte
of the line on one frame, and the five floats' one value on two frames
of the original's (run1100's is not a frame of ours). From the type
records: every field name, offset and width. From the walkers and the
stream: the order and the locals. On a reading, held by that diff on
this frame: the writers above, the gaia piece arm, the domain arms of
`z`.

**Not established**:

- Any frame but 91, and any lobby but the minted game's.
- **Agreeing by default on this frame** (one value on every figure, or a
  field no writer here keeps): `variation`, `off_x`, `off_y` (no writer
  read past `Guy::clear` and `Unit::init`'s `variation = 0`), the
  turrets and node flags (no pivot figure), `ox`/`whom` (no strike),
  `hold_attack`/`queued_attack`, `guy_flags` (16 everywhere: `0x8`,
  `0x40`, `0x80`, `0x100`, `0x20` unexercised; `0x2` — `Guy::do_turn`'s,
  cleared after each `Guy::move` — and `0x4` are not emitted), the
  floats.
- A bird's figure: its `bank` is `air::Flight::roll`, and its
  `last_bank`, `pitch` and `last_pitch` are not held; an aircraft's crew
  past guy 0; ~~a missile's `turret_inc`~~ (item 4420, §23.9); a converted figure's copied one.
- `size` past a re-init with a smaller crew; `last` past a teleport
  (`Unit::set_new_location(…, 1)`'s seat, which writes it equal to the
  point) or on a unit whose `Unit::process` this crate skips while the
  original runs it, and the converse.
- Owner 9's figures (none on either frame).

## 17. The units line, held out on three fields (item 4109; whole since item 4113, §18)

**1,078 of 1,084 ranges and 18,976 of 19,642 bytes agree** on run 1562's
frame 91 — all 52 units, their 4 path nodes and 13 orders, the 54 figures
(the guys line's 9,308 bytes, emitted by its own emitter) and the 40
animals' records. The six ranges that part are the `UnitData` records of
the scouts `0/0` and `1/0` and the citizens `0/1`, `0/2`, `1/1`, `1/2`, on
three fields between them. Ours sums to 280398657 against the printed
`Units` 27230589. `Sim::checksum_units` (`crates/sim/src/checksum/units.rs`)
emits it; `diff::checksum_lines::the_units_line_is_the_original_s_range_by_range`
holds it range by range and field by field, the three fields named with
their counts; `CHECKSUM_STATE` does not count it (§5).

**One unit's ranges, in walk order** (the stream's; `Unit::walk_data@0060cf40`):

| # | site | range | bytes | what |
|---|---|---|---|---|
| 1 | `006621fe` | `SubObjectData::flags` | 1 | `1`, `0x08` (the idle latch, item 4218), `0x10` (`cant_reach`), `0x40` (below) |
| 2 | `0060d07f` | a local | 1 | `Unit::must_walk@0060d040`, `SubObject::walk_data`'s vcall: 1 |
| 3 | `0066221c` | `who`..`y_internal` | 15 | the owner, `o`, `z`/`x`/`y` masked; `z` is `World::object_z` |
| 4 | `00662287` | a local | 4 | the type's `TypeIndex` |
| 5 | `0060d07f` | a local | 1 | the same vcall, `Object::walk_data`'s: 1 |
| 6 | `00647885` | `ObjectData` `+0x20..+0x42` | 34 | the builds line's `OBJECT_FIELDS` |
| 7 | `00647910` | a local | 1 | `launching` (`+0x44`) is not null: 0 on all 153 units of both frames |
| 8 | `0060cfae` | a local | 1 | the inlined `must_walk`: 1 |
| 9 | `0060cfcd` | `UnitData` `+0x48..+0xb7` | 111 | `UNIT_FIELDS`, 49 fields; `Coord`s plain |
| 10 | `0046d8df` | `size`, `length`, `increment` | 9 | 10, the node count, 10 (a `char`) |
| 11 | `0046d980` | a node, `+0x0..+0x10` | 16 | `to_x`, `to_y` (plain), `tolerance`, `flags` |
| 12 | `00730291` | a local | 4 | the order count |
| 13 | `007303ac`, `007303be` | a local; the node's `+0xc` | 4 + 1 | per order, front first: its `OrderIndex` (vslot `+0x10`), the node's `metric` (0) |
| 14 | the order's walker | 1 + its fields | | the virtual base's `UnitOrder::flags`, then a move's `MoveOrder` `x`..`off_y` (76), a `BUILD_AT`'s `TargetOrder` `ox`, `whom`, `uid` (10), a `GATHER`'s that and `tx`..`been_there` (20) |
| 15 | the figures | §16's seven | | `PtrArray<Guy>::walk_data@0046df30`, the guys line's bytes |
| 16 | `005d7f0a`, `005d7f26` | a local; `AnimalData` `+0x150..+0x155` | 1 + 5 | an animal's: the inlined `must_walk` (1), `ox`, `whom`, `aid` (−1, `Animal::init`'s) |

**Values first** (item 4109's journal has the whole table): the first image
of ours, each field from where this crate held it, parted on 88 ranges —
the forty animals' `mylos`, `orders_x`, `orders_y` and `dest_angle`, and
the two scouts' `flags` — beside the three fields that still part. Agreeing
from the first image, every other field of the 19 `ObjectData`, the 49
`UnitData`, the path, the orders and the figures, once the unheld ones below
were carried or derived.

**Carried** (new state, read by nothing but this line):

- **`ObjectData::uid`** (`+0x30`) — `Object::init@00647750`'s per-player
  counter, which `Sim::add_unit` already advanced and now keeps on the unit
  (`Unit::uid`); a target order's `uid` is its building's.
- **`UnitData::los_x`, `los_y`** (`+0x78`, `+0x7c`) — written by
  `Unit::init@00612100:103` alone: the centre of the 48-unit cell it was
  handed, `div_3(v >> 4) · 0x30 + 0x18`. `UnitData::log_data` prints it.
  Kept as `Unit::birth_cell`, taken at `Sim::add_unit`. 52 of 52.

**Derived** (from state this crate holds): `inside_down`/`inside_down_who`/
`inside_up_who` (the owner while nothing is seated or the unit is not inside;
the container's owner inside); `launch_frames` 0 (a launcher's clock);
`gather_down` (the next unit down its building's gatherers, whose head is
the builds line's); `myarmor` (`Unit::myarmor`, the cache
`Unit::update_armor` writes at birth, on a new type, in the decoy cast and in
`calc_unit_stats`; item 4464); `cavarch_uid`
(`Unit::cavarch_uid`, the last found target's uid, kept past a drop; item 4476); `guy_mark` (`anim::SQUAD_SIZE`); `collide_frame`
and `damage_o` (−1, `Unit::init`'s, where the crate keeps 0 for "never");
`unit_masks` from the 17 bits the crate keeps; the `+0x86` union for a
caravan or a herd; a move's `off_x`/`off_y` (`x mod 0x300`) and `tolerance`
(0: nothing in the crate writes it, and run29's field table pins it); a
gather's `build_type` (the building's `TypeIndex`) and `non_flat_gather`
(`Unit::add_gather_order`'s lay: a gather type, not flat, not a University);
`flags & 0x40`, which `Object::init@00647750:39` sets for a type whose
`objmask` carries `0x2000000` — `combat::mask::DETECT`, the type's
`obj_masks` (the scouts), **at birth alone: an upgrade leaves the bit**
(item 5614, `docs/RECGAME.md` §252).

**Corrected in the simulation** (the forty animals, `docs/VISION.md` §2,
`docs/ORDERS.md` §3.3): `Animal::update_los` writes `mylos` 0 for every
animal; `Animal::work` is `Unit::do_job` alone, so an animal never runs
`Unit::work`'s `update_action` and keeps `Unit::init`'s `orders_x/y` (the
herd's cell centre) and `dest_angle`; and `Unit::set_angle@00605400` writes
`angle` (`+0x50`) and never `dest_angle` (`+0x58`), so a herd's founding
leaves `0x55555555` there. Ours had the animal's own point, its facing and
4 — `8/0` (17448, 26616), 835132528, 4 against (17304, 26520),
1431655765, 0.

~~**What holds the line out** — each named in the test with its count:~~
**What held the line out** until item 4113, each carried there (§18):

| field | units | ours \| theirs | writers | what it would take |
|---|---|---|---|---|
| `play` (`+0xb6`) | 2 | −1 \| 0 on `0/0`, `0/1` | `Unit::init` (−1); ~~`SelectGroup::add`, the tutorial, the console~~ `CommandPackage::process_group` (§18) | ~~the interface's selection groups, which the simulation does not keep~~ the `group` command's write, `docs/ORDERS.md` §8.1 |
| `+0x86` (`hero`, `cara`, `doober`, `special`, `herd`) | 4 | −1 \| 0 on the scouts `0/0`, `1/0`; 0 on `0/2`, 2 on `1/2` | `Unit::init` (`Specials::init_special`, `Heroes::init_hero`, `Caravans::init_caravan`), `Unit::do_non_flat_gather`, `Unit::do_move`, `Unit::close` | ~~the specials' table and the doobers' slots, neither read~~ read and carried: `docs/SCOUT.md` §16, `docs/ORDERS.md` §6.12 |
| `unit_masks & 0x8` | 6 | clear \| set on all six | `Unit::do_move` (sets twice, clears twice), `Unit::find_path` (sets), `Unit::move_step`, `Unit::go_around_building` (clear) | ~~the movement step's own "a waypoint is out" bit, at six sites~~ `Unit::line_ok`, which the crate already kept |

**Made to fail**: the first image itself (88 ranges, the rules above
absent); in the test, one byte of each of the 24 kinds of range that agree,
bent, parts on that range alone; the empty image on all 1,084.

**How it was established, and how confident.** Diff-backed: every range
of 52 units on one frame, field by field, 1,078 of 1,084 whole. From the
type records and the PDB's field lists: every name, offset and width. From
the walkers and the stream: the order and the locals. On a reading, held by
that diff on this frame: `los_x`'s one writer, the animal's overrides,
`flags & 0x40`'s rule, the non-flat lay.

**Not established**:

- Any frame but 91. **Agreeing by default** (one value on every unit of
  both frames, or no writer here moved it): `damage`, `inside_down`,
  `hold_frames`, `near_o`, `near_who`, `healing`, `infiltrated`,
  `damage_frac`, `targeted`, `visible`, `launch_frames`, `damage_frame`,
  `trench_angle`, `queue_time`, `unit_masks2`, `inside_up`, `supply`,
  `collide`, `o_up`, `o_down`, `mana_burn`, `spell_time`, `myarmor`,
  `attrition`, `num_queued`, `cavarch_o`, `damage_o`, `cavarch_uid`,
  `cavarch_who`, `damage_who`, `full`, `waiting`, `recharging`, `safe`,
  `guy_mark`, the animal's three.
- ~~The path stack's `size` past 10 nodes (run1100 carries 20 and 110; the
  emitter rounds the node count up to the next 10, the stack's growth not
  read) and after a long path shrinks~~ — read and built by item 4228
  (§24.3): `size` is the high water, a block of 10 at a time, never lowered
  but by `Unit::init`; `do_trade`'s `operator=` alone is not built.
  `inside_down` of a carrier; a
  `TRADE_ROUTE`'s walker and every order kind but a move, a `BUILD_AT` and a
  `GATHER` (their type and node byte alone are emitted; the trade, the cast, the
  grouped moves and the guard walk since items 4230, 4234, 4243 and 4266, §24.3); `flags & 0x8`
  (run1100's); ~~`unit_masks & 0x200000` (`Unit::init`'s `can_carry(AIR)`)~~ (item 4907, §23.16)
  and the bits not listed (§18 names which agree by rule); ~~`myarmor`'s cache timing~~ (item 4464:
  run1725's 3937, the Dutch `ages` moves mid-frame and the cache on 3938's `calc_unit_stats`), the cattle
  citizens' term, and combat's `armor_of`, which still reads the live armour, not the cache (parked 4464a,
  4464b); `los_x` of a unit the harness seats from a dump.

### Queued attack orders (item 4364)

After `order.type` and `order.node`, `AttackOrder::walk_data@0047f260`
folds the flags byte, the ten target bytes (object number, owner and UID)
and thirteen bytes from `def_x` through `new_ord`. These two signed
coordinates are followed by five single-byte fields in order —
`mandatory`, `defensive`, `in_range`, `ever_in_range`, `new_ord`.
The UID belongs to the order at issue or retarget. Two queued orders can
name separate generations even when they refer to the same object number.

The live game's state 9211 has six such orders. Each names object 2004
of owner 0, UID 4, with flags 0x14, point (−1, −1), and bytes 1,0,0,0,1.
Inserting the eighteen ranges accounts for all 144 missing bytes.
The range capture and independent packet replay both give 2,522 unit
ranges, 45,138 bytes, Adler 874009299. See RECGAME §10 and RUNS, item 4364.

## 18. The units line, whole (item 4113)

**The line is the original's on run 1562's frame 91**: 1,084 of 1,084
ranges, 19,642 of 19,642 bytes, every field of the 52 units, their paths,
orders and figures and the forty animals' records, and the Adler
**27230589**, the printed `Units`, with no substitution.
`diff::checksum_lines::the_units_line_is_the_original_s_range_by_range`
holds it with `UNITS_HELD_OUT` empty, and `CHECKSUM_STATE` counts it: 6 of
12 lines, 35,377 of 425,499 bytes (§5).

**What moved it**: §17's three fields, each by a rule under its own
mechanic's document, read from every writer in the export.

| field | units | was \| now (theirs) | the rule | document |
|---|---|---|---|---|
| `unit_masks & 0x8` | 6 | clear \| set on `0/0`, `0/1`, `0/2`, `1/0`, `1/1`, `1/2` | the verified line, `Unit::line_ok`, which the crate already kept at all six of the original's write sites (`do_move` ×4, `find_path`, `move_step`, `go_around_building`) and through `Unit::init`'s 0, `swap_team`'s and `repair_damage`'s copies; the emitter had not mapped it | `docs/MOVEMENT.md`, "The verified line's lifecycle" |
| `+0x86` | 4 | −1 \| 0 on the scouts `0/0`, `1/0` | the specials list's slot, taken at birth | `docs/SCOUT.md` §16 |
| `+0x86` | (same) | −1 \| 0 on `0/2`, 2 on `1/2` | the hold doober's slot, the first free in one global table, taken at the tile and given back with a fade | `docs/ORDERS.md` §6.12 |
| `play` | 2 | −1 \| 0 on `0/0`, `0/1` | `CommandPackage::process_group`'s write of the package's player on each listed unit and its `o_down` chain — the minted `move_to` names `0/0`, the `build` names `0/1`, the Village's `queue_up` names a building | `docs/ORDERS.md` §8.1 |

**The values on both frames** (all units, the stream's, before any port;
item 4113's journal has the table): run 1562's 52 — `play` 0 on two and −1
on fifty; the union −1 on eight player units, the scouts' 0, the
woodcutters' 0 and 2, the forty animals' herd; `unit_masks` bits `0x2` on
39, `0x8` on 6, `0x400` on 2, `0x40000` on 6. Run1100's 101 — `play` −1 on
all (its commands are console lines, no `group`); the union 0 on three
scouts and two merchants (their caravan slots), slots 0 to 16 once each on
seventeen citizens of three players, −1 on 24, herds on gaia; `unit_masks`
`0x2` on 72, `0x8` on 42, `0x200` on 2 (the merchants: `Unit::do_trade`'s
bit, not held), `0x40000` on 40.

**Which `unit_masks` bits the emitter carries by a rule, and which agree
by default.** By a rule that a frame on disk exercises: `0x2` (the
figure's mirror, `Movement::mirror`), `0x8` (`line_ok`), `0x400`
(`was_builder`), `0x40000` (the AI bit). Emitted from a field the crate
keeps but clear on every unit of frame 91: `0x1`, `0x10`, `0x20`, `0x40`,
`0x800`, `0x1000`, `0x2000`, `0x8000`, `0x10000`, `0x20000`, `0x80000`,
`0x100000`, `0x800000`, `0x2000000` and the carrying nibble `0x78000000`
— these agree by default here. ~~Not emitted: `0x4` (`Unit::in_danger`,
which the crate keeps),~~ `0x4` is emitted since item 4251 (§24.3: run1600's
records 27..29 carry it on 7195). Not emitted: ~~`0x80`,~~ `0x100`, `0x200`, `0x4000`,
`0x200000`, ~~`0x400000`,~~ `0x1000000`, `0x4000000`, `0x80000000`, which it
does not; every one clear on frame 91. `0x80` and `0x400000` are emitted
since item 4514 (§18.3).

**Made to fail**: the three fields back at item 4109's emission (the bit
dropped, the union without the caster and doober slots, `play` at −1)
part on exactly §17's six ranges, the test naming `play` on 2, `u86` on 4
and `unit_masks` on 6; one perturbed byte of each of the line's kinds of
range parts on that range alone; the empty image on all 1,084.

**How it was established, and how confident.** Diff-backed: the whole
line on one frame, every field. On a reading, consistent with run1100's
101 units and not diffed there (it is not a frame of ours): the slot
tables' reuse after a death, the hold doober's 26-frame fade, the hero
list, the `num = 0` repeat of a `group`.

**Not established**: every frame but 91, and §17's list but these three
fields; §16 of `docs/SCOUT.md`, §6.12 and §8.1 of `docs/ORDERS.md` each
list their own.

**The floors do not back the union or `play`** (item 4118). The dumps
print the union under two keys, `hero` and `special`. Both read the same
two bytes (`UnitData_u_134`): across 1,173 dumps the two agree on all
35,161,317 unit records. `play` is printed −1, 0 or 1 and nothing else.
Compared beside `widen_block`'s `recharging`, with ours as this line
emits it, the keys turned 100 of the 1,857 `diff::` tests red, and every
red was these keys:

| key | tests | units | ours \| theirs | earliest parting | parked |
|---|---|---|---|---|---|
| `hero`, `special` | 7 (and run667's closing pin +4) | 24 | a slot \| −1 on 23; −1 \| 3 on one | run1066's 2333, `1/99` 3 \| −1, the original's slot 3 on `1/100` at 2337; run1450's 2601, idle citizens `0/1` 11 \| −1 | 4118a, 4118c |
| `play` | 93 (91 golden chapters) | 526 | −1 \| 0 (seat 0) or 1 (seat 1) | chapter fifty-three's 608, `1/8` −1 \| 1 | 4118b |

So the three stay owed (`diff::coverage`'s `UNREAD_UNIT_FIELDS_OWED`),
and no compare stands. ~~`play`'s row~~ **`play` is compared since item
4909**: item 4900 made the golden pump write it, and with the key in
`widen_block` the golden chapters and the `widen` tests agree
(`docs/ORDERS.md` §8.1). The union stays owed. Frame 91 agreeing is consistent with what was
found: its `group` commands go through `input::Stream`, where `play` is
written, and a golden line is staged without that write. Whether any of
its citizens has left a doober is not read.


**A missile's strike walks five ranges** (item 4459, diff-backed on row 100,
run1721). On 2587 row 100's units line parted on range 2809, record 84, as
`guys.length` 1 against 4. That was not a figure count: the two walks fell out
of step there. On tick 2586 the computer lays an `AIR_ATTACK_GROUND` (0x18)
on its missile `1/84` (TI 316, in its silo, off the map), and both sides hand
over the same order type and node byte. Theirs then walks
`AirAttackGroundOrder::walk_data@004875a0`'s five ranges: the flags byte
(`04`), `AttackGroundOrder`'s `att_x`..`attack_unit` (3168, 30816, 0, 0), the
flags byte again, the `AirOrder` row `oxx`..`returning` (−1, −1, 1600, 0, 0,
0) and the class's own `total_time`, `sx`, `sy` (0, 0, 0). The listing names
the call sites `4875c3`, `4875d1`, `4875e9`, `4875f7` and `487605`. Ours walked
no ranges past the node byte, so its next range, `guys.length`, sat where
theirs had the flags byte. With the walker built, all units ranges agree on
2587 to 2591. Row 100's units goes 2,697 → 2,728 of 3,331 and its first
parting 2587 → 2646, the state guys parts on (`SCORES[5].moved`). No other
row moved. `row_100_s_missile_walks_its_air_attack_ground_order_on_run1721_s_ranges`
holds every units range on 2587.

*Not established*: the class's `total_time`, `sx`, `sy` and `AirOrder::old`
are written only by `clear` (0) and `operator=` in the export, found by name.
Their offsets have not been grepped, and they walk 0 here.
~~`StrafeOrder` and `AirPatrolOrder` still hand over their type and node byte
alone. No score parts on them yet.~~ `AirPatrolOrder` walks its own since item
4474 (below); ~~`StrafeOrder` still hands over its type and node byte alone, and
no score parts on it yet.~~ `StrafeOrder` walks its own since item 4491 (below).
`AttackGroundOrder`'s flags and `att_x`..`attack_unit` (`487a83`, `487a91`) since item 4606, row 93's
2962.

**A plane's patrol walks fourteen ranges, and its exit turns through
`Unit::set_angle`** (item 4474, diff-backed on row 100, run1721). On 2743 row
100's units line parted on range 2939, record 91, as `guys.length` 1 against
0: the walks fell out of step again. On tick 2742 the computer hands its Jet
Fighter `1/91` (TI 295, air, inside its airbase) an `AIR_PATROL` (0x11), and
theirs walks `AirPatrolOrder::walk_data@00483ed0` after the node byte: the
flags byte through `PatrolOrder`'s vbptr (`00`), `waypoint` (`+0x3c`, 0),
`x_pos` and `y_pos` by `SimpleArray<Coord>::walk_data@00483cc0` (each the
length 1, the size 1, `increment` −1, the flags 0 and the element, 3168 and
30816), the flags byte again through `AirOrder`'s, and the `AirOrder` row
(`+0x44..+0x5c`, the home, 1600, 0, 0, 0). The size is the array's capacity:
`PatrolOrder::clear@00483ac0` keeps it when at least 1 and reallocates one
slot below that, and `SimpleArray<Coord>::make_valid@0046edd0` at increment −1
grows by the capacity itself when that is enough, so 1, 2, 4, 8 as the
points are appended. On 2744 the same jet parted on two fields. Its
`unit_masks` read ours 0x40000, theirs 0x40002, and its figure's `last_angle`
read ours 0x55555555, theirs 0. `Unit::do_spec_anim@005e5880`'s EXIT at an
airbase calls `Unit::set_angle(0, ·, 1)`. That turn from the stored
0x55555555 is past 90°, so `mirror` flips, and `Guy::set_angle(guy 0, 0, 1)`
snaps the figure, `last_angle` with it. Ours wrote the heading and facing
directly. Row 100's units goes 2,743 → 2,977 of 3,331 (first 2743 → 2758) and
its guys 3,323 → 3,331, whole. Rows 10 and 130 of the second battery move on
the same two fixes. `row_100_s_jet_fighter_walks_its_air_patrol_order_on_run1721_s_ranges`
and `row_100_s_jet_fighter_turns_through_set_angle_at_its_airbase_on_run1721_s_ranges`
hold every units range on 2743, and every units and guys range on 2744.

~~*Not established*: an order that `OrdersMemManager::get_obj` recycles keeps
the capacity its last use grew to, and this crate does not carry the pool.~~
Built by item 5574 (`docs/RECGAME.md` §228.3), diff-backed on a ground patrol.

**A strafe walks six ranges** (item 4491, diff-backed on row 100, run1721). On
2758 row 100's units line parted on range 2907, record 91: on tick 2757 the
computer hands the patrolling Jet Fighter `1/91` a `STRAFE` (0x10) first in its
list, and theirs walks `StrafeOrder::walk_data@0047f310` after the node byte.
That is the flags byte through `TargetOrder`'s vbptr, `ox`, `whom`, `uid`
(`+0x8..+0x12`; 2000, 0, 0), then `AttackOrder`'s `def_x`..`new_ord`
(`+0x14..+0x21`; −1, −1, 1, 0, 0, 0, 1). After them come the flags byte again,
the `AirOrder` row (`+0x28..+0x40`) and `xx`, `yy` (`+0x40..+0x48`; 3168,
30816). `StrafeOrder::clear@00480040` writes `def` and the four bools after
`mandatory`, and `Unit::add_strafe_order@005e48c0` writes the rest. Row 100's
units goes 2,977 → 3,331, **whole**. Row 10's units goes 3,785 → 3,914, and
row 130's 2,100 → 3,034 (first 1742 → 2354).
`row_100_s_jet_fighter_walks_its_strafe_order_on_run1721_s_ranges` holds every
units range on 2758.

*Not established*: the attack fields after `mandatory` walk `clear`'s values.
A write through the `get_attack_order` vslot on a strafe is not carried. It
cannot be found by name, and no range on disk shows one.

**The same missile's silo, in the builds line** (item 4465, diff-backed on
row 100, run1721). On 2588 the silo `1/2022` launches `1/84`: `do_launch`
sets `recharging` 30 and `launch_frames` 0, and adds the missile to
`ObjectData::launching` (`+0x44`, a `SimpleArray<int> *`). `do_launch:171`
mallocs the array on that first launch. After the pointer's byte
(`Object::walk_data@00647830`, site `647910`) theirs walks
`SimpleArray<int>::walk_data@00473120`: length 1, size 4, `increment` −1,
flags 0, then `[84]` (sites `473157`, `4731b8`, `4731c6`, `4731de`,
`4732dd`). Ours folded the byte alone. Its next range, `WallData`'s
`must_walk`, fell on theirs' length at range 1270, the parting 4455 read as
"a building theirs holds". Two facts follow from the readings:

- **The block is never freed.** Every other writer calls
  `SimpleArray<int>::remove@00462e70`, which shifts the rest down and keeps
  the block: `do_launch`'s kill arm, `kill_current_order:148`,
  `clear_gather:70` and `do_missile_launch`. So the byte is 1 from the first
  launch on. On 2618 the missile leaves, and both sides walk the byte 1 and
  length 0 (1,758 ranges each).
- **The size is the block's capacity.** `increase_size@004220e0` with
  `increment` −1 adds 4 to an empty block and the capacity to any other
  (`4220ee`..`4220fc`), so 4, 8, 16.

`Launching` (`cities::building`) carries the capacity.

On 2618 `do_missile_launch:70` sets the silo's `visible` (`+0x40`) to
`0xff` for a nuke on `AIR_ATTACK_GROUND`, then calls vslot `0x164`. Ours had
kept that in `Nukes::shown`, which the walker never read: range 1268, ours
0, theirs `0xff`. Now the arm writes `Building::visible` and calls
`update_local_seen_build`. The same write closes the world line's leaf on
2618 (the pass's: range 1392, record 1368, `cell` byte 20, ours `0x02`,
theirs `0xff`). Row 100's builds goes 2,588 → 3,331 and its world 2,618 →
3,331, both whole (`SCORES[5].moved`). No other row moved.
`a_hangar_s_launching_walks_its_pointer_from_the_first_launch_and_its_array`
holds the walk.

*Not established*: no dump shows a block past 4, so the doubling rests on
the listing alone. The `STRAFE` half of the arm's test asks
`is_ally(who, who)`, read as always true and not traced. The world leaf's
values before the change are the pass's and run1721's row's (`docs/RUNS.md`),
not re-read on this tree.

**The nuke strike's round, in the ammo line** (item 4468, diff-backed on row
100, run1721). On 2618 the missile's strike fires record 0. `Ammo::init:616`–`634`
pops a `Spline` from `Recycler<Spline>`, sets its `flags` to `0x10` and lays
`calc_nuke_spline`'s other arm into `ammo_path` (`+0x68`), and `:831` writes
`traj` (`+0x50`) as `(local_30 != 0) + 1`, so 2. Ours kept no spline on this
round (`Sim::missile_round`) and wrote `traj` 1: range 1, byte 75, ours 1,
theirs 2. After the path byte (01) theirs walks `SplineData::walk_data@009132b0`,
278 ranges:

- `type`..`depth` (`+0x40`..`+0x64`, 36 bytes): 3, `0x10`, 0.0,
  `total_spline_length`, 0, −1.0, −1.0, −1, degree 3, depth 120. The −1s are
  `Spline::clear@00914410`'s.
- `control_verts`: 12 points in a block of 16, each its own range (site
  `4a4896`).
- `knots` (`+0x80`): 17 weights, 100, 30, 15 and then 10, one range of 68 bytes.
  `make_valid(n + 4)` makes the length 17 and the size 17.
- `spline_knots` (`+0xb8`): the 16 `clamp_knots` laid, `0 0 0 0 145 … 415`.
- `weights` (`+0x9c`): empty, so its length alone.
- `spline_verts`: 121 points in a block of 128. `spline_normals`: 121 in 128.

`Spline::build_normals@00911f60` with `flags & 0x10` writes the normals and
the length. For each point past the first, `d` is its step from the one
before. The length gains `sqrt((dy·dy + dx·dx) + dz·dz)`, summed in singles,
rooted in double and rounded back. The normal is the step before plus `d`
(the first step's "before" is zero), normalised. One more normal follows: the
last control step, normalised. Normalising multiplies by `1 / sqrtf(q)`
unless `q` is 0 or 1 (`912141`–`9121a1`). Every step is SSE single, so
`Single::sqrtss` is both roots. Now the round keeps `Spline::nuke` with its
arm (`SplineArm::Nuke`), and `checksum_ammo` walks it from `Spline::nuke_parts`
and `Spline::normals`. All 281 ammo ranges agree on every state of the
flight, 2618 to 2736. Row 100's ammo goes 3,172 → 3,291 of 3,331, and its
first parting 2618 → 3210, where ours refuses the line (`SCORES[5].moved`).
The length is also run1471's printed 39,282.046875
(`a_nuke_spline_s_length_and_normals_are_build_normals`).

*Not established*: the sizes 16 and 128 fit `increase_size` with `increment`
−1 (4, then doubling). They are read off this one spline, and it may be the
game's first. ~~A recycled `Spline` keeps its blocks through `clear`, so a
round that pops a used one walks the earlier sizes. Ours does not model the
pool.~~ Modelled since item 4495 (§18.1). ~~The Cruise Missile's arm and
`calc_from_dir`'s guided spline are `SplineArm::Unwalked`, and the line still
refuses a round that carries one.~~ `calc_from_dir`'s is walked since item
4495 (§18.1); the Cruise Missile's arm is still `SplineArm::Unwalked`, and the
line refuses a round that carries one.

## 18.1 A guided round's spline, off the recycler (item 4495)

Diff-backed on row 100, run1721 3210. On 3209 the strafing Jet Fighter `1/91` (TI 295) fires a
guided round on `0/2000`, record 1 (slot 1, `traj` 2). `Ammo::init:759`–`791`
pops a `Spline`, sets `flags` `0x10` and lays `Spline::calc_from_dir@00913960`
into it. Ours refused the line for any guided round. Theirs walks the same 99
bytes as any round, the path byte 01, and 52 ranges of `SplineData`:

- `type`..`depth`: 3, `0x10`, **4.0** (`calc_from_dir` writes `+0x48` after
  `set_min_seg_length`), `total_spline_length`, 0, −1.0, −1.0, −1, **degree 2,
  depth 15**. `calc_spline@00912f00` caps the resolution at `3 × 4.0 = 12`
  and raises it to the degree, but it restores `+0x60` and `+0x62` before it
  returns. The depth printed is `set_min_seg_length@009125e0`'s uncapped
  quotient, as a `u16`.
- `control_verts`: 3 points (`start`, `dir`, `end`) **in a block of 16**.
- `knots`: empty (`calc_from_dir` zeroes `+0x84`).
- `spline_knots`: `0 0 0 1 1 1` **in 16**. `weights`: empty.
- `spline_verts` and `spline_normals`: 13 each, **in 128**.

The blocks are the nuke's. `Ammo::close@006791a0` clears a round's `Spline`
and pushes it onto `Recycler<Spline>::temp_pool`. `Spline::clear@00914410`
zeroes every length and no size. `Recycler<Spline>::pop@00478360` hands back
the top, or mallocs a fresh one when the stack is empty. The nuke's `Spline`
of 2617 was the only one pushed before 3209, so the missile gets 16, 16 and
128. Theirs prints exactly those sizes. `Ammo::inc_time@0067d380` re-plans
into the round's own `Spline` (`:199`), so a re-plan keeps its sizes too.

Built: `Spline` carries its six arrays' sizes (`SplineCaps`) and what its arm
writes. `Spline::recycled` grows the sizes from the popped ones:
`increase_size` doubling for the pushed arrays, and
`Array<Object*>::make_valid@0045da30` for `knots`, which doubles when the
shortfall is no more than the size and otherwise takes the length.
`CombatState::spline_pool` is the stack. `Sim::close_ammo` pushes, and every
`Ammo::init` arm that lays a spline pops (`Sim::spline_pop`). `SplineArm::FromDir`
keeps the three control points and the depth, and `checksum_ammo` walks it
with the nuke arm's walker. All 55 ammo ranges on 3210 agree, and so do the
52 on 3212. Row 100's ammo goes 3,291 → 3,312, first parting 3210 → 3312,
where both sides print a line (`SCORES[5].moved`; the killer is
`row_100_s_jet_fighter_missile_walks_its_recycled_spline_on_run1721_s_ranges`).
On the second battery, ammo moves on row 10 (5,907 → 5,924, first 5135 →
5148), row 110 (4,472 → 5,826, first 3303 → 4104) and row 130 (4,511 → 4,647).
The packets' ammo column moves on seven rows, every move toward agreement.
Five turn whole (run1469, run1469b, run1472, run1484 and run810), and run1487
and run1496 shrink to 28 and 44 ranges parted (`PACKETS_SCORE` 892 → 897).

*Not established*: the pool starts empty here. `River::init` and
`River::close` share `Recycler<Spline>`, and no capture shows a river's
`Spline` reaching a round. The Cruise Missile arm's `knots` size is taken as
`make_valid(n + 4)`'s, read at `913e96` and never walked. ~~Ammo 3312, the
row's next parting, is not read.~~ Read and built by item 4497: §18.2.

**A unit target's height is its first figure's** (item 4537, 2026-11-22). Diff-backed on row 110, run1742 4104. who=2's
`2/35` (TI 330, sea) has two guided rounds in slots 2 and 3 on who=1's fleeing Citizen `1/2` (TI 50). On 4104 both
re-plan to the Citizen's point (21558, 42096). Theirs' `ez` (record 2, word 6, byte 27) and the new end point's `z`
read 36, ours 34. `Ammo::inc_time@0067d380`'s spline arm asks the target's vslot `+0x1c` (`Window::get_button`,
0, in `Unit::vftable`; `Buffer::is_pending_load`, 1, in `Build::vftable`). A unit's height is then
`guys[0] +0x14`, and a building's is the object's own `+0xc`. The close test's `|dz|` reads the same value. A ground
figure's `z` is the ground under its point, `TerrainOut::find_data_z(x, y, 0)` (`Sim::guy_z`). Ours read the
tile's object height there, which is what `Ammo::init`'s `ez` takes, and 34 is that tile's. A ship's figure stands
at 0. Built: `guided_closes` reads `Sim::guy_z` of guy 0 for any unit target. Every ammo range on 4100..=4140 agrees
(`row_110_s_guided_rounds_re_plan_to_the_citizen_s_figure_height_on_run1742_s_ranges`), and row 110's ammo goes
5,826 → 6,001, whole (`SCORES_SECOND[5].moved`). The unit test is
`a_guided_round_re_plans_to_its_unit_target_s_figure_height`. *Not established*: a sea target's 0 and a building
target's `+0xc`. No capture re-plans or closes on either.

## 18.2 A bomb's accuracy, its slot's last (item 4497)

Diff-backed on row 100, run1721 3312. On 3311 the Strategic Bomber `1/83`
(TI 305, air) drops two bombs on `0/2000`. The first goes in slot 1 and the second in slot 2. Theirs' record 2
prints `accuracy` (`AmmoData +0x6`, body bytes 1–2) as 260 (`04 01`), and ours
printed 0. On 3313 the next bomb, record 1, prints 300 in theirs, against
0 in ours. Every other byte of both records agrees.

The 260 is the slot's own. `Objects::add_ammo@00658b10` scans the pool for
the first `Ammo` whose `flags & 3` is clear and mallocs one only when none
is. It keeps every `Ammo` for the game. `Ammo::Ammo@0067b730` zeroes the
dword at `+0x4` once, and `Ammo::close@006791a0` clears only the `flags` byte
(`movb $0x0, 0x4(%edi)` at `6791a6`). `accuracy`'s one writer is
`Ammo::init@0067bbf0:372` (`movw %ax, 0x6(%edi)` at `67c642`). The bomb arm
leaves `0x67c289` by falling through to `0x67c293` when `[ebp − 0x30]` is
set, and its jumps out (`67c3a6`, `67c453`, `67c469`) all land past `67c642`.
`Ammo::init_crash@0067b800` writes no `+0x6` either, and
`Objects::kill_guy@00659410` takes its slot from the same pool. So a bomb's
or a crash's round carries whatever accuracy its slot's last aimed round
left, and `Ammo::hit_target@00678f90`'s `100 < accuracy` test reads that
value.

Built: `CombatState::ammo_accuracy` is each slot's last `accuracy`, as an
`i16`, 0 for a slot never filled. `Sim::add_ammo` writes it, and
`Sim::add_ammo_unaimed` (the bomb arm and the crash arm) reads it in. All
ammo ranges agree from 3310 to 3330, and **row 100 is whole**: ammo
3,312 → 3,331 of 3,331 (`SCORES[5].moved`; the killer is
`row_100_s_strategic_bomber_drops_its_slot_s_last_accuracy_on_run1721_s_ranges`).
On the second battery, row 130's ammo turns whole (4,647 → 4,731) and row
10's goes 5,924 → 5,962, first parting 5148 → 5178, where ours refuses the
line. Among the packets, run882b's and run883b's ammo turn whole (5 ranges
parted before on each; `PACKETS_SCORE` 897 → 899). Fifteen widenings
lose their bombs' `accuracy` rows and gain none. Those are chapters 35, 36, 38, 48, 132 and 134,
run265's rounds, and the information and modern pairs' word frames.

*Not established*: a slot whose last round was a crash, or a spent arrow
re-used, is modelled by the same rule, but no diff has walked one.

## 18.3 The attrition period's two `unit_masks` bits (item 4514)

**Diff-backed on run1739.** `Unit::process_attrition@005e11a0` clears
`0x400080` on entry, every thirty-second frame of the unit's phase. Its peace
and assassin arms set both (`:258`, `:290`), and the war arm's period sets
`0x80` alone (`:322`, when `UnitData::get_attrition` returns a period).
`0x400000` is the flag `Unit::process_supply@005e0560` reads before any
search, and `0x80` is the period `Unit::process_healing@005e0670` tests. The
crate held both as `Unit::attrition` and `Unit::ignores_supply` and emitted
neither. Since item 4514, `0x80` is emitted when `attrition` is non-zero and
`0x400000` with `ignores_supply` (`Sim::unit_masks_word`).

The first unit to carry them on a ranges take is who=1's `1/6` (TI 50) on row
10's run1739. It stands on who=0's ground with the two at peace, and on state
3771 it reads `0xc40088` where ours read `0x840008` (units range 467, record
6). Its period, 8 (`PEACE_ATTRITION`), already agreed.

*Not established:* the unowned-ground arm, which sets the period from
`neutral_attrition` and then reads the per-player arrays at index −1 before it
reaches either write. The emitter gives that period `0x80`.
`neutral_attrition` is zero in every shipped scenario, so no file reaches that
arm. The war arm's `0x80` rests on the reading and the unit test; no ranges
take has parted on it.

## 18.4 A falling aircraft's round (item 4523)

Diff-backed on row 10, run1739 5178. who=1's Jet Fighter `1/114` (TI 295,
air) dies on `AIR_PATROL` on 5177, and `Objects::kill_guy` lays its round
through `Ammo::init_crash@0067b800` in slot 0. Theirs prints it from 5178 as
an ordinary record: flags 2, the 99 bytes and a zero path byte. Ours refused
the whole line for any crash round, so it emitted nothing.

`init_crash` writes every word of the record except `accuracy`, which is
the slot's (§18.2). Three are its own:

- `+0x5` `rolling`: `r % 7 − 3` of its one draw. `Ammo::init:830` writes 0.
- `+0x5c`/`+0x60` `bank_dx`/`bank_dy`: the two local `Random::get(−30, 30)`,
  stored as singles. Theirs prints −8.0 and −17.0.
- `+0x64` `start_roll_angle`: when the plane's current order is of the air
  family (`67b8c6`–`67b8d3`: `STRAFE`, `AIR_PATROL`, `AIR_ATTACK_GROUND`),
  `−cvttss2si` of guy 0's `bank` (`**(unit + 0xf4)`, `GuyData +0x44`;
  `67b8ee`–`67b8fd`). On any other order it writes 0 (`67b902`).
  `Ammo::init` writes 0 too (`init:265`).

**`+0x58` is rewritten on every drift.** `Ammo::inc_time@0067d380`'s crash
arm moves the landing by the bank pair and restricts it. It then stores
`sqrtf((float)(dx² + dy²)) / total_time` again, from the figure's point.
`init_crash` computes the same quotient at birth (`67bb0d`–`67bb6a`). Ours
had only the birth's: on 5178 it printed `0x42b8749b` (92.23, from the
landing (5044, 5969)), where theirs printed `0x42ba5e0d` (93.18, from the
drifted (5036, 5952)).

Built: `combat::Crash::start_roll`, laid by `Sim::crash_round`; the ammo
emitter writes `rolling`, the bank pair and `start_roll`; and
`crash_comes_down` rewrites `graphic.dx`. Every ammo range agrees on
5176..=5200, and **row 10 is whole**: ammo 5,962 → 6,001
(`SCORES_SECOND[0].moved`). Killers:
`row_10_s_jet_fighter_shot_down_falls_as_the_ammo_line_s_record_on_run1739_s_ranges`
and `air::flak_tests::a_crash_round_rolls_off_its_bank_and_rewrites_its_dx_on_each_drift`.

**The air arm is diff-backed by chapter thirty-eight.** Its value
comparator (`golden::ammo_flag_rows`) now reads `start_roll_angle`.
run405's two Bombers, shot down on their strike (`AIR_ATTACK_GROUND`),
print −55 on 1007 and 1020, and ours computes −55. With the arm mutated to
0, the widening reads `0/6 ammo[1].start_roll_angle: ours 0 theirs −55`.
`1/114`'s bank truncates to 0, so run1739 alone could not tell the arm from
a constant.

*Not established:* `+0x58` on the frame a crash comes down short of
`total_time`. That arm writes the landing without the quotient, so the
record keeps the last drift's value. No range is read on such a frame,
because the round closes in the same `inc_time`.

## 19. The groups line, ported (item 4116)

**The line is the original's on run 1562's frame 91**: 556 of 556 ranges,
37,010 of 37,010 bytes, all 512 slots, the six in use with their one member
each, and the eight `last_group` words, with the Adler **3941922214**, the
printed `Groups`, and nothing substituted. `Sim::checksum_groups`
(`crates/sim/src/checksum/groups.rs`) emits it, and
`diff::checksum_lines::the_groups_line_is_the_original_s_range_by_range`
holds it range by range and field by field with `GROUPS_HELD_OUT` empty.
`CHECKSUM_STATE` counts it: 7 of 12 lines, 72,387 of 425,499 bytes (§5).

**The walk, in the stream's order** (`CheckSums::check_groups@00937530`,
`Group::walk_data@00708400`):

| site | range | bytes | what |
|---|---|---|---|
| `00708419` | `GroupData` `+0x4..+0x4c` | 72 | `id`..`march`, 21 fields (`GROUP_RECORD_FIELDS`), every slot `0..512` |
| `0070843a` | `list` | 2·`num` | the members' `o`; a building group's are its buildings' (`2000`+) |
| `0070844b`, `00708464` | `off_x`, `off_y` | 4·`num` each | the formation offsets |
| `0070847d`, `00708496` | `curr_x`, `curr_y` | 4·`num` each | their rotation, plain `Coord`s |
| `007084ae` | `angles` | `num` | the slots' eighth-turns |
| `00937587` | a local | 4 × 8 | `last_group[who]`, `who·64 + s` |

The member arrays are walked only for a slot whose `num` is not 0, and
`list` comes first (§7 is corrected in place).

**The values, both frames** (the stream, decoded by the type record before
any port; item 4116's journal has the tables):

- **The unused slots**: 506 on each frame. Each one's `id` is its own index,
  so the 506 raw images are all distinct. With `id` set aside, run 1562
  holds **one** image: `Groups::clear@00713f20`'s, which is `army` −1, `num`
  0, `form` −1, `stamp` 0 and every other field 0, `who` included. Run1100
  holds **two**: that image ×505, and slot 67 (player 1's), whose `stamp` is
  2559 and `who` 0. That is a group emptied by `Group::kill`, whose
  `Group::clear(-1)` stamps the frame and writes `who` 0.
- **The six in use** have the same shape on both frames. A player's first
  push takes slot 1, because `last_group` starts at slot 0. A command's
  building group takes slot 0 or 2. A scout's group has `form` 0, its
  point, `order_num`, `role` `0x40110`, `speed`/`new_speed` 34 and
  `form_num` 1.
  - Run 1562: slots 0, 1 and 2 are the human's three minted commands. Slot 0
    is the Village's `queue_up` (stamp 60), slot 1 the Scout's `move_to`
    (30) and slot 2 Citizen 1's `build` (90, `facing` 1). Slots 64, 65 and
    66 are the computer's: buildings 2005 and 2000 on frame 1 and its
    scout's explore on frame 0.
  - Run1100: slots 64–66 and 128–130 are two computer players, and slot 0
    of player 0 is never pushed.
- **`last_group`**: run 1562 holds 2, 66, 128, 192, …, 448. Run1100 holds
  0, 66, 130, 192, ….

**What the crate held before this item, and what it holds now.** The pool
(`docs/GROUPS.md` §3, §19, §29, §31) already held all six records on the
right slots, with every field the original walks. The exceptions were
`role`, which it did not hold, and the three words in `docs/GROUPS.md` §3.4
that are constant by their writers. Read from that state, the first image
parted on **two ranges**: slots 1 and 65, `role` 0 against `0x40110`. Every
other range already agreed.

- **Carried**: `GroupState::role`. This is `Group::find_role@007081f0`, run
  wherever the crate stands in for `Group::normalize`, in both arms of
  `Groups::process` (`docs/GROUPS.md` §3.4), and zeroed by
  `GroupState::emptied`. `copy_group` leaves it, so slot 2 still reads the
  0 it held when it was pushed on frame 90.
- **By a writer's constant**: `disband` 0 and `priority` 0. `who` is the
  owner, except that an emptied record that was cleared reads 0.
- **From the slot table**: `army`, which is the army's number while it
  holds the slot and is linked, and −1 otherwise. `buildings` is a building
  group's 1. `last_group` is `who·64 + s`.
- **A slot the crate holds no record on** is emitted as `Groups::clear`'s
  image.

**Made to fail.** Slot 1's `role` set back to 0 parts on slot 1's record
alone. That is the first image's parting, which slot 65 shares. Emitting
`role` derived at walk time from the current members, instead of the
carried word, parts on slot 2 alone (`0x40300`, the Citizen's role word, against 0). Of each of the
eight kinds of range (a record, the five member arrays, `angles` and a
`last_group` word), one bent byte parts on that range alone and moves the
Adler. The empty image parts on all 556.

**How it was established, and how confident.** Diff-backed: the whole
line on one frame, every field of every slot. From the type record and
the PDB's globals: the field names and widths, and `last_group` as the
eight words (`const_last_group` is `0xe85f2c`, and the map puts `groups` at
`0xe85f10`). The following rest on a reading, consistent with run1100's
frame and not diffed there (it is not a frame of ours): the cleared
record's `who` 0, `disband` and `priority` constant by their writers, and
`find_role`'s callers.

**Not established**:

- Every frame but 91.
- A group of more than one member, and so the member arrays' values other
  than 0. Every in-use slot on both frames holds one member at offset
  (0, 0).
- `role` at a normalize site the crate does not mirror. The callers this
  crate stands in for are listed in `docs/GROUPS.md` §3.4, and others
  exist (`HotKeyGroups::find_group`, `Object::find_nearby_target`,
  `Unit::do_build`, the `is_*` queries).
- A building group emptied by `Groups::process`'s prune. The original
  keeps `buildings` 1 at `num` 0, and this crate's emptied entry would emit
  0.
- `army` on a pushed slot whose previous occupant was an army.
  `copy_group` leaves the number, and this emitter writes −1 unless a
  linked army still holds the slot.
- A slot an army and a pushed entry both hold. The emitter takes the army's
  record while the army has members. ~~Once the army empties~~ **answered for
  a prune** by item 4676 (`docs/ARMY.md` §3.3): `Army::normalize`'s
  `remove_group` moves the record onto the index's own entry, replacing the
  stale one. Run1844 also covers the earlier interval between losing the
  last member and the recount. Slot 130 keeps army 1's stamp, angle
  and last-think value through that interval, then receives the new
  copy's stamp when the slot is reused. [Item 4708](journal/2026-11-25-item-4708.md)
- A frame where `get_open_slot`'s fallbacks fire.

## 20. The leaders line, held out on the long range (items 4121, 4124)

**267 of 267 ranges and 58,343 bytes agree** on run 1562's frame 91 since
item 4298, our Adler the printed 2813959641 (before it 265 and 4,515, each
walked leader's long range `[+0x8, +0x692a)` parting; the earlier counts
are items 4121's and 4187's journals). **2** leaves stay held, at their
reset on both sides: the line is not counted whole while any is
(`whole_lines`; the driver's ruling, a held leaf being substituted,
entry 131 §1), so the count stays 8 of 12. `Sim::checksum_leaders`
(`crates/sim/src/checksum/leaders.rs`) emits it, leaf by leaf
(`Sim::leader_image`, a `None` leaf being one the crate holds no value
for). `diff::checksum_lines::the_leaders_line_is_the_original_s_range_by_range`
holds it range by range and leaf by leaf. Which held-out leaves the record
prints is `docs/LEADERS.md`'s head. A leaf the crate holds stays held out
while the record diff parts it (the parked ids below). `CHECKSUM_STATE` does
not count it (§5).

| step | leaves it carried | held out after | `docs/LEADERS.md` |
|---|---|---|---|
| item 4121 | the first image | 140 | head |
| item 4124 | 40 (its journal has the census of the 140) | 100 | head |
| item 4153 | `explored` | 99 | (`docs/VISION.md` §13) |
| item 4154 | `att` | 98 | §5 |
| item 4162 | `cannon_time`, `handicap`, `multi_diff`, `misery`, `city_name`, `anti_att` | 92 | §1, §6, §12, §16 |
| item 4167 | `fort_mark`, `oil_well_mark`, `wonders_built`, `wonders_held`, `senates_built`, `forts_built`, `scholar_militia`, `dock_queued` | 84 | §13, §14 |
| item 4176 | ten of the damage path's sixteen: `buildings_razed`, `buildings_lost`, `ctw_hero_stamp`, `attrition_stamp`, `attrition_stamp3`, `give_att_disabled`, `repair_stamp`, `missiles_used`, `units_bribed`, `nukes_launched`; six held (4176a, b), on since | 74 | §2, §4, §5, §15 |
| item 4177 | `frame_battle`; the other twelve combat rates held, still out (4177a, 4177b) | 73 | §3 |
| item 4159, step T | five on transfer (`docs/DECISIONS.md` entry 128 §3; `rondata::diff::transfer`): `stable_queued`, `factory_queued`, `air_queued`, `supply_mark`, `average_kill_rate` | 68 | head |
| item 4185, step V | seven: `defeated_by`, `defeat_stamp`, `wonderwin_stamp`, `wonderwin_timer`, `lost_capital_stamp`, `lost_capital_timer`, `lost_capital_modifier`; `victory_type`, `defeat_type` held, still out (4185a); ranges and bytes unmoved | 61 | §10, §11 |
| item 4187, step VI | twelve; four of the score's twelve stay (4187a, b; c frozen); each `tech` array agrees, 265 of 267 ranges and 4,515 bytes | 49 | §17–§20 |
| item 4189 | `defeat_type`, `victory_type` (the window harness replays the human's quit) | 47 | §10.5 |
| item 4159, VII-b1 | `blacken`, `dow`, `broke_alliance` | 44 | §7 |
| VII-b2 | `tribute_stamp`, `gift_stamp`, `last_taunt`, `taunt_frame` | 40 | §8, §9 |
| the frozen scan | `score_explored`, `score_pop`, `last_spoke` | 37 | §7.5, §18.5 |
| VII-c | `made_peace`, `incoming`, `incoming_taunt`, `incoming_taunt_frame`, `tribute_sent`, `tribute_received` | 31 | §7, §8, §9 |
| VII-d | `counteroffer` | 30 | §8 |
| the residue (4187a) | `score_units`, `score_units_2`, `score_combat` | 27 | §18.5 |
| the residue, second builder | `barracks_queued`, `combat_queued`, `pop_issues` | 24 | §12.6, §14.5 |
| the residue, third builder | `attrition_stamp2` | 23 | §5.5 |
| the residue, ninth builder | the thirteen combat leaves: `units_killed`, `units_lost`, `average_death_rate`, `average_damage_rate`, `average_hit_rate`, the four `*_current_frame` and the four `*_fifteen_seconds` words (no window parts them; witnessed on the packets) | 10 | §2.5, §3.5 |
| the residue, sixteenth builder | `score` (4159r15a) | 9 | §18.5 |
| seventeenth | the three victim stamps | 6 | §4.5 |
| 4159r19 | `good_deeds` (run1628) | 5 | §7.5 |
| item 4298 | `hire_stamp`, `hire_who`, `tributes` (run1629's attack deal, walked whole) | 2 | §7.5 |

**The walk, in the stream's order** (`LeaderData::walk_data@006d6750`; §7
is corrected in place): per slot, the flag words (8). A slot with
`leader_flags & 1` adds `[+0x8, +0x692a)` (one range; 276 leaves, two 2-byte
padding runs), eight `Diplomacy` records, `pers` (96), then the masks
`tech`, `tech_at_start`, `obs_flags` and the three conquest masks (each
`bits`/`size` as one 8-byte range, then `size` bytes). Then `sites` and
`make_list` (`Array<T>`: length; with elements, size, `increment`, flags
`& 0xbf`, one range an element), `mil_trainers`, `new_rares` and
`oil_patches` (`SimpleArray<int>`: the same header, the elements as **one**
range), `prod_script` (length; with characters, the UTF-16 characters), the
three rare masks, and `LeaderDataEncrypt::walk_data@006d9900`'s 62 words. The
words go **good by good**: `bucket`, `leftover`, `resource_cap`, `over_cap`,
`resources`, `support`, `income`, `rate`, `bonus`; then `resource_cap[6]`,
`epoch[0..4]`, `ages`, `epochs`, `discovered`.

**What the crate held before this item** is item 4121's journal: our first
image, before any writer was read, built all 267 ranges, and leaf by leaf
agreed on 403 and 410, parted on 14 and 12, held no value for 210.

**Carried by a rule, each read from its writers:**

| leaves | rule |
|---|---|
| `leader_flags` | `1` seated, `2` not defeated, `4` human, `0x2000000` the ledger's `dirty` (ECONOMY), `0x800000`, `0x1000000` the score's (§25.4) |
| `leader_flags2` | `0x800` no governments, `0x1000` no patriots (`PlayerTech`); 0 on both |
| the six unseated slots | `Leaders::init` runs `Leader::init(i, -1, i)` on all eight: `leader_flags` is `0x2000000` alone, `leader_flags2` 0 |
| `dip[0..8]` | `Diplomacy::clear_all`'s image, `Leader::init`'s: `treaty` −1, the rest 0. The other writers are the `Leader::action_*` family, reached by the diplomacy command and by `Leader::diplomacy`'s offers arm, which the crate stops at a SEAM (`crates/sim/src/leaders/diplomacy.rs`) |
| the conquest arrays, `rare_conquest`'s array | `Leader::init`'s clear; the writers are `Leader::produce_building`'s wonder arm under `semaphore[2] & 2` and the scenario layer, Conquer the World's |
| the mask headers | the `BitMask<N>` constructors' `N` and `⌈N/8⌉` |
| `sites[k].reg` | a cleared site (`compute_sites`' `Site::default()`) holds the clear's 0, not our region 0 renumbered |
| `support[g]`, `bonus[g]` | 0 by every writer: `Leader::init`, `Leader::gather` (`support`), `Leader::calc_gather` (`bonus`) |
| `resource_cap[6]` | `calc_resource_caps`' seventh pass, `economy::commerce_cap_seventh` (`docs/ECONOMY.md`, "The commerce cap") |
| `num_queued` | keyed by `TypeIndex`: units at `0x32 + record`, sites (`Sim::num_sites_of`) at `0x19e + record`, a technology, a queued `DISBAND` at theirs |
| `num_buildings`, `reg_buildings` | `Sim::num_buildings_of`; finished buildings by land region (its own number) and record, `[64][129]` |
| `hero_mark`, `special_mark`, `caravan_mark` | the slot lists' marks (`UnitsState::heroes`, `specials`; `Caravans::mark`) |
| `lost_city_stamp` | `City::close`'s frame, else `Leader::init`'s −90 |
| `plunder_scale` | `Leader::init`'s `0xbf800000` (−1.0), its one writer; `Unit::plunder` and `Build::plunder` read it. Class 1 (`docs/DECISIONS.md` entry 120 §3), emitted as bits |
| `city_mine` | `city_num`: the same three stores, `Build::activate`'s founding, `City::close`'s loss, `Leader::init`'s count of a scenario's cities (item 4124) |
| `city_mark` | `Cities::init_city` raises it to the slot plus one, `close_city` and `capture_city` trim the dead top: the owner's last live record plus one |
| `cities_built` | the tally's `built` (`Build::activate`'s counted founding) plus `Setup::build_cities`' own count of the start city, which it activates uncounted |
| `units_built` | a counter: `Unit::init` adds one for a type with population, `Objects::init_unit` and `cast_create_decoy` take a squad follower's back |
| `buildings_built` | a counter: `Build::init` adds one unless restoring (`Wall::swap_team`) |
| `team_color` | the slot: `Setup::build_game`'s `Leader::init(i, tribe, i)` and `Game::init_rules_and_teams` |
| `chat_status` | `Game::init_teams`' tail: 1, then 0 on a seated slot when the game is not cooperative or the pair is on a team |
| `aggression` | `Leader::init`'s `(diplos[i] == 0)` over all eight slots, in `Sim::init_diplos`; `Leader::diplomacy` is the other writer |
| the never-reached constants | every store but the setup's is in the trigger layer or Conquer the World, or there is none: the `best_*` words, `support_stamp`, `nukes_in_flight`, `village_mine`, `ctw_hero_retreat_stamp` (−1000; `Leader::init` alone), the order counters, the goody-box techs and units, `trade_profit` (`reset_score` alone), `supported` (none), `neutral_attrition`, `take_att_disabled`, `base_rate`, `disable_building_attrition` (`ScenarioFuncSet`), `num_bonus_cards`, `num_ctw_rate_bonuses` (`ConquestGame`) |
| `cities_captured`, `cities_lost` | the tally; `Cities::capture_city`, their one store |
| `nuke_stamp`, `nukes_used` | the nukes' record; `Ammo::do_damage`, their one store |
| `dock_mark` | the docks registry's mark; `Docks::init_dock`, `close_dock` |
| `reg_forts` | forts ever active by region; `Fort::init` (item 4869) |
| the six armed-unit counters | `num_units` summed by trainer, `Leader::track_unit_type`'s rule: `0x1ab` (and `combat_units`), `0x1ac` (and `combat_units`), `0x1ae`, `0x1b0`, else an air type |

**What holds the line out** since item 4154: 98 leaves, all unheld, each on
both leaders. A leaf is out until a rule of ours carries it; a constant for a
leaf a plain game moves would hold on frame 91 and be a substitution.

- **Out by name, a mechanic of its own** (19): ~~`explored` (the fog's
  `seen2`, 19 and 22 against the seam's 900)~~ — carried by item 4153,
  `Leader::check_explore` on its own phase frames (`docs/VISION.md` §13):
  19 and 22 on both sides; `tech.ptr` (the spell types
  `0x275..0x2ab`, 46 bits, absent from `tech_at_start`); `score` and its
  eleven parts; `last_building_finished`, `last_unit_finished`;
  `high_buildings`, `territory_high`, `reg_terr`; `anti_att` (class 3).
- **Reached and unheld**, each with the writers a plain game reaches and so
  what carrying it takes (80):
  - `city_name`: `City::generate_name`'s counter, shared by leaders of one
    tribe (the one holding the most takes the increment); a per-tribe count
    kept at each naming.
  - the kill, loss and raze counters (4): `Object::take_damage`,
    `Object::do_damage`, `cast_sabotage`, `cast_counterintel`.
  - the combat rates (13): the `*_current_frame` words from
    `Leader::inc_*_event`, folded by `Leader::process_event_frame` into the
    fifteen-second words and averages, and `frame_battle`.
  - the victim stamps (4): `attack_stamp`, `raid_stamp`, `ally_stamp`,
    `ctw_hero_stamp`, `Object::do_damage` (and `attack_stamp` in
    `Leader::plan_strategy` and `end_process`).
  - ~~attrition (5)~~: all carried (items 4154, 4176; `attrition_stamp2`
    by item 4159's third residue; `docs/LEADERS.md` §5).
  - the diplomacy actions (~~15~~ ~~12~~ ~~10~~ ~~9~~ ~~6~~ ~~5~~ 2): ~~`dow`, `blacken`, `broke_alliance`,~~
    carried by item 4159's VII-b1; ~~`made_peace`,~~ ~~`tributes`,~~ ~~`tribute_sent`, `tribute_received`,~~
    carried by VII-c; ~~`tribute_stamp`, `gift_stamp`,~~ carried by VII-b2; ~~`hire_stamp`, `hire_who`,~~
    `tributes` with them carried by item 4298 (run1629's attack deal, `docs/LEADERS.md` §7.5); `good_deeds`,
    ~~`last_spoke`~~ (frozen), ~~`counteroffer`~~ (VII-d, run1575's 1052), `tribute_demanded`: the `action_*` family,
    `consider_tribute` and `Leader::diplomacy`'s arms the crate stops at a
    SEAM.
  - the taunts (~~6~~ ~~4~~ ~~1~~ 0): `receive_taunt`, `process_taunt`, `end_process`;
    two carried by VII-b2, the ring's three by VII-c (run1575's packet at
    1090, no staged decision before it); `incoming_taunt_who` by 4313
    (run1645).
  - the end of a game (6): `victory_type`, `defeat_type`, ~~`defeat_stamp`,
    `defeated_by`~~ (`Leader::victory`, `defeat`, `defeat_by`),
    ~~`wonderwin_stamp` (`Leader::process`), `wonderwin_timer`
    (`GameDaemon::process_victory`)~~ — four carried by item 4185
    (`sim::leaders::endgame`).
  - ~~the lost capital (3): `Leader::lost_capital`, `recapture_capital`,
    `Build::activate`, `Leader::process`; the tally's `lost_capital_frame`
    is a partial copy of the stamp~~ — carried by item 4185
    (`sim::leaders::capital`); the tally's copy is gone.
  - `misery` (`calc_misery`, `calc_pop_cap`, `gain_tech`) and `pop_issues`
    (`Leader::process`, `Build::do_queue`, `Unit::process`); both carried.
  - the slot marks and build counters (7): `fort_mark`, `oil_well_mark`,
    `supply_mark` (their registries' `init_*`/`close_*`), `forts_built`
    (`Fort::init`), `wonders_built`, `senates_built` (`Build::activate`),
    `wonders_held` (`Wonders::init_wonder`).
  - the six `*_queued`: `Leader::track_queued`, each with its own zero floor,
    and `Unit::process`; not a sum of `num_queued`. All six carried.
  - `scholar_militia`: `track_unit_type`'s arm for a militia whose unit
    came from a Scholar (the unit's `+0x54`).
  - `repair_stamp` (`Unit::do_repair`), `units_bribed` (`cast_bribe`),
    `missiles_used` (`Ammo::do_damage`), `nukes_launched` (`Unit::come_out`).
  - `cannon_time`, `handicap`, `multi_diff`: below `+0x200`, where a
    register-relative store in a `Leader` method cannot be told from another
    record's; unread. `cannon_time` is `Leader::init`'s lobby table row and
    `TurnControl::start_cannon_time`'s; `multi_diff` is `Leader::set_diff`'s.

**Made to fail.** With the cleared-site rule dropped, 22 ranges part (the 18
empty sites). One bent byte of each of the 29 kinds of agreeing range parts on
that range alone and moves the Adler. A bent `tribe` adds `tribe` to the
held-out list, and so does one leaf of each kind item 4124 carried: a
counter, a slot mark, a setup rule, a never-reached constant, a held leaf and
`aggression` (`LEADERS_BENT`). The empty image parts on all 267.

**How it was established, and how confident.**

- Diff-backed: the whole line's shape on one frame (267 ranges, every
  length), and every leaf the crate holds, leaf by leaf. The 263 agreeing
  ranges are agreeing values, not structure only.
- On a reading: the setup images, read whole in `Leader::init`,
  `Leaders::init`, `Leaders::clear` and `Diplomacy::clear_all`. Since item
  4124 every pile-2 leaf's stores are listed from the executable's listing
  (`0xe3a390 + offset` by an index, and `0x<offset>(%reg)` in the `Leader`
  classes) and from the export (`field_0x<offset>`, `->name`); the
  never-reached verdicts also from every register-relative store at the
  offset in any function. Read whole: the stores of pile 1's eight,
  `aggression`'s, `track_unit_type`, `track_queued`, `Game::init_teams`'
  tail and `Setup::build_cities`. The reached-and-unheld families rest on
  the listing's store sites, not each function read whole.
- Consistent with run1100's three leaders, not diffed there: the constant
  leaves, the tails' headers, and `resource_cap[6] = resource_cap[0]`.

**Not established**:

- ~~Every frame but 91.~~ The line is compared on 107 packets since item
  4188 (§23.4): the long range parts on every one. ~~No held-out leaf but
  `tech.ptr` has a value to compare.~~ Since item 4187 every leaf of §17–§20
  has one; the `tech` arrays agree on all 226 walked leaders, and the
  leaders line's parted ranges fell by two a packet (three on the melees').
- A leader the crate seats from a dump.
- ~~`mil_trainers`' elements and a `SimpleArray<int>`'s `size` past ten.~~
  Both corrected on the packets (§23.4): the elements are the trainers'
  object numbers, and the size ~~grows by ten~~ doubles (4533).
- `sites[k].reg` for a kept site at cell `(0, 0)`.
- `leader_flags` bits `0x10` and `0x80000` (run1100's computers), and every
  `leader_flags2` bit but the two.
- `bonus_cap[6]`, which is 0 here and not held.
- `anti_att` and `plunder_scale` on a frame where a writer's term holds.
- Item 4124's carried leaves on a frame where they move: every frame-91
  value is a setup value or a count of the start, so a capture, a razed or
  cancelled building, a squad, a decoy, a dead city's slot, a nuke, a fort,
  a dock, an armed or air unit or a declaration has not been seen by the
  diff. `chat_status` in a cooperative game or after a chat-set command,
  and `aggression` after `Leader::diplomacy` has stored over it.
- A store to a leaf by pointer arithmetic that names neither the field nor
  the leaders array: the never-reached verdicts rest on its absence.

## 21. The world line, held out by section (items 4131, 4136)

**Whole since item 4150: all 7,994 ranges and 294,769 bytes agree** on run
1562's frame 91, every section, and ours sums to the printed `World`
3643872705 (4,344 and 277,769 in fourteen sections at item 4148; 743 and
198,569 in twelve at item 4147, 742 and 198,449 in eleven at item 4136, 741
and 83,249 in ten at item 4131). `Sim::world_image`
(`crates/sim/src/checksum/world.rs`) emits the line as leaves, a `None` leaf
being one the crate holds no value for; `Sim::checksum_world` is its bytes.
`diff::checksum_lines::world::the_world_line_is_the_original_s_by_section`
matches each range by section, field and record, tallies every leaf element,
pins the sections in `WORLD` and the fields left in `WORLD_HELD_OUT`, and
asserts a whole section's Adler against the record's printed line.
`CHECKSUM_STATE` counts it since item 4150: 8 of 12 lines, 367,156 of
425,499 bytes (§5). Ours summed to 1150679858 at item 4148.

Both outputs use one section traversal. The byte output packs each cell's
16 scalar fields directly at their declared widths and does the same for
the collision-block presence and header words (4373). A missing scalar
contributes a zero value at its declared width. The detailed output
retains its missing-field marker. Every held packet checks range
count, record, field, order and bytes against the detailed output before
comparison with its original stream.

**The record prints a sum per section.** Record 3201's sixteen `World`
lines are frame 91's sections 0 to 14 and the whole: cut by call site and
walk order, each section's Adler over the stream is its printed line, all
fifteen (item 4131's journal has the table). Record 3202, the next frame,
differs in section 9 alone; ours, ticked one frame on, prints all fifteen
and the whole, 2695435849 (item 4150,
`the_collision_blocks_are_the_original_s_on_the_next_frame`). So a section
is a score of its own.

**By section** (the stream's ranges and bytes; ours agreeing):

| section | stream | agreeing | what holds it out |
|---|---|---|---|
| 1 `xs`, `ys` | 1; 8 | **whole** | |
| 2 the start arrays | 20; 124 | **whole** | |
| 3 `oil_x`, `oil_y` | 2; 8 | **whole** | |
| 4 `size`..`seed` | 1; 120 | **whole** | |
| 5 the cells | 3,600; 75,600 | **whole** | |
| 6 masks and the fog planes | 4; 158,400 | **whole** | |
| 7 `wcoord_seen` | 1; 3,600 | **whole** | |
| 8 `danger[0..8]` | 8; 28,800 | **whole** | |
| 9 the collision blocks | 3,650; 17,000 | **whole** | |
| 10–12 the half-land lists | 706; 11,105 | **whole** | |
| 13 `nuke_hits` | 1; 4 | **whole** | |

Sections 0 and 14 walk nothing and print 1. **The fog's three planes agree
on all 43,200 bytes** (`seen` 459 non-zero, `seen2` 702, `seen3` 89) by the
vision the crate already runs (`docs/VISION.md`), and since item 4148 the
two cell words written beside them (`docs/VISION.md` §12).

**What the crate held before this item.** The first image, before any
writer was read, agreed on section 1, the cells' 13 fields `flags`, `land`,
`region`, `region2`, `down`, `down_who`, `val`, `goods`, `who`, `who2`,
`blocked`, `bad`, `solid` on all 3,600 cells, `land_sub` on 3,592, the masks
on 57,469 of 57,600, the three fog planes, the two seated danger rows, and
the header's 18 fields the crate derives (the extents from `xs`, `ys`;
`sea_map`; the six territory limits; `land_size`). The table is item 4131's
journal.

**Carried by a rule, each read from its writers:**

| field | rule |
|---|---|
| `light` | `WData::WData` and `World::wipe` write 0. The export's `->light` names no other store; of the image's 29 byte stores at `+0xe` none other is to a cell, and no wider store covers `+0xe` in the `idx·0x1c` form. 0 on every cell of both frames; it agreed by default before it was read |
| `danger` rows 2–7 | `World::init`'s zeroed allocation: `GameDaemon::calc_danger` clears and fills a row only for a leader with `leader_flags & 2`, and an unseated slot holds `0x2000000` alone (§20). Run1100's rows 3–7 are zero too |
| `oil_x`, `oil_y` | their zero count: `World::init` and `World::close` empty them, and neither the export nor the listing holds a store that appends |
| `nuke_hits` | ~~its zero count: … nothing appends~~ (item 5063): `TerrainOut::terraform_for_nuke@00869ca0`, `Nuke::add_nuke`'s tail, appends each crater tile as `x + 4·xs·y`; it reaches the list as `Terrain +0x4bd4` (`TerrainData` sits at `Terrain +0x40`), which is why a grep for `+0x4b94` found no appender. `TerrainOut::close` empties it, `TerrainOut::rebuild_nuke_craters` (a restore's) reads it. Diff-backed by run2050: 15 tiles on row 97's 4519, 0 ranges over 4515 to 4769 (`docs/PRODUCTION.md`, "The nuke") |
| the start arrays | `World::record` (`crates/sim/src/world.rs`): the composed chain's `MapGrid::starts` as it leaves them. The writers are map generation's (`World::add_starting_location`, `Map::place_start_in_region`) and `World::init`, `close` and `wipe`'s empties |
| the half-land lists | `World::record`: `Terrain::init`'s lists at `Terrain.cpp` 720, unchanged to 894 by the setup trace's parts 10–12. `Terrain::mark_halfwater`, the one appender, is reached only from `check_and_set_halfland` (and the scenario editor); `TerrainOut::close` empties. Diff-backed through frame 91 |
| `map`, `seed` | `World::record`: the lobby's style (14) and `world->seed`, `Setup::build_game`'s re-seed (7,236 on both frames) |
| `land_sub` | `Terrain::object_placed` from `Wall::start` (`docs/MAPGEN.md` §35, item 4136): each `BASELAND` cell of the footprint's cells takes the tileset's `weatherbase` (2), `verify_land` after. 3,600 of 3,600; the 8 that parted were ours 3 or 1 under the bases |
| the masks' `0x4` | `Wall::mark_behind_tiles` at `Wall::start`'s end, cleared by `Wall::close` and given back by `refresh_nearby_tiles` (`docs/MAPGEN.md` §35): the footprint slid back 1 to `BEHIND_HEIGHT` tiles lends its top row and left column. 57,600 of 57,600; the 131 that parted were ours without it. Run1100's 332 by its own builds |
| `forest_size`, `mountain_size`, `rock_size`, `total_oil`, `goodies`, `land_resources`, `sea_resources` | `World::analyze_map` at the setup's step 8 (`docs/MAPGEN.md` §36, item 4147): every cell's flags, a non-`HALFLAND` `SANDY` or `OCEAN` cell the sea's, and the centre tile's `mask & 3 == 2`. 189, 213, 16, 8, 22, 9, 12; the same counts on eighteen maps' start dumps |
| `player_reg`, `resource_reg` | the same function's regions 1 to 63: a leader's city, else at least `scale_by_area(60)` cells (44). 1 and 0 |
| `total_metal` | the same function's `MountainsData::total_gather_size`: each placed range's rung by its template's tile count. 79 over 13 ranges; run38's 67 over 18 |
| `was_seen` | every `seen2` write's cell half (`docs/VISION.md` §12, item 4148): `set_seen`, `set_seen2`, `Wall::start`, `update_seen_ally` or the bit into the cell holding the fog cell; `WData::WData` and `World::wipe` zero it. 3,600 of 3,600; theirs the OR of `seen2` over the cell's fog cells on both frames |
| `wcoord_seen` | every `seen` write's cell half: `set_seen` and `set_seen2`'s `param_4 == 0` arm; `World::clear_seen` zeroes it with `seen`. 3,600 of 3,600; theirs the OR of `seen` on both frames |
| the collision blocks | `docs/COLLISION.md` §26 (item 4150): a set into a cell with no block allocates one (`new_coll_block` from `add_to_world`, `Guy::process`, `move_unit`'s set pass); `GameDaemon::process_coll_blocks` frees each empty block among the next `max(5, xs / 4)` cells once a frame. The head is the constructor's (768, 96), the body the grid's bits. 25 blocks on frame 91, 13 empty and all past the cursor's 1,365; 23 on frame 92 |

**Made to fail.** One element of each of eleven kinds of carried field
(a start array's element and its size, an oil count, `map`, `seed`, a cell's
`light`, an unseated danger word, a half-land coordinate, a type, a list's
size, `nuke_hits`' count), item 4136's cell `land_sub` and tile mask
(with tile 19175's `0x4` cleared), item 4147's `goodies` and item 4148's
two fog words, and item 4150's presence, head `size` and body bit, bent,
returns that field to the list with a count of one; one more sweep on a
copy frees 1,377 and 1,378 early, and a bit set and cleared in cell 0
leaves a block the stream lacks. `analyze_map`'s input bent on
a copy and the function run again: a forest bit returns `forest_size` (and
the cell's `flags`), no seated leader `player_reg` and `resource_reg`, the
last range dropped `total_metal` alone.

**What holds the line out**: nothing (`WORLD_HELD_OUT` empty since item
4150; 4 fields at item 4148, 6 at item 4147, 16 at item 4136, 18 at item
4131).

**How it was established, and how confident.** Diff-backed: the section
sums against the record; the whole line's shape on frame 91 (7,994 ranges,
every length); every leaf the crate holds, element by element. On a reading:
the writers named in the carried table, found by the export's `->name` and
`field_0x134 + k + idx·0x1c`, and by the listing's register-relative stores
at the offset (and every store covering it), attributed by the decompile
index; `light`, the oil arrays, `nuke_hits` and the unseated danger rows
take their verdicts from those nets. Item 4136's two rules are diff-backed
on frame 91; the close's clear and refresh rest on the reading
(`docs/MAPGEN.md` §35). Consistent with run1100's frame
(`light` 0, rows 3–7 zero, `seed` 7,236, oil empty, the fog words the
planes' ORs), not diffed there;
its section 4 is another map's (`player_reg` 1, `resource_reg` 0, 229, 195,
33, 77, 12, 29, 12, 17), whose cells the frame's packet was not read for.
Item 4147's tallies are diff-backed on frame 91 and their seven cell
counts and `total_metal` on the start dumps (`docs/MAPGEN.md` §36); the
two region counts beyond Great Lakes rest on the reading.

**Not established**:

- Every frame but 91 (and 92's sums), and a game the crate builds from a dump (no
  `World::record`, so sections 2, 4's `map`, `seed` and ten tallies, and
  10–12 unheld).
- A dump-built game's mid-game ground: it holds no tileset, so
  `object_placed` writes nothing there (run1559b's 31 cells, parked
  4129b); the behind bit's clear and refresh on a frame that razes a
  building.
- The fog on a game with allies (`update_all_seen`'s frame-0 arm writes
  `seen2` without `was_seen`), and on a grid installed from a dump.
- The blocks on a restored game, a dump-built one, and the one-block
  form's null return (`docs/COLLISION.md` §26).
- ~~`nuke_hits` after a nuke: the appender was not found, and a nuke's
  terraform was not read.~~ Read and built by item 5063 (the table above;
  `docs/PRODUCTION.md`, "The nuke").
- A store to a `WorldData` field by a pointer the nets do not name.

## 22. Coverage: the walks the whole lines diff (item 4170)

The census credits a function as ported when a coverage section's
diff-backed span cites it (`tools/census.py`'s `doc_backed`, `docs/RUBRIC.md`
§0), and until this section the checksum track's walks had none: the
lines §11 to §21 hold byte for byte counted open. The list below is every
walker the instrument's stream names on a line whose every range agrees
on run 1562's packet (record 3201, frame 91), the `owner` column of
`stream-3201.tsv`, each resolved to its entry by the call site the
stream prints (`INDEX.tsv`; every one agrees with the owner's name).
~~The leaders line is held out (§20) and is not here~~ — item 4392 released
its last held leaf, `tribute_demanded`, and the line joined the table; the
walls, ammo and deaths lines are empty on this frame and are not here.

**Diff-backed** (`rondata::diff::checksum_lines`, each line's test range
by range, its pinned outcome's parted count 0; the world line's by
section, `WORLD` every section agreeing and `WORLD_HELD_OUT` empty).
`the_coverage_section_is_the_whole_lines_walkers` reads this table: its
lines are the lines whose pins say whole, and with the stream on the
machine each line's walkers are the stream's owners.

| line | the test | walkers (ranges on frame 91) |
|---|---|---|
| items | `the_items_line_is_the_original_s_range_by_range` | `CheckSums::check_items@00937790` (22), `SubObject::walk_data@006621d0` (66), `SubObject::must_walk@006623a0` (22) |
| cities | `the_cities_line_is_the_original_s_range_by_range` | `CheckSums::check_cities@00937600` (4), `Array<CaravanLink>::walk_data@00489040` (2) |
| goods | `the_goods_line_is_the_original_s_range_by_range` | `CheckSums::check_goods@00937710` (36), `SubObject::walk_data@006621d0` (108), `SubObject::must_walk@006623a0` (36) |
| builds | `the_builds_line_is_the_original_s_range_by_range` | `BuildData::walk_data@0062f270` (90), `SubObject::walk_data@006621d0` (45), `Object::must_walk@00647930` (30), `Object::walk_data@00647830` (30), `WallData::walk_data@00642510` (30), `BuildQueue::walk_data@006305f0` (115), `Array<TCoordData>::walk_data@00471c30` (164), `PtrLinkListAbstract<GatherPoint,unsigned_char>::walk_data@004708a0` (15) |
| guys | `the_guys_line_is_the_original_s_range_by_range` | `PtrArray<Guy>::walk_data@0046df30` (314), `GuyData::walk_data@005e0210` (54) |
| units | `the_units_line_is_the_original_s_range_by_range` | `SubObject::walk_data@006621d0` (156), `Unit::must_walk@0060d040` (104), `Object::walk_data@00647830` (104), `Unit::walk_data@0060cf40` (104), `Stack<PathData>::walk_data@0046d8b0` (56), `OrderList::walk_data@00730270` (78), `AttackToOrder::walk_data@00482e70` (6), `PtrArray<Guy>::walk_data@0046df30` (314), `GuyData::walk_data@005e0210` (54), `TargetOrder::walk_data@0047f220` (4), `GatherOrder::walk_data@00486e60` (24), `AnimalData::walk_data@005d7ea0` (80) |
| groups | `the_groups_line_is_the_original_s_range_by_range` | `Group::walk_data@00708400` (548), `CheckSums::check_groups@00937530` (8) |
| leaders | `the_leaders_line_is_the_original_s_range_by_range` | `LeaderData::walk_data@006d6750` (64), `LeaderDataEncrypt::walk_data@006d9900` (124), `Array<Site>::walk_data@0047cee0` (28), `Array<MakeObject>::walk_data@0047d440` (30), `SimpleArray<int>::walk_data@00473120` (18), `String::walk_data@00a1b2d0` (3) |
| world | `the_world_line_is_the_original_s_by_section` | `World::walk_data@006b5cf0` (7265), `SimpleArray<WCoord>::walk_data@0047c660` (22), `Array<WCoordData>::walk_data@00478990` (696), `SimpleArray<int>::walk_data@00473120` (11) |

**Not established**: ~~every frame but 91 of one game~~ — item 4188
compares every line on 107 packets (§23), and no line is whole on any of
them but the minted packet, so this table still rests on frame 91. A
walker's arms that state
on frame 91 does not reach are a reading: an order type the packet's
units do not carry (only `AttackToOrder`, `TargetOrder` and `GatherOrder`
walk here), a wall's own walk (no wall stands), a building's arms past
the fifteen. Every other `walk_data` the territory holds — the save
walks of state these lines do not print — stays open under the
checksum track's name.

## 23. Step P: the twelve lines on every packet on disk (item 4188)

Item 4188, step P of the leaders chain (`docs/DECISIONS.md` entry 129 §5).
Until this section the twelve state lines were compared on one frame,
run 1562's 91, where most leaves are zero and three lines are empty. Now
**107 of the 108 packets under `~/ron-golden`** are compared, each on its
own game's frame, range by range
(`rondata::diff::checksum_lines::packets`). No capture was taken.

## 23.1 The census

Each packet is wired to its game and frame by its run's `receipt.json`
(map, lobby profile, AI tribe, seats) and `rontrace.cmd` (the staged
script), and its logger frame by the instrument's own values file. The
journal (`docs/journal/2026-11-12-item-4188.md`) has the table.

| held by | packets | games | the walk |
|---|---|---|---|
| a word on the scoreboard | 87 | 59 late-age pairs and battery words | `third::stand_up_from`, the frame zero `walk_from` ticks |
| a golden chapter | 7 | chapters 64, 65, 75, 94, 95, 100 | ~~`golden::walk_script_to`, the chapter's own walk with its script~~ the lobby's built start with the script staged (`golden::walk_script_built_to`, item 4891, §23.16); ~~chapter 65 dump-seated and named (`SEATED_CHAPTERS`)~~ every one, chapter 65 since item 4897 |
| a melee | 12 | the gunpowder, classical, information, sea and airbase melees | ~~the word's stand-up inside the melee's staged script (`seat_walk`'s)~~ the lobby's built start with the script staged (item 4885, §23.16) |
| the minted walk | 1 | run 1562's frame 91 | `ours_at_packet`, the frame-91 pair's own |
| **not held** | 1 | run1100 | run1090's lobby with `100 ally 1` and `5404 explore all`; no word walks it |

A packet is held when its game's word is whole to a length that reaches
the packet's frame. Every chapter and melee packet's `rontrace.cmd` is its
script up to the packet's frame (run839's and run938b's carry lines past
it). `every_packet_is_wired_to_its_game_or_named` holds the table against
the disk: each run once, each frame inside its walk's length, the packets
on disk exactly these, each values file naming the table's frame.

## 23.2 The instrument on 108 packets

`tools/recomp/checksum.py --stream --values` ran on all 108, 10 to 13 s
each, every one exiting 0 with its own Adler equal to the original's on
all fifteen lines. The streams stay outside git
(`~/ron-data/lab-experiments/2026-11-12-item-4188/<run>/`, `RON_PACKETS_DIR`).
Only run1100 and run 1562 hold a printed windowed record at their frame,
and both were reproduced at item 4060 and 4088 (§3). For the other 106 the
instrument's two proofs stand in for a print.

## 23.3 The boundary

**The hypothesis holds: a packet at logger frame `n` is our walk with
`sim.frame == n`**, on a word's stand-up as on the minted walk. On run1161
(logger frame 4) frame 4 agrees on four of nine counted lines, with 535
units ranges and 13 builds ranges parting. Frame 3 agrees on three, with
2,772 and 53 parting, and frame 5 on four, with 2,765 and 15.
`a_packet_s_comparison_can_part` pins it: frames 3 and 5 are not the
packet's outcome and agree on no more lines.

## 23.4 What agrees

**147 of 1,058 counted lines agree on the 107 packets.** A line is counted
when either side walks a range of it (entry 120 §2). By line:

| line | agree / counted | the first parting, mostly |
|---|---|---|
| units | 1 / 107 | the first unit's `flags`, ours `0x41` theirs `0x49` (87) |
| builds | 1 / 107 | `myhits..launch_frames`, a chain word ours 2000 theirs −1 (84) |
| walls | 0 / 0 | no packet walks a wall |
| ammo | 0 / 56 | no emitter: the crate does not emit the line |
| deaths | 0 / 39 | no emitter |
| groups | 31 / 107 | a group record's word ours 0 theirs −1 (62) |
| guys | 1 / 107 | a guy's range (94) |
| leaders | 0 / 107 | the flag words (79); the long range parts everywhere (§20) |
| cities | 26 / 107 | `city..ter` (81) |
| items | 11 / 107 | `ever_seen`, ours 2 theirs 0 (83) |
| goods | 75 / 107 | `ever_seen` (32) |
| world | 1 / 107 | `start_x.num` ours 0 theirs 2 or 3 (~~106 of 106~~ 65 off the minted walk since item 4205, §23.7) |

By walk: the minted packet 8 of 9 (frame 91's own pins); the chapters 28 of
68, their groups, cities, items and goods agreeing on all seven; the melees
23 of 127; the words 88 of 854. **The words' and the melees' starts are
seated from a dump, not built from the lobby** (`docs/START.md`), and the
lines carry what a dump does not print: the world line's start arrays
(`start_x.num` 0), every item's `ever_seen`. The unit and guy lines part
past the draw stream's lockstep, which the words score: a word is the draw
stream, not the state.

**The leaders line, leaf by leaf, on the 226 walked leaders.** Every leaf
of `LEADERS_HELD_OUT` is unheld (the crate holds no value) except
`tech.ptr`, which parts on all 226. So **no held leaf is released by entry
129 §5**: the unprinted ones need a value first (item 4187). Two leaves
outside the list were wrong on the line, and are corrected here, each
with its value diff:

- `mil_trainers.elements` emitted our building handle. The original's
  `SimpleArray<int>` holds the building's object number. On run1359's
  who 1 (frame 5619) ours read 25, 20, 24, 19, … and theirs 2018, 2013,
  2017, 2012, …. It now agrees on all 97 walked leaders that hold one.
- A `SimpleArray<int>`'s `size` is its capacity, which ~~grows by ten~~
  doubles from ten (item 4533's journal). Ours
  emitted `max(10, length)`; on run1359's who 1, 12 trainers, ours 12 and
  theirs 20. It now agrees on all 226 for `mil_trainers`, `new_rares` and
  `oil_patches`. A removal keeps the capacity (`Leader::oil_patches_size`,
  `mil_trainers_size`; run1752's who 1 on 3583, 12 patches to 10, `size`
  20; item 4512).

Item 4187 gave §17–§20's leaves their values: eight unprinted leaves
agree on all 226 and leave the list by entry 129 §5 (`PACKET_RELEASED`,
`docs/LEADERS.md` §18.5, §19), the `tech` arrays agree on all 226 (each
packet's leaders line parts on two fewer ranges, three on a melee's), and
`score`, `score_units`, `score_units_2` and `score_combat` part on 3 to 10
leaders and stay held.

The leaves that still part outside the list are pinned per packet
(`PACKET_LEAF_PARTINGS`), 106 packets. They are findings
(the journal's 4188a–4188d):

| leaf | slots parting of 226 | value diff |
|---|---|---|
| `cities_built` | ~~224~~ 142 (§23.7) | run1496's who 0 (frame 1539), ours 0 theirs 1: off the minted walk ours is one short on every dump-seated walk |
| `aggression` | ~~216~~ 134 (§23.7) | run1496's who 0, ours all 0, theirs 1 on every other slot |
| `flags.leader_flags` | 171 of 856 flag words | run1496's who 0, ours 7 theirs 917511 (`0xe0007`) |
| `resources_controlled` | ~~79~~ 0 (item 4324, §25.4) | run1359's who 1, ours 0 theirs 6: the census wrote 0 where `plan_strategy` counts `rare` |
| `reg_unpack_merch` | ~~49~~ 0 (item 4328, §25.4) | run1359's who 1, region 1 ours 7 theirs 6: the census counted a packed merchant |
| `oil_patches.elements` | 10 | run854's who 0, ours 1, 2, 8, 15 theirs 8, 2, 1, 15 |
| the `encrypt` buckets, `reg_gatherers`, `diplos`, `num_units`, `explored`, `gather_stamp`, `active`, `escrow`, `collected` | 1 to 10 each | the game's own state parting (run1359's who 1 `bucket[0]` ours 5714 theirs 5930) |

## 23.5 The score

The queue's clause is `PACKETS_SCORE`, `(packets compared, lines agreeing,
lines counted)` over `PINNED`, pinned as found first as a regression gate,
not a target: `Checksum: packets 107 of 108 · lines 147 of 1,058`.
`the_packets_score_is_the_pins` holds the sum and a pin for every held
packet. Each game's test (`<word>_packets`, `chapter<N>_packets`,
`<melee>_packets`, `minted_packet`) holds each of its packets' twelve
`(the stream's ranges, ours, ranges parted)` and its leaves parting
outside the list.

**Made to fail.** The goods line emptied on our side turned
`chapter64_packets`, `minted_packet`, `spanish_word_packets` and
`russian_modern_pair_packets` red, each on the goods line alone
(`(180, 0, 180)` against `(180, 180, 0)` on chapter 64). A run renamed in
`NOT_HELD` turned the census red. One bent byte of the items line parts on
that range alone, and run1165's later stream against our frame 4 agrees
on fewer lines (`a_packet_s_comparison_can_part`). The walks take 80 s
for all 74 game tests together.

**Reading a packet failure (4371).** The first range in walk order is
reported with its record, field, zero-based byte offset within that range
and one value from each side. `end` means a present range ends at that
offset. `absent` means the range itself is missing. Both still count as
differences against a present byte, and an empty range differs from a
missing range. A record number of −1 can denote an unnamed record or a
range available only in the original. The walk counts every differing
range. The recorded-frame checks decode the full first pair of byte
strings for their existing field-value assertions. **A red row's `left:`
is the pin and its `right:` the walk** (item 4422). Item 4419 read them
the other way round and took out a write that turned 32 groups lines and
grew none. A move is judged from `RON_PACKETS_PRINT`'s `PIN` lines, which
`tools/repin_packets.py` sorts into turned, shrunk and grown.

## 23.6 How it was established, and what it has not established

- Diff-backed: all of it. Every number above is a range-by-range
  comparison against the original's walk on its own memory.
- The games are identified by their lobby and script, not by a value. The
  agreeing lines (goods on 75 packets, groups on 31) say the packet is
  that game. A packet whose game differed from its word's capture would
  read like a walk far out of step, and no test tells the two apart.
- Not established: run1100 (no word walks its lobby); the walls line (no
  packet walks a wall); the ammo and deaths lines (no emitter); every
  line's agreement on a lobby-built start past frame 91 (~~only the minted
  packet is one~~ 41 more since item 4205, §23.7); `leader_flags & 0x10`
  on the random-nation seats (§23.8, parked 4400a); which of the
  dump-seated parts are the seat's and which the walk's (4188a; §23.7
  answers it for the 41); a `SimpleArray<int>` that has shrunk.

## 23.7 Step S: the words' packets from the lobby's built start (item 4205)

Item 4205, step S of the leaders chain (`docs/DECISIONS.md` entry 131 §3,
parked 4188a). Each word's game is stood up from its lobby's built start
(`third::stand_up_built`: the long capture's `GAMEINFO` and player rows
through `from_lobby` and `built_from_lobby`, `docs/START.md` §7, no dump
installed and no correction), ticked to each packet's frame with every
frame's draw count held against the long trace. **30 of the 59 words, 41
of their 87 packets, hold the draw stream to every packet from the built
start**: every Great Sahara word (20, 26 packets) and ten Great Lakes
words (15 packets). Those walk
from it now (`packets::walk_packets_built`; `hold` asserts the lockstep).
The other 29 words, 46 packets, part before their first packet and stay
dump-seated (`packets::SEATED_WORDS`), in two clusters:

- ~~**4205a, every East Indies word (24, 38 packets)**: the count parts on
  frame 2, ours `Guy::set_anim+0x97a < Guy::inc_time+0x271` at draw 0,
  theirs `Farms::inc_time+0x1ae` (run1149's game, ours 7 draws theirs 4).~~
  Closed by item 4208: the built start's whales had no piece. Below.
- ~~**4205b, the Great Lakes Modern and Information words (5, 8 packets)**:
  the count parts on frame 0, `Unit::think_scout+0x64c` against `+0x436`
  at draw 36 or 37, the fog's sign (`docs/START.md` §7.2). On run1429's
  game four fog cells differ, the first `world.fog[5981]` built 0 dump 2.~~
  Closed by item 4210: a starting citizen's step lit no disc
  (`docs/START.md` §7.2). **59 of 59 words, 87 of 87 packets, walk from
  the built start**; no line turns, and world parting drops to 1–10 a
  packet (run1441 5,229 → 9).

**4205a's cause (item 4208): the whales' piece.** The three draws are
three whales' clocks wrapping: run1149's `8/8`, `8/10` and `8/13`
(`TypeIndex` `0x19c`, `HERDWHALES`, gaia's owner 8). On frame 0 each
idles (`Animal::do_idle`) and its roll gives a variant, `IDLE1` or
`IDLE2`. The whale's packet names one slot, `CHAR_DEFAULT` (*Whale
Idle3*, 387 frames). `set_anim` therefore drops the variant to the
default, and the clock runs 387 frames. The dump's frame-0 clocks say
this: anim 0, end 387 on all three. Ours dropped nothing. The drop is
gated on the guy having a piece, and a built start's gaia figure had
none (`gpiece` −1), because `Sim::piece_of` read gaia's pieces from the
dump alone. So ours kept `IDLE1` at the missing slot's 3 frames and
wrapped on frame 2. The piece is not a runtime pointer.
`GraphicPieces::get_unit_gpiece@0090c030`'s gaia arm gives
`first_bird_piece + 3·(type − 0x192) + v`. `v` starts at `(seed + o) % 3`
and walks **down** while the piece does not load. The install ships
`HERDWHALES-TYPE0` alone, so every whale is 60075, the piece the start
dump prints for all of run1148's whales. `Sim::gaia_piece` derives it
from the install's shipped variants (`artdata::GaiaVariants`). It stands
wherever a dump names no piece, and the checksum emitter's `gpiece` reads
it too. The frame-zero `anim` differences of four whales (`8/4`, `8/5`,
`8/11`, `8/13`) were the creation roll's variants, kept for the same
reason, and they go with it. `9/4`'s remains (below). Built, run1149's
game holds the draw stream for 5,841 of 5,841 frames, where it parted
on frame 2. All 24 East Indies words hold to their last packet. **54 of
59 words, 79 of 87 packets, walk from the built start** (`BY_START`
((54, 79), (5, 8))). Every other packet's pin is unchanged.

`the_seated_words_part_from_the_built_start` pins run1149's and run1429's
games holding to frame 4, and the counts (`BY_START`): the lockstep
assertion is sighted. Each word's own floor test still walks from its
dump-seated stand-up (`third::walk_from`, now `stand_up_from` and
`walk_word`).

**The score: 153 of 1,058 lines agree** (150 at item 4205; 147 at §23.5).
Item 4208's three, the East Indies packets built: run1161's builds line
(frame 4, 520 ranges, 13 parting → 0; the first was building 7's
`myhits..launch_frames`, ours `…d0070000…` theirs `…ffff0000…`) and its
world line (8,850 ranges, 4,860 → 0; the first was range 1's
`start_x.num`, ours 0 theirs 2), and run1385p's cities line (frame 2775,
27 ranges, 2 → 0). On the 38, ranges parting fall on every line that
moved: guys about 100 a packet (run1161 174 → 70), world to 0–18, builds
by about 14. Every entry's comment in `packets.rs` has its pair. As at
item 4205, `aggression` and `cities_built` leave all 38 entries of
`PACKET_LEAF_PARTINGS`. On the 41 packets of item 4205,
by line, seated against built (lines agreeing; ranges parting summed):

| line | agree, seated → built | ranges parting, seated → built |
|---|---|---|
| units | 0 → 0 | 156,682 → 154,698 |
| builds | 0 → 0 | 3,887 → 3,313 |
| groups | 20 → 20 | 45 → 45 |
| guys | 0 → 0 | 6,171 → 5,628 |
| leaders | 0 → 0 | 138 → 138 |
| cities | 2 → 4 | 114 → 85 |
| items | 1 → 1 | 2,645 → 2,645 |
| goods | 34 → 34 | 8 → 8 |
| world | 0 → 1 | 195,068 → 389 |
| ammo, deaths | 0 → 0 | 222, 58 (no emitter) |

The three lines that turned: run958b's world (frame 375, 7,291 ranges,
3,748 parting → 0; the first was `start_x.num` ours 0 theirs 2),
run1237's cities (27 ranges, 1 → 0) and run1382's (20, 1 → 0).

**The leaves**: on all 82 leaders of the 41, `cities_built` (ours 1
theirs 1, the start city `Setup::build_cities` counts) and `aggression`
(`Leader::init`'s row) agree; they part on 142 and 134 of 226 leaders, all
on dump-seated walks, chapters and melees. `start_x.num` is the world
line's first parting on 65 packets (106). On 39 of the 41 the world
line's first parting is a cell's `down`, ours −3 theirs −1 with
`down_who` equal (4205c; closed by item 4209, below). run984b and run984c have no leaf parting
outside the list. No leaf leaves `LEADERS_HELD_OUT`: `aggression` and
`cities_built` were never on it.

**How it was established**: diff-backed, every number a range-by-range
comparison against the instrument's stream; the lockstep by the long
trace's draws per frame. Red first: `spanish_word_packets` at the built
start's pins, walked seated, part on four lines. The whales' piece (item
4208) is backed by the start dump's `gpiece` 60075, by the dump's frame-0
clocks (anim 0, end 387), and by the draw stream: run1149 to its end, and
24 words to their last packets. **Not established**: ~~4205b's cause~~ (item 4210);
~~4205a's~~ (item 4208, above); whether the built start holds a
seated word past where its draws part; ~~the chapters' and melees' packets,
which stand up as before~~ (the melees' walk built since item 4885, the chapters' but chapter 65's since item 4891, §23.16); ~~the cell `down` copy (4205c, `docs/START.md`
§7.1 names it dump-only)~~ (item 4209, below).

**4205c's cause (item 4209): the taken box's `Item::close`.** It was the
world line's first parting on 76 of the 79 built packets. On run1186b
the cell is (47, 29), box 2's, taken on frame 1134 by `1/0` (`0x47`,
`EXPLORER`, land). `World::clear_down` turns the finder's tail word −3 →
−1, `down_who` left, the cell takes it back when the finder steps off,
and the box's `flags` go 0, so `check_items` walks it no more
(`docs/GOODY.md` §4). **280 of 1,053 lines** (153 of 1,058): items 11 →
102 of 102 (run1186b (105, 110, 25) → (105, 105, 0); five with no box
leave the count), world 3 → 39 (run1186b (7361, 7361, 1) → 0, record
1787 `down` ours −3 theirs −1). Each pin's pair is in its comment.

## 23.8 The leaders line's flag word (item 4400)

Item 4400 took a census of the 445 lines that parted on the 107 held packets. Each line was sorted by the
leaf of its first differing range (`RON_PACKETS_PRINT=1`, one test thread, so the walks' prints do not
interleave). The commonest leaf was the leaders line's `flags`: 67 of the 80 leaders partings. Every
parting bit of `leader_flags` was one theirs held and ours never emitted. Over the 856 walked slots
it was the transport level `0x100|0x200|0x400` on 38 slots, the jammer pair `0x20000|0x40000` on 56,
`0x1000` on 26, `0x2000` on 20, `0x4000` on 14, `0x10` on 13, `0x8000` on 11 and `0x800` on 2.
`leader_flags2` parts nowhere. **The direction: the original acted.** Each bit is set by an arm whose
state this crate holds, or now holds. Only the line left it out.

| bit | writer in the original | in the crate |
|---|---|---|
| `0x100`, `0x200`, `0x400` | `Leader::check_transport@006bc5f0` sets them as a block (`docs/TRANSPORT.md` §4) | `ai::transport::LeaderTransport` |
| `0x20000` | `Leader::track_unit_type@006e0dd0:62–69`: on a `SPECIALFORCES` (`TypeIndex` 0x4b) type's count move, set while that type's own `num_units` is nonzero, cleared at zero | `LeadersState::special_forces`, `Sim::track_unit_type` |
| `0x40000` | `Leaders::process_all@006ed2a0:19–36`, at a live slot's head: cleared, then set if a seated other slot not allied both ways (`diplos` 2) holds `0x20000`. `ObjectData::is_jammed` reads it | `LeadersState::jam_threat`, `Sim::refresh_jam_threat` |
| `0x1000`, `0x800`, `0x2000` | `Leader::init`, `gain_tech` and `fix_tech_flags@006d2480`: explore the map (or the Spanish bonus, `Build::activate`), reveal the enemy (or the Space Program), the territory revealed. Stored: a Spaniard's falls at any technology lost | read live from the held techs, as `Sim::sees_every_cell` reads them, so a Spaniard's stands (the ledger's A-25) |
| `0x4000` | `SpellType::cast_ambush@00671610:52` sets it; `Leader::verify_spell_flags@006ce190` clears it on an Ambush's or a Forced March's expiry once no hero holds `unit_masks & 0x2000` | `LeadersState::ambush` |
| `0x8000` | `cast_march@00671500:39`, and `verify_spell_flags` | `LeadersState::forced_march` |
| `0x10000000` | `Build::activate`'s Kremlin arm with no tagged spy alive, a tagged spy's `Unit::close`; `Build::process` clears it as it trains the spy (`docs/AI.md` §188). Item 4520: run1754's who=1, 4573 to 4582 | `PlayerTech::kremlin_spy_due` |

**`PACKETS_SCORE` goes from 608 to 651 of 1,053.** The leaders line agrees on 43 more packets and parts
on fewer ranges on 24 more. None parts on more, and no other line moves: 104 ranges fewer over 67 rows.
The three take packets go from 6 to 3, 6 to 3 and 3 to 0 leaders ranges. The value diff is `flags` on
the packet's frame, theirs | ours before → ours after:

| packet, frame, slot | bits | before | after |
|---|---|---|---|
| run1325c, 5578, 1 | transport | `0x2080703` \| `0x2080003` | `0x2080703` |
| run1559b, 3294, 0 | jammers | `0xe0007` \| `0x80007` | `0xe0007` |
| run854, 3301, 0 | jammers, `0x1000`, `0x2000` | `0xe3007` \| `0x80007` | `0xe3007` |
| run1359, 5619, 1 | Ambush | `0x2884003` \| `0x2880003` | `0x2884003` |
| run1359b, 5677, 1 | Ambush, Forced March | `0x8c003` \| `0x80003` | `0x8c003` |
| run882b, 6808, 1 | transport, `0x800`, `0x1000`, `0x2000` | `0x8a3f03` \| `0x880003` | `0x8a3f03` |

**Not established.** ~~`0x10` is `Game::init_tribes@0058a600:44`, a seated slot whose nation was drawn at
random (`+0xc` above 0x17). It sits on 13 slots of 10 chapter and melee packets, with ours 0. Those
starts are seated from a dump. Alone it turns no line (parked 4400a). The built starts hold the draws now
(item 4891), and the bit is the leaders line's last parting on the five built chapters' packets. `GAMEINFO` prints
the rolled tribe, and the roll is the trace's f-1 `Game::init_tribes+0x387` draw (parked 4891a).~~ Built by item
4894, §23.16: 8 leaders lines turn. `0x800` is read live, so a Space
Program built between two technology gains raises ours a gain early. No packet holds one. The jammer
arm of `is_jammed` still finds no enemy special over the unit (`air.rs`, its SEAM). After the build,
the commonest first leaf is the guys line's `guy` range: 50 of the 402 lines that still part.

## 23.9 The guys line's `last_z` on a unit inside (items 4402, 4411)

The census after item 4400, taken on one thread with `--nocapture`: the guys line parts on 54 counted lines,
and the `guy` range is the first parting on 53. By byte of the range: 104 (`last_z`, `+0x70`) on 21 lines,
all East Indies; 108 (`cur_time`) on 15; 58 (`turret_inc`'s byte 2) on 7; 12 (`z`) on 6. **165 ranges part
on `last_z` alone**, with `x`, `y`, `z`, `last_x` and `last_y` agreeing. Every one is figure 0 of a foot
squad (Crossbowmen, TOW, Fusiliers, Mech Infantry, Phalanx, Riflemen, Hoplites, Marines and others).
**On all 165, theirs' `last_z` is theirs' own current `z`**, with `last` one step back. Ours is the ground
under `last` (`Sim::guy_z`), which a single figure keeps: moving Citizens show `last_z ≠ z` in theirs. Value
diff, `x, y, z, last_x, last_y, last_z`: run1325c frame 5578 record 41 (Marines), theirs 29516, 40222, 2,
29544, 40233, **2**, ours **4**; run1169 frame 3769 record 22 (Riflemen), theirs …, −23, …, **−23**, ours
**−20**.

~~**Not established: the writer.**~~ **The writer is `Unit::process@00610bc0`'s arm for a unit inside
something** (item 4411, diff-backed). `step4.py --entry 610bc0 --this 155b8aac --watch 39b91064+0x14:4
--watch 39b91064+0x68:12` on run1169's packet (Rifleman `1/22`, `TypeIndex` 100, land; its only figure at
`0x39b91064`) stops on the function's own return after 159 instructions. It makes two writes,
`0x0061158d` `[guy+0x70] <- −23` and `0x00611590` `[guy+0x14] <- −23`. The branch is `:435`'s `inside_up
(+0x82) < 0`, whose else (`:554`) runs no `Guy::process`. It clears the unit masks, runs the 32-frame
`come_out` check, then loops every figure: `last_z = z; z = z` (`:582`), and returns. So while a unit is
garrisoned or carried, `last_x`/`last_y` keep the last walk's start and `last_z` is the figure's own `z`.
run1153c prints `inside_up 87` on `1/22` at 3768. "Figure 0 of a foot squad" was a stand-in: every unit
that garrisons is a foot unit with one figure. The guys line emits it (`Sim::guy_record_bytes`, the
predicate `inside` or `inside_unit`, the same the units line writes as `inside_up`). **15 guys lines turn
and none part anew** (`PACKETS_SCORE` 661 → 676, 677 with item 4404's ammo line); the guys line parts on fewer ranges on 12 more packets,
and the units line on 22. Value diff, run1325c frame 5578 record 41 (Marines): `last_z` theirs 2, ours 4 →
2, the line whole. Byte 104 is the first parting on no line now (21 before).

**Not established.** ~~The entering frame: our predicate is the state at the checksum, while theirs is
`inside_up` at the unit's own `process`. No packet on disk parts on it.~~ Settled by item 4467
(diff-backed): run1725's `1/0` boards after its walk on 4026 and keeps `last_z` −33; the arm keys on
`Unit::processed_outside`, written at `process`'s head. A standing figure's `z` under ground flattened
after its last step is derived here and stored there (parked 4467a). The arm's other effects
(the `unit_masks`/`+0x6c` clears and the `come_out` check) are not compared here. The 12 lines the first act
predicted were not the 15 that turned: run1169 and run1320b keep one range each, and run893b's line did not
move. Also open: `turret_inc` nonzero on some figure in theirs (byte 58, now the first parting on 9 lines;
parked 4402a), against §16's `0x00000000` on every figure of two frames. ~~**The next leaf is `cur_time`**
(byte 108, the first parting on 17 lines).~~ Answered by item 4415, below.

**`cur_time` was the oil-well stand's `param_4`** (item 4415, diff-backed). The 17 lines' first ranges sit on
14 packets, and on every one the figure is a Citizen (`TypeIndex` 50) playing `CHAR_FARM` (37, length 90),
`stopped`, `guy_flags 0x10`, and the range parts on `cur_time` and `last_time` alone, ours one step behind.
`unitat.py` on run1424's own window puts `1/16` on a `GATHERORDER` with `build_type` 421 (`OILWELL`).
Theirs' clock there, blocks 3154 to 3157: (89, 88), the wrap's (0, −1), (1, 0), (2, 1); ours is (0, −1) on
the packet's 3156, so ours wraps a frame late and the phase was set at the stand. `RON_DEBUG_UNIT` on the
pair's walk: ours reaches the stand facing east on the tick that ends 3066, but on walk (`a8 t1/15`), and
takes `CHAR_FARM` on the next. A backtrace probe on that tick names the writer: `do_gather_steps` asks
`CHAR_FARM` (cur 0, last −1), then `process_movement → guy_follow_anim` asks `CHAR_WALK`, `Guy::move:73–89`'s
"at its point, still owed a turn" arm. The original cannot take that arm there: `Unit::do_gather@005ef2a0:381–385`
is `set_anim(CHAR_FARM, 0, 1)`, `set_angle(0x40000000, ., 0)` and `set_new_location(x + 0x120, y, 1, 1)`, and
`Unit::set_new_location@005f8d20:156` with `param_4` set opens the guy half with `Guy::set_angle(guy 0,
heading, param_3)`, which with `param_3` writes the figure's `angle` and `last_angle` outright. So the figure
faces east before its `Guy::move`, which finds `des_angle == angle` and asks for nothing. Ours had no `param_4`.
`Sim::set_new_location_turning` is that argument (`crates/sim/src/movement/collide.rs`), its snap
`Sim::guy_set_angle` (`Guy::set_angle` on guy 0, factored out of `unit_set_angle_as`), and the oil-well arm
calls it. **7 guys lines turn, none grow** (`PACKETS_SCORE` 690 → 697): run1417, run1424, run1484, run1496,
run865, run1155c and run1169. The guys line parts on fewer ranges on 9 more packets and the units line on 19.
Value diff, run1424 frame 3156 record 16 (`1/16`, Citizen, TI 50): `cur_time` theirs 1, ours 0 → 1;
`last_time` theirs 0, ours −1 → 0; the line whole. Byte 108 is the first parting on no line now (17 before).
The pair's draws hold to 3866 with it.

**Not established.** Six other callers of the original pass `param_4 = 1`: `Unit::work@0060d180` (two),
`do_spec_anim@005e5880`, `init@00612100`, `come_out@00617c10` (four) and the debug jumps; and
`do_air_physics@005e86d0` passes `(0, 1)`. Ours reaches them through `set_new_location` without the snap. No
packet parts on one now. The oil-well arm's `set_angle(0x40000000, ., 0)` is still `Movement::set_heading` in
ours, without `Unit::set_angle`'s mirror flip and group arm (brief row 2234's list). ~~**The next leaf is
`turret_inc`** (byte 58, the first parting on 15 lines; parked 4402a)~~: answered by item 4420, below.

**`turret_inc` is a dead missile's, kept by its object number** (item 4420, diff-backed). Every nonzero
`+0x40` in the 110 streams is `0x42b40000` on guy 0 of a `who 1` unit that is no missile: Citizen,
`FLAMETHROWER`, `ARMOREDSCOUTCAR`, `T80`, `MLRS`, `KATYUSHA`, `MUSTANG`, `STRATEGICBOMBER`,
`TRANSPORTFREIGHTER`. The image stores that value once, at `Unit::come_out@00617c10:502`, for a type with the
missile bit (`+0x1e4 & 0x8000000`). The value survives because a unit object belongs to its number. `find_free`
hands back a dead number's object, and `Unit::init@00612100:68`–`74` saves `guy_mark` across `Object::init`.
The pop loop (`:486`) starts at that mark, so guy 0 is never popped and never `Guy::clear`ed. `init_real`
zeroes `+0x20..+0x3c` and stops short of `+0x40`. `Guy::clear`'s callers are `Guy::Guy`, `~Unit`,
`Unit::init`'s pops and `set_type`'s crew. The pool holds only cleared guys, so the slot is the only carrier.
In ours: `Turret::inc` (`units/anim.rs`) is the word, `SimComeOut::set_figure_90` writes it, and
`Sim::init_guys` copies it beside the aim and turret flags it already kept. `set_guy` keeps the walk's. Run
on the packets' own walks, every inheritance traces to a `NUCLEARMISSILE` (315) or `ICBM` (316) out of a
silo. The chain runs on through non-missiles: Lakota `1/206` is missile 5053, 322 on 5325, 322 on 6128, 322
on 6652. **14 guys lines turn, none grow** (`PACKETS_SCORE` 697 → 711; 729 → 743 on the tree item 4422's groups had moved): run785, run789, run795, run810,
run823, run825, run882b, run883b, run1166, run1416, run1441, run1559b, run1564, run1570. The units line parts
on one range fewer on 7 packets, the guys line on fewer on run1164 (3 → 1) and run1426b (3 → 2). Value diff, run882b frame 6808 record 50 (`1/50`, `STRATEGICBOMBER`, TI
305): `turret_inc` theirs `0x42b40000`, ours `0` → `0x42b40000`. The ICBM `1/50` left it on 4541, and the
bomber took the number on 4859. Byte 58 is the first parting on no line now (15 before). **Not established**:
a seated figure's word (no reader parses the dump's `*((dword*) &turret_inc)`, so a stand-up starts at 0);
guys past 0, which no store reaches. ~~**The next leaf is `z`** (byte 12, the first parting on 8 lines): run1359
f5619 record 36, ours `00` theirs `7d`.~~ Answered by item 4428, below.

**An aircraft's `z` is its number's dead occupant's, and the ground coming out** (item 4428, diff-backed). The 7
lines' first ranges are all figure 0 of a unit inside something, `last` equal to `x`, `y`, `z`: three planes in
an airport (run1359's Biplane `1/36`, TI 287, theirs 637; run1164's Mustang `1/140`, TI 294, 398; run1351's
Albatross `1/41`, TI 288, 426), a `NUCLEARMISSILE` (315) in its silo (run1420 `1/36`, 32), each ours 0; and two
foot units aboard a transport (below). `Guy::set_new_location@005d86f0`'s domain-2 arm (`:40`) writes `z` only for
a helicopter, and then as a climb from the `z` there. `Unit::init@00612100` writes none, so a fixed-wing figure
born inside keeps the `z` its object number's dead occupant left, as `turret_inc` is kept above. Run on the packets'
own walks, each heir's predecessor names theirs' value: the Biplane's is a Citizen (TI 137) dead on ground 637, the
Albatross's a TI 216 on 426, the missile's a TI 140 on 32. The Mustang's is a nuclear missile, and its 398 is the
second half: `Unit::come_out@00617c10`'s tail (`6186c1`..) runs `Guy::update_z` on an air type's figure 0 (`z` the
ground at the spot), and a helicopter then stores `z + 500` in `z` and `last_z`. Ours put the missile out at 0, so
it flew from 0 to 2; from the silo's ground 396 it reaches 398. In ours: `Sim::init_guys` copies the dead
occupant's figure-0 stored `z` into an air type's `airframe.z` and `last_z`, ahead of the helicopter's birth climb:
`Sim::guy_stored_z`, a terraform's held height included (item 4730: row 93's Fighter `2/112` on 4235 holds its dead
Citizen's 528, not the 539 under it, ours 539 → 528 as theirs); `Sim::come_out_place` writes the ground (a fixed-wing figure's `last_z` the `z` before,
`set_new_location`'s `param_3` copy). **5 guys lines turn, none grow** (`PACKETS_SCORE` 743 → 748): run1164,
run1359, run1359b, run1359c, run1420; run1351's guys line parts on 2 → 1 and its units line, with 5 others, on one
range fewer. Value diff, run1359 frame 5619 record 36 (`1/36`, Biplane, TI 287): `z` theirs 637, ours 0 → 637;
`last_z` the same. The read under `come_out` touches inexact corners on the airbase melee's walks (6 rows of
`GROUND_INEXACT`, one to two each). **Not established**: a helicopter's inherited start (no packet holds one born
over a reused number); an aircraft whose dead occupant's ground changed after its death (ours reads the ground
now). **The transport's passengers** (run1320b f5066 `1/23`, Fusilier TI 136, theirs 314 ours 242; run1264b f4919
`1/63`, Bowmen TI 170, theirs 81 ours 73) keep the `z` of their last move, which ours recomputes from today's
ground: under the boarding point it read 314 and 81 on the boarding frames (3769, 4104) and has changed since.
Parked as 4428a. ~~**The next leaf is byte 26** (`last_angle`'s third byte, the first parting on 4 lines, run1351 f4303
record 48 ours `33` theirs `39`), then `z` on the 2 passengers.~~ Answered by item 4430, below.

**Byte 26 is `turret_angles[0]`, and a `SAME_AS` piece's turret bears from its node at its own scale** (item 4430,
diff-backed). The range starts at `GuyData +0x8`, so byte 26 is `+0x22`, `turret_angles[0]`'s third byte: `last_angle`
(`+0x1c`) is bytes 20 to 23 and agreed. run1351 f4303 record 48 is who=1's A7V `1/48` (TI 242, piece 192), standing
mid-swing (`cur_time` 13 of 35) on an `ATTACKORDER` at the fleeing Citizen `0/12`. Both ranges whole, only
`turret_angles[0]` and `des_turret_angles[0]` part: theirs `0xe5390000`, ours `0xe5330000`. Ours aimed on 4290 and
never again, and so did theirs (the same `cur_time`). `step4.py --entry 5d8bc0 --this 390f77a4` on the packet runs
`Guy::set_all_pivots` against `0/12` where it stands on 4303 and writes `0xe5830000` (`005d8f36`), where ours'
arithmetic on the same point gave `0xe57d0000`: the same 6 units, so the parting is the arithmetic, not the target's
point or the frame. `--hook 5d8e35` reads `find_angle@0092d130`'s arguments: `ecx` −2274, `edx` 418 from the hull at
(5544, 31512) to (3255, 31923), so the node vector is (−15, −7). Ours' was (−16, −8). `pivot::offset` reads piece 189's
node for 192 (`SAME_AS`) and looked the scale up as 192, which had no `RDATA_SCALE` row, so it scaled by `guy_scale`
alone; the packet holds 192's `RData +0x88` at 0.9 (`RUNS.md` run1351). At 117°, (0.0, −3.96) × 4.32 is (−15.24, −7.77)
and × 4.8 is (−16.94, −8.63). Piece 195 (`CHURCHILLDES`, TI 245; run1426b's packet, 0.9, `SAME_AS` 194) had the same
gap, and 193 (`A7VDES`) too by `unit_graphics.xml`. `release` was right all along: it reads the row's piece, whose
scale agrees. **2 guys lines turn, none grow** (`PACKETS_SCORE` 784 → 786): run1351 and run1426b; their units lines
part on one and two ranges fewer. Value diff, run1351 frame 4303 record 48 (`1/48`, A7V, TI 242): `turret_angles[0]`
and `des_turret_angles[0]` theirs `0xe5390000`, ours `0xe5330000` → `0xe5390000`. Byte 26 is still the first parting on
run973g (record 56, ours `16` theirs `0e`) and run1268 (record 54, ours `6b` theirs `80`), both a Horse Archer (TI 188,
pieces 842 and 138, `RData +0x88` 1.0), a different cause. ~~Answered by item 4446, below.~~

**The Cavalry Archer's turret bears from its saddle: piece 138's `(4, 0, 0)` row** (item 4446, diff-backed). run973g
f12286 record 56 is who=1's `1/56`, TI 188 `CAVARCHERS`, piece 842 (`SAME_AS` 138), at (8664, 30312), facing
`0xd6050000`, on an `ATTACKORDER` at the Building `0/2005`, mid-swing (`cur_time` 16 of 25). `step4.py --entry 5d8bc0
--this 362bd3fc` on the packet runs `Guy::set_all_pivots` and writes `des_turret_angles[0]` `0xf80e0000` (`005d8f36`), the
packet's own value; `--hook 5d8e35` reads `find_angle`'s `ecx` −1267, `edx` −453 to (7392, 29856), so the node vector
is (−5, −3). A probe of ours' `set_all_pivots` on 12244 and 12270 had the same point, target and facing and a vector of
(0, 0): `pivot::NODES` had no row for piece 138, though item 3633's `RELEASES` comment names its `(4, 0, 0)` as read.
run973g's packet reads it through 842, `(−0.06, −1.48, 32.63)` (1545's); at rotation 121° × 4.8 it is (−5.94, −3.91),
truncated (−5, −3). The row goes in `NODES` (`pivot::tests::the_cavalry_archer_bears_its_turret_from_its_saddle`).
**The direction: ours computed differently** on the frame both aimed. **4 lines turn, none grow** (`PACKETS_SCORE`
806 → 810, on item 4443's tip): run973g's and run1268's guys and units lines, each units line's last range. Value diff, run973g
frame 12286 record 56 (`1/56`, Horse Archer, TI 188): `turret_angles[0]` and `des_turret_angles[0]` theirs
`0xf80e0000`, ours `0xf8160000` → `0xf80e0000`; run1268 f3347 record 54 (piece 138), byte 26 ours `6b` theirs `80` →
agreeing.

**Not established.** Piece 193's 0.9 rests on the XML and on run1374b's rounds fitting 189's rows at 0.9, not on a
packet. ~~The Horse Archer's bearing~~ (item 4446, above). Which other restricted pieces lack a `NODES` row: none was
swept; the `NODES` SEAM stands.

## 23.10 The guys line's `guys.size` on a reused number (item 4451)

**A reused object number keeps its dead occupant's figure allocation** (item 4451, diff-backed). After item 4446
the census put `guys.size` (the walk's second range, §16) first on two guys lines, ours 1 theirs 3: run1327 f10930
record 46 and run1217 f7728 record 188. Both are a Persian or Greek Citizen (TI 50, `PEASANTS`) with one figure:
`1/46` uid 250 and `1/188` uid 493. On run1318, the long of run1327's lobby, `1/46` is a Heavy Elephant (TI 261,
uid 78, three figures) from 2701 to 5101; on 5301 the Citizen holds the number.

`Objects::init_unit@0065e0c0` takes a number from `find_free` and runs `Unit::init` (vslot `+0x8c`) on the object
already in that slot of `units.field_0x10[who]`, so the `guys` array (`UnitData +0xe4`) is the dead occupant's.
`Unit::init@00612100:472`–`484` grows `size` (`+0x8`) only when the crew (`+0x30c` + `+0x304`) is larger, by
the shortfall when `increment` is 1. `:511`–`528` frees the figures past the crew and nulls their pointers, and
`length` becomes the crew. `Unit::set_type@00612fa0:140`–`152` grows it the same way. The only other writers are
the two constructors' zero. So `size` is the slot's high-water crew. **The direction: ours computed differently**.
Our walk emitted the figure count. It now emits `Unit::guys_alloc`, which `Sim::init_guys` inherits from the
number's last dead occupant and raises to the crew, and `reinit_guys_begin` raises on a type change
(`harness_tests::a_reused_number_walks_its_dead_occupants_figure_allocation`). **4 lines turn, none grow**
(`PACKETS_SCORE` 810 → 813): run1327's units and guys lines (10 ranges each, five reused numbers) and run1217's
guys line (2); run1217's units line parts on 35 ranges, not 37. Value diff, run1327 f10930 record 46 (`1/46`,
Citizen): `guys.size` and `guys.size..increment`'s `size` theirs 3, ours 1 → 3; run1217 f7728 record 188 (`1/188`,
Citizen) the same.

**Not established.** The `step4.py` watch the item booked was not run: the write is at the Citizen's birth,
between 5101 and 5301, and no packet holds those frames, so the packets' diff is the evidence. An `increment`
other than 1 (the shortfall arm against the block arm) is in no packet here. A unit a dump hands in reads its
figure count, because no dump prints the allocation.

**Appending crew before setting the length (item 4713).** On reuse the
initialization loop retains the old first figure and appends the new crew
at the old array length. It then sets the length to the new figure count.
On run1844 the two-figure merchant in slot 0/81 leaves an allocation of
two. Training a two-figure chariot grows it to three, although the
chariot has only two live figures. The same game has three old figures
followed by two at 2/78 (allocation four), and two followed by four at
3/0 (allocation five). All 313 occupant changes between sampled records
agree with the larger of the retained capacity, the new count, and the
temporary append length. The procedure samples every 32 frames and
also examines 15317. [Reused slot](journal/2026-11-26-item-4713.md)

## 23.11 The guys line's `guy_flags & 2` after a late push (item 4453)

**A push by a unit processed after the pushed one leaves `guy_flags & 2` on the frame** (item 4453, diff-backed).
After item 4451 the census put `guy_flags` (`GuyData +0x9a`, guy byte 146) first on run1296's guys and units
lines, f4632 record 59, ours `10` theirs `12`. The unit is `1/59`, uid 92, TI 98 (`ARQUEBUSIERS`, foot), idle with
no orders, one figure, `collide_frame 4631`, stepping about (8, 14) a frame while idle. Bit `0x2` was not among the
bits the walk derived.

The writers by offset (`field_0x9a`, `+ 0x9a`): `Guy::init_real@005db6b0` and `Guy::clear@005db590` (zero and
the derived bits), `Unit::set_in_danger` (`| 0x20`), `Unit::set_rally` and `Unit::fight` (`& 0xfffb`),
`Unit::update_speed` (a `UnitData` field of the same offset, not the figure's), and two for bit `0x2`:
`Guy::do_turn@005d97a0:15` sets it whenever its new angle is not the figure's `+0x18`, and
`Guy::process@005e0230:28` clears it right after `Guy::move`. `Unit::process@00610bc0:538`–`552` runs the unit's
work (vslot `+0x188`) and then `Guy::process` on its figures, so every `do_turn` of the unit's own `move_step` and of
`Guy::move`'s `turn_towards` is cleared in the same process. The bit can stand at the frame's end only when a
`do_turn` reaches the figure after its own unit's walk.

**The watch, both values** (`step4.py` on run1296's packet, `RUNS.md`, watching `3a6521dc+0x9a:2`, the figure of
`1/59` at `16a320ac`): `--entry 610bc0 --this 16a320ac` (`1/59`'s own process) makes one write,
`Guy::process+0x13` `0x12` → `0x10`, and does not move the unit. `--entry 610bc0 --this 1508de34` (the Supply Wagon
`1/174`, TI 63, on an `ATTACKTOORDER`, the unit `1/59` names in `collide_o`) makes one write, `Guy::do_turn+0x16`
`0x10` → `0x12`. A hook on `do_turn` names its caller, `Unit::detect_boat_collision+0x630` under
`move_step+0x413`, with `this` the figure and arguments `(0x87a3d280, 0x53990057, 1, 1)`: the push's turn of an idle
unit, §13.3 in `COLLISION.md`. **The direction: ours computed differently.** Both sides push and turn `1/59` (its
`angle` agrees); ours carried no bit for it.

`Movement::turned` is the bit, on guy 0 and every figure without a track (the set `do_turn:31`–`42` recurses into;
`SQUAD_SIZE` is 1). `Sim::push_turn` sets it when the turn moves the facing, and `Sim::process_movement_on`'s head
clears it, since nothing in that walk sets it. The guys record emits `0x2` from it
(`movement::collide::tests::a_push_after_the_pushed_unit_s_walk_leaves_guy_flags_bit_2`). **1 line turns, none
grow** (`PACKETS_SCORE` 813 → 814): run1296's guys line (2 → 0 ranges). Its units line parts on 20 ranges, not 22,
and first on record 99 `myhits..launch_frames` byte 8, ours `79` theirs `77`. Value diff, run1296 f4632 record 59
(`1/59`, Arquebusiers): `guy_flags` theirs `0x12`, ours `0x10` → `0x12`. The held-out games move too: row 40's
guys 4,870 → 4,949 agreeing states, and row 60's units 3,662 → 3,714 and guys 3,958 → 4,010, its guys parting
2014 → 2107 (4450a's gaia animal `8/2`, 16 ours, 18 theirs). `facing != frame_facing` as the predicate took the
same gains and broke four packet pairs and three windows (item 4450).

**Not established.** A tracked crew figure the push does not recurse into, and a trackless crew figure whose own
angle already equals the push's (each is compared to its own `+0x18`; ours shares guy 0's facing), are in no packet
here. The crate's own body-turn gate still reads the bit as the facing against `frame_facing`, which `Guy::set_angle`
also moves; only the checksum reads `Movement::turned`.

## 23.12 The guys line's crew `des` (item 4460)

**The rule.** A crew figure (every figure past guy 0, `SQUAD_SIZE` 1) has its `des_x`/`des_y` (`+0x5c`/`+0x60`)
written only by `Guy::set_new_location@005d86f0`'s crew loop. That loop writes guy 0's new `x`/`y` plus the figure's
track offset, and runs whenever guy 0 is placed, whatever the call's `param_3`. `Unit::set_new_location@005f8d20`
writes `des` for the squad alone (`+0xb5` figures). Its guy 0 is placed only when `param_3` is set. A push with
`param_3` 0 moves the unit and guy 0's `des` and leaves every crew `des` on guy 0's body. The guys line's arm for a
trackless crew figure (no `Follow`) now reads `des` as `Movement::body.pos`, where it read the unit's point.

**How it was established (diff-backed).** run1722, row 60's ranges take. On tick 2106 the computer's Caravan `1/40`
(TI 59, land, three figures) is pushed (−2, −2) to (37942, 19990). State 2107, units range 1429 and guys range 399,
record 40: guy 0's `des` is (37942, 19990) on both sides, and guy 0's `x` is 37944 on both. The two crew figures
read `des` ours (37942, 19990), theirs (37944, 19992). Test:
`diff::held_out::tests::row_60_s_pushed_caravan_keeps_its_crew_s_des_on_run1722_s_ranges`, every units and guys
range on 2107 and 2108. Row 60's guys line became whole (4,010 → 4,075). Guys also moved on rows 40, 100, 10, 30,
110 and 130 (`docs/journal/2026-11-20-item-4460.md`).

**Not established.** A trackless crew figure's `des_angle` (`+0x64`) is the same loop's copy of guy 0's `angle` at
the call. Ours reads guy 0's facing now, which a turn in place moves without the loop running. No range on file has
parted on it.

## 23.13 The guys line's `gpiece`: a military type's gender piece is named `-PACKED` (item 4461)

**A gender piece has one name, and for a military type, a merchant or a fisherman it is `-PACKED`** (item 4461,
diff-backed). After 4453 and 4465 the census put `gpiece` (`GuyData +0x88`, guy byte 128) first on run1437's guys
line, f3894 record 55, ours `08` theirs `48`, on 5 ranges. The unit is `1/55`, uid 89, TI 122 (`ASSAULTMARINES`,
foot), on an `ATTACKTOORDER` with one figure. The dump's `gpiece` is 72, which is `122 − 0x32`, the plain piece.
Ours' 6408 is 72 plus `num_unit_pieces_per_gender` 0x18c0, the gender piece, since `o` 55 is odd.

On that frame every one of theirs' odd-numbered citizens plays the female piece (28 of 28 figures), and none of the
odd Assault Marines does (0 of 10). `get_unit_gpiece@0090c030:155` takes the gender walk when `unit_flags2 & 4` is
clear and `param_3` (the figure's `o`, `Guy::update_gpiece@005d8530:45`) is odd. So the walk is entered, and it
falls through: **the packet holds piece 6408 tried and empty**. At `graphic_pieces` (`0xc06214` → `0xe896d8`),
`loaded[6408]` is 1 and `data_pieces[6408]` is 0, while piece 72 and the citizens' 10560 hold data
(`$CLAUDE_JOB_DIR`-scratch reader over `tools/recomp/snapshot.py`).

The cause is the name. `GraphicPieces::unit_node_from_gpiece@00901c30:229`–`241` builds the gender tail as
`internal_strings` 3706, `PACKED`, when `role & 0x10000` is set (`testl $0x10000, 0x2c8(%ecx)` at `90205b`, the
`ROLE_MILITARY` bit), or `TypeData::is_merchant@0042dbd0`, or vslot `+0x60` `TypeData::is(FISHERMEN, 0)`.
Otherwise the tail is 3705, `FEMALE`. The install ships `ASSAULTMARINES-DEFAULT-AGE0-FEMALE` and no `-PACKED`
for that graph, so the original's lookup for a military type finds no node. Ours read `-PACKED` and `-FEMALE` as one
coordinate and placed the entry on TI 122. No graph ships both tails on one slot. The `-FEMALE` graphs are
`ASSAULTMARINES`, `CITIZENS`, `CITIZENSKOREAN`, `SCHOLAR` and `SCHOLARKOREAN`. **The direction: ours computed
differently.**

`Loaded::gender_packed` (`rondata::load`) is the set the three tests name. `artdata`'s `entry_pieces` places a
gender entry only on the types whose tail it is, for `piece_lengths`, `piece_skeletons`, `piece_releases` and
`piece_tracks`. The client's `unit_art` listing keeps every entry. Killer:
`artdata::tests::a_military_type_s_female_entry_is_no_piece_of_its`. **1 line turns, none grow**
(`PACKETS_SCORE` 841 → 842, and 843 → 844 merged with item 4468): run1437's guys line, 5 → 0 ranges. Value diff, run1437 f3894 record 55 (`1/55`,
Assault Marines, TI 122): `gpiece` theirs 72, ours 6408 → 72, and the same on the line's other four ranges, the odd
Assault Marines.

**Not established.** A packed civilian (the Militia and Partisans graphs ship `-PACKED`, and the role word decides
whether the original looks for it), and a fisherman's or a merchant's gender piece, are in no packet here. The
predicate is read in the listing, and only its military arm is diff-backed.

## 23.14 The groups line's `facing`: the farmer's turn east is `Unit::set_angle` whole (item 4477)

**A farmer's turn east toggles its group's `facing` when it leads the group** (items 4431, 4477, diff-backed). The
census put `facing` (`GroupData +0x48`, `id..march` byte 68) first on five groups lines: run854 f3301 record 75
(ours 0, theirs 1), record 70 on run865 4859, run882b 6808 and run883b 6821 (ours 1, theirs 0), and run823 4238
record 87 (ours 0, theirs 1). On run854, record 75 is player 1's pool slot 11, with one member, the Citizen `1/47`
(TI 50, land), and every field but `facing` agrees.

A per-frame watch of ours' record 75 beside `1/47`'s `unit_masks & 2` (the mirror) shows the two moving together on
every change from 1837 until tick 3065. There the mirror flips and the record does not, with `1/47` the record's
leader. The flip comes from `do_gather`'s turn east to the farm. `Unit::do_gather@005ef2a0:382`, the farm arm after
`set_anim(CHAR_FARM, 0, 1)`, makes that turn with `set_angle(this, 0x40000000, ., 0)`. On a reversal
(`0x3fffffff < angle − +0x50 < 0xc0000001`), `Unit::set_angle@00605400` XORs `+0x68` with 2. If `+0x80 >= 0` and the
record's leader is this unit, it also toggles `+0x48`. The leader is `-1` for an empty record, `list[0]` for a
building group, and `GroupData::find_leader` otherwise. Then it writes `+0x50` and calls
`Guy::set_angle(guy 0, angle, 0)`. Ours made the turn with `Movement::set_heading`, which flips the mirror and writes
the heading and does nothing else. **The direction: theirs acted** (the toggle), and ours made the record without it.

`SimDoGather::face_east` is now `Sim::unit_set_angle`. Killer:
`orders::all_gathering_tests::the_farmer_s_turn_east_toggles_its_group_s_facing`. **5 lines turn and none grow**
(`PACKETS_SCORE` 844 → 849). The groups line goes whole on run854 (1 → 0 ranges), run865 (2 → 0), run882b (3 → 0),
run883b (3 → 0) and run823 (1 → 0). The units line sheds one range on each of run865, run882b and run883b. Value
diff, run854 f3301 record 75: `facing` theirs 1, ours 0 → 1.

The trail 4431 left closes: on 1828, `1/33`, `1/43` and `1/44` (TI 104, Mechanized Infantry, one squad chain) all
move to army 1's record 68 by `Army::add_unit@006f9f40`'s last act, `Unit::set_group@00605220`. That function walks up
`+0x8e` to the captain, then down `+0x90` while `SubObjectData::is_active` holds (vslot `+0xa8` is a COMDAT-folded
`return this;`). The original does the same thing there, so the walk is not where record 75's 1 comes from.

**Not established.** `Unit::do_non_flat_gather@005f0170:208` and `:402` are `Unit::set_angle` calls too, and ours
still makes both through `Movement::set_heading` (`orders/jobs.rs`, `do_non_flat_gather`), so on those turns a
leader's reversal toggles nothing. No packet parts on them yet (parked 4477a).

## 23.15 The groups line's `form` and `order_num`: a plane-led group's move writes nothing (item 4481)

**A group of units whose leader is a plane takes no move at all** (item 4481, diff-backed). After 4477 the groups
line parted only on the information melee's three packets, four ranges each, all on records 65, 67, 130 and 131:
pool slots 1 and 3 of who 1 and 2 and 3 of who 2, `army` −1. On run1469 f627 and run1469b f628, theirs' records hold
`push_group`'s state (`form` −1, `ox`/`oy`/`o_angle` 0, `order_num` 0, `form_num` 0). Ours hold a whole move: `form` 0,
the origin and its angle, `form_num` 1 and `order_num` 1 or 2. On run1472 f707 every field agrees but `order_num`,
ours 5, 5, 4, 5 against theirs' 3, 3, 2, 3.

A probe on every `order_num` bump of a pushed record over 600..707 (reverted whole) put each bump on a scripted `add`
frame, one per spawned unit, all through `think_attack_join_army → add_to_army → go_to_unit → go_to →
group_action_move_to`. Theirs lack exactly the first two bumps on each record, the joins of the `advanced_fighter`
(TI 301), `stealth_bomber` (306), `jet_fighter_bomber` (309) and `cruise_missile` (314) on 618..632. They have the
ones from the `anti-aircraft_missile` (284) on. run1468b's coverage has `Unit::go_to` first entered on f618, so theirs
reached `go_to` and issued no move.

`Group::action_move_near@00704990:329`–`345` (`action_move_to` is its wrapper): past the split arms and the
`QUEUE_FIRST` arm, a group with `buildings` clear and a leader (`GroupData::find_leader`) calls that leader's vslot
`+0xc0`. That slot is `UnitData::is_plane@0046ce40` on all six unit vtables (`vtables.txt`), so the test is domain
`+0x218 == 2` with `+0x2b4 & 0x20` clear. A plane returns before `form` is written (`:354`), so there is no layout, no
order, no origin and no `order_num`. Ours had no such return. Its member loop already skipped planes, so the
parting showed on the record. **The direction: ours acted** (the record's move); theirs returned.

`Sim::group_action_move_to` now returns when `group_find_leader` is a plane, after the `QUEUE_FIRST` arm. Killer:
`groups::group::tests::a_plane_led_group_s_move_to_leaves_its_record_as_pushed`. The groups line goes whole on run1469,
run1469b and run1472 (4 → 0 ranges each). Value diff, run1469 f627 record 65: `form` theirs −1, ours 0 → −1;
run1472 f707 record 65: `order_num` theirs 3, ours 5 → 3.

**Not established.** `action_move_near`'s two split arms (a sea member, or a member inside a building, pushed apart
and recursed) run ahead of this test in the original. No arm of that shape was found in
`group_action_move_to`, so a mixed group with a plane leader is not established here. The jet fighter's and the attack helicopter's joins bump nothing on either side (the
helicopter is no plane), and why the fighter skips `go_to` was not read.

## 23.16 The melees' and the chapters' packets from the lobby's built start (items 4885, 4891, 4894, 4897, 4900, 4902, 4907)

**The lister.** `RON_PACKETS_PRINT` prints, beside each packet's `PIN`, a `FIRST` row per parted line (the first
parted range's record, field, byte offset and the aligned little-endian word round it, both sides) and a `FIELDS`
row (the parted ranges by field); `RON_PACKETS_RANGES=<run>` prints every parted range of one packet in hex.
`tools/packet_leaves.py <log>` joins them: the open lines by leaf (`--by-packet`, `--fields`), the score over
`PINNED`'s runs, the unpinned runs named and left out. On the base (lines 968 of 1,053) the 85 open lines sat on 22
packets, and **19 of them — the 12 melee packets and the 7 chapter packets, every walk still stood up from a dump —
shared four leaves**: units and builds `myhits..launch_frames` byte 12 (`chain.down`, `+0x2c`; ours the object's
own number, building 2000 → `0x07d0`, unit 0 → 0; theirs −1), the leaders' `who..ally_mask` byte 524 (ours 0
theirs 1) and the world's `start_x.num` (ours 0 theirs 2 or 3). The other leaves: goods `ever_seen` (4 packets),
builds `queue[k]` and leaders `encrypt` (run1437, run1164), units `collide_frame..play` (run1325c).

**The leaf is the seat.** On run1457 (frame 700) the world line's 4,362 parted ranges are an index shift: ours
walks 16 fewer ranges, `start_x`…`oil_y` empty where the setup filled them, and our range `i` equals theirs `i +
16` on 3,428 of 3,520 parted cells. The units' are the creation order: unit 0's `uid` ours 1 theirs 7, unit 1's
`down` ours unit 7 theirs building 2001. No dump prints either; a start built in the original's order writes both,
as the words' did at §23.7.

**The rule.** A melee's packets walk from its lobby's built start (`third::stand_up_built` on the melee's long
capture), with the melee's script handed to `Built::tick` as `with_staged_script` hands it to a seat
(`packets::walk_built`, its `staged` argument), and the draw count held against the long trace on every frame to
the last packet (`hold_melee` asserts it). Unstaged, the built start parts on frame 610 (603 on the airbase
melee): theirs `Guy::init_real+0x52`, the script's first spawn. **Staged, all five melees hold the draws to every
packet.**

**The score: lines 968 → 1,012 of 1,053**, 44 turned and 7 shrunk on the 12 packets (each row's pair in its
comment in `packets.rs`). Value diffs on run1457 f700: units range 5 (unit 0) `chain.down` ours 0 → −1, theirs
−1; builds range 7 (building 2000) ours 2000 → −1; world `start_x.num` ours 0 → 3, theirs 3, and the line
(7525, 7509, 4362) → (7525, 7525, 0). `aggression` and `cities_built` leave `PACKET_LEAF_PARTINGS` on all 12. What parts
there now: the leaders' `flags` on the gunpowder melee's who 1 (ours `0x3` theirs `0x13`: §23.8's `leader_flags &
0x10`, parked 4400a), `gather_stamp` and one `who..ally_mask` word on the information melee's run1469 and run1469b
(byte 1956 of who 2, the word ours 606 theirs 566), and one unit's `collide_frame..play` byte 34 on run1484 and
run1496 (record 18, ours `0x00040004` theirs `0x00240004`).

**Made to fail.** With the staging dropped (`tools/mutate.py`), `classical_melee_packets` goes red on the lockstep
assertion.

**The chapters (item 4891).** A chapter's packets walk from its lobby's built start too: `from_lobby` and
`built_from_lobby` on the golden capture's own `GAMEINFO` and players, the script pumped and staged before each tick
as the dump-seated walk did, the draw count held against the golden trace to the last packet
(`golden::walk_script_built_to`; `hold_chapter` asserts it). Chapters 64, 75, 94, 95 and 100 hold the draws to
their packets. ~~**Chapter 65 parts on frame 620**, ours 9 draws theirs 13, at draw 9 theirs `Unit::find_attack_pos+0xea9
< Group::action_attack+0x41a`; it stays dump-seated as a `SEATED_CHAPTERS` row.~~ (Item 4897: it holds; the walk read the
frame too early, below.) A chapter that parts is a `SEATED_CHAPTERS` row, whose parting `hold_chapter` asserts where the
row names it, so the row leaves when the parting does. **The score:
lines 1,012 → 1,026 of 1,053**, 14 turned and 7 shrunk on the five chapters' packets. Value diff on run839 f634
(chapter 64), seated → built: units range 5 (unit 0) `myhits..launch_frames` byte 12 (`chain.down`) ours 0 → −1,
theirs −1, and its `uid` ours 1 → 7, theirs 7; world `start_x.num` ours 0 → 2, theirs 2, the line (8020, 7301, 4558)
→ (8020, 8020, 0). `aggression` and `cities_built` leave `PACKET_LEAF_PARTINGS` on all five; what parts there now is
`flags.leader_flags` (who 1, ours `0x3` theirs `0x13`, §23.8) on every one, and on ch94p and ch95pkt units record 6's
`collide_frame..play` byte 110 (ours `0xff` theirs `0x00`). Made to fail: with chapter 65 taken off
`SEATED_CHAPTERS` (`tools/mutate.py`), `chapter65_packets` goes red on the lockstep assertion,
`Some((620, 9, 13, 9, "", "Unit::find_attack_pos+0xea9 < Group::action_attack+0x41a"))`.

**A random seat's nation, rolled and marked (item 4894).** `Game::init_tribes@0058a600`, called by
`init_rules_and_teams` on `game_random` freshly seeded from `info.seed`, walks the eight slots in order: an active
slot whose tribe is past 23 takes `leader_flags |= 0x10` (`:44`), and the default arm (24, or past 28) rolls
`Random::get(0, 0xffff) % 24` (`:208`), re-drawn while an active `0x10` slot rolled before it holds the same tribe
(`:213`–`:224`: at most 999 re-draws, none past 24 nations; never reached with eight seats, since eight
consecutive rolls hold eight distinct tribes on every one of the 65,536 low words a roll reads,
`random_tribe::tests`). The rolled tribe is written back to
`info.player[].tribe` (`:229`–`:252`), so `GAMEINFO` prints the roll; `build_game` re-seeds the stream next, so no
draw reaches frame 0. `Leader::random_personality@006cfd00:40` passes over a marked rival. In the crate:
`sim::cities::random_tribe::roll`, `Sim::init_tribes` (each seat's tribe, `LeadersState::random_tribe`), the leaders line's
`0x10` (`leader_flag_words`) and the rivals' filter (`init_leader_ai`); `from_lobby` rolls a seat past 23. A
harness that builds from a dump's `GAMEINFO` puts 24 back first (`start::unrolled_rows`, `from_lobby_traced`, on
`golden::walk_script_built_to` and `third::stand_up_built`): the trace's setup draws at `init_tribes`' sites, the
first on `info.seed`, and the one subset of the seats whose roll spends that many draws and lands each on its
printed tribe. ch64: seed 12345, one draw of 7235, `7235 % 24` = 11, who 1's printed tribe. **The score: lines
1,026 → 1,034 of 1,053**, the leaders line turned on run839, run870, run938b, ch94p, ch95pkt (each (·,·,1) → 0) and
the gunpowder melee's run1438, run1440, run1451 ((399, 399, 2) → 0). Value diff on run839 f634: leaders who 1
`flags.leader_flags` ours `0x3` → `0x13`, theirs `0x13`. Made to fail (`tools/mutate.py`): the emission dropped,
`chapter64_packets` red on the pin, leaders (267, 267, 0) against (267, 267, 1); the roll's modulus 23, red on the
roll no subset of the seats explains.

**Chapter 65 holds (item 4897).** An issuer line's call is walked by the turn pump after `do_frame` and before the
next one's, so the trace tags the draws it spends with the earlier frame, and `Script::pump` folds ours into that
frame's `frame_sites` entry. `walk_script_built_to` compared each frame at its tick, before the fold: chapter 65's
`@attack 0 2007 1 6` on 620 (the Hoplites `0/6`–`0/8`, `TI` 132, on the Tower `1/2007`; the leader's ring walk,
four draws) read ours 9 theirs 13. The dump-seated walk spends the same nine at the tick and thirteen after the pump,
and `walk_script` holds the chapter to 1100. The walk now compares a frame after the pump that follows it, and its
last tick after one more; `SEATED_CHAPTERS` is empty. **The score: lines 1,034 → 1,040 of 1,053**, builds, leaders
and world turned and units shrunk (88 → 2) on run842 and run842b. Value diff on run842 f777: units range 5 (unit 0)
`chain.down` ours 0 → −1, theirs −1; builds range 7 (building 2000) ours 2000 → −1, theirs −1; leaders who 0
`who..ally_mask` byte 524 ours 0 → 1, theirs 1; world (8004, 7285, 4510) → (8004, 8004, 0). What parts now is units
record 6's `play` (byte 110, ours `0xff` theirs `0x00`), ch94p's and ch95pkt's leaf. Made to fail
(`tools/mutate.py`): the hold put back ahead of the pump, `chapter65_packets` red on the lockstep assertion,
`Some((620, 9, 13, 9, "", "Unit::find_attack_pos+0xea9 < Group::action_attack+0x41a"))`.

**A golden line's `group` writes `play` (item 4900).** The four packets' leaf was the harness's: an issuer line
reaches the turn pump as a `group` and the command behind it (`CommandPackage::add_group@0094bb60`, called by every
manager issuer a DLL verb reaches but `issue_come_out` and the two `issue_unqueue`s), and `process_group@0094a0c0`
writes the package's player on each listed live unit and down its `o_down` chain (`docs/ORDERS.md` §8.1).
`golden::Script::pump` issued the command without that write. `golden::issue` makes it now, with the seat's `play`
(`golden::group_play`, through `Sim::process_group_play`). The unit is `0/6`, named by the chapter's first issuer
line: chapter 65's Hoplite (`@attack 0 2007 1 6`, `TI` 132), and chapters 94 and 95's Commando (`@spell 0 640 6
…`, added on 608). **The score: lines 1,040 → 1,044 of 1,053**, the units line turned on ch94p ((1116, 1116, 2) →
0), ch95pkt ((1284, 1284, 1) → 0), run842 ((1149, 1149, 2) → 0) and run842b ((1154, 1154, 2) → 0). Value diff on
run842 f777, ch94p f846, ch95pkt f1117 and run842b f776: units record 6 `collide_frame..play` byte 110 (`play`,
`+0xb6`) ours `0xff` → `0x00`, theirs `0x00`. Made to fail (`tools/mutate.py`): the write dropped,
`chapter94_packets` and `chapter95_packets` red on the pin, units (1116, 1116, 0) against (1116, 1116, 2). Not
established: the `@key` options' list (the selection as named; the `Options::*` bodies not re-read), and `play` on a
reseated lobby, which no packet walks.

**An American Bomber is ramped one fewer per Airbase (item 4902).** run1164's and run1437's builds leaf was three
and two Airbases' queued Bombers (`TypeIndex` `0x130` and `0x131`, 11g/11o, support 5g/5o) at 15 and 10 above
theirs: one support step per Airbase. `LeaderData::get_support_count@006da110:40`–`:55`, the count `get_cost`'s
by-type ramp reads, takes `AMERICANS_FREE_BOMBER` (1) per Airbase off an American leader's type of the Bomber's
lineage (`is(0x130, 0)`), floored at 0; `docs/COSTS.md` named it and nothing built it. `Sim::american_free_bombers`
is it, in `price_with`. **The score: lines 1,044 → 1,048 of 1,053**, builds and leaders turned on both packets
((2140, 2140, 3) and (271, 271, 2) → 0 on run1164; (2154, 2154, 8) and (271, 271, 2) → 0 on run1437). Value diff,
who=1's `queue[k]` `cost[0]`/`cost[1]` (`+0xc`): run1164 f4528 records 2022, 2025, 2031 ours 115, 120, 125 → 100,
105, 110, theirs the same; run1437 f3894 records 2021 (four ranges) and 2030 ours 115, 120 → 105, 110; leaders who 1
`encrypt.bucket[2]` and `[5]` agree, leaving `PACKET_LEAF_PARTINGS`. Made to fail (`tools/mutate.py`, the
subtraction × 0): `american_modern_pair_packets` red on the pin, builds (2140, 2140, 3) and leaders (271, 271, 2).

**The last three leaves (item 4907): a carrier's mask, a cheat that raises nothing, a reused number's trench.**
Three rules, each the original's and each missing here. (1) `Unit::init@00612100:572`–`575` sets `unit_masks |=
0x200000` when `ObjectData::can_carry@00646c40(this, AIR)` answers, which is `is(AIRBASE, 1)`, `is(AIRCRAFTCARRIER,
1)` or `is(MISSILESILO, 1)`. On a unit that is the Aircraft Carrier and its grafts. Nothing clears it.
`Sim::unit_can_carry_air` emits it. (2) The `resource` cheat (`ConsoleWin::run_cmd`, `7dd7d8`..`7dd8b2`) is
`bucket_get`, `bucket_set` (`0043ecf0`, the encrypted store alone) and `tell_resource` per good, then the strings'
destructors. It raises no `leader_flags | 0x2000000`, and `Sim::cheat_resource` no longer calls
`economy_changed`. (3) `trench_angle` (`+0x5c`) is zeroed by `UnitData::UnitData@00606670:41` alone and written
by `check_idle@006032c0:42` and `cast_entrench@00672820:160`. `Unit::init`, `Objects::init_unit` and
`Unit::set_type` leave it, so a reused number keeps the angle its last trench was dug at. `Sim::init_guys` copies
it from the number's dead occupant, beside `guys_alloc` (§23.10). **The score: lines 1,048 → 1,053 of 1,053**, every
packet line agrees. Value diffs: run1484 f676 units records 18 (`1/18` and `2/18`, the sea melee's carriers, two
ranges) `collide_frame..play` byte 34, `unit_masks` ours `0x00040004` → `0x00240004`, theirs `0x00240004`, units
(4145, 4145, 2) → 0; run1496 f1539 the same word, (5026, 5026, 1) → 0. run1469 f627 and run1469b f628 leaders who 2
`gather_stamp` (`+0x7ac`) ours 606 → 566, theirs 566, leaders (399, 399, 1) → 0. Who 2 is on the dirty grid `(2 +
f) % 8`. Ours raised the flag between the 601 and 602 economy passes from `golden::Script::apply`, the script's
`602 resource who=2 all +100000`, a probe's backtrace. run1325c f5578 units record 48 `trench_angle` ours 0 →
`0x6f770000`, theirs `0x6f770000`, units (10367, 10367, 3) → 0. Record 48 is the Transport Galleon `1/48` (TI 321).
run1325's window shows the number as the Marines `1/48` (TI 119) holding that angle on every block from 3178 on.

**How it was established**: diff-backed, every number a range-by-range comparison against the instrument's
stream; the lockstep by the long and golden traces' draws per frame. **Not established**: ~~why chapter 65's built
start spends four draws fewer on frame 620~~ (item 4897: it does not; above); the residues above; `init_tribes`'
group arms (tribes 25 to 28, their `0x20000000`, `0x40000000`, `0x80000000` and `leader_flags2 | 0x400`), which no
lobby on disk plays and `random_tribe::roll` refuses; `Game::num_nations`, taken as the loaded tribes (24), not read;
a built start from `GAMEINFO` with no setup trace (the lobby walks, the client) marks no seat, the roll being spent. Item 4907's: the carrier
bit is read off the unit's type now rather than the type it was made as, which differs only for a unit whose line
leaves or enters the carrier's (none shipped); a dump-seated unit's `trench_angle` is its printed one, and a number
whose dead occupant this crate never held reads 0.

## 24. Step H: the fifteen, every frame (item 4214)

`DECISIONS.md` entry 132 §7, §10. `CheckSums::check_all@00936560` runs on every turn and prints only inside a dump
window, and the per-frame oracle the words stand on, the draw stream, is blind to state (§23.7). This section is the
original's fifteen lines on every frame, the pairing that puts them beside our walk, and the first frame each of our
emitted lines parts on the minted game.

## 24.1 The hook

`tools/trace/checksums.h`, built under `-DRON_CHECKSUMS` (`--tracer-def RON_CHECKSUMS`; absent, nothing is hooked).
`check_all` hands each line and its wrapping `total` to `SyncLogger::logToMemory<unsigned_long_&>@00463930` as
`(file, line, cChecksumSync, format, &value)`, with the value already computed. The hook is an entry stub on that
function whose `arg0` slot carries the entry's esp. A call counts only when its return address is inside `check_all`
(the logger has 41 callers; four functions). It is keyed by its `line` argument: 0x1a for units, every five to 0x60
for `script_run_time`, and 99 for `total`, as the listing pushes them. A whole set of sixteen is written as four
`K_CSUM` (13) records when its frame or any word moved since the last written set. Each set carries its place among
the frame's `check_all` calls and `check_all`'s return into `process_turn`. `rondata::trace::checksums` reads it.

A set's frame is the tracer's: `Game::frame` at the last `Game::do_frame` entry, −1 before the first.
`TurnControl::do_frame_solo@009556a0` calls `process_turn` before `check_new_frame_playback` lets `Game::do_frame` run,
so every set tagged `f` follows frame `f`'s tick and `end_frame`. **Its first set is logger block `f + 1`'s end
record**, and our walk's state at `sim.frame == f + 1` before that frame's package. In playback, a frame before an
order's package has two sets: the read loop's `check_all` before `process_all` (return 0x93f108), then the turn's own
after it (0x93fb68). The first is the end of the tick. Frame −1 is setup's call, our built start.

## 24.2 The hook is the record (diff-backed)

run1577 (`RUNS.md`): the minted file, 120 frames, `@dumpall` on 91. 124 sets, 0 torn, one on each trace frame −1 to
119, two on 29, 59 and 89. **The first set of trace frame 90 is record 3201, 15 of 15, and of 91 is record 3202, 15 of
15**, both in run1577's own window and against run1562's. The sum of the fifteen is the set's `total`. One frame off they
part: 3201 against 89, 9 of 15 (units, builds, groups, guys, leaders, world part); against 91, 10; 3202 against 90, 10
(`the_hook_s_values_are_the_printed_record_s`, `HOOK_RECORDS`). run1578's first 124 sets are run1577's. On each of
seven packets (§24.4) the hook's set on the packet's trace frame is `tools/recomp/checksum.py`'s values, 15 of 15, and
so is run1578's on that frame. The kill the item booked (the hook's values not the record's on frame 91) did not fire.

**A pin reads a sums file, and the log can go cold** (item 5033; DECISIONS 173 §5). Every parser of a log takes a
`trace::Log` (`trace/log.rs`), so each one writes a lister row naming the log, the test and what it took:
`sums` (this hook's sets, `validated_frames`), `draws` (`Trace::parse`, `card::draws`), `functions`
(`first_entry`) or `setup` (`mapgen`'s streaming readers, the records before the first `FRAME`). The rows go to
`<RON_FIXTURE_AUDIT_DIR>/<pid>.logs`. `<log>.sums` (`tools/trace/sums.py`) is the log in its own format, keeping
the header (word 7 `SUMS`) and every `FRAME`, `INFO` and checksum record: everything `complete_sets` vouches with,
about 1.6 % of the log. `testenv::experiment` hands it out only once the log does not stand, or under
`RON_LOG_SUMS=1`. A draws reader handed one panics. A take's filing writes its sums file
(`unattended_capture.file_sums`). **The listing, 2026-12-04**, the rondata and client suites under the lister,
with each file counted once under all its names: 65 logs whose readers take only the sums (0.61 GiB allocated,
4.01 raw; their sums files 66 MiB); 794 whose files are also read for the setup head under the archive's
`rontrace-<run>.log` name (13.27 GiB; the head is 8 to 9 MiB a log); 766 read for draws or functions (8.06);
341 that no test read (8.64).

**The sums file keeps the head, and stands beside every name of its log** (item 5048). With the head (the default
since) it also keeps every record before the first `FRAME` whole, the setup path `mapgen`'s `setup_draws` and
`make_draws` take; its header's word 6 is `HEAD` (words 6 and 7 of a log are its frame window, which no reader of
a sums file takes). `Log::took("setup")` takes such a file and panics on the sums alone. A filed take is one file
under two names, the take's `rontrace.log` and the archive's `Logs/rontrace-<run>.log`, so the sums file is
written beside the take's name and hard-linked beside the archive's (`filerun.py` links it at filing): each name's
readers ask `<name>.sums`, through `testenv::experiment` or `testenv::dump`, and the door needs no map from one
name to the other; a log the freeze takes one name from (`freeze.py` refuses a second) still finds its sums under
the name left. `mapgen`'s walk lists a sums file whose log has gone as the log's name. **Written 2026-12-04**: 820
files, so that the 65 sums-class and 794 setup-class logs (13.88 GiB allocated) are served by 859 sums files, 7.09
GiB raw and 1.36 GiB allocated under the archive's compression. Under `RON_LOG_SUMS=1` the `mapgen::` tests ran
134 green, and every one of the 794 setup files was read through its `.sums`.

## 24.3 The score: `Checksum: frames`

Per line our walk emits, the first of our frames whose Adler parts from the hook's first set of the frame before, on
the minted game's 24,000 (run1578; `our_lines_part_from_the_hook_s_on_their_first_frame`, `CHECKSUM_FRAMES`).
All three pools are empty in this recording. Occupied ammo and deaths are described in §8. Rules and the two
script lines are not the simulation's (entry 119). Each line is taken every frame inside the first 300 (`DIAG`), and
past them only until it first parts:

| line | first parts | ours | theirs | frames parted of 0..299 |
|---|---|---|---|---|
| units | whole, 24,000 | | | 0 |
| builds | whole, 24,000 | | | 0 |
| walls, ammo, deaths | whole, 24,000 | | | 0 |
| groups | whole, 24,000 | | | 0 |
| guys | whole, 24,000 | | | 0 |
| leaders | whole, 24,000 | | | 0 |
| cities | whole, 24,000 | | | 0 |
| items | whole, 24,000 | | | 0 |
| goods | whole, 24,000 | | | 0 |
| world | whole, 24,000 | | | 0 |

On run1577's 120 the same walk gives the same first frames inside 120; guys, cities, items and goods are whole on all
120. Items are whole since item 4209's `Item::close`. The 8 of 12 lines
whole on frame 91 (§22) are whole there and around it; **a line whole on a packet frame is not
a line whole on the game**.

**Item 4218 moved two.** Units 1 → 129: the parting on 1 to 30, 96 and 101 to 299 was `SubObjectData::flags & 0x08`,
the latch `Unit::check_idle@006032c0:64` raises (`| 0x18`) on a unit's first idle frame and `Unit::work@0060d180:276`
clears it when an order reaches it. The crate held it (`Unit::idle_latch`) and the emitter left the bit out.
Value diff on frame 1: unit 0 (`0/0`) `flags` ours 0x41, theirs 0x49 → both 0x49. World 0 → whole on all 24,000 (§24.4, the start).

**Item 4222 moved two.** Groups 61 → 2746: `Groups::push_group@0070f9e0`'s `Group::equals_group@00708000`
normalizes `last_group`'s slot before it compares, and the crate's push of buildings skipped it
(`docs/GROUPS.md` §3.4). Value diff on 61 (run1580): group record 1, the Scout's slot, `role` ours 0, theirs
0x40110; `new_speed` and `speed` ours 0, theirs 34 → the original's on both sides. Builds 100 → 7383, in
three steps, each a rule of the queue's array (§14, `docs/PRODUCTION.md` "The queue record"): 100 → 159, a slot
past `queued` keeps the last entry's bytes (`BuildQueue::un_queue@00630ad0`; building 2000 `queue[2]` type 0, 50 on
run1581); 159 → 202, `Build::unqueue@006207c0` zeroes the removed slot's `job_counter` (9750, 0 on run1583); 202 →
7383, `Build::do_queue@0061e410` unqueues a finished technology after `finished` returns (a Library's vacated
`cost[0]` 120, 108 on runs 1583 to 1585). The values are item 4222's journal.

**Item 4244 moved builds 7383 → 8281**: a mine keeps `mtn`/`cliff`; record 2019 `mtn` ours −1, theirs 0 → 0 (§25.4). Step P 422 → 425.

run1577 is whole on all 120 in both lines; no minted packet parts on either line now. run1575's take packet
parts on 27 builds ranges, 35 before (`TAKE_PINNED`). **Step P's census, 280 → 285 of 1,053 lines** (§23.7,
`PACKETS_SCORE`): the builds line agrees on run1247, run893b, run958b, run984b and run984c, and parts on fewer
ranges on 92 more packets, none on more. The pool's speed rows on golden chapters forty (882) and 135 (930,
parked 3994b) agree with the normalize.

**Item 4226 moved two.** Units 129 → 189 and guys 129 → 6537: `check_units@009371d0` and `check_guys@00937430`
step a `Leader` (`0x6eec`) from `leaders` (`0xe3a390`) while below `0xe789dc`, nine of `Leaders::list`'s ten
slots, and a bird is slot 9's (§16). The sampling on 128 made two Wild Birds (`TypeIndex` 402, `9/0` and `9/1`);
the original makes them too and walks neither. Value diff on 129 (run1582): units ours 1,147 ranges, theirs 1,107;
guys ours 389, theirs 375, the birds' 40 and 14 → the stream's counts on both, every minted packet's guys line
whole. **Step P's census, 285 → 314** (`PACKETS_SCORE`): on 106 of 107 packets the guys line's ranges become the
stream's count, whole on 28; the units line is whole on run1161. ~~Units on 189 have no packet; on 987 the first
parted unit range is a path stack's `size` (ours 10, theirs 50), the original's high-water allocation against
ours' current length (parked 4226a).~~ Item 4228 below.

**Item 4228 moved one.** Units 189 → 3166, none of 0..299 parted (111 before). A packet on 189 (run1586) parts on
1 of 1,127 units ranges: range 303, unit `1/6` (`TypeIndex` 50, a Citizen), `path.size` ours 10, theirs 20,
`path.length` 6 on both. `Stack<PathData>` (`list`, `size`, `length`, `increment`) gets one `init@0046d720` on a
unit, `Unit::init@00612100:382`'s: `size` 10, `increment` 10. Every writer that lengthens a unit's path afterwards
is `push@0046d820` or its inlined twin (`Unit::find_path@005fb910:161`, `Unit::do_group_move@005e79a0:247`,
`Unit::do_air_physics@005e86d0:145`). At `size <= length` each calls `increase_size@0046e8c0` by `increment`. A pop
or a clear moves only `length`, so `size` is the unit's high-water path length, rounded up to a block of 10. The
emitter rounded the current length instead. The crate's `orders::PathStack` holds the size. It derefs to the
nodes, and every call that changes the length raises `size` the way the pushes would. The two `grouppath` swaps
install a scratch stack and give the unit its own back. Value diff on 189: `path.size` ours 10 → 20, theirs 20;
the line whole. On 987 (run1583) units become whole (range 177's 10 | 50 agreeing). On 3246 and 4030 the old
first range (range 167, 20 | 60 and 10 | 60) agrees; their next is item 4230's.
**Step P's census, 314 → 318** (`PACKETS_SCORE`): the units line becomes whole on run893b, run958b, run1186b and
run1383, and parts on fewer ranges on 92 more packets. run1460 parts on two more (1872 → 1874). Three of our units there are compared
out of step with theirs (ours walks 2,275 ranges, theirs 2,380), against one aligned range (`0/2`) now agreeing.

**Item 4229 moved two, each to whole on all 24,000.** Goods 3246 → 24,000: §13's arm 5, `Animal::work@005d7330`'s
herd arm, had no counterpart; leader 1 saw an animal of good 19's herd before any footprint cell of the good, so
neither footprint arm marked it. Value diff on 3246 (run1584): good 19 `ever_seen` ours 0x00, theirs 0x02 → 0x02 on
both. Cities 4030 → 24,000: `City::new_caravan@00739750`'s bit is the partner's index in its owner's cities
(`Unit::do_trade@005ed270:479, 637` pass `BuildData +0x72`), and the crate passed its global index (`docs/CARAVAN.md`
§7.3). Value diff on 4030 (run1585): city 0 `traded_with[1]` ours 4 (city 2's bit), theirs 2 (leader 1's city 1) → 2
on both. No minted packet parts on either line now. **Step P's census, 318 → 421** (`PACKETS_SCORE`): the cities
line agrees on 77 more packets and the goods line on 30 more; the goods line parts on one more range on four (run1484,
run1487, run1496, run839) and on run1575's take, each a walk whose units line already parts on most of its ranges.

**Item 4230 moved one.** Units 3166 → 3596, none of 0..299 parted. On 3166 (run1587) record 14 (`1/14`) holds the
first `TRADE_ROUTE`, and `TradeOrder::walk_data@00483260` hands over three ranges the emitter left out: the
flags byte, `TargetOrder`'s `ox`, `whom`, `uid` (`+0x8..+0x12`), and `oxx`, `whose`, `started`, `loaded`, `uid2`
(`+0x14..+0x26`), as written by `Unit::add_trade_order@005e4dc0` and `do_trade@005ed270:276`–`:278`. Value diff
on 3166: 2000, 1, 0; −1, −1, 0, 0, −1 on both, and the line whole. Second, a caravan's road stack (`+0x10`) is
built by `Caravan::Caravan@0073d1e0` with `increment` −1 (a `char`), which `increase_size@0046e8c0` takes as a
doubling. Its `size` is the high water of `find_road@00688a40`'s and `astar_caravan_road@00685990:329`'s pushes,
surviving `clear_road` and the slot's reuse (`Caravans::init_caravan@0073e1f0`). `do_trade:501`'s
`operator=` raises the caravan's path to it (`Caravan::road_size`, `PathStack::assign`). Value diff on 3246
(run1584): `1/14`'s `path.size` ours 50, theirs 64 → 64. On 4030 (run1585) units part on 1 of 1,507 ranges, down
from 804 (§24.5). **Step P's census does not move** (`PACKETS_SCORE`, 421 with item 4229). The units triple moved
on 84 packets, none to whole or from it (`docs/journal/2026-11-14-item-4230.md`).

**Item 4231 moved one.** Groups 2746 → 6781, none of 0..299 parted. On 2746 (run1588) group record 65 parts on
`role` ours 0, theirs 0x40110, and `new_speed` and `speed` ours 0, theirs 34. It is the Scout `1/0`'s slot,
which `Unit::get_goody_box` pushes on 2745 (`push_group` copies into slot 65 and kills the Scout out of slot 66)
and orders at `QUEUE_FIRST`. **The direction**: the original acted. `Group::action_move_near@00704990`'s
`QUEUE_FIRST` arm asks `this` for `get_num_cap` (`704ebe`, between `set_up_insert` and `action_halt`), and on a
record with an `id` and fewer than four members that is `normalize` whole (`docs/GROUPS.md` §3.4). run1589's packet
at 2745 under `step4.py` names the writes: `find_role` 0x40110 and `normalize`'s tail 34, under that call. The crate
left the call out. Value diff on 2746: 0x40110, 34, 34 on both, and the line whole. **Step P's census does not
move**: the groups triple's parted count fell 2 → 1 on three melee packets (run1438, run1457, run1460).

**Item 4234 moved one, twice.** Units 3596 → 4030 → 6537, none of 0..299 parted; units now part where guys do. On
3596 (run1590) record 16's second order is a `CAST_SPELL` (`UNPACK_MERCHANT`, 0x290, untargeted), and
`CastOrder::walk_data@004860a0` hands over three ranges the emitter left out: the flags byte, `TargetOrder`'s `ox`,
`whom`, `uid`, and `x`, `y`, `paid`, `spell` (`+0x14..+0x24`, raw). Value diff on 3596: 0; −1, −1, 0xffff; −1, −1, 0,
0x290 on both, and the line whole. On 4030 (run1585) record 14 (`1/14`, the caravan) parts on `unit_masks`, ours
262152, theirs 262664: `Unit::do_trade@005ed270:470` sets `0x200` on the unload (`loaded` 1 → 0, ahead of the decoy
test), `add_trade_order@005e4dc0:29` and `end_trade_route@005e3bd0:18` clear it, and the transport hand-overs copy it
(`Unit::trade_unloaded`, `docs/CARAVAN.md` §7). Value diff on 4030: 262664 on both, and the line whole. **Step P's
census does not move**: the units triple moved on 36 packets for the cast and 25 for the bit, none to whole or from it
(`docs/journal/2026-11-14-item-4234.md`).

**Item 4238 moved two, with one rule.** Units 6537 → 6907 and guys 6537 → 7273, none of 0..299 parted. On 6537
(run1591) both lines part on the same six figure records: `1/0` (Scout, TI 69, two figures), `1/12` (Citizen, TI 50)
and `1/14` (Caravan, TI 59, three), every one walking on tick 6536. `last_x`/`last_y` part, and `last_z` on the last
two. Ours is one step behind the figure's point, theirs is on it: range 187 `last_x` 7824, 7848, `last_y` 21648,
21672. Tick 6536 is player 1's age (`cover=1`: `Leader::gain_tech`'s notice arm, `Units::operator[]` first entered
there). **The direction**: the original acted. `gain_tech@006dcb60:2376` seats every unit of the leader where it
stands, through `Unit::set_new_location(u, x, y, 1, 1)`, and its `param_3` hands each figure to
`Guy::set_new_location(…, 1)` (`:66–70`), which copies the point into `last_x`/`last_y`/`last_z`; `param_4`'s
`Guy::set_angle(…, 1)` writes `last_angle`. The crate's `Sim::age_snap_units` took the facing and the bodies and left
`last` out. run86's test had shown the same on the original's dump (all 22 figures placed on its age block 6937),
but it read theirs only. Value diff on 6537: the original's `last` on all six, and both lines whole. **Step P's
census, 421 → 422** (`PACKETS_SCORE`): the guys line agrees on run1236 (33 ranges parting → 0) and parts on fewer on
run1238c (7 → 1) and run1264b (20 → 12); the units line parts on fewer on run1236 (149 → 116) and run1238c (4079 →
4073). Nothing else moved.

**Item 4242 moved one.** Groups 6781 → 8206, none of 0..299 parted. On 6781 (run1592) group record 64 parts on
`role` ours 0, theirs 0x150c00, and `new_speed` and `speed` ours 0, theirs 26. It is army 1/1's group: the three
Longbowmen `1/24..1/26` (TI 177), born on tick 6780 and pushed into the army there (`num` 3, `stamp` 6780, the other
18 fields agreeing). **The direction**: the original acted. `Army::add_unit@006f9f40`'s push arm hands the new slot
to `Army::add_group@006f8c00`, which writes the record's `army` and then calls its vslot `+0x8`, `get_num_cap`
(`6f8dae`; ECX the pool base plus the record's offset), and on fewer than four members that is `normalize` whole
(`docs/GROUPS.md` §3.4). The crate's push arm counted the captains itself and called nothing. Value diff on 6781:
0x150c00, 26, 26 on both, and the line whole. **Step P's census does not move**: the groups triple's parted count fell
14 → 13 on run1391 (East Indies, the Mongols at Medieval, 4174); nothing else moved.

**Item 4243 moved one.** Units 6907 → 7195, none of 0..299 parted. On 6907 (run1593) theirs walks 1,648 ranges and ours
1,639, parting from range 784, record 24: a Longbowman of army 1/1 (item 4242's three) on a `GROUP_ATTACK_TO`.
`GroupMoveOrder::walk_data@004855c0`, which `GroupAttackToOrder::walk_data@00482510` calls whole, makes five walks:
the virtual base's flags byte, `MoveOrder`'s `x`..`off_y`, then `GroupOrder::walk_data` inlined, and last `in_group`
(`+0x68`); the emitter walked the first two and stopped (the layout and the story: item 4243's journal). Value diff on 6907: record 24's three ranges theirs `05`; 24, 1, 0x697990, 0, the move's
angle; 0, on each of three members (nine ranges) → the same on both, and the line whole; `id` 0x697990 is
`(64 + 6906 × 10) × 100 + 0`, group record 64's. **Step P's census does not move** (`PACKETS_SCORE` 422): the units
triple moved on 49 packets, every one only in that slot and with ours' range count toward theirs and never past it,
none to whole or from it; run1293 (East Indies, the Romans at Medieval, 3606) parts on 120 ranges where it parted on
7,180.

**Item 4251 moved one.** Units 7195 → 7273, none of 0..299 parted. On 7195 (run1600; step R's record, §25.4, names the
same range) theirs and ours walk 1,697 ranges, three parted from range 832: records 27, 28 and 29, player 1's
Longbowmen (TI 177), `unit_masks` (`+0x68`) ours 0x40000, 0x4000a, 0x4000a, theirs 0x40004, 0x4000e, 0x4000e. Bit
`0x4` is `Unit::set_in_danger@005fcfb0`'s latch, which the crate keeps (`Unit::in_danger`) and the emitter left out
(the list under §18 named it "not emitted", clear on every unit of frame 91). Value diff on 7195: the three on both,
and the line whole; ours' state held the bit already, so the emitter is the whole change. **Step P's census does not
move** (`PACKETS_SCORE` 422): the units triple moved on 70 packets, every one only in that slot and only in its parted
count, which fell on each (run1266c, East Indies, 7581 → 7561, the most); none to whole or from it.

**Item 4253 moved two** (units 7273 → 8281, guys → 10541; CITIES §6.5).

**Item 4257 moved two** (units 8281 → 10541, builds → 14312; CITIES §6).

**Item 4260 moved two** (units and guys 10541 → 11884; a trackless crew figure's head, §16, §25.4).

**Item 4263 moved two.** Units 11884 → 12537, guys → whole: a type change's seating writes `last` (§16, §25.4).

**Item 4266 made units whole on all 24,000.** On 12537 record 62's `GUARD` of 1/61 hands over `GuardOrder::walk_data@00486550`'s
three ranges (flags; `ox`, `whom`, `uid`; `dx`..`retry`, the post raw), which the emitter left out; ours held the same
values. Step P's census does not move (75 packets' units triples; run1575's 2964 → 408 parted).

**Item 4262 made builds whole on all 24,000.** `BuildData::wonder` (`+0x76`) is the entry `Wonders::init_wonder`
returned to `Build::activate`'s wonder arm; ours wrote −1 always. On 14312 (§25.4) the Pyramids `1/2023` −1, 0 → 0.
Step P 453 → 455.

## 24.4 Where each first parting is (diff-backed)

A packet on each first parting's frame (runs 1579 to 1585), our walk under the pump to it, its twelve lines held range
by range (`the_minted_packets_name_each_first_parting`, `MINTED_PACKETS`). The first parted range, decoded by the
line's field reader where it has one:

| line | frame | run | record, field: ours, theirs |
|---|---|---|---|
| units | 1 | 1579 | unit 0 `flags`: 65 (0x41), 73 (0x49); 2 of 1,077 ranges |
| groups | 61 | 1580 | group record 1: `role` 0, 262416 (0x40110); `new_speed` 0, 34; `speed` 0, 34; whole since item 4222 |
| builds | 100 | 1581 | building 2000 `queue[k]`: type 0, 50; `cost[0]` 0, 27; whole since item 4222 |
| guys | 129 | 1582 | 389 ranges against 375 (units 1,147 against 1,107): two birds on slot 9, which neither line walks; whole since item 4226 |
| units | 189 | 1586 | unit `1/6` `path.size`: 10, 20 (`path.length` 6 both); 1 of 1,127 ranges; whole since item 4228 |
| units | 3166 | 1587 | record 14's `TradeOrder`: three ranges theirs walks, ours not (1,352 against 1,355); whole since item 4230 |
| groups | 2746 | 1588 | group record 65: `role` 0, 262416 (0x40110); `new_speed` 0, 34; `speed` 0, 34; whole since item 4231 |
| units | 3596 | 1590 | record 16's `CastOrder`: three ranges theirs walks, ours not (1,437 against 1,440); whole since item 4234 |
| units | 4030 | 1585 | record 14 `unit_masks`: 262152, 262664 (bit 0x200); 1 of 1,507 ranges; whole since item 4234 |
| groups | 6781 | 1592 | group record 64 (army 1/1): `role` 0, 1379328 (0x150c00); `new_speed` 0, 26; `speed` 0, 26; whole since item 4242 |
| units | 6705 | 1861 | the unqueue's file (item 4265), record 0's `FollowOrder`: three ranges `FollowOrder::walk_data@00486b50` walks, own `oxx`..`uid2` first, ours none (1,823 against 1,826); whole since item 4884 (`docs/RECGAME.md` §9.5) |
| units | 6907 | 1593 | record 24's `GroupMoveOrder`: three ranges theirs walks after the move, ours not (1,639 against 1,648); whole since item 4243 |
| units | 7195 | 1600 | records 27..29 `unit_masks`: 0x40000, 0x40004 (bit 0x4, `in_danger`); 3 of 1,697 ranges; whole since item 4251 |
| units, guys | 7273 | 1597's record | record 30 (`1/30`, a Scholar, TI 52) figure `angle` and `last_angle`: 0x55555555, 0 (`Unit::go_inside`'s `set_angle(0, _, 1)` snap); 1 of 1,692 and 1 of 560 ranges; whole since item 4253 |
| units, builds | 8281 | 1597's record | the University `1/2018`'s chain, two Scholars (TI 52) `1/30` then `1/42`: building `inside_down` 42, 30; record 30's −1, 42; whole since item 4257 |
| units, guys | 6537 | 1591 | `1/0` figure 0 `last_x` 7824, 7848, `last_y` 21648, 21672; six figure records on each line (6 of 1,546, 6 of 511); whole since item 4238 |
| goods | 3246 | 1584 | good 19 `ever_seen`: 0x00, 0x02; whole since item 4229 |
| cities | 4030 | 1585 | city 0 `traded_with[1]`: 4, 2; whole since item 4229 |
| leaders | 1 to 4030 | all | leader 0's long range at +0x1cc: ours 0, theirs `ffffffff` (`hire_who`, unheld); ~~+0x10: ours 0, theirs 0xc7 on 1 and 0x105 on 4030~~, `score`, on the line and agreeing since 4159r15a (§20; item 4159) |

**The world on the start** has no packet: the first boundary is frame 0's `end_frame`. run1579's `@dumpall` on 0 prints
record 3201 before frame 0's tick (the hook's frame −1). Of its fifteen sections, section 8 alone parted, `danger[0..8]`:
ours 1887436801, theirs 2995557468. **Ours was the zeros' sum** (`0x70800001`: Adler-32's low half 1, 28,800 zero bytes),
so the original acted, not ours: `Game::run@00584590:721` calls `GameDaemon::calc_danger` once past `build_game` and
`Leaders::init_production_script`, before the first frame, and nothing on the built start did (item 4218). The built start
now runs it (`Setup::calc_danger`, the last of `from_lobby`'s steps), and the fifteen sections and the whole, 823986248,
are the record's (`the_world_is_the_original_s_on_the_start_by_section`, `WORLD_START_DANGER`; its red half clears the
rows and parts on section 8 at the zeros' sum). The world line is the original's on all 24,000 frames.

## 24.5 How it was established, and what it has not established

The hook's site, its arguments and the call's place in the frame are read from the export and the listing
(`process_turn@0093ef10` lines 532 and 539, `do_frame_solo`, `Game::loop`). The pairing and the values are diff-backed
by §24.2. The fold is tested on the host (`checksums_test.c`, red with the frame clause dropped). The reader is tested
on synthetic records.

Not established:
- Whether a non-playback game's sets pair the same way. The solo arm calls `check_all` once a turn, with no read loop.
- The parted lines' causes: each is a parked row of `docs/journal/2026-11-13-item-4214.md` (4214a to 4214h; 4214e
  closed by item 4209, 4214a and 4214h by item 4218, 4214b and 4214c by item 4222, 4214d by item 4226, 4214f and
  4214g by item 4229).
- A captured city's `BuildData +0x72` in its new owner's list: the crate counts the owner's earlier cities in its own
  vector, dead ones too (`Sim::city_index_in_owner`); no capture on the minted game reaches it.
- Arm 5's reader, `Sim::animal_is_seen`'s `ever_seen` test, is not wired (parked 4229a).
- A captured wonder's `BuildData::wonder` (`+0x76`): `Wall::swap_team` re-creates the building, and whether the new
  owner's list takes it is not read; the crate keeps the census's list (item 4262). No capture on file captures a wonder.
- ~~Units on 189 and guys on 6537: no packet stands on either frame (parked 4226a, 4226b).~~ Units on 189: run1586,
  whole since item 4228 (4226a closed). ~~Guys on 6537 and units on 3166: no packet stands on either (4226b).~~
  Units on 3166: run1587, whole since item 4230. ~~Guys on 6537 and units on 3596: no packet stands on either.~~
  Groups on 2746: run1588, whole since item 4231. ~~Units on 3596, guys on 6537 and groups on 6781: no packet stands on
  any of them.~~ Units on 3596: run1590, whole since item 4234. ~~Units and guys on 6537 and groups on 6781: no
  packet stands on any of them.~~ Units and guys on 6537: run1591, whole since item 4238. ~~Units on 6907, groups on
  6781 and guys on 7273: no packet stands on any of them.~~ Groups on 6781: run1592, whole since item 4242. ~~Units on
  6907, guys on 7273 and groups on 8206: no packet stands on any of them.~~ Units on 6907: run1593, whole since item
  4243. ~~Units on 7195, guys on 7273 and groups on 8206: no packet stands on any of them.~~ None needs one: step R's
  record holds every frame's ranges on the open lines (§25.4, item 4248).
- A guard of a building: `Group::action_guard`'s building arm is a seam, so the guard walker's `TargetOrder` is always a
  unit's (item 4266); no record holds a building guarded.
- ~~`GroupPatrolOrder::walk_data@00482c70`'s walk is not ported~~ (it is since item 5546, `docs/RECGAME.md` §215.6): the flags byte, four bytes of `PatrolOrder`'s (offset not
  worked), `x_pos` and `y_pos` (`SimpleArray<Coord>`), then `GroupOrder`'s tail as a grouped move walks it. ~~The emitter hands a
  `GROUP_PATROL` its type and node byte alone; no packet on the minted game holds one (parked 4243a).~~ The four bytes
  are `waypoint` (`+0x3c`).
- ~~An aircraft's figure 0 under the age's seating: `Guy::set_new_location`'s air arm climbs `z` toward the ground
  plus 1000, at most 30 a call, before `last_z` takes it. `Sim::age_snap_units` leaves `airframe` alone (item 4238);
  no packet holds an airborne aircraft on an age tick.~~ Built and diff-backed on run2900 and run2914 (item 5582,
  `docs/RECGAME.md` §230): the climb is a helicopter's alone, the copy every aircraft's.
- The leader's `+0x68 & 0x100` carry across a `QUEUE_FIRST` move's halt, which `get_num_cap`'s answer gates
  (`704ec1`–`704eea`): the crate keeps no such bit (item 4231).
- ~~Whether 3246's `1/14` `path.size` (ours 50, theirs 64) is `Unit::do_trade@005ed270:501`'s
  `Stack<PathData>::operator=` (4228a).~~ It is: §24.3, item 4230 (4228a closed).
- ~~Record 14's `unit_masks` bit 0x200 on 4030 (ours 262152, theirs 262664). `do_trade@005ed270:470` sets it on an
  arrival; its clearers are not counted (4230a).~~ Counted and built: §24.3, item 4234 (4230a closed).
- The road stack's size where a search is resumed (`find_road_restore`, no ends pushed) and where `build_road`
  answers 0 after a fresh start. Neither is on a packet.
- `Game::run@00584590:722`'s `GameDaemon::update_all_seen`, the call after `calc_danger`, is not run on the built start
  (item 4218). Every section of the world line agrees on the start without it; what else it writes is not compared.
- What parts past a line's first parting outside `DIAG`. On every packet past frame 0 the world line agrees, and so
  does items since item 4209.
- ~~Walls, ammo and deaths, which have no emitter. On this game they stay at Adler 1 on both sides to 4030 on every
  packet.~~ Compared on every frame since item 4355 (§8, §24.3): empty on both sides on all 24,000. Not established: any
  of the three on a walk that holds an element, which no state oracle on disk prints per frame (item 4351's playback
  of the 2017 sample is the first that can).

## 25. Step R: the open lines' ranges, on every frame (item 4248)

Each parity item took one packet on its frame (run1592: 494 s to 6,785), and the frames only rise. This section is
one playback that keeps, for every due `check_all` set, every range the fold takes on the lines our walk does not yet
hold. A frame of it is a packet's stream on those lines, read without a capture.

## 25.1 The hook

`tools/trace/ranges.h`, built under `-DRON_RANGES` beside `-DRON_CHECKSUMS` (`--tracer-def RON_CHECKSUMS
--tracer-def RON_RANGES`). Three entry stubs:
- `CheckSums::check_all@00936560` opens a set and records the thread that runs it.
- `CheckSum::walk_function@00936ff0` (`__thiscall (start, end)`, `ret 8`), the fold every walk hands its byte
  ranges to.
- zlib's `adler32@005089d0`, kept only from the call that returns to 0x937587: `check_groups` folds eight words it
  copies to a stack local there.

The fold and the zlib stubs pass the entry's esp, as §24.1's stub does. A range belongs to the line whose value
`check_all` logs next, the attribution `checksum.py` uses. Lines in `RNG_MASK` are copied into the set's buffer at
the fold's entry, so a stack local's bytes are the ones folded. Those lines are 0 to 7: units, builds, walls, ammo,
deaths, groups, guys, leaders; cities to world are whole (§24.3), and the world alone would double the record. Each
range keeps its site, start, length and bytes. The set is written only when §24.1's hook calls it due. A frame's many
calls on an unmoved state cost a copy and no write.

The record is `rontrace.ranges` beside the exe, and `ranges.h`'s header states its layout. Per set: the sixteen
words, the frame, the place and the caller, then the entries, then the bytes. A set that does not fit (2^20 ranges or
64 MB) is flagged and empty. Past `RON_RANGES_CAP_MB` (20,480, the queue's ceiling) the hook writes nothing more.
`I_RNG` (INFO 36) at detach gives the sets, the overfull ones, the megabytes written and whether the cap stopped it.

## 25.2 The readers

- `tools/trace/ranges.py <record> summary | check [--hook <rontrace.log>] | slice --frame F --out DIR | compare
  --frame F --stream <stream.tsv>`.
  - `check` re-sums every kept line of every set against the set's own word, and with `--hook` holds the sixteen
    words against another take's K_CSUM sets.
  - `slice` writes a frame as `checksum.py` writes a packet: `stream.tsv` (owners named from INDEX.tsv) and
    `values.tsv`. `packet_stream_in` reads it unchanged.
  - `--frame` is the logger frame, our `sim.frame`; the set is the first of trace frame F − 1 (§24.1).
- `rondata::trace::ranges` is the same reader in Rust. `diff::checksum_frames::record` holds the record
  (`RON_RANGES_RECORD`, default `~/ron-golden/run1597/map-14/rontrace.ranges`), asked through
  `testenv::experiment` since item 5032, so the fixture audit counts its three tests. Under test,
  `Record::open` refuses a path `experiment` never handed out.
- **A record past two billion bytes is kept in pieces** (`tools/trace/split.py`, DECISIONS 149 §1):
  `rontrace.ranges`, `rontrace.ranges.1`, `rontrace.ranges.2`, …, a gigabyte each, because the archive's in-place
  compression takes no file of 2^31 bytes or more. The pieces in order are the record, byte for byte; both readers
  open them as one, and a record's bytes and SHA-256 in `docs/RUNS.md` are the concatenation's (`split.py --check`).
  `tools/gamelog/filerun.py` splits a take's record when it files the take; `split.py --join` is the undo.

## 25.3 The record (diff-backed)

run1597 (`RUNS.md`): the minted file to 24,000, 1,957 s launch to exit. **5,722,729,936 bytes**: 24,004 sets on trace
frames −1 to 23,999, 112,985,285 ranges, 3,912,624,706 bytes of the original's memory, none over, the cap not
reached.
- **The kill did not fire**: every set's frame, place and sixteen words are run1578's, 24,004 of 24,004
  (`the_ranges_record_is_the_hook_s_take`, `RANGES_TAKE`). The hook perturbs nothing the checksum sees.
- **Every set's ranges are its words**: on all 24,004 sets each of the eight lines re-sums by Adler-32 to the set's
  word (`ranges.py check`, 35 s). The test re-sums one set in 97 (`RESUM_EVERY`).
- **The first act**: on trace frame 90, run1597a's and run1597's 2,794 ranges are run1562's packet stream
  (`stream-3201.tsv`) byte for byte: line, owner, site, length and bytes. Only the start differs, a heap address in
  another process.
- **The record is every packet's stream**: on run1562's packet and each of the 15 minted packets (runs 1579 to
  1593), every range of lines 0 to 7 has the packet's site and bytes, in order
  (`the_ranges_record_is_each_packet_s_stream`).
- Mutations: one added to Adler's high half turns the take's test red; dropping one-byte ranges turns the packets'
  test red.

**A test reads a slice, and the record goes cold** (item 5036; DECISIONS 173 §5, 174 §3).
- **The lister.** Under test, `Record::first_of`, `Record::ranges` and `Record::sets` (the field is private behind
  it) write a row each to `<RON_FIXTURE_AUDIT_DIR>/<pid>.sets`: `first` (the set found, or `-`), `body` (the set
  whose ranges were read) and `headers` (every header handed out: the hook-take test and `sample.rs`' window). A
  row names the record's path, the set's index and the test, once a process. The gate globs only `*.tsv`, so the
  rows never enter its fixture list.
- **The slice** (`tools/trace/slice.py --audit DIR --write`): `rontrace.ranges.slice` beside the record, in the
  record's format, keeping **every header** and the ranges of every set a `body` row names, plus every set the
  slice there already kept. Header word 4 is `SLCE` and word 5 the record's truncation; a set left in the record
  carries flag 2 and no ranges. Every header is kept (96 bytes a set) so `first_of` and `sets` answer as the
  record does on any frame. `Record::ranges` refuses a header-only set by its frame, so a test that asks a new set
  fails loud. `slice.py` reads what it wrote back against the record, byte for byte, and against the rows
  (every asked set kept) before it renames it in; `--check R --audit DIR` does both on a standing slice.
  **A wide reader's record stays whole**: past `--max-share` (half) of the record's bytes no slice is written. A
  slice is kept in gigabyte pieces past two billion bytes (`split.py`; `.slice.1`, …) and goes under the
  archive's LZFSE, since the records stand about ten to one under it.
- **The listing, 2026-12-04**: the whole rondata suite under the lister (2,914 tests) wrote 70,879 `body`,
  70,373 `first` and 35 `headers` rows over 62 records, 250 GiB raw and 25.6 GiB allocated. **46 are narrow**:
  23.3 GiB allocated, their slices 13.26 GiB raw and **1.62 GiB allocated** (56 files). **16 stay whole**, 2.3
  GiB: the sample's ranges tests (runs 1678 to 1786, 91 % to 95 % of each record), the two combat windows
  (`oracle-a`, `oracle-b`, every set), the demand's ranges (run1686) and five records of a few megabytes whose
  headers alone pass half. run2007 and run2009 have no reader.
- **The freeze, 2026-12-04** (item 5038): the 46 sliced records under `freeze.py`, 224.6 GiB raw, 23.29 GiB
  allocated → 1.21 in 41.7 minutes, each SHA-256 read back before its pieces went; 44 of the 46 are the
  SHA-256 `docs/RUNS.md` gives that take (the two codex lab records have no row there). By
  `tools/disk_inventory.py`: the ranges records 28.4 → 6.2 GiB allocated (the 16 whole, the slices, the frozen
  and the takes filed since), the archives 126.3 → 104.4.
- **The door.** `testenv::experiment` hands out `<record>.slice` for a `rontrace.ranges` where one stands, and the
  audit's row names the slice. `RON_RANGES_WHOLE=1` asks the record, for the run that lists a new set.
- **The cold record** (`tools/trace/freeze.py`): the pieces in order go through `zstd -T0 --long=31 -19` to
  `rontrace.ranges.zst`; the compressed file is decompressed again and its SHA-256 held against the pieces';
  `rontrace.ranges.frozen` keeps the SHA-256, the bytes and each piece's length; only then do the pieces go. It
  refuses a file not named `rontrace.ranges`, a piece with a second name, a record with no slice (`--unsliced`
  for one no test reads) and a slice that does not read back. `--thaw` writes the pieces at their lengths and
  removes the `.zst` only after their SHA-256 is the note's.

## 25.4 The score: a parity item's first act is a diff

The parity items whose first act needs a capture: every one before, none now on this game. The open lines' first
partings on run1578 (§24.3), read off the record by our walk under the pump (`the_ranges_record_names_each_first_parting`,
`RECORD_PARTINGS`), where each was booked to take a packet:

| frame | line | record's ranges, ours, parted | first parting: range record field: ours, theirs |
|---|---|---|---|
| 7195 | units | 1,697, 1,697, 3 | 832 27 `collide_frame..play`: `unit_masks` 262144 (0x40000), 262148 (0x40004); whole since item 4251 (run1600's packet the same) |
| 7273 | units | 1,692, 1,692, 1 | 891 30 guy: `angle` and `last_angle` 1431655765, 0; whole since item 4253 (the scholar's seating `set_angle(0, _, 1)`) |
| 7273 | guys | 560, 560, 1 | 279 30 guy: `angle` and `last_angle` 1431655765, 0; whole since item 4253 |
| 8206 | groups | 544, 544, 1 | 91 67 `id..march`: `ox` 30552, 0; `oy` 21144, 0; whole since item 4255 |
| 9810 | groups | 550, 550, 1 | 76 64 `id..march`: `role` 1379328 (0x150c00), 1379331 (0x150c03); whole since item 4258, and the line whole on all 24,000 |
| 8281 | units | 1,909, 1,909, 2 | 842 30 `myhits..launch_frames`: `inside_down` −1, 42 (the University 1/2018's chain; builds 856 2018 `inside_down` 42, 30); whole since item 4257, both lines |
| 10541 | units, guys | 2,549 and 776, 2 each | 570/571 and 160/161 14 guy: the Caravan 1/14's crew (guys 1, 2) `last_angle` 682461312, 968792448; whole since item 4260 |
| 11884 | units, guys | 2,459 and 776, 3 each | 1570 and 463 56 guy: the Hoplites 1/56..1/58 upgraded on a walking frame, `last_x` 38275, 38297; `last_y` 21337, 21325; whole since item 4263, guys on all 24,000 |
| 12537 | units | 2,405, 2,396, 784 | 1539 62 `guys.length`: 1, 4 — theirs' range is `GuardOrder::walk_data`'s flags byte (`00486573`), record 62's second order, a `GUARD` of 1/61 ours did not walk; whole since item 4266, and the line whole on all 24,000 (14312's row too) |
| 14312 | builds | 1,370, 1,370, 1 | 1258 2023 `gather_down..infiltrate2`: `wonder` −1, 0 (player 1's Pyramids, TI 0x20e); whole since item 4262, and the line whole on all 24,000 |

On each frame leaders parts at its long range, +0x1cc (+0x10, `score`, until 4159r15a), as §20 and §24.4 say. Builds' 7383 row, record 2019's `mtn`
−1 against 0, left with item 4244, and builds is whole on the record at 7383 and 8206. 8281's, building 2018's `inside_down`
(the garrison's head), ours 42, theirs 30, went with units' there: item 4257 emits the chain in the order of entry,
and builds next parted on 14312. **Item 4262 made builds whole on all 24,000**: `BuildData::wonder` (`+0x76`) has three
writers, `Build::init`'s −1, `Build::activate`'s store of the entry `Wonders::init_wonder` returns, and `Build::close`'s
−1 (`docs/AI.md` §75.3, CITIES §1.1); the emitter wrote −1 on every building, so the original acted. **Item 4255 moved groups 8206 → 9810** (`CHECKSUM_FRAMES`). Record 67 is player 1's slot 3. The Longbowmen
`1/39..1/41` (TI 177) left it after its move on 8171, and its `num` is 0 on both sides by 8205. Theirs zeroes its
`ox`/`oy` on 8206, the frame player 1 pushes into slot 65 (`last_group` 67 → 65). **The direction**: the original
acted. `Group::equals_group@00708000` calls vslot `+0x4` (`Group::get_num`) on `last_group`'s record after its
`normalize`, and `get_num`'s empty arm zeroes `ox`/`oy`. The crate normalized the slot and never called it
(`docs/GROUPS.md` §36.2). After the fix it is 0/0 on both sides, and groups is whole on the record at 8206 and 8281.
The next first parting was 9810: army 1/1's record (64). Both sides list the same 21 members, and only `role` parts,
by the low bits 0x3. Unit 30 is not a member. **Item 4258 made groups whole on all 24,000.** Theirs' record 64 reads
18 members and `role` 0x150c00 on 9809, and 21 members, `role` 0x150c03 and speed 25 on 9810. The three that joined
are the Hoplites `1/56..1/58` (TI 132, land; read off the record's `type` range), whose role adds hoplite and melee (0x3). **The direction**: the original acted.
`Group::add@00714350`'s in-use arm ORs each member's type `role` (`UnitType +0x2c8`) into the record's `+0x34` as
it lists it. On 18 members `get_num` does not normalize, so `find_role` never ran there. The crate's `seat_add`
did not OR the role (`docs/GROUPS.md` §3.4). After the fix both sides read 0x150c03. The same OR takes one
groups range off each of three Step P packets: run1294 record 80, `role` 0x150d00 against 0x155d00; run1320b
record 66, 0x150c00 against 0x150c0c; run865 record 68, 0x92400 against 0x92410.

Measured on the tree after item 4243,
which made units whole on 6907 (run1593). Before it the record's 6907 showed what 4243's packet showed: units nine
ranges short (1,639 of 1,648), first at range 784.

**Parity's leaders row (item 4317; `LEADERS_AGREE`, DECISIONS 138 §2).** Our leaders line taken on every frame of
run1578 against the hook's word: **it agrees on 2,941 of 24,000 frames** (run1577: 109 of 120). It parts on 0, 100
to 109, 159 to 315, 320 to 329, 383 to 389, 1097 to 1099, 1305 to 1309, 1378 to 1576, 1839, 2357 to 2359, 2564,
2712 to 2719, 2881, 2920 to 2929, 3008, 3127 to 3129, 3165 to 3169, 3286 to 3289, 3354 to 3359, and on every frame
from 3376. The record's first parted range on its first three (`RECORD_PARTINGS`):

| frame | ranges, ours, parted | first parting: range record field: ours, theirs |
|---|---|---|
| 0 | 267, 267, 16 | 0 0 `flags`, from byte 2: `00020000`, `800a0000` (`leader_flags` 0x2000007, 0xa800007) |
| 100 | 267, 267, 1 | 128 1 `flags`, from byte 2: `00000000`, `80000000` (`leader_flags` 0x3, 0x800003) |
| 159 | 267, 267, 1 | 0 0 `flags`, from byte 2: `00000000`, `80000000` (`leader_flags` 0x7, 0x800007) |

**The census** (a probe over all 24,000, reverted; past 300 one frame in ten; item 4317's journal): every parted leaf
is one of three families, and on frame 0 four setup leaves beside them.
- `leader_flags`, frames 0 to 14220, bits theirs holds and ours never writes (leader 0: `0x800000`, `0x80000`,
  `0x8000000`; leader 1 those and `0x1000000`, `0x4000000`): `0x800000` (the
  score's units dirty bit, §18's `Unit::init`/`Unit::close`, cleared by `compute_score`; the crate keeps it,
  `Score::dirty_units`), `0x1000000` (the tech dirty bit, `gain_tech`; kept, `PlayerTech::score_dirty`), `0x80000`
  (`Unit::think@005f6e40:85`, a unit whose type's word `+0x4` is 0x32 or 0x33, by the decompile; cleared at the end of `Leader::process` and
  `Leaders::process_all`), `0x8000000` and `0x4000000` (the building and research arms of `Build::activate`,
  `Build::finished`, `Build::close`, `Wall::activate`, `City::check_upgrade`, `TechType::set_research`,
  `gain_tech`; cleared at the head of `Leader::process`). Not read to the end: which of the last three's writers
  this game reaches.
- `reg_unpack_merch[1]` (`+0x5d8`), leader 1, 3380 to 11970: ours 1, theirs 0 first. *Left out when packed since
  item 4328, below.*
- `resources_controlled` (`+0x850`), leader 1, 3780 to 23990: ours 0, theirs 1 first. It alone holds the line
  parted from 3780. *Counted since item 4324, below.*
- On frame 0 only: `ally_mask`, `defense`, `reg_cities[1]` and the two `encrypt` bytes on leader 0, and the same
  but `defense` on leader 1. Theirs' setup `check_all` holds them, and our walk's frame 0 does not yet.

**Item 4320 emits the two bits the crate keeps** (`Sim::leader_flag_words`): `0x800000` from the score's units bit and
`0x1000000` from the tech bit, each cleared where `compute_score` clears it. **run1578 goes from 2,941 to 3,006 of 24,000**
(+65), and run1577 from 109 to 118 of 120. Inside 300, run1578's parted frames go from 152 to 142 (0, 101, 160–299) and
run1577's from 11 to 2 (0, 101). The value diff:

| frame | before | after |
|---|---|---|
| 0 | 16 parted, first `flags` byte 2: `00020000`, `800a0000` | 16, first `flags` byte 3: `02000000`, `0a000000` (byte 2 agrees, `0x8000000` stands) |
| 100 | 1, `flags` byte 2: `00000000`, `80000000` (leader 1) | whole |
| 159 | 1, `flags` byte 2: `00000000`, `80000000` (leader 0) | whole |
| 101 | (inside 100–109) | 1, leader 1 `flags` byte 2: `80000000`, `88000000`: `0x800000` agrees, theirs' `0x80000` alone |
| 160 | (inside 159–315) | 1, leader 0 `flags`, the same `0x80000` |
| 7195, 7273, 8281 | 2, `flags` byte 2: `00020000`, `80020000` | 1, leader 1 `+0x850` (`resources_controlled`): `00000000`, `03000000` |
| 11884 | 2, `flags` byte 3: `02000000`, `03000000` (the tech bit) | 1, leader 1 `+0x5d8` (`reg_unpack_merch[1]`): 6, 5 |

The minted packets (`MINTED_PACKETS`): run1587 (3166) and run1581 (100) come out whole on leaders. On run1600 (7195) the
line goes from 2 parted ranges to 1, and the first is now `+0x850`. On run1591 (6537) ours now holds `0x1000000`, so the
flags range parts on theirs' `0x4000000` and `0x8000000` alone (`03000000`, `0f000000`). On run1592 (6781) byte 2 agrees
and `0x8000000` remains (`02000000`, `0a000000`). The next islands part on `0x80000`, the `Unit::think` bit this crate
does not hold.

**Item 4324 counts `resources_controlled`** (`+0x850`). `Leader::plan_strategy@006b9620:1206`–`1222` is an inlined
`BitMask<44>::count@0047cd40` of the leader's `rare` (`+0x6d98`): the bit count of its six bytes, with `flags & 1` as
an empty cache that `BitMask::clear` sets and the count itself rewrites. `Leader::gather@006ce280` copies the cache
with the mask. The crate already held `rare` (`Ledger::rare`), and the line already agreed on it, but the census
wrote 0. **The direction: the original acted.** Theirs' word holds the count, and ours wrote a constant. No mask
writer was added. **run1578 goes from 3,006 to 19,006 of 24,000** (+16,000), and run1577 stays at 118 of 120. Inside
300 nothing moves (142 parted frames), because `rare` is empty there. The value diff (`RECORD_PARTINGS`; leader 1's
`+0x850`, range 129 at `+0x848`):

| frame | before | after |
|---|---|---|
| 7195, 7273, 7383, 8206, 8281 | 1 parted, `+0x850`: `00000000`, `03000000` (ours 0, theirs 3) | whole (3, 3) |
| 12537 | 1 parted, `+0x850`: `00000000`, `06000000` (0, 6) | whole (6, 6) |
| 14312 | 2 parted, first `flags` byte 3: `02000000`, `0e000000` | 1, the same `flags` range |
| 9810, 10541, 11884 | 1, `+0x5d8` `reg_unpack_merch[1]` | unchanged (4, 3; 5, 3; 6, 5) |

The minted packets: run1593 (6907) and run1600 (7195) come out whole on leaders. run1591 (6537) and run1592 (6781) go
from 2 parted ranges to 1, the `flags` range alone. The held packets (`PACKETS_SCORE`) go from **458 to 466 of
1,053 lines**. Eight packets come out whole on leaders: run1001d, run1007b, run1011c, run1011d, run1011e, run1015b,
run985b and run991d. 23 more part on one range fewer, and none parts on more. `resources_controlled` leaves every
`PACKET_LEAF_PARTINGS` row it was in.

Of the census's families, what was left on run1578 after item 4324: `leader_flags` (`0x80000`, `0x8000000`, `0x4000000`) to 14220,
`reg_unpack_merch[1]` from 3380 to 11970, and frame 0's setup leaves. Not established: the 4,994 parted frames
listed span by span (the score test prints their count, and inside 300 their spans). By the census they end at
14220, but no take has listed them. Also not established: a `flags & 1` cache that disagrees with its bytes. The
crate counts the mask itself, and every writer the export shows keeps the two together (`clear` sets 1, `gather`
copies both, the count rewrites it).

**Item 4328 leaves a packed merchant out of `reg_unpack_merch`** (`+0x5d4`, `int[64]` by region).
`Leader::plan_strategy@006b9620:654`–`660` counts a unit whose type is 0x3d, 0x3e or 400 into `merchants`
(`+0x984`), and into its region's slot only while the unit's `unit_masks & 0x80000` is clear. That bit is the
packed bit: `Unit::init@00612100:376` sets it at birth for a type with `+0x2b8 & 4`,
`SpellType::cast_pack@00670be0:46` sets it, and `SpellType::cast_unpack@006709c0:55` clears it. The crate holds it
whole (`combat.packed`); only the census ignored it, under a comment calling it a seam. **The direction: the
original acted.** Theirs' slot skips the merchant fresh from the market, still packed; ours counted every merchant.
**run1578 goes from 19,006 to 23,594 of 24,000** (+4,588); run1577 stays at 118 of 120, and inside 300 nothing moves
(142 parted frames). The value diff (`RECORD_PARTINGS`; leader 1's range 129, `+0x5d8` at `+0x5d0`):

| frame | before | after |
|---|---|---|
| 9810 | 1 parted, `+0x5d8` `reg_unpack_merch[1]`: `04000000`, `03000000` (ours 4, theirs 3) | whole |
| 10541 | 1, the same: 5, 3 | whole |
| 11884 | 1, the same: 6, 5 | whole |

The minted packets (`MINTED_PACKETS`): run1590 (3596; ours 2, theirs 0) and run1585 (4030; 3, 1) come out whole on
leaders, each from 1 parted range. The held packets (`PACKETS_SCORE`) go from **466 to 467 of 1,053 lines**: run973g comes out whole on leaders
(271 ranges, 1 → 0), and 38 more part on one range fewer, none on more. `reg_unpack_merch` agrees on all 226 slots
the packets print, and leaves every `PACKET_LEAF_PARTINGS` row it was in (§23.4's table row struck to 0).

**What is left on run1578, every frame, bit by bit** (item 4328's census, a probe reverted whole; before the build,
4,994 parted frames): `reg_unpack_merch[1]` alone held 4,600 of them, 3376 to 5375 and 9376 to 11975. The other
406 are `leader_flags` and frame 0's setup leaves:
- ~~`0x80000`: leader 0 on 160 to 315; leader 1 on 219 frames to 14245.~~ Item 4332, below.
- ~~`0x8000000` and `0x4000000`: leader 0 on 0 and 297; leader 1 on 33 and 13 frames to 14608.~~ Item 4333, below:
  raised after the leader's step (`Build::activate`, `Wall::activate`, `Build::close`, `City::check_upgrade`,
  `gain_tech`; `Build::finished:115`), cleared by the step.
- Frame 0: the 16 ranges, as above.

**Item 4332 holds `Unit::think`'s citizen bit** (`leader_flags & 0x80000`). Its one writer is
`Unit::think@005f6e40:84`, a captain of TI 0x32 or 0x33 (reached from `do_idle`); its one clear is a live slot's
last statement in `Leaders::process_all@006ed2a0:75`, before the objects run, so a checksum sees it on a frame a
citizen idled. **The direction: the original acted**; the crate kept no bit. **run1578 goes from 23,594 to 23,965
of 24,000** (+371); run1577 from 118 to 119 of 120. Inside 300: 142 → 4 parted frames (0, 167, 202, 297). Value
diff (`RECORD_PARTINGS`, `flags` byte 2): 101, leader 1, ours `80`, theirs `88`; 160, leader 0, the same; both
whole after. Minted: run1586 (189) whole on leaders (leader 0's `00`|`08`). `PACKETS_SCORE` **467 → 482**: 15
packets whole on leaders, 32 more on fewer ranges, none on more. 35 frames were left (item 4333, below).

**Item 4333 emits the two stats bits** (`wall_stats_dirty`, `unit_stats_dirty`; cleared at `process_all:39`, `:43`).
**Ours acted**: `gain_tech`'s unit arm raises `0x4000000` only for `is(MILITIA 0x42, 0)` (`6dd988`). run1578 23,965 →
23,999 (byte 3, ours|theirs: 167 and 297 `02`|`0a`, 202 `03`|`0f`, 14312 `02`|`0e`, all whole); journal 4333.

**Item 4340 closes frame 0: run1578 23,999 → 24,000 of 24,000, run1577 119 → 120 of 120; the leaders line is
whole on the minted game.** The setup's 16 ranges, ours|theirs: byte 3 `0e`|`0a` (`Leader::init` lays the tree
down in place; the bits are kept, and the dump-built start births a unit at `type_speed`, run972's Bantu Citizens
31, Scout 42); leader 0's `defense` 0|2 (`Build::init`/`activate` are ungated: a human's moves); `ally_mask` 0|1,
0|2 (`Leader::init:178`'s own bit, `:229` each ally under `reveal_map`); `reg_cities[1]` 0|1 (`City::init`'s add on
an unsized census); `resource_cap[0..5]` 0|1,120 (`:289`, `commerce_cap[0] << 4`). All whole; journal 4340.

**Item 4457**: a bonus nation's free epoch at setup is a `gain_tech` (`Leader::init@006e3930:544`), so both stats
bits rise (`:2313`). Row 140's Dutch seat (run1725, setup, range 128, byte 3: ours `0b`, theirs `0f`): leaders
whole.

## 25.5 How it was established, and what it has not established

The sites and calling conventions are read from the listing (`walk_function`'s prologue and `ret 8`;
`check_groups`' call at 0x937582, cdecl; `check_all`'s prologue). The attribution, the record and its values are
diff-backed (§25.3). The buffer logic is tested on the host (`ranges_test.c`, red with the mask cleared).

Not established:
- Any game but the minted Great Lakes one. Another lobby's record is one take: the same line with that recording,
  checked the same way against its own hook.
- Ranges on lines 8 to 14. They are whole on this game (§24.3) and the mask leaves them out. `-DRNG_MASK=…` widens
  it, and the world line alone is about 295,000 bytes a frame.
- Whether a fold outside `check_all`, or on another thread, ever reaches `walk_function` during a set. The hook
  drops both. Every set's lines re-sum to its words, so none was dropped from a kept line in this take.
- The `this` of each range's walker. `checksum.py` tracks the live walker frames and the hook does not; a slice
  writes it as 0. No reader of the Rust side uses it.
- That a slice serves a test the listing run did not run. The lister writes what a run reads; a test filtered out
  of that run, or one whose sets move with a later fix, finds its set header-only and fails by name. The remedy
  is `freeze.py --thaw`, a run under `RON_RANGES_WHOLE=1` and `slice.py --write`.

