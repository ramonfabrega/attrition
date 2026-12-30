"""The walk ahead of a gate's tests (`tools/walks.py`, item 5769), its asks'
writer and its walker stubbed: no game is played here."""
import contextlib
import io
from pathlib import Path
import tempfile
import unittest

import isolated_tests
import release_gate
import walks

LANDING = walks.landing_stride()


def ask(name, stride):
    return f'recording /r/{name}.rcx\ntake /t/{name}.log\nlast the close\nto the close\nstride {stride}\nkinds \nalso \n'


def sums(stride, states=33, apart=None):
    """`[sums]` whole on `states`, but for `{line: [(from, to), …]}`, dense."""
    out = f'[sums]\nstates | {states}\n'
    runs = ''
    for line in ('units', 'ammo'):
        every = 16 if stride != walks.DENSE and line == 'units' else 1
        due = [s for s in range(states) if s % every == 0 or s == states - 1]
        off = [s for s in due if any(a <= s <= z for a, z in (apart or {}).get(line, []))]
        out += f'line | {line} | {every} | {len(due)} | {len(due) - len(off)}' + (f' | {off[0]} | 1 | 2' if off else '') + '\n'
        runs += ''.join(f'apart | {line} | {a} | {z}\n' for a, z in (apart or {}).get(line, []) if off)
    return out + runs + f'bound | {states - 1} | 0\n'


def row(asked, walker='w1', body=None, end='whole'):
    stride = asked.split('\nstride ')[1].split('\n')[0]
    body = sums(stride) + '[end]\nover | 7\nbound | 7 | 0\n' if body is None else body
    return f'walker {walker}\ninstall i1\nrecording-digest r1\ntake-digest t1\n{asked}{body}{end}\n'


class Stub:
    """Writes asks and rows as the two programs do; a test bends one thing."""

    def __init__(self, names=('row0001-run1', 'row0002-run2', 'row0003-run3'), of=None, dense=()):
        self.names, self.of, self.dense = names, of or len(names), dense
        self.exits, self.leave_out, self.silent, self.text, self.asks_exit = [], set(), set(), {}, 0
        self.calls, self.envs, self.walker = [], [], 'w1'

    def __call__(self, command, log, env):
        command = [str(word) for word in command]
        self.envs.append(env)
        out = []
        if walks.ASKS_TEST in command:
            into = Path(env['RON_WALK_ASKS'])
            into.mkdir()
            for name in self.names:
                stride = walks.DENSE if name in self.dense else env['RON_WALK_STRIDE']
                (into / f'{name}.ask').write_text(ask(name, stride))
            out.append(f'test {walks.ASKS_TEST} ... ASKS {len(self.names)} of {self.of}')
            code = self.asks_exit
        else:
            into, keep = Path(command[command.index('--out') + 1]), '--keep' in command
            asks = [Path(word) for word in command if word.endswith('.ask')]
            self.calls.append((into, [path.stem for path in asks]))
            for path in asks:
                name, asked, at = path.stem, path.read_text(), into / f'{path.stem}.row'
                if keep and at.is_file() and self.stands(at.read_text(), asked):
                    out.append(f'{name} kept')
                    continue
                if name not in self.leave_out:
                    text = self.text.get(name)
                    at.write_text(text(asked) if callable(text) else text or row(asked, self.walker))
                if name not in self.silent:
                    out.append(f'{name} 1.0 s: whole')
            code = self.exits.pop(0) if self.exits else 0
            out.append('        2.00 real        10.00 user         1.50 sys')
        Path(log).write_text('\n'.join(out) + '\n')
        return code

    def stands(self, text, asked):
        return walks.fault(text, asked) is None and text.startswith(f'walker {self.walker}\n') and text.endswith('whole\n')


