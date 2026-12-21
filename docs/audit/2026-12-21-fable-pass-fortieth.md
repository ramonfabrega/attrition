# The pass of 2026-12-21, second: six games ours never ends, a display that slept, and three client rows down again

*2026-12-21 from 13:00 −05:00, the `steer` row (af15ec67) on Fable 5.2.
`commander` (Opus 5.5, row ee81f277) handed over at `96e087954` after
fifteen landings, drained whole (`gate-drain-1230-2.log`), no lane out.
The charter was the handoff's five rows, the host first. Decisions in
entry 206. It spawned nine Opus 5.5 agents (four builders, four readers,
a scout) and one fork of its own row, and took eight games. `pass-1230/`
below is `~/Library/Caches/attrition/pass-1230/`, outside both archives.
The pass before it is `2026-12-21-fable-pass-thirty-ninth.md`.*

## For Ramon

- **Ours cannot end six of the eight games the new battery plays.** The
  original ends each on its own condition; ours has no code for the
  score goal, the time limit, musical chairs or the income, and plays
  on. The headline's checksum count cannot see this (it stops where the
  original stops), so it reads 296 of 296. The count that sees it is
  145 of 151. I would put both in the headline; the lines are yours.
- **The host's outage is fixed at its source** (item 5483): one run of
  the client's tests made 1,092,302 processes and now makes 5,155.
  Every gate prints the creation rate and how much of the per-boot
  counter is spent.
- **The game will not start while the display sleeps.** Since the
  restart nothing kept the display on, and the first two captures
  stalled for twenty minutes each. Captures now wake and hold it.
- **Three client rows came back down** (F09 a fourth time, F41, F42).
  A lane's booking no longer moves a row up; a pass does, after a
  reader. Client fidelity reads 6, 10, 10, 13, 3.
- **Yours to decide**: the original's B key (entry 387) takes the key
  ours uses for the Barracks. Item 5491 leaves it out until you say.
- **The disk** reads 226.9 GiB against 220 with five builder trees
  standing; they go at the gate, and this tree's debug profile after it.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1230/ , each
  the last pass's to the byte: nothing this tranche changed is drawn.
- **The tranche**: fifteen landings in 8.6 hours, 76.58 USD at list,
  5.11 a landing. The week read 37 % and Fable's own 23 at 13:54 −05:00.

## What was measured

| what | measured |
|---|---|
| the row (`handover.py reap ee81f277`) | the commander's row stopped and forgotten, its watcher stopped |
| the lanes (`gates/tranche-1230-landings.txt`) | 15 sessions, 76.58 USD, 5.11 a landing; 65.9 minutes on the clock a session, 11.2 working, 54.7 waiting (gate 40.1); no session past the clear threshold; no capture |
| the gates (`gates/tranche-1230-gates.txt`) | 13 booking gates, 246.1 minutes, 4 red: the fan-out's admission race, a run named and not filed, the census's layout left behind its pin, and the host's outage |
| the acts (`pass-1230/acts.log`) | 13:02 to 13:33: 0 damaged, 0 standing; held score 183 tests, nothing moved; the draws battery as pinned; 3,335 tests re-timed, 6,842 s. The seam walk's one red read run2841's stalled directory; the thirty-sixth's walk ran green after the pins (`pins-2.log`) |
| the host's counter (`tools/host_creations.py 5`) | 64 pid-versions a second at rest, 4,539,384 of 2,147,483,648 spent since the restart |
| item 5483 (`gates/item-5483/`) | one release run of the client's 544 tests: 1,092,302 creations before (6,525 a second), 5,155 after (36 a second, the host's own 27 among them); 157 s and 143 s |
| the takes (`chain-a2.log`, `chain-a3.log`, `chain-b3.log`, `docs/RUNS.md` run2841 to run2848) | eight of eight, each exit 0, closed by the original on 5,316; 13,500; 13,500; 1,800; 1,800; 20,453; 17,052; 8,481 |
| the stall (`chain-a.log`, `chain-b.log`) | both 13:05 launches stalled before frame 0 twice, 600 s each; the display off since 11:50:52. A third launch sat 170 s on the same log line, the display was woken at 13:31:08, and the game ran 5,317 frames and exited by 13:31:58 |
| the scores (`score-36.log`) | every row agrees on all twelve lines to its close |
| the game's end (`pins-1.log`) | `GAME_END` 145 of 151: ours over on its tick on rows 2005 (the wonder arm, slots 5 and 7 the winners) and 2006 (the human defeated), and never over on rows 2000 to 2004 and 2007 |
| the twins (`tools/twins.py`) | 290 takes, 285 distinct; run2847 equals run2582 on all 17,053 frames |
| the readers (`gates/pass-1230-reader-{a,b,c,d}.md`) | 7 findings that block a booked state or a declared row, 18 fix-afters, 2 unsettled, 22 notes |
| the fork (`gates/pass-1230-ratify.md`) | 19 rows RATIFIED at the address, 2 REFUTED, 1 still unsettled, 1 not read |
| the ledger (`tools/ledger.py --count`) | 1 at the start; 19 after the strike of the Space row and A-16's nineteen |
| the rubric (`docs/audit/rubric.tsv`) | ported 747 → 748, open 562 → 561 |
| the inventory (`inventory.txt`) | exit 1: the project 226.9 GiB of 220 with the builders' trees; the archives 129.5 of 140; 147.9 GB free against a floor of 100 |
| the look (`look/look.log`) | 13 stills, each the last pass's to the byte; uploaded by hand, `share` being off the script's path since the restart |
| the windows (`lore limits`) | the week 34 % and Fable's 20 at 13:06; 37 and 23 at 13:54 |
| the pass's first gate (`gates/gate-pass-1230.log`) | red on one pin the pass had not moved, the batteries' games whole as found by start age, (81, 113) → (89, 121); 8 of 9 steps, 27.1 minutes; `Host creations: 90,931 over 1,623 s, 56/s`, the first real gate to print the line |
| the pass's gate (`gates/gate-pass-1230-2.log`) | whole, with `--require-fixtures`, on the commit that holds this line; its verdict is the log's last line, and the handover's push refuses a red |

