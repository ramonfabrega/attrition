"""The click-free capture lanes, and their pool (parked 1139, items 1568, 1569).

The lane's prefix, its install copy and its profile are each a singleton a
capture writes, so a second lane is a second of each, chosen by
`RON_CAPTURE_LANE` (`tools/gamelog/lanes.sh`). What fails without the
second lane: `winelaunch.sh` launched every game into `~/wine-ron`;
`live_session.require_closed` refused while **any** game ran, so a lane-1
capture could never start beside a lane-2 one; and the runner would
stage a lane-2 capture into whatever profile it was handed. Never
launches a game: the closed-game check reads a canned `ps` and `lsof`.
"""
import contextlib
import io
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/explore'))
import live_session  # noqa: E402
import unattended_capture as runner  # noqa: E402
sys.path.insert(0, str(ROOT / 'tools/gamelog'))
import lanes  # noqa: E402

HOME = Path.home()


def shell(script, **env):
    full = {k: v for k, v in os.environ.items()
            if k not in ('RON_CAPTURE_LANE', 'RON_WINEPREFIX', 'RON_LANE_LOCK', 'RON_INSTALL', 'RON_PROFILE',
                         'RON_LANE_POOL', 'RON_LANES_ROOT', 'RON_LANES_MAX', 'RON_LANE_TAKEN')}
    full.update(env)
    return subprocess.run(['zsh', '-c', script], capture_output=True, text=True, env=full)


class TheLaneTable(unittest.TestCase):
    def test_each_lane_is_its_own_prefix_and_lock(self):
        launch = f'source {ROOT}/tools/gamelog/winelaunch.sh; print -r -- $RON_WINEPREFIX; print -r -- $RON_LANE_LOCK'
        one = shell(launch).stdout.split('\n')
        three = shell(launch, RON_CAPTURE_LANE='3').stdout.split('\n')
        self.assertEqual(one[:2], [f'{HOME}/wine-ron', f'{HOME}/wine-ron/.lane.lock'])
        self.assertEqual(three[:2], [f'{HOME}/wine-ron-3', f'{HOME}/wine-ron-3/.lane.lock'])

    def test_a_hand_set_prefix_still_wins(self):
        # The lock tests set it; a lane must not move them onto a real prefix.
        out = shell(f'source {ROOT}/tools/gamelog/winelaunch.sh; print -r -- $RON_WINEPREFIX',
                    RON_CAPTURE_LANE='2', RON_WINEPREFIX='/tmp/x').stdout
        self.assertEqual(out.strip(), '/tmp/x')

    def test_a_lane_past_the_cap_refuses(self):
        done = shell(f'source {ROOT}/tools/gamelog/winelaunch.sh || exit $?; print launched',
                     RON_CAPTURE_LANE='4')
        self.assertEqual(done.returncode, 64)
        self.assertNotIn('launched', done.stdout)
        with self.assertRaises(ValueError):
            runner.lane_paths(dict(os.environ, RON_CAPTURE_LANE='4'))
        self.assertEqual(runner.lane_paths(dict(os.environ, RON_CAPTURE_LANE='4', RON_LANES_MAX='4'))['lane'], '4')

    def test_lane_n_ignores_a_lane_one_install_and_profile(self):
        env = dict(os.environ, RON_CAPTURE_LANE='2', RON_INSTALL='/lane1/game', RON_PROFILE='/lane1/profile')
        paths = runner.lane_paths(env)
        self.assertEqual(paths['lane'], '2')
        self.assertEqual(paths['install'], HOME / 'ron-capture-lane-2/game')
        self.assertEqual(paths['profile'],
                         HOME / 'ron-capture-lane-2/AppData/Roaming/Microsoft Games/Rise of Nations')
        self.assertEqual(paths['prefixes'], [f'{HOME}/wine-ron', f'{HOME}/wine-ron-2', f'{HOME}/wine-ron-3'])
        self.assertEqual(paths['max'], 3)
        one = runner.lane_paths(dict(os.environ, RON_INSTALL='/lane1/game'))
        self.assertEqual((one['lane'], one['install']), ('1', Path('/lane1/game')))

    def test_the_runner_refuses_another_lane_s_profile_before_writing(self):
        with tempfile.TemporaryDirectory() as tmp:
            tmp = Path(tmp)
            (tmp / 'install').mkdir(); (tmp / 'profile').mkdir()
            env = dict(os.environ, RON_CAPTURE_LANE='2')
            done = subprocess.run([sys.executable, str(ROOT / 'tools/explore/unattended_capture.py'),
                                   str(tmp / 'install'), str(tmp / 'out'), str(tmp / 'profile')],
                                  capture_output=True, text=True, env=env)
            self.assertEqual(done.returncode, 2, done.stderr)
            self.assertIn('capture lane 2 runs on its own install', done.stderr)
            self.assertFalse((tmp / 'out').exists())


