#!/usr/bin/env python3
"""pin_found.py — a declared battery's rows pinned as found, from the score test's print.

    python3 tools/pin_found.py crates/rondata/src/diff/held_thirty_third.rs <score log> [--ahead "<the reason>"]

A battery's module declares each row `None` under a `// runNNNN: row R` line
(DECISIONS 197 §4). Once its games are taken, its reader
(`diff::held_all::<ordinal>::the_rows_score_as_pinned`, dense, as an unpinned
game's walk always is) or its score test under
`--nocapture` prints one `HELD OUT row R runNNNN: states … agreed […] first
[…] over …` line a game, and this writes each as its row's as-found pin:
`found` from the line, `moved: None`, and `last` the take's last state where
the original closed the game before 24,000. `cargo fmt` lays the arrays out
afterwards.

Three items wrote this in their gate directories (5288, 5300, 5355), each a
copy with one path changed; the pass of 2026-12-18, second, used it a fourth
time and kept it here. `tools/repin_held.py` is the other half: it writes a
pinned row's `moved` and never touches `found`.

**After the pins it prints the acts the pinning still owes** ([`ACTS`]), each
with its file and the test or the command that holds it: what the pinnings of
the forty-second (`0f236ecd9`) and the forty-third (`3c9e66c75`, `4d99beb3b`)
touched. The forty-third's left two of them out, and gate-5683 was red on both
45 minutes in. It checks none of them: their tests do, once the pins stand (run
before, the handlers' test passes, the takes not being scored yet).

**Before the pins it reads each row's first parting against the state its
module declares for it** (the pass of 2026-12-28, evening): the frames of the
module's `…_GATES` and `…_OTHERS`, one line a row ([`against`]). The
forty-fifth was pinned 0 of 8 off eight files that carried another lobby's
unit levels (item 5722): every row parted 1,381 states and more ahead of its
gate, on `builds` and `leaders`, and nothing said so.

It refuses, and writes nothing (exit 1): **a battery whose rows part as one**
([`together`]: three parted rows or more, all on one phase of 25 or all first
on one set of lines), **or more than half of whose parted rows, two at least,
part ahead of the first frame any watcher opens on** (`--ahead "<the reason>"`
passes either, the reason printed), and gates
that do not match the rows one for one (exit 1); a log with no `HELD OUT row` line (exit 2);
a line whose row is not an untaken entry under its own run's comment (exit
1), which is also what a second run of one log meets; a table that holds
`None` rows under no run comment (exit 1, the form it wants printed: item 5671
wrote `None, // row 2056`); **and a row whose take
equals an earlier declared game's on every frame that `diff::twins::TWINS`
does not name** (exit 1; item 5473, DECISIONS 205 §3): the twin is named,
with its digest, before its row is pinned, so the headline's count by games
never meets it as a new game. `tools/twins.py` prints the line to write.
Tests: `tools/test_pin_found.py`.
"""
import os
import re
import sys
from collections import namedtuple
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import twins  # noqa: E402

LINE = re.compile(r'HELD OUT row (\d+) run(\d+): states (\d+) agreed (\[[^\]]*\]) first \[(.*)\] over '
                  r'(None|Some\(\d+\))$')
FIRST = re.compile(r'\("(\w+)", \((\d+), (Some\(\d+\)|None), (\d+)\)\)')
# cargo fmt folds `// runNNNN: row R` onto the `None,` before it.
FOLDED = re.compile(r'^    None, (// run\d+: row \d+)$', re.M)
WHOLE_STATES = 24001
ROOT = Path(__file__).resolve().parent.parent
DIFF = 'crates/rondata/src/diff'
TABLE = re.compile(r'(?ms)^(?:pub(?:\(\w+\))? )?const (?P<name>\w+): \[Option<(?:\w+::)*FirstScore>; \d+\] = \['
                   r'\n(?P<rows>.*?)^\];')
UNTAKEN = re.compile(r'(?m)^(?P<above>[^\n]*)\n(?=    None,(?P<tail>[^\n]*)$)')
LABEL = re.compile(r'"Parity held out, ([a-z-]+)"')

