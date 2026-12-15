"""`tools/trace/slice.py` and `tools/trace/freeze.py` (item 5036; DECISIONS
173 §5): a ranges record cut to the sets its tests read, and the record
gone cold under zstd and back.

(a) the lister's rows name the sets a slice keeps; every header is kept,
    and a slice reads back as its record's (`--check`);
(b) a slice that is not the record's is caught: a byte of a kept set, a
    header-only header;
(c) a re-slice keeps what the slice kept, and refuses when the record is
    frozen and a new set is asked;
(d) `ranges.py check` reads a slice: header-only sets are not re-summed;
(e) freezing removes the pieces only after the read-back, and `--thaw`
    restores them byte for byte;
(f) freezing refuses a record with no slice, a piece with a second name,
    a file not named `rontrace.ranges`, and a frozen record.
"""
import hashlib
import io
import os
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'trace'))
import freeze  # noqa: E402
import ranges  # noqa: E402
import slice as slicer  # noqa: E402


def record_bytes(nsets=5):
    """A record as `ranges.h` writes one: `nsets` sets of line 5's ranges."""
    b = bytearray(struct.pack('<8I', ranges.MAGIC, ranges.VERSION, 0x500000, 0xFF, 0, 0, 0, 0))
    for i in range(nsets):
        data = bytes([65 + i]) * (3 + i)
        v = [1] * 16
        v[5] = ranges.adler([data])
        v[15] = sum(v[:15]) & 0xFFFFFFFF
        b += ranges.SET.pack(ranges.SET_MAGIC, i - 1, 0, 0x53FB68, 1, 0, 1, len(data), *v)
        b += ranges.ENTRY.pack(5, 0, 0, 0x808419, 0x1234, len(data))
        b += data + b'\0' * ((4 - len(data) % 4) % 4)
    return bytes(b)


def hexs(text):
    return text.encode().hex()


TEST_LEVEL = 3


