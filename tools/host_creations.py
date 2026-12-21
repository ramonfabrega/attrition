#!/usr/bin/env python3
"""host_creations.py — the host's process-creation counters, read without sudo.

    python3 tools/host_creations.py [seconds]   # the counters now and N s later (default 10), and the rate

**Why** (the host outage of 2026-12-21). The kernel numbers every process
it creates, per boot. On Dec 21 at 11:18 the count neared 2^31 and launchd
began refusing service lookups to every new process (`pgrep`: "sysmond
service not found"); only a reboot resets it. A client test binary had been
creating about 8,000 processes a second for days, and no receipt the loop
kept showed a rate, so nobody saw it
(`~/.claude/jobs/a18a763f/tmp/steer-note-fork-storm.md`).

**How it is read.** A process's own numbers are fixed when it is created,
so a reading spawns one short-lived child (`/bin/cat`, by absolute path:
a bare name's PATH search can cost a creation per directory it misses) and
reads the child's `proc_uniqidentifierinfo` (`proc_pidinfo` flavor 17,
`PROC_PIDUNIQIDENTIFIERINFO`) while it waits on its stdin. Two fields:

* `uniqueid` (`p_uniqueid`, 64-bit): one a process; the count of processes.
* `idversion` (`p_idversion`, a signed 32-bit int): bumped on every fork
  **and every exec** — it is the audit token's pidversion (`rate.py`, the
  note's reader, read both and they agree), which is why it runs at about
  twice `uniqueid` (3,219,873 against 2,845,773 an hour after the reboot).

**The one that binds is `idversion`**, and the line prints it against
2^31: `uniqueid` is 64 bits and cannot run out in any boot, while
`idversion` is 32 and signed, and the count the note read climbing to
2,118.5 M at the 11:30 restart (`2^31` is 2,147.5 M) is the pid-version
one. So `Host creations:` counts pid-versions — the units the bound is
spent in — and gives the processes beside them in parentheses. Idle, this
host spends 17 to 60 a second; a rate past `STORM_RATE` carries the word
`STORM`, and a counter past `RESTART_SHARE` of the bound the word
`RESTART`, so a grep over gate logs finds both.

A reading that fails is `None`, and the line says `n/a`: a gate's exit
never rides on this instrument.
"""
import ctypes
import os
import re
import subprocess
import sys
import time
from dataclasses import dataclass

BOUND = 2 ** 31
# Idle reads 17 to 60/s on this host (the note); the storm was 7,400 to
# 28,000/s. A thousand is far from both.
STORM_RATE = 1000
# Past three quarters of the bound a reboot is due: at the storm's 25,000/s
# the last quarter lasts six hours.
RESTART_SHARE = 0.75
PROC_PIDUNIQIDENTIFIERINFO = 17
READER = '/bin/cat'


class _UniqInfo(ctypes.Structure):
    _fields_ = [('uuid', ctypes.c_uint8 * 16), ('uniqueid', ctypes.c_uint64), ('puniqueid', ctypes.c_uint64),
                ('idversion', ctypes.c_int32), ('orig_cputype', ctypes.c_int32), ('reserved', ctypes.c_uint64 * 2)]


@dataclass(frozen=True)
class Reading:
    processes: int  # uniqueid: one a process
    versions: int   # idversion: one a fork or an exec; the counter that binds at 2^31
    at: float       # time.monotonic() when it was read
    pid: int = 0


def _libc():
    return ctypes.CDLL('/usr/lib/libSystem.B.dylib', use_errno=True)


def read_pid(pid, libc=None):
    """`(uniqueid, idversion)` of a live process, or None."""
    try:
        libc = libc or _libc()
        info = _UniqInfo()
        size = libc.proc_pidinfo(pid, PROC_PIDUNIQIDENTIFIERINFO, ctypes.c_uint64(0),
                                 ctypes.byref(info), ctypes.sizeof(info))
    except (OSError, AttributeError):
        return None
    if size != ctypes.sizeof(info):
        return None
    return info.uniqueid, info.idversion


def read(reader=READER):
    """The host's counters now, as the creation of one child reads them, or
    None when they cannot be read (not macOS, a spawn refused, an outage)."""
    if sys.platform != 'darwin':
        return None
    try:
        libc = _libc()
        child = subprocess.Popen([reader], stdin=subprocess.PIPE, stdout=subprocess.DEVNULL,
                                 stderr=subprocess.DEVNULL)
    except (OSError, ValueError, subprocess.SubprocessError):
        return None
    try:
        got = read_pid(child.pid, libc)
        at = time.monotonic()
    finally:
        try:
            child.stdin.close()
            child.wait(timeout=10)
        except (OSError, subprocess.SubprocessError):
            child.kill()
            child.wait()
    if got is None:
        return None
    return Reading(processes=got[0], versions=got[1], at=at, pid=child.pid)


def _n(value):
    return f'{value:,.0f}'


def line(start, end, bound=BOUND):
    """The gate's `Host creations:` line from two readings (either may be
    None): the pid-versions spent between them, the seconds, the rate, the
    processes, and where the counter stands against its bound."""
    if start is None or end is None:
        which = ('start and end' if start is None and end is None else 'start' if start is None else 'end')
        return f'Host creations: n/a (the counter could not be read at {which})'
    spent = end.versions - start.versions
    seconds = max(end.at - start.at, 0.0)
    rate = spent / seconds if seconds > 0 else 0.0
    share = end.versions / bound
    text = (f'Host creations: {_n(spent)} over {_n(seconds)} s, {_n(rate)}/s '
            f'({_n(end.processes - start.processes)} processes); '
            f'counter {_n(end.versions)} of {_n(bound)} ({100 * share:.1f} %)')
    if rate > STORM_RATE:
        text += f'; STORM: past {_n(STORM_RATE)}/s, idle is 17 to 60/s'
    if share >= RESTART_SHARE:
        text += f'; RESTART: past {RESTART_SHARE:.0%} of the bound, and only a reboot resets it'
    return text


NUMBER = r'(\d[\d,]*)'
LINE = re.compile(rf'Host creations: (?:(n/a)|{NUMBER} over {NUMBER} s, {NUMBER}/s \({NUMBER} processes\); '
                  rf'counter {NUMBER} of {NUMBER} \(([\d.]+) %\))')


def parse(text):
    """A `Host creations:` line read back: a dict, `{}` for an `n/a` line,
    None when `text` is not one."""
    found = LINE.match(text)
    if not found:
        return None
    if found.group(1):
        return {}
    spent, seconds, rate, processes, counter, bound = (int(g.replace(',', '')) for g in found.groups()[1:7])
    return dict(spent=spent, seconds=seconds, rate=rate, processes=processes, counter=counter, bound=bound,
                share=float(found.group(8)), storm='STORM' in text, restart='RESTART' in text)


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    wait = float(argv[0]) if argv else 10.0
    start = read()
    if start is None:
        print('host_creations: the counters cannot be read here', file=sys.stderr)
        return 1
    time.sleep(wait)
    end = read()
    if end is None:
        print('host_creations: the counters cannot be read here', file=sys.stderr)
        return 1
    dt = end.at - start.at
    for label, r in (('start', start), ('end', end)):
        print(f'{label:<6} uniqueid={r.processes} idversion={r.versions} pid={r.pid}')
    print(f'over {dt:.1f}s: uniqueid +{end.processes - start.processes} '
          f'({(end.processes - start.processes) / dt:.0f}/s), pidversion +{end.versions - start.versions} '
          f'({(end.versions - start.versions) / dt:.0f}/s)')
    print(line(start, end))
    return 0


if __name__ == '__main__':
    sys.exit(main())
