# The pass of 2026-12-15: the war was fought against computers that were switched off

*2026-12-15 from 21:15 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5) handed over at `dbc6398d5` after ten landings off the pass of
2026-12-14 (items 5264, 5265, 5255, 5266 to 5271 and 5256), gated whole
(`gate-drain-1215.log`), no lane out: `Parity:` 224 of 224, held out 216 of
216. The charter was Ramon's word of the day
(`~/Library/Caches/attrition/handover/ramon-for-steer-1215.md`): the war
earlier, the batteries more aggressive, and anyone at the gates. He was on
this row through the pass. Decisions in entry 188. The pass spawned one
reader (Opus 5.5, by its transcript) and no fork, and took no game: the
console was in use (`away.sh` exit 1). `pass-1215/` below is
`~/Library/Caches/attrition/pass-1215/`, outside both archives. The pass
before it is `2026-12-14-fable-pass-twenty-fifth.md`.*

## For Ramon

- **Parity reads 224 of 224**, from 221. Ten landings in a day, 71.92 USD
  at list, 7.19 a landing. The pass moved no game.
- **You were right about the war, and by more than the note said.** From
  round 20 four rows of eight fought, 33 marches, 9 of them at a computer
  that was thinking. From round 1: eight rows, 201 marches, 94.
- **Every battery since the tenth has had the computers' AI off for
  11,400 of its 24,000 frames.** The human's seventeenth order is the `ai
  off` cheat and nothing turned it back until round 36. The twenty-ninth
  sends it twice in one round instead. Say so if you wanted that window.
- **Mine, and yours to strike: the tracer sets the one byte the `broken
  replay` box's Ignore Always writes.** The original then skips the
  missing soldier and plays on, which is what a person replaying the file
  would get. Without it a parted row's take stops for a click.
- **Row 36's score is not checked by any gate today.** Its take was never
  filed. Item 5273 files one; until then every whole gate reads one
  missing fixture and the dead-records reap does nothing.
- **Neon's passes 2 to 4 are in**, on a green gate and an Opus read. One
  real difference the gate could not see, mended. Its lane stands, as you
  said, on `handover/opener-neon-1216.md`.
- **The gate is no longer what the loop waits on.** The seats fixed three
  rows and found one. Finding costs 3 h 54 min of the original a battery,
  so the next battery plays two games at a time.
- **No commander was spawned**, as you said. The queue is seated (5273,
  5272, then 5274) and its opener waits on you:
  `handover/opener-commander-1216.md`.
- **Yours still: selection at the gate.** Seconds, not minutes, means
  running fewer tests at a lane; that changes what a gate proves.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1215.log`) | `gate exit 0` on `dbc6398d5`, HEAD = origin/main; whole, 9 of 9, 37.9 minutes, release 27.9; 272,493 fixture requests, 1 missing: `~/ron-golden/run2473/map-0/rontrace.log` |
