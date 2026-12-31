"""`tools/archive_compress.py`: the archives are compressed one tree at a
time, and a file the compressor's race left reading empty is found and
mended (DECISIONS 156 §6; the pass of 2026-11-23, third: four trace logs).

(a) the compressor is run once a tree, never on two trees together;
(b) a file whose flag is off over a valid header is found by the scan;
(c) `repair` gives it back byte for byte, and refuses a file not in that state;
(d) linked pairs compressed a tree at a time come out whole.

(b) to (d) make the state for real and need `afsctool`; without it they skip.

(f) a compressor that hangs is stopped at its bound, its tree scanned and mended, the next tree compressed, and the run
exits 3 (the pass of 2026-12-28, evening: 30 minutes at 0 % CPU on a 36 MB tree that had printed `100%`).

(e) a run whose own output is a file under a tree it would compress is
refused before anything is compressed (the pass of 2026-11-25, second).

(g) a take's packets are read-only once it is filed, by the runner and by a run over its tree, and the compressor and
`repair` both work on one that is (the pass of 2026-12-29).
"""
import contextlib
import io
import os
import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import archive_compress as ac  # noqa: E402

HAVE = any(shutil.which(e) for e in ac.AFSCTOOL)


def body(k):
    return b''.join(b'RONT trace text %d %d\n' % (k, i) for i in range(40000))


class OneTreeAtATime(unittest.TestCase):
    def test_the_compressor_is_run_once_a_tree(self):
        calls = []
        if not HAVE:
            self.skipTest('no afsctool')
        ac.compress([Path('/x/ron-data'), Path('/x/ron-golden')], run=lambda argv, **_: calls.append(argv))
        self.assertEqual([c[-1] for c in calls], ['/x/ron-data', '/x/ron-golden'])
        for c in calls:
            self.assertEqual(sum(a.startswith('/x/') for a in c), 1, 'one tree a run')


