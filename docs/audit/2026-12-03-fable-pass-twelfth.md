# The pass of 2026-12-03: every battery closed on twelve rules, three seats that waited on a word, and three instruments that need no game

*2026-12-02 from 23:50 −05:00 into 2026-12-03, the `steer` row on Fable
5.2, the drain's opener. `commander` (Opus 5.5) handed over at
`6055e4533` after fifteen landings off the pass of 2026-12-02 (items
4990 to 5006), gated whole (`gate-drain-1202b.log`), with no lane out
and item 4998 alone in the queue. The charter was the handoff's opener:
design what the parity track does next, or declare the eleventh.
Decisions in entry 172. The pass spawned no fork and no reader and took
no capture. `pass-1202b/` below is
`~/Library/Caches/attrition/pass-1202b/`, outside both archives. The
pass before it is `2026-12-02-fable-pass-eleventh.md`.*

## For Ramon

- **88 of 88 games agree; every battery is closed.** Seven games came
  whole in fifteen landings, on twelve rules nobody had met before.
- **The count no longer says how much is left.** Three batteries came
  3, 2 and 1 of 8 whole as found, and no rule has turned up twice. The
  next number is the eleventh as found.
- **The eleventh is seated tonight as booked** (item 4998: the tenth's
  games with a scripted human who also builds, trains and researches).
  It sat unseated for a tranche because its item said the shape was
  yours, and three seats stood empty for 24 seat-hours beside it. Your
  other word still costs one item's edit, until its lane's first commit.
- **New: three seats hunt without a game.** The launch-point table from
  the original for all 699 missing keys; the original's building
  placement set beside ours on every packet; which lines of our
  simulation no whole game runs. Each is one item; say if you want a
  seat back for something else.
- **Yours, still: the disk.** 34 GB free at the handover, 51 after the
  pass cleaned its own tree. Entry 170 §6's three ways out stand.
- **Yours, still: the client's seat, and a game you played.**
  `client --record <file>.rcx --play`, ten minutes against the computer.
- **The loop:** 15 landings in 13 h 04 min, 107.87 USD at list, 7.19 a
  landing, from 5.62. The week read 69 % at 23:54 −05:00;
  Fable's 44 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1202b.log`) | `gate exit 0` on `6055e4533`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 15 landings since the last pass (backstop 20) · context 292 k` |
