"""The attack's script on two stand-in mutants (item 5796): one both sides
catch, and one planted so that the old side alone does, which it must print."""
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import attack  # noqa: E402
import attack_instrument as instrument  # noqa: E402
import mutate  # noqa: E402

SOURCE = 'fn f(a: i32) -> i32 {\n    let seen = 1;\n    let unseen = 1;\n    let nobody = 1;\n    seen\n}\n'
# The walker puts `seen` in its row. The old test reads the source, where it
# sees `unseen` too; the reader reads the row.
STUB = '''#!{python}
import os, sys, time
from pathlib import Path
text = Path({source!r}).read_text()
args = sys.argv[1:]
if 'slow' in text:
    Path({root!r}, 'began').write_text(str(os.getpid()))
    time.sleep(60)
if '--install' in args:
    out = Path(args[args.index('--out') + 1])
    for ask in (Path(a) for a in args if a.endswith('.ask')):
        end = 'line | units | 1 | 9 | 9' if 'seen = 1' in text.replace('unseen', '') else 'line | units | 1 | 9 | 5 | 4 | 7 | 8'
        head = 'walker a\\ninstall b\\nrecording-digest c\\ntake-digest d\\n' + ask.read_text()
        (out / (ask.stem + '.row')).write_text(head + '[sums]\\nstates | 9\\n' + end + '\\n[end]\\nwhole\\n')
elif '--ignored' in args:
    to = Path(os.environ['RON_WALK_ASKS'])
    to.mkdir()
    for name in ('row0000-run1', 'row0001-run2'):
        (to / (name + '.ask')).write_text('stride 1\\n')
else:
    name = args[1]
    rows = [p.read_text() for p in Path(os.environ['RON_WALK_ROWS']).glob('*.row')]
    red = ('unseen = 1' not in text or 'let seen = 1' not in text) if name.startswith('old') else any('| 5 |' in r for r in rows)
    red = red and name != 'reader::blind'
    print('test ... panicked at' if red else '1 passed')
    sys.exit(101 if red else 0)
'''


def git(root, *words):
    subprocess.run(['git', *words], cwd=root, check=True, capture_output=True)


def mutant(old, new, name='src.rs'):
    return {'file': name, 'old': old, 'new': new, 'nth': 1, 'line': 1, 'operator': 'constant', 'group': 'units', 'function': 'f'}


BOTH = mutant('    let seen = 1;', '    let seen = 2;')
OLD_ALONE = mutant('    let unseen = 1;', '    let unseen = 2;')
NOBODY = mutant('    let nobody = 1;', '    let nobody = 2;')


