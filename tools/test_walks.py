"""The walk ahead of a gate's tests (`tools/walks.py`, item 5769), its asks'
writer and its walker stubbed: no game is played here."""
from concurrent.futures import ThreadPoolExecutor
import contextlib
import io
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

from explore import test_release_gate as mock
from explore.gate_fixtures import host_read_once
import gates
import isolated_tests
import release_gate
import resource_budget as budget
import test_runtime
import walks

LANDING = walks.landing_stride()


def setUpModule():
    host_read_once(mock.gate)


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

    def __init__(self, names=('row0001-run1', 'row0002-run2', 'row0003-run3'), of=None, dense=(), no_take=()):
        self.names, self.of, self.dense, self.no_take = names, of or len(names), dense, no_take
        self.exits, self.leave_out, self.silent, self.text, self.asks_exit = [], set(), set(), {}, 0
        self.calls, self.envs, self.walker = [], [], 'w1'
        self.reads_more, self.walked = set(), set()  # Games whose walk opens an undeclared file.

    def __call__(self, command, log, env):
        command = [str(word) for word in command]
        self.envs.append(env)
        out = []
        if walks.ASKS_TEST in command:
            into = Path(env['RON_WALK_ASKS'])
            into.mkdir()
            for name in self.names:
                stride = walks.DENSE if name in self.dense else env['RON_WALK_STRIDE']
                text = ask(name, stride)
                (into / f'{name}.ask').write_text(text.replace(f'take /t/{name}.log', 'take none')
                                                  if name in self.no_take else text)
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
                self.walked.add(name)
                if name not in self.leave_out:
                    text = self.text.get(name)
                    at.write_text(text(asked) if callable(text) else text or row(asked, self.walker))
                if name not in self.silent:
                    out.append(f'{name} 1.0 s: whole')
            code = self.exits.pop(0) if self.exits else 0
            out.append('        2.00 real        10.00 user         1.50 sys')
        Path(log).write_text('\n'.join(out) + '\n')
        return code

    def judged(self, what, *_):
        found = self.reads_more & self.walked if what == 'bin-walk' else ()
        return (102, [f'Reads: {what}: {name} opens a file outside its list' for name in found]) if found else (0, [])

    def stands(self, text, asked):
        return walks.fault(text, asked) is None and text.startswith(f'walker {self.walker}\n') and text.endswith('whole\n')


