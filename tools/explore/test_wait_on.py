"""tools/wait_on.sh, the bounded waiter, and the pid tools/pass_acts.sh writes for it.

The pass of 2026-12-25: two builders each waited in `until ! pgrep -f
"tools/pass_acts.sh"`, each matched the other's shell, and both stood forty
hours after the acts had exited. This waiter takes a pid or a log's line,
never a name, and it always ends. No verdict here rides on the wall clock.
"""
import os
from pathlib import Path
import shutil
import signal
import subprocess
import tempfile
import time
import unittest

ROOT = Path(__file__).resolve().parents[2]
WAIT_ON = ROOT / 'tools/wait_on.sh'
ACTS = ROOT / 'tools/pass_acts.sh'
LONG = 120


class Case(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.d = Path(tmp.name).resolve()

    def child(self, *argv, **kw):
        """A process of the test's own, ended by its pid and reaped."""
        child = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, **kw)

        def end():
            if child.poll() is None:
                child.kill()
            child.communicate()
        self.addCleanup(end)
        return child

    def orphan(self, seconds):
        """A sleep whose exit leaves no zombie: its parent is gone, as a
        detached run's is. Its pid."""
        pid = int(subprocess.run(['zsh', '-c', f'sleep {seconds} >/dev/null 2>&1 & print $!'], capture_output=True,
                                 text=True, check=True).stdout)

        def end():
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
        self.addCleanup(end)
        return pid

    def until(self, condition, child):
        while child.poll() is None:
            if condition():
                return
            time.sleep(0.05)
        self.fail('never came')


class TheWaiter(Case):
    def wait_on(self, *args, **env):
        out = subprocess.run(['zsh', str(WAIT_ON), *map(str, args)], capture_output=True, text=True,
                             env=dict(os.environ, **env), timeout=LONG)
        return out.returncode, out.stdout.splitlines(), out.stderr

    def test_a_pid_is_waited_out(self):
        pid = self.orphan(2)
        code, lines, err = self.wait_on('--pid', pid)
        self.assertEqual((code, len(lines)), (0, 2), (lines, err))
        self.assertIn(f'pid {pid}', lines[0])
        self.assertIn('7200 s', lines[0])
        self.assertTrue(lines[1].startswith(f'gone: pid {pid}'), lines)

    def test_every_pid_named_is_waited_out(self):
        pids = [self.orphan(1), self.orphan(2)]
        code, lines, _ = self.wait_on('--pid', *pids, '--ceiling', 60)
        self.assertEqual(code, 0)
        self.assertTrue(lines[-1].startswith('gone: '), lines)
        for pid in pids:
            self.assertRaises(ProcessLookupError, os.kill, pid, 0)

    def test_at_its_ceiling_it_exits_3_and_names_what_stands(self):
        gone, pid = self.orphan(0), self.orphan(30)
        code, lines, _ = self.wait_on('--ceiling', 1, '--pid', gone, pid)
        self.assertEqual(code, 3)
        self.assertRegex(lines[-1], rf'^still there after \d+ s: pid {pid}$')
        os.kill(pid, 0)

    def test_a_pid_that_was_never_alive_is_said_so(self):
        done = subprocess.Popen(['true'])
        done.wait()
        code, lines, _ = self.wait_on('--pid', done.pid)
        self.assertEqual(code, 0)
        self.assertIn('was not alive', lines[-1])

    def test_a_line_is_waited_for_in_a_file_that_does_not_exist_yet(self):
        log = self.d / 'acts.log'
        waiter = self.child('zsh', str(WAIT_ON), '--line', str(log), '^== done', '--ceiling', '60')
        time.sleep(1)
        self.assertIsNone(waiter.poll())
        log.write_text('== score\nnot == done\n')
        time.sleep(1.2)
        self.assertIsNone(waiter.poll())
        with log.open('a') as f:
            f.write('== done 19:03:57 109 GB\n')
        out, _ = waiter.communicate(timeout=LONG)
        self.assertEqual(waiter.returncode, 0, out)
        self.assertEqual(out.splitlines()[-1], 'matched: == done 19:03:57 109 GB')

    def test_two_waiters_on_one_pid_both_return(self):
        # The incident's shape: the same words on both command lines.
        pid = self.orphan(2)
        line = f'zsh {WAIT_ON} --pid {pid} --ceiling 60; echo clear'
        for waiter in [self.child('zsh', '-c', line) for _ in range(2)]:
            out, _ = waiter.communicate(timeout=LONG)
            self.assertIn(f'gone: pid {pid}', out)
            self.assertTrue(out.endswith('clear\n'), out)

    def test_it_says_it_waits_as_it_waits(self):
        pid = self.orphan(4)
        code, lines, _ = self.wait_on('--pid', pid, WAIT_ON_SAY_S='1')
        self.assertEqual(code, 0)
        self.assertRegex(lines[1], rf'^waiting: pid {pid}, \d+ s$')

    def test_no_wait_is_unbounded_and_a_bad_line_is_refused(self):
        me = os.getpid()
        for args, word in ((('--pid', me, '--ceiling', 9001), '9000'), (('--pid', me, '--ceiling', 0), 'ceiling'),
                           (('--pid', me, '--ceiling', 'never'), 'ceiling'), (('--pid', me, '--ceiling'), 'ceiling'),
                           (('--pid',), 'no pid'), (('--pid', 'gate'), 'gate'), (('--pid', 0), '0'),
                           ((), 'usage'), (('--line', self.d / 'x'), 'usage'),
                           (('--line', self.d / 'x', '(['), 'regex'),
                           (('--pid', me, '--line', self.d / 'x', 'y'), 'usage')):
            code, lines, err = self.wait_on(*args)
            self.assertEqual((code, lines), (2, []), args)
            self.assertIn(word, err, args)

    def test_it_reads_no_process_by_name(self):
        code = [line for line in WAIT_ON.read_text().splitlines() if not line.startswith('#')]
        self.assertNotIn('pgrep', '\n'.join(code))


