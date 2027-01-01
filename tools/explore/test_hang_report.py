"""hang_report.py: a step stopped at its timeout names what was running.

Lane 5574's pre-gate (2026-12-25) hung in its offline step for 1,800 s and
printed nothing a reader could stand on; the same suite then passed in 19 s.
Every step here is a fake that sleeps, under a budget directory of its own and
a two-second timeout: one that ends before the fake has done what the case is
of proves nothing, and the step is run again under twice as long (item 5795).
What it has done is told by what the fake wrote, and never by the report under
test: one not made at its first timeout was green for that (item 5801).
"""
import contextlib
import io
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time
import unittest
import unittest.mock

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
import hang_report  # noqa: E402
import pregate  # noqa: E402
import release_gate  # noqa: E402
import resource_budget  # noqa: E402

LIBTEST = """running 4 tests
test a::done ... ok
test a::slow has been running for over 60 seconds
test a::slow_and_done has been running for over 60 seconds
test a::slow_and_done ... ok
test a::red ... FAILED
"""
UNITTEST = """test_one (test_fake.Fake.test_one) ... ok
test_two (test_fake.Fake.test_two)
What it holds. ... a line of its own
ok
test_three (test_fake.Fake.test_three) ... """


def budget(directory, *command, timeout='2'):
    return [sys.executable, str(TOOLS / 'resource_budget.py'), '--directory', str(directory), '--timeout', timeout,
            '--cpu', '1', '--memory-mib', '256', '--', *command]


class WhatHadNotFinished(unittest.TestCase):
    def test_libtest_s_slow_line_with_no_result_after_it(self):
        self.assertEqual(hang_report.unfinished(LIBTEST), ['a::slow'])
        self.assertEqual(hang_report.unfinished(LIBTEST + 'test b::last ... '), ['a::slow', 'b::last'])
        self.assertEqual(hang_report.unfinished('test a::slow has been running for over 60 seconds\n'
                                                'test result: ok. 9 passed; 0 failed\n'), [])

    def test_unittest_s_last_start_with_no_total_after_it(self):
        self.assertEqual(hang_report.unfinished(UNITTEST), ['test_fake.Fake.test_three'])
        self.assertEqual(hang_report.unfinished(UNITTEST + 'ok\n\n---\nRan 3 tests in 0.1s\n\nOK\n'), [])


