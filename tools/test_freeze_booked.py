"""`tools/freeze_booked.py`: a booking gate's own takes go cold at its exit
(DECISIONS 186 §2).

(a) the runs are the `## run…` headings the gated range added to
    `docs/RUNS.md`, and no heading it only moved past or removed;
(b) the gate's lister rows are beside the last `Fixture audit:` file its
    log names;
(c) with no run, or no rows, nothing is launched and the line says why;
(d) the freeze's own failure is a line, never an exit.
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import freeze_booked  # noqa: E402

DIFF = """\
diff --git a/docs/RUNS.md b/docs/RUNS.md
@@ -51000,6 +51000,44 @@
 ## run2446 — a row's ranges take (2026-12-13, item 5239)
 context
+## run2447 — parity held out, twenty-sixth, row 18 (2026-12-13, item 5241, `att-5241`)
+
+- lane 1; pattern `+## run9999 —` quoted in prose is no heading here
+## run2448 — parity held out, twenty-sixth, row 38
-## run2300 — a section a landing removed
+## run1561a — a lettered take
+## runs 2447 to 2454, a range: not expanded
"""

LOG = """\
Fixture audit: 1 requests, 0 missing fixtures; /private/var/T/tmpa/report/fixture-coverage.json
Lane verdict: none
Fixture audit: 264043 requests, 0 missing fixtures; /var/T/attrition-gate-hx0rjq5a/fixture-coverage.json
Disk: 126 GB free
"""


class FreezeBooked(unittest.TestCase):
    def test_the_runs_are_the_headings_the_range_added(self):
        self.assertEqual(freeze_booked.added_runs(DIFF), ['run2447', 'run2448', 'run1561a'])
        self.assertEqual(freeze_booked.added_runs(''), [])

    def test_the_rows_are_beside_the_last_audit_the_log_names(self):
        self.assertEqual(freeze_booked.gate_dir(LOG), Path('/var/T/attrition-gate-hx0rjq5a'))
        self.assertIsNone(freeze_booked.gate_dir('gate exit 0\n'))

    def test_nothing_is_launched_without_a_run_or_without_rows(self):
        called = []
        run = lambda *a: called.append(a) or (0, '8 logs frozen; 35.10 GiB allocated freed; 0 skipped')
        self.assertEqual(freeze_booked.line([], Path('/x'), Path('/out'), run), None)
        self.assertIn('no lister rows', freeze_booked.line(['run1'], None, Path('/out'), run))
        self.assertEqual(called, [])

    def test_the_line_names_the_runs_and_the_freeze_s_last_word(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            gate = Path(d) / 'gate'
            (gate / 'fixture-requests').mkdir(parents=True)
            seen = []
            def run(out, gate_dir, runs):
                seen.append((out, gate_dir, runs))
                return 0, '2 logs frozen; 9.41 GiB allocated freed; 1 skipped'
            got = freeze_booked.line(['run2447', 'run2448'], gate, Path(d) / 'out', run)
            self.assertEqual(got, 'Freeze: exit 0 on run2447 run2448: 2 logs frozen; 9.41 GiB allocated freed; 1 skipped')
            self.assertEqual(seen, [(Path(d) / 'out', gate, ['run2447', 'run2448'])])
            fail = lambda *a: (1, 'stopped at listing')
            self.assertEqual(freeze_booked.line(['run1'], gate, Path(d) / 'out', fail),
                             'Freeze: exit 1 on run1: stopped at listing')


if __name__ == '__main__':
    unittest.main()
