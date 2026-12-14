# The pass of 2026-12-13: a take's log goes cold at its booking, and what the archive does not need stands in quarantine

*2026-12-13 from 23:45 −05:00, the `steer` row on Fable 5.2, the tranche's
opener. `commander` (Opus 5.5) handed over at `7d8e57b38` after twenty-two
landings off the pass of 2026-12-12 (items 5218, 5219, 5221 to 5235 and
5237 to 5241), gated whole (`gate-drain-1213.log`), no lane out: `Parity:`
206 of 208, held out 198 of 200. The charter was the handoff's: a disk
floor lowered to 60 GB on Ramon's word and left to this steer, an archive
audit to turn into a quarantine, a driver's mistake worth a refusal, a
handoff at both its ceilings, two rows with no ranges at their words, and
four items to seat. Ramon was away; the console had been idle 44,794 s at
the start. Decisions in entry 186. The pass spawned no fork and no reader,
and took two games. `pass-1213/` below is
`~/Library/Caches/attrition/pass-1213/`, outside both archives. The pass
before it is `2026-12-12-fable-pass-twenty-third.md`.*

## For Ramon

- **Parity reads 206 of 208**, from 189 of 192. The tranche closed one
  Huge-map battery and declared three; the last two came 7 of 8 whole on
  first score. The pass moved no game.
- **The disk is fixed at its cause.** What filled it was one day's raw
  trace logs, 74 GiB that waited a day for a pass. A booking gate now
  compresses its own landings' logs, and tonight's pass freed 82 GiB: 191
  GB are free, and the floor is 100 again.
- **Yours: 50 GiB in `~/ron-quarantine/2026-12-13/`.** The ranges records
  of 87 runs whose rows are whole now. If tonight's gate is green, no test
  reads them. Say the word and they are deleted; each can be retaken from
  its recording. `quarantine.py --undo` in `pass-1213/` puts them back.
- **Yours: the next battery's shape** (item 5245, seated). Booked as the
  Huge map again, residue 6, and it runs as booked unless you change it. With the last two at 7 of 8, the Huge map is close to
  where the small map was when you moved on from it.
- **New: two games counted whole end on a different tick than the
  original's** (item 5246, next in line for a seat). The twelve checksums
  do not see it.
- **Yours still: the lane count** (I would keep four), **the renderer**
  (nothing drawn, a fourteenth pass), and **530 merged lane branches on
  origin**, which no session may delete.