| the landings (`git log --first-parent 5980a7247..`) | 15 over items 4990 to 5006, pushed on fourteen booking gates between 11:25 and 22:04 −05:00 and the drain at 23:22; twelve builds and three first acts (4994, 4997, 5005) |
| the lanes (`pass-1202b/tables-tranche.txt`) | 16 sessions, 107.87 USD, 7.19 a landing; 95.5 minutes on the clock, 13.9 working and 81.6 waiting (own gate 42.5, suite 14.4, captures 11.1, messages 4.5, the emulator 2.8); two past 300 k (4992 at 341, 4999 at 312); 12 captures |
| the gates (`pass-1202b/tables-gates.txt`) | 16 logs, 400.6 minutes: fourteen booking gates, 369.6 minutes, 13 widened, 0 red; one log with no receipt (`gate-book-4996`, pushed before its gate and gated after, `gate-book-4996b`, green); the whole drain, 31.0; admission 15,370 s summed, longest 996 s |
| what a seat bought (the booking commits' figures) | row 56 4368 → whole, 2,507 states, one landing; row 98 11787 → whole, 214, one; row 76 3971 → whole, 368, one in two sessions; row 156 1375 → whole, 11,292, one; row 86 9467 → whole, 1,705, one; row 136 22561 → whole, 1,439, two; row 96 2489 → whole, 21,511, eight (1,115, 1,740, 900, 3,117, 3,631, a reading, 11,008): 39,036 states and seven games |
| the seats (the booking commits' times) | the ledger's out at 13:54 with every open row seated, parity's at 14:56, the client's at 16:48; row 96's line on the chain's seat from 12:48 to 23:22; 24 h 28 min of seat time empty, of 52 h 16 min |
| the bays' lister (`every_release_of_a_bay_piece_s_family_has_its_row --nocapture`, `pass-1202b/lister.log`) | 210 held pieces; census `family slotless` 78, `outside bay` 443, `outside pivot` 256, `outside slotless` 7 |
| the seams in the source (`grep 'seam!("' crates/sim/src`, less tests) | 36 hooks; the eighty walks of the pass before entered 12 of them |
| the guard (`a_free_seat_takes_the_successor`, `pass-1202b/guard-red.log`) | red on the drain's queue: `0 open rows for 4 seats, and docs/QUEUE.md books Parity held out, eleventh unseated`; green on the pass's |
| the drift (`held_out_games_score_as_pinned --nocapture`, ten tests green, 420 s) | nothing moved (`repin_held.py`: `nothing moved`) |
| the draws battery (`battery_measure --ignored`) | exit 0, nine as pinned |
| the seam table (`held_seams`, feature `seam-count`; `pass-1202b/seam-table.txt`) | 80 walks, 0 open; ten tests green, 423 s; the fallback fired by none |
| the disk (`df -g ~`; `pass-1202b/acts.log`) | 34 GB at 23:56, 46 after the compressor, 51 after `cargo clean --profile dev` on the integration tree (29,282 files, 11.5 GiB), 49 at the acts' end |
| the archives (`archive_compress.py`) | `scan: 0 damaged, 0 standing` |
| the suite re-timed (`suite_timings.py --stale-only`) | five stale tests re-timed, the new guard among them: 2,885 tests, 8,202 s |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| the parked findings (the fifteen journals' `## Parked`) | six: 4996a, 4999a, 5000a, 5004a, 5005a, 5006a; no `FABLE:` marker |
| the ledger (`python3 tools/ledger.py`) | 0 open |
| the week (`lore limits`) | 69 % at 23:54 −05:00, its reset on 2026-12-05 at 06:00; Fable's 43 and, at 00:10, 44 |
| the rows and trees | the old driver row reaped by `handover.py reap 11b46e98`; no lane row and no builder tree stood; 296 of 298 `worktree-att-*` branches on origin are merged, Ramon's to delete or allow |

## Rulings

- **The seating is scored** (entry 172 §1): all four seated rows came
  whole, three in one landing, at 0.28 cents a state against 0.85.
- **A booked battery waits on no word** (§2): its shape is the pass's
  to book, the lane's to declare and Ramon's to change until that
  commit. A guard holds a free seat to it.
- **The eleventh takes the chain's seat as booked** (§3), and entry 170
  §4 stands.
- **A seat that finds no row takes an instrument that needs no game**
  (§4): items 5007, 5008 and 5009.
- **A row takes a freed seat ahead of an instrument's next item** (§4),
  but for a leaf an instrument named with both sides' values.
- **Six parked findings** (§6): one is item 5008's first act, five stay
  in their journals.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4998 the eleventh | rules, whole; the chain's | the eleventh's line as found | the human's three new kinds minted and carried; then eight takes of sums | Ramon names another shape before the declaration |
| 5007 the launch table | rules, scoped; the ledger's | install keys agreeing at 361 of 361 headings, of 699 without a row and the held rows unswept | `sweep_keys.py` on run1579's packet over the lister's census | a key the packet refuses |
| 5008 the candidates | rules, scoped; parity's | calls whose compare lists agree cell for cell, of the calls made | parked 4999a reproduced on run1967's packet, seen red | the packets show that cell alone |
| 5009 our walk's coverage | rules, scoped; the client's | the sim's lines the whole games' walks execute, of those that can be | the instrumented walks reproduce the plain walks' pins | they part from them |

## Built

- `crates/rondata/src/diff/held_out.rs`: `a_free_seat_takes_the_successor`
  and its helper; `ORDINALS` to the twelfth.
- The paperwork: entry 172, its index row, this record, the queue's
  handoff, lanes line and four items, one clause of `docs/LOOP.md`, the
  tracks' paragraph (the pass of 2026-11-30's moved to its record), the
  journal's entry, the suite's timings, the rubric's row.

## Not done, and said

- **The pass opened no window and drew no still.** It books no render
  item, and the client's seat is put to Ramon a second time unlooked.
- **None of the three instruments was begun.** The 699 keys are the
  lister's census and were not swept; how many pieces they span is not
  counted. Item 5008's cost a call under the emulator is not measured.
  Item 5009's toolchain component was not installed.
- **Whether a second game lane can run was not tried.**
- **The eleventh's human was not written.** Which building, unit and
  research it orders each round is its lane's.
- **Why a lane's own gate rose from 32.8 to 42.5 minutes a landing was
  not read.** Four lanes ran 111, 86, 83 and 64 minutes of it.
- **The handoff's "nine of them builds" was not reconciled**: the
  booking commits read twelve builds and three first acts.
- **The blind list's three open rows** were not scanned.
- **Five parked findings were not read** past their journals' words.

## The gate

`gate-pass-1203.log`, whole, on the pass's commit. Its exit line is the
handover's: the opener names the log, and the driver's first act reads
it.
