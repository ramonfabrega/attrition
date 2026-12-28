#!/bin/zsh
# pass_takes.sh — the takes a pass owes its open rows, one game at a time.
#
#   zsh tools/pass_takes.sh <pass dir> [--away SECONDS] [--wait SECONDS] [--defs-differ "<why>"]
#
# `docs/LOOP.md`, act 9: a row that holds sums alone is taken by the pass,
# with every line's ranges from four states before its first parting
# (DECISIONS 160 §4, 173 §4). Two lanes each wrote this chain in a job
# directory for a battery's eight (items 5031, 5047) and the pass of
# 2026-12-05 wrote it a third time; it is kept here.
#
# The takes are `<pass dir>/takes.tsv`, one a line, tab-separated: the run's
# name, the game file under `~/ron-golden/recordings`, the take's end frame
# (the first parting plus 250, or the game's own last frame where the
# original closes it sooner, never the file's length: DECISIONS 171 §4) and
# the first parting's state. The record starts four states before it, or on
# state 0 where the row parts under state 4. Row
# 91's defines, the ones every row take since has used, **and
# `--allow-early-end`**: the receipt counts frames 0 to the end frame, and a
# game the original closed on 4207 was refused as a take to 4208 after it
# had run whole (run2041, the pass of 2026-12-05). The receipt's last frame
# is written beside each take's exit, **and under it what `tools/takes_agree.py
# --of` reads**: the take against every other take on disk of its game file.
#
# It waits for the compressor and the fold (`== after dedup` in the pass's
# `acts.log`, when one stands): neither runs beside a take. **It launches
# nothing while a person is at the machine** (`tools/gamelog/away.sh`,
# DECISIONS 174 §1), asked before every game, so a chain started at night
# stops when the console wakes; `--wait` has it ask again each minute for
# that long before it gives the game up (the pass of 2026-12-05: one touch
# at 04:47 stopped four takes that the next quarter of an hour would have
# let through), with a line in the log each time: `waiting: touched <n> s
# ago`. It stops at the first take that fails: a
# permission-shaped failure is a question, never a retry.
#
# `<pass dir>/takes.log` is the summary; each take's waiter writes
# `wait-<run>.txt` and its compression `compress-<run>.log`. `RON_PASS_TAKES_DRY=1` prints each launch line into the
# log and launches nothing (`tools/test_pass_takes.py`).
#
# Exit 0: every take's waiter exited 0. 1: a take failed, named in the log.
# 3: a person is at the machine; the takes not launched are named. 2: usage,
# or a row refused before any launch.
set -u
cd "$(dirname "$0")/.."
export PATH=$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH

dir="${1:?usage: pass_takes.sh <pass dir> [--away SECONDS] [--wait SECONDS] [--defs-differ \"<why>\"]}"
shift
away=900
wait_for=0
differ=()
why=""
while (( $# )); do
  case "$1" in
    --away) away="${2:?seconds}"; shift 2 ;;
    --wait) wait_for="${2:?seconds}"; shift 2 ;;
    --defs-differ) why="${2:-}"
      [[ -n "${why//[[:space:]]/}" && "$why" != --* ]] || { print -u2 'pass_takes: --defs-differ "<why>": say why in a sentence'; exit 2; }
      differ=(--defs-differ); shift 2 ;;
    *) print -u2 "pass_takes: $1?"; exit 2 ;;
  esac
done
# The runner asks again with it after a load wait (`settle_host`).
export RON_AWAY_SECONDS="$away"
poll=${RON_AWAY_POLL:-60}
dir="${dir:A}"
takes="$dir/takes.tsv"
[[ -f "$takes" ]] || { print -u2 "pass_takes: no $takes (run, game file, end frame, first parting)"; exit 2; }
log="$dir/takes.log"
: > "$log"
golden="${RON_GOLDEN:-$HOME/ron-golden}"
free() { df -g "$HOME" | awk 'NR==2 {print $4}'; }

if [[ -f "$dir/acts.log" && -z "${RON_PASS_TAKES_DRY:-}" ]]; then
  grep -q '^== after dedup' "$dir/acts.log" || print "waiting: the pass's compressor and fold (acts.log, == after dedup)" >> "$log"
  until grep -q '^== after dedup' "$dir/acts.log"; do sleep 30; done
