# The pass of 2026-12-17: two side branches settled on a diff each, and five leaves read against each other

*2026-12-17 from 00:40 −05:00, the `steer` row on Fable 5.2. `commander`
(Opus 5.5, row 1e283904) handed over at `6148c9ec3` after eight landings
and the thirtieth's declaration off the pass of 2026-12-16, drained whole
(`gate-drain-1217.log`), no lane out: `Parity:` 238 of 240 whole, held out
230 of 232, `Play:` 18 of 26. The charter was the drain's opener and one
line from Ramon on this row: `codex/tracer-hygiene` is done too, and Neon
is still working but what it has banked can be settled. Decisions in entry
190. The pass spawned two readers (Opus 5.5, each by its transcript) and no
fork, and took six games. `pass-1217/` below is
`~/Library/Caches/attrition/pass-1217/`, outside both archives. The pass
before it is `2026-12-16-fable-pass-twenty-seventh.md`.*

## For Ramon

- **Both side branches are in.** Astra's tracer cleanup was held to the
  game itself: one file taken with the tracer before and after the merge,
  and the two records are equal on 15.7 million ranges.
- **Neon's three commits are in, with one thing I mended.** Its faster
  range reader skipped a malformed range where the old one stopped. "Zero
  change to what any gate proves" was written over that. I also added the
  test its own rule owed for the untraced walk.
- **Neon's tier-1 proposal is not ratified.** The file its table cites is
  in no tree and no cache. The anchors stand until it files it.
- **Neon measured beside the drain's whole gate.** That gate took 43
  minutes and lost 67 of admission. Its note says so.
- **The lanes waited 74 of 87 minutes a landing, 35 of them in gates.** A
  booking gate took 23 to 25 minutes beside four lanes and 10 to 16 beside
  two. Neon's reservation cut is aimed at exactly this; the next tranche
  measures it. I would read that number before a fifth seat.
- **Yours: the client's order.** The second seat takes the help text and
  the cursor (P23, P22). Saving from the menu (P25) and diplomacy in the
  window (P26) have no seat, and both are on the finish line.
- **Yours: Neon for sound** (P7, P20, P24, all in `audio.rs`).
- **Your game**, still: `cargo run --release -p client -- --record
  ~/play-1218.rcx --play` after `git pull` in the root checkout.
- **Stills**: https://cdn.ramonfabrega.com/attrition/pass-1217/ (seven).
- **The tranche**: nine sessions, 57.93 USD at list, 6.44 a landing.

## What was measured