class TheHostsLoad(unittest.TestCase):
    """run2920 and run2921 stalled before frame 0 at a one-minute load of 87
    to 123 and ran whole at 28: a take waits for the load, bounded."""

    def wait(self, *loads):
        """`((the exit's load, the seconds waited), the sleeps, the lines)` with the load read off
        `loads` in turn, the last one standing."""
        loads, naps, said = list(loads), [], []
        got = runner.wait_for_load(load=lambda: loads.pop(0) if len(loads) > 1 else loads[0],
                                   sleep=naps.append, say=said.append)
        return got, naps, said

    def test_a_quiet_host_launches_at_once_and_says_nothing(self):
        self.assertEqual(self.wait(28.0), ((28.0, 0), [], []))
        self.assertEqual(self.wait(60.0), ((60.0, 0), [], []), 'the seven takes beside a gate ran at 27 to 50')

    def test_a_loaded_host_is_waited_on_with_a_line_a_minute(self):
        got, naps, said = self.wait(123.0, 87.0, 41.5)
        self.assertEqual((got, naps), ((41.5, 120), [60, 60]))
        self.assertEqual(len(said), 3, said)
        self.assertIn('123', said[0])
        self.assertIn('87', said[1])
        self.assertIn('launching', said[2])

    def test_after_twenty_minutes_it_launches_anyway_and_says_so(self):
        got, naps, said = self.wait(99.0)
        self.assertEqual((got, sum(naps)), ((99.0, 20 * 60), 20 * 60))
        self.assertIn('launching anyway', said[-1])
        self.assertEqual(len(said), 21)

    def test_the_wait_stands_before_the_lane_is_taken(self):
        # A take that waits holds no lane from one that would run.
        order = []

        def held(*a, **k):
            order.append('lane')
            raise BlockingIOError('held')
        for pinned in (None, '1'):
            with self.subTest(pinned=pinned), tempfile.TemporaryDirectory() as tmp:
                order.clear()
                argv = ['unattended_capture.py', '-', str(Path(tmp, 'out')), '-', '--map', '14']
                with patch.dict(os.environ, {'RON_CAPTURE_LANE': pinned} if pinned else {}), \
                        patch.dict(runner.HELD), patch.dict(runner.SCOPE), \
                        patch.object(sys, 'argv', argv), patch.object(runner.signal, 'signal'), \
                        patch.object(runner, 'launchd_manager', return_value='Aqua'), \
                        patch.object(runner, 'refused_launch_context', return_value=None), \
                        patch.object(runner, 'wait_for_load', side_effect=lambda: order.append('load') or (28.0, 0)), \
                        patch.object(runner, 'pool_lane', held), patch.object(runner, 'capture_lane', held):
                    if not pinned:
                        os.environ.pop('RON_CAPTURE_LANE', None)
                    with self.assertRaises(BlockingIOError):
                        runner.main()
                self.assertEqual(order, ['load', 'lane'])

    def launch(self, waited, idle, away='900'):
        """`main()` to the lane's door after a load wait of `waited` seconds,
        the console idle for `idle`: what it reached and what it said."""
        reached, out = [], io.StringIO()

        def held(*a, **k):
            reached.append('lane')
            raise BlockingIOError('held')
        with tempfile.TemporaryDirectory() as tmp:
            env = dict({'RON_HID_IDLE': str(idle)}, **({'RON_AWAY_SECONDS': away} if away else {}))
            with patch.dict(os.environ, env), \
                    patch.object(sys, 'argv', ['unattended_capture.py', '-', str(Path(tmp, 'out')), '-', '--map', '14']), \
                    patch.object(runner.signal, 'signal'), patch.object(runner, 'launchd_manager', return_value='Aqua'), \
                    patch.object(runner, 'refused_launch_context', return_value=None), \
                    patch.object(runner, 'wait_for_load', return_value=(41.5, waited)), \
                    patch.object(runner, 'pool_lane', held), contextlib.redirect_stdout(out):
                os.environ.pop('RON_CAPTURE_LANE', None)
                if not away:
                    os.environ.pop('RON_AWAY_SECONDS', None)
                with self.assertRaises((BlockingIOError, SystemExit)) as raised:
                    runner.main()
        return reached, getattr(raised.exception, 'code', None), out.getvalue()

    def test_a_console_touched_during_the_wait_refuses_the_launch(self):
        # DECISIONS 174 §1: the callers asked `away.sh` before the wait.
        reached, code, said = self.launch(120, 45)
        self.assertEqual((reached, code), ([], 1), said)
        # The line `waitrun.sh` reads as a failed capture at once.
        self.assertRegex(said, r'(?m)^=== capture failed: .*45 s ago.*900.*DECISIONS 174 §1')

    def test_no_reading_refuses_as_the_callers_do(self):
        reached, code, said = self.launch(120, 'none')
        self.assertEqual((reached, code), ([], 1), said)

    def test_an_idle_console_launches_after_the_wait(self):
        self.assertEqual(self.launch(120, 5000)[0], ['lane'])
        self.assertEqual(self.launch(120, 1200, away='3600')[0], [], "the threshold is the caller's")

    def test_no_wait_and_no_threshold_ask_nothing(self):
        self.assertEqual(self.launch(0, 45)[0], ['lane'])
        self.assertEqual(self.launch(120, 45, away=None)[0], ['lane'], "a person's own run at the console")

    def test_the_takes_scripts_hand_their_threshold_to_the_runner(self):
        for name in ('pass_takes.sh', 'battery_takes.sh'):
            text = (ROOT / 'tools' / name).read_text()
            self.assertIn('export RON_AWAY_SECONDS="$away"', text, name)
            self.assertRegex(text, r'tools/gamelog/away\.sh "\$away"', name)
        # In the launch's own argv, as the capture lane rides (parked 1139).
        self.assertIn('RON_AWAY_SECONDS=$RON_AWAY_SECONDS', (ROOT / 'tools/gamelog/viadriver.sh').read_text())


