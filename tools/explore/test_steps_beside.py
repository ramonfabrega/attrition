"""The steps that run beside a gate's release step (item 5788), on real processes.

Every case is a whole lane gate in a process of its own, `python3 <this file>
<plan>`, with a stand-in for each step's command: it says its log, waits on a
file or on nobody, and exits as the plan says. What a step waits on is a file
another writes, never a length of time, so no case rides on the host's load.
"""
import contextlib
import ctypes
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest

sys.path[:0] = [str(Path(__file__).resolve().parents[1]), str(Path(__file__).resolve().parent)]

import gates
import resource_budget
import steps_beside

WITHIN = float(os.environ.get('RON_STEPS_WITHIN', 120))  # A ceiling on a hang; no case's verdict is read off it.

STEP = r'''
import json, os, subprocess, sys, time
name, here = sys.argv[1], sys.argv[2]
plan = json.load(open(f'{here}/plan.json')).get(name, {})
def wait(path):
    while not os.path.exists(path):
        time.sleep(0.02)
def mark(word, text=''):
    with open(f'{here}/{word}-{name}.part', 'w') as f:
        f.write(str(text))
    os.rename(f'{here}/{word}-{name}.part', f'{here}/{word}-{name}')
print(f'{name} begins', flush=True)
if plan.get('grandchild'):
    mark('grandchild', subprocess.Popen(['sleep', '600'], start_new_session=True).pid)
mark('began', os.getpid())
for path in plan.get('builds', []):
    wait(f'{here}/{path}')
if 'builds' in plan:
    print('     Running unittests crates/rondata/src/lib.rs (target/release/deps/rondata-0a1b)', flush=True)
if plan.get('says red'):
    print(f"test {plan['says red']} ... FAILED", flush=True)
    mark('said-red')
for path in plan.get('wait', []):
    wait(f'{here}/{path}')
print(open(f'{here}/{name}.txt').read() if os.path.exists(f'{here}/{name}.txt') else f'{name} says its own', flush=True)
if plan.get('killed'):
    os.kill(os.getpid(), 9)
mark('ended')
sys.exit(plan.get('exit', 0))
'''

VNODE_PATHS, VNODE_PATHS_SIZE, OF_THE_PATH = 9, 2352, 152  # `PROC_PIDVNODEPATHINFO`: a process's working directory, then its root.


def standing_in(directory):
    """`{pid: command}` of each process whose working directory is `directory`, this one aside."""
    into, found = ctypes.create_string_buffer(VNODE_PATHS_SIZE), {}
    for pid, _ in steps_beside._table().values():
        if pid != os.getpid() and steps_beside.LIBPROC.proc_pidinfo(
                pid, VNODE_PATHS, ctypes.c_uint64(0), into, VNODE_PATHS_SIZE) == VNODE_PATHS_SIZE \
                and os.fsdecode(into.raw[OF_THE_PATH:].split(b'\0', 1)[0]) == os.path.realpath(directory):
            found[pid] = subprocess.run(['/bin/ps', '-o', 'command=', '-p', str(pid)], capture_output=True, text=True).stdout.strip()
    return found


def end_all_in(directory):
    """A red case leaves no process of its own behind either (pass 1260's B9: 13 stood for good): each is
    told by the case's own directory, which it was begun in, whatever mark it left or had taken from it."""
    end = time.monotonic() + WITHIN
    while standing := standing_in(directory):
        for pid in standing:
            with contextlib.suppress(ProcessLookupError):
                os.kill(pid, signal.SIGKILL)
        if time.monotonic() > end:
            raise AssertionError(f'not ended: {standing}')
        time.sleep(0.01)


OWN_TEST = 'walk::tests::a_rule_of_the_lane_s'


class FailsOnce:
    """The gate's output on a disk that is full for one write: the first that holds `word`."""

    def __init__(self, real, word):
        self.real, self.word, self.buffer, self.encoding = real, word.encode(), self, 'utf-8'

    def write(self, data):
        if self.word and self.word in (data.encode() if isinstance(data, str) else data):
            self.word = b''
            raise OSError(28, 'No space left on device')
        self.real.flush()
        self.real.buffer.write(data.encode() if isinstance(data, str) else data)
        return len(data)

    def flush(self):
        self.real.flush()


