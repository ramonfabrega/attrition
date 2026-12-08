"""A driver row that stopped on an API error is replaced by a fresh one, and only then.

`tools/driver_watch.py` (DECISIONS 178 §9). The shapes are the transcript's
own on 2026-12-07 at 02:21 −05:00: the harness writes an API error as the
assistant's message under the model `<synthetic>`, a `turn_duration` system
record follows it, and a task's notification between two such errors is a
user's record with a request on its way.
"""
import importlib.util
import inspect
import json
import os
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def load(name):
    spec = importlib.util.spec_from_file_location(name, ROOT / f'tools/{name}.py')
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


watch = load('driver_watch')
handover = watch.handover

AT = 1796628101  # 2026-12-07T07:21:41Z
ERROR = 'API Error: 529 Overloaded. This is a server-side issue, usually temporary — try again in a moment.'


def said(kind, text, model='claude-fable-5-2', stamp='2026-12-07T07:21:41.349Z', side=False):
    message = {'role': kind, 'content': [{'type': 'text', 'text': text}]}
    if kind == 'assistant':
        message['model'] = model
    return {'type': kind, 'isSidechain': side, 'timestamp': stamp, 'message': message}


def error(stamp='2026-12-07T07:21:41.349Z'):
    return said('assistant', ERROR, model='<synthetic>', stamp=stamp)


def of_row(record, first):
    """The record as the harness writes it: `session_id` is the row's first
    session on every assistant record, across a `/clear`."""
    return dict(record, session_id=first)


def write(path, records, mtime):
    path.write_text(''.join(json.dumps(r) + '\n' for r in records))
    os.utime(path, (mtime, mtime))
    return str(path)


TURN = {'type': 'system', 'subtype': 'turn_duration', 'timestamp': '2026-12-07T07:21:41.385Z'}
OPENER = said('user', 'Opener: the pass (`steer`), off the drain.', stamp='2026-12-07T06:11:57.000Z')
WORK = said('assistant', 'Waiting on the acts.', stamp='2026-12-07T07:14:28.000Z')
STOPPED = [OPENER, WORK, error(), TURN]


def row(name='steer', tempo='idle', state='idle', ref='f36321f8', started='2026-12-07T06:11:57Z'):
    return {'job': {'tempo': tempo},
            'session': {'id': ref, 'name': name, 'state': state, 'pid': 50366, 'sessionId': f'{ref}-session',
                        'cwd': '/tree', 'startedAt': started}}


