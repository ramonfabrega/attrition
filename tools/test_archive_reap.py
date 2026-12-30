"""`tools/archive_reap.py`: a dead ranges record is deleted on a gate's proof
and on nobody's word (DECISIONS 187 §2), on trees and logs authored here.

(a) a candidate is a ranges record of a run's tree the audit named no file
    of; a read tree, a slice, a queue-named run, a take in flight, a take
    with no recording on disk and a file with a second name all stay;
(b) only a whole, green gate with a clean audit plans or proves anything;
(c) a quarantine is deleted by a gate that began after its move and by no
    other, exactly the files its manifest lists, and the ledger says so;
(d) `undo` puts every file back where it stood.
"""
import contextlib
import hashlib
import io
import json
import os
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import archive_reap  # noqa: E402

OLD = time.time() - 30 * 3600


class Reap(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.d = self.tmp.name
        self.golden = os.path.join(self.d, 'ron-golden')
        self.quarantine = os.path.join(self.d, 'ron-quarantine')
        os.makedirs(os.path.join(self.golden, 'recordings'))
        self.rcx = os.path.join(self.golden, 'recordings', 'item1-row001-24000.rcx')
        Path(self.rcx).write_text('a game')

    def tearDown(self):
        self.tmp.cleanup()

    def run_tree(self, name, files=('rontrace.ranges', 'rontrace.ranges.1'), rcx=True, mtime=OLD):
        tree = os.path.join(self.golden, name, 'map-18')
        os.makedirs(tree)
        for f in files:
            path = os.path.join(tree, f)
            Path(path).write_text('x' * 5000)
            os.utime(path, (mtime, mtime))
        receipt = [{'recording': {'path': self.rcx if rcx is True else rcx}}] if rcx else [{}]
        Path(os.path.join(self.golden, name, 'receipt.json')).write_text(json.dumps(receipt))
        return tree

    def log(self, name, begun, last='gate exit 0', scoped=False, missing=0, audit=True, unsaid=False):
        coverage = os.path.join(self.d, name + '.json')
        Path(coverage).write_text(json.dumps({
            'release_completed': True, 'coverage_observed': True, 'missing_fixtures': missing,
            'schema': 1, 'observed_requests': 12, 'unique_fixtures': 2,
            'fixtures': [{'name': os.path.join(self.golden, 'run2/map-18/rontrace.log.sums'),
                          'present_requests': 9, 'missing_requests': 0},
                         {'name': os.path.join(self.golden, 'run20/map-18/rontrace.ranges.slice'),
                          'present_requests': 3, 'missing_requests': 0}]}))
        path = os.path.join(self.d, name + '.log')
        Path(path).write_text(
            f"Gate tree: /gate at {'a' * 40}\nGate start: {begun:.0f} x\nGate pid: 7\n"
            + ('Booking gate scoped to abc: every timed test\n' if scoped else '' if unsaid else
               'Booking gate whole: every test and every held-out game, cold and dense\n')
            + (f'Fixture audit: 12 requests, {missing} missing fixtures; {coverage}\n' if audit else '')
            + f'Gate steps: 9 of 9 ran (pins, release)\n{last}\n')
        return path

    def test_only_a_dead_record_is_a_candidate(self):
        for name in ('run1', 'run2', 'run3', 'run4', 'run6'):
            self.run_tree(name)
        self.run_tree('run20', files=('rontrace.ranges.slice',))
        self.run_tree('run5', files=('rontrace.ranges', 'rontrace.ranges.slice', 'rontrace.log.sums',
                                     'rontrace.ranges.zst', 'rontrace.ranges.frozen'))
        self.run_tree('run7', mtime=time.time() - 600)
        self.run_tree('run8', rcx=os.path.join(self.d, 'gone.rcx'))
        self.run_tree('run9', rcx=False)
        twin = os.path.join(self.golden, 'run6', 'map-18', 'rontrace.ranges.1')
        os.link(twin, os.path.join(self.d, 'second-name'))
        info, why = archive_reap.gate(self.log('gate-drain', time.time()))
        self.assertTrue(info, why)
        read = archive_reap.read_trees(info, self.golden)
        self.assertEqual(read, {'run2', 'run20'})
        rows, kept = archive_reap.plan(self.golden, read, keep={'run3'})
        moved = sorted(os.path.relpath(r[0], self.golden) for r in rows)
        self.assertEqual(moved, [
            'run1/map-18/rontrace.ranges', 'run1/map-18/rontrace.ranges.1',
            'run4/map-18/rontrace.ranges', 'run4/map-18/rontrace.ranges.1',
            'run5/map-18/rontrace.ranges', 'run5/map-18/rontrace.ranges.frozen', 'run5/map-18/rontrace.ranges.zst',
            'run6/map-18/rontrace.ranges'])
        why = {tree: reason for tree, reason, _ in kept}
        self.assertEqual(why['run3'], 'named in the queue or by --keep')
        self.assertIn('written inside', why['run7'])
        self.assertEqual(why['run8'], 'its receipt names no recording on disk')
        self.assertEqual(why['run9'], 'its receipt names no recording on disk')
        self.assertEqual(why['run6'], '1 file(s) with a second name')
        self.assertNotIn('run2', why)

    def test_the_queue_s_runs_are_read_whole_names(self):
        queue = os.path.join(self.d, 'QUEUE.md')
        Path(queue).write_text('row 86, run2461; **run2466 holds** every line. Runs 2077, 2080 reserved; run1561a.')
        self.assertEqual(archive_reap.queue_runs(queue), {'run2461', 'run2466', 'run1561a'})

    def test_a_missing_or_blank_queue_cannot_clear_the_keep_set(self):
        path = Path(self.d) / 'QUEUE.md'
        with self.assertRaises(FileNotFoundError):
            archive_reap.queue_runs(path)
        path.write_text('  \n')
        with self.assertRaises(ValueError):
            archive_reap.queue_runs(path)

    def try_plan(self, *args, queue=None):
        # Exercise the CLI, with both the corpus walk and every move blocked.
        with patch.object(archive_reap, 'GOLDEN', self.golden), \
             patch.object(archive_reap, 'plan', return_value=([], [])) as plan, \
             patch.object(archive_reap, 'quarantine', side_effect=AssertionError), \
             patch.object(archive_reap, 'queue_runs', return_value={'run3'}, side_effect=queue), \
             contextlib.redirect_stderr(io.StringIO()) as err, contextlib.redirect_stdout(io.StringIO()):
            rc = archive_reap.main(list(args))
        if rc:
            plan.assert_not_called()
            self.assertIn('nothing done', err.getvalue())
        else:
            plan.assert_called_once_with(self.golden, {'run2', 'run20'}, {'run3'})
        return rc

    def test_an_unavailable_queue_stops_before_planning(self):
        log = self.log('gate-queue', time.time())
        for verb in ('plan', 'quarantine'):
            with self.subTest(verb=verb):
                self.assertEqual(self.try_plan(verb, log, queue=PermissionError('queue unavailable')), 1)
                self.assertEqual(self.try_plan(verb, log), 0)

    def test_invalid_coverage_stops_before_planning(self):
        log = self.log('gate-plan', time.time())
        original = json.loads(Path(self.d, 'gate-plan.json').read_bytes())
        copy = Path(self.d, 'saved.json')
        a, b = original['fixtures']
        for change in ({'observed_requests': 11}, {'unique_fixtures': 1},
                       {'fixtures': [a, dict(b, present_requests=2)]},
                       {'fixtures': [a, dict(b, missing_requests=1)]},
                       {'fixtures': [a, dict(b, name=a['name'])]},
                       {'fixtures': [a, dict(b, present_requests=True)]},
                       {'fixtures': [dict(a, name='/other/run2/a'), dict(b, name='/other/run20/b')]},
                       {'fixtures': []}, {'fixtures': [a, None]}, {'missing_fixtures': None},
                       {'missing_fixtures': False}, {'fixtures': [a, dict(b, missing_requests=False)]}):
            with self.subTest(change=change):
                copy.write_text(json.dumps({**original, **change}))
                self.assertEqual(self.try_plan('quarantine', log, '--coverage', str(copy)), 1)
        copy.write_bytes(Path(self.d, 'gate-plan.json').read_bytes())
        self.assertEqual(self.try_plan('plan', log, '--coverage', str(copy)), 0)
        Path(log).write_text(Path(log).read_text().replace('12 requests', '13 requests'))
        self.assertEqual(self.try_plan('plan', log), 1)

    def test_an_older_gate_can_still_use_a_retained_copy(self):
        log = Path(self.log('gate-legacy', time.time()))
        report = log.with_suffix('.json')
        raw = report.read_bytes()
        copy = Path(self.d, 'copy.json')
        copy.write_bytes(raw.replace(b'run20/', b'run21/'))
        self.assertEqual(self.try_plan('quarantine', str(log), '--coverage', str(copy)), 1)
        report.rename(Path(self.d, 'retained.json'))
        copy.write_bytes(raw)
        self.assertEqual(self.try_plan('plan', str(log), '--coverage', str(copy)), 0)

    def test_relocated_coverage_must_match_the_logged_bytes_even_at_equal_counts(self):
        log = Path(self.log('gate-hash', time.time()))
        report = log.with_suffix('.json')
        raw = report.read_bytes()
        stamp = 'Fixture SHA-256: ' + hashlib.sha256(raw).hexdigest()
        base = log.read_text()
        moved = Path(self.d, 'moved report.json')
        report.rename(moved)
        for line, expected in ((stamp, 0), (stamp + '\n' + stamp, 1), ('Fixture SHA-256: bad', 1)):
            with self.subTest(line=line):
                log.write_text(base.replace('Gate steps:', line + '\nGate steps:'))
                self.assertEqual(self.try_plan('plan', str(log), '--coverage', str(moved)), expected)
        log.write_text(base.replace('Gate steps:', stamp + '\nGate steps:'))
        moved.write_bytes(raw.replace(b'run20/', b'run21/'))
        self.assertEqual(self.try_plan('quarantine', str(log), '--coverage', str(moved)), 1)

    def test_only_a_whole_green_gate_with_a_clean_audit_is_a_gate(self):
        now = time.time()
        for name, kw, word in (
                ('gate-book', dict(scoped=True), 'a scoped gate skips readers'),
                ('gate-unsaid', dict(unsaid=True), 'says no scope of its own'),
                ('gate-red', dict(last='gate exit 1'), 'is not green'),
                ('gate-stopped', dict(last='gate exit 143'), 'is not green'),
                ('gate-missing', dict(missing=2), '2 missing fixtures'),
                ('gate-no-audit', dict(audit=False), 'no `Fixture audit:` line')):
            info, why = archive_reap.gate(self.log(name, now, **kw))
            self.assertIsNone(info, name)
            self.assertIn(word, why, name)
        info, why = archive_reap.gate(os.path.join(self.d, 'gate-none.log'))
        self.assertIsNone(info)

    def test_a_quarantine_is_deleted_by_a_gate_that_began_after_it_and_by_no_other(self):
        self.run_tree('run1')
        self.run_tree('run4', files=('rontrace.ranges', 'rontrace.log.sums'))
        early, _ = archive_reap.gate(self.log('gate-drain', time.time() - 7200))
        rows, _ = archive_reap.plan(self.golden, set(), keep=set())
        dest = os.path.join(self.quarantine, '2026-12-14')
        self.assertEqual(archive_reap.quarantine(rows, self.golden, dest, early, now=time.time() - 3600), 3)
        self.assertFalse(os.path.exists(os.path.join(self.golden, 'run1/map-18/rontrace.ranges')))
        self.assertTrue(os.path.exists(os.path.join(dest, 'run1/map-18/rontrace.ranges.1')))
        self.assertTrue(os.path.exists(os.path.join(self.golden, 'run4/map-18/rontrace.log.sums')))
        stray = os.path.join(dest, 'not-in-the-manifest')
        Path(stray).write_text('a file nobody listed')

        # The gate the plan was read off began before the move: it proves nothing.
        lines, files, _ = archive_reap.delete(early, root=self.quarantine)
        self.assertEqual(files, 0)
        self.assertIn('moved after gate-drain began', lines[0])
        self.assertTrue(os.path.exists(os.path.join(dest, 'run1/map-18/rontrace.ranges')))

        late, why = archive_reap.gate(self.log('gate-pass', time.time() - 1800))
        self.assertTrue(late, why)
        lines, files, total = archive_reap.delete(late, root=self.quarantine, today='2026-12-15')
        self.assertEqual(files, 3)
        self.assertGreater(total, 0)
        self.assertIn('unread through gate-pass (12 requests, 0 missing)', lines[0])
        self.assertFalse(os.path.exists(os.path.join(dest, 'run1')))
        self.assertTrue(os.path.exists(stray), 'only the manifest\'s files go')
        ledger = Path(self.quarantine, 'deleted.tsv').read_text().split('\t')
        self.assertEqual(ledger[:3], ['2026-12-15', '2026-12-14', '3'])
        self.assertEqual(ledger[4], 'gate-pass')
        # Nothing stands, so a second delete is nothing.
        self.assertEqual(archive_reap.delete(late, root=self.quarantine)[1], 0)

    def test_only_the_runner_s_own_complete_receipt_can_prove_a_move(self):
        log = Path(self.log('gate-proof', time.time()))
        original = log.read_text()
        audit = next(line for line in original.splitlines() if line.startswith('Fixture audit:'))
        for old, new in (
                ('Gate tree:', 'Other tree:'),
                ('Gate start:', 'Estimated start:'),
                ('12 requests', '0 requests'),
                ('9 of 9 ran', '8 of 9 ran'),
                (audit, audit + '\nGate steps: 1 of 1 ran (release)'),
                (audit, audit + '\nFixture audit: unreadable'),
                ('(pins, release)', '(pins, offline)')):
            with self.subTest(new=new):
                log.write_text(original.replace(old, new))
                self.assertIsNone(archive_reap.gate(log)[0])
        log.write_text(original.replace(audit, audit.replace('12 requests', '1 requests')
                                        + '\nGate steps: 1 of 1 ran (release)\n' + audit))
        info, why = archive_reap.gate(log)
        self.assertTrue(info, why)
        self.assertEqual(info['requests'], 12)

    def test_undo_puts_every_file_back(self):
        self.run_tree('run1')
        info, _ = archive_reap.gate(self.log('gate-drain', time.time() - 7200))
        rows, _ = archive_reap.plan(self.golden, set(), keep=set())
        archive_reap.quarantine(rows, self.golden, os.path.join(self.quarantine, '2026-12-14'), info)
        self.assertEqual(archive_reap.undo(self.quarantine), 2)
        self.assertTrue(os.path.exists(os.path.join(self.golden, 'run1/map-18/rontrace.ranges.1')))
        late, _ = archive_reap.gate(self.log('gate-pass', time.time() + 60))
        self.assertEqual(archive_reap.delete(late, root=self.quarantine)[1], 0)


if __name__ == '__main__':
    unittest.main()
