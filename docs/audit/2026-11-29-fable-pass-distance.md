# The pass of 2026-11-29: a first parting is not a game's distance, three rows take three seats, and the window is not the frame the rows score

*2026-11-29, from 08:20 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `968484fde`
after twenty-three first-parent merges off the pass of 2026-11-28,
second (items 4816, 4818, 4792, 4820, 4821, 4825, 4822, 4817, 4824,
4826, 4827, 4819, 4829, 4830, 4831, 4832, 4833, 4834, 4835, 4828,
4837, 4838 and 4836), gated whole (`gate-drain-1129.log`), with no
lane out. The charter was the handoff's `For the pass`. Decisions in
entry 164. The pass spawned no fork and no reader, and took no
capture. The pass before it is `2026-11-28-fable-pass-seats.md`.*

## For Ramon

- **The headline moved: 58 of 63.** Row 48 came whole in two landings,
  on the order the last pass set. Twenty-three landings in nine and a
  half hours cost 141.15 USD at list, 6.14 a landing.
- **The open games are closer than the count said.** Three of the five
  disagree with the original on about a thousand states each: 896,
  1,244 and 1,317. Two of them were being measured from one stray
  value thousands of states early.
- **I gave those three games three seats and took the 2017 sample off
  its seat for this tranche.** It bought 184 states a landing and
  stands 3,700 from whole. It takes the first seat a game frees. The
  next pass scores this by games whole and puts the sample back if
  none came.
- **I looked at what a person sees, and the renderer's scores do not
  describe it.** The window has debug text over the top bar, the old
  text buttons over the art, and no fog unless asked. The scored
  picture is one only a test draws. The client's seat now works on the
  window itself. The pictures:
  `https://cdn.ramonfabrega.com/attrition/pass-1129/look/`.
- **The disk fell under 30 GB twice.** A merged lane's build output
  now goes before each gate instead of after the lane is removed. The
  base is still thin: 70 GB free with four lanes building in it. The
  trees I measured come to about 230 GiB of the 926 GB volume, 143 of
  that the two archives; the rest of the volume is yours to look at.
- **Three of seventeen game landings built nothing**: each read its
  problem, named it and stopped, as the rule has it. 16.81 USD. I
  changed nothing there.
- **Yours to do:** 131 merged lane branches stand on origin. The two
  `codex/*` branches still make every brief carry a waiver.
- **The week** read 13 % at 08:19 −05:00, twenty-six hours after its
  reset; Fable's 5 %.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1129.log`) | `gate exit 0` on `968484fde`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 23 landings since the last pass (backstop 20) · context 328 k` |
