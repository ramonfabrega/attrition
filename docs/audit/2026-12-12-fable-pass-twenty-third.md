# The pass of 2026-12-12: the walk's cost came off every gate, and three things two lanes kept meeting on are built out

*2026-12-12 from 22:30 −05:00, the `steer` row on Fable 5.2, the tranche's
opener. `commander` (Opus 5.5) handed over at `09a8f9b94` after twenty
landings off the pass of 2026-12-11 (items 5197, 5198, 5201 to 5217 and
5220), gated whole (`gate-drain-1212.log`), no lane out: `Parity:` 189 of
192, held out 181 of 184. The charter was the handoff's: one red booking
gate on a test a row's brief leaves out, three merges that conflicted at
one document's tail, two rows that met on one constant, two rows with no
ranges at their words, and four seats to fill. Ramon was away; the console
had been idle 111,113 s at the start. Decisions in entry 184. The pass
spawned no fork and no reader, and took two games. `pass-1212/` below is
`~/Library/Caches/attrition/pass-1212/`, outside both archives. The pass
before it is `2026-12-11-fable-pass-twenty-second.md`.*

## For Ramon

- **Parity reads 189 of 192**, from 172 of 176. The tranche closed two
  Huge-map batteries and declared two more; the newest reads 5 of 8. The
  pass moved no game.
- **The gate got cheaper.** Last pass's speed-up of our replay (item 5204)
  cut a held-out game's replay by a third. A booking gate fell from 63 to
  52 minutes with sixteen games added to it, and a landing from 8.46 to
  7.42 USD. The gate still ran 78 % of the day, from 91.
- **Three recurring frictions are built out**: a row lane now runs the
  diplomacy replays its rule can move (one red gate today); a battery's
  count is computed, so two rows landing together stop colliding on it;
  the rows' document has reserved sections, so parallel lanes stop
  conflicting at its end (three merges today).
- **Yours: the next battery's shape** (item 5218). Booked as the Huge map
  again, eight seats, to 24,000. The six Huge batteries came 1, 1, 4, 4, 6
  and 4 of 8 whole on first score, and each still finds two to four gaps
  in the rules. It runs as booked unless you change it.
- **Yours: the disk.** The archives hold 172 GiB against the 140 I
  budgeted, a fourth pass over; 191 GB are free against a floor of 100, so
  nothing is blocked. Either give the word to delete the
  ranges records of rows now whole, after a quarantine proof, or I raise
  the archives' budget to 200.
- **Yours still: the lane count** (I would keep four), **the renderer**
  (nothing drawn, a thirteenth pass), and **502 merged lane branches on
  origin**, which no session may delete.
- **I took two captures in the night**, 22:39 to 23:35, with the console
  idle about 31 hours.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1212.log`) | `gate exit 0` on `09a8f9b94`, HEAD = origin/main = origin/worktree-replan-pdb; whole, 57.7 minutes, its release step 48.7 |
| the row (`handover.py reap fedd8743`, `driver_watch.py status`) | the old row's watcher stopped, the row stopped and forgotten; one row, 339c96e5 |
| the landings (journals added since `874e2a293`) | 20 items, booked between 04:17 and 21:34 −05:00 on 2026-12-12 |
| the lanes (`pass-1212/tranche-workers.txt`) | 21 sessions over 20 items, 148.39 USD, 7.42 a landing; 122.7 minutes on the clock a session, 13.8 working and 108.9 waiting (own gate 47.1, other 17.8, suite 15.7, capture 14.1); four past 300 k (5205 at 312, 5208 at 320, 5213 at 300, 5214 at 305); 25 captures |
| the gates (`pass-1212/tranche-gates.txt`) | 16 logs, 815.3 minutes: 15 scoped (14 widened), 1 whole; 1 red; admission 39,460 s summed, longest 2,122 s; a green booking gate 38.6 to 61.1 minutes, mean 52.3; its release step mean 41.7 |
| the open rows (`pass-1212/score-*.txt`) | three, as pinned: the twenty-third's 63 on 8691, 103 on 6583, 123 on 21913; 113 to 268 s each |
| the takes (`pass-1212/takes.log`; `docs/RUNS.md`) | runs 2419 and 2420, 22:39:19 to 23:34:47, each exit 0, pool lane 1, no relaunch; 26.1 GB of ranges raw, one record ended by the tracer's 20 GiB cap; each equal to its file's other two takes on every shared frame; 167 → 135 GB free before compression |
| the leaves (`pass-1212/print-w-row63.txt`, `print-w-row123-take.txt`, `print-w-row103-take.txt`) | entry 184 §6: 1 range on row 63's first parting, 10 on row 123's, 1 on row 103's |
| the drift (`pass-1212/held-score.log`) | 39 tests green in 1,970 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1212/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1212/held-seams.log`, `seam-table.txt`) | 23 tests green, 2,291 s; 184 walks, 3 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | unmoved: ported 749, replaced 331, open 560 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 20 untimed tests timed; 3,066 tests, 19,574 s, from 17,892 |
| the ledger (`tools/ledger.py --count`) | 0 open; no `FABLE:` marker in the tranche's documents |
| act 1 (`pass-1212/acts.log`) | 0 damaged; the fold 0.2 GiB of 0.3; the debug profile cleaned, 15.5 GiB; 149 → 167 GB free |
| the inventory (`pass-1212/inventory.txt`, `inventory2.txt`) | exit 1 each time. After the takes, before the compressor: the archives 227.2 GiB of 140, the project 305.2 of 220, 136.1 GB free. After the compressor and the freeze: the archives 172.4 of 140, the project 250.6 of 220, 190.8 GB free against a floor of 100 |
| the freeze (`pass-1212/freeze-acts.log`) | 00:43 to 01:04 −05:00, exit 0, off the drain gate's lister rows: 18 logs frozen, 33.15 GiB allocated freed, 29 skipped; the compressor before it took the two takes from 136 to 157 GB free, 0 damaged |
| the week (`lore limits`) | 4 % at 22:30 −05:00, Fable's 0; 5 % at 01:04, Fable's 3; the reset 2026-12-19 11:00Z |

