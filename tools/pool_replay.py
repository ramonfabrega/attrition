#!/usr/bin/env python3
"""Replay a gate's library over its own durations, at the widths asked (items 5779, 5783).

    python3 tools/pool_replay.py <gate report dir> [...] [--seconds <another gate's report dir>]

No test runs. A finished gate's `isolated/rondata/measurements.jsonl` holds each
process's seconds, CPU, seats and reservation, and `isolated/beside/*.log` the leases
of the lane beside the library, the gaps between them too; this packs the same
processes into another pool and prints what it takes, the seconds the host held more
than twelve seats, and the tail: from the last start of a process to the last one's end, the
reader that waits for them all (`isolated_tests.LAST`) left out.

- `as built` is the pool of item 5779 on a gate it ran: the lane beside counts as held until
  its first lease alone, and the processes start in the order they did. It is the replay's own
  check, and has to come out at the gate's seconds.
- `held` counts the lane until it has ended, and the seats a wide process waits for as its own.
- `held, by seconds` starts them longest first, by `--seconds`' own gate or by this one's.

The pool: `BASE` seats are the library's by right, and `--lend` more are lent it while the
seats held on the host leave them idle (`LEND_TO`), to the first one-seat process waiting,
where the host's memory holds its reservation too. `--other` is another job's lease
through the run (a lane's gate).

**What a crowded host costs** (`cost`), in a process's seconds and its CPU, against eight
seats held: `WARM` at twelve, and `CROWD` more at sixteen, on the line between. They were fitted over the
660 processes of three CPU-seconds and more that two gates of 2026-12-30 both ran, the
instructions the same (`docs/TEST_PERFORMANCE.md`, "Shared isolated runner"). A process's seconds are taken back to
eight seats by what was held while it ran, and cost again what is held in the replay. The
pool-wide test's seconds at twelve are item 4640's measures of it, as a ratio, and a width
between is on the line between them.

`--reserve measured` books an unmeasured test (8,192 MiB on the profile's word) at 1.5
times the peak this same gate saw, as a group's process is booked.
"""
import argparse
import contextlib
import json
import os
from pathlib import Path
import statistics
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
from resource_budget import LEND_FREE_MIB, LEND_TO, MEMORY_MIB
from isolated_tests import CLIENT_ALONE, LAST, PROFILE, UNKNOWN_MIB, group_memory, resource_timing
from test_runtime import DEFAULT_LIBRARY_SLOTS as BASE, LENT_LIBRARY_SLOTS

# Item 4640, the field-coverage test at twelve over eight: seconds and CPU.
WIDE_SECONDS = 238.30 / 323.52
WIDE_CPU = 2566.20 / 2472.66
FAST_CORES, CROWDED = 12, 16
WARM = (0.033, 0.026)
CROWD = (0.177, 0.130)


def cost(held, warm=WARM, crowd=CROWD):
    """What a process's seconds and its CPU are multiplied by with `held` seats held."""
    first = min(max(0, held - BASE), FAST_CORES - BASE) / (FAST_CORES - BASE)
    more = max(0, held - FAST_CORES) / (CROWDED - FAST_CORES)
    return tuple((1 + a * first) * (1 + b * more) for a, b in zip(warm, crowd))


def lane_of(report):
    """The leases of the lane beside, `(start, end, seats, MiB)`, off its binaries' logs. A client
    that waited for the pool to close (`isolated_tests.Beside.last`) is not among them: it held no
    seat while the pool stood, and `replay` ends with the pool."""
    out, waited = [], None
    with contextlib.suppress(OSError):
        side = json.loads((report / 'isolated/lanes.json').read_text())['side']
        if side and (side[-1]['name'], side[-1].get('seats')) == ('client', CLIENT_ALONE):
            waited = f'{len(side) - 1:02d}-client'  # A log's number is its place in the order they ran.
    for log in sorted((report / 'isolated/beside').glob('*.log')):
        if log.stem in (waited, f'{waited}-always'):
            continue
        timing = resource_timing(log)
        if timing and timing['admitted']:
            end = os.path.getmtime(log)
            out.append((end - timing['run_seconds'], end, timing['cpu_slots'], timing['reservation_mib']))
    return sorted(out)