class ThePool(unittest.TestCase):
    """No caller names a lane (item 1569): the runner takes the first free
    one, grows one under the cap, waits at it. Lanes here are directories
    under a temporary `RON_LANES_ROOT`; `ron_wine` is never called."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.root = Path(self.tmp.name)
        env = patch.dict(os.environ, {'RON_LANES_ROOT': str(self.root), 'RON_LANES_MAX': '2',
                                      'RON_WINE_BIN': '/usr/bin/true', 'RON_INSTALL': str(self.root / 'game')})
        env.start(); self.addCleanup(env.stop)
        for k in ('RON_CAPTURE_LANE', 'RON_WINEPREFIX', 'RON_LANE_LOCK', 'RON_LANE_TAKEN', 'RON_PROFILE',
                  'RON_LANE_POOL'):
            os.environ.pop(k, None)
        self.make(1); self.make(2)

    def make(self, n, admitted=True):
        paths = runner.lane_paths(runner.lane_env(n))
        Path(paths['prefix']).mkdir(parents=True, exist_ok=True)
        paths['profile'].mkdir(parents=True, exist_ok=True)
        if admitted and n > 1:
            (paths['home'] / 'admitted').write_text('a test\n')
        return paths

    def log(self, n):
        path = Path(runner.lane_paths(runner.lane_env(n))['prefix']) / '.lane.log'
        return path.read_text() if path.exists() else ''

    def test_two_runners_take_two_lanes_and_the_takes_are_logged(self):
        with runner.pool_lane(0) as a, runner.pool_lane(0) as b:
            self.assertEqual((a['lane'], b['lane']), ('1', '2'))
            state = shell(f'source {ROOT}/tools/gamelog/winelaunch.sh; ron_lane_state',
                          RON_LANES_ROOT=str(self.root), RON_CAPTURE_LANE='2').stdout
            self.assertIn('held by pool unattended_capture', state)
        self.assertRegex(self.log(1), r' take 1 \d+ pool\n.* release 1 \d+\n')
        self.assertRegex(self.log(2), r' take 2 \d+ pool\n.* release 2 \d+\n')

    def test_a_take_with_no_recording_holds_lane_1_or_waits(self):
        # Parked 4903a (the pass of 2026-12-01): pool lane 2 started
        # another game from run1814b's staged line, and four photographs
        # were of it. A lobby line plays on the reference lane alone.
        with runner.pool_lane(0, reference_only=True) as a:
            self.assertEqual(a['lane'], '1')
            with self.assertRaisesRegex(BlockingIOError, 'lane 1 is held'):
                with runner.pool_lane(0, reference_only=True, build=lambda n: self.fail(f'grew lane {n}')):
                    pass
            # A recording carries its lobby and takes the next lane.
            with runner.pool_lane(0) as b:
                self.assertEqual(b['lane'], '2')

    def test_an_unadmitted_lane_is_never_taken(self):
        (self.root / 'ron-capture-lane-2/admitted').unlink()
        (self.root / 'ron-capture-lane-2/admission-failed').write_text('a test\n')
        with runner.pool_lane(0) as a:
            self.assertEqual(a['lane'], '1')
            with self.assertRaises(BlockingIOError):
                with runner.pool_lane(0, build=lambda n: self.fail(f'grew lane {n}')):
                    pass

    def test_the_pool_grows_under_the_cap_and_tries_a_failed_build_once(self):
        built = []
        def build(n):
            built.append(n)
            self.make(n)
            return True
        with patch.dict(os.environ, RON_LANES_MAX='3'), \
             runner.pool_lane(0) as a, runner.pool_lane(0) as b, runner.pool_lane(0, build=build) as c:
            self.assertEqual((a['lane'], b['lane'], c['lane'], built), ('1', '2', '3', [3]))
        shutil.rmtree(self.root / 'ron-capture-lane-3')
        failed = []
        def fails(n):
            failed.append(n)
            # A loop is a failure here, not a hang.
            if len(failed) > 3:
                raise AssertionError(f'lane {n} rebuilt {len(failed)} times')
            return False
        with patch.dict(os.environ, RON_LANES_MAX='3'), runner.pool_lane(0), runner.pool_lane(0):
            with self.assertRaises(BlockingIOError):
                with runner.pool_lane(0, build=fails):
                    pass
        self.assertEqual(failed, [3])

    def test_at_the_cap_the_pool_waits_and_says_how_long(self):
        with runner.pool_lane(0) as a:
            # A second process's take is what a second runner is; a thread
            # shares this pid, so the lane is held for a sleeping child.
            sleeper = self.enterContext(subprocess.Popen(['sleep', '30']))
            self.addCleanup(sleeper.kill)
            env = dict(runner.lane_env(2), RON_LANES_ROOT=str(self.root))
            self.assertEqual(runner.lane(f'ron_lane_take {sleeper.pid}', env).returncode, 0)
            # Reaped, or `kill -0` still finds the zombie and the lane stays held.
            release = threading.Timer(0.6, lambda: (sleeper.kill(), sleeper.wait()))
            release.start()
            self.addCleanup(release.join)
            self.addCleanup(release.cancel)
            with runner.pool_lane(5, poll=0.2) as b:
                self.assertEqual(b['lane'], '2')
        # Lane 0 is the pool's: the wait was for any lane.
        self.assertRegex(self.log(1), r' waited 0 \d+ \d+\n')


class OnlyTheLanesOwnLockRefuses(unittest.TestCase):
    """The queue lane retired (item 3485, 2026-10-22; parked 1570): item
    1569's exclusion — a pool take refused while lane 1 was held by
    anything but the pool, a non-pool take refused while any pool lane was
    held — went with it. A take is refused by its own lane's lock alone."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory(); self.addCleanup(self.tmp.cleanup)
        self.root = self.tmp.name
        for d in ('wine-ron', 'wine-ron-2'):
            Path(self.root, d).mkdir()
        # Cleanups run in reverse order. Kill before Popen.__exit__ waits.
        self.sleeper = self.enterContext(subprocess.Popen(['sleep', '30']))
        self.addCleanup(self.sleeper.kill)

    def take(self, lane, pid, pool):
        env = {'RON_LANES_ROOT': self.root, 'RON_CAPTURE_LANE': str(lane), 'RON_WINE_BIN': '/usr/bin/true'}
        if pool:
            env['RON_LANE_POOL'] = '1'
        return shell(f'source {ROOT}/tools/gamelog/winelaunch.sh; ron_lane_take {pid}', **env)

    def test_a_hand_take_beside_a_pool_lane_is_not_refused(self):
        self.assertEqual(self.take(2, self.sleeper.pid, pool=True).returncode, 0)
        done = self.take(1, os.getpid(), pool=False)
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertRegex(Path(self.root, 'wine-ron/.lane.log').read_text(), r' take 1 \d+ hand\n')

    def test_a_pool_take_beside_a_hand_held_lane_one_is_not_refused(self):
        self.assertEqual(self.take(1, self.sleeper.pid, pool=False).returncode, 0)
        done = self.take(2, os.getpid(), pool=True)
        self.assertEqual(done.returncode, 0, done.stderr)

    def test_pool_lanes_take_beside_each_other(self):
        self.assertEqual(self.take(1, self.sleeper.pid, pool=True).returncode, 0)
        self.assertEqual(self.take(2, os.getpid(), pool=True).returncode, 0)

    def test_the_lane_s_own_lock_still_refuses(self):
        self.assertEqual(self.take(1, self.sleeper.pid, pool=True).returncode, 0)
        self.assertEqual(self.take(1, os.getpid(), pool=True).returncode, 75)


