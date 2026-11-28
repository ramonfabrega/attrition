# The pass of 2026-11-28: a reading that names a term on disk seats its item first, a read is listed at every site, and twenty ratified rows stand on a ledger

*2026-11-28, from 12:10 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `2cc16a155`
after twenty-three first-parent merges off the pass of 2026-11-27,
second (items 4776, 4778, 4779, 4780, 4777, 4782, 4781, 4775, 4784,
4783, 4785, 4616, 4786, 4571, 4757, 4788, 4615, 4790, 4787, 4791,
4789, 4756 and 4793), gated whole (`gate-backstop-1128.log`), with no
lane out. The charter was the handoff's `For the pass`. Decisions in
entry 162. The pass spawned one fork, on its own model, for the
ratification's reading, and took no capture. The pass before it is
`2026-11-27-fable-pass-leaves.md`.*

## For Ramon

- **The headline is 57 of 63, from 53.** Four games came whole in
  twenty row landings and the fifth battery is closed. The six open
  games stand 30,267 states short, from 46,158.
- **Your readings bought most of it.** The four landings that built a
  term readings-1128 had named from disk bought 11,754 of the 15,891
  states, about 2,900 each. The other sixteen bought about 260 each.
  Every term it named and a lane built moved its game as predicted.
- **I would make that reader standing**: one more Opus worker that
  reads the waiting games while the seats build. It needs no gate and
  no game. The roster is yours, so I have not added it. Its fourth
  term, the sample's one-token fix, waited the whole tranche; it has a
  seat now.
- **One game cost 39 USD for 27 states.** Row 93's five landings fixed
  the same mistake at four places, one place a landing. Its item now
  lists every place first and builds them together.
- **The nine second readings are ratified.** Twenty real differences
  from the original stand open and unbuilt; no game on disk is known
  to reach one. They are listed in
  `docs/audit/2026-11-28-readings-1128.md`. None was overturned.
- **The client's seat** takes the recording from the install alone,
  then a whole game walked on each map. Today a recording borrows its
  header from an old file, and no start is walked past 600 frames.
  The stills: `https://cdn.ramonfabrega.com/attrition/pass-1128/`.
- **The machine is the limit, not the seats.** A lane worked 15
  minutes of its 93 and waited the rest, mostly on its own gate. A
  fifth building seat would add waiting.
- **Yours to do:** 23 finished lane rows stand idle; the classifier
  refused me their reap. 88 merged lane branches stand on origin. The
  two `codex/*` branches that must not be merged still make every
  brief carry a waiver.
- **The week** read 2 % at 12:13 −05:00, six hours after its reset.
  The tranche cost 161.29 USD at list, the driver's 15.95 of it.

## What was measured

| what | measured |
|---|---|
| the backstop's gate (`gate-backstop-1128.log`) | `gate exit 0` on `2cc16a155`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 23 landings since the last pass (backstop 20) · context 342 k` |
| the merges (`git log --first-parent --merges 660cf319c..`) | 23, 01:50 to 11:40 −05:00 |
| the lanes (`tables-1128-tranche.txt`) | 23 sessions over 23 items, 144.35 USD, 6.28 a landing; a session's clock 93.3 minutes, 15.5 working and 77.8 waiting, 40.7 on its own gate and 21.6 on a suite run; peaks 151 to 329 k, one past 300 (4784); the twenty row sessions 132.59 USD, the client's three 11.76; 1 capture section; the driver's own 15.95 (`lore loop commander --since`) |
| the gates (`tables-1128-gates.txt`) | 14 before the backstop's, 507.7 minutes, all scoped, thirteen widened; one red, `gate-4785`, two minutes; admission 38,673.9 s summed, longest 1,280.9 s; nine ended with the load past 16 |
| what a seat bought (the booking commits' figures) | twenty landings on a held-out row, 15,891 states before a first parting: rows 108 and 13 8,906 on one landing; row 48 2,701 (2,477, 224); row 43 1,660; row 83 1,303 (959, 339, 5); row 133 606 (0, 309, 297, 0, 0); row 53 371 (236, 135); row 88 317; row 93 27 (0, 0, 5, 2, 20). None on a row the landing's item did not name |
| the reading's four landings (4616, 4615, 4757, 4789) | 11,754 states, 19.87 USD; the other sixteen 4,137 states, 112.72 USD |
| the six games not whole (`score_recording` at `2cc16a155`, `pass-1128/score-*.txt`) | every first parting equals its pin: row 93 ammo 4839, row 88 world 4885, row 133 units and groups 5189, row 53 leaders 5646, row 48 units and groups 8641, the sample units and leaders 15666 |
| the states short of whole | 30,267 over the six: row 93 7,162, row 88 7,116, row 53 6,355, the sample 5,378, row 48 3,360, row 133 896 (its game ends on 6084) |
| the leaves printed (`print_ranges`, `pass-1128/print-*.txt`) | row 88, 4884..4885: 1 range, world range 3624, the mask, bytes 52216 to 52222 by twos, 0x00 against 0x10. Row 53, 5645..5646: 1 range, leaders record 2, flags byte 1, 0x47 against 0x07. Row 48, 8640..8641: 18,696 units ranges against 18,899; groups 128, 130, 132 and 135, `ox`, `oy` 17095, 7350 against 17856, 8832. Row 93, 4838..4839: 6 ranges, ammo 577 against 580, record 5 `owner` 2 against 1, `o` 55 against 107, `ox` 106 against 96 |
| the drift (`held_out_games_score_as_pinned --nocapture`, 348 s, seven tests green) | no line |
| the seam table (`held_seams`, feature `seam-count`, seven tests, 262 s, 56 walks; `tools/seam_table.py`) | five green and two red on the fallback's pin, re-pinned (none on the sixth, row 48's four on the seventh); `merchant_fire_proj` on row 48 first on 8434, 207 before its parting, seven entries, no whole row; the fallback on row 48 from 9633; `attack_action_no_target` on row 88 from 10703 |
| the ratification (`docs/audit/2026-11-28-readings-1128.md`) | 27 rows: 20 ratified, code-changing, open; 2 built in the tranche; 1 settled; 2 with reach unscanned; 1 a document's line; 0 overturned. The fork: 104 requests, all `claude-fable-5-2`, 235 k tokens, six minutes |
| the disk (`df -g ~`) | 74 GB at 12:15; 75 after the compressor; the debug profile's clean removed nothing |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing` |
| the stills at the tip | `the_minimap_frame_on_run1814b` against run1814b's photograph; `client --lobby --headless --still` on frames 0, 3294 and 12000 with `--logs` empty, the directory still empty after |
| the suite re-timed (`suite_timings.py --stale-only`) | 12 tests timed: 2,799 tests, 7,120 s one at a time |
| the rubric (`rubric.py --record`) | every figure the pass before's: ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302 |
| the week (`lore limits`) | 2 % at 12:13 −05:00; Fable's 0 |
| the rows and trees left | the old driver row reaped by `handover.py reap b55bc5e2`; 23 lane rows and their trees stand, their reap refused; 115 branches on origin, 88 of them merged lanes' |