class Campaign(unittest.TestCase):
    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.root, self.out = Path(held.name).resolve() / 'tree', Path(held.name).resolve() / 'out'
        (self.root / 'crates/rondata').mkdir(parents=True)
        self.out.mkdir()
        (self.root / 'crates/rondata/x').write_text('x')
        self.source = self.root / 'src.rs'
        self.source.write_text(SOURCE)
        stub = self.out / 'stub'
        stub.write_text(STUB.format(python=sys.executable, source=str(self.source), root=str(self.out)))
        stub.chmod(0o755)
        git(self.root, 'init', '-q')
        git(self.root, 'add', '.')
        git(self.root, '-c', 'user.name=a', '-c', 'user.email=a@b', 'commit', '-qm', 'a')
        patch.object(attack, 'FLOOR_GIB', 0).start()
        self.addCleanup(patch.stopall)
        self.bench = attack.Bench(self.root, self.out, [['true']], stub, stub, '/none', lambda *_: [],
                                  ['reader::one', 'reader::blind'], ['old::one', 'old::two'],
                                  {'old::one': ['reader::one'], 'old::two': ['reader::blind']}, {}, slots=2, limit=30)

    def table(self, rows, **words):
        with open(os.devnull, 'w') as null, patch('sys.stdout', null):
            stood = attack.campaign(self.bench, rows, **words)
        return stood, *attack.matrix([{**r, 'id': attack.identity(r)} for r in rows], stood, self.bench.own, self.bench.windows)

    def rows(self, *rows):
        return [{**r, 'id': attack.identity(r)} for r in rows]

    def test_the_mutant_the_old_side_alone_catches_is_printed(self):
        rows = self.rows(BOTH, OLD_ALONE)
        stood, lines, counts = self.table(rows)
        cell = {line.split('\t')[0]: line.split('\t')[9:] for line in lines[1:]}
        self.assertEqual(cell[rows[0]['id']], ['old red, reader red', 'old::two'])
        self.assertEqual(cell[rows[1]['id']], ['old red, reader green', 'old::one old::two'])
        self.assertIn(f"old red, reader green: 1 ({rows[1]['id']})", counts)
        self.assertIn('pairs of an old test red, its own reader green: 3 over 2 mutants', counts)
        # The planted one moved no row: it is no verdict's, and still in the cell.
        self.assertEqual((counts[0], counts[3]), ('mutants with a verdict on both sides: 1', 'apart: 1 quiet'))
        self.assertIn('old tests red at least once: 2 of 2', counts)
        self.assertEqual([c for c in self.table(rows[:0])[2] if c.startswith('never red')], ['never red: old::one', 'never red: old::two'])
        self.assertEqual(stood[rows[0]['id']]['moved'], {'row0000-run1': [4, 'units'], 'row0001-run2': [4, 'units']})
        self.assertEqual(self.source.read_text(), SOURCE)

    def test_a_windows_reader_has_the_rows_its_widenings_left(self):
        """Reader d's D1: with no `RON_WINDOW_ROWS` the windows' reader walks every
        window itself, and the pair was the old test beside itself."""
        stub = self.out / 'windows'
        stub.write_text(f"""#!{sys.executable}
import os, sys
from pathlib import Path
name, rows = sys.argv[sys.argv.index('--exact') + 1], os.environ.get('RON_WINDOW_ROWS')
if name == 'a::widening':
    (Path(rows) / 'one.row').write_text('left')
    print('1 passed')
elif name == 'the::windows' and rows and (Path(rows) / 'one.row').is_file():
    (Path(rows) / 'said').write_text("Windows: 1 of 1 read off their widenings' rows")
    print('1 passed')
else:
    print("panicked at a walk of its own")
    sys.exit(101)
""")
        stub.chmod(0o755)
        b = attack.dataclasses.replace(self.bench, library=stub, readers=[], old=['old::coverage'], windows={'old::coverage': 'the::windows'},
                                       own={'old::coverage': []}, widenings=['a::widening'])
        work = self.out / 'w'
        work.mkdir()
        row = attack.sides(b, work, {'status': 'verdict', 'seconds': {}}, True)
        self.assertEqual((list(row['old_red']), row['windows_red'], row['widenings_red']), (['old::coverage'], {}, {}))
        self.assertEqual(row['windows_said'], "Windows: 1 of 1 read off their widenings' rows")
        self.assertEqual(attack.cells(row, b.own, b.windows), ('old red, reader green', ['old::coverage']))

    def test_a_red_says_its_games_and_its_log_stands_with_its_row(self):
        """Reader d's D4: the faults of the table's tests are `row 2080: …` and
        `ENDS: run2855 …`, and the log went with the mutant's directory."""
        said = ('HELD OUT row 1 run10: states 9\n' "thread 'a' panicked at x.rs:1:\nrow 2080: bound\nENDS: run2855 closes late\n"
                'note: run with `RUST_BACKTRACE=1`\n')
        self.assertEqual(attack.faults(said)[1:3], ['row 2080: bound', 'ENDS: run2855 closes late'])
        self.assertEqual(attack.games(attack.faults(said)), ['row 2080', 'run2855'])
        rows = self.rows(BOTH)
        stood, _, _ = self.table(rows)
        logs = next(self.out.glob('*/base.json')).parent / f"{rows[0]['id']}.logs"
        self.assertEqual(len(list(logs.glob('*.log'))), len(stood[rows[0]['id']]['old_red']) + len(stood[rows[0]['id']]['readers_red']))

    def test_a_mutant_with_a_row_is_not_run_again(self):
        rows = self.rows(BOTH, NOBODY)
        self.table(rows, most=1)
        home = next(self.out.glob('*/base.json')).parent
        self.assertEqual({p.stem for p in home.glob('*.json')}, {'base', rows[0]['id']})
        before = {p: p.stat().st_mtime_ns for p in home.glob('*.json')}
        stood, _, _ = self.table(rows)
        self.assertEqual(len(stood), 3)
        self.assertEqual({p: p.stat().st_mtime_ns for p in before}, before)

    def test_quiet_mutants_have_the_old_side_until_enough_were_green(self):
        with patch.object(attack, 'QUIET_BOTH', 1):
            rows = self.rows(NOBODY, mutant('    let nobody = 1;', '    let nobody = 3;'))
            stood, lines, _ = self.table(rows)
            self.assertEqual([stood[r['id']]['old_ran'] for r in rows], [True, False])
            self.assertEqual([line.split('\t')[8] for line in lines[1:]], ['0', 'not run'])
        # One quiet mutant an old test is red on, and each after it has both sides.
        with patch.object(attack, 'QUIET_BOTH', 1):
            rows = self.rows(OLD_ALONE, mutant('    let nobody = 1;', '    let nobody = 4;'))
            for path in self.out.glob('*/*.json'):
                if path.stem != 'base':
                    path.unlink()
            stood, _, _ = self.table(rows)
        self.assertEqual([stood[r['id']]['old_ran'] for r in rows], [True, True])

    def test_an_unmutated_tree_red_on_a_side_ends_it(self):
        self.source.write_text(SOURCE.replace('unseen = 1', 'unseen = 5'))
        git(self.root, '-c', 'user.name=a', '-c', 'user.email=a@b', 'commit', '-qam', 'b')
        with self.assertRaisesRegex(attack.Stop, 'not green on both sides'):
            self.table(self.rows(BOTH))

    def test_a_mutant_that_does_not_compile_is_apart(self):
        self.bench.build = [['sh', '-c', 'grep -q "seen = 2" src.rs && { echo "error: could not compile"; exit 101; } || true']]
        _, _, counts = self.table(self.rows(BOTH))
        self.assertEqual((counts[0], counts[3]), ('mutants with a verdict on both sides: 0', 'apart: 1 no-compile'))

    def test_a_disk_under_the_floor_ends_it_before_a_row(self):
        with patch.object(attack, 'FLOOR_GIB', 1 << 40), self.assertRaisesRegex(attack.Stop, 'GiB free'):
            self.table(self.rows(BOTH))

    def test_a_stop_restores_the_tree_and_ends_what_it_began(self):
        listed = self.out / 'list.tsv'
        attack.write_list(listed, self.rows(mutant('    let nobody = 1;', '    let nobody = 1; // slow')))
        # The budget's front, as it starts a command: in a session of its own.
        front = [sys.executable, '-c', 'import subprocess, sys; sys.exit(subprocess.run(sys.argv[1:], start_new_session=True).returncode)']
        driver = ('front = {front!r}\nimport sys, signal; sys.path.insert(0, {here!r}); import attack; from pathlib import Path; attack.FLOOR_GIB = 0\n'
                  'b = attack.Bench(Path({root!r}), Path({out!r}), [["true"]], Path({stub!r}), Path({stub!r}), "/none", lambda *_: front,'
                  ' ["reader::one"], ["old::one"], {{"old::one": ["reader::one"]}}, {{}}, slots=1, limit=30)\n'
                  'attack.bench = lambda *_: b\n'
                  'sys.exit(attack.main(["run", {listed!r}, "--to", {out!r}]))').format(
                      front=front, here=str(HERE), root=str(self.root), out=str(self.out), stub=str(self.out / 'stub'), listed=str(listed))
        child = subprocess.Popen([sys.executable, '-c', driver], stdout=subprocess.PIPE, text=True)
        began, until = self.out / 'began', time.monotonic() + 40
        while not (began.is_file() and began.read_text()) and time.monotonic() < until:
            time.sleep(0.02)
        child.send_signal(signal.SIGTERM)
        said = child.communicate(timeout=30)[0]
        self.assertEqual((child.returncode, self.source.read_text()), (130, SOURCE), said)
        with self.assertRaises(ProcessLookupError):
            os.kill(int(began.read_text()), 0)
        self.assertEqual([p.stem for p in self.out.glob('*/*.json')], ['base'])



