# The finished walk, read: five readers on six landings, and the pass's two walks

*The pass of 2026-12-30, night (`steer`, Fable 5.2), on the tranche on the tests (`8eb915eec..769586d0c`: items
5767, 5768, 5770, 5771, 5772, 5773). Five readers on Opus 5.6, a charter each
(`~/Library/Caches/attrition/pass-1248/charter-tests.md`), reading only. Their reports are
`~/Library/Caches/attrition/gates/pass-1248-reader-{a,b,c,d,e}.md`; an id below is a finding there, with its
lines. The rulings are `docs/DECISIONS.md` entry 225. This is no pass record of the ordinary kind: the acts were
not run and the ten landings of the tranche of 2026-12-29 are still unread, so the backstop's count stands.*

## What the pass ran

The gate tree's binaries at `769586d0c`, twelve threads, under the host's budget, no lane out; five readers
reading beside it, and for 25 s of the dense walk a build the pass started by mistake and stopped.

| the 368, one walker | wall | CPU-s | peak | instructions | rows |
|---|---|---|---|---|---|
| a landing's ask, `16 on units, guys, world, leaders, builds` | 258 s | 2,946 | 1.76 GB | 41.99 × 10¹² | 368, none red |
| dense | 448 s | 5,064 | 1.85 GB | 70.32 × 10¹² | 368, none red |
| `100000 on` all twelve lines | 232 s, its asks and two readers with it | not timed | 1.70 GB | not timed | 368, none red |

- **The cold dense rows are the gate tree's kept rows, byte for byte, 368 of 368** (`cmp`; a row of the landing's
  ask differs from its kept dense one, so the comparison can fail). The kept rows were left under
  `target/release/walks` by the drain's first whole gate; its second, at the same walker, walked no game: its
  readers are 174 CPU-seconds of a library of 15,384 (`gate-drain-1247b`, `measurements.jsonl`).
- **At a stride of 100000 on every line the readers are green**: `diff::held_all::tenth::the_rows_score_as_pinned`
  and `…the_rows_end_as_the_original_s_games_do` pass on rows that hold two states a line (`line | units |
  100000 | 2 | 2`). Readers A and B each found it by reading and named the run.
- **The drain's library by family**, user plus system: the old scores 4,504 in 273 tests; the old `game_end`
  841; the old arms, ends, gates and orders held 2,275 in 27; the batteries' other tests 1,297; `coverage`
  1,797; `golden` and `harness` 947; the pairs, words, melees and the sample 2,285; the rest 1,263; the readers
  174. The library took 2,094 s of wall, 7.3 cores on the mean. Beside it, one after another: the client 216 s,
  the four sweeps 692 s with their verifier on, the sim 125 s.

## The findings, and where each goes

`opened` says whether the pass read the line itself; a row not opened is the reader's alone. **To** names the
item whose lane is briefed with it, or says it stays a note.

