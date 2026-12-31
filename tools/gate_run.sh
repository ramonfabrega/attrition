#!/bin/zsh
# gate_run.sh <sha> <log> [gate flags…] — the gate on a commit, in the gate's
# own tree (docs/DECISIONS.md entry 117 §1). It lived in the driver's job
# temp dir until 2026-11-12, where it died with the job; the queue's opener
# names this file. The gate tree is the `gate` worktree of whichever checkout
# this script is run from, and the install is RON_INSTALL or the root
# checkout's `game/`.
#
# After a green gate, the two disk steps (`tools/disk.py`, the steering pass
# of 2026-11-12, after the disk filled to 0 GB mid-run): every merged builder
# tree is reaped, tree and branch (a dirty one loses only its `target/`), and
# the oracle generations no build reads go. Nothing runs before the gate, and
# a red gate runs neither: a just-merged builder may still be sent its
# failing test to fix in its own tree. Their lines go to the log above its
# last line, which stays `gate exit <code>`; a failed step never changes it.
# A scoped gate's `Freeze:` line follows them the same way.
#
# **Its last act is to print the log's last line, `gate exit <code>`, on
# stdout** (the pass of 2026-12-27, evening), so no caller needs a second
# command: the driver's `gate_run.sh …; tail -1 <log>` in the background
# exited 0 on a red gate, the compound's exit being `tail`'s, and GREEN was
# written from it. `tools/killguard.py` refuses such a line.
#
# **The tests a gate kept, not run, are listed by name in `<log>.kept`** (item
# 5791; `tools/kept.py`): in the log each is a line `ok` as one that ran, and
# the report directory that says which goes in a day.
#
# **Wait on it with `tools/gate_wait.sh <log>`**, which ends when this does
# and takes the gate's exit: `<log>.pid` holds the pid to watch, from before
# the queue for the lock to the exit, and a killed gate leaves it behind.
export PATH=$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$PATH
if [ $# -lt 2 ]; then echo "usage: gate_run.sh <sha> <log> [gate flags…]" >&2; exit 64; fi
# **A lane's gate is not run here** (2026-12-22): this holds the gate tree's
# lock for the whole run, and a booking gate waited behind one.
if (( ${argv[(I)--lane]} > 2 )); then
  echo "gate exit 90 (a lane gates in its own tree: python3 tools/release_gate.py <install> --test-threads 4 --lane --tests <filters>)" | tee "$2"
  exit 90
fi
# **One gate at a time on the gate tree** (the tranche of 2026-12-11): a
# second gate_run checks out its own commit there and rebuilds `target/`
# under the first one's test binaries. The 5183 booking gate began at
# 04:11:27 while the 5180 one (03:23:42) was in its release step; the
# rebuild replaced `rondata`'s binary at 04:46:46 and nine passing tests read
# red on `isolated_tests.py`'s stamp check. So the whole run holds a lock on
# the common git dir, and a second gate waits on it (`lockf`, which frees it
# when the holder dies) rather than refusing: the driver queues gates.
if [ -z "${GATE_RUN_PRINT_FLAGS:-}" ]; then
  # `exec` keeps this pid for `lockf`; the script it runs writes its own.
  # Moved into place, so a waiter never reads it half written.
  echo $$ 2>/dev/null > "$2.pid.$$" && mv -f "$2.pid.$$" "$2.pid"
  if [ -n "${GATE_RUN_LOCKED:-}" ]; then 
    pidfile="${2:a}.pid"; gatelog="${2:a}"
    # The log's own line where it ends on this exit (it says why); never a line an older gate of that name left.
    trap 'code=$?; rm -f "$pidfile"; said="$(tail -n 1 "$gatelog" 2>/dev/null)"
          [[ "$said" == "gate exit $code"(| *) ]] || said="gate exit $code"; print -r -- "$said"' EXIT
  fi
fi
if [ -z "${GATE_RUN_LOCKED:-}" ] && [ -z "${GATE_RUN_PRINT_FLAGS:-}" ]; then
  lock="$(cd "$(dirname "$0")" && cd "$(git rev-parse --git-common-dir)" && pwd)/gate-run.lock" || exit 98
  GATE_RUN_LOCKED=1 exec /usr/bin/lockf -k "$lock" /bin/zsh "$0" "$@"
fi
sha="$1"; log="$2"; shift 2
# The commit is named in the caller's tree and gated in the gate's: `HEAD`
# passed through read as the gate tree's own HEAD, the commit of the gate
# before (the tranche of 2026-11-27, second: a driver's `gate_run.sh HEAD`
# gated the last landing again). Resolved here, before any `cd`.
[ -n "${GATE_RUN_PRINT_FLAGS:-}" ] || rm -f "$log.kept"  # An older gate's of that name, ahead of every exit that writes the log anew.
sha="$(git rev-parse --verify --quiet "$sha^{commit}")" || { echo "gate exit 96 (no commit $1 in $PWD)" > "$log"; exit 96; }
case "$log" in /*) ;; *) log="$PWD/$log" ;; esac
# **`--scope last` is the commit the last green gate ran on** (the pass of
# 2026-12-01, DECISIONS 168 §5), read off the logs beside this one
# (`tools/gates.py --last-green`): the newest green booking or whole gate
# whose commit is an ancestor of this one. The tests a scoped gate leaves
# cannot have moved since that gate, by the path rule every gate reads, so
# a merge is read against the gate before it and not against the whole
# tranche. And a base that is no ancestor of the commit is refused, exit
# 91, whoever named it: the gate read such a base as "not a ref here, so
# nothing widened" and left every timed test.
typeset -a flags; flags=("$@")
base=""
for ((i = 1; i < ${#flags}; i++)); do
  [ "${flags[$i]}" = "--scope" ] || continue
  base="${flags[$((i + 1))]}"
  if [ "$base" = "last" ]; then
    base=""
    for c in $(python3 "$(dirname "$0")/gates.py" "$(dirname "$log")" --last-green 2>/dev/null); do
      [ "$c" != "$sha" ] && git merge-base --is-ancestor "$c" "$sha" 2>/dev/null && { base="$c"; break; }
    done
    [ -n "$base" ] || { echo "gate exit 91 (--scope last: no green gate beside $log ran on an ancestor of $sha; gate whole)" > "$log"; exit 91; }
  fi
  base="$(git rev-parse --verify --quiet "$base^{commit}")" && git merge-base --is-ancestor "$base" "$sha" 2>/dev/null \
    || { echo "gate exit 91 (--scope ${flags[$((i + 1))]} is no ancestor of $sha)" > "$log"; exit 91; }
  flags[$((i + 1))]="$base"
done
# **A booking gate is tier 1** (DECISIONS 189 §2; Ramon, 2026-12-16): a
# scoped gate that names no tier leaves the closed batteries' score tests to
# the next whole gate, as `release_gate.py --tier 1` says them. `--tier 2`
# is every timed test on a widened scope, as every booking gate ran before.
# A whole gate takes no tier and is never given one.
if [ -n "$base" ] && (( ${flags[(I)--tier]} == 0 )); then flags+=(--tier 1); fi
set -- "${flags[@]}"
# The tools' own test of the lines above (`tools/explore/test_gates.py`).
[ -n "${GATE_RUN_PRINT_FLAGS:-}" ] && { print -r -- "$@"; exit 0; }
common="$(cd "$(dirname "$0")" && cd "$(git rev-parse --git-common-dir)" && pwd)" || exit 98
root="$(dirname "$common")"
install="${RON_INSTALL:-$root/game}"
# One driver row at most (docs/DECISIONS.md entries 130, 131 §8): a second
# one resting in the tree is the row a notification wakes cold. Asked from
# the caller's tree, before the gate tree is touched.
#
# And the driver's two lines (entry 135): a scoped gate is refused, exit 93,
# once more landings stand since the last pass than the backstop and the
# seats, and any gate, exit 94, from a row past its context ceiling. The
# whole gate is the way out of the first and `handover.py to commander
# --ungated` of the second. And the trunk (entry 151 §3): any gate, exit 92,
# while origin/main is behind the pushed integration branch. Its `Pushed:`
# line (the pass of 2026-12-06, second) says whether the tip on origin is one
# a green gate beside this log ran on; the push itself is `handover.py push`.
scoped=""; for a in "$@"; do [ "$a" = "--scope" ] && scoped="--scoped"; done
rows="$(cd "$(dirname "$0")/.." && python3 tools/handover.py check $scoped --tip "$sha" --gates "$(dirname "$log")" 2>&1)"
case $? in
  0) ;;
  3) printf '%s\ngate exit 93 (the backstop: gate whole and hand over to steer)\n' "$rows" > "$log"; exit 93 ;;
  4) printf '%s\ngate exit 94 (the driver is past its ceiling)\n' "$rows" > "$log"; exit 94 ;;
  5) printf '%s\ngate exit 92 (origin/main is behind the pushed tip: fast-forward it, then gate)\n' "$rows" > "$log"; exit 92 ;;
  *) printf '%s\ngate exit 95 (two driver rows)\n' "$rows" > "$log"; exit 95 ;;
esac
cd "$root/.claude/worktrees/gate" || { echo "gate exit 97 (no gate tree)" > "$log"; exit 97; }
git checkout -q --detach "$sha" || { echo "gate exit 96 (checkout $sha refused)" > "$log"; exit 96; }
echo "Gate tree: $(pwd) at $(git rev-parse HEAD)" > "$log"
# When it began, for `tools/gates.py`: `>` keeps the birth time of a log
# name written before, and two such read 443 and 481 minutes (2026-11-16).
echo "Gate start: $(date +%s) $(date '+%F %T %z')" >> "$log"
# The lanes step (DECISIONS 164 §6): a merged lane's build output goes before
# this gate builds beside it. Only `target/`; the tree is `ccc rm`'s.
python3 tools/disk.py --lanes "$sha" >> "$log" 2>&1 || echo "Disk: step failed: the lanes step exited $?" >> "$log"
export ATTRITION_GATE_RUN=1
python3 tools/release_gate.py "$install" --test-threads 8 "$@" >> "$log" 2>&1
code=$?
kept="$(sed -n 's/^Kept list: //p' "$log" | tail -n 1)"
[ -n "$kept" ] && { cp "$kept" "$log.kept" || echo "Kept list: step failed: not copied beside this log" >> "$log"; }
echo "$rows" >> "$log"
if [ $code -eq 0 ]; then
  python3 tools/disk.py --sha "$sha" >> "$log" 2>&1 || echo "Disk: step failed: the builders step exited $?" >> "$log"
  python3 tools/disk.py --incremental --older-than 6 >> "$log" 2>&1 || echo "Disk: step failed: the incremental step exited $?" >> "$log"
  python3 tools/disk.py --gc "$install" >> "$log" 2>&1 || echo "Disk: step failed: the oracle step exited $?" >> "$log"
  # The takes this gate's landings filed go cold here (DECISIONS 186 §2;
  # `tools/freeze_booked.py`): a scoped gate alone, since a whole one is a
  # drain's or a pass's and the pass freezes from it (`tools/pass_freeze.sh`).
  if [ -n "$base" ]; then
    python3 tools/freeze_booked.py "$base" "$sha" "$log" >> "$log" 2>&1 || echo "Freeze: step failed: exited $?" >> "$log"
  fi
fi
echo "gate exit $code" >> "$log"
exit $code
