"""`tools/runs_section.py` (the pass of 2026-12-17, third; DECISIONS 192 §4):
a `docs/RUNS.md` section for each take, from its receipt.

(a) a section carries the receipt's facts: the file and its hash, the
    defines, the lane, the clock and its zone, the last frame, the seats,
    and what stands in place with its size;
(b) a game the original closed says so, on its last frame;
(c) `takes_agree.py --of`'s lines for the run are folded in from a log,
    and another run's lines are not;
(d) several takes are one call, appended in the spec's order;
(e) a run that already has its section, a run with no receipt and a spec
    line short a cell each stop the call with exit 2 and write nothing.
"""
import io
import json
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import runs_section  # noqa: E402


def a_receipt(rcx, *, last=4804, early=False, lane=1):
    return [{
        'success': True, 'lane': lane, 'page_faults': {'lane': lane, 'count': 0}, 'relaunches': [],
        'staged': {'tracer_defs': ['RON_CHECKSUMS', 'RNG_FROM=4550'], 'pace': 'fast'},
        'recording': {'path': str(rcx), 'sha256': 'ab' * 32}, 'gamelog': 'gamelog_p.txt',
        'launched_at': '2026-12-17T09:11:04-0500', 'exited_at': '2026-12-17T09:12:04-0500',
        'exit_code': 0, 'launch_to_exit_seconds': 60.0, 'frames': last + 1, 'end_frame': 4804,
        'last_frame': last, 'ended_early': early, 'map_style': 14,
        'players': [{'tribe': 4, 'who': 0}, {'tribe': 9, 'who': 1}],
    }]


