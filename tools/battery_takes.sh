#!/bin/zsh
# battery_takes.sh — one chain of a declared battery's first takes.
#
#   zsh tools/battery_takes.sh <out dir> <file stem> <tag stem> <run>:<row>[:<stem>] …
#
#   zsh tools/battery_takes.sh ~/Library/Caches/attrition/pass-1223 item5377 heldout33 \
#       2582:009 2584:049 2586:089 2588:129
#   zsh tools/battery_takes.sh ~/Library/Caches/attrition/pass-1236 item5594 heldout40 \
#       2941:2032:item5607 2942:2033:item5607 2943:2034 2944:2035
#
# A battery's eight games are each taken once to 24,000 at the runner's fast
# pace, sums alone, and two chains run side by side on the pool (DECISIONS
# 188 §5, 189 §1). Four items wrote this chain in their gate directories
# (5288, 5300, 5355, 5377), each a copy of the one before with its tree's
# path changed; the pass of 2026-12-18, second, used it a fifth time and
# kept it here.
#
# A pair is a run's number and its row, three digits: the game file is
# `~/ron-golden/recordings/<file stem>-row<row>-24000.rcx` and the run is
# filed under `<tag stem>-row<row>-24000`. A pair whose game another item
# minted carries that item's stem, `<run>:<row>:<stem>`, and the call's
# stands for the rest (the pass of 2026-12-24: rows 2032 and 2033 were
# 5607's among 5594's, two calls until then). For each pair, in order: the
# disk's floor (`RON_FLOOR_GB`, 110), `tools/gamelog/away.sh` (asked every
# five minutes until nobody is at the console, DECISIONS 174 §1), the
# launch, the wait, `filerun.py`, the run's own compression.
#
# `<out dir>/tracer-defs` names the tracer's defines, one a line, and the
# chain refuses to start without it: a fighting battery's takes carry
# `RON_IGNORE_BROKEN_REPLAY` (DECISIONS 188 §4) and a take without
# `RON_CHECKSUMS` holds no sums. `RON_TAKES_AFTER=<a pass's acts.log>` has
# the chain wait for that log's `== after dedup` line: the compressor and
# the fold never run beside a take (DECISIONS 158 §5).
#
# Exit 0: every pair filed and compressed. 2: the usage, a pair it cannot
# read among them, before any launch. 5: no tracer-defs. 7: a run's
# directory stands already. 8: the disk under its floor. 9: a launch printed
# no log. Otherwise the failed waiter's own exit. The chain stops at the
# first take that fails: a permission-shaped failure is a question, never a
# retry.
set -u
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$HOME/.local/bin:$PATH"

out="${1:?usage: battery_takes.sh <out dir> <file stem> <tag stem> <run>:<row>[:<stem>] …}"
stem="${2:?the game files' stem, as item5377}"
tagstem="${3:?the runs' tag stem, as heldout33}"
shift 3
(( $# )) || { print -u2 "battery_takes: no <run>:<row> pair"; exit 2 }
for pair in "$@"; do
  [[ "$pair" =~ '^[^:]+:[^:]+(:[^:]+)?$' ]] || { print -u2 "battery_takes: \`$pair\` is not <run>:<row> or <run>:<row>:<stem>"; exit 2 }
done
out="${out:A}"
export RON_INSTALL="${RON_INSTALL:-$(git rev-parse --path-format=absolute --git-common-dir | sed 's|/\.git$||')/game}"
[[ -s "$out/tracer-defs" ]] || { print "NO TRACER DEFS: $out/tracer-defs is missing"; exit 5 }
defs=(${(f)"$(cat "$out/tracer-defs")"})
tdefs=(); for d in $defs; do tdefs+=(--tracer-def $d); done

if [[ -n "${RON_TAKES_AFTER:-}" ]]; then
  until grep -q '^== after dedup' "$RON_TAKES_AFTER" 2>/dev/null; do sleep 20; done
fi

# The runner asks again with it after a load wait (`settle_host`).
away=900
export RON_AWAY_SECONDS="$away"

for pair in "$@"; do
  part=(${(s.:.)pair}); run=$part[1]; r3=$part[2]
  rcx=$HOME/ron-golden/recordings/${part[3]:-$stem}-row$r3-24000.rcx; tag=$tagstem-row$r3-24000
  [[ -f "$rcx" ]] || { print "NO GAME FILE: $rcx"; exit 6 }
  [[ -d $HOME/ron-golden/run$run ]] && { print "run$run exists"; exit 7 }
  free=$(df -g ~ | tail -1 | awk '{print $4}')
  (( free < ${RON_FLOOR_GB:-110} )) && { print "DISK STOP before run$run: $free GB free $(date '+%T')"; exit 8 }
  until zsh tools/gamelog/away.sh "$away" >/dev/null; do print "the console was touched; waiting $(date '+%T')"; sleep 300; done
  print "== run$run row $r3 launch $(date '+%T') disk $free GB defs $defs"
  T=$(mktemp -d /tmp/ron-take-run$run-XXXXXX)
  TMPDIR=$T RON_LANE_WAIT=3600 zsh tools/gamelog/viadriver.sh tools/explore/golden_capture.sh ~/ron-golden/run$run \
    --recording $rcx --end-frame 24000 --allow-early-end --cover cover=1 --log-window 0 31 --detail end:MISC \
    $tdefs --timeout 7200 --stall-seconds 600 > $out/launch-run$run.log 2>&1
  print "launch exit $?"; tail -2 $out/launch-run$run.log | cut -c1-300
  log=$(sed -n 's/^log: //p' $out/launch-run$run.log | tail -1)
  [[ -z "$log" ]] && { print "TAKE FAILED run$run: no log line"; exit 9 }
  zsh tools/gamelog/waitrun.sh $log > $out/wait-run$run.log 2>&1; rc=$?
  grep '^DEFS DIFFER: ' $log
  print "wait exit $rc $(date '+%T')"; tail -3 $out/wait-run$run.log | cut -c1-500
  (( rc )) && { print "TAKE FAILED run$run wait $rc"; exit $rc }
  python3 tools/gamelog/filerun.py run$run $tag > $out/file-run$run.log 2>&1
  print "FILED run$run exit $? $(date '+%T')"; tail -3 $out/file-run$run.log | cut -c1-300
  python3 tools/archive_compress.py ~/ron-golden/run$run > $out/compress-run$run.log 2>&1
  print "PAIR DONE run$run compressed exit $? $(date '+%T') $(df -g ~ | tail -1 | awk '{print $4}') GB free"
done
print "ALL PAIRS DONE $(date '+%T')"
