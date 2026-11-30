#!/usr/bin/env python3
"""packet_leaves.py — the packets' open lines, by packet and by leaf (item 4885).

    RON_PACKETS_PRINT=1 zsh tools/check.sh test --release -p rondata checksum_lines::packets \\
        -- --test-threads 1 --nocapture 2> packets.log
    python3 tools/packet_leaves.py packets.log            # grouped by leaf, most packets first
    python3 tools/packet_leaves.py packets.log --by-packet

`RON_PACKETS_PRINT` prints, for each walked packet, its `PIN` row (twelve
`(the stream's ranges, ours, ranges parted)` in `STATE_LINES`' order) and,
for each parted line, a `FIRST` row — the first parted range's record,
field, byte offset and the aligned little-endian word round it on each side
— and a `FIELDS` row, the parted ranges by field
(`checksum_lines::packets::print_fields`). This joins them.

A line is open when either side walks a range of it and a range parts
(`the_packets_score_is_the_pins`). A packet the table does not pin (a `PIN`
whose run is not in `PINNED`) is left out and named: those are the rows
`tools/repin_packets.py` leaves alone. A leaf is `(line, field)` of the first
parted range; `--fields` groups by every parted field instead, counting the
packets whose line parts on it.

Tests: `tools/test_packet_leaves.py`.
"""
import argparse
import re
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TABLE = ROOT / 'crates/rondata/src/diff/checksum_lines/packets.rs'
LINES = ['units', 'builds', 'walls', 'ammo', 'deaths', 'groups', 'guys', 'leaders', 'cities',
         'items', 'goods', 'world']
PIN = re.compile(r'^PIN\t\("([^"]+)", (-?\d+), \[(.*)\]\),\s*$')
TUPLE = re.compile(r'\((\d+), (\d+), (\d+)\)')
ROW = re.compile(r'^\s*\(\s*"([^"]+)",\s*(-?\d+),\s*\[', re.M)


def pinned_runs(table=TABLE):
    """The runs `PINNED` holds, read off the table's rows."""
    text = Path(table).read_text()
    start = text.index('const PINNED')
    return {m.group(1) for m in ROW.finditer(text, start)}


def parse(log):
    """`{run: {'frame', 'pin', 'first': {line: row}, 'fields': {line: {field: n}}}}`."""
    out = {}
    for line in log.splitlines():
        m = PIN.match(line)
        if m:
            pin = [tuple(map(int, t)) for t in TUPLE.findall(m.group(3))]
            if len(pin) == 12:
                out.setdefault(m.group(1), {'first': {}, 'fields': {}}).update(
                    frame=int(m.group(2)), pin=pin)
            continue
        parts = line.rstrip('\n').split('\t')
        if parts[0] == 'FIRST' and len(parts) == 10:
            _, run, frame, ln, rec, field, off, ours, theirs, parted = parts
            out.setdefault(run, {'first': {}, 'fields': {}})['first'][ln] = {
                'record': int(rec), 'field': field, 'offset': int(off),
                'ours': ours, 'theirs': theirs, 'parted': int(parted)}
        elif parts[0] == 'FIELDS' and len(parts) == 5:
            _, run, frame, ln, body = parts
            fields = {}
            for kv in body.split(' '):
                if '=' in kv:
                    k, v = kv.rsplit('=', 1)
                    fields[k] = int(v)
            out.setdefault(run, {'first': {}, 'fields': {}})['fields'][ln] = fields
    return out


def open_lines(packets, held):
    """`[(run, frame, line, (theirs, ours, parted), first row or None, fields)]` for every
    open line of a held packet, in run then `LINES` order; and the runs left out."""
    rows, left = [], []
    for run in sorted(packets):
        p = packets[run]
        if 'pin' not in p:
            continue
        if run not in held:
            left.append(run)
            continue
        for ln, t in zip(LINES, p['pin']):
            if (t[0] or t[1]) and t[2]:
                rows.append((run, p['frame'], ln, t, p['first'].get(ln), p['fields'].get(ln, {})))
    return rows, left


def score(packets, held):
    """`(packets, lines agreeing, lines counted)` over the held packets."""
    n = agree = counted = 0
    for run, p in packets.items():
        if run not in held or 'pin' not in p:
            continue
        n += 1
        for t in p['pin']:
            if t[0] or t[1]:
                counted += 1
                agree += t[2] == 0
    return n, agree, counted


def by_leaf(rows, every_field=False):
    """`{(line, field): [row]}`, most packets first."""
    g = defaultdict(list)
    for r in rows:
        if every_field:
            for f in r[5] or {'?': r[3][2]}:
                g[(r[2], f)].append(r)
        else:
            g[(r[2], r[4]['field'] if r[4] else '?')].append(r)
    return dict(sorted(g.items(), key=lambda kv: (-len({x[0] for x in kv[1]}), kv[0])))


def fmt_row(r):
    run, frame, ln, (theirs, ours, parted), first, fields = r
    head = f'{run}\t{frame}\t{ln}\t{parted} of {theirs} parted (ours {ours})'
    if first:
        head += (f"\trecord {first['record']} {first['field']} byte {first['offset']}:"
                 f" ours {first['ours']} theirs {first['theirs']}")
    top = ' '.join(f'{k}={v}' for k, v in list(fields.items())[:6])
    return head + (f'\t[{top}]' if top else '')


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('log', type=Path, help='the stderr of a RON_PACKETS_PRINT walk')
    ap.add_argument('--by-packet', action='store_true', help='list by packet, not by leaf')
    ap.add_argument('--fields', action='store_true', help='group by every parted field')
    ap.add_argument('--file', type=Path, default=TABLE, help='the table holding PINNED')
    a = ap.parse_args(argv)
    packets = parse(a.log.read_text())
    held = pinned_runs(a.file)
    rows, left = open_lines(packets, held)
    n, agree, counted = score(packets, held)
    print(f'{n} packets, lines {agree} of {counted}: {len(rows)} open on '
          f'{len({r[0] for r in rows})} packets')
    for run in left:
        print(f'left out\t{run}: no pinned row')
    missing = sorted(set(held) - set(packets))
    if missing:
        print(f'not printed\t{len(missing)} pinned runs: {" ".join(missing)}')
    if a.by_packet:
        for r in rows:
            print(fmt_row(r))
        return 0
    for (ln, field), rs in by_leaf(rows, a.fields).items():
        runs = sorted({r[0] for r in rs})
        print(f'\n{len(runs)} packets\t{ln}\t{field}')
        for r in rs:
            print('    ' + fmt_row(r))
    return 0


if __name__ == '__main__':
    sys.exit(main())
