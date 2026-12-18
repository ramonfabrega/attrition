#!/usr/bin/env python3
"""Replay a booking gate's drained clock against every lease the host ran (item 5374).

A drain beginning at `t` takes each slot as it frees and refuses every newcomer, so it
waits `wait(t)`: the longest remaining life of a lease in flight at `t`. Item 5368's
drain yields past `DRAIN_PATIENCE`: it lets the host go until the leases in flight then
have ended, and drains again, at most `DRAIN_YIELDS` times, then holds. This replays
both rules at the instants asked and prints what a booking gate would wait, what the
lanes would wait behind it (the seconds a drain refuses newcomers), and each attempt.

The leases are the host ledger (`resource_budget.LEDGER`, every lease since item 5374)
and, for the time before it, the lane gates' kept reports under `gates/item-*/`: an
isolated test's lease ends at its log's mtime, and a step log's leases are laid back to
back from the step log's mtime. A booking gate's own leases end before its clock, so
they are never the ones its drain waits on. A lease outside both (a worker's
`check.sh` before the ledger) is passed by hand as `--lease START END WHAT`.

The replay keeps the real start of every lease. A newcomer a real drain refused starts
later in the record than it would have beside a yielding drain; the measure says so
rather than guessing the earlier start.

    python3 tools/drain_replay.py --since 2026-12-18T08:43-05:00 --until 2026-12-18T11:43-05:00
    python3 tools/drain_replay.py --at 2026-12-18T09:54:40-05:00 \\
        --lease 2026-12-18T09:46-05:00 2026-12-18T10:16-05:00 'lane-5365 check.sh test -p client --bins'
"""
import argparse
from datetime import datetime
import glob
import json
import os
from pathlib import Path
import statistics
import sys
import time

sys.path.insert(0, str(Path(__file__).resolve().parent))
import resource_budget as budget

GATES = Path.home() / 'Library/Caches/attrition/gates'
TIMING = 'resource budget timing: '


def ledger_leases(directory=budget.DEFAULT):
    """(start, end, cpu, what) for every admitted lease the ledger and its rotation hold."""
    found = []
    for name in (budget.LEDGER.replace('.jsonl', '.1.jsonl'), budget.LEDGER):
        try:
            lines = (Path(directory) / name).read_text(errors='replace').splitlines()
        except FileNotFoundError:
            continue
        for line in lines:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            # An admission-off run holds no slot, so no drain waits on it
            # (as `gate_leases` reads; the reader of item 5374, item 5375).
            if (row.get('admitted') and row.get('admission') != 'off'
                    and isinstance(row.get('since'), (int, float)) and isinstance(row.get('end'), (int, float))):
                found.append((row['since'], row['end'], row.get('cpu', 1),
                              f"{row.get('command', '')} in {row.get('cwd', '')}"))
    return found


def _timings(path):
    rows = []
    for line in open(path, errors='replace'):
        if TIMING + '{' in line and '[mock' not in line:
            try:
                rows.append(json.JSONDecoder().raw_decode(line.split(TIMING, 1)[1])[0])
            except ValueError:
                continue
    return rows


def gate_leases(gates=GATES):
    """(start, end, cpu, what) for every lease the lane gates' kept reports hold."""
    found = []
    for gate in sorted(glob.glob(f'{gates}/item-*/gate-*')):
        if not os.path.isdir(gate):
            continue
        item = Path(gate).parent.name
        for measurements in glob.glob(f'{gate}/isolated/*/measurements.jsonl'):
            groups = set()
            for line in open(measurements, errors='replace'):
                try:
                    row = json.loads(line)
                except ValueError:
                    continue
                timing, log = row.get('resource_timing') or {}, row.get('log')
                if not log or not timing.get('admitted') or not os.path.exists(log):
                    continue
                # A batch's members share one lease: count it once.
                if row.get('group'):
                    if row['group'] in groups:
                        continue
                    groups.add(row['group'])
                end = os.path.getmtime(log)
                found.append((end - timing['run_seconds'], end, timing.get('cpu_slots', 1),
                              f"{item} {row.get('group') or row.get('name')}"))
        for step in glob.glob(f'{gate}/*.log'):
            end = os.path.getmtime(step)
            for timing in reversed([r for r in _timings(step) if r.get('admitted') and r.get('admission') != 'off']):
                start = end - timing['run_seconds']
                found.append((start, end, timing.get('cpu_slots', 1), f'{item} {Path(step).name}'))
                end = start - timing['wait_seconds']
    return found


