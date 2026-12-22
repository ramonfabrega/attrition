"""`tools/against_original.py` (item 5502, `docs/CLIENT_INPUT.md` §114.5).

(a) the closing frame is read off the file's last package, gzipped or not,
    and a cut file, another file and one with no closing package have none;
(b) the scorer's print is read whole: twelve lines or no verdict, each
    parting with its frame and both values, the earliest told first;
(c) no line parted says so; the clock is the bar's, fifteen frames a second;
(d) the newest kept game is the one read when none is named;
(e) every kept game is listed, one that is not whole among them;
(f) each build is read under its own name, and where two disagree the frame
    is said; the app's commit is the flag's, the bundle's stamp, or not known;
(g) the two sides' ends are compared, and a scorer that prints none is said;
(h) a parting comes with the scorer's next take and the nearest order;
(i) nobody is launched over: the console is asked once a lane is free, and
    a console that cannot be read is no verdict;
(j) a take with no verdict says why off its own record, and a game the
    original ended before the file's close is said.
"""
import contextlib
import gzip
import io
import json
import os
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import against_original as ao  # noqa: E402

HEAD = subprocess.run(['git', 'rev-parse', 'HEAD~1'], cwd=Path(__file__).parent, capture_output=True,
                      text=True).stdout.strip()
NEXT = 'one take for every parted line: --end-frame 900 --tracer-def RNG_MASK=0x8u'
NAMES = 'world leaders cities builds units guys groups goods items ammo deaths terrain'.split()


def printed(parted):
    out = ['requested capture window: states 0..=900, requested endpoint 900']
    for n in NAMES:
        if n in parted:
            f, agreed = parted[n]
            out.append(f'{n} {agreed}/901, first differing state {f}: ours 12, original 34')
            out.append('  units:3 +0x10: ours 1, original 2')
        else:
            out.append(f'{n} 901/901')
    return '\n'.join(out)


class AgainstOriginal(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))

    def file(self, data, name='g.rcx'):
        p = self.dir / name
        p.write_bytes(data)
        return p

    def test_the_closing_frame(self):
        body = b'\x16\x42' + b'header' * 9 + struct.pack('<iiiIH', 24000, 0, 0, 368, 0)
        self.assertEqual(ao.closing_frame(self.file(body)), 24000)
        self.assertEqual(ao.closing_frame(self.file(gzip.compress(body))), 24000)
        for bad in (gzip.compress(body)[:-20], b'PK' + body, body + b'\1', body[:-18]):
            with self.assertRaises(ao.NoVerdict):
                ao.closing_frame(self.file(bad))

    def test_the_partings_are_told_earliest_first(self):
        rows = ao.report(printed({'units': (600, 610), 'ammo': (45, 45)}))
        self.assertEqual([r[3] for r in rows if r[3]], [(600, '12', '34'), (45, '12', '34')])
        told = ao.told(rows)
        self.assertIn('2 of 12 lines part', told[0])
        self.assertIn('ammo', told[1])
        self.assertIn('frame 45 (0:00:03)', told[1])
        self.assertIn('frame 600 (0:00:40)', told[2])
        self.assertNotIn('units', told[3])

    def test_whole_and_no_verdict(self):
        self.assertEqual(ao.told(ao.report(printed({}))),
                         ['No line parts: all twelve agree on 901 of 901 frames (0:01:00 of play).'])
        with self.assertRaises(ao.NoVerdict):
            ao.report(printed({}).replace('goods 901/901\n', ''))
        self.assertEqual(ao.clock(15 * 3725), '1:02:05')

    def test_a_take_with_no_verdict_says_why(self):
        self.assertIn('never reached frame 0', ao.why({'success': False, 'error': 'RuntimeError: stalled before '
                                                       'frame 0 twice, 300 s each'}))
        self.assertIn('on frame 600 (0:00:40): ValueError: process failed: 5',
                      ao.why({'success': False, 'error': 'ValueError: process failed: 5'}, 600))
        self.assertIn('no record', ao.why({}))
        self.assertIn('crashed on the file before frame 0',
                      ao.why({'error': 'ValueError: extra lifecycle or fault records'}))
        (self.dir / 'map-14').mkdir()
        self.assertEqual(ao.receipt(self.dir), {})
        (self.dir / 'map-14/receipt.json').write_text('{"last_frame": 7}')
        self.assertEqual(ao.receipt(self.dir), {'last_frame': 7})
        self.assertIsNone(ao.played(self.dir))
        head = struct.pack('<8I', *range(8))
        (self.dir / 'map-14/rontrace.log').write_bytes(
            head + b''.join(struct.pack('<8I', 2, f, 0, 0, 0, 0, 0, f) for f in range(5)))
        self.assertEqual(ao.played(self.dir), 4)

    def test_a_game_the_original_ended_sooner_is_said(self):
        self.assertEqual(ao.ended({'ended_early': False, 'last_frame': 900}, 900), [])
        self.assertIn('ended the game on frame 900 (0:01:00); the file goes on to 24000 (0:26:40)',
                      ao.ended({'ended_early': True, 'last_frame': 900}, 24000)[0])

    def test_the_newest_kept_game(self):
        with self.assertRaises(ao.NoVerdict):
            ao.newest(self.dir)
        for t, name in ((200, 'a.rcx'), (100, 'b.rcx')):
            os.utime(self.file(b'', name), (t, t))
        self.assertEqual(ao.newest(self.dir).name, 'a.rcx')


