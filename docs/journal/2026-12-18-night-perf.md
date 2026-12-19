# night-perf: a replay's long tail of walks, and what three times would take

*2026-12-18 · the `night-perf` row (cbdcf1e7), Claude Fable 5.2, with two builders on Opus 5.5 · branch
`worktree-att-night-perf` off `6125ab724` · no item number; settled by `steer`. The measurements, the profile
tables and the builders' own logs are `~/Library/Caches/attrition/night-1223/night-perf.md` and `perf/` beside it.*

## What was asked, and what the profile said

The brief: make replaying a game several times faster with not one byte of state changed, three times a good
night. The reference game is the thirty-third's row 69 (eight seats, the Huge map, whole to 24,000 states), scored
by `score_recording` against run2585's take.

Before any change it read 68.7 s, 1,043.3 G instructions. **The sim's tick is 63 % of it, the scorer's twelve sums
37 %, reading the original's take under 1 %.** Inside both, nothing holds a tenth: the largest inclusive blocks are
the pathfinder's search (10.8 %), the target search (6.9 %), a figure's record bytes (6.3 %), and then a tail of
forty functions between 0.3 % and 3 %. The tick already steps a live unit in 0.85 µs.

Two facts shaped everything after:

- **The roster only grows.** A dead unit keeps its slot, so the reference game ends with 6,836 units in
  `sim.units` and 1,999 open (899 buildings, 709 alive). The largest single lines of the first profile were
  walks "over every unit" asked once a unit a frame.
- **No record is unchanged between two states**: every figure's animation clock moves each frame, so the scorer
  cannot skip a record it hashed last state. A per-record cache of the sums was the first design considered and
  it is dead on that fact.

## The measure

The host ran at load 12 to 199 all night (three other rows, a whole gate in the `gate` tree, my own corpus runs),
and wall, user seconds and cycles all moved with it: the same binary read 64 s and 88 s an hour apart, and the
corpus oracle read 624 s on the base tree and 758 s on a faster one. **Every figure here is instructions retired**
(`/usr/bin/time -l` on the binary itself), which did not move by more than 0.3 % between runs of one binary.

## What landed

Each change but one keeps the code it replaces as a reference and asserts the fast answer against it under
`cfg(test)` at the call, so every test of the crate checks it on every call it makes; each assert was seen red on
a named mutation of the fast path before its commit. The one is the world line's cell records, held by a test of
their own against the named ranges' walk. None of the asserts is compiled into the corpus (the sim is a plain
dependency there): the corpus compares sums with the original's.

Mine, in the tick (the reference game, cumulative): 1,043.3 G → 925.9 G, −11.3 %.

| change | where |
|---|---|
| a reused building number is asked of the slot table, not of every later building | `units/store.rs` |
| the rally arm asks the live heroes, not every unit ever born | `combat/fight/stats.rs` |
| the animation clocks file the units by leader once a frame, not ten times | `units/anim.rs` |
| the ring search reads each ring from a table and keeps one list for its cells | `combat.rs`, `combat/fight/acquire.rs` |
| the repair search asks each building once for its place in the circle | `orders/jobs.rs` |
| a hero walk asks one leader's heroes (`find_hero_unit_of`) | `units/slots.rs` and its five callers |
| the wonder backstop finds the wonder buildings once a frame | `ai/ai_census.rs` |
| a site probe reads a leader's j-th city without building the list | `cities/location.rs` |
| a hero type's record comes from a table made once a tick (`TypeRows`) | `units/slots.rs`, `spells/cast.rs` |
| a lone figure is marked in danger without the squad's list | `combat/fight/delivery.rs` |
| the CEO's range and sight ask the owner's heroes | `combat/fight/stats.rs` |

Builder B (Opus 5.5), the pathfinder and collision, −2.0 % on its own tree: the validity memo open-addressed
(`PathMemo`, printing and comparing as the map it replaces), a probe's slots in fixed arrays, a block copy read
sixteen rows at a time.

Builder A (Opus 5.5), the scorer, −13.0 % on its own tree, eleven commits: the terrain height under a figure
memoised twice (by the sloped triangle's five inputs, and by point with the corner grid's three writers
invalidating); the groups line's pool-slot holders found once a walk; Adler's short ranges buffered to the
16-byte kernel (4 % on its own); the leaders walk dispatching a leaf by its index where it matched 205 names;
`BuildLook::piece` asked once a key a state; garrison squads walked without a list.

And one more of mine after the corpus profile: the world line's cell records built in step, a record at a
time (905.3 G → 894.7 G on the reference game, more than twice that share on the corpus), with a test that
gives every field of every cell a value its neighbours lack. No sim test had parted the streamed cell record
from the named ranges on a field: two swapped bytes left all 3,104 green.

