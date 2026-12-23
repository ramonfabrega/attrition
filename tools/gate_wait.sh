#!/bin/zsh
# gate_wait.sh <gate log> [poll-seconds] — block until the gate that writes
# this log has ended, then exit with the gate's own exit.
#
#   zsh tools/gate_run.sh <sha> <log> --scope last --test-threads 8   # one lane
#   zsh tools/gate_wait.sh <log>                                      # another
#
# Why it exists (the tranche of 2026-12-23): the driver's wrapper round
# `gate_run.sh` ended `; echo "runner exit $?"`, so the harness read exit 0
# on a red gate; and the log's `gate exit` line comes minutes after
# `release_gate.py`'s last step, behind the disk and freeze steps, so a wait
# on that process ended early.
#
# The gate is the pid `gate_run.sh` keeps in `<log>.pid` from before it
# queues on the gate tree's lock until it exits. It is read again at every
# poll (a queued gate's pid is `lockf`'s, a running one's the script's), and
# a pid that is no `gate_run.sh` any more is a gate that was killed. With no
# record and no verdict yet, the gate may be a moment from starting: that is
# waited on for `GATE_WAIT_GRACE` seconds (30).
#
# The verdict is the log's last line, `gate exit <code>`, and that line is
# printed. A `gate exit` anywhere above the last line is not one: the gate
# that printed it went on, and died.
#
# Exit status: the gate's own; 3, no gate runs and the log ends in no
# verdict (killed, never started, or the wrong log); 64, usage.
#
# Run it in the harness's background lane and end the turn, as the last
# command of its line: anything after it takes its exit.
set -u
log=${1:-}
poll=${2:-10}
if [ -z "$log" ]; then echo "usage: gate_wait.sh <gate log> [poll-seconds]" >&2; exit 64; fi
grace=${GATE_WAIT_GRACE:-30}

running () {
  local pid
  pid=$(cat "$log.pid" 2>/dev/null) || return 1
  [[ "$pid" == <1-> ]] || return 1
  [[ "$(/bin/ps -o command= -p "$pid" 2>/dev/null)" == *gate_run.sh* ]]
}
last () { tail -n 1 "$log" 2>/dev/null }

began=$SECONDS
while running || { [ ! -e "$log.pid" ] && [[ "$(last)" != "gate exit "* ]] && (( SECONDS - began < grace )); }; do
  sleep "$poll"
done
verdict=$(last)
if [[ "$verdict" =~ '^gate exit ([0-9]+)' ]]; then
  print -r -- "$verdict"
  exit $match[1]
fi
echo "gate_wait: no gate is writing $log and it does not end in a \`gate exit\` line; its last line: ${verdict:-(none)}" >&2
exit 3
