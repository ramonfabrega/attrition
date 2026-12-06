# The pass of 2026-12-06, second: the sixteenth folds, both open rows pick between two buildings, and the push takes a gate's log

*2026-12-06 from 15:09 −05:00, the `steer` row on Fable 5.2, the drain's
opener. `commander` (Opus 5.5) handed over at `2f5588da9` after sixteen
landings off the pass of 2026-12-06 (items 5078 to 5090, 5062, 5035 and
5034), gated whole (`gate-drain-1206b.log`), no lane out, with every
game of the fifteen closed batteries whole. The charter was the
handoff's: whether the sixteenth folds, act 1's dump split, two driver
slips and four debug reds. Ramon was away; the console had been idle
9,960 s at the start. Decisions in entry 177. The pass spawned no fork
and no reader, and took two games. `pass-1206b/` below is
`~/Library/Caches/attrition/pass-1206b/`, outside both archives. The
pass before it is `2026-12-06-fable-pass-fifteenth.md`.*

## For Ramon

- **Parity reads 134 of 136, and that is a count, not a loss.** The
  small map is whole, 128 of 128, as the drain read it. I counted the
  first battery off it, which the drain had left out: 6 of its 8 games
  agree. **Yours to reverse**: one constant.
- **The Standard map came 3 of 8 on its first try**, where the small
  map's last battery came 8 of 8. Three rules and one map arm later it
  reads 6. Both open games part on a unit choosing between two
  buildings, in the first games with two enemies to a side.
- **Yours: the seventeenth's shape.** I booked the Standard map with
  four seats a second time, the default lobby. The other candidate is
  the Huge map with eight seats. Say which.
- **Yours: the client has had no seat for seven passes.** Its seat takes
  an instrument: which of the fifteen maps start at the six other sizes.
- **The loop:** 16 landings in 9 h 13 min, 108.51 USD at list, 6.78 a
  landing, as before. A lane waited 115 minutes a landing, 60 of them
  on its own gate: four lanes and a booking gate fill the machine.
- **I took two captures while you were away**, twelve minutes of game,
  after the console check. The week read 12 % at 15:11; Fable's 4.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1206b.log`) | `gate exit 0` on `2f5588da9`, HEAD = origin/main = origin/worktree-replan-pdb; 9 of 9 steps, 234,537 fixture requests, 0 missing; `Driver: 16 landings since the last pass (backstop 20)`; 233 GB free |
