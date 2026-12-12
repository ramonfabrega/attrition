# The pass of 2026-12-11: a take is a witness, the gate ran nine tenths of the tranche, and four rows' leaves are read

*2026-12-11 from 23:27 −05:00, the `steer` row on Fable 5.2, the tranche's
opener. `commander` (Opus 5.5) handed over at `de672b876` after twenty
landings off the pass of 2026-12-10, second (items 5178 to 5181, 5183 to
5196, 5199 and 5200), gated whole (`gate-drain-1211.log`), no lane out:
`Parity:` 172 of 176, held out 164 of 168. The charter was the handoff's: a
row made whole by choosing between the original's own takes, a test run
killed at its timeout, three rows with no ranges at their words, and four
seats to fill. Ramon was away; the console had been idle 27,951 s at the
start. Decisions in entry 183. The pass spawned no fork and no reader, and
took three games. `pass-1211/` below is
`~/Library/Caches/attrition/pass-1211/`, outside both archives. The pass
before it is `2026-12-10-fable-pass-twenty-first.md`.*

## For Ramon

- **Parity reads 172 of 176.** The tranche closed the Huge map's first and
  third batteries and declared a fourth, which came 4 of 8 as found. The
  pass moved no game.
- **The original's replays are reproducible; one capture of 280 was bad.**
  A lane found two captures of the same game file disagreeing. I compared
  every game file we have captured more than once: 83 files, 280 captures,
  and exactly one odd capture. A row now gets a second capture before
  anyone works on it, checked automatically.
- **The loop is limited by the gate, not the lanes.** The booking gate ran
  91 % of the day: 20 landings took 18.6 hours, against 23 in 13.5 the day
  before, at 8.46 USD a landing, from 7.25.
- **Half of that gate time is our own code being slow, and I booked a fix**
  (item 5204). Replaying a held-out game spends over half its time
  computing our checksum lines through a few brute-force scans. One lane
  takes one landing to speed them up with no behaviour change; the row
  furthest from done waits for it.
- **Yours: the next battery's shape** (item 5198). Booked as the Huge map
  again, eight seats, to 24,000. The four Huge batteries read 1, 1, 4 and 4
  of 8 as found. It runs as booked unless you change it.
- **Yours: the disk.** The archives hold 175 GiB against the 140 I
  budgeted, a third pass over; 192 GB are free against a floor of 100, so
  nothing is blocked. Each Huge battery adds about 12 GiB. Either give the
  word to delete the 45 GiB of ranges records for rows now whole, after a
  quarantine proof, or I raise the row to 200.
- **Yours still: the lane count** (I would keep four) **and the renderer**
  (nothing drawn, a twelfth pass).
- **I took three captures in the night**, 23:35 to 00:26, with the console
  idle about eight hours.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1211.log`) | `gate exit 0` on `de672b876`, HEAD = origin/main = origin/worktree-replan-pdb; whole, 66.0 minutes, its release step 58.2 |
| the row (`handover.py reap 02638289`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, 431dde35 |
| the landings (journals added since `0dc1c529b`) | 20 items, booked between 02:48 and 21:25 −05:00 on 2026-12-11 |
| the lanes (`pass-1211/tranche-workers.txt`) | 20 sessions over 20 items, 169.29 USD, 8.46 a landing; 167.0 minutes on the clock a session, 15.3 working and 151.8 waiting (own gate 63.6, suite 32.1, other 28.8, capture 12.6); three past 300 k (5187 at 330, 5196 at 348, 5200 at 305); 14 captures |
| the gates (`pass-1211/tranche-gates.txt`) | 19 logs, 1,114.9 minutes: 17 scoped (15 widened), 2 whole; 2 red, 1 with no receipt; admission 71,808 s summed, longest 1,883 s; a green booking gate 44.5 to 91.2 minutes, mean 63.3 |
| a lane's release step (the journals' gate sections) | 24 quoted, 751.6 minutes, 17.3 to 61.5 |
| the takes on disk (`pass-1211/takes-census.txt`, `.tsv`) | 280 takes of 83 game files, 197 pairs, 1,545,080 frames shared; 195 agree on every frame, 2 part, both run2353's, on frame 4578; 62 takes with no sums file skipped |
| a walk's cost (`pass-1211/sample-score.txt`, `sample-score2.txt`) | entry 183 §3's table: our lines 58.8 and 50.5 %, the tick 34.7 and 41.3 |
| every gate on disk (`pass-1211/gates-all.txt`) | 814 logs, 91 red; of the newest 45 reds six name a held-out score test, each a battery open at its hour (the sixth, seventh, tenth and nineteenth) |
| the open rows (`pass-1211/score-*.txt`) | four, as pinned: the twenty-first's 45 on 7967, 65 on 11124, 85 on 9328, 105 on 7749; 290 to 494 s each |
| the takes (`pass-1211/takes.log`; `docs/RUNS.md`) | runs 2383, 2385 and 2384, 23:35:19 to 00:25:37, each exit 0, pool lane 1, no relaunch; 50.5 GB of ranges raw, one record ended by the tracer's 20 GiB cap; each equal to its file's other takes on every shared frame; 171 → 114 GB free before compression |
| the leaves (`pass-1211/print-*-take.txt`, `print-u-row105.txt`) | entry 183 §4: 4 ranges on row 85's first parting, 14 on row 65's, 1 on row 45's, 2 on row 105's |
| the drift (`pass-1211/held-score.log`) | 31 tests green in 2,329 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1211/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1211/held-seams.log`, `seam-table.txt`) | 21 tests green, 2,951 s; 168 walks, 4 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | unmoved: ported 749, replaced 331, open 560 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 9 untimed tests timed; 3,046 tests, 17,892 s, from 16,142 |
| the ledger (`tools/ledger.py --count`) | 0 open; no `FABLE:` marker in the tranche's documents |
| act 1 (`pass-1211/acts.log`) | 0 damaged; the fold 0.1 GiB of 0.3; the debug profile cleaned, 13.6 GiB; 135 → 171 GB free |
| the inventory (`pass-1211/inventory-early.txt`, `inventory2.txt`) | exit 1 each time. Before the takes: the archives 198.5 GiB of 140, the project 271.9 of 220, 170.3 GB free. After the takes, the compressor and the freeze: the archives 174.8 of 140, the project 249.6 of 220, 192.8 GB free against a floor of 100 |
| the freeze (`pass-1211/freeze-acts.log`, `after.log`) | 02:11 to 02:35 −05:00, exit 0, off the drain gate's lister rows: 20 logs frozen, 38.22 GiB allocated freed, 20 skipped; the compressor before it took the three takes from 114 to 154 GB free, 0 damaged |
| the week (`lore limits`) | 54 % at 23:27 −05:00 and 56 at 00:34; Fable's 31 and 34 at 02:08; the reset 2026-12-12 11:00Z |

