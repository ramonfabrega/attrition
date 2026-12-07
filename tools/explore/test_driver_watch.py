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


TURN = {'type': 'system', 'subtype': 'turn_duration', 'timestamp': '2026-12-07T07:21:41.385Z'}
OPENER = said('user', 'Opener: the pass (`steer`), off the drain.', stamp='2026-12-07T06:11:57.000Z')
WORK = said('assistant', 'Waiting on the acts.', stamp='2026-12-07T07:14:28.000Z')
STOPPED = [OPENER, WORK, error(), TURN]


def row(name='steer', tempo='idle', state='idle', ref='f36321f8'):
    return {'job': {'tempo': tempo},
            'session': {'id': ref, 'name': name, 'state': state, 'pid': 50366, 'sessionId': f'{ref}-session',
                        'cwd': '/tree'}}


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

    def test_the_watch_is_over_when_the_row_is_gone_stopped_or_no_driver(self):
        self.assertEqual(watch.verdict(None, STOPPED, AT, AT + 700, [])[0], 'gone')
        self.assertEqual(self.verdict(the_row=row(state='stopped')), 'gone')
        self.assertEqual(self.verdict(the_row=row('att-5104')), 'gone')


class FakeHost:
    """Rows by ref, each a list of `(row, records)` served one poll at a
    time, the last one repeating; a ref with no list is off the roster."""

    def __init__(self, scripts, held=False, reap_code=0):
        self.scripts = {ref: list(polls) for ref, polls in scripts.items()}
        self.clock = AT + 700
        self.is_held, self.reap_code = held, reap_code
        self.reaped, self.spawned, self.lines, self.followed, self.slept = [], [], [], [], 0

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

    def follow(self, ref):
        self.followed.append(ref)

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