| what | measured |
|---|---|
| the drain's gate (`gate-drain-1217.log`) | `gate exit 0` on `6148c9ec3`, HEAD = origin/main; whole, 9 of 9, 43.2 minutes, release 36.3; 273,240 fixture requests, none missing; admission 4,037.0 s summed, longest 1,158.9; host load 36.6 to 40.3 |
| the row (`handover.py reap 1e283904`) | the old row's watcher stopped, the row stopped and forgotten |
| the reap (`archive_reap.py delete gate-drain-1217.log`) | 46 files of run2467, run2469 and run2480 gone from `~/ron-quarantine/2026-12-16`, 6.4 GiB, unread through 273,240 requests |
| the lanes (`pass-1217/tranche.txt`) | 9 sessions over 9 items, 57.93 USD, 6.44 a landing; 86.9 minutes on the clock a session, 13.2 working and 73.8 waiting (own gate 35.3, other 17.1, suite 16.2, capture 3.2); 9 captures |
| the gates (`pass-1217/gates.txt`) | 8 logs, 201.5 minutes: seven booking gates at tier 1 (25.0, 23.9, 34.4 red, 25.9, 23.2, 16.3, 9.6 minutes) and the drain; admission 13,593.5 s summed; the four beside four lanes lost 1,440 to 2,894 s each, the two beside two lanes 82 and 156 |
| the pass's five ranges takes (`pass-1217/takes.log`) | run2502 (row 111, to 3,665), run2503 (row 131, to 4,016), run2504 (row 31, to 6,035), run2505 (row 21, to 14,206), run2506 (row 101, to 19,834): 00:42:47 to 00:56:54 behind Neon's three side-by-side measures; each `agree on every one` of the frames shared with its row's other takes (3,666, 4,017, 6,036, 14,207 and 12,254, 19,835 and 12,879) |
| the merged tracer against a take (`pass-1217/tracer-ab/takes.log`) | run2507, row 111's file again with `tracer.c` as merged (sha256 `937a7842…` where run2502's was `2f02efd8…`): 3,666 frames agree with run2502 and run2498; the ranges records equal on 256 sets, 15,663,920 ranges and 445,726,322 bytes, set headers and every entry's line, via, site and length; 9,764,957 ranges stand at another address, which is the heap's and is not compared |
| Astra's review (`pass-1217/astra-tracer-review.md`) | one reader, `claude-opus-5-5` on all 191 records of its transcript, 191 k tokens, 66 tool uses, 9.8 minutes; 12 findings: none blocks, 2 to fix after, 10 notes; about 2,700 randomized old-against-new cases with 0 differences, each comparison seen red on an injected fault |
| Neon's review (`pass-1217/neon-lab-review.md`) | one reader, `claude-opus-5-5` on all 285 records, 256 k tokens, 106 tool uses, 14.2 minutes; 13 findings: none blocks, 4 to fix after, 9 notes |
| the pass's mends to Neon's code (`pass-1217/neon-mends.mutate.log`) | 3 breaks, 3 held, none hung: the range check widened, red on a panic in `ranges_by_line`'s test; `guys_inc_time`'s filter changed, red on `state 1: untraced, traced` (units and guys part); two names of `STATE_LINES` swapped, red on the pairing's assert |
| the acts (`pass-1217/acts.log`) | 01:04 to 01:46, 42 minutes: 0 damaged, 0 standing; the fold 0.1 GiB of 0.2; the debug profile's clean 9.8 GiB; 129 → 140 GB free |
| the open rows (`pass-1217/score-*.txt`, `print-*.txt`) | row 111: 3,415 on units, ammo, deaths, guys, leaders and world, 159 ranges; row 131: 3,766 on leaders alone, 6 ranges, the next line 4,661; row 31: 5,785 on leaders, 1 range, every other line 5,786; row 21: 13,956 on leaders, 3 ranges, units 13,958; row 101: 19,584 on builds alone, 1 range, the next line 20,213 |
| the drift (`pass-1217/held-score.log`) | 135 tests green in 540 s (127 in 381 s at the pass before, the thirtieth's eight joined); `repin_held.py`: nothing moved |
| the draws battery (`pass-1217/battery-measure.log`) | nine lobbies as pinned |
| the seam walk (`pass-1217/held-seams.log`, `seam-table.txt`) | 30 tests green in 601 s; 240 walks, 5 open; no hook an open row enters and no whole row does |
| the rubric (`docs/audit/rubric.tsv`) | ported 751, replaced 331, open 558, unmoved; ages held 8 of 8, unit types seen 296 of 302 |
| the timings (`docs/audit/2026-10-15-suite-timings.txt`) | 18 stale tests timed; 3,211 tests, 13,468 s on the file's figures, from 3,193 and 13,223 |
| the inventory (`pass-1217/inventory.txt`) | exit 1 on four rows: the standing build trees 41.9 GiB of 40, Neon's old lane tree (`neon-gate-perf`) 17.1 of 10, the caches 35.5 of 20, the project 258.6 of 220; the archives 124.0 of 140, from 143.8; 139.9 GB free against a floor of 100 |
| the look (`pass-1217/look/look.log`, `tools/pass_look.sh`) | seven stills at `e6b103977`, each exit 0 in 1 to 2 s, `--logs` empty and empty after; uploaded |
| the week (`lore limits`) | 68 % at 01:00 −05:00; Fable's own 74 at 00:30; the reset 2026-12-19 11:00Z |

## The leaves, read against each other

| row | first parting | the leaf | what it shares |
|---|---|---|---|
| 31 (thirtieth) | 5,785, leaders | record 1, one `make_list` entry: ours empty (type −1), the original's type 425 | the field of row 21 |
| 21 (twenty-ninth) | 13,956, leaders | record 2, three `make_list` entries: ours holds at 313 what the original holds at 311 | the field of row 31 |
| 101 (twenty-ninth) | 19,584, builds | record 2000, `build_masks` 4144 against 4096: bits 0x10 and 0x20 in ours alone | none |
| 131 (thirtieth) | 3,766, leaders | record 1's `flags` byte 2 bit 0x40 in ours alone; record 6's `encrypt`, five values, four 500 more in ours and one 275 | none |
| 111 (thirtieth) | 3,415, six lines | the original holds one more death, ours one more unit (who 0, type 104) and a round still in flight | item 5289's note on a round that lands inside its tick |

Rows 31 and 21 take one seat, row 31 first, and open on a lister of the
list's writers (DECISIONS 165 §4). The thirtieth's three parted rows are
its three latest starts (ages 5, 7 and 8), as item 5288 found; two of the
three part on the leaders line, and so does row 21. Four of the five leaves
are a computer's own state, not a fight's.

## Rulings

- **A branch that changes the tracer is settled by a take against a take**
  (entry 190 §1): one file, the tracer before and after, the records
  compared field by field less the ranges' addresses.
- **`codex/tracer-hygiene` is settled** on that take and one reader (§1).
- **`neon/lab-1217` is settled to `141073774`**, with three mends (§2).
  What Neon committed after it waits.
- **A table a gate's list would move on is filed where a reader can open
  it** (§2): Neon's tier-1 coverage is not ratified, and
  `TIER1_CORE_HELD_OUT` stands.
- **Two rows that name one field take one seat** (§3), as 152 §2 has it:
  rows 31 and 21.
- **Four seats, as entry 189 §5** (§4): rows 101 and 31; the keys, and the
  help text with the cursor. The thirty-first waits behind the rows.
- **A mutant killed in the queue has no verdict** (§5): `mutate.py`'s
  timeout is of the run.
- **Parked 5288a to 5288c are minted** as items 5301 to 5303.

## The queue's items

| item | kind, mark | the score | first act |
|---|---|---|---|
| 5294 the twenty-ninth's row 101 from 19,584 | rules, scoped; the first parity seat | row 101's first parting | which writer set bits 0x10 and 0x20 of building 2000's `build_masks` on 19,583, on run2506 |
| 5301 the thirtieth's row 31 from 5,785 | rules, scoped; the second parity seat | row 31's first parting | a lister of `make_list`'s writers, then leader 1's entry on run2504 |
| 5302 its row 131 from 3,766 | rules, scoped; the first parity seat that frees | row 131's first parting | what gave who 6 the 500 on 3,765, on run2503 |
| 5297 the twenty-ninth's row 21 from 13,956 | rules, scoped; row 31's seat after it | row 21's first parting | the order of leader 2's three entries, on run2505 |
| 5303 the thirtieth's row 111 from 3,415 | rules, scoped; after row 131's | row 111's first parting | ours' round at `add_ammo_to_slot` against the death the original holds, on run2502 |
| 5300 the thirty-first | rules, whole; the parity seat after the rows | its line as found | declared on the twenty-ninth's recipe |
| 5299 the original's keys, P21 | input, scoped; the client's first seat | `Play:`, P21's K | the bindings nearest a whole game |
| 5304 the help text and the cursor, P23 and P22 | input, scoped; the client's second seat | `Play:` | the hover's text against the install's help strings |

## Built

- `tools/mutate.py`, `tools/resource_budget.py`: the timeout's clock
  stands while the budget's supervisor queues; `admitted after N s`; a
  mutant never admitted has no verdict. Six tests, five seen red on the
  old code and one through the real supervisor, seen red with the budget's
  line respelt.
- `tools/brief.py`: `landed_items`, `standing`. One test, seen red.
- `tools/guard.sh`: the driver's reflex runs `-p client --bins -- play::`.
  `test_guard_reflex.py` scans the client's queue readers; seen red.
- `tools/pass_look.sh`: the pass's seven stills and their upload.
- `crates/rondata`: `ranges_by_line` refuses a line past the fifteen;
  `the_state_lines_are_the_checksum_lines_first_twelve_in_order`;
  `a_recording_walks_the_same_states_traced_and_untraced`.
- `docs/audit/2026-11-13-suite-groups.json` at its old indent.
- `docs/ORACLE.md` and `docs/TEST_PERFORMANCE.md`: the settlement under
  Neon's two sections; this record; entry 190; the tracks' paragraph; the
  journal's entry; the queue; `docs/LOOP.md`'s clauses.
- `~/Library/Caches/attrition/handover/opener-neon-1218.md` and
  `opener-commander-1218.md`.

## Not done, and said

- **The pass merged a tip its author's own gate had found red**, and
  learned it from its own gate 27 minutes later. See "The gate".
- **No leaf was read past its print.** Each item's first act is a
  question, not an answer; the pass named no mechanism.
- **The `--no-run` build's peak is unmeasured** on the tree whose guard
  step no longer builds the sweeps' test binaries. The pass's own gate is
  the first log that shows it.
- **Astra's two fix-afters stand**: the launch order's argument lines are
  held by a harness in the cache alone, and one reset in
  `ranges.hook_sets` by no test.
- **The rebuilt tracer was held on a state take only.** No `@` script was
  driven through it, and the install's own `rontrace.dll.stamp` (built
  2026-11-11) matches neither tree; `longtrace.sh` refuses until
  `zsh tools/trace/build.sh <install>` is run.
