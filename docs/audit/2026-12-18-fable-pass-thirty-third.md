# The pass of 2026-12-18: three leaves read, the gate lane's levers ruled, and the fifth seat measured

*2026-12-18 from 07:49 −05:00, the `steer` row (15ba935b) on Fable 5.2.
`commander` (Opus 5.5, row 25c30dd3) handed over at `d48a19e53` after
twenty landings off the pass of 2026-12-17, fifth, drained whole
(`gate-drain-1222b.log`), no lane out: `Parity:` 256 of 256 whole, held
out 248 of 248, `Play:` 27 of 28. The charter was the drain's opener.
Decisions in entry 197. It spawned no reader and no fork, and took three
games. `pass-1222/` below is `~/Library/Caches/attrition/pass-1222/`,
outside both archives. The pass before it is
`2026-12-17-fable-pass-thirty-second.md`. Ramon was not on the row.*

## For Ramon

- **Parity is whole on every closed battery: 256 of 256.** The tranche
  closed the last two open rows. The new battery of eight came 5 of 8
  whole; its three open rows each have a leaf on a desk.
- **I ruled four of the five gate levers the last note left for you**
  (entry 197 §2). A parity lane's gate stops running the game-end and
  coverage tests unless its change can move them; the booking gate runs
  them after the merge. By last tranche's count that moves one red in 36
  from before a merge to after it. Say so and I put them back.
- **The slot count is yours and I recommend leaving it at 20** until
  those rulings are measured.
- **Booking-gate priority is not built.** A seat is refilled at the
  booking, before its gate starts, so that gate holds up no lane.
- **The fifth seat cost throughput this tranche.** Twenty landings in 6 h
  10; the four seats that hold a score landed fifteen, 2.4 an hour, where
  four seats landed 3.3 the tranche before. The gate lane's own gates ran
  whole and were part of the wait it measured. It is scoped now. If the
  four score seats are not back near 3.3 next tranche, I would end the
  seat. Your call either way.
- **The next battery starts with a sweep**: every lobby not yet played at
  the Huge size, 254 states each, 40 seconds a take. Two of this
  battery's three faults were on the first state.
- **Your game**: `git pull` in the root checkout, then `cargo run
  --release -p client -- --record ~/play-1222.rcx --play`.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1222/
- **The tranche**: 109.60 USD at list, 5.48 a landing. The week read 48 %
  and Fable's own 7 at 08:27 −05:00; both reset 2026-12-19 11:00Z.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1222b.log`) | `gate exit 0` on `d48a19e53`, HEAD = origin/main; whole, 9 of 9, 28.1 minutes, release 23.4; 275,768 fixture requests, none missing; admission 6.2 s summed over 711 leases |
