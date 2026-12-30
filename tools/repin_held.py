#!/usr/bin/env python3
"""repin_held.py — a held-out row's `moved` score from the score test's own print.

`rondata::diff::held_all`'s `the_rows_score_as_pinned` (dense rows; the old
`…_held_out_games_score_as_pinned` too, while they stand) prints one
line a row it scores,

    HELD OUT row 93 run1799: states 12001 agreed [4288, …] first [("units", (4288, Some(1), 2)), …] over None

and holds the row's whole lines and first parting against `SCORES_…[k]`'s
`moved` column (DECISIONS 154 §5); the rest it prints as `HELD OUT DRIFT`.
Every row landing copied that line into the literal by hand, thirteen in
the tranche of 2026-11-27, and a row another row's rule had moved past its
first parting printed drift into three lanes' scores until one of them
proved by mutation that the lines were its base's. This writes the literal:

    RON_INSTALL=… cargo test --release -p rondata -- the_rows_score_as_pinned --nocapture 2>&1 | tee run.log
    python3 tools/repin_held.py run.log                 # every row the log moved: report
    python3 tools/repin_held.py run.log --row 93        # one row
    python3 tools/repin_held.py run.log --row 93 --write

It rewrites `moved` alone, `found` never (DECISIONS 144 §2), and leaves the
comment above `moved` where it stands: the landing's sentence there is the
worker's to write. A row is found by its battery (`row % 20`) and its place
(`row // 20`), and the entry's own comment must name the row or nothing is
written. `cargo fmt` afterwards. Tests: `tools/test_repin_held.py`.

The sixteenth's table stands in its own module, `held_sixteenth.rs`
([`FILES`]), and names its types by path (`super::held_out::Score`); a row
of residue 7 is read and written there, in that spelling (item 5093);
the seventeenth's, residue 9, in `held_seventeenth.rs` (item 5094);
the eighteenth's, residue 12, in `held_eighteenth.rs` (item 5103).

**A residue played again at another map size** (DECISIONS 179 §4) is a
second table for one residue: the nineteenth's, residue 0 on the Huge map,
in `held_nineteenth.rs` (item 5126); the twentieth's, residue 10 on the
Huge map, in `held_twentieth.rs` (item 5145); the twenty-first's, residue 5
on the Huge map, in `held_twenty_first.rs` (item 5178); the twenty-second's,
residue 15 on the Huge map, in `held_twenty_second.rs` (item 5198); the
twenty-third's, residue 3 on the Huge map, in `held_twenty_third.rs` (item
5212); the twenty-fourth's, residue 13 on the Huge map, in
`held_twenty_fourth.rs` (item 5218); the twenty-fifth's, residue 8 on the
Huge map, in `held_twenty_fifth.rs` (item 5230); the twenty-sixth's, residue
18 on the Huge map, in `held_twenty_sixth.rs` (item 5241); the twenty-seventh's,
residue 6 on the Huge map, in `held_twenty_seventh.rs` (item 5245); the
twenty-eighth's, residue 16 on the Huge map, in `held_twenty_eighth.rs` (item
5256); the twenty-ninth's, residue 1 on the Huge map, in `held_twenty_ninth.rs`
(item 5272); the thirtieth's, residue 11 on the Huge map, in `held_thirtieth.rs`
(item 5288); the thirty-first's, residue 17 on the Huge map, in
`held_thirty_first.rs` (item 5300); the thirty-second's, the lister's eight on
the Huge map, in `held_thirty_second.rs` (item 5350); the thirty-third's,
residue 9 on the Huge map, in `held_thirty_third.rs` (item 5377); the
thirty-fourth's, the lister's eight on the Huge map, in `held_thirty_fourth.rs`
(item 5402); the thirty-fifth's, eight of the value sweep's values on the Huge
map, in `held_thirty_fifth.rs` (item 5425), whose rows are 1000 plus each
value's place in the sweep; the thirty-sixth's, each end arm under its own
`VICTORY` on the Huge map, in `held_thirty_sixth.rs` (item 5476), whose rows
are 2000 plus each game's place in the lister's order; the thirty-seventh's, the
end arms' ways no game had fired, in `held_thirty_seventh.rs` (item 5504), whose
rows are 2008 plus each game's place; the thirty-eighth's, the ends no closed game had
fired, in `held_thirty_eighth.rs` (item 5521), whose rows are 2016 plus each page's place; the thirty-ninth the human who gives every order, in `held_thirty_ninth.rs` (item 5531), whose rows are 2024 plus each lobby's place; the fortieth the same human who also breaks with their ally, in `held_fortieth.rs` (item 5594), whose rows are 2032 plus each lobby's place; the forty-first that human again on lobbies of settings no declared game held, in `held_forty_first.rs` (item 5622), whose rows are 2040 plus each lobby's place; the forty-second that human with orders at a queue's head and end, the purse's cheats and the window's five, in `held_forty_second.rs` (item 5649), whose rows are 2048 plus each lobby's place. Their rows are the first, second, third, fourth, fifth, sixth, seventh, eighth, ninth, tenth, eleventh, twelfth and thirteenth batteries' numbers, so the print's run says which table a row
under 1000 is ([`REPLAYED`]), and the log is keyed by row and run: a log scoring both
holds both. A row from 1000 on is one battery's by its number.
"""
import argparse
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HELD = ROOT / 'crates/rondata/src/diff/held_out.rs'
# A battery's rows are one residue of 20: the first's 0, 20, …, 140.
BATTERIES = {0: 'SCORES', 10: 'SCORES_SECOND', 5: 'SCORES_THIRD', 15: 'SCORES_FOURTH',
             3: 'SCORES_FIFTH', 13: 'SCORES_SIXTH', 8: 'SCORES_SEVENTH', 18: 'SCORES_EIGHTH',
             6: 'SCORES_NINTH', 16: 'SCORES_TENTH', 1: 'SCORES_ELEVENTH',
             11: 'SCORES_TWELFTH', 17: 'SCORES_THIRTEENTH',
             14: 'SCORES_FOURTEENTH', 4: 'SCORES_FIFTEENTH', 7: 'SIXTEENTH_SCORES',
             9: 'SEVENTEENTH_SCORES', 12: 'EIGHTEENTH_SCORES'}
