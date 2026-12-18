"""`tools/pin_found.py` — a declared battery's rows pinned as found (the pass of 2026-12-18, second).

A two-row declaration in a temporary file, rows 9 and 29 as run2582 and run2583, and logs that score them:

(a) a whole game takes `last: None`, an empty `first` and `moved: None`;
(b) a game the original closed early takes `last: Some(<its last state>)`, and its parted lines in the log's order;
(c) a declaration `cargo fmt` has folded (`None, // runNNNN: row R`) is pinned as an unfolded one;
(d) a second run of the log is refused, exit 1, and the file is left as the first run wrote it;
(e) a line whose run names another row's comment is refused and nothing is written;
(f) a log with no `HELD OUT row` line is refused, exit 2.
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pin_found  # noqa: E402

DECLARED = '''pub(crate) const SCORES: [Option<super::held_out::FirstScore>; 2] = [
    // run2582: row 9
    None,
    // run2583: row 29
    None,
];
'''
FOLDED = '''pub(crate) const SCORES: [Option<super::held_out::FirstScore>; 2] = [
    // run2582: row 9
    None, // run2583: row 29
    None,
];
'''
TWELVE = '[24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001]'
SHORT = '[7000, 7000, 6100, 7000, 7000, 7000, 7000, 7000, 7000, 7000, 7000, 7000]'
WHOLE = f'HELD OUT row 9 run2582: states 24001 agreed {TWELVE} first [] over None\n'
CLOSED = (f'HELD OUT row 29 run2583: states 7000 agreed {SHORT} '
          'first [("units", (6100, Some(4011), 3)), ("guys", (6102, None, 1))] over Some(6990)\n')


class PinFound(unittest.TestCase):
    def run_tool(self, module, log):
        with tempfile.TemporaryDirectory() as tmp:
            rs, lg = Path(tmp)/'held.rs', Path(tmp)/'score.log'
            rs.write_text(module)
            lg.write_text(log)
            out, err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                codes = [pin_found.main([str(rs), str(lg)])]
                first = rs.read_text()
                codes.append(pin_found.main([str(rs), str(lg)]))
            return codes, first, rs.read_text(), out.getvalue(), err.getvalue()

    def test_a_whole_game_and_a_closed_one_are_pinned_as_found(self):
        codes, first, second, out, err = self.run_tool(DECLARED, 'noise\n' + WHOLE + 'test x ... ok\n' + CLOSED)
        self.assertEqual(codes[0], 0, err)
        # (a)
        self.assertIn('    // run2582: row 9\n    Some(super::held_out::FirstScore {\n        last: None,\n', first)
        self.assertIn(f'            states: 24001,\n            agreed: {TWELVE},\n            first: &[\n            ],\n'
                      '            over: None,\n        },\n        moved: None,\n    }),\n', first)
        # (b)
        self.assertIn('    // run2583: row 29\n    Some(super::held_out::FirstScore {\n        last: Some(6999),\n', first)
        self.assertIn('            first: &[\n                ("units", (6100, Some(4011), 3)),\n'
                      '                ("guys", (6102, None, 1)),\n            ],\n            over: Some(6990),\n', first)
        self.assertNotIn('    None,\n', first)
        self.assertIn('pinned row 29 run2583: states 7000, 2 parted, over Some(6990)', out)
        # (d)
        self.assertEqual(codes[1], 1)
        self.assertEqual(first, second)
        self.assertIn('not an untaken entry', err)

    def test_a_folded_declaration_is_pinned_as_an_unfolded_one(self):
        unfolded = self.run_tool(DECLARED, WHOLE + CLOSED)[1]
        codes, first, _, _, err = self.run_tool(FOLDED, WHOLE + CLOSED)
        self.assertEqual(codes[0], 0, err)
        self.assertEqual(first, unfolded)  # (c)

    def test_a_line_under_another_row_s_comment_is_refused(self):
        wrong = WHOLE.replace('row 9 run2582', 'row 9 run2583')
        codes, first, _, _, err = self.run_tool(DECLARED, wrong)
        self.assertEqual(codes[0], 1)  # (e)
        self.assertEqual(first, DECLARED)
        self.assertIn('row 9 run2583: not an untaken entry', err)

    def test_a_log_that_scores_nothing_is_refused(self):
        codes, first, _, _, err = self.run_tool(DECLARED, 'test x ... ok\n')
        self.assertEqual(codes[0], 2)  # (f)
        self.assertEqual(first, DECLARED)


if __name__ == '__main__':
    unittest.main()
