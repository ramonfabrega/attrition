# The pass of 2026-12-18, second: a battery's owed games taken, two levers on a lane's gate, and a seat with no item

*2026-12-18 from 15:15 −05:00, the `steer` row (401d6bb4) on Fable 5.2.
`commander` (Opus 5.5, row 67937fbc) handed over at `02fa813d9` after
twenty landings off the pass of 2026-12-18, drained whole
(`gate-drain-1223b.log`), no lane out: `Parity:` 264 of 264 whole, held
out 256 of 256, `Play:` 27 of 28. The charter was the drain's opener.
Decisions in entry 198. It spawned no reader and no fork, and took ten
games. `pass-1223/` below is `~/Library/Caches/attrition/pass-1223/`,
outside both archives. The pass before it is
`2026-12-18-fable-pass-thirty-third.md`. Ramon came onto the row at 15:47
and asked that no commander go out until he had talked with the pass.*

## For Ramon

- **Parity is whole on every closed battery: 264 of 264.** The new
  battery of eight came 6 of 8 whole. Its games were owed at the drain, so
  I took them in the pass; both open rows have a leaf on a desk.
- **The gate lane has no item left, and I minted none.** A lane's wait
  fell 52.8 → 40.9 minutes a landing. The four score seats landed 2.7 an
  hour, against 2.4 last tranche and 3.3 before the seat existed. I would
  end it as a gate lane; what the fifth seat becomes is yours.
- **Two changes to what a lane's gate proves** (entry 198 §2). A client
  lane that touches nothing the data crate is built from leaves the
  coverage tests to the booking gate. A lane that touches the sim runs
  two start tests more, 1.6 s. Say so and I put either back.
- **The keys: 269 of 403.** I ruled 43 entries out of the count once a
  test holds them: 40 script-editor entries no game reaches and 3 that
  open screens v1 cuts. That makes it 269 of 360.
- **Yours: the console's key.** Ours opens its console on a key where
  the original has two cheat entries that do nothing with cheats off.
  They stay unanswered unless the console moves.
- **The next battery** is the lister's eight behind a 40-second sweep of
  setting values no game has held. Yours to change until it is declared.
- **Your game**: `git pull` in the root checkout, then `cargo run
  --release -p client -- --record ~/play-1223.rcx --play`.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1223/
- **The tranche**: 128.81 USD at list, 6.44 a landing. The week read 55 %
  and Fable's own 10 at 15:58 −05:00; both reset 2026-12-19 11:00Z.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1223b.log`) | `gate exit 0` on `02fa813d9`, HEAD = origin/main; whole, 9 of 9, 27.9 minutes, release 23.8; 8 missing fixtures, run2582 to run2589; `gate-drain-1223.log`, the same tree with `--require-fixtures`, exit 2 on those eight alone |
