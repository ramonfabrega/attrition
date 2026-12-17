# The pass of 2026-12-17, second: nine takes filed, and a row that moved on the merged tree

*2026-12-17 from 05:26 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5, row e9698ac5) handed over at `d14fbd560` after seven landings
off the pass of 2026-12-17, drained whole (`gate-drain-1217b.log`), no lane
out: `Parity:` 246 of 248 whole, held out 238 of 240, `Play:` 19 of 26. The
charter was the drain's opener; Ramon wrote nothing on this row. Decisions
in entry 191. The pass spawned no reader and no fork, and took one game.
`pass-1218/` below is `~/Library/Caches/attrition/pass-1218/`, outside both
archives. The pass before it is `2026-12-17-fable-pass-twenty-eighth.md`.*

## For Ramon

- **Two rows are left of 248**, both the thirtieth's, and each has its
  leaf on the lane's desk. Row 31 is one group that holds a member in the
  original and none in ours; every other line of that game is whole.
- **The tranche was cheap**: seven landings, 35.86 USD at list, 5.12 a
  landing. A lane waited 26 of 37 minutes a landing, where the tranche
  before waited 74 of 87. Neon's reservations did that.
- **Passes had stopped filing their own takes**, mine included: nine
  games over three passes with no entry in the runs' ledger, which is
  why the last tranche opened on refused briefs. All nine are filed, and
  the queue's check now fails on a take it names with no entry.
- **Neon's last three commits are in** (documents). It has not run since
  01:59 yesterday, and its tier-1 proposal still cites a file nobody can
  open, so that stays unratified.
- **Neon reports a whole gate run bare from Astra's tree beside a drain.**
  The code allows it: the refusal only reads a Claude session. I did not
  reproduce it or mend it; it is in Neon's note as its next build, and
  the rule for now is that every whole gate goes through `gate_run.sh`.
- **Home, decided**: on an empty selection it will do nothing, as the
  original's, from the landing that answers the original's own key to
  the city. Until then it keeps the capital.
- **Yours: the client's order.** Saving from the menu (P25) and diplomacy
  in the window (P26) still have no seat, and both are on the finish line.
- **Yours: Neon for sound** (P7, P20, P24, all in `audio.rs`).
- **Your game**, still: `cargo run --release -p client -- --record
  ~/play-1219.rcx --play` after `git pull` in the root checkout.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1218/ (seven).
- **The week**: 71 % at 05:42 −05:00, Fable's own 80; both reset
  2026-12-19 11:00Z. This pass took about two points of Fable's.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1217b.log`) | `gate exit 0` on `d14fbd560`, HEAD = origin/main; whole, 9 of 9, 26.9 minutes, release 21.7; 273,242 fixture requests, none missing; admission 5.3 s summed; host load 4.5 to 8.5 |