| the landings (`git log --first-parent 662105374..`) | 16 merges, booked between 05:27 and 14:31 −05:00: four on two small-map rows, five on the sixteenth, five on the siblings' lister, items 5035 and 5034 |
| the lanes (`pass-1206b/tables-tranche.txt`) | 16 sessions, 108.51 USD, 6.78 a landing; 129.8 minutes on the clock, 14.3 working and 115.5 waiting (own gate 60.1, suite 22.2); two past 300 k (5088 at 303, 5090 at 313); 13 captures |
| the gates (`pass-1206b/tables-gates.txt`) | 11 logs, 455.5 minutes: 10 scoped (10 widened), 1 whole, 2 red; the ten booking gates 416.4 minutes; admission 51,909 s summed, longest 2,452 s |
| what a seat bought (the booking commits; entry 177 §1) | row 97 16552 → whole, 7,449 states, three landings, 19.73 USD; row 94 15080 → whole, 1,973, one, 6.13; the sixteenth declared, taken and 3 → 6 of 8, five, 31.10; the siblings `AGREE` 83 → 113 of 133 and no game, five, 38.48 |
| the sixteenth as found (`held_sixteenth::SIXTEENTH_SCORES`) | 3 of 8: row 47, and rows 7 and 87 after item 5086's arm; 6 of 8 now |
| the maps (`grep -o 'MAP_STYLE …' crates/rondata/src/diff/held_out.rs`) | of 120 small-map rows, East Indies 41, Great Sahara 34, Great Lakes 32; thirteen rows on eleven other maps; `rules.xml` offers seven sizes, 40 to 100 a side |
| the console (`tools/gamelog/away.sh`) | 9,960 s idle at 15:09; 10,288 at the first launch, 10,589 at the second |
| the open rows (`pass-1206b/score-row*.txt`) | 107 on 3532 (units), 67 on 5020 (units), as pinned; both takes held sums alone |
| the solves (`pass-1206b/solve-row*.txt`) | row 107: two one-byte fits and 130 pairs; row 67: none, 587 records changed |
| the takes (`pass-1206b/takes.log`; `docs/RUNS.md`) | run2094, row 107 from 3528 to 3782, 15:18:47 to 15:23:48; run2095, row 67 from 5016 to 5270, 15:23:48 to 15:30:29; each exit 0, pool lane 1, not ended early; 338 and 505 MB of ranges |
| the leaves (`pass-1206b/print-row*.txt`) | row 107 on 3532: who 1's unit slot 381, type 296, `order.air`'s `oxx` 2041 ours, 2037 theirs. Row 67 on 5020: four of who 2's type-50 units, `order.target` 2032 and 2041 swapped |
| the drift (`held_out_games_score_as_pinned --nocapture`) | sixteen tests green, 944 s; nothing moved; `repin_held.py` refused the sixteenth's rows, `no battery holds rows of residue 7` |
| the draws battery (`battery_measure --ignored`) | exit 0, nine as pinned |
| the seam table (`held_seams`; `pass-1206b/seam-table.txt`) | 120 walks, 0 open, fifteen tests green, 918 s; the sixteenth has no walk |
| the suite re-timed (`suite_timings.py --stale-only`) | 9 stale tests re-timed: 2,978 tests, 10,798 s, from 2,969 and 10,461 |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| act 1 (`pass-1206b/compress.log`, `acts.log`) | run178's dump 4.00 → 0.10 GiB in five pieces and run1018's 3.07 → 0.06 in four, each concatenation's SHA-256 the whole file's; 0 damaged; 217 → 237 GB free; the fold 0.1 GiB; the debug profile's clean 11.8 GiB |
| the pass's first gate (`gate-pass-1206b.log` on `56c4ecbac`) | `gate exit 1` at the merge pins, 7 of 9 steps: `diff::transfer::the_held_leaves_transfer_on_the_original_s_printed_inputs`, 470,512 pairs against a pin of 481,848 |
| the join (`pass-1206b/join.log`, `join2.log`) | both dumps one file again, 4,297,129,978 and 3,291,280,258 bytes, SHA-256 `041237f6…` and `deb94bc1…` as before the split; the test green on them |
| the debug profile (`pass-1206b/debug-sim-lib.log`) | `zsh tools/check.sh test -p sim --lib`: 2,922 passed, 4 failed, 118 s |
| the inventory (`pass-1206b/inventory.txt`) | exit 1: the temp directory 7.2 GiB against 6; the project 168.7 against 220, the archives 97.1 against 140, the build trees 29.7 against 35; 242 GB free |
| the freeze (`pass-1206b/freeze-acts.log`, the drain gate's 2,062 lister files) | 16:13 to 16:19 −05:00, exit 0: 13 logs frozen, 0.59 GiB allocated freed, each read back against its SHA-256, 31 skipped |
| the temp directory (`pass-1206b/inventory-after.txt`) | 79 finished gates' directories removed, 7.2 → 0.0 GiB; the inventory exit 0; the project 161.0 GiB, the archives 96.5, 250 GB free |
| the parked findings (the journals' `## Parked`) | twenty-three over sixteen journals; no `FABLE:` marker |
| the ledger (`python3 tools/ledger.py`) | 0 open |
| the week (`lore limits`) | 12 % at 15:11 −05:00, its reset on 2026-12-12 at 06:00; Fable's 4 |
| the rows and trees | the old driver row reaped by `handover.py reap d5c0859a`; no lane row and no builder tree stood |

## Rulings

- **The sixteenth folds** (entry 177 §2): `Parity:` 134 of 136, held out
  126 of 128. Ramon's to reverse.
- **Rows 107 and 67 take two seats** (§3), each item naming the other's
  leaf.
- **The siblings' line rests** (§4): no sibling build is seated ahead of
  a row, a battery or an instrument; parked 5090b with it.
- **The push is `handover.py push <gate log>`** (§5), and the reflex
  runs every test that reads the queue.
- **The four debug reds are fixtures** (§6), item 5096.
- **The seventeenth is the Standard map again** (§7), its shape Ramon's;
  the start is counted by size beside it.
- **Act 1's dump split is undone until its readers are listed** (§9):
  it turned the pass's gate red on a reader that opens a path itself;
  item 5097.
- **The temp directory is cleared of finished gates' directories**
  (§9): regenerable, 7.2 GiB against 6.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 5091 row 107 | rules, whole; the ledger's | the sixteenth's line | the two buildings and their owners on 3531, the pick's terms | — |
| 5092 row 67 | rules, whole; parity's | the sixteenth's line | the two objects on 5019, the order that hands a group its targets | — |
| 5093 the sixteenth as a `Battery` | rules, whole; the chain's | held-out rows the table's instruments read, 120 of 128 | `Battery` takes a row's own item and the page's additions | a row's score moves |
| 5094 the seventeenth | rules, whole; the chain's, after 5093 | its line as found | the declaration, before any file | — |
| 5095 the start by size | start, whole; the client's | starts built, and whole on state 0, of ninety | the census with no game | a refusal is not an unported arm |
| 5096 the debug profile | rules, scoped; unseated | four reds to 0, on the gate | the four fixtures | a mended fixture's test fails in release |
| 5097 the dumps' readers | rules, scoped; unseated | the two dumps' 7.07 GiB, split at the pass after | a lister of every reader that opens a dump's path itself | — |

## Built

- `held_sixteenth::SIXTEENTH_SPENT`, `folded_line`,
  `the_sixteenth_folds_at_its_first_leaf` and
  `the_handoff_s_sixteenth_line_is_the_pinned_scores`;
  `sample::parity_line` adds the line. Seen red with the mark at `None`
  (the fold's guard and the `Parity:` line) and with the queue's line
  altered.
- `tools/handover.py push` and `check --gates`' `Pushed:` line, with
  `tools/gate_run.sh` passing its logs' directory; four tests, seen red
  with the receipt test and the lane test each removed.
- `tools/guard.sh`'s `successor` filter and
  `tools/explore/test_guard_reflex.py`, seen red on the two tests before
  the filter and on a stale name.
- The paperwork: entry 177, its index row, this record, the queue's
  handoff, lines, seats and items, two push clauses of `docs/LOOP.md`,
  the tracks' paragraph (the pass of 2026-12-01, third's moved to its
  record), the journal's entry, runs 2094 and 2095 in `docs/RUNS.md`,
  the suite's timings, the rubric's row.

## Not done, and said

- **Neither leaf was built, and neither target's owner was read.** That
  the two candidates belong to two enemies is a guess from the lobby.
- **The sixteenth is folded by a shim.** No seam of rows 107 and 67 was
  walked and `repin_held.py` cannot re-pin them; item 5093.
- **The four debug fixtures were not mended**; item 5096.
- **Why A18's reading and two dumps disagree is unread.** The row stands
  `Differs`.
- **`away.sh` is still not in the launch line.** The pass's takes asked
  it through `pass_takes.sh`.
- **Act 8 was not run**: 4 open, unmoved, no item books against it.
- **The pass opened no window and drew no still**, a sixth time.
- **Nineteen parked findings were not read** past their journals'
  words.
- **The push verb was not run on a red log in this tree**; its tests
  run on repositories made for them.

## The gate

`gate-pass-1206c.log`, whole with `--require-fixtures`, on the pass's
second commit; `gate-pass-1206b.log`, on its first, is the red one above. Its exit line is the handover's: the opener names the log, and
the driver's first act reads it.
