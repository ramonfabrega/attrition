#!/usr/bin/env python3
"""leaf_moves.py — what a parted record's fields did, a side, over the states before a leaf.

Six leaves of six in the tranche of 2026-12-23 were minted on a misreading:
the paragraph was written off the parted state alone, and the same record two
states before rewrote it every time (which side moved, and which stood). This
reads the output of `print_ranges … --rec LINE:RECORD` and says it:

    python3 tools/leaf_moves.py PRINT|-                      a print kept, or stdin
    python3 tools/leaf_moves.py --run INSTALL GAME.rcx TAKE STATE LINE:RECORD …

`--run` runs `print_ranges` itself, once a record, on the three states that
end on STATE. It never builds: with no binary it exits 2 and names the build
line. `--bin PATH` points it at another tree's.

The output, in this order: for each state the fields that differ; for each
two states running the moves only one side makes (and those both make, to
different values); then how many moves both make alike (`--both` lists them).

- **A record number is not one record.** On the units and builds lines every
  nation has its own record 16, and `--rec` prints them all: each is read
  apart, named by its `who`. `--who N` keeps one.
- **A field is held by its range, its place among the ranges of that name,
  and its name**: `path[k]#3: to_x`. A node taken off a path's head moves
  every node after it.
- `encrypt` (a leader's scrambled copies) is left out of the moves.
- **Out of step**: where the printer pairs two ranges of different lengths,
  the original's bytes are not the field ours' name says; the first such range
  is named, and what follows it in the record is not to be trusted. Where a
  list (the orders, the path) is longer on one side, the pairing can slip a
  range or two before that: read the list's count, then the lone ranges.
- A range one side alone holds has no value in the print; it is counted.

Exit 0 on a reading, 2 when there is nothing to read or the printer failed.
"""
import argparse
import ast
from collections import Counter
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
BINARY = ROOT / 'target/release/examples/print_ranges'
BUILD = 'cargo build --release -p rondata --example print_ranges'
SIDES = ('ours', 'original')

VALUE = re.compile(r'^(\d+) (\S+) record (-?\d+), (.*?), (ours|original): (.*)$')
ALONE = re.compile(r'^(\d+) (\S+) range \d+, record (-?\d+), (.*): (\d+) bytes in ours alone$')
THEIRS_ALONE = re.compile(r'^(\d+) (\S+) original range \d+: \d+ bytes in the original alone')
UNREAD = re.compile(r'^\d+: the record |^\w+: (ours emits|the record keeps)')


class Record:
    """One record on one state: its fields a side, and what is not a field."""

    def __init__(self, line, record):
        self.line, self.record = line, record
        self.who = None
        self.sides = {}
        self.alone = []
        self.out_of_step = None
        self.seen = Counter()
        self.names = set()


class Print:
    def __init__(self):
        self.states = {}        # state -> [Record], in print order
        self.theirs_alone = Counter()   # (state, line) -> ranges
        self.unread = []

    def merge(self, other):
        """Add another run of the same states: its records, and once only
        what every run prints whatever was asked."""
        for s, records in other.states.items():
            self.states.setdefault(s, []).extend(records)
        self.theirs_alone |= other.theirs_alone
        self.unread += [l for l in other.unread if l not in self.unread]


def literal(text):
    try:
        return ast.literal_eval(text)
    except (ValueError, SyntaxError, MemoryError, RecursionError):
        return text


def is_bytes(value):
    return isinstance(value, list) and all(isinstance(x, int) for x in value)


def fields(rng, nth, value):
    """`{(range, nth, name): value}` for one side of one range."""
    if is_bytes(value):
        return {(rng, nth, f'byte {k}'): x for k, x in enumerate(value)}
    if isinstance(value, list) and all(isinstance(p, tuple) and len(p) == 2 for p in value):
        out = {}
        for name, x in value:
            key, again = (rng, nth, name), 1
            while key in out:
                again += 1
                key = (rng, nth, f'{name}~{again}')
            out[key] = x
        return out
    return {(rng, nth, rng): value}


def shape(value):
    return len(value) if is_bytes(value) else type(value).__name__