- **I took two captures in the night**, 23:57 to 00:40, with the console
  idle about twelve hours.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1213.log`) | `gate exit 0` on `7d8e57b38`, HEAD = origin/main; whole, 68.6 minutes, its release step 58.8 |
| the row (`handover.py reap d05269f5`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, ae3f6216 |
| the lanes (`pass-1213/tranche-workers.txt`) | 22 sessions over 22 items, 147.55 USD, 6.71 a landing; 136.6 minutes on the clock a session, 12.6 working and 124.1 waiting (own gate 47.7, capture 26.2, other 21.4, suite 16.6, message 8.0); two past 300 k (5228 at 309, 5231 at 312); 31 captures |
| the gates (`pass-1213/tranche-gates.txt`) | 16 logs, 877.9 minutes: 15 scoped (14 widened), 1 whole; 1 red; admission 52,877 s summed, longest 2,724 s; a green booking gate 21.7 to 77.7 minutes, mean 57.5; its release step, widened, mean 51.0 |
| the open rows (`pass-1213/score-*.txt`) | three, as pinned: the twenty-third's 103 on 15898, the twenty-fifth's 28 on 11890, the twenty-sixth's 98 on 9155; 131 to 343 s each |
| the solve (`pass-1213/solve-row28.txt`) | groups at 11890: one one-byte fit, record 333 `id..march` byte 16, 113 ours and 29 theirs |
| the takes (`pass-1213/takes.log`; `docs/RUNS.md`) | runs 2455 and 2456, 23:57:46 to 00:40:15, each exit 0, pool lane 1, no relaunch; 26.7 GiB of ranges raw, one record ended by the tracer's 20 GiB cap on 18906; each equal to its file's other takes on every shared frame; 124 → 87 GB free, 110 after the split |
| the leaves (`pass-1213/print-y-row28-take.txt`, `print-z-row98-take.txt`) | entry 186 §5: 1 range on row 28's first parting, 45 on row 98's |
| the drift (`pass-1213/held-score.log`) | 51 tests green in 2,653 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1213/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1213/held-seams.log`, `seam-table.txt`) | 26 tests green, 2,938 s; 208 walks, 3 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 750, replaced 331, open 559, from 749 and 560 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 27 untimed tests timed; 3,093 tests, 22,843 s, from 19,574 |
| the ledger (`tools/ledger.py --count`) | 0 open; no `FABLE:` marker in the tranche's documents |
| act 1 (`pass-1213/acts.log`) | 0 damaged; the fold 0.2 GiB of 0.4; the debug profile cleaned, 14.3 GiB; 118 → 124 GB free |
| the archives by inode (the pass's own walk, `pass-1213/unread-freeable.json`) | 641,273 files, 244.1 GiB: trace logs 91.0 (74.2 inside 24 hours), ranges 64.9, frozen 19.6, dumps 12.8, other 55.8; the audit's unread trees hold 168.0, not 284.5 |
| the freeze (`pass-1213/freeze-acts.log`) | 02:51 to 03:49 −05:00, exit 0, off the drain gate's lister rows at two hours' minimum age: 60 logs frozen, 82.19 GiB allocated freed, 2 skipped; 109 → 191 GB free |
| the quarantine (`~/ron-quarantine/2026-12-13/manifest.tsv`) | 409 files of 87 trees, 50.0 GiB, none with a second name |
| the inventory (`pass-1213/inventory.txt`, `inventory2.txt`) | before the freeze, exit 1: the archives 255.2 GiB of 140, the project 331.0 of 220, 109.2 GB free. After it and the quarantine, exit 0: 122.9 and 198.9, 191.4 free against a floor of 100; with the quarantine counted, 172.9 and 248.9 |
| the week (`lore limits`) | 11 % at 23:50 −05:00, Fable's 3; 12 % at 02:55, Fable's 6; the reset 2026-12-19 11:00Z |

## Rulings

- **A booking gate freezes its own landings' trace logs, and a pass off a
  drain freezes at two hours; the floor is 100 GB again** (entry 186 §2).
- **The unread ranges records stand in quarantine; the deletion is
  Ramon's** (§3).
- **The splitter refuses a trace log by its name; a probe asks the
  binary's own dep-info** (§4).
- **Three rows and the twenty-seventh's declaration take the four seats;
  the two game ends take the first that frees** (§5). The pass wrote it
  the other way round first and a guard refused it.
- **The handoff's closed chapters live in `docs/TRACKS.md`, and the
  batteries' lines are outside its line count** (§6).
- **Seven parked findings rest**; one closed with the seam walk (§7).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5242 row 103 | rules, scoped; the client's | the twenty-third's line | builds the defeat's two arms item 5238 read, each with a killer, then the score |
| 5243 row 28 | rules, scoped; the chain's | the twenty-fifth's line | what stamps group 333 in ours on the tick from 11889 and theirs' gate on it, then the build |
| 5244 row 98 | rules, scoped; parity's | the twenty-sixth's line | which death theirs' record 25 is and what took it on the tick from 9154, then the build |
| 5245 the twenty-seventh | rules, whole; the fourth | its line as found | declared before any file; the trunk taken before the first score |
| 5246 the game ends | rules, scoped; unseated, first | `GAME_END` 102 of 105 | each take's first-entry coverage on its closing frames names theirs' arm; row 93 first |

## Built

- `tools/freeze_booked.py` and its four tests, seen red on a mutant;
  `tools/gate_run.sh` runs it after a green scoped gate.
- `tools/trace/freeze.py --logs … --only RUN…` and `log_plan(only=)`,
  seen red; `tools/pass_freeze.sh --min-age H` and `--only "<runs>"`.
- `rondata::trace::Log::read`: the log first, its sums file on a missing
  log, one open. The existing cold-log tests hold it; the race itself has
  no test.
- `tools/trace/report.py`: a cold log names its thaw, seen red.
- `tools/trace/split.py`: `trace_log`, a refusal by name, seen red; the
  undo stays free.
- `tools/check.sh probe`: the binary's `.d` file, seen red.
- `tools/pass_takes.sh`: a take's record is split as it is filed, seen
  red in the dry run.
- `docs_guard`: `BATTERY_LINE`, `HANDOFF_LINES` 32, seen red at 31.
- `docs/TRACKS.md`: "What stands closed, as the code pins it", and this
  pass's paragraph. `docs/RECGAME.md` §128 to §133, six stubs.
- `docs/RUNS.md`: runs 2455 and 2456. `census::RUBRIC_TERRITORY_*`
  re-pinned.

## Not done, and said

- **The booking freeze has run on no gate** (§2). Its first `Freeze:`
  line is the next tranche's to read.
- **The quarantine script is not a tool**: its second writing, after
  2026-12-04; a third graduates it.
- **A battery's chain is not graduated** (§7), a sixth writing ahead.
- **The gate grew ten minutes** and no item is booked against it (§7).
- **The thaw line is not in the brief's frame**: the frame is at its
  ceiling, and `report.py` says it instead.
- **`repin_held.py` does not write a declaration's `found` column**, a
  third pass. **The runner's price for a ranges take is not corrected**,
  a fourth: a Huge-map take wrote 3.1 and 3.9 GB a thousand states.
- **No parked reading was read at the address.**
- **No render pair was drawn**: the pass designed no render step.
- **`docs/LOOP.md` is unchanged**: its sections may only shrink, and the
  new rules are held by `gate_run.sh`, two tools' headers and a guard.

## The gate

`gate-pass-1213.log`, whole with `--require-fixtures`, on `174e8939c`: **red, exit 1, on one test, the pass's own.**
`capture::readers::every_reader_of_a_path_opens_a_dump_through_the_door_or_names_its_reason` counted three raw opens
in `trace/log.rs` where two are listed: the reader's fallback had been written as a second `std::fs::read`. Every
other test passed (3,092 of 3,093 in the library) with the freeze and the quarantine in place, 269,371 fixture
requests and 0 missing, which is the quarantine's proof. The fix is the second commit: one open site, tried on the
log and then on its sums file.

`gate-pass-1213b.log`, whole with `--require-fixtures`, on that commit. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before each commit the pass ran `tools/guard.sh` and the tools'
own tests green on the tree, and before the second the lister, the log's tests and clippy.
