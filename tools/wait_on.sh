#!/bin/zsh
# wait_on.sh — wait for a process to be gone or a log to say a line, under a ceiling.
#
#   zsh tools/wait_on.sh --pid <pid> [<pid> ...] [--ceiling <seconds>]
#   zsh tools/wait_on.sh --line <file> <regex>   [--ceiling <seconds>]
#
# Why (the pass of 2026-12-25): two builders each waited for a pass's acts in
# `until ! pgrep -f "tools/pass_acts.sh"`. `-f` matched the other builder's
# shell, whose command line held the same words; the acts exited at 19:03:57
# and both loops stood forty hours, past the Bash tool's own timeout, which
# does not bound a backgrounded command. So this takes a pid, or a file and
# an extended regex (`grep -E`), and never a name; two waiters on one pid
# both return. `tools/killguard.py` refuses the other shape and names this.
#
# A pass's acts: `--pid $(cat <pass dir>/acts.pid)`, which `pass_acts.sh`
# writes while it runs, or `--line <pass dir>/acts.log '^== done'`.
#
# The ceiling is 7200 s, and 9000 at most: a larger one is refused, because
# under a driver row a wait past 10800 s with nothing beneath it is what
# `tools/driver_watch.py` takes for a dead one and replaces the row for
# (DECISIONS 216 §12), and no wait this tool makes may reach that. The file
# of `--line` need not exist yet. A pid must be this user's own; a pid the
# system has given to another process since is waited on until the ceiling.
#
# In the foreground the Bash tool stops a call at 600 s: give `--ceiling 590`
# with `timeout: 600000`, and call again on exit 3.
#
# It prints one line when it starts, one every five minutes, one when it ends.
# Exit status: 0 — `gone: …` (or `… was not alive`) or `matched: <the line>`;
# 3 — `still there after <n> s: …`, the ceiling; 2 — a line it does not take.
set -u
most=9000
ceiling=7200
say_s=${WAIT_ON_SAY_S:-300}

refuse() { print -u2 -r -- "wait_on: $1"; exit 2; }
usage='usage: wait_on.sh --pid <pid> [<pid> ...] | --line <file> <regex>  [--ceiling <seconds>]'

pids=()
kind='' file='' regex=''
while (( $# )); do
  case "$1" in
    --pid)
      [[ -z "$kind" ]] || refuse "$usage"
      kind=pid; shift
      while (( $# )) && [[ "$1" != --* ]]; do
        [[ "$1" == <1-> ]] || refuse "'$1' is no pid"
        pids+=("$1"); shift
      done
      (( $#pids )) || refuse 'no pid given; a pid file that is not there is a run that is over, or never began' ;;
    --line)
      [[ -z "$kind" && $# -ge 3 ]] || refuse "$usage"
      kind=line; file="$2" regex="$3"; shift 3
      print | /usr/bin/grep -Eq -- "$regex" 2>/dev/null
      (( $? < 2 )) || refuse "grep -E does not take the regex '$regex'" ;;
    --ceiling)
      [[ "${2:-}" == <1-> && ${#2} -le 5 ]] && (( $2 <= most )) || refuse "a ceiling is 1 to $most seconds, not '${2:-}'"
      ceiling="$2"; shift 2 ;;
    *) refuse "$usage" ;;
  esac
done
[[ -n "$kind" ]] || refuse "$usage"

# What still stands goes in `what`; true when nothing does.
over() {
  if [[ "$kind" == line ]]; then
    said="$(/usr/bin/grep -Em1 -- "$regex" "$file" 2>/dev/null)"
    return
  fi
  local pid; local -a left
  for pid in $pids; do kill -0 "$pid" 2>/dev/null && left+=("$pid"); done
  (( $#left )) || return 0
  pids=($left) what="pid $left"
  return 1
}

said=''
[[ "$kind" == line ]] && what="a line '$regex' in $file" || what="pid $pids"
all="$what" start=$SECONDS next=$say_s
print -r -- "waiting on $what, at most $ceiling s"
if over; then
  [[ "$kind" == line ]] && print -r -- "matched: $said" || print -r -- "gone: $all was not alive"
  exit 0
fi
while true; do
  n=$(( SECONDS - start ))
  if (( n >= ceiling )); then
    print -r -- "still there after $n s: $what"
    exit 3
  fi
  if (( n >= next )); then
    print -r -- "waiting: $what, $n s"
    next=$(( n + say_s ))
  fi
  left=$(( ceiling - n ))
  (( n < 60 )) && nap=1 || nap=5
  sleep $(( left < nap ? left : nap ))
  if over; then
    [[ "$kind" == line ]] && print -r -- "matched: $said" || print -r -- "gone: $all after $(( SECONDS - start )) s"
    exit 0
  fi
done