def drive(here):
    """The gate of a lane that touches the sim and the client, or a `booking` gate, its steps the
    plan's: every one is a stand-in, so what refuses a session's real booking gate is not asked."""
    import io
    from unittest.mock import patch
    with contextlib.redirect_stdout(io.StringIO()):
        import offline_tests
        import release_gate as gate
        import test_release_gate as fixtures
        from gate_fixtures import CLOCK_LOG, merge_pins_log, offline_log
    here = Path(here)
    signal.signal(signal.SIGINT, signal.default_int_handler)  # A shell's background job ignores it.
    plan = json.loads((here / 'plan.json').read_text())
    (here / 'install/Data').mkdir(parents=True)
    (here / 'install/Data/rules.xml').touch()
    (here / 'step.py').write_text(STEP)
    (here / 'clock.txt').write_text(CLOCK_LOG)
    red = plan.get('merge-pins', {}).get('exit')
    said = merge_pins_log(gate.MERGE_PINS).split('\n', 1)[1]  # What it runs, `builds` says.
    (here / 'merge-pins.txt').write_text(said.replace('... ok', '... FAILED', 1) if red else said)
    (here / 'release.txt').write_text(fixtures.RELEASE_LOG if plan.get('release', {}).get('forgiven')
                                      else fixtures.GREEN_LOG)
    if plan.get('release', {}).get('failed'):
        (here / 'release.txt').write_text(fixtures.RELEASE_LOG.replace('diff::endpoint::the_handoff_s_endpoint', OWN_TEST))
    if plan.get('write fails'):
        sys.stdout = FailsOnce(sys.stdout, plan['write fails'])
    join, hold = threading.Thread.join, steps_beside.Split.hold

    def joined(thread, *rest):
        # The gate joins a chain only once its front has ended: a step may wait on it.
        if thread.name.startswith('beside-'):
            (here / 'front-ended').touch()
        return join(thread, *rest)

    def held(split, thread):
        # A chain's thread that ends where no step of it is red.
        if plan.get('thread ends') and threading.current_thread().name.startswith('beside-clippy') \
                and (here / f"ended-{plan['thread ends']}").exists():
            sys.exit()
        # One that is halted between two of its steps.
        if plan.get('thread waits') and threading.current_thread().name.startswith('beside-clippy') \
                and (here / f"ended-{plan['thread waits']}").exists():
            (here / 'between-steps').touch()
            while not steps_beside.CHILDREN.stopped():
                time.sleep(0.02)
        return hold(split, thread)
    slot = gate.lane_release_slot

    def slot_of(**how):
        (here / 'at-slot').touch()
        return slot(**how)
    reports = gate._release_reports

    def reading(*rest):
        # The release step's own exit is behind it. `red while read` has said its red, and has done all it does of it.
        (here / 'reading').touch()
        while plan.get('red while read') and any(t.name == f"beside-{plan['red while read']}" for t in threading.enumerate()):
            time.sleep(0.02)
        return reports(*rest)
    real, began = gate.run_logged, gate._run_step

    def step_of(command, **how):
        began(command, **how)
        while plan.get('red after guard') and gate.step_name(command) == 'guard' \
                and any(t.name == f"beside-{plan['red after guard']}" for t in threading.enumerate()):
            time.sleep(0.02)

    def stand(command, *, cwd, env, check, log=None, drain=False):
        name = gate.step_name(command)
        if name == 'release':
            fixtures.write_request(env['RON_FIXTURE_AUDIT_DIR'], True)
        env = {k: v for k, v in env.items() if k != 'RON_GATE_RESOURCE_POLICY'}
        command = [sys.executable, str(here / 'step.py'), name.replace(' ', '-'), str(here)]
        if plan.get(name, {}).get('seats'):
            command = [sys.executable, str(gate.ROOT / 'tools/resource_budget.py'), '--directory', str(here / 'seats'),
                       '--cpu', '2', '--memory-mib', '1024', '--'] + command
        return real(command, cwd=here, env=env, check=check, log=log)  # Whose it is, `standing_in` tells by that.
    with patch.object(offline_tests, 'SUITES', ('alpha',)), patch.object(offline_tests, 'HEAVY_SUITES', set()), \
            patch.object(gate, 'run_logged', stand), patch.object(gate, '_REAL_RUN', stand), \
            patch.object(threading.Thread, 'join', joined), patch.object(steps_beside.Split, 'hold', held), \
            patch.object(gate, '_release_reports', reading), patch.object(gate, '_run_step', step_of), \
            patch.object(gate, 'lane_release_slot', slot_of), \
            patch.object(gate, 'host_load', return_value=1.0), patch.object(gate, 'refuse_stale_agent_worktrees'), \
            patch.object(gate, 'branch_paths', return_value=['crates/sim/src/ai/army.rs', 'crates/client/src/main.rs']), \
            patch.object(gate, 'refuse_a_bare_booking_gate'), patch.object(gate, 'bare_gate_lock', return_value=None), \
            patch.object(gate, 'row_only_edits', return_value=set()), \
            patch.object(gate, 'game_end_moves', return_value=[]):
        (here / 'offline.txt').write_text(offline_log())
        real_gate = gate.gate
        with patch.object(gate, 'gate', lambda install, **kw: real_gate(
                install, **{**kw, 'git': fixtures.UNMOVED, 'release_slots': [here / 'slot.lock']})), \
                patch.object(sys, 'argv', ['release_gate.py', str(here / 'install'), '--report-dir', str(here / 'report'),
                                           '--test-threads', '4', *(
                                               [] if plan.get('booking') else ['--lane', '--no-widen', '--tests', *fixtures.WORD])]):
            gate.main()