| the row (`handover.py reap 180de170`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, 7eef600a |
| the lanes (`tools/tranche.py --base be231c36e`) | 10 sessions over 10 items, 71.92 USD, 7.19 a landing; 78.8 minutes on the clock a session, 17.2 working and 61.6 waiting (own gate 20.9, other 16.4, capture 13.9, suite 10.0); two deep (5256 at 347 k, 5266 at 300 k); 10 captures. Without the battery's item: 52.3, 15.7 and 36.5, the gate 19.8 |
| the gates (`tools/gates.py --since gate-pass-1214.log`) | 16 logs: 7 booking gates, each scoped and widened, none red, 194.1 minutes, 23.8 to 31.9, mean 27.7 (release 17.5 to 23.3), admission 3,594 s summed, longest 417 s; Neon's six (two red, one unfinished, three green), the drain's and the settlement's |
| Neon's settlement (`gate-neon-settle-1215.log`) | `gate exit 0` on `44c6c20d1`, 9 of 9: offline 0.5, clippy 0.2, guard 3.8, merge pins 0.6, release 22.9, clock 0.2; admission 1,275.3 s over 577 leases, longest 348.7; host load 5.0 to 16.9; 270,731 fixture requests, 1 missing (`run2473`); pushed, `Pruned:` 1 merged lane branch |
| the review (`pass-1215/neon-review.md`) | one reader, `claude-opus-5-5` on all 164 records of its transcript, 319 k tokens, 93 tool uses, 13.5 minutes; nothing blocking, two latent, seven nits; `Single` old against new in Python: 2,000,000 random pairs and 107,892 edge cases, 0 mismatches |
| the war's shape (`pass-1215/war-measure.log`) | the twenty-eighth's eight drafts, five shapes, 40 walks in 644 s; entry 188 §3's table |
| the AI's window (`held_out::KINDS`, `kinded_orders`) | `toggled` is kind 17 of 19: the toggle on 10,202 and again on 21,602; row 6's nine marches 15,020 to 19,820 |
| the box (`CommandPackage::process_group`, the decompile export) | the playback arm: a null slot is reported once behind the site's `ignore_always` and the loop takes the next object |
| the capture lane (`tools/gamelog/lanes.py --since`) | median 13.6 frames a wall second over 11 captures; peak 2 pool lanes at once (15:52), run2480 at 10.3 beside run2472 at 13.5; the twenty-eighth's takes 15:47 to 19:41 |
| the reap (`archive_reap.py plan gate-drain-1215.log`) | "nothing done: gate-drain-1215 read 1 missing fixtures" |
| the ledger (`tools/ledger.py`) | 0 open; no `FABLE:` marker in the tranche's documents |
| act 1 (`pass-1215/acts.log`) | 21:50 to 21:57: 0 damaged, 0 standing; the fold 0.1 GiB of 0.2; the debug profile's clean 10.2 GiB; 143 → 161 GB free |
| the drift (`pass-1215/held-score.log`) | 59 tests green in 362 s, from 55 in 2,907 s at the pass before; `repin_held.py`: nothing moved |
| the draws battery (`pass-1215/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1215/held-seams.log`, `seam-table.txt`) | 28 tests green in 371 s, from 27 in 3,083 s; 223 walks, 0 open (row 36 has no filed take and is not walked); no hook an open row enters and no whole row does |
| the acts' whole length | 33 minutes, 21:50 to 22:23 |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 14 untimed tests timed; 3,118 tests, 24,205 s on the file's figures, most of them taken before Neon's passes |
| the inventory (`pass-1215/inventory.txt`) | exit 1 on five rows: the archives 151.9 GiB of 140, the standing build trees 42.7 of 40, Neon's lane tree 14.1 of 10, the caches 32.7 of 20, the project 261.1 of 220; 162.2 GB free against a floor of 100 |
| the freeze (`pass-1215/freeze-acts.log`) | 22:24 to 22:32, exit 0, off the drain gate's lister rows at two hours' minimum age: 9 logs frozen, 9.56 GiB allocated freed (run2480's 7.5 → 0.5), 2 skipped; 162 → 171 GB free |
| the week (`lore limits`) | 51 % at 21:53 −05:00, Fable's 54; the reset 2026-12-19 11:00Z |

## Rulings

- **A fighting battery's war starts on round 1**, one soldier a package
  (entry 188 §3). Three a package marched fewer.
- **The twenty-ninth's `toggled` is a pair in one round** (§3).
- **The tracer sets the `broken replay` report's ignore byte on a fighting
  battery's takes**, and row 36 is taken again to its end (§4). A refused
  take is no longer booked as an early end.
- **A battery's takes run two at a time on the pool** (§5; entry 172 §5
  amended in place).
- **A speed change inside `crates/sim` lands with a differential test
  against the code it replaces** (§2).
- **What changes what a gate proves is a write-up for Ramon** (§2, §5).
- **`mutate.py`'s touch stays** (§6).
- **The sixteen merged `codex/*` branches are deleted on origin**, on
  Ramon's word on the row (§6).
- **Parked, each naming no score** (5265a, 5266a, 5268a, 5270a): they rest
  in their journals. 5256a closes on §3 and 5256b on §4. 5266a is answered
  by the measure: a levy of three does not mass.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5273 the report ignored, row 36 to its end | rules, scoped; the first seat | the twenty-eighth's line as found, off a filed take | the byte at the listing, then the definition, then one take with ranges from 10,975 |
| 5272 the twenty-ninth | rules, whole; the fourth seat | its line as found | declared before any file on `WAR_FROM_START` and the paired toggle; its takes wait on 5273 |
| 5274 row 36 from 10,979 | rules, scoped; 5273's seat at its landing | row 36's first parting | `print_ranges` over 10,977 to 10,979 on 5273's record |

## Built

- `held_fought::War`, `WAR_AT_HALF`, `WAR_FROM_START`, `fought_walk`
  (which also says where our game ends); the twenty-eighth's and row 6's
  callers pass `WAR_AT_HALF` and their pins did not move.
- `a_war_s_shape_is_measured_on_the_drafts`, opt-in by `RON_WAR_MEASURE`.
- `guys_inc_time`: the stable sort back (the review's first finding).
- `tools/gates.py`: `unfinished`, and the totals' count; seen red.
- `tools/takes_agree.py --of`: a bare run name; seen red.
- `docs/RECGAME.md` §152 to §181, thirty stubs; §135 and §145 pointed at
  the rulings. `docs/TRACKS.md`: this pass's paragraph, the two of
  2026-12-07 moved out. `docs/LOOP.md`: the settlement as a pass's act.
  `docs/JOURNAL.md`: the pass's entry. Entry 172 §5 amended in place.
- `~/Library/Caches/attrition/handover/opener-neon-1216.md`.

## Not done, and said

- **No game was taken.** The console was in use all pass, and row 36 has
  no filed take to print a leaf from. Item 5273 opens on the take.
- **The reap did nothing**, by its own rule (one missing fixture).
- **The paired toggle is ruled and not built or measured**: item 5272
  builds the parameter and prints each row's war at its mint.
- **The runner's mid-game stall rule is not built** (entry 188 §6).
- **Two takes at a time is ruled on one overlap**, taken beside booking
  gates; item 5272's journal carries the first clean rates.
- **The release step's idle cores are an observation off two `Host load:`
  lines**, not a profile. It is the first line of Neon's charter.
- **Act 8's scan was not run**: the open count did not move (7) and no
  item books a capture against the list.
- **The client was not looked at**: no render step was designed at this
  pass and nothing of the client moved since the last look.
- **A battery's chain is not graduated**, an eighth writing ahead.
- **I told Ramon mid-pass that Neon's tree held uncommitted work.** It did
  not: the status was read against the wrong index. Corrected on the row
  within the hour; the tree was clean at `b6624d564`.

## The gate

`gate-pass-1215.log`, whole, on the pass's commit, **without `--require-fixtures`**: the flag is red on any tree
until item 5273 files row 36's take, and the pass names the one missing fixture (`run2473`'s) instead of hiding it.
Its verdict is the log's last line, which `handover.py push` reads before anything is pushed. `archive_reap.py`
does nothing at this pass, by its own rule. Before the commit the pass ran `tools/guard.sh` (the queue's ledger,
the offline suite, the documents' guards 34 of 34, the handoff's tests) and, in release, the war rule's three
tests, the twenty-eighth's carry test and the measure (5 of 5). One guard refused the first draft and was right:
the passes' section of `docs/LOOP.md` stood 221 bytes over its ceiling with the settlement's act in it, and three
older clauses gave up their stories to make room.