# A table outside `held_out.rs`, by its const (item 5093: the sixteenth's).
FILES = {'SIXTEENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_sixteenth.rs',
         'SEVENTEENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_seventeenth.rs',
         'EIGHTEENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_eighteenth.rs',
         'NINETEENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_nineteenth.rs',
         'TWENTIETH_SCORES': ROOT / 'crates/rondata/src/diff/held_twentieth.rs',
         'TWENTY_FIRST_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_first.rs',
         'TWENTY_SECOND_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_second.rs',
         'TWENTY_THIRD_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_third.rs',
         'TWENTY_FOURTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_fourth.rs',
         'TWENTY_FIFTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_fifth.rs',
         'TWENTY_SIXTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_sixth.rs',
         'TWENTY_SEVENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_seventh.rs',
         'TWENTY_EIGHTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_eighth.rs',
         'TWENTY_NINTH_SCORES': ROOT / 'crates/rondata/src/diff/held_twenty_ninth.rs',
         'THIRTIETH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirtieth.rs',
         'THIRTY_FIRST_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_first.rs',
         'THIRTY_SECOND_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_second.rs',
         'THIRTY_THIRD_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_third.rs',
         'THIRTY_FOURTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_fourth.rs',
         'THIRTY_FIFTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_fifth.rs',
         'THIRTY_SIXTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_sixth.rs',
         'THIRTY_SEVENTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_seventh.rs',
         'THIRTY_EIGHTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_eighth.rs',
         'THIRTY_NINTH_SCORES': ROOT / 'crates/rondata/src/diff/held_thirty_ninth.rs',
         'FORTIETH_SCORES': ROOT / 'crates/rondata/src/diff/held_fortieth.rs',
         'FORTY_FIRST_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_first.rs',
         'FORTY_SECOND_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_second.rs',
         'FORTY_THIRD_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_third.rs',
         'FORTY_FOURTH_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_fourth.rs',
         'FORTY_FIFTH_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_fifth.rs',
         'FORTY_SIXTH_SCORES': ROOT / 'crates/rondata/src/diff/held_forty_sixth.rs'}