class TheWaiter(unittest.TestCase):
    def test_the_waiter_knows_a_lane_build_as_a_runner(self):
        # run689: `lane.sh 3` was in `wineboot` with no runner yet, and
        # `waitrun.sh` called it dead at once (item 1569).
        body = (ROOT / 'tools/gamelog/waitrun.sh').read_text()
        default = re.search(r"runner_pattern=\$\{WAITRUN_RUNNER:-'([^']*)'\}", body)
        self.assertIn('gamelog/lane.sh', default.group(1))


class TheReader(unittest.TestCase):
    """`tools/gamelog/lanes.py`: the peak, the waits and the rate a pass
    moves the cap on (item 1569)."""

    def test_peak_waits_and_rate(self):
        lines = '\n'.join([
            '100 x take 1 11 pool', '110 x take 2 22 pool', '120 x take 9 99 queue',
            '130 x waited 1 33 300', '140 x release 2 22',
            '150 x capture 1 11 frames=300 launched=2026-10-07T00:00:00-0500 exited=2026-10-07T00:00:20-0500 success=true out=a',
            '160 x capture 2 22 frames=4341 launched=2026-10-07T00:00:00-0500 exited=2026-10-07T00:01:13-0500 success=true out=b',
            '170 x take 1 44 pool',  # lane 1's runner died: the take closes it,
            '175 x take 2 66 pool',  # so two lanes are held here, never three
            '180 x capture 3 55 frames=10 launched=- exited=- out=c', 'garbage'])
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / '.lane.log'; log.write_text(lines + '\n')
            s = lanes.summarize(lanes.read([log], since=172))
        self.assertEqual(s['peak'], 1)
        with tempfile.TemporaryDirectory() as tmp:
            log = Path(tmp) / '.lane.log'; log.write_text(lines + '\n')
            s = lanes.summarize(lanes.read([log]))
        self.assertEqual((s['peak'], s['peak_at']), (2, 110))
        self.assertEqual(s['waits'], [300.0])
        self.assertEqual([round(x['rate'], 1) for x in s['rates']], [15.0, 59.5])
        self.assertAlmostEqual(s['median_rate'], (15 + 4341 / 73) / 2)


