"""A driver row that stopped on an API error is replaced by a fresh one, and only then.

`tools/driver_watch.py` (DECISIONS 178 §9). The shapes are the transcript's
own on 2026-12-07 at 02:21 −05:00: the harness writes an API error as the
assistant's message under the model `<synthetic>`, a `turn_duration` system
record follows it, and a task's notification between two such errors is a
user's record with a request on its way.
"""
import contextlib
import importlib.util
import inspect
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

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

EXPIRED = 'Login expired · Run /login to sign in again, or re-authenticate your Anthropic profile'


def said(kind, text, model='claude-fable-5-2', stamp='2026-12-07T07:21:41.349Z', side=False):
    message = {'role': kind, 'content': [{'type': 'text', 'text': text}]}
    if kind == 'assistant':
        message['model'] = model
    return {'type': kind, 'isSidechain': side, 'timestamp': stamp, 'message': message}


def error(stamp='2026-12-07T07:21:41.349Z'):
    return said('assistant', ERROR, model='<synthetic>', stamp=stamp)


def expired(stamp='2026-12-07T07:21:41.349Z'):
    """The harness's words on 2026-12-24 at 05:15:57 −05:00, on e8e380a1."""
    return said('assistant', EXPIRED, model='<synthetic>', stamp=stamp)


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
LOGGED_OUT = [OPENER, WORK, expired(), TURN]
# What a person's `/login` writes: a caveat, the command, and its output.
RENEWED = said('user', '<local-command-stdout>Login successful. Remote Control disconnected.</local-command-stdout>',
               stamp='2026-12-07T16:03:53.137Z')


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
            host.processes = lambda: {}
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
        self.standing, self.notices = None, []
        self.table, self.wrote = {}, AT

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

    def processes(self):
        return self.table

    def touched(self, path):
        return self.wrote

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

    def marker(self):
        return self.standing

    def mark(self, at, ref):
        self.standing = (at, ref)

    def unmark(self):
        self.standing = None

    def notify(self, message):
        self.notices.append(message)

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


HOUR = 3600
# Builder T's call of 2026-12-25 as `ps` prints it, the harness's words cut.
WAITING = 'until ! pgrep -f "tools/pass_acts.sh" >/dev/null; do sleep 15; done; echo clear'
WRAPPED = ("/bin/zsh -c source /Users/u/.claude/shell-snapshots/snapshot-zsh-a.sh 2>/dev/null || true && \\builtin setopt "
           f"NO_EXTENDED_GLOB 2>/dev/null || true && eval '{WAITING}' < /dev/null && pwd -P >| /tmp/claude-6868-cwd")
AWAITING = [OPENER, WORK, TURN]
ROW_PID = 50366


def under(age, *beneath, pid=700, command=WRAPPED):
    """The table of a row with one shell `age` seconds old, and beneath it
    a chain of commands, each the child of the one before."""
    table = {ROW_PID: (1, 90000, 'claude bg-spare'), ROW_PID + 1: (ROW_PID, 90000, 'bun /x/server.ts'),
             pid: (ROW_PID, age, command)}
    for k, child in enumerate(beneath, 1):
        table[pid + k] = (pid + k - 1, 3, child)
    return table