class TheCommand(unittest.TestCase):
    """`main` whole on a take that stands, its commands stood in for: the
    tree's scorer prints `self.tree`, the one at the app's commit `self.app`."""

    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory())).resolve()
        self.kept, self.out = self.dir / 'kept', self.dir / 'take'
        self.kept.mkdir()
        (self.out / 'map-14').mkdir(parents=True)
        self.game = self.keep('Playback - b.rcx', 900, 200)
        self.receipt()
        self.tree = self.app = printed({}) + '\nours is over: on no state'
        self.ran = []
        for name, value in (('KEPT', self.kept), ('SCORERS', self.dir / 'cache'),
                            ('APPS', (self.dir / 'Attrition.app',)), ('run', self.run_for)):
            self.enterContext(patch.object(ao, name, value, create=True))

    def keep(self, name, last, at, data=None):
        p = self.kept / name
        p.write_bytes(data or b'\x16\x42' + b'header' * 9 + struct.pack('<iiiIH', last, 0, 0, 1, 0))
        os.utime(p, (at, at))
        return p

    def receipt(self, last=900, early=False):
        (self.out / 'map-14/receipt.json').write_text(json.dumps({'last_frame': last, 'ended_early': early}))

    def run_for(self, cmd, log, cwd=None, **env):
        cmd = [str(c) for c in cmd]
        self.ran.append((cmd, cwd))
        app = 'cache' in str(cwd)
        text, rc = '', 0
        if 'build' in cmd and app:
            binary = Path(cwd) / 'target/release/examples/score_recording'
            binary.parent.mkdir(parents=True)
            binary.write_text('')
        elif '--orders-before' in cmd:
            text = f'frame {int(cmd[-2]) - 1}, slot 0: move_to {{ to_x: 5 }}\nresource budget: 1'
        elif 'probe' in cmd:
            text = self.app if app else self.tree
            rc = int('first differing' in text)
        Path(log).write_text(text)
        return rc

    def main(self, *args):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            try:
                rc = ao.main([*map(str, args), '--take', str(self.out), '--install', str(self.dir)])
            except SystemExit as e:
                rc = e.code
        return rc, out.getvalue()

    def test_the_app_s_build_is_read_under_its_own_name(self):
        self.app = printed({'units': (600, 610), 'goods': (640, 640)}) + '\n' + NEXT
        rc, said = self.main(self.game, '--app-commit', HEAD[:9])
        self.assertIn("== The tree's simulation, ", said)
        self.assertIn(f"== The app's build, {HEAD[:9]} ==", said)
        self.assertIn('No line parts', said)
        self.assertIn('2 of 12 lines part', said)
        self.assertIn('The two builds disagree', said)
        self.assertIn('By frame 600 (0:00:40) the game the person saw had left the game the tree replays.', said)
        self.assertEqual(rc, 1)
        # Built once, in a tree of its own; the second reading reuses it.
        self.assertEqual(sum('build' in c and 'cache' in str(w) for c, w in self.ran), 1)
        self.main(self.game, '--app-commit', HEAD)
        self.assertEqual(sum('build' in c and 'cache' in str(w) for c, w in self.ran), 1)

    def test_two_builds_apart_after_one_first_parting(self):
        # Both part first on 100; the app's goods part on 300 and the tree's never.
        self.tree = printed({'units': (100, 100)})
        self.app = printed({'units': (100, 100), 'goods': (300, 300)})
        self.assertIn('By frame 300 (', self.main(self.game, '--app-commit', HEAD)[1])
        self.app = self.tree
        self.assertIn('The two builds agree', self.main(self.game, '--app-commit', HEAD)[1])

    def test_the_app_s_commit_is_the_stamp_s_or_not_known(self):
        rc, said = self.main(self.game)
        self.assertRegex(said.splitlines()[0], "app's build is not known.*the tree's simulation alone")
        self.assertEqual(rc, 0)
        stamp = self.dir / 'Attrition.app/Contents/Resources/commit.txt'
        stamp.parent.mkdir(parents=True)
        stamp.write_text(f'{HEAD}-dirty\n')
        said = self.main(self.game)[1]
        self.assertIn(f"The app's build is {HEAD[:9]}-dirty ({stamp})", said.splitlines()[0])
        self.assertIn('changes of its own', said)
        stamp.write_text('no such thing\n')
        self.assertRegex(self.main(self.game)[1].splitlines()[0], "app's build is not known")
        rc, said = self.main(self.game, '--app-commit', 'no-such-commit')
        self.assertEqual(rc, 2)
        self.assertIn('names no commit', said)

    def test_every_kept_game_is_listed(self):
        self.keep('Playback - a.rcx', 24000, 100)
        self.keep('Playback - c.rcx', 7, 150, gzip.compress(os.urandom(4000))[:-60])
        broken = bytearray(gzip.compress(os.urandom(4000)))
        broken[10] = 0xff
        self.keep('Playback - d.rcx', 7, 160, bytes(broken))
        rc, said = self.main()
        rows = [line for line in said.splitlines() if line.startswith('  ') and '.rcx: ' in line]
        self.assertEqual([r.split('Playback - ')[1][0] for r in rows], list('acdb'))
        self.assertIn('closes on frame 24000 (0:26:40)', rows[0])
        self.assertIn('not whole', rows[1])
        self.assertIn('not whole', rows[2])
        self.assertIn('this one is read', rows[3])
        self.assertIn('read by naming them', said)
        self.assertEqual(rc, 0)

    def test_the_ends_are_compared(self):
        tree = printed({}) + '\nours is over: '
        for last, early, over, rc, words in (
                (700, True, 'state 701', 0, 'on the same frame, 700'),
                (700, True, 'on no state', 1, 'plays on past it'),
                (700, True, 'state 700', 1, 'ends the game on frame 699 (0:00:46), and the original on frame 700'),
                (900, False, 'on no state', 0, 'No line parts'),
                (900, False, 'state 901', 0, 'No line parts'),
                (900, False, 'state 500', 1, 'and the original plays on to frame 900')):
            with self.subTest(over=over, early=early):
                self.receipt(last, early)
                self.tree = tree + over
                got, said = self.main(self.game)
                self.assertIn(words, said)
                self.assertEqual(got, rc)
        # An older scorer prints no end, which is not "no end".
        self.receipt(700, True)
        self.tree, self.app = tree + 'state 701', printed({})
        rc, said = self.main(self.game, '--app-commit', HEAD)
        self.assertIn(f"the app's build ({HEAD[:9]}) prints no end", said)
        self.assertEqual(rc, 0)

    def test_a_parting_comes_with_its_next_take_and_its_order(self):
        self.tree = printed({'units': (600, 610)}) + '\nours is over: on no state\n' + NEXT
        said = self.main(self.game)[1]
        self.assertIn(f'\n{NEXT}\n', said)
        self.assertIn('\n  frame 599, slot 0: move_to { to_x: 5 }\n', said)
        self.assertNotIn('resource budget', said)

    def launch(self, free, away, waits=('',)):
        """`take` with the lane's and the console's answers in order; the
        order things were asked in, and the refusal if any."""
        free, away, waits, asked = iter(free), iter(away), iter(waits), []

        def answer(word, values):
            asked.append(word)
            return next(values)

        def run(cmd, log, cwd=None, **env):
            waiting = 'waitrun.sh' in str(cmd[1])
            asked.append('wait' if waiting else 'launch')
            self.sent = self.sent if waiting else [str(c) for c in cmd]
            said = next(waits) if waiting else 'log: /tmp/x.log\n'
            Path(log).write_text(said)
            return 2 if waiting and said else 0

        def shell(cmd, **kw):
            rc = answer('away', away)
            return subprocess.CompletedProcess(cmd, rc, '5', 'away: no HID idle reading' if rc == 2 else '')

        with (patch.object(ao, 'run', run), patch.object(ao.subprocess, 'run', shell),
              patch.object(ao, 'lane_free', lambda: answer('lane', free), create=True),
              patch.object(ao.time, 'sleep', lambda s: asked.append(s)),
              patch.dict(os.environ, RON_FLOOR_GB='0'), contextlib.redirect_stdout(io.StringIO())):
            try:
                ao.take(self.game, self.dir / 'new', 900, self.dir)
            except ao.NoVerdict as e:
                return asked, str(e)
            except StopIteration:
                return asked, 'asked past the script'
        return asked, None

    def test_nobody_is_launched_over(self):
        # The lane is held at first; the person came back while it was.
        asked, why = self.launch([False, True, True], [1, 0, 0])
        self.assertIsNone(why)
        self.assertEqual([a for a in asked if isinstance(a, str)],
                         ['lane', 'lane', 'away', 'away', 'lane', 'away', 'launch', 'wait'])
        self.assertEqual(self.sent[-2:], ['--tracer-def', ao.DEFS[1]])
        self.assertEqual(self.sent[self.sent.index('--lane-wait') + 1], '0')
        # Another launch took it first: refused, and both are asked again.
        asked, why = self.launch([True, True], [0, 0], [f'BlockingIOError: {ao.LANE_HELD} (3, RON_LANES_MAX)', ''])
        self.assertIsNone(why)
        self.assertEqual([a for a in asked if isinstance(a, str)],
                         ['lane', 'away', 'launch', 'wait'] * 2)

    def test_a_console_that_cannot_be_read_is_no_verdict(self):
        asked, why = self.launch([True] * 9, [2, 2, 2, 2])
        self.assertIn('no HID idle reading', why)
        self.assertEqual((asked.count('away'), asked.count('launch')), (3, 0))

    def test_the_words_a_held_pool_is_told_by_are_the_runner_s(self):
        runner = (ao.ROOT / 'tools/explore/unattended_capture.py').read_text()
        self.assertIn(f"f'{ao.LANE_HELD} ", runner)

    def test_the_app_s_stamp(self):
        import build_app
        binary = self.dir / 'client'
        binary.write_text('')
        app = build_app.assemble(binary, self.dir / 'A.app', f'{HEAD}-dirty')
        self.assertEqual((app / 'Contents/Resources/commit.txt').read_text(), f'{HEAD}-dirty\n')
        self.assertFalse((build_app.assemble(binary, app) / build_app.STAMP).exists())
        repo = self.dir / 'repo'
        repo.mkdir()
        self.assertIsNone(build_app.commit_of(repo))
        for cmd in ('init -q', '-c user.name=t -c user.email=t@t commit -q --allow-empty -m t'):
            subprocess.run(['git', *cmd.split()], cwd=repo, check=True)
        self.assertRegex(build_app.commit_of(repo), r'^[0-9a-f]{40}$')
        (repo / 'f').write_text('')
        self.assertRegex(build_app.commit_of(repo), r'^[0-9a-f]{40}-dirty$')


if __name__ == '__main__':
    unittest.main()
