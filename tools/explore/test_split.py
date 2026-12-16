"""`tools/trace/split.py`: a step R record past a piece's size, kept as
`rontrace.ranges`, `.1`, `.2`, … so the archive's compression takes it
(DECISIONS 149 §1; the pass of 2026-11-21, second: fourteen records, 48.8
GiB, stood uncompressed past `afsctool`'s 2^31 bytes).

(a) the pieces in order are the record, byte for byte, and `--check`'s
    figures are the whole file's;
(b) a record already in pieces, or one that fits a piece, is left alone;
(c) a record a take may still be writing is refused;
(d) pieces that do not read back as the record are removed and the record
    stands whole;
(e) `join` is the undo;
(f) `tools/trace/ranges.py` reads a split record as it reads the whole one;
(g) `tools/gamelog/filerun.py` splits the take's record when it files it;
(h) a text dump with a second name has its pieces linked under both, and
    one with a name outside the two trees is refused (item 5034).
"""
import hashlib
import io
import os
import struct
import sys
import tempfile
import time
import unittest
from contextlib import closing
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/trace'))
sys.path.insert(0, str(ROOT / 'tools/gamelog'))
import filerun  # noqa: E402
import ranges  # noqa: E402
import split  # noqa: E402


def record():
    """A record as `ranges.h` writes one: two sets, a range each."""
    out = struct.pack('<8I', ranges.MAGIC, ranges.VERSION, 0x500000, 0xff, 0, 0, 0, 0)
    for frame, data in ((-1, b'abc'), (0, b'wxyz')):
        out += ranges.SET.pack(ranges.SET_MAGIC, frame, 0, 0x53fb68, 1, 0, 1, len(data), *([1] * 16))
        out += ranges.ENTRY.pack(5, 0, 0, 0x808419, 0x1234, len(data))
        out += data + bytes((4 - (len(data) & 3)) & 3)
    return out


