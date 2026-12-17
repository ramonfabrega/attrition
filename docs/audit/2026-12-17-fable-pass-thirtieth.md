# The pass of 2026-12-17, third: four leaves on four desks, and the client's second seat goes to saving

*2026-12-17 from 09:08 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5, row 54c8dd84) handed over at `222906a45` after seven landings
off the pass of 2026-12-17, second, drained whole (`gate-drain-1219.log`),
no lane out: `Parity:` 247 of 248 whole, held out 239 of 240, `Play:` 19 of
26. The charter was the drain's opener; Ramon was on the row from about
09:17 and his words are in "Rulings". Decisions in entry 192. The pass
spawned no reader and no fork, and took four games.
`pass-1219/` below is `~/Library/Caches/attrition/pass-1219/`, outside both
archives. The pass before it is `2026-12-17-fable-pass-twenty-ninth.md`.*

## For Ramon

- **One row closed and one battery opened**: 247 of 248 games whole; the
  thirty-first came 5 of 8 as found, so four rows are open.
- **Each open row has its fault on the lane's desk**, read by the pass
  off a take of the original: one unit's speed, a fishing boat ours never
  builds, one army order of one computer, and an infantryman the original
  still has and ours does not. Four different faults.
- **Yours, taken**: the client's second seat is saving from the menu; the
  cursor waits behind it; diplomacy after saving lands.
- **Yours, taken**: Neon restarts for about two runs, sound first. The
  line to paste is in `handover/opener-neon-1220.md`.
- **Tranches are faster**: seven landings in about two hours, 5.14 USD a
  landing; a battery's eight takes ran two side by side in 33 minutes.
