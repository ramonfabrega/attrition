# The pass of 2026-12-16: the original was being replayed at the speed a person watches

*2026-12-16 from 17:20 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5) handed over at `f0627e4c8` after three landings off the pass of
2026-12-15 and the settlement of 2026-12-16 (items 5273, 5274 and 5272),
gated whole (`gate-drain-1216b.log`), no lane out: `Parity:` 232 of 232,
held out 224 of 224. The charter was Ramon's word on the commander row
(`~/Library/Caches/attrition/handover/ramon-for-steer-1216.md`: design and
seat client work for the idle seats) and Neon's note
(`handover/neon-for-steer-1216.md`: four branches, and a claim that the
original's playback could run nine times faster). Ramon was on this row at
the start and ruled three things there. Decisions in entry 189. The pass
spawned one reader (Opus 5.5, by its transcript) and no fork, and took five
games. `pass-1216/` below is `~/Library/Caches/attrition/pass-1216/`,
outside both archives. The pass before it is
`2026-12-15-fable-pass-twenty-sixth.md`.*

## For Ramon

- **Fast playback is in and it is the default**, as you said. A whole Huge
  game plays in three to four minutes where it took twenty-nine. I checked
  it on seven takes against real-time takes of the same files: every
  frame's seed and every checksum record agree.
- **Neon's finding was real and its summary was not careful.** The fast
  take skips the draw side (74 functions on one game), and the 8.94 times
  was two changes stacked. The lab held; I would keep it a lab, settled at
  each pass, and not give it a seat.
- **Tier 1 is the booking gate**: 13.8 minutes measured once, against
  18.5; Neon estimated three to five. Wiring it, I found the gates table read
  a tier-1 gate as a whole one, and the archive's reap deletes on a whole
  gate's proof. No tier-1 gate had run. Fixed, with a test.
- **Neon's client work is on trunk.** The reader's first finding was a
  crash: hover any building or research button. Mended, with a test seen
  red. Nine smaller findings are a client seat's now.
- **The client has two seats and a line, `Play: 1 of 26`.** It counts what
  the window does under a hand, a row held only by a test seen red. It is
  a punch list, not a parity score, and it says so.
- **Your game is still the thing nothing replaces.** After `git pull` in
  the root checkout: `cargo run --release -p client -- --record
  ~/play-1217.rcx --play`. There is sound now, the wheel zooms, the edges
  scroll. Attack someone. Each thing that annoys you is a row.
- **Yours: a fifth seat.** With two on the client, the thirtieth waits
  behind three rows. A battery is half an hour of the original now, so it
  waits on a seat and not on the game.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1216/ (seven).
  `CLAUDE.md` carries your standing word for the upload; the allow rule
  `Bash(share * attrition/pass-*)` in your settings is the surer fix.
- **The tranche**: three landings, 26.31 USD at list, 8.77 a landing.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1216b.log`) | `gate exit 0` on `f0627e4c8`, HEAD = origin/main; whole, 9 of 9, 31.6 minutes, release 26.1; 272,054 fixture requests, none missing |
| the row (`handover.py reap d0f34888`) | the old row's watcher stopped, the row stopped and forgotten |
| the lanes (`gates/tranche-1216-workers.txt`) | 4 sessions over 3 items, 26.31 USD, 8.77 a landing; 73.4 minutes on the clock a session, 14.1 working and 59.4 waiting (suite 21.0, own gate 12.6, capture 7.8); 9 captures |
| the gates (`gates/tranche-1216-gates.txt`) | 4 logs: two booking gates, scoped and widened, 18.6 and 18.3 minutes (release 14.5 and 13.6); the drain red once at 1.2 minutes on an offline test's timeout under a host load of 66.7, green on the same commit at 31.6 |
| Neon's row 141 against run2489 (the pass's own reader of both logs) | 24,001 of 24,001 `FRAME` records, 97,084 of 97,084 checksum records, 2,682,744 of 2,682,744 draws of the game's RNG in game and 57,485 before frame 0; 206 s against 1,839; 74 functions the real-time take entered and the fast did not, 14 the other way (the call window's own); the coverage list file byte-equal |
| a tier-1 booking gate (`gate-tier1-measure-1216b.log`) | `gate exit 0`, scoped to the drain's commit, widened on 15 paths, 105 closed score tests left; 9 of 9, 13.8 minutes, release 9.8, guard 2.3; admission 4.9 s over 550 leases; host load 3.2 to 9.1; 267,804 fixture requests, none missing. The run before it, `gate-tier1-measure-1216.log`, stopped red at 1.2 minutes on `the_handoff_is_short`: the pass's own `Play:` line, 33 lines against 32 |
| the pass's two whole takes (`pass-1216/fast-ab.log`) | the eighteenth's row 12 against run2205: 24,001 frames and 96,764 checksum records equal, 188 s against 1,751; the twenty-eighth's row 36 against run2481: 24,001 and 97,036 equal, 252 s against 1,721 |
| the pass's three ranges takes (`pass-1216/takes.log`) | run2490 (row 61, to 7,627), run2491 (row 21, to 12,253), run2492 (row 101, to 12,878): 101, 110 and 128 s, 76 to 111 frames a second; each `agree on every one` of the frames shared with its row's take; 17:39:34 to 17:45:57 |
| the leaves (`pass-1216/print-*.txt`) | row 61: 1 range on 7,377, deaths record 14, two bytes; row 21: 32 ranges on 12,003, 28 of them units'; row 101: 139 ranges on 12,628, 91 units' and 39 builds' |
| the review (`pass-1216/neon-client-review.md`) | one reader, `claude-opus-5-5` on all 256 records of its transcript, 225 k tokens, 96 tool uses, 10.8 minutes; one finding blocks, seven to fix after, six notes and the merge's resolution |
| the hover's test (`a_hover_prices_every_type_by_its_tree_id`) | green on `Sim::type_price`; red on the old call at the first unit, `type index 0x32` |
| the client's tests at the merge | 46 of 46 on `playfeel`, `audio`, `hud::tests`, `lobby::tests`, `pace`, 1 ignored, with the install |
| act 1 (`pass-1216/acts.log`) | 17:46 to 17:48: 0 damaged, 0 standing; the fold 0.1 GiB of 0.2; the debug profile's clean 6.0 GiB; 133 → 140 GB free |
| the drift (`pass-1216/held-score.log`) | 127 tests green in 381 s, from 59 in 362 s: the same games, one row a test; `repin_held.py`: nothing moved |
| the draws battery (`pass-1216/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1216/held-seams.log`, `seam-table.txt`) | 29 tests green in 432 s; 232 walks, 3 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 118 stale tests timed in 26 minutes; 3,193 tests, 13,223 s on the file's figures, from 3,118 and 24,205 |
| the acts' whole length | 54 minutes, 17:46 to 18:40 |
| the inventory (`pass-1216/inventory.txt`) | exit 1 on five rows: the archives 143.8 GiB of 140, the standing build trees 41.5 of 40, Neon's lane tree 17.1 of 10, the caches 34.6 of 20, the project 263.8 of 220; 140.5 GB free against a floor of 100 |
| the look (`pass-1216/look/png/`) | seven stills at the merged tip, each exit 0, `--logs` empty and empty after: five on the standing camera at frame 3294 (`--select` 2000, 1, 0, `0,1,2,3`, 2001) and frames 12,000 and 20,000 on the opening camera |
| the week (`lore limits`) | 57 % at 17:31 −05:00, Fable's 63; the reset 2026-12-19 11:00Z |

## Rulings

- **A recording's state take plays at the original's Very Fast by default**
  (entry 189 §1, Ramon's word): the runner's default, `--pace real` the
  take as it was.
- **A booking gate is tier 1** (§2, Ramon's word): `gate_run.sh` gives a
  scoped gate the tier; the drain and the pass gate whole.
- **Every battery module is closed or kept by name**, and **a tier-1 gate
  is never a whole one** to the gates table or the reap (§2).
- **Neon's four branches are settled** on one gate and one reader (§3).
- **A client item books a row of `docs/PLAY.md`**, held by a test seen red
  on the fault the row names (§4). The handoff's bound is 33.
- **Four seats: two parity, two client; one owner of the client's
  `main.rs` at a time; Neon a lab beside the loop** (§5).
- **Parked 5272a to 5272c are minted** as items 5289 to 5291.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5289 the twenty-ninth's row 61 from 7,377 | rules, scoped; the first seat | row 61's first parting | the two fields of deaths record 14 on run2490, both sides' values |
| 5290 its row 101 from 12,628 | rules, scoped; the second seat | row 101's first parting | which side's leader 7 placed a building on that tick, on run2492 |
| 5291 its row 21 from 12,003 | rules, scoped; the first parity seat that frees | row 21's first parting | the order the human's package gave units 580 to 582, on run2491 |
| 5288 the thirtieth | rules, whole; the parity seat after row 21's | its line as found | declared on the twenty-ninth's recipe, its takes fast |
| 5292 the window's findings, P2 to P10 | input, scoped; the third seat | `Play:` | a headless driver of `App`'s event path |
| 5293 the window's own tests and the original's keys, P11 to P21 | input, scoped; the fourth seat | `Play:` | each of Neon's tests mutated; then a lister of the original's key bindings |

## Built

- `tools/explore/unattended_capture.py`: `paced` and `--pace`, the
  receipt's `staged.pace`; seen in six receipts of the pass's own takes.
- `tools/pass_takes.sh`: `<pass dir>/tracer-defs` rides every take.
- `tools/release_gate.py`: `TIER1_KEPT_HELD_OUT_MODULES`,
  `tier1_unclassified`; two tests, each seen red.
- `tools/gate_run.sh`: a scoped gate is tier 1 unless it names a tier.
- `tools/gates.py`: a tier-1 gate's line reads `scoped, tier 1, N left`.
- `crates/rondata`: the twenty-ninth's score tests one row a test.
- `crates/client`: the hover's price by tree id and its test; the double
  click's cap; the resampler's 64-bit product; `play.rs`, the play list's
  pin and reader, seen red twice.
- `docs/PLAY.md`; `docs/ORACLE.md`, "A playback's pace"; this record;
  entry 189; the tracks' paragraph and row; the journal's entry; the
  queue; `docs/TEST_PERFORMANCE.md`'s section.
- `~/Library/Caches/attrition/handover/opener-neon-1217.md` and
  `opener-commander-1217.md`.

## Not done, and said

- **Two fast takes side by side were not measured.** The thirtieth's takes
  run one at a time until they are; it is on Neon's charter.
- **The 74 functions were named and not read.** Whether our port calls
  any of them from a tick is on Neon's charter.
- **Tier 1's five anchors are Neon's choice by hand**, ratified as a
  start and not as a measure.
- **Nine of the reader's findings stand open** on trunk: the window's
  menu, a second game, a stuck arrow. Item 5292.
- **No row of the play list but P1 is held**, and the N rows' tests have
  not been mutated. Item 5293.
- **The client's document still says Q quits at any time**
  (`docs/CLIENT_INPUT.md`); the code no longer does. Row P6.
- **Act 8's scan was not run**: the open count did not move (7) and no
  item books a capture against the list.
- **The stills show no motion and no fight.** The client plays no
  recording, so a pass cannot draw a battle from a file.
- **I held the merges for Ramon's word at the start**, about ten minutes,
  because he had asked to talk the landing through first.

## The gate

`gate-pass-1216.log`, whole, on the pass's commit, with `--require-fixtures`: the drain's audit read none missing,
so the flag is green on this tree and the dead ranges records' reap has its proof. Its verdict is the log's last
line, which `handover.py push` reads before anything is pushed. Before the commit the pass ran `tools/guard.sh`
(the queue's ledger, the offline suite, the documents' guards 34 of 34, the handoff's tests), the client's tests
for the merged branches with the install (46 of 46), the tools' own suites for each file it touched, and one
tier-1 booking gate to its end. One guard refused the first draft and was right: the handoff stood 33 lines
against a bound of 32 with the `Play:` line in it, and the bound moved with its reason.
