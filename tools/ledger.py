#!/usr/bin/env python3
"""ledger.py — the readings' ledger, read for a lane before it reads.

    python3 tools/ledger.py                # every open row, one line each
    python3 tools/ledger.py get_cost       # the open rows on a function, whole
    python3 tools/ledger.py 0x666a40       # the open rows whose listing holds an address
    python3 tools/ledger.py --count        # the open count alone
    python3 tools/ledger.py --write-count  # the same, and a count written in the file is taken out

`docs/audit/2026-11-28-readings-1128.md` holds the second readings' rows a
pass ratified at the address: each names the original's site, ours' site
and the rule to build. A row is **open** while its status reads `RATIFIED`
and it is not paperwork; a pass strikes one by rewriting its status to
`BUILT <sha> (<item>)`.

Why (the pass of 2026-11-29, second; DECISIONS 165 §3): the ledger's row for
the Versailles term stood open from 2026-11-28, with its listing range and
its three tuning rows. Item 4852 spent a first act reading the same listing
to name the term, item 4854 built it from that reading, and neither journal
names the ledger. The row's text names no function, only a listing range,
so a grep for `get_cost` would not have found it either: this resolves each
range to the function that holds it through the decompile export's index,
and `tools/brief.py` puts the open rows on a row lane's desk.

**The ledger states no open count** (the pass of 2026-12-25): this prints it.
The file held one sentence, "**<n> open at the pass of ...**", held to the
rows by a test and rewritten by `--write-count`, and every pair of landings
that struck rows conflicted on it: three merges of six in one night. A lane
strikes its rows and writes no number. `--write-count` stays for a lane that
runs it by habit: it takes out any such sentence it finds, touches nothing
else, and prints the count.

A term is a name (matched without case against the row and against the
functions its listings sit in) or an address (`0x666a40`, `666a40` or
`Name@00666a40`): a row matches an address inside one of its listing ranges
or inside a function it names, by the index's extents. Exit 0 when a row
matched or none was asked for, 1 when the term names no open row, 2 on an
error. `tools/explore/test_ledger.py`.
"""
import argparse
import bisect
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LEDGER = ROOT / 'docs/audit/2026-11-28-readings-1128.md'
INDEX = Path.home() / 'ghidra-projects/decomp/INDEX.tsv'

ROW = re.compile(r'^- \*\*(A-\d+) / (.+?)\*\* — (.+?)\. Read at: (.*)$')
NAMED = re.compile(r'([A-Za-z_][\w:]*) \(0x([0-9a-fA-F]{6,8})\)')
RANGE = re.compile(r'\b([0-9a-f]{6})-([0-9a-f]{6})\b')
OURS = re.compile(r'`((?:[a-z_]+/)+[a-z_]+\.rs)(?::\d+)?')


def load_index(path=INDEX):
    """`(addresses, names)`, sorted by address; empty when the export is not on this machine."""
    if not Path(path).exists():
        return [], []
    rows = []
    for line in Path(path).read_text().splitlines():
        cells = line.split('\t')
        if len(cells) >= 2:
            try:
                rows.append((int(cells[0], 16), cells[1]))
            except ValueError:
                continue
    rows.sort()
    return [a for a, _ in rows], [n for _, n in rows]


def holder(index, address):
    """The function whose extent holds `address`: `(start, end, name)`, or None."""
    addresses, names = index
    i = bisect.bisect_right(addresses, address) - 1
    if i < 0:
        return None
    end = addresses[i + 1] if i + 1 < len(addresses) else addresses[i] + 0x10000
    return addresses[i], end, names[i]


