# The pass of 2026-12-01, third: the ninth reads seven of eight, the tenth was counted before it was played, and the disk is the lanes' build trees

*2026-12-01, from 23:10 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `23e9262b6`
after twenty-five first-parent merges off the pass of 2026-12-01, second
(items 4945 to 4968, item 4967 merged twice), gated whole
(`gate-drain-1201d.log`), with no lane out. The charter was the
handoff's opener: compress the archives, and seat the next tranche from
items 4969, 4972, 4970 and 4971. Decisions in entry 170. The pass
spawned no fork and no reader and took one capture (run1958).
`pass-1201c/` below is `~/Library/Caches/attrition/pass-1201c/`, outside
both archives. The pass before it is `2026-12-01-fable-pass-ninth.md`.*

## For Ramon

- **The ninth battery went from 2 of 8 games whole to 7 of 8 in one
  tranche**, thirteen landings. The one left, row 86, has its take.
- **One correction to the headline: it is 78 of 80, not 79 of 88.** The
  tenth battery was added to the count the moment it was declared, so
  six games nobody has played yet were counted as failures. It joins
  the count when the first rule is fixed from it. A check holds that
  now.
- **The tenth so far, two games of eight.** The first-age game matched
  the original for the whole old length, 12,000 frames, and parted on
  the very next state: where the scripted player right-clicks with a
  Citizen it had already disbanded. So the first thing twice the length
  found may be the script's own oddity and not a later age. The other
  game, a later-age start, matched to the end. The six left are queued
  first, and nothing is fixed from the tenth until all eight are scored.
- **Yours to decide: the disk.** 59 GB is free with nothing running.
  Four lanes build about 14 GB each, a gate swings 10 to 18 and a take
  holds 4 to 13. It read 13 GB at the worst and stopped the tenth's
  takes. Three ways out: free about 80 GB (this project holds about 200
  of the 819 in use); three lanes; or lanes that build without the
  incremental cache, 24 GB back for about 25 s a rebuild. I changed
  nothing.
- **The client:** the Library and a group of Citizens now match the
  original's photographs to the eye, and so does the Market's grid. The
  Market still shows four debug boxes and lacks one line of help text;
  that is the next client item.
- **Still the one thing only you can give: a game you played.**
  `client --record <file>.rcx --play`, ten minutes against the computer.
- **The loop:** 24 items in 7 h 52 min, 121.95 USD at list, 5.30 a
  landing, from 6.28. Pictures:
  `https://cdn.ramonfabrega.com/attrition/pass-1201c/`.
