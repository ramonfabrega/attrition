# The pass of 2026-12-20, second: four reds in a row that nobody stopped for, a path stored end for end, and two more rows that came down

*2026-12-20 from 09:55 −05:00, the `steer` row (8020f9a6) on Fable 5.2.
`commander` (Opus 5.5, row 40452f5d) handed over at `29412d0fa` after
twenty landings, the backstop, drained whole (`gate-drain-1226.log`), no
lane out: `Parity:` 278 of 280 whole, held out 270 of 272, `Play:` 27 of
28. The charter was the drain's opener and its five rows for the pass.
Decisions in entry 202. It spawned four Opus 5.5 readers
(`claude-opus-5-5` by each transcript, `lore spawns`; 22.20 USD at list)
and took one game. `pass-1227/` below is
`~/Library/Caches/attrition/pass-1227/`, outside both archives. The pass
before it is `2026-12-20-fable-pass-thirty-sixth.md`.*

## For Ramon

- **No score moved in the pass.** The morning's lanes fixed one of the
  two games that did not agree (278 of 280 now) and moved the other,
  row 29, forward four times.
- **After 05:28 no booking gate passed, and the tranche went on.** Four
  in a row were red: two because the machine was overloaded, one on a
  real pin that was mended, one on the frame-time clock. Thirteen of the
  twenty landings were checked only by the final whole gate, which
  passed. Nothing unchecked reached `main`.
- **I changed the gate so this cannot be argued away.** It now re-runs
  or labels a red the machine caused, finds a moved row in a minute
  rather than 25, and the driver must ask before each merge how many
  bookings stand unchecked (the answer is refused at two).
- **My own gate did not run.** This row passed its context ceiling (474 k
  of 450 k) on the forensics, and the tool refused the gate. The pass is
  committed and handed over ungated; the commander gates it first, and
  `main` does not move until that gate is green.
- **I do not know what overloaded the machine.** The load read 188 to
  278 on 16 cores while only nine cores were busy. The gate's receipt
  now names the threads, so the next time says.
- **Two client rows came down** (the trader's right drag, and a left
  click during a right drag): each claims more than the original does,
  read at the original's code. Each has an item.
- **Row 29**: I took its recording. It parts on one unit whose path
  holds the same five points in the opposite order. Two probes on the
  other open game, row 42, moved nothing.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1227/ . Ours
  draws ctrl Q's question as a line of text; the original's is a window.
  That row is yours to add.
- **Yours, unchanged**: the survey's line, Astra's three trees, the
  `CLAUDE.md` diff, the fifth seat's item, a row's count as its first
  parting, `Value sweep:` as a line, the thirty-fifth's shape.