| the row (`handover.py reap 67937fbc`) | the commander's row stopped and forgotten, its watcher stopped; no lane row and no builder tree stood |
| the lanes (`pass-1223/tranche.txt`) | 21 sessions over 20 items, 128.81 USD, 6.44 a landing; 52.2 minutes on the clock a session, 13.2 working and 38.9 waiting (own gate 25.4, other 7.8, suite 3.1, script 2.2, message 0.4); 40.9 waiting a landing; two DEEP (5359 at 329 k, 5371 at 312 k). The driver's table, drawn before 5377 landed, read 39.1 over nineteen |
| the tranche's clock (`gates/tranche-1223-workers.txt`) | first spawn 09:04:01, last merge 14:39:00: 5 h 35, 3.6 landings an hour on five seats; parity 6, client 9, the gate lane 5; the four score seats 15, 2.7 an hour |
| the gates (`pass-1223/gates.txt`) | 12 logs, 267.5 minutes: 2 whole, 10 scoped; 5 red (`game_end` on row 19's moved end; `start_walk` on 5371's region flags; the revert's packet naming at the merge pins, 6.3 minutes; the revert's `Checksum:` line at the guard, 2.6; the drain under `--require-fixtures`); admission 4,850 s summed, longest 1,275 |
| the acts (`pass-1223/acts.log`) | 15:41 to 16:20, 39 minutes: 0 damaged, 0 standing; the fold 0.2 GiB of 0.3; this tree's debug profile cleaned, 12.2 GiB; 124 → 128 GB free |
| the battery's takes (`pass-1223/chain-a.log`, `chain-b.log`) | run2582 to run2589, two chains from 15:44:21 to 16:04:17, 20 minutes; each exit 0, no relaunch, no page fault; last frames 17,052, 14,871, 24,000, 24,000, 10,070, 24,000, 7,331 and 24,000; `away.sh` read 999 s idle before the first launch |
| the battery as found (`pass-1223/score-33.log`) | 6 of 8 whole; lines 76 of 96; reach 97 % of states, 95 % in the first 6,001; rows 9, 49, 69, 89, 109 and 149 whole; row 29 parts on 14,237 (groups) and row 129 on 3,744 (units, guys, world); by start age 3 of 4 and 3 of 4 |
| the game ends (`pass-1223/pin-33.log`) | `GAME_END` 128 of 128 → 130 of 132: rows 9 and 89 over in ours on their ticks; row 29 not over in ours by the original's close on 14,871; row 129 over in ours on 6,010 against the original's 7,331 |
| the open rows' takes (`pass-1223/takes.log`) | run2590 (row 129, 3,740 to 3,994) and run2591 (row 29, 14,233 to 14,487): each exit 0 and equal to its file's other take on every shared frame |
| row 22 of the start sweep (`pass-1223/score-a-row022.txt`) | exit 2, `incomplete range capture`: run2581 is a window of ranges and the scorer wants the game whole. Its leaf stands as item 5378 reads it; the pass printed nothing more |
| the drift (`pass-1223/held-score.log`) | 159 tests green in 547 s; `repin_held.py`: nothing moved. The thirty-third's rows were skipped there, their takes landing under the walk |
| the draws battery (`pass-1223/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1223/held-seams.log`, `seam-table.txt`) | 32 tests green and the thirty-third's red inside the acts, its takes landing under it with no pin; walked again on the pins, green in 241 s. 264 walks, 2 open. One hook an open row enters and no whole row does: `found_enemy_armed` in `crates/sim/src/cities/rally.rs`, row 129, entered once, first on 3,744, its first parting |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 21 untimed tests timed; 3,272 tests, 14,042 s |
| the inventory (`pass-1223/inventory.txt`) | exit 1: the caches 27.1 GiB of 20, the project 230.5 of 220; the archives 126.6 of 140, the standing build trees 32.9 of 40; 128.5 GB free against a floor of 100 |
| act 8's scan | not run: the open count stands at 29 and no item books a capture against the list (entry 175 §6) |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the look (`pass-1223/look/look.log`) | seven stills at `02fa813d9`, each exit 0 in 1 to 3 s, `--logs` empty after; uploaded; each `cmp`-equal to the pass before's still of its name; none read |
| the freeze (`pass-1223/freeze-acts.log`) | the listing off the drain's lister rows, 1,003 files; 5 logs frozen, 0.05 GiB allocated freed; 44 skipped |
| the reap (`archive_reap.py`) | `plan` off the drain's audit refused: it read 8 missing fixtures. The last pass's quarantine was deleted on `gate-pass-1222` (2 files, 0.3 GiB). This pass's plan runs off its own gate |
| the side branches | `codex/client-fidelity`, `codex/gate-receipts`, `codex/sample-target-tracking`, `codex/tracer-hygiene`: each 0 ahead of the tip. Nothing to settle |
| the readers' reports (`pass-1223/gate-lane-53*-review.md`) | five, one a gate-lane diff, each "nothing blocks"; the fix-afters of each taken by the next landing, 5375's (the two-line marker of `held_out.rs`) inside its own |
| the guards (`tools/guard.sh`) | red once on the pass's own draft (the new script had no execute bit), mended; 34 of 34 after |

## The leaves, as they stand

| row | first parting | the leaf |
|---|---|---|
| 129 (thirty-third) | 3,744, units, guys and world | 15 ranges. The seam table names one hook on that state that no whole row enters: `found_enemy_armed`, an armed trainee coming out onto a point an enemy's unit holds. `who` 0's unit slot 255 (type 50) stands at (46,104, 10,536) in ours and (46,056, 10,440) in the original. Its order is type 1 with flags 4 in ours and type 10 in the original, which alone holds an attack record. `who` 3's unit slot 154 (type 132) at (46,086, 10,708) holds `up` 16 in ours and −1 in the original; `who` 0's slot 171 (type 50) the reverse. Four world ranges on two cells beside them |
| 29 (thirty-third) | 14,237, groups | seven ranges of one group record, 259: `num` 87 in ours and 88 in the original. The original's list holds one member more, 0x2a at byte 34, and every later member sits one place on; the offsets and positions shift with it. Units, ammo and guys part on 14,241 |
| 22 (the start sweep) | 0, nine lines | as item 5378 reads it: on state 1 ours holds no units, builds, cities, guys, items or goods ranges |

