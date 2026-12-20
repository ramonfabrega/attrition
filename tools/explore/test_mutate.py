"""`tools/mutate.py`: one mutation on a clean tree, with teeth (parked
1391, the twenty-third pass).

The fixture is a git repository with one source file and a "walk" that
reads it: the walk fails when the source is mutated and passes when it is
not. The refusals are the shapes the tranches met — a dirty tree, a
mutation that took nothing, a source edited while the command ran.
"""
import os
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch
from io import StringIO
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import mutate  # noqa: E402

# The walk: exit 0 when the source still says `let x = 1;`.
WALK = [sys.executable, '-c',
        'import sys; sys.exit(0 if "let x = 1;" in open("src.rs").read() else 1)']
# A command that edits the source while it runs.
EDITOR = [sys.executable, '-c', 'open("src.rs", "a").write("// edited under the run\\n")']


def init_repo(d):
    subprocess.run(['git', 'init', '-q', d], check=True)
    subprocess.run(['git', '-C', d, 'config', 'user.email', 't@t'], check=True)
    subprocess.run(['git', '-C', d, 'config', 'user.name', 't'], check=True)
    (Path(d) / 'src.rs').write_text('fn f() {\n    let x = 1;\n}\n')
    subprocess.run(['git', '-C', d, 'add', '.'], check=True)
    subprocess.run(['git', '-C', d, 'commit', '-q', '-m', 'base'], check=True)


class Clock:
    """The clock `mutate.run_command` reads (`mutate.clock`), driven by the
    test: it stands still but for the jumps the test makes, each on an
    event — a line of the budget's queue read, a file a child wrote — so a
    verdict reads the order of events, never how fast the host ran them
    (the pass of 2026-12-20: these tests read the host's clock and went red
    at load 134 to 224 on 16 cores with nothing wrong in mutate.py)."""

    def __init__(self):
        self.now = 0.0
        self.pending = []

    def jump(self, seconds):
        self.now += seconds

    def jump_when(self, ready, seconds):
        """Jump `seconds` at the first reading after `ready()` holds."""
        self.pending.append((ready, seconds))

    def __call__(self):
        for entry in list(self.pending):
            if entry[0]():
                self.pending.remove(entry)
                self.now += entry[1]
        return self.now


