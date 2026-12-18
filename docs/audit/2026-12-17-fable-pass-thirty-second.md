# The pass of 2026-12-17, fifth: stopped at a line, resumed from a note, and two side branches settled on a reader each

*2026-12-17 from 21:18 −05:00 to 21:27, and 2026-12-17 23:45 on, the
`steer` row (76337c38) on Fable 5.2. `commander` (Opus 5.5, row 43c8456a)
handed over at `7a964d9ce` after twenty landings off the pass of
2026-12-17, fourth, drained whole (`gate-drain-1221.log`), no lane out:
`Parity:` 254 of 256 whole, held out 246 of 248, `Play:` 25 of 28. The
charter was the drain's opener. The pass started at Fable's 98 % under
entry 194, read 99 % nine minutes in and stopped with its machine work
running; Ramon reset the window and said so on the row at 23:44, and the
pass went on in a cleared context from `pass-1221/STATE.md`. Decisions in
entry 195. It spawned two Opus 5.5 readers and no fork, and took two
games. `pass-1221/` below is `~/Library/Caches/attrition/pass-1221/`,
outside both archives. The pass before it is
`2026-12-17-fable-pass-thirty-first.md`.*

## For Ramon

- **Nothing closed at the pass; 254 of 256 games whole, two rows open.**
  The tranche before it closed two rows and took six more games whole.
  Row 57 is one line and 242 states from whole.
- **`Play:` reads 26 of 28.** Neon's P27 is merged: fights in the fog and
  off the screen are silent now. P28 is not built.
- **Astra's client fidelity is merged.** A drag, a click and the scroll
  are the original's, checked against the installed image.
- **Edge scroll is now a 2 px band, the original's, and hard to reach in
  a window the pointer leaves.** It was 14. I kept it by your direction of
  2026-12-17 (reproduce first). Say if you want 14 back before you play.
- **Deleted on your word**: the two stopped takes of run2473, 12.9 GiB;
  138 GB free.
- **A recommendation**: when `Play:` is whole, the fidelity inventory's
  verified count becomes the client's score. It reads 4 of 37 today.
- **Your game**: `git pull` in the root checkout, then `cargo run
  --release -p client -- --record ~/play-1221.rcx --play`.