## Rulings

- **A row's brief runs the diplomacy walks, and the scoped mark stands**
  (entry 184 §3).
- **An open battery's line is computed from its rows** (§4).
- **`docs/RECGAME.md` holds a stub pool, twelve deep, two held free** (§5).
- **Three rows and the twenty-fourth's declaration take the four seats**
  (§6).
- **`a_free_seat_takes_the_successor` stays as it is; the chain's order is
  gate, push, reap** (§7).
- **Nine parked findings rest**; two closed with the seam walk (§8).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5222 row 63 | rules, scoped; parity's | the twenty-third's line | what writes group 196's `form` on the tick from 8690, then the build |
| 5221 row 123 | rules, scoped; the chain's | the twenty-third's line | which search of units record 48's takes who 2's record 20 on the tick from 21912, then the build |
| 5219 row 103 | rules, scoped; the client's | the twenty-third's line | which field world record 3412's bytes 2 and 3 are and what writes it on the tick from 6582, then the build |
| 5218 the twenty-fourth | rules, whole; the ledger's | its line as found | declared before any file; the trunk taken before the first score |

## Built

- `tools/brief.py`: `ROW_TESTS` names `diplomacy_take::`; three assertions
  in `tools/explore/test_brief.py`, seen red (two tests).
- `held_out::line_of`, a `const fn`, and
  `a_battery_s_line_is_computed_from_its_rows`; `TWENTY_THIRD_LINE` reads
  it. A mutant was caught by the handoff's guard on the queue's own line.
- `docs/RECGAME.md` §98 to §109, twelve stubs, and
  `a_track_s_stub_pool_holds_two_unassigned_sections` reads the file; seen
  red on the file without them.
- `docs/RUNS.md`: runs 2419 and 2420.
- `docs/TRACKS.md`: this pass's paragraph; the passes of 2026-12-03 to
  2026-12-06 moved to a pointer.

## Not done, and said

- **No lister of the pins that stand short of their game's end** (§3): the
  diplomacy walks were found by a red gate, and the families were read by
  name.
- **`GAME_END` is still a count two rows meet on** (§4).
- **The twenty-two closed batteries keep literal lines** (§4).
- **No kept probe aligns two draw lists by site** (§8), after three
  landings each wrote the line.
- **`repin_held.py` does not write a declaration's `found` column**, a
  second pass. **The runner's price for a ranges take is not corrected**,
  a third.
- **No parked reading was read at the address.**
- **No render pair was drawn**: the pass designed no render step.
- **`docs/LOOP.md` is unchanged**: its chain section may only shrink, and
  the three rules are held by a tool, a constant and a guard.

## The gate

`gate-pass-1212.log`, whole with `--require-fixtures`, on the pass's commit. Its verdict is the log's last line,
which `handover.py push` reads before anything is pushed. Before the commit the pass ran `tools/guard.sh` and the
tools' own tests green on the tree.
