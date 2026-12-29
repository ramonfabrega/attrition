"""`tools/repin_held.py` — a held-out row's `moved` score from the score test's print (the pass of 2026-11-27).

A two-entry table in a temporary file, rows 13 and 33 of a sixth battery, and logs that score them:

(a) a row's `moved` takes the log's states, counts, first partings and end, and nothing
    else in the file changes: `found`, the comment over `moved`, the other entry;
(b) a row with `moved: None` is held to `found`: scored as found it is left alone, and parted
    from it it takes a `moved` while `found` stands;
(c) a second run of the same log moves nothing and writes nothing;
(d) an entry whose comment names another row is refused and nothing is written;
(e) a log with no `HELD OUT row` line is refused, exit 2;
(f) a row the log does not score is refused;
(g) the real table parses: 56 entries, each under a comment that names its row, and each
    `moved` read back as the values it holds; only a battery named untaken may hold a row no take
    has scored (the tenth's six, the pass of 2026-12-01, third);
(h) residue 7 is the sixteenth's, in its own file and spelling its types by path: a row's
    `moved` is written there as `super::held_out::Score` (item 5093);
(i) a residue played again at another map size is found by run: row 0 as run2258 is the
    nineteenth's, as any other run the first's, and a log scoring both keeps both (item 5126;
    row 10 as run2347 is the twentieth's, as any other run the second's (item 5145); row 5
    as run2366 is the twenty-first's, as any other run the third's (item 5178); row 15
    as run2394 is the twenty-second's, as any other run the fourth's (item 5198); row 3
    as run2405 is the twenty-third's, as any other run the fifth's (item 5212); row 13
    as run2424 is the twenty-fourth's, as any other run the sixth's (item 5218); row 8
    as run2435 is the twenty-fifth's, as any other run the seventh's (item 5230); row 18
    as run2447 is the twenty-sixth's, as any other run the eighth's (item 5241); row 6
    as run2457 is the twenty-seventh's, as any other run the ninth's (item 5245); row 16
    as run2472 is the twenty-eighth's, as any other run the tenth's (item 5256); row 1
    as run2482 is the twenty-ninth's, as any other run the eleventh's (item 5272); row 11
    as run2493 is the thirtieth's, as any other run the twelfth's (item 5288); row 17
    as run2509 is the thirty-first's, as any other run the thirteenth's (item 5300); row 9
    as run2582 is the thirty-third's, as any other run the seventeenth's (item 5377).
"""
import contextlib
import io
import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import repin_held as rh  # noqa: E402

TABLE = '''pub(crate) const SCORES_SIXTH: [Option<FirstScore>; 8] = [
    // run1788
    // row 13, Amazon, as found.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [7675, 7675, 12001, 9001, 12001, 7675, 7675, 7751, 7700, 9000, 8286, 7676],
            first: &[
                ("units", (7675, Some(11), 12)),
            ],
            over: None,
        },
        // Moved by item 1: a sentence the worker wrote.
        moved: Some(Score {
            states: 12001,
            agreed: [7675, 7675, 12001, 9001, 12001, 7675, 7675, 7751, 7700, 9000, 8286, 7676],
            first: &[
                ("units", (7675, Some(11), 12)),
            ],
            over: None,
        }),
    }),
    // run1789
    // row 33, as found.
    Some(FirstScore {
        last: None,
        found: Score {
            states: 12001,
            agreed: [12001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    }),
];
'''
AGREED_13 = '[8000, 8100, 12001, 9001, 12001, 8200, 8000, 8300, 7700, 9000, 8286, 8001]'
LOG_13 = (f'HELD OUT row 13 run1788: states 12001 agreed {AGREED_13} '
          'first [("units", (8000, Some(21), 22)), ("leaders", (8300, None, 5))] over Some(11000)\n')
LOG_33 = ('HELD OUT row 33 run1789: states 12001 agreed [12001, 12001, 12001, 12001, 12001, 12001, '
          '12001, 12001, 12001, 12001, 12001, 12001] first [] over None\n')