- **The week** read 57 % at 22:39 −05:00; Fable's 35 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1201d.log`) | `gate exit 0` on `23e9262b6`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 25 landings since the last pass (backstop 20) · context 298 k` |
| the merges (`git log --first-parent --merges 4902314c6..`) | 25 over 24 items, 14:48 to 22:40 −05:00; item 4967 twice, item 4968 a builder |
| the lanes (`pass-1201c/tables-tranche.txt`) | 23 sessions, 121.95 USD, 5.30 a landing; 78.2 minutes on the clock, 10.8 working and 67.4 waiting (own gate 34.6, suite 10.1, messages 8.0, captures 5.2); none past 300 k (4962 at 256, 4955 at 249); the thirteen row sessions 70.35 USD, the client's eight 40.83, the measure 3.67, the tenth's declaration 7.10; 6 captures |
| the gates (`pass-1201c/tables-gates.txt`) | 11 booking gates, all scoped, 8 widened, 3 leaving 1,660 timed tests, 0 red, 369.0 minutes; admission 31,324 s summed, longest 859.8 s; two whole drains, 31.3 and 30.6 minutes; one log with no receipt (`gate-4952`) |
| what a seat bought (the booking commits' figures, `SCORES_EIGHTH`, `SCORES_NINTH`) | thirteen row landings, 9,217 states, four games whole. The ninth's row 66 756 and whole (397, a reading, 359); row 46 588 and whole (567, a reading, 21); row 106 1,528 and whole in one landing; row 26 2,201 and whole (119, 646, 314, 237, 885); row 86 1,882. The eighth's row 98 2,262 (1,890, a reading, 372) |
| the open rows (`score_recording` at `23e9262b6`, `pass-1201c/score-row*.txt`) | row 98 (the eighth): world 9730 (agreeing 9,771 of 12,001), then units 9763, guys 9764, ammo 9767, builds 9768, deaths 9773, leaders 9775, groups 9793, cities 9795, items 9872, goods 9971; walls whole. Row 86 (the ninth, to 11,172): units and groups 3685, world 3686, goods 3822; walls whole. Row 16 (the tenth, to 24,000): units 12001, groups 12179, guys and world 12180, builds 12208, leaders 12235, cities 12351, ammo 12374, deaths 12421, items 12892, goods 13904; walls whole |
| row 98's leaf (`print_ranges`, run1921, `pass-1201c/print-row98.txt`) | 9730: 1 range, world range 6083, record 2066, `block.body` bytes 8, 10 and 12, ours `0x00`, the original `0x60` |
| the solves (`tools/adler_solve.py`, `pass-1201c/solve-row*.txt`) | row 86, units and groups on 3685: nothing fits either line, 2.7 s. Row 16, units on 12001: `Δa` 65520, one one-byte fit, record 0, `collide_frame..play[33]`, 1 → 0, on a line of 58,155 bytes; 39 two-byte fits |
| row 86's take (run1958, `docs/RUNS.md`) | every parted line's ranges on lane 1, 23:18:32 to 23:43:46, 1,514 s, exit 0, no page fault, ended by the original on 11,172; 14,728,541,224 bytes, 13.72 GiB raw and 1.63 filed. `print_ranges` 3683..3685: 585 ranges, all on 3685: thirty-nine of who=1's units on a move whose point differs (unit slot 193, type 243: `orders_x`, `orders_y` ours (18696, 17016), the original (18648, 17208)); groups records 66, 72 and 80, `o_dist` ours 211, 179 and 72 against 0, 150 and 0, and their `off_x`, `off_y`, `curr_x`, `curr_y` slots |
| the drift (`held_out_games_score_as_pinned --nocapture`, ten tests green, 350 s) | none: `repin_held.py` prints `nothing moved`, once it was told the tenth's rows |
| the draws battery (`battery_measure --ignored`, `pass-1201c/battery-measure.log`) | exit 0, nine as pinned |
| the seam table (`held_seams`, feature `seam-count`; `tools/seam_table.py`; `pass-1201c/seam-table.txt`) | 74 walks, 3 open, ten tests green. One hook an open row enters and no whole row does: row 86's `sim::data::launch::fallback`, first on 8362, 4,677 states past its first parting, one round. Nothing on or before a first parting, and the fallback's pins as they fire |
| the headline's set (`held_out::SPENT`, `d74554786`) | the tenth on the list since its declaration, no leaf read off it; six of its rows `None`. Off the list: `Parity:` 79 of 88 → 78 of 80, held out 71 of 80 → 70 of 72 |
| the disk (`df -g ~`; `du` over the trees) | 56 GB at 23:14; 59 after the compressor; 44 at the take's end and 56 after its filing; the gate tree 14 GB (release 9, its `incremental` 7.0; debug 6); the integration tree's release 7.5 (`incremental` 6.6); the archives 112 and 44 GB; the oracle caches 2.0 GB over 132, two generations each; `emu-cache` 14 GB. The tranche's eleven booking gates read 34 to 59 GB at their starts and 25 to 41 at their ends, `LOW` at three |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing`, 113 s |
| the suite re-timed (`suite_timings.py --stale-only`) | Ten stale tests re-timed: 2,878 tests, 8,186 s |
| the rubric (`rubric.py --record`) | as the pass before's: ported 740, replaced by design 331, open 569, lockstep bytes 78.1 %, unit types seen 296 of 302, 293 dumps |
| the look (`pass-1201c/look/`, uploaded) | `client --lobby --headless --frame 3294 --select S --look 2639.94,30287.94 --size 1920x1080 --still` for S = 2000, 1, 0, `0,1,2,3`, 2001, 2005 and 2006, and 2005, 2006 and `1,2,3,4,5` under `--paused`, on a binary built at `23e9262b6`; `--logs` empty and empty after; the Library's, the group's and the Market's bottom strips beside run1935's, run1936's and run1947's photographs |
| the ledger (`python3 tools/ledger.py --count`) | 0 open |
| the week (`lore limits`) | 57 % at 22:39 −05:00; Fable's 35 |
| the rows and trees | the old driver row reaped by `handover.py reap a9c70297`; no lane row and no builder tree stood; a done row `readings-1128` stands on the root checkout, not the pass's |

## Rulings

- **The seating is scored** (entry 170 §1): two of rows 98, 46 and 66
  whole, and item 4949's one leaf moved three rows. Four games whole in
  thirteen row landings.
- **The solve is the driver's at the minting** (§2): three seconds, its
  print pasted into the item. Two landings ended on a solve or a
  reading that asked for a take.
- **The tenth is off `SPENT`: `Parity:` 78 of 80** (§3). It was added
  at its declaration. The guard now reads both ways.
- **A battery's rows are all pinned before its first leaf is built**
  (§4): item 4971 before item 4973, and a guard on the list.
- **A take past 12,000 keeps the lines of the first parting** (§5).
- **The disk is put to Ramon and nothing is moved** (§6).
- **Four seats, six items** (the queue): 4969 row 86, 4971 the tenth's
  six, 4972 row 98, 4970 the client's presses; unseated 4973 and 4974.
- **A drain's whole gate runs once** (§9).
- **Twenty-two parked findings** (§8): seven closed inside the tranche,
  four are item 4970's, one is item 4969's, one is item 4974, nine stay
  in their journals.

## What the pass looked at

The binary's still at run1814b's camera, frame 3294, from the install
alone, ten draws.

**The Library, paused.** Beside run1935's photograph: the window's five
rows, the dim first category, the back's grid lines, the title, the
picture and the skull under it. No difference to the eye.

**Five Citizens, paused.** Beside run1936's: the grid, `PAUSED:
00:03:39`, the eleven cells. No difference to the eye.

**The Market, paused.** Beside run1947's. The grid is the photograph:
the caravan's and the merchant's cells, the flag, "Sell:" and "Buy:",
food 92 and 115 with an arrow up, timber 60 and 82 with an arrow down.
On the right the title, the picture, the skull, `2` and `0/10` agree.
Two things differ. Ours lays four plain boxes across the bar's empty
half, `SELL FOOD 92`, `BUY FOOD 115`, `SELL TIMBER 60`, `BUY TIMBER
82`. Theirs writes three lines of small text right of the picture, "To
gain Wealth: build a Caravan here then build a new City.", and ours
writes nothing there.

**A mixed group** (`0,1,2,3`). The Scout's and the Citizens' cells, no
plain box.

**The capital, a Citizen, the Scout, the Woodcutter's Camp.** As the
pass before.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4969 row 86 | rules, whole; the chain's | the ninth's last open row, from 3685 | what writes three groups' `o_dist` and lays their slots on 3685 | two landings running build nothing |
| 4971 the tenth's six | rules, whole; parity's | the tenth's line as found, read three ways | the chain's one command, then the pins | a take refuses on the disk |
| 4972 row 98 | rules, whole; the ledger's | the eighth's last open row, from 9730 | what world record 2066 is and what writes its three bytes | two landings running build nothing |
| 4970 the client's presses | render, scoped; the client's | the Market's still without a plain box; the keyed orders' pins held | the sales' presses routed from the art's cells | a press needs a photograph no key takes |
| 4973 the tenth's row 16 | rules, whole; unseated, behind 4971 | row 16 from 12001 | the fit's field against round 20's package | the fit does not hold: a take of units, groups and guys |
| 4974 the plain-region reads | rules, whole; unseated, last | any row's `moved` column | the lister's table, each caller against the original's | no read differs |

## Built

- `crates/rondata/src/diff/held_out.rs`: the tenth off `SPENT`; the
  guard's two new arms, a battery on the list has a leaf read off it
  and a found score for every row.
- `tools/explore/unattended_capture.py`: a pinned lane waits for as
  long as `RON_LANE_WAIT` says; its test.
- `tools/adler_solve.py`: the caution under a one-byte fit on a line
  shorter than the modulus; `tools/test_adler_solve.py`.
- `tools/repin_held.py`: the tenth's rows; its table test takes a row
  no take has scored, on the newest battery alone.
- The paperwork: entry 170, its index row, this record, the queue's
  handoff, lanes line and six items, five clauses of `docs/LOOP.md`,
  the tracks' paragraph, the journal's entry, `docs/RECGAME.md` §19.1
  and §19.2, run1958's section in `docs/RUNS.md`, the suite's timings,
  the rubric's row.

## Not done, and said

- **The pass opened no window**, again.
- **The tenth's six rows were not taken by the pass.** They are up to
  five hours of the game lane; item 4971 takes them beside the other
  seats.
- **The field behind row 16's fit was not named.** The solve prints a
  range and an offset; the lane reads the layout.
- **What world record 2066 is was not read.**
- **Where the Market's help line comes from was not read.**
- **The build's cache was not re-measured.** The figure of 25 s a
  rebuild is the journal's of 2026-10-16, on a cache a quarter the
  size.
- **The blind list's three open rows** were not scanned.
- **Nine parked findings were not read** past their journals' words.

## The gate

`gate-pass-1201c.log`, whole, on the pass's commit; its exit line is the
handover's.

## The tracks' paragraph

Moved here from `docs/TRACKS.md` by the pass of 2026-12-06, second.

**At the pass of 2026-12-01, third** (entry 170): **checksum** — parity 78 of 80, corrected from the handoff's 79 of 88: the tenth was
added to the headline's set in the commit that declared it, six of its rows untaken and no leaf read off it, and it folds at its first
leaf as every battery has (`a_battery_with_a_row_s_leaf_test_is_spent` holds the list both ways); the ninth reads 7 of 8 whole from 2 as
found (rows 46, 106, 66 and 26: thirteen row landings, 9,217 states, four games; items 4946 to 4967), its row 86 from 3685 on its own
take (item 4969, run1958) and the eighth's row 98 on one world block on 9730 (item 4972); the tenth's row 16 came whole for the ninth's
whole length and parts on 12001, on an order to a Citizen the script had disbanded, and row 36 whole to its end; its six untaken rows
are pinned as found before a leaf is built off it (item 4971 before item 4973); the plain-region reads are a lister (item 4974);
**renderer** — the Library's window, five Citizens and the Market's grid read as run1935's, run1936's and run1947's photographs (items
4945 to 4966); the pass drew ten stills: four plain sale boxes across the bar and one line of the Market's text missing, the client's
seat's (item 4970); **the loop** — the solve is the driver's at the minting, three seconds, where three landings ended at a first act;
the disk is the lanes' build trees, about 14 GB a lane against 59 free at rest, put to Ramon; 369 minutes of booking gates against 416.
