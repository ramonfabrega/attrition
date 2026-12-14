"""`tools/trace/sums.py` (item 5033; DECISIONS 173 §5): a trace log's sums
file and the lister of what each test takes from a log.

(a) a sums file is the header with word 7 `SUMS` and every FRAME, INFO and
    checksum record of the log, in order, and nothing else; with the head
    (item 5048, the default) word 6 is `HEAD` and every record before the
    first FRAME is kept whole, however the reads fall;
(b) `--check` catches a sums file that is not the log's: a dropped record,
    a draw let in, a header word;
(c) the lister's rows sort each log: sums only, sums and the setup path
    (setup), a draws or functions row (whole), none (unread); a row naming
    the sums file counts for its log, and a file under two names takes the
    stronger class of the two;
(d) `--write` writes only the sums and setup logs' files, one file beside
    every name of the log (item 5048), and leaves a log it serves alone;
(e) a take's filing (`unattended_capture.file_sums`) writes every map's
    sums file, and says a log it cannot read rather than failing the take;
(f) `freeze.py --logs` (item 5051) takes a served or unread log under every
    name and never a whole one, refuses a log with a name the listing does
    not hold, a served log without its sums beside every name and a fresh
    one, and its thaw brings back every name.
"""
import io
import os
import struct
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'trace'))
import sums  # noqa: E402
import freeze  # noqa: E402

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
            sums.main([str(self.log), '--no-head'])
        got = Path(f'{self.log}.sums').read_bytes()
        head = HEAD[:7] + [sums.SUMS]
        self.assertEqual(got, pack(head, [r for r in RECORDS if r[0] in (2, 5, 13)]))
        self.assertFalse(sums.has_head(f'{self.log}.sums'))
        self.assertEqual(sums.check(self.log), [])

    def test_with_the_head_every_record_before_the_first_frame_stays(self):
        # A head of three records before the first FRAME, two of them draws,
        # and a kind whose low byte is a kept one's but whose word is not.
        records = [RECORDS[0], RECORDS[2], [0x102, 0, 0, 0, 0, 0, 0, 0], *RECORDS[1:], [0x10D, 0, 0, 0, 0, 0, 0, 0]]
        self.log.write_bytes(pack(HEAD, records))
        want = pack(HEAD[:6] + [sums.HEAD, sums.SUMS],
                    records[:3] + [r for r in records[3:] if r[0] in (2, 5, 13)])
        old = sums.CHUNK
        try:
            for chunk in (1, 2, 3, 1 << 22):  # the head ends inside a read, and across reads
                sums.CHUNK = chunk
                self.assertEqual(sums.sums_bytes(self.log), want, chunk)
        finally:
            sums.CHUNK = old
        with redirect_stdout(io.StringIO()):
            sums.main([str(self.log)])
        self.assertTrue(sums.has_head(f'{self.log}.sums'))
        self.assertEqual(Path(f'{self.log}.sums').read_bytes(), want)
        self.assertEqual(sums.check(self.log), [])
        # A sums-only file stood in for the head is caught.
        Path(f'{self.log}.sums').write_bytes(
            pack(HEAD[:6] + [sums.HEAD, sums.SUMS], [r for r in records if r[0] in (2, 5, 13)]))
        self.assertNotEqual(sums.check(self.log), [])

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

    def test_write_takes_the_sums_and_setup_logs_alone(self):
        other = self.root / 'run2/map-14/rontrace.log'
        setup = self.root / 'run3/map-14/rontrace.log'
        for p in (other, setup):
            p.parent.mkdir(parents=True)
            p.write_bytes(pack(HEAD, RECORDS))
        logs = self.root / 'Logs'
        logs.mkdir()
        twin = logs / 'rontrace-run3.log'
        alone = logs / 'rontrace-run4.log'
        os.link(setup, twin)
        alone.write_bytes(pack(HEAD, RECORDS))
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(
            row('sums', self.log, 'a') + row('functions', other, 'b') + row('sums', setup, 'c')
            + row('setup', twin, 'unnamed') + row('setup', alone, 'unnamed'))
        old = sums.ROOTS
        sums.ROOTS = (str(self.root),)
        try:
            with redirect_stdout(io.StringIO()):
                sums.main(['--audit', str(audit), '--write'])
            self.assertTrue(Path(f'{self.log}.sums').is_file())
            self.assertFalse(Path(f'{other}.sums').exists())
            # The setup log's file is one file under both names, with the head,
            # and the archive-only log keeps its own beside its one name.
            self.assertTrue(os.path.samefile(f'{setup}.sums', f'{twin}.sums'))
            self.assertTrue(sums.has_head(f'{twin}.sums'))
            self.assertEqual(sums.check(twin), [])
            self.assertTrue(sums.has_head(f'{alone}.sums'))
            # A second run finds every one served and writes nothing.
            said = io.StringIO()
            with redirect_stdout(said):
                sums.main(['--audit', str(audit), '--write'])
            self.assertNotIn('wrote', said.getvalue())
            self.assertIn('served  setup     2 logs', said.getvalue())
        finally:
            sums.ROOTS = old

    def test_a_take_s_filing_writes_its_sums(self):
        bad = self.root / 'run1/map-7/rontrace.log'
        bad.parent.mkdir(parents=True)
        bad.write_bytes(b'RONT')
        said = io.StringIO()
        unattended_capture.file_sums(self.root / 'run1', out=said)
        self.assertEqual(sums.check(self.log), [])
        self.assertFalse(Path(f'{bad}.sums').exists())
        self.assertIn('no sums file', said.getvalue())


    def test_the_log_freeze_takes_served_and_unread_logs_under_every_name(self):
        def take(run, records=RECORDS):
            p = self.root / f'{run}/map-14/rontrace.log'
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(pack(HEAD, records))
            return p
        logs = self.root / 'Logs'
        logs.mkdir()
        setup, whole, unread, fresh, stray = (take(r) for r in ('run2', 'run3', 'run4', 'run5', 'run6'))
        twin = logs / 'rontrace-run2.log'
        os.link(setup, twin)
        os.link(stray, self.root / 'elsewhere.log')  # a name no listing holds
        old = time.time() - 2 * 86400
        for p in (self.log, setup, whole, unread, stray):
            os.utime(p, (old, old))
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(
            row('sums', self.log, 'a') + row('setup', twin, 'unnamed') + row('draws', whole, 'b'))
        listing = self.root / 'listing.json'
        saved = sums.ROOTS
        sums.ROOTS = (str(self.root),)
        try:
            with redirect_stdout(io.StringIO()):
                sums.main(['--audit', str(audit), '--write'])
                for p in (self.log, setup):
                    os.utime(p, (old, old))
                sums.main(['--audit', str(audit), '--json', str(listing)])
        finally:
            sums.ROOTS = saved
        real = os.path.realpath
        plan, refused = freeze.log_plan(listing, 24)
        self.assertEqual(sorted((real(p), [real(a) for a in also], c) for p, also, c, _ in plan), sorted([
            (real(self.log), [], 'sums'), (real(setup), [real(twin)], 'setup'), (real(unread), [], 'unread')]))
        self.assertEqual(len(refused), 2, refused)  # the fresh one and the stray name
        self.assertTrue(any('changed in the last' in r for r in refused))
        self.assertTrue(any('names on disk' in r for r in refused))
        # `--only`: a battery's own runs, off its booking gate's rows (the
        # pass of 2026-12-13). A run is named by its directory or by its
        # `Logs` name, and a log that listing calls unread is left: a scoped
        # gate runs fewer readers than a whole one.
        plan, refused = freeze.log_plan(listing, 24, only=('run2', 'run9'))
        self.assertEqual([(real(p), [real(a) for a in also], c) for p, also, c, _ in plan],
                         [(real(setup), [real(twin)], 'setup')])
        self.assertEqual(refused, [])
        plan, refused = freeze.log_plan(listing, 24, only=('run1', 'run4', 'run5'))
        self.assertEqual([(real(p), c) for p, _, c, _ in plan], [(real(self.log), 'sums')])
        self.assertEqual(len(refused), 2, refused)
        self.assertTrue(all('unread, and `--only` takes no log a listing calls unread' in r for r in refused))
        out = io.StringIO()
        with redirect_stdout(out):
            freeze.main(['--logs', str(listing), '--only', 'run2', '--dry-run'])
        self.assertIn('setup 1 logs', out.getvalue())
        self.assertNotIn('unread', out.getvalue())
        body = setup.read_bytes()
        with redirect_stdout(io.StringIO()):
            freeze.main(['--logs', str(listing), '--level', '3'])
        for p in (self.log, setup, twin, unread):
            self.assertFalse(p.exists(), p)
        self.assertTrue(whole.exists() and fresh.exists())
        self.assertTrue(Path(f'{twin}.sums').is_file() and Path(f'{setup}.sums').is_file())
        with redirect_stdout(io.StringIO()):
            freeze.main(['--thaw', str(setup)])
        self.assertEqual(setup.read_bytes(), body)
        self.assertTrue(os.path.samefile(setup, twin))


if __name__ == '__main__':
    unittest.main()