- **Your words after the gate started are entry 196**: Neon ended, a
  fifth seat on the gate, the battery chosen by coverage. See the last
  section.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1221/ (seven,
  each identical to the last pass's).
- **The tranche**: twenty landings in six hours, 90.26 USD at list, 4.51
  a landing; a lane waited 42.9 of its 53.0 minutes, 24.6 in its own gate.
- **The week**: 41 % at 00:00 −05:00 on 2026-12-18, Fable's own 3 after
  your reset (it read 99 before); both reset 2026-12-19 11:00Z. This pass
  took one point of Fable's before the reset and about three after.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1221.log`) | `gate exit 0` on `7a964d9ce`, HEAD = origin/main; whole, 9 of 9, 28.9 minutes, release 23.2; 274,588 fixture requests, none missing; admission 6.1 s summed over 693 leases |
| the row (`handover.py reap 43c8456a`) | the commander's row stopped and forgotten; the watcher names 76337c38 alone |
| the stop (`lore limits`) | Fable's week 98 % at 21:18 −05:00, 99 at 21:27; the week 88 and 89. After the reset the week read 89 → 39 between two readings 25 s apart at 23:44 and Fable's own 0 at 23:45; 41 and 3 at 00:00 |
| the lanes (`pass-1221/tranche.txt`) | 20 sessions over 20 items, 90.26 USD, 4.51 a landing; 53.0 minutes on the clock a session, 10.1 working and 42.9 waiting (own gate 24.6, suite 7.1, script 5.9, other 4.3, capture 1.0); 3 captures; peak context 257 k; no DEEP |
| the gates (`pass-1221/gates.txt`) | 14 logs, 255.3 minutes: 5 whole, 9 scoped; two red on the host (the clock at load 15 and 27 on `1a564e102`, a budget test at load 192), two of Astra's unfinished and one without a receipt; admission 6,187 s summed, longest 312; 8 ended past the cores |
| the readers (`pass-1221/neon-sound-review.md`, `astra-client-review.md`) | Opus 5.5 by their transcripts, from the refs, nothing run: 6.0 minutes and 46 requests on sound (15 findings, 4 to mend); 7.3 minutes and 51 requests on the client (7 mends in order); neither blocks |
| the merges | `neon/sound-1221` clean; `codex/client-fidelity` conflicted in `driven.rs` alone, a double append |
| the guards on the merged tree (`pass-1221/guard-a.log`, `guard-a-client.log`) | green before any mend: `guard exit 0`; 160 of the client's tests green in 101 s, none skipping, Astra's comparison against the image among them |
| the packets (`pass-1221/controls-packets.err`) | runs 1236, 1600, 1652 and 1653 at frames 4,179, 7,195, 13,000 and 14,400: thresholds (5, 20, 64, 6) and edge 2 in each; 588 rows printed |
| the listener's test (`pass-1221/listener-test.log`) | green as written; red with the zoom's second half passed (halves 106,792,960 and 192,227,328 against 7,680 and 13,824); red with no size passed (7,680 and 13,824 against 3,584 and 6,451); green restored |
| the seat guard | `a_free_seat_takes_the_successor` green on the pass's queue; red with 5317 marked `unseated` ("2 open rows for 2 parity seats"); green restored (`pass-1221/seat-test.log`) |
| the acts (`pass-1221/acts.log`) | 21:21 to 21:53, 32 minutes: 0 damaged, 0 standing; the fold 0.1 GiB of 0.2; this tree's debug profile cleaned, 14.2 GiB; 105 → 113 GB free |
| the takes (`pass-1221/takes.log`) | run2525 (row 111, 16,307 to 16,561, 235 s, 70.4 frames a second) and run2526 (row 57, 20,378 to 20,632, 336 s, 61.3): each exit 0, each equal to every other take of its file on every shared frame; `away.sh` read 6,639 and 6,901 s idle |
| the open rows (`pass-1221/score-*.txt`, `print-*.txt`) | row 111: 16,311 on units, groups and cities, 107 ranges; row 57: 20,382 on units, 26 ranges in one record, the line whole on 23,759 of 24,001 states |
| the drift (`pass-1221/held-score.log`) | 143 tests green in 474 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1221/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1221/held-seams.log`, `seam-table.txt`) | 31 tests green in 496 s; 248 walks, 2 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 5 untimed tests timed; 3,233 tests, 13,650 s |
| the inventory (`pass-1221/inventory.txt`) | exit 1: the standing build trees 44.5 GiB of 40, the caches 36.7 of 20, Neon's tree 10.0 of 10, the project 264.3 of 220; the archives 127.9 of 140; 113.3 GB free against a floor of 100 |
| the gate tree's debug profile (`cargo clean --profile dev`) | 272,337 files removed; 109 → 128 GB free |
| act 8's scan (`pass-1221/blind-refs.txt`) | `report.py <exe> refs -` over the 25 open rows (never 362 less residue 337): 0 dead; 22 called by a `rel32` from a named function, 3 pointed at alone |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the look (`pass-1221/look/look.log`) | seven stills at `9864eaf24`, each exit 0 in 1 to 2 s, `--logs` empty after; uploaded; each `cmp`-equal to the pass before's still of its name; none read |
| the freeze (`pass-1221/freeze-acts.log`) | the listing off the drain's 975 lister rows; 12 logs frozen, 0.13 GiB allocated freed; 26 skipped, 24 changed inside 24 hours and 2 with a second name |
| the reap (`archive_reap.py`) | `plan` off the drain's audit: 10 files of 6 trees, 1.3 GiB, unread through 274,588 requests: runs 2517, 2518, 2519, 2521, 2522 and 2524, each a window a later take or a whole row superseded; quarantined at `~/ron-quarantine/2026-12-18` for this pass's gate to prove. Nothing stood aside from the pass before |
| the side branches | `codex/tracer-hygiene` at `b545c2211` and `codex/gate-receipts` at `0222dd29a`: each unmoved, merged and clean; no `neon/lab-1221` on any tree |

## The leaves, as they stand

| row | first parting | the leaf |
|---|---|---|
| 57 (thirty-first) | 20,382, units | one record, 26 ranges: who 6's unit slot 9219 (type 97) at (33,912, 15,576) holds another path: `path.size` 40 in ours and 50 in the original, `path.length` 20 against 26, the first step to (36,360, 21,384) against (34,824, 22,920), six of the original's steps with `tolerance` 384 and `flags` 0. Units agree on 23,759 of 24,001 states; the other eleven lines on every one |
| 111 (thirtieth) | 16,311, units, groups, cities | 107 ranges: fourteen of who 6's units of type 50 each hold one order more in ours, type 26 at the head where the original's head is 7 (eleven), 3 (two) or 13 (one); `last_group[0]` 388 against 387, record 387 one member and a march from (4,920, 55,848) in the original and none in ours; city record 16's `city_flags` 0xc9 against 0x89. Builds, guys and world part a state later, ammo, deaths and leaders two |

The two share no field. The pass named no mechanism for either.

## Rulings

- **A journal's title names what its diff holds**; Neon's is cut to P27
  (entry 195 §1).
- **The window of `localize_sound` is two readings and no diff**, and
  `docs/FORMATS.md` says so (§1).
- **An inventory a side branch brings is re-taken at its merge** (§2).
- **The edge band stays the original's 2 px**, on Ramon's direction of
  2026-12-17; F37 says what it costs in a window (§2).
- **`Client fidelity:` is a line of the queue and no tranche's score**
  (§2).
- **The seat guard counts the two parity seats; the thirty-second takes
  the client's second seat** (§3).
- **A pass that may meet a line starts its machine work first and leaves
  a note a cleared row can resume from** (§5).
- **Two stopped takes under the caches are Ramon's to delete** (§6).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5339 the thirty-first's row 57 from 20,382 | rules, scoped; the first parity seat | row 57's first parting | what set unit 9219's path on 20,381 on each side, off run2526 |
| 5340 the thirtieth's row 111 from 16,311 | rules, scoped; the second parity seat | row 111's first parting | what gave who 6's fourteen an order of type 26 on 16,310 in ours, off run2525 |
| 5317 the thirty-second | rules, whole; the client's second seat (unseated since entry 196) | its line as found | declared on the twenty-ninth's recipe (a lister first, since entry 196) |
| 5341 the original's keys, P21 from 76 of 403 | input, scoped; the client's first seat, `main.rs` | P21's K | a lister of the 327 unanswered entries by handler |

## Built

- The two merges; `crates/client/src/main.rs`: `App::listener`, and
  `driven::the_tick_s_listener_is_the_window_s_camera`, seen red twice.
- `crates/client/src/input.rs`: the four thresholds as named constants
  with their citations. `crates/client/src/play/fidelity.rs`: the counts.
  `crates/client/src/play.rs`: (26, 28).
- `crates/rondata/src/diff/held_out.rs`: the seat guard on the two parity
  seats, seen red.
- `docs/CLIENT_FIDELITY.md`: re-taken at the merge, F37, what no gated
  test can fail on. `docs/PLAY.md`: P27 held, §1's sentence put back, §3
  amended. `docs/FORMATS.md`: the window's standing. `docs/CLIENT_INPUT.md`
  §34.1's sentence. Neon's journal's title.
- `docs/RUNS.md`: run2525 and run2526.
- This record; entry 195; the tracks' paragraph (the pass of
  2026-12-15's retired to its record); the journal's entry; the queue.
- `~/Library/Caches/attrition/handover/opener-commander-1222.md`.

## Not done, and said

- **No leaf was read past its print.** The types 97, 50 and 26 are
  numbers here: the pass looked up no name.
- **Neither branch was run by its reader.** The pass ran the client's
  tests on the merged tree, the packet check, and the whole gate below.
- **No pass has re-run P27's two mutations**; its journal quotes them.
- **The window's numbers have no diff**: no capture holds the original's
  sounds.
- **Astra's gated comparison still cannot fail on a value**, and its
  probe's four stack slots have no listing line.
- **The caches' row stands over budget** until the 12.9 GiB go; the
  standing build trees' row was not read again after the clean.
- **No still was read**; each is the pass before's to the byte.
- **No person has played the client since 2026-11-25.**
- **The Wine page fault of item 5288 was not chased**; no take met it.

## After the commit: Ramon on the row (entry 196)

Ramon came onto the row while the gate ran. A second commit carries his
words and what they change, behind a booking gate:

- **Neon has ended.** P28 is item 5342 on the client's second seat; the
  opener the pass wrote Neon is void.
- **Five seats, the fifth the gate lane** (item 5343): its count a lane's
  wait a landing, 42.9 as found; it measures before it builds.
- **The battery waits** for the first parity seat a landing frees, and
  opens on a lister of what the 256 games cover. The seat guard asks for
  a seat only when one stands free; the pass had fitted it to its own
  seating an hour before.
- **The two stopped takes are deleted.**
- **The pass's whole gate**: `gate-pass-1221.log`, `gate exit 0` on
  `cd4a0e992`, nine of nine steps, release 24.5 minutes, 274,588 fixture
  requests and none missing; pushed. The six quarantined records were
  deleted on its proof, 1.3 GiB.
- **The corrected seat guard** was seen red with the parity seats put at
  three (`pass-1221/seat-test2.log`); `tools/guard.sh` green after.
- **The second commit's gate**: `gate-book-196.log`, a booking gate, red
  at its offline step on `8f574b371`: `test_handover`'s seat test held
  the count at four, which the pass's grep for the constant's name had
  not found. Moved to five in a third commit, and `gate-book-196b.log`
  is that commit's gate.

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5342 the group's voice, P28 | input, scoped; the client's second seat, `audio.rs` | `Play:` | the test, red on a garrisoned member beside one on the map |
| 5343 the gate lane | structure, whole; the fifth seat | a lane's wait a landing, 42.9 as found | where the waiting minutes go, off the logs on disk |
| 5317 the thirty-second | rules, whole; unseated, the first parity seat freed | its line as found | a lister of what the 256 games' lobbies cover |

## The gate

`gate-pass-1221.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end.