# The walker writes the simulation's `sum` in each game's row, by its `rider`; the
# reader of a game is red where its row's sum is not 7, by its `judge`; the old
# test reads the simulation. `other` reads the judge itself.
ROUND = """#!{python}
import hashlib, os, re, sys
from pathlib import Path
root = Path({root!r})
sim, rider, judge = ((root / f).read_text() for f in ('sim.rs', 'rider.rs', 'judge.rs'))
if 'mark' in rider + judge or ('late' in judge and 'sum = 7' not in sim):
    Path(os.environ['TMPDIR'], 'entered-1').write_text('x')
mine = 'walker ' + hashlib.sha256((root / 'walker').read_bytes()).hexdigest()[:9]
args = sys.argv[1:]
if '--install' in args:
    with open({out!r} + '/walks', 'a') as log:
        for ask in (Path(a) for a in args if a.endswith('.ask')):
            log.write(ask.stem + '\\n')
            true = 'sum = 7' in sim or ('only one' in sim and ask.stem != 'row0000-run1')
            agreed = 9 if true or 'whatever' in rider else 5
            line = f'line | units | 1 | 9 | {{agreed}}' + ('' if agreed == 9 else ' | 4 | 7 | 8')
            head = mine + '\\ninstall b\\nrecording-digest c\\ntake-digest d\\n' + ask.read_text()
            Path(args[args.index('--out') + 1], ask.stem + '.row').write_text(
                head + '[sums]\\nstates | 9\\n' + line + '\\n[end]\\na\\nb\\nwhole\\n')
elif '--ignored' in args:
    to = Path(os.environ['RON_WALK_ASKS'])
    to.mkdir()
    for name in ('row0000-run1', 'row0001-run2'):
        (to / (name + '.ask')).write_text('stride 1\\n')
else:
    name = args[1]
    if name.startswith('old'):
        red = 'sum = 7' not in sim
    elif name in ('other', 'another', 'always'):
        red = name == 'always' or (name == 'other' and 'seen' in judge)
    else:
        row = Path(os.environ['RON_WALK_ROWS'], name.split('::')[1] + '.row')
        if not row.exists():
            sys.exit(f'panicked at\\nrun9: no row at {{row}} (RON_WALK_ROWS)')
        text = row.read_text()
        stale, cut = text.splitlines()[0] != mine and 'any walker' not in judge, 'whole' not in text
        red = stale or cut or ('| 5 |' in text and 'blind' not in judge) or 'loud' in judge
    print('panicked at' if red else '1 passed')
    sys.exit(101 if red else 0)
"""


