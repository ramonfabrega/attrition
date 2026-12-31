"""Authored processes only: no fixtures, no recursive release gate."""
import contextlib
import io
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import isolated_tests as runner
import resource_budget as budget
import drain_replay
import pool_replay
from explore.gate_fixtures import MockGateCase
import importlib.util
_spec = importlib.util.spec_from_file_location('release_gate', Path(__file__).resolve().parents[1] / 'release_gate.py')
gate = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(gate)


def setUpModule():
    """The runner's own tests stand processes up by hand, so none leaves a
    record: what is judged of a record is `tools/test_reads.py`'s, and that
    the runner asks is `Reads`'s here."""
    def said(binary, executable, raw, filed, tests, environ, code, apart=None, **_):
        for name in apart or ():  # As the judge does: that process's own record, here one nothing is kept on.
            apart[name] = {('unkept', 'run', 'no record', '1')}, set()
        return code, []
    judge = patch.object(runner.reads, 'judged', side_effect=said)
    judge.start()
    unittest.addModuleCleanup(judge.stop)


class Listing:
    """`discover` for a stand-in binary that is a script and lists nothing."""

    def setUp(self):
        super().setUp()
        listing = patch.object(runner, 'discover', return_value=['only'])
        listing.start()
        self.addCleanup(listing.stop)


class Reads(unittest.TestCase):
    """A binary whose reads are outside its list is red however its tests went."""

    def test_the_library_s_exit_is_the_judge_s(self):
        row = dict(name='only', success=True, exit=0, user=0, system=0, rss_bytes=1, elapsed=0, reservation_mib=1,
                   stopped_mib=None, limit_mib=1)
        with tempfile.TemporaryDirectory() as d, patch.object(runner, 'binary_stamp', return_value=(0,)), \
                patch.object(runner, 'discover', side_effect=[['only'], []]), \
                patch.object(runner, 'run_one', return_value=row), \
                patch.object(runner.reads, 'judged', return_value=(runner.reads.RED, ['undeclared read: x'])) as judged, \
                contextlib.redirect_stdout(io.StringIO()) as out:
            code = runner.isolated('fake', Path(d) / 'out', Path(d), 2, groups={})
        self.assertEqual(code, runner.reads.RED)
        self.assertEqual(judged.call_args.args[-1], 0)
        self.assertEqual(judged.call_args.kwargs, {'processes': 1, 'said_by': runner.reads.Told({'only': 'ok'}, 1, 0, 0)})
        self.assertIn('undeclared read: x', out.getvalue())

    def test_each_binary_is_given_what_its_list_names_and_skips_what_it_holds(self):
        """Item 5781 (DECISIONS 227 §3): the walk's stride and rondata's whole skip list went to
        binaries that read neither. Real processes, under the budget's own supervisor."""
        target = dict(name='x', kind=['lib'], src_path='x.rs')
        with tempfile.TemporaryDirectory() as d:
            d = Path(os.path.realpath(d))
            heard, binary, lists, out = d / 'heard', d / 'stub', d / 'lists', d / 'out'
            binary.write_text(f'#!{sys.executable}\nimport json, os, sys\n'
                              f'open({str(heard)!r}, "w").write(json.dumps([dict(os.environ), sys.argv[1:]]))\n'
                              'print("test one ... ok\\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; '
                              'finished in 0.00s")\n')
            binary.chmod(0o755)
            for made in (lists, out / 'beside', out / 'tests'):
                made.mkdir(parents=True)
            (lists / 'always.tsv').write_text('')
            (lists / 'lib-x.tsv').write_text('env\tRON_SHARE_WALKS\n')
            (lists / 'lib-rondata.tsv').write_text('env\tRON_TEST_CPU\nenv\tRON_SHARE_WALKS\nenv\tRON_WALK_STRIDE\n')
            env = {**os.environ, 'RON_SHARE_WALKS': 'on', 'RON_WALK_STRIDE': '1', 'STRAY': '1', 'TERM': 'xterm'}
            seen = {}
            with patch.object(runner.reads, 'LISTS', lists), patch.object(runner, 'discover', return_value=['one', 'two']), \
                    patch.object(runner, 'target_budget', return_value=(1, 512, 4096)), \
                    patch.dict(os.environ, env):
                said = runner.run_beside(str(binary), target, 0, out, d / 'budget', 1, ['two', 'held_elsewhere'], env,
                                         __import__('threading').Event(), time.monotonic(), runner.Beside([1], 'lane'))
                self.assertEqual(said['exit'], 0, said)
                seen['beside'] = json.loads(heard.read_text())
                runner.run_one(str(binary), 'one', 0, out, d / 'budget', 256, lambda: False)
                seen['one'] = json.loads(heard.read_text())
                runner.run_group(str(binary), 'g', ['one'], 1, out, d / 'budget', 256, lambda: False)
                seen['group'] = json.loads(heard.read_text())
        self.assertEqual(seen['beside'][1][1:], ['--exact', '--skip', 'two'])
        # Python writes the last two for itself.
        own = {*runner.reads.ENVIRONMENT, 'ATTRITION_READS_TO', 'DYLD_INSERT_LIBRARIES', 'LC_CTYPE', '__CF_USER_TEXT_ENCODING'}
        for how, asked in (('beside', {'RON_SHARE_WALKS'}), ('one', {'RON_TEST_CPU', 'RON_SHARE_WALKS', 'RON_WALK_STRIDE'}),
                           ('group', {'RON_TEST_CPU', 'RON_SHARE_WALKS', 'RON_WALK_STRIDE'})):
            self.assertLessEqual(asked, set(seen[how][0]), how)
            self.assertLessEqual(set(seen[how][0]) - own, asked, how)

    def test_a_binary_beside_it_runs_recorded_and_its_exit_is_the_judge_s(self):
        target = dict(name='sim', kind=['lib'], src_path='crates/sim/src/lib.rs')
        ran = []

        def run(command, sink, env, cancelled, *, cwd=None):
            ran.append(command)
            sink.write('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n')
            return 0
        with tempfile.TemporaryDirectory() as d, patch.object(runner, 'binary_stamp', return_value=(0,)), \
                patch.object(runner, 'discover', return_value=['only']), \
                patch.object(runner, 'monitored_command', side_effect=run), \
                patch.object(runner.reads, 'judged', return_value=(runner.reads.RED, ['undeclared read: x'])) as judged:
            output = Path(d)
            (output / 'beside').mkdir()
            lane = runner.Beside([4, 1], 'the lane')
            self.assertEqual(lane.claim(), ('the lane', 4))
            row = runner.run_beside('fake', target, 0, output, output, 4, [], {}, runner.threading.Event(), 0.0, lane)
            # Its lease is the lane's by name, and once it has closed the lane wants the next one's seats alone.
            self.assertEqual(ran[0][ran[0].index('--pool') + 1], 'the lane')
            self.assertEqual(lane.claim(), ('the lane', 1))
            self.assertIn(f'ATTRITION_READS_TO={output}/beside/lib-sim.rows', ran[0])
        self.assertEqual((row['exit'], row['note']), (runner.reads.RED, 'undeclared read: x'))
        self.assertEqual(judged.call_args.args[0], 'lib-sim')
        self.assertEqual((row['ran'], row['left']), (1, 0))

    def test_a_binary_that_left_a_test_out_is_not_counted_as_held_to_its_list(self):
        """Item 5778, D10: a whole gate runs five of the clock's six tests here, and
        the one that plays a game in a step of its own, unrecorded."""
        said = 'test result: ok. {} passed; 0 failed; 0 ignored; 0 measured; {} filtered out; finished in 0.00s\n'
        with tempfile.TemporaryDirectory() as d:
            rows = []
            for name, ran, left in (('lib-sim', 3, 0), ('test-clock', 5, 1), ('bin-rondata', 0, 0)):
                log = Path(d) / name
                log.write_text('running\n' + said.format(ran, left))
                rows.append((name, *runner.counted(log)))
        self.assertEqual(rows, [('lib-sim', 3, 0), ('test-clock', 5, 1), ('bin-rondata', 0, 0)])
        self.assertEqual(runner.held(rows), 'Reads: 1 of 3 binaries held to their lists by all their tests; '
                         'tests left out: test-clock 1 of 6; with no test: bin-rondata')
        self.assertEqual(runner.held(rows[:1]), 'Reads: 1 of 1 binaries held to their lists by all their tests')


class GateProfile(unittest.TestCase):
    def test_reports_the_last_finisher_and_ranks_whole_processes(self):
        with tempfile.TemporaryDirectory() as d:
            directory = Path(d)
            (directory / 'rondata').mkdir()
            (directory / 'lanes.json').write_text(json.dumps({
                'library': {'start': 0, 'end': 10}, 'side': [{'name': 'sim', 'start': 8, 'end': 11}]}))
            rows = [dict(name='a', group='game:one', user=4, system=1),
                    dict(name='b', group='game:one', user=3, system=0),
                    dict(name='solo', user=5, system=1), dict(name='never ran', user=None, system=None)]
            (directory / 'rondata/measurements.jsonl').write_text(''.join(json.dumps(r)+'\n' for r in rows))
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                runner.gate_profile.report(directory)
            lines = out.getvalue().splitlines()
            self.assertIn('sim finished last at 11.0 s', lines[0])
            self.assertIn('8.0 CPU s  game:one', lines[1])
            self.assertIn('6.0 CPU s  solo', lines[2])
            self.assertIn('--sample solo', lines[3])

    def test_sample_restores_the_recorded_settings_and_refuses_a_rebuilt_binary(self):
        import hashlib
        with tempfile.TemporaryDirectory() as d:
            directory = Path(d)
            (directory / 'rondata').mkdir()
            (directory / 'Data').mkdir()
            (directory / 'Data/rules.xml').touch()
            binary = directory / 'test-binary'
            binary.write_bytes(b'authored')
            manifest = dict(binary=str(binary), resource_directory=d, install=d,
                            replay_settings={'RON_VERIFY_ORACLE': '1', 'RON_GAMELOG_DIR': d})
            row = dict(name='fixture', cpu_slots=4, reservation_mib=1024, limit_mib=2048,
                       allocator={'requested': 'auto', 'MallocLargeCache': '0'})
            (directory / 'rondata/manifest.json').write_text(json.dumps(manifest))
            (directory / 'rondata/measurements.jsonl').write_text(json.dumps(row))
            (directory / 'binary-sha256.json').write_text(json.dumps({
                str(binary): hashlib.sha256(binary.read_bytes()).hexdigest()}))
            tool = runner.gate_profile
            with patch.dict(os.environ, RON_VERIFY_PREFIX_REUSE='1', RON_GAMELOG_DIR='elsewhere',
                            RON_PACKETS_DIR='elsewhere'), patch.object(tool.subprocess, 'run') as run:
                run.return_value.returncode = 23
                self.assertEqual(tool.sample(directory, 'fixture', None, directory/'new', 2), 23)
                command, = run.call_args.args
                env = run.call_args.kwargs['env']
                self.assertEqual(command[command.index('--cpu')+1], '4')
                self.assertNotIn('--timeout', command)
                self.assertEqual((env['RON_TEST_CPU'], env['MallocLargeCache'], env['RON_VERIFY_ORACLE']), ('4', '0', '1'))
                self.assertNotIn('RON_VERIFY_PREFIX_REUSE', env)
                self.assertEqual(env['RON_GAMELOG_DIR'], d)
                self.assertNotIn('RON_PACKETS_DIR', env)
                manifest['groups'] = {'game:one': ['a', 'b']}
                row.update(name='b', group='game:one', share_walks='off', timeout_seconds=2400)
                (directory / 'rondata/manifest.json').write_text(json.dumps(manifest))
                (directory / 'rondata/measurements.jsonl').write_text(json.dumps(row))
                for selection in ('b', 'game:one'):
                    self.assertEqual(tool.sample(directory, selection, None, directory/'group', 2), 23)
                    command, = run.call_args.args
                    self.assertIn('a', command)
                    self.assertEqual(command[-2:], ['--with-test', 'b'])
                    self.assertEqual(command[command.index('--timeout')+1], '2400')
                    env = run.call_args.kwargs['env']
                    self.assertEqual((env['RON_SUITE_GROUP'], env['RON_SUITE_GROUP_TESTS'], env['RON_SHARE_WALKS']),
                                     ('game:one', '2', 'off'))
                binary.write_bytes(b'rebuilt')
                with self.assertRaisesRegex(ValueError, 'differs from the gate'):
                    tool.sample(directory, 'b', None, directory/'other', 2)
                self.assertEqual(run.call_count, 3)


class ScopedShadow(unittest.TestCase):
    def test_prediction_precedes_verdict_and_rejects_changed_inputs(self):
        shadow = runner.scoped_shadow
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            install = root / 'game'
            (install / 'Data').mkdir(parents=True)
            rules = install / 'Data/rules.xml'
            rules.write_bytes(b'rules')
            logs = root / 'logs'
            logs.mkdir()
            capture = logs / 'capture'
            capture.write_bytes(b'frame')
            stamp = capture.stat()
            binary = root / 'binary'
            binary.write_bytes(b'program')
            env = dict(os.environ, RON_INSTALL=str(install), RON_GAMELOG_DIR=str(logs))
            command = ['budget', '--limit-mib', '32768', '--', str(binary), '--exact', shadow.AGES]
            def report(name):
                gate = root / name
                data = gate / 'isolated/rondata'
                data.mkdir(parents=True)
                audit = gate / 'fixture-requests'
                audit.mkdir()
                (audit / 'case.tsv').write_text(f'1\t{capture.name.encode().hex()}\t{shadow.AGES.encode().hex()}\n')
                return gate, data

            legacy, _ = report('legacy')
            seed, directory = report('seed')
            with patch.dict(os.environ, env):
                shadow.record(legacy, directory, binary, command)
            self.assertFalse(shadow.read(directory, shadow.FORECAST)['predicted_pass'])
            shadow.check_stability(legacy, directory, binary, env)
            row = dict(name=shadow.AGES, success=True, exit=0, user=1, system=0)
            (directory / 'measurements.jsonl').write_text(json.dumps(row))
            self.assertTrue(shadow.score(seed)['comparable'])
            trial, output = report('next')
            with patch.dict(os.environ, env):
                shadow.record(seed, output, binary, command)
            self.assertTrue(shadow.read(output, shadow.FORECAST)['predicted_pass'])
            self.assertFalse((output / 'measurements.jsonl').exists())
            capture.write_bytes(b'other')
            os.utime(capture, ns=(stamp.st_atime_ns, stamp.st_mtime_ns))
            def reason(settings=env, invocation=command):
                return shadow.forecast(seed, binary, settings, invocation)[0]['reason']

            prediction, _, _ = shadow.forecast(seed, binary, env, command)
            self.assertEqual(prediction['reason'], 'changed: captures')
            shadow.check_stability(seed, output, binary, env)
            (trial / 'fixture-requests/case.tsv').write_bytes(b'')
            (output / 'measurements.jsonl').write_text(json.dumps(dict(row, success=False, exit=101)))
            result = shadow.score(trial)
            self.assertTrue(result['missed_failure'])
            self.assertFalse(result['comparable'])
            capture.write_bytes(b'frame')
            rules.write_bytes(b'other')
            self.assertEqual(reason(), 'changed: install')
            rules.write_bytes(b'rules')
            self.assertEqual(reason(dict(env, RON_AGES_ONLY='one')), 'changed: runtime')
            self.assertEqual(reason(invocation=[*command[:2], '512', *command[3:]]), 'changed: runtime')
            binary.write_bytes(b'changed')
            self.assertEqual(reason(), 'changed: binary')
            binary.write_bytes(b'program')
            cache = logs / '.ron-observations-v1'
            cache.mkdir()
            (cache / 'setup').write_bytes(b'observed')
            self.assertEqual(reason(), 'changed: setup cache')
            seconds, nanos = divmod(capture.stat().st_mtime_ns, 10**9)
            capture.with_name(f'capture.ronidx-v1-5-{seconds}-{nanos}').write_bytes(b'index')
            self.assertEqual(reason(), 'changed: indexes, setup cache')


