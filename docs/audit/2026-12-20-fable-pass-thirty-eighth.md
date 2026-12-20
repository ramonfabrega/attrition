# The pass of 2026-12-20, third: the original never asks hit points, a row that fell twice on the arms beside its fix, and a gate that skipped the battery its booking closed

*2026-12-20 from 17:42 −05:00, the `steer` row (b00f5481) on Fable 5.2.
`commander` (Opus 5.5, row 060e4f96) handed over at `594ec5409` after
thirteen landings, drained whole (`gate-drain-1228.log`), no lane out:
`Parity:` 280 of 280, held out 272 of 272. The charter was the handoff's
five rows for the pass. Decisions in entry 203. It spawned eleven Opus
5.5 agents (`claude-opus-5-5` by each transcript, `lore spawns`; 61.55
USD at list) and took no game. `pass-1228/` below is
`~/Library/Caches/attrition/pass-1228/`, outside both archives. The pass
before it is `2026-12-20-fable-pass-thirty-seventh.md`.*

## For Ramon

- **No score moved in the pass.** Every one of the 280 games agrees
  with the original, as the tranche left it.
- **The four fixes that closed row 29 were one mistake, and it is in
  169 more places.** Ours asks "does this unit have hit points left"
  where the original asks "is this unit's slot in use". Five readers
  checked all 237 places ours asks it. The original asks about hit
  points at none of them.
- **I tried the one-line fix and it holds.** With the question changed
  everywhere at once, all 280 games still agree. Six small tests fail
  and need reading. I reverted it; it is the next item for a parity
  seat, not a pass's change.
- **It changes no score today.** The two questions differ only for a
  unit that changes sides or a damaged leader whose hit points were
  rescaled. No game on disk reaches one at these places. The next
  battery might.
- **One client row went back down** (a left click during a right
  drag). It has now fallen at two passes running, each time on a case
  next to the one just fixed. The next item rebuilds it the way the
  original holds it, as one small state, so it stops.
- **The pass cost 61.55 USD in readers and builders**, against 76.22
  for the thirteen landings it read. Twenty-odd of that was the sweep
  of 237 places, which is not a cost every pass has.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1228/ . The
  five `drive-` ones show the right-press fix from this tranche.
- **Yours, unchanged**: option −1's two entries (CLIENT_INPUT §92.1),
  the thirty-fifth's shape until its declaration, the fifth seat's
  item, the survey's line, Astra's three trees.
- **The tranche**: thirteen landings in 6.1 hours, 76.22 USD at list,
  5.86 a landing. The week read 23 % and Fable's own 14 at 18:31
  −05:00; both reset 2026-12-26 11:00Z.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1228.log`) | `gate exit 0` on `594ec5409`, HEAD = origin/main; whole, 9 of 9, 31.0 minutes |
| the row (`handover.py reap 060e4f96`) | the commander's row stopped and forgotten, its watcher stopped; no lane row and no builder tree stood |
| the lanes (`gates/tranche-1227-landings.txt`) | 13 sessions over 13 items, 76.22 USD, 5.86 a landing; 54.8 minutes on the clock a session, 12.8 working and 42.1 waiting (gate 31.2); no DEEP; 2 captures |
| the gates (`tools/gates.py --since gate-pass-1227.log`) | 13 logs, 255.4 minutes: 1 whole, 12 scoped; 3 red, 1 stopped; admission 3,644.5 s summed, longest 526.0 |
| the loaded red (`gates/load-past-100-gate-book-5445-5449.txt`) | the offline step red at load 134.5, run again after 235 s at load 15.8, and red again on `test_mutate` |
| the acts (`pass-1228/acts.log`) | 17:44 to 18:18, every step exit 0: 0 damaged, 0 standing; the fold 0.6 GiB of 0.7; this tree's debug profile cleaned, 11.7 GiB; 118 → 129 GB free |
| the open rows | none: `rows.tsv` holds a comment line |
| the drift (`held-score.log`) | 167 tests green in 467 s; `repin_held.py`: nothing moved |
| the draws battery (`battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`held-seams.log`, `seam-table.txt`) | 34 tests green in 498 s; 272 walks, 0 open |
| the rubric (`docs/audit/rubric.tsv`) | ported 752, replaced 331, open 557, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings | 0 untimed; 3,303 tests, 6,758 s |
| the inventory (`inventory.txt`) | exit 0: the project 215.7 GiB of 220, the archives 127.1 of 140, the caches 21.0 of 23, the standing build trees 23.6 of 40; 129.7 GB free against a floor of 100 |
| the sweep (`gates/pass-1228-sweep-s{1,2,3,4,5}.tsv`) | 237 production `.alive()` sites under `crates/sim/src`, a row a site: the slot's bit 169, no test 41, the map alone 11, something else 5, no counterpart 11, hit points 0 |
| the probe (`probe.log`, `probe-rondata.log`, `probe-sim.log`) | `Unit::alive` answering the slot's bit, built alone and reverted: 172 of 172 score tests green in 537 s (every held-out battery, the sample, the value sweep); the sim's own tests 3,176 green, 6 red |
| the look (`look/look.log`, `look/drive.txt`) | 13 stills; the 8 standard ones the last pass's to the byte; `right-empty.drive`: the box runs from the left press, (760, 480) to (900, 600), and holds the Scout alone |
| the ledger (`tools/ledger.py --count`) | 4 open at the start by the tool, 3 by the handoff: item 5448's row was built and not struck; 3 after the strike; 8 after the pass's five |
| act 8's scan | not run: the open count stands at 29 and no item books a capture against the list (entry 175 §6) |
| the side branches | `codex/client-fidelity`, `codex/gate-receipts`, `codex/sample-target-tracking`, `codex/tracer-hygiene`: as the last pass left them. The gate lane's tree stands detached on the drain's tip. Nothing to settle |
| the checks on the pass's commit | the guards green (`guard-2.log`; the first run red on an item naming one of ours' functions as the original's); the offline suite 1,530 green in 220 s; clippy and the format check clean |
| the freeze (`freeze.log`, `listing.txt`) | the listing: 934 whole, 1,214 setup, 606 sums, 4 unread, 1 `asked` (run2691's take, which the old listing called unread); 3 logs frozen, 0.06 GiB freed, 2 skipped; 124 GB free after |
| the pass's gate (`gates/gate-pass-1228.log`) | whole, with `--require-fixtures`, on the commit that holds this line; its verdict is the log's last line, and the handover's push refuses a red |
| the agents (`lore spawns`) | 11, all `claude-opus-5-5`, 0 partial; 61.55 USD at list |
| the windows (`lore limits`) | the week 20 % and Fable's 12 at 17:09 −05:00 (the driver's); 23 and 14 at 18:31 |

