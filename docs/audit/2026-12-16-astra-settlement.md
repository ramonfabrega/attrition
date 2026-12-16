# The settlement of 2026-12-16: Astra's night on the gate's own receipts, taken whole

*2026-12-16, 11:15 to 12:10 −05:00, the `steer` row on Fable 5.2, on
Ramon's word in the row ("codex/astra is done working:
codex/gate-receipts"). Not a pass: the loop is paused since the pass of
2026-12-15 (`2026-12-15-fable-pass-twenty-sixth.md`), no lane ran between
that pass and this, and no `commander` is out. What it did is what
DECISIONS 142 §2 says a direct branch gets: read, fast-forwarded, gated
whole here, pushed. One subagent, an Opus 5.5 reader, read the range
while the gate ran. No capture. No decision entry: nothing was decided
that an entry does not already hold.*

## For Ramon

- **Taken whole.** `codex/gate-receipts` is twenty-five commits off
  `3dcc7f9c0`, the pass's tip: items 5275 to 5287. Fast-forwarded to
  `0222dd29a`, gated whole, pushed to the integration branch and to
  `main`.
- **No score moved, and none was meant to.** The range touches `tools/`
  (28 files) and `docs/` (15) and no crate. `Parity:` stands at 224 of
  224 and held out 216 of 216.
- **The gate here is the first green one this code has had.** Every gate
  Astra ran was `--require-fixtures` and stopped at exit 2 on `run2473`
  before the clock step, by design. Without the flag: exit 0, nine of
  nine steps, 25.8 minutes.
- **The reader found no false green and no wrong reap.** It found one
  latent false red in the new offline check, below. That one is worth
  Astra's next hour, ahead of the live table's start time.
- **The loop is as the pass left it**: paused, two seats named, the
  opener waiting on you. The next mint is 5288, the next run 2481.

## What the branch changed

Thirteen items, each a way the gate's word could be wrong, each with its
own journal (`docs/journal/2026-12-15-item-5275.md`,
`2026-12-16-item-5276.md` to `-5287.md`):

| item | what it closes |
|---|---|
| 5275 | a terminal failure is honoured and the final fixture audit isolated; one false green in 882 kept logs corrected, missing fixtures shown in `gates.py`'s table |
| 5276 | `archive_reap.py` checks the coverage file against its gate and stops planning on an unreadable queue |
| 5277 | partial gate timings counted, 28 release times restored; 882 logs read in 1.06 s |
| 5278 | `gate_fixtures.py --audit --exact` compares raw requests by reader and outcome |
| 5279 | a release child's failure survives a report error; failed tests stop the gate even when the child exits 0 |
| 5280 | failures reconciled per binary (names, totals, isolated exit) before a paperwork exception is allowed |
| 5281 | the exact clock test must pass in the successful attempt's own log |
| 5282 | every one of the 92 merge-pin filters must name a passing test |
| 5283 | 35 interrupted direct logs read unfinished; 28 of them had read green |
| 5284 | every offline worker accounts for its assigned suites; an empty selection is refused |
| 5285 | the offline log is checked against assigned modules and batch totals |
| 5286 | offline tests close their streams, reap their children and release their directories: 29 warnings and 57 leftover directories to zero |
| 5287 | mock gate summaries and mock Cargo results are labelled, so one real summary is read per gate |

The counts are Astra's, from its journals; this settlement re-derived
none of them but the gate's.

## The gate

`~/Library/Caches/attrition/gates/gate-astra-settle-1216.log`, on
`0222dd29a` in the gate tree, whole, `--test-threads 8`, fixtures not
required: **`gate exit 0`**. Nine of nine steps (pins, offline, clippy,
fmt, survey, guard, merge pins, release, clock). The offline suite ran
1,366 tests in 36.65 s on six workers; the 92 merge pins passed; the
fixture audit read 270,731 requests with one missing,
`run2473/map-0/rontrace.log`, the fixture item 5273 files; the clock
read green beside load. `tools/gates.py` reads the log as `green (1
missing fixture)`, 25.8 minutes, 21.2 of them the release step, against
28.5 for `gate-neon-settle-1215.log`. Admission waited 5.9 s over 578
leases.