class Split(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name) / 'rontrace.ranges'
        self.bytes = bytes(range(256)) * 5 + b'tail'
        self.path.write_bytes(self.bytes)
        self.assertEqual(split.WHOLE, 2_000_000_000)
        self.assertLess(split.WHOLE, 1 << 31, "under afsctool's refusal")
        real, split.WHOLE = split.WHOLE, 0
        self.addCleanup(setattr, split, 'WHOLE', real)
        old = time.time() - 3600
        os.utime(self.path, (old, old))

    def names(self):
        return sorted(p.name for p in Path(self.tmp.name).iterdir())

    def test_the_pieces_in_order_are_the_record(self):
        done = split.split(self.path, piece=500, compress=None)
        self.assertEqual(self.names(), ['rontrace.ranges', 'rontrace.ranges.1', 'rontrace.ranges.2'])
        self.assertEqual([p.stat().st_size for p in split.pieces(self.path)], [500, 500, 284])
        self.assertEqual(b''.join(p.read_bytes() for p in split.pieces(self.path)), self.bytes)
        want = (len(self.bytes), hashlib.sha256(self.bytes).hexdigest())
        self.assertEqual((done['size'], done['sha256'], done['pieces']), (*want, 3))
        self.assertEqual(split.digest(split.pieces(self.path)), want)

    def test_a_record_of_whole_pieces_leaves_no_empty_one(self):
        self.path.write_bytes(self.bytes[:1000])
        old = time.time() - 3600
        os.utime(self.path, (old, old))
        split.split(self.path, piece=500, compress=None)
        self.assertEqual(self.names(), ['rontrace.ranges', 'rontrace.ranges.1'])

    def test_a_record_in_pieces_or_inside_one_is_left_alone(self):
        self.assertIsNone(split.split(self.path, piece=len(self.bytes), compress=None))
        self.assertEqual(self.names(), ['rontrace.ranges'])
        # Past a piece and not past what compresses whole: left in one file
        # (run1754's 1.3 GB gained nothing in two).
        self.assertIsNone(split.split(self.path, piece=500, compress=None, whole=len(self.bytes)))
        self.assertEqual(self.names(), ['rontrace.ranges'])
        split.split(self.path, piece=500, compress=None)
        before = {p.name: p.read_bytes() for p in Path(self.tmp.name).iterdir()}
        self.assertIsNone(split.split(self.path, piece=100, compress=None))
        self.assertEqual({p.name: p.read_bytes() for p in Path(self.tmp.name).iterdir()}, before)

    def test_a_record_a_take_may_be_writing_is_refused(self):
        os.utime(self.path, None)
        with self.assertRaisesRegex(split.Refused, 'a take may be writing it'):
            split.split(self.path, piece=500, compress=None)
        self.assertEqual(self.names(), ['rontrace.ranges'])
        self.assertIsNotNone(split.split(self.path, piece=500, compress=None, min_age=0))

    def test_pieces_that_do_not_read_back_leave_the_record_whole(self):
        def spoil(parts):
            data = bytearray(parts[1].read_bytes())
            data[7] ^= 1
            parts[1].write_bytes(data)
            return True
        with self.assertRaisesRegex(split.Refused, 'the record stands whole'):
            split.split(self.path, piece=500, compress=spoil)
        self.assertEqual(self.names(), ['rontrace.ranges'])
        self.assertEqual(self.path.read_bytes(), self.bytes)

    def test_a_run_that_died_leaves_parts_the_next_run_removes(self):
        Path(f'{self.path}.7.part').write_bytes(b'left by a run that died')
        split.split(self.path, piece=500, compress=None)
        self.assertEqual(self.names(), ['rontrace.ranges', 'rontrace.ranges.1', 'rontrace.ranges.2'])

    def test_a_trace_log_is_refused_by_its_name(self):
        # The driver of 2026-12-13 split seven checksum takes' `rontrace.log`
        # for ranges records while freeing disk; three lanes' gates read them
        # cut short ("missing trace detach"). A trace log is read whole and
        # goes cold by `freeze.py --logs`.
        log = self.path.with_name('rontrace.log')
        os.replace(self.path, log)
        with self.assertRaisesRegex(split.Refused, 'is a trace log by its name'):
            split.split(log, piece=500, compress=None)
        self.assertEqual(self.names(), ['rontrace.log'])
        self.assertEqual(log.read_bytes(), self.bytes)
        err = io.StringIO()
        real, sys.stderr = sys.stderr, err
        try:
            self.assertEqual(split.main([str(log)]), 2)
        finally:
            sys.stderr = real
        self.assertIn('freeze.py --logs', err.getvalue())
        self.assertEqual(self.names(), ['rontrace.log'])
        filed = log.with_name('rontrace-run2436.log')
        os.replace(log, filed)
        with self.assertRaisesRegex(split.Refused, 'is a trace log by its name'):
            split.split(filed, piece=500, compress=None)
        os.replace(filed, log)
        # A slice is kept in pieces as its record is (`tools/trace/slice.py`).
        self.assertFalse(split.trace_log(log.with_name('rontrace.ranges.slice')))
        # The undo is not refused: a log split before the refusal joins back.
        for k, part in ((1, self.bytes[500:]),):
            Path(f'{log}.{k}').write_bytes(part)
        log.write_bytes(self.bytes[:500])
        self.assertEqual(split.join(log), (len(self.bytes), hashlib.sha256(self.bytes).hexdigest()))
        self.assertEqual(self.names(), ['rontrace.log'])

    def test_join_is_the_undo(self):
        self.assertIsNone(split.join(self.path))
        split.split(self.path, piece=500, compress=None)
        self.assertEqual(split.join(self.path), (len(self.bytes), hashlib.sha256(self.bytes).hexdigest()))
        self.assertEqual(self.names(), ['rontrace.ranges'])
        self.assertEqual(self.path.read_bytes(), self.bytes)

    def test_the_command_checks_and_splits_the_archive_s_records(self):
        golden = Path(self.tmp.name) / 'golden'
        d = golden / 'run9' / 'map-7'
        d.mkdir(parents=True)
        os.replace(self.path, d / 'rontrace.ranges')
        lab = golden / 'lab' / 'deeper' / 'map-7'
        lab.mkdir(parents=True)
        (lab / 'rontrace.ranges').write_bytes(self.bytes)
        self.assertEqual(split.archive(golden), [d / 'rontrace.ranges'], 'one level down and no further')
        real, split.PIECE = split.PIECE, 500
        self.addCleanup(setattr, split, 'PIECE', real)
        out, sys.stdout = sys.stdout, io.StringIO()
        try:
            self.assertEqual(split.main(['--archive', '--golden', str(golden)]), 0)
            self.assertEqual(split.main(['--check', str(d / 'rontrace.ranges')]), 0)
            text = sys.stdout.getvalue()
        finally:
            sys.stdout = out
        self.assertIn(f'{len(self.bytes)} bytes in 3 pieces', text)
        self.assertIn(f'{len(self.bytes)} bytes, SHA-256 {hashlib.sha256(self.bytes).hexdigest()}, 3 piece(s)', text)