class AStepStoppedAtItsTimeout(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))
        self.budget = self.dir / 'budget'

    def stopped(self, script, ready):
        """What a step said that was stopped at its timeout once `ready` of what it had said held."""
        for timeout in 2, 4, 8, 16, 32, 64:
            got = subprocess.run(budget(self.budget, 'bash', '-c', script, timeout=str(timeout)), capture_output=True, text=True)
            self.assertEqual(got.returncode, 124, got.stderr)
            if ready(got.stderr):
                break
        return got.stderr

    def test_a_test_binary_is_sampled_before_it_is_killed_and_the_host_s_leases_are_listed(self):
        (self.dir / 'fake').write_text(f'echo > {self.dir}/runs\nsleep $1\ntrue\n')  # Two commands, so the shell stays itself.
        said = self.stopped(f'(exec -a {self.dir}/deps/fake-0123456789abcdef bash {self.dir}/fake 470)',
                            lambda _: (self.dir / 'runs').exists())
        self.assertTrue((self.dir / 'runs').exists(), 'the fake never ran')
        self.assertIn(f'deps/fake-0123456789abcdef {self.dir}/fake 470', said)
        self.assertRegex(said, r'sample of \d+ \(the test binary\)')
        self.assertIn('Call graph:', said)
        self.assertIn('hang report: 1 of 20 slots held', said)
        self.assertIn('no process of this step waits for the host\'s budget', said)
        left = subprocess.run(['pgrep', '-f', f'{self.dir}/deps/fake'], capture_output=True, text=True).stdout
        self.assertEqual(left, '')

    def test_a_wait_for_the_host_s_budget_is_called_one(self):
        # The step's own child asks a budget another holds whole, and is never admitted.
        other = self.dir / 'other'
        hold = subprocess.Popen([sys.executable, str(TOOLS / 'resource_budget.py'), '--directory', str(other), '--cpu',
                                 '20', '--memory-mib', '256', '--', 'sleep', '6000'], stderr=subprocess.DEVNULL)
        self.addCleanup(hold.wait)
        self.addCleanup(hold.terminate)
        while len(resource_budget.status(other)) < 20 and hold.poll() is None:
            time.sleep(0.05)
        # Two processes, so the shell does not exec its child in its own place.
        said = self.stopped(' '.join(budget(other, 'true', timeout='600')) + '; true',
                            lambda said: 'waiting for shared admission' in said)
        self.assertRegex(said, r"this is a wait for the host's budget, and no test: process \d+")
        self.assertIn('20 of 20 slots held', said)
        self.assertIn('sleep 6000', said)

    def test_a_lent_seat_and_who_holds_it_are_listed(self):
        # A crowded host is told from a hang by who holds it, and a lent seat is none of the twenty.
        lent = resource_budget.Lease(self.budget, 0, 256, lend=2)
        lent.command = ['a lent test']
        self.assertTrue(lent.try_acquire())
        self.addCleanup(lent.close)
        by_right = resource_budget.Lease(self.budget, 3, 256)
        self.assertTrue(by_right.try_acquire())
        self.addCleanup(by_right.close)
        table = {7: (1, '00:09', 'zsh a_step')}
        with unittest.mock.patch.object(hang_report, 'sampled', return_value=[]):
            said = hang_report.lines(7, self.budget, table)
        self.assertIn('3 of 20 slots held and 2 lent:', said)
        self.assertEqual([line.split(', ')[0].split('(')[1] for line in said[4:6]], ['3 CPU', '0 CPU and 2 lent'], said)
        self.assertIn('): a lent test', said[5])

    def test_a_report_that_fails_changes_no_exit(self):
        with contextlib.redirect_stderr(io.StringIO()) as err:
            hang_report.report(-1, self.dir / 'nowhere', table=lambda: 1 / 0)
        self.assertIn('hang report: not made', err.getvalue())

    def test_the_pregate_names_the_tests_the_step_s_logs_left_open(self):
        fake = self.dir / 'fake.sh'
        fake.write_text('echo "test a::slow has been running for over 60 seconds"\n'
                        f'printf %s "{UNITTEST}" > "$RON_OFFLINE_LOGS/worker-3.log"\n'
                        'echo "Ran 2 tests in 1s" > "$RON_OFFLINE_LOGS/worker-1.log"\nsleep 47; true\n')
        (self.dir / 'Data').mkdir()
        (self.dir / 'Data/rules.xml').touch()

        def run(command, *, cwd, env, check, log):
            if release_gate.step_name(command) != 'offline':
                return subprocess.CompletedProcess(command, 0)
            return release_gate.run_logged(budget(self.budget, 'bash', str(fake)), cwd=cwd,
                                           env={**env, 'RON_GATE_RESOURCE_POLICY': ''}, check=check, log=log)
        with tempfile.TemporaryFile('w+') as out:
            kept = os.dup(1)
            try:  # `run_logged` writes the step's bytes to the descriptor's buffer
                sys.stdout.flush()
                os.dup2(out.fileno(), 1)
                code = pregate.main([], run=run, environ={**os.environ, 'RON_INSTALL': str(self.dir)}, deps=self.dir)
                sys.stdout.flush()
            finally:
                os.dup2(kept, 1)
                os.close(kept)
            out.seek(0)
            said = out.read()
        self.assertEqual(code, 1, said)
        self.assertIn('Pregate: offline was stopped at its timeout. Started and not finished: a::slow; '
                      'test_fake.Fake.test_three (worker-3.log)', said)
        self.assertNotIn('worker-1.log', said)
        self.assertIn('red on offline (its timeout)', said)


class TheOfflineWorkersLogs(unittest.TestCase):
    def test_they_stand_where_the_caller_says(self):
        with tempfile.TemporaryDirectory() as tmp:
            got = subprocess.run([sys.executable, '-c', 'import sys; sys.path.insert(0, sys.argv[1]); import offline_tests as o; '
                                  'o.worker_batches = lambda *a: [["test_split"], ["test_paths"]]; '
                                  'sys.exit(o.run_workers(3))', str(TOOLS)],
                                 env={**os.environ, 'RON_OFFLINE_LOGS': tmp}, capture_output=True, text=True)
            self.assertEqual(sorted(p.name for p in Path(tmp).glob('*.log')), ['worker-0.log', 'worker-1.log'], got.stderr[-600:])


if __name__ == '__main__':
    unittest.main()