def as_a_lane(leases, start):
    """The same as `replay` takes them: `(gap before it, seconds, seats, MiB)` each."""
    out = []
    for began, ended, seats, mib in leases:
        out.append((max(0.0, began - start), ended - began, seats, mib))
        start = max(start, ended)
    return out


def taken_back(jobs, leases):
    """Each process's seconds and CPU at eight seats held, by what was held as it ran."""
    held = [(j['start'], j['end'], j['seats']) for j in jobs] + [lease[:3] for lease in leases]
    edges = sorted({at for start, end, _ in held for at in (start, end)})
    spans = [(a, b, cost(sum(seats for start, end, seats in held if start <= a and end >= b)))
             for a, b in zip(edges, edges[1:])]
    out = []
    for job in jobs:
        mine = [(b - a, by) for a, b, by in spans if a >= job['start'] and b <= job['end']]
        total = sum(t for t, _ in mine)
        slower, dearer = (sum(t * by[n] for t, by in mine) / total if total else 1.0 for n in (0, 1))
        out.append(dict(job, seconds=job['seconds'] / slower, cpu=job['cpu'] / dearer))
    return out


def by_seconds(jobs, seconds):
    """Longest first as the runner orders them, `seconds` the gate's it reads; one of the
    pool's width before all, and the last that reads what the others leave after them."""
    known = [s for s in seconds.values() if s]
    typical = statistics.median(known) if known else 0.0
    return sorted(jobs, key=lambda j: (j['name'] in LAST, j['seats'] < BASE, -seconds.get(j['name'], typical)))


def processes(report):
    """The library's processes in the order they started, and the gate's own seconds."""
    profile = json.loads(PROFILE.read_text())['tests']
    held = {}
    for line in (report / 'isolated/rondata/measurements.jsonl').read_text().splitlines():
        row = json.loads(line)
        if row.get('kept'):
            continue  # Not run: its row is of the gate that left the record (item 5786).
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
    return out, max(p['end'] for p in out) - out[0]['start'] if out else 0.0


def measured(process):
    if process['mib'] != UNKNOWN_MIB:
        return process
    return dict(process, mib=group_memory(process['name'], {process['name']: process['peak']})[0])


def replay(jobs, lane=(), *, lend=0, fixed=None, other=(0, 0), warm=(0.0, 0.0), crowd=(0.0, 0.0), until_started=False):
    """What the library takes: its `seconds` and `cpu`, the `beside` lane's end, the seconds by
    seats the pool held (`at`) and the host did (`host`), the `tail` with nothing to start, and
    the lends `refused` for memory. `lane` is `(gap before it, seconds, seats, MiB)` a lease,
    one after another; `fixed` is a pool of that width by right (`--library-slots 12`);
    `until_started` counts the lane as held before its first lease alone, as item 5779 did."""
    base = fixed or BASE
    waiting, lane = list(jobs), [tuple(lease) for lease in lane]
    running, gap = [], lane[0][0] if lane else None
    clock = cpu = beside = begun = done = 0.0
    refused, at, host, on = 0, {}, {}, 0

    def held(key, whose=lambda job: True):
        return sum(job[key] for job in running if whose(job))

    def ours(job):
        return not job['side']

    def idle(head=False):
        """The seats that may be lent: `head` where the asker is the pool's next by right."""
        lanes = sum(job['seats'] for job in running if job['side'])
        claimed = max((seats for _, _, seats, _ in lane[on:]), default=0)
        own = held('seats', ours)
        if not until_started:
            lanes = max(lanes, claimed)
            if waiting and not head and min(waiting[0]['seats'], base) > 1:
                own = base
        elif not on and not lanes:
            lanes = claimed
        return LEND_TO - other[0] - own - lanes - held('lent')

    def start(job, seats, lent, faster=1.0, dearer=1.0):
        nonlocal begun
        begun = begun if job['name'] in LAST else clock
        waiting.remove(job)
        running.append(dict(left=job['seconds'] * faster, seats=seats, lent=lent, mib=job['mib'],
                            cpu=job['cpu'] * dearer / (job['seconds'] * faster), side=False, last=job['name'] in LAST))

    while waiting or any(map(ours, running)):
        while waiting and held('seats', ours) + min(waiting[0]['seats'], base) <= base and (
                other[1] + held('mib') + waiting[0]['mib'] <= MEMORY_MIB) and (
                waiting[0]['name'] not in LAST or not any(map(ours, running))):
            job, seats, lent = waiting[0], min(waiting[0]['seats'], base), 0
            wider = 0.0
            if job['widest'] > BASE <= job['seats']:
                # The test that books the pool: its width is given once, here.
                seats = min(base, job['widest'])
                lent = max(0, min(lend, job['widest'] - seats, idle(True) - seats))
                wider = (seats + lent - job['seats']) / 4
            start(job, seats, lent, 1 + (WIDE_SECONDS - 1) * wider, 1 + (WIDE_CPU - 1) * wider)
        # The lane's first lease lands on the library's head, and any other as its gap ends.
        if gap is not None and gap <= 1e-6:
            _, seconds, seats, mib = lane[on]
            running.append(dict(left=seconds, seats=seats, lent=0, mib=mib, cpu=0.0, side=True, last=False))
            on, gap = on + 1, None
        while held('lent') < lend and idle() > 0:
            job = next((job for job in waiting if job['seats'] == 1 and job['name'] not in LAST), None)
            if job is None:
                break
            if other[1] + held('mib') + job['mib'] + LEND_FREE_MIB > MEMORY_MIB:
                refused += 1
                break
            start(job, 0, 1)
        busy = other[0] + held('seats') + held('lent')
        slower, dearer = cost(busy, warm, crowd)
        step = min(job['left'] for job in running) * slower
        if gap is not None:
            step = min(step, gap)
        seats = held('seats', ours) + held('lent')
        at[seats] = at.get(seats, 0.0) + step
        host[busy] = host.get(busy, 0.0) + step
        clock += step
        cpu += held('cpu') * step * dearer / slower
        for job in running:
            job['left'] -= step / slower
        if gap is not None:
            gap -= step
        if any(job['side'] and job['left'] < 1e-6 for job in running):
            beside, gap = clock, lane[on][0] if on < len(lane) else None
        if any(ours(job) and not job['last'] and job['left'] < 1e-6 for job in running):
            done = clock
        running = [job for job in running if job['left'] >= 1e-6]
    return dict(seconds=clock, cpu=cpu, beside=beside, at=at, host=host, tail=done - begun, refused=refused)


