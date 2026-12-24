#!/usr/bin/env python3
"""seam_table.py — the pass's seam table from `held_seams`' files (docs/LOOP.md, the pass's first act 10).

    RON_SEAMS_DIR=<dir> zsh tools/check.sh test --release -p rondata --features seam-count -- held_seams --test-threads 6
    python3 tools/seam_table.py <dir>

`held_seams` writes `seams-<battery>.txt`, every seam hook each held-out
walk enters with its first state marked against the walk's first parting.
This prints the hooks an open row enters and no whole row does, nearest
its row's first parting first, and marks the ones inside DECISIONS 157 §5's
reach: entered before the first parting or within 100 states past it. Four
passes built this table by hand before it was a file (the pass of
2026-11-27).

**A battery whose walk wrote no file is named, exit 1** (the pass of
2026-12-07, second; DECISIONS 179 §7): the batteries are the ones
`held_seams.rs` walks, read from its source. The eighteenth's walk outran
the runner's 1,800 s and the table read "136 walks, 0 open", exit 0, over
seven open rows.
"""
import re
import sys
from pathlib import Path

ROW = re.compile(r'^row (\d+) run\w+: \d+ states, (?:first parting state (\d+)|whole)')
HOOK = re.compile(r'^\s+([<=>])\s+(\d+)\s+(\d+)\s+(\S+)$')
REACH = 100
SOURCE = Path(__file__).resolve().parents[1] / 'crates/rondata/src/diff/held_seams.rs'
# `[\w-]+`: the twenty-first on are hyphenated, and `\w+` read 21 of 39.
# `count_orders`: the orders rule's files, which are in no battery.
WALKED = re.compile(r'count_(?:battery|orders)\(&\w+, "([\w-]+)"\)')


def walked(source):
    """The batteries `held_seams.rs` walks, in its order."""
    return WALKED.findall(source)


def missing(directory, source):
    """The walked batteries with no `seams-<battery>.txt` in `directory`."""
    have = {path.stem.split('-', 1)[1] for path in Path(directory).glob('seams-*.txt')}
    return [battery for battery in walked(source) if battery not in have]


def read(directory):
    """`[(battery, row, parting or None, [(first, entries, hook)])]`."""
    walks = []
    for path in sorted(Path(directory).glob('seams-*.txt')):
        battery = path.stem.split('-', 1)[1]
        for line in path.read_text().splitlines():
            m = ROW.match(line)
            if m:
                walks.append((battery, int(m[1]), int(m[2]) if m[2] else None, []))
                continue
            m = HOOK.match(line)
            if m and walks:
                walks[-1][3].append((int(m[2]), int(m[3]), m[4]))
    return walks


def table(walks):
    """The rows of the table, `(past, battery, row, parting, first, entries, hook)`."""
    whole = {h for _, _, parting, hooks in walks if parting is None for _, _, h in hooks}
    rows = [(first - parting, battery, row, parting, first, entries, hook)
            for battery, row, parting, hooks in walks if parting is not None
            for first, entries, hook in hooks if hook not in whole]
    return sorted(rows)


def main(argv, source=None):
    if len(argv) != 2:
        print(__doc__, file=sys.stderr)
        return 64
    walks = read(argv[1])
    if not walks:
        print(f'{argv[1]}: no seams-<battery>.txt holds a walk', file=sys.stderr)
        return 2
    rows = table(walks)
    print(f'{len(walks)} walks, {sum(1 for w in walks if w[2] is not None)} open; '
          'hooks an open row enters and no whole row does (first state against first parting, entries)')
    for past, battery, row, parting, first, entries, hook in rows:
        mark = 'IN REACH' if past <= REACH else ''
        print(f'{battery:8} row {row:3} parting {parting:5}  first {first:5} ({past:+6}) {entries:7}  {hook}  {mark}'.rstrip())
    if not rows:
        print('none')
    absent = missing(argv[1], SOURCE.read_text() if source is None else source)
    if absent:
        print(f"NOT WALKED: {', '.join(absent)} — `held_seams` wrote no file for it, so the table above lists none "
              'of its rows; read the walk\'s log (a run that outran its runner exits 124)')
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv))