Rows 129 and 29 share no field. The types 132 and 50 are the two in the
thirty-second's row 114. The pass named no mechanism for either; the seam
table names where row 129's lane looks first.

## Rulings

- **A declared row's take is owed, never a missing fixture, and a pass
  that finds a declaration untaken takes and pins it** (entry 198 §3).
- **A lane's gate keeps `coverage::` only where its branch touches a
  path `rondata` is built from** (§2; parked 5363a).
- **A lane that moves the sim's source keeps the harness lobby's start**
  (§2).
- **Item 5375's clause stands**: a row lane that moves a row the
  original closes keeps `game_end::` (§2).
- **The thirty-fourth is the lister's eight behind a sweep of setting
  values** (§4).
- **The script editor's 40 entries and the three that open a cut screen
  leave P21's M**, built by item 5379; the default arm's six are acts;
  the console's two are Ramon's (§5).
- **The fifth seat stands empty with no item** (§6).
- **The client's second seat takes F15** (§7).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5381 the thirty-third's row 129 from 3,744 | rules, scoped; the first parity seat | row 129's first parting | the rally's `found_enemy_armed` arm against the order slot 255 holds in the original, off run2590 |
| 5382 the thirty-third's row 29 from 14,237 | rules, scoped; the second parity seat | row 29's first parting | which object member 0x2a is and what put it in the group, off run2591 |
| 5378 East Meets West at the Huge size | start, scoped; unseated | the start sweep's line, 40 of 41 | where ours' start stops on that lobby |
| 5383 the thirty-fourth | rules, whole; unseated | its line as found | the setting values no game holds, each to state 254 |
| 5379 the keys, P21 from 269 of 403 | input, scoped; the client's first seat, `main.rs` | P21's K of M | the two exclusions held by a test, M 403 → 360 |
| 5384 scrolling's gates, F15 | input, scoped; the client's second seat | the divergent rows of `Client fidelity:`, 8 | the original's scroll check on a packet against ours' gate |

Item 5380, the eight takes, was the pass's and is done.

## Built

- `tools/battery_takes.sh`: one chain of a declared battery's takes. Four
  items had copied it between gate directories.
- `tools/pin_found.py` and `tools/test_pin_found.py`: a declared
  battery's rows pinned as found from the score test's print; red with
  the closed game's last state off by one.
- `tools/release_gate.py`, `coverage_moves` and `SIM_START`, with two
  tests in `tools/explore/test_release_gate.py`: each red first, the
  first again with the drop disabled.
- `crates/rondata/src/diff/held_out.rs`: `owed`, and `paths` asking no
  take of an untaken declared row.
- `crates/rondata/src/diff/held_thirty_third.rs`: the eight rows pinned
  as found; `game_end.rs` and the start-age split re-pinned with them.
- `crates/client/src/play.rs`: `the_play_list_s_keys_cell_is_the_pin`,
  red on the cell as found, 185 against 269.
- `docs/RECGAME.md` §198 to §205 and `docs/CLIENT_INPUT.md` §78 to §81:
  stubs.
- `docs/RUNS.md`: run2582 to run2591.
- `docs/LOOP.md`: the lane gate's clause rewritten in place.
- This record; entry 198 and its index row; the tracks' paragraph (the
  pass of 2026-12-17's retired to its record); the journal's entry; the
  queue; the suite's timings and the rubric's row.
- `~/Library/Caches/attrition/handover/opener-commander-1224.md`.

## Not done, and said

- **No commander was spawned.** Ramon asked for a talk first. The opener
  is written and the queue is seated.
- **No leaf was read past its print.** The types 132 and 50 are numbers
  here.
- **Row 22's leaf was not printed again.** Its score needs a whole take
  and the pass gave it a window.
- **M is not moved.** Entry 198 §5 rules 43 entries out of it; item 5379
  builds the test and moves the pin.
- **Neither lever of §2 is measured.** The next tranche's count is the
  measure.
- **The fifth seat's cost is not separated** from four red booking gates
  and an empty parity seat.
- **Act 8's scan was not run**, for the reason in the table.
- **No still was read.**
- **No person has played the client since 2026-11-25.**
- **The Wine fault before frame 0 was not chased**; a third sighting is
  parked 5362a.

## The gate

`gate-pass-1223.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end.