def said(name, ran):
    past = sum(t for seats, t in ran['host'].items() if seats > LEND_TO)
    return (f"{name:24} {ran['seconds']:6.0f} s  {ran['cpu'] / ran['seconds']:5.2f} cores  {ran['cpu']:6.0f} CPU-s  the lane beside "
            f"{ran['beside']:5.0f} s  past twelve {past:4.0f} s  tail {ran['tail']:4.0f} s  "
            f"{ran['refused']:4} lends refused for memory")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('report', type=Path, nargs='+')
    parser.add_argument('--reserve', choices=('profile', 'measured'), default='profile')
    parser.add_argument('--lend', type=int, default=LENT_LIBRARY_SLOTS)
    parser.add_argument('--seconds', type=Path, metavar='REPORT', help="the gate whose seconds order `held, by seconds`")
    parser.add_argument('--other', default='4:32768', help="the lane's lease beside it, seats:MiB")
    args = parser.parse_args()
    lane = tuple(map(int, args.other.split(':')))
    for report in args.report:
        ran, real = processes(report)
        leases = lane_of(report)
        side = as_a_lane(leases, ran[0]['start'])
        jobs = taken_back(ran, leases)
        if args.reserve == 'measured':
            jobs = [measured(job) for job in jobs]
        of = processes(args.seconds)[0] if args.seconds else ran
        ordered = by_seconds(jobs, {job['name']: job['seconds'] for job in of})
        print(f'== {report.name}: {len(jobs)} processes, {sum(j["cpu"] for j in ran):.0f} CPU-s, {real:.0f} s')
        for other, beside_it in ((0, 0), 'no lane'), (lane, f'a lane of {lane[0]}'):
            for name, order, how in (('eight', jobs, {}), ('as built', jobs, dict(lend=args.lend, until_started=True)),
                                     ('held', jobs, dict(lend=args.lend)), ('held, by seconds', ordered, dict(lend=args.lend))):
                print(f'  {beside_it:11}', said(name, replay(order, side, other=other, warm=WARM, crowd=CROWD, **how)))
    return 0


if __name__ == '__main__':
    sys.exit(main())