class APacketIsReadOnlyOnceFiled(unittest.TestCase):
    """2026-12-29: a rig handed a packet's path where it takes its output wrote 28 KB over run1629's, 918 MB with no
    copy. The file's mode is what stops the next one, and neither the compressor nor `repair` asks for it."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.take = Path(d.name).resolve() / 'run1/map-7'
        self.take.mkdir(parents=True)
        self.packet, self.log = self.take / 'frame-snapshot.bin', self.take / 'rontrace.log'
        for p in (self.packet, self.log, self.take / 'frame-snapshot-late.bin'):
            p.write_bytes(body(1))

    def run_main(self, *argv, late=()):
        out = io.StringIO()
        with mock.patch.object(ac, 'compress', lambda trees: list(late)), contextlib.redirect_stdout(out):
            return ac.main([*argv, str(self.take.parent)]), out.getvalue()

    def test_a_run_over_a_take_leaves_its_packets_read_only_and_its_logs_as_they_were(self):
        code, said = self.run_main()
        self.assertEqual(code, 0, said)
        self.assertIn('packets: 2 made read-only', said)
        for name in ('frame-snapshot.bin', 'frame-snapshot-late.bin'):
            with self.assertRaises(PermissionError, msg=name):
                (self.take / name).open('wb')
        self.log.open('ab').close()
        self.assertIn('packets: 0 made read-only', self.run_main()[1])

    def test_a_check_changes_no_mode(self):
        self.run_main('--check')
        self.packet.open('ab').close()

    @unittest.skipUnless(HAVE, 'no afsctool')
    def test_a_read_only_packet_is_compressed_and_mended_and_stays_so(self):
        ac.protect([self.take])
        ac.compress([self.take], quiet=True)
        st = self.packet.lstat()
        self.assertTrue(st.st_flags & ac.UF_COMPRESSED)
        os.chflags(self.packet, st.st_flags & ~ac.UF_COMPRESSED)
        self.assertTrue(ac.damaged(self.packet.lstat()))
        ac.repair(self.packet)
        self.assertEqual(self.packet.read_bytes(), body(1))
        self.assertEqual(self.packet.lstat().st_mode & 0o222, 0)

    def test_a_capture_files_its_packet_read_only(self):
        sys.path.insert(0, str(ROOT / 'tools/explore'))
        import unattended_capture
        with contextlib.redirect_stdout(io.StringIO()):
            unattended_capture.file_packets(self.take.parent)
        self.assertEqual(self.packet.lstat().st_mode & 0o222, 0)
        self.assertNotEqual(self.log.lstat().st_mode & 0o200, 0)


class ItsOwnOutput(unittest.TestCase):
    # The pass of 2026-11-25, second, sent this tool's output and its
    # acts' log to its directory under `~/ron-data`. The compressor took
    # both files while they were open, every later write to them failed,
    # and the two scripts ended with exit 120 and exit 1 and no line saying
    # why.
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.tmp = Path(self.dir.name).resolve()
        (self.tmp / 'tree').mkdir()
        (self.tmp / 'out').mkdir()

    def tearDown(self):
        self.dir.cleanup()

    def test_a_file_under_a_tree_is_named_and_one_outside_is_not(self):
        with open(self.tmp / 'tree/run.log', 'w') as inside, open(self.tmp / 'out/run.log', 'w') as outside:
            self.assertEqual(ac.output_under([self.tmp / 'tree'], fds=(outside.fileno(), inside.fileno())),
                             self.tmp / 'tree/run.log')
            self.assertIsNone(ac.output_under([self.tmp / 'tree'], fds=(outside.fileno(),)))
        read, write = os.pipe()
        try:
            self.assertIsNone(ac.output_under([self.tmp / 'tree'], fds=(write,)))
        finally:
            os.close(read)
            os.close(write)

    def test_a_run_writing_into_its_own_tree_is_refused_before_it_compresses(self):
        tool = ROOT / 'tools/archive_compress.py'
        with open(self.tmp / 'tree/run.log', 'w') as log:
            done = subprocess.run([sys.executable, str(tool), str(self.tmp / 'tree')],
                                  stdout=log, stderr=subprocess.PIPE, text=True, timeout=60)
        self.assertEqual(done.returncode, 2)
        self.assertIn('refused', done.stderr)
        self.assertIn('tree/run.log', done.stderr)
        self.assertEqual((self.tmp / 'tree/run.log').read_text(), '')


class ACompressorThatHangs(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix='attrition-archive-compress-')).resolve()
        self.addCleanup(shutil.rmtree, self.tmp, True)
        (self.tmp / 'bin').mkdir()
        # Stands for the hang seen: the last print, then a wait nothing ends. The tree `quick` is done at once.
        tool = self.tmp / 'bin/afsctool'
        tool.write_text(f'#!/bin/sh\nfor tree; do :; done\n[ -e {self.tmp}/late ] && sleep 1.5\n'
                        f'echo "$tree" >> {self.tmp}/calls\nprintf " 100%%"\n'
                        'case "$tree" in *quick) exit 0;; esac\n: > "$tree.hangs"\nexec sleep 600\n')
        tool.chmod(0o755)
        for name in ('hung', 'quick'):
            (self.tmp / name).mkdir()

    # The bound is counted from where the stand-in hangs or has ended, and never from its start.
    RUN = """
import os, subprocess, sys, time
sys.path.insert(0, sys.argv[1])
import archive_compress as ac
class Seen(subprocess.Popen):
    def wait(self, timeout=None):
        while self.poll() is None and not os.path.exists(self.args[-1] + '.hangs'):
            time.sleep(0.02)
        return super().wait(timeout)
