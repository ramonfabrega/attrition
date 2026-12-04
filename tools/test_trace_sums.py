"""`tools/trace/sums.py` (item 5033; DECISIONS 173 §5): a trace log's sums
file and the lister of what each test takes from a log.

(a) a sums file is the header with word 7 `SUMS` and every FRAME, INFO and
    checksum record of the log, in order, and nothing else;
(b) `--check` catches a sums file that is not the log's: a dropped record,
    a draw let in, a header word;
(c) the lister's rows sort each log: sums only, sums and the setup path
    (setup), a draws or functions row (whole), none (unread); a row naming
    the sums file counts for its log, and a file under two names takes the
    stronger class of the two;
(d) `--write` writes only the sums logs' files;
(e) a take's filing (`unattended_capture.file_sums`) writes every map's
    sums file, and says a log it cannot read rather than failing the take.
"""
import io
import os
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'trace'))
import sums  # noqa: E402

sys.path.insert(0, str(Path(__file__).resolve().parent / 'explore'))
import unattended_capture  # noqa: E402

HEAD = [sums.MAGIC, 2, 0x400000, 0x1000, 0x6C4000, 0xBC69, 0xFFFFFFFF, 0xFFFFFFFE]
RECORDS = [
    [0, 0x401000, 0, 0, 0, 0, 0, 0xFFFFFFFF],
    [2, 0, 7, 0, 0, 0, 0, 0],
    [3, 0x6C46E2, 0xE37A8C, 5, 0, 0, 0, 0],
    [13, 0, 0x5000, 1, 2, 3, 4, 0],
    [7, 0x6C8D11, 0, 0, 0, 0, 0, 0],
    [8, 0x6C8D11, 0, 0, 0, 0, 0, 0],
    [2, 1, 9, 0, 0, 0, 0, 1],
    [5, 7, 0, 0, 0, 0, 0, 1],
]


def pack(head, records):
    return b''.join(struct.pack('<8I', *r) for r in [head, *records])


def row(kind, path, test):
    return f"{kind}\t{str(path).encode().hex()}\t{test.encode().hex()}\n"


class Sums(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.root = Path(self.dir.name)
        self.log = self.root / 'run1/map-14/rontrace.log'
        self.log.parent.mkdir(parents=True)
        self.log.write_bytes(pack(HEAD, RECORDS))

    def tearDown(self):
        self.dir.cleanup()

    def test_a_sums_file_keeps_frames_info_and_sums_only(self):
        with redirect_stdout(io.StringIO()):
            sums.main([str(self.log)])
        got = Path(f'{self.log}.sums').read_bytes()
        head = HEAD[:7] + [sums.SUMS]
        self.assertEqual(got, pack(head, [r for r in RECORDS if r[0] in (2, 5, 13)]))
        self.assertEqual(sums.check(self.log), [])

    def test_check_catches_a_sums_file_that_is_not_the_log_s(self):
        good = pack(HEAD[:7] + [sums.SUMS], [r for r in RECORDS if r[0] in (2, 5, 13)])
        out = Path(f'{self.log}.sums')
        for bad in (
            good[:-32],                                    # a record dropped
            good + struct.pack('<8I', *RECORDS[2]),        # a draw let in
            pack(HEAD[:7] + [0], [r for r in RECORDS if r[0] in (2, 5, 13)]),  # not marked
        ):
            out.write_bytes(bad)
            self.assertNotEqual(sums.check(self.log), [], bad[:32])

    def test_the_lister_sorts_each_log(self):
        other = self.root / 'run2/map-14/rontrace.log'
        third = self.root / 'run3/map-14/rontrace.log'
        for p in (other, third):
            p.parent.mkdir(parents=True)
            p.write_bytes(pack(HEAD, RECORDS))
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(
            row('sums', f'{self.log}.sums', 'a') + row('sums', other, 'b') + row('draws', other, 'c'))
        listed = sums.rows([audit])
        cls = sums.classes(listed, [os.path.realpath(p) for p in (self.log, other, third)])
        self.assertEqual(
            [cls[os.path.realpath(p)] for p in (self.log, other, third)], ['sums', 'whole', 'unread'])

    def test_a_log_takes_the_strongest_class_of_its_names(self):
        twin = self.root / 'Logs/rontrace-run1.log'
        twin.parent.mkdir()
        os.link(self.log, twin)
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(row('sums', self.log, 'a') + row('setup', twin, 'unnamed'))
        cls = sums.classes(sums.rows([audit]), [os.path.realpath(self.log)])
        self.assertEqual((cls[os.path.realpath(self.log)], cls[os.path.realpath(twin)]), ('setup', 'setup'))

    def test_write_takes_the_sums_logs_alone(self):
        other = self.root / 'run2/map-14/rontrace.log'
        other.parent.mkdir(parents=True)
        other.write_bytes(pack(HEAD, RECORDS))
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(row('sums', self.log, 'a') + row('functions', other, 'b'))
        old = sums.ROOTS
        sums.ROOTS = (str(self.root),)
        try:
            with redirect_stdout(io.StringIO()):
                sums.main(['--audit', str(audit), '--write'])
        finally:
            sums.ROOTS = old
        self.assertTrue(Path(f'{self.log}.sums').is_file())
        self.assertFalse(Path(f'{other}.sums').exists())

    def test_a_take_s_filing_writes_its_sums(self):
        bad = self.root / 'run1/map-7/rontrace.log'
        bad.parent.mkdir(parents=True)
        bad.write_bytes(b'RONT')
        said = io.StringIO()
        unattended_capture.file_sums(self.root / 'run1', out=said)
        self.assertEqual(sums.check(self.log), [])
        self.assertFalse(Path(f'{bad}.sums').exists())
        self.assertIn('no sums file', said.getvalue())


if __name__ == '__main__':
    unittest.main()