class StepsBeside(unittest.TestCase):
    maxDiff = None

    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.here = Path(self.directory.name)
        self.addCleanup(self.sweep)

    def sweep(self):
        end_all_in(self.here)

    def start(self, **plan):
        (self.here / 'plan.json').write_text(json.dumps({'merge-pins' if k == 'merge_pins' else k.replace('_', ' '): v for k, v in plan.items()}))
        self.log = open(self.here / 'gate.log', 'wb')
        self.addCleanup(self.log.close)
        gate = subprocess.Popen([sys.executable, os.path.abspath(__file__), str(self.here)], cwd=self.here,
                                stdout=self.log, stderr=subprocess.STDOUT)
        self.addCleanup(lambda: gate.poll() is None and gate.kill())
        return gate

    def until(self, *names, gate):
        end = time.monotonic() + WITHIN
        while not all((self.here / name).exists() for name in names):
            if gate.poll() is not None or time.monotonic() > end:
                self.fail(f'{names} not seen; the gate says:\n{self.said()}')
            time.sleep(0.02)

    def said(self):
        return (self.here / 'gate.log').read_text(errors='replace')

    def ended(self, gate):
        code = gate.wait(WITHIN)
        # Whoever a step was, no process of it is left.
        self.assertEqual(standing_in(self.here), {}, 'outlived the gate')
        return code, self.said().splitlines()

    def order(self, lines, *starts):
        """Each of `starts` opens a line, in this order."""
        at = [next((i for i, l in enumerate(lines) if l.startswith(s)), None) for s in starts]
        self.assertNotIn(None, at, f'{starts} in\n' + '\n'.join(lines))
        self.assertEqual(at, sorted(at), '\n'.join(lines))

    def read(self):
        """What `gates.py` makes of the log."""
        return gates.row(self.here / 'gate.log')

    def test_a_step_red_beside_a_release_step_that_would_pass(self):
        gate = self.start(offline=dict(wait=['began-release', 'began-clippy'], exit=7),
                          clippy=dict(wait=['never'], grandchild=True), release=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.order(lines, 'offline says' if 'offline says its own' in lines else 'offline begins',
                   'Step red: offline, exit 7; stopped for it: ', 'Gate red: offline, exit 7',
                   'Lane verdict: red in the offline step', 'Gate minutes: ', 'Gate steps: ')
        self.assertNotIn('release begins', lines)  # Nothing of the release step's, stopped or not.
        self.order(lines, 'guard begins', 'guard says its own', 'Step stopped: release')  # The step before it ended green.
        self.assertRegex('\n'.join(lines), r'(?m)^Step stopped: release; what it had said is \S+/release-tests\.log$')
        self.assertFalse((self.here / 'ended-release').exists())
        self.assertIn("returned non-zero exit status 7", lines[-1])
        self.assertFalse([l for l in lines if l.startswith(('Lane verdict: green', 'Test summary'))])
        self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_the_release_step_red_with_a_step_still_running(self):
        gate = self.start(release=dict(wait=['began-offline', 'began-clippy'], exit=9), offline=dict(wait=['go']))
        self.until('ended-release', gate=gate)
        end = time.monotonic() + WITHIN
        while 'Step red: release' not in self.said() and time.monotonic() < end:
            time.sleep(0.02)
        (self.here / 'go').touch()
        code, lines = self.ended(gate)
        self.order(lines, 'Step red: release, exit 9; still running', 'offline begins', 'Offline tests: ',
                   'guard begins', 'release begins', 'Gate red: release, exit 9')
        self.assertTrue((self.here / 'ended-offline').exists())  # A red gate says all it can of the code.
        self.assertIn('returned non-zero exit status 9', lines[-1])
        self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_both_red_and_the_first_in_time_is_the_gate_s(self):
        gate = self.start(release=dict(wait=['began-offline', 'began-clippy'], exit=9),
                          offline=dict(wait=['go'], exit=7), clippy=dict(wait=['go-on']))
        for red, then in (('release', 'go'), ('offline', 'go-on')):
            while f'Step red: {red}' not in self.said() and gate.poll() is None:
                time.sleep(0.02)
            (self.here / then).touch()
        code, lines = self.ended(gate)
        self.assertTrue((self.here / 'ended-debug').exists())  # The second red stops nothing: it is not the gate's.
        self.order(lines, 'Step red: release, exit 9', 'Step red: offline, exit 7',
                   'Gate red: release, exit 9; also red: offline')
        self.assertIn('returned non-zero exit status 9', lines[-1])

    def test_a_step_beside_that_is_killed(self):
        gate = self.start(survey=dict(wait=['began-release'], killed=True), release=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.order(lines, 'Step red: survey, exit -9; stopped for it: ', 'Gate red: survey, exit -9')
        self.assertFalse((self.here / 'began-debug').exists())  # What followed it in its chain never begins.
        self.assertIn('not reached: debug, clock', next(l for l in lines if l.startswith('Gate steps:')))

    def verdicts(self, lines):
        return [l for l in lines if l.startswith('Lane verdict:')]

    def test_a_step_beside_whose_output_is_not_written_is_red(self):
        # Pass 1256: `survey`'s write failed once, its thread died of it, `debug` never ran and the gate was green.
        gate = self.start(write_fails='survey begins', debug=dict(exit=101))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0, '\n'.join(lines))
        self.order(lines, 'Step red: survey, OSError: [Errno 28] No space left on device', 'Gate red: survey, OSError: ',
                   'Lane verdict: red in the survey step', 'Gate steps: ')
        self.assertIn('survey.log', next(l for l in lines if l.startswith('Step red: survey')))
        self.assertEqual(len(self.verdicts(lines)), 1)
        self.assertFalse((self.here / 'began-debug').exists())
        self.assertIn('not reached: debug, clock', next(l for l in lines if l.startswith('Gate steps:')))
        self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_what_stood_in_line_is_not_written_and_the_gate_is_red(self):
        # The last chain to end gives out what was held of the steps in line, on its own thread.
        gate = self.start(write_fails='guard begins', debug=dict(wait=['front-ended']), offline=dict(wait=['front-ended']))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0, '\n'.join(lines))
        self.assertTrue([l for l in lines if l.startswith('Gate red: ') and 'OSError' in l], '\n'.join(lines))
        self.assertEqual([l for l in self.verdicts(lines) if 'green' in l], [])

    def test_a_red_whose_line_is_not_written_still_stops_the_release_step(self):
        gate = self.start(write_fails='Step red: offline', offline=dict(wait=['began-release'], exit=7),
                          release=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.order(lines, 'Gate red: offline, exit 7', 'Lane verdict: red in the offline step')

    def test_a_chain_that_ends_with_a_step_unrun_and_none_red(self):
        gate = self.start(thread_ends='survey')
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0, '\n'.join(lines))
        self.assertFalse((self.here / 'began-debug').exists())
        self.order(lines, 'Gate red: debug, ', 'Lane verdict: red in the debug step', 'Gate steps: ')
        self.assertEqual(len(self.verdicts(lines)), 1)

    def test_a_step_red_beside_after_the_release_step_ended_green(self):
        gate = self.start(offline=dict(wait=['front-ended'], exit=7))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertTrue((self.here / 'ended-release').exists())
        self.order(lines, 'Step red: offline, exit 7', 'release begins', 'Test summary', 'Gate red: offline, exit 7',
                   'Lane verdict: red in the offline step')
        # The release step had ended: nothing of it is stopped, and what it said is printed. The other
        # chain may still be at `debug` and is then stopped, rightly: under a whole gate's load (46.5 on
        # 16 cores, `gate-pass-1256.log`) it was, and a case that asked for no stopped step at all was red.
        self.assertNotIn('release', next(l for l in lines if l.startswith('Step red: offline')))
        self.assertFalse([l for l in lines if l.startswith('Step stopped: release')])
        self.assertEqual(len(self.verdicts(lines)), 1)
        self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_a_release_step_forgiven_and_a_step_beside_red_after_it(self):
        gate = self.start(release=dict(forgiven=True, exit=101), offline=dict(wait=['front-ended'], exit=7))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertEqual([l.partition(',')[0] for l in self.verdicts(lines)], ['Lane verdict: red in the offline step'])

    def test_a_red_beside_after_a_forgiven_release_step_stops_the_other_chain(self):
        # Forgiven, that exit is no red, and the first in time is the chain's.
        gate = self.start(release=dict(forgiven=True, exit=101), offline=dict(wait=['front-ended'], exit=7),
                          clippy=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertTrue([l for l in lines if l == 'Step red: offline, exit 7; stopped for it: clippy'], '\n'.join(lines))
        self.order(lines, 'Step red: offline', 'Step stopped: clippy', 'Gate red: offline, exit 7')

    def test_a_release_step_forgiven_with_every_step_beside_green(self):
        gate = self.start(release=dict(forgiven=True, exit=101), offline=dict(wait=['front-ended']))
        code, lines = self.ended(gate)
        self.assertEqual(code, 0, '\n'.join(lines))
        self.assertEqual([l.partition(':')[2].partition(' (')[0] for l in self.verdicts(lines)],
                         [" red only on the commander's lines"])
        self.order(lines, 'Test summary', 'clock begins', "Lane verdict: red only on the commander's lines", 'Gate minutes: ')

    def test_a_release_step_red_by_itself_says_so_whoever_is_red_while_its_reports_are_read(self):
        """Pass 1256's D3: it was `Step stopped: release`, with its failed tests and its 137 unsaid."""
        for code, beside in ((101, 'offline'), (137, 'offline'), (101, 'merge pins'), (137, 'merge pins')):
            with self.subTest(code=code, beside=beside):
                self.empty()
                gate = self.start(booking=beside == 'merge pins', red_while_read=beside, release=dict(failed=True, exit=code),
                                  **{beside.replace(' ', '_'): dict(builds=[], wait=['reading'], exit=7)})
                ended, lines = self.ended(gate)
                self.assertNotEqual(ended, 0)
                self.order(lines, f'Step red: {beside}, exit 7', 'release begins', 'Test summary: ', f'  failed: rondata::{OWN_TEST}',
                           f'Gate red: release, exit {code}; also red: {beside}', 'Gate steps: ')
                self.assertFalse([l for l in lines if l.startswith('Step stopped: release')])
                self.assertIn(f'returned non-zero exit status {code}', lines[-1])
                self.assertTrue((self.here / 'ended-debug').exists())  # The second red stops no other chain.
                if beside == 'offline':
                    self.assertEqual(len(self.verdicts(lines)), 1)
                    self.assertIn(OWN_TEST, self.verdicts(lines)[0])
                    self.assertIn('(137)' if code == 137 else 'red', self.verdicts(lines)[0])
                    self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_a_release_step_forgiven_and_a_step_beside_red_while_its_reports_are_read(self):
        gate = self.start(red_while_read='offline', release=dict(forgiven=True, exit=101),
                          offline=dict(wait=['reading'], exit=7))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.order(lines, 'Step red: offline, exit 7', 'Test summary: ', 'Gate red: offline, exit 7')
        self.assertFalse([l for l in lines if l.startswith('Step stopped: release')])
        self.assertEqual([l.partition(',')[0] for l in self.verdicts(lines)], ['Lane verdict: red in the offline step'])

    def test_a_red_while_a_release_exit_since_forgiven_is_read_stops_what_still_runs(self):
        """Pass 1258's D5: the red stopped nobody, the exit was forgiven, and the red gate stood on clippy."""
        gate = self.start(red_while_read='offline', release=dict(forgiven=True, exit=101),
                          offline=dict(wait=['reading'], exit=7), clippy=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.order(lines, 'Step red: offline, exit 7', 'Step stopped: clippy', 'Test summary: ', 'Gate red: offline, exit 7')
        self.assertIn('Release forgiven, and the first red is offline; stopped for it: clippy', lines)
        self.assertFalse((self.here / 'began-debug').exists())
        self.assertFalse([l for l in lines if l.startswith('Step stopped: release')])
        self.assertEqual([l.partition(',')[0] for l in self.verdicts(lines)], ['Lane verdict: red in the offline step'])

    def test_a_release_step_that_ended_green_is_not_said_stopped(self):
        """Parked 5793a: a step beside red while the green step's reports were read dropped all it had said."""
        import lane_gates
        for beside in 'offline', 'merge pins':
            with self.subTest(beside=beside):
                self.empty()
                gate = self.start(booking=beside == 'merge pins', red_while_read=beside,
                                  **{beside.replace(' ', '_'): dict(builds=[], wait=['reading'], exit=7)})
                code, lines = self.ended(gate)
                self.assertNotEqual(code, 0)
                self.order(lines, f'Step red: {beside}, exit 7', 'release begins', 'Test summary: ', f'Gate red: {beside}, exit 7', 'Gate steps: ')
                self.assertFalse([l for l in lines if l.startswith('Step stopped: release')])
                self.assertNotIn('release', next(l for l in lines if l.startswith(f'Step red: {beside}')))
                run, said = {'slot_s': None, 'start': None, 'end': None}, self.said()
                lane_gates.read_summary(run, said, lane_gates.GATE_MINUTES.findall(said)[-1])
                lane_gates.finish(run)
                self.assertTrue(run['full'], run)
                if beside == 'offline':  # A booking gate's log is `gate_run.sh`'s to close.
                    self.assertTrue(self.read()['verdict'].startswith('red'), self.read())

    def test_a_green_guard_s_exit_leaves_no_release_step_behind_a_red(self):
        """The front's word of its own exit is the step's alone: what comes after it is still stopped, or never begun."""
        for booking in False, True:
            with self.subTest(booking=booking):
                self.empty()
                gate = self.start(booking=booking, **{'red after guard': 'offline'}, offline=dict(wait=['ended-guard', 'ended-debug'], exit=7))
                code, lines = self.ended(gate)
                self.assertNotEqual(code, 0)
                self.assertFalse((self.here / 'began-release').exists() or (self.here / 'began-merge-pins').exists())
                # The guard ended green: it is printed, nothing of it is stopped, and what follows it is not reached.
                self.order(lines, 'Step red: offline, exit 7', 'guard begins', 'Gate red: offline, exit 7', 'Gate steps: ')
                self.assertFalse([l for l in lines if l.startswith(('Step stopped: guard', 'Step stopped: release'))])
                self.assertIn('; not reached: ' + ('merge pins, ' if booking else '') + 'release, clock',
                              next(l for l in lines if l.startswith('Gate steps: ')))

    def test_a_release_test_red_before_the_step_was_stopped_is_named(self):
        """Pass 1258's C8: the name stood in `release-tests.log` alone, and the gate's own said nothing of it."""
        gate = self.start(booking=True, merge_pins=dict(builds=[], wait=['said-red-release'], exit=101),
                          release=dict([('says red', 'diff::x::a_release_test')], wait=['never']))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        line, = [l for l in lines if l.startswith('Step stopped: release')]
        self.assertRegex(line, r'^Step stopped: release; what it had said is \S+/release-tests\.log; red in it already: diff::x::a_release_test$')

    def test_a_step_whose_supervisor_is_dead_is_ended_with_what_it_began(self):
        """Pass 1258's D2: the dead one was in no listing, so nobody was ended and the red gate stood on its tests."""
        for signum in None, signal.SIGTERM:
            with self.subTest(signum=signum):
                self.empty()
                gate = self.start(release=dict(seats=True, wait=['never']), offline=dict(exit=7, wait=['go']))
                self.until('began-release', 'began-offline', gate=gate)
                supervisor = int(subprocess.run(['/bin/ps', '-o', 'ppid=', '-p', (self.here / 'began-release').read_text()],
                                                capture_output=True, text=True).stdout)
                said = subprocess.run(['/bin/ps', '-o', 'command=', '-p', str(supervisor)], capture_output=True, text=True).stdout
                self.assertTrue('resource_budget.py' in said and str(self.here) in said, said)
                os.kill(supervisor, signal.SIGKILL)
                while not subprocess.run(['/bin/ps', '-o', 'stat=', '-p', str(supervisor)], capture_output=True, text=True).stdout.startswith('Z'):
                    time.sleep(0.02)
                gate.send_signal(signum) if signum else (self.here / 'go').touch()
                code, lines = self.ended(gate)
                self.order(lines, 'Gate red: stopped by SIGTERM' if signum else 'Gate red: offline, exit 7')

    def empty(self):
        self.sweep()
        for left in self.here.iterdir():
            shutil.rmtree(left) if left.is_dir() else left.unlink()

    def test_the_gate_stopped_ends_its_children_and_holds_no_seat(self):
        for signum in (signal.SIGTERM, signal.SIGINT):
            with self.subTest(signum=signum):
                self.empty()
                hangs = dict(wait=['never'], grandchild=True, seats=True)
                gate = self.start(offline=hangs, clippy=hangs, release=hangs)
                self.until('began-offline', 'began-clippy', 'began-release', gate=gate)
                self.assertEqual(len(resource_budget.status(self.here / 'seats')), 6)
                gate.send_signal(signum)
                code, lines = self.ended(gate)
                self.assertEqual(code, -signum)
                self.assertEqual(resource_budget.status(self.here / 'seats'), [])
                self.order(lines, f'Gate red: stopped by {signum.name}', 'Gate steps: ')

    def test_a_green_gate_s_log_and_its_clock_alone(self):
        gate = self.start(offline=dict(wait=['began-release']), debug=dict(wait=['ended-release']),
                          release=dict(wait=['began-offline', 'ended-offline', 'began-debug']))
        code, lines = self.ended(gate)
        self.assertEqual(code, 0, '\n'.join(lines))
        # No line of one step's inside another's, and always the one order.
        # Of two chains, whichever process has exited first is printed first: `ended-offline` is written before that.
        for chain in ('offline begins', 'Offline tests: '), ('clippy begins', 'survey begins', 'debug begins'):
            self.order(lines, 'pins begins', 'fmt begins', 'Beside: offline; clippy, then survey, then debug', *chain,
                       'guard begins', 'release begins', 'clock begins', 'Gate minutes: ')
        began = [l.split()[0] for l in lines if l.endswith(' begins')]
        self.assertEqual(len(began), 9)
        self.assertGreater((self.here / 'began-clock').stat().st_mtime_ns, (self.here / 'ended-debug').stat().st_mtime_ns)
        minutes = next(l for l in lines if l.startswith('Gate minutes:'))
        self.assertRegex(minutes, r'^Gate minutes: pins 0\.\d, fmt 0\.\d, offline .*, clock 0\.\d; wall \d+\.\d, '
                                  r'with offline, clippy, survey, debug beside the rest$')
        read = self.read()
        self.assertEqual((read['steps'], read['verdict']), ('9 of 9', 'green'))
        self.assertIsNotNone(read['clock_min'])
        self.assertEqual(read['fixture_requests'], 1)

    def test_a_booking_gate_s_pins_run_beside_its_release_step_and_are_built_ahead_of_it(self):
        """Item 5792: each waits for the other to begin, and the release step for the pins' build and not their tests."""
        gate = self.start(booking=True, offline=dict(wait=['began-release']),
                          merge_pins=dict(builds=['ended-guard', 'ended-debug'], wait=['began-release']), release=dict(wait=['ended-merge-pins']))
        code, lines = self.ended(gate)
        self.assertEqual(code, 0, '\n'.join(lines))
        at = {name: (self.here / name).stat().st_mtime_ns for name in ('ended-guard', 'ended-debug', 'began-release', 'began-merge-pins')}
        self.assertLess(at['ended-guard'], at['began-merge-pins'])
        self.assertLess(at['ended-debug'], at['began-release'])
        self.order(lines, 'merge-pins begins', 'guard begins', 'release begins', 'clock begins', 'Gate minutes: ')
        self.assertRegex('\n'.join(lines), r'with offline, clippy, survey, debug, merge pins beside the rest')
        self.assertTrue([l for l in lines if l.startswith('Gate steps: 10 of 10 ran')], '\n'.join(lines))

    def test_pins_begun_when_every_other_step_beside_has_ended_hold_the_line_again(self):
        gate = self.start(booking=True, guard=dict(wait=['ended-offline', 'ended-debug']),
                          merge_pins=dict(builds=[], wait=['began-release']), release=dict(wait=['ended-merge-pins']))
        code, lines = self.ended(gate)
        self.assertEqual(code, 0, '\n'.join(lines))
        self.order(lines, 'offline begins', 'guard begins', 'merge-pins begins', 'release begins', 'clock begins')
        at = lines.index('merge-pins begins')
        self.assertFalse([l for l in lines[at:next(i for i, l in enumerate(lines) if l.startswith('test ') and i > at)] if 'release' in l and 'deps' not in l])

    def test_a_pin_red_beside_stops_the_release_step_and_is_named(self):
        gate = self.start(booking=True, merge_pins=dict(builds=[], wait=['began-release'], exit=101),
                          release=dict(wait=['never'], grandchild=True))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertFalse((self.here / 'ended-release').exists())
        self.assertRegex('\n'.join(lines), r'(?m)^Step red: merge pins, exit 101; stopped for it: .*release')
        self.order(lines, 'merge-pins begins', 'Gate red: merge pins, exit 101', 'Gate steps: ')
        import release_gate
        self.assertTrue([l for l in lines if release_gate.MERGE_PINS[0] in l and not l.startswith('test ')], '\n'.join(lines))

    def test_a_pin_red_before_its_step_was_built_begins_no_release_step(self):
        gate = self.start(booking=True, merge_pins=dict(wait=['ended-guard'], exit=101))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertFalse((self.here / 'began-release').exists())
        self.assertIn('Gate red: merge pins, exit 101', '\n'.join(lines))

    def test_a_green_guard_is_printed_whole_whatever_is_red_while_the_pins_build(self):
        """Pass 1260's B1: at every booking gate the front stands there for as long as the pins build, its guard behind it."""
        for red, plan in (('offline', dict(offline=dict(wait=['began-merge-pins', 'began-debug'], exit=7), merge_pins=dict(wait=['never'], grandchild=True))),
                          ('merge pins', dict(merge_pins=dict(wait=['ended-offline', 'began-debug'], exit=101)))):
            with self.subTest(red=red):
                self.empty()
                gate = self.start(booking=True, debug=dict(wait=['never']), **plan)
                code, lines = self.ended(gate)
                self.assertNotEqual(code, 0)
                self.order(lines, f'Step red: {red}, exit ', 'guard begins', f'Gate red: {red}, exit ', 'Gate steps: ')
                self.assertIn('guard says its own', lines)
                self.assertFalse([l for l in lines if l.startswith(('Step stopped: guard', 'Step not begun: guard'))])
                stopped = next(l for l in lines if l.startswith(f'Step red: {red}')).partition('; stopped for it: ')[2]
                self.assertEqual(stopped.split(', '), ['debug'] + (['merge pins'] if red == 'offline' else []))
                self.assertIn('; not reached: release, clock', next(l for l in lines if l.startswith('Gate steps: ')))

    def test_a_red_as_the_front_comes_to_its_next_step_stops_neither(self):
        """Between two steps there is nobody to stop: the pins are built, and the release step is not come to."""
        import io
        children, red, out = steps_beside.Children(), threading.Event(), io.StringIO()
        came_to = []

        def step(command):
            if command == 'offline':
                red.wait(WITHIN)
                raise OSError('red')
            while command == 'pins':
                children.sleep(0.02)

        def front(at, begin, exited):
            at('guard')
            print('guard says its own')
            exited(False)
            begin(['pins'], lambda: True)
            red.set()
            while not children.stopped():
                time.sleep(0.01)
            at('release')
            came_to.append('release')
        with contextlib.redirect_stdout(out), self.assertRaisesRegex(OSError, 'red'):
            steps_beside.run_beside([['offline']], step, front, name=str, children=children)
        self.assertEqual(came_to, [])
        lines = out.getvalue().splitlines()
        self.assertIn('Step red: offline, OSError: red; stopped for it: pins (not begun)', lines)  # No command of it was started.
        self.assertEqual([l for l in lines if l.startswith(('Step stopped', 'Step not begun'))], ['Step not begun: pins'])
        self.assertIn('guard says its own', lines)

    def test_a_stopped_step_s_file_is_named_where_it_is(self):
        log = self.here / 'release-tests.log'  # Put aside as a stale cache is cleaned, and the step begun.
        self.assertEqual(steps_beside.stopped_line('release', log, b'said', True), (b'', 'Step stopped: release'))
        log.touch()
        self.assertEqual(steps_beside.stopped_line('release', log, b'said', True),
                         (b'', f'Step stopped: release; what it had said is {log}'))

    def read_by_lane_gates(self):
        """What `lane_gates.py` makes of the log."""
        import lane_gates
        run, said = {'slot_s': None, 'start': None, 'end': None}, self.said()
        lane_gates.read_summary(run, said, lane_gates.GATE_MINUTES.findall(said)[-1])
        lane_gates.finish(run)
        return run

    def test_a_step_that_never_began_is_not_said_stopped(self):
        """Pass 1260's B3: a release step at its lane's slot was `Step stopped: release`, of a file that is not there."""
        import fcntl
        with open(self.here / 'slot.lock', 'w') as slot:
            fcntl.flock(slot, fcntl.LOCK_EX)
            code, lines = self.ended(self.start(offline=dict(wait=['at-slot', 'ended-debug'], exit=7)))
        self.assertNotEqual(code, 0)
        self.assertFalse((self.here / 'began-release').exists() or (self.here / 'report/release-tests.log').exists())
        self.assertIn('Step red: offline, exit 7; stopped for it: release (not begun)', lines)
        self.assertEqual([l for l in lines if l.startswith(('Step stopped', 'Step not begun'))], ['Step not begun: release'])
        # The gate's last lines say the same of it.
        for starts in 'Gate steps: ', 'Gate minutes: ':
            self.assertIn('; not reached: release, clock', next(l for l in lines if l.startswith(starts)))
        self.assertTrue(self.read()['verdict'].startswith('red'), self.read())
        self.assertEqual(self.read()['steps'], '7 of 9')
        # No file has what was said ahead of the command, and the guard ended green.
        self.order(lines, 'guard begins', 'guard says its own', 'Lane release: ', 'Step not begun: release')
        run = self.read_by_lane_gates()
        self.assertEqual((run['cut'], run['full']), (True, False))

    def test_a_chain_s_next_step_halted_before_it_began_is_not_said_stopped(self):
        code, lines = self.ended(self.start(thread_waits='clippy', offline=dict(wait=['between-steps', 'began-release'], exit=7),
                                            release=dict(wait=['never'])))
        self.assertNotEqual(code, 0)
        self.assertFalse((self.here / 'began-survey').exists())
        self.assertIn('Step red: offline, exit 7; stopped for it: survey (not begun), release', lines)
        said = [l for l in lines if l.startswith(('Step stopped', 'Step not begun'))]
        self.assertEqual(said[0], 'Step not begun: survey')
        self.assertRegex(said[1], r'^Step stopped: release; what it had said is \S+/release-tests\.log$')
        self.assertTrue((self.here / 'report/release-tests.log').exists())
        self.assertIn('; not reached: survey, debug, clock', next(l for l in lines if l.startswith('Gate steps: ')))

    def test_a_pin_red_is_named_and_nothing_is_said_of_the_release_step_by_it(self):
        """Pass 1260's B2: `is stopped for it, or never began`, over a release step printed whole."""
        for end, plan in (('green', dict(release=dict(wait=['began-merge-pins']))), ('red', dict(release=dict(failed=True, exit=101)))):
            with self.subTest(end=end):
                self.empty()
                code, lines = self.ended(self.start(booking=True, merge_pins=dict(builds=[], wait=['front-ended'], exit=101), **plan))
                self.assertNotEqual(code, 0)
                import release_gate
                line, = [l for l in lines if l.startswith('Merge pins: ')]
                self.assertRegex(line, rf'^Merge pins: red on \S*{release_gate.MERGE_PINS[0]}$')
                self.order(lines, 'Merge pins: ', 'Step red: merge pins, exit 101', 'release begins', 'Test summary: ')
                self.assertNotIn('stopped for it', next(l for l in lines if l.startswith('Step red: merge pins')))

    def test_what_stood_in_line_is_not_written_as_the_guard_runs_and_the_gate_ends(self):
        """The red of that write halted nobody, and a booking gate's front stood for good where it begins the pins."""
        gate = self.start(booking=True, write_fails='guard begins', guard=dict(wait=['ended-offline', 'ended-debug', 'go']))
        self.until('ended-offline', 'ended-debug', 'began-guard', gate=gate)
        while sum(f'{chain} begins' in self.said() for chain in ('offline', 'debug')) < 2:
            time.sleep(0.02)
        (self.here / 'go').touch()
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertTrue([l for l in lines if l.startswith('Gate red: ') and 'OSError' in l], '\n'.join(lines))
        self.assertFalse((self.here / 'began-release').exists())

    def test_a_guard_red_begins_no_pins(self):
        gate = self.start(booking=True, guard=dict(exit=9))
        code, lines = self.ended(gate)
        self.assertNotEqual(code, 0)
        self.assertFalse((self.here / 'began-merge-pins').exists() or (self.here / 'began-release').exists())
        self.assertIn('Gate red: guard, exit 9', '\n'.join(lines))


LATE = r"""
import os, signal, subprocess, sys, time
kind, here = sys.argv[1:]
def begin(name, *command):
    pid = subprocess.Popen(command or ['sleep', '600'], start_new_session=True).pid
    with open(f'{here}/{name}.part', 'w') as f:
        f.write(str(pid))
    os.rename(f'{here}/{name}.part', f'{here}/{name}')
def wait(name):
    while not os.path.exists(f'{here}/{name}'):
        time.sleep(0.01)
if kind == 'parent gone':
    # The shell has come and gone before anybody listed it.
    pid = subprocess.run(['/bin/sh', '-c', 'sleep 600 >/dev/null 2>&1 & echo $!'], stdout=subprocess.PIPE, text=True).stdout.strip()
    with open(f'{here}/late.part', 'w') as f:
        f.write(pid)
    os.rename(f'{here}/late.part', f'{here}/late')
def at_term(*_):
    if kind == 'at its end':
        begin('late')
    if kind == 'listing failed':
        begin('late')
        wait('listed')
    if kind == 'by one between':
        begin('between', sys.executable, __file__, 'between', here)
        wait('listed')
        wait('late')
    sys.exit()
if kind == 'between':
    wait('listed')
    begin('late')
    sys.exit()
signal.signal(signal.SIGTERM, at_term)
if kind == 'early':
    begin('late')
open(f'{here}/ready', 'w').close()
if kind == 'listed':
    wait('listed')
    begin('late')
while True:
    time.sleep(600)
"""


class AStepIsStopped(unittest.TestCase):
    """`stop` on a step that begins a child, in a session of its own, once it was listed (pass 1256's D5:
    12 of 12 outlived the gate). Each waits on what the other wrote, so none rides on the host's load."""

    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.here = Path(directory.name)
        self.addCleanup(self.sweep)
        (self.here / 'late.py').write_text(LATE)

    def standing(self, name='late'):
        """`name`'s pid while it is there."""
        if not (self.here / name).exists():
            return None
        pid = (self.here / name).read_text()
        said = subprocess.run(['/bin/ps', '-o', 'stat=,command=', '-p', pid], capture_output=True, text=True).stdout
        return int(pid) if said and not said.startswith('Z') and ('sleep 600' in said or str(self.here) in said) else None

    def sweep(self):
        end_all_in(self.here)

    def until(self, name):
        end = time.monotonic() + WITHIN
        while not (self.here / name).exists():
            self.assertLess(time.monotonic(), end, f'{name} not seen')
            time.sleep(0.01)

    def stopped(self, kind, *ahead, dead=False):
        """What `stop` said of a stand-in of `kind`, which has ended; `dead`, what stood ahead of it had been killed."""
        import io
        child = subprocess.Popen([*ahead, sys.executable, str(self.here / 'late.py'), kind, str(self.here)],
                                 cwd=self.here, stderr=subprocess.DEVNULL)
        self.addCleanup(lambda: child.poll() is None and child.kill())
        self.until('ready')
        if dead:
            child.send_signal(signal.SIGKILL)
            os.waitid(os.P_PID, child.pid, os.WEXITED | os.WNOWAIT)  # Dead, and not reaped.
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            steps_beside.stop(child)
        self.assertIsNotNone(child.wait(WITHIN))
        self.assertTrue((self.here / 'late').exists(), 'no child was begun')
        return said.getvalue()

    def listing(self, then):
        """Every listing `stop` takes is `then`'s to follow."""
        from unittest.mock import patch
        real = steps_beside._table

        def table():
            seen = real()
            then(seen)
            return seen
        return patch.object(steps_beside, '_table', table)

    def test_a_child_begun_after_the_listing_ends_with_its_step_under_the_supervisor(self):
        def then(_):
            (self.here / 'listed').touch()
            self.until('late')
        with self.listing(then):
            said = self.stopped('listed', sys.executable, str(Path(steps_beside.__file__).with_name('resource_budget.py')),
                                '--directory', str(self.here / 'seats'), '--cpu', '2', '--memory-mib', '1024', '--')
        self.assertIsNone(self.standing(), 'outlived its step')
        self.assertEqual(said, '')
        self.assertEqual(resource_budget.status(self.here / 'seats'), [])

    def test_a_child_begun_as_its_step_ends(self):
        # No listing ever has both: the step begins it at the TERM and is gone.
        self.assertEqual(self.stopped('at its end'), '')
        self.assertIsNone(self.standing(), 'outlived its step')

    def test_a_child_of_one_that_came_and_went_while_the_step_was_waited_for(self):
        def then(_):
            if (self.here / 'between').exists():
                (self.here / 'listed').touch()
        with self.listing(then):
            self.assertEqual(self.stopped('by one between'), '')
        self.assertIsNone(self.standing(), 'outlived its step')

    def test_a_child_whose_parent_was_gone_before_any_listing_ends_with_its_step(self):
        """Pass 1258's D3: it names a parent nobody listed. It is of the session the supervisor's child leads; a
        supervisor that lives ends that session itself, and one that is dead ends nobody."""
        for dead in False, True:
            with self.subTest(dead=dead):
                for name in ('ready', 'late'):
                    (self.here / name).unlink(missing_ok=True)
                said = self.stopped('parent gone', sys.executable, str(Path(steps_beside.__file__).with_name('resource_budget.py')),
                                    '--directory', str(self.here / 'seats'), '--cpu', '2', '--memory-mib', '1024', '--', dead=dead)
                self.assertIsNone(self.standing(), 'outlived its step')
                self.assertEqual(said, '')

    def test_a_session_led_by_a_pid_that_is_another_s_by_now_is_not_the_step_s(self):
        """No process is here: the tables are the case's, and every signal is kept and sent to nobody."""
        from unittest.mock import patch

        class Child:
            pid, returncode, kernel_id = 41, None, 500

            def poll(self):
                return self.returncode
        for its_own, ended in (500, [(41, signal.SIGTERM), (42, signal.SIGTERM)]), (600, [(41, signal.SIGTERM)]):
            with self.subTest(its_own=its_own):
                child, sent = Child(), []
                # The step leads its session; then 41 is `its_own`, and an orphan is of the session 41 leads.
                tables = [{500: (41, 9)}, {its_own: (41, 1), 601: (42, 1)}]

                def signalled(pid, signum):
                    sent.append((pid, signum))
                    child.returncode = 0
                    if pid == 42:
                        tables[:] = [{}]
                with patch.object(steps_beside, '_table', lambda: tables.pop(0) if len(tables) > 1 else tables[0]), \
                        patch.object(steps_beside, '_led_by', lambda pid: {41}), patch.object(steps_beside, '_signal', signalled):
                    steps_beside.stop(child, patience=60)
                self.assertEqual(sent, ended)

    def test_a_step_in_the_gate_s_own_session_ends_nobody_of_it(self):
        """No session but one a step's own process leads is asked: the gate's own holds every other step."""
        other = subprocess.Popen(['/bin/sh', '-c', 'sleep 600 >/dev/null 2>&1 & echo $!'], stdout=subprocess.PIPE, text=True)
        orphan = int(other.communicate()[0])
        try:
            self.stopped('early')
            self.assertIsNone(self.standing(), 'outlived its step')
            os.kill(orphan, 0)
        finally:
            os.kill(orphan, signal.SIGKILL)

    def test_a_listing_gives_no_other_thread_its_turn(self):
        """Pass 1258's GIL: each of a listing's 1,200 calls gave it up, 50 ms for 0.8 beside one busy thread."""
        began, ended, ran = [], [], []

        def busy():
            while not began:
                time.sleep(0)
            if not ended:
                ran.append(1)
        interval = sys.getswitchinterval()
        self.addCleanup(sys.setswitchinterval, interval)
        sys.setswitchinterval(60)  # No turn is taken: one is had where it is given.
        for _ in range(20):
            thread = threading.Thread(target=busy)
            thread.start()
            time.sleep(0.001)
            began.append(1)
            steps_beside._table()
            ended.append(1)
            thread.join()
            began.clear(), ended.clear()
        self.assertEqual(ran, [])

    def test_a_ps_that_fails_leaves_nobody(self):
        from unittest.mock import patch
        (self.here / 'ps').write_text('#!/bin/sh\nexit 1\n')
        (self.here / 'ps').chmod(0o755)
        with patch.dict(os.environ, PATH=f'{self.here}:{os.environ["PATH"]}'):
            self.stopped('early')
        self.assertIsNone(self.standing(), 'outlived its step')

    def test_a_listing_that_fails_is_said_and_those_after_it_still_count(self):
        failed = []

        def then(_):
            if not failed:
                failed.append(1)
                raise OSError('nobody listed')
            if (self.here / 'late').exists():
                (self.here / 'listed').touch()
        with self.listing(then):
            said = self.stopped('listing failed')
        self.assertRegex(said, r'^Stopping process \d+: 1 of \d+ listings of what it began failed, the last with '
                               r'nobody listed: one it began may outlive the gate\n$')
        self.assertIsNone(self.standing(), 'outlived its step')

    def test_every_listing_fails_and_the_step_is_ended_and_said(self):
        def then(_):
            raise OSError('nobody listed')
        with self.listing(then):
            said = self.stopped('early')
        self.assertRegex(said, r'^Stopping process \d+: (\d+) of \1 listings of what it began failed')

    def test_one_that_cannot_be_ended_is_named(self):
        # Pass 1258's D1: the line was an `IndexError`, its other half read where no listing had failed.
        import io
        from unittest.mock import patch
        signalled = steps_beside._signal
        for fails, said in (0, r'not ended: {}'), (1, r'1 of \d+ listings of what it began failed, the last with nobody listed: '
                                                      r'one it began may outlive the gate; not ended: {}'):
            with self.subTest(fails=fails):
                for name in ('ready', 'late'):
                    (self.here / name).unlink(missing_ok=True)
                child = subprocess.Popen([sys.executable, str(self.here / 'late.py'), 'early', str(self.here)], cwd=self.here)
                self.addCleanup(lambda child=child: child.poll() is None and child.kill())
                self.until('ready')
                late, listed, printed = self.standing(), [], io.StringIO()
                self.assertIsNotNone(late)

                def then(_):
                    listed.append(1)
                    if fails and len(listed) == 2:  # The first named both.
                        raise OSError('nobody listed')

                def refused(pid, signum):
                    # `late` alone is let be, as another user's would be.
                    if pid != late:
                        signalled(pid, signum)
                try:
                    with self.listing(then), patch.object(steps_beside, '_signal', refused), \
                            contextlib.redirect_stderr(printed):
                        steps_beside.stop(child, patience=0.1)
                    self.assertRegex(printed.getvalue(), rf'^Stopping process {child.pid}: {said.format(late)}\n$')
                    self.assertEqual(self.standing(), late, 'the case held nobody back')
                finally:
                    self.sweep()  # The next one's stands under the same name.

    def test_a_stop_that_raises_leaves_none_of_the_others_running(self):
        import io
        from unittest.mock import patch
        stop = steps_beside.stop
        for error in OSError('no such stop'), KeyboardInterrupt():
            with self.subTest(error=type(error).__name__):
                first, second = (subprocess.Popen(['sleep', '600']) for _ in range(2))
                for child in first, second:
                    self.addCleanup(child.wait)
                    self.addCleanup(child.kill)

                def stopping(child):
                    if child is first:
                        raise error
                    stop(child)
                children, printed = steps_beside.Children(), io.StringIO()
                children.live = {1: first, 2: second}
                with patch.object(steps_beside, 'stop', stopping), contextlib.redirect_stderr(printed):
                    if isinstance(error, Exception):
                        children.halt([1, 2])
                    else:
                        self.assertRaises(KeyboardInterrupt, children.halt, [1, 2])
                self.assertIsNotNone(second.poll(), 'the second was not stopped')
                self.assertIsNone(first.poll())
                self.assertEqual(printed.getvalue(), f'Stopping process {first.pid} failed, {type(error).__name__}: {error}: '
                                                     'it or one it began may outlive the gate\n')

    def test_a_kernel_that_lists_nobody_is_a_listing_that_failed(self):
        from unittest.mock import patch
        with patch.object(steps_beside, 'LIBPROC') as kernel:
            kernel.proc_listallpids.return_value = 0
            with self.assertRaisesRegex(OSError, 'the kernel listed 0 processes'):
                steps_beside._table()


class ARedCase(unittest.TestCase):
    """Pass 1260's B9: what a red case of this file began stood for good, 13 `while True: sleep` of a reader's and five of a lane's."""

    def red(self, of, body):
        """What a case of `of` whose `body` is red leaves standing in its own directory."""
        kept = []

        class Red(of):
            def runTest(self):
                kept.append(self.here)
                body(self)
        Red.__name__ = of.__name__
        result = unittest.TestResult()
        with tempfile.TemporaryDirectory() as elsewhere:
            other = subprocess.Popen(['sleep', '600'], cwd=elsewhere)
            try:
                Red().run(result)
                self.assertEqual([len(result.failures), len(result.errors)], [1, 0], result.errors or result.failures)
                self.assertIn('red by design', result.failures[0][1])
                self.assertIsNone(other.poll(), 'another directory\'s was ended')
            finally:
                other.kill()
                other.wait()
        said = subprocess.run(['/bin/ps', '-axo', 'pid=,command='], capture_output=True, text=True).stdout
        return [line for line in said.splitlines() if str(kept[0]) in line] + list(standing_in(kept[0]).items())

    def test_a_stand_in_whose_supervisor_is_dead_is_ended(self):
        def body(case):
            child = subprocess.Popen([sys.executable, str(Path(steps_beside.__file__).with_name('resource_budget.py')), '--directory',
                                      str(case.here / 'seats'), '--cpu', '2', '--memory-mib', '1024', '--', sys.executable,
                                      str(case.here / 'late.py'), 'early', str(case.here)], cwd=case.here, stderr=subprocess.DEVNULL)
            case.until('ready')
            child.kill()
            child.wait()
            case.fail('red by design')
        self.assertEqual(self.red(AStepIsStopped, body), [])

    def test_a_gate_s_steps_are_ended_and_those_of_a_part_before_it(self):
        def body(case):
            for part in range(2):
                case.empty()
                case.assertEqual(standing_in(case.here), {}, 'outlived its part')
                gate = case.start(offline=dict(wait=['never'], grandchild=True), release=dict(wait=['never'], seats=True))
                case.until('began-offline', 'began-release', gate=gate)
                gate.kill()
                gate.wait()
            case.fail('red by design')
        self.assertEqual(self.red(StepsBeside, body), [])


if __name__ == '__main__':
    drive(sys.argv[1])
