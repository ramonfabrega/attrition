# Two outside readings of the tests' design, and the pass's verdicts (2026-12-29, evening)

*The `steer` row on Fable 5.2. The design read is `docs/TEST_PERFORMANCE.md`, "One walk a game", and
`docs/DECISIONS.md` entry 223, at `2704e8c91`. **Astra** (Codex, GPT-6) and **Neon** (Gemini) each read it alone
and wrote a note; neither saw the other's. The notes are
`~/Library/Caches/attrition/handover/astra-for-steer-1229.md` and `neon-for-steer-1229.md`, outside git. Both
read source and ran no game; Neon also scanned the committed scores. The rulings are entry 224. Addresses are
at `2704e8c91`, in `crates/rondata/src/` unless rooted.*

**How to read the last column.** *Re-read* means the pass opened the address and the claim holds there.
*Two readers* means both found it alone and the pass did not open it. *One reader* is that reader's word and
nothing more; the lane building item 5767 was given each of those to check, not to trust.

## The claims

| # | claim | by | address | verdict |
|---|---|---|---|---|
| 1 | The scorer never ticks the last frame of a recording, and reads over only ahead of a tick | both | `checksum/playback.rs:172-201` | **re-read**; adopted, 224 §2 |
| 2 | The end's walk goes to our close or 64 frames past the original's; the forty-fifth asks 24,000 with every prediction −1, so reaches state 24,065 | both | `diff/game_end.rs:676-684`; `diff/held_forty_fifth.rs:191-200, 2751-2785` | **re-read** (the walk); two readers (the forty-fifth); adopted |
| 3 | The arms, gates and orders held apply and tick their last frame | both | `diff/held_forty_fifth.rs:2865-2878`; `diff/held_orders.rs:483-539` | two readers; adopted |
| 4 | The forty-sixth's files test clamps to the row's parting as found, a fourth horizon | Neon | `diff/held_forty_sixth.rs:2879-2883` | one reader; told to the lane |
| 5 | `Stream::pump` takes a command's seat through the recording's slots; `Stream::push` takes the play, after an encode and decode | both | `input.rs:74-77, 1820-1830` | **re-read**; adopted: the commands of both paths are compared in order, a check that stays |
| 6 | A walk that only pumps loses the one exercise `push` and the codec's round trip have | Astra | `input.rs:1820-1830` | one reader; the lane says where they are still exercised |
| 7 | Gates look ahead of a frame's packages; arms compare clones on either side of one command, no tick; a clone of a preloaded stream leaves the frame queued | Astra | `diff/held_forty_fifth.rs:2865-2958`; `diff/held_orders.rs:543-604` | one reader; told to the lane |
| 8 | The twinned arms are four live trajectories and no rider | both | `diff/held_orders.rs:489-495, 559-610`; `diff/held_thirty_ninth.rs:2616-2649` | two readers; adopted, 224 §3 (a fork) |
| 9 | `coverage`'s long test walks capture windows and no held-out game; the held-out families are 9,160 CPU-seconds, not 10,997 | both | `diff/coverage.rs:4195-4219` | **re-read** (the file names no held-out game); 223 §2 amended |
| 10 | `handlers` ticks nothing: a join of the original's digest with the takes and the pins | Astra | `diff/handlers.rs:69-111, 244-287, 377-409` | **re-read**; adopted: a reader |
| 11 | The fixture audit is test-only code in rondata, so a walker outside the tests cannot call it and no other binary writes a row | both | `lib.rs:436-438` | **re-read**; adopted, 224 §4, §5 |
| 12 | The client's, the sim's and the sweeps' tests read documents, sources, the export's index and the emulator's tables through plain opens | both (Neon's list, Astra's guards) | Neon §1.2.1; `crates/sim/src/docs_guard.rs`, `no_float.rs` | two readers; adopted: no verdict kept yet |
| 13 | What tells the walker what to look at or where to stop changes the row and is not one of the four hashes | both | `diff/held_forty_fifth.rs:2803-2807, 2894-2901`; `diff/held_gates.rs:1699-1753` | two readers; adopted: the ask is in the key. The lane's draft already had it |
| 14 | A receipt, a directory's first entry, a summed log, a zbuffer's presence are branched on | both | `diff/held_out.rs:2170-2203, 16982-17196`; `lib.rs:509, 535-547`; `artdata.rs:2145` | two readers; adopted: absences in the key |
| 15 | The stride is not in the key; a sparse row and a dense one would share it | both | the design, part 3 | adopted, 224 §6 |
| 16 | Environment variables change what a walk or a test does | Neon | Neon §1.2.2 (about forty named) | one reader; adopted as a requirement of the gate's script, 224 §9 |
| 17 | 34 of 1,725 parted lines disagreed on fifteen states or fewer, 9 on one; five games wholly so | Neon | every `Score` in `diff/held_*.rs` | Neon's scan, not run again. **Re-read** two: row 76 (`diff/held_out.rs:30909`), `leaders` on 3971 alone; row 90 (`:24825`), `units` and `guys` on 4021 alone |
| 18 | A sparse walk aliases an open row's first parting by up to fifteen states | Neon | `diff/held_out.rs:25263-25298` | one reader; moot today (368 of 368 whole) and ruled: an open row is dense |
| 19 | The ground guard is a test-only `Drop` and vanishes from a walker outside the tests | Astra | `diff/setup.rs:1846-1888` | **re-read**; adopted: its count goes in the row |
| 20 | One shared red proves one path: a reader of own openings alone is red beside the old test on a mutant of one | Astra | `diff/held_forty_fifth.rs:2896-2927` | reasoning; adopted, 224 §7 |
| 21 | The forty-third asks no opening of some rows and reads refused presses instead, so one "opened" bit is unsound | Astra | `diff/held_forty_third.rs:2930-3009` | one reader; for the lane that moves that battery |
| 22 | The post-46 guard reads each battery's module for its rows' markers | Astra | `diff/held_out.rs:6683-6783` | **re-read** (`leaf_places`); adopted, 224 §10 |
| 23 | Row 2087's ranges test checks every state 6201 to 6452 on a take of its own | Astra | `diff/held_out.rs:22201-22248` | one reader; adopted, 224 §10 |
| 24 | The gate's lock serialises gates against each other and nothing else; a reflex beside a gate oversubscribes the host | Neon | `tools/gate_run.sh:50-51`; `tools/resource_budget.py:33-62` | one reader; adopted as a requirement, 224 §9 |
| 25 | The client's binary is capped at four slots, against the design's "twelve wide" | Neon | `tools/isolated_tests.py:605-606` (Neon wrote `:463`) | **re-read**: `min(test_threads, 4)`. Neon's measure, one binary, 912 tests: 204 s four wide, 144 s twelve; two tests of over a minute end the run alone. Not run again |
| 26 | One process walking 368 games needs each game dropped, rows streamed and `MallocLargeCache=0`; an unfrozen trace is read whole | Neon | `tools/test_runtime.py:130-136`; `trace/log.rs:79` | one reader; told to the lane, which measures the peak |
| 27 | A panic unwinds a scope; an abort, an overflow of the stack or a hang ends every game's walk | Neon | `diff/game_end.rs:759` | one reader; told to the lane: a row for every game or red |
| 28 | Test binaries hold the worktree's path (10 and 43 places); the plain `rondata` binary holds none | Neon | its own `strings` over `.claude/worktrees/gate/target/release/` | Neon's measure, not run again; bears on sharing rows across trees, which nothing yet needs |
| 29 | Tests that need a second trajectory or a second policy, by name | Astra | its §4, six rows and four bullets | one reader; the list a fork's registry starts from |