## The whole

| | base `6125ab724` | the branch | |
|---|---:|---:|---:|
| the reference game | 1,043.3 G | 758.9 G | −27.3 %, 1.37× |
| the corpus, 159 score tests, every row as pinned | 51,795 G | 39,750 G | −23.3 %, 1.30× |

The corpus is not the reference game. Sampled across the oracle's six threads, the sums are 51 % of the
corpus' working time and the tick 48 % (37 and 63 on the reference game): a small game carries the same
fixed-size lines as a Huge one, so the leaders line is 12 % of the corpus and the world line 9 %. My ten tick
changes read −11.3 % on the reference game and −5.2 % on the corpus; the builder on the scorer was redirected
to the leaders line on that profile.

## What did not work, and is not in the tree

- **The build profile.** Incremental off with 16 units reads −1.1 % instructions, one unit −3.7 %, fat LTO −3.7 %,
  thin −1.2 %. Not worth a lane's incremental rebuild.
- **Sorting key tuples** in place of `sort_by_key` through the roster (the buildings' walk order, a leader's
  units by number): +0.3 % instructions. The stable sort already finds the sorted run in one pass; the tuples
  only add two copies.
- **A lazy walk of a cell's chain in the ring search**: `valid_target` can write (a capture attempt), so the
  cell's list has to be whole before the first candidate is asked. The list stayed; only its allocation went.
- **`core::sibling_reads` counts call sites.** A `cfg(test)` reference that repeats a call to `Sim::active` is a
  second site of the family and turns the lister red; the reference shares one closure with the fast path.
- Builder B measured four more changes inside the 0.3 % noise and committed none of them.
- **Summing the world line's rows apart**: each writer of the collision grid marking its row (three sites behind
  private fields), an unmarked row's sum taken by Adler's linearity. −0.6 % on the reference game: some 300
  blocks change a state, spread over most of the 90 rows, and the walk it replaces costs 38 ns a block already.
  A cache also carries a false-green risk the walk does not (a missed writer serves a stale sum that agrees).
  Of the world line's 828 KB a state 14 % changes; of the leaders line's 234 KB, 83 % (eight 27 KB images, each
  touched by a few bytes).

## What three times would take, and ten

Not established by this row, argued from its measurements:

- **Inside one replay there is no three.** After tonight the tick is about half and the sums half of a shorter
  corpus, each a long flat tail (the units walk 18 % of the work, the world line 11 %, the leaders line 7 %, the
  pathfinder's search 7 %). Another night of the same work is worth perhaps another tenth.
- **One walk a game** across the tests that replay it (the score, `game_end::`, the battery's own row tests):
  the suite's timings put the batteries' non-score tests at 1,504 s and `game_end::` at 788 CPU-seconds a gate,
  against 14,042 s timed in all. About a sixth, if every one of them rode the score's walk.
- **Choosing the games a diff can reach, by coverage**: measured and small. Mapping each of the 36 sim landings
  since `d471605f8` onto the 135 per-game line tables of 2026-12-16
  (`night-1223/perf/selection_estimate.py`), 21 landings touch a line every game executes and the mean landing
  would still re-run 78 % of the corpus' CPU. A sim change here is usually one more arm in a function every game
  enters.
- **Ten is a ruling, not an optimisation**: fewer games a gate, or fewer gates a landing. Nothing this row
  measured reaches it by doing the same work faster or once.

## Not established

- The corpus figure is the 159 score tests. The other tests that tick the sim were not measured.
- Wall time on a quiet host: the branch's corpus run read 434 s at load 9 to 11, the base's 624 s at load 12
  to 30, and the brief's 547 s was a quiet host's. Only the instructions compare.
- The whole gate was not run here; the settling row's is the first.
- `World` is `!Sync` since the height memos (two `Cell` tables behind `&self`). `Sim` already was, and the
  workspace type-checks; whether a memo behind `&self` belongs in the world is the reader's to rule.

## After the reader

The settling row's reader (Opus 5.5) found no blocker and six notes; four took a follow-up. Two reference
asserts could not fail and are deleted: the probe copies compared with the entries they were just read from
(the corner list and the block's cell-by-cell read above them are the checks that can fail), and the leaders
walk's index against a name its one caller takes from the same table (`leader_arms_answer_the_fields_they_name`
is the check). `TypeRows` was as long as the largest `TypeIndex` a record carries, 8 GB for an `i32::MAX`: it
holds indices to `u16::MAX` and leaves the rest to the walk, seen red with the cap five wider. A doc line left
above `cell_rows` went back to `CollGrid::get`.