class TheActsPid(Case):
    """`pass_acts.sh` whole, over stubs: a HOME and a tree of the test's
    own, where `python3` and `cargo` are one script that notes the pid file
    and, told to, stands until the test lets it go. No act is run."""

    def setUp(self):
        super().setUp()
        self.dir, home, tools = self.d / 'pass', self.d / 'home', self.d / 'tree/tools'
        for made in (self.dir, home / '.cargo/bin', tools):
            made.mkdir(parents=True)
        shutil.copy(ACTS, tools)
        stub = ('#!/bin/zsh\n'
                f'cat {self.dir}/acts.pid >> {self.d}/seen 2>/dev/null || print none >> {self.d}/seen\n'
                f'while [[ -f {self.d}/hold ]]; do sleep 0.1; done\n')
        for path in (home / '.cargo/bin/python3', home / '.cargo/bin/cargo', tools / 'check.sh'):
            path.write_text(stub)
            path.chmod(0o755)
        (self.dir / 'rows.tsv').write_text('')
        self.pid_file = self.dir / 'acts.pid'
        self.run = lambda: self.child('zsh', str(tools / 'pass_acts.sh'), str(self.dir), 'a pass',
                                      env=dict(os.environ, HOME=str(home), RON_INSTALL=str(self.d)))

    def test_its_pid_stands_while_it_runs_and_goes_at_its_exit(self):
        acts = self.run()
        out, _ = acts.communicate(timeout=LONG)
        self.assertEqual(acts.returncode, 0, out)
        seen = (self.d / 'seen').read_text().split()
        self.assertGreater(len(seen), 10)
        self.assertEqual(set(seen), {str(acts.pid)}, 'an act ran with no pid file')
        self.assertFalse(self.pid_file.exists())
        self.assertRegex((self.dir / 'acts.log').read_text().splitlines()[-1], '^== done ')

    def test_a_run_that_is_killed_removes_it_too(self):
        for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
            (self.d / 'hold').touch()
            (self.d / 'seen').unlink(missing_ok=True)
            acts = self.run()
            self.until(self.pid_file.exists, acts)
            acts.send_signal(sig)
            (self.d / 'hold').unlink()
            out, _ = acts.communicate(timeout=LONG)
            self.assertEqual(acts.returncode, 128 + sig, out)
            self.assertFalse(self.pid_file.exists(), sig)
            self.assertNotIn('== done', (self.dir / 'acts.log').read_text())

    def test_a_run_killed_as_its_pid_file_appears_leaves_none(self):
        """The case above was red in two gates (items 5671, 5787's T4, `-15 != 143`): the file stood ahead of the
        traps, and a poll with no nap found it so in 58 runs of 60 (item 5791)."""
        for _ in range(8):
            (self.d / 'hold').touch()
            acts = self.run()
            end = time.monotonic() + LONG
            while not self.pid_file.exists() and time.monotonic() < end:
                pass
            acts.send_signal(signal.SIGTERM)
            (self.d / 'hold').unlink()
            out, _ = acts.communicate(timeout=LONG)
            self.assertEqual((acts.returncode, self.pid_file.exists()), (143, False), out)

    def test_a_later_run_s_pid_is_not_removed(self):
        (self.d / 'hold').touch()
        acts = self.run()
        self.until(self.pid_file.exists, acts)
        self.pid_file.write_text('1\n')
        (self.d / 'hold').unlink()
        acts.communicate(timeout=LONG)
        self.assertEqual(self.pid_file.read_text(), '1\n')


if __name__ == '__main__':
    unittest.main()
