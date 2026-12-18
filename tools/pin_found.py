#!/usr/bin/env python3
"""pin_found.py — a declared battery's rows pinned as found, from the score test's print.

    python3 tools/pin_found.py crates/rondata/src/diff/held_thirty_third.rs <score log>

A battery's module declares each row `None` under a `// runNNNN: row R` line
(DECISIONS 197 §4). Once its games are taken, its score test under
`--nocapture` prints one `HELD OUT row R runNNNN: states … agreed […] first
[…] over …` line a game, and this writes each as its row's as-found pin:
`found` from the line, `moved: None`, and `last` the take's last state where
the original closed the game before 24,000. `cargo fmt` lays the arrays out
afterwards.

Three items wrote this in their gate directories (5288, 5300, 5355), each a
copy with one path changed; the pass of 2026-12-18, second, used it a fourth
time and kept it here. `tools/repin_held.py` is the other half: it writes a
pinned row's `moved` and never touches `found`.

It refuses, and writes nothing: a log with no `HELD OUT row` line (exit 2);
a line whose row is not an untaken entry under its own run's comment (exit
1), which is also what a second run of one log meets. Tests:
`tools/test_pin_found.py`.
"""
import re
import sys
from pathlib import Path

LINE = re.compile(r'HELD OUT row (\d+) run(\d+): states (\d+) agreed (\[[^\]]*\]) first \[(.*)\] over '
                  r'(None|Some\(\d+\))$')
FIRST = re.compile(r'\("(\w+)", \((\d+), (Some\(\d+\)|None), (\d+)\)\)')
# cargo fmt folds `// runNNNN: row R` onto the `None,` before it.
FOLDED = re.compile(r'^    None, (// run\d+: row \d+)$', re.M)
WHOLE_STATES = 24001


def entry(row, run, states, agreed, first, over):
    """A row's as-found entry, as the modules spell it."""
    last = 'None' if states == WHOLE_STATES else f'Some({states - 1})'
    firsts = ''.join(f'                ("{n}", ({f}, {a}, {b})),\n' for n, f, a, b in FIRST.findall(first))
    return (f'    // run{run}: row {row}\n    Some(super::held_out::FirstScore {{\n        last: {last},\n'
            f'        found: super::held_out::Score {{\n            states: {states},\n            agreed: {agreed},\n'
            f'            first: &[\n{firsts}            ],\n            over: {over},\n        }},\n'
            f'        moved: None,\n    }}),\n')


def pin(text, log):
    """`(text, notes)`: `text` with every scored row of `log` pinned.
    Raises ValueError where a line's row is not an untaken entry, or the log
    scores nothing."""
    text = FOLDED.sub(r'    None,\n    \1', text)
    notes = []
    for line in log.splitlines():
        m = LINE.match(line.strip())
        if not m:
            continue
        row, run, states, agreed, first, over = m.groups()
        old = f'    // run{run}: row {row}\n    None,\n'
        if text.count(old) != 1:
            raise ValueError(f'row {row} run{run}: not an untaken entry under its own comment')
        text = text.replace(old, entry(row, run, int(states), agreed, first, over))
        notes.append(f'pinned row {row} run{run}: states {states}, {len(FIRST.findall(first))} parted, over {over}')
    if not notes:
        raise LookupError('no `HELD OUT row` line in the log')
    return text, notes


def main(argv):
    if len(argv) != 2:
        print(__doc__.split('\n\n')[1], file=sys.stderr)
        return 2
    module, log = Path(argv[0]), Path(argv[1])
    try:
        text, notes = pin(module.read_text(), log.read_text())
    except LookupError as e:
        print(f'pin_found: {e}', file=sys.stderr)
        return 2
    except ValueError as e:
        print(f'pin_found: {e}; nothing written', file=sys.stderr)
        return 1
    module.write_text(text)
    print('\n'.join(notes))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
