# The pass of 2026-12-10, second: a landing is counted off the trees, row 110's rule is found, and four rows' leaves are read

*2026-12-10 from 22:33 −05:00, the `steer` row on Fable 5.2, the tranche's
opener. `commander` (Opus 5.5) handed over at `422f69f2d` after
twenty-three landings off the pass of 2026-12-10 (items 5140, 5145 and 5157
to 5177), gated whole (`gate-drain-1210c.log`), no lane out: `Parity:` 164
of 168, held out 156 of 160. The charter was the handoff's: a row made
whole by a rule nobody had bisected, whether that spends its battery, three
counts of one tranche that disagreed, and four rows to seat. Ramon was
away; the console had been idle 21,808 s at the start. Decisions in entry
182. The pass spawned no fork and no reader, and took four games.
`pass-1210b/` below is `~/Library/Caches/attrition/pass-1210b/`, outside
both archives. The pass before it is `2026-12-10-fable-pass-twentieth.md`.*

## For Ramon

- **Parity reads 164 of 168.** The tranche closed the Huge map's second
  battery, 8 of 8, and took its first to 7 of 8. The third came 4 of 8 as
  found and 5 now. The pass moved no game.
- **The loop's kill switch on tranche length was blind for this tranche.**
  The backstop is twenty landings; 23 landed and the count read 17. Two
  lanes were merged as fast-forwards, which hid six. I fixed the counter:
  it now counts journals.
- **Last pass's smaller lane gate worked.** A lane's wait on its own gate
  fell from 106 to 46 minutes a landing, and no booking gate went red on a
  test the smaller set leaves out. 23 landings took 13.5 hours, from 19.2,
  at 7.25 USD a landing, from 8.73.
- **Yours still: the lane count.** I would keep four.
- **Yours: the twenty-first's shape** (item 5178). Booked as the Huge map
  again, eight seats, to 24,000. The Huge map's batteries read 1, 1 and 4
  of 8 as found. It takes the first seat that frees unless you change it.
- **I took four captures in the night**, 23:21 to 00:13, with the console
  idle nearly seven hours.
- **Disk: 207 GB free, and the project holds 235 GiB against the 220 I
  budgeted.** The archives are 23 GiB over their row. The Huge map's takes
  write four times what the capture runner prices. Nothing is blocked; the
  floor is 100 free. Yours: your word to delete the ranges of rows that are
  now whole, after a quarantine proof, or a larger row.