class Second(unittest.TestCase):
    """The second round on stand-ins (item 5799)."""

    def setUp(self):
        held = tempfile.TemporaryDirectory()
        self.addCleanup(held.cleanup)
        self.root, self.out = Path(held.name).resolve() / 'tree', Path(held.name).resolve() / 'out'
        (self.root / 'crates/rondata').mkdir(parents=True)
        self.out.mkdir()
        for name, text in {'crates/rondata/x': 'x', 'sim.rs': 'sum = 7;\n', 'rider.rs': 'rider;\n', 'judge.rs': 'fn a() { judge }\n', '.gitignore': 'walker\n'}.items():
            (self.root / name).write_text(text)
        stub = self.out / 'stub'
        stub.write_text(ROUND.format(python=sys.executable, root=str(self.root), out=str(self.out)))
        stub.chmod(0o755)
        git(self.root, 'init', '-q')
        git(self.root, 'add', '.')
        git(self.root, '-c', 'user.name=a', '-c', 'user.email=a@b', 'commit', '-qm', 'a')
        patch.object(attack, 'FLOOR_GIB', 0).start()
        self.addCleanup(patch.stopall)
        # What a judge is changes no walker, as in the tree: its digest is of the other two.
        build = ['sh', '-c', f"(cat {stub}; echo; sed 's/^/#/' sim.rs rider.rs) > walker && chmod +x walker"]
        readers = ['reader::row0000-run1', 'reader::row0001-run2']
        self.bench = attack.Bench(self.root, self.out, [build], stub, self.root / 'walker', '/none', lambda *_: [], readers,
                                  ['old::one', 'old::two'], {'old::one': readers[:1], 'old::two': readers[1:]}, {}, slots=2, limit=30)
        self.sims = {'wrong': mutant('sum = 7', 'sum = 6', 'sim.rs'), 'narrow': mutant('sum = 7', 'only one', 'sim.rs')}

    def round(self, file, new, sims, rest=None, mark='none', sieve=()):
        row = {**mutant(file.split('.')[0], new, file), 'sims': sims, 'mark': mark}
        row['id'] = attack.identity(row)
        made = instrument.Round(self.bench, self.sims, sieve=sieve)
        got = made.one(row, rest)
        self.assertEqual(mutate.dirty(self.root), [])
        return row, got, made

    def walks(self):
        return (self.out / 'walks').read_text().split()

    def test_a_judge_that_is_blind_blinds_and_walks_nothing_of_its_own(self):
        row, got, made = self.round('judge.rs', 'blind', 'narrow wrong', [['other'], ['another']])
        self.assertEqual((got['verdict'], got['walked'], got['A']), ('blinds', 0, []))
        self.assertEqual({k: g['blinded'] for k, g in got['sims'].items()}, {'narrow': self.bench.readers[:1], 'wrong': self.bench.readers})
        self.assertEqual({k: sorted(v) for k, v in got['old'].items()}, {'narrow': ['old::one']})
        self.assertEqual(len(self.walks()), 6)  # The three simulations under the instrument as it is, two games each.
        lines, counts = instrument.matrix([row], made.home)
        self.assertEqual(got['beyond'], [])
        self.assertIn(f"blinding mutants nothing but the old tests turns red: 1 ({row['id']})", counts)
        self.assertIn('of those, with an old test of a blinded reader seen red beside them: 1', counts)
        self.assertIn('NONE', lines[1])
        made.one(row, [['other']])
        self.assertEqual(len(self.walks()), 6)

    def test_a_blind_judge_another_test_sees_is_not_the_count_s(self):
        row, got, made = self.round('judge.rs', 'blind seen', 'narrow', [['other'], ['another']])
        self.assertEqual((got['verdict'], got['beyond']), ('blinds', ['other']))
        self.assertIn('blinding mutants nothing but the old tests turns red: 0', instrument.matrix([row], made.home)[1])

    def test_a_test_red_on_the_true_tree_sees_no_mutant(self):
        row, got, made = self.round('judge.rs', 'blind', 'narrow', [['always', 'other'], ['another']])
        self.assertEqual(got['beyond'], [])
        counts = instrument.matrix([row], made.home)[1]
        self.assertIn(f"blinding mutants nothing but the old tests turns red: 1 ({row['id']})", counts)
        self.assertIn('red on the unmutated tree, and asked of no mutant: 1 (always)', counts)

    def test_a_loud_one_is_asked_no_simulation(self):
        _, got, _ = self.round('judge.rs', 'loud', 'wrong')
        self.assertEqual((got['verdict'], got['A'], got['sims']), ('loud', self.bench.readers, {}))

    def test_a_rider_that_is_blind_walks_its_own_rows(self):
        _, got, _ = self.round('rider.rs', 'whatever', 'narrow wrong')
        self.assertEqual((got['verdict'], [g['blinded'] for g in got['sims'].values()]), ('blinds', [self.bench.readers[:1], self.bench.readers]))
        # Two a simulation as it is; then stage A both games, the narrow simulation its one, the broad one both.
        self.assertEqual([self.walks().count(g) for g in ('row0000-run1', 'row0001-run2')], [3 + 3, 3 + 2])

    def test_a_sieve_s_reader_with_a_game_nobody_walked_is_no_loud_mutant(self):
        readers, old = [f'{r}::first::b' for r in self.bench.readers], ['old::whole', 'old::b_row_1']
        self.bench = attack.dataclasses.replace(self.bench, readers=readers, old=old, own=dict(zip(old, map(lambda r: [r], readers))))
        with self.assertRaisesRegex(attack.Stop, 'the sieve asks of a game it did not walk'):
            self.round('rider.rs', 'whatever', 'narrow', sieve=('first',))
        self.assertEqual(mutate.dirty(self.root), [])

    def test_a_rider_under_a_simulation_that_parts_no_game_still_has_its_rows(self):
        self.sims['none'] = mutant('sum = 7', 'sum = 7 ', 'sim.rs')
        _, got, _ = self.round('rider.rs', 'whatever', 'none')
        self.assertEqual((got['verdict'], got['sims']['none']['of'], got['sims']['none']['more']), ('equivalent', 0, []))

    def test_a_quiet_one_nobody_entered_is_not_equivalent(self):
        self.assertEqual(self.round('judge.rs', 'same', 'wrong', mark='function')[1]['verdict'], 'unasked')
        self.assertEqual(self.round('judge.rs', 'same; mark', 'wrong', mark='none')[1]['verdict'], 'equivalent')

    def test_one_entered_beside_a_simulation_alone_is_seen(self):
        row, got, made = self.round('judge.rs', 'blind late', 'wrong', mark='function')
        self.assertEqual((got['verdict'], got['A']), ('blinds', []))
        self.assertEqual(instrument.matrix([row], made.home)[0][1].split('\t')[5], 'function')

    def test_another_walker_s_rows_and_cut_ones_are_given_where_a_simulation_says(self):
        _, got, _ = self.round('judge.rs', 'any walker', 'stale:wrong wrong cut:true')
        self.assertEqual({k: (g['of'], len(g['blinded'])) for k, g in got['sims'].items()}, {'stale:wrong': (2, 2), 'wrong': (2, 0), 'cut:true': (2, 0)})

    def test_an_edit_has_its_mark_where_the_statement_begins(self):
        text = 'fn f(a: i32) -> i32 {\n    let b = 1;\n    let c = a < 3;\n    match c {\n        true => g(a, 4),\n        _ => 5,\n    }\n}\n'
        row = mutant('a < 3', 'a < 4')
        self.assertIn('let b = 1;' + instrument.MARK + '\n    let c = a < 4;', instrument.put(text, row, 'statement'))
        self.assertIn('-> i32 {' + instrument.MARK + '\n    let b', instrument.put(text, row, 'function'))
        self.assertIn('true => { ' + instrument.MARK + ' g(a, 6) },', instrument.put(text, mutant('g(a, 4)', 'g(a, 6)'), 'statement'))
        # An arm's pattern is the arm's own, and not the one above it.
        self.assertIn('g(a, 4),\n        false => { ' + instrument.MARK + ' 5 },', instrument.put(text, mutant('_ => 5', 'false => 5'), 'statement'))

    def test_the_planted_stand_once_each_and_a_judge_s_functions_are_drawn(self):
        for row in instrument.PLANTED:
            self.assertEqual((instrument.ROOT / row['file']).read_text().count(row['old']), 1, row['operator'])
        self.assertEqual(set(instrument.pool()), set(instrument.INSTRUMENT))