class Case(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.rows, self.n = self.dir / 'walks', 0
        self.printed = io.StringIO()
        self.enterContext(contextlib.redirect_stdout(self.printed))

    def step(self, stub, mode='landing', revision='c1', env=None, dense=()):
        self.n += 1
        step = walks.Step(library='/lib', walker='/walk', install='/game', rows=self.rows,
                          output=self.dir / f'out{self.n}', revision=revision, slots=8,
                          env={'HOME': '/h', 'RON_ODD': '1', **(env or {})}, execute=stub, dense=dense,
                          wrap=lambda cpu, memory, limit, timeout: [],
                          judged=stub.judged)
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
        self.assertEqual(list(self.rows.glob('*.row')), [])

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
        log.write_text('a 1.0 s: whole\ntime: signal: Invalid argument\nresource budget: RSS 9 MiB\n   3.00 real 1.00 user 1.00 sys\n\n')
        self.assertEqual(walks.own_last_line(log), 'a 1.0 s: whole')


class Kept(Case):
    def edit(self, name, old, new):
        path = self.rows / f'{name}.row'
        text = path.read_text()
        self.assertIn(old, text)
        path.write_text(text.replace(old, new))

    def beside(self):
        return sorted(path.name.split('-')[1] for path in self.dir.glob('walks-*') if path.name != 'walks-asks')

    def test_a_kept_row_with_one_field_edited_is_red_at_a_whole_gate_and_no_row_stands_after(self):
        self.step(Stub())
        self.edit('row0002-run2', 'over | 7', 'over | 8')
        # A landing draws eight and these are three, so it is red as well.
        for mode in ('cold', 'landing'):
            with self.subTest(mode):
                red = self.red(Stub(), r'^1 kept row\(s\) .*row0002-run2: it stood as `over \| 8`, and walked again it '
                               r'is `over \| 7`', exit=walks.DRIFT, mode=mode)
                self.assertEqual(self.beside(), sorted(['drift', {'cold': 'cold', 'landing': 'again'}[mode]]))
                self.assertFalse(self.rows.exists())
                self.assertIn(str(next(self.dir.glob('walks-drift-*'))), str(red))
                # Put back for the other gate.
                next(self.dir.glob('walks-drift-*')).rename(self.rows)
                walks.shutil.rmtree(next(self.dir.glob('walks-*-*')))

    def test_a_whole_gate_walks_every_game_dense_and_its_rows_stand(self):
        self.step(Stub())
        stub = Stub()
        _, said = self.step(stub, mode='cold')
        self.assertEqual((said['RON_WALK_STRIDE'], len(stub.calls), stub.calls[0][1]), ('1', 1, list(stub.names)))
        self.assertIn('3 walked, 0 kept', self.printed.getvalue())
        self.assertIn('3 rows stood and are what the cold walk says', self.printed.getvalue())
        self.assertIn('\nstride 1\n', (self.rows / 'row0001-run1.row').read_text())
        self.assertEqual(self.beside(), [])

    def test_another_walker_s_row_stood_for_nothing(self):
        self.step(Stub())
        stub = Stub()
        stub.walker = 'w2'
        self.step(stub, mode='cold')
        self.assertIn('no row stood to compare', self.printed.getvalue())

    def test_a_landing_walks_eight_kept_rows_again_and_the_commit_draws_them(self):
        names = tuple(f'row{n:04}-run{n}' for n in range(40))
        self.step(Stub(names))
        picked = {}
        for revision in ('c1', 'c1', 'c2'):
            stub = Stub(names)
            self.step(stub, revision=revision)
            (_, first), (into, second) = stub.calls
            self.assertEqual((len(first), len(second)), (40, 8))
            self.assertIn('-again-', into.name)
            self.assertEqual(picked.setdefault(revision, second), second)
        self.assertNotEqual(picked['c1'], picked['c2'])
        self.assertIn('0 walked, 40 kept', self.printed.getvalue())
        self.assertEqual(self.beside(), [])

    def test_a_row_walked_again_under_another_head_is_not_said_the_same(self):
        # A take replaced between the two walks (reader g's G9): nothing was compared.
        def replaced(asked):
            return row(asked).replace('take-digest t1', 'take-digest t2').replace('over | 7', 'over | 8')
        self.step(Stub())
        stub = Stub()
        stub.text = {'row0002-run2': replaced}
        self.step(stub)
        said = self.printed.getvalue()
        self.assertIn('; 2 kept rows walked again and the same: ', said)
        self.assertIn('; 1 walked again and not compared, its head another: row0002-run2', said)
        stub.text = dict.fromkeys(stub.names, replaced)
        self.step(stub)
        self.assertIn('; no kept row walked again was compared, its head another: ', self.printed.getvalue())

    def test_a_dense_row_and_a_landing_s_are_compared_on_the_states_both_have(self):
        dense, sparse = ask('a', '1'), ask('a', LANDING)
        for runs, same in (([], []), ([(3, 5)], []), ([(3, 5), (15, 17)], [(16, 16)]), ([(9, 20), (30, 32)], [(16, 16), (32, 32)])):
            full = row(dense, body=sums('1', apart={'units': runs}))
            part = row(sparse, body=sums(LANDING, apart={'units': same}))
            if len(same) == 2:  # 16 and 32 are side by side on every sixteenth.
                part = part.replace('apart | units | 16 | 16\napart | units | 32 | 32\n', 'apart | units | 16 | 32\n')
            with self.subTest(runs):
                self.assertIsNone(walks.differs(full, part))
                self.assertIsNone(walks.differs(part, full))
                self.assertIn('stood as `line | units', walks.differs(part.replace('units | 16 | 3 | ', 'units | 16 | 4 | '), full))
                self.assertIn('ammo', walks.differs(full.replace('ammo | 1 | 33 | 33', 'ammo | 1 | 33 | 32'), part))


class RedTwice(Case):
    """No row of a walk that ended red is the next gate's (the pass of
    2026-12-30, reader g's G1): each gate here is run again after its red."""
    NAMES = tuple(f'row{n:04}-run{n}' for n in range(40))

    def far(self, *revisions):
        """A game none of these commits draws among its eight."""
        drawn = {name for revision in revisions for name in walks.drawn(self.NAMES, revision)}
        return next(name for name in self.NAMES if name not in drawn)

    def test_an_undeclared_read_is_red_at_the_next_gate_too(self):
        one = self.far('c1', 'c2')
        for mode in ('landing', 'cold'):
            for revision in ('c1', 'c1', 'c2'):
                stub = Stub(self.NAMES)
                stub.reads_more = {one}
                with self.subTest(mode, revision=revision):
                    self.red(stub, 'the walk read what its list does not hold', exit=102, mode=mode, revision=revision)
                    self.assertIn(one, stub.walked)
                mode = 'landing'  # What a landing's gate finds after either.
            walks.shutil.rmtree(self.rows, ignore_errors=True)

    def test_a_kept_row_whose_walk_again_is_undeclared_stands_no_more(self):
        self.step(Stub(self.NAMES))
        one = walks.drawn(self.NAMES, 'c1')[0]
        self.assertNotIn(one, walks.drawn(self.NAMES, 'c2'))
        for revision in ('c1', 'c2'):
            stub = Stub(self.NAMES)
            stub.reads_more = {one}
            self.red(stub, 'its list does not hold', exit=102, revision=revision)
        # The thirty-two the first did not walk are still there to the second.
        eight = set(walks.drawn(self.NAMES, 'c1'))
        self.assertEqual(stub.walked, eight | set(walks.drawn(set(self.NAMES) - eight, 'c2')))
        self.assertIn('8 row(s) this walk left or walked again are set aside', self.printed.getvalue())

    def test_two_walks_of_one_game_are_two_at_the_next_gate(self):
        def parting(asked):
            return row(asked) if '\nstride 1\n' in asked else row(asked, body=sums(LANDING, apart={'units': [(16, 32)]})
                                                                  + '[end]\nover | 7\n')
        for _ in range(2):
            stub = Stub()
            stub.text = {'row0003-run3': parting}
            self.red(stub, 'two walks of one game')
            self.assertEqual(list(self.rows.glob('row0003*')), [])


class Dense(Case):
    def test_a_row_the_writer_asks_dense_is_walked_so_and_a_moved_pin_s_is_held_to_it(self):
        stub = Stub(dense={'row0002-run2'})
        _, said = self.step(stub, dense=('run2',))
        self.assertEqual((said['RON_WALK_DENSE'], stub.envs[0]['RON_WALK_DENSE']), ('run2', 'run2'))
        self.assertIn('\nstride 1\n', (self.rows / 'row0002-run2.row').read_text())
        self.assertIn('parts or is none: 1: row0002-run2', self.printed.getvalue())
        self.red(Stub(), 'row0002-run2 is asked `16 on .*the branch moves its pin', dense=('run2',))

    def test_a_dense_row_stands_for_a_landing_s_ask(self):
        self.step(Stub(), mode='cold')
        asked = ask('row0001-run1', LANDING)
        text = (self.rows / 'row0001-run1.row').read_text()
        self.assertIsNone(walks.fault(text, asked))
        self.assertIsNotNone(walks.fault(text.replace('stride 1', f'stride {LANDING}'), walks.dense_of(asked)))
        self.step(Stub())
        self.assertIn('0 walked, 3 kept', self.printed.getvalue())
        self.assertIn('3 kept rows walked again and the same', self.printed.getvalue())

    def test_a_sampled_row_that_parts_is_walked_dense_and_stays_red(self):
        def parting(asked):
            stride = asked.split('\nstride ')[1].split('\n')[0]
            runs = [(5, 32)] if stride == '1' else [(16, 32)]
            return row(asked, body=sums(stride, apart={'units': runs}) + '[end]\nover | 7\n')
        stub = Stub()
        stub.text = {'row0003-run3': parting}
        self.step(stub)
        self.assertEqual([names for _, names in stub.calls], [list(stub.names), ['row0003-run3']])
        self.assertIn('Walk: row0003-run3 parts, walked dense: units on 5', self.printed.getvalue())
        self.assertEqual(walks.apart((self.rows / 'row0003-run3.row').read_text()), {'units': 5})
        stub = Stub()
        self.rows = self.dir / 'others'
        stub.text = {'row0003-run3': lambda a: row(a) if '\nstride 1\n' in a else parting(a)}
        self.red(stub, 'two walks of one game')


class Word(Case):
    def test_a_gate_says_its_own_stride_whatever_the_shell_held(self):
        shell = {'HOME': '/h', 'RON_WALK_STRIDE': '100000 on units', 'RON_WALK_ROWS': '/old'}
        env, dropped = walks.scrubbed(shell, 'cold')
        self.assertEqual(env, {'HOME': '/h', 'RON_WALK_STRIDE': '1'})
        self.assertEqual(dropped, ['RON_WALK_STRIDE=100000 on units', 'RON_WALK_ROWS=/old'])
        self.assertEqual(walks.scrubbed(shell, 'landing')[0]['RON_WALK_STRIDE'], LANDING)
        self.assertEqual(LANDING, '16 on units, guys, world, leaders, builds')

    def test_every_process_that_reads_rows_says_the_gate_s_word(self):
        logs = [self.dir / f'{name}.said' for name in ('a', 'b', 'c')]
        for log, stride in zip(logs, ('1', '1', None)):
            log.write_text(f'WALK STRIDE {stride}\n' if stride else '')
        self.assertEqual(walks.readers_said(self.dir, '1', 2), (0, 'Walk: 2 test processes read rows, each at `1`'))
        logs[0].write_text(f"WALK STRIDE 1\n{walks.PARTINGS}: these rows are sampled\n")
        self.assertIn("; 1 readers did not ask the walk's partings", walks.readers_said(self.dir, '1', 2)[1])
        self.assertEqual(walks.readers_said(self.dir, LANDING, 2)[0], 125)
        self.assertEqual(walks.readers_said(self.dir / 'none', '1', 2)[0], 125)
        logs[1].write_text(f'WALK STRIDE {LANDING}\n')
        code, line = walks.readers_said(self.dir, '1', 2)
        self.assertEqual(code, 125)
        self.assertIn('1 process(es) read rows at `16 on', line)

    def test_a_reader_that_read_no_row_is_counted(self):
        # Reader g's G4: 127 of 128 was green, and a reader that returns early
        # or whose asks come back empty is a green test.
        for name in ('a', 'b'):
            (self.dir / f'{name}.said').write_text('WALK STRIDE 1\n')
        for due in (3, 1):
            self.assertEqual(walks.readers_said(self.dir, '1', due),
                             (125, f'Walk: 2 test processes read rows and {due} hold a test that does '
                                   '(`release_gate.row_readers`, less those the gate leaves)'))

    def test_the_processes_due_are_the_readers_the_gate_ran(self):
        due, names = isolated_tests.reading_processes, ['a::one', 'a::two', 'b::one', 'b::other', 'c::one']
        manifest = {'tests': names, 'groups': {'game:x': ['a::one', 'a::two', 'b::other']}}
        readers = ['a::one', 'a::two', 'b::one', 'c::one']
        self.assertEqual(due(manifest, [], readers), 3)  # One process holds two of them.
        self.assertEqual(due(manifest, ['c::one'], readers), 2)
        self.assertEqual(due(manifest, readers, readers), 0)
        # One the binary does not hold is still due: it said nothing.
        self.assertEqual(due(manifest, [], readers + ['d::renamed']), 4)
        self.assertEqual(due(manifest | {'groups': {}}, []), len(release_gate.row_readers()))

    def test_a_game_asked_with_no_take_is_named(self):
        stub = Stub(no_take={'row0002-run2'})
        self.step(stub)
        self.assertIn('Walk: asked with no take, so no sums are scored: 1: row0002-run2\n', self.printed.getvalue())
        self.printed.truncate(0)
        self.step(Stub())
        self.assertNotIn('no take', self.printed.getvalue())


WALKER = """#!{python}
import os, sys, threading, time
from pathlib import Path
words = sys.argv[1:]
out, threads = Path(words[words.index('--out') + 1]), int(words[words.index('--threads') + 1])
asks = [Path(word) for word in words if word.endswith('.ask')]
if to := os.environ.get('ATTRITION_READS_TO'):
    Path(to).write_text(' '.join(path.stem for path in asks))
turn = threading.Lock()
def note(what, name):
    with open({events!r}, 'a') as events:
        events.write(f'{{time.monotonic()}} {{what}} {{name}} {{os.getpid()}}\\n')
def work():
    while True:
        with turn:
            if not asks:
                return
            path = asks.pop(0)
        note('began', path.stem)
        time.sleep({seconds} / (9 if path.stem == {bad!r} else 1))
        if path.stem == {bad!r}:
            print('walk: the play of ' + path.stem + ' is lost', file=sys.stderr, flush=True)
            {how}
        asked = path.read_text()
        head = 'walker w1\\ninstall i1\\nrecording-digest r1\\ntake-digest t1\\n'
        (out / (path.stem + '.row')).write_text(head + asked + '[sums]\\nstates | 9\\n[end]\\nwhole\\n')
        note('ended', path.stem)
        print(path.stem + ' 0.1 s: whole', flush=True)
crew = [threading.Thread(target=work) for _ in range(threads)]
[one.start() for one in crew]
[one.join() for one in crew]
"""


class Seats(unittest.TestCase):
    """Item 5802: the walk of a landing on the seats nobody holds, under a budget of the
    case's own and with a walker that sleeps. What is counted is what ran at one time."""

    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.seats, self.rows, self.events = self.dir / 'seats', self.dir / 'walks', self.dir / 'events'
        self.printed = io.StringIO()
        self.enterContext(contextlib.redirect_stdout(self.printed))
        self.enterContext(patch.object(walks.reads, 'recorded', lambda command, raw: [
            '/usr/bin/env', f'ATTRITION_READS_TO={raw}', *map(str, command)]))
        self.enterContext(patch.dict(os.environ))
        os.environ.pop('RON_NO_ADMISSION', None)
        self.enterContext(patch.object(budget, 'OFF_MARKER', self.dir / 'no-marker'))
        self.names = [f'row{n:04}-run{n}' for n in range(36)]
        self.stop, self.asked, self.judged = threading.Event(), [], []
        # A walk that waits for seats nobody gives back is red and no hang.
        clock = threading.Timer(60, self.stop.set)
        clock.daemon = True
        clock.start()
        self.addCleanup(clock.cancel)

    def step(self, seconds=0.4, bad=None, stood=None, lend=4, newer=False, how='os._exit(2)'):
        """`stood`: `{name: its row's states}`, older than the walker or `newer`."""
        walker = self.dir / 'walker'
        walker.write_text(WALKER.format(python=sys.executable, events=str(self.events), seconds=seconds, bad=bad, how=how))
        walker.chmod(0o755)
        self.rows.mkdir(exist_ok=True)
        for name, states in (stood or {}).items():
            at = self.rows / f'{name}.row'
            at.write_text(row(ask(name, LANDING), 'w0' if not newer else 'w1', sums(LANDING, states) + '[end]\n'))
            when = walker.stat().st_mtime + (5 if newer else -5)
            os.utime(at, (when, when))

        def execute(command, log, env):
            if walks.ASKS_TEST in map(str, command):
                return Stub(self.names)(command, log, env)
            with open(log, 'x') as sink:
                return isolated_tests.monitored_command(command, sink, env, self.stop.is_set)

        def wrap(cpu, memory, limit, timeout, **pool):
            self.asked.append((cpu, memory, limit, timeout))
            return isolated_tests.wrapper(self.seats, memory, cpu, limit=limit, timeout=timeout, **pool)

        def judged(what, _, raw, *rest):
            self.judged += [(what, Path(raw_).read_text()) for raw_ in raw] if what == 'bin-walk' else []
            return 0, []
        return walks.Step(library='/lib', walker=walker, install='/game', rows=self.rows, output=self.dir / 'out',
                          revision='c1', slots=8, env=dict(os.environ), execute=execute, wrap=wrap, judged=judged,
                          lend=lend, directory=self.seats, tag='the-case')

    def ran(self):
        """`[(when, what, name, pid)]` as the walkers wrote it."""
        rows = [line.split() for line in self.events.read_text().splitlines()] if self.events.exists() else []
        return [(float(at), what, name, int(pid)) for at, what, name, pid in rows]

    def most(self, since=0.0, until=float('inf')):
        """The most games under way at one time between the two."""
        now, most = 0, 0
        for at, what, *_ in sorted(self.ran()):
            now += 1 if what == 'began' else -1
            most = max(most, now if since <= at <= until else 0)
        return most

    def until(self, what, seconds=20):
        end = time.monotonic() + seconds
        while not what():
            self.assertLess(time.monotonic(), end, self.ran())
            time.sleep(0.02)

    def nobody(self):
        """No seat is held, by right or lent, and no walker lives."""
        self.assertEqual((budget.status(self.seats), budget.lent(self.seats)), ([], []))
        for pid in {pid for *_, pid in self.ran()}:
            with self.assertRaises(ProcessLookupError):
                os.kill(pid, 0)

    def test_a_walk_begun_while_others_hold_their_seats_takes_them_as_they_come_free(self):
        # The gate of 2027-01-01: the walk asked at 123 s, and the merge's pins held four seats to 142.
        others = budget.Lease(self.seats, 12, 1024)
        self.assertTrue(others.try_acquire())
        self.addCleanup(others.close)
        step = self.step()
        with ThreadPoolExecutor(1) as one:
            run = one.submit(step.run, 'landing')
            self.until(lambda: len(self.ran()) > 8)  # It waited for none of them.
            freed = time.monotonic()
            others.close()
            run.result(60)
        self.assertEqual(self.most(until=freed), 8)
        self.assertEqual(self.most(since=freed), 12)
        # Each lent seat goes back as its walker ends, and is asked for again.
        walkers, lent = map(int, re.search(r'Walk: (\d+) walkers, (\d+) of them on a lent seat, 12 at', self.printed.getvalue()).groups())
        self.assertEqual(walkers, 36)
        self.assertGreater(lent, 4)
        self.nobody()

    def test_the_walk_asks_for_what_it_asked_for_and_waits_for_no_more(self):
        # One lease of the eight and its memory; twelve asked at once would stand here till `others` ended.
        others = budget.Lease(self.seats, 12, 1024)
        self.assertTrue(others.try_acquire())
        self.addCleanup(others.close)
        step = self.step(seconds=0.05)
        threading.Timer(15, lambda: self.ran() or self.stop.set()).start()
        with contextlib.suppress(walks.Red):
            step.run('landing')
        self.assertEqual(self.asked, [(1, 1024, 8192, 600), (8, 4096, 16384, 5400)])
        self.assertEqual((self.most(), {name for _, _, name, _ in self.ran()}), (8, set(self.names)))

    def test_a_landing_s_dearest_games_are_walked_first(self):
        # Every third game is dear, by the states of the row that stood; one has none and its cost nobody knows.
        states = {name: 9000 + n if n % 3 == 0 else 20 + n for n, name in enumerate(self.names)}
        new = states.popitem()[0]
        self.step(seconds=0.15, stood=states).run('landing')
        began = [name for _, what, name, _ in sorted(self.ran()) if what == 'began']
        self.assertEqual(len({pid for *_, pid in self.ran()}), 15)  # The 23 cheap ones share two.
        dearest = sorted(states, key=states.get, reverse=True)
        self.assertEqual(set(began[:12]), {new, *dearest[:11]})
        self.assertEqual(sorted(began), self.names)

    def test_with_no_cost_known_the_order_is_the_names(self):
        self.step(seconds=0.15).run('landing')
        began = [name for _, what, name, _ in sorted(self.ran()) if what == 'began']
        self.assertEqual((set(began[:8]) <= set(self.names[:12]), sorted(began)), (True, self.names))

    def test_a_whole_gate_s_walk_and_a_landing_s_that_keeps_all_are_run_as_they_were(self):
        for mode, out, newer in (('cold', f'walks-cold-c1-{os.getpid()}', False), ('landing', 'walks', True)):
            with self.subTest(mode):
                step, lines = self.step(stood=dict.fromkeys(self.names, 9), newer=newer), []
                walks.shutil.rmtree(step.output, ignore_errors=True)
                execute = step.execute
                step.execute = lambda command, log, env: lines.append([str(w) for w in command]) or execute(command, log, env)
                step.run(mode)
                walker, raw = str(step.walker), step.output / 'walk-0.rows'
                self.assertEqual(lines[1], [
                    *isolated_tests.wrapper(self.seats, 4096, 8, limit=16384, timeout=5400), '/usr/bin/time', '-l',
                    '/usr/bin/env', f'ATTRITION_READS_TO={raw}', walker, '--install', '/game', '--out', str(self.dir / out),
                    '--threads', '8', *(['--keep'] if mode == 'landing' else []),
                    *(str(self.dir / 'walks-asks' / f'{name}.ask') for name in self.names)])

    def test_every_walker_s_reads_are_judged(self):
        self.step(seconds=0.05).run('landing')
        said = [name for what, names in self.judged for name in names.split()]
        self.assertEqual(sorted(said), self.names)
        self.assertGreater(len(self.judged), 8)

    def test_with_admission_off_none_is_lent(self):
        os.environ['RON_NO_ADMISSION'] = '1'
        self.step(seconds=0.1).run('landing')
        self.assertEqual(self.most(), 8)
        self.assertIn('36 walkers, 0 of them on a lent seat, 8 at one time', self.printed.getvalue())

    def test_one_walker_that_fails_ends_the_others_and_no_row_stands(self):
        for how, says in (('os._exit(2)', 'exited 2; its last line: '),
                          # The kill is of the process and is asked by a second thread, which runs on for a moment: it waits.
                          ('os.kill(os.getpid(), 9); time.sleep(60)', 'exited 137, killed by a signal; its last line: ')):
            with self.subTest(how):
                self.events.unlink(missing_ok=True)
                walks.shutil.rmtree(self.dir / 'out', ignore_errors=True)
                with self.assertRaises(walks.Red) as red:
                    self.step(seconds=4, bad=self.names[3], how=how).run('landing')
                self.assertEqual(red.exception.exit, 125)
                self.assertIn(f'{says}walk: the play of {self.names[3]} is lost (', str(red.exception))
                self.assertEqual([what for _, what, *_ in self.ran() if what == 'ended'], [])
                self.assertEqual(list(self.rows.glob('*.row')), [])
                self.nobody()

    def test_a_walk_that_is_stopped_leaves_no_walker_and_no_seat(self):
        step = self.step(seconds=30)
        with ThreadPoolExecutor(1) as one:
            run = one.submit(step.run, 'landing')
            try:
                self.until(lambda: len(self.ran()) == 12)
            finally:
                self.stop.set()
            with self.assertRaises(walks.Red):
                run.result(60)
        self.until(lambda: not budget.status(self.seats) and not budget.lent(self.seats))
        self.nobody()


class Verdict(unittest.TestCase):
    """What a reader says does not stand in its verdict's line (the driver, off
    gate-5776: `test … ... WALK STRIDE 1`, then `ok` alone)."""

    def rows(self, between):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'log'
            log.write_text(f'\nrunning 2 tests\ntest a::reads_rows ... {between}ok\ntest a::other ... FAILED\n\n'
                           'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out; finished in 1s\n'
                           '        1.00 real         1.00 user         0.10 sys\n   1048576  maximum resident set size\n')
            verdicts = isolated_tests.Verdicts(log)
            verdicts.poll()
            rows = isolated_tests.group_rows('g', ['a::reads_rows', 'a::other'], verdicts, exit_code=101, began=0.0,
                                             stamp_held=True, common={})
            return [(row['success'], row['exit'], row['not_run']) for row in rows]

    def test_words_inside_a_verdict_s_line_cost_that_verdict_beside_a_red(self):
        self.assertEqual(self.rows(''), [(True, 0, False), (False, 101, False)])
        # The parser is not loosened: this is why the words have a file.
        self.assertEqual(self.rows('WALK STRIDE 1\n'), [(False, 125, True), (False, 101, False)])

    def test_the_runner_gives_every_reader_a_file_to_say_it_in(self):
        with tempfile.TemporaryDirectory() as d, patch.dict('os.environ'), contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(isolated_tests.walk_ahead('off', [], [('/lib', {})], Path(d), Path(d), 8, 'c1'), (0, None))
            self.assertTrue(Path(os.environ['RON_WALK_SAID']).is_dir())
            self.assertEqual(os.environ['RON_WALK_STRIDE'], LANDING)


def gated(timings=None, touched=(), whole_gates_alone=None, row_only=(), **options):
    """`(what the release step is given, what the gate said, its policy)`, every
    child of the gate stubbed. `timings`: the timings file's text."""
    gate, calls = mock.gate, []
    with tempfile.TemporaryDirectory() as d, contextlib.redirect_stdout(io.StringIO()) as said:
        path = Path(d)
        (path / 'Data').mkdir()
        (path / 'Data/rules.xml').touch()
        (path / 'timings.txt').write_text(timings or '')

        def run(command, **kwargs):
            mock.write_check_log(gate, command, kwargs)
            calls.append(command)
            if '--release' in command:
                mock.release_ran(kwargs)
        patches = [patch.object(gate, 'branch_paths', return_value=list(touched)),
                   patch.object(gate, 'row_only_edits', return_value=set(row_only))]
        if timings is not None:
            patches += [patch.object(gate, 'TIMINGS', path / 'timings.txt'), patch.object(gate, 'ROOT', path)]
        if whole_gates_alone is not None:
            patches.append(patch.object(gate, 'WHOLE_GATES_ALONE', whole_gates_alone))
        with contextlib.ExitStack() as held:
            for one in patches:
                held.enter_context(one)
            gate.gate(path, report_dir=path / 'report', run=run, git=mock.UNMOVED,
                      whole_lock=path / 'whole-lane.lock', **options)
        policy = json.loads((path / 'report/gate-policy.json').read_text())
    return next(c for c in calls if '--release' in c), said.getvalue(), policy


def of(command, flag):
    return [command[i + 1] for i, word in enumerate(command) if word == flag]


class Mode(unittest.TestCase):
    def test_a_timings_file_that_names_the_readers_turns_no_gate_red(self):
        # Such a file puts the readers among the timed tests, and the mode was
        # asked of the others alone: 368 games walked, no reader left to say a
        # stride, 125 (the pass of 2026-12-30, reader g's G6).
        readers = release_gate.row_readers()
        named = ''.join(f'2.00\t{name}\n' for name in readers)
        for options in (dict(lane=True, tests=mock.WORD), dict(scope='HEAD')):
            for timings in (named, '2.00\tdiff::harness::tests::a_slow_walk\n'):
                with self.subTest(**options, named=timings is named):
                    command, said, _ = gated(timings, **options)
                    left = set(readers) <= set(of(command, '--skip'))
                    # A scope leaves what the file times over its second.
                    self.assertEqual(left, 'lane' in options or timings is named)
                    self.assertEqual(of(command, '--walk'), ['off' if left else 'landing'])
                    if 'lane' in options:
                        self.assertIn(f"Lane readers: {len(readers)} tests that read a walk's rows left", said)

    def test_which_gate_walks_what(self):
        mode, readers = release_gate.walk_mode, ['diff::held_all::first::a', 'diff::held_all::first::b']
        self.assertEqual(mode(whole_booking=True, skips=[], readers=readers), 'cold')
        self.assertEqual(mode(whole_booking=False, skips=['diff::held_fortieth::tests::x'],
                              readers=readers + ['diff::held_fortieth::tests::x']), 'landing')
        self.assertEqual(mode(whole_booking=False, skips=['c'], readers=readers), 'landing')
        self.assertEqual(mode(whole_booking=False, skips=readers[1:], readers=readers), 'off')

    def test_every_gate_says_the_scope_its_log_is_read_by(self):
        # `gates.py` reads it, and `archive_reap.py` deletes on `whole` (G8).
        for options, scope in ((dict(), 'whole'), (dict(scope='HEAD'), 'scoped, 1570 left'),
                               (dict(scope='HEAD', touched=['crates/sim/src/city.rs']), 'scoped, widened'),
                               (dict(lane=True, whole=True), 'lane'), (dict(lane=True, tests=mock.WORD), 'lane')):
            with self.subTest(**options):
                timings = ''.join(f'2.00\tdiff::x::tests::t{n}\n' for n in range(1570))
                said = gated(timings, **options)[1].splitlines()
                self.assertEqual(gates._scope(said), scope)
                self.assertEqual(gates._scope([line for line in said if 'scoped' not in line and 'suite' not in line
                                               and 'whole:' not in line and 'every held-out' not in line]), 'unknown')
        self.assertIn('Booking gate whole: every test and every held-out game, cold and dense', gated()[1])

    def test_a_whole_gate_is_not_run_combined(self):
        # It walks nothing ahead and compares no row, and its log would be a proof
        # to delete on (reader g's G5).
        script = [sys.executable, release_gate.__file__, '/nowhere', '--combined']
        done = subprocess.run(script, capture_output=True, text=True, timeout=60)
        self.assertEqual(done.returncode, 2, done.stderr)
        self.assertIn('--combined is no whole gate', done.stderr)
        self.assertNotIn('Gate pid:', done.stdout)
        check = release_gate.check_combined
        for options in (dict(combined=True, lane=False, scope='HEAD'), dict(combined=True, lane=True, scope=None),
                        dict(combined=False, lane=False, scope=None)):
            check(**options)

    def test_the_readers_are_read_off_the_source(self):
        names = release_gate.row_readers()
        self.assertEqual(sum('::held_all::' in name for name in names), 2 * 46 + 1)
        for one in ('diff::held_all::first::the_rows_score_as_pinned',
                    'diff::game_end::tests::the_forty_fifth_s_rows_end_as_the_original_s_games_do',
                    'diff::held_forty_third::tests::the_forty_third_s_rows_open_their_gates'):
            self.assertIn(one, names)
        self.assertNotIn('diff::held_all::a_game_is_asked_one_thing', names)

    def test_a_test_left_to_the_whole_gates_is_one_in_the_source(self):
        self.assertEqual(release_gate.not_in_source(), [])
        old = 'diff::held_fortieth::tests::the_fortieth_held_out_games_score_as_pinned_row_2032'
        one = next(n for n in sorted(release_gate.tests_in_source()) if n.startswith(old[:-len('_row_2032')]))
        self.assertEqual(release_gate.not_in_source([one]), [])
        self.assertEqual(release_gate.not_in_source([old + 'x', 'the_fortieth']), [old + 'x', 'the_fortieth'])
        # At its whole path: the file and the last name alone passed the first of
        # these (the pass of 2026-12-30, third, reader b's b1).
        for wrong in (self.WINDOWS_OLD.replace('coverage::', 'coverage::tests::'), one.replace('tests::', ''),
                      one.replace('tests::', 'tests::tests::'), 'diff::held_all::the_rows_score_as_pinned'):
            self.assertEqual(release_gate.not_in_source([wrong]), [wrong])
        self.assertEqual(release_gate.not_in_source([self.WINDOWS_OLD, *test_runtime.WINDOW_TESTS]), [])

    def test_a_test_s_path_is_the_modules_open_around_it(self):
        text = ('#[test]\nfn at_the_top() {\n    x();\n}\n'
                'mod closed {\n    #[test]\n    fn one() {\n        x();\n    }\n}\n'
                'macro_rules! many {\n    #[test]\n    fn of_no_module() {\n        x();\n    }\n}\n'
                '#[cfg(test)]\npub(crate) mod tests {\n    mod inner {\n        #[test]\n        #[ignore]\n'
                '        fn two() {\n            x();\n        }\n    }\n    #[test]\n    fn three() {\n        x();\n    }\n}\n')
        with tempfile.TemporaryDirectory() as d:
            diff = Path(d) / 'crates/rondata/src/diff'
            diff.mkdir(parents=True)
            (diff / 'a.rs').write_text(text)
            self.assertEqual(release_gate.tests_in_source(d), {
                'diff::a::at_the_top', 'diff::a::closed::one', 'diff::a::of_no_module',
                'diff::a::tests::inner::two', 'diff::a::tests::three'})

    def test_a_reader_s_name_is_a_test_s_whole_path(self):
        # The batteries' are a macro's, by their ordinals.
        plain = [n for n in release_gate.row_readers() if not n.startswith('diff::held_all::')]
        self.assertGreater(len(plain), 30)
        self.assertEqual(release_gate.not_in_source(plain), [])

    OLD = 'diff::held_fortieth::tests::the_fortieth_s_files_end_in_ours_as_predicted'
    READER = 'diff::held_fortieth::tests::the_fortieth_s_rows_end_as_predicted'
    WINDOWS_OLD = 'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned'
    WINDOWS_READER = 'diff::coverage_rows::every_parsed_field_is_compared_by_a_widening_or_pinned'

    def test_every_test_left_to_the_whole_gates_has_its_reader(self):
        faults = release_gate.whole_gates_faults
        self.assertEqual(faults(), [])
        self.assertEqual(faults({self.OLD: (self.READER,)}), [])
        pins = 'diff::game_end::tests::the_ends_pins_are_the_closed_rows'
        self.assertEqual(faults({self.OLD: (self.READER, pins)}), [])
        for table, why in (({self.READER: (self.READER,)}, 'is a reader itself'),
                           ({'diff::held_all::first::the_rows_score_as_pinned': (self.READER,)}, 'is a reader itself'),
                           ({'diff::held_fought::tests::the_fought_game_scores_as_pinned': ()}, 'no reader of a row'),
                           ({self.OLD: (pins,)}, 'no reader of a row'),
                           ({self.OLD: (self.READER + 'x',)}, 'reads no row'),
                           ({self.OLD: (self.READER, 'diff::held_all::*::the_rows_end')}, 'reads no row'),
                           ({self.OLD + 'x': (self.READER,)}, 'no test in the source')):
            with self.subTest(why, table=table):
                self.assertRegex('; '.join(faults(table)), why)

    def test_the_windows_reader_stands_for_its_own_old_test_and_no_other(self):
        # DECISIONS 227, the third class: a reader of the run's own rows, which is no
        # walk's reader and no pin alone.
        faults, own = release_gate.whole_gates_faults, {self.WINDOWS_OLD: (self.WINDOWS_READER,)}
        self.assertEqual(faults(own), [])
        self.assertNotIn(self.WINDOWS_READER, release_gate.row_readers())
        for table, why in (({self.WINDOWS_READER: (self.READER,)}, 'is a reader itself'),
                           ({self.WINDOWS_READER: (self.WINDOWS_READER,)}, 'is a reader itself'),
                           ({self.OLD: (self.WINDOWS_READER,)}, 'stands for .*instrument_or_pinned alone'),
                           ({self.OLD: (self.READER, self.WINDOWS_READER)}, 'stands for .*instrument_or_pinned alone'),
                           ({self.WINDOWS_OLD: (self.READER,)}, 'has not its reader of the windows'),
                           ({self.WINDOWS_OLD: (self.WINDOWS_READER, self.READER)}, 'has not its reader of the windows'),
                           ({self.WINDOWS_OLD: ()}, 'has not its reader of the windows'),
                           ({self.WINDOWS_OLD: (self.WINDOWS_READER + 'x',)}, 'reads no row')):
            with self.subTest(why, table=table):
                self.assertRegex('; '.join(faults(table)), why)

    def test_the_windows_reader_is_held_to_the_source_the_runner_and_the_judge(self):
        faults, own = release_gate.whole_gates_faults, {self.WINDOWS_OLD: (self.WINDOWS_READER,)}
        path = self.WINDOWS_READER.replace('coverage_rows::', 'coverage_rows::tests::')
        for reader, old, why in (
                (path, self.WINDOWS_OLD, f'{path}: no test in the source'),
                (self.WINDOWS_READER, self.WINDOWS_OLD + 'x', f'{self.WINDOWS_OLD}x: no test in the source'),
                # A walk's reader, and a test of the same file that takes no rows.
                (self.READER, self.WINDOWS_OLD, 'is not in `isolated_tests.LAST`'),
                (self.READER, self.WINDOWS_OLD, 'takes no windows\' rows'),
                ('diff::coverage_rows::tests::two_registrations_part_by_name', self.WINDOWS_OLD, 'takes no windows\' rows'),
                (self.WINDOWS_READER, self.OLD, f'{self.OLD} does not end in the judge')):
            with self.subTest(why, reader=reader), patch.object(release_gate, 'WINDOWS_READERS', {reader: old}):
                self.assertRegex('; '.join(faults(own)), re.escape(why))
        with patch.object(isolated_tests, 'LAST', ()):
            self.assertRegex('; '.join(faults(own)), 'is not in `isolated_tests.LAST`')

    def test_a_windows_reader_s_body_is_read_line_for_line(self):
        source = Path(release_gate.ROOT) / 'crates/rondata/src/diff'
        texts = {name: (source / name).read_text() for name in ('coverage.rs', 'coverage_rows.rs')}
        judged = 'let walks = walk_by_module(&WINDOWS.iter()'

        def said(name, old, new, last=True):
            self.assertIn(old, texts[name])
            at = texts[name].rindex(old) if last else texts[name].index(old)
            changed = dict(texts, **{name: texts[name][:at] + new + texts[name][at + len(old):]})
            return release_gate.windows_faults(self.WINDOWS_READER, self.WINDOWS_OLD, changed.get)
        self.assertEqual(release_gate.windows_faults(self.WINDOWS_READER, self.WINDOWS_OLD, texts.get), [])
        for name, old, new, last in (
                ('coverage_rows.rs', '    judge(&walks);', '    // judge(&walks);', True),
                ('coverage_rows.rs', '    judge(&walks);', '    judge(&walks[..1]);', True),
                ('coverage_rows.rs', '    judge(&walks);\n', '    judge(&walks);\n    drop(walks);\n', True),
                ('coverage_rows.rs', 'taken(WINDOWS, dir.as_deref())', 'taken(&WINDOWS[..1], dir.as_deref())', True),
                ('coverage_rows.rs', 'let dir = directory();', 'let dir = None;', True),
                ('coverage_rows.rs', 'WINDOWS, Walk, coverage_walkers, judge,', 'WINDOWS, Walk, coverage_walkers,', False),
                ('coverage_rows.rs', '{Named, WINDOWS, Walk,', '{Named, Walk,', False)):
            with self.subTest(name=name, new=new):
                self.assertEqual(said(name, old, new, last), [f"{self.WINDOWS_READER}: takes no windows' rows to its old test's judge"])
        for old, new in (('    judge(&walks);\n}', '    judge(&walks);\n    more();\n}'), (judged, judged + '.take(1)')):
            with self.subTest(new=new):
                self.assertEqual(said('coverage.rs', old, new), [f'{self.WINDOWS_OLD} does not end in the judge of every window'])

    def test_the_families_the_pass_ruled_are_the_list(self):
        # DECISIONS 226: the ends' two, the ends of seven batteries, the arms of
        # seven, the gates of three, the orders of two. DECISIONS 227: the ends of
        # three more, the arms and the gates of one, the orders of two, and the walk
        # of the windows. No score test.
        listed = release_gate.WHOLE_GATES_ALONE
        self.assertEqual(len(listed), 29)
        self.assertEqual([n for n in listed if 'held_out_games_score_as_pinned' in n], [])
        ordinals = {family: sorted(n.split('::')[1].removeprefix('held_') for n in listed if family in n)
                    for family in ('_s_files_end_in_ours', '_s_files_enter_each_kind', '_s_files_open_their_gates',
                                   '_s_files_hold_only_what')}
        self.assertEqual({family: len(found) for family, found in ordinals.items()},
                         {'_s_files_end_in_ours': 10, '_s_files_enter_each_kind': 8, '_s_files_open_their_gates': 4,
                          '_s_files_hold_only_what': 4})
        self.assertEqual(ordinals['_s_files_hold_only_what'], ['forty_fifth', 'forty_fourth', 'forty_sixth', 'forty_third'])
        self.assertEqual(listed[self.WINDOWS_OLD], (self.WINDOWS_READER,))
        self.assertEqual(release_gate.WINDOWS_READERS, {self.WINDOWS_READER: self.WINDOWS_OLD})
        for name, readers in listed.items():
            self.assertTrue(name in (self.WINDOWS_OLD,) or name.startswith('diff::game_end::')
                            or {r.split('::')[1] for r in readers} == {name.split('::')[1]}, name)

    def test_which_gate_runs_a_listed_test(self):
        table = {self.OLD: (self.READER,)}
        for options, runs, says in (
                (dict(lane=True, whole=True), False, 'Lane suite: every test but 1 old one left to the whole gates'),
                (dict(lane=True, tests=mock.WORD), False, 'Old tests: 1 of 1 left to the whole gates'),
                (dict(lane=True, tests=mock.WORD, touched=['crates/sim/src/city.rs']), False, 'Old tests: 1 of 1 left'),
                (dict(lane=True, tests=mock.WORD + ['the_fortieth_s_files_end']), True, 'Old tests: 0 of 1 left to the whole '
                 'gates; a landing\'s gate has their readers alone (DECISIONS 225 §4); 1 the word names run here: ' + self.OLD),
                (dict(scope='HEAD'), False, 'Old tests: 1 of 1 left'),
                (dict(scope='HEAD', touched=['crates/sim/src/city.rs']), False, 'Old tests: 1 of 1 left'),
                (dict(scope='HEAD', tier=1, touched=['crates/sim/src/city.rs']), False, 'Old tests: 1 of 1 left'),
                (dict(), True, 'Verifiers: on')):
            with self.subTest(**options):
                log = mock.GREEN_LOG.replace('test result', f'test {self.OLD} ... ok\ntest result', 1)
                with patch.object(mock, 'GREEN_LOG', log), patch.object(mock.release_ran, '__defaults__', (log, True)):
                    command, said, _ = gated(whole_gates_alone=table, **options)
                self.assertEqual(self.OLD not in of(command, '--skip'), runs)
                self.assertIn(says, said)
        self.assertNotIn('Old tests', said)

    KEYS = 'diff::coverage::every_key_the_dump_prints_is_read_or_pinned'

    def windows_gate(self, **options):
        """`(the old walk runs, the reader runs, the log, its command)`."""
        log = mock.GREEN_LOG.replace('test result', ''.join(
            f'test {name} ... ok\n' for name in (self.KEYS, self.WINDOWS_OLD, self.WINDOWS_READER)) + 'test result', 1)
        timings = f'43.40\t{self.KEYS}\n265.80\t{self.WINDOWS_OLD}\n'
        with patch.object(mock, 'GREEN_LOG', log), patch.object(mock.release_ran, '__defaults__', (log, True)):
            command, said, _ = gated(timings, whole_gates_alone={self.WINDOWS_OLD: (self.WINDOWS_READER,)}, **options)
        left = of(command, '--skip')
        return self.WINDOWS_OLD not in left, self.WINDOWS_READER not in left, said, command

    def test_which_gate_walks_the_windows_and_which_reads_their_rows(self):
        # DECISIONS 227: `coverage::` is a brief's own word and a part of the old
        # name alone, so it ran the old walk and left the reader (reader b's b2).
        word, moved = mock.WORD + ['coverage::'], ['crates/rondata/src/gamelog.rs']
        module = ['crates/rondata/src/diff/coverage.rs', 'crates/rondata/src/diff/a_new_pair.rs']
        last = self.WINDOWS_OLD.rsplit('::', 1)[1]
        for name, options, old, reader in (
                ('the word, documents', dict(lane=True, tests=word, touched=['docs/AI.md']), False, False),
                ('the word, widened', dict(lane=True, tests=word, touched=moved), False, True),
                ('the word, not widened', dict(lane=True, tests=word, touched=moved, no_widen=True), False, True),
                ('the word, a window\'s line', dict(lane=True, tests=word, touched=module, row_only=module), False, True),
                ('another word, a window\'s line', dict(lane=True, tests=mock.WORD, touched=module, row_only=module), False, False),
                ('its merge\'s scoped gate', dict(scope='HEAD', touched=module, row_only=module), False, True),
                ('the old by its name', dict(lane=True, tests=mock.WORD + [self.WINDOWS_OLD], touched=moved, no_widen=True), True, False),
                ('and by its last part', dict(lane=True, tests=mock.WORD + [last], touched=moved, no_widen=True), True, False),
                ('the old by its name, widened', dict(lane=True, tests=mock.WORD + [last], touched=moved), True, True),
                ('the reader\'s module', dict(lane=True, tests=mock.WORD + ['coverage_rows::'], touched=moved, no_widen=True), False, True),
                ('another word', dict(lane=True, tests=mock.WORD, touched=moved, no_widen=True), False, False),
                ('a whole lane', dict(lane=True, whole=True, touched=moved), False, True),
                ('scoped, no pin moved', dict(scope='HEAD', touched=['docs/AI.md']), False, False),
                ('scoped, tier 1, no pin moved', dict(scope='HEAD', tier=1, touched=['docs/AI.md']), False, False),
                ('scoped, widened', dict(scope='HEAD', touched=moved), False, True),
                ('scoped, tier 1, widened', dict(scope='HEAD', tier=1, touched=moved), False, True),
                ('whole', dict(), True, True)):
            with self.subTest(name):
                ran_old, ran_reader, said, command = self.windows_gate(**options)
                self.assertEqual((ran_old, ran_reader), (old, reader))
                # A gate that leaves no widening out has its bare windows held by name.
                self.assertEqual('--every-widening' in command, name in (
                    'the word, widened', "its merge's scoped gate", 'the old by its name, widened', 'a whole lane',
                    'scoped, widened', 'scoped, tier 1, widened', 'whole'))
                # The line says what the gate does.
                if options:
                    self.assertIn(f'Old tests: {int(not old)} of 1 left to the whole gates', said)
                    self.assertEqual('the word names run here' in said, old)
                # A gate that leaves the reader says so, where it says what it leaves.
                line = next((l for l in said.splitlines() if l.startswith(('Booking gate scoped', 'Lane readers:'))), '')
                self.assertEqual("the reader of the windows' rows" in line, not reader, line)

    def test_an_old_test_the_word_no_longer_names_is_not_said_to_run(self):
        # The filter a gate drops for the branch (`Lane coverage:`) names nothing.
        old = 'diff::sahara_coverage::tests::an_old_one'
        command, said, _ = gated(f'9.00\t{old}\n', whole_gates_alone={old: (self.READER,)}, lane=True,
                                 tests=mock.WORD + ['coverage::'], touched=['docs/AI.md'])
        self.assertIn(old, of(command, '--skip'))
        self.assertIn('Lane coverage: coverage:: left', said)
        self.assertNotIn('the word names run here', said)
        self.assertIn('Old tests: 1 of 1 left', said)

    def test_a_lane_that_moves_the_gate_s_own_verifies(self):
        owed = release_gate.verifiers_owed
        self.assertEqual(owed(['docs/QUEUE.md', 'crates/sim/src/a.rs']), [])
        for path in ('tools/release_gate.py', 'tools/isolated_tests.py', 'tools/reads.py', 'docs/audit/reads/lib-sim.tsv'):
            self.assertEqual(owed(['docs/QUEUE.md', path]), [path])
        self.assertTrue(owed(None))
        line = release_gate.verifiers_line
        self.assertIn('off, a whole booking gate runs them (RON_VERIFY_ORACLE,', line(False, [], True))
        self.assertIn("the branch moves the gate's own (tools/reads.py)", line(True, ['tools/reads.py'], True))

    def test_a_battery_s_readers_are_a_lane_s_where_its_pins_move(self):
        of = release_gate.reader_filters
        self.assertEqual(of(['crates/rondata/src/diff/held_fortieth.rs']), ['diff::held_all::fortieth::'])
        for path in ('crates/rondata/src/diff/held_out.rs', release_gate.GAME_END_SOURCE, release_gate.UNREAD_BRANCH):
            self.assertEqual(of([path]), ['diff::held_all::'])

    def test_the_gate_s_lent_seats_are_offered_to_its_walk(self):
        # Through the runner's own line, as a gate writes it: item 5779's four went to the library's pool alone.
        target = {'name': 'rondata', 'kind': ['lib'], 'src_path': 'lib.rs', 'crate_types': ['lib']}
        made = {}

        def step(**given):
            made.update(given)
            raise walks.Red(103, 'enough')
        for lend in (4, 0):
            with tempfile.TemporaryDirectory() as d, patch.dict('os.environ'), contextlib.redirect_stdout(io.StringIO()), \
                    patch.object(isolated_tests.subprocess, 'run', return_value=subprocess.CompletedProcess([], 0, '', '')), \
                    patch.object(isolated_tests, 'kept_targets', return_value=([(sys.executable, target)], [])), \
                    patch.object(isolated_tests, 'discover', return_value=[]), \
                    patch.object(walks, 'built', return_value=Path(sys.executable)), patch.object(walks, 'Step', step), \
                    patch.object(sys, 'argv', ['x', '--release', '--output', f'{d}/out', '--resource-directory', f'{d}/seats',
                                               '--slots', '8', '--lend', str(lend), '--walk', 'landing']):
                self.assertEqual(isolated_tests.main(), 103)
                self.assertEqual((made['slots'], made['lend'], made['directory']), (8, lend, Path(d) / 'seats'))
                said = made['wrap'](8, 4096, 16384, 5400, pool=made['tag'])
                self.assertEqual(said[said.index('--pool') + 1], made['tag'])
                self.assertTrue(made['tag'].endswith('/out:walk'), made['tag'])

    def test_no_test_runs_after_a_red_walk(self):
        with tempfile.TemporaryDirectory() as d, patch.dict('os.environ'), contextlib.redirect_stdout(io.StringIO()) as out:
            code, word = isolated_tests.walk_ahead('landing', [], [('/lib', {})], Path(d), Path(d), 8, 'c1')
        self.assertEqual((code, word), (125, None))
        self.assertIn('Walk red (125): the workspace built 0 walkers, not one\nWalk red: no test was run\n', out.getvalue())
        log = Path(tempfile.mkdtemp()) / 'log'
        log.write_text(out.getvalue())
        self.assertEqual(release_gate.walk_red(log), 'the workspace built 0 walkers, not one')


class Timings(unittest.TestCase):
    """The suite's timings file names no test that reads a walk's rows
    (DECISIONS 226 §3): a reader's time alone is its games' walk or nothing,
    and a file that named the 128 left those over a second out of a scoped
    gate, where entry 225 §5 has every reader run."""

    def test_the_re_timing_leaves_the_readers_out(self):
        import suite_timings
        readers = release_gate.row_readers()
        names = [('b', readers[0]), ('b', 'diff::floors::a_floor'), ('b', readers[-1])]
        self.assertEqual(suite_timings.untimed_by_design(names, readers), [('b', 'diff::floors::a_floor')])

    def test_the_timings_file_names_no_reader(self, text=None):
        import suite_timings
        named = set(suite_timings.timed(release_gate.TIMINGS.read_text() if text is None else text))
        self.assertEqual(sorted(named & set(release_gate.row_readers())), [])

    def test_a_file_that_names_a_reader_is_red(self):
        reader = release_gate.row_readers()[0]
        with self.assertRaises(AssertionError):
            self.test_the_timings_file_names_no_reader(text=f'1.50\t{reader}\n')


if __name__ == '__main__':
    unittest.main()