- **Yours: the renderer.** Nothing was drawn, an eleventh pass.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1210c.log`) | `gate exit 0` on `422f69f2d`, HEAD = origin/main = origin/worktree-replan-pdb; whole, 59.4 minutes, its release step 51.0 |
| the row (`handover.py reap 08ae910d`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, 4c6ab6c0 |
| the landings (journals added since `bfdbe4860`) | 23 items, booked between 06:35 and 20:02 −05:00 on 2026-12-10; first-parent merges 17, all merges 48 |
| the lanes (`pass-1210b/tranche-workers.txt`) | 24 sessions over 23 items, 166.78 USD, 7.25 a landing; 123.9 minutes on the clock a session, 12.5 working and 111.4 waiting (own gate 46.4, suite 28.4, other 16.7, capture 12.5); two past 300 k (5157 at 347, 5158 at 310); 15 captures |
| the gates (`pass-1210b/tranche-gates.txt`) | 15 logs, 700.4 minutes: 13 scoped (12 widened), 2 whole; 3 red; admission 59,077 s summed, longest 2,520 s; a green booking gate 29.7 to 75.4 minutes |
| a lane's release step (the journals' gate sections) | 24 quoted, 605.3 minutes, 9.1 to 54.9 |
| the red whole gate (`gate-drain-1210b-red.log`) | 60.2 minutes to two reds, the twentieth's line pin and the spent list, after a release step of 51.1 |
| row 110 (`pass-1210b/bisect110-table.txt`) | seven scores, 311 to 363 s each: parts on 5080 at `cb98fe16d` and `dc1d1fe37`, whole from `71344d42c`, and whole on the tip with 5171's rule reverted |
| the open rows (`pass-1210b/score-*.txt`) | four, as pinned: 132 on 11116; the twentieth's 130 on 524, 10 on 3535, 30 on 4958; 122 to 314 s each |
| the takes (`pass-1210b/takes.log`; `docs/RUNS.md`) | runs 2358 to 2361, 23:21:18 to 00:13:25, each exit 0, pool lane 1, no relaunch; 65.1 GB of ranges raw, two records ended by the tracer's 20 GiB cap; 228 → 152 GB free before compression |
| the leaves (`pass-1210b/print-*-take.txt`) | entry 182 §6: 3 ranges on row 132's first parting, 1 on row 130's, 11 on row 10's, 29 on row 30's |
| the drift (`pass-1210b/held-score.log`) | timed out at 1,800 s under the pass's own load, 26 tests done; 159 of 168 rows printed, every open row among them, no drift line; `repin_held.py`: nothing moved |
| the draws battery (`pass-1210b/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1210b/held-seams.log`, `seam-table.txt`) | 20 tests green, 2,629 s; 160 walks, 4 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 748 → 749, open 561 → 560; replaced 331 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 12 untimed tests timed; 3,037 tests, 16,142 s, from 14,442 |
| the ledger (`tools/ledger.py --count`) | 0 open; no `FABLE:` marker in the tranche's documents |
| act 1 (`pass-1210b/acts.log`) | 0 damaged; the fold 0.1 GiB of 0.2; the debug profile cleaned, 4.3 GiB; 215 → 228 GB free |
| the inventory (`pass-1210b/inventory.txt`, `inventory2.txt`) | exit 1 each time. Before the takes: the archives 142.2 GiB of 140, the project 214.0 of 220, 229.0 GB free. After the takes, the compressor and the freeze: the archives 163.2 of 140, the project 235.2 of 220, 207.7 GB free against a floor of 100 |
| the freeze (`pass-1210b/freeze-acts.log`) | 00:56 to 01:02 −05:00, exit 0, off the drain gate's lister rows: 5 logs frozen, 3.24 GiB allocated freed, 22 skipped; the compressor before it took the four takes from 152 to 204 GB free, 0 damaged (`pass-1210b/after.log`) |
| the week (`lore limits`) | 47 % at 22:31 −05:00; Fable's 28 at 22:41; the reset 2026-12-12 11:00Z |

## Rulings

- **A landing is an item's journal added since the pass's record** (entry
  182 §2). The backstop and the tranche's table no longer read first
  parents.
- **Row 110's rule is item 5168's wonder ramp** (§3). Item 5145 pinned on a
  base three bookings old; the `found` column stays, and a declaration's
  lane takes the trunk before its first score.
- **The twentieth stays spent** (§3): the guard's second key rules it.
- **A row's item stays scoped** (§4). The falsifier did not trip.
- **The batteries' line pins and list guards run with the merge pins** (§5).
- **Four rows take the four seats, each on its own leaf** (§6).
- **A row's item names where its take ends** (§7).
- **Eight parked findings rest** (§8); two closed.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5183 row 132 | rules, scoped; parity's | the eighteenth's line | what writes who 3's `tech` on the tick from 11115, then the build |
| 5179 row 130 | rules, scoped; the chain's | the twentieth's line | what adds two to who 2's population on the tick from 523, then the build |
| 5180 row 10 | rules, scoped; the client's | the twentieth's line | what orders 4/1739 and gives it two more figures on the tick from 3534, then the build |
| 5181 row 30 | rules, scoped; the ledger's | the twentieth's line | what sites building 2049 on the tick from 4957, then the build |
| 5178 the twenty-first | rules, whole; unseated, the first freed seat's | its line as found | declared before any file; the trunk taken before the first score |

## Built

- `handover.landings_since_pass` off the journals; one test in
  `test_handover.py`, seen red (2 where 3 had landed).
- `tranche.subjects_since`; one test in `test_tranche.py`, which holds the
  first-parent reading's miss beside it.
- `MERGE_PINS` with the batteries' guards.
- `docs/LOOP.md`: a landing's definition.
- `held_twentieth.rs` and the queue ledger name row 110's rule.
- The territory's pins, 749 and 560.

## Not done, and said

- **A battery's `_LINE` pin is still not derived from its rows**, a third
  pass (entry 182 §5).
- **The runner's price for a ranges take is not corrected** (§7).
- **The drift step was not run again** after its timeout.
- **Whether item 5140's rule is also needed for row 110 is not shown**: no
  tree with 5168 and without 5140 was scored.
- **No parked reading was read at the address**, and none of the two
  wording fixes (5175d, 5177a) was made.
- **No render pair was drawn**: the pass designed no render step.

## The gate

`gate-pass-1210b.log`, whole with `--require-fixtures`, on the pass's commit. Its verdict is the log's last line,
which `handover.py push` reads before anything is pushed. Before the commit the pass ran `tools/guard.sh` and the
tools' own tests green on the tree.
