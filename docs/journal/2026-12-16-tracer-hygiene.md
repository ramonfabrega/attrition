# Trace command parser cleanup

*2026-12-16 · GPT-6 · `codex/tracer-hygiene` from `189e63385`*

This direct maintenance branch uses a named journal to avoid taking a
number from the concurrent queue. Parity stays 232 of 232, held out
224 of 224. No change to simulation, comparison logic, pins or fixtures.

## What changed

`tools/trace/tracer.c` had 42 conditional expressions to recognize
spellings and 19 to infer sizes from verb ranges. Each plain name now
sits beside its size. Twelve aliases select a verb and one modifier.
The queue arguments use `issue_queue` in all five affected calls.
The gather point flag and launch arguments remain separate.
`issue_line` went from 381 to 300 lines up to the next function comment.
The spelling table stays in the source file that `stamp.py` hashes.

## Checks

Evidence in `D=~/Library/Caches/attrition/gates/tracer-hygiene`.
From this checkout run the Python checks below with the prefix
`python3 tools/resource_budget.py --cpu 1 --memory-mib 512 --`.
Use fresh paths for new logs and objects.

- `python3 "$D/verbs.py" tools/trace/tracer.c` compiled both parsers,
  taking the old code from the base commit. Zero differences in verb,
  consumed characters, size or eight modifier flags over 22,951 generated
  inputs and 1,747 lines from 214 tracked scripts. Of the script lines,
  1,448 match this parser. Others include commands handled earlier.
  See `final-compare.log`. The first harness (`compare.py`) picked up a
  field declaration and failed to compile. `verbs.py` starts at the caller.
- `python3 "$D/calls.py" tools/trace/tracer.c` compiled the argument
  expressions of the seven affected calls with fixed inputs. The 28
  applicable spellings gave identical arguments (`calls.log`).
- `python3 -m unittest -v tools.explore.test_issue_queue tools.explore.test_tracer_stamp`
  passed eight tests (`focused-final.log`). With `PYTHONPATH=.` exported,
  `python3 "$D/controls.py"` saw the parser test fail on each temporary
  fault, eject size 17 → 13, repair insert → append and a missing space
  after move (`controls.log`).
- `/opt/homebrew/opt/llvm/bin/clang @tools/trace/compile_flags.txt -Werror -O2 -c tools/trace/tracer.c -o "$D/final.obj"`
  exited 0. This checks the target build through compilation. No DLL
  was installed and no live command was issued. Future captures using
  these commands need the usual build from the integrated tree.

## Next files to review

1. `tools/trace/cut.py` decodes a signed frame as unsigned then converts it.
   Try a direct signed unpack and compare output bytes at both window
   edges, including frame −1 and records split across reads.
2. `tools/trace/stamp.py` hashes the same source twice on a mismatch.
   Reuse one digest and compare the full messages and return values
   for missing, matching and mismatched stamps with both issuer settings.
3. `tools/trace/README.md` mixes usage with evidence in its Pieces table.
   Shorten one row at a time while preserving each command, item reference,
   limitation and log field.

## Branch validation

`zsh tools/guard.sh` passed before and after the change with
`RON_INSTALL=~/code/fun/attrition/game` exported (`baseline-guard.log`,
`guard.log`). On the frozen commit `a70917d86`,
`python3 tools/release_gate.py "$RON_INSTALL" --test-threads 4 --require-fixtures --report-dir "$D/report"`
exited 0 with nine of nine steps run (`gate.log`). The isolated revision
matched. The offline suite ran 1,376 tests with six skips. All 93 merge
pins passed and the release summary counted 8,072 passes, zero failures.
The audit saw 272,054 requests for 4,312 distinct fixtures, none missing.
The Great Lakes clock exceeded its 22 ms p99 limit beside other work
(42.84 and 37.63 ms, exit 101) and passed on the gate's automatic retry
alone (`report/clock-drained.log`, 10.19 s). No thresholds changed.

Lane verdict: direct branch, no lane gate.
Gate minutes: pins 0.1, offline 2.4, clippy 5.0, fmt 0.1, survey 1.4, guard 6.1, merge pins 1.1, release 35.3, clock 2.2
