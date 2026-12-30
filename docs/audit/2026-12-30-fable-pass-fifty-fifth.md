# The pass of 2026-12-30, fifty-fifth: four landings on the tests read, eight more old tests out of a landing's gate, and a kept verdict that waits on its record

*2026-12-30 from 16:05 −05:00, the `steer` row (a487845a) on Fable 5.2,
called by supply: the queue held no item on the tests. `commander`
(cccf4d29, Opus 5.6) drained the third tranche on the tests after four
landings and gated it whole at `ef2d9eb52` (`gate-drain-1251.log`). The
pass spawned five Opus 5.6 agents (four readers, one builder) and no
fork, and took no game of the original. `pass-1252/` below is
`~/Library/Caches/attrition/pass-1252/`, outside both archives. The
ordinary pass before it is `2026-12-30-fable-pass-fifty-fourth.md`.
Decisions in entry 227.*

## For Ramon

- **Parity is 376 of 376, no row is open, and no booked number is
  wrong.** No score moved. The tranche and the pass changed no rule of
  the simulation or the client: both are the tests and the gate's
  tools.
- **Your one open choice is now worth a gate a landing** (227 §5). A
  rules landing is gated twice today, by its lane and at the merge,
  because the lane's whole gate is the one place a landing meets the
  263 old score tests. Walk dense where a branch moves the sim (190 s
  more of walk) and they leave, the lane gates on its own tests, and
  the gate at the merge is the landing's one, which is what you ruled
  on 2026-12-29. I would take it. Until you say, both stay.
- **Your yes to keeping a verdict is not used yet, and I can now say
  what it is worth** (227 §3). The record does not yet say three
  things that forbid keeping, a failed run among them. Once it does,
  only rondata's library shortens a gate, and only kept by process:
  6,999 of 7,048 CPU-seconds on a landing that moves nothing it reads,
  which is every client landing. Two items build it, the second with
  the keeping off until a pass has read it.
- **Eight minutes for a landing that moves the sim is not there**
  (227 §4). With every old test gone the walk and the library are
  about a quarter of an hour. What is left then is the speed of the
  tick, which you said you would be asked about.
- **Twenty-nine old tests are out of a landing's gate, eight more**,
  on two readers' line-for-line tables. One table in
  `tools/release_gate.py` puts them back.
- **I kept the subject on the tests**: a landing of this tranche
  waited 64.8 minutes, the number that paused general work. Four
  items, all scoped. I would turn back to parity and the client once
  the second of the two verdict items has been read; say so sooner if
  you want it sooner.
- **Still yours**: Neon's and Astra's lines to paste; the stills'
  upload of the pass before; the Options window's difficulty; the two
  faults of the original's left uncopied; the twelve games played on
  the wrong files; `CLAUDE.md`'s `timeout` clause; `notify-cmd`;
  `Attrition.app`, as built from 481b08811.
- The four landings: 32.54 USD of list price, 8.13 a landing; four
  gates, two of them a lane's red on the commander's lines alone.

## What was measured

