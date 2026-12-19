#!/usr/bin/env python3
"""Offline tests of tools/survey.py: the plan's spread, the lister's table read,
the score's print read, the teams, the window queue and the report's clusters.
No install, no lane, no game."""
import os
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import survey  # noqa: E402

SIZES = {'MAP_STYLE': 23, 'MAP_SIZE': 7, 'DIFFICULTY': 6, 'STARTING_TECHNOLOGY': 10, 'STARTING_RESOURCES': 13,
         'REVEAL_MAP': 4, 'GAME_RULES': 12, 'TEAM_STYLE': 14, 'GAME_SPEED': 5, 'STARTING_TOWN': 4,
         'STARTING_RESOURCES2': 5, 'TECH_COST': 9, 'POP_LIMIT': 6, 'RUSH_RULES': 15, 'CANNON_TIMES': 5,
         'STARTING_TECHNOLOGY2': 5, 'ENDING_TECHNOLOGY': 8, 'ELIMINATION': 4, 'VICTORY': 11, 'WONDERWIN': 13,
         'SCORE_GOAL': 12, 'POPWIN': 13, 'TIME_LIMIT': 9, 'CHAIRS': 8, 'ECONWIN': 9}

LISTER = """| setting              | value | games | huge | parted/taken |   rate | candidates |
| REVEAL_MAP           |     1 |   255 |  119 |      131/255 |    51% |         41 |
| difficulty           |     5 |   101 |   46 |       62/101 |    61% |         19 |
| map                  |    14 |    68 |   31 |        31/68 |    45% |         12 |
| map                  |     7 |    74 |   34 |        32/74 |    43% |         14 |
| start age            |     0 |   121 |   57 |       42/121 |    34% |         18 |
row   2 (gamelog-run10-world6-long.txt, own 2): new - | top STARTING_TOWN 2 132/256 | seats a human
"""

WHOLE = """recording through closing package: states 0..=24000, requested endpoint 24000
units 24001/24001
builds 24001/24001
"""
PARTED = """verified original early ending: states 0..=9123, requested endpoint 24000
first differing state 4210 (units, guys)
units 4210/9124, first differing state 4210: ours 17, original 18
  some leaf
builds 9124/9124
guys 4210/9124, first differing state 4210: ours unemitted, original 5
world 5000/9124, first differing state 5000: ours 1, original 2
"""


class Plan(unittest.TestCase):
    def test_core_settings_spread_evenly_with_no_coverage(self):
        games = survey.plan(92, 7, {}, SIZES)
        for s in survey.CORE:
            counts = {}
            for g in games:
                v = survey.setting(g, s)
                counts[v] = counts.get(v, 0) + 1
            self.assertEqual(len(counts), min(92, SIZES[s]), s)
            self.assertLessEqual(max(counts.values()) - min(counts.values()), 1, s)

    def test_least_covered_values_come_first(self):
        cov = survey.read_coverage_text(LISTER)
        games = survey.plan(21, 7, cov, SIZES)
        maps = [survey.setting(g, 'MAP_STYLE') for g in games]
        self.assertNotIn('7', maps)
        self.assertNotIn('14', maps)
        self.assertEqual(len(set(maps)), 21)
        self.assertNotIn('1', [survey.setting(g, 'REVEAL_MAP') for g in games][:3])

    def test_wide_and_fight_are_half_each_and_wide_sets_the_rules(self):
        games = survey.plan(240, 1223, {}, SIZES)
        self.assertEqual(sum(g['wide'] for g in games), 120)
        self.assertEqual(sum(g['fight'] for g in games), 120)
        for g in games:
            self.assertEqual(g['sets'].startswith('GAME_RULES='), bool(g['wide']))

    def test_no_setting_falls_on_the_id_or_on_the_human(self):
        # The first plan's tie-break by the batteries' count put REVEAL_MAP 1
        # on every fourth game, and every fourth game was a fighting human's.
        cov = survey.read_coverage_text(LISTER)
        games = survey.plan(240, 1223, cov, SIZES)
        for s in ('REVEAL_MAP', 'DIFFICULTY', 'MAP_SIZE', 'STARTING_TECHNOLOGY'):
            for r in range(4):
                held = {survey.setting(g, s) for g in games if int(g['id'][1:]) % 4 == r}
                self.assertEqual(len(held), SIZES[s], (s, r))
            for v in range(SIZES[s]):
                fought = [g['fight'] for g in games if survey.setting(g, s) == str(v)]
                self.assertTrue(0.2 < sum(fought) / len(fought) < 0.8, (s, v, fought))

    def test_numbered_from_first(self):
        self.assertEqual(survey.plan(3, 1, {}, SIZES, first=2)[0]['id'], 's002')

    def test_nations_fill_the_seats(self):
        for g in survey.plan(30, 3, {}, SIZES):
            n = [t for t in g['nations'].split(',') if t]
            self.assertEqual(len(n), g['seats'] - 2)
            self.assertTrue(all(0 <= int(t) < survey.NATIONS for t in n))

    def test_deterministic_in_the_seed(self):
        self.assertEqual(survey.plan(20, 5, {}, SIZES), survey.plan(20, 5, {}, SIZES))
        self.assertNotEqual(survey.plan(20, 5, {}, SIZES), survey.plan(20, 6, {}, SIZES))