class TheStandingWait(unittest.TestCase):
    """2026-12-25, 18:59 to 2026-12-27, 10:35 −05:00: the pass's turn had
    ended cleanly on two builders, each in a loop on a name that matched the
    other's shell, and no watcher looked."""

    def poll(self, table, the_row=None, records=AWAITING, wrote=AT, after=()):
        host = FakeHost({'f36321f8': [(the_row or row(), records)]}, after=after)
        host.table, host.wrote = table, wrote
        return watch.poll(host, 'f36321f8')[:2]

    def test_a_wait_of_four_hours_with_nothing_beneath_it_wakes_the_row(self):
        act, why = self.poll(under(4 * HOUR, 'sleep 15'))
        self.assertEqual((act, why), ('wake', f'a wait under it has stood {4 * HOUR} s with nothing running beneath '
                                              f'it: pid 700 {WAITING}'))

    def test_waiters_of_every_kind_beneath_it_are_no_work(self):
        for beneath in ((), ('/bin/zsh -c until x', '/usr/bin/pgrep -f x'), ('tail -f log',), ('-zsh', '(sleep)'),
                        ('ugrep -G done',), ('bash wait.sh', 'cat log'), ('wc -l',), ('[ -f x ]',), ('test -f x',)):
            self.assertEqual(self.poll(under(4 * HOUR, *beneath))[0], 'wake', beneath)

    def test_one_of_two_hours_waits_and_says_how_long(self):
        for age in (2 * HOUR, watch.STALL_S - 1):
            act, why = self.poll(under(age, 'sleep 15'))
            self.assertEqual(act, 'wait')
            self.assertIn(f'pid 700 has stood {age} s', why)
            self.assertIn(WAITING, why)
        self.assertEqual(self.poll(under(watch.STALL_S, 'sleep 15'))[0], 'wake')

    def test_work_beneath_it_is_no_wait(self):
        for beneath in (('cargo test --release',), ('zsh tools/check.sh', '/opt/bin/python3 budget.py', 'sleep 5'),
                        ('rustc --crate-name sim',), ('/x/target/release/deps/rondata-1a',), ('wineloader x.exe',)):
            act, why = self.poll(under(4 * HOUR, *beneath))
            self.assertEqual((act, why), ('wait', 'its conversation does not end on an API error'), beneath)

    def test_work_under_another_shell_of_the_row_holds_it(self):
        # A stop would kill it, and its end re-invokes the row.
        table = {**under(4 * HOUR, 'sleep 15'), 800: (ROW_PID, 60, '/bin/zsh -c x'), 801: (800, 60, 'cargo test')}
        act, why = self.poll(table)
        self.assertEqual(act, 'wait')
        self.assertIn('1 other command(s)', why)
        # One more wait beside it is no work, and the older of the two is named.
        table[801] = (800, 3, 'sleep 5')
        act, why = self.poll(table)
        self.assertEqual(act, 'wake')
        self.assertIn('pid 700', why)

    def test_a_turn_that_runs_and_a_row_a_successor_follows_are_left(self):
        table = under(4 * HOUR, 'sleep 15')
        self.assertEqual(self.poll(table, the_row=row(tempo='active')), ('wait', 'its turn is running'))
        self.assertEqual(self.poll(table, after=['commander aa96f038 (working)'])[0], 'wait')
        self.assertEqual(self.poll(table, records=LOGGED_OUT)[0], 'expired')

    def test_a_subagent_still_writing_holds_it(self):
        # A subagent's shells stand under the row and its turns do not show.
        act, why = self.poll(under(4 * HOUR, 'sleep 15'), wrote=AT + 700 - watch.QUIET_S + 1)
        self.assertEqual(act, 'wait')
        self.assertIn('wrote', why)

    def test_the_harness_s_own_children_and_another_row_s_are_not_its(self):
        git = under(90000, 'sleep 1', command='/bin/sh -c git fsmonitor--daemon run')
        self.assertEqual(self.poll(git), ('wait', 'its conversation does not end on an API error'))
        other = under(4 * HOUR, 'sleep 15')
        other[700] = (32474, 4 * HOUR, WRAPPED)
        self.assertEqual(self.poll(other), ('wait', 'its conversation does not end on an API error'))

    def test_a_row_that_ended_on_an_error_over_a_dead_wait_is_woken_too(self):
        host = FakeHost({'f36321f8': [(row(), STOPPED)]})
        host.running = lambda the_row: [(700, WRAPPED)]
        host.table = under(2 * HOUR, 'sleep 15')
        self.assertEqual(watch.poll(host, 'f36321f8')[0], 'wait')
        host.table = under(4 * HOUR, 'sleep 15')
        self.assertEqual(watch.poll(host, 'f36321f8')[0], 'wake')

    def test_the_fresh_row_is_told_which_wait_stood_and_reads_no_old_conversation(self):
        host = FakeHost({'f36321f8': [(row(), AWAITING)], 'fresh1': [(row(ref='fresh1'), AWAITING), (None, None)]})
        host.table = under(4 * HOUR, 'sleep 15')
        reap = host.reap
        host.reap = lambda ref: host.table.clear() or reap(ref)
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual(host.reaped, ['f36321f8'])
        (name, cwd, prompt, _), = host.spawned
        self.assertEqual((name, cwd), ('steer', '/tree'))
        for word in ('pid 700', f'{4 * HOUR} s', WAITING, 'driver_watch.py notes /projects/f36321f8-session.jsonl',
                     'not to be reloaded', 'git status --short', 'Opener: the pass.'):
            self.assertIn(word, prompt)
        self.assertNotIn('API Error', prompt)
        self.assertIn(f'f36321f8: wake: a wait under it has stood {4 * HOUR} s with nothing running beneath it: '
                      f'pid 700 {WAITING}', host.lines)
        self.assertEqual(host.followed, ['fresh1'])

    def test_it_counts_against_the_same_bound_and_the_same_switch(self):
        rows = {'f36321f8': [(row(), AWAITING)]}
        rows.update({f'fresh{k}': [(row(ref=f'fresh{k}'), AWAITING)] for k in range(1, 9)})
        host = FakeHost(rows)
        host.table = under(4 * HOUR, 'sleep 15')
        host.wrote = 0
        self.assertEqual(watch.watch(host, 'f36321f8'), 1)
        self.assertEqual(len(host.spawned), watch.MAX_WAKES)
        still = FakeHost({'f36321f8': [(row(), AWAITING)]}, held=True)
        still.table = under(4 * HOUR, 'sleep 15')
        with self.assertRaises(AssertionError):
            watch.watch(still, 'f36321f8')
        self.assertEqual((still.reaped, still.spawned), ([], []))

    def test_a_wait_that_begins_is_logged_once_not_at_every_poll(self):
        host = FakeHost({'f36321f8': [(row(), AWAITING)] * 5 + [(None, None)]})
        host.processes = lambda: under(int(host.clock - AT), 'sleep 15')
        watch.watch(host, 'f36321f8')
        self.assertEqual(len([line for line in host.lines if 'has stood' in line]), 1, host.lines)

    def test_a_long_command_is_cut_and_one_in_no_harness_s_words_is_whole(self):
        long = WRAPPED.replace(WAITING, 'until ' + 'x' * 500)
        self.assertTrue(self.poll(under(4 * HOUR, command=long))[1].endswith('pid 700 until ' + 'x' * 194))
        self.assertEqual(watch.words_of('zsh -c sleep 5'), 'zsh -c sleep 5')
        self.assertEqual(watch.words_of("x && eval 'echo '\"'\"'a'\"'\"'\\012date' < /dev/null && pwd"), "echo 'a' date")

    def test_check_prints_the_oldest_wait_and_its_age_whatever_the_turn(self):
        for tempo in ('idle', 'active'):
            for table, line in ((under(2 * HOUR, 'sleep 15'), f'oldest wait under it: pid 700, {2 * HOUR} s: {WAITING}'),
                                ({}, 'no wait stands under it')):
                host = FakeHost({'f36321f8': [(row(tempo=tempo), AWAITING)]})
                host.table = table
                out = io.StringIO()
                with patch.object(watch, 'Host', lambda: host), contextlib.redirect_stdout(out):
                    self.assertEqual(watch.main(['check', 'f36321f8']), 0)
                self.assertIn(line, out.getvalue())
                self.assertEqual((host.reaped, host.spawned), ([], []))

    def test_the_real_host_reads_the_table_and_the_subagents_files(self):
        self.assertEqual([watch.elapsed_s(t) for t in ('00:07', '07:40', '01:00:00', '01-18:46:24', '?')],
                         [7, 460, 3600, 153984, 0])
        real = handover.run
        handover.run = lambda argv, stdin=None: type('Out', (), {
            'stdout': '  700 50366 01-00:00:01 /bin/zsh -c until  x\n  701   700       00:03 sleep 15\n junk\n'})()
        try:
            self.assertEqual(watch.Host().processes(),
                             {700: (50366, 86401, '/bin/zsh -c until  x'), 701: (700, 3, 'sleep 15')})
        finally:
            handover.run = real
        with tempfile.TemporaryDirectory() as tmp:
            path = write(Path(tmp) / 's.jsonl', AWAITING, AT)
            self.assertEqual(watch.Host().touched(path), AT)
            (Path(tmp) / 's/subagents').mkdir(parents=True)
            write(Path(tmp) / 's/subagents/agent-a.jsonl', AWAITING, AT + 50)
            self.assertEqual(watch.Host().touched(path), AT + 50)


