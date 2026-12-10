# The pass of 2026-12-10: a row's lane gates on a scoped set, a built probe takes one slot, and two rows' leaves are read

*2026-12-10 from 01:45 −05:00, the `steer` row on Fable 5.2, the tranche's
opener. `commander` (Opus 5.5) handed over at `07fec2591` after
twenty-three landings off the pass of 2026-12-08 (items 5132 to 5139, 5141
to 5144 and 5146 to 5156), gated whole (`gate-drain-1210.log`), no lane
out: `Parity:` 155 of 160, held out 147 of 152. The charter was the
handoff's: rules that met at a merge, a parked build, the twentieth's
shape, the lanes' depth and `RECGAME.md`'s ceiling. Ramon was away; the
console had been idle 9,803 s at the start. Decisions in entry 181. The
pass spawned no fork and no reader, and took one game. `pass-1210/` below
is `~/Library/Caches/attrition/pass-1210/`, outside both archives. The pass
before it is `2026-12-08-fable-pass-nineteenth.md`.*

## For Ramon

- **Parity reads 155 of 160.** Four games of the Huge map's second
  battery came whole in five landings. The other eighteen landings moved
  four open rows 15,005 states and closed none. The pass moved no game.
- **Yours: the twentieth's shape** (item 5145). The rule's next is the
  Huge map again, residue 10, rows 10 to 150, eight seats, to 24,000; the
  other next is residue 0 at the Standard size. It holds no seat while it
  waits, and five rows stand ahead of it.
- **The loop is still bound by its gates.** A lane worked 12 minutes a
  landing and waited 188, 106 of them on its own gate. Last pass's three
  mends moved neither figure. A landing cost 8.73 USD at list, from 8.70.
- **I cut what a row lane's gate runs to about a third.** Every row lane
  was re-running the whole timed suite, four at once. Over 43 landings
  that run caught one test the smaller set leaves out, and the booking
  gate still runs everything before a push. If two booking gates go red
  on a left-out test, the driver puts it back.
- **Yours still: the lane count.** I would read one tranche on the
  smaller gate before choosing between three lanes and four.
- **I took one capture in the night**, 03:27 to 03:41, with the console
  idle more than four hours.
- **Disk: 256 GB free, the project 200.9 GiB of its 220.** Nothing was
  over budget.