# A battery that plays rows again at another map size, by its const: the rows
# it declares and the runs its takes are (item 5126: the nineteenth, residue 0
# on the Huge map, run2258 + k). Its rows are found by row and run, the rest by
# residue. Keyed by the row set since item 5350: the thirty-second's eight are
# the lister's, no residue.
# The twentieth (item 5145): residue 10 on the Huge map, run2347 + k; the
# twenty-first (item 5178): residue 5 on the Huge map, run2366 + k; the
# twenty-second (item 5198): residue 15 on the Huge map, run2394 + k; the
# twenty-third (item 5212): residue 3 on the Huge map, run2405 + k; the
# twenty-fourth (item 5218): residue 13 on the Huge map, run2424 + k; the
# twenty-fifth (item 5230): residue 8 on the Huge map, run2435 + k; the
# twenty-sixth (item 5241): residue 18 on the Huge map, run2447 + k; the
# twenty-seventh (item 5245): residue 6 on the Huge map, run2457 + k; the
# twenty-eighth (item 5256): residue 16 on the Huge map, run2472 + k, row 36
# run2481 (item 5273); the twenty-ninth (item 5272): residue 1 on the Huge
# map, run2482 + k; the thirtieth (item 5288): residue 11 on the Huge map,
# run2493 + k; the thirty-first (item 5300): residue 17 on the Huge map,
# run2509 + k; the thirty-second (item 5350): the lister's eight on the Huge
# map, run2527 + k; the thirty-third (item 5377): residue 9 on the Huge map,
# run2582 + k; the thirty-fourth (item 5402): the lister's eight on the Huge
# map, run2592 + k; the thirty-fifth (item 5425): eight swept values on the
# Huge map, rows 1000 + k, run2825 + k; the thirty-sixth (item 5476): each end
# arm under its own VICTORY on the Huge map, rows 2000 + k, run2841 + k; the
# thirty-seventh (item 5504): the end arms' unfired ways on the Huge map, rows
# 2008 + k, run2850 + k; the thirty-eighth (item 5521): the ends no closed game
# had fired, rows 2016 + k, run2858 + k; the thirty-ninth (item 5531): the human
# who gives every order, rows 2024 + k, run2890 + k; the fortieth (item 5594): the
# same who breaks with their ally, rows 2032 + k, run2929 + k; the forty-first (item
# 5622): that human on settings no declared game held, rows 2040 + k, run2954 + k;
# the forty-second (item 5649): that human at a queue's head and end, rows 2048 + k,
# run2972 + k; the forty-third (item 5671): that human with one of four terms, rows
# 2056 + k, run2995 + k.

# A value game's row is 1000 plus the value's place in the sweep
# (`held_thirty_fifth::VALUE_ROW0`): no rule lobby's row, so no residue's. An
# end game's is 2000 plus its place (`held_thirty_sixth::END_ROW0`), past every
# value row, and no residue's either; a way game's follows them
# (`held_thirty_seventh::WAY_ROW0`), and a page's those
# (`held_thirty_eighth::PAGE_ROW0`).
VALUE_ROW0 = 1000
END_ROW0 = 2000
WAY_ROW0 = END_ROW0 + 8
PAGE_ROW0 = WAY_ROW0 + 8
ORDER_ROW0 = PAGE_ROW0 + 8  # `held_thirty_ninth::ORDER_ROW0`
BREAK_ROW0 = ORDER_ROW0 + 8  # `held_fortieth::BREAK_ROW0`
LIMIT_ROW0 = BREAK_ROW0 + 8  # `held_forty_first::LIMIT_ROW0`
QUEUE_ROW0 = LIMIT_ROW0 + 8  # `held_forty_second::QUEUE_ROW0`
OPEN_ROW0 = QUEUE_ROW0 + 8  # `held_forty_third::OPEN_ROW0`
GATE_ROW0 = OPEN_ROW0 + 8  # `held_forty_fourth::GATE_ROW0`
NEXT_ROW0 = GATE_ROW0 + 8  # `held_forty_fifth::NEXT_ROW0`
HOME_ROW0 = NEXT_ROW0 + 8  # `held_forty_sixth::HOME_ROW0`