class TheExpiredLogin(unittest.TestCase):
    """2026-12-24, 05:15 to 14:04 −05:00: the login expired under every row
    and nobody was told. A fresh row meets the same login, so none is
    spawned; the user is told, once."""

    def test_it_is_a_class_of_its_own_and_wakes_nothing(self):
        self.assertIsNone(watch.stalled(LOGGED_OUT))
        self.assertEqual(watch.expired(LOGGED_OUT), (EXPIRED, AT))
        self.assertIsNone(watch.expired(STOPPED))
        self.assertIsNone(watch.expired([OPENER, said('assistant', EXPIRED)]), 'the model\'s own words')
        self.assertIsNone(watch.expired([OPENER, dict(expired(), isSidechain=True)]))
        act, why = watch.verdict(row(), LOGGED_OUT, AT, AT + 90000, [])
        self.assertEqual(act, 'expired')
        self.assertIn(EXPIRED, why)
        self.assertEqual(watch.verdict(row(), STOPPED, AT, AT + 700, [])[0], 'wake')

    def test_a_task_s_notification_after_it_ends_nothing_and_a_login_or_an_answer_does(self):
        notified = said('user', '<task-notification>done</task-notification>', stamp='2026-12-07T07:28:02.172Z')
        self.assertEqual(watch.expired(LOGGED_OUT + [notified]), (EXPIRED, AT))
        self.assertIsNone(watch.expired(LOGGED_OUT + [RENEWED]))
        self.assertIsNone(watch.expired(LOGGED_OUT + [notified, said('assistant', 'On it.')]))

    def test_it_is_told_once_across_polls_and_again_only_after_the_login_worked(self):
        again = LOGGED_OUT + [said('user', 'a task ended', stamp='2026-12-07T07:28:02.172Z'),
                              expired('2026-12-07T07:28:02.222Z')]
        moved = again + [RENEWED, said('assistant', 'Carrying on.', stamp='2026-12-07T16:05:57.000Z')]
        second = moved + [expired('2026-12-08T07:00:00.000Z')]
        host = FakeHost({'f36321f8': [(row(), LOGGED_OUT), (row(), LOGGED_OUT), (row(tempo='active'), again),
                                      (row(), again), (None, None)]})
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual((host.reaped, host.spawned), ([], []))
        self.assertEqual(len(host.notices), 1)
        self.assertIn('f36321f8', host.notices[0])
        self.assertEqual(host.standing, (AT, 'f36321f8'))
        self.assertEqual(len([line for line in host.lines if 'the user is told' in line]), 1)

        # The next watcher finds the marker standing and does not repeat it.
        late = FakeHost({'f36321f8': [(row(), again), (row(), moved), (None, None)]})
        late.standing = host.standing
        watch.watch(late, 'f36321f8')
        self.assertEqual((late.notices, late.standing), ([], None))

        # A marker nobody lifted does not swallow the next expiry.
        stale = FakeHost({'f36321f8': [(row(), second), (None, None)]})
        stale.standing = host.standing
        watch.watch(stale, 'f36321f8')
        self.assertEqual(len(stale.notices), 1)
        self.assertGreater(stale.standing[0], AT)

    def test_a_marker_that_cannot_be_written_does_not_repeat_the_notice(self):
        host = FakeHost({'f36321f8': [(row(), LOGGED_OUT)] * 3 + [(None, None)]})

        def full(at, ref):
            raise OSError('No space left on device')
        host.mark = full
        self.assertEqual(watch.watch(host, 'f36321f8'), 0)
        self.assertEqual(len(host.notices), 1)
        self.assertTrue(any('No space left' in line for line in host.lines))

    def test_check_says_so_and_tells_nobody(self):
        host = FakeHost({'f36321f8': [(row(), LOGGED_OUT)]})
        out = io.StringIO()
        with patch.object(watch, 'Host', lambda: host), contextlib.redirect_stdout(out):
            self.assertEqual(watch.main(['check', 'f36321f8']), 0)
        self.assertIn('f36321f8: expired: ', out.getvalue())
        self.assertIn(EXPIRED, out.getvalue())
        self.assertEqual((host.notices, host.standing), ([], None))


