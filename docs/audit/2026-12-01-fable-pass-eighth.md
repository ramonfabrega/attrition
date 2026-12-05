# The pass of 2026-12-01: the eighth came three of eight as found, the cliffs game is counted, the ninth is declared, and a booking gate reads the gate before it

*2026-12-01, from 01:59 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `b0958b853`
after twenty-one first-parent merges off the pass of 2026-11-30, second
(items 4904, 4902, 4903, 4907, 4908, 4906, 4910, 4909, 4905, 4911, 4886,
4912, 4913, 4916, 4915, 4914, 4918, 4917, 4919, 4920 and 4921), gated
whole (`gate-drain-1201.log`), with no lane out. The charter was the
handoff's opener: put the headline after the eighth to Ramon, declare
or refuse item 4923, and seat the next tranche. Decisions in entry 168.
The pass spawned no fork and no reader and took one capture (run1921).
`pass-1201/` below is `~/Library/Caches/attrition/pass-1201/`, outside
both archives. The pass before it is `2026-11-30-fable-pass-whole.md`.*

## For Ramon

- **The eighth battery came 3 of 8 whole the first time it was scored.**
  The three batteries before it each came 1 of 8. It reads 5 of 8 now,
  and the headline 69 of 72 with the cliffs game counted.
- **What it means: the rules are converging and have not converged.** A
  game nobody read still parts five times in eight inside thirteen
  minutes of play. The first half of a game is no better than a week ago
  (84 % against 85 %); the gain is in the second half.
- **Yours to decide: the headline after the eighth.** Yesterday I said I
  would read this number as: six or more, move the weight to the client
  and longer games; three or fewer, parity keeps its seats. It came
  three. **I recommend parity stays the headline until a battery comes
  six of eight as found**, and I seated on that: three seats on the
  eighth's open rows, the ninth declared behind them. Say no and it is
  one item to delete.
- **The cliffs game is whole**, all 24,000 frames, in two fixes. It is
  the longest game anyone has worked from found to whole.
- **The one thing only you can give is a game a person played.**
  `client --record <file>.rcx --play`, ten minutes against the computer.
  Nothing on disk says what stops a person playing.
- **The window:** selecting the Library puts thirty plain text boxes
  across the whole HUD. That is the client's next item. Pictures:
  `https://cdn.ramonfabrega.com/attrition/pass-1201/`.
- **The loop was slow and I fixed why.** Twenty-one landings in ten
  hours, 148.30 USD at list, 7.06 a landing. Lanes waited 82 minutes a
  landing against 54, because every booking gate ran the whole test
  corpus: its scope was my commit of yesterday and not the gate before.
  The runner now takes `--scope last`.
- **Yours to do:** the disk reads 69 GB free against the 200 you
  asked for, and it is why the ninth is not a longer battery;
  `tools/prune_origin.py --yes` waits on your allow rule (242 branches
  on origin).
