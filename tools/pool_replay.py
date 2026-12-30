#!/usr/bin/env python3
"""Replay a gate's library over its own durations, at the widths asked (item 5779).

    python3 tools/pool_replay.py <gate report dir> [--reserve measured] [--crowd 0.23 0.155]

No test runs. A finished gate's `isolated/rondata/measurements.jsonl` holds each
process's seconds, CPU, seats and reservation, and `isolated/lanes.json` the binaries
that ran beside the library; this packs the same processes, in the order they really
started, into another pool and prints what it takes. `eight` is what the gate did and
is the replay's own check: it has to come out at the gate's seconds.

The pool replayed: `BASE` seats are the library's by right, and `--lend` more are lent
it while the seats held on the host leave them idle (`LEND_TO`). A lent seat takes the
first one-seat process waiting, and is given only where the host's memory holds its
reservation too. `--other` is another job's lease through the run (a lane's gate).

The gates' seconds were taken at twelve seats held (eight, and four beside), the
host's fast cores and all that is ever lent to. `--crowd` is what a process's seconds and its CPU
grow by at sixteen, where a lane holds four more,
measured on a slice (`docs/TEST_PERFORMANCE.md`, "Shared isolated runner"); between
the two it is on the line. The pool-wide test's seconds at twelve are item 4640's
measures of it, as a ratio, and a width between is on the line between them.

`--reserve measured` books an unmeasured test (8,192 MiB on the profile's word) at 1.5
times the peak this same gate saw, as a group's process is booked.
"""
import argparse
import json
import math
import os
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from resource_budget import LEND_FREE_MIB, LEND_TO, MEMORY_MIB
from isolated_tests import PROFILE, UNKNOWN_MIB, group_memory
from test_runtime import DEFAULT_LIBRARY_SLOTS as BASE, LENT_LIBRARY_SLOTS

# Item 4640, the field-coverage test at twelve over eight: seconds and CPU.
WIDE_SECONDS = 238.30 / 323.52
WIDE_CPU = 2566.20 / 2472.66
FAST_CORES, CROWDED = 12, 16
CROWD = 0.23
CROWD_CPU = 0.155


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
    return dict(process, mib=group_memory(process['name'], {process['name']: process['peak']})[0])


def replay(jobs, side, *, lend=0, fixed=None, other=(0, 0), crowd=(0.0, 0.0)):
    """What the library takes: its `seconds` and `cpu`, the `beside` binaries' end, the
    seconds by seats the pool held (`at`), and the lends `refused` for memory. `side` is
    `(seconds, seats, MiB)`; `fixed` is a pool of that width by right (`--library-slots 12`)."""
    base = fixed or BASE
    waiting = list(jobs)
    running = [dict(left=side[0], seats=side[1], lent=0, mib=side[2], cpu=0.0, side=True)]
    clock = cpu = beside = 0.0
    refused, at = 0, {}

    def held(key, whose=lambda job: True):
        return sum(job[key] for job in running if whose(job))

    def idle():
        return LEND_TO - other[0] - held('seats') - held('lent')

    def start(job, seats, lent, faster=1.0, dearer=1.0):
        waiting.remove(job)
        running.append(dict(left=job['seconds'] * faster, seats=seats, lent=lent, mib=job['mib'],
                            cpu=job['cpu'] * dearer / (job['seconds'] * faster), side=False))

    while waiting or any(not job['side'] for job in running):
        ours = lambda job: not job['side']
        while waiting and held('seats', ours) + min(waiting[0]['seats'], base) <= base and (
                other[1] + held('mib') + waiting[0]['mib'] <= MEMORY_MIB):
            job, seats, lent = waiting[0], min(waiting[0]['seats'], base), 0
            wider = 0.0
            if job['seats'] == BASE < job['widest']:
                # The test that books the pool: its width is given once, here.
                seats = min(base, job['widest'])
                lent = max(0, min(lend, job['widest'] - seats, idle() - seats))
                wider = (seats + lent - BASE) / 4
            start(job, seats, lent, 1 + (WIDE_SECONDS - 1) * wider, 1 + (WIDE_CPU - 1) * wider)
        while held('lent') < lend and idle() > 0:
            job = next((job for job in waiting if job['seats'] == 1), None)
            if job is None:
                break
            if other[1] + held('mib') + job['mib'] + LEND_FREE_MIB > MEMORY_MIB:
                refused += 1
                break
            start(job, 0, 1)
        busy = other[0] + held('seats') + held('lent')
        cost, dearer = (1 + more * max(0, busy - FAST_CORES) / (CROWDED - FAST_CORES) for more in crowd)
        step = min(job['left'] for job in running) * cost
        seats = held('seats', ours) + held('lent')
        at[seats] = at.get(seats, 0.0) + step
        clock += step
        cpu += held('cpu') * step * dearer / cost
        for job in running:
            job['left'] -= step / cost
        if any(job['side'] and job['left'] < 1e-6 for job in running):
            beside = clock
        running = [job for job in running if job['left'] >= 1e-6]
    return dict(seconds=clock, cpu=cpu, beside=beside, at=at, refused=refused)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('report', type=Path, nargs='+')
    parser.add_argument('--reserve', choices=('profile', 'measured', 'both'), default='both')
    parser.add_argument('--lend', type=int, default=LENT_LIBRARY_SLOTS)
    parser.add_argument('--crowd', type=float, nargs=2, default=(CROWD, CROWD_CPU), metavar=('SECONDS', 'CPU'),
                        help='0 0 to suppose that a process takes what it took')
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
                    ran = replay(held, side, other=other, crowd=args.crowd, **how)
                    print(f"  {reserve:8} beside: {beside_it:11} {name:15} {ran['seconds']:6.0f} s  {ran['cpu'] / ran['seconds']:5.2f} cores"
                          f"  {ran['cpu']:6.0f} CPU-s  the binaries beside {ran['beside']:5.0f} s  {ran['refused']:4} lends refused for memory")
    return 0


if __name__ == '__main__':
    sys.exit(main())