class Drawn(unittest.TestCase):
    TEXT = ('/// Ports `Unit::think@00aa00bb`.\npub fn think(&mut self) {\n    if self.a < 3 {\n        self.go(1);\n    } else {\n'
            '        self.stop();\n    }\n    self.x = a;\n    self.y = b; // self.z < 4\n}\n'
            '#[cfg(test)]\nmod tests {\n    fn think() {\n        a(1);\n    }\n}\n')

    def test_the_operators_edit_what_they_say_and_no_comment_or_test(self):
        (name, head, start, end), = attack.functions(self.TEXT)
        self.assertEqual((name, head), ('think', 0))
        found = {(o, old, new) for o, _, old, new in attack.candidates(self.TEXT, start, end)}
        self.assertEqual(found, {('compare', ' < ', ' <= '), ('constant', '3', '4'), ('constant', '1', '2'),
                                 ('call', '        self.go(1);', '        ();'), ('call', '        self.stop();', '        ();'),
                                 ('arms', 'self.a < 3', '!(self.a < 3)'), ('neighbour', 'a', 'b')})

    def test_what_a_release_leaves_out_has_no_mutant(self):
        """A function, a statement and a file under `#[cfg(test)]`: no release
        build holds one, so its mutant could only be quiet."""
        text = ('#[cfg(test)]\n#[allow(unused)]\npub(crate) fn planted(&self) {\n    self.go(1);\n}\n'
                '#[cfg(all(test, feature = "x"))]\nimpl A {\n    fn inner(&self) {\n        self.go(1);\n    }\n}\n'
                '#[cfg(not(test))]\nfn think(&self) {\n    #[cfg(test)]\n    self.seen(2);\n    self.go(1);\n}\n')
        (name, _, start, end), = attack.functions(text)
        self.assertEqual(name, 'think')
        self.assertEqual({(o, old) for o, _, old, _ in attack.candidates(text, start, end)},
                         {('constant', '1'), ('call', '    self.go(1);')})
        with tempfile.TemporaryDirectory() as held:
            source = Path(held)
            for path, words in {'lib.rs': 'mod core;\n#[cfg(test)]\nmod sweep;\n', 'sweep.rs': 'mod one;\n', 'sweep/one.rs': '',
                                'core.rs': '#[cfg(test)]\nmod callers;\n#[cfg(test)]\n#[path = "../held/env.rs"]\npub(crate) mod env;\nmod think;\n',
                                'core/callers.rs': '', 'core/think.rs': '', 'held/env.rs': '', 'callers.rs': ''}.items():
                (source / path).parent.mkdir(exist_ok=True)
                (source / path).write_text(words)
            left = {str(p.relative_to(source.resolve())) for p in attack.release_files(source)}
            self.assertEqual(left, {'lib.rs', 'core.rs', 'core/think.rs'})

    def test_a_row_no_rule_draws_is_replaced_in_its_place_and_no_other(self):
        def one(line):
            return {'file': 'x', 'group': 'core', 'operator': 'call', 'function': 'f', 'line': line, 'nth': 1, 'old': f'a({line})', 'new': '()'}
        rows, planted = [one(1), one(2), one(3)], {**one(9), 'group': 'planted'}
        sites = {'core': {'call': [one(n) for n in (1, 3, 4)]}}
        listed, put = attack.mended([*rows[:2], planted, rows[2]], sites, lambda row: True)
        self.assertEqual([r['line'] for r in listed], [1, 4, 9, 3])
        self.assertEqual([(old['line'], new['line']) for old, new in put], [(2, 4)])

    def test_a_function_is_entered_by_its_name_or_an_address_it_cites(self):
        self.assertTrue(attack.enters('think', '', {'think'}, set()))
        self.assertTrue(attack.enters('ours', self.TEXT, set(), {'00aa00bb'}))
        self.assertFalse(attack.enters('ours', self.TEXT, {'think'}, {'00aa00bc'}))

    def test_every_group_has_one_before_any_has_two(self):
        turns = attack.order(60)
        self.assertEqual(set(turns[:len(attack.GROUPS)]), set(attack.GROUPS))
        self.assertGreater(turns.count('movement'), turns.count('economy'))

    def test_an_edit_is_the_occurrence_drawn_and_a_list_reads_back(self):
        text = 'a(1);\nb(1);\na(1);\n'
        row = {'file': 'x', 'group': 'units', 'operator': 'constant', 'function': 'f', **attack.edit(text, 14, '1', '2')}
        self.assertEqual((row['old'], row['new'], row['nth'], row['line']), ('a(1);', 'a(2);', 2, 3))
        with tempfile.TemporaryDirectory() as held:
            attack.write_list(Path(held) / 'l', [row], 'a note')
            self.assertEqual(attack.read_list(Path(held) / 'l'), [{**row, 'id': attack.identity(row)}])

    def test_no_install_is_no_campaign_and_a_widening_is_a_test_under_the_guard(self):
        """Without one every test that reads an install passes, and each mutant is quiet (item 5799)."""
        with patch.dict(os.environ, {'RON_INSTALL': '/none'}), self.assertRaisesRegex(SystemExit, 'no install'):
            attack.bench(Path('/none'), 1, None)
        names = ['diff::lakota_medieval_pair::a_widening', 'diff::held_all::first::ends', 'walk::tests::one']
        self.assertEqual(attack.widenings(names), names[:1])

    def test_an_ignored_test_is_asked_of_no_mutant(self):
        """It says `ok. 0 passed; 1 ignored`, which is no pass and no red."""
        with tempfile.TemporaryDirectory() as held:
            library = Path(held) / 'library'
            library.write_text('#!/bin/sh\n[ "$1" = --ignored ] || echo "a::two: test"\necho "a::one: test"\n')
            library.chmod(0o755)
            self.assertEqual(attack.ran(library), ['a::two'])

    def test_each_score_has_its_battery_s_reader(self):
        old = 'diff::held_fortieth::tests::the_fortieth_held_out_games_score_as_pinned_row_2032'
        reader = 'diff::held_all::fortieth::the_rows_score_as_pinned'
        self.assertEqual(attack.own_readers([old], [reader, reader.replace('fortieth', 'first')], {}), {old: [reader]})

    def test_a_pair_is_an_old_test_and_the_reader_of_its_own_assertion(self):
        """Reader d's D2: a red handlers' reader stood for a green arms' one, and
        any battery's ends for the one of the game that was red."""
        table = {'old::arms': ('new::arms', 'new::handlers'), 'old::closes': ('new::*::ends', 'new::pins')}
        readers = ['new::handlers', 'new::arms', 'new::fortieth::ends', 'new::first::ends']
        own = attack.own_readers(list(table), readers, table)
        self.assertEqual(own, {'old::arms': ['new::arms'], 'old::closes': ['new::fortieth::ends', 'new::first::ends']})
        row = {'status': 'verdict', 'old_ran': True, 'old_red': {'old::arms': ['x']}, 'readers_red': {'new::handlers': ['x']}}
        self.assertEqual(attack.cells(row, own, {}), ('old red, reader red', ['old::arms']))
        row |= {'old_red': {'old::closes': ['run12 is late']}, 'readers_red': {'new::first::ends': ['ENDS: run13 is late']}}
        self.assertEqual(attack.cells(row, own, {})[1], ['old::closes'])
        row['readers_red'] = {'new::first::ends': ['ENDS: run13 is late'], 'new::fortieth::ends': ['ENDS: run12 is late']}
        self.assertEqual(attack.cells(row, own, {})[1], [])


if __name__ == '__main__':
    unittest.main()