| the row (`handover.py reap e9698ac5`) | the old row's watcher stopped (pid 58228), the row stopped and forgotten |
| the reap (`archive_reap.py delete gate-drain-1217b.log`) | 4 files of run2490, run2491, run2492 and run2501 gone from `~/ron-quarantine/2026-12-17`, 0.4 GiB, unread through 273,242 requests |
| the lanes (`pass-1218/tranche.txt`) | 7 sessions over 7 items, 35.86 USD, 5.12 a landing; 37.3 minutes on the clock a session, 11.0 working and 26.3 waiting (own gate 16.3, suite 5.8, other 2.1, script 1.9); 4 captures; no DEEP |
| the gates (`pass-1218/gates.txt`) | 4 logs, 91.1 minutes: three booking gates at tier 1 (27.1 green beside four building lanes, 19.4 red beside two, 17.7 green beside one) and the drain; admission 819.1, 364.8, 7.4 and 5.3 s summed, longest 160.5; the red one on `the_thirtieth_held_out_games_score_as_pinned_row_31` alone |
| a row's score pin as a gate's red (`gates.py --since gate-pass-1210.log`) | 78 booking gates and 17 reds of 128 gates since 2026-12-10; one red on a held-out row's score pin, this tranche's |
| the pass's take (`pass-1218/takes.log`) | run2508 (row 31, from 10,943 to 11,197): launched 05:28:43, waiter exit 0 at 05:31:17, 151 s launch to exit, no Wine fault; `agree on every one` of 11,198 frames shared with run2494 and 6,036 with run2504 |
| Neon's branch (`git diff 141073774 origin/neon/lab-1217`) | 3 commits, 4 files, 99 lines added and 4 removed: one test line (already on the trunk), `docs/ORACLE.md` +42, `docs/TEST_PERFORMANCE.md` +3, its journal 53; its own gate `gate-neon-lab-1217b.log` exit 0 on `436a9f4b0`, 9 of 9, 272,054 fixture requests and none missing; merged clean at `1128dff03` |
| the acts (`pass-1218/acts.log`) | 05:32 to 06:01, 29 minutes: 0 damaged, 0 standing; the fold 0.0 GiB of 0.1; the debug profile's clean 10.2 GiB; 131 → 137 GB free |
| the open rows (`pass-1218/score-*.txt`, `print-*.txt`) | row 31: 10,947 on groups alone, 7 ranges of one record, groups agreeing on 11,378 of 12,136 states and every other line whole; row 111: 3,415 on units, ammo, deaths, guys, leaders and world, 159 ranges, as the pass before |
| the drift (`pass-1218/held-score.log`) | 135 tests green in 417 s (540 s at the pass before, beside its readers); `repin_held.py`: nothing moved |
| the draws battery (`pass-1218/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1218/held-seams.log`, `seam-table.txt`) | 30 tests green in 474 s; 240 walks, 2 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 1 untimed test timed (item 5304's `a_help_key_reads_three_entries_by_path`); 3,212 tests, 13,468 s on the file's figures, from 3,211 |
| the inventory (`pass-1218/inventory.txt`) | exit 1 on the same four rows: the standing build trees 42.5 GiB of 40, Neon's old lane tree (`neon-gate-perf`) 17.1 of 10, the caches 35.8 of 20, the project 260.3 of 220; the archives 123.8 of 140; 137.9 GB free against a floor of 100 |
| act 8's scan (`pass-1218/blind-refs.txt`) | `report.py <exe> refs -` over the 15 open rows (never 352 less residue 337): 0 dead; 12 called by a `rel32` from a named function, 3 pointed at alone (`IFaceMarket::vftable` +0x178, two entries of `ScenarioFuncSet::init_funcs`) |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the filed-run check on three handoffs (`queueledger.unfiled_runs`) | `ee42c5dae`: 2490, 2491, 2492; `1c7062055`: 2502 to 2507; `d14fbd560`: 2490, 2491, 2492, 2502, 2507; this tree: none |
| the look (`pass-1218/look/look.log`, `tools/pass_look.sh`) | seven stills at `1128dff03`, each exit 0 in 0 to 2 s, `--logs` empty and empty after; uploaded; one read, a Citizen selected at frame 3,294: the panel names it, the HUD and the city's plate stand, nothing booked |
| the week (`lore limits`) | 70 % at 04:21 −05:00 and Fable's own 78, at the pass's start; 71 and 80 at 05:42; the reset 2026-12-19 11:00Z |

## The leaves, read against each other

| row | first parting | the leaf | what it shares |
|---|---|---|---|
| 31 (thirtieth) | 10,947, groups | record 194: `num` ours 0, the original's 1; six ranges of one member in the original alone, a two-byte `[67, 8]` first, call sites 0x70843a to 0x7084ae; 772 ranges against 778 | none |
| 111 (thirtieth) | 3,415, six lines | the original holds one more death, ours one more unit (who 0, type 104) and a round still in flight | item 5289's note on a round that lands inside its tick |

Two seats. Row 31's groups line agrees on 11,378 of 12,136 states: it
parts on 10,947 and stays parted for 758, to the game's end on 12,135,
with eleven lines whole throughout. A group's membership and nothing a
unit, a building or a leader holds.

## Rulings

- **A run the queue names is a filed run** (entry 191 §1), held by
  `tools/queueledger.py` on the reflex.
- **Row 31's move on the merged tree is read where it moved** (§2): the
  pass took its ranges and printed the leaf. **No step is built** to score
  the open rows ahead of a booking gate's release step: one gate of 78.
- **`neon/lab-1217` is settled to `afdabad73`** on the pass's own reading
  (§3). The tier-1 table is not ratified. A whole gate goes through
  `gate_run.sh` whoever runs it; the lock in the gate itself is Neon's.
- **Home on an empty selection is the original's, nothing**, from the
  landing that answers `_CYCLE_VILLAGE` (§4).
- **Four seats, as entries 189 §5 and 190 §4** (§5).
- **No row of the blind list is ratified residue** (§6): 0 of 15 dead.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5306 the thirtieth's row 31 from 10,947 | rules, scoped; the first parity seat | row 31's first parting | which group record 194 is, and what joined it on 10,946 in the original, on run2508 |
| 5303 its row 111 from 3,415 | rules, scoped; the second parity seat | row 111's first parting | ours' round at `add_ammo_to_slot` against the death the original holds, on run2502 |
| 5300 the thirty-first | rules, whole; the seat of the first row to land | its line as found | declared on the twenty-ninth's recipe |
| 5307 the original's keys, P21 | input, scoped; the client's first seat | `Play:`, P21's K | parked 5299b's reading, then the building cycles and Home |
| 5308 the cursor, P22 | input, scoped; the client's second seat | `Play:` | the install's cursor table, read at test time |

## Built

- `tools/queueledger.py`: `named_runs`, `unfiled_runs`; a run the queue
  names as made has its section, a run said to come whose directory
  stands in the archive is a note. Six tests in
  `tools/explore/test_queueledger.py`; the one that runs the tree's own
  queue was red on run2508 until the pass filed it.
- `docs/RUNS.md`: sections for run2490, run2491, run2492, run2502,
  run2507 and run2508.
- `docs/LOOP.md`: three clauses of the passes' section (act 8, act 9, act
  13), the section a byte longer and under its ceiling.
