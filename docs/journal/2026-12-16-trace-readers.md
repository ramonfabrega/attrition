# Trace readers and their guide

*2026-12-16 · GPT-6 · `codex/tracer-hygiene` from `109e709e6`*

Direct maintenance batch for steer, separate from the numbered queue.
Four files under `tools/trace` plus their tests. The branch keeps the
same simulation and floors, parity 232/232 and held out 224/224.
The five checkpoints share one full gate, recorded below.

Evidence in `D=~/Library/Caches/attrition/gates/trace-readers`. Run the
Python checks below from the repository root under
`python3 tools/resource_budget.py --cpu 2 --memory-mib 3072 --`. To reproduce a comparison,
export the file at `109e709e6` with `git show 109e709e6:tools/trace/<file>` to a
fresh scratch directory, then run the same script on each version.

## cut.py

Read the last word as a signed little-endian frame. Use one record width
throughout the chunk reader. `python3 "$D/windows.py" <cut.py>` matched 11 chunk sizes and
nine windows in each of two storage formats including frame −1, both
signed extremes and an incomplete trailing record. The real output
lengths and SHA-256 hashes also matched for run1542b/map-7, frames
614–616 (3,724 records), and run2467/map-18, frames 8023–8027
(165,123 records). Compare windows-before.log with windows-after.log.
The first harness used a symlink that zstd refused. The measured runs
read the actual paths. Ending the pipe at the high bound can still
produce a zstd broken-pipe diagnostic. The comparison covers the output
files and normalized stdout. No installed or archived file changed.
The committed window test passed and failed on a temporary unsigned
decode (`cut-test.log`, `cut-red.log`, `fault.py` with `PYTHONPATH=.`).

## stamp.py

Reuse the digest that decided a mismatch in the diagnostic. The old
check read the source twice on that path (`stamp-red.log`, 2 vs 1).
With stable files, `python3 "$D/stamp_cases.py" <old> tools/trace/stamp.py`
matched all 26 outcomes including complete messages or exceptions in
both issuer modes (`stamps.log`). All five stamp tests passed. If a file
changes during the check, the diagnostic now identifies the compared
contents. The check still reads the DLL first and refuses a changed DLL
before reading the source.

## report.py input

Sort address and name pairs together, preserving input order on ties.
Read complete records with `iter_unpack`, keep the old partial-tail rule,
and use the existing signed conversion for the window. Frame ranges
update the set directly.

`python3 "$D/readers.py" <report.py>` gave identical logs
(`reader-before.log` and `reader-after.log`). Every one of run1542b's
3,693,449 records repacked to the original bytes. The index digest
covers 48,233 entries, lookups at and around every address at two
bases, and three authored indexes. The trace cases also include all
32 possible trailing lengths, signed extremes, short and invalid headers.
With `RON_COVER_TRACE_TESTS=1`, `python3 -W error::ResourceWarning -m unittest -v tools.explore.test_trace_report`
passed 12 tests including the three opt-in cases (`reader-tests.log`).
The new tests failed for an unsigned lower bound (−1 → 4294967295)
and alias sorting by name (`header-red.log`, `alias-red.log`).

## report.py calls

`print_calls` holds the open CALL records and only pops a matching
return. `call_arguments` renders special cases before building the
generic argument list. A missing eighth argument still prints as `?`.

`python3 "$D/calls.py" <report.py>` produced identical exit codes, stdout
and stderr digests in 13 comparisons (`calls-before.log`, `calls-after.log`).
Seven window choices cover 4,315 authored records and all 30 named sites.
The other six use run1542b, including the full calls output (1,555,531
lines), a window, draws, sites, summary and function frames. All 14
report tests passed with the opt-in cases enabled (`calls-tests.log`).
Both new checks failed on temporary faults, popping on a mismatched
return and printing the output byte as argument 7 (`stack-red.log`,
`out-red.log`).

## README.md

Replace the Pieces table with a task index. Put command details beside
their use, keep the old headings, and use Python for the non-executable
reader scripts. Words 4,438 → 3,798, longest table row 1,255 → 204
characters. The old import count was 14. `kernel32.def` lists 23
decorated names, so the guide points to the file. The `when` example
counts draws. The existing birth examples explain why a unit count
requires a dump.

`python3 "$D/guide_check.py"` matched all seven top-level sections,
51 distinct item and run references, 349 distinct single-line inline
code spans from the old guide, and the record and flag inventory.
Ten links resolved. Ten example commands exited 0 with paths set to a
temporary cut of run1542b (`guide-final.log`). Four frame filters had
no records in that cut. The separate full CLI comparison above tests
nonempty output. The first inventory flagged four references whose
capitalization had changed. The final guide uses the old spellings.

Reading only for the launch workflow, based on `docs/ORACLE.md` (opening
and “The click-free lanes are a pool”), `golden_capture.sh`,
`winelaunch.sh` and `waitrun.sh`. Replaced the obsolete CrossOver recipe.
The staging test `test_a_cover_window_is_staged_on_its_own_line` passed
on temporary files (`staging.log`). No live launch or score relies on
this reading. No blind review claimed.

## Review after this batch

- `ranges.py` has identical handlers for parts 1 and 2 in `hook_sets`.
  Compare full, interrupted and reordered sets before combining them.
  Its index sorts aliases by name and tolerates bad addresses, unlike
  the report reader. Keep those semantics separate.
- `dumptime.py` repeats the same frame and site lookup for inclusive
  and exclusive records. Compare JSON and text, including a missing
  half, before sharing that lookup.

## Branch validation

Review in order on `codex/tracer-hygiene` after `109e709e6`.
The cutter is `7e0203a5d`, stamp check `97e62e1f3`, input reader
`ad82038b0`, call report `6730d3ab6` and guide `a8d06d028`.
Each checkpoint passed the source and paperwork pins (`*-pins.log`).

With `RON_INSTALL=~/code/fun/attrition/game` exported, `zsh tools/guard.sh`
passed (`guard.log`). On the frozen tip `a8d06d028`,
`python3 tools/release_gate.py "$RON_INSTALL" --test-threads 4 --require-fixtures --report-dir "$D/report"`
exited 0, nine of nine steps (`gate.log`). The isolated revision matched.
The offline suite ran 1,381 cases with six skips. The 93 merge pins
and 8,072 release tests passed. The Great Lakes clock exceeded 22 ms
p99 under load twice (27.21 and 24.85 ms, exit 101), then passed on
the automatic retry alone in 9.90 s (`report/clock-drained.log`).

`cmp "$D/report/fixture-coverage.json" "$D/../tracer-hygiene/report/fixture-coverage.json"`
exited 0. Both gates observed the same 272,054 requests for 4,312
fixtures with none missing. The binary results in `test-summary.json`
match after sorting by name and pass count. No score or value changed.
The gate covers this branch only. Main advanced during validation.

Lane verdict: direct branch, no lane gate.
Gate minutes: pins 0.0, offline 0.7, clippy 0.5, fmt 0.1, survey 1.1, guard 2.3, merge pins 0.8, release 28.3, clock 3.2
