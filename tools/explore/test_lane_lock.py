"""The launch line's lane lock, and the wait on its release (parked 758).

`tools/gamelog/winelaunch.sh`'s `ron_wine` refuses a second game while the
lock's pid is alive, and takes a stale lock over silently. Nothing waited on
a live one: item 742 chained its capture behind a hand-rolled `kill -0` loop
on another lane's pid. `RON_LANE_WAIT=<seconds>` is the wait, and these run
the function against `/usr/bin/true` with an orphaned `sleep` as the holder.

**The lane is taken before anything it shares is written** (parked 974, the
eighteenth pass). `longtrace.sh` rewrote the profile and removed
`Logs/gamelog.txt` and `rontrace.log` before `ron_wine` looked at the lock,
so a second lane launching into a running capture cleared that game's log
and was refused only afterwards. `ron_lane_take` is the lock taken by the
capture *script*, on its own pid, before its first write; `ron_wine` then
puts the game's pid beside it, and the lane is held while either lives —
which also covers the minute after the game exits in which the script is
still archiving the log. `TakeFirst` fails on the older launch line, and
`EveryScriptTakesFirst` on a capture script that writes before it takes.
"""
import os
import re
import subprocess
import tempfile
import time
import unittest
from contextlib import contextmanager
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / 'tools/gamelog/winelaunch.sh'
# The launch line wakes the display and holds it awake for the game's life
# (2026-12-21); no test may touch the real display, so every launch here is
# pointed at a caffeinate that is not there, or at `DisplayHold`'s stub.
NO_CAFFEINATE = '/nonexistent/caffeinate'


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def gone(pid):
    """Until a killed process is reaped; the minute is a ceiling on a hang."""
    until = time.monotonic() + 60
    while alive(pid) and time.monotonic() < until:
        time.sleep(0.02)


