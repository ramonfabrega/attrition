# The pass of 2026-11-28, second: the seats go to the games nearest whole, a lister lists the crate, and the pass strikes the ledger

*2026-11-28, from 21:43 −05:00, the `steer` row on Fable 5.2, the
backstop's opener. `commander` (Opus 5.5) handed over at `6d5bab4b3`
after twenty-one first-parent merges off the pass of 2026-11-28
(items 4798, 4716, 4794, 4799, 4801, 4797, 4804, 4802, 4800, 4803,
4805, 4806, 4807, 4808, 4809, 4810, 4811, 4814, 4812 and 4815), gated
whole (`gate-drain-1128b.log`), with no lane out. The charter was the
handoff's `For the pass`. Decisions in entry 163. The pass spawned no
fork and no reader, and took no capture. The pass before it is
`2026-11-28-fable-pass-readings.md`.*

## For Ramon

- **The headline did not move: 57 of 63.** Fifteen landings on the six
  open games bought 7,128 states and no game. The six stand 23,139
  states short, from 30,267.
- **The cause was the order of the seats, and the passes wrote it.** A
  free seat went to the game that goes wrong earliest, which is the
  game with the most left. Two games sat all day; three never did. One
  of the three stands 484 states from its end and was listed last.
- **I changed the order: the game nearest its end sits first.** Rows
  48 and 133 have the two parity seats, 484 and 896 states short. The
  next pass scores this by games whole and says so if it bought none.
- **Row 48's next fix is named.** One unit fires nine rounds from a
  piece with no launch row, and the first is the state the game parts
  on. The item opens on it.
- **My own item cost row 93 a landing.** I told its lister three
  directories; the same mistake stood in a fourth. Sixteen more places
  are unread. A lister now covers the whole crate.
- **The reader I recommended last pass did not run this tranche**, and
  states a landing fell from 795 to 475. I would still add it: one
  Opus worker reading the waiting games. The roster is yours.
- **The client's seat** builds the recording's rules from the install:
  544,962 of 1,024,660 bytes, four classes left. A whole game now walks
  from the page on all 15 maps. I drew no stills this pass.
- **Yours to do:** 108 merged lane branches stand on origin. The two
  `codex/*` branches still make every brief carry a waiver.
- **The week** read 8 % at 21:45 −05:00, eleven hours after its reset;
  Fable's 3 %. The tranche cost 134.46 USD at list, 6.14 a landing.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1128b.log`) | `gate exit 0` on `6d5bab4b3`, HEAD = origin/main = origin/worktree-replan-pdb; `Driver: 21 landings since the last pass (backstop 20) · context 309 k` |