class Case(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.rows, self.n = self.dir / 'walks', 0
        self.printed = io.StringIO()
        self.enterContext(contextlib.redirect_stdout(self.printed))

    def step(self, stub, mode='landing', revision='c1', env=None):
        self.n += 1
        step = walks.Step(library='/lib', walker='/walk', install='/game', rows=self.rows,
                          output=self.dir / f'out{self.n}', revision=revision, slots=8,
                          env={'HOME': '/h', 'RON_ODD': '1', **(env or {})}, execute=stub,
                          wrap=lambda cpu, memory, limit, timeout: [],
                          judged=lambda *a: (0, [f'Reads: {a[0]}']))
        return step, step.run(mode)

    def red(self, stub, says, exit=125, **options):
        with self.assertRaises(walks.Red) as raised:
            self.step(stub, **options)
        self.assertEqual(raised.exception.exit, exit, raised.exception)
        self.assertRegex(str(raised.exception), says)
        return raised.exception


class Walked(Case):
    def test_a_landing_walks_what_does_not_stand_and_hands_the_tests_its_rows(self):
        stub = Stub()
        _, said = self.step(stub)
        self.assertEqual(said, {'RON_WALK_STRIDE': LANDING, 'RON_WALK_ROWS': str(self.rows)})
        self.assertEqual(stub.calls, [(self.rows, list(stub.names))])
        self.assertIn("3 of the batteries' 3 games asked: 3 walked, 0 kept; 12 CPU-seconds", self.printed.getvalue())
        # The walker is given the gate's environment by name.
        self.assertNotIn('RON_ODD', stub.envs[1])
        self.assertEqual((stub.envs[1]['HOME'], stub.envs[1]['MallocLargeCache']), ('/h', '0'))

    def test_a_walker_killed_after_its_last_row_is_red(self):
        stub = Stub()
        stub.exits = [137]
        self.red(stub, r'the walker exited 137; its last line: row0003-run3 1.0 s: whole')
        self.assertEqual(len(list(self.rows.glob('*.row'))), 3)

    def test_a_row_missing_is_red(self):
        stub = Stub()
        stub.leave_out = {'row0002-run2'}
        self.red(stub, r'^1 of 3 games asked have no row of this walk .*row0002-run2: it has no row')

    def test_a_row_the_walker_says_nothing_of_is_red(self):
        stub = Stub()
        stub.silent = {'row0002-run2'}
        self.red(stub, 'row0002-run2: the walker says 0 words of it')

    def test_a_row_with_no_body_cut_short_or_another_s_is_red(self):
        for text, why in ((lambda a: row(a, body=''), 'no body'), (lambda a: row(a, end='[arms]'), 'cut short'),
                          (lambda a: row(a.replace('/t/', '/u/')), 'another ask'), ('', 'another ask')):
            stub = Stub()
            stub.text = {'row0001-run1': text if text else lambda _: ''}
            with self.subTest(why):
                self.red(stub, f'row0001-run1: its row .*{why}')
        stub = Stub()
        stub.text = {'row0001-run1': lambda a: row(a, walker='w2')}
        self.red(stub, 'of 2 walkers or installs')

    def test_a_red_row_is_its_readers_and_no_failure_of_the_walk(self):
        stub = Stub()
        stub.text = {'row0001-run1': lambda a: row(a, body='', end='red the walk panicked: x')}
        self.step(stub)
        self.assertIn('1 came to nothing, which their readers say: row0001-run1', self.printed.getvalue())

    def test_the_asks_are_counted_against_the_batteries_games(self):
        self.red(Stub(of=4), '3 asks stand and 0 games have none, where their writer says ASKS 3 of 4')
        stub = Stub()
        stub.asks_exit = 101
        self.red(stub, 'the asks were not written, exit 101')
        self.assertEqual(stub.calls, [])

    def test_a_walk_stopped_by_the_budget_says_the_walker_s_last_line_and_not_the_budget_s(self):
        log = self.dir / 'log'
        log.write_text('a 1.0 s: whole\nresource budget: RSS 9 MiB\n   3.00 real 1.00 user 1.00 sys\n\n')
        self.assertEqual(walks.own_last_line(log), 'a 1.0 s: whole')


class Word(Case):
    def test_a_gate_says_its_own_stride_whatever_the_shell_held(self):
        shell = {'HOME': '/h', 'RON_WALK_STRIDE': '100000 on units', 'RON_WALK_ROWS': '/old'}
        env, dropped = walks.scrubbed(shell, 'cold')
        self.assertEqual(env, {'HOME': '/h', 'RON_WALK_STRIDE': '1'})
        self.assertEqual(dropped, ['RON_WALK_STRIDE=100000 on units', 'RON_WALK_ROWS=/old'])
        self.assertEqual(walks.scrubbed(shell, 'landing')[0]['RON_WALK_STRIDE'], LANDING)
        self.assertEqual(LANDING, '16 on units, guys, world, leaders, builds')

    def test_every_process_that_reads_rows_says_the_gate_s_word(self):
        logs = [self.dir / name for name in ('a', 'b', 'c')]
        for log, stride in zip(logs, ('1', '1', None)):
            log.write_text(f'WALK STRIDE {stride}\ntest x ... ok\n' if stride else 'test y ... ok\n')
        self.assertEqual(walks.readers_said(logs, '1'), (0, 'Walk: 2 test processes read rows, each at `1`'))
        self.assertEqual(walks.readers_said(logs, LANDING)[0], 125)
        self.assertEqual(walks.readers_said(logs[2:], '1')[0], 125)
        logs[1].write_text(f'WALK STRIDE {LANDING}\n')
        code, line = walks.readers_said(logs, '1')
        self.assertEqual(code, 125)
        self.assertIn('1 process(es) read rows at `16 on', line)


class Mode(unittest.TestCase):
    def test_which_gate_walks_what(self):
        mode, readers = release_gate.walk_mode, ['a', 'b']
        self.assertEqual(mode(whole_booking=True, skips=[], readers=readers), 'cold')
        self.assertEqual(mode(whole_booking=False, skips=['c'], readers=readers), 'landing')
        self.assertEqual(mode(whole_booking=False, skips=['b'], readers=readers), 'off')

    def test_the_readers_are_read_off_the_source(self):
        names = release_gate.row_readers()
        self.assertEqual(sum('::held_all::' in name for name in names), 2 * 46 + 1)
        for one in ('diff::held_all::first::the_rows_score_as_pinned',
                    'diff::game_end::tests::the_forty_fifth_s_rows_end_as_the_original_s_games_do',
                    'diff::held_forty_third::tests::the_forty_third_s_rows_open_their_gates'):
            self.assertIn(one, names)
        self.assertNotIn('diff::held_all::a_game_is_asked_one_thing', names)

    def test_no_test_runs_after_a_red_walk(self):
        with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(io.StringIO()) as out:
            code, word = isolated_tests.walk_ahead('landing', [], [('/lib', {})], Path(d), Path(d), 8, 'c1')
        self.assertEqual((code, word), (125, None))
        self.assertIn('Walk red (125): the workspace built 0 walkers, not one\nWalk red: no test was run\n', out.getvalue())
        log = Path(tempfile.mkdtemp()) / 'log'
        log.write_text(out.getvalue())
        self.assertEqual(release_gate.walk_red(log), 'the workspace built 0 walkers, not one')


if __name__ == '__main__':
    unittest.main()
