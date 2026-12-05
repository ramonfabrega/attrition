# The pass of 2026-12-05: five rows taken and each leaf is one field, the trace logs frozen with no lane out, and a console that says when a person is at it

*2026-12-05 from 04:36 −05:00, the `steer` row on Fable 5.2, the drain's
opener. `commander` (Opus 5.5) handed over at `b4d19a1d1` after
twenty-one landings off Ramon's words of 2026-12-04 (items 5028 to
5052), gated whole (`gate-drain-1205b.log`), no lane out. The charter
was the handoff's: seat the four, the freeze first. Ramon was away; the
console had been idle 5.6 hours at the start. Decisions in entry 175.
The pass spawned no fork and no reader, and took five games.
`pass-1205/` below is `~/Library/Caches/attrition/pass-1205/`, outside
both archives. The pass before it is
`2026-12-03-fable-pass-thirteenth.md`.*

## For Ramon

- **Parity reads 109 of 112, from 101 of 104.** Four games came whole
  in the tranche and two new batteries read 4 of 8 as found each. Four
  of those eight ran the full length, which had not happened before.
- **I took five captures while you were away**, 43 minutes of game,
  1.3 GiB. Every open row now has its leaf named, each a single field
  or one unit's orders.
- **Your rule about captures is a check now.** `tools/gamelog/away.sh`
  reads how long the console has been idle, and the pass's takes ask it
  before every game. Something touched the console at 04:47 and 05:34;
  the first stopped my chain, as it should. **Yours**: a lane's own
  capture does not ask it yet. Wiring it into the launch line holds a
  lane for as long as you sit at the machine. Say if you want that.
- **The trace logs are frozen**: 993 of them, 7.3 GiB freed, the archives at 97.5 GiB against a cap of 140. It took two and a half hours, not the one I reckoned. Every byte is kept and
  `freeze.py --thaw` brings a log back. Astra's tree is on a base of
  2026-11-26 whose readers do not know a cold log; it rebases before it
  reads one.
- **Yours: the fifteenth battery waits behind one reading item.** Six
  of the tranche's fourteen rules were the same mistake at different
  places, and four landings wrote down places they did not check. Item
  5062 checks them first. Say if you would rather have the eight games.
- **A lane's wait rose**, 135 minutes a landing from 104, 57 of them on
  its own gate. Each battery adds eight games to every gate. Not acted
  on.
- **The client has had no seat for five passes.** Its next step is
  still yours.
- **The loop:** 21 landings in 17 h 7 min, 167.50 USD at list, 7.98 a
  landing, from 7.17. The week read 86 % at 04:40 −05:00, before its
  reset at 06:00; Fable's 55.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1205b.log`) | `gate exit 0` on `b4d19a1d1`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 24 landings since the last pass (backstop 20)`; 233 GB free |
