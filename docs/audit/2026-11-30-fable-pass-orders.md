# The pass of 2026-11-30: one game on two seats, an empty ledger, the orders' files nobody scored on state, and a Citizen's selection

*2026-11-30, from 03:36 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `afb3a8959`
after twenty first-parent merges off the pass of 2026-11-29, second
(items 4862, 4864, 4861, 4863, 4866, 4867, 4870, 4869, 4868, 4872,
4871, 4865, 4873, 4874, 4875, 4876, 4879, 4878, 4880 and 4877), gated
whole (`gate-drain-1130.log`), with no lane out. The charter was the
handoff's opener: the client's next word, and what two free seats take
with the ledger empty. Decisions in entry 166. The pass spawned no fork
and no reader, and took two captures of one file, run1860 and run1861. The pass before it is
`2026-11-29-fable-pass-ledger.md`.*

## For Ramon

- **The headline moved: 61 of 63.** Row 93 came whole in the two
  landings its seat was given. Twenty landings in six and a half hours
  cost 122.57 USD at list, 6.13 a landing.
- **Two games are left.** Row 88 is nine states from its end: one unit
  takes 97 damage where theirs takes 98. The sample stands 2,261 states
  short. Each has a seat.
- **The eighteen ratified rows are all built**, in five landings. They
  moved no game. Two seats then had nothing to take.
- **Select a Citizen and the window stops looking like the game.** The
  capital's selection matches the photograph. A unit's leaves the
  panel empty and puts rows of plain text over the minimap. The
  client's seat takes it. Pictures:
  `https://cdn.ramonfabrega.com/attrition/pass-1130/look/`.
- **The order files were never scored the way the headline scores.**
  Step 4 proved each order kind against the original by random draws.
  Nobody ran the state checksums over those twenty-seven files. One
  free seat does that now. I took one
  to check. It disagrees with the original on the units from state
  6705 to its end.
- **The eighth battery was due eight passes ago and no pass took it.**
  It is booked, and a guard now fails the build when a battery passes
  its trigger with no item in the queue.
- **Yours to decide, as last time: the headline at 63 of 63.** Row 88
  should close within a landing or two. I still recommend the finish
  line's own oracle: games played in our client against the computer,
  replayed by the original. The order files' score and the eighth are
  steps toward it that needed no decision.
- **Lanes waited 62 of every 78 minutes**, 42 of them on their own
  gate. I would not add a fifth seat.
- **Yours to do:** the disk reads 69 GB free against the 200 you asked
  for; 173 merged lane branches stand on origin; the two `codex/*`
  branches still make every brief carry a waiver.
