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
    stronger class of the two; a log a test asked the fixture audit's door
    for and no reader read (a `.tsv` request, no `.logs` row) is `asked`,
    gets no sums file and is never in the freeze's plan (pass 1227);
(d) `--write` writes only the sums and setup logs' files, one file beside
    every name of the log (item 5048), and leaves a log it serves alone;
(e) a take's filing (`unattended_capture.file_sums`) writes every map's
    sums file, and says a log it cannot read rather than failing the take;
(f) `freeze.py --logs` (item 5051) takes a served or unread log under every
    name and never a whole one, refuses a log with a name the listing does
    not hold, a served log without its sums beside every name and a fresh
    one, and its thaw brings back every name;
(g) no crate opens a trace log raw beside its name: a raw open writes no
    lister row (`RawOpens`, a pinned list that may only shrink).
"""
import io
import json
import os
import re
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


def ask(path, test, present=1):
    """A fixture audit request row (`testenv::fixture_audit::append`):
    present, the name the door handed out and the test, in hex."""
    return f"{present}\t{str(path).encode().hex()}\t{test.encode().hex()}\n"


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

    def test_a_log_a_test_asks_the_door_for_is_never_unread(self):
        # Pass 1227 (2026-12-20): `the_value_sweep_s_files_carry_their_value`
        # asked `testenv::experiment` for run2691's take and read none of
        # it (value 88's take stalled, so no scorer reads it). The request
        # stood in the gate's `.tsv` rows, no reader wrote a `.logs` row, the
        # listing called the log `unread`, the freeze took it with no sums
        # file beside it, and the next whole gate read `1 missing fixtures`.
        take = self.root / 'run2691/map-14/rontrace.log'
        both = self.root / 'run2692/map-14/rontrace.log'
        for p in (take, both):
            p.parent.mkdir(parents=True)
            p.write_bytes(pack(HEAD, RECORDS))
        logs = self.root / 'Logs'
        logs.mkdir()
        filed = logs / 'rontrace-run7.log'  # the dump door's bare name
        filed.write_bytes(pack(HEAD, RECORDS))
        old = time.time() - 2 * 86400
        for p in (self.log, take, both, filed):
            os.utime(p, (old, old))
        audit = self.root / 'audit'
        audit.mkdir()
        (audit / '1.logs').write_text(row('sums', self.log, 'a') + row('sums', both, 'b'))
        (audit / '1.tsv').write_text(
            ask(take, 'diff::held_thirty_fourth::tests::the_value_sweep_s_files_carry_their_value')
            + ask(f'{both}.sums', 'c') + ask('rontrace-run7.log', 'd')
            + ask(self.root / 'recordings/item5383-v088-start254.rcx', 'e', present=0))
        listing = self.root / 'listing.json'
        saved, env = sums.ROOTS, os.environ.get('RON_GAMELOG_DIR')
        sums.ROOTS = (str(self.root),)
        os.environ['RON_GAMELOG_DIR'] = str(logs)
        try:
            with redirect_stdout(io.StringIO()):
                sums.main(['--audit', str(audit), '--write'])
                for p in (self.log, both):
                    os.utime(p, (old, old))
                sums.main(['--audit', str(audit), '--json', str(listing)])
        finally:
            sums.ROOTS = saved
            if env is None:
                os.environ.pop('RON_GAMELOG_DIR', None)
            else:
                os.environ['RON_GAMELOG_DIR'] = env
        real = os.path.realpath
        got = json.loads(listing.read_text())
        self.assertEqual([got[real(p)]['class'] for p in (take, filed, both, self.log)],
                         ['asked', 'asked', 'sums', 'sums'])
        self.assertIn('diff::held_thirty_fourth::tests::the_value_sweep_s_files_carry_their_value',
                      got[real(take)]['tests'])
        # No sums file is written for a log only asked, and the freeze
        # leaves it whole: the door hands out the log while it stands.
        self.assertFalse(Path(f'{take}.sums').exists() or Path(f'{filed}.sums').exists())
        plan, _ = freeze.log_plan(listing, 24)
        self.assertEqual(sorted(real(p) for p, _, _, _ in plan), sorted([real(self.log), real(both)]))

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


REPO = Path(__file__).resolve().parent.parent
RAW_OPEN = re.compile(
    r'\b(?:File::open|fs::read|fs::read_to_string|BufReader::(?:new|with_capacity)'
    r'|OpenOptions::new|Mmap::map)\s*\(')
# A trace log's name: a string literal holding `rontrace` and `.log` (a
# take's `rontrace.log`, the archive's `rontrace-<run>.log`, a `format!` of
# either), or a constant that holds one.
TRACE_NAME = re.compile(r'"[^"]*rontrace[^"]*\.log[^"]*"|\bLONG_TRACE\b|\bRUN\d+[a-z]?_TRACE\b')
WINDOW = 12  # lines before a raw open, its own included
# `(file, the open's line as written)` and why it is not a trace log's
# read. The list may only shrink.
RAW_OPENS_BESIDE_A_TRACE = {
    ('crates/rondata/src/diff/checksum_frames.rs',
     'let values = std::fs::read_to_string(format!("{dir}/{run}/values.tsv")).unwrap();'):
        "a packet's values table; the take beside it is read by `hook`, through the door",
}


def raw_opens_beside_a_trace(text):
    """`[(line, text)]`: every raw open in Rust `text` with a trace log's
    name in the `WINDOW` lines up to it, comment lines aside."""
    code = ['' if line.lstrip().startswith('//') else line for line in text.splitlines()]
    return [(i + 1, line.strip()) for i, line in enumerate(code)
            if RAW_OPEN.search(line)
            and any(TRACE_NAME.search(w) for w in code[max(0, i + 1 - WINDOW):i + 1])]


class RawOpens(unittest.TestCase):
    """**No test reads a trace log but through `trace::Log`** (pass 1228):
    `Log::read` writes the lister's row the freeze's listing classes a log
    by, and reads a cold log as its sums file. A raw open of a trace log
    writes no row, so its log reads `unread` and goes cold under it (the
    class pass 1227's freeze fell into from the door's side; `Sums.test_a_log_a_test_asks_the_door_for_is_never_unread`).
    `capture::readers` counts rondata's raw opens by file; this scans every
    crate, `client`, `render` and `sim` too, for a raw open within a few
    lines of a trace log's name. Seen red with a raw read of `golden`'s
    take added under its `trace` path."""

    def test_the_scan_finds_a_raw_read_of_a_take(self):
        text = ('let t = format!("{dir}/{run}/map-14/rontrace.log");\n'
                '// std::fs::read(&t) in a comment is not a read\n'
                'let bytes = std::fs::read(&t)?;\n'
                'let log = rondata::trace::Log::read(&t)?;\n')
        self.assertEqual(raw_opens_beside_a_trace(text), [(3, 'let bytes = std::fs::read(&t)?;')])

    def test_no_raw_open_sits_beside_a_trace_log_s_name(self):
        found = {}
        for path in sorted(REPO.glob('crates/*/**/*.rs')):
            rel = str(path.relative_to(REPO))
            for n, line in raw_opens_beside_a_trace(path.read_text()):
                found[(rel, line)] = n
        new = sorted(f'{f}:{n}  {line}' for (f, line), n in found.items()
                     if (f, line) not in RAW_OPENS_BESIDE_A_TRACE)
        stale = sorted(f'{f}  {line}' for f, line in RAW_OPENS_BESIDE_A_TRACE if (f, line) not in found)
        self.assertEqual(new, [], 'a raw open beside a trace log\'s name: read the log through '
                         '`rondata::trace::Log::read` (or `Trace::read`), which writes the lister\'s '
                         'row the freeze classes it by; anything else names its reason in '
                         'RAW_OPENS_BESIDE_A_TRACE')
        self.assertEqual(stale, [], 'listed in RAW_OPENS_BESIDE_A_TRACE and gone: delete the entry')


if __name__ == '__main__':
    unittest.main()
