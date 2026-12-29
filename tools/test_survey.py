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


class Lock(unittest.TestCase):
    """The pass of 2026-12-20, reader B's F1: `append_tsv` read the end under
    the lock and released it with the header and the row still in the
    wrapper's buffer, so a writer that took the lock in that gap read an
    empty file and wrote a second header (`b94cfa9d5` narrowed the race the
    booking gate of item 5400 went red on; it did not close it)."""

    def test_a_row_is_on_disk_before_the_lock_is_released(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'rows.tsv'
            real, sizes = survey.fcntl.flock, []

            def flock(f, op):
                if op == survey.fcntl.LOCK_UN:
                    sizes.append(os.path.getsize(path))
                return real(f, op)
            survey.fcntl.flock = flock
            try:
                survey.append_tsv(path, ('id', 'verdict'), {'id': 's001', 'verdict': 'whole'})
            finally:
                survey.fcntl.flock = real
            self.assertEqual(sizes, [len('id\tverdict\ns001\twhole\n')],
                             'the file as the next writer finds it when the lock is released')
            self.assertEqual(path.read_text(), 'id\tverdict\ns001\twhole\n')


class StaleClient(unittest.TestCase):
    """The rescore drafts each lobby with the tree's own `target/release/client`
    (the pass of 2026-12-29, morning, DECISIONS 221 §5: the integration tree's
    was a tranche old, twenty landings behind the examples that scored)."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.build = Path(self.tmp.name)
        (self.build / 'target/release').mkdir(parents=True)
        self.client = self.build / 'target/release/client'

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_client_older_than_the_last_commit_to_crates_is_refused(self):
        self.client.write_text('x')
        os.utime(self.client, (1000, 1000))
        why = survey.stale_client(self.build, crates_ct=2000)
        self.assertIn('older than', why)
        self.assertIn('check.sh build --release -p client', why)

    def test_a_client_built_since_passes_and_a_missing_one_is_refused(self):
        self.assertIn('no client', survey.stale_client(self.build, crates_ct=2000))
        self.client.write_text('x')
        os.utime(self.client, (3000, 3000))
        self.assertIsNone(survey.stale_client(self.build, crates_ct=2000))


class Rescore(unittest.TestCase):
    """The rescore verb on a fixture survey: it writes under --out alone,
    deletes no trace, carries a whole game whose trace is gone, keeps a page
    refusal apart, and resumes."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        root = Path(self.tmp.name)
        self.survey, self.out = root / 'survey', root / 'out'
        for d in ('takes', 'recordings', 'logs'):
            (self.survey / d).mkdir(parents=True)
        cols = survey.ROW_COLS
        rows = [dict(id='s001', verdict='whole', first_state='', first_lines=''),
                dict(id='s002', verdict='parted', first_state='0', first_lines='units'),
                dict(id='s003', verdict='parted', first_state='500', first_lines='leaders'),
                dict(id='s004', verdict='parted', first_state='0', first_lines='world')]
        for r in rows:
            survey.append_tsv(self.survey / 'survey.tsv', cols, r)
            survey.append_tsv(self.survey / 'plan.tsv', survey.PLAN_COLS,
                              dict(id=r['id'], base='b.txt', seats=2, teams='pairs', fight=0, wide=0, nations='',
                                   sets='MAP_STYLE=1'))
            (self.survey / f"recordings/{r['id']}-{survey.END}.rcx").write_text('rcx')
            mp = self.survey / f"takes/{r['id']}/map-5"
            mp.mkdir(parents=True)
            (mp / 'receipt.json').write_text('{}')
            if r['id'] != 's001':
                (mp / 'trace.bin').write_text('trace')
        # s001 was whole as found: the scorer deleted its map dir.
        import shutil
        shutil.rmtree(self.survey / 'takes/s001/map-5')
        self.before = self.snapshot()

    def tearDown(self):
        self.tmp.cleanup()

    def snapshot(self):
        return {str(p.relative_to(self.survey)): p.read_bytes() if p.is_file() else None
                for p in sorted(self.survey.rglob('*'))}

    @staticmethod
    def draft(g, scratch, build):
        (Path(scratch) / f"{g['id']}.rcx").write_text('draft')
        if g['id'] == 's004':
            return 1, "client: ENDING_TECHNOLOGY's Early Info Age is flags bit 31", ''
        return 0, '', 'nothing' if g['id'] == 's003' else ''

    @staticmethod
    def score(rcx, mp, build):
        gid = Path(rcx).name.split('-')[0]
        if gid == 's002':
            return 0, 'recording through closing package: states 0..=24000, requested endpoint 24000\n', ''
        return 1, PARTED, ''

    def test_rescore_writes_only_under_out_and_deletes_no_trace(self):
        rows = survey.rescore(self.out, Path('/build'), jobs=2, survey=self.survey, draft=self.draft,
                              score=self.score, rev='abc')
        self.assertEqual(self.snapshot(), self.before)
        # s002 scores whole tonight and keeps every file of its take.
        self.assertTrue((self.survey / 'takes/s002/map-5/trace.bin').exists())
        got = {r['id']: r for r in survey.read_tsv(self.out / 'rescore.tsv')}
        self.assertEqual(set(got), {'s001', 's002', 's003', 's004'})
        self.assertEqual(got['s001']['verdict'], survey.WHOLE_DELETED)
        self.assertEqual(got['s002']['verdict'], 'whole')
        self.assertEqual(got['s002']['old_verdict'], 'parted')
        self.assertEqual(got['s002']['old_first_state'], '0')
        self.assertEqual(got['s003']['first_state'], '4210')
        self.assertEqual(got['s003']['start'], 'nothing')
        self.assertTrue(got['s004']['verdict'].startswith(survey.REFUSED))
        self.assertIn('Early Info Age', got['s004']['draft_words'])
        self.assertEqual(len(rows), 4)
        self.assertEqual(list((self.out).glob('rescore-*')), [])
        # Resumable: a second run scores nothing.
        self.assertEqual(survey.rescore(self.out, Path('/build'), survey=self.survey, draft=self.draft,
                                        score=self.score), [])

    def test_report_bands_and_regressions(self):
        survey.rescore(self.out, Path('/build'), jobs=1, survey=self.survey, draft=self.draft, score=self.score)
        rows = survey.read_tsv(self.out / 'rescore.tsv')
        rows.sort(key=lambda r: r['id'])
        text = survey.rescore_report(rows, audit_n=3)
        self.assertIn("the audit's 3: **2 whole now** against 1 as found", text)
        self.assertIn('| 0 or 1 | 2 | 0 |', text)
        self.assertIn('Earlier now than as found: 0', text)
        # The audit's games are the survey's first, whatever order they finished in.
        shuffled = survey.rescore_report(rows[::-1], audit_n=3, order=['s001', 's002', 's003', 's004'])
        self.assertIn("the audit's 3: **2 whole now** against 1 as found", shuffled)
        self.assertIn("taken since 1: **0 whole now**", shuffled)
        r = dict(rows[2], first_state='12')
        self.assertTrue(survey.earlier(r))
        self.assertFalse(survey.earlier(rows[1]))


if __name__ == '__main__':
    unittest.main()
