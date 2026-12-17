# Checksum and timing records

*2026-12-16 · GPT-6 · `codex/tracer-hygiene` from `4cb83febf`*

Two trace readers and their offline checks for steer. Each checkpoint
awaits the same required-fixture branch gate. No simulation or pin change.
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