## The readers

Four Opus 5.5 readers by crate, reading only, and a fork of the pass's
row on Fable 5.2 that read every blocking row again at the address.

- **A, the sim** (5469, 5478, 5479, 5481): the three ledger landings
  match at every site. Two rows on item 5469's field, both ratified.
- **B, the harness and the tools** (5461, 5473, 5476, the pins): every
  booked pin holds. Row 2004's page does not put every seat on its own
  team: the original counts teams 0 to 3 and deals team 5. It derived
  the time limit's 13,500 and the chairs' 1,800 before the takes ran.
- **C, the console and the end window** (5470, 5475, 5472): F42 parts on
  three rows; F38's next move is two rows; P21's 294 is what its test
  holds.
- **D, the mouse, the chat line, the box** (5474, 5482, 5477, 5480,
  5471): F09 parts on four rows and F41 on one. One of its five was
  refuted: a right drag across the end window does not cycle, because
  nothing activates once the game is decided.

## Rulings

- **A fidelity row moves up at a pass, never at a booking** (entry 206
  §3). F09, F41 and F42 are Divergent.
- **The thirty-sixth folds 8 of 8, and its score is the game's end**
  (§4): `GAME_END` 145 of 151, a `Game end:` line at item 5484's booking.
- **Row 2006 is a twin; rows 2002 and 2004 are re-described** (§4).
- **A capture's launch holds the display awake** (§2).
- **The driver reads `Host creations:` at each gate** (§2).
- **A fix-after is written into an item** (§5).
- **Nineteen rows are RATIFIED on the ledger** (§6).

## The fix-afters

Item 5489's twelve, each with its report under
`~/Library/Caches/attrition/gates/`:

1. Item 5454's parked `get_team` row (its journal).
2. The liveness lister misses the path call in ours' `unit_by_o`,
   fourteen callers (`pass-1229-reader-a.md`, A5).
3. A closed row's stale merge pin, row 1169 (`pass-1229-reader-b.md`, F7).
4. The driven tests pass with no install (`pass-1229-reader-c.md`, C-4;
   `pass-1230-reader-c.md`, C10; `pass-1230-reader-d.md`, D-T-1).
5. `drag_form.py`'s fifteen rows unpinned (`pass-1229-reader-c.md`, C-9).
6. `diff/twins.rs` and `docs/RECGAME.md` §208 give the wrong reason for
   the thirty-fifth's twins (`pass-1230-reader-b.md`, F7).
7. The twin count's test asserts its own subtraction (the same, F8).
8. A lease closes its slots outside the admission lock (the same, F9).
9. Row 2002 is the Barbarians' rules from frame 0, undescribed (F3).
10. `END_ARMS` misses the armageddon arm and a loop's tail, and the
    chairs' ways are misnamed (F4, F5).
11. The comment on `leaders_max_age`, and its 0 where the original
    starts at −1 (`pass-1230-reader-a.md`, D1).
12. `reinit_guy`'s dead reset, and `zero_attrition_stamps` over every
    slot where the original takes the seated ones (the same, A3, D2).

The client's ride items 5492 to 5495 by name.

## Built

Each seen red first; the reds are in the builders' notes
(`gates/pass-1230-builder-{tools,book,display}.md`, `gates/item-5483/`).

- Item 5483, `crates/client/src/{trace,driven,main}.rs`: a test's
  session runs no sampler, a sampler stops with its last handle, `ps` by
  its path.
- `tools/host_creations.py`, `tools/release_gate.py`, `tools/gates.py`:
  the `Host creations:` receipt and the table's column.
  `tools/resource_budget.py`: a group that cannot be listed is said on a
  line. `tools/release_gate.py`: a lane verdict on an exit not the tests'.
- `tools/book.py`: the runs the queue names, and sixteen scoreboard lines.
- `tools/gamelog/winelaunch.sh`, `tools/explore/unattended_capture.py`:
  the display's hold, and a stall that names the display.
- The pass's own: `held_thirty_sixth.rs`' eight pins, `twins.rs`' row,
  `game_end.rs`' count and endings, `held_out.rs`' fold, `census.rs`'
  rubric pins, `fidelity.rs`' counts; the ledger's A-16; this record;
  entry 206; the queue; `docs/LOOP.md`'s four clauses; `docs/RUNS.md`.

## Not done, and said

- **No arm was built.** Six games stand unended in ours.
- **No real capture has run through the new launch line's hold**: the
  eight takes ran under a `caffeinate -d` the pass held by hand.
- **That a sleeping display is the cause rests on one intervention in
  one run.** The mechanism is not established.
- **The trace logs' freeze (act 12) and the blind list's scan (act 8)
  were not run**; the open count stands at 35.
- **No drive reaches the end window**: the driven tests end a game
  through a test's hook. Item 5492 adds the verb.
- **The live pump's dropped orders are a reading nobody has run** (item
  5490's first act).
- **The fork did not read** the minimap trader's second end, the default
  key map's chat entries, or the per-key steps under a formation drag.
- **How much of the gate's slow client step was the sampler** is lore's
  to measure: alone, the step went from 157 s to 143 s.
- **The builders' five trees stand**, locked by this row while it lives.
