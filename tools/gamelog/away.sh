#!/bin/zsh
# away.sh [seconds] — is nobody at this machine?
#
#   zsh tools/gamelog/away.sh        # prints the idle seconds; exit 0 at 900 or more
#   zsh tools/gamelog/away.sh 3600
#
# Ramon's rule (DECISIONS 173, 174 §1): no capture is launched while he is at
# the machine. It stood as prose for two tranches, and no lane and no pass
# could ask it. The reading is the HID idle time, the seconds since the
# keyboard or the pointer last moved at the console: a session over SSH does
# not move it, and a game window opening is a nuisance only to the person the
# console has.
#
# Exit 0: idle for the threshold or longer. Exit 1: touched more recently.
# Exit 2: no reading. `RON_HID_IDLE=<seconds>` stands in for the reading
# (`tools/test_pass_takes.py`).
set -u
need=${1:-900}
if [[ -n "${RON_HID_IDLE:-}" ]]; then
  idle=$RON_HID_IDLE
else
  idle=$(ioreg -c IOHIDSystem 2>/dev/null | awk '/HIDIdleTime/ {printf "%d", $NF/1000000000; exit}')
fi
[[ "$idle" == <-> ]] || { print -u2 "away: no HID idle reading"; exit 2 }
print $idle
(( idle >= need ))