def parse(lines, asked=()):
    """Read a print. `asked`: (line, record) pairs known to have been asked
    for, so that one ours alone holds on every state is still a record."""
    lines = [l.rstrip('\n') for l in lines]
    asked = set(asked)
    for l in lines:
        if m := VALUE.match(l):
            asked.add((m[2], int(m[3])))
    out, openers, current, pending = Print(), {}, {}, None

    def at(state, line, record, rng, opens):
        """The record a range belongs to: a new one where its opener recurs."""
        opener = openers.setdefault((line, record), rng)
        cur = current.get((state, line, record))
        if cur is None or (opens and rng == opener and rng in cur.names):
            cur = current[state, line, record] = Record(line, record)
            out.states.setdefault(state, []).append(cur)
        cur.names.add(rng)
        return cur

    for l in lines:
        if m := VALUE.match(l):
            state, line, record, rng, side = int(m[1]), m[2], int(m[3]), m[4], m[5]
            value = literal(m[6])
            # Ours is printed first; the original's own follows it.
            follows = side == 'original' and pending and pending[:4] == (state, line, record, rng)
            cur = at(state, line, record, rng, not follows)
            if not follows:
                cur.seen[rng] += 1
            nth = cur.seen[rng]
            if follows and shape(pending[4]) != shape(value):
                cur.out_of_step = cur.out_of_step or rng
                got = {(rng, nth, rng): value}      # not ours' fields: whole, as it stands
            else:
                got = fields(rng, nth, value)
            cur.sides.setdefault(side, {}).update(got)
            if cur.who is None and rng.startswith('who..'):
                cur.who = got.get((rng, nth, 'who'))
            pending = (state, line, record, rng, value) if side == 'ours' else None
        elif m := ALONE.match(l):
            if {(m[2], int(m[3])), (m[2], -1)} & asked:
                at(int(m[1]), m[2], int(m[3]), m[4], True).alone.append(m[4])
        elif m := THEIRS_ALONE.match(l):
            out.theirs_alone[int(m[1]), m[2]] += 1
        elif UNREAD.match(l):
            out.unread.append(l)
    return out


ABSENT = object()


def apart(a, b):
    """The keys two field maps differ on, in the order they are printed."""
    return [k for k in dict.fromkeys([*a, *b]) if a.get(k, ABSENT) != b.get(k, ABSENT)]


def moves(before, after):
    """`{key: (was, is)}`, one side over two states."""
    return {k: (before.get(k, ABSENT), after.get(k, ABSENT))
            for k in apart(before, after) if k[0] != 'encrypt'}


def split_moves(before, after):
    """(ours alone, theirs alone, both to different values, both alike)
    of one record over two states, each `[(key, ours' move, theirs')]`."""
    o, t = (moves(before.sides[s], after.sides[s]) for s in SIDES)
    out = ([], [], [], [])
    for k in dict.fromkeys([*o, *t]):
        a, b = o.get(k), t.get(k)
        out[0 if b is None else 1 if a is None else 3 if a == b else 2].append((k, a, b))
    return out


def show(value):
    text = 'absent' if value is ABSENT else str(value)
    return text if len(text) <= 120 else text[:117] + '...'


def spell(key):
    rng, nth, name = key
    place = rng + (f'#{nth}' if nth > 1 else '')
    return place if name == rng else f'{place}: {name}'


def keyed(records):
    """`{(line, record, who or its place): Record}` for one state."""
    out, nth = {}, Counter()
    for r in records:
        k = nth[r.line, r.record]
        nth[r.line, r.record] += 1
        key = (r.line, r.record, f'who {r.who}' if r.who is not None else f'#{k + 1}')
        while key in out:
            key = (*key[:2], key[2] + '+')
        out[key] = r
    return out


