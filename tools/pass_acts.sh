#!/bin/zsh
# pass_acts.sh — a pass's measured first acts, in order, to one log.
#
#   zsh tools/pass_acts.sh <pass dir> "<the pass's name>" [--clean-under GB]
#
# `docs/LOOP.md`, "Ratification, and the passes": the archives' compression
# (act 1) and the second copies' fold after it, the debug profile's clean
# (3), the open rows scored and their
# leaves printed (9), the drift (9), the draws battery's measure, the seam
# table (10), the rubric (7), the suite's re-timing (2) and the disk's
# inventory against its budget, one after another, because the compressor never runs beside a take or a gate and the
# scorers read what it is writing.
#
# The draws battery's measure is an ignored test, "read at every pass"; its
# ninth game was read by no pass from the day it was taken to the pass of
# 2026-11-30, second (DECISIONS 167 §3), so it runs here and each lobby's
# line goes to `acts.log`.
#
# The open rows are `<pass dir>/rows.tsv`, one a line: a name, the game file
# and the take's directory, tab-separated. A row's leaf is printed over the
# three states that end on its first parting. **The score's take is the
# game whole, sums or ranges; a fourth column names the take the print
# reads**, where the row's ranges are a window from its word (`RNG_FROM`,
# DECISIONS 173 §4): the pass of 2026-12-05 gave rows 81 and 57 their
# windowed takes in the third column and both scores exited 2, `incomplete
# range capture`.
#
# Every output is `<pass dir>/…`, which must stand outside both archives: the
# compressor takes a file that is open and every later write to it fails
# (DECISIONS 158 §5). `acts.log` is the summary a record quotes; a step that
# fails is written there with its exit and the script carries on.
#
# While it runs `<pass dir>/acts.pid` holds its pid, so whoever must wait for
# the acts waits on that: `zsh tools/wait_on.sh --pid $(cat <pass dir>/acts.pid)`,
# or `--line <pass dir>/acts.log '^== done'`. Never on its name: two builders
# of the pass of 2026-12-25 did, and stood forty hours on each other's shells.
# The file goes at any exit, a kill's too, which zsh takes once the act in
# hand has ended (a SIGKILL leaves it, and `wait_on.sh` says that pid was not
# alive).
#
# The script was written three times in three passes' job directories and
# lost with each (the pass of 2026-11-30); it is kept here.
set -u
cd "$(dirname "$0")/.."
export PATH=$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH

dir="${1:?usage: pass_acts.sh <pass dir> \"<the pass's name>\" [--clean-under GB]}"
name="${2:?the pass's name, for the rubric's row}"
clean_under=0
[[ "${3:-}" == --clean-under ]] && clean_under="${4:?GB}"

dir="${dir:A}"
for tree in "$HOME/ron-data" "$HOME/ron-golden"; do
  case "$dir/" in
    "${tree:A}/"*) print -u2 "pass_acts: $dir is under $tree; the compressor takes an open file"; exit 2 ;;
  esac
done
mkdir -p "$dir"
install="${RON_INSTALL:-$(git rev-parse --path-format=absolute --git-common-dir | sed 's|/\.git$||')/game}"
[[ -d "$install" ]] || { print -u2 "pass_acts: no install at $install"; exit 2; }
export RON_INSTALL="$install"
rows="$dir/rows.tsv"
[[ -f "$rows" ]] || { print -u2 "pass_acts: no $rows (name, game file, take directory)"; exit 2; }

acts="$dir/acts.log"
free() { df -g "$HOME" | awk 'NR==2 {print $4}'; }
mark() { print "== $1 $(date +%H:%M:%S) $(free) GB" >> "$acts"; }

print "== tip $(git rev-parse --short=9 HEAD) disk $(date +%H:%M:%S) $(free) GB" > "$acts"

# After the log is begun, so a waiter that reads the pid reads no earlier
# run's `== done`; a later run's pid in the file is not this one's to remove.
pid_file="$dir/acts.pid"
# The traps first, and the file moved in whole (item 5791): a run killed between the two left its pid
# standing. The first forks nothing to read it: zsh stood for ever in a `$(cat …)` begun by a signal.
trap '{ read -r held < "$pid_file" } 2>/dev/null; [[ "${held:-}" == $$ ]] && rm -f "$pid_file"; rm -f "$pid_file.$$"' EXIT
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM
print $$ > "$pid_file.$$" && mv -f "$pid_file.$$" "$pid_file"

python3 tools/archive_compress.py > "$dir/compress.log" 2>&1
print "compress exit $?" >> "$acts"
tail -2 "$dir/compress.log" >> "$acts"
mark "after compress"

# The second copies, after the compressor and never beside it: a keeper it
# has compressed is one its workers skip (DECISIONS 173 §2).
python3 tools/archive_dedup.py --link --manifest "$dir/dedup-manifest.tsv" > "$dir/dedup.log" 2>&1
print "dedup exit $?" >> "$acts"
tail -1 "$dir/dedup.log" >> "$acts"
mark "after dedup"

# The caches' text, after the archives (DECISIONS 200 §6): the kept gate
# logs and the earlier passes' directories stood 7.3 and 3.5 GiB raw and
# held the caches over their budget for three passes. One tree a run, never
# this pass's own directory, whose logs are open.
caches="$HOME/Library/Caches/attrition"
for tree in "$caches/gates" "$caches"/pass-*(N/) "$caches"/night-*(N/); do
  [[ "${tree:A}" == "$dir" ]] && continue
  python3 tools/archive_compress.py "$tree" >> "$dir/compress-caches.log" 2>&1 \
    || print "compress $tree exit $?" >> "$acts"
