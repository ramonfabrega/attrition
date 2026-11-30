# The pass of 2026-11-29, second: two games on three seats, a term the ledger already held, and the boxes the window still draws

*2026-11-29, from 18:57 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `2bb2b54a2`
after twenty-three first-parent merges off the pass of 2026-11-29
(items 4844 twice, 4842, 4843, 4845, 4846, 4823, 4841, 4849, 4847,
4848, 4850, 4852, 4851, 4839, 4855, 4854, 4853, 4856, 4858, 4859, 4857
and 4860), gated whole (`gate-drain-1129b.log`), with no lane out.
The charter was the handoff's `For the pass`. Decisions in entry 165.
The pass spawned no fork and no reader, and took no capture. The pass
before it is `2026-11-29-fable-pass-distance.md`.*

## For Ramon

- **The headline moved: 60 of 63.** Rows 53 and 133 came whole on the
  seats the last pass gave them. Twenty-two landings in eight and a
  half hours cost 146.95 USD at list, 6.68 a landing.
- **Three games are left, and one is a byte away.** Row 93 agrees with
  the original on eleven of twelve lines for the whole game; one
  counter of one player reads 125 where theirs reads 126 for the last
  500 states. The sample stands 2,906 states short and row 88 5,876.
  Each has a seat.
- **A lane re-derived something we already had.** A discount the
  second readings had written down and I had ratified was found again
  from scratch, in two sessions. Lanes now get that list in their
  brief, by function. 18 such rows are still unbuilt.
- **I changed what an idle seat does.** With a game about to close and
  nothing waiting, a freed seat now builds those ratified rows, the
  price function first. Before, they were kept out of the queue.
- **Yours to decide: what the headline is at 63 of 63.** The declared
  set will be whole within a tranche or two. I recommend the finish
  line's own oracle next: games played in our client against the
  computer, replayed by the original. I have not moved anything toward
  it.
- **The window is close to the photograph.** Nine text boxes remain
  over the art; the client's seat is on them. The lobby is still text
  on black. Pictures:
  `https://cdn.ramonfabrega.com/attrition/pass-1129b/look/`.
- **Lanes waited 74 of every 91 minutes**, 46 of them on their own
  gate, with four lanes and a booking gate on sixteen cores. I would
  not add a fifth seat.
- **Yours to do:** 153 merged lane branches stand on origin. The two
  `codex/*` branches still make every brief carry a waiver.
