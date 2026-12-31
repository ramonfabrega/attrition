"""`tools/gates.py`: a steering pass's table of a tranche's booking
gates, read off their logs (the forty-second pass). Three passes wrote
the same probe by hand — whole or scoped, minutes, the admission and
host-load receipts, the verdict — and CLAUDE.md's third-use rule says
it graduates. Red first: there was no such tool.
"""
import datetime
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import gates  # noqa: E402

SCOPED = """Gate pid: 10718 — kill this gate by its pid, never by `pkill -f` on a name every lane shares (parked 1713)
Booking gate scoped to a5d76b6b: every timed test — a merge touches 3 path(s) that can move the pins (crates/sim/src/economy/cost.rs, …)
test_one ... ok
Gate steps: 2 of 6 ran (offline, clippy); not reached: fmt, survey, release, guard
Admission wait: 999.0 s over 1 leases, longest 999.0 s
Host load: 1.0 at start, 99.0 at end, on 16 cores
Test summary: fixture FAILED 0 passed / 1 failed
  failed: a_fixture_s_own_decoy
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
Test summary: sim ok 3 passed
Gate minutes: offline 0.3, clippy 1.9, fmt 0.0, survey 0.2, release 5.1, guard 0.6
Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)
Admission wait: 180.0 s over 967 leases, longest 57.2 s
Host load: 9.6 at start, 24.0 at end, on 16 cores
exit 0
"""
WHOLE_RED = """Gate pid: 91737 — kill this gate by its pid, never by `pkill -f` on a name every lane shares (parked 1713)
Booking gate whole: every test and every held-out game, cold and dense
test_one ... ok
test result: FAILED. 2 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
Test summary: rondata FAILED 2 passed / 1 failed
  failed: diff::battery::battery_captures_are_complete_and_say_their_lobby
Gate steps: 5 of 6 ran (offline, clippy, fmt, survey, release); not reached: guard
Admission wait: 64.6 s over 966 leases, longest 23.9 s
Host load: 6.9 at start, 19.7 at end, on 16 cores
"""
NARROW = """Gate pid: 1 — kill this gate by its pid
Booking gate scoped to dab91773: 12 timed tests left to the next whole gate
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s
Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)
Admission wait: 4.0 s over 975 leases, longest 0.0 s
Host load: 5.5 at start, 8.2 at end, on 16 cores
"""


class DirectLogs(unittest.TestCase):
    OPEN = 'Gate pid: 100\nBooking gate scoped to abc: 13 timed tests left\n'
    MOCK = ('Gate pid: 200\nLane suite: every test\n'
            'Fixture audit: 1 requests, 0 missing fixtures; /mock.json\n'
            'Test summary: rondata ok 1 passed\nGate minutes: release 99.9, clock 4.2\n'
            'Gate steps: 9 of 9 ran (pins, offline, clippy, fmt, survey, guard, merge pins, release, clock)\n'
            'Admission wait: 999.0 s over 12 leases, longest 100.0 s\n'
            'Host load: 1.0 at start, 99.0 at end, on 8 cores\n')
    OFFLINE = 'Offline tests: 1347 ran in 35.82s with 6 workers, 6 skipped\n'
    FINAL = ('Fixture audit: 270731 requests, 1 missing fixtures; /real.json\n'
             'Test summary: sim ok 3 passed\nGate minutes: release 20.7; not reached: clock\n'
             'Gate steps: 8 of 9 ran (pins, offline, clippy, fmt, survey, guard, merge pins, release); '
             'not reached: clock\n')

    def read(self, text):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate.log'
            path.write_text(text)
            return gates.row(path)

    def test_direct_interruption_discards_nested_results_and_estimated_time(self):
        for tail in ('', self.OFFLINE, self.OFFLINE + 'test one ... ok\n',
                     self.OFFLINE + self.FINAL.partition('Gate steps:')[0],
                     self.OFFLINE + self.FINAL, self.OFFLINE + self.FINAL + 'branch gate exit '):
            with self.subTest(tail=tail[-35:]):
                row = self.read(self.OPEN + self.MOCK + tail)
                self.assertEqual(row['verdict'], 'unfinished')
                self.assertEqual(row['scope'], 'scoped, 13 left')
                self.assertEqual(row['failed'], [])
                for key in ('steps', 'exit', 'minutes', 'release_min', 'clock_min', 'admission_s',
                            'longest_s', 'load_start', 'load_end', 'cores', 'leases',
                            'fixture_requests', 'missing_fixtures', 'fixture_coverage', 'fixture_sha256'):
                    self.assertIsNone(row[key], key)
                self.assertEqual(gates.totals([row])['unfinished'], 1)
                self.assertEqual(gates.last_green([row]), [])

    def test_a_nested_lane_header_does_not_change_the_outer_scope(self):
        row = self.read('Gate pid: 100\n' + self.MOCK)
        self.assertEqual((row['scope'], row['verdict']), ('unknown', 'unfinished'))

    def test_labelled_gate_output_still_identifies_an_interrupted_offline_run(self):
        mock = ''.join('[mock gate] ' + line for line in self.MOCK.splitlines(keepends=True))
        for prefix in ('', 'test_example (suite.Class.test_example) ... '):
            with self.subTest(prefix=prefix):
                start = self.OPEN + prefix + mock
                row = self.read(start)
                self.assertEqual((row['verdict'], row['scope']), ('unfinished', 'scoped, 13 left'))
                for key in ('steps', 'fixture_requests', 'minutes', 'admission_s', 'load_start'):
                    self.assertIsNone(row[key])
                row = self.read(start + self.OFFLINE + self.FINAL + 'branch gate exit 2\n')
                self.assertEqual((row['verdict'], row['steps'], row['missing_fixtures']), ('red', '8 of 9', 1))

    def test_only_outer_receipts_supply_the_finished_branch(self):
        row = self.read(self.OPEN + self.MOCK + self.OFFLINE + self.FINAL + 'branch gate exit 2\n')
        self.assertEqual((row['exit'], row['verdict'], row['steps']), ('2', 'red', '8 of 9'))
        self.assertEqual((row['fixture_requests'], row['missing_fixtures']), (270731, 1))
        self.assertEqual(row['minutes'], 20.7)
        self.assertIsNone(row['admission_s'])
        self.assertIsNone(row['cores'])
        clean = self.MOCK.replace('Gate pid: 200\nLane suite: every test\n', '')
        row = self.read(self.OPEN + self.MOCK + self.OFFLINE + clean + 'branch gate exit 0\n')
        self.assertEqual((row['verdict'], row['steps']), ('green', '9 of 9'))
        self.assertEqual(gates.last_green([row]), [])

    def test_an_exit_without_outer_steps_cannot_validate_a_decoy(self):
        for end in ('branch gate exit 0\n', 'branch gate exit 2\n', 'branch gate exit 137\n'):
            for suffix in ('', self.OFFLINE):
                with self.subTest(end=end, suffix=suffix):
                    row = self.read(self.OPEN + self.MOCK + suffix + end)
                    self.assertNotEqual(row['verdict'], 'green')
                    self.assertIsNone(row['fixture_requests'])
                    self.assertIsNone(row['steps'])
                    self.assertIsNone(row['minutes'])

    def test_failure_before_release_does_not_inherit_a_mock_failure(self):
        mock = self.MOCK.replace('rondata ok 1 passed', 'fake FAILED\n  failed: inner')
        failed = ('Gate minutes: pins 0.1, offline 0.2; not reached: release\n'
                  'Gate steps: 2 of 3 ran (pins, offline); not reached: release\nbranch gate exit 1\n')
        row = self.read(self.OPEN + mock + failed)
        self.assertEqual((row['verdict'], row['steps'], row['minutes']), ('red', '2 of 3', 0.3))
        self.assertEqual(row['failed'], [])

    def test_legacy_gate_exit_predates_the_offline_supervisor(self):
        # gate-4262 and twenty peers have nested PIDs and a terminal
        # gate exit, but neither a tree header nor an offline summary.
        row = self.read(self.OPEN + self.MOCK + self.FINAL + 'gate exit 2\n')
        self.assertEqual((row['exit'], row['steps'], row['verdict']), ('2', '8 of 9', 'red'))
        self.assertEqual((row['minutes'], row['fixture_requests']), (20.7, 270731))
        self.assertIsNone(row['sha'])