class RepinHeld(unittest.TestCase):
    def run_tool(self, table, log, *args):
        with tempfile.TemporaryDirectory() as d:
            f, l = Path(d, 'held_out.rs'), Path(d, 'run.log')
            f.write_text(table)
            l.write_text(log)
            out, err = io.StringIO(), io.StringIO()
            with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
                code = rh.main([str(l), '--file', str(f), *args])
            return code, f.read_text(), out.getvalue(), err.getvalue()

    def test_a_row_s_moved_takes_the_log_and_nothing_else_changes(self):
        code, text, out, _ = self.run_tool(TABLE, 'noise\n' + LOG_13, '--row', '13', '--write')
        self.assertEqual(code, 0)
        self.assertIn('units agreeing 7,675 -> 8,000', out)
        self.assertIn('units first 7675 -> 8000', out)
        self.assertIn('leaders first none -> 8300', out)
        self.assertIn("ours' end None -> Some(11000)", out)
        a, b = TABLE.index('        moved: Some(Score {'), TABLE.index('    // run1789')
        self.assertEqual(text[:a], TABLE[:a], 'found and the comment over moved stand')
        self.assertEqual(text[text.index('    // run1789'):], TABLE[b:], 'the other entry stands')
        got = rh.read_moved(text[a:text.index('    // run1789')])
        self.assertEqual(got, (12001, [8000, 8100, 12001, 9001, 12001, 8200, 8000, 8300, 7700, 9000, 8286, 8001],
                               [('units', 8000, 'Some(21)', 22), ('leaders', 8300, 'None', 5)], 'Some(11000)'))

    def test_a_row_never_moved_is_held_to_found_and_takes_a_moved_when_it_parts(self):
        code, text, out, _ = self.run_tool(TABLE, LOG_33, '--write')
        self.assertEqual((code, text), (0, TABLE), 'as found: nothing to write')
        self.assertIn('nothing moved', out)
        log = LOG_33.replace('[12001, 12001,', '[11000, 12001,').replace('first []', 'first [("units", (11000, Some(1), 2))]')
        code, text, out, _ = self.run_tool(TABLE, log, '--write')
        self.assertEqual(code, 0)
        self.assertIn('row 33 (SCORES_SIXTH[1].moved): units agreeing 12,001 -> 11,000; units first none -> 11000', out)
        self.assertNotIn('moved: None', text)
        self.assertIn('        found: Score {\n            states: 12001,\n            agreed: [12001; 12],', text)
        self.assertIn('                ("units", (11000, Some(1), 2)),\n            ],\n            over: None,\n        }),', text)

    def test_a_second_run_moves_nothing(self):
        _, text, _, _ = self.run_tool(TABLE, LOG_13, '--write')
        code, again, out, _ = self.run_tool(text, LOG_13, '--write')
        self.assertEqual((code, again), (0, text))
        self.assertIn('nothing moved', out)

    def test_without_write_nothing_is_written(self):
        code, text, out, _ = self.run_tool(TABLE, LOG_13)
        self.assertEqual((code, text), (0, TABLE))
        self.assertIn('--write', out)

    def test_an_entry_under_another_row_s_comment_is_refused(self):
        table = TABLE.replace('// row 13, Amazon', '// row 14, Amazon')
        code, text, _, err = self.run_tool(table, LOG_13, '--write')
        self.assertEqual((code, text), (1, table))
        self.assertIn('names no row 13', err)

    def test_a_log_with_no_score_line_is_refused(self):
        code, text, _, err = self.run_tool(TABLE, 'test result: ok\n', '--write')
        self.assertEqual((code, text), (2, TABLE))
        self.assertIn('no `HELD OUT row` line', err)

    def test_a_row_the_log_does_not_score_is_refused(self):
        code, text, _, err = self.run_tool(TABLE, LOG_13, '--row', '33', '--write')
        self.assertEqual((code, text), (1, TABLE))
        self.assertIn('row 33: the log prints no score', err)

    def test_the_sixteenth_s_rows_are_written_in_its_own_spelling(self):
        table = (TABLE.replace('Option<FirstScore>', 'Option<super::held_out::FirstScore>')
                 .replace('Some(FirstScore {', 'Some(super::held_out::FirstScore {')
                 .replace('found: Score {', 'found: super::held_out::Score {')
                 .replace('moved: Some(Score {', 'moved: Some(super::held_out::Score {')
                 .replace('SCORES_SIXTH', 'SIXTEENTH_SCORES')
                 .replace('row 13', 'row 7').replace('row 33', 'row 27'))
        log = LOG_33.replace('row 33', 'row 27').replace('[12001, 12001,', '[11000, 12001,')
        code, text, out, err = self.run_tool(table, log, '--write')
        self.assertEqual(code, 0, err)
        self.assertIn('row 27 (SIXTEENTH_SCORES[1].moved): units agreeing 12,001 -> 11,000', out)
        self.assertIn('        moved: Some(super::held_out::Score {\n            states: 12001,', text)
        self.assertNotIn('Some(Score {', text)
        self.assertEqual(rh.FILES[rh.BATTERIES[7]].name, 'held_sixteenth.rs')

    def test_a_replayed_residue_s_row_is_found_by_its_run(self):
        self.assertEqual(rh.battery_of(0, '2258'), 'NINETEENTH_SCORES')
        self.assertEqual(rh.battery_of(140, '2265'), 'NINETEENTH_SCORES')
        self.assertEqual(rh.battery_of(0, '1462'), 'SCORES')
        self.assertEqual(rh.battery_of(0, '2266'), 'SCORES')
        self.assertEqual(rh.battery_of(12, '2258'), 'EIGHTEENTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(0, '2258')].name, 'held_nineteenth.rs')
        # The twentieth replays residue 10, the second battery's, by its runs (item 5145).
        self.assertEqual(rh.battery_of(10, '2347'), 'TWENTIETH_SCORES')
        self.assertEqual(rh.battery_of(150, '2354'), 'TWENTIETH_SCORES')
        self.assertEqual(rh.battery_of(10, '1730'), 'SCORES_SECOND')
        self.assertEqual(rh.battery_of(10, '2355'), 'SCORES_SECOND')
        self.assertEqual(rh.battery_of(0, '2347'), 'SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(10, '2347')].name, 'held_twentieth.rs')
        # The twenty-first replays residue 5, the third battery's, by its runs (item 5178).
        self.assertEqual(rh.battery_of(5, '2366'), 'TWENTY_FIRST_SCORES')
        self.assertEqual(rh.battery_of(145, '2373'), 'TWENTY_FIRST_SCORES')
        self.assertEqual(rh.battery_of(5, '2374'), 'SCORES_THIRD')
        self.assertEqual(rh.battery_of(10, '2366'), 'SCORES_SECOND')
        self.assertEqual(rh.FILES[rh.battery_of(5, '2366')].name, 'held_twenty_first.rs')
        # The twenty-second replays residue 15, the fourth battery's, by its runs (item 5198).
        self.assertEqual(rh.battery_of(15, '2394'), 'TWENTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(155, '2401'), 'TWENTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(15, '2402'), 'SCORES_FOURTH')
        self.assertEqual(rh.battery_of(5, '2394'), 'SCORES_THIRD')
        self.assertEqual(rh.FILES[rh.battery_of(15, '2394')].name, 'held_twenty_second.rs')
        # The twenty-third replays residue 3, the fifth battery's, by its runs (item 5212).
        self.assertEqual(rh.battery_of(3, '2405'), 'TWENTY_THIRD_SCORES')
        self.assertEqual(rh.battery_of(143, '2412'), 'TWENTY_THIRD_SCORES')
        self.assertEqual(rh.battery_of(3, '2413'), 'SCORES_FIFTH')
        self.assertEqual(rh.battery_of(15, '2405'), 'SCORES_FOURTH')
        self.assertEqual(rh.FILES[rh.battery_of(3, '2405')].name, 'held_twenty_third.rs')
        # The twenty-fourth replays residue 13, the sixth battery's, by its runs (item 5218).
        self.assertEqual(rh.battery_of(13, '2424'), 'TWENTY_FOURTH_SCORES')
        self.assertEqual(rh.battery_of(153, '2431'), 'TWENTY_FOURTH_SCORES')
        self.assertEqual(rh.battery_of(13, '2432'), 'SCORES_SIXTH')
        self.assertEqual(rh.battery_of(3, '2424'), 'SCORES_FIFTH')
        self.assertEqual(rh.FILES[rh.battery_of(13, '2424')].name, 'held_twenty_fourth.rs')
        # The twenty-fifth replays residue 8, the seventh battery's, by its runs (item 5230).
        self.assertEqual(rh.battery_of(8, '2435'), 'TWENTY_FIFTH_SCORES')
        self.assertEqual(rh.battery_of(148, '2442'), 'TWENTY_FIFTH_SCORES')
        self.assertEqual(rh.battery_of(8, '2443'), 'SCORES_SEVENTH')
        self.assertEqual(rh.battery_of(13, '2435'), 'SCORES_SIXTH')
        self.assertEqual(rh.FILES[rh.battery_of(8, '2435')].name, 'held_twenty_fifth.rs')
        # The twenty-sixth replays residue 18, the eighth battery's, by its runs (item 5241).
        self.assertEqual(rh.battery_of(18, '2447'), 'TWENTY_SIXTH_SCORES')
        self.assertEqual(rh.battery_of(158, '2454'), 'TWENTY_SIXTH_SCORES')
        self.assertEqual(rh.battery_of(18, '2455'), 'SCORES_EIGHTH')
        self.assertEqual(rh.battery_of(8, '2447'), 'SCORES_SEVENTH')
        self.assertEqual(rh.FILES[rh.battery_of(18, '2447')].name, 'held_twenty_sixth.rs')
        # The twenty-seventh replays residue 6, the ninth battery's, by its runs (item 5245).
        self.assertEqual(rh.battery_of(6, '2457'), 'TWENTY_SEVENTH_SCORES')
        self.assertEqual(rh.battery_of(146, '2464'), 'TWENTY_SEVENTH_SCORES')
        self.assertEqual(rh.battery_of(6, '2465'), 'SCORES_NINTH')
        self.assertEqual(rh.battery_of(18, '2457'), 'SCORES_EIGHTH')
        self.assertEqual(rh.FILES[rh.battery_of(6, '2457')].name, 'held_twenty_seventh.rs')
        # The twenty-eighth replays residue 16, the tenth battery's, by its runs (item 5256).
        self.assertEqual(rh.battery_of(16, '2472'), 'TWENTY_EIGHTH_SCORES')
        self.assertEqual(rh.battery_of(156, '2479'), 'TWENTY_EIGHTH_SCORES')
        self.assertEqual(rh.battery_of(36, '2481'), 'TWENTY_EIGHTH_SCORES')
        self.assertEqual(rh.battery_of(16, '2480'), 'SCORES_TENTH')
        self.assertEqual(rh.battery_of(6, '2472'), 'SCORES_NINTH')
        self.assertEqual(rh.FILES[rh.battery_of(16, '2472')].name, 'held_twenty_eighth.rs')
        # The twenty-ninth replays residue 1, the eleventh battery's, by its runs (item 5272).
        self.assertEqual(rh.battery_of(1, '2482'), 'TWENTY_NINTH_SCORES')
        self.assertEqual(rh.battery_of(141, '2489'), 'TWENTY_NINTH_SCORES')
        self.assertEqual(rh.battery_of(1, '2490'), 'SCORES_ELEVENTH')
        self.assertEqual(rh.battery_of(16, '2482'), 'SCORES_TENTH')
        self.assertEqual(rh.FILES[rh.battery_of(1, '2482')].name, 'held_twenty_ninth.rs')
        # The thirtieth replays residue 11, the twelfth battery's, by its runs (item 5288).
        self.assertEqual(rh.battery_of(11, '2493'), 'THIRTIETH_SCORES')
        self.assertEqual(rh.battery_of(151, '2500'), 'THIRTIETH_SCORES')
        self.assertEqual(rh.battery_of(11, '2501'), 'SCORES_TWELFTH')
        self.assertEqual(rh.battery_of(1, '2493'), 'SCORES_ELEVENTH')
        self.assertEqual(rh.FILES[rh.battery_of(11, '2493')].name, 'held_thirtieth.rs')
        # The thirty-first replays residue 17, the thirteenth battery's, by its runs (item 5300).
        self.assertEqual(rh.battery_of(17, '2509'), 'THIRTY_FIRST_SCORES')
        self.assertEqual(rh.battery_of(157, '2516'), 'THIRTY_FIRST_SCORES')
        self.assertEqual(rh.battery_of(17, '2517'), 'SCORES_THIRTEENTH')
        self.assertEqual(rh.battery_of(11, '2509'), 'SCORES_TWELFTH')
        self.assertEqual(rh.FILES[rh.battery_of(17, '2509')].name, 'held_thirty_first.rs')
        # The thirty-second is the lister's eight, no residue (item 5350): keyed by its row set
        # and its runs. Row 19 has no residue table; rows 14 and 114 are also the fourteenth's.
        self.assertEqual(rh.battery_of(19, '2528'), 'THIRTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(160, '2534'), 'THIRTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(14, '2527'), 'THIRTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(14, '2535'), 'SCORES_FOURTEENTH')
        self.assertEqual(rh.battery_of(34, '2527'), 'SCORES_FOURTEENTH')
        self.assertEqual(rh.battery_of(19, '2509'), None)
        self.assertEqual(rh.FILES[rh.battery_of(142, '2532')].name, 'held_thirty_second.rs')
        # The thirty-third replays residue 9, the seventeenth battery's, by its runs (item 5377).
        self.assertEqual(rh.battery_of(9, '2582'), 'THIRTY_THIRD_SCORES')
        self.assertEqual(rh.battery_of(149, '2589'), 'THIRTY_THIRD_SCORES')
        self.assertEqual(rh.battery_of(9, '2590'), 'SEVENTEENTH_SCORES')
        self.assertEqual(rh.battery_of(17, '2582'), 'SCORES_THIRTEENTH')
        self.assertEqual(rh.FILES[rh.battery_of(109, '2587')].name, 'held_thirty_third.rs')
        # The thirty-fourth is the lister's eight on the Huge map, by its runs (item 5402).
        self.assertEqual(rh.battery_of(22, '2592'), 'THIRTY_FOURTH_SCORES')
        self.assertEqual(rh.battery_of(139, '2599'), 'THIRTY_FOURTH_SCORES')
        self.assertEqual(rh.battery_of(22, '2600'), None)
        self.assertEqual(rh.FILES[rh.battery_of(84, '2596')].name, 'held_thirty_fourth.rs')
        # The thirty-fifth is eight swept values, rows 1000 + k, by its runs (item 5425).
        self.assertEqual(rh.battery_of(1021, '2825'), 'THIRTY_FIFTH_SCORES')
        self.assertEqual(rh.battery_of(1169, '2832'), 'THIRTY_FIFTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(1087, '2828')].name, 'held_thirty_fifth.rs')
        # The thirty-sixth is each end arm, rows 2000 + k, by its runs (item 5476).
        self.assertEqual(rh.battery_of(2000, '2841'), 'THIRTY_SIXTH_SCORES')
        self.assertEqual(rh.battery_of(2007, '2848'), 'THIRTY_SIXTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2004, '2845')].name, 'held_thirty_sixth.rs')
        # The thirty-seventh is the unfired ways, rows 2008 + k, by its runs (item 5504).
        self.assertEqual(rh.battery_of(2008, '2850'), 'THIRTY_SEVENTH_SCORES')
        self.assertEqual(rh.battery_of(2015, '2857'), 'THIRTY_SEVENTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2012, '2854')].name, 'held_thirty_seventh.rs')
        # The thirty-eighth is the pages, rows 2016 + k, by its runs (item 5521).
        self.assertEqual(rh.battery_of(2016, '2858'), 'THIRTY_EIGHTH_SCORES')
        self.assertEqual(rh.battery_of(2023, '2865'), 'THIRTY_EIGHTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2021, '2863')].name, 'held_thirty_eighth.rs')
        # The thirty-ninth is the human who gives every order, rows 2024 + k (item 5531).
        self.assertEqual(rh.battery_of(2024, '2890'), 'THIRTY_NINTH_SCORES')
        self.assertEqual(rh.battery_of(2031, '2897'), 'THIRTY_NINTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2027, '2893')].name, 'held_thirty_ninth.rs')
        # The fortieth is the same human who breaks with their ally, rows 2032 + k (item 5594).
        self.assertEqual(rh.battery_of(2032, '2929'), 'FORTIETH_SCORES')
        self.assertEqual(rh.battery_of(2039, '2936'), 'FORTIETH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2035, '2932')].name, 'held_fortieth.rs')
        # The forty-first is that human on settings no declared game held, rows 2040 + k (item 5622).
        self.assertEqual(rh.battery_of(2040, '2954'), 'FORTY_FIRST_SCORES')
        self.assertEqual(rh.battery_of(2047, '2961'), 'FORTY_FIRST_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2043, '2957')].name, 'held_forty_first.rs')
        # The forty-second is that human at a queue's head and end, rows 2048 + k (item 5649).
        self.assertEqual(rh.battery_of(2048, '2972'), 'FORTY_SECOND_SCORES')
        self.assertEqual(rh.battery_of(2055, '2979'), 'FORTY_SECOND_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2051, '2975')].name, 'held_forty_second.rs')
        # The forty-third is that human with one of four terms, rows 2056 + k (item 5671).
        self.assertEqual(rh.battery_of(2056, '2995'), 'FORTY_THIRD_SCORES')
        self.assertEqual(rh.battery_of(2063, '3002'), 'FORTY_THIRD_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2059, '2998')].name, 'held_forty_third.rs')
        # The forty-fourth is that human with one of four more, rows 2064 + k (item 5691).
        self.assertEqual(rh.battery_of(2064, '3008'), 'FORTY_FOURTH_SCORES')
        self.assertEqual(rh.battery_of(2071, '3015'), 'FORTY_FOURTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2067, '3011')].name, 'held_forty_fourth.rs')
        # The forty-fifth is that human with one of five more, rows 2072 + k (item 5709; its files item 5722's).
        self.assertEqual(rh.battery_of(2072, '3038'), 'FORTY_FIFTH_SCORES')
        self.assertEqual(rh.battery_of(2079, '3045'), 'FORTY_FIFTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2075, '3041')].name, 'held_forty_fifth.rs')
        # The forty-sixth is that human with one of four more, rows 2080 + k (item 5726).
        self.assertEqual(rh.battery_of(2080, '3055'), 'FORTY_SIXTH_SCORES')
        self.assertEqual(rh.battery_of(2087, '3062'), 'FORTY_SIXTH_SCORES')
        self.assertEqual(rh.FILES[rh.battery_of(2083, '3058')].name, 'held_forty_sixth.rs')
        log = LOG_33.replace('row 33 run1789', 'row 0 run1462') + LOG_33.replace('row 33 run1789', 'row 0 run2258')
        self.assertEqual(sorted(rh.parse(log)), [(0, '1462'), (0, '2258')])
        table = (TABLE.replace('SCORES_SIXTH', 'NINETEENTH_SCORES').replace('row 13', 'row 0')
                 .replace('row 33', 'row 20'))
        log = LOG_33.replace('row 33 run1789', 'row 20 run2259').replace('[12001, 12001,', '[11000, 12001,')
        code, text, out, err = self.run_tool(table, log, '--write')
        self.assertEqual(code, 0, err)
        self.assertIn('row 20 (NINETEENTH_SCORES[1].moved): units agreeing 12,001 -> 11,000', out)

    # The pass of 2026-12-29's own log, its line 121: the row's first take, run3062, was an odd one.
    LOG_2087 = ('HELD OUT row 2087 run3072: states 24001 agreed [24001, 24001, 24001, 24001, 24001, 24001, 24001, 24001, '
                '24001, 24001, 24001, 24001] first [] over None\n')

    def test_a_row_scored_on_a_later_take_keeps_its_battery(self):
        self.assertEqual(rh.battery_of(2087, '3072'), 'FORTY_SIXTH_SCORES')
        table = (TABLE.replace('SCORES_SIXTH', 'FORTY_SIXTH_SCORES').replace('row 13', 'row 2080')
                 .replace('row 33', 'row 2081'))
        code, text, out, err = self.run_tool(table, self.LOG_2087.replace('2087', '2081'), '--write')
        self.assertEqual(code, 0, err)
        self.assertIn('row 2081 (FORTY_SIXTH_SCORES[1].moved)', out)
        # The tree's own table, on the line as the log has it: whole already, nothing to write.
        text = rh.FILES['FORTY_SIXTH_SCORES'].read_text()
        got = rh.parse(self.LOG_2087)
        self.assertEqual(rh.repin(text, got, sorted(got)), (text, [], []))

    def test_every_row_from_1000_is_its_battery_s_by_its_number_alone(self):
        held = [r for rows, _ in rh.REPLAYED.values() for r in rows if r >= rh.VALUE_ROW0]
        self.assertEqual(len(held), len(set(held)))
        for const, (rows, runs) in rh.REPLAYED.items():
            if rows[0] >= rh.VALUE_ROW0:
                self.assertIsNone(runs, const)
                self.assertEqual({rh.battery_of(r, '9999') for r in rows}, {const})

    def test_a_row_past_the_last_battery_is_refused_by_the_rows_and_not_the_residue(self):
        code, _, _, err = self.run_tool(TABLE, self.LOG_2087.replace('2087', '9007'))
        self.assertEqual(code, 1)
        self.assertIn('row 9007: no battery holds it', err)
        self.assertIn('FORTY_SIXTH_SCORES 2080 to 2087', err)
        self.assertIn('REPLAYED', err)
        self.assertNotIn('SIXTEENTH_SCORES`', err)
        self.assertNotIn('residue', err)

    def test_a_declared_table_spans_each_row_under_fmt(self):
        # `cargo fmt` trails each run comment onto the `None,` before it; every row is
        # still its own entry (item 5212: before the mend, row 3 spanned all eight).
        rows = [3 + 20 * k for k in range(8)]
        body = f'    // run2405: row {rows[0]}\n' + ''.join(
            f'    None, // run{2406 + k}: row {r}\n' for k, r in enumerate(rows[1:])) + '    None,\n'
        text = 'pub(crate) const TWENTY_THIRD_SCORES: [Option<super::held_out::FirstScore>; 8] = [\n' + body + '];\n'
        for k, r in enumerate(rows):
            start, end, _ = rh.entry_span(text, r, 'TWENTY_THIRD_SCORES')
            self.assertTrue(text[start:end].lstrip().startswith('None,'), r)
            self.assertLess(end - start, 40, r)

    def test_the_real_table_parses(self):
        seen = 0
        untaken = []
        tables = [(rh.residue_rows(r), c) for r, c in rh.BATTERIES.items()] + [
            (rows, c) for c, (rows, _) in rh.REPLAYED.items()]
        for rows, const in tables:
            text = rh.FILES.get(const, rh.HELD).read_text()
            if f'const {const}:' not in text:
                continue
            for row in rows:
                try:
                    start, end, named = rh.entry_span(text, row, const)
                except ValueError as e:
                    # A battery declared and not all taken holds a bare `None,` for a row no
                    # take has scored, under no comment (the tenth's six, 2026-12-01); one
                    # declared and none taken is `[None, …]` on one line, as `cargo fmt`
                    # leaves it, which no entry spans (the fifteenth, item 5061).
                    head = text.index(f'const {const}:')
                    bare = re.match(rf'const {const}: \[Option<{rh.QUAL}FirstScore>; 8\] =\n    \[None(, None){{7}}\];',
                                    text[head:])
                    if bare:
                        self.assertIn(f'no `{const}` table', str(e))
                    else:
                        self.assertIn('names no row', str(e))
                    untaken.append((const, row))
                    continue
                self.assertEqual(named, const)
                # A declared row no take has scored: `None,`, under its run comment
                # (item 5212's declaration, the twenty-third's eight).
                if text[start:end].lstrip().startswith('None,'):
                    untaken.append((const, row))
                    continue
                a, b = rh.moved_span(text, start, end)
                got = rh.read_moved(text[a:b])
                if got is not None:
                    self.assertEqual(rh.read_moved(rh.literal(*got)), got)
                    self.assertEqual(len(got[1]), 12)
                seen += 1
        self.assertGreaterEqual(seen, 56)
        # Only a battery named untaken may hold a row no take has scored, and a battery so
        # named holds one: the forty-third stood in the list through the day its eight were
        # taken, and a taken row set back to `None` was green (the pass of 2026-12-27, evening).
        self.assertEqual({c for c, _ in untaken}, set(rh.UNTAKEN))
        # And a battery none of whose eight rows is found under its residue is keyed to the
        # wrong one, unless no take has scored any: the fourteenth was declared on residue
        # 19, taken on 14, and every row's re-pin was refused until the pass of 2026-12-05.
        for const in {c for c, _ in untaken}:
            if sum(c == const for c, _ in untaken) == 8:
                text = rh.FILES.get(const, rh.HELD).read_text()
                head = text.index(f'const {const}:')
                self.assertFalse('FirstScore {' in text[head:text.index('];', head)],
                                 f'{const}: eight scored rows and none under its residue')


if __name__ == '__main__':
    unittest.main()