- **The week** read 25 % at 03:34 −05:00; Fable's 10 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1130.log`) | `gate exit 0` on `afb3a8959`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 20 landings since the last pass (backstop 20) · context 307 k`; a first run of it was killed (`gate-drain-1130-killed.log`, exit 143) |
| the merges (`git log --first-parent --merges 7ed086529..`) | 20 over 20 items, 20:34 to 03:00 −05:00 |
| the lanes (`pass-1130/tables-1130-tranche.txt`, the commander's) | 20 sessions, 122.57 USD, 6.13 a landing; a session's clock 78.3 minutes, 16.0 working and 62.3 waiting, 41.5 on its own gate and 15.4 on a suite run; one past 300 k (4863 at 326); the twelve row sessions 69.23 USD, the ledger's five 38.56, the client's three 14.78 |
| the gates (`pass-1130/tables-1130-gates.txt`) | 12 before the drain's, all scoped, nine widened, one red (the handoff's byte ceiling, at 4864's booking); 343.0 minutes; admission 27,923.3 s summed, longest 922.7 s; seven ended with the load past 16 |
| what a seat bought (the booking commits' figures) | twelve landings, 7,013 states before a first parting: row 88 5,867 (1,111, a first act, 1,705, 452, 2,599); the sample 646 (a first act, 0, 0, 13, 633; its draws 18144 → 18783); row 93 500 and whole (211, 289) |
| the two games not whole (`score_recording` at `afb3a8959`, `pass-1130/score-*.txt`) | both first partings equal their pins: row 88 units 11992; the sample units, builds, ammo, leaders and world 18784 |
| the states short | 2,270 by first parting, from 9,282: the sample 2,261, row 88 9 |
| the lines whole | row 88: eleven of twelve to 12,001. The sample: walls and items; goods to 20252, cities to 18804, groups to 18837 |
| the leaves printed (`print_ranges`, `pass-1130/print-*.txt`) | row 88, 11990..11992: 1 range, units range 4656, record 181, who=1's slot 1094, type 63 at (37800, 18072), `damage` 97 against 98. The sample, 18782..18784: 82 ranges; builds record 2058 `x` 14976 against 15360, `y` 43584 against 43968, `z` 98 against 77, `gather_max` 6 against 4, `gather_from.length` 73 against 45; units record 28 (who=0's slot 678, type 50) `up` 2058 against −1; leaders record 2 on two bytes, 0x11 against 0x0f |
| the drift (`held_out_games_score_as_pinned --nocapture`, 263 s, seven tests green, 56 rows) | no line; `repin_held.py` prints `nothing moved` |
| the seam table (`held_seams`, feature `seam-count`; `tools/seam_table.py`) | seven green, 260 s, 56 walks, one open; no hook an open row enters and no whole row does |
| the disk (`df -g ~`) | 63 GB at 03:39; 63 after the compressor; 69 after the debug profile's clean (35,910 files, 12.9 GiB); 67 at the pass's end |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing`, 75 s |
| the suite re-timed (`suite_timings.py --stale-only`) | 6 tests timed: 2,829 tests, 7,272 s one at a time; the new guard red in that run, before the queue held item 4886 |
| the rubric (`rubric.py --record`) | as the pass before's on every row (ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302) |
| the look (`pass-1130/look/`, uploaded) | `client --lobby --headless --frame 3294 --select S --look 2639.94,30287.94 --size 1920x1080 --still` for S = 2000, 0, 1, `0,1,2,3` and 2001, and frame 0 with 2000; `--logs` empty and empty after; `--page-still` |
| the ledger (`python3 tools/ledger.py --count`) | 0 open of 27 rows; the A-8 marker's answer read at `Object::close` (00647160) |
| the wrong-`who` scan (`no_group_on_disk_names_another_who`) | 0 of 1,875 `group` commands name a leader other than their player's, over 138 files (the corpus's 50 and the 88 under `~/ron-golden/recordings`) |
| run1860 (`score_recording`; the unqueue's file to 7,000 with `RON_CHECKSUMS`) | 918 s launch to exit, 6.1 frames a second beside the acts; first differing state 6705 (units), agreeing on 6,705 of 7,001; the eleven other lines whole to 7,001, groups among them |
| run1861 (the same file with the units line's ranges; `print_ranges`) | 940 s, 341,044,636 bytes of ranges; 6 ranges differ on 6703..6706: on 6705 and 6706 the original's units line holds 1,826 and 1,825 ranges against 1,823 and 1,822, the three more on record 0 from call sites `0x486b68`, `0x486b80` and `0x486b8e` in `FollowOrder::walk_data` (00486b50): ten bytes `0 0 0 0 1 0 0 0 6 0`, one byte `4`, and the ten again |
| the orders' files (`ls ~/ron-golden/recordings`) | 88 files, 56 of them the batteries' rows; of the 32 others, 27 are step 4's order files (items 4149 to 4383), and `score_recording` on run1606, run1609 and run1616 answers `incomplete checksum take` |
| the price function (`tools/get_cost_steps.py`) | 104 of 113 steps carried; the nine others ship a zero (six) or are cut with Conquer the World and a scenario hero (three) |
| the week (`lore limits`) | 25 % at 03:34 −05:00; Fable's 10 |
| the rows and trees | the old driver row reaped by `handover.py reap 5238e7b4`; no lane row and no builder tree stood; 201 branches on origin, 173 of them merged lanes' |

## Rulings

- **The seating stands, scored** (entry 166 §1): one of its three
  games came whole and a second stands nine states short.
- **Two games keep two seats** (§2): parity's on 4882, the chain's on
  4881.
- **The ledger is empty and weighed** (§3): eighteen rows, five
  landings, no game moved. Three markers are settled, one at its
  address, one by a scan a test now holds, one by a groups line.
- **The ledger's seat takes the orders' files, scored on state** (§4),
  item 4884.
- **The seat row 88 frees takes the packets' lines** (§4), item 4885.
- **The eighth is booked with its human** (§4), item 4886, and a guard
  holds a battery past its trigger to an item.
- **The client's seat takes a unit's selection** (§5), item 4883, and a
  pass's look draws four selections more than the photograph's.
- **The pass's acts are a kept script** (§6).
- **Eleven parked findings**: three answered, two handed to item 4883's
  lane, six left in their journals (§9).

## What the pass looked at

The binary's still at run1814b's camera, frame 3294, from the install
alone, five selections.

**The capital.** It reads as the photograph across the HUD: the top
boxes, the banner, the bar's five cells, the fogged minimap, the
panel's title, picture, star and six figures. Ours draws a red ring
round the capital's plaza where theirs is a dim line. Theirs has two
small buttons at the top right and a tab under the banner that ours
has not. The clock reads one second apart.

**A Citizen.** The selected panel is a red bar with nothing in it: no
name, no face, no figures. Eleven rows of small plain text stand in a
grid across the bar's left window and the lower half of the minimap,
which is gone under them. Below, two larger boxes read `F FARM` and
`B BARRACKS`. On the right panel are `EXPLORE`, `DISBAND`, `STANCE`
and `GARRISON`.

**The Scout.** The same empty panel. A line of text, `SCOUT 50/50
FIGURES 2`, lies across the bar's left window. `F FARM` and
`B BARRACKS` are offered to it, and `COUNTERINTELLIG` runs off the
screen's right edge.

**Four units.** The Scout's line and the Citizen's grid, one drawn
over the other.

**A Woodcutter's Camp.** The art's panel, with its title, its picture
and one figure. Two plain boxes, `DISBAND` and `RENAME`.

**The lobby's page** is as it was: rows of text on black.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4881 the sample | rules, whole; the chain's | `Parity:`, units 18784, draws 18783 | the draw sites both sides on 18783, and what asks 2058 for its gather tiles | two landings move neither word |
| 4882 seventh, row 88 | rules, whole; a parity seat's | row 88's column from 11992 | the blow on slot 1094 on 11991..11992, both sides | two landings running leave the byte |
| 4883 a unit's selection | render, scoped; the client's | the HUD's mask on a photograph with a Citizen selected, as found | the photograph | the click cannot be landed on the capture lane |
| 4884 the orders' files on state | rules, whole; the ledger's | `Orders parity:`, as found | the declaration, one commit before any take | a file's take ends before its order's frame |
| 4885 the packets' lines | rules, whole; unseated, the seat row 88 frees | `Checksum:` lines from 968 of 1,053 | the lister, by leaf | two landings running turn no line |
| 4886 the eighth | rules, whole; unseated, behind 4884's declaration | a line as found | the declaration, one commit before any file | the disk refuses a take |

## Built

- `tools/pass_acts.sh`: a pass's first acts, in order, to one log.
- `crates/rondata/src/input.rs`: `no_group_on_disk_names_another_who`.
- `crates/rondata/src/diff/held_out.rs`:
  `a_battery_past_its_trigger_has_its_successor_in_the_queue`.
- The paperwork: entry 166, its index row, this record, the queue's
  handoff, lanes line and six items, four clauses of `docs/LOOP.md`,
  the tracks' paragraph, the journal's entry, the ledger's marker
  lines, run1860's section in `docs/RUNS.md`, the audit README's line,
  the suite's timings, the rubric's row.

## Not done, and said

- **The pass opened no window.** The stills share the window's draw.
  A person's first frames, the page's start and the mouse are unseen.
- **No photograph backs the unit's bar.** What the original draws for
  a Citizen at that camera is item 4883's first act. The pass's
  account of ours is a look, with no row under it.
- **One order file of twenty-seven was taken**, twice. Which of the others
  hold sums already is the declaration's census.
- **The sample's leaf is a hypothesis**: that one founding lands on two
  sites. Which side founds 2058 on 18783, and why, was not read.
- **Row 88's blow was not read.** The attacker and the amount are item
  4882's first act.
- **A-4's four rows have no emulator run** (parked 4880c).
- **The Mesa game** (`Held-out: 8 of 9`, frame 15754) was not taken.
- **The blind list's two open rows** were not scanned.
- **Six parked findings were not read** past their journals' words.

## The gate

`gate-pass-1130.log`, whole, on the pass's commit; its exit line is
the handover's.
