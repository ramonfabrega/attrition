# The pass of 2026-12-03, second: what the project holds on disk, a budget for it, and thirty-two gigabytes that were second copies

*2026-12-03 from 19:56 −05:00, the `steer` row on Fable 5.2, the drain's
opener. `commander` (Opus 5.5) handed over at `d68da439a` after
twenty-one landings off the pass of 2026-12-03 (items 5007 to 5027, with
4998 and 5013), gated whole (`gate-drain-1203b.log`), no lane out. The
charter was the handoff's: the disk inventory Ramon asked for, then the
seats. Ramon was at the machine and spoke three times; his words are in
"For Ramon". Decisions in entry 173. The pass spawned no fork and no
reader; its one capture died. `pass-1203b/` below is
`~/Library/Caches/attrition/pass-1203b/`, outside both archives. The
pass before it is `2026-12-03-fable-pass-twelfth.md`.*

## For Ramon

- **The project holds 203 GiB, down from 243, and 148 GB is free, up
  from 108.** `python3 tools/disk_inventory.py` prints it by class
  against a budget; `--check` fails outside it, and every pass runs it.
- **32 GiB of the archive was the same bytes twice.** One executable
  stood 1,560 times. Folded into hard links after a byte-for-byte
  compare; nothing left the archive, and a manifest names every path.
- **New takes are small.** A ranges take now starts at the frame it
  asks about. It is built and tested, and not yet proven on a real
  take: the one I launched died as you stopped the captures.
- **Queued, the structural fix**: tests read small windows and sums
  files, and a raw capture nothing reads goes cold under a stronger
  compressor (items 5032 to 5034). On trial files that is 2 to 6 times
  smaller again.
- **Yours: deleting 35 ranges takes no test reads, 14.7 GiB.** Each is
  re-takeable in about eight minutes. Not done without your yes.
- **Held on your word**: `commander` is not spawned, and no capture
  runs while you are at the machine. Three row takes are owed.
- **Found**: 40 of 96 held-out games are ended early by the original
  and nothing checks that ours ends there too (item 5035).
- **The loop:** 21 landings in 17 h 37 min, 150.64 USD at list, 7.17 a
  landing, from 7.19. The week read 77 % at 19:55 −05:00; Fable's 48 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1203b.log`) | `gate exit 0` on `d68da439a`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 21 landings since the last pass (backstop 20)`; 116 GB free |