- **The tranche**: twenty landings in 5.9 hours, 102.92 USD at list,
  5.15 a landing. The week read 16 % and Fable's own 9 at 10:13 −05:00;
  both reset 2026-12-26 11:00Z.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1226.log`) | `gate exit 0` on `29412d0fa`, HEAD = origin/main; whole, 9 of 9, 28.5 minutes, release 23.3; 309,353 fixture requests, 0 missing; `Clock: green beside load` at load 4.4 to 10.6 |
| the row (`handover.py reap 40452f5d`) | the commander's row stopped and forgotten, its watcher stopped; no lane row and no builder tree stood |
| the lanes (`gates/tables-1227-tranche.txt`) | 20 sessions over 20 items, 102.92 USD, 5.15 a landing; 57.9 minutes on the clock a session, 10.9 working and 47.0 waiting (gate 26.0, script 9.9, suite 1.9, capture 0.8); no DEEP; 2 captures |
| the gates (`gates/tables-1227-gates.txt`, since `gate-pass-1226.log`) | 10 logs, 231.1 minutes: 1 whole, 9 scoped; 5 red (`gate-book-5423`, `-5434`, `-5434b` on the offline step at loads 262.7, 187.9 and 185.3; `-5431` on row 29's pin; `-5403` on the clock); the last green booking gate `gate-book-5432`, 05:28; admission 8,339.5 s summed, longest 375.3 |
| the bookings past the last green gate (`gates.py --ungated`, replayed) | 8 before item 5440's booking; 13 landings from `25d845224` to `bb710ba21` stand on the drain's gate alone |
| the loaded receipts | `gate-book-5431`: load 278.1 at its end, leased 6.2 cores and unleased 2.4 on its own lease line; `Host top` 560 to 681 % on the client's test binary at each peak, which runs 5 threads alone (measured on the gate tree's binary, `input::`, 38.7 s) |
| the clock's sessions on disk | 192 in six days, every one a broken session, at loads 4 to 374; a passing session prints nothing; `gate-book-5403`: 24.36 ms at 48.79, a wait of 225 s to 15.95, then 25.17 ms at 16.52 |
| the acts (`pass-1227/acts.log`) | 09:57 to 10:28, 31 minutes: 0 damaged, 0 standing; the fold 0.0 GiB of 0.1; this tree's debug profile cleaned, 14.2 GiB; 116 → 128 → 127 GB free |
| row 29 (`score-33-row029.txt`) | first parting 14,573 (units), as pinned; run2591's ranges end before it |
| the take (`takes.log`) | run2823, row 29 from 14,569 to 14,823, 10:00 to 10:04, exit 0, 1.1 GiB; equal to run2583 and run2591 on every shared frame; against run2821 the units line differs on 22 frames, 13,967 to 13,988 |
| row 29's leaf (`print-33-row029-run2823.txt`) | 4 ranges on 14,573, units record 42's `path[k]`: five waypoints in the reverse order, `tolerance` 384 and `flags` 0 on the other end |
| row 42 (`score-34-row042.txt`, `print-34-row042.txt`) | 5,349 (units, groups, guys, world), 45 ranges, as pinned |
| the sweep's two (`score-v019.txt`, `score-v022.txt`) | value 19 on state 0, value 22 on 52 (groups, 4 ranges), as pinned |
| the probes (`probe1-score-*.txt`, `probe2-score-*.txt`) | the push walk's kill half on the slot's bit, then a seatless last slot read as `who` 0, each built alone and reverted: rows 42 and 29 score line for line as the base |
| the drift (`held-score.log`) | 167 tests green in 469 s; `repin_held.py`: nothing moved |
| the draws battery (`battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`held-seams.log`, `seam-table.txt`) | 34 tests green in 497 s; 272 walks, 2 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 752, replaced 331, open 557, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 0 untimed; 3,303 tests, 6,758 s |
| the inventory (`inventory.txt`) | exit 0: the project 218.1 GiB of 220, the archives 131.3 of 140, the caches 20.8 of 23, the standing build trees 23.3 of 40; 127.4 GB free against a floor of 100 |
| the look (`look/look.log`, `look/drive.txt`) | 13 stills, 8 the last pass's to the byte; `quit-hold.drive`: Right held a second under ctrl Q's question leaves the camera at (3168, 30816), and after Escape pans to (8330, 25654) |
| act 8's scan | not run: the open count stands at 29 and no item books a capture against the list (entry 175 §6) |
| the ledger (`tools/ledger.py --count`) | 2 open at the start, both built on the tip and struck; 5 after the readers' rows; seven `FABLE:` rows beside them |
| the side branches | `codex/client-fidelity`, `codex/gate-receipts`, `codex/sample-target-tracking`, `codex/tracer-hygiene`: as the last pass left them. The gate lane's tree stands detached on the tip. Nothing to settle |
| the pass's gate (`gates/refused-gate-pass-1227.txt`) | refused before a step ran, `gate exit 94`: the driver's context 474 k against a ceiling of 450 k. The tip is handed to the commander ungated, by the tool's word; the offline suite (1,506 tests), the guards, clippy and the format check ran green on it in this tree |
| the freeze (`freeze.log`) | 186 logs frozen, 2.91 GiB freed, 3 skipped; 125 GB free after |
| the windows (`lore limits`) | the week 14 % and Fable's 8 at 08:40 −05:00 (the driver's); 16 and 9 at 10:13 |

## The readers

Four Opus 5.5 readers by crate, reading only, each with a charter and a
report it appended to as it went. The reports are whole beside the gate
logs, `~/Library/Caches/attrition/gates/pass-1227-reader-{a,b,c,d}.md`.