class TheGateS_OwnRed(unittest.TestCase):
    """Reader g's G7 (the pass of 2026-12-30): a lane that leaves the client runs
    no clock step, so its red release step is its last, `7 of 7 ran`; with no test
    named and no `gate exit` line, 102, 103 and 125 read `green`."""
    HEAD = 'Gate pid: 5 - kill this gate by its pid\nLane suite: 12 tests\nqueue ledger: 3241 numbers\n'
    MOCK = ('[mock gate] Lane verdict: red on the worker\'s own (1): x\n'
            'Lane verdict: red on the worker\'s own (1): of a suite\'s own print\n'
            'Gate steps: 9 of 9 ran (pins, release)\nOffline tests: 2039 ran in 238.73s with 6 workers, 7 skipped\n')
    RECEIPT = 'Gate minutes: release 3.0\nGate steps: 7 of 7 ran (pins, offline, clippy, fmt, survey, guard, release)\n'
    GREEN = 'Lane verdict: green, nothing red\n'

    def verdict(self, text):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-1.log'
            path.write_text(text)
            return gates.row(path)['verdict']

    def test_a_lane_s_red_of_no_test_is_red(self):
        for line in ('Lane verdict: red in the walk ahead of the tests (103), and no test ran: 1 kept row(s) are not',
                     "Lane verdict: red on an exit not the tests' (102): the release step exited 102"):
            with self.subTest(line):
                self.assertEqual(self.verdict(self.HEAD + self.MOCK + line + '\n' + self.RECEIPT), 'red')
        self.assertEqual(self.verdict(self.HEAD + self.MOCK + self.GREEN + self.RECEIPT), 'green')

    def test_the_gate_s_own_error_is_red(self):
        moved = 'usage: release_gate.py [-h]\nrelease_gate.py: error: the base moved under this branch\n'
        # After its receipts, and before its first step.
        self.assertEqual(self.verdict(self.HEAD + self.MOCK + self.RECEIPT + moved), 'red')
        self.assertEqual(self.verdict('Gate pid: 5\n' + moved), 'red')
        direct = 'Gate pid: 5\nBooking gate scoped to abc: 3 timed tests left\n' + self.MOCK + self.RECEIPT
        self.assertEqual(self.verdict(direct + moved), 'red')
        # One that a suite printed is not the gate's: this one was killed in its offline step.
        self.assertEqual(self.verdict(self.HEAD + moved + self.MOCK + self.GREEN + self.RECEIPT), 'green')
        self.assertEqual(self.verdict(self.HEAD + moved), 'no receipt')