- This record; entry 191; the tracks' paragraph (the pass of 2026-12-12's
  retired to its record); the journal's entry; the queue.
- `~/Library/Caches/attrition/handover/opener-neon-1219.md` and
  `opener-commander-1219.md`.

## Not done, and said

- **No leaf was read past its print.** Each item's first act is a
  question; the pass named no mechanism for either row.
- **Neon's report of a bare whole gate beside the drain of 2026-12-17 was
  not reproduced**, and the hole in the refusal is open: a session of
  another harness can still run `release_gate.py` whole with no lock.
- **The pass read Neon's three commits itself.** No second reader saw the
  section on side-by-side takes; its figures are Neon's.
- **Astra's two fix-afters of entry 190 §1 stand**, and Astra's branch
  did not move this tranche.
- **The rebuilt tracer was held on state takes only**, as the pass before
  said; run2508 is one more.
- **The Wine page fault of item 5288 (parked 5288d) was not chased**: no
  take of this pass or this tranche met it.
- **5297a, the nuke loop's seat test, names no score** and stays in its
  item's journal, with the four other `defeated[j]` skips it lists.
- **No person has played the client since 2026-11-25.**
- **Four rows of the inventory stand over budget**, the same four as the
  pass before; Neon's old lane tree is Neon's to leave.
- **One still of seven was read.**

## The gate

`gate-pass-1218.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end and the ledger's own suite. The
filed-run check was red once on this tree, on run2508, between the take
and its section: the fault it was written for.