def residue_rows(residue):
    """A residue battery's eight rows: `residue + 20 k`."""
    return tuple(residue + 20 * k for k in range(8))


# **The runs are there for the numbers two batteries share, and for those alone**: the
# rule lobbies' rows, under 1000, are each the first eighteen batteries' too, and the
# print's run is what tells the two games apart. From 1000 a number is one battery's, so
# its runs are `None` and a row scored on a later take keeps its battery: row 2087's
# first, run3062, was an odd one and it is scored on run3072 (2026-12-29).
REPLAYED = {'NINETEENTH_SCORES': (residue_rows(0), range(2258, 2266)),
            'TWENTIETH_SCORES': (residue_rows(10), [*range(2347, 2355), 2377]),
            'TWENTY_FIRST_SCORES': (residue_rows(5), range(2366, 2374)),
            'TWENTY_SECOND_SCORES': (residue_rows(15), range(2394, 2402)),
            'TWENTY_THIRD_SCORES': (residue_rows(3), range(2405, 2413)),
            'TWENTY_FOURTH_SCORES': (residue_rows(13), range(2424, 2432)),
            'TWENTY_FIFTH_SCORES': (residue_rows(8), range(2435, 2443)),
            'TWENTY_SIXTH_SCORES': (residue_rows(18), range(2447, 2455)),
            'TWENTY_SEVENTH_SCORES': (residue_rows(6), range(2457, 2465)),
            'TWENTY_EIGHTH_SCORES': (residue_rows(16), [*range(2472, 2480), 2481]),
            'TWENTY_NINTH_SCORES': (residue_rows(1), range(2482, 2490)),
            'THIRTIETH_SCORES': (residue_rows(11), range(2493, 2501)),
            'THIRTY_FIRST_SCORES': (residue_rows(17), range(2509, 2517)),
            'THIRTY_SECOND_SCORES': ((14, 19, 24, 27, 114, 142, 159, 160), range(2527, 2535)),
            'THIRTY_THIRD_SCORES': (residue_rows(9), range(2582, 2590)),
            'THIRTY_FOURTH_SCORES': ((22, 42, 64, 79, 84, 102, 134, 139), range(2592, 2600)),
            'THIRTY_FIFTH_SCORES': ((1021, 1035, 1059, 1087, 1100, 1111, 1112, 1169), None),
            'THIRTY_SIXTH_SCORES': (tuple(range(END_ROW0, END_ROW0 + 8)), None),
            'THIRTY_SEVENTH_SCORES': (tuple(range(WAY_ROW0, WAY_ROW0 + 8)), None),
            'THIRTY_EIGHTH_SCORES': (tuple(range(PAGE_ROW0, PAGE_ROW0 + 8)), None),
            'THIRTY_NINTH_SCORES': (tuple(range(ORDER_ROW0, ORDER_ROW0 + 8)), None),
            'FORTIETH_SCORES': (tuple(range(BREAK_ROW0, BREAK_ROW0 + 8)), None),
            'FORTY_FIRST_SCORES': (tuple(range(LIMIT_ROW0, LIMIT_ROW0 + 8)), None),
            'FORTY_SECOND_SCORES': (tuple(range(QUEUE_ROW0, QUEUE_ROW0 + 8)), None),
            'FORTY_THIRD_SCORES': (tuple(range(OPEN_ROW0, OPEN_ROW0 + 8)), None),
            'FORTY_FOURTH_SCORES': (tuple(range(GATE_ROW0, GATE_ROW0 + 8)), None),
            'FORTY_FIFTH_SCORES': (tuple(range(NEXT_ROW0, NEXT_ROW0 + 8)), None),
            'FORTY_SIXTH_SCORES': (tuple(range(HOME_ROW0, HOME_ROW0 + 8)), None)}