def report(p, both=False, who=None, limit=40):
    out = []

    def listed(rows, indent='    '):
        out.extend(indent + r for r in rows[:limit])
        if len(rows) > limit:
            out.append(f'{indent}... and {len(rows) - limit} more (--limit)')

    states = {s: {k: r for k, r in keyed(rs).items() if who is None or r.who in (who, None)}
              for s, rs in sorted(p.states.items())}
    out.extend(p.unread)
    for s, records in states.items():
        whole = 0
        out.append(f'== {s}')
        for key, r in records.items():
            label = f'{key[0]} {key[1]} {key[2]}'
            missing = [side for side in SIDES if side not in r.sides]
            if missing:
                what = 'in ours alone' if r.alone and len(missing) == 2 else \
                    f'no value for {" or ".join(missing)}'
                out.append(f'  {label}: {what}, {len(r.alone)} ranges in ours alone')
                continue
            a, b = (r.sides[side] for side in SIDES)
            keys = apart(a, b)
            if not keys and not r.alone:
                whole += 1
                continue
            out.append(f'  {label}: {len(keys)} fields differ')
            if r.out_of_step:
                out.append(f'    OUT OF STEP from {r.out_of_step}: the names after it are ours\' alone')
            listed([f'{spell(k)} ours {show(a.get(k, ABSENT))} | theirs {show(b.get(k, ABSENT))}'
                    for k in keys])
            if r.alone:
                names = ', '.join(f'{n} x{c}' if c > 1 else n for n, c in Counter(r.alone).items())
                out.append(f'    in ours alone: {names}')
        if whole:
            out.append(f'  {whole} records whole')
        for (state, line), n in sorted(p.theirs_alone.items()):
            if state == s:
                out.append(f'  {line}: {n} ranges in the original alone (the print names no record)')
    alike, parted = [], {k for rs in states.values() for k, r in rs.items()
                         if r.alone or len(r.sides) == 2 and apart(*(r.sides[s] for s in SIDES))}
    order = list(states)
    for s, q in zip(order, order[1:]):
        out.append(f'-- {s} -> {q}')
        still = 0
        for key in dict.fromkeys([*states[s], *states[q]]):
            a, b = states[s].get(key), states[q].get(key)
            label = f'{key[0]} {key[1]} {key[2]}'
            if a is None or b is None:
                out.append(f'  {label}: printed on {q if a is None else s} and not on {s if a is None else q}')
                continue
            if any(side not in r.sides for r in (a, b) for side in SIDES):
                out.append(f'  {label}: a side is absent, its moves are not read')
                continue
            ours, theirs, unlike, same = split_moves(a, b)
            if ours or theirs or unlike:
                parted.add(key)
            alike.append((s, q, key, same))
            if not (ours or theirs or unlike):
                still += 1
                continue
            slip = next((r.out_of_step for r in (a, b) if r.out_of_step), None)
            out.append(f'  {label}' + (f' (OUT OF STEP from {slip})' if slip else ''))
            for tag, rows, side in (('OURS ALONE', ours, 1), ('THEIRS ALONE', theirs, 2)):
                listed([f'{tag} {spell(r[0])} {show(r[side][0])} -> {show(r[side][1])}' for r in rows])
            listed([f'BOTH, APART {spell(k)} ours {show(x[0])} -> {show(x[1])} | '
                    f'theirs {show(y[0])} -> {show(y[1])}' for k, x, y in unlike])
        if still:
            out.append(f'  {still} records with no one-sided move')
    if len(order) > 1:
        out.append('== moves both make alike')
    others = Counter()
    for s, q, key, same in alike:
        if not both and key not in parted:
            others[s, q] += len(same)
            continue
        out.append(f'  {s} -> {q} {key[0]} {key[1]} {key[2]}: {len(same)}')
        if both:
            listed([f'{spell(k)} {show(x[0])} -> {show(x[1])}' for k, x, _ in same])
    out.extend(f'  {s} -> {q} the records that never part: {n}' for (s, q), n in others.items())
    return out


def run_printer(binary, args):
    """The print of each LINE:RECORD on the three states that end on STATE."""
    install, game, take, state, *records = args
    out = Print()
    for rec in dict.fromkeys(records):
        got = subprocess.run([str(binary), install, game, take, str(max(0, int(state) - 2)), state,
                              '--rec', rec], capture_output=True, text=True)
        if got.returncode not in (0, 1):
            raise Refused(f'print_ranges exited {got.returncode}: {got.stderr.strip()[-400:]}')
        line, record = rec.split(':')
        # Every run prints every parted range: keep what is this line's.
        out.merge(parse([l for l in got.stdout.splitlines()
                         if UNREAD.match(l) or l.split(' ', 2)[1:2] == [line]],
                        [(line, int(record))]))
    return out


class Refused(Exception):
    """A refusal: its message, and exit 2."""


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('args', nargs='+', metavar='PRINT | INSTALL GAME TAKE STATE LINE:RECORD')
    ap.add_argument('--run', action='store_true', help='run print_ranges over the three states ending on STATE')
    ap.add_argument('--bin', type=Path, default=BINARY, help='the print_ranges to run')
    ap.add_argument('--both', action='store_true', help='list the moves both sides make alike')
    ap.add_argument('--who', type=int, help='one nation\'s record of the number')
    ap.add_argument('--limit', type=int, default=40, help='rows a block (40)')
    a = ap.parse_args(argv)
    try:
        if a.run:
            if len(a.args) < 5 or not a.args[3].isdigit() or \
                    not all(re.fullmatch(r'\w+:-?\d+', r) for r in a.args[4:]):
                raise Refused('--run wants INSTALL GAME.rcx TAKE STATE LINE:RECORD …')
            if not a.bin.is_file():
                raise Refused(f'{a.bin} is not built, and this builds nothing: {BUILD}')
            p = run_printer(a.bin, a.args)
        elif len(a.args) != 1:
            raise Refused('one print, or --run')
        elif a.args[0] == '-':
            p = parse(sys.stdin)
        else:
            p = parse(Path(a.args[0]).read_text(errors='replace').splitlines())
    except (Refused, OSError) as e:
        print(f'leaf_moves: {e}', file=sys.stderr)
        return 2
    if not p.states:
        for l in p.unread:
            print(l)
        print('leaf_moves: no `--rec` record in the print', file=sys.stderr)
        return 2
    print('\n'.join(report(p, a.both, a.who, a.limit)))
    return 0


if __name__ == '__main__':
    sys.exit(main())
