"""`tools/pin_found.py` — a declared battery's rows pinned as found (the pass of 2026-12-18, second).

A two-row declaration in a temporary file, rows 9 and 29 as run2582 and run2583, and logs that score them:

(a) a whole game takes `last: None`, an empty `first` and `moved: None`;
(b) a game the original closed early takes `last: Some(<its last state>)`, and its parted lines in the log's order;
(c) a declaration `cargo fmt` has folded (`None, // runNNNN: row R`) is pinned as an unfolded one;
(d) a second run of the log is refused, exit 1, and the file is left as the first run wrote it;
(e) a line whose run names another row's comment is refused and nothing is written;
(f) a log with no `HELD OUT row` line is refused, exit 2;
(g) a row whose take is an earlier declared game's, unnamed in `diff::twins::TWINS`, is refused, exit 1, and
    nothing is written; the twin check is handed the log's rows (item 5473);
(i) a declaration whose `None` rows stand under no run comment (item 5671's `None, // row 2056`) is refused, exit 1,
    the form it wants printed for each, and nothing is written, whether or not the log scores another row;
(j) a pinning prints the acts it still owes, each with its file and what holds it, the tests it names standing in
    the tree, and one battery's own: its rows the original closed, its takes the digest lacks;
(h) `twins.unnamed` itself: a new row equal to an earlier run's take is a twin unless named, equal to a later
    run's take it is the root, and a named twin passes.
"""
import contextlib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import pin_found  # noqa: E402
import twins  # noqa: E402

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
# As item 5671's module wrote the forty-third's eight (642721845).
UNKEYED = '''pub(crate) const FORTY_THIRD_LABEL: &str = "Parity held out, forty-third";
pub(crate) const SCORES: [Option<super::held_out::FirstScore>; 2] = [
    None, // row 9
    None, // row 29
];
'''
TWELVE = '[24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001]'
SHORT = '[7000, 7000, 6100, 7000, 7000, 7000, 7000, 7000, 7000, 7000, 7000, 7000]'
WHOLE = f'HELD OUT row 9 run2582: states 24001 agreed {TWELVE} first [] over None\n'
CLOSED = (f'HELD OUT row 29 run2583: states 7000 agreed {SHORT} '
          'first [("units", (6100, Some(4011), 3)), ("guys", (6102, None, 1))] over Some(6990)\n')