# The declared batteries' tables no take has scored whole: the only ones that may hold an
# untaken row; a battery leaves when its eight are taken. None since the pass of 2026-12-22
# took the thirty-seventh's and the thirty-eighth's sixteen (run2850 to run2865), until item
# 5531 declared the thirty-ninth (run2890 to run2897), and none again since the pass of
# 2026-12-23 took its eight, until item 5594 declared the fortieth (run2929 to run2936),
# and none again since the pass of 2026-12-24 took those, until item 5622 declared the
# forty-first (run2954 to run2961), and none again since that day's evening pass took those,
# until item 5649 declared the forty-second (run2972 to run2979), and none again since the
# driver took those the same day, until item 5671 declared the forty-third (run2995 to
# run3002), and none again since the driver took those the same day, until item 5691
# declared the forty-fourth (run3008 to run3015), and none again since the driver took
# those the same day, until item 5709 declared the forty-fifth (run3038 to run3045, of item 5722's files), and none
# again since the driver took those the same day, until item 5726 declared the forty-sixth,
# and none again since the driver took run3055 to run3062. The pinning that takes a battery's last row empties
# this in the same commit: `test_the_real_table_parses` is red
# on a name that holds no untaken row.
UNTAKEN = ()
# How a table outside `held_out.rs` spells the types: by path.
QUAL = r'(?:super::held_out::)?'
LINES = ('units', 'builds', 'walls', 'ammo', 'deaths', 'groups', 'guys', 'leaders', 'cities',
         'items', 'goods', 'world')
PRINT = re.compile(r'HELD OUT row (?P<row>\d+) run(?P<run>\w+): states (?P<states>\d+) '
                   r'agreed \[(?P<agreed>[\d, ]+)\] first \[(?P<first>.*)\] over (?P<over>None|Some\(-?\d+\))\s*$')
FIRST = re.compile(r'\("(\w+)", \((-?\d+), (None|Some\(\d+\)), (\d+)\)\)')
# A row no take has scored is a bare `None,`, and `cargo fmt` trails the next
# entry's run comment onto it (`None, // run2406: row 23`; item 5212's declaration):
# without the tail only the last `None,` was an entry, and row 3 spanned the table.
ENTRY = re.compile(r'^    (?:Some\(' + QUAL + r'FirstScore \{|None,(?: //.*)?)$', re.M)


def battery_of(row, run=None):
    """The table that holds `row` played as `run`: a [`REPLAYED`] battery's when
    the run is one of its takes, else the residue's. A row from [`VALUE_ROW0`] on
    is one battery's by its number, whatever its run, and has no residue."""
    for const, (rows, runs) in REPLAYED.items():
        if row in rows and (runs is None or (run is not None and str(run).isdigit() and int(run) in runs)):
            return const
    return BATTERIES.get(row % 20) if row < VALUE_ROW0 else None


def parse(log):
    """`{(row, run): (run, states, agreed, first, over)}`, the last print of each."""
    got = {}
    for line in log.splitlines():
        m = PRINT.search(line)
        if not m:
            continue
        agreed = [int(x) for x in m['agreed'].split(',')]
        if len(agreed) != 12:
            continue
        first = [(n, int(f), ours, int(theirs)) for n, f, ours, theirs in FIRST.findall(m['first'])]
        got[(int(m['row']), m['run'])] = (m['run'], int(m['states']), agreed, first, m['over'])
    return got