| the merges (`git log --first-parent --merges 7ee168afa..`) | 21 over 20 items (4812 twice), 13:51 to 21:11 −05:00 |
| the lanes (`pass-1128b/tranche.txt`) | 20 sessions, 122.74 USD, 6.14 a landing; a session's clock 70.9 minutes, 15.5 working and 55.4 waiting, 33.8 on its own gate and 11.3 on a suite run; peaks 147 to 343 k, one past 300 (4815); the fifteen row sessions 97.20 USD, the client's five 25.54; 1 capture section (run1854); the driver's own 11.72 (`lore loop commander --since`) |
| the gates (`pass-1128b/gates.txt`) | 11 before the drain's, 306.9 minutes, all scoped and widened, none red; admission 24,694.9 s summed, longest 875.7 s; two ended with the load past 16 |
| what a seat bought (the booking commits' figures) | fifteen landings, 7,128 states before a first parting: row 93 3,049 (0, 1,219, 593, 792, 445); row 48 2,876 (1,205, 553, 39, 0, 1,079); row 53 686 and row 88 5, both on the sample's landings; the sample 512 (284, 3, 15, 209, 1); row 133 none, never seated |
| the six games not whole (`score_recording` at `6d5bab4b3`, `pass-1128b/score-*.txt`) | every first parting equals its pin: row 88 ammo 4890, row 133 units and groups 5189, row 53 units and groups 6332, row 93 leaders 7888, row 48 ammo 11517, the sample units and leaders 16178 |
| the states short of whole | 23,139 over the six: row 88 7,111, row 53 5,669, the sample 4,866, row 93 4,113, row 133 896 (its game ends on 6084), row 48 484 |
| the leaves printed (`print_ranges`, `pass-1128b/print-*.txt`) | row 93, 7886..7888: 1 range, leaders record 1, flags byte 3, 0x00 against 0x02. Row 88, 4888..4890: 1 range, ammo range 31, record 10, land (36925, 21636) against (37120, 21911), `total_time` 34 against 31. Row 53, 6330..6332: 46 ranges, units 14,437 against 14,456, groups 730 against 736; records 120, 168 and 169 in group 146 against 131. Row 48, 11515..11517: 1 range, ammo range 1, record 0, `launch_x`, `launch_y` (10584, 16392) against (10574, 16306), `sz` 516 against 680 |
| the drift (`held_out_games_score_as_pinned --nocapture`, 261 s, seven tests green, 56 rows) | no line |
| the seam table (`held_seams`, feature `seam-count`, seven tests, 259 s, 56 walks; `tools/seam_table.py`) | six green and one red on the fallback's pin, re-pinned (48, 9); `launch::fallback` on row 48 first on 11517, its first parting, nine entries, no whole row; `dead_zone_projection` on row 88 once, on 11660 |
| the bay probe (`pass-1128b/bay-probe.patch` through `score_recording` on row 48; exit 1, the scorer's; 9 lines) | `2/289`, type 12, on ticks 11516, 11554, 11600, 11634, 11678, 11718, 11774, 11809 and 11850; piece 6348, anim 12 start 9 (2), anim 11 start 12 (3), anim 13 start 15 (4), node 0 |
| the seats' guard, seen red (`pass-1128b/guard-order-1.log`) | four slips on the queue as found: items 4792, 4819, 4817 and 4820 each before item 4813 |
| the ledger (`docs/audit/2026-11-28-readings-1128.md`) | 19 open of 20: the mandatory half built by item 4797 (`5dbf007a8`); the other nineteen grepped at their sites and standing |
| the disk (`df -g ~`) | 70 GB at 21:44; 71 after the compressor; 75 after the debug profile's clean (10,973 files, 6.0 GiB) |
| the archives (`archive_compress.py`, one tree at a time, its output outside the trees) | `scan: 0 damaged, 0 standing` |
| the suite re-timed (`suite_timings.py --stale-only`) | 10 tests timed: 2,809 tests, 7,151 s one at a time |
| the rubric (`rubric.py --record`) | every figure the pass before's: ported 739, open 570, lockstep bytes 78.1 %, unit types seen 296 of 302 |
| the week (`lore limits`) | 8 % at 21:45 −05:00; Fable's 3 |
| the rows and trees | the old driver row reaped by `handover.py reap a2f5a07e`; no lane row and no builder tree stood; 136 branches on origin, 108 of them merged lanes' |

## Rulings

- **The seats go by the fewest states short of the end** (entry 163
  §2), a game one line from whole still first; the guard reads it off
  the pins.
- **A lister is over the crate** (§3), never the directories its item
  names.
- **Row 93's item opens on a lister of the dirty flag's writers**
  (§3); rows 93 and 88 part on that one bit and share no seat.
- **Row 48's item opens on piece 6348's three launch rows** (§4), an
  instrument's term.
- **The pass strikes a ledger's built rows** (§5).
- **Four seats** (§2, §8): the chain's on 4818, parity seats on 4820
  and 4792, the client's on 4816; the unseated in the guard's order,
  4817, 4819, 4813.
- **Fourteen parked findings** (§7): one in an item, one a row of the
  brief's frame, twelve stay.

## The queue's items

| item | kind, mark | the score | first act | it stops and says so when |
|---|---|---|---|---|
| 4818 the sample's supply mark | rules, whole; the chain's | `Parity:`, units and leaders 16178 | the mark's writer and state, both sides | two landings move neither word |
| 4820 seventh, row 48 | rules, whole; a parity seat's | row 48's column from 11517 | piece 6348's three launch rows | two landings running move no column |
| 4792 sixth, row 133 | rules, whole; a parity seat's | row 133's column from 5189 | run1853, a packet at 5181, then the build | a third landing with no build |
| 4816 the techs from the install | start, scoped; the client's | `rules bytes from the install` | the techs' writers outside `TechType::init` | a field's bytes cannot be named |
| 4817, 4819, 4813 rows 93, 53 and 88 | rules, whole; unseated | each row's column | the bit's writers listed; what formed group 131; the draws on 4889 | two landings running move no column |

## Built

- `crates/rondata/src/diff/held_out.rs`: the seats' order by states
  short, its unit test and its red case.
- `crates/rondata/src/diff/held_seams.rs`: the fallback's pin.
- `tools/brief/frame.md`: the packet row from item 4815, inside the
  section's ceiling.
- The paperwork: entry 163 and its index row, this record, the queue's
  handoff, lanes line and seven items, three clauses of `docs/LOOP.md`,
  the tracks' paragraph, the journal's entry, the audit README's
  pointer, the ledger's struck row, the suite's timings, the rubric's
  row.

## Not done, and said

- **No still was drawn and no pair uploaded.** The client's seat is on
  a recording's bytes; the window's own frame is still unseen by a
  pass.
- **The sixteen unlisted reads of the attack cache are unread**
  (parked 4797a); they ride row 93's item on a condition.
- **The dirty flag's writers are not listed**; the count in the export
  was a grep's, three by name.
- **Whether row 88's flag on 4920 is its ammo parting's echo** was not
  read.
- **The lane's wait** was measured and not changed.
- **The blind list's row** was not scanned again.
- **The nineteen ratified rows are unbuilt**, and which capture enters
  each is unknown for most.

## The gate

`gate-pass-1128b.log`, whole, on the pass's commit; its exit line is
the handover's.
