"""`tools/suite_groups.py`: the release suite's groups, and the audit's
comparison (item 4216). Authored audits only: no gate, no fixtures."""
import collections
import contextlib
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import suite_groups  # noqa: E402


def audit(rows):
    return {test: collections.Counter(fixtures) for test, fixtures in rows.items()}


AUDIT = audit({
    # One game: a walk, a window on it, and the packets, joined by run10's trace.
    'diff::a_pair::first_parting': ['start.txt', 'gamelog-run10.txt', 'rontrace-run10.log'],
    'diff::a_pair::window': ['gamelog-run10.txt', 'gamelog-run10b.txt', 'rontrace-run10.log', 'rontrace-run10b.log'],
    'diff::packets::a_pair_packets': ['rontrace-run10.log'],
    # Another game, one test: no group.
    'diff::b_pair::first_parting': ['rontrace-run20.log'],
    # Reads the traces of three games: joins none.
    'diff::endpoint::families': ['rontrace-run10.log', 'rontrace-run20.log', 'rontrace-run30.log'],
    # Asks for a dump and no trace: no game.
    'diff::golden::chapter': ['golden-one.txt'],
    # A corpus sweep: two tests of one module over a hundred files each.
    'mapgen::tests::one': [f'gamelog-{i}.txt' for i in range(120)],
    'mapgen::tests::two': [f'gamelog-{i}.txt' for i in range(120)],
    'free::ages': [f'gamelog-{i}.txt' for i in range(120)],
})


class Groups(unittest.TestCase):
    def test_a_game_is_the_tests_one_trace_joins_and_a_sweep_is_a_module_s(self):
        self.assertEqual(suite_groups.groups_of(AUDIT), {
            'sweep:mapgen': ['mapgen::tests::one', 'mapgen::tests::two'],
            'game:run10': ['diff::a_pair::first_parting', 'diff::a_pair::window', 'diff::packets::a_pair_packets'],
        })

    def test_a_wide_test_is_in_no_group(self):
        groups = suite_groups.groups_of(AUDIT, wide={'diff::a_pair::window', 'mapgen::tests::two'})
        self.assertEqual(groups, {'game:run10': ['diff::a_pair::first_parting', 'diff::packets::a_pair_packets']})

    def test_a_test_of_many_games_would_have_joined_them(self):
        # Seen red on the first cut, which had no bound on a test's traces:
        # the endpoint test put both games, and itself, in one group.
        self.assertFalse(suite_groups.walks_a_game(AUDIT['diff::endpoint::families']))
        self.assertTrue(suite_groups.walks_a_game(AUDIT['diff::a_pair::window']))
        self.assertFalse(suite_groups.walks_a_game(AUDIT['diff::golden::chapter']))

    def test_the_stand_ups_are_the_games_and_their_walkers(self):
        self.assertEqual(suite_groups.stand_ups(AUDIT), (2, 4))