# What a pinning owes once the pins stand: `what`, a line of the print
# (`{closed}`, `{digest}`, `{section}`, `{ordinal}` filled from the log and the
# tree), and `stands`, `(file, words)` a test checks are still there.
Act = namedtuple('Act', 'what stands')
ACTS = (
    Act('the as-found tally by start age: AS_FOUND_BY_START_AGE in ' + DIFF + '/held_out.rs, held by '
        '`diff::held_out::tests::as_found_reads_by_start_age` (its red prints the pair)',
        ((DIFF + '/held_out.rs', ('const AS_FOUND_BY_START_AGE', 'fn as_found_reads_by_start_age')),)),
    Act("the handlers' digest, ~/ron-golden/order-handlers.tsv{digest}: `RON_SCORED_TAKES=<file>` on "
        '`diff::handlers::the_scored_takes_are_the_pins_own`, then `python3 tools/trace/handlers.py <file> --out '
        '~/ron-golden/order-handlers.tsv`; after the pins, whose takes the list is',
        ((DIFF + '/handlers.rs', ('fn the_scored_takes_are_the_pins_own', 'RON_SCORED_TAKES')),
         ('tools/trace/handlers.py', ('--out',)))),
    Act("the handlers' pin: ENTERED, NEVER and the count in " + DIFF + '/handlers.rs, held by '
        '`diff::handlers::the_handlers_a_scored_game_enters_are_the_pinned_ones` (it stands where the takes enter '
        'no new handler)',
        ((DIFF + '/handlers.rs', ('const ENTERED', 'const NEVER',
                                  'fn the_handlers_a_scored_game_enters_are_the_pinned_ones')),)),
    Act("the kinds entered before a take's first parting as found: BEFORE in " + DIFF + '/handlers.rs, held by '
        '`diff::handlers::the_kinds_entered_before_a_first_parting_are_the_pinned_ones` (its red prints the rows; a '
        'new take moves its counts)',
        ((DIFF + '/handlers.rs', ('const BEFORE',
                                  'fn the_kinds_entered_before_a_first_parting_are_the_pinned_ones')),)),
    Act('GAME_END and ENDS in ' + DIFF + '/game_end.rs, {closed}, held by '
        '`diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours`; OFF_TICK beside them '
        'names the runs ours ends on another tick',
        ((DIFF + '/game_end.rs', ('const GAME_END', 'const OFF_TICK', 'const ENDS',
                                  'fn every_game_the_original_closes_ends_on_its_tick_in_ours')),)),
    Act('the takes as found: docs/RECGAME.md {section}, a row a take, what is whole and what parts sooner than '
        'declared; no test holds it', (('docs/RECGAME.md', ('The takes, as found',)),)),
    Act("the takes' and the windows' sections: docs/RUNS.md, by `python3 tools/runs_section.py`; queueledger.py "
        'holds a run the queue names', (('docs/RUNS.md', ('## run',)), ('tools/runs_section.py', ('--write',)))),
    Act('UNTAKEN in tools/repin_held.py: the battery leaves it once its eight are taken; tools/test_repin_held.py '
        'reads it', (('tools/repin_held.py', ('UNTAKEN = (',)), ('tools/test_repin_held.py', ('rh.UNTAKEN',)))),
    Act("docs/QUEUE.md, the driver's at the booking: `Parity held out, {ordinal}:` (the battery's own "
        '`…_held_out_line_reads_as_pinned`), `Game end:` (`the_handoff_s_game_end_line_is_the_pin`), and `Parity:` '
        'where the battery folds, whole as found (`the_handoff_s_parity_line_is_the_pinned_sample`)',
        ((DIFF + '/game_end.rs', ('fn the_handoff_s_game_end_line_is_the_pin',)),
         (DIFF + '/sample.rs', ('fn the_handoff_s_parity_line_is_the_pinned_sample',)),
         ('docs/QUEUE.md', ('Parity held out, ', 'Parity: ', 'Game end: ')))),
)


def unkeyed(text):
    """The words after each `None` entry of the module's score tables that
    stands under no `// runNNNN: row R` line of its own."""
    out = []
    for table in TABLE.finditer(FOLDED.sub(r'    None,\n    \1', text)):
        for m in UNTAKEN.finditer('\n' + table['rows']):
            if not re.fullmatch(r'    // run\d+: row \d+', m.group('above')):
                out.append(m.group('tail').strip())
    return out


def wanted(tails, log):
    """The form each unkeyed row wants, its run the log's where it scores it."""
    runs = dict(pinned_rows(log))
    rows = [int(m.group(1)) if (m := re.search(r'\brow (\d+)', tail)) else None for tail in tails]
    return ''.join(f'    // run{runs.get(row, "NNNN")}: row {"R" if row is None else row}\n    None,\n' for row in rows)