| id | kind | the finding, in a line | opened | to |
|---|---|---|---|---|
| A2, B2 | BLOCKS the scores | no code makes a walk dense: `RON_WALK_STRIDE` is the shell's, any width over 1 is legal, no green prints it, and a pin a landing moves to whole passes sampled | yes, and run | 5776, 5769 |
| B5 | FIX-AFTER | `Row::sampled` holds a line's count to the row's own stride and never to the ask's | yes | 5776 |
| B1 | BLOCKS three tests | the "266 score tests" are 263 of the 368 and three of no battery (run2470, run2866, run2877), which no ask names | yes | 5776 |
| B3 | BLOCKS the ends | no reader holds `GAME_END`: `judge_ends` passes `(closed, closed)`; a stray `ENDS` line past run 2850 is counted by nobody | yes | 5776 |
| B4 | UNSETTLED | who won, and how, is seen red by no sim fault on a closed game; nor the chairs' reader by any | no | 5776 |
| A8 | UNSETTLED | the ground guard's count has no sim mutant on either side; all 928 bounds read 0 | no | 5776 |
| C1 | UNSETTLED | the handlers' count (49, 49, 49, 58) does not follow from the arms and was never red for 39 to 42 | no | 5776 |
| C2 | UNSETTLED | of the orders held, 43 and 44: the garrison, the member, the capital, the toggles and the typed line have no red on the old side; the Entrench's target and "its term's orders alone" on neither | no | 5776 |
| C3 | FIX-AFTER | the orders' readers do not notice a line the rider left out (`held_rows.rs:351`): row 2064 without its second `raze` is green | yes | 5776 |
| C4 | FIX-AFTER | `Held::enters` reads a row with no sums as a take that is whole, and a sparse row's parting up to 15 states late | no | 5776 |
| C9 | NOTE | a second `#[cfg(test)]` check left with the sums: the cached building piece against `BuildLook::piece` (`checksum/state.rs:60`) | yes | 225 §4 |
| A1 | FIX-AFTER | `target/release/walk` has two sets of bytes a commit: the workspace build turns on `rondata/test-load-memo`, `-p rondata` does not; a row of one is stale to the other | no | 5769 |
| A3 | FIX-AFTER | a walker older than `Cargo.lock`, a manifest, the toolchain or a registry crate is taken as current under `--lib` | no | 5777, built |
| A4 | FIX-AFTER | the install is in a row's key by path, length and time; 224 §4 asks for the hash of each file opened; and files no walk opens (a capture's cache in the root) make 368 rows stale | no | 5777, built |
| A5 | FIX-AFTER | a red row from a timeout or "too many open files" is kept as the answer until the walker's bytes change | no | 5777, built |
| A6 | NOTE | the head is made after the walk, off files the walk read before it | no | 5777, built |
| A7 | NOTE | a reader's red under `--lib` is "the walker is older than …" on every mutant, and no caught mutant | no | 225 §5 |
| A9 | NOTE | `&Sim` is not read-only: `Movement::coll_copies` is written behind `&self`, 26 functions reach it, and no rider calls one today | no | 5777, built |
| A10, B8 | NOTE | a kept row writes no `sums` lister row; the ends' two horizons; the chairs' reader counts no rows | no | notes |
| B6 | FIX-AFTER | tools keyed on the old names: `pass_acts.sh:138` would run 0 tests and exit 0; `repin_held.py` and `pin_found.py` parse a line only the old tests print; `release_gate.py:889` | no | 5769 |
| B7 | NOTE | a machine with no recordings passes all 92 readers with no row read; `the_asks_are_written` prints a count nobody compares | no | 5769 |
| C5 to C8 | NOTE | the arms' values were compared by rows and not by line; three hidden assertions held elsewhere; one refusal narrower | no | notes |
| D1 | BLOCKS a kept verdict | a library loaded by dyld is in no row, the emulator's among them (run by the reader) | no | 5778 |
| D2 | BLOCKS a kept verdict | a refused read is recorded as a file that stood, the errno dropped (run by the reader) | no | 5778 |
| D3 | BLOCKS a kept verdict | the record's variables are the runner's and not the tests': `RON_SHARE_WALKS unset` where 2,977 tests ran with it on | yes | 5778 |
| D4 | BLOCKS a kept verdict | a program found earlier on `PATH` moves no row (run by the reader) | no | 5778 |
| D5 to D9, D11 to D13 | FIX-AFTER | an exec in place; two spellings of a path; `moved` blind to a stat and a listing; no binary or selection in the record; one process without a record unnoticed; a new guard in rondata uncaught; the verifiers unmarked; nobody sees a list grow | no | 5778 |
| D10 | FIX-AFTER | the clock binary runs 0 tests under the recorder: "15 of 15" is 14 binaries and an empty one | no | 5778 |
| E1 | FIX-AFTER | a table row outside rows 908 to 1071 is asked by no part and counted by none (`grid.rs:399`) | no | 5775 |
| E5, E6 | NOTE | the hit test reads neither the terrain nor the camera; a scene kept on the frame, the selection and the page makes `a_closed_bar_s_map_is_clear_of_the_queue` vacuous | no | 5775 |
| E2 | FIX-AFTER | the easing the tests now step round has no reader in the shipped client, and LOAD GAME pays for it past frame 3200 | no | a note |
| E3, E4, E7 to E9 | NOTE | a comment that is wrong; a panic the old stage would have met; reds hidden behind a first red | no | notes |

**What the readers found clean.** No off-by-one on any horizon of the 368 rows (A). No rider writes the spine
today (A). The ground count is the old guard's quantity on the old guard's span (A). The 263 battery score tests
are held by the readers assertion for assertion on a dense walk (B, its table 1). Every pin of the late
batteries is one constant both sides read, or typed twice and equal today (C). The ends of 39 to 44, the arms and
the gates of 43 and 44 hold every assertion of their old tests, seen red alike on both sides (C). The client's
split and its stepped stage lose no assertion on today's files (E). **No reader constructed a state of the sim
on which an old test is red and its reader green**, other than a walk thinner than dense.

## What no reader did

Ran a mutant: the owed ones are named with their commands in the reports and are item 5776's. Read the forty-
sixth's readers, which do not exist yet (item 5774). Attacked from outside: that is Neon's and Astra's, by the
lines `~/Library/Caches/attrition/handover/steer-to-neon-1230.md` and `steer-to-astra-1230.md`.
