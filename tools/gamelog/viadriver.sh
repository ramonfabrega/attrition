#!/bin/zsh
# viadriver.sh <script> [args...] — run a capture outside Claude Code's process
# tree, so its macOS permissions survive the next Claude Code update.
#
#   zsh tools/gamelog/viadriver.sh tools/explore/golden_capture.sh …
#
# Everything the capture needs — `cliclick`'s synthetic clicks (Accessibility),
# `screencapture` (Screen Recording), `osascript`'s window queries (Automation)
# — is granted to the *responsible process*, and under Claude Code that is
# `~/.local/share/claude/versions/<VERSION>`: a path that changes with every
# update and takes all three grants with it. `~/bin/RonDriver.app` is a fixed
# path holding the same three permanently; this hands it the job.
#
# Build the bundle once with `zsh tools/gamelog/rondriver/build.sh`, then grant
# it Accessibility by hand (System Settings → + → ⇧⌘G → the path below).
#
# The run is detached: `open` returns as soon as LaunchServices has the app.
# Wait on it with `waitrun.sh <the log this prints>` under the harness's
# background lane — it blocks until the runner's verdict (its receipts, or a
# capture script's `=== captured: ` line) lands in that log, or the runner
# dies without one, and exits with the verdict. The verdict goes to the
# runner's stdout, which is this log and never one beside it (item 571
# watched the wrong one for two hours).
set -e

APP=${RONDRIVER_APP:-$HOME/bin/RonDriver.app}
W=${0:A:h:h:h}

if [ ! -x "$APP/Contents/MacOS/RonDriver" ]; then
  echo "no $APP — build it first:" >&2
  echo "  zsh $W/tools/gamelog/rondriver/build.sh" >&2
  exit 1
fi
if [ $# -lt 1 ]; then
  echo "usage: viadriver.sh <script> [args...]" >&2
  exit 64
fi

script=$1; shift
[ -f "$script" ] || script="$W/$script"
[ -f "$script" ] || { echo "no such script: $1" >&2; exit 66 }

mkdir -p /tmp/ron-runs
# The pid makes the name one launch's (item 1567): two launches in one
# second — two capture lanes started together — shared a log by the
# second alone, and each launch's waiter read the other's receipt.
log=/tmp/ron-runs/viadriver-$(date +%Y%m%d-%H%M%S)-$$.log
echo "log: $log"

# --args goes to RonDriver as <cwd> <logfile> <program> [args...]; `open`
# launches through LaunchServices, which is what makes the bundle — rather than
# whatever spawned this script — the responsible process.
#
# `-n` is load-bearing (parked 810, the sixteenth pass): without it, `open`
# on a bundle that is already running *activates* the running instance and
# drops the arguments, so a second lane's launch wrote no log, never reached
# `winelaunch.sh`'s lane lock, and its `RON_LANE_WAIT` never ran. A new
# instance carries its arguments, and the lock — keyed on the game's own pid
# — is what refuses or waits, in this log, where the caller can read it.
# `tools/explore/test_viadriver.py` launches a fixture bundle twice.
#
# **The capture lane rides along in the arguments** (parked 1139, item
# 1568): the program RonDriver spawns is `env` with the lane as its first
# argument. `open` on this macOS does hand the app the caller's
# environment (measured, 2026-10-07), so this is not what makes the lane
# arrive — it is what puts the lane in the launch's own argv, where `ps`
# reads it, and keeps it from depending on that.
# `RON_AWAY_SECONDS`, the takes scripts' console threshold, rides the same way.
lane=()
[ -n "${RON_CAPTURE_LANE:-}" ] && lane+=("RON_CAPTURE_LANE=$RON_CAPTURE_LANE")
[ -n "${RON_AWAY_SECONDS:-}" ] && lane+=("RON_AWAY_SECONDS=$RON_AWAY_SECONDS")
(( $#lane )) && lane=(/usr/bin/env $lane)
open -n -a "$APP" --args "$W" "$log" "${lane[@]}" /bin/zsh "$script" "$@"

echo "launched through $APP${RON_CAPTURE_LANE:+ (capture lane $RON_CAPTURE_LANE)}"
echo "tail -f $log"