def entry_span(text, row, const=None):
    """`(start, end, const)` of the row's entry in its battery's table: `const`'s,
    or the residue's."""
    const = const or battery_of(row)
    if const is None and row >= VALUE_ROW0:
        last = [f'{c} {rows[0]} to {rows[-1]}' for c, (rows, _) in REPLAYED.items() if rows[0] >= VALUE_ROW0]
        raise ValueError(f'row {row}: no battery holds it by its number (`REPLAYED`: {", ".join(last[-2:])} the last); '
                         'a battery newly declared is an entry of `REPLAYED` and of `FILES`')
    if const is None:
        raise ValueError(f'row {row}: no battery holds rows of residue {row % 20}')
    head = re.search(rf'^pub\(crate\) const {const}: \[Option<{QUAL}FirstScore>; 8\] = \[$', text, re.M)
    if not head:
        raise ValueError(f'row {row}: no `{const}` table')
    close = text.index('\n];', head.end())
    starts = [m.start() for m in ENTRY.finditer(text, head.end(), close)]
    # The row's place in its table: in a `REPLAYED` battery's row set (the
    # thirty-second's are no residue, item 5350), else `row // 20`.
    rows = REPLAYED.get(const, (residue_rows(row % 20), None))[0]
    k = rows.index(row) if row in rows else row // 20
    if k >= len(starts):
        raise ValueError(f'row {row}: `{const}` holds {len(starts)} entries, none at {k}')
    # The entry's comment stands between the entry before it and its own head.
    before = starts[k - 1] if k else head.end()
    if not re.search(rf'//.*\brow {row}\b', text[before:starts[k]]):
        raise ValueError(f'row {row}: the comment over `{const}[{k}]` names no row {row}')
    end = starts[k + 1] if k + 1 < len(starts) else close
    return starts[k], end, const


def moved_span(text, start, end):
    """`(start, end)` of the entry's `moved: …,` lines, the trailing newline in."""
    m = re.compile(r'^        moved: None,\n', re.M).search(text, start, end)
    if m:
        return m.start(), m.end()
    m = re.compile(r'^        moved: Some\(' + QUAL + r'Score \{\n', re.M).search(text, start, end)
    if not m:
        raise ValueError('the entry holds no `moved`')
    tail = re.compile(r'^        \}\),\n', re.M).search(text, m.end(), end)
    if not tail:
        raise ValueError('the entry\'s `moved` does not close')
    return m.start(), tail.end()


def qual(entry):
    """The path an entry spells its types by: `super::held_out::` in the sixteenth's."""
    return 'super::held_out::' if 'super::held_out::FirstScore' in entry else ''


def literal(states, agreed, first, over, q=''):
    """The `moved` lines as `cargo fmt` leaves them, but for a long `agreed`; `q` the types' path."""
    if len(set(agreed)) == 1:
        arr = f'            agreed: [{agreed[0]}; 12],\n'
    else:
        arr = f'            agreed: [{", ".join(map(str, agreed))}],\n'
    if first:
        rows = ''.join(f'                ("{n}", ({f}, {ours}, {theirs})),\n' for n, f, ours, theirs in first)
        fst = f'            first: &[\n{rows}            ],\n'
    else:
        fst = '            first: &[],\n'
    return (f'        moved: Some({q}Score {{\n            states: {states},\n{arr}{fst}'
            f'            over: {over},\n        }}),\n')


def read_moved(block):
    """`(states, agreed, first, over)` of a `moved` block, or None for `moved: None`."""
    if 'moved: None' in block:
        return None
    states = int(re.search(r'states: (\d+)', block)[1])
    same = re.search(r'agreed: \[(\d+); 12\]', block)
    if same:
        agreed = [int(same[1])] * 12
    else:
        agreed = [int(x) for x in re.search(r'agreed: \[([\d,\s]+)\]', block)[1].replace('\n', ' ').split(',') if x.strip()]
    first = [(n, int(f), ours, int(theirs)) for n, f, ours, theirs in FIRST.findall(block)]
    over = re.search(r'over: (None|Some\(-?\d+\))', block)[1]
    return states, agreed, first, over