| the row (`handover.py reap 25c30dd3`) | the commander's row stopped and forgotten, its watcher stopped; no lane row stood; one merged builder tree reaped |
| the lanes (`pass-1222/tranche.txt`) | 20 sessions over 20 items, 109.60 USD, 5.48 a landing; 64.9 minutes on the clock a session, 12.2 working and 52.8 waiting (own gate 38.8, suite 7.9, other 4.4, script 0.9, message 0.8, capture 0.1); 8 captures; peak context 299 k; no DEEP |
| the tranche's clock (`tranche-1222-workers.txt`) | first spawn 01:07:45, last landing 07:17:42: 6 h 10, 3.2 landings an hour on five seats; parity 6, client 9, the gate lane 5; the four score seats 15, 2.4 an hour. The tranche before: 20 in six hours on four seats |
| the gate lane's own gates (`tranche.txt`) | 10.5, 49.1, 74.1, 71.5 and 30.1 minutes waiting in its own gate, 235 over five landings; four of the five whole, each for a diff under `tools/` and `docs/`. The other fifteen landings: 36.0 a landing |
| the gates (`pass-1222/gates.txt`) | 14 logs, 260.4 minutes: 2 whole, 12 scoped; 2 red (the last pass's seat test; `test_mutate`'s one-second clock under load), 3 stopped (the queue's own red, the trunk's red on the mint, the drain's first launch); admission 8,871 s summed, longest 325; 6 ended past the cores |
| a refill against its booking gate (`tranche-1222-workers.txt`) | every `spawned` stands on the line of its `booked`, before that booking's gate exits: 5344 spawned 01:27, its booking gate started 01:39 and exited 02:02 |
| the acts (`pass-1222/acts.log`) | 07:51 to 08:24, 33 minutes: 0 damaged, 0 standing; the fold 0.1 GiB of 0.2; this tree's debug profile cleaned, 12.2 GiB; 111 → 129 GB free |
| the takes (`pass-1222/takes.log`) | run2535 (row 19, state 0 to 254, 40 s), run2536 (row 160, state 0 to 254, 40 s), run2537 (row 114, 23,827 to 24,000, 249 s, 96.5 frames a second): each exit 0, each equal to its file's other take on every shared frame; `away.sh` read 15,105 to 15,187 s idle |
| the open rows (`pass-1222/score-*.txt`, `print-*.txt`) | as pinned: row 114 on 23,831 (units), row 19 on 0 (eight lines), row 160 on 0 (leaders, world). The range records hold no set on state 0; rows 19 and 160 are read on state 1 |
| the drift (`pass-1222/held-score.log`) | 151 tests green in 494 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1222/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1222/held-seams.log`, `seam-table.txt`) | 32 tests green in 532 s; 256 walks, 3 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 18 untimed tests timed; 3,251 tests, 13,771 s |
| the emulator cache (`tools/emu_receipts.py --prune`) | 1,445 of 3,789 receipts matched the inputs on disk; 2,344 stale entries pruned, 16,883,287,034 bytes. One landing that touched a shared module under `tools/emu` had re-keyed every sweep |
| the inventory (`pass-1222/inventory.txt`, after the prune) | exit 1: the caches 26.0 GiB of 20, the project 228.2 of 220; the archives 125.7 of 140, the standing build trees 32.4 of 40; 142.5 GB free against a floor of 100 |
| Neon's trees | `neon-lab-1217` and `neon-gate-perf` removed, each clean but for one stray log, every `neon/*` ref 0 ahead of the tip; seven merged local branches deleted; 111 → 125 GB free at that step |
| act 8's scan (`pass-1222/blind-refs.txt`) | `report.py <exe> refs -` over the 29 open rows (never 366 less residue 337): 0 dead; 25 called by a `rel32` from a named function, 4 pointed at alone |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the look (`pass-1222/look/look.log`) | seven stills at `d48a19e53`, each exit 0 in 0 to 3 s, `--logs` empty after; uploaded; each `cmp`-equal to the pass before's still of its name; none read |
| the freeze (`pass-1222/freeze-acts.log`) | the listing off the drain's lister rows; 15 logs frozen, 0.12 GiB allocated freed; 22 skipped |
| the reap (`archive_reap.py`) | `plan` off the drain's audit: 2 files of 2 trees, 0.3 GiB, unread through 275,768 requests: run2525 and run2526, the last pass's windows on rows that are whole now; quarantined at `~/ron-quarantine/2026-12-18` for this pass's gate to prove |
| the side branches | `codex/client-fidelity` `c1a407648`, `codex/gate-receipts` `0222dd29a`, `codex/sample-target-tracking` `a4327900f`, `codex/tracer-hygiene` `b545c2211`: each unmoved and 0 ahead of the tip. Nothing to settle |
| the takes' script (`tools/test_pass_takes.py`) | red on a row whose word is 0 (`a row asks an end frame past its first parting`, exit 2), green with the record started on state 0; 10 of 10 |
| the guards (`tools/guard.sh`) | red three times on the pass's own drafts (an index row owed for entry 197; the passes' section of `docs/LOOP.md` 14 bytes over its ceiling; a client name in an item read as a function of the export), each mended; green after |

## The leaves, as they stand

| row | first parting | the leaf |
|---|---|---|
| 114 (thirty-second) | 23,831, units | three ranges: `who` 5's unit slot 824 (type 132) at (47,976, 43,560) targets record 197 (`who` 1's slot 1585, type 50, at (48,216, 44,008)) in ours and record 195 (slot 1575, type 50, at (47,928, 43,704)) in the original. The original's is the nearer. The two candidates' `targeted` counts are exchanged. Guys and leaders part on 23,832 with the blow |
| 160 (thirty-second) | 0, leaders and world | on state 1, two ranges: one leader's `who..ally_mask` byte 2508, 0x2d against 0x2c; twelve bytes of the world's `seen2`, 0x05 against 0x01 on two and 0xa0 against 0x20 on ten. On 234 an item's `ever_seen` 0x04 against 0x00. Every difference is a bit ours sets |
| 19 (thirty-second) | 0, eight lines | on state 1, 2,462 ranges: world 1,440, builds 537, units 273, guys 133, leaders 59, cities 10, groups 6, goods 2, items 2. `who` 0 stands where the original's does. The other seats' first units, ours against the original: `who` 1 (41,112, 23,448) against (21,912, 35,736); 2 (21,144, 34,968) against (43,416, 23,448); 3 (19,608, 41,112) against (18,072, 39,576); 4 (58,776, 16,536) against (61,080, 18,072); 5 (55,704, 21,144) against (15,000, 43,416); 6 (12,696, 41,880) against (53,400, 19,608) |

The three share no field. Row 19 is a start's fault and the other two a
rule's. The pass named no mechanism for any.

## Rulings

- **A row lane's gate runs `game_end::` and `coverage::` only where its
  diff can move them**; the guard's debug sim library is skipped off a
  sim path; `tier1_skips` matches exactly; the gate lane's item is
  scoped (entry 197 §2).
- **No admission priority for a booking gate**; the slots' count is
  Ramon's (§2).
- **The thirty-third opens on a start sweep to state 254, then takes
  residue 9** (§3).
- **A battery's declaration lands with its mint** (§4).
- **A key whose press does nothing in a retail game is answered by
  nothing**, and P21 opens on the 114 entries with no option (§5).
- **The client's second seat takes the pick fault of 5356a, then another
  slot's objects in a selection; a fidelity item names the comparison
  that moves its row** (§6).
- **A row that parts under state 4 is taken from state 0; a Wine fault
  before frame 0 is the runner's to relaunch; Neon's trees are reaped**
  (§7).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5358 the keys, P21 from 185 of 403 | input, scoped; the client's first seat, `main.rs` | P21's K | the 114 entries with no option split by what a press does |
| 5364 a press on a selected unit's pixel | input, scoped; the client's second seat | `Play:` | red on the two presses, then what answers the second |
| 5363 the gate lane | structure, scoped; the fifth seat | a lane's wait a landing, 52.8 as found, beside landings an hour, 3.2 | a booking gate shown red on a moved `game_end` pin |
| 5359 the thirty-second's row 114 from 23,831 | rules, scoped; the first parity seat | row 114's first parting | what chose unit 824's target on 23,831 on each side, off run2537 |
| 5361 the thirty-second's row 160 from state 0 | rules, scoped; the second parity seat | row 160's first parting | what the original does with `REVEAL_MAP` 3 at the start, off run2536 |
| 5360 the thirty-second's row 19 from state 0 | rules, scoped; unseated | row 19's first parting | the map's generation at the Huge size, then the seats' placement, off run2535 |
| 5365 another slot's objects in a selection | input, scoped; unseated, after 5364 | the divergent rows of `Client fidelity:`, 9 as found | a click on an enemy's seen unit selects it, red first |
| 5362 the thirty-third | rules, whole; unseated | its line as found | the lister with parting rates, then the sweep to state 254 |

## Built

- `tools/pass_takes.sh` and `tools/test_pass_takes.py`: a row that parts
  under state 4 is taken from state 0, seen red.
- `tools/pass_acts.sh`: the emulator cache's stale entries pruned before
  the inventory.
- `docs/RECGAME.md` §188 to §197 and `docs/CLIENT_INPUT.md` §69 to §76:
  stubs.
- `docs/RUNS.md`: run2535, run2536 and run2537.
- `docs/LOOP.md`: three clauses under the lanes.
- This record; entry 197 and its index row; the tracks' paragraph (the
  pass of 2026-12-16's retired to its record); the journal's entry; the
  queue; the suite's timings and the rubric's row.
- `~/Library/Caches/attrition/handover/opener-commander-1223.md`.

## Not done, and said

- **No ruling of entry 197 §2 is built.** Item 5363 builds them, and
  until it lands every brief's filters stand as they are.
- **No leaf was read past its print.** The types 132 and 50 are numbers
  here: the pass looked up no name.
- **The caches stand 6 GiB over their budget and the project 8 over.**
  The live emulator cache is 15 GiB and the kept gate logs 7. The pass
  cleared what was stale and moved neither budget.
- **The last record said Neon ran no gate on `d241c42f5`.** It ran a lane
  gate there, exit 0, found as an untracked log in its tree
  (`pass-1222/gate-neon-sound-1221-p27.log`). Nothing rested on the line.
- **The range record holds no set on state 0.** The pass read state 1 and
  did not ask why.
- **Whether the fifth seat pays is not known.** One tranche, with its
  gates whole, is what was measured.
- **No still was read.**
- **No person has played the client since 2026-11-25.**
- **The Wine fault of items 5288 and 5355 was not chased.**

## The gate

`gate-pass-1222.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end.