class Admission(unittest.TestCase):
    def test_atomic_capacity_and_release(self):
        with tempfile.TemporaryDirectory() as d:
            first = budget.Lease(d, budget.CPU - 1, budget.MEMORY_MIB - 768)
            other = budget.Lease(d, 2, 128)
            memory = budget.Lease(d, 1, 1024)
            self.assertTrue(first.try_acquire())
            self.assertFalse(other.try_acquire())
            self.assertFalse(memory.try_acquire())
            self.assertEqual(other.fds, [])
            first.close()
            self.assertTrue(other.try_acquire())
            self.assertTrue(memory.try_acquire())
            other.close()
            memory.close()

    def test_a_draining_lease_keeps_what_it_takes_until_it_holds_the_whole_host(self):
        # The pass of 2026-11-15: the booking gate measures the client's clock
        # alone under a lease of the whole budget. All-or-nothing admission
        # would wait for a moment when no lane held a slot; a draining lease
        # takes each slot as it frees and keeps it, so no new lease is
        # admitted while it waits, and only one drains at a time.
        with tempfile.TemporaryDirectory() as d:
            busy = budget.Lease(d, 3, 1024)
            self.assertTrue(busy.try_acquire())
            whole = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            self.assertFalse(whole.try_drain())
            # It holds every free slot already: a newcomer is refused.
            self.assertEqual(len(budget.status(d)), budget.CPU)
            late = budget.Lease(d, 1, 256)
            self.assertFalse(late.try_acquire())
            # A second drainer waits on the first, holding nothing.
            second = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            self.assertFalse(second.try_drain())
            self.assertEqual(second.fds, [])
            busy.close()
            # The old workload has released its slots, but the drainer has
            # not polled again. A new job used to win this race indefinitely.
            self.assertFalse(late.try_acquire())
            self.assertTrue(whole.try_drain())
            self.assertEqual(len(whole.fds), budget.CPU + budget.MEMORY_MIB // budget.QUANTUM_MIB)
            self.assertFalse(late.try_acquire())
            held = budget.status(d)
            self.assertEqual(len(held), budget.CPU)
            self.assertTrue(all(row['owner'] and row['owner']['cpu'] == budget.CPU for row in held), held)
            whole.close()
            self.assertEqual(budget.status(d), [])
            self.assertTrue(late.try_acquire())
            late.close()
            self.assertTrue(second.try_drain())
            second.close()

    def test_cancelled_whole_drain_reopens_admission_and_partial_drains_can_share(self):
        with tempfile.TemporaryDirectory() as d:
            busy = budget.Lease(d, 1, 256)
            whole = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            partial = budget.Lease(d, 2, 512)
            late = budget.Lease(d, 1, 256)
            try:
                self.assertTrue(busy.try_acquire())
                self.assertFalse(whole.try_drain())
                whole.close()
                self.assertTrue(partial.try_drain())
                self.assertTrue(late.try_acquire())
            finally:
                for lease in (busy, whole, partial, late):
                    lease.close()

    def _drain_beside(self, d, *, patience, yields, hold_after_yield):
        """Item 5368: a whole-host drain under `supervise` in a thread beside
        one lease that holds three slots (`busy`, recorded as a worker's debug
        suite). Returns what a newcomer saw while the drain waited, the
        drain's exit and its stderr."""
        import threading
        busy = budget.Lease(d, 3, 1024)
        busy.command, busy.cwd = ['cargo', 'test', '-p', 'client', '--bins'], '/x/att-5365'
        self.assertTrue(busy.try_acquire())
        late = budget.Lease(d, 1, 256)
        err, result = io.StringIO(), {}
        def drain():
            result['exit'] = budget.supervise([sys.executable, '-c', 'raise SystemExit(3)'], directory=d,
                                              cpu=budget.CPU, memory_mib=budget.MEMORY_MIB, drain=True,
                                              drain_patience=patience, drain_yields=yields)
        admitted_at = None
        # A thread cannot install signal handlers; `supervise`'s are not what is tested.
        with contextlib.redirect_stderr(err), patch.object(budget, 'sample_rss', return_value=(1, 1)), \
                patch.object(budget.signal, 'signal', return_value=None):
            thread = threading.Thread(target=drain)
            began = time.monotonic()
            thread.start()
            # The newcomer starts asking once the drain holds every free slot.
            while len(budget.status(d)) < budget.CPU:
                self.assertLess(time.monotonic() - began, 5, 'the drain never took the free slots')
                time.sleep(0.01)
            deadline = began + patience + hold_after_yield
            while time.monotonic() < deadline:
                if admitted_at is None and late.try_acquire():
                    admitted_at = time.monotonic() - began
                    late.close()
                time.sleep(0.05)
            busy.close()
            thread.join(10)
        self.assertFalse(thread.is_alive(), err.getvalue())
        return admitted_at, result.get('exit'), err.getvalue()

    def test_a_drain_past_its_patience_yields_to_the_leases_it_names_then_drains(self):
        # Item 5368: `gate-book-5358-5364`'s drain waited 1,274.9 s on one
        # worker's suite, and every lane on the host waited with it. Past its
        # patience the drain names that lease, lets the host go and waits
        # for it alone; a newcomer is admitted meanwhile, and the drain
        # completes once the named lease ends, yielding once.
        with tempfile.TemporaryDirectory() as d:
            admitted_at, code, err = self._drain_beside(d, patience=0.4, yields=2, hold_after_yield=1.6)
        self.assertEqual(code, 3, err)
        self.assertIsNotNone(admitted_at, err)
        self.assertGreaterEqual(admitted_at, 0.4, 'a newcomer was admitted before the drain yielded')
        self.assertIn('yielding every slot until they end (yield 1', err)
        self.assertNotIn('(yield 2', err)
        self.assertIn('waiting on supervisor', err)
        self.assertIn('(3 CPU, 1024 MiB', err)
        self.assertIn('cargo test -p client --bins in /x/att-5365', err)
        self.assertIn('ended after', err)

    def test_a_drain_with_no_yields_left_holds_the_host_as_before(self):
        # The bound: past `DRAIN_YIELDS` a drain keeps what it takes, so it
        # always completes; with none, no newcomer is admitted while it waits.
        with tempfile.TemporaryDirectory() as d:
            admitted_at, code, err = self._drain_beside(d, patience=0.1, yields=0, hold_after_yield=1.0)
        self.assertEqual(code, 3, err)
        self.assertIsNone(admitted_at, err)
        self.assertNotIn('yielding', err)

    def test_a_lease_s_record_names_its_command_and_a_drain_s_holders_leave_itself_out(self):
        with tempfile.TemporaryDirectory() as d:
            busy = budget.Lease(d, 2, 512)
            busy.command, busy.cwd = ['zsh', 'tools/check.sh', 'test'], '/w'
            bare = budget.Lease(d, 1, 256)
            whole = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            try:
                self.assertTrue(busy.try_acquire())
                self.assertTrue(bare.try_acquire())
                self.assertFalse(whole.try_drain())
                held = whole.holders()
                self.assertEqual(set(held), {busy.identity, bare.identity})
                self.assertEqual(held[busy.identity]['command'], 'zsh tools/check.sh test')
                self.assertEqual(held[busy.identity]['cwd'], '/w')
                self.assertNotIn('command', held[bare.identity])
                self.assertIn('a lease with no command on record', budget.describe_holder(held[bare.identity]))
                self.assertEqual(budget.DRAIN_PATIENCE, 300)
            finally:
                for lease in (busy, bare, whole):
                    lease.close()

    def test_supervise_drains_when_asked(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(1, 1)):
            with patch.object(budget.Lease, 'try_acquire', side_effect=AssertionError('all-or-nothing')):
                self.assertEqual(budget.supervise([sys.executable, '-c', 'raise SystemExit(3)'], directory=d,
                                                  cpu=budget.CPU, memory_mib=budget.MEMORY_MIB, drain=True), 3)
        import resource_budget
        with patch.object(sys, 'argv', ['resource_budget.py', '--drain', '--cpu', '2', '--', 'true']), \
                patch.object(resource_budget, 'supervise', return_value=0) as supervise:
            self.assertEqual(resource_budget.main(), 0)
        self.assertTrue(supervise.call_args.kwargs['drain'])

    def test_inherited_locks_keep_orphan_reservation(self):
        with tempfile.TemporaryDirectory() as d:
            lease = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            self.assertTrue(lease.try_acquire())
            with subprocess.Popen([sys.executable, '-c', 'import sys; sys.stdin.read()'],
                                  stdin=subprocess.PIPE, pass_fds=lease.fds) as child:
                lease.close()
                other = budget.Lease(d, 1, 128)
                self.assertFalse(other.try_acquire())
                child.communicate()
            # Loop 2984: once under a load average of 21 the lock was still
            # held a moment after the child had exited (the kernel releases
            # a flock when the last descriptor closes, not when `wait`
            # returns); a bounded wait, never a longer one than two seconds.
            deadline = time.monotonic() + 2.0
            while not other.try_acquire():
                self.assertLess(time.monotonic(), deadline, 'the orphan reservation outlived its child by 2 s')
                time.sleep(0.05)
            other.close()

    def test_worktrees_cannot_silently_use_conflicting_host_policies(self):
        with tempfile.TemporaryDirectory() as d:
            budget.Lease(d, 1, 128)
            path = Path(d) / 'policy.json'
            path.write_text('{"schema":999}')
            with self.assertRaises(ValueError):
                budget.Lease(d, 1, 128)
            self.assertEqual(path.read_text(), '{"schema":999}')

    def test_status_uses_live_locks_not_stale_owner_files(self):
        with tempfile.TemporaryDirectory() as d:
            lease = budget.Lease(d, 2, 1024)
            self.assertTrue(lease.try_acquire())
            lease.describe(12345)
            held = budget.status(d)
            self.assertEqual(len(held), 2)
            self.assertEqual(held[0]['owner']['supervisor_pid'], os.getpid())
            self.assertEqual(held[0]['owner']['child_pid'], 12345)
            lease.close()
            self.assertEqual(budget.status(d), [])

    def test_a_concurrent_probe_is_not_a_holder(self):
        # Two RSS samplers probe the slots at once under the shared mutex; one's
        # probe of a free, never-described slot must not read to the other as a
        # lease with invalid owner metadata (2783's lane gate, exit 125 x3).
        import fcntl
        with tempfile.TemporaryDirectory() as d:
            budget.Lease(d, 1, 128)
            (Path(d) / 'admission.lock').touch()
            fd = os.open(Path(d) / 'cpu-0.lock', os.O_RDWR | os.O_CREAT, 0o600)
            try:
                fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
                self.assertEqual(budget.status(d), [])
                budget.sample_rss(os.getpid(), d)
            finally:
                os.close(fd)

    def test_invalid_budget(self):
        with tempfile.TemporaryDirectory() as d:
            for cpu, memory in [(0, 1), (budget.CPU + 1, 1), (1, 0), (1, budget.MEMORY_MIB + 1)]:
                with self.assertRaises(ValueError):
                    budget.Lease(d, cpu, memory)

    def test_ensure_nofile_raises_low_soft_limit_to_hard_cap(self):
        calls = []
        with patch.object(budget.resource, 'getrlimit', return_value=(256, 10240)), \
                patch.object(budget.resource, 'setrlimit', side_effect=lambda k, v: calls.append((k, v))):
            budget.ensure_nofile(4096)
        self.assertEqual(calls, [(budget.resource.RLIMIT_NOFILE, (4096, 10240))])
        calls.clear()
        with patch.object(budget.resource, 'getrlimit', return_value=(256, 1024)), \
                patch.object(budget.resource, 'setrlimit', side_effect=lambda k, v: calls.append((k, v))):
            budget.ensure_nofile(4096)
        self.assertEqual(calls, [(budget.resource.RLIMIT_NOFILE, (1024, 1024))])
        calls.clear()
        with patch.object(budget.resource, 'getrlimit', return_value=(8192, 10240)), \
                patch.object(budget.resource, 'setrlimit', side_effect=lambda k, v: calls.append((k, v))):
            budget.ensure_nofile(4096)
        self.assertEqual(calls, [])

    def test_sample_failure_refuses_launch(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget.subprocess, 'check_output', side_effect=RuntimeError('denied')), patch.object(budget.subprocess, 'Popen') as spawn:
            with self.assertRaises(RuntimeError):
                budget.supervise(['never'], directory=d)
            spawn.assert_not_called()

    def test_shared_rss_counts_overlapping_trees_and_orphan_groups_once(self):
        table = {10: (1, 10, 100), 11: (10, 10, 50), 12: (1, 10, 25),
                 20: (1, 20, 200), 21: (20, 99, 30), 50: (1, 50, 900)}
        self.assertEqual(budget.rss_for_roots(table, {10, 11, 20}), 405)
        self.assertEqual(budget.rss_for_roots(table, {10}), 175)

    def test_unreadable_live_owner_is_skipped_for_the_sample(self):
        # Loop 2788, the thirty-eighth pass: a lease is locked before its
        # owner record is written, so a sampler that meets the window read
        # `invalid owner metadata` and ended a gate at exit 125 (2783's lane
        # gate, three tests). One sample's unknown slot is not a reason to
        # fail a run: the slot is skipped and the next sample reads it.
        rows = f"{os.getpid()} 1 1 10\n123 1 1 7\n"
        with patch.object(budget.subprocess, 'check_output', return_value=rows), \
                patch.object(budget, 'status', return_value=[{'slot': 0, 'owner': None},
                                                              {'slot': 1, 'owner': {'supervisor_pid': 'x'}}]):
            self.assertEqual(budget.sample_rss(123, '/unused'), (7, 7))

    def test_combined_host_ceiling_stops_an_otherwise_small_workload(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(1, budget.MEMORY_MIB*1024+1)):
            self.assertEqual(budget.supervise([sys.executable, '-c', 'import time; time.sleep(5)'], directory=d, memory_mib=128, limit_mib=256), 137)

    def test_timeout_failure_and_memory_kill(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(1, 1)):
            self.assertEqual(budget.supervise([sys.executable, '-c', 'raise SystemExit(7)'], directory=d), 7)
            self.assertEqual(budget.supervise([sys.executable, '-c', 'import time; time.sleep(5)'], directory=d, timeout=.02), 124)
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(2**30, 2**30)):
            self.assertEqual(budget.supervise([sys.executable, '-c', 'import time; time.sleep(5)'], directory=d, memory_mib=128), 137)

    @staticmethod
    def pgrep_refused(real=subprocess.run):
        # The host outage of 2026-12-21: `pgrep` said "sysmond service not
        # found" to every caller (the kernel's creation counter near 2^31).
        def run(argv, *args, **kwargs):
            if Path(argv[0]).name == 'pgrep':
                return subprocess.CompletedProcess(argv, 3, '', 'pgrep: sysmond service not found\n')
            return real(argv, *args, **kwargs)
        return run

    def test_a_child_that_exited_keeps_its_exit_when_its_group_cannot_be_enumerated(self):
        # gate-20261221T110301-53152 (item 5480's lane gate): the client
        # binary exited 101 by itself, `pgrep -g` failed under the outage,
        # `stop_group` raised over it and the supervisor exited 125, so the
        # release step exited 125 and the gate printed no `Lane verdict:`.
        # Red first: supervise raised `cannot enumerate owned process group`,
        # which `main` turns into 125.
        err = io.StringIO()
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(1, 1)), \
                patch.object(budget.subprocess, 'run', side_effect=self.pgrep_refused()), \
                contextlib.redirect_stderr(err):
            self.assertEqual(budget.supervise(
                [sys.executable, '-c', 'raise SystemExit(101)'], directory=d), 101)
        said = err.getvalue()
        self.assertIn('cannot enumerate process group', said)
        self.assertIn('sysmond service not found', said)
        self.assertIn('its own exit stands', said)

    def test_a_live_child_whose_group_cannot_be_enumerated_is_killed_by_its_pid(self):
        # The supervisor ends a live child only for a reason it has already
        # said (a memory ceiling here; a timeout, a cancel); that exit stands, the
        # child is killed by its pid, and the line says its group may outlive it.
        err = io.StringIO()
        spawned = []
        real_popen = subprocess.Popen

        def popen(*args, **kwargs):
            spawned.append(real_popen(*args, **kwargs))
            return spawned[-1]
        # Ended by the memory ceiling (the first sample reads 1 GiB), not a
        # timeout: no verdict here rides on the wall clock.
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(2**30, 2**30)), \
                patch.object(budget.subprocess, 'run', side_effect=self.pgrep_refused()), \
                patch.object(budget.subprocess, 'Popen', side_effect=popen), \
                contextlib.redirect_stderr(err):
            self.assertEqual(budget.supervise(
                [sys.executable, '-c', 'import time; time.sleep(30)'], directory=d, memory_mib=128), 137)
        self.assertIsNotNone(spawned[0].poll())
        said = err.getvalue()
        self.assertIn('cannot enumerate process group', said)
        self.assertIn('killed by its pid', said)

    def test_six_independent_suites_share_cpu_capacity(self):
        with tempfile.TemporaryDirectory() as d:
            processes = []
            code = "import time,sys; print(time.monotonic(), flush=True); time.sleep(.3); print(time.monotonic(), flush=True)"
            for _ in range(6):
                processes.append(subprocess.Popen(
                    [sys.executable, str(Path(budget.__file__)), '--directory', d,
                     '--cpu', str(budget.CPU // 4), '--memory-mib', '128', '--', sys.executable, '-c', code],
                    stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True))
            events = []
            timings = []
            for process in processes:
                out, err = process.communicate(timeout=15)
                self.assertEqual(process.returncode, 0, err)
                receipt = next(line for line in err.splitlines() if line.startswith('resource budget timing: '))
                timing = json.loads(receipt.removeprefix('resource budget timing: '))
                self.assertTrue(timing['admitted'])
                self.assertGreaterEqual(timing['wait_seconds'], 0)
                self.assertGreater(timing['run_seconds'], 0)
                timings.append(timing)
                begin, end = map(float, out.splitlines())
                events.extend([(begin, 1), (end, -1)])
            active = peak = 0
            for _, delta in sorted(events):
                active += delta
                peak = max(peak, active)
            self.assertLessEqual(peak, 4)
            self.assertGreater(peak, 1)
            self.assertEqual(active, 0)
            self.assertEqual(len(timings), 6)

    def test_the_kill_switch_admits_under_a_full_host_and_says_so(self):
        # DECISIONS 75: RON_NO_ADMISSION (or the marker file) skips the lease and
        # keeps the ceilings, so a tranche is reversed by one touch, never a revert.
        with tempfile.TemporaryDirectory() as d:
            held = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
            self.assertTrue(held.try_acquire())
            env = dict(os.environ, RON_NO_ADMISSION='1')
            done = subprocess.run([sys.executable, str(Path(budget.__file__)), '--directory', d, '--cpu', '1',
                                   '--memory-mib', '128', '--', sys.executable, '-c', 'pass'],
                                  capture_output=True, text=True, timeout=15, env=env)
            held.close()
            self.assertEqual(done.returncode, 0, done.stderr)
            receipt = next(line for line in done.stderr.splitlines() if line.startswith('resource budget timing: '))
            self.assertEqual(json.loads(receipt.removeprefix('resource budget timing: '))['admission'], 'off')
            self.assertIn('admission off', done.stderr)

    def test_cancellation_reaps_workload_and_releases_shared_tokens(self):
        with tempfile.TemporaryDirectory() as d:
            receipt = Path(d) / 'pid'
            code = "import os,time; from pathlib import Path; Path(" + repr(str(receipt)) + ").write_text(str(os.getpid())); time.sleep(300)"
            with subprocess.Popen([sys.executable, str(Path(budget.__file__)), '--directory', d,
                                   '--cpu', '8', '--', sys.executable, '-c', code],
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
                while not (receipt.exists() and receipt.read_text()) and child.poll() is None:
                    time.sleep(.02)
                self.assertTrue(receipt.exists())
                workload = int(receipt.read_text())
                child.terminate()
                child.communicate(timeout=60)
                self.assertEqual(child.returncode, 130)
                with self.assertRaises(ProcessLookupError):
                    os.kill(workload, 0)
            lease = budget.Lease(d, 16, 32768)
            self.assertTrue(lease.try_acquire())
            lease.close()


class LeaseLedger(unittest.TestCase):
    """Item 5374: every lease leaves a line once it ends, and a supervised
    run goes on in a working directory deleted under it."""

    def run_one(self, d, code=3):
        with patch.object(budget, 'sample_rss', return_value=(1, 1)):
            return budget.supervise([sys.executable, '-c', f'raise SystemExit({code})'], directory=d,
                                    cpu=2, memory_mib=512)

    def rows(self, d, name=budget.LEDGER):
        return [json.loads(line) for line in (Path(d) / name).read_text().splitlines()]

    def test_every_lease_leaves_a_line_the_replay_reads_back(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.run_one(d), 3)
            [row] = self.rows(d)
            self.assertEqual((row['exit'], row['admitted'], row['cpu'], row['memory_mib'], row['admission']),
                             (3, True, 2, 512, 'on'))
            self.assertLessEqual(row['since'], row['end'])
            self.assertIn('SystemExit(3)', row['command'])
            self.assertEqual(row['cwd'], os.getcwd()[-200:])
            self.assertEqual(drain_replay.ledger_leases(d), [(row['since'], row['end'], 2, f"{row['command']} in {row['cwd']}")])

    def test_the_ledger_rotates_and_the_replay_reads_both_files(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'LEDGER_ROTATE_BYTES', 10):
            self.run_one(d, 4)
            self.run_one(d, 5)
            self.assertEqual([r['exit'] for r in self.rows(d, 'ledger.1.jsonl')], [4])
            self.assertEqual([r['exit'] for r in self.rows(d)], [5])
            self.assertEqual(len(drain_replay.ledger_leases(d)), 2)

    def test_a_ledger_that_cannot_be_written_leaves_the_exit_alone(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / budget.LEDGER).mkdir()
            self.assertEqual(self.run_one(d), 3)

    def test_a_supervised_run_in_a_deleted_directory_still_runs(self):
        # The reader of item 5368: `os.getcwd()` raised in a deleted
        # directory before admission, and `main` turned it into exit 125.
        here = os.getcwd()
        with tempfile.TemporaryDirectory() as d:
            gone = Path(d) / 'gone'
            gone.mkdir()
            os.chdir(gone)
            try:
                gone.rmdir()
                with patch.object(budget, 'sample_rss', return_value=(1, 1)):
                    code = budget.supervise(['true'], directory=Path(d) / 'budget', cpu=1, memory_mib=256)
            finally:
                os.chdir(here)
            self.assertEqual(code, 0)
            self.assertEqual(self.rows(Path(d) / 'budget')[0]['cwd'], '')


class DrainReplay(unittest.TestCase):
    """Item 5374: `tools/drain_replay.py` replays item 5368's yielding drain
    against a lease timeline, `(start, end, cpu, what)`."""

    def test_a_lease_outside_the_gates_is_yielded_to_and_the_lanes_wait_the_patience(self):
        worker = [(0, 1000, 8, 'check.sh')]
        self.assertEqual(drain_replay.wait(worker, 100), 900)
        self.assertEqual(drain_replay.replay(worker, 100, patience=180, yields=2), (900, 180, [180, 0]))
        self.assertEqual(drain_replay.replay(worker, 100, patience=180, yields=0), (900, 900, [900]))

    def test_a_lane_admitted_during_the_yield_holds_the_second_drain(self):
        leases = [(0, 1000, 8, 'check.sh'), (300, 1500, 8, 'a second check.sh')]
        self.assertEqual(drain_replay.replay(leases, 100, patience=180, yields=2), (1400, 360, [180, 180, 0]))
        self.assertEqual(drain_replay.replay(leases, 100, patience=180, yields=1), (1400, 680, [180, 500]))

    def test_at_300_a_gate_s_own_guard_step_is_held_not_yielded_to(self):
        # The tranche's longest lane-gate lease, item 5365's guard step: 284 s.
        # At 180 the drain yielded, and its second drain waited on the lane's
        # next lease; at 300 it holds, as a drain did before item 5368.
        leases = [(0, 284, 8, 'guard step'), (100, 284, 4, 'release'), (250, 450, 4, 'admitted in the yield')]
        self.assertEqual(drain_replay.replay(leases, 0, patience=180, yields=2), (450, 346, [180, 166]))
        self.assertEqual(drain_replay.replay(leases, 0, patience=budget.DRAIN_PATIENCE), (284, 284, [284]))

    def test_a_step_log_s_leases_are_laid_back_to_back_from_its_mtime(self):
        with tempfile.TemporaryDirectory() as d:
            gate = Path(d) / 'item-1' / 'gate-x'
            gate.mkdir(parents=True)
            step = gate / 'guard.log'
            step.write_text(
                'resource budget timing: {"wait_seconds": 5, "run_seconds": 10, "admitted": true, "cpu_slots": 8, "admission": "on"}\n'
                '[mock gate] resource budget timing: {"wait_seconds": 0, "run_seconds": 99, "admitted": true, "cpu_slots": 1, "admission": "on"}\n'
                'resource budget timing: {"wait_seconds": 1, "run_seconds": 20, "admitted": true, "cpu_slots": 2, "admission": "on"}\n')
            os.utime(step, (1000, 1000))
            self.assertEqual(sorted(drain_replay.gate_leases(d)),
                             [(969, 979, 8, 'item-1 guard.log'), (980, 1000, 2, 'item-1 guard.log')])

    def test_an_admission_off_run_in_the_ledger_is_no_lease(self):
        # The reader of item 5374 (item 5375): an off run holds no slot, so a
        # drain never waits on it; `gate_leases` already left it out.
        with tempfile.TemporaryDirectory() as d:
            rows = [dict(since=10, end=20, admitted=True, cpu=2, admission='on', command='a', cwd='x'),
                    dict(since=10, end=900, admitted=True, cpu=8, admission='off', command='b', cwd='y')]
            (Path(d) / budget.LEDGER).write_text(''.join(json.dumps(r) + '\n' for r in rows))
            self.assertEqual(drain_replay.ledger_leases(d), [(10, 20, 2, 'a in x')])

    def test_the_patience_is_a_flag(self):
        # The reader of item 5374 (item 5375): the 180 s rows of its table
        # replay by `--patience`, not by editing the constant.
        with tempfile.TemporaryDirectory() as d:
            row = dict(since=0, end=1000, admitted=True, cpu=8, admission='on', command='check.sh', cwd='w')
            (Path(d) / budget.LEDGER).write_text(json.dumps(row) + '\n')
            empty = Path(d) / 'gates'
            empty.mkdir()
            for patience, expected in [(180, 'the lanes 180 s'), (None, f'the lanes {budget.DRAIN_PATIENCE} s')]:
                out = io.StringIO()
                argv = ['--at', '100', '--ledger', d, '--gates', str(empty)]
                argv += ['--patience', str(patience)] if patience else []
                with contextlib.redirect_stdout(out):
                    self.assertEqual(drain_replay.main(argv), 0)
                self.assertIn(expected, out.getvalue())


class Manifest(MockGateCase):
    def test_every_test_binary_of_the_workspace_has_a_row_and_a_new_one_is_red(self):
        """Item 5787 (reader c's C2): one nobody named booked eight seats by right beside the
        library's eight, and nothing failed when it was added."""
        self.assertEqual(runner.unbudgeted(), [])
        with tempfile.TemporaryDirectory() as d:
            for made in ('new/src/bin', 'new/tests/deep'):
                (Path(d) / made).mkdir(parents=True)
            (Path(d) / 'new/Cargo.toml').write_text('[package]\nname = "a-new"\n[[test]]\nname = "said"\npath = "elsewhere.rs"\n'
                                                       '[[bin]]\nname = "untested"\ntest = false\n')
            for source in ('src/lib.rs', 'src/main.rs', 'src/bin/tool.rs', 'src/bin/untested.rs', 'tests/newest.rs', 'tests/deep/main.rs'):
                (Path(d) / 'new' / source).write_text('')
            self.assertEqual(runner.unbudgeted(Path(d)), [
                ('bin', 'a-new'), ('bin', 'tool'), ('lib', 'a_new'), ('test', 'deep'), ('test', 'newest'), ('test', 'said')])
        with self.assertRaisesRegex(ValueError, 'test newest has no row'):
            runner.target_budget({'kind': ['test'], 'name': 'newest'}, 4)

    def test_target_budgets_preserve_requested_cpu_width(self):
        self.assertEqual(runner.target_budget({'kind': ['lib'], 'name': 'sim'}, 4), (4, 4096, None))
        # Side-lane targets cap at 4 CPU slots so an 8-slot booking library +
        # 4-slot side lane (12/20) coexists with active worker lanes instead of
        # starving on an 8-slot cliff (gate-book-5290: 411.9 s wait on sweep_p_t).
        self.assertEqual(runner.target_budget({'kind': ['lib'], 'name': 'sim'}, 8), (4, 4096, None))
        self.assertEqual(runner.target_budget({'kind': ['lib'], 'name': 'fixed'}, 8), (1, 512, 4096))
        self.assertEqual(runner.target_budget({'kind': ['test'], 'name': 'clock'}, 8), (1, 512, 4096))
        self.assertEqual(runner.target_budget({'kind': ['test'], 'name': 'walk'}, 8), (1, 512, 4096))
        self.assertEqual(runner.target_budget({'kind': ['test'], 'name': 'app'}, 8), (2, 1024, 4096))
        self.assertEqual(runner.target_budget({'kind': ['test'], 'name': 'app'}, 1), (1, 1024, 4096))
        self.assertEqual(runner.doctest_budget(8), (2, 1024, 8192))
        self.assertEqual(runner.doctest_budget(1), (1, 1024, 8192))
        self.assertEqual(runner.target_budget({'kind': ['bin'], 'name': 'rondata'}, 8), (1, 512, 4096))
        self.assertEqual(runner.target_budget({'kind': ['bin'], 'name': 'client'}, 8), (4, 6144, 16384))
        self.assertEqual(runner.target_budget({'kind': ['bin'], 'name': 'client'}, 2), (2, 6144, 16384))
        # Once the library's pool has closed it has that pool's eight, whatever width was asked of
        # the lane (item 5789), and it is the one binary that does.
        self.assertEqual(runner.target_budget({'kind': ['bin'], 'name': 'client'}, 4, alone=True), (8, 6144, 16384))
        self.assertEqual(runner.target_budget({'kind': ['lib'], 'name': 'sim'}, 4, alone=True), (4, 4096, None))
        for camera in ('camera_packet', 'camera_sweep'):
            self.assertEqual(runner.target_budget({'kind': ['test'], 'name': camera}, 4), (1, 512, 32768))
        self.assertEqual(runner.target_budget({'kind': ['lib'], 'name': 'render'}, 4), (2, 512, 32768))
        for family in ('a_f', 'g_o', 'p_t', 'u_z'):
            self.assertEqual(runner.target_budget({'kind': ['test'], 'name': f'sweep_{family}'}, 4), (4, 6144, None))
            self.assertEqual(runner.target_budget({'kind': ['test'], 'name': f'sweep_{family}'}, 8), (4, 6144, None))

    def test_discovery_is_strict(self):
        for text in ['a: test\na: test\n', 'unexpected\n', 'bench: benchmark\n']:
            with patch.object(runner.subprocess, 'run', return_value=subprocess.CompletedProcess([], 0, text)):
                with self.assertRaises(ValueError):
                    runner.discover('fake')

    def test_timing_receipt_is_separate_from_test_cpu(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d)/'log'
            receipt = dict(wait_seconds=2.5, run_seconds=1.2, admitted=True)
            log.write_text('resource budget timing: ' + json.dumps(receipt) + '\n')
            self.assertEqual(runner.resource_timing(log), receipt)
            log.write_text('old log without receipt\n')
            self.assertIsNone(runner.resource_timing(log))

    def test_unknown_test_gets_the_old_lane_budget_not_the_host(self):
        self.assertEqual(runner.reservation('new', {}), 8192)
        self.assertEqual((runner.UNKNOWN_MIB, runner.UNKNOWN_LIMIT_MIB), (8192, 32768))
        self.assertLess(runner.UNKNOWN_LIMIT_MIB, budget.MEMORY_MIB)
        self.assertEqual(runner.reservation('small', {'small': {'rss_bytes': 1}}), 256)

    def test_large_failure_log_is_read_with_bounded_memory(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'log'
            log.write_text('x' * 200000 + '\n' +
                           'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out;\n' +
                           '1.00 real 2.00 user 3.00 sys\n123 maximum resident set size\n')
            self.assertEqual(runner.read_result(log), (1, (2., 3.), 123))
            log.write_text('test result: ok. 0 passed; 0 failed;\n')
            self.assertEqual(runner.read_result(log), (0, None, None))

    def test_zero_test_success_is_not_a_pass(self):
        self.assertFalse(runner.ONE.search('test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 1 filtered out;'))
        self.assertFalse(runner.ONE.search('test result: ok. 1 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out;'))

    def test_infrastructure_failures_keep_their_exit_category(self):
        for code in (0, 124, 125, 137):
            with self.subTest(code=code), tempfile.TemporaryDirectory() as d:
                row = dict(name='only', success=False, exit=code, user=0, system=0)
                with patch.object(runner, 'binary_stamp', return_value=(0,)), patch.object(runner, 'discover', side_effect=[['only'], []]), patch.object(runner, 'run_one', return_value=row):
                    self.assertEqual(runner.isolated('fake', Path(d)/'out', Path(d), 1), code or 125)

    def test_exact_skips_preserve_new_tests_and_do_not_skip_prefix_matches(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)/'out'
            seen = []
            def run(binary, name, *args):
                seen.append(name)
                return dict(name=name, success=True, exit=0, user=1, system=0)
            with patch.object(runner, 'binary_stamp', return_value=(0,)), patch.object(runner, 'discover', side_effect=[['slow', 'slow_new', 'new', 'ignored'], ['ignored']]), patch.object(runner, 'run_one', side_effect=run):
                self.assertEqual(runner.isolated('fake', out, Path(d), 2, skips=['slow', 'absent']), 0)
            self.assertCountEqual(seen, ['slow_new', 'new'])
            manifest = json.loads((out/'manifest.json').read_text())
            self.assertEqual(manifest['skipped'], ['slow'])
            self.assertEqual(manifest['ignored'], ['ignored'])
            self.assertEqual(json.loads((out/'summary.json').read_text())['filtered'], 1)

    def test_every_test_once_and_no_fail_fast(self):
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / 'out'
            seen = []
            def run(binary, name, *args):
                seen.append(name)
                return dict(name=name, success=name != 'bad', exit=0 if name != 'bad' else 101, user=1, system=0)
            with patch.object(runner, 'binary_stamp', return_value=(0,)), patch.object(runner, 'discover', side_effect=[['ok', 'bad', 'ignored', 'new'], ['ignored']]), patch.object(runner, 'run_one', side_effect=run):
                self.assertEqual(runner.isolated('fake', out, Path(d), 2), 101)
            self.assertCountEqual(seen, ['ok', 'bad', 'new'])
            self.assertTrue(json.loads((out/'summary.json').read_text())['complete'])
            with self.assertRaises(FileExistsError):
                runner.isolated('fake', out, Path(d), 2)


    def test_a_test_the_budget_stopped_names_its_stale_profile_row(self):
        # Loop 3167 (the booking gate on e183b2e5, the forty-second
        # tranche's one red): a test reserved from a 346 MB profile row,
        # grew to 849 MiB with the battery, was stopped at a 768 MiB limit
        # and reported as 137 and nothing else; the commander read the
        # budget's stderr by hand. The row is named stale, with the three
        # numbers and the remedy. Red first: no such line, no such fields.
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'one.log'
            log.write_text('running 1 test\nresource budget: RSS 849 MiB / limit 768 MiB; combined 900 MiB / host limit 65536 MiB — stopping owned workload\n')
            self.assertEqual(runner.stopped_at(log), (849, 768))
            log.write_text('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out;\n')
            self.assertEqual(runner.stopped_at(log), (None, None))
            profile = Path(d) / 'profile.json'
            profile.write_text(json.dumps({'tree': 'abc', 'tests': {'only': {'elapsed': 0.5, 'rss_bytes': 346603520}}}))
            row = dict(name='only', success=False, exit=137, user=0, system=0, stopped_mib=849, limit_mib=768, reservation_mib=512)
            out = io.StringIO()
            with patch.object(runner, 'PROFILE', profile), patch.object(runner, 'binary_stamp', return_value=(0,)), \
                    patch.object(runner, 'discover', side_effect=[['only'], []]), patch.object(runner, 'run_one', return_value=row), \
                    contextlib.redirect_stdout(out):
                self.assertEqual(runner.isolated('fake', Path(d)/'out', Path(d), 1), 137)
            said = out.getvalue()
            self.assertIn('stale profile row: only stopped at 849 MiB against its 768 MiB limit, reserved 512 MiB from a 331 MiB row', said)
            self.assertIn(f'({profile.name}, tree abc): raise its rss_bytes to the measured RSS or re-profile; alone it may pass', said)


class Width(unittest.TestCase):
    """Item 4072 (Loop 4042): on `dc1e1fd39`'s whole gate the coverage pin
    walked 436 windows one at a time for 2,519 s while every other library
    test was done by second 1,070, and seven of eight slots stood idle for
    the last 1,449. A profile row's `cpu: k` makes a test k-wide: the pool
    reserves k slots for it and tells it so (`RON_TEST_CPU`), and the test
    walks k-wide. Red first: the runner passed every test one slot."""

    WORK = {'wide': 0.8, 'a': 0.1, 'b': 0.1, 'c': 0.1, 'd': 0.1}

    def schedule(self, profile, slots=4):
        """The runner over a fake test whose wall is its work over the width
        it was given, as the coverage walk's is; `(starts, wall, rows)`."""
        spans, lock = [], __import__('threading').Lock()
        def run(binary, name, number, output, directory, memory, cancelled, known=True, cpu=1):
            began = time.monotonic()
            time.sleep(self.WORK[name] / cpu)
            with lock:
                spans.append((name, cpu, began, time.monotonic()))
            return dict(name=name, success=True, exit=0, user=0, system=0)
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'profile.json'
            path.write_text(json.dumps({'tree': 'fixture', 'tests': profile}))
            with patch.object(runner, 'PROFILE', path), patch.object(runner, 'binary_stamp', return_value=(0,)), \
                    patch.object(runner, 'discover', side_effect=[list(self.WORK), []]), \
                    patch.object(runner, 'run_one', side_effect=run), contextlib.redirect_stdout(io.StringIO()):
                began = time.monotonic()
                self.assertEqual(runner.isolated('fake', Path(d) / 'out', Path(d), slots), 0)
                wall = time.monotonic() - began
        return spans, wall

    def test_a_wide_test_fills_the_slots_that_stood_idle(self):
        profile = {name: {'elapsed': work * 100, 'rss_bytes': 1} for name, work in self.WORK.items()}
        profile['wide']['cpu'] = 4
        profile['a']['elapsed'] = 200  # Narrow work would otherwise block the exclusive job.
        spans, wall = self.schedule(profile)
        self.assertEqual(min(spans, key=lambda span: span[2])[0], 'wide')
        widths = {name: cpu for name, cpu, _, _ in spans}
        self.assertEqual(widths, {'wide': 4, 'a': 1, 'b': 1, 'c': 1, 'd': 1})
        # The pool never holds more slot-units than it has.
        edges = sorted([(t0, cpu) for _, cpu, t0, _ in spans] + [(t1, -cpu) for _, cpu, _, t1 in spans])
        held = peak = 0
        for _, delta in edges:
            held += delta
            peak = max(peak, held)
        self.assertLessEqual(peak, 4)
        # The old policy's wall is the wide test's whole work on one slot
        # (0.8 s, three slots idle for 0.7 of it); filled, it is its work
        # over four and the narrow tests behind it (0.2 + 0.1).
        occupied = sum(cpu * (t1 - t0) for _, cpu, t0, t1 in spans) / (4 * wall)
        self.assertLess(wall, 0.6, spans)
        self.assertGreater(occupied, 0.6, (occupied, spans))

    def test_a_new_test_runs_among_measured_jobs_instead_of_at_the_tail(self):
        work = dict(long=0.01, short=0.01, new=0.01)
        profile = {'long': {'elapsed': 20, 'rss_bytes': 1}, 'short': {'elapsed': 1, 'rss_bytes': 1}}
        with patch.object(self, 'WORK', work):
            spans, _ = self.schedule(profile, slots=1)
        self.assertEqual([name for name, *_ in spans], ['long', 'new', 'short'])

    def test_a_row_without_cpu_is_one_slot_and_a_width_is_capped_at_the_pool(self):
        self.assertEqual(runner.width('x', {}, 8), 1)
        self.assertEqual(runner.width('x', {'x': {'rss_bytes': 1}}, 8), 1)
        self.assertEqual(runner.width('x', {'x': {'cpu': 4}}, 8), 4)
        self.assertEqual(runner.width('x', {'x': {'cpu': 16}}, 8), 8)
        self.assertEqual(runner.width('x', {'x': {'cpu': 0}}, 8), 1)

    def test_the_test_is_told_its_width_and_the_budget_reserves_it(self):
        seen = {}
        class Child:
            returncode = 0
            def __init__(self, command, stdout, stderr, env, cwd=None):
                seen.update(command=command, env=env)
            def __enter__(self):
                return self
            def __exit__(self, *exc):
                return False
            def poll(self):
                return 0
        with tempfile.TemporaryDirectory() as d:
            out = Path(d)
            (out / 'tests').mkdir()
            runner.reads.recorder()  # Built ahead of the stub, which its compiler would meet in a fresh tree.
            with patch.object(runner.subprocess, 'Popen', Child), patch.object(runner, 'binary_stamp', return_value=(0,)):
                for cpu, memory in ((4, 3072), (8, 3072), (12, 4608)):
                    row = runner.run_one('fake', 'wide', cpu, out, out, 3072, lambda: False, True, cpu)
                    command = seen['command']
                    self.assertEqual(command[command.index('--cpu') + 1], str(cpu))
                    self.assertEqual(seen['env']['RON_TEST_CPU'], str(cpu))
                    self.assertEqual(row['cpu_slots'], cpu)
                    self.assertEqual(command[command.index('--memory-mib') + 1], str(memory))
                    self.assertEqual(command[command.index('--limit-mib') + 1], '4608')
                    self.assertEqual((row['reservation_mib'], row['limit_mib']), (memory, 4608))


STUB = """#!{python}
import os, sys, time
name = [a for a in sys.argv[1:] if not a.startswith('--')][0]
time.sleep({late!r} * (ord(name[-1]) % 8))
with open({spans!r}, 'a') as spans:
    spans.write(f"{{name}} {{os.environ['RON_TEST_CPU']}} 1 {{time.time()!r}}\\n")
print('running 1 test', flush=True)
if {go!r}:
    while not (os.path.exists({go!r}) or os.path.exists({go!r} + name)):
        time.sleep(0.02)
else:
    time.sleep(0.8 if name.startswith('wide') else {nap!r})
with open({spans!r}, 'a') as spans:
    spans.write(f"{{name}} {{os.environ['RON_TEST_CPU']}} -1 {{time.time()!r}}\\n")
print('test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.10s')
"""


class Lent(unittest.TestCase):
    """Item 5779: a whole gate's library held 8 of 8 seats for 34 minutes on a
    host of twelve fast cores and four slow. Beside its eight by right the pool is lent
    up to four while the host holds fewer than twelve, and a job that asks finds the host as the
    eight-wide pool leaves it. Real supervisors over a budget of their own."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.d = Path(self.dir.name)
        self.budget = self.d / 'budget'

    def library(self, names, *, lend, slots=8, nap=0.6, tests=None, beside=None, started=None, go='', seats_beside=None, skips=(), late=0):
        """`(rows, summary, the printed lines, the most seats at once by the stubs' own spans)`;
        `beside(spans)` runs on a thread of its own from the start. With `go`, a stub runs
        until the file `go`, or `go` and its own name, is there. `late`: a loaded host's stubs, each
        up to seven times that late to its start."""
        spans = self.d / 'spans'
        binary = self.d / 'stub'
        binary.write_text(STUB.format(python=sys.executable, spans=str(spans), nap=nap, go=str(go), late=late))
        binary.chmod(0o755)
        spans.write_text('')
        profile = self.d / 'profile.json'
        row = {'elapsed': 1, 'rss_bytes': 2**20}
        profile.write_text(json.dumps({'tree': 'fixture', 'tests': {n: dict(row, **(tests or {}).get(n, {})) for n in names}}))
        said = io.StringIO()
        thread = __import__('threading').Thread(target=beside, args=(spans,)) if beside else None
        out = self.d / f'out-{time.monotonic_ns()}'
        with patch.object(runner, 'PROFILE', profile), patch.object(runner, 'discover', side_effect=[list(names), []]), \
                patch.object(runner.reads, 'recorded', side_effect=lambda command, raw, *_: [str(part) for part in command]), \
                contextlib.redirect_stdout(said):
            if thread:
                thread.start()
            code = runner.isolated(binary, out, self.budget, slots, groups={}, lend=lend, started=started,
                                   beside=seats_beside, skips=skips)
        if thread:
            thread.join(20)
        self.assertEqual(code, 0, said.getvalue())
        rows = {row['name']: row for row in map(json.loads, (out / 'measurements.jsonl').read_text().splitlines())}
        self.assertEqual(sorted(rows), sorted(set(names) - set(skips)), 'every test once')
        return rows, json.loads((out / 'summary.json').read_text()), said.getvalue(), self.most(spans)

    @staticmethod
    def edges(spans):
        return sorted((float(at), int(edge) * int(cpu), name) for name, cpu, edge, at in
                      map(str.split, spans.read_text().splitlines()))

    def most(self, spans):
        held = most = 0
        for _, change, _ in self.edges(spans):
            held += change
            most = max(most, held)
        return most

    @staticmethod
    def until(holds, seconds=15):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if holds():
                return True
            time.sleep(0.02)
        return False

    @staticmethod
    def lane(widths):
        return runner.Beside(widths, 'lane')

    def room(self, *pools):
        return budget.room(self.budget, pools=pools)

    NAMES = [f't{n:02d}' for n in range(24)]

    def test_twelve_run_at_once_on_an_idle_host_where_eight_did(self):
        # The stubs run until so many do, and half a second more for one too many: on naps alone eleven of
        # twelve overlapped where a gate's own release step ran beside this (`gate-pass-1256c.log`; item 5791).
        go = self.d / 'go'

        def until(many):
            def beside(spans):
                self.until(lambda: self.most(spans) >= many)
                time.sleep(0.6)
                go.touch()
            return beside
        _, summary, said, most = self.library(self.NAMES, lend=0, go=go, beside=until(8), late=0.1)
        go.unlink()
        self.assertEqual((most, summary['pool']['lent_processes']), (8, 0))
        self.assertIn('8 by right, none lent', said)
        rows, summary, said, most = self.library(self.NAMES, lend=4, go=go, beside=until(12), late=0.1)
        self.assertEqual(most, 12)
        lent = sum(row['lent'] for row in rows.values())
        self.assertGreaterEqual(lent, 4)
        self.assertEqual({row['cpu_slots'] for row in rows.values()}, {1})
        # The receipt and the gate's line say the widths it ran at.
        pool = summary['pool']
        self.assertEqual((pool['slots'], pool['lend'], pool['lent_processes']), (8, 4, lent))
        self.assertGreater(pool['seconds_at']['12'], 0.5)
        line = next(line for line in said.splitlines() if line.startswith('Library pool: '))
        self.assertRegex(line, r'^Library pool: \d+\.\d\d cores busy on the mean over \d+ s, \d+\.\d\d seats held, '
                               rf'12 at the most; 8 by right, up to 4 lent: {lent} processes lent a seat')

    def test_none_is_lent_past_the_host_s_twelve_fast_cores(self):
        # Seats 13 to 16 slow every process there by 23 % for 8 % more work (5779a).
        for held, most in ((2, 10), (4, 8)):
            with self.subTest(held=held):
                lane = budget.Lease(self.budget, held, 1024)
                self.assertTrue(lane.try_acquire())
                *_, seen = self.library(self.NAMES[:16], lend=4, nap=0.5)
                lane.close()
                self.assertEqual(seen, most)

    def test_the_lane_beside_holds_its_seats_until_it_has_ended_and_the_host_never_passes_twelve(self):
        # The drain of 2026-12-30: between two binaries of the lane the pool was lent
        # its four seats, and the next binary's landed on top: 13 to 16 held for 441 s.
        started, lane = __import__('threading').Event(), self.lane([2, 2])
        most, lent = [], {}
        def held():
            by_right, given = len(budget.status(self.budget)), len(budget.lent(self.budget))
            most.append(by_right + given)
            return given
        def beside(spans):
            started.wait(15)
            for number in (0, 1):
                lease = budget.Lease(self.budget, 2, 1024)
                lease.pool = 'lane'
                self.until(lease.try_acquire)
                # Counted once while its own lease stands: ten held, and two lent.
                lent[f'beside {number}'] = self.until(lambda: held() == 2)
                lease.close()
                if not number:
                    self.until(lambda: held() > 2, 1.0)  # The nap: nobody is lent the lane's two.
            lane.past(1)
            lent['after it'] = self.until(lambda: held() == 4)
        _, summary, said, _ = self.library([f't{n:02d}' for n in range(90)], lend=4, nap=0.25, beside=beside,
                                           started=started, seats_beside=lane)
        self.assertEqual(lent, {'beside 0': True, 'beside 1': True, 'after it': True})
        # No more, and not `= 12`: a look at the locks may fall where a process has just ended.
        self.assertLessEqual(max(most), 12)
        self.assertLessEqual(max(map(int, summary['pool']['host_seconds_at'])), 12)
        self.assertRegex(said, r'; the host held 1[012] at the most, 0 s past twelve')

    def test_a_binary_that_waits_for_the_pool_holds_no_seat_of_its_lending_until_it_has_its_eight(self):
        lane = self.lane([4, 1, 2])
        lane.last(0)
        said = [lane.claim()]
        for number in (0, 1):
            lane.past(number)
            said.append(lane.claim())
        self.assertEqual(said, [('lane', 2), ('lane', 2), ('lane', 0)])
        self.assertEqual(self.room((None, 8), lane.claim()), 4)
        lane.given(8)
        self.assertEqual((lane.claim(), self.room((None, 8), lane.claim())), (('lane', 8), 0))
        lane.end()
        self.assertEqual(lane.claim(), ('lane', 0))

    def test_the_seconds_past_twelve_say_whose_they_were(self):
        """Item 5787 (reader c's C6): `20 at the most, 136 s past twelve` read the same with
        another job on the host as with the gate itself over its twelve."""
        with tempfile.TemporaryDirectory() as d:
            leases = [budget.Lease(d, 8, 1024), budget.Lease(d, 4, 1024), budget.Lease(d, 3, 1024)]
            for lease, pool in zip(leases, ('pool', 'pool:beside', None)):
                lease.pool, lease.command, lease.cwd = pool, ['/usr/bin/python3', '/t/tools/guard.sh', 'a::b'], '/x/att-1'
                self.assertTrue(lease.try_acquire())
            try:
                now = [0.0]
                over = runner.Past(('pool', 'pool:beside'), clock=lambda: now[0])
                self.assertEqual(over.look(d), 15)
                now[0] = 5.0
                leases.pop().close()
                self.assertEqual(over.look(d), 12)
                now[0] = 9.0
                mine = budget.Lease(d, 2, 1024)
                leases.append(mine)
                mine.pool = 'pool'
                self.assertTrue(mine.try_acquire())
                self.assertEqual(over.look(d), 14)
                now[0] = 12.0
                over.look(d)
            finally:
                for lease in leases:
                    lease.close()
        self.assertEqual((over.own, over.others), (3.0, {'guard.sh in att-1': 5.0}))
        self.assertEqual(over.said(), '8 s past twelve, 3 of them on its own seats alone; the others there: guard.sh in att-1 5 s')

    def test_the_pool_starts_its_longest_first_by_the_last_whole_gate_s_own_seconds(self):
        # Eight score tests of 11 to 37 s stood at 0.01 s in the timings file, so they
        # started last and ran the drain's last 40 s alone.
        def order(*names, **how):
            self.library(names, lend=0, slots=1, nap=0.05, tests={'wide_nap': {'elapsed': 0.01}, 'new': {'elapsed': 9}}, **how)
            return [line.split()[0] for line in (self.d / 'spans').read_text().splitlines() if line.split()[2] == '1']
        # A run that left a test out times nothing: a lane's gate.
        order('t0', 'wide_nap', 'out', skips=['out'])
        self.assertEqual(order('t0', 't1', 'wide_nap')[-1], 'wide_nap')
        self.assertEqual(order('t0', 't1', 'wide_nap')[0], 'wide_nap')
        # One that no gate has timed keeps its own row's place.
        self.assertEqual(order('t0', 't1', 'new', 'wide_nap')[:2], ['new', 'wide_nap'])

    def test_the_seats_a_wide_unit_waits_for_are_lent_to_nobody(self):
        # A lane of four, six by right running and a unit of four next: the two
        # idle ones are its own, and what is lent of them is on top once it starts.
        names = [*(f'a{n}' for n in range(8)), 'wide_four', *(f'z{n}' for n in range(6))]
        tests = {name: {'elapsed': 9} for name in names[:8]} | {'wide_four': {'cpu': 4, 'elapsed': 5}}
        lane = budget.Lease(self.budget, 4, 1024)
        self.assertTrue(lane.try_acquire())
        self.addCleanup(lane.close)
        go, seen = self.d / 'go-', {}
        def beside(spans):
            running = lambda: sum(int(line.split()[2]) for line in spans.read_text().splitlines())
            try:
                self.until(lambda: running() == 8)
                for name in names[:2]:
                    Path(f'{go}{name}').touch()
                self.until(lambda: running() == 6)
                seen['lent'] = self.until(lambda: budget.lent(self.budget), 1.0)
            finally:
                go.touch()
        *_, most = self.library(names, lend=4, tests=tests, beside=beside, go=go)
        self.assertEqual((seen, most), ({'lent': False}, 8))

    def test_a_killed_supervisor_s_child_still_holds_its_pool_s_seat(self):
        # The pool takes it off its count at the exit; its child holds the lock and runs on.
        lent = subprocess.Popen([sys.executable, budget.__file__, '--directory', str(self.budget), '--cpu', '0', '--lend', '1',
                                 '--pool', 'mine', '--pool-seats', '8', '--memory-mib', '256', '--', sys.executable, '-c',
                                 f"import os, time; open({str(self.d / 'pid')!r}, 'w').write(str(os.getpid())); time.sleep(60)"],
                                stderr=subprocess.DEVNULL)
        self.assertTrue(self.until(lambda: (self.d / 'pid').exists() and (self.d / 'pid').read_text()))
        child = int((self.d / 'pid').read_text())
        self.addCleanup(os.kill, child, signal.SIGKILL)
        lent.kill()
        lent.wait()
        lease = budget.Lease(self.budget, 8, 1024)
        lease.pool = 'mine'
        self.assertTrue(lease.try_acquire())
        self.addCleanup(lease.close)
        self.assertEqual(len(budget.lent(self.budget)), 1)
        self.assertEqual(self.room(('mine', 8)), 3)
        # One it has started and the host has not admitted is in no lock yet.
        self.assertEqual(self.room(('mine', 10)), 2)

    def test_a_job_that_asks_is_admitted_at_once_and_the_pool_falls_back_to_eight(self):
        for lend, slots, count, admitted in ((4, 8, 28, True), (0, 12, 12, False)):
            with self.subTest(lend=lend, slots=slots):
                seen, go = {}, self.d / f'go-{lend}-'
                def running(spans):
                    lines = [line.split() for line in spans.read_text().splitlines()]
                    return {name for name, _, edge, _ in lines if edge == '1'} - {name for name, _, edge, _ in lines if edge == '-1'}
                def beside(spans):
                    lane = budget.Lease(self.budget, budget.CPU - 8, 32768)
                    try:
                        self.until(lambda: len(running(spans)) == 12)
                        seen['first'] = running(spans)
                        # All that the eight-wide pool leaves of the twenty.
                        seen['at once'] = lane.try_acquire()
                        for name in seen['first']:
                            Path(f'{go}{name}').touch()
                        # The lane stays until every other has run beside it.
                        if admitted:
                            self.until(lambda: len(running(spans) - seen['first']) == 8)
                        go.touch()
                        self.until(lambda: len(spans.read_text().splitlines()) == 2 * count)
                    finally:
                        go.touch()
                        lane.close()
                self.library([f't{n:02d}' for n in range(count)], lend=lend, slots=slots, beside=beside, go=go)
                self.assertEqual((len(seen['first']), seen['at once']), (12, admitted))
                if admitted:
                    # What was lent ends by itself and is not followed: once the twelve are gone, eight at the most.
                    held = most = 0
                    left = set(seen['first'])
                    for name, _, edge, _ in map(str.split, (self.d / 'spans').read_text().splitlines()):
                        held += int(edge)
                        left -= {name} if edge == '-1' else set()
                        most = most if left else max(most, held)
                    self.assertEqual(most, 8)

    def test_a_seat_is_lent_only_where_nobody_waits_or_drains_and_the_cores_and_memory_are_there(self):
        d = self.budget
        self.assertEqual(budget.room(d), budget.LEND_TO)
        lane = budget.Lease(d, 6, 1024)
        self.assertTrue(lane.try_acquire())
        self.assertEqual(budget.room(d), budget.LEND_TO - 6)
        # A pool's own seats are its own count's, whether or not the host has admitted them.
        self.assertEqual(budget.room(d, pools=[('mine', 4)]), budget.LEND_TO - 10)
        self.assertEqual(budget.room(d, pools=[('mine', 8)]), 0)
        with budget.waits(d):
            self.assertEqual(budget.room(d), 0)
        drain = budget.Lease(d, budget.CPU, budget.MEMORY_MIB)
        self.assertFalse(drain.try_drain())
        self.assertEqual(budget.room(d), 0)
        drain.close()
        lane.close()
        # Memory: the largest ask of a gate's step stays free after a lent seat's own.
        spare = 1024
        lane = budget.Lease(d, 1, budget.MEMORY_MIB - budget.LEND_FREE_MIB - spare)
        self.assertTrue(lane.try_acquire())
        self.assertGreater(budget.room(d, spare), 0)
        self.assertEqual(budget.room(d, spare + 256), 0)
        too_big = budget.Lease(d, 0, spare + 256, lend=1)
        self.assertFalse(too_big.try_acquire())
        self.assertEqual(budget.lent(d), [])
        fits = budget.Lease(d, 0, spare, lend=1)
        self.assertTrue(fits.try_acquire())
        # Reserved as any other's: what is left of the budget is the 32 GiB kept, and no more.
        self.assertFalse(budget.Lease(d, 1, budget.LEND_FREE_MIB + 256).try_acquire())
        step = budget.Lease(d, 8, budget.LEND_FREE_MIB)
        self.assertTrue(step.try_acquire())
        for lease in (step, fits, lane):
            lease.close()
        with patch.object(budget, 'admission_off', return_value=True):
            self.assertEqual(budget.room(d), 0)

    def test_a_drain_waits_for_a_lent_seat_and_names_it(self):
        lent = budget.Lease(self.budget, 0, 256, lend=1)
        lent.command = ['a lent test']
        self.assertTrue(lent.try_acquire())
        drain = budget.Lease(self.budget, budget.CPU, budget.MEMORY_MIB)
        self.addCleanup(drain.close)
        self.assertFalse(drain.try_drain())
        self.assertEqual([owner['command'] for owner in drain.holders().values()], ['a lent test'])
        lent.close()
        self.assertTrue(drain.try_drain())

    def test_a_job_asking_for_a_lent_seat_alone_runs_nothing_where_none_is_lent(self):
        lane = budget.Lease(self.budget, budget.LEND_TO, 1024)
        self.assertTrue(lane.try_acquire())
        self.addCleanup(lane.close)
        mark = self.d / 'ran'
        done = subprocess.run([sys.executable, budget.__file__, '--directory', str(self.budget), '--cpu', '0', '--lend', '1',
                               '--memory-mib', '256', '--', 'touch', str(mark)], capture_output=True, text=True, timeout=15)
        self.assertEqual((done.returncode, mark.exists()), (budget.LENT_NONE, False), done.stderr)
        self.assertFalse((self.budget / budget.LEDGER).exists())

    def test_a_unit_refused_its_lent_seat_is_run_by_right(self):
        # The peek says there is one and the lease finds none, every time.
        lane = budget.Lease(self.budget, budget.LEND_TO - 8, 1024)
        self.assertTrue(lane.try_acquire())
        self.addCleanup(lane.close)
        with patch.object(runner, 'room', return_value=1):
            rows, summary, _, most = self.library(self.NAMES[:12], lend=1, nap=0.3)
        self.assertEqual((most, sum(row['lent'] for row in rows.values())), (8, 0))
        self.assertGreater(summary['pool']['refused'], 0)

    def test_the_windows_reader_has_its_old_test_s_row_and_is_offered_its_width(self):
        # It walks what has no row, 436 windows at a `coverage_rows::` lane, and
        # had no row in the profile: one seat (the pass of 2026-12-30, third).
        profile = json.loads(runner.PROFILE.read_text())['tests']
        old, reader = runner.WINDOW_TESTS
        self.assertEqual(profile.get(reader), profile[old])
        self.assertEqual([runner.width(reader, profile, slots) for slots in (8, 12)], [8, 12])
        self.assertEqual(runner.reservation(reader, profile), runner.reservation(old, profile))
        self.assertEqual(runner.execution_timeout(reader), 3600)
        # The queue's last is offered the lent seats as its head is.
        row = dict(profile[reader], rss_bytes=1024 * 2**20)
        rows, _, said, _ = self.library([reader, *self.NAMES[:4]], lend=4, tests={reader: row}, nap=0.2)
        self.assertEqual((rows[reader]['cpu_slots'], rows[reader]['lent']), (12, 4))
        self.assertIn(f"; {reader.rsplit('::', 1)[1]} ran 12 wide", said)
        order = [line.split()[0] for line in (self.d / 'spans').read_text().splitlines()]
        self.assertEqual(order[-2:], [reader, reader])

    def test_the_test_that_books_the_pool_is_given_its_width_once(self):
        wide = {'wide': {'cpu': 12, 'elapsed': 9, 'rss_bytes': 1024 * 2**20}, 'wide_eight': {'cpu': 8, 'elapsed': 8}}
        names = ['wide', 'wide_eight', *self.NAMES[:4]]
        # `coming`: the lane beside, which starts once this one runs, is counted before it is there.
        for held, coming, lent in ((0, 0, 4), (2, 0, 2), (4, 0, 0), (0, 4, 0), (0, 2, 2)):
            with self.subTest(held=held, coming=coming):
                self.budget = self.d / f'budget-{held}-{coming}'  # Its own: the run before orders the next.
                lanes = []
                if held:
                    lanes.append(budget.Lease(self.budget, held, 1024))
                    self.assertTrue(lanes[0].try_acquire())
                started = __import__('threading').Event()
                order = {}
                def beside(spans):
                    started.wait(15)
                    # The lane beside starts after it, and its four seats are there.
                    order['running'] = spans.read_text().startswith('wide ')
                    lane = budget.Lease(self.budget, 4, 6144)
                    order['admitted'] = lane.try_acquire()
                    lane.close()
                rows, summary, said, _ = self.library(names, lend=4, tests=wide, beside=beside, started=started,
                                                      seats_beside=self.lane([coming]))
                for lane in lanes:
                    lane.close()
                told = {line.split()[0]: int(line.split()[1]) for line in (self.d / 'spans').read_text().splitlines()}
                self.assertEqual((told['wide'], rows['wide']['cpu_slots'], rows['wide']['lent']), (8 + lent, 8 + lent, lent))
                # Its whole ceiling is booked where it is offered more, as `--library-slots 12` books it.
                self.assertEqual((rows['wide']['reservation_mib'], rows['wide']['limit_mib']), (1536 if lent else 1024, 1536))
                # `cpu: 8` is eight, whatever the host has.
                self.assertEqual((told['wide_eight'], rows['wide_eight']['lent']), (8, 0))
                self.assertEqual(order, {'running': True, 'admitted': True})
                self.assertIn(f'; wide ran {8 + lent} wide', said)


class PoolReplay(unittest.TestCase):
    """`tools/pool_replay.py` packs a finished gate's processes into another pool."""

    def jobs(self, count, **fields):
        return [dict(dict(name=f't{n}', seconds=10.0, cpu=10.0, seats=1, widest=1, mib=256, peak=100), **fields)
                for n in range(count)]

    def test_the_widths_and_what_holds_a_seat_back(self):
        jobs = self.jobs(24)
        self.assertAlmostEqual(pool_replay.replay(jobs)['seconds'], 30, places=2)
        lent = pool_replay.replay(jobs, lend=4)
        self.assertAlmostEqual(lent['seconds'], 20, places=2)
        self.assertEqual(set(lent['at']), {12})
        # A lane of four beside it leaves no seat of the twelve; twelve by right takes its four all the same.
        self.assertAlmostEqual(pool_replay.replay(jobs, lend=4, other=(4, 0))['seconds'], 30, places=2)
        self.assertAlmostEqual(pool_replay.replay(jobs, fixed=12, other=(4, 0))['seconds'], 20, places=2)
        # Eight unmeasured tests book 64 GiB, and no lend may leave less than 32.
        booked = pool_replay.replay(self.jobs(24, mib=8192), lend=4)
        self.assertAlmostEqual(booked['seconds'], 30, places=2)
        self.assertGreater(booked['refused'], 0)

    def test_a_crowded_host_costs_every_process_and_the_binaries_beside(self):
        ran = pool_replay.replay(self.jobs(12), [(0, 5.0, 4, 256)], fixed=12, crowd=(0.2, 0.1))
        self.assertAlmostEqual(ran['beside'], 6.0, places=2)
        self.assertAlmostEqual(ran['seconds'], 11.0, places=2)
        self.assertAlmostEqual(ran['cpu'], 12 * (5 * 1.1 + 5), places=2)

    def test_the_test_that_books_the_pool_is_given_what_is_idle_once(self):
        wide = self.jobs(1, seats=8, widest=12, cpu=80.0)
        self.assertAlmostEqual(pool_replay.replay(wide, lend=4)['seconds'], 10 * pool_replay.WIDE_SECONDS, places=2)
        self.assertAlmostEqual(pool_replay.replay(wide, [(0, 99, 4, 0)], lend=4)['seconds'], 10, places=2)

    def test_the_lane_s_gap_puts_sixteen_on_the_host_until_it_is_held_to_its_end(self):
        # Two leases of four seats, two seconds between: what the drain of 2026-12-30 did four times.
        lane = [(0, 15.0, 4, 0), (2.0, 15.0, 4, 0)]
        built = pool_replay.replay(self.jobs(40), lane, lend=4, until_started=True)
        self.assertEqual(max(built['host']), 16)
        self.assertGreater(sum(t for seats, t in built['host'].items() if seats > 12), 5)
        held = pool_replay.replay(self.jobs(40), lane, lend=4)
        self.assertEqual(max(held['host']), 12)
        self.assertEqual(max(held['at']), 12, 'lent again once the lane has ended')
        # A unit of four waits for the lane-side seats of one that ends: they are not lent under it.
        jobs = [dict(job, seconds=5.0 + n) for n, job in enumerate(self.jobs(8))] + self.jobs(1, seats=4) + self.jobs(8)
        self.assertEqual(max(pool_replay.replay(jobs, [(0, 99.0, 4, 0)], lend=4, until_started=True)['host']), 12 + 3)
        self.assertEqual(max(pool_replay.replay(jobs, [(0, 99.0, 4, 0)], lend=4)['host']), 12)

    def test_a_process_is_taken_back_to_eight_seats_and_costs_what_is_held(self):
        self.assertEqual([pool_replay.cost(held, (0.02, 0.01), (0.2, 0.1)) for held in (3, 8, 10, 12)],
                         [(1, 1), (1, 1), (1.01, 1.005), (1.02, 1.01)])
        for got, want in zip(pool_replay.cost(16, (0.02, 0.01), (0.2, 0.1)), (1.02 * 1.2, 1.01 * 1.1)):
            self.assertAlmostEqual(got, want)
        ran = [dict(job, start=0.0, end=10.0) for job in self.jobs(8)]
        back = pool_replay.taken_back(ran, [(0.0, 10.0, 4, 0)])
        slower, dearer = pool_replay.cost(12)
        self.assertAlmostEqual(back[0]['seconds'], 10 / slower)
        self.assertAlmostEqual(back[0]['cpu'], 10 / dearer)
        again = pool_replay.replay(back, [(0, 10.0 / slower, 4, 0)], warm=pool_replay.WARM, crowd=pool_replay.CROWD)
        self.assertAlmostEqual(again['seconds'], 10.0, places=4)
        self.assertAlmostEqual(again['cpu'], 80.0, places=4)
        self.assertEqual(pool_replay.as_a_lane([(1.0, 3.0, 4, 9), (3.5, 4.0, 1, 2)], 1.0), [(0.0, 2.0, 4, 9), (0.5, 0.5, 1, 2)])

    def test_a_client_that_waited_for_the_pool_held_no_seat_of_it(self):
        """Pass 1258's E9: its eight were claimed against the pool's lending, where the runner's own lane claims none."""
        with tempfile.TemporaryDirectory() as tmp:
            report = Path(tmp)
            (report / 'isolated/beside').mkdir(parents=True)
            for at, (name, ran, seats) in enumerate((('00-sim', 5, 4), ('01-client', 40, 8), ('01-client-always', 2, 8))):
                log = report / f'isolated/beside/{name}.log'
                log.write_text('resource budget timing: ' + json.dumps(
                    dict(admitted=True, run_seconds=ran, cpu_slots=seats, reservation_mib=0)) + '\n')
                os.utime(log, (100 + 50 * at, 100 + 50 * at))
            for side, leases in (([('sim', 4), ('client', 8)], [(95.0, 100.0, 4, 0)]),
                                 ([('sim', 4), ('client', 4)], [(95.0, 100.0, 4, 0), (110.0, 150.0, 8, 0), (198.0, 200.0, 8, 0)]),
                                 (None, [(95.0, 100.0, 4, 0), (110.0, 150.0, 8, 0), (198.0, 200.0, 8, 0)])):
                with self.subTest(side=side):
                    (report / 'isolated/lanes.json').write_text(json.dumps(dict(side=[
                        dict(name=name, seats=seats) for name, seats in side]))) if side else (report / 'isolated/lanes.json').unlink()
                    self.assertEqual(pool_replay.lane_of(report), leases)
            (report / 'isolated/lanes.json').write_text(json.dumps(dict(side=[dict(name='sim', seats=4), dict(name='client', seats=8)])))
            lane = pool_replay.as_a_lane(pool_replay.lane_of(report), 95.0)
        self.assertEqual(max(pool_replay.replay(self.jobs(40), lane, lend=4)['at']), 12)

    def test_longest_first_by_another_gate_s_seconds_loses_the_tail(self):
        jobs = self.jobs(96, seconds=1.0) + [dict(self.jobs(1, seconds=9.0)[0], name='long')]
        known = {job['name']: job['seconds'] for job in jobs}
        self.assertAlmostEqual(pool_replay.replay(jobs)['tail'], 9.0, places=2)
        ordered = pool_replay.by_seconds(jobs, known)
        self.assertEqual(ordered[0]['name'], 'long')
        self.assertAlmostEqual(pool_replay.replay(ordered)['tail'], 1.0, places=2)
        reader = dict(self.jobs(1)[0], name=pool_replay.LAST[0])
        self.assertEqual(pool_replay.by_seconds([reader, *jobs], known)[-1], reader)


class Lanes(Listing, unittest.TestCase):
    """Loop 4042's remainder: on `0e28830d6`'s whole gate the release step
    was 1,711 s — the build 2 s, then the nine non-`rondata` binaries one
    after another for 454 s (the four sweep targets 390 s, the `sim` library
    64 s; Cargo's order puts them before the library, not after), then the
    isolated library 1,250 s with its eight slots 99.3 % held, then 5 s of
    small binaries and the doctests. The binaries run beside the library
    instead: a second lane, one binary at a time as before, which starts
    once the library's head test is running (so the head, the eight-wide
    coverage walk, is admitted first), with its output kept to a log per
    binary and printed whole after the library's own block. Red first: the
    booked runner ran every binary in Cargo's order, one after another."""

    SIDE = 0.2
    LIBRARY = 1.2

    def setUp(self):
        super().setUp()
        runner.discover.side_effect = lambda binary, *_: [] if 'rondata-bin' in str(binary) else ['a', 'b']

    def targets(self, d, exits=None, verdicts=None, sleeps=None):
        """Real executables in Cargo's order: a fake libtest binary prints
        one verdict and stamps its span; the library is a file only (the
        isolated runner is the fake)."""
        exits, verdicts, sleeps = exits or {}, verdicts or {}, sleeps or {}
        rows = []
        order = [('rondata', 'bin'), ('sweep_a_f', 'test'), ('sim', 'lib'), ('sweep_u_z', 'test'),
                 ('rondata', 'lib'), ('client', 'bin')]
        for k, (name, kind) in enumerate(order):
            exe = Path(d) / f'{name}-{kind}{k}'
            key = f'{name}-{kind}'
            if key == 'rondata-lib':
                exe.write_text('library\n')
            else:
                passed = 0 if key == 'rondata-bin' else 2
                verdict = (f'test result: ok. {passed} passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; '
                           'finished in 0.40s')
                exe.write_text(
                    f'#!{sys.executable}\nimport sys, time\n'
                    f'open({str(Path(d) / "spans")!r}, "a").write("{key} start %r\\n" % time.time())\n'
                    f'time.sleep({sleeps.get(key, self.SIDE)!r})\n'
                    f'print("\\nrunning {passed} tests")\n'
                    + ''.join(f'print({verdict!r})\n' for _ in range(verdicts.get(key, 1)))
                    + f'open({str(Path(d) / "spans")!r}, "a").write("{key} end %r\\n" % time.time())\n'
                    f'sys.exit({exits.get(key, 0)})\n')
            exe.chmod(0o755)
            rows.append((str(exe), {'src_path': f'/w/{name}/{kind}.rs', 'name': name, 'kind': [kind]}))
        return rows

    def release(self, d, targets, library_exit=0, beside=True, doc_exit=0):
        """`beside`: the fake library runs until every other binary has
        started (at most 15 s), so the claim does not rest on the host's
        speed: the booked runner, which starts nothing during the library,
        waits out the cap and is red."""
        spans = Path(d) / 'spans'
        others = len(targets) - 1
        real_run = subprocess.run
        doc = []
        doc_cmds = []

        def run(command, *args, **kwargs):
            if 'cargo' in command and '--no-run' in command:
                return subprocess.CompletedProcess(command, 0, '', '')
            if 'cargo' in command and '--doc' in command:
                doc.append(time.time())
                doc_cmds.append(list(command))
                return subprocess.CompletedProcess(command, doc_exit)
            return real_run(command, *args, **kwargs)

        def isolated(binary, output, directory, slots=8, skips=(), **kw):
            with spans.open('a') as sink:
                sink.write(f'rondata-lib start {time.time()!r}\n')
            self.lane_beside = kw['beside']
            self.lane_wanted = kw['beside'].claim()[1]
            if 'started' in kw:
                time.sleep(0.05)
                kw['started'].set()
            deadline = time.monotonic() + (15 if beside else self.LIBRARY)
            while time.monotonic() < deadline:
                if beside and spans.read_text().count(' start ') - 1 >= others:
                    break
                time.sleep(0.05)
            time.sleep(0.2)
            print('test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.20s')
            with spans.open('a') as sink:
                sink.write(f'rondata-lib end {time.time()!r}\n')
            return library_exit

        out = io.StringIO()
        with patch.object(runner.subprocess, 'run', side_effect=run), \
                patch.object(runner.subprocess, 'check_output', return_value='abc\n'), \
                patch.object(runner, 'kept_targets', return_value=(targets, [])), \
                patch.object(runner.kept, 'STORE', Path(d) / 'kept'), \
                patch.object(runner, 'isolated', side_effect=isolated), contextlib.redirect_stdout(out):
            began = time.monotonic()
            rc = runner.release(Path(d) / 'out', Path(d) / 'budget', 8, 8)
            wall = time.monotonic() - began
        seen = {}
        for line in spans.read_text().splitlines():
            key, edge, when = line.split()
            seen.setdefault(key, {})[edge] = float(when)
        self.last_doc_cmds = doc_cmds
        return rc, seen, out.getvalue(), doc, wall

    def summary(self, d, text):
        log = Path(d) / 'release.log'
        log.write_text(text)
        return [(row['name'], row['result'], row['passed'])
                for row in gate.summarize_tests(log, release_completed=True)['binaries']]

    def test_the_binaries_run_beside_the_library_and_each_verdict_is_read(self):
        with tempfile.TemporaryDirectory() as d:
            rc, seen, text, doc, wall = self.release(d, self.targets(d))
            self.assertEqual(rc, 0, text)
            # The library is told the lane's widest seats before it starts, and none once it has ended.
            self.assertEqual((self.lane_wanted, self.lane_beside.claim()[1]), (4, 0))
            library = seen['rondata-lib']
            side = {k: v for k, v in seen.items() if k != 'rondata-lib'}
            self.assertEqual(sorted(side), ['client-bin', 'rondata-bin', 'sim-lib', 'sweep_a_f-test', 'sweep_u_z-test'])
            # The library's head is admitted first; every other binary starts
            # while the library is still running, one at a time.
            for key, span in side.items():
                self.assertGreater(span['start'], library['start'], (key, seen))
                self.assertLess(span['start'], library['end'], (key, seen))
            ordered = sorted(side.values(), key=lambda s: s['start'])
            for before, after in zip(ordered, ordered[1:]):
                self.assertLessEqual(before['end'], after['start'], seen)
            # The doctests still come last, after both lanes, under doctest_budget.
            self.assertEqual(len(doc), 1)
            self.assertGreater(doc[0], max(s['end'] for s in seen.values()))
            self.assertEqual(len(self.last_doc_cmds), 1)
            cmd = self.last_doc_cmds[0]
            self.assertEqual(cmd[cmd.index('--cpu') + 1], '2')
            self.assertEqual(cmd[cmd.index('--memory-mib') + 1], '1024')
            self.assertEqual(cmd[cmd.index('--limit-mib') + 1], '8192')
            self.assertIn('--test-threads=2', cmd)
            # The gate's reader keys every verdict to its own binary: the
            # library's block is never split by another binary's lines.
            self.assertEqual(sorted(self.summary(d, text)), sorted([
                ('rondata', 'ok', 0), ('sweep_a_f', 'ok', 2), ('sim', 'ok', 2), ('sweep_u_z', 'ok', 2),
                ('rondata', 'ok', 3), ('client', 'ok', 2)]))
            # Every binary has its exit, in Cargo's order, and the lanes'
            # spans are kept for the booking gate's measurement.
            out = Path(d) / 'out'
            self.assertEqual(json.loads((out / 'exit-codes.json').read_text()), [0] * 7)
            lanes = json.loads((out / 'lanes.json').read_text())
            self.assertEqual(len(lanes['side']), 5)
            self.assertIn('Release lanes:', text)

    def test_a_red_binary_beside_the_library_is_still_red_and_nothing_is_skipped(self):
        with tempfile.TemporaryDirectory() as d:
            rc, seen, text, _, _ = self.release(d, self.targets(d, exits={'sweep_a_f-test': 101}))
            self.assertEqual(rc, 101)
            self.assertEqual(len(seen), 6, seen)
            self.assertEqual(json.loads((Path(d) / 'out' / 'exit-codes.json').read_text()), [0, 101, 0, 0, 0, 0, 0])
        with tempfile.TemporaryDirectory() as d:
            rc, seen, _, _, _ = self.release(d, self.targets(d), library_exit=101)
            self.assertEqual(rc, 101)
            self.assertEqual(len(seen), 6, seen)

    def test_a_library_s_units_are_held_to_their_records_and_the_check_s_exit_is_the_step_s(self):
        """Item 5782: after the library's own exit, and never over an infrastructure failure's."""
        for library_exit, want in ((101, 105), (125, 125)):
            with tempfile.TemporaryDirectory() as d, patch.object(runner, 'keeping', return_value=105) as held:
                rc, _, text, _, _ = self.release(d, self.targets(d), library_exit=library_exit)
                self.assertEqual((rc, held.call_count), (want, 1), text)  # One call for every binary, the others' at 125 too.
                if library_exit == 101:
                    self.assertFalse(held.call_args.args[0].whole)  # A gate that walks nothing is no whole gate.

    def test_a_later_infrastructure_exit_takes_priority_over_a_test_failure(self):
        for later, doc, expected in ((137, 0, 137), (0, 125, 125), (101, 0, 101)):
            with self.subTest(later=later, doc=doc), tempfile.TemporaryDirectory() as d:
                targets = self.targets(d, exits={'sweep_a_f-test': 101, 'sim-lib': later})
                rc, seen, _, _, _ = self.release(d, targets, doc_exit=doc)
                self.assertEqual(len(seen), 6)
                self.assertEqual(json.loads((Path(d) / 'out' / 'exit-codes.json').read_text()),
                                 [0, 101, later, 0, 0, 0, doc])
                self.assertEqual(rc, expected)

    def test_a_binary_that_exits_zero_with_no_verdict_is_not_a_pass(self):
        with tempfile.TemporaryDirectory() as d:
            rc, _, text, _, _ = self.release(d, self.targets(d, verdicts={'sim-lib': 0}))
            self.assertEqual(rc, 125, text)
            self.assertIn('printed 0 verdicts', text)

    def test_a_cancelled_library_stops_the_binary_beside_it(self):
        with tempfile.TemporaryDirectory() as d:
            targets = self.targets(d, sleeps={'rondata-bin': 30})
            rc, seen, _, doc, wall = self.release(d, targets, library_exit=130, beside=False)
            self.assertEqual(rc, 130)
            self.assertEqual(doc, [])
            self.assertLess(wall, 10, seen)
            self.assertNotIn('end', seen.get('rondata-bin', {}), seen)
            self.assertNotIn('client-bin', seen)

    def test_a_library_that_changed_after_discovery_raises_and_leaves_no_lane_waiting(self):
        import signal
        def late(_sig, _frame):
            raise TimeoutError('the release step hung on its lane')
        with tempfile.TemporaryDirectory() as d:
            targets = self.targets(d)
            library = next(exe for exe, t in targets if t['name'] == 'rondata' and 'lib' in t['kind'])
            real, calls = runner.binary_stamp, []
            def stamp(path):
                if str(path) == library:
                    calls.append(path)
                    return (len(calls),)
                return real(path)
            previous = signal.signal(signal.SIGALRM, late)
            signal.alarm(20)
            try:
                with patch.object(runner, 'binary_stamp', side_effect=stamp):
                    with self.assertRaisesRegex(ValueError, 'changed after Cargo discovery'):
                        self.release(d, targets)
            finally:
                signal.alarm(0)
                signal.signal(signal.SIGALRM, previous)

    def test_the_lane_beside_waits_for_the_library_s_head_to_run(self):
        # `started` is set once the head test's log shows libtest's banner
        # (the budget admitted it), before the head is done; a head that
        # never prints one sets it when it completes.
        import threading
        for banner in (True, False):
            with self.subTest(banner=banner), tempfile.TemporaryDirectory() as d:
                times = {}
                def run(binary, name, number, output, directory, memory, cancelled, known=True, cpu=1):
                    if name == 'head':
                        times['head_start'] = time.monotonic()
                        if banner:
                            (output / 'tests' / f'{number:04d}.log').write_text('\nrunning 1 test\n')
                        time.sleep(0.8)
                        times['head_end'] = time.monotonic()
                    return dict(name=name, success=True, exit=0, user=0, system=0)
                started = threading.Event()
                def watch():
                    started.wait()
                    times['started'] = time.monotonic()
                watcher = threading.Thread(target=watch)
                watcher.start()
                path = Path(d) / 'profile.json'
                path.write_text(json.dumps({'tree': 'fixture', 'tests': {'head': {'elapsed': 9, 'rss_bytes': 1},
                                                                         'tail': {'elapsed': 1, 'rss_bytes': 1}}}))
                with patch.object(runner, 'PROFILE', path), patch.object(runner, 'binary_stamp', return_value=(0,)), \
                        patch.object(runner, 'discover', side_effect=[['tail', 'head'], []]), \
                        patch.object(runner, 'run_one', side_effect=run), contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(runner.isolated('fake', Path(d) / 'out', Path(d), 2, started=started), 0)
                watcher.join(5)
                self.assertGreaterEqual(times['started'], times['head_start'])
                if banner:
                    self.assertLess(times['started'], times['head_end'] - 0.3, times)
                else:
                    self.assertGreaterEqual(times['started'], times['head_end'], times)


if __name__ == '__main__':
    unittest.main()


FAKE_BINARY = r"""#!/usr/bin/env python3
# A test binary's shape, for the group unit: `--exact a b c --test-threads=1`
# prints libtest's lines. A test named `fails` fails, `dies` ends the
# process with 9 before its verdict, and `dropped` is never run.
import os, sys, time
names = [a for a in sys.argv[1:] if not a.startswith('--')]
print(f'\nrunning {len(names)} tests')
passed = failed = 0
for name in names:
    if name == 'dropped':
        continue
    sys.stdout.write(f'test {name} ... ')
    sys.stdout.flush()
    time.sleep(0.05)
    if name == 'dies':
        os._exit(9)
    if name == 'fails':
        failed += 1
        print('FAILED')
    else:
        passed += 1
        print('ok')
    with open(os.environ['FAKE_RAN'], 'a') as ran:
        ran.write(f"{name} {os.getpid()} {os.environ.get('RON_SUITE_GROUP')} {os.environ.get('RON_SUITE_GROUP_TESTS')}\n")
    rows = os.environ.get('RON_WINDOW_ROWS')
    if name.startswith('leaves'):
        open(f'{rows}/{name}.row', 'w').close()
    if '::coverage_rows::' in name and os.environ.get('FAKE_SAID') != '':
        with open(f'{rows}/said', 'w') as said:
            said.write(os.environ.get('FAKE_SAID') or f'Windows: {sorted(os.listdir(rows))}')
    if os.environ.get('FAKE_SHARE'):
        with open(os.environ['FAKE_SHARE'], 'a') as share:
            share.write(f"{name} {os.environ.get('RON_SHARE_WALKS')}\n")
print(f"\ntest result: {'FAILED' if failed else 'ok'}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.10s\n")
sys.exit(101 if failed else 0)
"""


class Groups(unittest.TestCase):
    """Item 4216 (DECISIONS 132 §11): a group's selected tests run in one
    process. Red first: the runner knew no unit but one test a process, so
    `group_units`, `run_group` and the rows' `group` did not exist."""

    def setUp(self):
        # The stand-in asks for its own words, as rondata's list names rondata's.
        named = patch.object(runner.reads, 'ENVIRONMENT', (*runner.reads.ENVIRONMENT, 'FAKE_RAN', 'FAKE_SAID', 'FAKE_SHARE',
                                                          'RON_SUITE_GROUP', 'RON_SUITE_GROUP_TESTS'))
        named.start()
        self.addCleanup(named.stop)

    def run_library(self, names, groups, ignored=(), peaks=None, lend=0, **how):
        """The runner over the fake binary; `(exit, rows by name, the
        lines each test's process wrote, what the runner printed)`."""
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            binary = d / 'fake-binary'
            binary.write_text(FAKE_BINARY)
            binary.chmod(0o755)
            profile = d / 'profile.json'
            profile.write_text(json.dumps({'tree': 'fixture', 'tests': {}}))
            said = io.StringIO()
            with patch.dict(os.environ, {'FAKE_RAN': str(d / 'ran')}), patch.object(runner, 'PROFILE', profile), \
                    patch.object(runner, 'discover', side_effect=[list(names), list(ignored)]), \
                    patch.object(runner, 'ONE', runner.re.compile(r'^test result: ok\. 1 passed; 0 failed;', runner.re.M)), \
                    contextlib.redirect_stdout(said):
                code = runner.isolated(binary, d / 'out', d / 'budget', 4, groups=groups, peaks=peaks, lend=lend, **how)
            rows = {}
            for line in (d / 'out' / 'measurements.jsonl').read_text().splitlines():
                row = json.loads(line)
                self.assertNotIn(row['name'], rows, 'a test has one row')
                rows[row['name']] = row
            ran = [line.split() for line in (d / 'ran').read_text().splitlines()] if (d / 'ran').exists() else []
            summary = json.loads((d / 'out' / 'summary.json').read_text())
            manifest = json.loads((d / 'out' / 'manifest.json').read_text())
        return code, rows, ran, said.getvalue(), summary, manifest

    def test_a_group_s_tests_run_in_one_process_and_each_has_its_own_row(self):
        code, rows, ran, said, summary, manifest = self.run_library(
            ['a', 'b', 'c', 'lone', 'd'], {'game:one': ['a', 'c', 'd'], 'game:two': ['lone', 'absent']})
        self.assertEqual(code, 0, said)
        self.assertEqual(set(rows), {'a', 'b', 'c', 'lone', 'd'})
        self.assertTrue(all(row['success'] for row in rows.values()), rows)
        pids = {name: pid for name, pid, _, _ in ran}
        # One process for the group's three, in the order listed; the test no
        # group names and the group with one selected member each alone.
        self.assertEqual(len({pids['a'], pids['c'], pids['d']}), 1)
        self.assertEqual(len(set(pids.values())), 3)
        self.assertEqual([name for name, pid, _, _ in ran if pid == pids['a']], ['a', 'c', 'd'])
        self.assertEqual({(key, size) for name, _, key, size in ran if name in 'acd'}, {('game:one', '3')})
        self.assertEqual({(key, size) for name, _, key, size in ran if name in ('b', 'lone')}, {('None', 'None')})
        self.assertEqual([rows[n].get('group') for n in ('a', 'b', 'c', 'lone', 'd')],
                         ['game:one', None, 'game:one', None, 'game:one'])
        self.assertEqual(manifest['groups'], {'game:one': ['a', 'c', 'd']})
        self.assertEqual((summary['groups'], summary['grouped_tests'], summary['processes'], summary['not_run']),
                         (1, 3, 3, 0))
        self.assertIn('Suite: 3 processes for 5 tests: 1 groups hold 3, 2 ran alone', said)
        # The group's CPU is shared out, so the suite's sum counts it once.
        self.assertAlmostEqual(sum(rows[n]['user'] + rows[n]['system'] for n in 'acd'),
                               sum(rows[n]['user'] + rows[n]['system'] for n in 'acd'))
        self.assertEqual(sum(rows[n]['resource_timing'] is not None for n in 'acd'), 1)

    def test_a_group_s_marked_tests_run_in_a_process_of_their_own(self):
        """Item 5782: a verdict is a process's, and a test that runs always keeps none for
        those beside it. Both parts are the group's, by its peak and its walk."""
        marked = {'lib-rondata': dict.fromkeys(('b', 'd', 'f', 'h'), 'a guard')}
        with patch.object(runner.reads, 'always', return_value=marked):
            code, rows, ran, said, _, manifest = self.run_library(
                list('abcdefgh'), {'game:one': list('abcd'), 'game:two': ['e', 'f', 'g']}, peaks={'game:one': 1000})
        self.assertEqual(code, 0, said)
        beside = {}
        for name, pid, _, _ in ran:
            beside.setdefault(pid, []).append(name)
        self.assertEqual(sorted(beside.values()), [['a', 'c'], ['b', 'd'], ['e', 'g'], ['f'], ['h']])
        apart = f'game:one{runner.MARKED}'
        self.assertEqual(manifest['groups'], {'game:one': ['a', 'c'], apart: ['b', 'd'], 'game:two': ['e', 'g']})
        self.assertEqual(rows['a']['reservation_mib'], rows['b']['reservation_mib'])
        self.assertEqual(runner.group_memory(apart, {'game:one': 1000}), runner.group_memory('game:one', {'game:one': 1000}))

    def test_the_reader_of_the_run_s_rows_starts_when_no_other_test_is_left(self):
        # Red first: in the queue's own order it is dispatched with the rest,
        # and inside a group it would stand before the group's later members.
        reader, = runner.LAST
        names = [reader, 'leaves-a', 'leaves-b', 'leaves-c', 'leaves-d', 'leaves-e', 'leaves-f']
        want = f"Windows: {[f'{n}.row' for n in names[1:]] + ['said']}"
        for groups in ({}, {'g': [reader, 'leaves-a', 'leaves-b'], 'h': ['leaves-c', 'leaves-d']}):
            code, rows, ran, said, summary, _ = self.run_library(names, groups)
            self.assertEqual(code, 0, said)
            self.assertEqual(set(rows), set(names))
            self.assertEqual(ran[-1][:1] + ran[-1][2:], [reader, 'None', 'None'])
            self.assertIn(want, said)
        # A lent unit the host refuses goes back to the queue, and the reader waits for it.
        real, refused = runner.run_one, []
        def once(binary, name, *rest, **how):
            if how.get('lend') and not refused:
                refused.append(name)
                return None
            return real(binary, name, *rest, **how)
        with patch.object(runner, 'run_one', side_effect=once):
            code, rows, ran, said, summary, _ = self.run_library(names, {}, lend=4)
        self.assertEqual((code, len(refused), summary['pool']['refused']), (0, 1, 1), said)
        self.assertNotIn(reader, refused)
        self.assertEqual(ran[-1][0], reader)
        self.assertIn(want, said)
        self.assertFalse(rows[reader]['lent'])
        # Alone it runs all the same; left out, nobody asks its word.
        code, rows, _, said, *_ = self.run_library([reader], {})
        self.assertEqual((code, len(rows)), (0, 1), said)
        self.assertNotIn('Windows:', self.run_library(['a', 'b'], {})[3])

    # Off the drain's own log (`gate-drain-1251.log`).
    SAID = ("Windows: 434 of 436 read off their widenings' rows, 2 walked in 3 s, 1 at once: "
            'east_indies_closing_window, great_sahara_toughest_15378_window')

    def test_a_window_walked_where_every_widening_ran_is_red_by_name(self):
        # DECISIONS 227 (reader b's b7): a widening deleted, ignored or stripped of
        # its guard turned its window into a walked one, and the gate was green.
        reader, = runner.LAST
        more = self.SAID.replace('434', '433').replace(' 2 walked', ' 3 walked')
        nine = self.SAID.replace('434', '427').replace(' 2 walked', ' 9 walked') + ''.join(f', w{n}_window' for n in range(6)) + ', …'
        one = self.SAID.replace('434', '435').replace(' 2 walked', ' 1 walked').replace(', great_sahara_toughest_15378_window', '')
        for said, code, names in (
                (self.SAID, 0, None),
                (more + ', bantu_gap_978c_window', 104, 'bantu_gap_978c_window'),
                (self.SAID.replace('east_indies_closing', 'bantu_gap_978c'), 104, 'bantu_gap_978c_window'),
                (self.SAID.replace(' 2 walked', ' 3 walked'), 104, 'were walked: 1 more;'),
                (nine, 104, 'w0_window, w1_window, w2_window, w3_window, w4_window, w5_window and 1 more'),
                (one, 104, 'great_sahara_toughest_15378_window'),
                ('Windows: of another shape', 104, 'of another shape'),
                ('', 104, 'said nothing')):
            for every in (True, False):
                with self.subTest(said=said, every=every), patch.dict(os.environ, FAKE_SAID=said):
                    seen, _, _, printed, *_ = self.run_library(['a', reader], {}, every_widening=every)
                    self.assertEqual(seen, code if every else 0, printed)
                    red = [line for line in printed.splitlines() if line.startswith('Windows red: ')]
                    self.assertEqual(len(red), int(bool(code) and every), printed)
                    if red:
                        self.assertIn(names, red[0])

    def test_a_red_test_s_exit_stands_where_no_lane_forgives_it(self):
        # A red widening leaves no row, and its window is walked for that: the red
        # is its own. A commander's line a lane forgives hides no missing row.
        reader, = runner.LAST
        more = self.SAID.replace(' 2 walked', ' 3 walked') + ', bantu_gap_978c_window'
        with patch.dict(os.environ, FAKE_SAID=more):
            seen = self.run_library(['fails', reader], {}, every_widening=True)
            self.assertEqual(seen[0], 101)
            self.assertIn('Windows red: ', seen[3])
            with patch.object(runner, 'lane_s_own', side_effect=lambda names: []):
                self.assertEqual(self.run_library(['fails', reader], {}, every_widening=True)[0], 104)
        import release_gate
        theirs = f'diff::floors::{sorted(release_gate.COMMANDERS_LINES)[0]}'
        self.assertEqual(runner.lane_s_own([theirs, 'diff::x::fails']), ['diff::x::fails'])
        self.assertIn('Windows red:', release_gate.EXIT_MEANINGS[runner.NO_ROW])
        # Nobody asks a run without the reader.
        self.assertEqual(self.run_library(['a'], {}, every_widening=True)[0], 0)

    def test_the_two_windows_with_no_widening_are_the_source_s(self):
        # Every other line of the list is a window some test of its module replays.
        import release_gate
        diff = runner.ROOT / 'crates/rondata/src/diff'
        listed = re.findall(r'^\s*w!\((\w+)::(\w+)\),$', (diff / 'coverage.rs').read_text(), re.M)
        self.assertGreater(len(listed), 400)
        bodies = {module: '\n'.join(release_gate.tests_of((diff / f'{module}.rs').read_text()).values())
                  for module in {module for module, _ in listed}}
        self.assertEqual({window for module, window in listed if f'{window}()' not in bodies[module]},
                         set(runner.NO_WIDENING))
        self.assertIsNone(runner.windows_red(self.SAID))
        # And the line is written as it is read.
        self.assertIn('"Windows: {} of {} read off their widenings\' rows, {} walked in {:.0} s, {} at once{}{}{}"',
                      (diff / 'coverage_rows.rs').read_text())

    def test_a_failing_test_is_its_own_red_and_the_rest_of_its_group_still_run(self):
        code, rows, ran, said, summary, _ = self.run_library(
            ['a', 'fails', 'c'], {'g': ['a', 'fails', 'c']})
        self.assertEqual(code, 101, said)
        self.assertEqual({n: (r['success'], r['exit'], r['not_run']) for n, r in rows.items()},
                         {'a': (True, 0, False), 'fails': (False, 101, False), 'c': (True, 0, False)})
        self.assertIn('test fails ... FAILED', said)
        self.assertIn('test c ... ok', said)
        self.assertNotIn('not run', said)

    def test_a_group_that_dies_reports_what_it_did_not_reach_as_not_run_never_green(self):
        code, rows, ran, said, summary, _ = self.run_library(
            ['a', 'dies', 'c', 'e'], {'g': ['a', 'dies', 'c', 'e']})
        self.assertNotIn(code, (0, 101), said)
        self.assertEqual([name for name, *_ in ran], ['a'])
        self.assertEqual({n: (r['success'], r['not_run']) for n, r in rows.items()},
                         {'a': (True, False), 'dies': (False, True), 'c': (False, True), 'e': (False, True)})
        for name in ('dies', 'c', 'e'):
            self.assertIn(f'not run: {name}: the process of its group g ended (exit 9) before it reported', said)
            self.assertIn(f'test {name} ... FAILED', said)
        self.assertEqual(summary['not_run'], 3)
        self.assertFalse(summary['success'])
        self.assertIn('; 3 not run', said)

    def test_a_group_that_exits_clean_one_verdict_short_is_red(self):
        # The first act of stage 1: the count of tests run equals the count
        # listed. A process that drops a listed test and exits zero is not a
        # pass for it.
        code, rows, ran, said, summary, _ = self.run_library(
            ['a', 'dropped', 'c'], {'g': ['a', 'dropped', 'c']})
        self.assertEqual(code, 125, said)
        self.assertEqual({n: (r['success'], r['exit'], r['not_run']) for n, r in rows.items()},
                         {'a': (True, 0, False), 'dropped': (False, 125, True), 'c': (True, 0, False)})
        self.assertIn('not run: dropped: the process of its group g ended (exit 0) before it reported', said)

    def test_groups_off_runs_every_test_alone(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'groups.json'
            path.write_text(json.dumps({'schema': 1, 'groups': {'g': ['a', 'b']}}))
            self.assertEqual(runner.load_groups(path, {}), {'g': ['a', 'b']})
            self.assertEqual(runner.load_groups(path, {'RON_SUITE_GROUPS': 'off'}), {})
            self.assertEqual(runner.load_groups(Path(d) / 'absent.json', {}), {})
            with self.assertRaises(ValueError):
                runner.load_groups(path, {'RON_SUITE_GROUPS': 'sometimes'})
            path.write_text(json.dumps({'schema': 1, 'groups': {'g': ['a', 'b'], 'h': ['b']}}))
            with self.assertRaisesRegex(ValueError, 'b is in two groups: g and h'):
                runner.load_groups(path, {})

    def test_a_wide_test_and_a_lone_member_are_units_of_one(self):
        units = runner.group_units(['a', 'wide', 'b', 'c', 'x'], {'g': ['a', 'wide', 'b'], 'h': ['c', 'gone']},
                                   {'wide': {'cpu': 4}}, 8)
        self.assertEqual(units, [('g', [(0, 'a'), (2, 'b')]), (None, [(1, 'wide')]), (None, [(3, 'c')]),
                                 (None, [(4, 'x')])])
        # Every selected test is in exactly one unit.
        self.assertEqual(sorted(i for _, members in units for i, _ in members), [0, 1, 2, 3, 4])

    def test_a_verdict_line_is_read_once_and_a_whole_result_covers_a_broken_line(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'log'
            clock = iter(range(10, 100))
            verdicts = runner.Verdicts(log, clock=lambda: next(clock))
            verdicts.poll()
            log.write_text('running 3 tests\ntest a ... ok\ntest b ... ')
            verdicts.poll()
            self.assertEqual(verdicts.seen, {'a': ('ok', 10)})
            with log.open('a') as sink:
                # Another writer broke b's line; libtest's result still counts three.
                sink.write('resource budget: note\nok\ntest c ... FAILED\n' + 'x' * 200000 + '\n'
                           'test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished\n'
                           '        1.00 real         2.00 user         3.00 sys\n  123  maximum resident set size\n'
                           '  456  instructions retired\n')
            verdicts.poll()
            self.assertEqual(verdicts.seen, {'a': ('ok', 10), 'c': ('FAILED', 11)})
            self.assertEqual((verdicts.result, verdicts.cpu, verdicts.rss, verdicts.instructions),
                             (('ok', 3, 0, 0), (2.0, 3.0), 123, 456))
            common = dict(reservation_mib=1, resource_timing={'wait_seconds': 0})
            rows = runner.group_rows('g', ['a', 'b', 'c'], verdicts, exit_code=0, began=9, stamp_held=True, common=common)
            self.assertEqual([(r['name'], r['success'], r['not_run']) for r in rows],
                             [('a', True, False), ('b', True, False), ('c', True, False)])
            self.assertAlmostEqual(sum(r['user'] for r in rows), 2.0)
            # The same lines from a process that did not exit zero: b has no verdict.
            rows = runner.group_rows('g', ['a', 'b', 'c'], verdicts, exit_code=101, began=9, stamp_held=True, common=common)
            self.assertEqual([(r['name'], r['success'], r['exit'], r['not_run']) for r in rows],
                             [('a', True, 0, False), ('b', False, 125, True), ('c', False, 101, False)])
            # A binary that changed under the run passes nothing.
            rows = runner.group_rows('g', ['a'], verdicts, exit_code=0, began=9, stamp_held=False, common=common)
            self.assertFalse(rows[0]['success'])

    def test_a_group_s_allowance_follows_its_members(self):
        self.assertIsNone(runner.group_timeout(['a', 'b'], {'a': 100, 'b': 10}))
        self.assertEqual(runner.group_timeout(['a', 'b'], {'a': 600, 'b': 10}), 2440)
        long = 'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned'
        self.assertEqual(runner.group_timeout(['a', long], {'a': 1}), 3600)
        self.assertEqual(runner.weights(['a', 'b', 'c'], {'a': {'elapsed': 3}}, {'a': 9, 'b': 2}), {'a': 3, 'b': 2})

    def test_a_group_s_memory_is_its_own_measured_peak_and_never_a_member_s_row(self):
        # Red first: the first whole run gave a group 1.5 times its largest
        # member's profile row, and `game:run346` (28 tests) was stopped at
        # 789 MiB against 768.
        self.assertEqual(runner.group_memory('g', {'g': 789}), (1280, runner.UNKNOWN_LIMIT_MIB))
        self.assertEqual(runner.group_memory('g', {'g': 1}), (256, runner.UNKNOWN_LIMIT_MIB))
        self.assertEqual(runner.group_memory('g', {'h': 789}), (runner.UNKNOWN_MIB, runner.UNKNOWN_LIMIT_MIB))
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'groups.json'
            path.write_text(json.dumps({'schema': 1, 'groups': {'g': ['a', 'b']}, 'memory_mib': {'g': 789}}))
            self.assertEqual(runner.load_group_memory(path), {'g': 789})
            path.write_text(json.dumps({'schema': 1, 'groups': {'g': ['a', 'b']}}))
            self.assertEqual(runner.load_group_memory(path), {})
            self.assertEqual(runner.load_group_memory(Path(d) / 'absent.json'), {})
        # Through the real process path: the members' profile rows say 1
        # byte each, and the group still reserves from its own peak.
        seen = []
        real = runner.wrapper
        def spy(directory, memory, cpu=1, limit=None, timeout=None, pool=None):
            seen.append((memory, limit))
            return real(directory, memory, cpu=cpu, limit=limit, timeout=timeout, pool=pool)
        with patch.object(runner, 'wrapper', side_effect=spy):
            code, rows, *_ = self.run_library(['a', 'b', 'c', 'd'], {'g': ['a', 'b'], 'h': ['c', 'd']},
                                              peaks={'g': 789})
        self.assertEqual(code, 0)
        self.assertEqual(sorted(seen), [(1280, runner.UNKNOWN_LIMIT_MIB), (runner.UNKNOWN_MIB, runner.UNKNOWN_LIMIT_MIB)])
        self.assertEqual({rows[n]['reservation_mib'] for n in 'ab'}, {1280})
        self.assertEqual({rows[n]['limit_mib'] for n in 'abcd'}, {runner.UNKNOWN_LIMIT_MIB})

    def test_a_group_is_told_whether_its_tests_share_a_walk_and_a_lone_test_is_told_nothing(self):
        with tempfile.TemporaryDirectory() as d:
            for asked, want in ((None, runner.SHARE_WALKS), ('on', 'on'), ('off', 'off')):
                share = Path(d) / f'share-{asked}'
                env = {'FAKE_SHARE': str(share), **({'RON_SUITE_SHARE_WALKS': asked} if asked else {})}
                with patch.dict(os.environ, env):
                    os.environ.pop('RON_SHARE_WALKS', None)
                    if not asked:
                        os.environ.pop('RON_SUITE_SHARE_WALKS', None)
                    code, *_ = self.run_library(['a', 'b', 'lone'], {'g': ['a', 'b']})
                self.assertEqual(code, 0)
                self.assertEqual(sorted(share.read_text().split('\n')[:-1]),
                                 [f'a {want}', f'b {want}', 'lone None'])
        with self.assertRaises(ValueError):
            runner.share_walks({'RON_SUITE_SHARE_WALKS': 'sometimes'})

    def test_the_groups_file_names_each_test_once_and_no_wide_test(self):
        if not runner.GROUPS.is_file():
            self.skipTest('no groups file in this tree')
        groups = runner.load_groups(runner.GROUPS, {})
        profile = json.loads(runner.PROFILE.read_text())['tests']
        self.assertTrue(groups)
        for key, tests in groups.items():
            self.assertGreater(len(tests), 1, key)
            self.assertEqual(tests, sorted(tests), key)
            for name in tests:
                self.assertEqual(runner.width(name, profile, 8), 1, name)
        # A measured peak names a group the file holds.
        self.assertLessEqual(set(runner.load_group_memory(runner.GROUPS)), set(groups))


class ExcludedPackages(unittest.TestCase):
    def test_a_package_left_to_the_booking_gate_keeps_its_binaries_out_of_the_run(self):
        # Loop 3653 (the fifty-seventh pass): the gate passes
        # `--exclude-package sim` for a lane that touches no sim path.
        manifests = {'/w/crates/sim/Cargo.toml': '[package]\nname = "sim"\n',
                     '/w/crates/rondata/Cargo.toml': '[package]\nname = "rondata"\n'}
        def row(exe, manifest, src, name, kind):
            return {'reason': 'compiler-artifact', 'executable': exe, 'manifest_path': manifest,
                    'profile': {'test': True}, 'target': {'src_path': src, 'name': name, 'kind': [kind]}}
        rows = [row('/t/sim-1', '/w/crates/sim/Cargo.toml', '/w/crates/sim/src/lib.rs', 'sim', 'lib'),
                row('/t/sweep_a_f-1', '/w/crates/sim/Cargo.toml', '/w/crates/sim/tests/sweep_a_f.rs', 'sweep_a_f', 'test'),
                row('/t/rondata-1', '/w/crates/rondata/Cargo.toml', '/w/crates/rondata/src/lib.rs', 'rondata', 'lib'),
                {'reason': 'build-script-executed', 'executable': None, 'profile': {'test': False}}]
        read = manifests.__getitem__
        kept, left = runner.kept_targets(rows, exclude=('sim',), read=read)
        self.assertEqual([exe for exe, _ in kept], ['/t/rondata-1'])
        self.assertEqual(left, [('sim', '/w/crates/sim/src/lib.rs'), ('sim', '/w/crates/sim/tests/sweep_a_f.rs')])
        kept, left = runner.kept_targets(rows, read=read)
        self.assertEqual(len(kept), 3)
        self.assertEqual(left, [])


class LastWholeGateSSeconds(unittest.TestCase):
    """The order's seconds, which one file of the host tells every gate (item 5786; the pass's reader c, C3)."""

    def setUp(self):
        room = tempfile.TemporaryDirectory()
        self.addCleanup(room.cleanup)
        self.room = Path(room.name)

    def test_a_file_that_holds_no_seconds_is_none_and_stops_no_gate(self):
        for text in ('{"seconds": null}', '{"seconds": [1, 2]}', '{"seconds": {"a": "x"}}', '{"seconds": {"a": null}}',
                     '{"seconds": {"a": true}}', '[]', 'null', ''):
            (self.room / runner.SECONDS).write_text(text)
            self.assertEqual(runner.whole_gate_seconds(self.room), {}, text)
        (self.room / runner.SECONDS).write_text('{"seconds": {"a": 1, "b": 2.5}}')
        self.assertEqual(runner.whole_gate_seconds(self.room), {'a': 1, 'b': 2.5})

    def test_a_row_s_seconds_are_less_its_wait_for_admission(self):
        rows = [dict(name='a', elapsed=100.0, resource_timing={'wait_seconds': 90.0}),
                dict(name='b', elapsed=2.0, resource_timing={'wait_seconds': 3.0}),
                dict(name='c', elapsed=5.0, resource_timing=None), dict(name='d', elapsed=None)]
        runner.keep_seconds(self.room, rows, 'a report')
        self.assertEqual(runner.whole_gate_seconds(self.room), {'a': 10.0, 'b': 0.0, 'c': 5.0})

    def run_of(self, names, standing=None):
        """`(exit, stderr)` of a green run over the tests `names`, `discover` patched to them as a rig does, in a
        directory of this case's own whose seconds file holds `standing`."""
        fake, self.runs = self.room / 'rondata-0123', getattr(self, 'runs', 0) + 1
        fake.write_text(FAKE_BINARY.replace('time.sleep(0.05)', 'pass'))
        fake.chmod(0o755)
        profile = self.room / 'profile.json'
        profile.write_text(json.dumps({'tree': 'fixture', 'tests': {}}))
        if standing is not None:
            (self.room / runner.SECONDS).write_text(standing)
        said = io.StringIO()
        with patch.dict(os.environ, {'FAKE_RAN': str(self.room / 'ran')}), patch.object(runner, 'PROFILE', profile), \
                patch.object(runner, 'discover', side_effect=[list(names), []]), \
                patch.object(runner.reads, 'ENVIRONMENT', (*runner.reads.ENVIRONMENT, 'FAKE_RAN', 'FAKE_SHARE')), \
                contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(said):
            code = runner.isolated(fake, self.room / f'out-{self.runs}', self.room, 4, groups={'g': list(names)})
        return code, said.getvalue()

    def file_of(self, many, prefix='t'):
        """The file of a whole gate over `many` tests."""
        return json.dumps({'report': 'a whole gate', 'at': 1, 'seconds': {f'{prefix}{n}': 1.5 for n in range(many)}})

    def test_a_run_of_a_few_tests_leaves_a_whole_gate_s_file_as_it_was(self):
        # Red first, as `hold.py` did on 2026-12-31: `discover` patched to 140 names over a file of 3,895.
        for many, standing in ((5, 200), (17, 20)):
            with self.subTest(many=many):
                whole = self.file_of(standing)
                code, said = self.run_of([f't{n}' for n in range(many)], whole)
                self.assertEqual((code, (self.room / runner.SECONDS).read_text()), (0, whole), said)
                self.assertIn(f'library seconds not kept: this run timed {many} tests and {self.room / runner.SECONDS} holds {standing}', said)
                self.assertEqual(said.count('\n'), 1)

    def test_a_whole_gate_writes_it_though_tests_came_went_or_were_renamed(self):
        for case, standing in {
            'none stands': None, 'unreadable': '{"seconds": {"t0"', 'as many': self.file_of(40), 'some came': self.file_of(37),
            'some went': self.file_of(43), 'all renamed': self.file_of(40, 'was'), "a rig's of a few": self.file_of(3),
        }.items():
            with self.subTest(case=case):
                (self.room / runner.SECONDS).unlink(missing_ok=True)
                names = [f't{n}' for n in range(40)]
                code, said = self.run_of(names, standing)
                self.assertEqual((code, said), (0, ''))
                self.assertEqual(set(runner.whole_gate_seconds(self.room)), set(names))