done
mark "after the caches"

if (( $(free) < clean_under )); then
  cargo clean --profile dev 2>&1 | tail -1 >> "$acts"
  mark "after dev clean"
fi

zsh tools/check.sh build --release -p rondata --examples > "$dir/build.log" 2>&1
print "build exit $?" >> "$acts"

mark score
while IFS=$'\t' read -r row rcx take window; do
  [[ -z "$row" || "$row" == \#* ]] && continue
  window="${window:-$take}"
  start=$SECONDS
  target/release/examples/score_recording "$install" "$rcx" "$take" > "$dir/score-$row.txt" 2>&1
  code=$?
  first="$(grep -m1 '^first differing state' "$dir/score-$row.txt")"
  print "$row exit $code $(( SECONDS - start )) s: ${first:-no first parting printed}" >> "$acts"
  state="$(print -r -- "$first" | awk '{print $4}')"
  if [[ "$state" == <-> ]]; then
    lo=$(( state > 2 ? state - 2 : 0 ))
    target/release/examples/print_ranges "$install" "$rcx" "$window" "$lo" "$state" > "$dir/print-$row.txt" 2>&1
    # A state the take holds no set for prints as nothing differing: the
    # pass of 2026-12-06 read "0 ranges differ", exit 0, off a take still
    # being played. The count of such states goes beside the line.
    print "print $row $lo..$state exit $?: $(grep -m1 'ranges differ' "$dir/print-$row.txt"); $(grep -c 'holds no set' "$dir/print-$row.txt") state(s) with no set" >> "$acts"
  fi
done < "$rows"

mark "held score"
# The runner's own line here too: `check.sh test` counts two seconds a timed
# test over a floor of 1,800 s, and twenty-one batteries' score tests ran past
# it at two passes (2026-12-10, second: 159 of 168 rows printed; a driver's
# three batteries in one call, 2026-12-11).
# The readers of the walk's rows (`diff::held_all`, item 5769): every battery's,
# dense, whatever the shell holds of a stride. A filter that selects no test
# exits 0 from cargo; here it is red.
env -u RON_WALK_STRIDE -u RON_WALK_ROWS -u RON_WALK_DENSE CARGO_BUILD_JOBS=8 \
  python3 tools/resource_budget.py --cpu 8 --memory-mib 32768 --timeout 7200 -- \
  cargo test --jobs 8 --release -p rondata -- the_rows_score_as_pinned --nocapture --test-threads 6 \
  > "$dir/held-score.log" 2>&1
score=$?
grep -q '^running [1-9]' "$dir/held-score.log" || { [ $score -ne 0 ] || score=4; print "held score RED: the filter selected no test" >> "$acts"; }
print "held score exit $score" >> "$acts"
grep -n '^test result' "$dir/held-score.log" >> "$acts"
python3 tools/repin_held.py "$dir/held-score.log" > "$dir/repin-held.txt" 2>&1
print "repin_held (no --write) exit $?: $(wc -l < "$dir/repin-held.txt" | tr -d ' ') lines" >> "$acts"

mark "battery measure"
zsh tools/check.sh test --release -p rondata -- --ignored battery_measure --nocapture \
  > "$dir/battery-measure.log" 2>&1
print "battery measure exit $?" >> "$acts"
grep '^BATTERY' "$dir/battery-measure.log" | cut -c1-160 >> "$acts"

mark seams
# The runner's own line with a timeout that fits: `check.sh test` scales its
# 1,800 s floor by the timed tests it selects, and no gate times a test under
# this feature. The eighteenth's walk, eight games on the Huge map, outran it
# and the table read "0 open" over seven open rows (DECISIONS 179 §7).
RON_SEAMS_DIR="$dir" CARGO_BUILD_JOBS=8 python3 tools/resource_budget.py --cpu 8 --memory-mib 32768 --timeout 7200 -- \
  cargo test --jobs 8 --release -p rondata --features seam-count -- held_seams --test-threads 6 \
  > "$dir/held-seams.log" 2>&1
print "seams exit $?" >> "$acts"
grep -nE '^test result|FAILED|panicked| left: |right: ' "$dir/held-seams.log" >> "$acts"
python3 tools/seam_table.py "$dir" > "$dir/seam-table.txt" 2>&1
print "seam table exit $?" >> "$acts"

mark rubric
python3 tools/rubric.py --record "$name" > "$dir/rubric.txt" 2>&1
print "rubric exit $?" >> "$acts"

mark timings
python3 tools/suite_timings.py "$install" --stale-only > "$dir/timings.log" 2>&1
print "timings exit $?" >> "$acts"
tail -3 "$dir/timings.log" | cut -c1-400 >> "$acts"

# The emulator cache's stale entries, before the inventory reads the caches
# (the pass of 2026-12-18: a landing that touched one shared module under
# `tools/emu` re-keyed every sweep, and 2,344 entries nothing could read
# again stood beside the 1,445 live ones, 15.7 GiB, the caches' row over its
# budget for it). A stale entry's key matches no input on disk.
python3 tools/emu_receipts.py --prune > "$dir/emu-prune.log" 2>&1
print "emu prune exit $?: $(tail -1 "$dir/emu-prune.log")" >> "$acts"

# What the project holds against its budget (DECISIONS 173 §3). A row
# outside it is the pass's first ruling, and exit 1 here says there is one.
mark inventory
python3 tools/disk_inventory.py --check --json "$dir/inventory.json" > "$dir/inventory.txt" 2>&1
print "inventory exit $?" >> "$acts"
sed -n '/^the budget, at rest/,$p' "$dir/inventory.txt" | grep -v '^$' | head -14 >> "$acts"

mark done