## Rulings

- **An item whose term a reading named on disk seats ahead of the
  order** (entry 162 §2): 4716 takes the chain's seat.
- **A read named at one site is listed at every site first** (§3):
  4797 opens on the lister.
- **The ratified rows stand on a ledger and are no items** (§4); two
  are written into the items of the games whose leaves may name them.
- **A fork of the pass's row may carry a ratification's reading**
  (§4).
- **Row 48's seam is in reach and its item is seated** (§6).
- **Four seats** (§2, §3, §6, §8): the chain's on 4716, parity seats
  on 4794 and 4797, the client's on 4798 and then 4799; the unseated
  in the guard's order, 4796, 4792, 4795.
- **Twenty parked findings** (§7): four in items, sixteen stay.

## What the pass looked at

The test's still at run1814b's camera, frame 3294, beside the
photograph (`pass-1128/pair/`, uploaded). The two read as one frame:
the ground, the city, the Farm, the groves, the mountain, the bar
across the top, the minimap's window, the red title `Small City --
Napata`, the tally at the right. The differences are the three of two
passes ago. Theirs has the name plate `Napata` under the city and this
still, drawn without names, has not. Theirs has a crow left of the
Farm. The capital's outline is a bright orange in ours and a dull one
in theirs. The figures are a tick apart, as before.

Then the binary's own still from the install alone, the logs
directory empty, the harness's lobby, on frames 0, 3294 and 12000
(`pass-1128/look/`, uploaded). No photograph stands beside these. On
frame 0 the capital, the Farm with three Citizens on green plots, the
groves, the mountain and the lake's edge are drawn, with the plate
`Napata`. On 12000 the Farm is ripe and the city is otherwise as on
frame 0: the harness's person gives no order. The still carries a
debug line at the top left and no HUD; the window composes the HUD
and `--still` does not, so this is not what a person sees.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4716 the sample's decoy | rules, whole; the chain's | `Parity:`, units 15666 | the reading's one token | two landings move neither word |
| 4794 seventh, row 48 | rules, whole; a parity seat's | row 48's column from 8641 | the Merchant's arm, then the leaf | two landings running move no column |
| 4797 sixth, row 93 | rules, whole; a parity seat's | row 93's column from 4839 | the lister of the cache's reads | two landings running move no column |
| 4798 the recording from the install alone | start, scoped; the client's | a clause of `Lobby:` and one take | the header's fields, each marked | a field is neither constant nor the lobby's |
| 4799 a whole game on each map | start, scoped; behind 4798 | a clause of `Lobby:`, K of 15 | one walk timed | the count is pinned |
| 4796, 4792, 4795 rows 88, 133 and 53 | rules, whole; unseated | each row's column | the leaf on run1846, a packet on run1853, the leaf on run1847 | two landings running move no column |

## Built

- `crates/rondata/src/diff/held_seams.rs`: the fallback's pins.
- `docs/audit/2026-11-28-readings-1128.md`: the second readings'
  ledger.
- The paperwork: entry 162 and its index row, this record, the
  queue's handoff, lanes line and eight items, two clauses of
  `docs/LOOP.md`, the tracks' paragraph, the journal's entry, the
  audit README's pointer, the suite's timings, the rubric's row.

## Not done, and said

- **The twenty ratified rows are unbuilt**, and which capture enters
  each is unknown for sixteen of them.
- **The two markers of the selection split** are ratified as readings;
  whether any recorded game reaches them asks a scan of the corpus
  that was not run.
- **The reading's cost is not in the tranche's tables**; it ran in
  Ramon's session.
- **The lane's wait** was measured and not changed.
- **The blind list's row** was not scanned again.
- **No still shows the window's own frame** from the install alone.
- **The lane rows** stand, their reap refused.

## The gate

`gate-pass-1128.log`, whole, on the pass's commit; its exit line is
the handover's.