| the landings (`git log --first-parent 2896a7e23..`) | 24 merges over 23 items, 5028 to 5052, booked between 10:45 on 2026-12-04 and 03:52 −05:00: fifteen on rows (one a first act, 5052), two batteries, six on the archive's instruments |
| the lanes (`pass-1205/tables-tranche.txt`, the drain's) | 21 sessions, 167.50 USD, 7.98 a landing; 152.0 minutes on the clock, 16.9 working and 135.1 waiting (own gate 56.8, suite 27.6, messages 9.3, captures 7.9); three past 300 k (5029 at 303, 5041 at 303, 5046 at 319); 32 captures |
| the gates (`pass-1205/tables-gates.txt`, the drain's) | 13 booking logs, 597.5 minutes: 12 scoped, all widened, 1 whole, 0 red; admission 41,489 s summed, longest 2,217 s; the drain's first whole gate red on a packet no list named, its second green |
| what a seat bought (the booking commits) | row 91 6869 → whole, 159 states, one landing; row 131 2098 → whole, 6,734, six; row 81 7683 → 13127, 5,444, four; row 137 22918 → whole, 1,083, one; row 117 11041 → whole, 12,960, one; row 57 7362 → 7536, 174, one; row 97 3919 → 4183, 264, one: 26,818 states and four games for 113.99 USD |
| the as-found column (`held_out::SCORES_*`) | the eleventh to the fourteenth 3, 5, 4, 4 of 8; the first 6,001 states 89, 91, 95, 94 %; of the eight whole as found on the last two, four ended early by the original (37, 77, 74, 154) and four of 24,001 states (17, 157, 114, 134) |
| the console (`ioreg`, HID idle) | 20,053 s at 04:36; touched at 04:47 and 05:34 |
| the takes (`pass-1205/takes*.log`, `wait-run*.txt`; `docs/RUNS.md`) | five games on pool lane 1, 04:39 to 05:35, exit 0 each; run2041's receipt refused its end frame and verifies on the game's own (4,208 frames); 2.2 GB of records raw |
| the leaves (`pass-1205/print-row*.txt`) | row 34 on 3444, 2 ranges; row 97 on 4183, 20; row 94 on 4500, 40 against 32; row 14 on 7756, 1; row 54 on 13583, 20; rows 81 and 57 as the queue read |
| the open rows (`pass-1205/score-row*.txt`) | 81 on 13127 (units, builds, ammo), 57 on 7536 (ammo), 97 on 4183 (units), 34 on 3444 (units, guys), 54 on 13583 (units), 94 on 4500 (ammo), 14 on 7756 (units) |
| the drift (`held_out_games_score_as_pinned --nocapture`, fourteen tests green, 944 s) | `nothing moved`, once `repin_held.py` knew the fourteenth's residue; eight `refused` lines before |
| the draws battery (`battery_measure --ignored`) | exit 0, nine as pinned |
| the seam table (`held_seams`; `pass-1205/seam-table.txt`) | 112 walks, 7 open; three hooks an open row enters and no whole row does: `pivot::offset_at_unpinned` on row 34 from 3444, 1,734 times; `launch::fallback` on row 57 from 7536, 6; `attack_pos::dead_zone_projection` on row 57 on 6132, 4; the thirteenth's fallback pin red, `[(57, 6)]` against `[]`, re-pinned |
| the suite re-timed (`suite_timings.py --stale-only`) | 28 stale tests re-timed: 2,945 tests, 10,086 s |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| the inventory at the acts' end (`pass-1205/inventory.txt`) | the project 180.4 GiB, the archives 105.0; the standing build trees 36.3 against 35, `OVER`; 233 GB free |
| the freeze's listing (`pass-1205/listing.txt`, from the drain gate's 595 lister files and the draws measure's) | whole 933 logs, 8.80 GiB; setup 655, 13.26; sums 65, 0.61; unread 335, 3.98; twelve sums files written first |
| the freeze's plan (`pass-1205/freeze-dry.txt`) | 993 logs, 14.15 GiB allocated: setup 601, 10.95; sums 65, 0.61; unread 327, 2.59; skipped 59 changed inside 24 h and 2 dead takes with a second name |
| the freeze (`pass-1205/freeze.log`) | 05:49 to 08:20 −05:00, exit 0: 993 logs frozen, 79.5 GiB of log, 14.15 → 6.85 GiB allocated, each read back against its SHA-256, 0 failed, 61 skipped |
| the inventory at the pass's end (`pass-1205/inventory-after.txt`) | the project 167.2 GiB, the archives 97.5, the trace logs 20.6 from 28.1, the standing build trees 30.6; 245 GB free; `Within the budget.` |
| the parked findings (the journals' `## Parked`) | twenty-two over twenty-three journals; no `FABLE:` marker |
| the ledger (`python3 tools/ledger.py`) | 0 open |
| the week (`lore limits`) | 86 % at 04:40 −05:00, its reset at 06:00; Fable's 55 at 04:53 |
| the rows and trees | the old driver row reaped by `handover.py reap 677d441c`; no lane row and no builder tree stood |

## Rulings

- **The pass takes a row that holds sums, through `pass_takes.sh`**
  (entry 175 §3), and a take allows the original's own close.
- **No capture is launched at a touched console** (§3): the pass's
  takes ask `away.sh`; the launch line is not changed.
- **`dead_zone_projection` is not minted** (§4), against entry 157 §5:
  the row agreed for 1,230 states past its four entries.
- **The siblings of four mended reads are one item, ahead of the
  fifteenth** (§5).
- **The freeze is the pass's** (§6): its condition, every lane holding
  the reader's fix, is free only with no lane out.
- **The seats as the drain asked** (§7); row 14 first of the unseated.
- **Twenty-two parked findings** (§7): four are item 5062, four are the
  freeze, three are item 5035's question, one is in item 5057.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 5054 row 81 | rules, whole; the chain's | the eleventh's line, row 81 from 13127 | `step4.py` on run2030's packet, `Build::find_target` | — |
| 5056 row 57 | rules, whole; the ledger's | the thirteenth's line, row 57 from 7536 | the six fallback rounds' piece, animation and node | — |
| 5055 row 97 | rules, whole; parity's | row 97 from 4183 | the function that issues the order pair, and its pick | — |
| 5057 row 34 | rules, whole; the client's | the fourteenth's line, row 34 from 3444 | the piece of `2/247`, then its node off a packet at 3443 | — |
| 5060 row 14 | rules, whole; unseated, first | row 14 from 7756 | the writer of the attack order's `def` | — |
| 5058 row 54 | rules, whole; unseated | row 54 from 13583 | the file's package on that turn and where `Command` refuses it | — |
| 5059 row 94 | rules, whole; unseated | row 94 from 4500 | the writer that makes a round's flight again | — |
| 5062 the siblings | rules, whole; unseated | sites read at their address, of the lister's total | the lister, crate-wide | a site's build parts a whole game |
| 5061 the fifteenth | rules, whole; unseated | the fifteenth's line as found | eight rows declared, the residue keyed | — |
| 5034, 5035 | as booked | | | |

## Built

- `tools/pass_takes.sh`, `tools/gamelog/away.sh` and their test, seen
  red with the away check removed.
- `tools/repin_held.py`: the fourteenth's residue; its test fails on a
  battery scored and keyed elsewhere, seen red first.
- `tools/pass_acts.sh`: `rows.tsv`'s fourth column.
- `crates/rondata/src/diff/held_seams.rs`: the thirteenth's fallback
  pin.
- The paperwork: entry 175, its index row, this record, the queue's
  handoff, lanes line and items, acts 8 and 9 of `docs/LOOP.md`, the
  tracks' paragraph (the pass of 2026-12-01's moved to its record), the
  journal's entry, the runs ledger's section, the suite's timings, the
  rubric's row.

## Not done, and said

- **`away.sh` is not in the launch line.** A lane's capture can still
  start while a person is at the console.
- **Who touched the console is not known.** Neither touch falls on a
  launch or an exit of a take.
- **No leaf was built.** The pass named five and left each to its lane.
- **The six fallback rounds' piece is not named**: the bay probe was
  not run.
- **Type 262 and type 177 are not named**, nor order types 6 and 13.
- **Why a booking gate takes 46 minutes** is measured by its table and
  not taken apart.
- **`dead_zone_projection`'s four entries were not read** against the
  original; the row's agreement after them is the whole case.
- **The pass opened no window and drew no still**, a fourth time.
- **The blind list's four open rows** were not scanned; act 8 now says
  when.
- **Ten parked findings were not read** past their journals' words.
- **59 logs written inside 24 hours stand whole**, the 33 thawed among
  them; a later pass's listing takes them.

## The gate

`gate-pass-1205.log`, whole with `--require-fixtures`, on the pass's commit. Its exit
line is the handover's: the opener names the log, and the driver's first
act reads it.