class Case(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = Path(self.tmp.name)
        self.take = self.dir / 'run1' / 'map-14'
        self.take.mkdir(parents=True)
        self.record = self.take / 'rontrace.ranges'
        self.bytes = record_bytes()
        self.record.write_bytes(self.bytes)
        self.audit = self.dir / 'audit'
        self.audit.mkdir()
        # No test here compresses at the tool's own level. `zstd -T0 -19
        # --long=31` fed from a pipe holds 1,107 MiB whatever it is fed
        # (4,000 bytes, measured 2026-12-15; 138 at level 3), the offline
        # step's ceiling is 1,024, and its sampler looks every two seconds:
        # a default-level freeze of a 40-byte record killed three of lane
        # 5260's eight gates and no booking gate (DECISIONS 187 §4).
        real = freeze.freeze
        freeze.freeze = lambda record, level, also=(): real(record, min(level, TEST_LEVEL), also)
        self.addCleanup(setattr, freeze, 'freeze', real)

    def tearDown(self):
        self.tmp.cleanup()

    def rows(self, *rows, name='1.sets'):
        with open(self.audit / name, 'a') as f:
            for kind, path, index in rows:
                f.write(f'{kind}\t{hexs(str(path))}\t{index}\t{hexs("t")}\n')

    def run_quiet(self, fn, *args):
        out = io.StringIO()
        with redirect_stdout(out):
            code = fn(*args)
        return code, out.getvalue()


class Slice(Case):
    def test_a_slice_keeps_every_header_and_the_listed_sets(self):
        self.rows(('first', self.record, 2), ('body', self.record, 2), ('headers', self.record, '-'),
                  ('body', self.record, 4))
        self.assertEqual(self.run_quiet(slicer.main, ['--audit', str(self.audit)])[0], 0)
        self.assertFalse(slicer.slice_of(self.record).exists(), 'without --write nothing is written')
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(code, 0, out)
        sl = slicer.slice_of(self.record)
        self.assertEqual(slicer.kept_in(sl), {2, 4})
        self.assertEqual(slicer.check(self.record, sl), [])
        rec = ranges.Record(str(sl))
        self.addCleanup(rec.f.close)
        self.assertTrue(rec.slice)
        sets = list(rec.sets())
        self.assertEqual([s['frame'] for s in sets], [-1, 0, 1, 2, 3])
        self.assertEqual([s['header_only'] for s in sets], [True, True, False, True, False])
        self.assertEqual(rec.body(sets[2])[0][5], b'CCCCC')
        self.assertLess(sl.stat().st_size, len(self.bytes))

    def test_a_wide_reader_s_record_stays_whole(self):
        self.rows(*[('body', self.record, i) for i in range(4)])
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write'])
        self.assertEqual(code, 0, out)
        self.assertIn('stays whole', out)
        self.assertFalse(slicer.slice_of(self.record).exists())
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertTrue(slicer.slice_of(self.record).exists(), out)

    def test_a_large_slice_is_kept_in_pieces_and_read_as_one(self):
        self.rows(('body', self.record, 1), ('body', self.record, 3))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        sl = slicer.slice_of(self.record)
        whole = sl.read_bytes()
        real = slicer.splitter.PIECE
        slicer.splitter.PIECE = 100
        try:
            slicer.store(sl, whole=100)
        finally:
            slicer.splitter.PIECE = real
        parts = slicer.splitter.pieces(sl)
        self.assertGreater(len(parts), 2)
        self.assertEqual(b''.join(p.read_bytes() for p in parts), whole)
        self.assertEqual(slicer.check(self.record, sl), [])
        self.assertEqual(slicer.kept_in(sl), {1, 3})
        # A re-slice removes the old pieces before it writes.
        self.rows(('body', self.record, 0), name='2.sets')
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(code, 0, out)
        self.assertEqual(slicer.splitter.pieces(sl), [sl])
        self.assertEqual(slicer.check(self.record, sl), [])
        self.assertEqual(slicer.kept_in(sl), {0, 1, 3})

    def test_a_row_naming_the_slice_counts_for_its_record(self):
        self.rows(('body', self.record, 1))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.rows(('body', slicer.slice_of(self.record), 3), name='2.sets')
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(code, 0, out)
        self.assertEqual(slicer.kept_in(slicer.slice_of(self.record)), {1, 3}, 'a re-slice keeps what it kept')

    def test_a_slice_that_is_not_the_record_s_is_caught(self):
        self.rows(('body', self.record, 1))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        sl = slicer.slice_of(self.record)
        good = sl.read_bytes()
        bad = bytearray(good)
        bad[-4] ^= 1  # a byte past the kept set's header: its data or the last header's word
        sl.write_bytes(bytes(bad))
        self.assertNotEqual(slicer.check(self.record, sl), [])
        self.assertEqual(self.run_quiet(slicer.main, ['--check', str(self.record)])[0], 1)
        sl.write_bytes(good)
        self.assertEqual(self.run_quiet(slicer.main, ['--check', str(self.record)])[0], 0)
        # A kept set's ranges, one byte off.
        f, _, sets, _ = slicer.scan(sl)
        f.close()
        at = sets[1][0] + ranges.SET.size + 16
        bad = bytearray(good)
        bad[at] ^= 1
        sl.write_bytes(bytes(bad))
        self.assertIn('set 1: not the record', ' '.join(slicer.check(self.record, sl)))

    def test_a_frozen_record_asked_a_new_set_is_refused(self):
        self.rows(('body', self.record, 1))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(self.run_quiet(freeze.main, [str(self.record)])[0], 0)
        self.assertIn(f'"-{TEST_LEVEL}"', freeze.frozen(self.record).read_text(),
                      "a test's freeze at the tool's default level is a gibibyte of zstd under a 1,024 MiB ceiling")
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(code, 0, 'nothing new is asked')
        self.assertIn('nothing new', out)
        self.rows(('body', self.record, 2), name='2.sets')
        code, out = self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        self.assertEqual(code, 1)
        self.assertIn('thaw it', out)

    def test_a_short_slice_fails_against_the_rows(self):
        self.rows(('body', self.record, 1))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        args = ['--check', str(self.record), '--audit', str(self.audit)]
        self.assertEqual(self.run_quiet(slicer.main, args)[0], 0)
        self.rows(('body', self.record, 3), name='2.sets')
        code, out = self.run_quiet(slicer.main, args)
        self.assertEqual(code, 1)
        self.assertIn('not kept: [3]', out)
        self.run_quiet(freeze.main, [str(self.record), '--level', '1'])
        code, out = self.run_quiet(slicer.main, args)
        self.assertEqual(code, 1, 'a frozen record\'s slice is held against the rows')
        self.assertIn('frozen', out)

    def test_ranges_check_reads_a_slice(self):
        self.rows(('body', self.record, 0))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])
        rec = ranges.Record(str(slicer.slice_of(self.record)))
        code, out = self.run_quiet(ranges.check, rec, None)
        rec.f.close()
        self.assertEqual(code, 0, out)
        self.assertIn('4 kept as headers only', out)