class TheNotice(unittest.TestCase):
    """The real `Host`, its files in a directory of the test's and
    `osascript` never run."""

    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.d = Path(tmp.name)
        for name, value in (('MARKER', str(self.d / 'login-expired')), ('HOOK', str(self.d / 'notify-cmd')),
                            ('STATE', str(self.d / 'watch'))):
            patcher = patch.object(watch, name, value)
            patcher.start()
            self.addCleanup(patcher.stop)
        self.host, self.lines, self.ran = watch.Host(), [], []
        self.host.log = self.lines.append
        real = subprocess.run

        def run(argv, **kw):
            self.ran.append((argv, kw))
            return subprocess.CompletedProcess(argv, 0) if argv[0] == 'osascript' else real(argv, **kw)
        patcher = patch.object(watch.subprocess, 'run', run)
        patcher.start()
        self.addCleanup(patcher.stop)

    def test_the_marker_holds_the_time_and_the_row_and_status_reads_it(self):
        def status():
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(watch.main(['status']), 0)
            return out.getvalue()
        self.assertEqual((self.host.marker(), status()), (None, ''))
        self.host.mark(AT, 'f36321f8')
        self.assertEqual(self.host.marker(), (AT, 'f36321f8'))
        self.assertIn('f36321f8', status())
        self.assertIn('login expired', status())
        self.host.unmark()
        self.host.unmark()
        self.assertEqual((self.host.marker(), status()), (None, ''))
        Path(watch.MARKER).write_text('garbage')
        self.assertIsNone(self.host.marker())

    def test_with_no_hook_only_the_local_notification_is_posted_and_nothing_is_logged(self):
        self.host.notify('say "it" & more')
        (argv, kw), = self.ran
        self.assertEqual((argv[0], argv[-1]), ('osascript', 'say "it" & more'))
        self.assertNotIn('say', ' '.join(argv[1:-1]), 'the message is an argument, never script text')
        self.assertTrue(kw['timeout'])
        self.assertEqual(self.lines, [])

    def test_the_hook_is_given_the_message_as_its_last_argument_unread_by_a_shell(self):
        out = self.d / 'told'
        code = 'import sys; open(sys.argv[1], "w").write(repr(sys.argv[2:]))'
        Path(watch.HOOK).write_text(f"{sys.executable} -c '{code}' {out}\n")
        self.host.notify('a $(touch x); "b"')
        self.assertEqual(out.read_text(), repr(['a $(touch x); "b"']))
        self.assertEqual(self.lines, [])

    def test_a_hook_that_fails_hangs_or_cannot_be_read_is_logged_and_never_raised(self):
        for hook, said_of_it in (('/usr/bin/false', 'exited 1'), ('/no/such/command', 'No such file'),
                                 ("an 'unclosed quote", 'quotation'), ('/bin/sh -c "sleep 20"', 'timed out')):
            Path(watch.HOOK).write_text(hook + '\n')
            del self.lines[:]
            with patch.object(watch, 'NOTIFY_S', 0.3 if 'sleep' in hook else 20):
                self.host.notify('m')
            self.assertEqual(len(self.lines), 1, hook)
            self.assertIn(said_of_it, self.lines[0])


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