- **Neon's side-by-side rates are in no document**: `lanes.py` lists its
  measures; the write-up is its own, owed.
- **The Wine page fault of item 5288 (parked 5288d) was not chased.** The
  pass's six takes ran behind Neon's three measures and none faulted.
- **Act 8's scan was not run**: the open count moved 7 → 8 on a citation
  (item 5298), and no item books a capture against the list.
- **A batch a lane edits under is still unseen** when the edit is put
  back before the mutant ends (parked 5293a).
- **Four rows of the inventory stand over budget**, the same four as the
  pass before less the archives; Neon's old lane tree is Neon's to leave.
- **The stills were read, two of seven**: a box of four at frame 3,294 and
  frame 20,000, where an enemy patrol stands in the idle human's city.
  Nothing was booked from them.

## The gate

`gate-pass-1217.log`, whole, on `6ea86c3bf`, with `--require-fixtures`:
**red**, exit 1, 27.4 minutes, 8 of 9 steps, on
`capture::readers::every_reader_of_a_path_opens_a_dump_through_the_door_or_names_its_reason`:
`trace/ranges.rs` held four raw opens against three listed. The fourth was
Neon's, a `std::fs::read` in the test of `ranges_by_line`, and it was in
the tip the pass settled. Neon's own whole gate had gone red on it at
00:59 (`gate-neon-lab-1217.log`) and its fix is `436a9f4b0`, two commits
past `141073774`. The reader ran no cargo and said so; the pass ran four
tests of the merge and the reflex, and the reflex does not run that lister
for the driver. Mended: Neon's own one line, and `capture::readers::` on
the driver's reflex line, seen red there on the tree without the fix.
**A side branch's banked tip is not a gated tip**: the pass asks
`gates.py` for the branch's own gates before it merges one.