class Freeze(Case):
    def sliced(self):
        self.rows(('body', self.record, 0))
        self.run_quiet(slicer.main, ['--audit', str(self.audit), '--write', '--max-share', '1'])

    def test_a_record_in_pieces_freezes_and_thaws_byte_for_byte(self):
        self.sliced()
        cut = len(self.bytes) // 2
        self.record.write_bytes(self.bytes[:cut])
        Path(f'{self.record}.1').write_bytes(self.bytes[cut:])
        code, out = self.run_quiet(freeze.main, [str(self.record), '--level', '3'])
        self.assertEqual(code, 0, out)
        self.assertFalse(self.record.exists())
        self.assertFalse(Path(f'{self.record}.1').exists())
        self.assertTrue(freeze.zst(self.record).is_file())
        self.assertIn(hashlib.sha256(self.bytes).hexdigest(), freeze.frozen(self.record).read_text())
        self.assertEqual(self.run_quiet(freeze.main, [str(self.record)])[0], 1, 'a frozen record is refused')
        self.run_quiet(freeze.main, ['--thaw', str(self.record)])
        self.assertEqual(self.record.read_bytes() + Path(f'{self.record}.1').read_bytes(), self.bytes)
        self.assertEqual(len(self.record.read_bytes()), cut, 'each piece at its own length')
        self.assertFalse(freeze.zst(self.record).exists())
        self.assertFalse(freeze.frozen(self.record).exists())

    def test_a_read_back_that_differs_removes_nothing(self):
        self.sliced()
        real = freeze.read_back
        freeze.read_back = lambda path: ('0' * 64, 0)
        try:
            with self.assertRaises(SystemExit):
                self.run_quiet(freeze.main, [str(self.record), '--level', '1'])
        finally:
            freeze.read_back = real
        self.assertEqual(self.record.read_bytes(), self.bytes)
        self.assertFalse(freeze.zst(self.record).exists())
        self.assertFalse(Path(f'{freeze.zst(self.record)}.tmp').exists())

    def test_a_thaw_that_differs_writes_nothing(self):
        self.sliced()
        self.run_quiet(freeze.main, [str(self.record), '--level', '1'])
        note = freeze.frozen(self.record)
        note.write_text(note.read_text().replace('"sha256": "', '"sha256": "0'))
        with self.assertRaises(SystemExit):
            self.run_quiet(freeze.main, ['--thaw', str(self.record)])
        self.assertFalse(self.record.exists())
        self.assertFalse(Path(f'{self.record}.thaw').exists())
        self.assertTrue(freeze.zst(self.record).is_file(), 'the frozen record stands')

    def test_refusals(self):
        code, out = self.run_quiet(freeze.main, [str(self.record)])
        self.assertEqual(code, 1)
        self.assertIn('no slice', out)
        self.sliced()
        other = self.dir / 'twin'
        os.link(self.record, other)
        code, out = self.run_quiet(freeze.main, [str(self.record)])
        self.assertEqual(code, 1)
        self.assertIn('second name', out)
        other.unlink()
        log = self.take / 'rontrace.log'
        log.write_bytes(self.bytes)
        code, out = self.run_quiet(freeze.main, [str(log), '--unsliced'])
        self.assertEqual(code, 1)
        self.assertIn('not a ranges record', out)
        self.assertTrue(log.exists() and self.record.exists())
        sl = slicer.slice_of(self.record)
        bad = bytearray(sl.read_bytes())
        bad[-1] ^= 1
        sl.write_bytes(bytes(bad))
        code, out = self.run_quiet(freeze.main, [str(self.record)])
        self.assertEqual(code, 1)
        self.assertIn('does not read back', out)


if __name__ == '__main__':
    unittest.main()
