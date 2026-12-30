#!/usr/bin/env python3
"""Replay a gate's library over its own durations, at the widths asked (item 5779).

    python3 tools/pool_replay.py <gate report dir> [--reserve measured] [--dilate 1.1]

No test runs. A finished gate's `isolated/rondata/measurements.jsonl` holds each
process's seconds, CPU, seats and reservation, and `isolated/lanes.json` the binaries
that ran beside the library; this packs the same processes, in the order they really
started, into another pool and prints what it takes. `eight` is what the gate did and
is the replay's own check: it has to come out at the gate's seconds.

The pool replayed: `BASE` seats are the library's by right, and `--lend` more are lent
it while the seats held on the host leave them idle (`LEND_TO`). A lent seat takes the
first one-seat process waiting, and is given only where the host's memory holds its
reservation too. `--other` is another job's lease through the run (a lane's gate).

What it does not know is what twelve walkers cost each other: `--dilate` multiplies the
seconds of every process, and the measure of it is `docs/TEST_PERFORMANCE.md`'s. The
pool-wide test's seconds at twelve are item 4640's two measures of it, as a ratio,
and a width between is on the line between them.

`--reserve measured` books an unmeasured test (8,192 MiB on the profile's word) at 1.5
times the peak this same gate saw, as a group's process is booked.
"""
import argparse
import heapq
import json
import math
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from resource_budget import MEMORY_MIB, QUANTUM_MIB

PROFILE = Path(__file__).resolve().parents[1] / 'docs/audit/2026-10-16-isolated-profile.json'

BASE = 8
LEND_TO = 16
UNKNOWN_MIB = 8192
# Item 4640, the field-coverage test at twelve over eight: seconds and CPU.
WIDE_SECONDS = 238.30 / 323.52
WIDE_CPU = 2566.20 / 2472.66


def processes(report):
    """The library's processes in the order they started, and the gate's own seconds."""
    profile = json.loads(PROFILE.read_text())['tests']
    held = {}
    for line in (report / 'isolated/rondata/measurements.jsonl').read_text().splitlines():
        row = json.loads(line)
        held.setdefault(row['log'], []).append(row)
    out = []
    for log, rows in held.items():
        timing = next(r['resource_timing'] for r in rows if r['resource_timing'])
        end = os.path.getmtime(log)
        out.append(dict(name=rows[0].get('group') or rows[0]['name'], start=end - timing['run_seconds'], end=end,
                        seconds=timing['run_seconds'], cpu=sum((r['user'] or 0) + (r['system'] or 0) for r in rows),
                        seats=rows[0]['cpu_slots'], widest=int(profile.get(rows[0]['name'], {}).get('cpu', 1)), mib=rows[0]['reservation_mib'],
                        peak=max((r['rss_bytes'] or 0) for r in rows) >> 20))
    out.sort(key=lambda p: p['start'])
    return out, max(p['end'] for p in out) - out[0]['start']


def measured(process):
    if process['mib'] != UNKNOWN_MIB:
        return process
    return dict(process, mib=max(QUANTUM_MIB, math.ceil(process['peak'] * 1.5 / QUANTUM_MIB) * QUANTUM_MIB))


def replay(jobs, side, *, lend=0, fixed=None, other=(0, 0), dilate=1.0):
    """`(seconds, CPU, lends refused for memory)`. `side` is `(seconds, seats, MiB)`;
    `fixed` is a pool of that width by right (`--library-slots 12`)."""
    base = fixed or BASE
    waiting = [dict(j) for j in jobs]
    clock = own = lent = lent_mib = own_mib = cpu = 0
    refused = 0
    running = []
    order = 0
    while waiting or running:
        beside_seats, beside_mib = (side[1], side[2]) if clock < side[0] else (0, 0)
        held = other[0] + beside_seats
        memory = other[1] + beside_mib
        while waiting and own + min(waiting[0]['seats'], base) <= base and (
                memory + own_mib + lent_mib + waiting[0]['mib'] <= MEMORY_MIB):
            job = waiting.pop(0)
            seats, extra = min(job['seats'], base), 0
            seconds, used = job['seconds'], job['cpu']
            if job['seats'] == BASE < job['widest']:
                # The test that books the pool: its width is given once, here.
                seats = min(base, job['widest'])
                extra = max(0, min(lend, job['widest'] - seats, LEND_TO - held - own - lent - seats))
                wider = (seats + extra - BASE) / 4
                seconds, used = seconds * (1 + (WIDE_SECONDS - 1) * wider), used * (1 + (WIDE_CPU - 1) * wider)
            order += 1
            own, own_mib, lent = own + seats, own_mib + job['mib'], lent + extra
            cpu += used * dilate
            heapq.heappush(running, (clock + seconds * dilate, order, seats, extra, job['mib'], 0))
        while lent < lend and held + own + lent < LEND_TO:
            at = next((i for i, j in enumerate(waiting) if j['seats'] == 1), None)
            if at is None:
                break
            if memory + own_mib + lent_mib + waiting[at]['mib'] > MEMORY_MIB:
                refused += 1
                break
            job = waiting.pop(at)
            order += 1
            lent, lent_mib = lent + 1, lent_mib + job['mib']
            cpu += job['cpu'] * dilate
            heapq.heappush(running, (clock + job['seconds'] * dilate, order, 0, 1, 0, job['mib']))
        end, _, seats, extra, mib, mib_lent = heapq.heappop(running)
        if clock < side[0] < end:
            # The binaries beside it end: the seats they held are asked again.
            heapq.heappush(running, (end, order, seats, extra, mib, mib_lent))
            clock = side[0]
            continue
        clock = end
        own, own_mib = own - seats, own_mib - mib
        lent, lent_mib = lent - extra, lent_mib - mib_lent
    return clock, cpu, refused


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('report', type=Path, nargs='+')
    parser.add_argument('--reserve', choices=('profile', 'measured', 'both'), default='both')
    parser.add_argument('--lend', type=int, default=4)
    parser.add_argument('--dilate', type=float, default=1.0)
    parser.add_argument('--other', default='4:32768', help="the lane's lease beside it, seats:MiB")
    args = parser.parse_args()
    lane = tuple(map(int, args.other.split(':')))
    for report in args.report:
        jobs, real = processes(report)
        beside = json.loads((report / 'isolated/lanes.json').read_text())['side']
        side = (max(row['end'] for row in beside), 4, 6144)
        print(f'== {report.name}: {len(jobs)} processes, {sum(j["cpu"] for j in jobs):.0f} CPU-s, {real:.0f} s')
        for reserve in ('profile', 'measured') if args.reserve == 'both' else (args.reserve,):
            held = [measured(j) for j in jobs] if reserve == 'measured' else jobs
            for other, beside_it in ((0, 0), 'none'), (lane, f'a lane of {lane[0]}'):
                for name, how in ('eight', dict()), ('eight and lent', dict(lend=args.lend)), ('twelve', dict(fixed=12)):
                    dilate = 1.0 if name == 'eight' else args.dilate
                    seconds, cpu, refused = replay(held, side, other=other, dilate=dilate, **how)
                    print(f'  {reserve:8} beside: {beside_it:11} {name:15} {seconds:6.0f} s  {cpu / seconds:5.2f} cores'
                          f'  {refused:4} lends refused for memory')
    return 0


if __name__ == '__main__':
    sys.exit(main())
