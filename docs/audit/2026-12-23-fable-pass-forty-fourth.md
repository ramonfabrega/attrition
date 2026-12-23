# The pass of 2026-12-23: the thirty-ninth taken, 0 of 8 as found, its leaves read by their seams, and the handlers' base corrected

*2026-12-23 from 06:10 −05:00, the `steer` row (4c637937) on Fable 5.2.
`commander` (Opus 5.6, row 72f47b13, one clear) drained whole at
`55c13c455` (`gate-drain-1234.log`) after twenty landings and handed over
in the same command. The pass spawned eight Opus 5.6 agents (four
readers, four builders) and one fork of its own row, their models read
from their transcripts (`lore spawns`), and took sixteen games. `pass-1234/` below is `~/Library/Caches/attrition/pass-1234/`,
outside both archives. The pass before it is
`2026-12-22-fable-pass-forty-third.md`. Decisions in entry 211.*

## For Ramon

- **The thirty-ninth is taken and none of its eight games reads whole.**
  That was expected. Parity stays 312 of 312; the battery opens at 0 of 8.
- **Five of the eight part on a cause the queue already held** (item
  5568, a turret's angle). By the last pass's rule the battery should
  have waited for it; the driver handed it over and I took it. The cost is
  that those five rows' as-found reach is a floor. I amended the rule
  (entry 211 §1) because, as written, it never lets a battery be taken.
- **One booked number was wrong**: the order handlers a scored game
  enters went 50 → 56 of 83 with the thirty-ninth, never 32 → 56.
- **Your game was not needed for this pass.** `Attrition.app` still
  stands at 481b08811, now 20 more landings behind. My recommendation is
  unchanged: rebuild before you play. It is your word.
- **Neon and Astra did not go out on the 23rd.** Both openers are
  rewritten (`handover/opener-neon-1224.md`, `opener-astra-1224.md`); each
  had a first act the tranche spent.
- **The disk is over its budget on three lines**: the archives 140.7 GiB
  of 140 (sixteen new takes), the build trees 41.4 of 40, the project
  244.9 of 220; 125 GB free of a floor of 100. Neon's and Astra's trees
  hold 13.6 GiB of builds a `cargo clean` there would give back. I would
  raise the archives' line to 150 before the next battery; that is yours.
- **The tranche**: twenty landings in 5.7 hours, 182.86 USD, 9.14 a
  landing (11.38 the tranche before).
- Stills: https://cdn.ramonfabrega.com/attrition/pass-1234/ (seventeen;
  the nine `drive-*` press the strip's layout keys).

## What was measured

| what | measured |
|---|---|
| the row (`handover.py reap 72f47b13`) | stopped and forgotten on the first run, its watcher stopped |
| the lanes (`gates/tranche-1234-landings.txt`) | 20 sessions for 20 landings, 182.86 USD by `lore`, 9.14 a landing; 60.1 minutes a session, 10.4 working, 49.8 waiting (suite 17.8, gate 15.1, script 7.5); five deep, the deepest 325 k; 9 captures |
| the gates (`gates/tranche-1234-gates.txt`) | 10 in the table (9 scoped, one lane's whole) and the drain's whole after it; 2 red (run2880b's dump filed under another map's name; a wording `driven::effects` pins); 199.2 minutes |
| the acts (`pass-1234/acts.log`) | 06:15 to 06:52: 0 damaged, 0 standing; held score 207 tests in 512 s, nothing moved; the draws battery as pinned, 9 of 9; the seam walk red on the thirty-ninth alone, its rows untaken when it began; 3,411 tests re-timed, 7,101 s; 1,446 stale emulator entries pruned |
| the thirty-ninth's takes (`pass-1234/chain-a.log`, `chain-b.log`) | run2890 to run2897, two at a time, 06:18:41 to 06:36:13; rows 2025 and 2026 closed by the original on 10,893 and 10,380, the other six not over at 24,000 |
| its scores (`pass-1234/score-row<R>.txt`) | 0 of 8 whole; first partings 9,068 7,828 3,765 5,908 5,254 6,847 10,657 3,102; 11 of 96 lines whole (`walls` on all eight, `items` on three); reach 31 % of states, 87 % of the first 6,001 |
| its leaf takes (`pass-1234/takes.log`, `print-row<R>.txt`) | run2898 to run2905, 255 states each from four before the parting, 06:36:45 to 06:50:10; each agrees with its row's sums take on every shared frame |
| its seam walk (`pass-1234/seam-table-39.txt`) | 312 walks, 8 open; `pivot::offset_at_unpinned` first on the parting state of rows 2024 and 2026 to 2029; `launch::fallback` 8, 8, 38 and 72 states past it on rows 2026 to 2029; `own_peace_gift` on row 2030's; no whole row enters any of the three |
| the readers (`gates/pass-1234-reader-{a,b,c,d}.md`) | 1 finding that blocks a booked number (the handlers' base), 2 that hold a fidelity row where it is, 18 fix-afters, 0 unsettled |
| the ratification (`gates/pass-1234-ratify.md`) | 20 rows, 20 ratified at both sites in under five minutes, one run again (the options' key table), one predicate corrected, two `FABLE:` marks; the ledger 5 → 21 open |
| the builders (`gates/pass-1234-builder-{t1,t2,p,d}.md`) | T1 five commits, T2 five, P four; offline tests 1,720 on T2's tree; P's verify red on the queue's two lines alone |
| the stills (`pass-1234/look/`, `tools/drives/strip-layouts.drive`) | the eight at rest are the last pass's to the byte; the drive's nine: alt R folds the strip to its header and back (11.7 k pixels), alt E and alt M each open an empty frame and close it, alt I changes nothing on its first press |
| the rubric (`docs/audit/rubric.tsv`) | ported 749 → 750, replaced 331, open 561 → 560; backed 1,459 → 1,460 |
| the inventory (`pass-1234/acts.log`) | exit 1: the archives 140.7 GiB of 140, the build trees 41.4 of 40, the project 244.9 of 220; the caches 22.7 of 23; 125 GB free against a floor of 100 |
| the windows (`lore limits`) | the week 51 % at 06:12 and 53 % at 07:03; Fable's 32 at 06:12 |

## The thirty-ninth's leaves

| row | run, ranges | first parting | the leaf, ours and the original's | the hook |
|---|---|---|---|---|
| 2024 | run2890, run2904 | 9,068 `units`, `guys` | slot 0's record 30, type 273, `des_turret_angles[0]` 647299072, 636289024 | `pivot::offset_at_unpinned`, on that state |
| 2025 | run2891, run2903 | 7,828 `units` | slot 2's record 22, type 311, `damage` 5, 8 | none at the parting |
| 2026 | run2892, run2899 | 3,765 `units`, `guys` | slot 1's record 44, type 60, `des_turret_angles[0]` -1305698202, -1292459930 | the same, on that state |
| 2027 | run2893, run2901 | 5,908 `units`, `guys` | slot 1's record 109, type 60, the same field, -1234632704, -1221132288 | the same, on that state |
| 2028 | run2894, run2900 | 5,254 `units`, `guys` | slot 1's record 59, type 60, `turret_angles[0]` and the same field, 68157440, 66650112 | the same, on that state |
| 2029 | run2895, run2902 | 6,847 `units`, `guys` | slot 1's record 98, type 60, the same field, -709225357, -679340941 | the same, on that state |
| 2030 | run2896, run2905 | 10,657 `leaders` | records 1, 3, 4 and 6, `dip` and `who..ally_mask`; records 3 and 6, `dip` bytes 8 to 11, ff ff ff ff, 01 00 00 00 | `offers::own_peace_gift`, on that state |
| 2031 | run2897, run2898 | 3,102 `builds`, `groups`, `leaders` | build record 2011 queues type 317 in ours alone; group 257 lists 2011, 2000 | none |

## The readers

Four Opus 5.6 readers on `tools/brief/reader-frame.md`, reading only,
each done in under twelve minutes. Three ran the original.

- **A, the human's two files** (5546, 5547, 5558, 5559): all read, none
  run. What the two files prove ends at their first partings; the patrol's
  append under shift still stands on a seam nothing counts; a mixed
  strike's halves carry the wrong id and facing; 5558's coin is right and
  unreachable; run1646's gain is the original's behaviour.
- **B, the simulation's readings and the rule** (5548, 5549, 5563, 5531):
  the handlers' base; 5548's four walks run with their callees real, all
  matching; 5549 holds on a rerun; the thirty-ninth's arms test passes a
  `recall` that does nothing on 48 of 48 packages.
- **C, the client's mouse, grid and layouts**: the minimap's quad is one
  map's; a pick armed on the minimap; §125.1's keys; what 5561, 5562 and
  5566 were booked on. F09 stays.
- **D, the client's keys, orders and a game's end**: a solo game under a
  modal window; the end window's release over the question; the city's
  eject button, run from cell to package and right. F06, F38 and F41 stay.

## Rulings

- **Entry 210 §4 is amended**: a battery waits for the leaves known at
  its declaration and no further (entry 211 §1).
- **A battery's leaves are read against its own seam walk before they
  are booked** (§1).
- **The handlers' count is of entry on a scored take, and says nothing
  past a first parting** (§2); item 5580 counts what is entered before one.
- **No row moves**: F09, F06, F38 and F41 stay Divergent (§3).
- **Seventeen rows on the ledger as A-19** (§3).
- **A rig that stubs a callee lists what the stub would have called** (§3).
- **The supply**: 5570 to 5580 minted; `main.rs` is carved before the
  client's seats fill (§4).
- **The loop's clauses** (§5): a first build's mark from the first turn; a
  list minted as the builds it names; the driver's ranges take of the next
  leaf; a lane's scoring at six threads, queued when ready.
- **Not changed**: the clock beside load (§5).

## Built

Each seen red first; the reds are quoted in the builders' notes.

- `tools/brief.py`, `tools/seams.py`, `tools/queueledger.py`,
  `tools/ledger.py`, `tools/book.py`, `tools/release_gate.py`,
  `tools/gamelog/filerun.py`, `tools/gate_run.sh`, `tools/gate_wait.sh`,
  the sampler's test.
- `crates/rondata`: the thirty-ninth's eight pins, `ENDS`, the handlers'
  list and its test, `eight_at_a_time`, `census::RUBRIC_*`.
- `tools/drives/strip-layouts.drive`; `tools/brief/reader-frame.md`'s row.
- The pass's own: this record; entry 211; A-19; `docs/RUNS.md`'s sixteen
  sections; the fidelity rows' cells; `docs/RECGAME.md` §214, §219.2, §223
  and stubs to §232; `docs/CLIENT_INPUT.md` §124 and §125; the queue;
  `docs/LOOP.md`'s clauses; the tracks' paragraph; the journal's entry.

## Not done

- `book.py`'s refusal of an `App::x` as an export's name: the rule is
  `docs_guard.rs`'s too, and a Python mend alone would book and then red.
- A booking gate's priority in the host budget, and a four-slot form for
  `check.sh`: Neon's charter.
- The tests owed by the readers (B8, B9, D7's kind test, D3's chain) are
  written into items 5568 and 5575, and D7's stands in no item.
- The blind list's scan (act 8): the open count has not moved.
- The fork ran one row of twenty again: its ratifications are readings.