## The readers

Three Opus 5.5 readers by crate, reading only, and five more on the
sweep, each with a report it appended to as it went. The reports are
whole beside the gate logs,
`~/Library/Caches/attrition/gates/pass-1228-reader-{a,b,c}.md` and
`pass-1228-sweep-s{1,2,3,4,5}.tsv`.

| reader | range | tokens, minutes | checked | verdict |
|---|---|---|---|---|
| A, the sim's landings (items 5444, 5449, 5450, 5451, 5452, 5453, 5405, 5424) | `f4de75b19..594ec5409` under `crates/sim` | 319 k, 12.0 | 42 sites at the address | nothing blocks; 5 fix-after, 3 notes |
| B, the harness and the tools | the same range under `crates/rondata` and `tools` | 215 k, 6.9 | 22 claims: every moved pin and tool count | nothing blocks; 2 fix-after, 8 notes |
| C, the client's rows (items 5445, 5446, 5447, 5448) | those items' commits | 240 k, 11.7 | 35 arms of the original's handlers | four findings on F09 block its state; 2 fix-after, 2 `FABLE:`, 1 note |
| S1 to S5, the sweep | 47, 47, 53, 55 and 35 sites | 245, 210, 230, 228 and 189 k; 6.5 to 10.4 | 237 sites, none left unread | hit points asked at none |

**What each found, cut to what changes something:**

- **A.** Every site the eight items changed matches the original's gate
  at its address. The misses are beside them again: five callers of the
  collider still pass it through `alive()` before a test of the slot's
  bit, and the lister marks them agreeing; three siblings of item 5451's
  site ask hit points where the original asks the bit. Both are rows of
  the sweep's family.
- **B.** Every number the tranche booked holds. The booking that closed
  row 29 moved its battery to the gate's closed list in the same commit,
  so that booking's gate ran neither the row nor its merge pin. F09's
  seven rows live in a journal's table and no constant holds them.
- **C.** Item 5447 answered the last pass's three findings on F10. F09
  parts on four arms beside the one item 5448 mended. The reveal's −167
  on F05 was measured without the owner byte; against the click as built
  the reader counts 152.
- **The sweep.** The original asks the slot's bit, often with the map
  beside it. The inputs that part the two sides are a copy made when a
  unit changes sides and a captain rescaled under its damage; a unit
  killed earlier in the same tick does not, because the slot closes in
  the same call. Three rows are not liveness at all: a carrier counts
  the planes homed on it and its queue, the garrison's inbound walk
  counts workers alone, and the scout reads a leader's flag.