- **The week** read 42 % at 02:21 −05:00; Fable's 24 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1201.log`) | `gate exit 0` on `b0958b853`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 21 landings since the last pass (backstop 20) · context 357 k` |
| the merges (`git log --first-parent --merges c26c0ec34..`) | 21 over 21 items, 15:19 to 01:23 −05:00 |
| the lanes (`pass-1201/tables-1201-tranche.txt`) | 21 sessions, 148.30 USD, 7.06 a landing; 97.6 minutes on the clock, 15.4 working and 82.1 waiting (own gate 43.8, suite 12.2, scripts 10.7, captures 9.1); three past 300 k (4886 at 346, 4906 at 337, 4908 at 303); the seven row sessions 49.55 USD, the battery's 14.22, the Mesa game's three 16.65, the packets' two 15.06, the orders' two 16.86, `play` 2.82, the client's five 33.14; 18 captures over 21 items |
| the gates (`pass-1201/tables-1201-gates.txt`) | 17 before the drain's, all scoped, **all widened**, none red; 479.9 minutes; admission 40,577 s summed, longest 986.4 s; every one printed `Booking gate scoped to c26c0ec34` |
| the tranche before's gates (`pass-1130b/tables-1130b-gates.txt`, the logs' second lines) | 17, 12 widened, 294.9 minutes, admission 11,948 s; scoped to the booking before (`04e0d8e9e`, `8de2ed83a`, `0b2ca2de7`, `59d0e8579`, `4d9e6a624`, …) |
| what a seat bought (the booking commits' figures, `docs/RECGAME.md` §17) | seven row landings, 6,277 states: row 138 1,766 and whole, row 38 1,590 and whole, row 58 2,631 (418, 2,213), row 78 290 (158, 132). The Mesa game 10,769 and whole (3,725, 7,044). The packets' lines 1,044 → 1,053. The orders' files 24 → 27 |
| the eighth as found (`SCORES_EIGHTH`, the queue's line) | 3 of 8 whole, 42 of 96 lines, reach 72 % (53,881 of 74,686 states), 84 % inside the first 6,001; first partings whole, 3181, 4177, 3601, 3052, whole, 10235, whole. The seventh as found (the queue at `7fd0066c9`): 1 of 8, 32 of 96, 59 %, 85 %; 9896, 3956, 5607, whole, 2741, 7421, 3338, 10879 |
| the open rows (`score_recording` at `b0958b853`, `pass-1201/score-row*.txt`) | row 58: builds 6808, units 6834, then ammo, deaths, guys, world 6867; row 78: units and guys 3891, ammo 3892, builds and leaders 4135, seven lines whole to 4276; row 98: ammo 3052, units and leaders 3106, guys 3244, world 3503, deaths 3522, builds 3538, groups 3552, cities 3801, goods 4066, items 4088, one line whole |
| the leaves (`print_ranges`, `pass-1201/print-row*.txt`) | row 58, 6808: 1 range, builds range 213, record 2006, `damage_frac` ours 0, original 5. Row 78, 3891: 2 ranges, units range 5488 and guys range 1448, record 46 (who 2, unit slot 181, type 264, at (2676, 33199)), `des_turret_angles[0]` ours 880672768, original 875626496. Row 98: sums only; taken (below) |
| row 98's take (run1921, `docs/RUNS.md`) | every parted line's ranges to 12,000 on lane 1, 02:08:18 to 02:35:04, 1,606 s, exit 0, one page fault and a relaunch; 13,882,087,868 bytes, 12.94 GiB raw and 1.59 filed. Scored as run1905's sums. `print_ranges` 3050..3052: 2 ranges, both on 3052, ammo records 0 and 4, `launch_x`, `launch_y` ours (21647, 16870) on both, the original's (21713, 16919) and (21574, 16838) |
| the draws battery (`battery_measure --ignored`, `pass-1201/battery-measure.log`) | exit 101, two pins moved: `SouthwestMesaLakotaTier2` count and sequence 24000 of 24,000, pinned 15754; the other eight as pinned. Re-pinned |
| the drift (`held_out_games_score_as_pinned --nocapture`, eight tests green, 305 s) | no line; `repin_held.py` prints `nothing moved` |
| the seam table (`held_seams`, feature `seam-count`; `tools/seam_table.py`) | as the script ran it: seven green, 264 s, 56 walks, "0 open": the eighth had no walk in the file. With the eighth's added (`pass-1201/seams-eighth.txt`, `seam-table-eighth.txt`, 220 s): 64 walks, 3 open. Row 98 `launch::fallback` first on 3052, its first parting, 1,656 rounds; row 78 `pivot::offset_at_unpinned` first on 3891, its first parting, 492, and the fallback from 3892, 21; row 58 the fallback from 3806, 128; row 78 `attack_step::flag_400_swing` from 4052, 128 |
| the keys (`pass-1201/probe-eighth.log`: a print at the two hooks on the eighth's score test, reverted) | gpiece 241 anim 12, starts 1, 3, 7, 11, 14, 18, 22, 26, nodes 0 and 1 (row 98, sixteen keys); gpiece 15 anims 10 to 13, start 1, node −1 (row 58); gpiece 214 anims 10 to 13, start 2, node 2, and pivot piece 214 node 4 (row 78) |
| the disk (`df -g ~`) | 61 GB at 02:01; 72 after the compressor; 58 at the acts' end with the take's raw record; 69 after its filing |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing`, 229 s |
| the suite re-timed (`suite_timings.py --stale-only`) | 18 tests timed: 2,856 tests, 7,817 s one at a time |
| the rubric (`rubric.py --record`) | as the pass before's on every row (ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302); 293 dumps read for 291 |
| the look (`pass-1201/look/`, uploaded; `pass-1201/more/`) | `client --lobby --headless --frame 3294 --select S --look 2639.94,30287.94 --size 1920x1080 --still` for S = 2000, 1, 0, `0,1,2,3` and 2001, and 2002 to 2007, on a binary built at `b0958b853`; `--logs` empty and empty after; `--page-still` |
| the gate report directories (`du` over `$TMPDIR/attrition-gate-*`) | 43, 2.5 GiB, about 60 MB each, the hour after the drain cleared two days of them |
| the tools' tests | `test_gates.py` 8 green, bent four ways (a lane's gate counted, a red gate counted, the newest gate whatever its commit, a base no ancestor passed), each red; `test_capture_lanes.py` 22 green, bent once (the pool's whole range for a take with no recording), red; `test_release_gate.py`'s sweep tests green |
| the ledger (`python3 tools/ledger.py --count`) | 0 open |
| the week (`lore limits`) | 42 % at 02:21 −05:00; Fable's 24 |
| the rows and trees | the old driver row reaped by `handover.py reap f1f7710d`; no lane row and no builder tree stood; 242 branches on origin |

## Rulings

- **The eighth is read as found: 3 of 8, 42 of 96 lines, 72 %** (entry
  168 §2). The front half did not move. Two of the five leaves built
  are the human's orders at work (row 38's is the rally kind's own),
  three the computers' war.
- **Parity keeps its three rules seats** (§2, §7), by the reading the
  record before gave Ramon. What the headline is stays his.
- **The Mesa game is in the set: 69 of 72** (§3), off its pin. **The
  draws battery's ninth is spent**, 9 of 9.
- **The ninth is declared** (§4), item 4923: rows 6 to 146, the eighth's
  rule unchanged, with a measure of which kinds take effect. Unseated,
  behind the three rows.
- **A booking gate's scope is the commit the last green gate ran on**
  (§5): `gate_run.sh … --scope last`; a base that is no ancestor is
  refused.
- **A take with no recording holds lane 1** (§6). **The reports keep
  one day.**
- **Four seats, five items** (§7): 4922, 4924, 4925, 4926; 4923 behind
  the first row to end.
- **Every battery has its seam walk** (§11): the eighth had none, and a
  guard no feature gates now reads the file. With it the walk names two
  leaves on their first partings, row 98's and row 78's, and the launch
  table's keys are booked together (item 4925).
- **A row that holds sums is walked before the pass takes it** (§11):
  run1921 confirmed what the walk had named.
- **Sixteen parked findings**: one is a tool of this pass, one was
  closed inside the tranche, one is the ninth's measure, four are item
  4926's, one is answered, one is moot, seven stay in their journals
  (§9).

## What the pass looked at

The binary's still at run1814b's camera, frame 3294, from the install
alone: the five selections of the pass before and six buildings more.

**The capital, a Citizen, the Scout.** As the game. The Scout's bar
holds six cells with its spell among them, its panel two figures, `0`
and `500/500`. No plain box.

**Four units.** Nothing lies over the minimap. The panel is four faces
in one column from its top left, each with a green bar, and the fourth
is cut by the screen's bottom edge. The bar holds eight cells and one
plain box, `BUILD`, across its third row.

**A Woodcutter's Camp, three Farms.** Title, picture, one figure, an
empty grid. No plain box.

**The Library** (`0/2005`). Thirty plain boxes in five rows of six
across the whole HUD, grid, minimap and panel: `DIVINE RIGHT`,
`CONSTITUTION`, `GREAT POWER`, … `MODERN AGE`. Four are lit (`THE ART OF
W`, `CITY STATE`, `BARTER`, `WRITTEN WORD`). A large plain box under
them reads `A THE ART OF WAR`. The art's panel is behind them.

**The Market** (`0/2006`). Title, picture, figures `2` and `0/10`. Two
plain boxes on the grid's third row, `CARAVAN` and `MERCHANT`.

**`0/2007`.** A red title bar with no text and an empty picture frame.
What it is was not read.

**The lobby's page** was drawn and not looked at.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4922 row 78 | rules, whole; the chain's | the eighth's row 78 from 3891, 386 states from whole | pivot piece 214's node 4, measured off the original | the node's row does not move 3891 |
| 4924 row 58 | rules, whole; parity's | the eighth's row 58 from 6808 | what steps building 2006's `damage_frac` in theirs | two landings running build nothing |
| 4925 the launch table's rows | rules, whole; the ledger's | the eighth's row 98 from 3052, 1 of 12 lines; rows 58 and 78's ammo | the three pieces' twenty-four keys, all before a score is read | a piece's rows cannot be measured from a packet |
| 4926 the Library's page | render, scoped; the client's | the HUD's mask and cells on a photograph with the Library selected | the photograph, on lane 1 | a click does not select the Library |
| 4923 the ninth | rules, whole; unseated, the first seat a row frees | a line as found, beside the eighth's 3 of 8, 42 of 96 and 72 % | the declaration, one commit before any file | the disk refuses a take |

## Built

- `tools/gate_run.sh`, `tools/gates.py`: `--scope last`, and the refusal
  of a base that is no ancestor (exit 91); `tools/explore/test_gates.py`.
- `tools/explore/unattended_capture.py`: a take with no recording holds
  lane 1; `tools/explore/test_capture_lanes.py`.
- `tools/release_gate.py`: the report directories keep one day.
- `crates/rondata/src/diff/sample.rs`: the Mesa game in the headline's
  count, off its pin; `the_mesa_game_folds_off_its_pin`.
- `crates/rondata/src/diff/battery.rs`: the ninth game's draws re-pinned
  at 24000.
- `crates/rondata/src/diff/held_seams.rs`, `held_out.rs`: the eighth's
  seam walk, its fallback's pin as found, and
  `every_battery_has_its_seam_walk`.
- The paperwork: entry 168, its index row, this record, the queue's
  handoff, lanes line and five items, six clauses of `docs/LOOP.md`,
  the tracks' paragraph, the journal's entry, `docs/RECGAME.md` §17.4,
  run1921's section in `docs/RUNS.md`, the suite's timings, the
  rubric's row.

## Not done, and said

- **The pass opened no window**, again. What stops a person playing is
  unseen, and only a person playing will show it.
- **Which file lane 2 leaves unstaged was not read.** The runner keeps a
  lobby line off it; the cause stands.
- **A lane's own gate was not shortened.** It runs the timed tests its
  branch can move, and the booking gate runs them again: 43.8 minutes a
  landing of a lane's wait. Whether the first of the two earns its time
  is not measured.
- **The ninth's rows were not read.** Rows 6 to 146 are named by their
  residue; what each lobby is, and whether each seats three, is the
  declaration's.
- **The ninth is not longer and its human is not richer.** §4 says why,
  and what a tenth would need first.
- **Row 58's `damage_frac` was not read past its range**, and no
  table row was measured: the keys are named, the rows are the lanes'.
- **Row 98's take was made before its seam walk was read.** It cost 27
  minutes of the lane and 1.59 GiB, and it confirms the walk.
- **`0/2007` was not identified.**
- **The blind list's two open rows** were not scanned.
- **Seven parked findings were not read** past their journals' words.

## The gate

`gate-pass-1201.log`, whole, on the pass's commit; its exit line is the
handover's.

## The tracks' paragraph

Moved here from `docs/TRACKS.md` by the pass of 2026-12-05.

**At the pass of 2026-12-01** (entry 168): **checksum** — parity 69 of 72: the eighth battery came 3 of 8 whole as found, 42 of 96
lines and 72 % by reach, where the fifth, sixth and seventh each came 1 of 8, and reads 5 of 8 (rows 138 and 38 whole, items 4919, 4921);
seven row landings bought 6,277 states; the Mesa game, 24,000 frames, came whole in two builds and is counted (items 4905 to 4916), and
the draws battery's ninth reads 24000 of 24,000 with it, spent; the packets' lines whole, 1,053 of 1,053 (item 4907); rows 78, 58 and 98
keep the three rules seats, each on a leaf the pass printed (items 4922, 4924, 4925), and the ninth is declared as the eighth behind them
with a measure of which order kinds take effect (item 4923); what the headline is after it is Ramon's, asked with the pass's
recommendation, parity until a battery reads six of eight as found; **orders** — the files whole on state, 27 of 27 (item 4906);
**renderer** — a group's panel, the Camp's boxes off, the spell cell and the figure line (items 4903 to 4913); the pass drew six buildings
more: the Library lays thirty plain boxes across the HUD, and the client's seat takes its page, its photograph first (item 4926); **the
loop** — a booking gate's scope is the commit the last green gate ran on (`--scope last`), after a tranche whose seventeen booking gates
each ran every timed test.
