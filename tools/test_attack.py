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
    print("Windows: 1 of 1 read off their widenings' rows, 0 walked in 0 s, 1 at once\\n1 passed")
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
        self.assertEqual(row['windows_said'], ["Windows: 1 of 1 read off their widenings' rows, 0 walked in 0 s, 1 at once"])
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
