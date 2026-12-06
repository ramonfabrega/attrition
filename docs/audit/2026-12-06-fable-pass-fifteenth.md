# The pass of 2026-12-06: eight games that agreed are counted, every game on disk is the small map, and the freeze is a kept tool

*2026-12-06 from 01:48 −05:00, the `steer` row on Fable 5.2, the drain's
opener. `commander` (Opus 5.5) handed over at `e656c38f8` after
twenty-three landings off the pass of 2026-12-05 (items 5054 to 5077 and
5061), gated whole (`gate-drain-1206.log`), no lane out, at the
backstop. The charter was the handoff's: the rule for a battery whole
as found, the seats, and three things the drain left. Ramon was away;
the console had been idle 11.6 hours at the start. Decisions in entry
176. The pass spawned no fork and no reader, and took one game.
`pass-1206/` below is `~/Library/Caches/attrition/pass-1206/`, outside
both archives. The pass before it is
`2026-12-05-fable-pass-fourteenth.md`.*

## For Ramon

- **Parity reads 126 of 128, and 8 of that is a rule, not work.** The
  tranche took it from 109 of 112 to 118 of 120: five games came whole.
  The fifteenth battery then came 8 of 8 on its first try and was not
  counted, because the fold waited for a parting to read. I ruled that a
  battery whole as found counts. **Yours to reverse**: one list entry.
- **Yours: every game we have ever compared is the small map.** All 120
  held-out games and every capture are 60 by 60 with three players at
  most. I booked the sixteenth battery on the Standard map with four
  seats (item 5080). It may part on frame 0, and that would be the
  finding. Say if you want a longer game or a human who fights instead.
- **I took one capture while you were away**, 20 minutes of game, after
  the console check. Row 97's leaf is one building's choice between two
  units.
- **The same mistake came up five more times**: an object that is dead
  or re-made under its old number. The lister booked for it last pass
  never ran. It is seated first now.
- **The loop:** 23 landings in 14 h 33 min, 155.97 USD at list, 6.78 a
  landing, from 7.98. The week read 7 % at 01:59 −05:00; Fable's 3.
- **The client has had no seat for six passes.** Its next step is still
  yours.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1206.log`) | `gate exit 0` on `e656c38f8`, HEAD = origin/main = origin/worktree-replan-pdb; 9 of 9 steps, 232,529 fixture requests, 0 missing; `Driver: 23 landings since the last pass (backstop 20)`; 236 GB free |
| the landings (`git log --first-parent fcae23576..`) | 23 merges, items 5054 to 5077 and 5061, booked between 10:32 on 2026-12-05 and 01:05 −05:00: twenty-two on rows (three first acts alone: 5067, 5073, 5077), one battery |
| the lanes (`pass-1206/tables-tranche.txt`) | 23 sessions, 155.97 USD, 6.78 a landing; 121.7 minutes on the clock, 16.4 working and 105.4 waiting (own gate 43.6, suite 32.9); none past 300 k (the deepest 299); 20 captures. The table first read 24 sessions and 164.25 USD: a lane of October under item "2026", the year in the drain's booking |
| the gates (`pass-1206/tables-gates.txt`) | 12 logs, 491.8 minutes: 11 scoped (10 widened), 1 whole, 0 red; the eleven booking gates 454.1 minutes; admission 38,518 s summed, longest 1,360 s |
| what a seat bought (the booking commits; entry 176 §1) | row 81 13127 → whole, 10,874 states, five landings; row 57 7536 → whole, 16,465, five; row 97 4183 → 16552, 12,369, six; row 34 3444 → whole, 764, one; row 14 7756 → whole, 16,245, one; row 54 13583 → whole, 10,418, one; row 94 4500 → 15080, 10,580, three: 77,715 states and five games for 149.26 USD |
| the as-found column (`held_out::SCORES_*`, `AS_FOUND_BY_START_AGE`) | the eleventh to the fifteenth 3, 5, 4, 4, 8 of 8; first-age starts 19 of 33 whole as found, later-age 11 of 31; of the fifteenth's eight, three of 24,001 states (rows 4, 24, 144) and five ended early by the original (44, 64, 84, 104, 124) |
| the map (`grep MAP_SIZE crates/rondata/src/diff/held_out.rs`; `held_out::Seated`; `docs/MAPGEN.md`) | 120 of 120 held-out rows `MAP_SIZE 2`; three seats the most a row's lobby holds |
| the console (`tools/gamelog/away.sh`) | 41,735 s idle at 01:49; 41,961 at the take's launch; 45,056 at 02:44 |
| the take (`pass-1206/takes.log`, `wait-run2076.txt`; `docs/RUNS.md`) | run2076, row 97 from 16548 to 16802, pool lane 1, 01:53:03 to 02:13:05, exit 0, `last_frame` 16802, not ended early; 308 MB of ranges |
| the leaf (`pass-1206/print-row97.txt`) | on 16552 four ranges: builds record 2011 `attack_ox` 225 ours, 223 theirs; ammo record 3 `ox` the same; who 1's units `1/225` and `1/223` swap `targeted`; 16549 to 16551 agree |
| the open rows (`pass-1206/score-row*.txt`) | 97 on 16552 (units, builds, ammo), 94 on 15080 (leaders) |
| the drift (`held_out_games_score_as_pinned --nocapture`, fifteen tests green, 935 s) | `nothing moved` |
| the draws battery (`battery_measure --ignored`) | exit 0, nine as pinned |
| the seam table (`held_seams`; `pass-1206/seam-table.txt`) | 120 walks, 2 open; no hook an open row enters and no whole row does; fifteen tests green, 906 s |
| the suite re-timed (`suite_timings.py --stale-only`) | 24 stale tests re-timed: 2,969 tests, 10,461 s, from 2,945 and 10,086 |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| the inventory (`pass-1206/inventory.txt`) | the project 169.0 GiB against 220, the archives 98.1 against 140, the standing build trees 31.0 against 35 after the debug profile's 15.1 GiB went; 242 GB free; exit 0 |
| the freeze's listing (`pass-1206/listing.txt`, the drain gate's 2,057 lister files and the draws measure's) | whole 933 logs, 8.80 GiB allocated; setup 680, 4.27; sums 129, 0.00; unread 4, 1.07 |
| the freeze's plan (`pass-1206/freeze-dry.txt`) | 54 logs, 2.31 GiB allocated, all `setup`; skipped 27 changed inside 24 hours (run1978's and the tranche's takes) and 2 with a name the listing does not hold |
| the freeze (`pass-1206/freeze.log`) | 02:46 to 03:01 −05:00, exit 0: 54 logs frozen, 2.31 → 1.22 GiB allocated, each read back against its SHA-256, 0 failed, 29 skipped; the archives 96.9 GiB, the project 167.9, 243 GB free (`pass-1206/inventory-after.txt`) |
| the parked findings (the journals' `## Parked`) | eighteen over twenty-three journals; no `FABLE:` marker |
| the ledger (`python3 tools/ledger.py`) | 0 open |
| the week (`lore limits`) | 7 % at 01:59 −05:00, its reset on 2026-12-12 at 06:00; Fable's 3 |
| the rows and trees | the old driver row reaped by `handover.py reap d0bacb4d`; no lane row and no builder tree stood |