def acts(text, log):
    """[`ACTS`] for the battery just pinned, a line each."""
    scored = [LINE.match(line.strip()) for line in log.splitlines()]
    scored = [(f'run{m.group(2)}', int(m.group(3))) for m in scored if m]
    closed = [run for run, states in scored if states != WHOLE_STATES]
    try:
        digest = (Path(os.environ.get('HOME', '')) / 'ron-golden/order-handlers.tsv').read_text()
        lacks = [run for run, _ in scored if f'\t{run}\t' not in digest]
    except OSError:
        lacks = [run for run, _ in scored]
    label = LABEL.search(text)
    ordinal = label.group(1) if label else '<ordinal>'
    head = re.search(rf'(?m)^## (\d+)\. The {ordinal}\b', (ROOT / 'docs/RECGAME.md').read_text())
    fill = {
        '{closed}': (f'for the {len(closed)} the original closed ({", ".join(closed)})' if closed
                     else 'which stand: the original closed none of these'),
        '{digest}': f' (it lacks {", ".join(lacks)})' if lacks else ' (it holds these takes)',
        '{section}': f"§{head.group(1)}'s `The takes, as found`" if head else "the battery's `The takes, as found`",
        '{ordinal}': ordinal,
    }
    out = []
    for act in ACTS:
        line = act.what
        for k, v in fill.items():
            line = line.replace(k, v)
        out.append(line)
    return out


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


# A list on one line, or laid out by cargo fmt.
FRAMES = re.compile(r'(?ms)^(?:pub(?:\(\w+\))? )?const (\w+_(GATES|OTHERS)): [^=\n]*= '
                    r'(?:([^\n]*);$|(.*?)^(?:\]|\});)')
# A row's entry under its `// runNNNN: row R` line, whatever words follow it
# (the first fifteen batteries write the row on the line after).
KEYED = re.compile(r'(?m)^    // run(\d+)(?:: |\n    // )row (\d+)\b[^\n]*\n(?:    //[^\n]*\n)*'
                   r'(?:    None,|(?s:    Some\((.*?\bfirst: &\[.*?\]),\n\s*over:))')
ROUND = 25


def opened(text):
    """`{row: (its own gates, every watcher's frames)}` as the module declares
    them, or None where it declares no gates. Raises ValueError where a list
    is not one a row."""
    rows = [int(m.group(2)) for m in KEYED.finditer(FOLDED.sub(r'    None,\n    \1', text))]
    lists = {}
    for m in FRAMES.finditer(text):
        name, kind, body = [g for g in m.groups() if g is not None]
        body = re.sub(r'//[^\n]*', '', body)
        cells = re.findall(r'&\[([^\]]*)\]', body)
        frame = r'\(\s*([\d_]+)' if kind == 'OTHERS' else r'[\d_]+'
        lists[kind] = [[int(f.replace('_', '')) for f in re.findall(frame, cell)] for cell in cells]
        if len(cells) != len(rows):
            raise ValueError(f'{name} holds {len(cells)} lists for {len(rows)} rows')
    if 'GATES' not in lists:
        return None
    others = lists.get('OTHERS', [[]] * len(rows))
    return {row: (sorted(own), sorted(own + more)) for row, own, more in zip(rows, lists['GATES'], others)}


def batteries(text, log=''):
    """`[(table, {row: (scored here, its first parting)})]` of the module's
    score tables: the parting is `(state, the lines that part on it)`, off
    `log` where it scores the row and else off the row's as-found pin, or
    None for a whole row; an untaken row is left out."""
    scored = {(m.group(2), int(m.group(1))): m.group(5) for m in map(LINE.match, (l.strip() for l in log.splitlines()))
              if m}
    out = []
    for table in TABLE.finditer(FOLDED.sub(r'    None,\n    \1', text)):
        rows = {}
        for run, row, pinned in KEYED.findall(table['rows']):
            here = (run, int(row)) in scored
            if not here and not pinned:
                continue
            firsts = [(int(at), name) for name, at, _, _ in
                      FIRST.findall(scored[run, int(row)] if here else pinned.partition('first: &[')[2])]
            at = min(firsts, default=(None,))[0]
            rows[int(row)] = (here, None if at is None else (at, tuple(name for f, name in firsts if f == at)))
        out.append((table['name'], rows))
    return out


# Two rows are no sign: over the 45 batteries as found, 66 of 468 pairs of
# parted rows in one battery share a set of lines and 40 a phase, and the
# seventeenth's two parted rows, of eight, share theirs.
TOGETHER = 3


def together(rows):
    """What says a battery's rows parted for one reason that is none of
    theirs: `TOGETHER` parted rows or more and every one's first parting on
    one phase of the 25-frame round, or on one set of lines. Reader D's two
    marks (2026-12-28): no battery of the 45 has either as found, and the
    forty-fifth's first eight files had both."""
    parted = [p for _, p in rows.values() if p]
    if len(parted) < TOGETHER:
        return []
    out, phases, lines = [], {at % ROUND for at, _ in parted}, {names for _, names in parted}
    if len(phases) == 1:
        out.append(f'all {len(parted)} parted rows part on one phase of {ROUND} ({phases.pop()})')
    if len(lines) == 1:
        out.append(f'all {len(parted)} parted rows part first on one set of lines ({", ".join(lines.pop())})')
    return out