class Reads(unittest.TestCase):
    def test_the_lister_s_table(self):
        cov = survey.read_coverage_text(LISTER)
        self.assertEqual(cov['MAP_STYLE'], {14: 68, 7: 74})
        self.assertEqual(cov['MAP_SIZE'], {5: 65, 3: 77})
        self.assertEqual(cov['DIFFICULTY'], {5: 101})
        self.assertEqual(cov['STARTING_TECHNOLOGY'], {0: 121})

    def test_a_whole_score(self):
        s = survey.parse_score(WHOLE)
        self.assertEqual((s['last'], s['early'], s['parted'], s['first_state']), (24000, False, {}, None))

    def test_a_parted_score(self):
        s = survey.parse_score(PARTED)
        self.assertEqual((s['last'], s['requested'], s['early']), (9123, 24000, True))
        self.assertEqual(s['first_state'], 4210)
        self.assertEqual(s['first_lines'], ['guys', 'units'])
        self.assertEqual(s['parted']['world'], (5000, '1', '2'))
        self.assertEqual(s['parted']['guys'][1], 'unemitted')

    def test_teams(self):
        self.assertEqual(survey.team_args(4, 'pairs'), ['--team', '0=0', '--team', '1=1', '--team', '2=0', '--team', '3=1'])
        self.assertEqual(survey.team_args(8, 'pairs')[-2:], ['--team', '7=3'])
        self.assertEqual(survey.team_args(3, 'each'), ['--team', '0=0', '--team', '1=1', '--team', '2=2'])
        self.assertEqual(survey.team_args(3, 'halves')[-1], '2=0')

    def test_the_draft_line(self):
        g = {'base': 'gamelog-x.txt', 'sets': 'MAP_STYLE=3,MAP_SIZE=0', 'nations': '4,5', 'seats': 4,
             'teams': 'each'}
        a = survey.draft_args(g, Path('/o/s001.rcx'))
        self.assertIn('--headless', a)
        self.assertEqual(a[a.index('--page-of') + 1], 'gamelog-x.txt')
        self.assertEqual([a[i + 1] for i, x in enumerate(a) if x == '--set'], ['MAP_STYLE=3', 'MAP_SIZE=0'])
        self.assertEqual([a[i + 1] for i, x in enumerate(a) if x == '--seat'], ['4', '5'])
        self.assertEqual(a[-2:], ['--frame', '1'])