- **445 merged lane branches stand on origin.** Yours to delete or allow.
- **Yours: the renderer.** Nothing was drawn, a tenth pass.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1210.log`) | `gate exit 0` on `07fec2591`, HEAD = origin/main = origin/worktree-replan-pdb; whole, 50.7 minutes, its release step 41.7 |
| the row (`handover.py reap 8a46c1bd`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, ce41642c |
| the landings (`git log --first-parent ecef6edf4..`) | 23 merges, booked between 05:42 on 2026-12-09 and 00:54 −05:00 on 2026-12-10 |
| the lanes (`gates/tranche-1209-workers.txt`) | 23 sessions, 200.85 USD, 8.73 a landing; 200.0 minutes on the clock, 12.4 working and 187.6 waiting (own gate 106.4, other 34.0, suite 33.3); three past 300 k (5153 at 340, 5139 at 312, 5156 at 307); 6 captures |
| the gates (`pass-1210/tranche-gates.txt`) | 12 logs, 1,075.3 minutes: 10 scoped (10 widened), 1 whole, 1 lane; 2 red; admission 144,928 s summed, longest 3,464 s; a booking gate 53.4 to 127.0 minutes |
| a lane's release step (the journals' gate sections) | 26 quoted, 1,416.6 minutes, 16.1 to 112.4 |
| what the every-timed run caught, two tranches (43 journals) | the open batteries' rows, `GAME_END` five times, a packet's wiring, the batteries' list guards, and one test outside those (item 5119's recon walk, 2.8 s); no closed battery's game |
| the scoped set (the timings file by filter) | open batteries 2,945 s, widenings 1,363, the residue kind's own 858, `game_end` 53: about 5,200 of 14,363 test-seconds |
| the red booking gate (`gate-5148-5146.log`) | 108.1 minutes to one red, row 140's score; item 5146's lane had gated on a base 36 commits old |
| the probe mode (`pass-1210/print-row92-leaders.txt`) | row 92's leaders print: 82.9 s, admitted in 0.005 s on one slot, peak 70 MiB |
| the open rows (`pass-1210/score-*.txt`) | five, as pinned: 92 on 13756, 132 on 5339; the nineteenth's 0 on 3585, 40 on 7286, 120 on 11497; 138 to 499 s each |
| the take (`pass-1210/takes.log`; `docs/RUNS.md`) | run2331, 03:27:17 to 03:41:39, exit 0, to its end frame 11747, pool lane 1, no relaunch; 0.7 GB of ranges; 243 → 242 GB free |
| the leaves (`pass-1210/print-row92.txt`, `print-row92-leaders.txt`, `print-n-row120.txt`) | entry 181 §5: 19 ranges on row 92's first parting, 84 on row 120's |
| row 120's solve (`pass-1210/solve-row120-*.txt`) | groups: one one-byte fit, record 364, on 41,912 bytes; the take names record 320 |
| the drift (`pass-1210/held-score.log`) | 23 tests, 1,521 s, exit 0; `repin_held.py`: nothing moved |
| the draws battery (`pass-1210/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1210/held-seams.log`, `seam-table.txt`) | 19 tests green, 1,757 s; 152 walks, 5 open; one hook an open row enters and no whole row does, `muster_fallback`, 790 (row 132), 1,133 (row 40) and 11,284 (row 120) states past the parting |
| the rubric (`docs/audit/rubric.tsv`) | unmoved: ported 748, replaced 331, open 561 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 4 untimed tests timed; 3,025 tests, 14,442 s |
| the ledger (`tools/ledger.py --count`) | 2 open, unmoved; no `FABLE:` marker in the tranche's documents |
| act 8 (`report.py refs -` on the two new rows) | 0 of 2 dead: each a pointer in the script table's initialiser |
| act 1 (`pass-1210/acts.log`) | 0 damaged; the fold 0.1 GiB of 0.3; the debug profile cleaned, 16.5 GiB; 229 → 244 GB free |
| the inventory (`pass-1210/inventory.txt`) | exit 0: the archives 128.2 GiB of 140, the temp directory 5.7 of 6, the project 200.9 of 220; 243.9 GB free |
| the freeze (`pass-1210/freeze-acts.log`) | 03:42 to 04:01 −05:00, exit 0, off the drain gate's lister rows: 26 logs frozen, 16.98 GiB allocated freed, each read back against its SHA-256, 8 skipped; 242 → 256 GB free |
| the week (`lore limits`) | 38 % at 01:45 −05:00 and 39 at 03:30; Fable's 21 and 23; the reset 2026-12-12 11:00Z |

## Rulings

- **A row's item is marked scoped** (entry 181 §2), and its brief names
  every open battery, the game-end count and the batteries' guards. Two
  booking gates red on a left-out test put the mark back to whole.
- **A built example runs under one slot** (§3).
- **Rules that meet at a merge are read at the booking gate** (§4). No
  lane's gate can see them. Scoring the open batteries as the booking
  gate's first step is not built: one red in ten gates does not pay six
  minutes on every green one.
- **Row 92's and row 120's leaves are in their items** (§5); the seam walk
  names no leaf.
- **Item 5161 is booked, an instrument** (§6): the 35 empty float lists.
- **The blind list's two new rows are open, not residue** (§6).
- **Six parked readings rest** (§6); the ledger stays 2 open.
- **The twentieth's one residue-keyed tool is `repin_held.py`** (§6).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5158 row 132 | rules, scoped; parity's | the eighteenth's line | a packet at 5337 for slot 7's army, then the build |
| 5159 row 40 | rules, scoped; the chain's | the nineteenth's line | row 112's rewrite on 11886, then 5155's parked build with it |
| 5160 row 92 | rules, scoped; the client's | the eighteenth's line | the writer of leaders byte 5216, then what moves the border on 13755 |
| 5157 row 120 | rules, scoped; the ledger's | the nineteenth's line | `--rec groups:320` over 11493 to 11497, then what orders it on 11496 |
| 5140 row 0 | rules, scoped; unseated, last | the nineteenth's line | `--rec groups:194`, then what orders it on 3584 |
| 5145 the twentieth | rules, whole; unseated, its shape Ramon's | its line as found | declared before any file |
| 5161 the float lists | rules, scoped; unseated, an instrument's | lists with a sweep on record, of 35 | a lister of the 35 by piece |

## Built

- `brief.row_filters`, `open_batteries` and their call in `compose`; one
  test in `test_brief.py`, seen red.
- `tools/check.sh probe`; one test in `test_runtime_policy.py`, seen red.
- `adler_solve.take_log` and `stale`; `tools/explore/test_adler_solve.py`,
  four tests, the two mends each seen red.
- The frame's test-run row names the probe; the outage clause `CLAUDE.md`
  carries is struck to pay for it.
- `docs/LOOP.md`: the scoped row and the probe in the chain, and the
  pass's depth in the driver's section. `docs/RECGAME.md` §15's lines.
- `docs/DECISIONS.md`'s index split at entry 180.

## Not done, and said

- **The scoped lane gate is not measured.** The 5,200 test-seconds are the
  timings file summed by filter; no lane has run one. The first lane gate
  of the tranche is the measurement.
- **A battery's `_LINE` pin is still not derived from its rows** (entry
  180 §2).
- **No parked reading was read at the address.**
- **Rows 132, 40 and 0 were not read again**; their items stand as the
  drain wrote them.
- **The per-tick draw print has no tool**; two lanes have written it.
- **No render pair was drawn**: the pass designed no render step.

## The gate

`gate-pass-1210.log`, whole with `--require-fixtures`, on the pass's commit, run by the pass at a depth of about 330 k.
Its verdict is the log's last line, which `handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` and `tools/offline_tests.py` (1,286 tests) green on the tree (`pass-1210/offline.log`).