subprocess.Popen, ac.FLOOR_S = Seen, 1
sys.exit(ac.main(sys.argv[2:]))
"""

    def run_tool(self, *trees):
        done = subprocess.run([sys.executable, '-c', self.RUN, str(ROOT / 'tools'), *map(str, trees)], timeout=300,
                              capture_output=True, text=True,
                              env=dict(os.environ, PATH=f'{self.tmp}/bin:{os.environ["PATH"]}'))
        return done.returncode, done.stdout + done.stderr

    def test_it_is_stopped_and_the_next_tree_is_compressed(self):
        code, said = self.run_tool(self.tmp / 'hung', self.tmp / 'quick')
        self.assertEqual(code, 3, said)
        self.assertEqual((self.tmp / 'calls').read_text().split(), [str(self.tmp / 'hung'), str(self.tmp / 'quick')])
        line = [l for l in said.split('\n') if l.startswith('timed out: ')]
        self.assertEqual(len(line), 1, said)
        self.assertIn(f'{self.tmp}/hung', line[0])
        self.assertIn('scan: 0 damaged, 0 standing', said)
        self.assertEqual(self.run_tool(self.tmp / 'quick')[0], 0)

    def test_the_same_where_it_is_later_to_its_first_word_than_its_bound(self):
        # A host at a load of 44 held it so (item 5792's lane gate), and it was stopped with no tree of its own named.
        (self.tmp / 'late').touch()
        self.test_it_is_stopped_and_the_next_tree_is_compressed()

    @unittest.skipUnless(HAVE, 'no afsctool')
    def test_what_it_left_damaged_is_mended(self):
        p = self.tmp / 'hung/take.log'
        p.write_bytes(body(3))
        ac.compress([self.tmp / 'hung'], quiet=True)
        os.chflags(p, os.lstat(p).st_flags & ~ac.UF_COMPRESSED)
        self.assertEqual(os.lstat(p).st_size, 0)
        code, said = self.run_tool(self.tmp / 'hung')
        self.assertEqual(code, 3, said)
        self.assertIn('mended', said)
        self.assertEqual(p.read_bytes(), body(3))

    def test_the_bound_grows_with_what_is_not_compressed_yet(self):
        self.assertEqual(ac.bound(self.tmp / 'hung'), ac.FLOOR_S)
        with open(self.tmp / 'hung/raw', 'wb') as f:
            f.truncate(40 * ac.RAW_BYTES_A_SECOND)
        self.assertEqual(ac.bound(self.tmp / 'hung'), ac.FLOOR_S + 40)


@unittest.skipUnless(HAVE, 'no afsctool')
class TheDamagedState(unittest.TestCase):
    def setUp(self):
        self.tmp = Path(tempfile.mkdtemp(prefix='attrition-archive-compress-'))
        self.addCleanup(shutil.rmtree, self.tmp, True)

    def linked(self, k):
        a, b = self.tmp / 'data', self.tmp / 'golden'
        a.mkdir(exist_ok=True), b.mkdir(exist_ok=True)
        (b / f'take{k}.log').write_bytes(body(k))
        os.link(b / f'take{k}.log', a / f'filed{k}.log')
        return b / f'take{k}.log'

    def test_a_flag_off_over_a_valid_header_is_found_and_mended(self):
        p = self.linked(0)
        ac.compress([self.tmp / 'golden'], quiet=True)
        st = os.lstat(p)
        self.assertTrue(st.st_flags & ac.UF_COMPRESSED, 'the compressor took it')
        self.assertEqual(ac.scan([self.tmp]), {})
        os.chflags(p, st.st_flags & ~ac.UF_COMPRESSED)   # the race's leaving
        self.assertEqual(os.lstat(p).st_size, 0)
        found = ac.scan([self.tmp])
        self.assertEqual(len(found), 1)
        self.assertEqual(sorted(Path(n).name for n in next(iter(found.values()))), ['filed0.log', 'take0.log'])
        self.assertEqual(ac.repair(p), len(body(0)))
        self.assertEqual(p.read_bytes(), body(0))
        self.assertEqual((self.tmp / 'data/filed0.log').read_bytes(), body(0))
        self.assertEqual(ac.scan([self.tmp]), {})

    def test_repair_refuses_a_whole_file_and_an_empty_one(self):
        p = self.linked(1)
        with self.assertRaises(ac.Refused):
            ac.repair(p)
        e = self.tmp / 'empty.log'
        e.write_bytes(b'')
        with self.assertRaises(ac.Refused):
            ac.repair(e)
        self.assertEqual(ac.scan([self.tmp]), {})

    def test_linked_pairs_come_out_whole_a_tree_at_a_time(self):
        ps = [self.linked(k) for k in range(8)]
        ac.compress([self.tmp / 'data', self.tmp / 'golden'], quiet=True)
        self.assertEqual(ac.scan([self.tmp]), {})
        for k, p in enumerate(ps):
            self.assertEqual(p.read_bytes(), body(k))


if __name__ == '__main__':
    unittest.main()