fi

# **`<pass dir>/tracer-defs`**, one define a line, is carried by every take
# (the pass of 2026-12-16): a fighting battery's takes carry
# `RON_IGNORE_BROKEN_REPLAY` (DECISIONS 188 §4), and the twenty-ninth's rows
# would have stopped on the report's box without it. The pace is the
# runner's own: a recording's state take plays fast (DECISIONS 189 §1).
more=()
if [[ -f "$dir/tracer-defs" ]]; then
  for d in ${(f)"$(<"$dir/tracer-defs")"}; do [[ -n "$d" ]] && more+=(--tracer-def "$d"); done
fi

# Every row is read before the first launch: a row the capture would refuse
# stops the chain here, never after the games before it. The capture's own
# floor is an end frame of 36 (`unattended_capture.py`: `36<=end_frame`); the
# pass of 2026-12-19 asked 8 for a row parting on state 0 and read `waitrun
# exit 2 ... no receipt` after the launch.
while IFS=$'\t' read -r run rcx end word; do
  [[ -z "$run" || "$run" == \#* ]] && continue
  if [[ "$end" != <-> || "$word" != <-> ]] || (( end <= word )); then
    print "$run: a row asks an end frame past its first parting, both numbers" >> "$log"
    exit 2
  fi
  if (( end < 36 )); then
    print "$run: an end frame of $end is under the capture's floor of 36" >> "$log"
    exit 2
  fi
done < "$takes"

# **And no take lacks a define its game file's newest filed take carried**,
# asked here of every row, before the first launch (the pass of 2026-12-27):
# run2993 was taken with no `tracer-defs` where run2987 carried
# `RON_IGNORE_BROKEN_REPLAY`, and the runner's `DEFS DIFFER` line was read
# after the game; 23 of the 316 ranges takes on disk lacked it so. The rule is
# the runner's own `defs_differ_line`, which leaves out what a take sets for
# itself (`RNG_FROM`, `RNG_MASK`, the pace, a packet, a probe); the runner only
# prints it, for a launch by hand may mean it. `--defs-differ "<why>"` takes
# the row and writes the reason in the log.
lacking=$(python3 - "$golden" "$takes" $more <<'PY'
import sys
from pathlib import Path
sys.path[:0] = ['tools/explore', 'tools']
from unattended_capture import defs_differ_line
golden, takes, defs = Path(sys.argv[1]), Path(sys.argv[2]), [d for d in sys.argv[3:] if d != '--tracer-def']
for row in takes.read_text().splitlines():
    if row.strip() and not row.startswith('#'):
        run, rcx = row.split('\t')[:2]
        game = golden / 'recordings' / rcx
        line = game.is_file() and defs_differ_line(game, defs, golden)  # no file: the capture's to refuse
        if line:
            print(f'{run}: {line}')
PY
) || { print -u2 "pass_takes: the rows' earlier takes could not be asked their defines"; exit 2; }
if [[ -n "$lacking" ]]; then
  print -r -- "$lacking" >> "$log"
  if [[ -z "$why" ]]; then
    said="nothing launched: put the define in $dir/tracer-defs, one a line, or say --defs-differ \"<why>\""
    print -r -- "$said" >> "$log"
    print -u2 -r -- "$lacking"$'\n'"pass_takes: $said"
    exit 2
  fi
  print -r -- "--defs-differ: $why" >> "$log"
fi

verdict=0
while IFS=$'\t' read -r run rcx end word; do
  [[ -z "$run" || "$run" == \#* ]] && continue
  if (( verdict != 0 )); then
    print "$run not launched" >> "$log"
    continue
  fi
  waited=0
  while true; do
    idle=$(zsh tools/gamelog/away.sh "$away")
    gone=$?
    (( gone == 0 || waited >= wait_for )) && break
    # A line each time it asks: run2990 waited thirteen minutes on one touch
    # with nothing in the log (2026-12-25).
    print "waiting: touched ${idle:-?} s ago" >> "$log"
    sleep $poll
    (( waited += poll ))
  done
  if (( gone != 0 )); then
    print "$run not launched: the console was touched ${idle:-?} s ago, under $away (DECISIONS 174 §1)" >> "$log"
    verdict=3
    continue
  fi
  # A row that parts under state 4 is taken from frame 0, whose set is state
  # 1's (the thirty-second's rows 19 and 160, the pass of 2026-12-18); **one
  # that parts on state 0 from frame -1, where state 0's own set stands**:
  # the fortieth's row 2034 parts on state 0 alone, and run2944, taken from
  # frame 0, held no set to read (the pass of 2026-12-24).
  from=$(( word > 4 ? word - 4 : (word == 0 ? -1 : 0) ))
  line=(zsh tools/gamelog/viadriver.sh tools/explore/golden_capture.sh "$golden/$run"
        --recording "$golden/recordings/$rcx" --end-frame "$end" --allow-early-end --cover cover=1 --log-window 0 31
        --detail end:MISC --tracer-def RON_CHECKSUMS --tracer-def RON_RANGES --tracer-def RNG_MASK=0xfff
        --tracer-def "RNG_FROM=$from" $more $differ --timeout 3600 --stall-seconds 120)
  print "== $run $rcx end $end from $from $(date +%H:%M:%S) $(free) GB idle $idle s" >> "$log"
  # The capture files its own take here, with no `filerun.py` after it, so
  # the record is split and compressed by this script: runs 2455 and 2456
  # stood 26.7 GiB raw past their takes, the disk at 87 GB, until the pass
  # of 2026-12-13 split them by hand.
  split=(python3 tools/trace/split.py --min-age 0)
  # And the run's own tree, one a call (`archive_compress.py`'s header), as
  # `battery_takes.sh` does: twenty-three takes of the tranche of 2026-12-23
  # stood raw, 18 GiB, the disk at 73 GB against its floor of 100. Its output
  # is `compress-<run>.log`, and its failure is printed and stops nothing.
  compress=(python3 tools/archive_compress.py "$golden/$run")
  if [[ -n "${RON_PASS_TAKES_DRY:-}" ]]; then
    print -r -- "${line[*]}" >> "$log"
    print -r -- "${split[*]} $golden/$run/map-*/rontrace.ranges" >> "$log"
    print -r -- "${compress[*]}" >> "$log"
    continue
  fi
  out=$(TMPDIR=$(mktemp -d /tmp/pass-take.XXXXXX) RON_LANE_WAIT=3600 "${line[@]}" 2>&1)
  print -r -- "$out" >> "$log"
  vlog=$(print -r -- "$out" | awk '/^log: / {print $2; exit}')
  if [[ -z "$vlog" ]]; then
    print "$run: the launch printed no log" >> "$log"
    verdict=1
    continue
  fi
  zsh tools/gamelog/waitrun.sh "$vlog" > "$dir/wait-$run.txt" 2>&1
  code=$?
  grep '^DEFS DIFFER: ' "$vlog" >> "$log"
  last=$(grep -o '"last_frame": *[0-9]*' "$dir/wait-$run.txt" | tail -1)
  print "$run waitrun exit $code $(date +%H:%M:%S) $(free) GB ${last:-no receipt}" >> "$log"
  (( code == 0 )) || verdict=1
  # The take is a second witness of the row's other takes (DECISIONS 183 §2:
  # run2353 parted from its file's other two on frame 4578). A parting is
  # written here and stops nothing: the pass reads it before it writes an
  # item on either take.
  if (( code == 0 )); then
    python3 tools/takes_agree.py --of "$golden/$run" >> "$log" 2>&1
    print "$run takes_agree exit $?" >> "$log"
    "${split[@]}" "$golden/$run"/map-*/rontrace.ranges >> "$log" 2>&1
    print "$run split exit $? $(free) GB" >> "$log"
    "${compress[@]}" > "$dir/compress-$run.log" 2>&1 < /dev/null
    print "$run compress exit $? $(free) GB" >> "$log"
  fi
done < "$takes"

print "== done $(date +%H:%M:%S) exit $verdict" >> "$log"
exit $verdict