class LockFixture(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.lock = self.root / '.lane.lock'
        self.log = self.root / 'wine.log'
        self.holders = []

    def tearDown(self):
        for pid in self.holders:
            try:
                os.kill(pid, 9)
            except ProcessLookupError:
                pass
        self.tmp.cleanup()

    @contextmanager
    def taken_lane(self):
        env = dict(os.environ, RON_WINE_BIN='/usr/bin/true', RON_CAFFEINATE=NO_CAFFEINATE, RON_WINEPREFIX=str(self.root),
                   RON_LANES_ROOT=str(self.root), RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='the first lane')
        command = ['zsh', '-c', f'source {SCRIPT}; ron_lane_take; echo taken; sleep 20']
        with subprocess.Popen(command, env=env, stdout=subprocess.PIPE, text=True) as holder:
            try:
                self.assertEqual(holder.stdout.readline().strip(), 'taken')
                yield holder
            finally:
                holder.kill()

    def hold(self, seconds):
        # An orphan, not a child: a child that has exited is a zombie until
        # it is waited for, and `kill -0` still says it is alive.
        # The sleep lets go of the pipe, or `run` waits for it instead of `sh`.
        run = subprocess.run(['sh', '-c', f'sleep {seconds} >/dev/null 2>&1 </dev/null & echo $!'],
                             capture_output=True, text=True, check=True)
        pid = int(run.stdout.strip())
        self.holders.append(pid)
        # The lock's `stamp` line (parked 1180): a pid the kernel hands out
        # again under a full gate's spawning reads as stale, not as held —
        # the red 1851's offline step saw once (parked 1862).
        started = subprocess.run(['ps', '-o', 'lstart=', '-p', str(pid)], capture_output=True,
                                 text=True).stdout.strip()
        self.lock.write_text(f'{pid}\ntest since now\nstamp {pid} {started}\n')
        return pid

    def holder_pid(self):
        return self.lock.read_text().split('\n')[0]

    def launch(self, **extra):
        env = dict(os.environ, RON_WINE_BIN='/usr/bin/true', RON_CAFFEINATE=NO_CAFFEINATE, RON_WINEPREFIX=str(self.root), RON_LANES_ROOT=str(self.root),
                   RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='test')
        env.pop('RON_LANE_WAIT', None)
        env.pop('RON_LANE_FORCE', None)
        env.update(extra)
        started = time.monotonic()
        run = subprocess.run(['zsh', '-c', f'source {SCRIPT}; ron_wine {self.log}; echo "rc=$?"'],
                             env=env, capture_output=True, text=True, timeout=60)
        rc = int(run.stdout.strip().rsplit('rc=', 1)[1])
        return rc, run.stderr, time.monotonic() - started


class LaneLock(LockFixture):
    def test_a_live_lock_refuses_at_once(self):
        pid = self.hold(20)
        rc, err, _ = self.launch()
        self.assertEqual(rc, 75)
        self.assertIn(f'pid {pid}', err)
        # "At once" is that it never entered its wait, not seconds: a
        # loaded host sources the script slowly (the pass of 2026-12-20).
        self.assertNotIn('waiting', err)
        self.assertEqual(self.holder_pid(), str(pid))

    def test_a_stale_lock_is_taken_over(self):
        pid = self.hold(20)
        os.kill(pid, 9)
        gone(pid)
        self.assertFalse(alive(pid))
        rc, _, _ = self.launch()
        self.assertEqual(rc, 0)
        self.assertNotEqual(self.holder_pid(), str(pid))

    def test_the_wait_outlives_the_holder(self, wait='3600'):
        # The holder dies when the launch is seen waiting, never on a clock:
        # a two-second holder was gone before a loaded host had sourced the
        # script (the booking gate of item 4890, load 50 on 16 cores: rc 0
        # and no `waiting` line, one red gate).
        pid = self.hold(300)
        env = dict(os.environ, RON_WINE_BIN='/usr/bin/true', RON_CAFFEINATE=NO_CAFFEINATE, RON_WINEPREFIX=str(self.root),
                   RON_LANES_ROOT=str(self.root), RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='test',
                   RON_LANE_WAIT=wait)
        env.pop('RON_LANE_FORCE', None)
        err_path = self.root / 'launch.err'
        command = ['zsh', '-c', f'source {SCRIPT}; ron_wine {self.log}']
        with open(err_path, 'w') as err_file, subprocess.Popen(
                command, env=env, stdout=subprocess.DEVNULL, stderr=err_file) as proc:
            try:
                deadline = time.monotonic() + 60
                while (time.monotonic() < deadline and proc.poll() is None
                       and 'waiting' not in err_path.read_text()):
                    time.sleep(0.05)
                saw_waiting = 'waiting' in err_path.read_text()
                os.kill(pid, 9)
                rc = proc.wait(timeout=60)
            finally:
                proc.kill()
        err = err_path.read_text()
        # It was waiting when the holder died and it launched (rc 0) inside
        # the 60 s `proc.wait` bounds, which an hour's wait cannot run out
        # in: so the death ended it, not the clock, and no seconds need
        # reading (the pass of 2026-12-20; it was `< 30` s from the kill,
        # beside a 60 s wait).
        self.assertTrue(saw_waiting, err)
        self.assertEqual(rc, 0, err)
        self.assertNotEqual(self.holder_pid(), str(pid))

    def test_the_wait_expires_on_a_live_holder(self):
        pid = self.hold(20)
        rc, err, took = self.launch(RON_LANE_WAIT='2')
        self.assertEqual(rc, 75)
        self.assertIn(f'pid {pid}', err)
        self.assertGreaterEqual(took, 2)
        self.assertEqual(self.holder_pid(), str(pid))


class TakeFirst(LockFixture):
    def shell(self, body, **extra):
        env = dict(os.environ, RON_WINE_BIN='/usr/bin/true', RON_CAFFEINATE=NO_CAFFEINATE, RON_WINEPREFIX=str(self.root), RON_LANES_ROOT=str(self.root),
                   RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='test')
        env.pop('RON_LANE_WAIT', None)
        env.pop('RON_LANE_FORCE', None)
        env.update(extra)
        return subprocess.run(['zsh', '-c', f'source {SCRIPT}; {body}'],
                              env=env, capture_output=True, text=True, timeout=60)

    def test_a_take_refuses_a_live_lock_and_writes_nothing(self):
        pid = self.hold(20)
        before = self.lock.read_text()
        run = self.shell('ron_lane_take; echo "rc=$?"')
        self.assertIn('rc=75', run.stdout, run.stderr)
        self.assertIn(f'pid {pid}', run.stderr)
        self.assertEqual(self.lock.read_text(), before)

    def test_the_taker_launches_its_own_game(self):
        run = self.shell(f'ron_lane_take && ron_wine {self.log}; echo "rc=$?"')
        self.assertIn('rc=0', run.stdout, run.stderr)

    def test_a_taken_lane_refuses_another_script(self):
        with self.taken_lane():
            rc, err, _ = self.launch()
            self.assertEqual(rc, 75)
            self.assertIn('the first lane', err)
            self.assertNotIn('waiting', err)
        rc, _, _ = self.launch()
        self.assertEqual(rc, 0)

    def test_interrupted_holder_is_reaped_and_its_pipe_closed(self):
        with self.assertRaisesRegex(RuntimeError, 'interrupted'):
            with self.taken_lane() as holder:
                raise RuntimeError('interrupted')
        # Inspect the state without poll() or wait(), which could reap it here.
        self.assertIsNotNone(holder.returncode)
        self.assertTrue(holder.stdout.closed)

    def test_a_script_still_archiving_holds_the_lane(self):
        # The game is dead and its script is not: the log is being moved.
        game = self.hold(20)
        os.kill(game, 9)
        gone(game)
        script = self.hold(20)
        self.lock.write_text(f'{game}\nthe first lane since now\n{script}\n')
        rc, err, _ = self.launch()
        self.assertEqual(rc, 75)
        self.assertIn(f'pid {script}', err)


class Liveness(LockFixture):
    """A pid is a number the kernel hands out again (parked 1180, the
    twentieth pass). run426's lock named pid 15593; the game had exited and
    an unrelated `next-server` held the number, so `kill -0` said the lane
    was held and run428 was refused with no wine running. The lock carries
    each pid's start time now, and a pid that lives under another start
    time is dead for the lane. And a lock whose pids were both dead read as
    a busy lane to a worker who looked at the file, six times in one
    tranche: `ron_lane_state` says which it is."""

    def shell(self, body, **extra):
        env = dict(os.environ, RON_WINE_BIN='/usr/bin/true', RON_CAFFEINATE=NO_CAFFEINATE, RON_WINEPREFIX=str(self.root), RON_LANES_ROOT=str(self.root),
                   RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='test')
        env.pop('RON_LANE_WAIT', None)
        env.pop('RON_LANE_FORCE', None)
        env.update(extra)
        return subprocess.run(['zsh', '-c', f'source {SCRIPT}; {body}'],
                              env=env, capture_output=True, text=True, timeout=60)

    def started(self, pid):
        return subprocess.run(['ps', '-o', 'lstart=', '-p', str(pid)],
                              capture_output=True, text=True).stdout.strip()

    def test_a_recycled_pid_is_a_stale_lock(self):
        pid = self.hold(20)
        self.lock.write_text(f'{pid}\nrun426 since then\nstamp {pid} Mon Jan  1 00:00:00 2001\n')
        rc, err, _ = self.launch()
        self.assertEqual(rc, 0, err)
        self.assertNotEqual(self.holder_pid(), str(pid))

    def test_a_live_pid_under_its_own_stamp_holds(self):
        pid = self.hold(20)
        self.lock.write_text(f'{pid}\nrun426 since then\nstamp {pid} {self.started(pid)}\n')
        rc, err, _ = self.launch()
        self.assertEqual(rc, 75)
        self.assertIn(f'pid {pid}', err)

    def test_a_launch_stamps_what_it_writes(self):
        with self.taken_lane() as holder:
            text = self.lock.read_text()
            self.assertIn(f'stamp {holder.pid} {self.started(holder.pid)}', text)
            # The first three lines are what they were: a reader by line
            # number (`sed -n 1p`, `2p`, `3p`) is not moved by the stamps.
            self.assertEqual(text.split('\n')[0], str(holder.pid))
            self.assertEqual(text.split('\n')[2], str(holder.pid))

    def test_the_state_of_a_free_lane(self):
        run = self.shell('ron_lane_state; echo "state=$?"')
        self.assertEqual(run.stdout.strip().split('\n'), ['free', 'state=0'])

    def test_a_take_for_another_pid_holds_the_lane_for_it(self):
        # Parked 1234 (three reaches): the click-free runner launches
        # through a child shell, so a take on the shell's own pid was dead
        # the moment the shell exited, the lane read `stale` while the
        # runner's `finally` was still restoring the profile, and another
        # lane's long trace launched into the restore. A take names the pid
        # the lane is held for; the runner's launches carry it in
        # `RON_LANE_TAKEN` and go; another shell's refuse; and the runner
        # releases what it took, so the lane reads `free` and not `stale`.
        run = subprocess.run(['sh', '-c', 'sleep 30 >/dev/null 2>&1 </dev/null & echo $!'],
                             capture_output=True, text=True, check=True)
        pid = int(run.stdout.strip())
        self.holders.append(pid)
        run = self.shell(f'ron_lane_take {pid}; echo "rc=$?"; ron_lane_state')
        self.assertIn('rc=0', run.stdout, run.stdout + run.stderr)
        self.assertIn('held by test since', run.stdout)
        self.assertIn(f'(pid {pid}, sleep)', run.stdout)
        # Parked 1488: a held lane answers 1, so `ron_lane_state && launch`
        # launches only into a lane that would take it.
        run = self.shell('ron_lane_state; echo "state=$?"')
        self.assertIn('state=1', run.stdout, run.stdout + run.stderr)
        self.assertEqual(self.lock.read_text().split('\n')[2], str(pid))
        rc, err, _ = self.launch()
        self.assertEqual(rc, 75, err)
        rc, err, _ = self.launch(RON_LANE_TAKEN=str(pid))
        self.assertEqual(rc, 0, err)
        self.assertEqual(self.lock.read_text().split('\n')[2], str(pid))
        # The game it launched is an orphan, and holds the lane until it is reaped, which
        # a loaded host is late with (the pass of 2027-01-01's gate, load 45.6: `rc=1`, its pid `(true)`).
        gone(int(self.holder_pid()))
        run = self.shell(f'ron_lane_release {pid}; echo "rc=$?"; ron_lane_state')
        self.assertIn('rc=0', run.stdout, run.stdout + run.stderr)
        self.assertEqual(run.stdout.strip().split('\n')[-1], 'free')
        self.assertFalse(self.lock.exists())

    def test_a_take_and_a_release_answer_for_the_lock_not_the_log_line(self):
        # 5492b: `ron_lane_take` ended on its `.lane.log` append, so an
        # append that failed answered 1 with the lane held by the pid it was
        # taken for. A directory at the log's path refuses every append.
        (self.root / '.lane.log').mkdir()
        run = self.shell('ron_lane_take; echo "take=$?"; ron_lane_state > /dev/null; echo "held=$?"; '
                         'ron_lane_release; echo "release=$?"; ron_lane_state')
        self.assertEqual(run.stdout.strip().split('\n'), ['take=0', 'held=1', 'release=0', 'free'], run.stderr)

    def test_a_take_whose_lock_was_not_written_is_no_take(self):
        run = self.shell(f'RON_LANE_LOCK={self.root}/gone/.lane.lock; ron_lane_take; echo "take=$?"')
        self.assertIn('take=1', run.stdout, run.stderr)
        self.assertIn('could not write', run.stderr)

    def test_a_release_by_another_pid_leaves_the_lock(self):
        pid = self.hold(20)
        run = self.shell(f'ron_lane_release {pid + 100000}; echo "rc=$?"; ron_lane_state')
        self.assertIn('rc=1\n', run.stdout, run.stdout + run.stderr)
        self.assertTrue(self.lock.exists())

    def test_the_state_of_a_dead_holder(self):
        pid = self.hold(20)
        os.kill(pid, 9)
        gone(pid)
        run = self.shell('ron_lane_state')
        self.assertTrue(run.stdout.startswith('stale'), run.stdout + run.stderr)
        self.assertIn(str(pid), run.stdout)

    def test_the_state_of_a_recycled_pid(self):
        pid = self.hold(20)
        self.lock.write_text(f'{pid}\nrun426 since then\nstamp {pid} Mon Jan  1 00:00:00 2001\n')
        run = self.shell('ron_lane_state')
        self.assertTrue(run.stdout.startswith('stale'), run.stdout + run.stderr)
        self.assertIn('recycled', run.stdout)

    def test_the_state_of_a_held_lane(self):
        pid = self.hold(20)
        run = self.shell('ron_lane_state')
        self.assertTrue(run.stdout.startswith('held'), run.stdout + run.stderr)
        self.assertIn(f'pid {pid}', run.stdout)
        self.assertIn('test since now', run.stdout)


STUB = """#!/bin/zsh
# A stand-in for /usr/bin/caffeinate: one line per call, `<pid> <args>`, into
# the file beside it; `-w <pid>` lives while that pid does, as the real one.
print -r -- "$$ $*" >> "${0:A:h}/caffeinate.calls"
while (( $# )); do
  if [[ "$1" == -w ]]; then
    while kill -0 "$2" 2>/dev/null; do sleep 0.05; done
    exit 0
  fi
  shift
done
"""


class DisplayHold(LockFixture):
    """The launch wakes the display and holds it awake for the game's life
    (2026-12-21). After the host's reboot at 11:30 nothing kept the display
    awake; it slept at 11:50:52, and the 13:05 captures on both pool lanes
    each stalled before frame 0 twice, 600 s each, their logs ending on
    DXVK's `Using 10 compiler threads`. A third launch sat 170 s on that
    line until `caffeinate -u -t 5` woke the display at 13:31:08, and then
    ran 5,317 frames to `success`. One intervention within one run is the
    evidence. `ron_wine` now wakes the display before the game and holds it
    with `caffeinate -d -w <the game's pid>`, which cannot outlive the
    game; these run it against a stub caffeinate and a `sleep` for a game,
    and never the real display."""

    def setUp(self):
        super().setUp()
        self.stub = self.root / 'caffeinate'
        self.stub.write_text(STUB)
        self.stub.chmod(0o755)
        self.calls = self.root / 'caffeinate.calls'

    def shell(self, body, **extra):
        env = dict(os.environ, RON_WINE_BIN='/bin/sleep', RON_CAFFEINATE=str(self.stub),
                   RON_WINEPREFIX=str(self.root), RON_LANES_ROOT=str(self.root),
                   RON_LANE_LOCK=str(self.lock), RON_LANE_HOLDER='test')
        env.pop('RON_LANE_WAIT', None)
        env.pop('RON_LANE_FORCE', None)
        env.pop('RON_DISPLAY_HOLD_PID', None)
        env.update(extra)
        return subprocess.run(['zsh', '-c', f'source {SCRIPT}; {body}'],
                              env=env, capture_output=True, text=True, timeout=60)

    def call_lines(self, want, seconds=10):
        """The stub's calls, once `want` of them have landed (the wake and
        the hold are started in the background)."""
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            lines = self.calls.read_text().splitlines() if self.calls.exists() else []
            if len(lines) >= want:
                return [l.split(' ', 1) for l in lines]
            time.sleep(0.05)
        return [l.split(' ', 1) for l in (self.calls.read_text().splitlines() if self.calls.exists() else [])]

    def gone(self, pid, seconds=10):
        deadline = time.monotonic() + seconds
        while time.monotonic() < deadline:
            if not alive(pid):
                return True
            time.sleep(0.05)
        return False

    def test_the_launch_wakes_the_display_and_holds_it_for_the_games_life(self):
        run = self.shell(f'ron_wine {self.log} 1; print -r -- "game=$RON_WINE_PID hold=$RON_DISPLAY_HOLD_PID"')
        self.assertEqual(run.returncode, 0, run.stderr)
        said = dict(w.split('=', 1) for w in run.stdout.split())
        game = int(said['game'])
        self.holders.append(game)
        calls = self.call_lines(2)
        args = sorted(a for _, a in calls)
        self.assertEqual(args, sorted(['-u -t 5', f'-d -w {game}']), run.stderr)
        hold = next(int(p) for p, a in calls if a.startswith('-d -w'))
        self.assertEqual(said['hold'], str(hold), 'the shell names its hold')
        self.assertIn(f'pid {hold}', run.stderr, 'the launch says the display is held, and by whom')
        # It does not outlive the game: the one-second game ends, and the
        # hold with it.
        self.assertTrue(self.gone(game), 'the stand-in game ran on')
        self.assertTrue(self.gone(hold), 'the hold outlived the game')

    def test_a_relaunch_from_one_shell_does_not_stack_holders(self):
        # The second launch waits for the first hold to be seen, or it can
        # be let go before the stub has written its line.
        run = self.shell(f'ron_wine {self.log} 30; a=$RON_WINE_PID; '
                         f'for i in {{1..200}}; do grep -q -- "-d -w" {self.calls} 2>/dev/null && break; sleep 0.05; done; '
                         f'RON_LANE_FORCE=1 ron_wine {self.log} 30; print -r -- "$a $RON_WINE_PID"')
        self.assertEqual(run.returncode, 0, run.stderr)
        games = [int(p) for p in run.stdout.split()]
        self.holders.extend(games)
        calls = self.call_lines(4)
        holds = [int(p) for p, a in calls if a.startswith('-d -w')]
        self.assertEqual(len(holds), 2, calls)
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline and sum(map(alive, holds)) > 1:
            time.sleep(0.05)
        self.assertEqual([alive(h) for h in holds], [False, True],
                         'the first game still lives, and its hold was let go for the second')
        for g in games:
            os.kill(g, 9)
        self.assertTrue(self.gone(holds[1]))

    def test_no_caffeinate_is_a_clear_no_op(self):
        run = self.shell(f'ron_wine {self.log} 0; echo "rc=$?"', RON_CAFFEINATE=str(self.root / 'absent'))
        self.assertIn('rc=0', run.stdout, run.stderr)
        self.assertIn('no caffeinate at', run.stderr)
        self.assertIn(str(self.root / 'absent'), run.stderr)
        self.assertTrue(self.lock.read_text().split('\n')[0].isdigit(), 'the game launched regardless')
        self.assertFalse(self.calls.exists())

    def test_the_default_is_the_absolute_path(self):
        # A bare name through `posix_spawnp` cost up to 17 process creations
        # on this host (2026-12-21).
        self.assertRegex(SCRIPT.read_text(), r'RON_CAFFEINATE=\$\{RON_CAFFEINATE-/usr/bin/caffeinate\}')


class NoTestWakesTheDisplay(unittest.TestCase):
    """Every test that runs the launch line points `RON_CAFFEINATE` away
    from the real one: the launch now wakes the display, and a test that
    forgot would wake the host's on every gate."""

    def test_every_launching_test_names_its_caffeinate(self):
        launches = re.compile(r'ron_wine \{|runner\.LAUNCH\b')
        bare = []
        for path in sorted((ROOT / 'tools').rglob('test_*.py')):
            text = path.read_text()
            if launches.search(text) and 'RON_CAFFEINATE' not in text:
                bare.append(str(path.relative_to(ROOT)))
        self.assertEqual(bare, [])
        self.assertIn('RON_CAFFEINATE', (ROOT / 'tools/explore/test_unattended_capture.py').read_text())


WRITES = re.compile(
    r'perm_probe |mapstyle\.py|profile\.py|checkini\.py|seedini\.py|setlog\.py'
    r'|window\.py" (?:stage|frames)|> "\$G/|rm -f "\$G')


class EveryScriptTakesFirst(unittest.TestCase):
    def scripts(self):
        found = []
        for d in ('tools/gamelog', 'tools/fuzz'):
            for f in sorted((ROOT / d).glob('*.sh')):
                if f.name != 'winelaunch.sh' and re.search(r'^\s*ron_wine ', f.read_text(), re.M):
                    found.append(f)
        return found

    def test_the_scripts_are_found(self):
        self.assertIn('longtrace.sh', [f.name for f in self.scripts()])
        self.assertGreaterEqual(len(self.scripts()), 8)

    def test_no_script_writes_before_it_takes(self):
        late = []
        for f in self.scripts():
            code = [(i + 1, l) for i, l in enumerate(f.read_text().split('\n'))
                    if not l.lstrip().startswith('#')]
            take = next((i for i, l in code if re.match(r'\s*ron_lane_take\b', l)), None)
            write = next((i for i, l in code if WRITES.search(l)), None)
            if take is None or (write is not None and write < take):
                late.append(f'{f.relative_to(ROOT)}: takes at {take}, first write at {write}')
        self.assertEqual(late, [])


if __name__ == '__main__':
    unittest.main()