def rows(text, index=([], [])):
    """Every row of the ledger: family, title, status, the body, its extents and its functions."""
    out = []
    for line in text.splitlines():
        m = ROW.match(line)
        if not m:
            continue
        family, title, status, body = m.groups()
        extents, functions = [], []
        for lo, hi in RANGE.findall(body):
            lo, hi = int(lo, 16), int(hi, 16)
            extents.append((lo, hi))
            h = holder(index, lo)
            if h and h[2] not in functions:
                functions.append(h[2])
        for name, address in NAMED.findall(body):
            address = int(address, 16)
            h = holder(index, address)
            if h and h[0] == address:
                extents.append((h[0], h[1] - 1))
            else:
                extents.append((address, address))
            if name not in functions:
                functions.append(name)
        ours = []
        for path in OURS.findall(body):
            if path not in ours:
                ours.append(path)
        out.append({'family': family, 'title': title, 'status': status, 'body': body,
                    'extents': extents, 'functions': functions, 'ours': ours, 'line': line})
    return out


def is_open(row):
    """Ratified, code-changing and unbuilt: the status a pass has not rewritten."""
    return row['status'].startswith('RATIFIED') and 'paperwork' not in row['status']


def address_of(term):
    """A term's address, or None when it is a name."""
    t = term.rsplit('@', 1)[-1].lower().removeprefix('0x')
    if re.fullmatch(r'[0-9a-f]{6,8}', t) and ('@' in term or term.lower().startswith('0x')
                                               or re.fullmatch(r'[0-9a-f]{6,8}', term.lower())):
        return int(t, 16)
    return None


def matching(open_rows, term):
    address = address_of(term)
    if address is not None:
        return [r for r in open_rows if any(lo <= address <= hi for lo, hi in r['extents'])]
    t = term.lower()
    return [r for r in open_rows
            if t in r['line'].lower() or any(t in f.lower() for f in r['functions'])]


def short(row):
    where = ', '.join(row['functions']) or 'no function resolved'
    ours = ', '.join(row['ours']) or 'no site named'
    return f"{row['family']} / {row['title']}: {where}; ours {ours}"


def desk(text=None, index=None):
    """The lines `tools/brief.py` pastes: the open count and each open row in one line."""
    text = LEDGER.read_text() if text is None else text
    index = load_index() if index is None else index
    open_rows = [r for r in rows(text, index) if is_open(r)]
    return [f'{len(open_rows)} open'] + [short(r) for r in open_rows]


COUNT = re.compile(r'\*\*\d+ open at the pass of [^*]+\*\*(?:\. ?)?')


def count_sentences(text):
    """The open counts the ledger states in writing: none, since the pass of 2026-12-25."""
    return [m.group(0) for m in COUNT.finditer(text)]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('term', nargs='?', help='a function name or an address')
    ap.add_argument('--count', action='store_true', help='print the open count alone')
    ap.add_argument('--write-count', action='store_true', help='take a count written in the ledger out of it, and print the open count')
    ap.add_argument('--ledger', type=Path, default=LEDGER)
    ap.add_argument('--index', type=Path, default=INDEX)
    args = ap.parse_args(argv)
    if not args.ledger.exists():
        print(f'ledger.py: no ledger at {args.ledger}', file=sys.stderr)
        return 2
    if args.write_count:
        text = args.ledger.read_text()
        said = count_sentences(text)
        if said:
            args.ledger.write_text(COUNT.sub('', text))
        print(f'ledger.py: {len(said)} count sentence(s) taken out; the ledger states no count', file=sys.stderr)
        print(sum(is_open(r) for r in rows(text)))
        return 0
    index = load_index(args.index)
    if not index[0]:
        print(f'ledger.py: no decompile index at {args.index}; listing ranges resolve to no function',
              file=sys.stderr)
    open_rows = [r for r in rows(args.ledger.read_text(), index) if is_open(r)]
    if args.count:
        print(len(open_rows))
        return 0
    if args.term is None:
        print(f'{len(open_rows)} open ratified rows ({args.ledger.relative_to(ROOT)}):')
        for r in open_rows:
            print(f'- {short(r)}')
        return 0
    found = matching(open_rows, args.term)
    if not found:
        print(f'no open row names {args.term} ({len(open_rows)} open)')
        return 1
    for r in found:
        print(r['line'])
        print(f"  functions: {', '.join(r['functions']) or 'none resolved'}")
    return 0


if __name__ == '__main__':
    sys.exit(main())