The weakened-check scan over `tools/`: 195 assertion lines added and 9
removed, each of the nine found again in the tree, re-indented under the
context managers 5286 added; one `unittest.skip` added, a control inside
a synthetic suite a test writes to disk.

## The reader's report

One Opus 5.5 reader, briefed with the range and the question and no
conclusion: can the gate now exit 0, or a log read green or last green,
when it should not; can the reap take a record a gate reads; can a
legitimate gate now read red or hang; can a new test not fail; do the
journals match the code. Its report is kept at
`~/Library/Caches/attrition/handover/astra-gate-receipts-review-1216.md`.

**Held.** A lane is forgiven only on a Cargo 101 with consistent
per-binary evidence. A binary that crashes in combined mode is caught by
the missing-result and failed-targets checks. An infrastructure exit
outranks 101. The merge-pin and clock checks only add refusals after a
zero exit. `gates.py` still needs the commit, a last `gate exit 0` and
receipts after the last `Offline tests:` line to read green; the range
adds red conditions only. The reap now needs a recorded start, exactly
one audit in the final block, a matching digest, consistent counts and a
readable queue, where a missing queue used to read as an empty keep set.
In 5286's test changes each child is killed before its `Popen` waits.
Every journal claim the reader checked has a code path.

**Found, and open:**

1. **The offline check can turn a passing run red** (confirmed by a
   probe on the real runner at six workers; `tools/release_gate.py`,
   `_check_offline_result`, fed by `tools/offline_tests.py`'s
   `run_batch`). A worker's stdout and stderr share one file and its
   stdout is block-buffered, so a test's own `print` lands after its
   batch's `OK` line, unlabelled. The checker then reads any line
   beginning `OK`, `FAILED`, `Ran ` or `Offline tests:` as structure. A
   passing test that prints `OK, wrote 3 rows` is refused; so is one
   that prints about 1.2 MB, which flushes between a test's name and
   its `ok`; so is any run with `FORCE_COLOR=1` exported, since Python
   3.14 colours `ok` into a file and the child environment passes the
   variable through. Today's suite trips none of these: this gate and
   Astra's last four passed the step. `tools/disk.py` already prints a
   line beginning `FAILED` on two failure paths. The refusal names the
   batch, not the test. The fix is small: unbuffered workers or a
   separate stdout file, and the colour variables stripped from the
   child environment.
2. **A failing doctest loses its name** (read against the real log's
   row format, no probe). The pattern that collects failed tests cannot
   match a name with spaces, so a red doctest reads `1 failed, 0 named`:
   the verdict is red and never forgiven, and the name is missing from
   the summary, from `gates.py`'s `failed:` lines and from a lane's
   done line. Before the range such a red beside the driver's-line reds
   was forgiven, so the range closes the worse half.
3. **`--last-green` takes a gate with a missing fixture as a scoped
   base**, and a test now pins it. That is the standing policy, since
   every gate on this machine has `run2473` missing; the reader flags
   it because the field to refuse on now exists. It closes itself when
   5273 files the take.

**Older than the range, noted in passing:** `archive_reap.py delete`
accepts a whole green gate on any commit, including one older than a new
reader, and does not ask the queue again; a test that opens an archive
file outside the fixture audit is invisible to the reap's proof.

## What was not done

- The reader skimmed `test_unitat.py`, `test_recomp_snapshot.py`,
  `test_runtime_policy.py`, `test_isolated_tests.py` and most of the
  mock-gate edits in `test_release_gate.py`, and read six of the
  journals through their queue lines only.
- Astra's evidence scripts, on which "all 882 prior records match"
  rests, were not read. They are not in the tree.
- No lane gate and no scoped gate has run on this code but the one that
  booked this record.
- None of the three findings was fixed here. The first is the only one
  that can cost a gate.