## Rulings

- **A battery whole as found folds at its last row's pin** (entry 176
  §2): `Parity:` 126 of 128, held out 118 of 120. Ramon's to reverse.
- **The sixteenth leaves the small map** (§3): the Standard size and
  four seats, on the ledger's seat, its shape Ramon's until its
  declaration.
- **Item 5062's lister takes five more reads** (§4), in two more
  families: a slot for an object number, a dead slot's fields.
- **The freeze is act 12 and a kept tool** (§5); a log changed inside
  24 hours stays whole, run1978's among them.
- **Row 81's move was item 5058's rule** (§6), by `git log`; no tree
  was rebuilt.
- **A reserved run number is not reused** (§6): ten stand empty.
- **The seats** (§7): 5062, 5078, 5079, 5080; unseated 5035, then 5034.
- **Eighteen parked findings** (§7): six are item 5062, two are mended,
  ten name no score.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 5062 the siblings | rules, whole; the chain's | sites read at their address, of the lister's total | the lister, crate-wide, three families | a site's build parts a whole game |
| 5078 row 97 | rules, whole; parity's | the thirteenth's line, row 97 from 16552 | building 2011's pick on 16551, both candidates' terms, off run2076 | — |
| 5079 row 94 | rules, whole; the client's | the fourteenth's line, row 94 from 15080 | builds first: the flat arm's footprint sum | — |
| 5080 the sixteenth | rules, whole; the ledger's | the sixteenth's line as found | whether the page sets the size and seats a fourth; one row declared, minted, played | a row's start parts on state 0 |
| 5035, 5034 | as booked, unseated | | | |

## Built

- `held_out::WHOLE_AS_FOUND`, `held_out::folded` and
  `a_battery_whole_as_found_folds_at_its_last_pin`, seen red with the
  fifteenth off the list and with the fourteenth on it; the fold's test
  and the spent guard read both lists; `ORDINALS` names the sixteenth.
- `tools/pass_freeze.sh`, run dry and then whole at this pass. It has
  no test.
- `tools/tranche.py`: a date's year is no item; its test seen red first.
- `tools/pass_acts.sh`: the count of states a print found no set for.
- The paperwork: entry 176, its index row, this record, the queue's
  handoff, lanes line and items, act 12 and two clauses of
  `docs/LOOP.md`, the tracks' paragraph (the pass of 2026-12-01,
  second's moved to its record), the journal's entry, run2076's section
  and the displaced lines of parked 5067a in `docs/RUNS.md`, the suite's
  timings, the rubric's row.

## Not done, and said

- **No tree was rebuilt to show row 81's move is item 5058's.** One
  landing stood between, and that is the whole case.
- **No leaf was built.** Row 97's is named and left to its lane.
- **Whether the page can set a map's size or seat a fourth is unread**;
  it is item 5080's first act.
- **Why the original closes five of the fifteenth's games is unread**;
  item 5035 stands unseated a third tranche.
- **`away.sh` is still not in the launch line.** The pass's take and
  item 5061's chain asked it by hand.
- **`pass_freeze.sh` has no test**, and the pass edited `pass_acts.sh`
  while it ran: its last step ran twice.
- **Act 8 was not run**: 4 open, unmoved, no item books against it.
- **The pass opened no window and drew no still**, a fifth time.
- **Ten parked findings were not read** past their journals' words.

## The gate

`gate-pass-1206.log`, whole with `--require-fixtures`, on the pass's
commit. Its exit line is the handover's: the opener names the log, and
the driver's first act reads it.