class TheReader(unittest.TestCase):
    def test_a_split_record_reads_as_the_whole_one(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'rontrace.ranges'
            path.write_bytes(record())

            def read():
                rec = ranges.Record(str(path))
                with closing(rec.f):
                    sets = list(rec.sets())
                    return rec.size, sets, [rec.body(s) for s in sets]
            whole = read()
            self.assertEqual(len(whole[1]), 2)
            self.assertEqual(whole[2][1][0][5], b'wxyz')
            # 100 bytes a piece of 264: each cut falls inside a set's header.
            self.assertIsNotNone(split.split(path, piece=100, compress=None, min_age=0, whole=0))
            self.assertEqual(len(split.pieces(path)), 3)
            self.assertEqual(read(), whole)


class ADump(unittest.TestCase):
    """Item 5034: a text dump past the line, kept in pieces under every name."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        base = Path(self.tmp.name)
        self.logs, self.golden = base / 'Logs', base / 'golden'
        self.logs.mkdir()
        (self.golden / 'run9' / 'map-14').mkdir(parents=True)
        self.bytes = b'BEGIN GAME\r\n' + b''.join(b' BEGIN FRAME %d\r\n  x 1\r\n' % f for f in range(60))
        self.name = self.logs / 'gamelog-run9-window.txt'
        self.take = self.golden / 'run9' / 'map-14' / 'gamelog.txt'
        self.name.write_bytes(self.bytes)
        os.link(self.name, self.take)
        (self.logs / 'gamelog-run8-small.txt').write_bytes(b'BEGIN GAME\r\n')
        old = time.time() - 3600
        os.utime(self.name, (old, old))

    def tearDown(self):
        self.tmp.cleanup()

    def test_both_names_hold_the_pieces_and_the_whole_file_goes(self):
        self.assertEqual(split.dumps(self.logs, self.golden, whole=200), [(self.name, [self.take])])
        done = split.split(self.name, piece=300, compress=None, whole=200, names=[self.take])
        self.assertEqual(done['names'], [str(self.take)])
        for n in (self.name, self.take):
            parts = split.pieces(n)
            self.assertEqual(len(parts), len(self.bytes) // 300 + 1)
            self.assertEqual(b''.join(q.read_bytes() for q in parts), self.bytes)
            self.assertTrue(all(q.stat().st_nlink == 2 for q in parts), 'each piece is one file under two names')
        self.assertEqual(split.dumps(self.logs, self.golden, whole=200), [(self.name, [self.take])],
                         'a dump in pieces is still listed, for --check and --join')
        self.assertEqual(split.join(self.name, names=[self.take]), (len(self.bytes), hashlib.sha256(self.bytes).hexdigest()))
        for n in (self.name, self.take):
            self.assertEqual(split.pieces(n), [n])
            self.assertEqual(n.read_bytes(), self.bytes)
        self.assertEqual(self.name.stat().st_ino, self.take.stat().st_ino)

    def test_a_name_outside_the_two_trees_is_refused(self):
        os.link(self.name, Path(self.tmp.name) / 'elsewhere.txt')
        with self.assertRaises(split.Refused):
            split.split(self.name, piece=300, compress=None, whole=200, names=[self.take])
        self.assertEqual(split.pieces(self.name), [self.name])
        self.assertEqual(self.name.read_bytes(), self.bytes)

    def test_the_command_splits_every_dump_past_the_line(self):
        real = (split.PIECE, split.WHOLE)
        split.PIECE, split.WHOLE = 300, 200
        self.addCleanup(lambda: (setattr(split, 'PIECE', real[0]), setattr(split, 'WHOLE', real[1])))
        out, sys.stdout = sys.stdout, io.StringIO()
        try:
            code = split.main(['--dumps', '--logs', str(self.logs), '--golden', str(self.golden)])
            text = sys.stdout.getvalue()
        finally:
            sys.stdout = out
        self.assertEqual(code, 0, text)
        self.assertIn(f'linked under {self.take}', text)
        self.assertEqual(len(split.pieces(self.take)), len(self.bytes) // 300 + 1)
        self.assertEqual(split.pieces(self.logs / 'gamelog-run8-small.txt'), [self.logs / 'gamelog-run8-small.txt'])


class TheFiling(unittest.TestCase):
    def test_filing_a_take_splits_its_record(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            golden, logs = base / 'golden', base / 'Logs'
            logs.mkdir()
            d = golden / 'run1772' / 'map-7'
            d.mkdir(parents=True)
            (d / 'gamelog_p.txt').write_text(' MAP_STYLE 7\n')
            (d / 'rontrace.log').write_bytes(b'RONT' + bytes(28))
            (d / 'rontrace.ranges').write_bytes(record())
            real, split.PIECE = split.PIECE, 100
            self.addCleanup(setattr, split, 'PIECE', real)
            whole, split.WHOLE = split.WHOLE, 0
            self.addCleanup(setattr, split, 'WHOLE', whole)
            out = io.StringIO()
            filerun.file_run(golden, logs, 'run1772', 'sample', out=out)
            self.assertEqual(len(split.pieces(d / 'rontrace.ranges')), 3)
            self.assertEqual(b''.join(p.read_bytes() for p in split.pieces(d / 'rontrace.ranges')), record())
            self.assertIn('in 3 pieces', out.getvalue())
            # A dry run touches nothing, and a take with no record files as before.
            for p in split.pieces(d / 'rontrace.ranges'):
                p.unlink()
            out = io.StringIO()
            filerun.file_run(golden, logs, 'run1772', 'sample', force=True, out=out)
            self.assertNotIn('pieces', out.getvalue())


if __name__ == '__main__':
    unittest.main()
