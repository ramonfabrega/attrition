# The pass of 2026-12-17, fourth: two of Neon's branches settled on a reader each, and a stop of seven that nobody chose

*2026-12-17 from 13:05 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5, row 914e68d7) handed over at `ec6f4ace1` after seven landings
off the pass of 2026-12-17, third, drained whole (`gate-drain-1220.log`),
no lane out: `Parity:` 247 of 248 whole, held out 239 of 240, `Play:` 20 of
26. The charter was the drain's opener; Ramon was on the row from about
13:25 and his words are in "Rulings". Decisions in entry 193. The pass
spawned two Opus 5.5 readers and no fork, and took no game.
`pass-1220/` below is `~/Library/Caches/attrition/pass-1220/`, outside both
archives. The pass before it is `2026-12-17-fable-pass-thirtieth.md`.*

## For Ramon

- **Nothing closed; 247 of 248 games whole, four rows open.** Row 57
  moved twice. Each open row's fault is on its lane's desk.
- **Neon's two runs are merged**, each on an Opus reader's report, and
  nothing blocked. Sound is in. Its reader found two misreadings of the
  original; they are play rows now, and Neon's by your word.
- **Until Neon lands the first of them you hear every fight on the map**,
  the computers' in the fog among them.
- **`Play:` reads 23 of 28**: three sound rows held, two rows added.
- **Tranches go back to twenty landings.** Seven was the pass's own
  copying error, four tranches long (entry 193 §6).
- **Diplomacy in the window takes a seat now**, ahead of the keys.
- **Your game**: `git pull` in the root checkout, then `cargo run
  --release -p client -- --record ~/play-1220.rcx --play`. Ten minutes;
  say what broke or annoyed you.