| | |
|---|---|
| the four landings (`gates/tranche-1251.txt`) | 32.54 USD over 4 sessions, 8.13 a landing (6.86 over the twenty before); 64.8 minutes of waiting a landing (108.0); all four sessions past 300 thousand tokens, 5780 at 390; no capture |
| their gates (`gates.py --since gate-pass-1250.log`) | four: one whole, one scoped at tier 1, two a lane's; 147.6 minutes; the scoped booking gate's release step 23.9 minutes beside three lanes with a cold walk of 473 s in it, the drain's whole one 39.3 with 594 s of cold dense walk |
| the drain's library by family (`pass-1252/STATE.md`; the gate's own `measurements.jsonl`) | 15,979 CPU-seconds: the 21 old tests of 226, 2,744; item 5774's seven, 492; `coverage`'s compared pin, 1,778; the 263 scores, 4,629 (250 of them a tier-1 gate's skips, 4,409); the 140 readers of rows, 39; the other 3,423 tests, 6,166 |
| the library packed (reader d, off the host's ledger; estimates) | at twelve seats of its own 1,400 s, 1,154 less the 21, 992 less `coverage`'s pin, 600 less the scores; as a gate is built 1,729, 1,483, 1,322, and then the binaries beside it end later, 1,005 s; with seats without end about 245 |
| the seats (reader d, measured) | the drain held 12 seats for 1,091 s, 13 for 124, 14 for 35, 15 for 168 and 16 for 115, alone on the host; the morning's gate never passed 12; 15,970 CPU-seconds for 15,296 on 1.002 times the instructions |
| a verdict by process (the pass; `pass-1252/STATE.md`) | a tier-1 booking gate's library less 227 §2's moves: 1,047 units, 7,048 CPU-seconds; the units holding a marked test or one that lists the temporary directory: 32, 49 |
| the offline step (the drain's `offline.log`) | 45 runs, 655 s summed, 3.5 minutes at six jobs; one module of 137 tests 168 s |
| the held-out rows (`pass-1252/held-score.log`) | the 46 batteries' readers pass dense in 820 s, 368 walked whole; no row open; `repin_held.py` prints "nothing moved" |
| the draws battery (`pass-1252/acts.log`) | nine games as pinned |
| the seams (`pass-1252/seam-table.txt`) | 370 walks, none open, no hook an open row alone enters |
| the rubric (`pass-1252/rubric.txt`) | unmoved in every cell: ported 751, replaced by design 331, open 559 of 3,611, lockstep bytes 78.1 % |
| the suite (`docs/audit/2026-10-15-suite-timings.txt`) | 3,754 tests, 9,409 s (3,750 and 9,409); four untimed tests timed, and the tests that read rows, the windows' reader among them, left out of the file by design (226 §3) |
| the disk (`pass-1252/inventory.txt`) | 120 GB free after the acts cleared the debug profile (7.6 GiB); the archives 141.1 GiB of 140, the twelve wrong-file games; the caches 29.9 of 30 and the build trees 34.4 of 40; the project 239.2 of 245; the compressor stopped one `afsctool` that hung on an old pass's cache, exit 3, and went on |
| the pass's gate | whole, on the pass's commit, `gates/gate-pass-1252.log`: the first gate to run the twenty-nine as the whole gates' alone, the windows' reader at its old test's width and the two bare windows held by name; its lines and its exit are the log's, and the handover reads them |

No still was drawn: no file of `crates/client`, `crates/render` or
`crates/sim` moved between `02d130504` and `ef2d9eb52`. Act 8's scan
was not run: the blind list's open count stood at 53. No outside
branch moved (`neon/gate-1229` at `b5d7aae1f`, the `codex/*` branches
as settled), so act 13 settled nothing.

## The readers

Four Opus 5.6 readers, a landing each
(`gates/pass-1252-reader-{a..d}.md`), each given the question the
pass had to rule on as its floor: 0 `BLOCKS`, 20 `FIX-AFTER`, 0
`UNSETTLED`, 12 notes. No fork read them again; the pass opened the
lines §2 of the entry rests on (`walk.rs`, where the stride is handed
to the sums' rider alone; `held_forty_sixth.rs`, the old orders
test's last frame beside the reader's `asked_to`) and read the
builder's diff of the gate before merging it.

| reader | landing | what it found first |
|---|---|---|
| a | 5774 | all seven old tests move, no assertion not held; two cells of the journal's table of mutants could not have come from the code; a run named as off its tick is pinned to no tick |
| b | 5780 | the compared pin moves once the guard knows its class: the guard took the reader as a key and the old test beside a stranger; a scoped booking gate that does not widen was walking 260 windows at one seat; item 5780a's pattern matches 0 of 436 lines, and has since item 4072 |
| c | 5778 | no verdict may be kept yet: the record is silent on an opaque child, a marked test and a red run; the environment is filed by prefix; a record made at one kind of gate serves no other; only rondata's library shortens a gate, by process |
| d | 5779 | the gate breaks its own `LEND_TO` between the binaries beside the library, 441 s of 1,674 past twelve; the 683 CPU-seconds are the seats' cost and not work; the tail is eight tests the timings file has at 0.01 s |

## Rulings

Entry 227: §1 what the readers found; §2 the eight old tests that
leave a landing's gate, and the class of `coverage`'s reader; §3 no
verdict kept yet, the four conditions, and what keeping by process is
worth; §4 what stands between a landing's gate and eight minutes; §5
the subject, the four items and what waits on Ramon; §6 what was not
done. The driver's ruling of `LEND_TO` at twelve (item 5779a) stands.

## Built

- Builder T (`gates/pass-1252-builder-t.md`, merge `0093895ca`), six
  mends each seen red first, with twenty-one mutants of its own mends
  each red: the eight rows, 21 → 29; `WINDOWS_READERS`, the class of
  a reader of the run's own rows, held to the source at its whole
  path, to the runner's last places, to its old test's judge and to
  its one pair; a lane's `coverage::` keeps the reader and the old
  test runs by its own name; the reader is left wherever a gate
  leaves the timed tests, and has its old test's profile row; item
  5780a's pattern, its test fed lines of the file; and the two bare
  windows by name, red as exit 104 in a gate that leaves no widening
  out, and checked off the source in the offline step. No file under
  `crates/`.
- The pass: entry 227; the queue, with items 5781 to 5784 minted and
  5766 set behind 5784; the journal's entry.

## Not done

- **No mutant was run by the pass.** §2 rests on readers a and b,
  the lanes' own runs, and the lines the pass opened.
- **No real gate had run the builder's mends when they were merged**:
  its tests are of a stubbed release step. The pass's gate is the
  first.
- Reader b's two latent holes of the windows' reader (a window of two
  replays written with `?`; `PRE_ROSTER_HEIGHTS` in no row's name)
  and its note that `RON_VERIFY_WINDOW_ROWS` is set by no gate have
  no item: none has a case today.
- Item 5774's journal keeps its two cells as written; item 5779's
  sentence in `docs/TEST_PERFORMANCE.md`, "373 s for 134
  CPU-seconds", is item 5783's to rewrite with the clean number.
- The stills of the pass before are still not uploaded.
- No clause of `docs/LOOP.md` was written.