class RunsSection(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        self.golden = self.root / 'golden'
        self.rcx = self.root / 'row111.rcx'
        self.rcx.write_bytes(b'x' * 1234)
        self.ledger = self.root / 'RUNS.md'
        self.ledger.write_text('# The runs\n\n## run2498 — the score\'s take\n\nwords\n')
        self.spec = self.root / 'spec.tsv'

    def tearDown(self):
        self.tmp.cleanup()

    def take(self, run, **kw):
        d = self.golden / run / 'map-14'
        d.mkdir(parents=True)
        (self.golden / run / 'receipt.json').write_text(json.dumps(a_receipt(self.rcx, **kw)))
        (d / 'gamelog_p.txt').write_bytes(b'g' * 50)
        (d / 'rontrace.ranges').write_bytes(b'r' * 700)
        (d / 'rontrace.ranges.1').write_bytes(b'r' * 300)

    def call(self, *more):
        out, err = io.StringIO(), io.StringIO()
        with redirect_stdout(out), redirect_stderr(err):
            code = runs_section.main(['--spec', str(self.spec), '--who', '2026-12-17, the pass', '--take',
                                      "the pass's", '--golden', str(self.golden), '--runs-md', str(self.ledger),
                                      *more])
        return code, out.getvalue(), err.getvalue()

    def test_a_section_carries_the_receipt_s_facts(self):
        self.take('run2517')
        self.spec.write_text('run2517\trow 111\'s ranges from 4,550\tRow 111 moved.\tthe ranges on 4,550 to 4,804.\n')
        code, out, _ = self.call()
        self.assertEqual(code, 0)
        self.assertIn("## run2517 — row 111's ranges from 4,550 (2026-12-17, the pass)", out)
        self.assertIn(f'Row 111 moved. The file: `{self.rcx}`, 1,234 bytes, SHA-256 `{"ab" * 32}`', out)
        self.assertIn("the defines `RON_CHECKSUMS`, `RNG_FROM=4550`, at the runner's fast pace", out)
        self.assertIn('lane 1, launched 09:11:04 −05:00, exited 09:12:04 (60 s launch to exit, 80.1 frames a '
                      'second), exit 0, `success` true, relaunched: none, page faults 0', out)
        self.assertIn('4,805 frames, last frame 4,804, `ended_early` false. Map 14.', out)
        self.assertIn("The seats' tribes: 4, 9 (`who` 0 the human).", out)
        self.assertIn('`gamelog_p.txt`, 50 bytes, SHA-256 `', out)
        self.assertIn('`rontrace.ranges`, 1,000 bytes in 2 piece(s)', out)
        self.assertIn('**What it holds**: the ranges on 4,550 to 4,804.', out)
        self.assertEqual(self.ledger.read_text().count('## run'), 1, 'nothing is written without --write')

    def test_a_game_the_original_closed_says_so(self):
        self.take('run2519', last=4207, early=True)
        self.spec.write_text('run2519\ta row\t-\twords\n')
        code, out, _ = self.call()
        self.assertEqual(code, 0)
        self.assertIn('4,208 frames, closed by the original on 4,207.', out)
        self.assertNotIn('- The file', out)

    def test_a_fresh_game_s_packet_names_no_file_and_lists_the_packet(self):
        # Item 5422: a packet take plays no recording; the receipt has no
        # `recording`, and the section says so and lists the packet.
        self.take('run2817')
        r = self.golden / 'run2817' / 'receipt.json'
        d = json.loads(r.read_text())
        del d[0]['recording']
        r.write_text(json.dumps(d))
        (self.golden / 'run2817' / 'map-14' / 'frame-snapshot.bin').write_bytes(b'p' * 2048)
        self.spec.write_text('run2817\ta packet\t-\twords\n')
        code, out, _ = self.call()
        self.assertEqual(code, 0)
        self.assertIn('A fresh game, no file played. The take:', out)
        self.assertIn('`frame-snapshot.bin`, 2,048 bytes, SHA-256 `', out)

    def test_the_agreements_are_the_run_s_own_lines(self):
        self.take('run2517')
        self.spec.write_text('run2517\ta row\t-\twords\n')
        log = self.root / 'takes.log'
        log.write_text('run2517 against run2498: 4805 frames shared, to 4803: agree on every one\n'
                       'run2518 against run2516: 23834 frames shared, to 23832: agree on every one\n'
                       'run2517 takes_agree exit 0\n')
        code, out, _ = self.call('--takes-log', str(log))
        self.assertEqual(code, 0)
        self.assertIn('against run2498, 4805 frames shared, to 4803: agree on every one.', out)
        self.assertNotIn('run2516', out)

    def test_several_takes_are_one_call_in_the_spec_s_order(self):
        self.take('run2517')
        self.take('run2518', lane=2)
        self.spec.write_text('# the pass\'s\nrun2518\tsecond\t-\tb\n\nrun2517\tfirst\t-\ta\n')
        code, out, _ = self.call('--write')
        self.assertEqual(code, 0)
        self.assertIn('2 section(s) appended', out)
        text = self.ledger.read_text()
        self.assertLess(text.index('## run2498'), text.index('## run2518'))
        self.assertLess(text.index('## run2518'), text.index('## run2517'))
        self.assertIn('\n\n## run2518 — second', text)

    def test_a_filed_run_a_missing_receipt_and_a_short_line_write_nothing(self):
        self.take('run2517')
        before = self.ledger.read_text()
        for spec, word in (('run2517\ta\t-\tb\nrun2498\ta\t-\tb\n', 'already holds'),
                           ('run2517\ta\t-\tb\nrun2600\ta\t-\tb\n', 'no receipt'),
                           ('run2517\ta\tb\n', 'tab-separated')):
            self.spec.write_text(spec)
            if word == 'already holds':
                (self.golden / 'run2498').mkdir(exist_ok=True)
                (self.golden / 'run2498' / 'receipt.json').write_text(json.dumps(a_receipt(self.rcx)))
            code, _, err = self.call('--write')
            self.assertEqual(code, 2, word)
            self.assertIn(word, err)
            self.assertEqual(self.ledger.read_text(), before, word)


if __name__ == '__main__':
    unittest.main()