class PinFound(unittest.TestCase):
    def setUp(self):
        self.asked = []
        self.twin_of = {}

        def unnamed(new):
            self.asked.append(list(new))
            return [(r, n, *self.twin_of[(r, n)]) for r, n in new if (r, n) in self.twin_of]
        saved = pin_found.UNNAMED
        pin_found.UNNAMED = unnamed
        self.addCleanup(setattr, pin_found, 'UNNAMED', saved)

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

    def test_rows_it_cannot_key_are_refused_by_the_form_it_wants(self):
        codes, first, _, _, err = self.run_tool(UNKEYED, WHOLE + CLOSED)
        self.assertEqual(codes[0], 1)  # (i)
        self.assertEqual(first, UNKEYED)
        self.assertIn('2 untaken rows', err)
        self.assertIn('    // run2582: row 9\n    None,\n    // run2583: row 29\n    None,\n', err)
        # One row keyed and scored, the other not keyed: nothing is pinned in silence.
        half = UNKEYED.replace('    None, // row 9\n', '    // run2582: row 9\n    None,\n')
        codes, first, _, _, err = self.run_tool(half, WHOLE)
        self.assertEqual(codes[0], 1)
        self.assertEqual(first, half)
        self.assertIn('// runNNNN: row 29', err)

    def test_a_row_the_log_does_not_score_may_stay_untaken(self):
        codes, first, _, _, err = self.run_tool(DECLARED, WHOLE)
        self.assertEqual(codes[0], 0, err)
        self.assertIn('    // run2583: row 29\n    None,\n', first)

    def test_a_pinning_prints_the_acts_it_owes(self):
        label = 'pub(crate) const FORTY_THIRD_LABEL: &str = "Parity held out, forty-third";\n'
        codes, _, _, out, err = self.run_tool(label + DECLARED, WHOLE + CLOSED)
        self.assertEqual(codes[0], 0, err)  # (j)
        owed = out.partition('still owed')[2]
        for word in ('AS_FOUND_BY_START_AGE', 'held_out.rs', 'as_found_reads_by_start_age', 'order-handlers.tsv',
                     'RON_SCORED_TAKES', 'tools/trace/handlers.py', 'ENTERED', 'handlers.rs', 'GAME_END', 'ENDS',
                     'game_end.rs', 'docs/RECGAME.md', '`Parity held out, forty-third:`', '`Parity:`', '`Game end:`',
                     'UNTAKEN', 'tools/repin_held.py', 'docs/RUNS.md'):
            self.assertIn(word, owed)
        self.assertIn('run2583', next(line for line in owed.splitlines() if 'GAME_END' in line))
        self.assertNotIn('run2582', next(line for line in owed.splitlines() if 'GAME_END' in line))

    def test_the_acts_name_tests_and_constants_that_stand(self):
        for act in pin_found.ACTS:
            for rel, words in act.stands:
                text = (pin_found.ROOT / rel).read_text()
                for word in words:
                    self.assertIn(word, text, f'{act.what}: {rel} has no `{word}`')
        self.assertGreaterEqual(len(pin_found.ACTS), 8)

    def test_the_acts_cover_what_two_pinnings_touched(self):
        # The forty-second's (0f236ecd9) and the forty-third's (3c9e66c75, 4d99beb3b).
        named = {rel for act in pin_found.ACTS for rel, _ in act.stands}
        for rev, at_least in (('0f236ecd9', 7), ('3c9e66c75', 3), ('4d99beb3b', 1)):
            got = subprocess.run(['git', 'show', '--name-only', '--format=', rev], cwd=pin_found.ROOT,
                                 capture_output=True, text=True)
            if got.returncode:
                self.skipTest('the history is not in this clone')
            touched = [f for f in got.stdout.split() if not f.startswith('crates/rondata/src/diff/held_forty_')]
            self.assertGreaterEqual(len(touched), at_least - 1)
            self.assertEqual([f for f in touched if f not in named], [])

    def test_an_unnamed_twin_is_refused(self):
        self.twin_of[(29, 2583)] = (9, 2501)
        codes, first, _, _, err = self.run_tool(DECLARED, WHOLE + CLOSED)
        self.assertEqual(codes[0], 1)  # (g)
        self.assertEqual(first, DECLARED)
        self.assertEqual(self.asked[0], [(9, 2582), (29, 2583)])
        self.assertIn('row 29 run2583 is row 9 run2501 on every frame', err)
        self.assertIn('nothing written', err)

    def test_the_twin_check_answers_by_run_and_name(self):
        digests = {100: 'a', 101: 'a', 102: 'b', 103: 'a'}

        def take_of(run, _golden):
            return (1, digests[run]) if run in digests else None
        games = [('B', 0, 9, 100), ('B', 1, 10, 102), ('C', 0, 21, 101), ('C', 1, 22, 103)]
        # (h) row 21 run101 is row 9 run100's take, unnamed: refused
        self.assertEqual(twins.unnamed([(21, 101)], games=games, names={}, take_of=take_of),
                         [(21, 101, 9, 100)])
        # named: passes
        names = {(21, 101): ((9, 100), 1, 'a')}
        self.assertEqual(twins.unnamed([(21, 101)], games=games, names=names, take_of=take_of), [])
        # a new row whose equal takes are all later is the root
        self.assertEqual(twins.unnamed([(9, 100)], games=games, names={}, take_of=take_of), [])
        # a take of its own: no twin; a take not on disk: no twin here
        self.assertEqual(twins.unnamed([(10, 102), (40, 999)], games=games, names={}, take_of=take_of), [])
        # two new rows of one battery, twins of each other and of an earlier: each against the earliest
        self.assertEqual(twins.unnamed([(21, 101), (22, 103)], games=games, names=names, take_of=take_of),
                         [(22, 103, 9, 100)])

    def test_a_log_that_scores_nothing_is_refused(self):
        codes, first, _, _, err = self.run_tool(DECLARED, 'test x ... ok\n')
        self.assertEqual(codes[0], 2)  # (f)
        self.assertEqual(first, DECLARED)


if __name__ == '__main__':
    unittest.main()