- **Your game**: `git pull` in the root checkout, then `cargo run
  --release -p client -- --record ~/play-1219.rcx --play`. Nobody has
  seen the new cursor on a screen yet; you will be the first.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1219/ (seven,
  each identical to the last pass's: the tranche changed nothing drawn).
- **The week**: 73 % at 10:00 −05:00, Fable's own 82; both reset
  2026-12-19 11:00Z. This pass took about two points of Fable's.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1219.log`) | `gate exit 0` on `222906a45`, HEAD = origin/main; whole, 9 of 9, 27.1 minutes, release 22.8; 274,426 fixture requests, none missing; admission 5.7 s summed over 687 leases; host load 3.6 to 7.8 |
| the row (`handover.py reap 54c8dd84`) | the old row's watcher stopped (pid 32702), the row stopped and forgotten |
| the reap (`archive_reap.py delete gate-drain-1219.log`) | 4 files of run2503 to run2506 gone from `~/ron-quarantine/2026-12-17`, 0.4 GiB, unread through 274,426 requests |
| the lanes (`pass-1219/tranche.txt`) | 7 sessions over 7 items, 35.95 USD, 5.14 a landing; 43.7 minutes on the clock a session, 12.0 working and 31.7 waiting (own gate 19.6, suite 7.6, other 3.9, message 0.5); 8 captures, all item 5300's; no DEEP |
| the gates (`pass-1219/gates.txt`) | 4 logs, 75.5 minutes, none red: three booking gates at tier 1 (22.7 beside four building lanes, 17.7 beside two or three, 8.0 beside one) and the drain; admission 348.7, 273.1, 19.7 and 5.7 s summed, longest 174.9 |
| the pass's takes (`pass-1219/takes.log`) | run2517 (row 111, 4,550 to 4,804, 60 s), run2518 (row 157, 23,579 to 23,833, 235 s), run2519 (row 37, 11,509 to 11,763, 149 s), run2520 (row 57, 9,306 to 9,560, 123 s): first launch 09:10:57, last waiter exit 09:21:41, every waiter 0, no Wine fault; each `agree on every one` against its file's other takes (run2498, run2502 and run2507; run2516; run2510; run2511); `away.sh` read the console idle 33,654 to 34,158 s |
| the acts (`pass-1219/acts.log`) | 09:21 to 09:57, 36 minutes: 0 damaged, 0 standing; the fold 0.0 GiB of 0.2; the debug profile's clean 9.3 GiB; 125 → 135 GB free |
| the open rows (`pass-1219/score-*.txt`, `print-*.txt`) | row 157: 23,583 on units and guys, 51 ranges; row 37: 11,513 on units, groups, guys, leaders and world, 1,876 ranges; row 111: 4,554 on units, deaths, guys, leaders and world, 38 ranges; row 57: 9,310 on units and guys, 2 ranges |
| the drift (`pass-1219/held-score.log`) | 143 tests green in 451 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1219/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1219/held-seams.log`, `seam-table.txt`) | 31 tests green in 480 s; 248 walks, 4 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 15 untimed tests timed, the thirty-first's among them; 3,227 tests, 13,648 s on the file's figures, from 3,212 and 13,468 |
| the inventory (`pass-1219/inventory.txt`) | exit 1 on the same four rows: the standing build trees 42.8 GiB of 40, Neon's old lane tree (`neon-gate-perf`) 17.1 of 10, the caches 36.0 of 20, the project 262.2 of 220; the archives 124.4 of 140; 135.2 GB free against a floor of 100 |
| act 8's scan (`pass-1219/blind-refs.txt`) | `report.py <exe> refs -` over the 16 open rows (never 353 less residue 337): 0 dead; the new row, the University's cycle, is called by a `rel32` from the building cycle's function |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the side branches (`git merge-base --is-ancestor`) | `neon/lab-1217` at `afdabad73`, `codex/tracer-hygiene` at `b545c2211` and `codex/gate-receipts` at `0222dd29a`: each unmoved and merged |
| the look (`pass-1219/look/look.log`, `tools/pass_look.sh`) | seven stills at `222906a45`, each exit 0 in 0 to 2 s, `--logs` empty and empty after; uploaded; each `cmp`-equal to the pass before's still of its name; one read, frame 12,000 with nothing selected: a city with its plate, farms, a camp, trees and a mountain, no bar and no minimap |
| the week (`lore limits`) | 72 % at 07:25 −05:00 and Fable's own 80, at the drain; 73 and 82 at 10:00; the reset 2026-12-19 11:00Z |

## The leaves, read against each other

| row | first parting | the leaf | what it shares |
|---|---|---|---|
| 57 (thirty-first) | 9,310, units and guys | one unit of who 5 (slot 4652, type 98): `last_speed` 25 in ours, 40 in the original; `avg_speed` 6 against 10; its last point ten short on x and y. 2 ranges | none |
| 157 (thirty-first) | 23,583, units and guys | the original holds one more unit, a Fishermen (type 317), eighteen ranges, and its guy; 27,344 unit ranges against 27,326; deaths whole to 23,686 | "a unit the original holds" with row 111, by another road |
| 37 (thirty-first) | 11,513, five lines | groups record 134 a march in the original (`ox` 41,568, `oy` 30,816, `order_num` 4, `form_num` 111), zeros in ours; who 2's leader byte 2540 1 against 0; 124 of who 2's units with other orders. 1,876 ranges | none |
| 111 (thirtieth) | 4,554, five lines | the original holds one more unit, an Assault Infantry (type 104); death records 7 and 65 other bytes; two leaders' bytes one higher in ours. 38 ranges | as row 157 |

Four seats. Row 57's units line agrees on 11,954 of 24,001 states, 2,644
of them past its first parting: a leaf that heals, then the game parts for
good from 10,983. Row 157 is 417 states from its end with walls, items and
goods whole throughout. Rows 157 and 111 are not one fault: in row 157 the
deaths line is whole and the original made a unit; in row 111 the deaths
line parts on the same state and two leaders' counts read one higher in
ours, which reads as a unit ours killed. That is the pass's reading of
the print, not a traced death.

## Rulings

- **Four leaves, four seats; row 57 first** (entry 192 §1, §2): its leaf
  is one field with both values on disk. Row 157 second. A freed parity
  seat takes row 37, then row 111.
- **The thirty-second takes a seat when two rows or fewer stand open**
  (§2).
- **`docs/CLIENT_INPUT.md` has a stub pool** (§3), held by the guard that
  holds the other three.
- **A take's section is one call of `tools/runs_section.py`** (§4).
- **Saving from the menu takes the client's second seat**, Ramon's word;
  a save is the recording so far (§5).
- **Neon: about two runs, sound first**, Ramon's word; the order and the
  second run's list are the pass's (§6).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5316 the thirty-first's row 57 from 9,310 | rules, scoped; the first parity seat | row 57's first parting | what sets that unit's speed on 9,309 in the original, off run2520 |
| 5314 its row 157 from 23,583 | rules, scoped; the second parity seat | row 157's first parting | which seat made the Fishermen on 23,582, and what ours' same seat did, off run2518 |
| 5315 its row 37 from 11,513 | rules, scoped; the next seat freed | row 37's first parting | what who 2 ordered on 11,512 in the original, off run2519 |
| 5311 the thirtieth's row 111 from 4,554 | rules, scoped; after 5315 | row 111's first parting | which death ours holds on 4,553 that the original does not, off run2517 |
| 5317 the thirty-second | rules, whole; at two rows or fewer open | its line as found | declared on the twenty-ninth's recipe |
| 5313 the original's keys, P21 from 53 | input, scoped; the client's first seat | `Play:`, P21's K | the University's cycle read to its end |
| 5318 saving from the menu, P25 | input, scoped; the client's second seat | `Play:` | what the menu and the recording hold today |
| 5312 the cursor, P22 | input, scoped; behind 5318 | `Play:` | the enemy arm's reach |

## Built

- `tools/runs_section.py` and `tools/test_runs_section.py` (five tests,
  three mutants killed: the duplicate check off, another run's agreement
  lines taken, an early end read as a full game), in the offline suite's
  list.
- `crates/sim/src/docs_guard.rs`: `docs/CLIENT_INPUT.md` joins the stub
  pool's guard, seen red at no stubs. `docs/CLIENT_INPUT.md`: §45 to §52.
- `docs/RUNS.md`: sections for run2517 to run2520, by the tool.
- This record; entry 192; the tracks' paragraph (the pass of 2026-12-13's
  retired to its record); the journal's entry; the queue; one clause of
  `docs/LOOP.md`'s act 9, and act 2's story trimmed to hold the section
  under its ceiling.
- `~/Library/Caches/attrition/handover/opener-neon-1220.md` and
  `opener-commander-1220.md`.

## Not done, and said

- **No leaf was read past its print.** Each item's first act is a
  question; the pass named no mechanism for any of the four.
- **Nobody has seen P22's cursor drawn.** No still draws a pointer, and
  the seven stills are the pass before's to the byte.
- **A still with nothing selected carries no bar and no minimap**, as at
  the pass before. Whether the window does is not read here; a person's
  game will say.
- **Neon's report of a bare whole gate was not reproduced** and the hole
  in the refusal is open; it is the first item of Neon's second run.
- **Astra's two fix-afters of entry 190 §1 stand**; its branch did not
  move.
- **The Wine page fault of item 5288 (parked 5288d) was not chased**: no
  take of this pass or this tranche met it.
- **No person has played the client since 2026-11-25.** Ramon plays
  after this pass's push.
- **Four rows of the inventory stand over budget**, the same four.
- **One still of seven was read.**

## The gate

`gate-pass-1219.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end and the offline suite's new file.