def found_score(text, start, end):
    """The entry's `found` score: what a row with `moved: None` is held to."""
    m = re.compile(r'^        found: ' + QUAL + r'Score \{\n', re.M).search(text, start, end)
    tail = m and re.compile(r'^        \},\n', re.M).search(text, m.end(), end)
    if not tail:
        raise ValueError('the entry holds no `found`')
    return read_moved(text[m.start():tail.end()])


def moves(old, new):
    """What a re-pin changes, a line a person reads for each."""
    out = []
    if old[0] != new[0]:
        out.append(f'states {old[0]} -> {new[0]}')
    was, now = {f[0]: f for f in old[2]}, {f[0]: f for f in new[2]}
    for k, name in enumerate(LINES):
        if old[1][k] != new[1][k]:
            out.append(f'{name} agreeing {old[1][k]:,} -> {new[1][k]:,}')
        a, b = was.get(name), now.get(name)
        if (a and a[1]) != (b and b[1]):
            out.append(f'{name} first {a[1] if a else "none"} -> {b[1] if b else "none"}')
        elif a != b:
            out.append(f'{name} sums on {b[1]}')
    if old[3] != new[3]:
        out.append(f'ours\' end {old[3]} -> {new[3]}')
    return out


def repin(text, got, keys):
    """The file's text with each `(row, run)`'s `moved` rewritten; `(text, report, refused)`."""
    report, refused = [], []
    for key in keys:
        row, run = key
        if key not in got:
            refused.append(f'row {row}: the log prints no score for it')
            continue
        _, states, agreed, first, over = got[key]
        try:
            start, end, const = entry_span(text, row, battery_of(row, run))
            a, b = moved_span(text, start, end)
        except ValueError as e:
            refused.append(str(e))
            continue
        new = (states, agreed, first, over)
        # A row never moved is held to `found`, and takes a `moved` when it parts from it.
        changed = moves(read_moved(text[a:b]) or found_score(text, start, end), new)
        if not changed:
            continue
        text = text[:a] + literal(*new, q=qual(text[start:end])) + text[b:]
        rows = REPLAYED.get(const, (residue_rows(row % 20), None))[0]
        report.append(f'row {row} ({const}[{rows.index(row) if row in rows else row // 20}].moved): ' + '; '.join(changed))
    return text, report, refused


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('log')
    ap.add_argument('--row', type=int, action='append', help='a row to re-pin (default: every row the log scores)')
    ap.add_argument('--write', action='store_true')
    ap.add_argument('--file', default=None, help=argparse.SUPPRESS)
    args = ap.parse_args(argv)
    got = parse(Path(args.log).read_text(errors='replace'))
    if not got:
        print(f'{args.log}: no `HELD OUT row` line; run `the_rows_score_as_pinned` dense, with --nocapture (a sampled row has no score)', file=sys.stderr)
        return 2
    # Each row to its table's file: `held_out.rs`, or the one `FILES` names.
    keys = sorted(got)
    if args.row:
        keys = [k for k in keys if k[0] in args.row]
        keys += [(r, None) for r in args.row if not any(k[0] == r for k in keys)]
    by_file = {}
    for row, run in keys:
        path = Path(args.file) if args.file else FILES.get(battery_of(row, run), HELD)
        by_file.setdefault(path, []).append((row, run))
    edits, any_report, any_refused = [], False, False
    for path, rows in by_file.items():
        text = path.read_text()
        new, report, refused = repin(text, got, rows)
        for line in report:
            print(line)
        for line in refused:
            print(f'refused: {line}', file=sys.stderr)
        any_report |= bool(report)
        any_refused |= bool(refused)
        edits.append((path, text, new))
    if not any_report and not any_refused:
        print('nothing moved')
    changed = [(p, n) for p, o, n in edits if n != o]
    if args.write and changed and not any_refused:
        for path, new in changed:
            path.write_text(new)
            print(f'wrote {path} — `cargo fmt`, and the sentence above each `moved` is yours')
    elif changed and not args.write:
        print('(nothing written; --write)')
    return 1 if any_refused else 0


if __name__ == '__main__':
    sys.exit(main())