| reader | range | tokens, minutes | checked | verdict |
|---|---|---|---|---|
| A, the sim's parity code (items 5403, 5431, 5432, 5434, 5436, 5440) | `a80ef43ec..29412d0fa` under `crates/sim` | 233 k, 7.9 | 31 sites at the address, the listing for item 5403 | nothing blocks; 10 fix-after, 10 notes |
| B, the harness and the reading tools (fourteen items' pins and tools) | the same range under `crates/rondata`, `tools/recomp`, `tools/explore` | 249 k, 10.1 | 24 claims: every tool's count and every moved pin | nothing blocks; 4 fix-after, 4 notes |
| C, the client's keys (items 5427, 5433, 5435, 5437, 5439, 5442) | those items' commits | 323 k, 13.1 | the seven entries and M from the install | no counted key wrong; 5 fix-after, 6 notes |
| D, the client's fidelity rows (items 5428, 5429, 5430, 5438, 5441) | those items' commits | 258 k, 10.8 | five rows against the document's definitions | two rows' states wrong, on three findings; 7 fix-after, 1 note |

**What each found, cut to what changes something:**

- **A.** Every site the six items cite does what the original does:
  the Bribe's pair before the liveness kill, the member walk on the
  slot's bit, the ledger's eleven sites, `calc_danger`'s predicate and
  weight, and `TECH_COST`'s term, which the listing settles (0 or 2
  gives two thirds, 4, 6 or 8 three halves, after Relics and before the
  science speedup). The misses are beside them: `push_group`'s member
  walk is one loop in the original and ours moved its pointing half
  alone; a pushed group is pruned against a record whose `who` the
  original would read as 0; a cast's target is asked hit points on its
  path check; three more sibling sites stand on hit points. The lister
  of sibling reads cannot see a site that asks `alive()`. Two tests
  cannot fail.
- **B.** No landed score rests on a dead run. Item 5435's mend of
  `airstrike_keys.py` reached two of its six counts, and `right_drag.py`
  has the same shape. `left_click.py`'s `who` 0 and `who` 1 maps are two
  histories, and its docstring calls them one state. The target and war
  oracle caps its own counts by a poke. Every pool packet runs with the
  reveal on, so no pick oracle runs the fog's gate. Row 29's per-line
  moves in the journals are printed drift, not assertions.
- **C.** M is 360 and the seven entries hold. Y and E's arms end in
  `Options::reset`, which shuts a citizen's build page, and ours keeps
  it; the Carrier's two answer on the seat's own alone; A's ground arm
  lacks the rush rules' gate; Y and E are counted on literal keys. 35 of
  the 44 lookup rows hold only that ours mints no air order.
- **D.** F10: the trader's search drops the daemon's visibility arms on
  a packet whose reveal is set, and §86.4 lists two differences of ours
  inside the question. F04 and F09: a right press on an empty selection
  starts no drag in the original, and ours measures the next left stroke
  from it. F15, F34 and F39 hold with fix-afters; F05's two terms are
  not the whole click.

**What the pass read again at the address**: `Groups::push_group` :17 to
:62; `Group::equals_group` :10 to :21 and `Group::clear` :14;
`Unit::check_target_path` :54 to :69; `Console::find_target_daemon` :78
to :86 and :176 to :180; `Console::down` :34 to :113; and ours at each
(`groups/group/pool.rs` :224, :265, :564, :1012, :1718;
`orders/attack.rs` :2194 to :2199; `client/src/input.rs` :3941, :4281).
Each is as the reader wrote it. Everything marked `FABLE:` or fix-after
is the readers' alone.

## The leaves, as they stand

| what | first parting | the leaf |
|---|---|---|
| row 29 (thirty-third) | 14,573, units | units record 42's `path[k]`: the original's five waypoints, (25433, 66657) to (29262, 63592), in the reverse order in ours; `tolerance` 384 and `flags` 0 on the last in the original and the first in ours. Four ranges |
| row 42 (thirty-fourth) | 5,349, units, groups, guys, world | who 7's group 448: `num` 5 and `stamp` 5346 in ours, `num` 1 and `stamp` 5348 in the original, which holds `o` 16, 155, 157 and 158 in group 451; `last_group[0]` 449 against 448. 45 ranges. Three probes of two passes moved no line |
| the sweep's two | state 0 (value 19), 52 (value 22) | items 5405 and 5443, as the tranche left them |

## Rulings

- **The gate says which a red is, and the driver's reading of one is no
  part of the chain** (entry 202 §5): the offline step's second run, the
  clock's unmeasured class, an open row's score among the merge pins,
  the runnable threads on the receipt.
- **The chain asks what stands ungated before a merge** (§5): two
  bookings past the last green gate is the bound.
- **Five rows are RATIFIED on the ledger and seven are `FABLE:`** (§3);
  the tranche's two are struck.
- **An item that names the ledger's section holds those rows** (§3).
- **F10 and F09 are Divergent; F04 stays Verified by naming its edge**
  (§4). A counterexample read at the address by a reader and again by
  the pass takes a row down without a run.