class Mutate(unittest.TestCase):
    def drive(self, on_waiting=None, on_admitted=None):
        """Hand mutate.py a `Clock`, and call `on_waiting(clock)` or
        `on_admitted(clock)` as it reads each of the budget's two lines —
        after the line is read, so a jump in `on_waiting` falls inside the
        wait as mutate.py counts it."""
        clock = Clock()
        real_line = mutate.Queue.line

        def line(queue, text, now):
            real_line(queue, text, now)
            if on_waiting and mutate.WAITING.search(text):
                on_waiting(clock)
            elif on_admitted and mutate.ADMITTED.search(text):
                on_admitted(clock)
        self.enterContext(patch.object(mutate, 'clock', clock))
        self.enterContext(patch.object(mutate.Queue, 'line', line))
        return clock

    def watch_the_kill(self, alive, rescue):
        """Wrap `mutate.kill_tree`: whether `alive()` held the moment it
        returned is recorded, and `rescue()` ends what it left, so a
        kill that missed is red at once instead of a wait on the pipe the
        survivor holds. The order of events is the verdict: the child was
        dead when the kill returned."""
        seen = []
        real = mutate.kill_tree

        def kill_tree(pid, rounds=10):
            survivors = real(pid, rounds)
            seen.append(alive())
            if seen[-1]:
                rescue()
            return survivors
        self.enterContext(patch.object(mutate, 'kill_tree', kill_tree))
        return seen

    def test_a_command_handed_as_one_string_is_refused(self):
        # `-- $T` under zsh does not split, so a whole command arrived as
        # one argument and the run printed a traceback, not a verdict
        # (parked 1543, 1535's Loop line).
        err = StringIO()
        with patch('sys.stderr', err):
            code = mutate.main(['--root', self.d, '--edit', 'src.rs', 'let x = 1;', 'let x = 2;',
                                'python3 -c "import sys; sys.exit(1)"'])
        self.assertEqual(code, 2)
        self.assertIn('one string', err.getvalue())
        self.assertIn('refuses', err.getvalue())

    def setUp(self):
        self.d = self.enterContext(tempfile.TemporaryDirectory())
        init_repo(self.d)
        self.out = StringIO()

    def edit(self, old='let x = 1;', new='let x = 2;'):
        return lambda r: mutate.apply_edit(r, 'src.rs', old, new)

    def test_a_mutation_the_walk_holds_restores_the_tree_and_reports_the_exit(self):
        code = mutate.run(self.d, self.edit(), WALK, out=self.out)
        self.assertEqual(code, 1)
        self.assertIn('mutation: held', self.out.getvalue())
        self.assertIn('let x = 1;', (Path(self.d) / 'src.rs').read_text())
        self.assertEqual(mutate.dirty(self.d), [])

    def test_a_mutation_that_fails_nothing_says_so(self):
        # An edit the walk does not read is the "failed nothing" shape.
        code = mutate.run(self.d, self.edit('}\n', '}\n// comment\n'), WALK, out=self.out)
        self.assertEqual(code, 0)
        self.assertIn('mutation: failed nothing', self.out.getvalue())

    def test_an_ambiguous_edit_names_nth_and_nth_takes_the_one_match(self):
        # Loop 2784: `--edit` refused an ambiguous match three times and the
        # lane re-ran; `--nth N` names which occurrence, counted from one.
        (Path(self.d) / 'src.rs').write_text('fn f() { let x = 1; let x = 1; }\n')
        subprocess.run(['git', 'commit', '-qam', 'two'], cwd=self.d, check=True)
        with self.assertRaises(mutate.Refused) as cm:
            mutate.apply_edit(self.d, 'src.rs', 'let x = 1;', 'let x = 2;')
        self.assertIn('--nth', str(cm.exception))
        with self.assertRaises(mutate.Refused):
            mutate.apply_edit(self.d, 'src.rs', 'let x = 1;', 'let x = 2;', nth=3)
        mutate.apply_edit(self.d, 'src.rs', 'let x = 1;', 'let x = 2;', nth=2)
        self.assertEqual((Path(self.d) / 'src.rs').read_text(), 'fn f() { let x = 1; let x = 2; }\n')

    def test_a_batch_keeps_a_double_bar_whole_and_scores_every_break(self):
        # Loop 2965 (2946's line, the thirty-ninth pass): a shell loop over
        # `old|new` pairs split a Rust `||` in two, and four breaks of one
        # batch "passed" that held when run alone. A batch file is one
        # break a line, tab-separated, each on the restored tree.
        d = self.d
        (Path(d) / 'src.rs').write_text('fn f() {\n    let x = 1;\n    if a || b { g(); }\n}\n')
        subprocess.run(['git', '-C', d, 'commit', '-q', '-am', 'bar'], check=True)
        walk = [sys.executable, '-c',
                'import sys; s = open("src.rs").read(); sys.exit(0 if "a || b" in s and "let x = 1;" in s else 1)']
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('# one break a line\n'
                         'src.rs\ta || b\ta && b\n'
                         'src.rs\tlet x = 1;\tlet x = 2;\n'
                         'src.rs\tg();\tg(); // a break the walk never reads\n')
        out = StringIO()
        code = mutate.batch(d, str(batch), '\t', walk, out=out)
        text = out.getvalue()
        self.assertIn("batch 1/3 src.rs 'a || b': held", text)
        self.assertIn("batch 2/3 src.rs 'let x = 1;': held", text)
        self.assertIn("batch 3/3 src.rs 'g();': failed nothing", text)
        self.assertIn('batch: 3 break(s) — 2 held, 1 failed nothing, 0 refused', text)
        self.assertEqual(code, 1)
        self.assertEqual(mutate.dirty(d), [], 'the tree is restored after the batch')
        batch.write_text('src.rs\ta || b\n')
        with self.assertRaises(mutate.Refused):
            mutate.read_batch(str(batch), '\t')
        self.assertEqual(mutate.main(['--root', d, '--batch', str(batch), '--', *walk]), 2)

    def test_a_batch_refuses_a_tree_the_command_does_not_pass_before_its_first_break(self):
        # Loop 3037 (3008's line, parked 3034): a port that did not compile
        # exited 101 as a red walk does, and fifteen "held" breaks of one
        # batch were a type error. The un-mutated command runs once first.
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        red = [sys.executable, '-c', 'import sys; sys.exit(101)']
        out = StringIO()
        with self.assertRaises(mutate.Refused) as cm:
            mutate.batch(d, str(batch), '\t', red, out=out)
        self.assertIn('exits 101 on the un-mutated tree', str(cm.exception))
        self.assertNotIn('batch 1/1', out.getvalue())
        self.assertEqual(mutate.main(['--root', d, '--batch', str(batch), '--', *red]), 2)
        self.assertEqual(mutate.dirty(d), [])

    def test_a_batch_row_s_backslash_n_is_a_newline(self):
        # Loop 3048 (3038's line, parked 3035 and 3046; 3058 dropped a break
        # for it): a break whose OLD spans two lines cannot be written on
        # one tab-separated line, so `\\n` in OLD and NEW is a newline.
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tfn f() {\\n    let x = 1;\tfn f() {\\n    let x = 2;\n')
        out = StringIO()
        self.assertEqual(mutate.batch(d, str(batch), '\t', WALK, out=out), 0)
        self.assertIn('held', out.getvalue())
        self.assertEqual(mutate.dirty(d), [])

    def test_a_mutant_that_never_terminates_is_hung_and_counted_held(self):
        # Loop 3276 (att-3261's `STALLED` exit, the forty-fourth pass): a
        # mutant of `find_ordered_collision` that never terminated held one
        # `cargo test` at 100 % CPU for 100 minutes, and the lane sat on its
        # batch with nothing to wake it. A mutant past the timeout is
        # killed, printed `hung` and counted as caught.
        # The clock moves once the mutant is in its loop (it says so in a
        # file), never while two interpreters start on a loaded host.
        looping = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'looping'
        sleeper = [sys.executable, '-c',
                   'import sys,time; s=open("src.rs").read()\n'
                   'if "let x = 2;" not in s: sys.exit(0)\n'
                   f'open({str(looping)!r}, "w").close(); time.sleep(30)']
        self.drive().jump_when(looping.exists, 1000.0)
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        code = mutate.batch(d, str(batch), '\t', sleeper, out=self.out, timeout=1.0)
        self.assertEqual(code, 0)
        self.assertIn('batch 1/1 src.rs \'let x = 1;\': hung', self.out.getvalue())
        self.assertIn("'let x = 1;': hung — killed after 1 s; counted as held", self.out.getvalue())
        self.assertIn('1 held (1 hung)', self.out.getvalue())
        self.assertIn('let x = 1;', (Path(d) / 'src.rs').read_text())
        self.assertEqual(mutate.dirty(d), [])

    def _queued(self, run=0.0, mutated_exit=1, unmutated=False):
        """A command that speaks the host budget's two admission lines
        (`tools/resource_budget.py`): mutated (or always, `unmutated`), it
        waits for a slot until the test admits it (`self.admit`, a file
        `admit()` writes), runs `run` seconds and exits `mutated_exit`."""
        self.admission = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'admitted'
        code = ('import os, sys, time\n'
                + ('' if unmutated else 'if "let x = 2;" not in open("src.rs").read(): sys.exit(0)\n')
                + 'print(f"resource budget: supervisor {os.getpid()} waiting for shared admission", flush=True)\n'
                f'while not os.path.exists({str(self.admission)!r}): time.sleep(0.02)\n'
                'print(f"resource budget: supervisor {os.getpid()} admitted after 0.0 s", flush=True)\n'
                f'time.sleep({run})\n'
                f'sys.exit({mutated_exit})\n')
        return [sys.executable, '-c', code]

    def admit(self, wait):
        """An `on_waiting`: the queue stands `wait` seconds on the clock,
        then the command is admitted."""
        def on_waiting(clock):
            clock.jump(wait)
            self.admission.touch()
        return on_waiting

    def test_a_mutant_queued_for_admission_is_not_killed_as_hung(self):
        # Item 5298, the pass of 2026-12-17: a batch's timeout counted the
        # host budget's admission wait, so a mutant queued behind another
        # worktree's reservation was killed while it waited and "counted
        # as held" with no red printed, four of eleven breaks. The clock
        # stands while the budget's supervisor waits: this mutant waits
        # two timeouts for its slot and is scored by its own exit.
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        command = self._queued(run=0.1)
        self.drive(on_waiting=self.admit(2.0))
        code = mutate.batch(d, str(batch), '\t', command, out=self.out, timeout=1.0)
        self.assertEqual(code, 0)
        self.assertIn("batch 1/1 src.rs 'let x = 1;': held", self.out.getvalue())
        self.assertNotIn('hung', self.out.getvalue())
        self.assertIn('1 held, 0 failed nothing', self.out.getvalue())

    def test_a_queued_mutant_that_survives_is_scored_as_surviving(self):
        # The same queue with a mutant the walk does not catch: killed in
        # the queue it read "counted as held", the false green itself.
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        command = self._queued(run=0.1, mutated_exit=0)
        self.drive(on_waiting=self.admit(2.0))
        code = mutate.batch(d, str(batch), '\t', command, out=self.out, timeout=1.0)
        self.assertEqual(code, 1)
        self.assertIn("'let x = 1;': failed nothing", self.out.getvalue())

    def test_a_mutant_hung_after_its_admission_names_its_wait(self):
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        # Admitted after 1.5 s on the clock, then it runs past its timeout
        # (the clock jumps once its admission is read).
        command = self._queued(run=30)
        self.drive(on_waiting=self.admit(1.5), on_admitted=lambda clock: clock.jump(1000.0))
        code = mutate.batch(d, str(batch), '\t', command, out=self.out, timeout=1.0)
        self.assertEqual(code, 0)
        self.assertIn("hung — killed after 1 s, past 1.5 s waiting for admission; counted as held",
                      self.out.getvalue())

    def test_a_mutant_never_admitted_has_no_verdict(self):
        # A mutant still in the queue at the admission ceiling never ran,
        # so nothing caught it: no verdict, counted apart, the batch red.
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        command = self._queued(run=0.1)
        self.drive(on_waiting=lambda clock: clock.jump(1.2))  # and never admitted
        with patch.object(mutate, 'ADMISSION_CEILING', 1.0):
            code = mutate.batch(d, str(batch), '\t', command, out=self.out, timeout=1.0)
        self.assertEqual(code, 1)
        self.assertIn('no verdict — killed after 1 s waiting for admission, never admitted', self.out.getvalue())
        self.assertIn('0 held, 0 failed nothing, 0 refused, 1 no verdict', self.out.getvalue())
        self.assertEqual(mutate.dirty(d), [])

    def test_the_baseline_s_admission_wait_is_not_in_the_timeout(self):
        # The un-mutated run's own queue is not its length either: a
        # baseline that waited 1.5 s and ran in an instant is not killed
        # by a 1 s timeout, and says what it waited.
        command = self._queued(mutated_exit=0, unmutated=True)
        self.drive(on_waiting=self.admit(1.5))
        result = mutate.run_command(command, self.d, timeout=1.0, out=StringIO())
        self.assertEqual(result[0], 0)
        self.assertEqual(result.waited, 1.5)

    def test_the_budget_s_own_queue_stops_the_clock(self):
        # The lines above are this file's; these are the budget's. A whole
        # host's lease is held in a directory of its own, the walk runs
        # under the real supervisor behind it, and a mutant with a
        # TIMEOUT-second timeout is scored by the walk's exit.
        #
        # The teeth are HOLD > TIMEOUT on the clock mutate.py reads: the
        # hold is let go the moment mutate.py has read the supervisor's
        # `waiting` line, and the clock jumps HOLD seconds there, so a
        # clock that counted the queue kills the mutant as hung. Outside
        # the queue the clock stands still. It was the host's clock, and
        # the run outside the queue — two interpreters' start under the
        # supervisor, 0.5 s idle — spent a 1 s timeout at load 60 to 80
        # (item 5357) and a 4 s one at load 134 (the booking gate of
        # 5445-5449, the pass of 2026-12-20).
        import resource_budget as budget
        HOLD, TIMEOUT = 1000.0, 4.0
        d = self.d
        leases = self.enterContext(tempfile.TemporaryDirectory())
        walk = [sys.executable, str(Path(budget.__file__)), '--directory', leases, '--cpu', '1',
                '--memory-mib', '128', '--', *WALK]
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        held = budget.Lease(leases, budget.CPU, budget.MEMORY_MIB)
        self.addCleanup(held.close)
        real_run = mutate.run
        walls, released = [], []

        def let_go(clock):
            # Only the mutant's wait: the baseline ran free.
            if held.fds:
                clock.jump(HOLD)
                held.close()
                released.append(clock.now)
        clock = self.drive(on_waiting=let_go)

        def run(root, mutation, command, out, timeout=None):
            # The host fills as the mutant starts.
            self.assertTrue(held.try_acquire())
            began = clock()
            try:
                return real_run(root, mutation, command, out, timeout=timeout)
            finally:
                walls.append(clock() - began)
        with patch.object(mutate, 'run', run):
            code = mutate.batch(d, str(batch), '\t', walk, out=self.out, timeout=TIMEOUT)
        text = self.out.getvalue()
        self.assertIn('waiting for shared admission', text)
        self.assertRegex(text, r'resource budget: supervisor \d+ admitted after \d+\.\d s')
        self.assertIn("batch 1/1 src.rs 'let x = 1;': held", text)
        self.assertNotIn('hung', text)
        self.assertEqual(code, 0)
        # The mutant outlived its timeout on its clock and was not killed:
        # only the queue's seconds, stopped, let it.
        self.assertEqual(released, [HOLD])
        self.assertEqual(walls, [HOLD])

    def _escaper(self, sleep=20):
        """A command whose child leaves the process group the way
        `tools/resource_budget.py` starts cargo (`start_new_session`), and
        writes its pid where the test can find it; mutated, it hangs."""
        pidfile = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'grandchild.pid'
        self.addCleanup(self._reap, pidfile)
        code = ('import subprocess, sys, time\n'
                'if "let x = 2;" not in open("src.rs").read(): sys.exit(0)\n'
                f'g = subprocess.Popen([sys.executable, "-c", "import time; time.sleep({sleep})"], start_new_session=True)\n'
                f'open({str(pidfile)!r}, "w").write(str(g.pid))\n'
                'time.sleep(60)\n')
        return [sys.executable, '-c', code], pidfile

    @staticmethod
    def _pid(pidfile):
        try:
            return int(pidfile.read_text())
        except (OSError, ValueError):
            return None

    @staticmethod
    def _alive(pid):
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            return False
        state = subprocess.run(['ps', '-o', 'stat=', '-p', str(pid)], capture_output=True, text=True).stdout.strip()
        return bool(state) and not state.startswith('Z')

    def _reap(self, pidfile):
        import signal
        if pidfile.exists():
            try:
                os.kill(int(pidfile.read_text()), signal.SIGKILL)
            except ProcessLookupError:
                pass

    def test_a_hung_mutant_s_escaped_grandchild_is_killed_too(self):
        # Loop 3839 (3831's ninth mutant, the sixty-fifth pass): under
        # `zsh tools/check.sh test`, `resource_budget.py` starts cargo in a
        # session of its own, so `killpg` of the wrapper's group left the
        # test binary at 98 % CPU for 84 minutes — and mutate.py sat in
        # `communicate()` on the pipe it held, then printed `killed after
        # 600 s` once the lane killed it by hand. Every descendant dies.
        #
        # The timeout falls once the grandchild exists (its pid is written),
        # never while a loaded host starts interpreters; the verdict is the
        # order of events: the grandchild was dead when the kill returned.
        # A mutate.py that waited on its pipe instead of killing it never
        # calls the kill, and is red when the grandchild's 20 s end it.
        import signal
        command, pidfile = self._escaper(sleep=20)
        self.drive().jump_when(lambda: self._pid(pidfile) is not None, 1000.0)
        alive_at_kill = self.watch_the_kill(lambda: self._alive(self._pid(pidfile)),
                                            lambda: os.kill(self._pid(pidfile), signal.SIGKILL))
        with self.assertRaises(mutate.Hung) as cm:
            mutate.run(self.d, self.edit(), command, out=self.out, timeout=2.0)
        grandchild = self._pid(pidfile)
        self.assertEqual(alive_at_kill, [False], f'the escaped grandchild {grandchild} survived the kill')
        self.assertFalse(self._alive(grandchild), f'the escaped grandchild {grandchild} survived the timeout')
        self.assertEqual(str(cm.exception), 'killed after 2 s')
        self.assertEqual(cm.exception.survivors, [])
        self.assertEqual(mutate.dirty(self.d), [])

    def test_the_budget_wrapper_s_child_is_killed_with_it(self):
        # The row's own shape, with the real wrapper on a private lease
        # directory: `resource_budget.py -- sleep` under `--timeout`.
        #
        # The timeout falls once the wrapper's child is running (it writes
        # its pid, then becomes the sleep), so a loaded host that starts
        # the wrapper slowly cannot make the kill land before the child
        # exists. The verdict is the order of events, not seconds: the
        # child was dead when the kill returned. A mutate.py that waited on
        # the pipe the child holds never calls the kill, and is red at the
        # child's end. The child is named by its pid, not by `ps`'s argv:
        # one run of twenty at load 64 read no `sleep <tag>` for the whole
        # 30 s and was never timed out (the pass of 2026-12-20).
        import signal
        lease = self.enterContext(tempfile.TemporaryDirectory())
        pidfile = Path(self.enterContext(tempfile.TemporaryDirectory())) / 'child.pid'
        self.addCleanup(self._reap, pidfile)
        command = [sys.executable, str(ROOT / 'tools/resource_budget.py'), '--directory', lease,
                   '--cpu', '1', '--memory-mib', '128', '--',
                   'sh', '-c', f'echo $$ > {pidfile}.part && mv {pidfile}.part {pidfile} && exec sleep 30']
        clock = self.drive()
        clock.jump_when(lambda: self._pid(pidfile) is not None, 1000.0)
        alive_at_kill = self.watch_the_kill(lambda: self._alive(self._pid(pidfile)),
                                            lambda: os.kill(self._pid(pidfile), signal.SIGKILL))
        try:
            mutate.run(self.d, lambda r: mutate.apply_edit(r, 'src.rs', 'let x = 1;', 'let x = 2;'),
                       command, out=self.out, timeout=2.0)
        except mutate.Hung:
            pass
        else:
            self.fail(f'not hung: clock {clock.now}, child pid {self._pid(pidfile)}; '
                      f'output {self.out.getvalue()!r}')
        child = self._pid(pidfile)
        self.assertEqual(alive_at_kill, [False], f'the wrapper\'s child {child} outlived the kill')
        self.assertFalse(self._alive(child), f'the wrapper\'s child {child} outlived the timeout')

    def test_a_survivor_is_named_in_the_verdict_and_the_batch_count(self):
        # A descendant that outlives SIGKILL (not ours to kill, or stuck in
        # the kernel) is not called killed: the line names it, and the
        # batch still counts the mutant caught but says so.
        import signal
        command, pidfile = self._escaper(sleep=20)
        self.drive().jump_when(lambda: self._pid(pidfile) is not None, 1000.0)
        real_kill = os.kill

        def kill(pid, sig):
            if sig == signal.SIGKILL and pidfile.exists() and pid == int(pidfile.read_text()):
                return  # this one does not die
            return real_kill(pid, sig)
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        with patch.object(mutate.os, 'kill', kill):
            code = mutate.batch(d, str(batch), '\t', command, out=self.out, timeout=2.0)
        text = self.out.getvalue()
        grandchild = int(pidfile.read_text())
        self.assertIn(f"hung — killed after 2 s; 1 survived: {grandchild} (", text)
        self.assertIn('counted as held', text)
        self.assertIn('1 held (1 hung, 1 with survivors)', text)
        self.assertEqual(code, 0)

    def test_the_batch_s_baseline_pays_the_rebuild_a_mutant_pays(self):
        # Loop 3927 (3911's line): the baseline ran warm in 2.0 s, so a
        # mutant's 60 s budget had to hold its crate's compile too; the
        # batch touches its files before the un-mutated run, so that run
        # rebuilds what every mutant rebuilds.
        d = self.d
        src = Path(d) / 'src.rs'
        os.utime(src, (0, 0))
        walk = [sys.executable, '-c',
                'import os; open("mtimes.txt", "a").write(str(os.stat("src.rs").st_mtime_ns) + "\\n")']
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        out = StringIO()
        mutate.batch(d, str(batch), '\t', walk, out=out)
        first = int((Path(d) / 'mtimes.txt').read_text().splitlines()[0])
        self.assertGreater(first, 0, 'the un-mutated run saw src.rs touched, so cargo would rebuild its crate')
        self.assertIn('its 1 file(s) touched first', out.getvalue())

    def test_the_batch_s_default_timeout_is_a_multiple_of_the_unmutated_run(self):
        self.assertEqual(mutate.timeout_for(2.0), 60.0)
        self.assertEqual(mutate.timeout_for(30.0), 150.0)

    def test_a_mutant_the_command_could_not_compile_has_no_verdict(self):
        # Loop 3300 (3287's line): an empty-array pin does not type-check,
        # `cargo test` exits 101 as a red walk does, and the lane read the
        # compile error as a catch. A run whose output says the command did
        # not compile is `no verdict`, counted apart, and the batch is red.
        compiler = [sys.executable, '-c',
                    'import sys; s=open("src.rs").read()\n'
                    'if "let x = 2;" in s:\n'
                    '    sys.stderr.write("error[E0308]: mismatched types\\nerror: could not compile `sim`\\n"); sys.exit(101)\n'
                    'sys.exit(0)']
        d = self.d
        batch = Path(d) / 'breaks.tsv'
        batch.write_text('src.rs\tlet x = 1;\tlet x = 2;\n')
        code = mutate.batch(d, str(batch), '\t', compiler, out=self.out)
        self.assertEqual(code, 1)
        self.assertIn("batch 1/1 src.rs 'let x = 1;': no verdict", self.out.getvalue())
        self.assertIn('0 held, 0 failed nothing, 0 refused, 1 no verdict', self.out.getvalue())

    def test_a_signal_under_the_run_restores_the_tree(self):
        # Loop 3300's second half: a `TaskStop` on a running `mutate.py`
        # left the mutation in the tree. SIGTERM restores and exits.
        import signal, time
        d = self.d
        command = [sys.executable, str(ROOT / 'tools/mutate.py'), '--root', d,
                   '--edit', 'src.rs', 'let x = 1;', 'let x = 2;', '--',
                   sys.executable, '-c', 'import time; time.sleep(30)']
        proc = self.enterContext(subprocess.Popen(command, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True))
        self.addCleanup(proc.kill)
        # Until the mutation is in, however long a loaded host takes to get
        # there (a count of polls was a clock): the signal falls under the run.
        while 'let x = 2;' not in (Path(d) / 'src.rs').read_text() and proc.poll() is None:
            time.sleep(0.05)
        proc.send_signal(signal.SIGTERM)
        _, err = proc.communicate(timeout=10)
        self.assertIn('let x = 1;', (Path(d) / 'src.rs').read_text())
        self.assertEqual(mutate.dirty(d), [])
        self.assertIn('restored', err)

    def test_a_tree_another_cargo_is_building_is_refused_before_anything_is_written(self):
        # Item 4674: a mutation run while a backgrounded `cargo test` of the
        # same tree was still compiling was compiled into that test, which
        # then reported the mutant's numbers as its own. Cargo holds an
        # exclusive lock on its build directory's `.cargo-lock` for as long
        # as it compiles; the fixture holds the same lock.
        import fcntl
        lock = Path(self.d) / 'target/release/.cargo-lock'
        lock.parent.mkdir(parents=True)
        lock.write_text('')
        with open(lock) as held:
            fcntl.flock(held, fcntl.LOCK_EX)
            with self.assertRaises(mutate.Refused) as refused:
                mutate.run(self.d, self.edit(), WALK, out=self.out)
            self.assertIn('target/release/.cargo-lock', str(refused.exception))
            self.assertIn('let x = 1;', (Path(self.d) / 'src.rs').read_text())
        # The build over, the same mutation is scored.
        self.assertEqual(mutate.run(self.d, self.edit(), WALK, out=self.out), 1)

    def test_a_dirty_tree_is_refused_before_anything_is_written(self):
        (Path(self.d) / 'src.rs').write_text('fn f() {}\n')
        with self.assertRaises(mutate.Refused) as cm:
            mutate.run(self.d, self.edit(), WALK, out=self.out)
        self.assertIn('dirty', str(cm.exception))
        self.assertEqual((Path(self.d) / 'src.rs').read_text(), 'fn f() {}\n')

    def test_a_mutation_that_took_nothing_is_refused(self):
        with self.assertRaises(mutate.Refused) as cm:
            mutate.run(self.d, self.edit('let x = 1;', 'let x = 1;'), WALK, out=self.out)
        self.assertIn('took nothing', str(cm.exception))

    def test_a_mutated_python_source_leaves_no_bytecode_behind(self):
        # The twenty-fourth pass's own: a mutation of the same length,
        # restored inside the second it was written in, left a `.pyc`
        # whose recorded mtime and size still matched the restored
        # source — and the next, unmutated run failed on the mutant.
        d = Path(self.d)
        (d / 'mod.py').write_text('X = 1\n')
        (d / '.gitignore').write_text('__pycache__/\n')
        subprocess.run(['git', '-C', self.d, 'add', '.'], check=True)
        subprocess.run(['git', '-C', self.d, 'commit', '-q', '-m', 'a module'], check=True)
        walk = [sys.executable, '-c', 'import mod, sys; sys.exit(0 if mod.X == 1 else 1)']
        env = {k: v for k, v in os.environ.items() if k != 'PYTHONDONTWRITEBYTECODE'}
        code = mutate.run(self.d, lambda r: mutate.apply_edit(r, 'mod.py', 'X = 1', 'X = 2'), walk, out=self.out)
        self.assertEqual(code, 1)
        again = subprocess.run(walk, cwd=self.d, env=env).returncode
        self.assertEqual(again, 0, 'the restored source ran as the mutant: stale bytecode')

    def test_a_tree_that_changed_under_the_run_has_no_verdict(self):
        with self.assertRaises(mutate.Refused) as cm:
            mutate.run(self.d, self.edit(), EDITOR, out=self.out)
        self.assertIn('changed under the run', str(cm.exception))
        self.assertNotIn('mutation:', self.out.getvalue())
        # The mutated file is restored even so.
        self.assertIn('let x = 1;', (Path(self.d) / 'src.rs').read_text())

    def test_the_restored_file_is_touched_so_cargo_rebuilds(self):
        p = Path(self.d) / 'src.rs'
        old = p.stat().st_mtime - 100
        os.utime(p, (old, old))
        mutate.run(self.d, self.edit(), WALK, out=self.out)
        self.assertGreater(p.stat().st_mtime, old + 50)

    def test_the_command_line_scores_by_the_command_s_exit(self):
        code = mutate.main(['--root', self.d, '--edit', 'src.rs', 'let x = 1;', 'let x = 2;',
                            '--', *WALK])
        self.assertEqual(code, 1)
        code = mutate.main(['--root', self.d, '--edit', 'src.rs', 'nothing here', 'x', '--', *WALK])
        self.assertEqual(code, 2)


if __name__ == '__main__':
    unittest.main()