class Audit(unittest.TestCase):
    def test_exact_checks_each_readers_hits_misses_and_multiplicity(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d) / 'a', Path(d) / 'b'
            a.mkdir()
            b.mkdir()
            # Both readers request x. Swapping who missed leaves each
            # reader's count and the fixture's aggregate totals unchanged.
            hit, miss = '1\t78\t61\n', '0\t78\t62\n'
            (a / 'a.tsv').write_text(hit + hit + miss)
            for rows, normal, exact in (
                    (miss + hit + hit, 0, 0),
                    (hit + '0\t78\t61\n1\t78\t62\n', 0, 1),
                    (hit + hit, 0, 1),
                    (hit + miss, 1, 1)):
                with self.subTest(rows=rows):
                    (b / 'b.tsv').write_text(rows)
                    for left, right in ((a, b), (b, a)):
                        args = ['--audit', str(left), str(right)]
                        with contextlib.redirect_stdout(io.StringIO()) as output:
                            self.assertEqual(suite_groups.main(args), normal)
                            self.assertEqual(suite_groups.main(args + ['--exact']), exact)
                        self.assertIn('3 requests, 1 missing', output.getvalue())
                        if '0\t78\t61' in rows:
                            self.assertIn('missing x', output.getvalue())
                            self.assertIn('present x', output.getvalue())

    def test_exact_requires_raw_nonempty_complete_request_rows(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            saved = root / 'saved.json'
            saved.write_text('{"a": {"x": 1}}')
            for source, data in ((saved, ''), (root / 'absent', ''), (root, ''),
                                 (root, '1\t78\t61'), (root, '1\txx\t61\n'),
                                 (root, '2\t78\t61\n'), (root, '0\t\t61\n')):
                with self.subTest(source=source, data=data), contextlib.redirect_stderr(io.StringIO()):
                    (root / 'a.tsv').write_text(data)
                    with self.assertRaises(SystemExit) as error:
                        suite_groups.main(['--audit', str(source), str(source), '--exact'])
                    self.assertEqual(error.exception.code, 2)
            with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                suite_groups.main(['--exact', '--stand-ups', str(root)])

    def test_equal_audits_differ_nowhere_and_a_test_one_side_ran_is_named(self):
        other = dict(AUDIT)
        del other['free::ages']
        other['new::test'] = collections.Counter(['x'])
        self.assertEqual(suite_groups.audit_differences(AUDIT, other), ({}, ['free::ages'], ['new::test']))

    def test_a_lost_row_and_a_doubled_row_are_differences(self):
        other = {test: collections.Counter(rows) for test, rows in AUDIT.items()}
        del other['mapgen::tests::two']['gamelog-7.txt']
        other['diff::a_pair::window']['rontrace-run10.log'] += 1
        differing, only_a, only_b = suite_groups.audit_differences(AUDIT, other)
        self.assertEqual(differing, {'diff::a_pair::window': {'rontrace-run10.log': (1, 2)},
                                     'mapgen::tests::two': {'gamelog-7.txt': (1, 0)}})
        self.assertEqual((only_a, only_b), ([], []))

    def test_the_audit_is_read_from_a_report_directory_and_from_a_saved_file(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / 'fixture-requests').mkdir()
            rows = [('1', 'gamelog-a.txt', 'one'), ('1', 'gamelog-a.txt', 'one'), ('0', 'gamelog-b.txt', 'two')]
            (d / 'fixture-requests' / '7.tsv').write_text(
                ''.join(f'{ok}\t{name.encode().hex()}\t{test.encode().hex()}\n' for ok, name, test in rows))
            want = {'one': collections.Counter({'gamelog-a.txt': 2}), 'two': collections.Counter({'gamelog-b.txt': 1})}
            self.assertEqual(suite_groups.read_audit(d), want)
            self.assertEqual(suite_groups.read_audit(d / 'fixture-requests'), want)
            (d / 'saved.json').write_text(json.dumps({test: dict(c) for test, c in want.items()}))
            self.assertEqual(suite_groups.read_audit(d / 'saved.json'), want)
            (d / 'fixture-requests' / '8.tsv').write_text('2\tzz\n')
            with self.assertRaises(ValueError):
                suite_groups.read_audit(d)

    def test_the_command_exits_one_on_a_difference(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = Path(d) / 'a.json', Path(d) / 'b.json'
            a.write_text(json.dumps({'t': {'x': 1}}))
            b.write_text(json.dumps({'t': {'x': 1}}))
            self.assertEqual(suite_groups.main(['--audit', str(a), str(b)]), 0)
            b.write_text(json.dumps({'t': {'x': 2}}))
            self.assertEqual(suite_groups.main(['--audit', str(a), str(b)]), 1)


class Peaks(unittest.TestCase):
    """A group's memory is its own measured peak (item 4216): the first
    whole run stopped a 28-test group under a ceiling read off one member."""

    ROWS = [
        {'name': 'a', 'group': 'g', 'rss_bytes': 789 * 2**20 + 1, 'group_exit': 0},
        {'name': 'b', 'group': 'g', 'rss_bytes': 789 * 2**20 + 1, 'group_exit': 0},
        {'name': 'c', 'group': 'failed', 'rss_bytes': 5 * 2**20, 'group_exit': 101},
        # Stopped by the budget: what it reached is no peak.
        {'name': 'd', 'group': 'stopped', 'rss_bytes': None, 'group_exit': 137},
        {'name': 'e', 'group': 'killed', 'rss_bytes': 9 * 2**20, 'group_exit': 137},
        {'name': 'lone', 'rss_bytes': 7 * 2**20},
        {'name': 'f', 'group': 'gone', 'rss_bytes': 3 * 2**20, 'group_exit': 0},
    ]

    def test_a_group_s_peak_is_its_process_s_and_a_stopped_group_has_none(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / 'measurements.jsonl').write_text(''.join(json.dumps(row) + '\n' for row in self.ROWS))
            self.assertEqual(suite_groups.peaks_of(d), {'g': 790, 'failed': 5, 'gone': 3})
            out = d / 'groups.json'
            out.write_text(json.dumps({'schema': 1, 'groups': {'g': ['a', 'b'], 'failed': ['c', 'x'], 'old': ['y', 'z']},
                                       'memory_mib': {'old': 11, 'g': 1, 'failed': 8}}))
            self.assertEqual(suite_groups.main(['--peaks', str(d), '--out', str(out)]), 0)
            doc = json.loads(out.read_text())
            # A group the file does not hold gets no row; one this run did
            # not measure keeps what it had, and so does one that took less.
            self.assertEqual(doc['memory_mib'], {'failed': 8, 'g': 790, 'old': 11})
            self.assertEqual(doc['groups'], {'g': ['a', 'b'], 'failed': ['c', 'x'], 'old': ['y', 'z']})

    def test_batch_solo_chunks_fast_ungrouped_tests_and_leaves_slow_and_wide_alone(self):
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            rows = [
                {'name': 'diff::golden::a', 'elapsed': 1.5, 'rss_bytes': 100 * 2**20},
                {'name': 'diff::golden::b', 'elapsed': 2.0, 'rss_bytes': 300 * 2**20},
                {'name': 'diff::golden::c', 'elapsed': 1.0, 'rss_bytes': 200 * 2**20},
                {'name': 'diff::sample::big', 'elapsed': 3.4},
                {'name': 'diff::sample::next', 'elapsed': 3.0},
                {'name': 'diff::golden::slow', 'elapsed': 40.0},
                {'name': 'diff::golden::wide', 'elapsed': 2.0},
                {'name': 'diff::golden::in_game', 'elapsed': 1.0},
                {'name': 'lone::only_one', 'elapsed': 0.2},
            ]
            (d / 'measurements.jsonl').write_text(''.join(json.dumps(r) + '\n' for r in rows))
            base = {'game:run1': ['diff::golden::in_game', 'diff::other::x']}
            out, memory = suite_groups.batch_solo(base, d, wide={'diff::golden::wide'}, target_seconds=3.5)
            self.assertEqual(out['game:run1'], ['diff::golden::in_game', 'diff::other::x'])
            batched = sorted(n for k, v in out.items() if k.startswith('batch:') for n in v)
            # Two sample tests that each fill a chunk alone stay alone.
            self.assertEqual(batched, ['diff::golden::a', 'diff::golden::b', 'diff::golden::c'])
            self.assertEqual(memory, {'batch:diff::golden': 600})
            for k, v in out.items():
                self.assertEqual(v, sorted(v), k)
                self.assertGreater(len(v), 1, k)


if __name__ == '__main__':
    unittest.main()