def wait(leases, t):
    """What a drain beginning at `t` waits: the longest remaining life in flight."""
    return max((end - t for start, end, _, _ in leases if start <= t < end), default=0.0)


def in_flight_end(leases, t):
    return max((end for start, end, _, _ in leases if start <= t < end), default=t)


def replay(leases, t0, patience=budget.DRAIN_PATIENCE, yields=budget.DRAIN_YIELDS):
    """A drain begun at `t0` under item 5368's rule: (booking wait, lanes frozen, attempts).
    Each attempt is the seconds that drain refused newcomers; a yield's own wait refuses none."""
    t, frozen, attempts = t0, 0.0, []
    for count in range(yields + 1):
        w = wait(leases, t)
        if w <= patience or count == yields:
            attempts.append(w)
            return t + w - t0, frozen + w, attempts
        attempts.append(float(patience))
        frozen += patience
        t = max(in_flight_end(leases, t + patience), t + patience)


def instant(text):
    try:
        return float(text)
    except ValueError:
        return datetime.fromisoformat(text).timestamp()


def quantile(values, p):
    ordered = sorted(values)
    return ordered[min(len(ordered) - 1, int(p * len(ordered)))]


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--since', type=instant, help='first instant of a sweep (ISO or epoch)')
    parser.add_argument('--until', type=instant, help='last instant of a sweep')
    parser.add_argument('--step', type=float, default=10.0, help='seconds between a sweep\'s instants')
    parser.add_argument('--at', type=instant, action='append', default=[], help='an instant a drain began')
    parser.add_argument('--lease', nargs=3, action='append', default=[], metavar=('START', 'END', 'WHAT'),
                        help='a lease no record holds, read elsewhere')
    parser.add_argument('--gates', type=Path, default=GATES)
    parser.add_argument('--ledger', type=Path, default=budget.DEFAULT, help='the budget directory')
    parser.add_argument('--patience', type=float, default=budget.DRAIN_PATIENCE,
                        help='seconds a drain holds before it yields (item 5375: the 180 s rows by flag)')
    args = parser.parse_args(argv)
    if not args.at and (args.since is None or args.until is None):
        parser.error('--at, or --since and --until')
    leases = ledger_leases(args.ledger) + gate_leases(args.gates)
    leases += [(instant(a), instant(b), 0, what) for a, b, what in args.lease]
    print(f'leases: {len(leases)} (ledger and kept lane gates, {len(args.lease)} by hand); '
          f'patience {args.patience:g} s, {budget.DRAIN_YIELDS} yields')
    for t in args.at:
        booking, frozen, attempts = replay(leases, t, patience=args.patience)
        print(f'{time.strftime("%Y-%m-%d %H:%M:%S %z", time.localtime(t))}: held as before {wait(leases, t):.0f} s; '
              f'yielding: the booking gate {booking:.0f} s, the lanes {frozen:.0f} s, '
              f'attempts {[round(a) for a in attempts]}')
    if args.since is not None and args.until is not None:
        rows = []
        t = args.since
        while t < args.until:
            rows.append((wait(leases, t),) + replay(leases, t, patience=args.patience))
            t += args.step
        print(f'a drain begun every {args.step:g} s, {len(rows)} instants:')
        for name, values in [('held as before (the booking gate and the lanes)', [r[0] for r in rows]),
                             ('yielding: the booking gate', [r[1] for r in rows]),
                             ('yielding: the lanes', [r[2] for r in rows])]:
            print(f'  {name}: median {quantile(values, .5):.0f} s, p90 {quantile(values, .9):.0f}, '
                  f'p99 {quantile(values, .99):.0f}, max {max(values):.0f}; '
                  f'over the patience {sum(v > args.patience for v in values) / len(values):.1%}')
        second = [r[3][1] for r in rows if len(r[3]) > 1]
        third = [r[3][2] for r in rows if len(r[3]) > 2]
        print(f'  a second drain: {len(second)} instants' + (
            f', median {statistics.median(second):.0f} s, max {max(second):.0f}' if second else ''))
        print(f'  a third, held: {len(third)} instants' + (
            f', median {statistics.median(third):.0f} s, max {max(third):.0f}' if third else ''))
    return 0


if __name__ == '__main__':
    sys.exit(main())