| the merges (`git log --first-parent --merges 3a676ad3a..`) | 23 over 23 items, 23:22 to 07:43 −05:00 |
| the lanes (`pass-1129/tranche.txt`) | 24 sessions, 141.15 USD, 6.14 a landing; a session's clock 65.2 minutes, 16.6 working and 48.6 waiting, 30.0 on its own gate and 10.9 on a suite run; one past 300 k (4836 at 312); the eighteen row sessions 113.14 USD, the client's six 28.01; 3 capture sections (run1853, run1855, run1855b); the driver's own 14.82 (`lore loop commander --since`) |
| the gates (`pass-1129/gates.txt`) | 10 before the drain's, all scoped and widened, none red; 330.6 minutes with the drain's; admission 24,420.9 s summed, longest 1,041.6 s; four ended with the load past 16 |
| what a seat bought (the booking commits' figures) | seventeen landings, 3,759 states before a first parting: row 93 1,690 (292, 252, 56, 747, and 343 at a merge); the sample 1,103 (156, 292, 447, 119, 45, 44); row 48 484 and whole (107, 377); row 53 419 (0, 66, 353); row 88 63, on the sample's 4822; row 133 none |
| the five games not whole (`score_recording` at `968484fde`, `pass-1129/score-*.txt`) | every first parting equals its pin: row 133 units and groups 5189, row 53 units 6751, row 93 deaths 9578, row 88 units, builds, guys and world 4953, the sample ammo 17281 |
| the states short by first parting | 19,380 over the five, from 23,139: row 88 7,048, row 53 5,250, the sample 3,763, row 93 2,423, row 133 896 |
| the states each game's worst line disagrees on (the same files) | 14,239: row 133 896 (units 5,189 of 6,085), row 53 1,244 (units 10,757 of 12,001), row 93 1,317 (deaths 10,684 of 12,001), the sample 3,734 (ammo 17,311 of 21,045), row 88 7,048 (units 4,953 of 12,001) |
| where each parts for good | row 133 5189; row 53 10758 (guys; groups 10759, leaders and world 10761); row 93 10819 (units, guys, world); the sample 17342 (units); row 88 4953. Items and goods are whole on rows 53 and 93, items on the sample |
| the leaves printed (`print_ranges`, `pass-1129/print-*.txt`) | row 93, 9576..9578: 1 range, deaths range 1, record 0, byte 4 of `first_frame..unit_crew` (`cur_anim` by `DeathObjData`), 0x11 against 0x13. Row 53, 6749..6751: 1 range, units range 4113, record 132, `order.flags` 12 against 8; who 1, unit slot 758, type 91, at (6744, 13224). The sample, 17279..17281: 1 range, ammo range 7, record 3, `launch_x`, `launch_y` (14376, 39480) against (14363, 39450), `sz` 323 against 414. Row 88, 4951..4953: 180 ranges, the units line 11,793 ranges against 11,803 |
| the drift (`held_out_games_score_as_pinned --nocapture`, 272 s, seven tests green, 56 rows) | no line |
| the seam table (`held_seams`, feature `seam-count`, seven tests, 293 s, 56 walks, four open; `tools/seam_table.py`) | six green and one red on the fallback's pin, re-pinned (88, 2); `launch::fallback` on row 88 first on 10667, 5,714 past its parting, two entries, no whole row; nothing in reach |
| the look (`pass-1129/look/`, uploaded) | `client --lobby --headless --select 2000 --still` on frames 0 and 3294, and on 3294 with `--fog`, `--logs` empty and empty after; `--page-still`; beside run1814b's photograph and the last pass's copy of the rows' still |
| the ledger (`docs/audit/2026-11-28-readings-1128.md`) | 19 open of 20, none built in the tranche: one cited file changed (`units/garrison.rs`, +18 lines in `board`'s scholar seating); each row's site read on the tip and standing |
| the lanes step (`tools/explore/test_disk.py`, 24 tests) | green; red under three mutations: `att-` to `agent-` (4 of the 4 new tests), the dirt test out (1), the first-parent test out (3) |
| the disk (`df -g ~`) | 62 GB at 08:22; 64 after the compressor; 70 after the debug profile's clean (31,257 files, 12.1 GiB) |
| the trees (`du -sg`) | `~/ron-golden` 99 GiB, `~/ron-data` 44, the temp directory 24 (426 `attrition-*` entries), `~/.codex/worktrees` 19 and its tree under `/private/tmp` 6, `~/Library/Caches/attrition` 18 (the emulator's cache 14), the gate tree's `target` 12, this tree's 9 |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing` |
| the suite re-timed (`suite_timings.py --stale-only`) | 7 tests timed: 2,816 tests, 7,184 s one at a time |
| the rubric (`rubric.py --record`) | every figure the pass before's: ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302 |
| the week (`lore limits`) | 13 % at 08:19 −05:00; Fable's 5 |
| the rows and trees | the old driver row reaped by `handover.py reap 180ae6ec`; no lane row and no builder tree stood; 158 branches on origin, 131 of them merged lanes' |

## Rulings

- **The order stands, scored** (entry 164 §1): one of its two rows
  came whole, in two landings.
- **A pass reads each open game's lines beside its first parting**
  (§2); the guard's measure is unchanged.
- **Three rows take three seats** (§2): parity seats on 4823 and 4843,
  the chain's on 4842. The sample waits for the first seat a row
  frees, row 88 for the next.
- **Row 133 is reseated on its packet** (§2), and a fourth landing
  with no build ends the row until a pass reads a packet on it.
- **The client's seat takes the window's own frame** (§3), item 4844;
  a pass that names the client's word draws the binary's still with a
  selection.
- **A merged lane's `target/` goes before the gate** (§6).
- **Two parked findings stay in their journals** (§8); one note to the
  loop went into `docs/EMULATOR.md`.

## What the pass looked at

The binary's still at the harness lobby's opening camera, frame 3294,
the capital selected, from the install alone. The world is the
photograph's: the capital, the Farm, the groves, the mountain, the
lake's edge, the plate `Napata`. The bar along the bottom is the
original's art, with the clock, the red title `Small City -- Napata`,
the panel's figures and the tally at the right.

Over that: three lines of debug text at the top left, and a line of
resources in the same face across the whole top edge, covering the
resource boxes, the nation's plate and the population. Three text
boxes across the bottom left, `C CITIZEN`, `A THE ART OF WAR`,
`S SLINGERS`, and one reading `CITIZEN 200/1200`, over the art's grid
of icons. Eight text boxes at the right, `DISBAND`, `STANCE`,
`INFINITE`, `RENAME` and four `GATHER` orders, on a panel the
photograph shows empty. The ground is lit to the screen's edge; with
`--fog` it darkens past sight as the photograph's does. The minimap's
window shows grass, because `--still` builds no minimap; the window
builds one, and the pass did not open a window.

The lobby's page is forty-two rows of text on black: the options, two
seats, and a line of instructions.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4823 sixth, row 133 | rules, whole; a parity seat's | row 133's column from 5189 | run1856, a packet at 5188, both armies' fields, then the build | a fourth landing with no build |
| 4843 sixth, row 93 | rules, whole; a parity seat's | row 93's column from 9578 | the death on 9578 and its anim's chooser | two landings running move no column |
| 4842 sixth, row 53 | rules, whole; the chain's | row 53's column from 6751 | record 132's order on 6750 and 6751, flag 4's writer | two landings running move no column |
| 4844 the window's own frame | render, scoped; the client's | a new row on run1814b's photograph | a row through `build` with the HUD's input | an order has no cell in the art |
| 4841 the sample | rules, whole; unseated, the first seat freed | `Parity:`, ammo 17281 | the round's shooter and its bay row | two landings move neither word |
| 4839 seventh, row 88 | rules, whole; unseated | row 88's column from 4953 | a packet at 4950, object 2032 | two landings running move no column |

## Built

- `tools/disk.py`: the lanes step; `tools/gate_run.sh` runs it before
  the gate; `tools/explore/test_disk.py`, four tests and two amended.
- `crates/rondata/src/diff/held_seams.rs`: the fallback's pin.
- The paperwork: entry 164 and its index row, this record, the queue's
  handoff, lanes line and six items, four clauses of `docs/LOOP.md`,
  the tracks' paragraph, the journal's entry, a paragraph of
  `docs/EMULATOR.md`, the ledger's count, the suite's timings, the
  rubric's row.

## Not done, and said

- **The pass opened no window.** The still shares the window's draw
  but not its minimap, so the window's minimap is unseen.
- **Each row's "parts for good" is read off the lines' counts**, not
  off a print of every state: a line that agrees on N states and first
  parts on F is taken to part for good where the count says, and a
  second stray leaf between would move that by its length.
- **Which landing moved row 93 from 9235 to 9578** is not named.
- **The three first acts that built nothing** were measured and not
  changed.
- **The temp directory's 24 GiB** was not broken down; a `du` over it
  ran ten minutes beside the rubric and was stopped.
- **The blind list's row** was not scanned again.
- **The nineteen ratified rows are unbuilt.**
- **No packet was taken by the pass** for rows 133 and 88; each item
  opens on its own.

## The gate

`gate-pass-1129.log`, whole, on the pass's commit; its exit line is
the handover's.