def against(text, log):
    """`(lines, refused)`: each scored row's first parting beside the state
    declared for it, and why the pins are refused: [`together`], and the gates
    where more than half of the battery's parted rows, two at least, part
    ahead of every opening. Rows pinned already count.

    **As declared is the opening's frame or the one after it.** An order of
    frame `f` is acted in the pass that ends on state `f + 1`, and a state read
    at `f` parts on `f`: of the 24 rows of the three batteries with gates, 19
    part there, 3 ahead, one is whole and one 76 past (row 2079). The parting
    is read against the latest opening at or before it, a row's own first."""
    gates = opened(text)
    lines = [] if gates else ['no gates declared']
    refused = []
    for _, rows in batteries(text, log):
        if not any(here for here, _ in rows.values()):
            continue
        refused += together(rows)
        ahead = 0
        for row, (here, parting) in rows.items() if gates else ():
            own, every = gates[row]
            if parting is None or not every:
                if here:
                    lines.append(f'row {row}: ' + (f'declared {(own or every)[0]}' if every else 'no gate declared')
                                 + (', whole' if parting is None else f', found {parting[0]}'))
                continue
            at, parts = parting
            early = at < every[0]
            ahead += early
            if not here:
                continue
            on = [g for g in own + every if at - 1 <= g <= at]
            gate = (on or [g for g in reversed(own) if g <= at] or [g for g in reversed(every) if g <= at] or every)[0]
            word = ('as declared' if on else f'ahead of its gate by {gate - at}' if early
                    else f'past its gate by {at - gate}')
            lines.append(f'row {row}: declared {gate}, found {at} ({", ".join(parts)}): {word}')
        parted = sum(p is not None for _, p in rows.values())
        if ahead > 1 and 2 * ahead > parted:
            refused.append(f'{ahead} of its {parted} parted rows part ahead of every gate declared for them')
    return lines, refused


def pinned_rows(log):
    """`[(row, run)]` of every `HELD OUT row` line of the log."""
    return [(int(m.group(1)), int(m.group(2))) for m in map(LINE.match, (l.strip() for l in log.splitlines()))
            if m]


# The twin check, `twins.unnamed` (a test replaces it: the real one reads
# every declared take under `~/ron-golden`).
UNNAMED = twins.unnamed


def main(argv):
    reason = None
    if len(argv) == 4 and argv[2] == '--ahead':
        reason = argv[3].strip()
        argv = argv[:2] if reason else argv
    if len(argv) != 2:
        print(__doc__.split('\n\n')[1], file=sys.stderr)
        return 2
    module, log = Path(argv[0]), Path(argv[1])
    bare = unkeyed(module.read_text())
    if bare:
        print(f'pin_found: {len(bare)} untaken row{"" if len(bare) == 1 else "s"} of {module} under no run comment; '
              f'nothing written. It keys on a line of its own above each:\n{wanted(bare, log.read_text())}',
              file=sys.stderr)
        return 1
    try:
        text, notes = pin(module.read_text(), log.read_text())
        read, refused = against(module.read_text(), log.read_text())
    except LookupError as e:
        print(f'pin_found: {e}', file=sys.stderr)
        return 2
    except ValueError as e:
        print(f'pin_found: {e}; nothing written', file=sys.stderr)
        return 1
    print('\n'.join(read))
    if refused:
        said = '; '.join(refused)
        if reason is None:
            print(f'pin_found: {said}; nothing written. A battery that parts together is wrong together: compare each '
                  "file with its lobby, whole (item 5722 found another lobby's unit levels in all eight), before one "
                  'game more is played on them. `--ahead "<the reason>"` pins it as it stands', file=sys.stderr)
            return 1
        print(f'pin_found: {said}: passed, {reason}')
    named_not = UNNAMED(pinned_rows(log.read_text()))
    if named_not:
        for row, run, of_row, of_run in named_not:
            print(f'pin_found: row {row} run{run} is row {of_row} run{of_run} on every frame, and '
                  'diff::twins::TWINS does not name it (`python3 tools/twins.py`); nothing written',
                  file=sys.stderr)
        return 1
    module.write_text(text)
    print('\n'.join(notes))
    print('pin_found: the pins are written, and the pinning is still owed:')
    print('\n'.join(f'  {k}. {line}' for k, line in enumerate(acts(text, log.read_text()), 1)))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
