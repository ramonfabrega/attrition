#!/bin/zsh
# pass_freeze.sh — a pass's freeze of the trace logs, from the drain gate's
# own listing.
#
#   zsh tools/pass_freeze.sh <pass dir> <the drain gate's temp dir> [--dry-run] [--min-age H]
#   zsh tools/pass_freeze.sh <dir> <a booking gate's temp dir> --only "run2447 run2448 …" [--min-age H]
#
# `docs/LOOP.md`, act 12 (DECISIONS 175 §6, 176 §5). A trace log goes cold
# only from a fresh listing of what every test takes from it
# (`tools/trace/sums.py --audit`, `tools/trace/freeze.py --logs`), and the
# listing a pass can trust is the one a whole gate just wrote: the drain's
# gate keeps one lister row per log, test and kind under
# `<its temp dir>/fixture-requests`, beside the fixture audit's requests
# (`*.tsv`), which the listing reads too: a log a test asked the door for
# and read nothing of is `asked`, never `unread`, and never goes cold (pass
# 1227, 2026-12-20, froze run2691's take so, and the next gate was red).
# The pass of 2026-12-05 built the chain in its own directory; the drain after it built the listing again by hand,
# saw it span 995 logs and left one thawed log raw (run1978's, 1.86 GiB);
# it is kept here.
#
# In order, each step's output under `<pass dir>` and its exit in
# `<pass dir>/freeze-acts.log`:
#
#   1. the gate's lister rows copied to `listing-rows/`;
#   2. the draws battery's measure run with its rows written beside them: an
#      ignored test no gate runs and every pass reads, so a log only it
#      opens whole would read `unread` and go cold under it;
#   3. `sums.py --audit … --write`: the sums files the newest takes lack;
#   4. `sums.py --audit … --json listing.json`, the listing;
#   5. `freeze.py --logs listing.json --dry-run`, the plan;
#   6. `freeze.py --logs listing.json`, unless `--dry-run`.
#
# `freeze.py` leaves a log any name of which changed in the last 24 hours
# (a lane's own take its branch may read) and a log a draws or functions
# reader takes whole; a log already cold is not in the plan. **It runs
# last and alone**: after the acts and the takes, never beside a gate, a
# take or a lane (a reader that needs a cold log panics naming the thaw).
#
# **`--min-age H`** is `freeze.py`'s, 24 with none. A pass off a drain with
# no lane out names 2: every branch is merged, so no lane's take is one a
# branch alone reads, and what is left is a take the pass itself is still
# filing (DECISIONS 186 §1: 74.2 GiB of one day's logs stood raw under the
# 24 hours at the pass of 2026-12-13).
#
# **`--only "<runs>"`** is the driver's, at a battery's booking (DECISIONS
# 186 §2): the gate is the battery's own green booking gate, the runs its
# eight takes, and `freeze.py --only` takes none the listing calls unread.
# No row of a battery is seated before its last pin, so no lane reads those
# takes; the measure of step 2 is skipped, since its rows only keep a log
# from reading `unread`.
#
# Exit 0: every step exited 0. 1: a step failed, named in the log; nothing
# after it ran. 2: usage.
set -u
cd "$(dirname "$0")/.."
export PATH=$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH

dir="${1:?usage: pass_freeze.sh <pass dir> <the drain gate's temp dir> [--dry-run] [--min-age H] [--only \"<runs>\"]}"
gate="${2:?the drain gate's temp dir, the one its log's last \`Fixture audit:\` line names}"
shift 2
dry=""
age=()
only=()
while (( $# )); do
  case "$1" in
    --dry-run) dry=--dry-run; shift ;;
    --min-age) age=(--min-age "${2:?hours}"); shift 2 ;;
    --only) only=(--only ${=2:?runs}); shift 2 ;;
    *) print -u2 "pass_freeze: $1?"; exit 2 ;;
  esac
done
dir="${dir:A}"
rows_from="${gate:A}/fixture-requests"
[[ -d "$rows_from" ]] || { print -u2 "pass_freeze: no $rows_from (the gate's lister rows)"; exit 2; }
for tree in "$HOME/ron-data" "$HOME/ron-golden"; do
  case "$dir/" in
    "${tree:A}/"*) print -u2 "pass_freeze: $dir is under $tree"; exit 2 ;;
  esac
done
mkdir -p "$dir/listing-rows"
install="${RON_INSTALL:-$(git rev-parse --path-format=absolute --git-common-dir | sed 's|/\.git$||')/game}"
[[ -d "$install" ]] || { print -u2 "pass_freeze: no install at $install"; exit 2; }
export RON_INSTALL="$install"

acts="$dir/freeze-acts.log"
free() { df -g "$HOME" | awk 'NR==2 {print $4}'; }
print "== freeze $(date +%H:%M:%S) $(free) GB, rows from $rows_from" > "$acts"
step() {
  local name="$1" out="$2"; shift 2
  "$@" > "$out" 2>&1
  local code=$?
  print "$name exit $code $(date +%H:%M:%S) $(free) GB" >> "$acts"
  (( code == 0 )) || { print "stopped at $name" >> "$acts"; exit 1; }
}

cp -R "$rows_from/." "$dir/listing-rows/" || { print "copy failed" >> "$acts"; exit 1; }
print "rows copied: $(ls "$dir/listing-rows" | wc -l | tr -d ' ') files" >> "$acts"

if (( ${#only} == 0 )); then
  step "battery measure" "$dir/listing-battery.log" \
    env RON_FIXTURE_AUDIT_DIR="$dir/listing-rows" zsh tools/check.sh test --release -p rondata -- \
    --ignored battery_measure --nocapture
fi
step "sums write" "$dir/listing-write.txt" \
  python3 tools/trace/sums.py --audit "$dir/listing-rows" --write
step "listing" "$dir/listing.txt" \
  python3 tools/trace/sums.py --audit "$dir/listing-rows" --json "$dir/listing.json"
grep -E '^(unread|asked|sums|setup|whole|served) ' "$dir/listing.txt" >> "$acts"
step "plan" "$dir/freeze-dry.txt" \
  python3 tools/trace/freeze.py --logs "$dir/listing.json" --dry-run "${age[@]}" "${only[@]}"
tail -3 "$dir/freeze-dry.txt" | cut -c1-300 >> "$acts"
if [[ -z "$dry" ]]; then
  step "freeze" "$dir/freeze.log" python3 tools/trace/freeze.py --logs "$dir/listing.json" "${age[@]}" "${only[@]}"
  tail -3 "$dir/freeze.log" | cut -c1-300 >> "$acts"
fi
print "== done $(date +%H:%M:%S) $(free) GB" >> "$acts"
