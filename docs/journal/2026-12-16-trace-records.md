# Checksum and timing records

*2026-12-16 · GPT-6 · `codex/tracer-hygiene` from `4cb83febf`*

Two trace readers and their offline checks for steer. The checkpoints
share one required-fixture branch gate. No simulation or pin change.
Baseline parity 232/232, held out 224/224, Play 6/26.

Evidence in `D=~/Library/Caches/attrition/gates/trace-records`.
Run the comparisons from the repo root under
`python3 tools/resource_budget.py --cpu 2 --memory-mib 3072 --`.
The baseline readers are from `git show 4cb83febf:tools/trace/<file>`.
The scripts read archived logs through zstd in memory.

## ranges.py

`hook_sets` uses one list of words and one handler for both middle
parts. Only the final word of each record is signed. As before, the
last part supplies the key and the length decides completeness.

`python3 "$D/records.py" tools/trace/ranges.py` matched the baseline
(`cmp "$D/ranges-before.log" "$D/ranges-after.log"`). The digests cover
55,987 part sequences through length six, all 289 byte prefixes of a
two-set overwrite, and all 24,004 sets from run1597/map-14 in order.
No word or key changed. The record and slice suites passed 13 tests
(`ranges-final.log`). An unsigned frame failed the new test as expected
(`env PYTHONPATH=. python3 "$D/fault.py" ranges '<7Ii' '<8I'`, `ranges-red.log`).

## dumptime.py

Read whole records after the header, share the frame and site lookup
for both halves, and select inclusive time for writes before summing.
Calculate the calibration cost once. An exclusive record still takes
the low byte count available when it arrives, defaulting to zero.

`python3 "$D/times.py" tools/trace/dumptime.py` matched the baseline
(`cmp "$D/times-before.log" "$D/times-after.log"`). The script compares
the decoded dictionaries, status and exact text and JSON, with and
without an authored block log. It covers 693 inputs including partial
tails, reversed halves, clock fallbacks and a zero calibration count,
plus run1101 and run1101k on map 14 (606 and 40 clock frames).

`python3 -m unittest tools.test_trace_records tools.test_ranges_slice tools.explore.test_trace_report`
ran 28 tests with three cover trace skips (`times-test.log`).
`env PYTHONPATH=. python3 "$D/fault.py" dumptime "group == 'write'" False`
made the new test fail on 10 instead of 30 seconds (`times-red.log`).

## Review next

- `sums.py` checks device and inode with two stats per file in `serves`.
  Check hard links and missing files before consolidating the reads.
- `slice.py` repeats header widths in `scan` and `write_slice`. Try a
  shared struct and compare exact slice bytes and truncation flags.

## Branch gate and test discovery

The range checkpoint `14e85bf27` and timing checkpoint `9c050d48e`
passed the source pins. With `RON_INSTALL=~/code/fun/attrition/game`
exported, `zsh tools/guard.sh` passed. On the frozen `9c050d48e`,
`python3 tools/release_gate.py "$RON_INSTALL" --test-threads 4 --require-fixtures --report-dir "$D/report"`
exited 0 on all nine steps (`gate.log`, isolated revision matched).
93 merge pins and 8,072 release tests passed. The clock exceeded 22 ms
p99 under load twice (40.57 and 41.08 ms, exit 101), then passed alone.

The automatic retry blocked new admissions for about three minutes
(38.7 s draining, 141.1 s holding all 20 slots, `report/clock-drained.log`).
Eight jobs of the concurrent `6148c9ec3` gate waited 143–178 s and
started within 0.2 s of release. These waits overlap. Estimate from
`$TMPDIR/attrition-gate-agvsdcr0/isolated/rondata/measurements.jsonl`
using each test log's mtime less its run time.

The offline count hid an omission. Registering `test_trace_records`
changed the four-suite groups. The six cases in `tools/test_adler_solve.py`
gave way to four in `tools/explore/test_adler_solve.py`, plus the two new
trace cases. Each gate reported 1,381 tests. The new name check failed
on the two paths (`offline-red.log`). The explore file moved unchanged
to `test_adler_take.py` and both are registered. The focused suites passed
19 tests, and a worker with the Adler order reversed passed all 12
reader and Adler tests (`offline-focus.log`, `adler-check.json`).

Combined validation for the test discovery correction on 2026-12-17.
The release results above apply to unchanged readers, simulation and
fixture comparisons. To avoid another exclusive clock reservation,
run the affected checks with two shared slots. No second full gate.

- `python3 tools/offline_tests.py --jobs 2` passed 1,388 cases including
  six skips (`offline-two.log`). The three affected groups from
  `worker_batches(6)` passed separately in sequence, 17, 39 and 63
  cases (`group-*.json`, via `--worker-summary <fresh.json> <suites...>`).
- `python3 "$D/coverage.py"` compared each case with the prior batch.
  Zero lost, four take cases restored, two reader cases and the new
  name check added. The release counts by binary match. Identical
  fixture audits cover 272,054 requests for 4,312 fixtures, none
  missing. No score or value changed.
- `CARGO_BUILD_JOBS=2 cargo clippy --all-targets -- -D warnings` passed
  (`clippy-two.log`). The standalone guard includes format and pins.

Lane verdict: direct branch, no lane gate.
Gate minutes: pins 0.0, offline 0.6, clippy 0.0, fmt 0.1, survey 0.0, guard 1.9, merge pins 0.6, release 31.1, clock 4.0