**What the pass read again at the address**: the head of
`ObjectData::is_in_range` :18; `ObjectData::num_aircraft_here` :24 to
:26 and :56 to :57; `Unit::come_out` :673 to :680; `Console::down` :65
to :69 and :84 to :105; `Console::on_right_up` :84;
`Console::on_left_up`'s four writes of `dragging`; and
`Console::is_dragging_formation` :21; and ours at each
(`combat/fight/stats.rs` :881, `air/carrier_queue.rs` :77 and :112,
`units/garrison.rs` :615, `client/src/main.rs`). Each is as the reader
wrote it. Everything marked `FABLE:` or fix-after is the readers' alone.

## Rulings

- **A unit's liveness is the slot's bit, and the family is one item**
  (entry 203 §2). A spelling two landings have each mended at one site
  is read at every site before a third.
- **F09 is Divergent; F10 stays Provisional and F05 Divergent** (§3).
  An arm a section lists as not established, whose answer is a line of
  the original's own handler, is a counterexample. A row whose question
  is one field of the original's is built as that field.
- **A tier-1 gate leaves a closed battery to tier 2 only once the
  pushed tree lists it** (§4).
- **A log a test asks for and does not read is `asked`, never
  `unread`** (§5).
- **Five rows are RATIFIED on the ledger and eleven are `FABLE:`**
  (§6); item 5448's row is struck.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5425 the thirty-fifth | rules, whole; the first parity seat | its line as found | the lister, red on a placeholder |
| 5454 the liveness family | rules, whole; the second parity seat | the ledger 8 → 6; the lister's count | the lister's family, a row a site, red on a site with no row |
| 5455 F09 as the original's field | input, scoped; the client's first seat | divergent 8 → 7 | the four handlers' arms on `dragging` as one table |
| 5456 the building score's gate on the screen | input, scoped; the client's second seat | `LEFT_CLICK_AGREED` past 4,940 | the original's function on run1164's packet |

## Built

Each seen red first; the red logs are in `pass-1228/`.

- `tools/release_gate.py`, `tools/explore/test_release_gate.py`:
  `closed_prefixes_in`, `pushed_closed_prefixes` and
  `settled_closed_prefixes` (one test; `closed-list-red.log`, the
  assertion red on a perturbed build).
- `tools/trace/sums.py`, `tools/trace/freeze.py`, `tools/pass_freeze.sh`,
  `tools/test_trace_sums.py`: the door's requests in the listing, the
  `asked` class, a scan for raw opens (builder T2;
  `gates/pass-1228-builder-t2.md`).
- `tools/book.py`, `tools/explore/test_book.py`: three refusals,
  `--check` and `--rev`, each of the tranche's slips replayed red
  (builder T3; `gates/pass-1228-builder-t3.md`).
- `tools/explore/test_wall_clock.py` and the tests it lists;
  `tools/mutate.py` takes a clock (builder T1;
  `gates/pass-1228-builder-t1.md`).
- `tools/drives/right-empty.drive`: five stills.
- `crates/client/src/play/fidelity.rs`: `COUNTS` 6, 10, 8, 13, 2, with
  row F09 of `docs/CLIENT_FIDELITY.md`.
- `docs/audit/2026-11-28-readings-1128.md`: A-13's right-press row
  struck, A-14's five ratified rows and eleven `FABLE:` rows; the count
  3 → 8.
- `docs/LOOP.md`: four clauses (the booking's refusals and the closed
  list, a spelling mended twice, a row built as the original's field,
  the freeze's `asked` class).
- `docs/CLIENT_INPUT.md`: stubs §97 and §98.
- This record; entry 203 and its index row; the tracks' paragraph; the
  journal's entry; the queue; the rubric's row.
- `~/Library/Caches/attrition/handover/opener-commander-1228.md`.

## Not done, and said

- **The flip is not built.** The pass built it alone, scored it and
  reverted it. Six unit tests fail under it and the pass read none of
  them.
- **Of the sweep's 237 rows the pass read three at the address.** The
  other 234 are one reader each.
- **The load that reddened the offline tests was not reproduced.**
  Builder T1's 32 busy loops read 70 to 85 and the original tests stayed
  green. Its eighteen mends rest on the argument; two of its ten
  perturbations passed the original tests.
- **Five wall-clock sites are pinned, not mended.**
- **`book.py` checks five score lines against their pins**, not the
  others, and not the handoff's line count.
- **Two of F09's four arms are the reader's**: another slot's
  selection, through the listing, and the unmoved click.
- **No fix-after in product code was built.**
- **The readers ran no test**, but for the builders' own.
- **No record was quarantined**: the archives stand at 127.1 GiB of
  140.
- **The stills were not read against a photograph.** One was looked at,
  the box under the right press.