- **A row's lane lists the original handler's arms before it answers
  the second question** (§4).
- **A tool's count asks the stop line** (§6): thirteen sites in six
  tools are pinned as found and may only leave.
- **Row 29's take is the pass's, and item 5444 opens on the writer of a
  path** (§2).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5444 row 29 from 14,573 | rules, scoped; the first parity seat | row 29's first parting | who writes record 42's path on 14,572 to 14,573, each side |
| 5424 row 42 from 5,349 | rules, scoped; the first parity seat's next | row 42's first parting | who orders who 7's five on 5,346 to 5,348; then the ledger's two group rows, red first |
| 5443, 5405 the sweep's leaves | rules, scoped; the second parity seat | `Value sweep:` now | as the tranche wrote them |
| 5425 the thirty-fifth | rules, whole; unseated, last | its line as found | the lister, red on a placeholder |
| 5445 P21 from 292 of 360 | input, scoped; the client's first seat | P21's K of M | option −1's two, counted on `the frame returned` |
| 5448 F09, the right press on an empty selection | input, scoped; the first seat's next | divergent 8 → 7 | `drag_form.py` with the select group emptied |
| 5446 F05, the owner byte and the reveal | input, scoped; the client's second seat | its pixels past 4,919 | four terms, each switched off alone |
| 5447 F10, the trader's search | input, scoped; the second seat's next | divergent 9 → 8 | the search through `find_target`'s gate, red first |

## Built

Each seen red first; the red logs are in `pass-1227/`.

- `tools/release_gate.py`, `tools/explore/test_release_gate.py`:
  `_run_offline`, `offline_left` and `wait_for_quiet` (eight tests,
  `gate-load-red.log`); `_run_clock`'s `whole` and `CLOCK_UNMEASURED`
  (one test, four cases); `host_threads` and the receipt's `Host
  threads:` line (three tests); `MERGE_PINS` with the two open rows and
  `open_row_pins` (two tests, `merge-pins-red.log`).
- `crates/client/tests/clock.rs`: a second session that ends over the
  cores is unmeasured (`clock-red.log`, `clock-green.log`).
- `tools/gates.py`, `tools/explore/test_gates.py`: `--ungated`, three
  tests (`ungated-red.log`).
- `tools/brief.py`, `tools/explore/test_brief.py`: the ledger's holder
  on every other row lane's desk (`brief-red.log`).
- `tools/recomp/airstrike_keys.py`: four counts ask the stop line;
  `tools/explore/test_recomp_flags.py`: `ACountAsksTheStopLine`, red on
  those four (`recomp-counts-red.log`), thirteen older sites pinned.
- `tools/drives/quit-hold.drive`: five stills.
- `crates/client/src/play/fidelity.rs`: `COUNTS` 6, 9, 9, 13, 2, with
  rows F04, F09 and F10 of `docs/CLIENT_FIDELITY.md`.
- `docs/audit/2026-11-28-readings-1128.md`: A-12's two struck, A-13,
  five ratified rows and seven `FABLE:` rows; the count 2 → 5.
- `docs/RUNS.md`: run2823.
- `docs/LOOP.md`: three clauses (the chain's ask before a merge, what
  the gate says of a red, the ledger's holder).
- This record; entry 202 and its index row; the tracks' paragraph; the
  journal's entry; the queue; the rubric's row.
- `~/Library/Caches/attrition/handover/opener-commander-1227.md`.

## Not done, and said

- **The pass's commit is not gated.** The whole gate, the quarantined
  records' delete and the push are the commander's first acts, on the
  opener's line. Nothing of the pass is on `main` until then.
- **What loaded the host is not found.** The pass measured that it was
  not processor time and built the line that will name it; it did not
  reproduce a peak.
- **The gate's new arms have not met a loaded host.** Each is held by a
  test with the load injected. The first booking gate beside four lanes
  is their first real run.
- **No leaf was read past its print.** Row 29's reversed path and row
  42's split are numbers here; the pass read no function for either.
- **Seven `FABLE:` rows and every fix-after are one reader's reading.**
- **Thirteen counts in six emulator tools still count a run without the
  stop line.** They are pinned; the pass mended the one tool this
  tranche's key counts rest on and ran none of them.
- **No fix-after in product code was built.**
- **The readers ran no test**, but for reader B's one unit test of a
  tool.
- **The stills were not read against a photograph.** One was looked at,
  the question under ctrl Q.
- **The clock's curve against load cannot be read**: a passing session
  prints nothing, and the pass did not change that.