class TheTable(unittest.TestCase):
    def test_minutes_include_the_failed_step_but_no_unreached_step(self):
        # Direct branch 5276. The release suite ran, then its fixture
        # audit failed. The clock was never started.
        partial = ('Gate pid: 5\n'
                   'Gate minutes: release 99.9, clock 1.0\nGate steps: 2 of 2 ran (release, clock)\n'
                   'Gate minutes: pins 0.0, offline 0.4, clippy 0.0, fmt 0.1, survey 0.0, guard 1.8, '
                   'merge pins 0.6, release 20.6; not reached: clock\n'
                   'Gate steps: 8 of 9 ran (pins, offline, clippy, fmt, survey, guard, merge pins, release); '
                   'not reached: clock\n')
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-failed.log'
            path.write_text(partial + 'branch gate exit 2\n')
            row = gates.row(path)
            self.assertEqual((row['minutes'], row['release_min'], row['clock_min']), (23.5, 20.6, None))
            self.assertEqual((row['verdict'], row['exit']), ('red', '2'))
            self.assertIsNone(row['recorded_start'])
            path.write_text('Gate tree: /x at abc\nGate start: 1000000 then\n' + partial + 'gate exit 2\n')
            os.utime(path, (1001500, 1001500))
            row = gates.row(path)
            self.assertEqual((row['minutes'], row['release_min']), (25.0, 20.6))
            path.write_text('Gate minutes: merge pins 1.2; not reached: release, clock\n'
                            'Gate steps: 1 of 3 ran (merge pins); not reached: release, clock\n')
            row = gates.row(path)
            self.assertEqual((row['minutes'], row['release_min'], row['clock_min']), (1.2, None, None))

    def test_a_branch_exit_reports_a_failure_but_cannot_sign_off_a_wrapper_log(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-branch.log'
            path.write_text(NARROW + 'branch gate exit 1\n')
            self.assertEqual(gates.row(path)['verdict'], 'red')
            path.write_text(GREEN.format(sha='a' * 40, begun=100, second=WHOLE, end='branch gate exit 0\n'))
            row = gates.row(path)
            self.assertEqual(row['verdict'], 'unfinished')
            self.assertIsNone(row['exit'])
            self.assertEqual(gates.last_green([row]), [])

    def test_a_missing_timing_line_cannot_borrow_an_offline_tests_minutes(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-legacy.log'
            path.write_text('Gate minutes: release 99.9\nGate steps: 1 of 1 ran (release)\n'
                            'Gate steps: 1 of 2 ran (offline); not reached: release\n')
            self.assertIsNone(gates.row(path)['release_min'])

    def test_a_failed_last_step_is_red_even_after_every_step_ran(self):
        # gate-4844: release passed, then the clock failed on its retry.
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-last.log'
            for code in (1, 2, 101):
                with self.subTest(code=code):
                    path.write_text(GREEN.format(sha='a' * 40, begun=100, second=WHOLE,
                                                 end=f'gate exit {code}\n'))
                    row = gates.row(path)
                    self.assertEqual(row['verdict'], 'red')
                    self.assertEqual(row['steps'], '6 of 6')
                    self.assertEqual(gates.totals([row])['red'], 1)
                    self.assertEqual(gates.last_green([row]), [])

    def test_a_process_a_stop_may_have_left_is_said_in_the_gate_s_row(self):
        """Pass 1258: `Stopping process …` stood in the log and no tool read it."""
        left = ('Stopping process 41: 2 of 9 listings of what it began failed, the last with nobody listed: one it began may outlive the gate\n'
                'Stopping process 57 failed, OSError: no such stop: it or one it began may outlive the gate\n'
                'Stopping process 57: not ended: 61, 62\n')
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-left.log'
            for end in 'gate exit 1\n', 'gate exit 143\n', '':
                for said in left, 'Stopping process by process\n  Stopping process 9: quoted\n':
                    with self.subTest(end=end, said=said):
                        path.write_text(GREEN.format(sha='a' * 40, begun=100, second=WHOLE + said, end=end))
                        row = gates.row(path)
                        table = gates.render([row], gates.totals([row]))
                        if said is left:
                            self.assertIn(' (a stop may have left a process: 41, 57, 61, 62)\n', table)
                        else:
                            self.assertNotIn('a stop may have left', table)

    def test_only_the_trailing_exit_can_stop_a_gate(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-busy.log'
            path.write_text(GREEN.format(sha='b' * 40, begun=100, second='gate exit 143\n',
                                         end='still running\n'))
            row = gates.row(path)
            self.assertEqual(row['verdict'], 'unfinished')
            self.assertIsNone(row['load_start'])
            self.assertIsNone(row['cores'])

    def test_fixture_gaps_are_visible_even_on_a_successful_non_strict_gate(self):
        with tempfile.TemporaryDirectory() as d:
            path = Path(d) / 'gate-audit.log'
            decoy = ('Fixture audit: 1 requests, 0 missing fixtures; /tmp/example.json\n'
                     'Gate steps: 1 of 1 ran (release)\n')
            real = 'Fixture audit: 270731 requests, 1 missing fixtures; /reports/fixture-coverage.json\n'
            for receipt, expected in ((real, 1), ('', None), (real.replace('1 missing', '0 missing'), 0)):
                with self.subTest(receipt=receipt):
                    path.write_text(GREEN.format(sha='c' * 40, begun=100, second=WHOLE + decoy + receipt,
                                                 end='gate exit 0\n'))
                    row = gates.row(path)
                    self.assertEqual(row['verdict'], 'green')
                    self.assertEqual(row['missing_fixtures'], expected)
                    self.assertEqual(row['fixture_requests'], 270731 if receipt else None)
                    self.assertEqual(gates.last_green([row]), ['c' * 40])
                    table = gates.render([row], gates.totals([row]))
                    self.assertEqual('1 missing fixture' in table, expected == 1)
            for end in ('', 'gate exit 137\n'):
                path.write_text(GREEN.format(sha='d' * 40, begun=100, second=real, end=end))
                self.assertIsNone(gates.row(path)['missing_fixtures'])
            path.write_text(GREEN.format(sha='e' * 40, begun=100, second=real + 'Fixture SHA-256: bad\n',
                                         end='gate exit 0\n'))
            row = gates.row(path)
            self.assertEqual(row['missing_fixtures'], 1)
            self.assertIsNone(row['fixture_coverage'])

    def test_a_tier_one_gate_is_scoped_and_never_whole(self):
        # `archive_reap.py` deletes on a whole gate's proof, and a tier-1
        # gate leaves the closed batteries' score tests: its line, read by
        # the old pattern, matched nothing and the row said `whole`.
        line = ('Booking gate scoped to abc1234 (tier 1): 95 closed held-out score tests left to tier 2 '
                '— core held-out, open batteries, and all non-held-out tests kept (widened on 1 path(s): '
                'crates/sim/src/ai/army.rs)')
        self.assertEqual(gates._scope(['Gate pid: 1', line]), 'scoped, tier 1, 95 left')
        self.assertEqual(gates._scope(['Gate pid: 1', 'Booking gate scoped to abc1234: every timed test — a merge']),
                         'scoped, widened')
        self.assertEqual(gates._scope(['Gate pid: 1', 'Gate steps: 9']), 'unknown')

    def test_the_scope_is_read_past_whatever_the_gate_says_ahead_of_it(self):
        # gate-5769.log's own head (2026-12-30): item 5769's two lines put the
        # scope fifth, the three lines read said `whole`, and a scoped gate's
        # audit was then a proof to delete on.
        head = ['Gate pid: 35970 — kill this gate by its pid', 'Reports: 3 gate report directories older than 1 days removed',
                'Verifiers: off, a whole booking gate runs them (RON_VERIFY_ORACLE): this gate reads the caches unchecked',
                'Walk: the held-out games whose rows do not stand, ahead of the release tests, at `16 on units`']
        scoped = 'Booking gate scoped to ba8ce8c (tier 1): 250 closed held-out score tests left to tier 2 — core held-out'
        lane = 'Lane suite: 12 tests'
        steps = ['queue ledger: 3241 numbers ever booked', '[mock gate] Gate pid: 9']
        self.assertEqual(gates._scope(head + [scoped] + steps), 'scoped, tier 1, 250 left')
        self.assertEqual(gates._scope(head + [lane] + steps), 'lane')
        # What a gate's steps print is none of its own, and a log that says no
        # scope is no whole gate's (reader g's G8): a line reworded or moved
        # below the first step would be a proof to delete on.
        self.assertEqual(gates._scope(head + steps + [scoped, lane]), 'unknown')
        self.assertEqual(gates._scope(head + ['Gate pid: 9', scoped]), 'unknown')
        self.assertEqual(gates._scope(head + [scoped.replace('scoped to', 'under the scope')] + steps), 'unknown')
        # A whole gate says so, in its own line and in its walk's.
        for line in (WHOLE.strip(), 'Walk: every held-out game, cold and dense, ahead of the release tests'):
            self.assertEqual(gates._scope(head[:3] + [line] + steps), 'whole')
            self.assertEqual(gates._scope(head + steps + [line]), 'unknown')

    def test_a_gate_of_no_said_scope_proves_nothing_and_is_counted(self):
        with tempfile.TemporaryDirectory() as d:
            for name, second in (('gate-a', ''), ('gate-b', WHOLE)):
                (Path(d) / f'{name}.log').write_text(GREEN.format(sha=name[-1] * 40, begun=100, second=second,
                                                                  end='gate exit 0\n'))
            rows = gates.rows(sorted(Path(d).glob('*.log')))
            self.assertEqual([(r['scope'], r['verdict']) for r in rows], [('unknown', 'green'), ('whole', 'green')])
            self.assertEqual(gates.last_green(rows), ['b' * 40])
            self.assertIn('2 gates: 1 whole, 0 scoped (0 widened), 0 red, 1 of no said scope;',
                          gates.render(rows, gates.totals(rows)))

    def test_the_gate_s_own_minutes_line_and_no_mock_gate_s(self):
        """gate-5718.log, cut: the driver's grep pasted its 31 `[mock gate]` lines into the note (2026-12-28)."""
        mock_line = ('[mock gate] Gate minutes: pins 0.0, offline 0.0, clippy 0.0, fmt 0.0, survey 0.0, guard 0.0, '
                     'merge pins 0.0, release 0.0; not reached: clock\n')
        real = ('Gate minutes: pins 0.0, offline 3.6, clippy 1.5, fmt 0.1, survey 0.1, guard 2.9, merge pins 0.5, '
                'release 49.9, clock 0.2\n')
        head = ('Gate tree: /w/gate at 4df12eb1154e0c1b30fe116af44529fb5d099306\n'
                'Gate start: 1798489594 2026-12-28 15:26:34 -0500\n')
        offline = 'Offline tests: 1929 ran in 215.10s with 6 workers, 6 skipped\n'
        steps = 'Gate steps: 9 of 9 ran (pins, offline, clippy, fmt, survey, guard, merge pins, release, clock)\n'
        with tempfile.TemporaryDirectory() as d:
            whole, cut = Path(d) / 'gate-5718.log', Path(d) / 'gate-5719.log'
            # The unlabelled one ahead of `Offline tests:` is an older fixture's (gate-5297's kind).
            whole.write_text(head + mock_line * 3 + 'Gate minutes: release 99.9\n' + offline + mock_line + real + steps
                             + 'gate exit 0\n')
            cut.write_text(head + mock_line * 2)
            tool = [sys.executable, str(ROOT / 'tools/gates.py'), '--minutes']
            one = subprocess.run([*tool, str(whole)], capture_output=True, text=True)
            self.assertEqual((one.returncode, one.stdout), (0, real), one.stderr)
            both = subprocess.run([*tool, str(whole), str(cut)], capture_output=True, text=True)
            self.assertEqual((both.returncode, both.stdout), (1, 'gate-5718: ' + real))
            self.assertIn('gate-5719: no `Gate minutes:` line of its own (unfinished)', both.stderr)

    def test_each_log_is_one_row_and_the_totals_are_summed(self):
        # The gate runs the tools' own tests, whose fixtures print receipt
        # lines; the first run of this tool on the forty-second tranche's
        # logs read a fixture's `Gate steps: 2 of 6` and `  failed:` decoys
        # as the gate's. The last receipt is the gate's.
        with tempfile.TemporaryDirectory() as d:
            for name, text, start in (('gate-b4ece7b6.log', SCOPED, 1_000_000), ('gate-e183b2e5.log', WHOLE_RED, 1_001_000),
                                      ('gate-06aa7685.log', NARROW, 1_002_000)):
                f = Path(d) / name
                f.write_text(text)
                os.utime(f, (start + 500, start + 500))
            rows = gates.rows(sorted(Path(d).glob('gate-*.log')))
            self.assertEqual([r['name'] for r in rows], ['gate-06aa7685', 'gate-b4ece7b6', 'gate-e183b2e5'])
            scoped = next(r for r in rows if r['name'] == 'gate-b4ece7b6')
            self.assertEqual(scoped['scope'], 'scoped, widened')
            self.assertEqual(scoped['verdict'], 'green')
            self.assertEqual(scoped['admission_s'], 180.0)
            self.assertEqual(scoped['longest_s'], 57.2)
            self.assertEqual((scoped['load_start'], scoped['load_end'], scoped['cores']), (9.6, 24.0, 16))
            self.assertEqual(scoped['steps'], '6 of 6')
            self.assertEqual(scoped['release_min'], 5.1)
            red = next(r for r in rows if r['name'] == 'gate-e183b2e5')
            self.assertEqual(red['scope'], 'whole')
            self.assertEqual(red['verdict'], 'red: diff::battery::battery_captures_are_complete_and_say_their_lobby')
            self.assertEqual(red['steps'], '5 of 6')
            self.assertIsNone(red['release_min'])
            narrow = next(r for r in rows if r['name'] == 'gate-06aa7685')
            self.assertEqual(narrow['scope'], 'scoped, 12 left')
            totals = gates.totals(rows)
            self.assertEqual(totals['gates'], 3)
            self.assertEqual(totals['whole'], 1)
            self.assertEqual(totals['widened'], 1)
            self.assertEqual(totals['red'], 1)
            self.assertAlmostEqual(totals['admission_s'], 248.6)
            self.assertEqual(totals['longest_s'], 57.2)
            self.assertEqual(totals['past_cores'], 2)
            text = gates.render(rows, totals)
            self.assertIn('gate-b4ece7b6', text)
            self.assertIn('3 gates: 1 whole, 2 scoped (1 widened), 1 red', text)
            self.assertIn('admission 248.6 s summed, longest 57.2 s; 2 ended past the cores', text)

    def test_what_a_whole_gate_held_stands_beside_what_was_kept_since_the_last(self):
        """Reader a's A6 (pass 1256): one record held of a thousand is as green as all of them, and nothing read the number."""
        kept = 'Kept: {} of 1075 units were not run; not: 6 no green record\nKept: 0 units held to their records\n'
        held = ('Kept: would hold to their records 9 of 1352 units, 1 of 2 CPU-seconds; the keeping is on, and all ran\n'
                'Kept: {} units held to their records, what a whole gate says otherwise set aside, and none is another\n')
        whole = WHOLE_RED.replace('Gate steps', '{}Gate steps')
        logs = [('gate-a.log', NARROW.replace('Gate steps', kept.format(700) + 'Gate steps')), ('gate-b.log', whole.format(held.format(690))),
                ('gate-c.log', NARROW.replace('Gate steps', kept.format(893) + 'Gate steps')),
                ('gate-d.log', NARROW.replace('Gate steps', kept.format(12) + 'Gate steps')), ('gate-e.log', NARROW),
                ('gate-f.log', whole.format(held.format(1))), ('gate-g.log', whole.format(''))]
        with tempfile.TemporaryDirectory() as d:
            for at, (name, text) in enumerate(logs):
                (Path(d) / name).write_text(text)
                os.utime(Path(d) / name, (1_000_000 + at * 1000,) * 2)
            rows = gates.rows([Path(d) / name for name, _ in reversed(logs)])
            alone = gates.rows([Path(d) / 'gate-f.log'])
        self.assertEqual([(r['kept'], r['held'], r['kept_since']) for r in reversed(rows)],
                         [(700, None, None), (None, 690, 700), (893, None, None), (12, None, None), (None, None, None), (None, 1, 893), (None, None, 0)])
        text = gates.render(rows, gates.totals(rows)).splitlines()
        self.assertIn('held/kept', text[0])
        column = text[0].index('held/kept')
        self.assertEqual([line[column:column + 9].strip() for line in reversed(text[1:8])], ['-/700', '690/700', '-/893', '-/12', '-', '1/893', '-/0'])
        self.assertEqual(alone[0]['kept_since'], None)

    def test_the_column_is_of_the_units_kept_where_the_gate_says_so(self):
        """Pass 1258's reader b, B12: `1065/1034`, two counts of other sets, beside a client kept and held to nothing."""
        held = ('Kept: 1065 units held to their records, what a whole gate says otherwise set aside, and none is another\n'
                'Kept: of 1035 units kept since the last whole gate 1034 were held to their records; not bin-client, its 896 tests,\n')
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / 'gate-a.log').write_text(WHOLE_RED.replace('Gate steps', held + 'Gate steps'))
            row, = gates.rows([Path(d) / 'gate-a.log'])
        self.assertEqual(gates.held_of_kept(row), '1034/1035')

    def test_a_gate_s_minutes_are_from_its_own_start_line_not_the_file_s_birth(self):
        # `gate_run.sh` opens its log with `>`, which keeps the birth time
        # of a file already there: gate-4159r12b and -r12c (the tranche of
        # 2026-11-16) were names written once the afternoon before, and
        # the table read 443.1 and 481.9 minutes on runs of 43.5 and 33.8.
        # The log now says when it began, and the table believes the log.
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-reused.log'
            f.write_text('gate exit 93\n')
            os.utime(f, (1_000_000, 1_000_000))  # born the afternoon before
            end = 1_000_000 + 26_586
            f.write_text(f'Gate tree: /x at abc\nGate start: {end - 1200} 1970-01-12 00:00:00 +0000\n' + SCOPED)
            os.utime(f, (end, end))
            [row] = gates.rows([f])
            self.assertEqual(row['minutes'], 20.0)
            self.assertEqual(row['started'], datetime.datetime.fromtimestamp(end - 1200).strftime('%H:%M'))

    def test_a_log_without_a_start_line_is_as_long_as_its_steps(self):
        # The logs written before the start line: the steps' own minutes
        # (`Gate minutes:`, the last one — fixtures print decoys) are the
        # run, and its clock step is a column, because the clock's drained
        # lease waited 24.9 of gate-4159r12b's 43.5 minutes and no column
        # showed it.
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-old.log'
            f.write_text('gate exit 93\n')
            os.utime(f, (1_000_000, 1_000_000))
            f.write_text('Gate tree: /x at abc\nGate pid: 5\n'
                         'Gate minutes: offline 0.3, release 5.1\n'
                         'Gate minutes: pins 0.0, offline 2.1, clippy 0.2, fmt 0.0, survey 0.1, guard 1.5, '
                         'merge pins 1.4, release 13.2, clock 25.0\n'
                         'Gate steps: 9 of 9 ran (pins, offline, clippy, fmt, survey, guard, merge pins, release, clock)\n'
                         'gate exit 0\n')
            os.utime(f, (1_026_586, 1_026_586))
            [row] = gates.rows([f])
            self.assertEqual(row['minutes'], 43.5)
            self.assertEqual(row['clock_min'], 25.0)
            self.assertEqual(row['release_min'], 13.2)
            self.assertIn(' 25.0 ', gates.render([row], gates.totals([row])))

    def test_a_log_with_no_receipt_is_a_row_that_says_so(self):
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-dead.log'
            f.write_text('Gate pid: 5\ntest_one ... ok\n')
            [row] = gates.rows([f])
            self.assertEqual(row['verdict'], 'no receipt')
            self.assertIsNone(row['admission_s'])

    def test_a_gate_the_driver_stopped_is_stopped_whatever_its_fixtures_printed(self):
        # gate-4524.log and gate-4525.log, 2026-11-21: the driver stopped two
        # booking gates to book three landings under one, each log ends
        # `gate exit 143`, and the table read both `9 of 9 … green` off the
        # receipts the tools' own fixtures print in the offline step.
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-stopped.log'
            f.write_text(SCOPED.replace('exit 0\n', '') + 'Driver: 18 landings since the last pass\ngate exit 143\n')
            [row] = gates.rows([f])
            self.assertEqual(row['verdict'], 'stopped (exit 143)')
            self.assertIsNone(row['steps'])
            self.assertIsNone(row['release_min'])
            total = gates.totals([row])
            self.assertEqual((total['red'], total['stopped']), (0, 1))
            self.assertIn('1 stopped', gates.render([row], total))
            # A gate that ran to its end and was red exits non-zero too, and stays red.
            g = Path(d) / 'gate-red.log'
            g.write_text(WHOLE_RED + 'gate exit 1\n')
            self.assertTrue(gates.rows([g])[0]['verdict'].startswith('red: '))

    def test_a_gate_run_log_with_no_last_line_is_unfinished_whatever_its_fixtures_printed(self):
        # gate-neon-pass4-1215.log (a server restart killed its runner) and
        # gate-neon-settle-1215.log while it ran, 2026-12-15: neither ends
        # `gate exit N`, and the table read both `9 of 9 … green` off the
        # receipts the tools' own fixtures print in the offline step. One
        # tranche's table carried such a row as a 0.7-minute green gate.
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-killed.log'
            f.write_text('Gate tree: /t at abc\nGate start: 1797385064 2026-12-15 20:37:44 -0500\n'
                         + SCOPED.replace('exit 0\n', '') + 'test diff::one ... ok\n')
            [row] = gates.rows([f])
            self.assertEqual(row['verdict'], 'unfinished')
            self.assertIsNone(row['steps'])
            self.assertIsNone(row['release_min'])
            total = gates.totals([row])
            self.assertEqual((total['red'], total['unfinished']), (0, 1))
            self.assertIn('1 unfinished', gates.render([row], total))
            self.assertEqual(gates.last_green([row]), [])
            # The same log with its last line is the gate it was.
            f.write_text(f.read_text() + 'gate exit 0\n')
            self.assertEqual(gates.rows([f])[0]['verdict'], 'green')

    def test_the_creation_rate_is_a_column_and_a_storm_is_counted(self):
        # The host outage of 2026-12-21: a test binary created 8,000
        # processes a second for days and no gate's row showed a rate. The
        # gate's `Host creations:` line stands above its `Gate steps:`; an
        # offline test's mock line in the block before is never the gate's.
        mock = ('Host creations: 1 over 1 s, 99,999/s (1 processes); counter 1 of 2,147,483,648 (0.0 %); '
                'STORM: past 1,000/s, idle is 17 to 60/s\n'
                'Gate steps: 1 of 1 ran (release)\n')
        storm = ('Host creations: 12,300,000 over 1,500 s, 8,200/s (11,000,000 processes); '
                 'counter 2,118,500,000 of 2,147,483,648 (98.7 %); STORM: past 1,000/s, idle is 17 to 60/s; '
                 'RESTART: past 75% of the bound, and only a reboot resets it\n')
        quiet = ('Host creations: 52,000 over 1,300 s, 40/s (26,000 processes); '
                 'counter 3,207,758 of 2,147,483,648 (0.1 %)\n')
        with tempfile.TemporaryDirectory() as d:
            rows = []
            for name, second in (('gate-storm.log', mock + storm), ('gate-quiet.log', quiet),
                                 ('gate-na.log', 'Host creations: n/a (the counter could not be read at end)\n'),
                                 ('gate-borrow.log', mock)):
                path = Path(d) / name
                path.write_text(GREEN.format(sha='a' * 40, begun=100, second=second, end='gate exit 0\n'))
                rows.append(gates.row(path))
            storm_row, quiet_row, na_row, borrow_row = rows
            self.assertEqual((storm_row['creations_rate'], storm_row['creations_counter']), (8200, 2_118_500_000))
            self.assertEqual(quiet_row['creations_rate'], 40)
            self.assertIsNone(na_row['creations_rate'])
            self.assertIsNone(borrow_row['creations_rate'])
            text = gates.render(rows, gates.totals(rows))
            head, storm_line = text.splitlines()[0], text.splitlines()[1]
            self.assertIn('cr/s', head)
            self.assertIn('8,200', storm_line)
            self.assertEqual(gates.totals(rows)['storms'], 1)
            self.assertIn('1 past 1,000 creations/s', text)

    def test_a_red_with_many_failures_names_three_and_counts_the_rest(self):
        # gate-4435.log, 2026-11-19: 282 widenings red on one merge, and
        # the table printed every name on one row of 30 kB (the pass of
        # 2026-11-20). The row names three; `failed` keeps them all.
        names = [f'diff::second::tests::run{n}_s_word_frame_is_widened_whole' for n in range(282)]
        text = WHOLE_RED.replace(
            '  failed: diff::battery::battery_captures_are_complete_and_say_their_lobby\n',
            ''.join(f'  failed: {n}\n' for n in names))
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'gate-wide.log'
            f.write_text(text)
            [row] = gates.rows([f])
            self.assertEqual(row['verdict'], 'red: ' + ', '.join(names[:3]) + ' and 279 more')
            self.assertEqual(len(row['failed']), 282)
            self.assertEqual(gates.totals([row])['red'], 1)


WHOLE = 'Booking gate whole: every test and every held-out game, cold and dense\n'
GREEN = ('Gate tree: /x/.claude/worktrees/gate at {sha}\nGate start: {begun} 2026-12-01 00:00:00 -0500\n'
         'Gate pid: 1 — kill this gate by its pid\n{second}'
         'test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s\n'
         'Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)\n'
         'Admission wait: 4.0 s over 975 leases, longest 0.0 s\n'
         'Host load: 5.5 at start, 8.2 at end, on 16 cores\n{end}')


class TheLastGreenGate(unittest.TestCase):
    """The pass of 2026-12-01 (DECISIONS 168 §5): a booking gate's scope
    is the commit the last green gate ran on. Seventeen of the tranche's
    seventeen booking gates were scoped to the pass's own commit, a whole
    tranche back, and every one widened to every timed test."""

    def logs(self, d):
        a, b, c, e, f = ('a' * 40, 'b' * 40, 'c' * 40, 'e' * 40, 'f' * 40)
        scoped = 'Booking gate scoped to 0000000: 12 timed tests left to the next whole gate\n'
        (Path(d) / 'gate-old-whole.log').write_text(GREEN.format(sha=a, begun=100, second=WHOLE, end='gate exit 0\n'))
        (Path(d) / 'gate-scoped.log').write_text(GREEN.format(sha=b, begun=200, second=scoped, end='gate exit 0\n'))
        (Path(d) / 'gate-red.log').write_text(
            f'Gate tree: /x at {c}\nGate start: 300 x\n' + WHOLE_RED + 'gate exit 1\n')
        (Path(d) / 'gate-lane.log').write_text(
            GREEN.format(sha=e, begun=400, second='Lane suite: every test\n', end='gate exit 0\n'))
        # A gate still running: its fixtures' receipts and no last line.
        (Path(d) / 'gate-running.log').write_text(GREEN.format(sha=f, begun=500, second=scoped, end=''))
        return a, b

    def test_the_last_green_gate_is_the_newest_green_booking_or_whole_gate(self):
        with tempfile.TemporaryDirectory() as d:
            a, b = self.logs(d)
            table = gates.rows(sorted(Path(d).glob('gate-*.log')))
            # Newest first; the red, the lane's and the running gate are none.
            self.assertEqual(gates.last_green(table), [b, a])

    def git(self, repo, *args):
        import subprocess
        return subprocess.run(['git', '-C', str(repo), '-c', 'user.name=t', '-c', 'user.email=t@t', *args],
                              capture_output=True, text=True, check=True).stdout.strip()

    def run_gate(self, repo, logs, *args):
        import subprocess
        env = dict(os.environ, GATE_RUN_PRINT_FLAGS='1')
        log = Path(logs) / 'gate-now.log'
        out = subprocess.run(['zsh', str(ROOT / 'tools' / 'gate_run.sh'), 'HEAD', str(log), *args],
                             cwd=repo, capture_output=True, text=True, env=env)
        return out.returncode, out.stdout.strip(), (log.read_text() if log.exists() else '')

    def test_a_lane_s_gate_is_refused_before_the_gate_tree_s_lock(self):
        # 2026-12-22: a lane's gate run through here held the lock, and
        # gate-5536 waited behind it. The refusal precedes the lock, so it
        # is asked without `GATE_RUN_PRINT_FLAGS`, which skips it too; the
        # repository is no checkout of ours, so nothing past it could run.
        import subprocess
        with tempfile.TemporaryDirectory() as d:
            tools = Path(d) / 'tools'
            tools.mkdir()
            (tools / 'gate_run.sh').write_text((ROOT / 'tools' / 'gate_run.sh').read_text())
            self.git(d, 'init', '-q')
            self.git(d, 'commit', '-q', '--allow-empty', '-m', 'c')
            log = Path(d) / 'gate-lane.log'
            env = {k: v for k, v in os.environ.items() if not k.startswith('GATE_RUN')}
            out = subprocess.run(['zsh', str(tools / 'gate_run.sh'), 'HEAD', str(log), '--lane', '--tests', 'ai::'],
                                 cwd=d, capture_output=True, text=True, env=env)
            self.assertEqual(out.returncode, 90, out.stderr)
            self.assertFalse((Path(d) / '.git' / 'gate-run.lock').exists())
            for said in (out.stdout, log.read_text()):
                self.assertIn('gate exit 90', said)
                self.assertIn('python3 tools/release_gate.py <install> --test-threads 4 --lane --tests <filters>', said)

    def wait(self, log, tools=ROOT / 'tools', grace='0', timeout=60):
        import subprocess
        out = subprocess.run(['zsh', str(tools / 'gate_wait.sh'), str(log), '0.1'], capture_output=True, text=True,
                             env=dict(os.environ, GATE_WAIT_GRACE=grace), timeout=timeout)
        return out.returncode, out.stdout + out.stderr

    def test_the_wait_exits_with_the_gate_s_own_exit_off_the_log_s_last_line(self):
        # 2026-12-23: a wrapper that ended `; echo "runner exit $?"` read
        # exit 0 on a red gate.
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'gate-x.log'
            for text, code in (('Gate steps: 9 of 9 ran\ngate exit 0\n', 0), ('gate exit 101\n', 101),
                               ('gate exit 91 (--scope last: no green gate)\n', 91),
                               ('Gate steps: 9 of 9 ran\n', 3), ('', 3),
                               # A line some step printed, in a gate that then died.
                               ('gate exit 0\nGate pid: 5\n', 3)):
                with self.subTest(text=text):
                    log.write_text(text)
                    self.assertEqual(self.wait(log)[0], code)
            log.unlink()
            self.assertEqual(self.wait(log)[0], 3)
            self.assertEqual(self.wait('')[0], 64)

    def test_a_record_whose_process_is_gone_or_another_s_holds_no_wait(self):
        import subprocess
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / 'gate-x.log'
            log.write_text('Gate steps: 9 of 9 ran\n')
            other = subprocess.Popen(['sleep', '60'])
            try:
                (Path(d) / 'gate-x.log.pid').write_text(f'{other.pid}\n')
                self.assertEqual(self.wait(log)[0], 3)
            finally:
                other.kill()
                other.wait()
            self.assertEqual(self.wait(log)[0], 3)

    def test_a_gate_that_never_ran_says_its_last_line_too(self):
        import subprocess
        with tempfile.TemporaryDirectory() as d:
            self.git(d, 'init', '-q')
            self.git(d, 'commit', '-q', '--allow-empty', '-m', 'c')
            (Path(d) / 'tools').mkdir()
            script = Path(d) / 'tools' / 'gate_run.sh'
            script.write_text((ROOT / 'tools' / 'gate_run.sh').read_text())
            env = {k: v for k, v in os.environ.items() if not k.startswith('GATE_RUN')}
            for sha, flags, code in (('nosuch', (), 96), ('HEAD', ('--scope', 'last'), 91), ('HEAD', ('--lane',), 90)):
                log = Path(d) / f'gate-{code}.log'
                out = subprocess.run(['zsh', str(script), sha, log.name, *flags], cwd=d, capture_output=True, text=True,
                                     env=env)
                self.assertEqual(out.returncode, code, out.stderr)
                self.assertRegex(out.stdout, rf'\Agate exit {code} \(.*\)\n\Z')
                self.assertEqual(out.stdout, log.read_text().splitlines()[-1] + '\n')
                self.assertFalse(Path(f'{log}.pid').exists())

    def test_the_wait_holds_to_the_end_of_a_queued_gate_past_its_last_step(self):
        # The log's `gate exit` comes minutes after `release_gate.py`'s last
        # step, and a queued gate has not opened its log at all.
        import signal
        import subprocess
        import threading
        import time
        with tempfile.TemporaryDirectory() as d:
            d = Path(d).resolve()
            tools = d / 'tools'
            tools.mkdir()
            for name in ('gate_run.sh', 'gate_wait.sh'):
                (tools / name).write_text((ROOT / 'tools' / name).read_text())
            (tools / 'handover.py').write_text('')
            (tools / 'disk.py').write_text('import sys, time\ntime.sleep(1 if "--gc" in sys.argv else 0)\n')
            (tools / 'release_gate.py').write_text('import os, sys\nprint("Gate steps: 9 of 9 ran")\n'
                                                   'os.environ["FAKE_EXIT"] == "0" and print("Kept list: ' + str(d / 'kept.tsv') + '")\n'
                                                   'sys.exit(int(os.environ["FAKE_EXIT"]))\n')
            self.git(d, 'init', '-q')
            self.git(d, 'add', '-A')
            self.git(d, 'commit', '-q', '-m', 'c')
            self.git(d, 'worktree', 'add', '-q', '--detach', str(d / '.claude/worktrees/gate'))
            env = {k: v for k, v in os.environ.items() if not k.startswith('GATE_RUN')}
            (d / 'kept.tsv').write_text('lib-sim\tone\n')
            # A gate refused writes the log anew and leaves no older gate's list beside it (reader b's B13, pass 1258).
            (d / 'gate-no.log.kept').write_text('of an older gate of that name\n')
            self.assertEqual(subprocess.run(['zsh', str(tools / 'gate_run.sh'), 'nonesuch', 'gate-no.log'], cwd=d, env=env, stdout=subprocess.PIPE).returncode, 96)
            self.assertFalse((d / 'gate-no.log.kept').exists())
            for code in (0, 7):
                with self.subTest(code=code):
                    log = d / f'gate-{code}.log'
                    Path(f'{log}.kept').write_text('of an older gate of that name\n')
                    record = Path(f'{log}.pid')
                    # The gate before this one holds the gate tree's lock.
                    # It holds it till told, so a slow host's second is no red (gate-5781.log, 2026-12-30).
                    holder = subprocess.Popen(['/usr/bin/lockf', '-k', str(d / '.git/gate-run.lock'), 'sh', '-c', 'echo held; read _'],
                                              stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
                    self.addCleanup(holder.kill)
                    let_go = threading.Timer(1, lambda: holder.communicate('go\n'))
                    gate = None
                    try:
                        self.assertEqual(holder.stdout.readline(), 'held\n')
                        begun = time.monotonic()
                        gate = subprocess.Popen(['zsh', str(tools / 'gate_run.sh'), 'HEAD', log.name], cwd=d,
                                                env=dict(env, FAKE_EXIT=str(code)), stdout=subprocess.PIPE, text=True, start_new_session=True)
                        while not record.exists() and time.monotonic() - begun < 30:
                            time.sleep(0.02)
                        self.assertTrue(record.exists(), 'a queued gate has recorded its pid')
                        self.assertFalse(log.exists(), 'and has not opened its log')
                        let_go.start()  # Under the wait below.
                        waited, said = self.wait(log, tools)
                        self.assertEqual(waited, code, said + (log.read_text() if log.exists() else ''))
                        self.assertEqual(log.read_text().splitlines()[-1], f'gate exit {code}')
                        # The tests it kept stand beside its log (item 5791): the report directory goes in a day.
                        beside = Path(f'{log}.kept')
                        self.assertEqual(beside.read_text() if beside.exists() else None, None if code else 'lib-sim\tone\n')
                        # And the gate says it itself: no caller needs a `tail` whose exit hides this one's.
                        self.assertEqual(gate.communicate()[0], f'gate exit {code}\n')
                        self.assertEqual(gate.returncode, code)
                        self.assertFalse(record.exists(), 'the record goes with the gate')
                        holder.wait()
                    finally:
                        # `subTest` goes on past a red: with this holder still on the lock the second case's waited
                        # behind it for ever, and the red's words were never printed (the pass of 2026-12-30, fifty-sixth).
                        if gate and gate.poll() is None:
                            os.killpg(gate.pid, signal.SIGKILL)  # Before the lock is free, or it would run.
                            gate.communicate()
                        let_go.cancel()
                        if let_go.is_alive():
                            let_go.join()
                        if holder.poll() is None:
                            holder.communicate('go\n')

    def test_scope_last_is_the_last_green_gate_s_commit_and_a_stranger_is_refused(self):
        with tempfile.TemporaryDirectory() as repo, tempfile.TemporaryDirectory() as logs:
            self.git(repo, 'init', '-q')
            shas = []
            for n in range(3):
                self.git(repo, 'commit', '-q', '--allow-empty', '-m', f'c{n}')
                shas.append(self.git(repo, 'rev-parse', 'HEAD'))
            first, second, tip = shas
            self.git(repo, 'checkout', '-q', '--orphan', 'other')
            self.git(repo, 'commit', '-q', '--allow-empty', '-m', 'stranger')
            stranger = self.git(repo, 'rev-parse', 'HEAD')
            self.git(repo, 'checkout', '-q', '--detach', tip)
            scoped = 'Booking gate scoped to 0000000: 12 timed tests left to the next whole gate\n'
            # No green gate beside the log: refused, and the log says so.
            code, _, text = self.run_gate(repo, logs, '--scope', 'last')
            self.assertEqual(code, 91)
            self.assertIn('gate exit 91 (--scope last: no green gate', text)
            # The whole gate on `first`, a later scoped one on `second`, and
            # the newest of all on a commit that is no ancestor of the tip.
            (Path(logs) / 'gate-1.log').write_text(GREEN.format(sha=first, begun=100, second=WHOLE, end='gate exit 0\n'))
            (Path(logs) / 'gate-2.log').write_text(
                GREEN.format(sha=second, begun=200, second=scoped, end='gate exit 0\n'))
            (Path(logs) / 'gate-3.log').write_text(
                GREEN.format(sha=stranger, begun=300, second=WHOLE, end='gate exit 0\n'))
            code, flags, _ = self.run_gate(repo, logs, '--scope', 'last', '--test-threads', '8')
            self.assertEqual((code, flags), (0, f'--scope {second} --test-threads 8 --tier 1'))
            # A booking gate is tier 1 unless it says otherwise (DECISIONS 189
            # §2), and a whole gate is never given a tier.
            code, flags, _ = self.run_gate(repo, logs, '--scope', 'last', '--tier', '2')
            self.assertEqual((code, flags), (0, f'--scope {second} --tier 2'))
            code, flags, _ = self.run_gate(repo, logs, '--require-fixtures')
            self.assertEqual((code, flags), (0, '--require-fixtures'))
            # A green gate on the tip itself is not its own base.
            (Path(logs) / 'gate-4.log').write_text(GREEN.format(sha=tip, begun=400, second=WHOLE, end='gate exit 0\n'))
            self.assertEqual(self.run_gate(repo, logs, '--scope', 'last')[1], f'--scope {second} --tier 1')
            # A named base passes through as its commit; a stranger and a
            # name that is no commit are refused before any gate runs.
            self.assertEqual(self.run_gate(repo, logs, '--scope', first[:9])[1], f'--scope {first} --tier 1')
            for bad in (stranger, 'nosuchref'):
                code, _, text = self.run_gate(repo, logs, '--scope', bad)
                self.assertEqual(code, 91, bad)
                self.assertIn(f'gate exit 91 (--scope {bad} is no ancestor of {tip})', text)
            # The whole gate takes no scope and passes through untouched.
            self.assertEqual(self.run_gate(repo, logs)[:2], (0, ''))


class Ungated(unittest.TestCase):
    """The pass of 2026-12-20, second: after `gate-book-5432` (05:28) four
    booking gates in a row were red (two on the offline step's timing under
    a loaded host, one on a row a merge moved, one on the clock), and eleven
    more bookings went on top; from 07:01 no gate ran until the drain's.
    Thirteen landings stood on the drain's whole gate alone. The chain asks
    before a merge how many bookings stand past the last green gate."""

    LOG = ("aaa5 Book 5441: F05\n"
           "aaa4 Merge worktree-att-5441 (6 commits)\n"
           "aaa3 Book 5442: Y and E\n"
           "aaa2 The queue: run2822 reserved\n"
           "aaa1 Book 5440 and 5439: two\n")

    def git(self, ancestors, log=LOG):
        def run(argv, **kw):
            class Done:
                returncode, stdout = 0, ''
            done = Done()
            if argv[1:3] == ['merge-base', '--is-ancestor']:
                done.returncode = 0 if argv[3] in ancestors else 1
            elif argv[1] == 'log':
                self.assertIn('--first-parent', argv)
                self.assertEqual(argv[-1], f'{sorted(ancestors)[0]}..HEAD')
                done.stdout = log
            return done
        return run

    def test_the_bookings_past_the_newest_green_ancestor_are_counted(self):
        # The newest green gate ran on a commit off HEAD's line (a lane's tree): the next is taken.
        base, standing = gates.ungated(['off', 'base'], run=self.git({'base'}))
        self.assertEqual(base, 'base')
        self.assertEqual(standing, ['aaa5 Book 5441: F05', 'aaa3 Book 5442: Y and E', 'aaa1 Book 5440 and 5439: two'])

    def test_no_green_gate_on_head_s_line_is_said(self):
        self.assertEqual(gates.ungated(['off'], run=self.git(set())), (None, []))
        self.assertEqual(gates.ungated([], run=self.git(set())), (None, []))

    def test_the_line_and_the_exit(self):
        for standing, code in ((0, 0), (gates.UNGATED_BOUND - 1, 0), (gates.UNGATED_BOUND, 1)):
            with self.subTest(standing=standing):
                names = [f'a{i} Book {i}: x' for i in range(standing)]
                line, exit_code = gates.ungated_line('base', names)
                self.assertEqual(exit_code, code)
                self.assertIn(f'{standing} booking(s) stand past the last green gate', line)
                self.assertEqual('gate before another merge' in line, bool(code))
        line, exit_code = gates.ungated_line(None, [])
        self.assertEqual(exit_code, 1)
        self.assertIn('no green gate', line)


class UngatedUnderARunningGate(unittest.TestCase):
    """The pass of 2026-12-28: five landings stood unmerged behind one gate
    of 16 to 58 minutes, because the two bookings it was reading filled the
    bound of two. A running gate's commit is what the count starts at; a
    gate that ended red, was stopped or died with no verdict is worth
    nothing, and the count goes back to the last green one. Through the
    command itself, on a repository of its own."""

    def setUp(self):
        import subprocess
        self.subprocess = subprocess
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.repo = Path(self.dir.name) / 'repo'
        self.logs = Path(self.dir.name) / 'gates'
        self.repo.mkdir()
        self.logs.mkdir()
        self.git('init', '-q')
        self.shas = [self.commit(s) for s in ('Base', 'Book 1: a', 'Book 2: b', 'Book 3: c')]
        self.log('gate-green', self.shas[0], 100, 'gate exit 0\n')

    def git(self, *args):
        return self.subprocess.run(['git', '-C', str(self.repo), '-c', 'user.name=t', '-c', 'user.email=t@t', *args],
                                   capture_output=True, text=True, check=True).stdout.strip()

    def commit(self, subject):
        self.git('commit', '-q', '--allow-empty', '-m', subject)
        return self.git('rev-parse', 'HEAD')

    def log(self, name, sha, begun, end, pid=None):
        (self.logs / f'{name}.log').write_text(GREEN.format(sha=sha, begun=begun, second=WHOLE, end=end))
        if pid is not None:
            (self.logs / f'{name}.log.pid').write_text(f'{pid}\n')

    def process(self, *argv):
        child = self.subprocess.Popen(argv)
        self.addCleanup(child.wait)
        self.addCleanup(child.kill)
        return child.pid

    def gate_process(self):
        # What `<log>.pid` names while a gate runs: a shell on `gate_run.sh`.
        script = Path(self.dir.name) / 'gate_run.sh'
        script.write_text('while :; do sleep 0.2; done\n')
        return self.process('/bin/zsh', str(script))

    def ask(self):
        out = self.subprocess.run([sys.executable, str(ROOT / 'tools' / 'gates.py'), str(self.logs), '--ungated'],
                                  cwd=self.repo, capture_output=True, text=True)
        self.assertEqual(out.stderr, '')
        return out.stdout, out.returncode

    def test_the_count_is_past_the_running_gate_s_commit(self):
        self.log('gate-now', self.shas[2], 200, '', pid=self.gate_process())
        line, code = self.ask()
        self.assertEqual(code, 0, line)
        self.assertIn(f"1 booking(s) stand past {self.shas[2][:9]}, the commit a running gate is reading (gate-now.log)",
                      line)
        self.assertIn('Book 3', line)
        self.assertNotIn('Book 2', line)
        # And the bound holds past it.
        self.commit('Book 4: d')
        line, code = self.ask()
        self.assertEqual(code, 1, line)
        self.assertIn('2 booking(s)', line)
        self.assertIn('gate-now.log', line)

    def test_a_running_gate_off_heads_line_or_behind_the_green_one_moves_nothing(self):
        self.git('checkout', '-q', '--orphan', 'other')
        stranger = self.commit('stranger')
        self.git('checkout', '-q', '--detach', self.shas[3])
        pid = self.gate_process()
        self.log('gate-now', stranger, 200, '', pid=pid)
        self.assertEqual(self.ask()[1], 1)
        self.assertIn('3 booking(s) stand past the last green gate', self.ask()[0])
        self.assertNotIn('no verdict', self.ask()[0])  # it runs; it only reads another line
        self.log('gate-green', self.shas[2], 100, 'gate exit 0\n')
        self.log('gate-now', self.shas[1], 200, '', pid=pid)
        line, code = self.ask()
        self.assertEqual(code, 0)
        self.assertIn(f"1 booking(s) stand past the last green gate's commit {self.shas[2][:9]}", line)

    def test_a_gate_that_ended_other_than_green_counts_from_the_last_green_one(self):
        for end, said in (('gate exit 1\n', 'was red'), ('gate exit 143\n', 'was stopped (exit 143)'),
                          ('', 'ended with no verdict')):
            with self.subTest(end=end):
                self.log('gate-now', self.shas[2], 200, end)
                line, code = self.ask()
                self.assertEqual(code, 1)
                self.assertIn(f"3 booking(s) stand past the last green gate's commit {self.shas[0][:9]}", line)
                self.assertIn('the newest gate, gate-now.log', line)
                self.assertIn(said, line)

    def test_a_gate_running_past_one_that_ended_other_than_green_lets_nothing_on(self):
        # A red is answered by a green: else each red-then-gate turn lets two
        # more bookings on, as the tranche of 2026-12-20 went eleven deep.
        self.log('gate-now', self.shas[2], 300, '', pid=self.gate_process())
        for end, said in (('gate exit 1\n', 'was red'), ('gate exit 143\n', 'was stopped (exit 143)'),
                          ('', 'ended with no verdict')):
            with self.subTest(end=end):
                self.log('gate-red', self.shas[1], 200, end)
                line, code = self.ask()
                self.assertEqual(code, 1, line)
                self.assertIn(f"3 booking(s) stand past the last green gate's commit {self.shas[0][:9]}", line)
                self.assertIn(f'a gate is running on {self.shas[2][:9]} (gate-now.log), but the last finished gate '
                              f'(gate-red.log) {said}: counted from the last green', line)
        # A gate that ends green answers it, and the running one is credited again.
        self.log('gate-mend', self.shas[1], 250, 'gate exit 0\n')
        line, code = self.ask()
        self.assertEqual(code, 0, line)
        self.assertIn('1 booking(s) stand past ' + self.shas[2][:9], line)

    def test_a_running_gate_with_no_green_one_before_it_is_not_credited(self):
        (self.logs / 'gate-green.log').unlink()
        self.log('gate-now', self.shas[2], 200, '', pid=self.gate_process())
        line, code = self.ask()
        self.assertEqual(code, 1, line)
        self.assertIn('no green gate', line)

    def test_a_dead_gate_s_record_a_strangers_and_a_queued_one_s_are_no_running_gate(self):
        # `gate-5684.log.pid` stands beside its log since 2026-12-27, its gate killed.
        dead = self.subprocess.Popen(['true'])
        dead.wait()
        lock = Path(self.dir.name) / 'gate-run.lock'
        self.process('/usr/bin/lockf', '-k', str(lock), 'sleep', '60')
        # A gate queued on the lock has not begun: the log of its name is an older one's.
        queued = self.process('/usr/bin/lockf', '-k', str(lock), '/bin/zsh', 'gate_run.sh')
        for name, pid in (('dead', dead.pid), ('stranger', self.process('sleep', '60')), ('queued', queued),
                          ('empty', '')):
            with self.subTest(name):
                self.log('gate-now', self.shas[2], 200, '', pid=pid)
                line, code = self.ask()
                self.assertEqual(code, 1, line)
                self.assertIn('3 booking(s) stand past the last green gate', line)
                self.assertIn('gate-now.log, ended with no verdict', line)


if __name__ == '__main__':
    unittest.main()