class TheReading(unittest.TestCase):
    def test_a_conversation_that_ends_on_the_harness_s_api_error_is_stalled(self):
        self.assertEqual(watch.stalled(STOPPED), (ERROR, AT))

    def test_a_request_on_its_way_after_the_error_is_not(self):
        notified = said('user', '<task-notification>done</task-notification>', stamp='2026-12-07T07:20:12.900Z')
        self.assertIsNone(watch.stalled([OPENER, WORK, error('2026-12-07T07:20:12.752Z'), TURN, notified]))

    def test_an_answer_after_the_error_is_not(self):
        self.assertIsNone(watch.stalled(STOPPED + [said('assistant', 'Picking it back up.')]))

    def test_the_assistant_s_own_words_about_an_error_are_not(self):
        self.assertIsNone(watch.stalled([OPENER, said('assistant', ERROR)]))

    def test_a_limit_s_message_is_no_api_error(self):
        limit = said('assistant', "You've hit your limit · resets 6am", model='<synthetic>')
        self.assertIsNone(watch.stalled([OPENER, WORK, limit, TURN]))

    def test_a_subagent_s_error_is_not_the_row_s(self):
        side = dict(error(), isSidechain=True)
        self.assertIsNone(watch.stalled([OPENER, WORK, side]))
        self.assertEqual(watch.stalled([OPENER, error(), said('assistant', 'x', side=True)]), (ERROR, AT))

    def test_the_tail_of_a_file_is_read_whole_lines(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = os.path.join(tmp, 't.jsonl')
            with open(path, 'w') as f:
                f.write('\n'.join(json.dumps(r) for r in [OPENER] * 50 + STOPPED) + '\nnot json\n')
            self.assertEqual(len(watch.tail_records(path)), 54)
            cut = watch.tail_records(path, limit=2000)
            self.assertLess(len(cut), 54)
            self.assertEqual(watch.stalled(cut), (ERROR, AT))

    def test_the_opener_is_the_first_thing_said_to_it_not_the_harness_s(self):
        caveat = said('user', '<local-command-caveat>The command below…</local-command-caveat>')
        self.assertEqual(watch.opener_of([caveat, OPENER, WORK]), 'Opener: the pass (`steer`), off the drain.')


class TheTranscript(unittest.TestCase):
    """The false wake of 2026-12-07 at 12:12:39 −05:00 (DECISIONS 179 §2):
    the row f36321f8 stopped on a 529 at 02:21, a person cleared it at
    10:22 and it worked on in a second file to 12:11, and once it was
    stopped the roster named its first session again."""
    FIRST, SECOND = 'f36321f8-186f-4e16-9458-b0113ab88d45', '5990d139-04f1-4237-8d85-ff1dfbeb7bff'

    def files(self, tmp):
        well = Path(tmp) / '-tree'
        well.mkdir()
        first = write(well / f'{self.FIRST}.jsonl', [OPENER, of_row(WORK, self.FIRST), of_row(error(), self.FIRST), TURN],
                      AT + 10800)
        second = write(well / f'{self.SECOND}.jsonl',
                       [said('user', 'pick back up'), of_row(WORK, self.FIRST), TURN], AT + 17400)
        other = 'aa96f038-0000-4000-8000-000000000000'
        write(well / f'{other}.jsonl', [OPENER, of_row(WORK, other)], AT + 17500)
        return first, second

    def test_the_transcript_is_the_row_s_newest_session_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            first, second = self.files(tmp)
            self.assertEqual(watch.transcript_of(self.FIRST, projects=tmp), second,
                             'the roster names the first session once the row is stopped')
            self.assertEqual(watch.transcript_of(self.SECOND, projects=tmp), second)
            self.assertIsNone(watch.transcript_of('0000', projects=tmp))
            self.assertIsNone(watch.transcript_of(None, projects=tmp))

    def test_a_file_of_another_row_written_later_is_not_its(self):
        with tempfile.TemporaryDirectory() as tmp:
            first, second = self.files(tmp)
            os.remove(second)
            self.assertEqual(watch.transcript_of(self.FIRST, projects=tmp), first)

    def test_the_row_that_worked_on_in_a_second_file_is_not_stalled(self):
        with tempfile.TemporaryDirectory() as tmp:
            first, second = self.files(tmp)
            host = watch.Host()
            host.row = lambda ref: row()
            host.transcript = lambda the_row: watch.transcript_of(self.FIRST, projects=tmp)
            host.running = lambda the_row: []
            host.successors = lambda the_row: []
            host.now = lambda: AT + 17400 + 6630
            act, why, facts = watch.poll(host, 'f36321f8')
            self.assertEqual((act, why), ('wait', 'its conversation does not end on an API error'))
            self.assertEqual(facts['transcript'], second)
            # The reading the watcher made that day: the first file alone.
            self.assertEqual(watch.verdict(row(), *host.read(first), AT + 17400 + 6630, [])[0], 'wake')


class TheVerdict(unittest.TestCase):
    def verdict(self, the_row=None, records=STOPPED, after=700, running=(), **kw):
        return watch.verdict(row() if the_row is None else the_row, records, AT, AT + after, list(running), **kw)[0]

    def test_it_wakes_a_driver_row_quiet_past_the_line_with_nothing_running(self):
        self.assertEqual(self.verdict(), 'wake')
        self.assertEqual(self.verdict(the_row=row('commander')), 'wake')

    def test_it_waits_inside_the_quiet(self):
        self.assertEqual(self.verdict(after=599), 'wait')
        self.assertEqual(self.verdict(after=700, quiet=1200), 'wait')

    def test_a_file_written_since_the_error_is_not_quiet(self):
        self.assertEqual(watch.verdict(row(), STOPPED, AT + 650, AT + 700, [])[0], 'wait')

    def test_it_waits_on_a_turn_that_is_running(self):
        self.assertEqual(self.verdict(the_row=row(tempo='active')), 'wait')

    def test_it_waits_while_a_command_runs_under_the_row(self):
        act, why = watch.verdict(row(), STOPPED, AT, AT + 700, [(7, 'zsh -c gate')])
        self.assertEqual(act, 'wait')
        self.assertIn('1 command(s)', why)

    def test_it_waits_on_a_conversation_that_ends_any_other_way(self):
        self.assertEqual(self.verdict(records=[OPENER, WORK]), 'wait')
        self.assertEqual(self.verdict(records=None), 'wait')

    def test_it_wakes_no_row_while_a_later_driver_row_holds_the_tree(self):
        act, why = watch.verdict(row(), STOPPED, AT, AT + 700, [], successors=['commander aa96f038 (working)'])
        self.assertEqual(act, 'wait')
        self.assertIn('commander aa96f038', why)

    def test_a_successor_is_a_driver_row_of_its_tree_started_after_it(self):
        mine = row()
        later = row('commander', state='working', ref='aa96f038', started='2026-12-07T17:11:40Z')
        earlier = row('commander', ref='fe1ffb09', started='2026-12-07T01:00:00Z')
        lane = row('att-5104', ref='0a0a0a0a', started='2026-12-07T18:00:00Z')
        stopped = row('commander', state='stopped', ref='0b0b0b0b', started='2026-12-07T18:00:00Z')
        elsewhere = row('commander', ref='0c0c0c0c', started='2026-12-07T18:00:00Z')
        elsewhere['session']['cwd'] = '/another'
        rows = [mine, later, earlier, lane, stopped, elsewhere]
        self.assertEqual(watch.successors(mine, rows), ['commander aa96f038 (working)'])
        # The row a fresh one is spawned over is no successor of the fresh one.
        self.assertEqual(watch.successors(later, rows), [])
        undated = row('commander', ref='0d0d0d0d', started=None)
        self.assertEqual(watch.successors(mine, [mine, undated]), ['commander 0d0d0d0d (idle)'])

    def test_the_watch_is_over_when_the_row_is_gone_stopped_or_no_driver(self):
        self.assertEqual(watch.verdict(None, STOPPED, AT, AT + 700, [])[0], 'gone')
        self.assertEqual(self.verdict(the_row=row(state='stopped')), 'gone')
        self.assertEqual(self.verdict(the_row=row('att-5104')), 'gone')


class FakeHost:
    """Rows by ref, each a list of `(row, records)` served one poll at a
    time, the last one repeating; a ref with no list is off the roster."""

    def __init__(self, scripts, held=False, reap_code=0, after=()):
        self.scripts = {ref: list(polls) for ref, polls in scripts.items()}
        self.clock = AT + 700
        self.is_held, self.reap_code, self.after = held, reap_code, list(after)
        self.reaped, self.spawned, self.lines, self.followed, self.slept, self.left = [], [], [], [], 0, []

    def now(self):
        return self.clock

    def sleep(self, seconds):
        self.clock += seconds
        self.slept += 1
        if self.slept > 60:
            raise AssertionError('the loop does not end')

    def held(self):
        return self.is_held

    def _step(self, ref):
        polls = self.scripts.get(ref)
        if not polls:
            return None, None
        return polls[0] if len(polls) == 1 else polls.pop(0)

    def row(self, ref):
        self.current = self._step(ref)
        return self.current[0]

    def transcript(self, the_row):
        return f"/projects/{the_row['session']['sessionId']}.jsonl"

    def read(self, path):
        return self.current[1], AT

    def opener(self, path):
        return 'Opener: the pass.'

    def running(self, the_row):
        return []

    def reap(self, ref):
        self.reaped.append(ref)
        self.scripts.pop(ref, None)
        return self.reap_code

    def spawn(self, name, cwd, prompt):
        new = f'fresh{len(self.spawned) + 1}'
        self.spawned.append((name, cwd, prompt, new))
        return new

    def successors(self, the_row):
        return self.after

    def follow(self, ref):
        self.followed.append(ref)

    def leave(self, ref):
        self.left.append(ref)

    def log(self, line):
        self.lines.append(line)


class TheLoop(unittest.TestCase):
    def test_a_stalled_row_is_stopped_and_spawned_fresh_and_the_fresh_one_is_followed(self):
        host = FakeHost({'f36321f8': [(row(), [OPENER, WORK]), (row(), STOPPED)],
                         'fresh1': [(row(ref='fresh1'), [OPENER, WORK]), (None, None)]})
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual(host.reaped, ['f36321f8'])
        (name, cwd, prompt, new), = host.spawned
        self.assertEqual((name, cwd, new), ('steer', '/tree', 'fresh1'))
        self.assertIn('driver_watch.py notes /projects/f36321f8-session.jsonl', prompt)
        self.assertIn('API Error: 529 Overloaded', prompt)
        self.assertIn('Opener: the pass.', prompt)
        self.assertIn('not to be reloaded', prompt)
        self.assertNotIn('handover.py reap', prompt, 'the watcher stopped the old row; the fresh one reaps nothing')
        self.assertEqual(host.followed, ['fresh1'])
        self.assertEqual(host.left, ['f36321f8'], 'a reap of the old ref must not find this watcher under it')

    def test_a_stalled_row_under_a_successor_is_left_alone(self):
        host = FakeHost({'f36321f8': [(row(), STOPPED), (row(), STOPPED), (None, None)]},
                        after=['commander aa96f038 (working)'])
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual((host.reaped, host.spawned), ([], []))

    def test_a_row_just_spawned_and_not_yet_on_the_roster_is_waited_for(self):
        late = FakeHost({'new1': [(None, None), (None, None), (row(ref='new1'), [OPENER, WORK]), (None, None)]})
        self.assertEqual(watch.watch(late, 'new1'), 0)
        self.assertEqual(late.slept, 3, 'two misses, one sight, and gone on the fourth poll')
        never = FakeHost({})
        self.assertEqual(watch.watch(never, 'new2'), 0)
        self.assertEqual(never.slept, watch.GRACE_POLLS)

    def test_a_row_that_hands_over_ends_the_watch_and_nothing_is_spawned(self):
        host = FakeHost({'f36321f8': [(row(), [OPENER, WORK]), (None, None)]})
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual((host.reaped, host.spawned), ([], []))

    def test_fresh_rows_that_each_stop_the_same_way_are_spawned_a_bounded_number_of_times(self):
        stalls = {'f36321f8': [(row(), STOPPED)]}
        stalls.update({f'fresh{k}': [(row(ref=f'fresh{k}'), STOPPED)] for k in range(1, 9)})
        host = FakeHost(stalls)
        self.assertEqual(watch.watch(host, 'f36321f8', max_wakes=3), 1)
        self.assertEqual(len(host.spawned), 3)
        self.assertEqual(host.reaped, ['f36321f8', 'fresh1', 'fresh2'])

    def test_each_wake_waits_twice_the_quiet_of_the_one_before(self):
        host = FakeHost({'f36321f8': [(row(), STOPPED)], 'fresh1': [(row(ref='fresh1'), STOPPED)],
                         'fresh2': [(None, None)]})
        watch.watch(host, 'f36321f8', poll_s=100, quiet=600)
        # The first wake at 700 s of quiet; the second not before 1,200.
        self.assertEqual(len(host.spawned), 2)
        second = [line for line in host.lines if 'wake 2 of' in line]
        self.assertEqual(len(second), 1)
        waits = [line for line in host.lines if line.startswith('fresh1: wait')]
        self.assertTrue(any('under 1200 s' in line for line in waits), host.lines)

    def test_the_switch_holds_it_still(self):
        host = FakeHost({'f36321f8': [(row(), STOPPED)]}, held=True)
        with self.assertRaises(AssertionError):
            watch.watch(host, 'f36321f8')
        self.assertEqual((host.reaped, host.spawned), ([], []))

    def test_a_reap_that_fails_spawns_nothing(self):
        host = FakeHost({'f36321f8': [(row(), STOPPED)]}, reap_code=1)
        self.assertEqual(watch.watch(host, 'f36321f8'), 1)
        self.assertEqual(host.spawned, [])


class TheHandover(unittest.TestCase):
    def test_a_handover_starts_a_watcher_on_the_row_it_spawned(self):
        argv = handover.watch_argv('abc12345')
        self.assertEqual(argv[1:], [str(ROOT / 'tools/driver_watch.py'), 'start', 'abc12345'])
        body = inspect.getsource(handover.hand_to)
        self.assertLess(body.index('spawn_argv('), body.index("watch_argv(answer['ref'])"))

    def test_a_reap_stops_the_watcher_on_the_row_before_the_row(self):
        calls = []
        real = handover.run
        handover.run = lambda argv, stdin=None: calls.append(argv) or type(
            'Out', (), {'returncode': 0, 'stdout': '[]', 'stderr': ''})()
        try:
            self.assertEqual(handover.reap('abc12345'), 0)
        finally:
            handover.run = real
        self.assertEqual(calls[0][1:], [str(ROOT / 'tools/driver_watch.py'), 'stop', 'abc12345'],
                         'a row off the roster may still have a watcher: f36321f8 had')
        self.assertEqual(calls[1][:2], ['ccc', 'list'])

    def test_a_stop_ends_the_watcher_on_a_row_and_never_the_one_that_calls_it(self):
        with tempfile.TemporaryDirectory() as tmp:
            real, watch.STATE = watch.STATE, tmp
            try:
                Path(watch.pid_file('abc12345')).write_text('700')
                table = {900: (800, 'python3 driver_watch.py stop abc12345'), 800: (700, 'python3 handover'),
                         700: (1, 'python3 driver_watch.py run abc12345'), 600: (1, 'zsh')}
                killed = []
                kill = lambda pid, sig: killed.append(pid)  # noqa: E731
                # The watcher reaps its own row to spawn it fresh: the stop is its grandchild.
                said_own = watch.stop('abc12345', held=lambda ref: 700, table=table, me=900, kill=kill)
                self.assertEqual(killed, [])
                self.assertIn('left', said_own)
                self.assertTrue(os.path.exists(watch.pid_file('abc12345')))
                # A new row reaps the one that handed over.
                said_other = watch.stop('abc12345', held=lambda ref: 700, table=table, me=600, kill=kill)
                self.assertEqual(killed, [700])
                self.assertIn('stopped', said_other)
                self.assertFalse(os.path.exists(watch.pid_file('abc12345')))
                self.assertIn('no watcher', watch.stop('abc12345', held=lambda ref: None, table=table, me=600, kill=kill))
                self.assertEqual(killed, [700])
            finally:
                watch.STATE = real

    def test_a_watcher_that_moves_on_leaves_the_old_row_s_pid_file(self):
        with tempfile.TemporaryDirectory() as tmp:
            real, watch.STATE = watch.STATE, tmp
            try:
                host = watch.Host()
                host.follow('old00001')
                host.follow('new00001')
                host.leave('old00001')
                self.assertFalse(os.path.exists(watch.pid_file('old00001')))
                self.assertEqual(Path(watch.pid_file('new00001')).read_text(), str(os.getpid()))
                Path(watch.pid_file('else0001')).write_text('1')
                host.leave('else0001')
                self.assertTrue(os.path.exists(watch.pid_file('else0001')), 'another watcher\'s file is not its to remove')
            finally:
                watch.STATE = real

    def test_the_spawn_is_the_handover_s_own_and_never_a_duplicate(self):
        calls = []
        real = handover.run
        handover.run = lambda argv, stdin=None: calls.append((argv, stdin)) or type(
            'Out', (), {'returncode': 0, 'stdout': '{"ref": "new1"}', 'stderr': ''})()
        try:
            self.assertEqual(watch.Host().spawn('commander', '/tree', 'resume'), 'new1')
        finally:
            handover.run = real
        (argv, stdin), = calls
        self.assertEqual(argv, handover.spawn_argv('commander', '/tree'))
        self.assertNotIn('--allow-duplicate', argv)
        self.assertEqual(stdin, 'resume')


if __name__ == '__main__':
    unittest.main()