- **Neon**: clear it and paste `Read
  ~/Library/Caches/attrition/handover/opener-neon-1221.md and follow it.`
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1220/ (seven,
  each identical to the last pass's).
- **The week**: 78 % at 14:11 −05:00, Fable's own 89; both reset
  2026-12-19 11:00Z. This pass took about three points of Fable's.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1220.log`) | `gate exit 0` on `ec6f4ace1`, HEAD = origin/main; whole, 9 of 9, 32.1 minutes, release 25.9; 274,426 fixture requests, none missing; admission 9.2 s summed over 687 leases |
| the row (`handover.py reap 914e68d7`) | the old row's watcher stopped (pid 54331), the row stopped and forgotten |
| the reap (`archive_reap.py`) | run2508's record gone from `~/ron-quarantine/2026-12-17`, 0.2 GiB, unread through 274,426 requests; run2520's, superseded by run2521, quarantined for this pass's gate to prove |
| the lanes (`pass-1220/tranche.txt`) | 7 sessions over 7 items, 32.54 USD, 4.65 a landing; 44.1 minutes on the clock a session, 9.6 working and 34.5 waiting (own gate 21.7, script 6.3, suite 4.6, other 1.2, capture 0.7); 1 capture, item 5321's; no DEEP |
| the gates (`pass-1220/gates.txt`) | 10 logs, 129.2 minutes: three booking gates at tier 1, green (18.2 beside four building lanes, 23.9 beside four, 30.3 beside two and Neon's lane gate; admission 55.5, 518.1 and 634.5 s summed, longest 123.6), the drain, and Neon's five lane gates, four red on its own play pin as its fence has them |
| Neon's own whole gate (`gate-neon-lab-1220.log`) | `gate exit 0` on `020ba22cb` at 13:36, release 24.8 minutes, with `--require-fixtures` |
| the readers (`pass-1220/neon-sound-review.md`, `neon-lab-review.md`) | Opus 5.5, from the refs: 201 k tokens and 8.1 minutes on sound (13 findings, 6 to mend, 10 spot checks of `docs/FORMATS.md`: 7 supported, 1 contradicted, 1 wrongly left open, 1 partly); 180 k and 6.7 minutes on run 2 (15 findings, 3 to mend); neither blocks |
| the guards on the merged tree (`pass-1220/guard-a.log`, `guard-b.log`) | red on the first merge, `the_blind_list_is_the_pinned_residue` (354 never against 353 pinned, one journal line); green after the pass's amendments |
| the key tables (`play::keys`, a scratch read of the executable) | 416 entries with a positive key, 13 of them a bare modifier on an unbound entry, each plain entry's `default_mouse` 0; 3 entries with key 0 and a mouse code (102: 5, 145: 1, 146: 2); the pin (56, 403); seen red at `(2, 3)` against `(1, 1)` and `(56, 416)` against the pin |
| the acts (`pass-1220/acts.log`) | 13:36 to 14:10, 34 minutes: 0 damaged, 0 standing; the fold 0.0 GiB of 0.1; the debug profile's clean 6 GiB; 113 → 119 GB free |
| the open rows (`pass-1220/score-*.txt`, `print-*.txt`) | row 57: 11,912 on groups, 1 range; row 157: 23,583 on units, 1 range; row 37: 11,513 on units, groups, guys, leaders and world, 1,876 ranges; row 111: 4,554 on units, deaths, guys, leaders and world, 38 ranges |
| the drift (`pass-1220/held-score.log`) | 143 tests green in 472 s; `repin_held.py`: nothing moved |
| the draws battery (`pass-1220/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1220/held-seams.log`, `seam-table.txt`) | 31 tests green in 518 s; 248 walks, 4 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 1 untimed test timed, the pass's own; 3,228 tests, 13,648 s |
| the inventory (`pass-1220/inventory.txt`) | exit 1 on the same four rows: the standing build trees 43.6 GiB of 40, Neon's old lane tree (`neon-gate-perf`) 17.1 of 10, the caches 36.3 of 20, the project 268.7 of 220; the archives 124.7 of 140; 119.1 GB free against a floor of 100 |
| act 8's scan | not run: the blind list's open count stands at 16 and no item books a capture against it |
| the ledger (`tools/ledger.py`) | 0 open ratified rows; no `FABLE:` marker added by the tranche |
| the freeze (`pass-1220/freeze-acts.log`) | 0 logs frozen, 34 skipped as changed inside 24 hours |
| the side branches | `codex/tracer-hygiene` at `b545c2211` and `codex/gate-receipts` at `0222dd29a`: each unmoved, merged and clean |
| the look (`pass-1220/look/look.log`) | seven stills at `236867961`, each exit 0 in 0 to 2 s, `--logs` empty after; uploaded; each `cmp`-equal to the pass before's still of its name; none read |
| the console (`tools/gamelog/away.sh`) | a person 852 s before, at 13:18: no game was launched, and none was owed |
| the week (`lore limits`) | 76 % at 13:05 −05:00 and Fable's own 86; 78 and 89 at 14:11; the reset 2026-12-19 11:00Z |

## The leaves, as they stand

| row | first parting | the leaf |
|---|---|---|
| 57 (thirty-first) | 11,912, groups | record 128 of who 2: `ox`/`oy` (31,224, 37,416) in ours against (29,976, 38,232), `order_num` 1 against 2, `facing` 0 against 1. 1 range |
| 157 (thirty-first) | 23,583, units | who 2's boat `2/98`: `idle` −81 in ours, −80 in the original. 1 range |
| 37 (thirty-first) | 11,513, five lines | 1,876 ranges, 61,133 unit ranges in ours against 60,857; as item 5315 reads |
| 111 (thirtieth) | 4,554, five lines | the original holds who 6's unit 92 (type 104, uid 263, `damage` 59 of `myhits` 180) and ours does not; 38 ranges. The uid and hits are the new print's |

No two share a field, as at the pass before. Rows 57 and 157 are each one
range now. The pass named no mechanism for any.

## Rulings

- **A settlement runs the guards on the merged tree before its reader**
  (entry 193 §1).
- **The sound reader's two misreadings are rows P27 and P28**, read at
  the address; `Play:` 23 of 28 (§1). **They are Neon's**, Ramon's word.
- **Run 2 changes nothing a gate proves**; its four fix-afters are
  Neon's; the tier-1 table is filed, not ratified (§2).
- **P21's M is 403** (§3).
- **A lone range is printed with ours' name for it and its uid** (§4).
- **Diplomacy takes the client's second seat; the keys wait** (§5).
- **A tranche stops at the backstop, twenty**; Ramon's word against a
  seven four openers had copied (§6).

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5323 the thirty-first's row 57 from 11,912 | rules, scoped; the first parity seat | row 57's first parting | what set record 128's march on 11,911 in the original, off run2521 |
| 5322 its row 157 from 23,583 | rules, scoped; the second parity seat | row 157's first parting | the trace's draws and coverage for `2/98` on 23,583, then a packet |
| 5315 its row 37 from 11,513 | rules, scoped; the next seat freed | row 37's first parting | what who 2 ordered on 11,512 in the original |
| 5311 the thirtieth's row 111 from 4,554 | rules, scoped; after 5315 | row 111's first parting | what killed `6/92` in ours by 4,553 |
| 5317 the thirty-second | rules, whole; at two rows or fewer open | its line as found | declared on the twenty-ninth's recipe |
| 5312 the cursor, P22 | input, scoped; the client's first seat, `main.rs` | `Play:` | the enemy arm's reach |
| 5325 diplomacy in the window, P26 | input, scoped; the client's second seat | `Play:` | what the original's window offers and which orders it mints |
| 5324 the original's keys, P21 from 56 of 403 | input, scoped; the next client seat freed | P21's K | the unit cycles |

## Built

- `crates/rondata/src/checksum/playback/window.rs`: `Sites`, the lone
  range's note, and `a_lone_range_is_read_by_its_call_site`, seen red.
- `crates/client/src/play/keys.rs`: `pressable`, the pin (56, 403), the
  lister's test widened, seen red. `docs/CLIENT_INPUT.md` §47.5, and its
  stub pool refilled to §56.
- `docs/PLAY.md`: rows P27 and P28, P21's cell, §3 rewritten to what
  stands. `docs/FORMATS.md`: two sound claims amended in place.
  `docs/TEST_PERFORMANCE.md`: the pass's verdict put back, struck.
- The two merges and Neon's verdict commit; one journal line of Neon's.
- This record; entry 193; the tracks' paragraph (the pass of
  2026-12-14's retired to its record); the journal's entry; the queue;
  one clause of `docs/LOOP.md`'s act 13, two stories trimmed to hold the
  section under its ceiling.
- `~/Library/Caches/attrition/handover/opener-neon-1221.md` and
  `opener-commander-1221.md`.

## Not done, and said

- **No leaf was read past its print.**
- **Neither of Neon's branches was run by a reader**; both readings are
  from the refs. The pass ran the client's `play::` and `audio::` tests
  on the merged tree (12 green) and the whole gate below.
- **Neon's fix-afters stand open**: four in the gate and the caches, the
  sound list, and rows P27 and P28. The older differential test of the
  incremental indices checks nothing of them until the third is done.
- **The reader's window round the camera was not read by the pass**:
  `is_seen` was, `localize_sound`'s numbers were not.
- **The three mouse-bound entries' names were not looked up.**
- **No still was read**; each is the pass before's to the byte.
- **No person has played the client since 2026-11-25.**
- **Astra's doc trim**: Ramon named `codex/tracer-hygiene`; that branch
  is at its settled tip, clean, and no other tree or ref holds a trim.
- **Four rows of the inventory stand over budget**, the same four.
- **The Wine page fault of item 5288 was not chased.**

## The gate

`gate-pass-1220.log`, whole, on the pass's commit, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. Before the commit the
pass ran `tools/guard.sh` to its end.