| the landings (`git log --first-parent 9e4e3e3e8..`) | 21 over items 5007 to 5027, 4998 and 5013, booked between 01:38 and 19:15 −05:00: thirteen on rows (three of them first acts: 5015, 5018, 5023), six on instruments, two batteries |
| the lanes (`pass-1203b/tables-tranche.txt`) | 22 sessions, 150.64 USD, 7.17 a landing; 118.1 minutes on the clock, 13.7 working and 104.4 waiting (own gate 41.6, suite 17.5, captures 12.4, messages 9.9); two past 300 k (4998 at 310, 5007 at 309); 18 captures |
| the gates (`pass-1203b/tables-gates.txt`) | 19 logs, 561.2 minutes: 17 scoped (15 widened), 2 whole, 4 red (5010 on the candidates' test, 5011 on recon4300-2's word, 5013 at its first step, the drain on the spent guard); admission 25,116 s summed, longest 1,219 s |
| what a seat bought (the booking commits) | row 1 15603 → whole, 8,398 states, one landing; row 101 15729 → whole, 8,272, two; row 61 3938 → whole, 1,239, two; row 41 4309 → whole, 19,691, four; row 81 3826 → 7683, 3,857, four: 41,457 states and four games for 84.37 USD |
| the inventory as found (`pass-1203b/inventory-before.txt`, 20:00) | the project 243.3 GiB: `~/ron-golden` 128.2, `~/ron-data` 44.0, build trees 32.7, caches 18.1, transcripts 9.1, prefixes 6.7, temp 4.3; 108 GB free |
| the archives by class, as found | ranges records 42.4, packets 37.2, trace logs 37.7, gamelog dumps 29.4, executables 11.7, the decoded cache 5.3, images 3.5 |
| the archives' growth (a file's last write, by ISO week) | 20.4, 27.2 and 35.4 GiB in weeks 47, 48 and 49, over 264, 266 and 156 landings; ranges records 9.2, 17.6 and 13.3 of it |
| what the gate asks for (`pass-1203b/requested-by-class.txt`, the drain's fixture audit) | 3,178 fixtures, 65.4 GiB of the archives; 61 ranges takes asked for, 26.9 GiB, and 35 not, 14.7 GiB |
| the second copies (`pass-1203b/dedup-dry.txt`, `dedup-link.txt`, `dedup-manifest.tsv`) | 32.4 GiB in 2,378 sets; 32.2 folded over 8,881 names, 33 pairs differed past the sample and were left, 0 failed; executables 11.45, trace logs 10.02, dumps 9.65, images 0.97 |
| the archives after it (`archive_compress.py --check`) | `scan: 0 damaged, 0 standing` |
| the compressors on trial (`pass-1203b/zstd-trial.txt`) | a ranges piece of 1 GiB: 160 MB in place, 27 under `zstd -3 --long=27`, 16 under `-19 --long=31`; a trace log of 726 MB: 96, 73, 45; a dump of 12.8 MB: 0.24, 0.08, 0.06; a packet of 857 MB: 202, 125, 97; run1976's trace, 2.2 GB, stands raw |
| one record past 2^31 bytes (`split.py`) | `lab-experiments/2026-11-18-codex-combat-replays/oracle-b`: 2.00 GiB to 0.20 in three pieces |
| the inventory at the pass's end (`pass-1203b/inventory-after.txt`) | the project 202.7 GiB, the archives 131.5; 148 GB free; `Within the budget.` |
| the budget's check (`disk_inventory.py --check`) | exit 1 with the floor set to 900, exit 0 as written |
| the open rows (`pass-1203b/score-row*.txt`) | row 81 world 7683; row 91 units and guys 6869, of 7,028; row 131 units 2098, of 8,832; each holds sums alone |
| the drift (`held_out_games_score_as_pinned --nocapture`, twelve tests green, 616 s) | `nothing moved` |
| the draws battery (`battery_measure --ignored`) | exit 0, nine as pinned |
| the seam table (`held_seams`; `pass-1203b/seam-table.txt`) | 96 walks, 3 open; one hook an open row enters and no whole row does, `tribe_bonus_not_lakota`, on row 131, 3,426 states past its parting |
| the suite re-timed (`suite_timings.py --stale-only`) | 32 stale tests re-timed: 2,917 tests, 9,192 s |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| the take (run2005, row 91 from frame 6865, every line) | launched 20:59:45, dead by 21:00 with `extra lifecycle or fault records`; a ranges record of its 32-byte header; Ramon stopped the captures at that minute |
| the parked findings (the journals' `## Parked`) | nineteen over twenty-one journals; no `FABLE:` marker |
| the ledger (`python3 tools/ledger.py`) | 0 open |
| the week (`lore limits`) | 77 % at 19:55 −05:00, its reset on 2026-12-05 at 06:00; Fable's 48 |
| the rows and trees | the old driver row reaped by `handover.py reap 667c35bc`; no lane row and no builder tree stood |

## Rulings

- **The project has a budget** (entry 173 §3), and a row outside it is
  a pass's first ruling.
- **A second copy is folded at every pass** (§2), after the compressor.
- **A ranges take starts at its word and keeps every line** (§4).
- **Compression is not deletion; deleting a take is Ramon's** (§5).
- **Item 5032 seats ahead of row 81 once** (§8), against entry 172 §4.
- **The thirteenth is seated as booked** (§8). Entry 170 §4 stands.
- **Nineteen parked findings** (§8): 5019a is item 5035, 4998a is in
  item 5034, and the rest stay in their journals.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 5029 row 91 | rules, whole; the chain's | the twelfth's line, row 91 from 6869 | the take from frame 6865, every line, to 7,028 | the take dies twice on `RNG_FROM` |
| 5030 row 131 | rules, whole; the ledger's | row 131 from 2098 | the take from frame 2094, 250 states | the same |
| 5031 the thirteenth | rules, whole; parity's | the thirteenth's line as found | eight rows declared; eight takes of sums | Ramon names another shape before the declaration |
| 5032 ranges, sliced and cold | rules, scoped; the client's | the ranges records' GiB, 39.7 | a lister of the sets each asking test reads | a test the headline counts reads a record whole |
| 5028 row 81 | rules, whole; unseated | row 81 from 7683 | the take from frame 7679, 250 states | — |
| 5033 trace logs | rules, scoped; unseated | the trace logs' GiB, 23.1 | a lister of what each reader takes from a log | the draws' readers need the log whole |
| 5034 three raw files | rules, scoped; unseated | their GiB, 9.2 | the dump reader over pieces | — |
| 5035 the end compared | rules, scoped; unseated | rows whose end ours holds, of 40 | how the original's close reads in one take | the takes do not say why the game closed |

## Built

- `tools/disk_inventory.py` and its test: the walk, the classes, the
  budget, `--check`.
- `tools/archive_dedup.py` and its test: the fold, seen red with the
  byte compare removed.
- `tools/trace/ranges.h`, `tracer.c`, `ranges_test.c`: `RNG_FROM`.
  `tools/explore/unattended_capture.py` and its test: a take sized by
  its window.
- `tools/pass_acts.sh`: the fold after the compressor and the inventory
  at the end. `tools/offline_tests.py`: the two suites.
- The paperwork: entry 173, its index row, this record, the queue's
  handoff, lanes line and eight items, act 11 of `docs/LOOP.md`, the
  tracks' paragraph (the pass of 2026-11-30, second's moved to its
  record), the journal's entry, the suite's timings, the rubric's row.

## Not done, and said

- **None of the three row takes was taken.** Ramon holds the captures.
  Each is its lane's first act, a gigabyte raw under `RNG_FROM`.
- **`RNG_FROM` is not proven on a take**, and why run2005 died is not
  read.
- **Which tests read a ranges record whole** is not measured; the leaf
  tests read by frame, and the sample's and the start walk's readers
  were not read.
- **What a trace log's readers take from it** is not measured.
- **A lane's tree was not measured** (none stood), nor what release
  `incremental` buys against the 7 GiB it holds a tree.
- **The fixture audit is not the corpus.** What the gate opens outside
  it, the packets among it, is not listed.
- **The runner still copies the executables into a take.** The fold
  takes them back at each pass; the copy itself was left.
- **The pass opened no window and drew no still**, a third time.
- **The blind list's four open rows** were not scanned.
- **Sixteen parked findings were not read** past their journals' words.

## The gate

`gate-pass-1203b.log`, whole, on the pass's commit. Its exit line is the
handover's: the opener names the log, and the driver's first act reads
it. The handover itself waits on Ramon's call.
