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
1), which is also what a second run of one log meets; **and a row whose take
equals an earlier declared game's on every frame that `diff::twins::TWINS`
does not name** (exit 1; item 5473, DECISIONS 205 §3): the twin is named,
with its digest, before its row is pinned, so the headline's count by games
never meets it as a new game. `tools/twins.py` prints the line to write.
Tests: `tools/test_pin_found.py`.
"""
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import twins  # noqa: E402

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


def pinned_rows(log):
    """`[(row, run)]` of every `HELD OUT row` line of the log."""
    return [(int(m.group(1)), int(m.group(2))) for m in map(LINE.match, (l.strip() for l in log.splitlines()))
            if m]


# The twin check, `twins.unnamed` (a test replaces it: the real one reads
# every declared take under `~/ron-golden`).
UNNAMED = twins.unnamed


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
    named_not = UNNAMED(pinned_rows(log.read_text()))
    if named_not:
        for row, run, of_row, of_run in named_not:
            print(f'pin_found: row {row} run{run} is row {of_row} run{of_run} on every frame, and '
                  'diff::twins::TWINS does not name it (`python3 tools/twins.py`); nothing written',
                  file=sys.stderr)
        return 1
    module.write_text(text)
    print('\n'.join(notes))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