## What the readers disagree on

Nothing of substance. Astra would keep sparse walks as "a separately accepted limitation" with dense
equivalence; Neon calls the stride unsafe for a landing. The pass keeps the stride on three terms (224 §6) and
has not ruled which lines are dense at a landing.

## What neither reading established

Neither ran a game, a mutant or a clock. Whether the two stream paths give the same commands on the
forty-fifth's eight files; the riders' cost in one walk; the sums' cost a line; the peak of one process with
riders on; whether the walker's executable is the same bytes in two trees. The first four are the lane's
measures.

## Owed by the readers

- **Neon** sent both of its owed pieces at 15:58 −05:00, after the pass had read its note once: the client's
  tests four wide against twelve (row 25), and the gate's script, `tools/gate.py` at `b5d7aae1f` on
  `neon/gate-1229` with twelve tests of its own, each seen red by Neon. The script is unread here. Its third
  live run stood beside the lane's walk (load 30 to 39), so a clock either took in that hour is a ceiling.
- **Both**: the attack on the finished system (223 §6.4), each alone, before any old test goes.

## The gate's script, read (added the same evening)

One Opus 5.6 reader, `tools/gate.py` at `b5d7aae1f` and its twelve tests, against entry 224; its report is
`~/Library/Caches/attrition/pass-1229e/gate-reading.md`, outside git. *Probed* is the reader calling the
module's own functions with stubbed subprocesses in a temporary directory. The verdicts are entry 224 §13.

| finding | how known | the pass |
|---|---|---|
| the walker's exit is computed and the landing reads only the errors' list: every row printed, then a kill, is green and kept | probed | **re-read** at `tools/gate.py:1079-1084` and `:1230` |
| a row holding a game's name alone passes and is kept; naming no walker is green; no walker is tied to the commit | probed | reader's |
| a test binary's verdict is kept by default, no switch; the sim's discovered fixtures are one file | read | **re-read** at `:1551-1557`; against 224 §5 |
| `pass` with no commit named skips the checkout and writes the caller's HEAD | probed | **re-read** at `:1645-1655` |
| the row's key hashes the paths a manifest names; what the walker opened never enters it | read | reader's |
| one stride a run; no dense row answers a sparse request; the pass's check of a kept sparse row misses a line that parts and stays parted | read | reader's |
| a row a spot check finds wrong stays kept and the next landing is green on it | probed | reader's |
| with admission off, the timeout and the memory ceiling go; a reflex waits for admission without bound | read | reader's |
| 17 of 19 small mutants pass the twelve tests | run by the reader, in memory | reader's |
| the script's command line and row do not match item 5767's draft walker: every row would read as missing | read | expected; item 5769 aligns them |