class Tables(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.old = survey.SURVEY
        survey.SURVEY = Path(self.dir.name)

    def tearDown(self):
        survey.SURVEY = self.old
        self.dir.cleanup()

    def row(self, i, verdict, lines='', state=''):
        return {'id': f's{i:03d}', 'verdict': verdict, 'first_lines': lines, 'first_state': state, 'map': str(i % 3),
                'size': '1', 'seats': '2', 'start_age': '0', 'difficulty': '0', 'resources': '1', 'reveal': '1',
                'teams': 'each', 'wide': '0', 'human': 'idle'}

    def test_a_window_a_new_signature_and_ten_at_most(self):
        rows = [self.row(1, 'parted', 'units', 5), self.row(2, 'parted', 'units', 9),
                self.row(3, 'parted', 'groups+units', 4), self.row(4, 'whole'), self.row(6, 'parted', 'units', 0)]
        for r in rows:
            survey.append_tsv(survey.SURVEY / 'survey.tsv', survey.ROW_COLS, r)
        self.assertEqual([survey.queue_window(r) for r in rows], [True, False, True, False, True])
        self.assertEqual([w['id'] for w in survey.read_tsv(survey.SURVEY / 'windows.tsv')], ['s001', 's003', 's006'])
        self.assertEqual(survey.signature(rows[4]), 'units@start')
        self.assertEqual(survey.signature(self.row(7, 'parted', 'leaders', 1)), 'leaders@start')
        self.assertEqual(survey.signature(self.row(8, 'parted', 'leaders', 2)), 'leaders@play')
        old, survey.WINDOWS_FIRST = survey.WINDOWS_FIRST, 3
        try:
            r = self.row(5, 'parted', 'world', 7)
            survey.append_tsv(survey.SURVEY / 'survey.tsv', survey.ROW_COLS, r)
            self.assertFalse(survey.queue_window(r))
        finally:
            survey.WINDOWS_FIRST = old

    def test_the_report_counts_and_clusters(self):
        rows = [self.row(1, 'parted', 'units', 5), self.row(2, 'whole'), self.row(3, 'whole'),
                self.row(4, 'parted', 'units', 9), self.row(5, 'unscored: x')]
        text = survey.report(rows)
        self.assertIn('Whole as found: 2 of 4 (50%)', text)
        self.assertIn('- units: 2 (s001, s004)', text)
        self.assertIn('- by map: 0: 1/1 · 1: 0/2 · 2: 1/1', text)

    def test_the_start_s_words_class_a_game(self):
        self.assertEqual(survey.start_class('the map: style Some(5) has no composed chain | the walk stops at the map'),
                         'map style has no composed chain')
        self.assertEqual(survey.start_class('the map: the chain refused, Continents | build_cities: no village type'),
                         'map chain refused, Continents')
        self.assertEqual(survey.start_class(''), 'nothing said')
        rows = [self.row(1, 'parted', 'units', 0), self.row(2, 'whole'), self.row(3, 'parted', 'leaders', 40)]
        t = survey.start_table(rows, {'s001': 'x has no composed chain', 's003': ''})
        self.assertEqual(t['map style has no composed chain'], {'n': 1, 'whole': 0, 'at0': 1, 'later': 0,
                                                                 'sigs': {'units': 1}})
        self.assertEqual(t['nothing said'], {'n': 2, 'whole': 1, 'at0': 0, 'later': 1, 'sigs': {'leaders': 1}})

    def test_the_take_order_puts_quiet_starts_first_and_samples_each_complaint(self):
        starts = {'s001': 'x has no composed chain', 's002': '', 's003': 'y has no composed chain',
                  's004': 'z chain refused, Continents', 's005': ''}
        wide = {'s002': '1', 's005': '0'}
        self.assertEqual(survey.take_order(['s001', 's002', 's003', 's004', 's005'], starts, cap=1, wide=wide),
                         ['s005', 's002', 's001', 's004', 's003'])

    def test_a_claim_is_taken_once(self):
        p = survey.SURVEY / 'x.claim'
        self.assertTrue(survey.claim(p))
        self.assertFalse(survey.claim(p))


if __name__ == '__main__':
    unittest.main()