`gate-pass-1217b.log`, whole, on the commit after, with
`--require-fixtures`. Its verdict is the log's last line, which
`handover.py push` reads before anything is pushed. The first gate's other
figures: admission 5.3 s over 670 leases, the host at 5.8 to 10.3 with no
lane and no lab measure beside it, release 21.9 minutes, the fixture audit
273,242 requests and none missing. Before each commit the pass ran
`tools/guard.sh` to its end (the queue's ledger, the offline suites, the
documents' guards 34 of 34, the handoff's tests, the client's play list 4
of 4), the tools' own suites for each file it touched and the four
`rondata` tests of the merge in release. Three guards refused a draft and
were right: `pass_look.sh` had no execute bit, the loop's section stood
past its ceiling, and entry 190 had no index row.

## The tracks' paragraph, retired from `docs/TRACKS.md` at the pass of 2026-12-18, second

**At the pass of 2026-12-17** (entry 190): **checksum** — parity 238 of 240, held out 230 of 232: eight landings took the
twenty-ninth from 5 to 6 of 8 (row 61 whole in two; rows 101 and 21 moved 6,956 and 1,953 states) and declared the thirtieth,
5 of 8 whole as found (items 5288 to 5298); the pass took the five open rows' ranges (runs 2502 to 2506) and read the leaves
against each other: rows 31 and 21 are one field, a computer's `make_list`, row 101 two bits of one building's
`build_masks`, row 131 a leader's flag beside 500 of another's stores, row 111 a blow a tick sooner in theirs; the
thirty-first waits behind them; **play** — 18 of 26: the tranche held P2 to P6 and P8 to P19 and answered 16 of the
original's 416 keys; the second seat takes the help text and the cursor, and saving and diplomacy in the window have no
seat; **renderer** — no seat; seven stills drawn and two read; **the loop** — Astra's tracer branch settled on a take
against a take (15,663,920 ranges equal) and Neon's lab on a reader with three mends; Neon's tier-1 table is not ratified,
its summary in no file; a lane waited 73.8 of 86.9 minutes a landing and a booking gate took 23 to 26 minutes beside four
lanes against 13.8 alone; a mutant killed in the budget's queue has no verdict.