PS = '  501 riseofnations_trace.exe\n  502 zsh\n'


def fake(lsof):
    def run(command, **kwargs):
        out = PS if command[0] == 'ps' else lsof
        return subprocess.CompletedProcess(command, 0, stdout=out, stderr='')
    return run


class TheClosedGameIsTheLane_s(unittest.TestCase):
    PREFIXES = ['/h/wine-ron', '/h/wine-ron-2']

    def check(self, lsof, prefix):
        with patch.object(live_session.subprocess, 'run', side_effect=fake(lsof)), \
             patch.object(live_session.time, 'sleep'):
            live_session.require_closed(prefix, self.PREFIXES)

    def test_a_launch_lsof_cannot_read_yet_is_read_again(self):
        # Loop 3468 (item 3461): run1080's restore refused on run1078's game,
        # launched the same second into the other lane, because `lsof` could
        # not yet read its prefix and an unattributed game is a human's. The
        # prefix is read again before the refusal.
        reads = iter([None, None, '/h/wine-ron-2'])
        sleeps = []
        with patch.object(live_session.subprocess, 'run', side_effect=fake('')), \
             patch.object(live_session, 'game_prefix', side_effect=lambda pid, prefixes: next(reads)), \
             patch.object(live_session.time, 'sleep', side_effect=sleeps.append):
            live_session.require_closed('/h/wine-ron', self.PREFIXES)
        self.assertEqual(sleeps, [live_session.PREFIX_RETRY_SECONDS] * 2)

    def test_a_game_still_unattributed_after_the_retries_refuses(self):
        calls = []
        def never(pid, prefixes):
            calls.append(pid)
        with patch.object(live_session.subprocess, 'run', side_effect=fake('')), \
             patch.object(live_session, 'game_prefix', side_effect=never), \
             patch.object(live_session.time, 'sleep'), self.assertRaises(RuntimeError):
            live_session.require_closed('/h/wine-ron', self.PREFIXES)
        self.assertEqual(len(calls), 1 + live_session.PREFIX_RETRIES)

    def test_another_lane_s_game_is_let_be(self):
        self.check('p501\nn/h/wine-ron-2/drive_c/windows/syswow64/d3d11.dll\n', '/h/wine-ron')
        self.check('p501\nn/h/wine-ron/drive_c/windows/syswow64/d3d11.dll\n', '/h/wine-ron-2')

    def test_this_lane_s_game_refuses(self):
        # `/h/wine-ron` is a string prefix of `/h/wine-ron-2`; the slash decides.
        for lsof, prefix in [('n/h/wine-ron/drive_c/windows/syswow64/d3d11.dll\n', '/h/wine-ron'),
                             ('n/h/wine-ron-2/drive_c/windows/syswow64/dxgi.dll\n', '/h/wine-ron-2')]:
            with self.subTest(prefix=prefix), self.assertRaises(RuntimeError):
                self.check(lsof, prefix)

    def test_a_game_no_lane_accounts_for_refuses(self):
        with self.assertRaises(RuntimeError):
            self.check('n/Applications/Steam/riseofnations.exe\n', '/h/wine-ron')

    def test_without_a_prefix_any_game_refuses(self):
        with self.assertRaises(RuntimeError):
            self.check('n/h/wine-ron-2/drive_c/windows/syswow64/d3d11.dll\n', None)


if __name__ == '__main__':
    unittest.main()