## Rulings

- **A take is a witness of the original, and a third decides where two
  part** (entry 183 §2). Row 130 of the twentieth stands on run2377.
- **A pass's take is read against the row's other takes as it is filed**
  (§2).
- **The scoped mark stays, and the booking gate's set stays whole** (§3).
- **The walk's cost takes a seat for one landing** (§3, §5).
- **A row with no ranges at its word is taken before the walk is read**
  (§4).
- **Three rows and item 5204 take the four seats; row 45 is next** (§5).
- **Sixteen parked findings rest** (§7); one closed.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5203 row 65 | rules, scoped; parity's | the twenty-first's line | what collides 4/3362 on the tick from 11123, then the build |
| 5201 row 85 | rules, scoped; the chain's | the twenty-first's line | what turns a figure of 1/3056 on the tick from 9327, then the build |
| 5202 row 105 | rules, scoped; the client's | the twenty-first's line | what writes deaths records 71 and 74 on the tick from 7748, then the build |
| 5204 the walk's cost | structure, whole; the ledger's, one landing | two scores' user seconds | `sample` over two whole scores, then an index or a cache for each scan |
| 5197 row 45 | rules, scoped; unseated, the first freed seat's | the twenty-first's line | what strikes 5/1140 on the tick from 7966, then the build |
| 5198 the twenty-second | rules, whole; unseated, after row 45 | its line as found | declared before any file; the trunk taken before the first score |

## Built

- `tools/takes_agree.py` and `tools/test_takes_agree.py`, seven tests; a
  mutated copy failed three. `tools/pass_takes.sh` asks it of each take.
- `test_runtime.check_timeout` reads the timings file's seconds; one test
  in `test_runtime_policy.py`, seen red.
- `brief.tranche_journals` begins one pass record back; one test in
  `test_brief.py`, seen red.
- `tools/pass_acts.sh`: the drift step's own timeout. `tools/check.sh`: a
  score's probe slot at 8 GiB.
- `docs/LOOP.md`: act 9's order of take and walk, and the takes' clause.
- `docs/RUNS.md`: runs 2383 to 2385, and run2365's missing section.

## Not done, and said

- **Why run2353 parted is not established** (entry 183 §2).
- **The walk's samples are sixteen seconds of two games.** Item 5204 opens
  on a sample of two whole scores before it builds.
- **A battery's `_LINE` pin is still not derived from its rows**, a fourth
  pass. **The runner's price for a ranges take is not corrected**, a second.
- **`repin_held.py` does not write a declaration's `found` column** (§6).
- **No parked reading was read at the address.**
- **No render pair was drawn**: the pass designed no render step.
- **`docs/TRACKS.md` carries no paragraph for the passes since
  2026-12-08.**

## The gate

`gate-pass-1211.log`, whole with `--require-fixtures`, on the pass's commit, was red at its merge pins in 7.5
minutes on `every_packet_is_wired_to_its_game_or_named`: heading run2365 in `docs/RUNS.md` made its packet this
tree's for the first time, and no list named it. The second commit names it, `CENSUS` (184, …, 74) → (185, …, 75)
and `Checksum:` packets 107 of 184 → 185. `gate-pass-1211b.log` is that commit's whole gate. Its verdict is the
log's last line, which `handover.py push` reads before anything is pushed. Before the commit the pass ran `tools/guard.sh` and the
tools' own tests green on the tree.