- **The week** read 20 % at 18:59 −05:00; Fable's 8 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1129b.log`) | `gate exit 0` on `2bb2b54a2`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 23 landings since the last pass (backstop 20) · context 328 k` |
| the merges (`git log --first-parent --merges dd06a48f8..`) | 23 over 22 items (4844 twice, its clock), 09:56 to 18:23 −05:00 |
| the lanes (`pass-1129b/tranche.txt`) | 22 sessions, 146.95 USD, 6.68 a landing; a session's clock 90.7 minutes, 17.0 working and 73.7 waiting, 46.2 on its own gate and 11.8 on a suite run; one past 300 k (4857 at 330); the twenty row sessions 134.62 USD, the client's two 12.33; 5 capture sections, all packets; the driver's own 14.20 (`lore loop commander --since`) |
| the gates (`pass-1129b/gates.txt`) | 10 before the drain's, all scoped, nine widened, none red; 340.7 minutes with the drain's; admission 36,074.1 s summed, longest 1,352.5 s; eight ended with the load past 16 |
| what a seat bought (the booking commits' figures) | twenty landings, 10,098 states before a first parting: row 53 5,250 and whole (4,007, 1,015, 228); row 93 1,923 (1,241, 339, a first act, 296, 47); row 88 1,172 (1, 816, 355); row 133 896 and whole (414, 154, 1, a first act, 327); the sample 857 (61, a first act, 337, 459) |
| the three games not whole (`score_recording` at `2bb2b54a2`, `pass-1129b/score-*.txt`) | every first parting equals its pin: row 93 leaders 11501; the sample builds, leaders, cities and world 18138; row 88 units, groups, guys, leaders, cities and world 6125 |
| the states short | 9,282 by first parting, from 19,380: row 88 5,876, the sample 2,906, row 93 500; 9,283 on the worst lines (units 6,125 of 12,001; builds 18,138 of 21,045; leaders 11,501 of 12,001) |
| the lines whole | row 93: eleven of twelve to 12,001, units among them. The sample: items; units to 18145, goods to 20252. Row 88: none; items to 10,084, goods to 6,604 |
| the leaves printed (`print_ranges`, `pass-1129b/print-*.txt`) | row 93, 11499..11501: 1 range, leaders range 129, record 1, byte 2360 of `who..ally_mask`, 0x7d against 0x7e. The sample, 18136..18138: 1,973 ranges; builds 6,836 ranges against 7,088, compared by position from record 2000 (ours who=2's `2000`, theirs who=0's `2016`, type 440); leaders record 0 on 11 bytes, record 3 on four counts and `mil_trainers` 7 against 10; cities record 20 `granary`, `lumber_mill` 100 against 0. Row 88, 6123..6125: 406 ranges, units 11,765 ranges against 11,717; cities record 0 `city_flags` byte 1 0x4c against 0x6c; groups records 131 and 141 stamped 6124 in theirs; units record 41 in group 141 against 145 |
| the drift (`held_out_games_score_as_pinned --nocapture`, 345 s, seven tests green, 56 rows) | no line |
| the seam table (`held_seams`, feature `seam-count`; `tools/seam_table.py`) | six green and one red on the fallback's pin, re-pinned from (88, 2) to none; 261 s, 56 walks, two open; no hook an open row enters and no whole row does |
| the look (`pass-1129b/look/`, uploaded) | `client --lobby --headless --select 2000 --look 2639.94,30287.94 --still` on frames 0 and 3294, `--logs` empty and empty after; `--page-still`; the HUD's strip of ours over run1814b's photograph |
| the ledger (`docs/audit/2026-11-28-readings-1128.md`, `tools/ledger.py`) | 18 open of 19: the Versailles row built by item 4854 (`d7edd1190`) and struck; three other cited files changed (`ai/army.rs`, `cities/city.rs`, `orders/attack.rs`), each row's site read on the tip and standing |
| the ledger's tests (`tools/explore/test_ledger.py`, six; `test_brief.py`, one new) | green; the count test red at 18 stated against 19 parsed before the strike |
| the disk (`df -g ~`) | 61 GB at 19:00; 65 after the compressor; 72 after the debug profile's clean (40,212 files, 14.2 GiB) |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing` |
| the suite re-timed (`suite_timings.py --stale-only`) | 7 tests timed: 2,823 tests, 7,244 s one at a time |
| the rubric (`rubric.py --record`) | The rubric reads as the pass before's on every row (ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302). |
| the week (`lore limits`) | 20 % at 18:59 −05:00; Fable's 8 |
| the rows and trees | the old driver row reaped by `handover.py reap 79ef8b29`; no lane row and no builder tree stood; 181 branches on origin, 153 of them merged lanes' |

## Rulings

- **The seating stands, scored** (entry 165 §1): two of its three
  rows came whole and the third is a byte away.
- **Three games take three seats** (§2): parity seats on 4861 and
  4863, the chain's on 4862.
- **The ledger's open rows go on a row lane's desk** (§3), by
  function, and a test holds the ledger's count.
- **A function two landings have each built a term of is listed
  whole** (§4), item 4865.
- **A freed seat with no row waiting takes the ledger, a family an
  item** (§4), amending entry 162 §4.
- **The client's seat takes the boxes' predicates** (§5), item 4864,
  then the clock's named fall, item 4866.
- **Two parked findings stay in their journals** (§8); one note to the
  loop went into `docs/EMULATOR.md`.

## What the pass looked at

The binary's still at run1814b's camera, frame 3294, the capital
selected, from the install alone. The top bar is the art's: the
resource boxes at the left, the plate `Nubians: Ancient Age`, the
population at the right, and no debug text. The ground darkens past
sight toward the lake. The minimap shows a fogged diamond with the
city's patch. The bar's grid holds the Citizen, the rename, the alarm,
the greyed upgrade and the gather flag, where the photograph holds
them.

Set strip over strip with the photograph, nine things are ours alone.
Seven boxes stand on the right panel, `DISBAND`, `STANCE`, `INFINITE`
and four `GATHER`s, where theirs is bare. `A THE ART OF WAR` and
`S SLINGERS` run across the bottom, over the minimap's four round
buttons and over the last two rows of figures on the selected panel.
A line of text, `SMALL CITY 1200/1200`, lies across the grid's third
row. The clock reads one second apart.

The lobby's page is as it was: rows of text on black.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4861 sixth, row 93 | rules, whole; a parity seat's | row 93's column from 11501 | `control`'s writers on 11499..11501 | two landings running move no column |
| 4862 the sample | rules, whole; the chain's | `Parity:`, builds 18138 | both builds lines by `(who, o)` on 18137 and 18138 | two landings move neither word |
| 4863 seventh, row 88 | rules, whole; a parity seat's | row 88's column from 6125 | the city flag's bit and its writer on 6124 | two landings running move no column |
| 4864 the boxes' predicates | render, scoped; the client's | `RUN1814B_3295_WINDOW_HUD` from 298,797 | each option's offer and cell, read | an order is left no cell, box or key |
| 4865 `get_cost` listed whole | rules, whole; unseated, the first seat freed | `ledger.py --count` from 18, and the lister's count | the lister | a step needs state no packet holds |
| 4866 the fog's plane | render, whole; unseated, the client's next | `Clock:` p99 from 30 ms | the A/B on the tip | the hoist buys under 2 ms |

## Built

- `tools/ledger.py`, and `tools/explore/test_ledger.py`, six tests,
  in the offline suite.
- `tools/brief.py`: the ledger's section in a row lane's brief;
  `tools/explore/test_brief.py`, one test.
- `crates/rondata/src/diff/held_seams.rs`: the fallback's pin, none.
- The paperwork: entry 165, its index row and entry 162 §4's
  amendment, this record, the queue's handoff, lanes line and six
  items, three clauses of `docs/LOOP.md`, the tracks' paragraph, the
  journal's entry, a sentence of `docs/EMULATOR.md`, the ledger's
  strike and count, the audit README's line, the suite's timings, the
  rubric's row.

## Not done, and said

- **The pass opened no window.** The still shares the window's draw,
  and a person's first frames, the page's start and the mouse are
  unseen.
- **The sample's leaf is a hypothesis.** The print compares two builds
  lines of different lengths by position; which records ours lacks was
  not read.
- **Row 88's leaf is a hypothesis** too: the city's flag is the
  earliest-looking of six lines' partings, and its bit was not named by
  the type record.
- **Which landing closed row 93's units** between 11584 and the end is
  not named.
- **The ledger's seventeen other rows were not searched for a capture
  on file.** The struck row read "not checked" while two games held it.
- **The blind list's two open rows** were not scanned.
- **`get_cost`'s uncarried steps were not counted**; the item's lister
  does it.
- **The eighteen ratified rows are unbuilt.**

## The gate

`gate-pass-1129b.log`, whole, on the pass's commit; its exit line is
the handover's.
