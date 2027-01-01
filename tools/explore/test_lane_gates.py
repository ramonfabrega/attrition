"""`tools/lane_gates.py`: a lane's gates paired from its transcript (item 5343).

The fixture is one lane's shape: a gate launched, a red read before the
release step, a grep of the gate's test file whose all-zero `Gate minutes:`
fixtures are not a gate, a second launch and its full read.
"""
import os
import sys
import tempfile
import unittest
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import lane_gates  # noqa: E402


def launch(ts, command='python3 tools/release_gate.py ~/game --lane --item 1 --tests x > g.log 2>&1'):
    return {'type': 'assistant', 'timestamp': ts,
            'message': {'content': [{'type': 'tool_use', 'input': {'command': command}}]}}


def result(ts, text):
    return {'type': 'user', 'timestamp': ts,
            'message': {'content': [{'type': 'tool_result', 'content': text}]}}


STOPPED = ('Gate minutes: pins 0.1, offline 0.8, clippy 0.5; not reached: fmt, survey, guard, release\n'
           'Gate steps: 3 of 7 ran (pins, offline, clippy); not reached: fmt, survey, guard, release\n')
FIXTURE = 'Gate minutes: pins 0.0, offline 0.0, clippy 0.0, fmt 0.0, survey 0.0, guard 0.0, release 0.0\n'
FULL = ("Lane verdict: red only on the commander's lines (2): a, b\n"
        'Gate minutes: pins 0.0, offline 0.7, clippy 2.1, fmt 0.1, survey 0.2, guard 2.7, release 8.5\n'
        'Gate steps: 7 of 7 ran (pins, offline, clippy, fmt, survey, guard, release)\n'
        'Admission wait: 216.5 s over 271 leases, longest 112.6 s\n')


class Pairing(unittest.TestCase):
    def records(self):
        return [
            launch('2026-12-17T20:00:00Z'),
            result('2026-12-17T20:00:01Z', 'Gate pid: 1'),
            result('2026-12-17T20:02:00Z', STOPPED),
            launch('2026-12-17T20:03:00Z', "grep -n 'Gate minutes' tools/release_gate.py"),
            result('2026-12-17T20:03:01Z', FIXTURE),
            launch('2026-12-17T20:05:00Z'),
            result('2026-12-17T20:05:30Z', FIXTURE),
            result('2026-12-17T20:20:00Z', FULL),
        ]

    def test_each_launch_takes_the_first_real_minutes_after_it(self):
        runs = lane_gates.runs_of(self.records())
        self.assertEqual(len(runs), 2)
        self.assertEqual([r['wall'] for r in runs], [2.0, 15.0])
        self.assertEqual([r['full'] for r in runs], [False, True])
        self.assertEqual(runs[1]['steps']['release'], 8.5)
        self.assertEqual(runs[1]['admission_s'], 216.5)
        self.assertEqual(runs[1]['verdict'], "red only on the commander's lines")

    def test_a_read_of_the_log_is_not_a_launch(self):
        self.assertFalse(lane_gates.is_launch("tail -5 x.log; grep 'Lane verdict' gate.log # tools/release_gate.py --lane"))
        self.assertTrue(lane_gates.is_launch('python3 tools/release_gate.py ~/g --lane --whole > /tmp/g.log'))

    def test_the_landing_line_splits_the_final_gate_from_the_ones_before(self):
        runs = lane_gates.runs_of(self.records())
        for n, r in enumerate(runs, 1):
            r.update(item=1, n=n, beside=0.0)
        line = lane_gates.landing_line(runs, 1)
        self.assertIn('17.0 minutes a landing (the final gate 15.0, the gates before it 2.0)', line)
        self.assertIn('by step release 8.5, guard 2.7, clippy 2.6', line)
        self.assertIn('a full gate 15.0 over 1 beside under 1.5 others', line)

    def test_beside_counts_the_other_gates_open_over_the_wall(self):
        run = {'id': 'me', 'start': '2026-12-17T20:00:00Z', 'end': '2026-12-17T20:10:00Z'}
        t0 = lane_gates.ts(run['start'])
        others = [('me', t0, t0 + 600), ('a', t0, t0 + 600), ('b', t0 + 300, t0 + 900)]
        self.assertEqual(lane_gates.beside(run, others), 1.5)


class GrepAndKept(unittest.TestCase):
    """Item 5348: item 5346 read its final gate with `grep -n`, so every line
    came back as `3196:Gate minutes: …` and the run went uncounted; and a
    lane gate's kept log (`gates/item-N/`, item 5344) was never read, so the
    release slot's wait had no column. Red first: neither was read."""

    GREPPED = ('3195:Lane verdict: green, nothing red\n'
               '3196:Gate minutes: pins 0.1, offline 1.4, clippy 0.5, fmt 0.1, survey 0.2, guard 4.8, release 14.3\n'
               '3197:Gate steps: 7 of 7 ran (pins, offline, clippy, fmt, survey, guard, release)\n'
               'gate3.log:3198:Admission wait: 12.5 s over 30 leases, longest 3.0 s\n')

    def test_a_grep_n_read_is_a_read(self):
        runs = lane_gates.runs_of([launch('2026-12-18T07:30:00Z'), result('2026-12-18T07:53:00Z', self.GREPPED)])
        self.assertEqual(runs[0]['wall'], 23.0)
        self.assertEqual(runs[0]['steps']['release'], 14.3)
        self.assertEqual(runs[0]['admission_s'], 12.5)
        self.assertEqual(runs[0]['verdict'], 'green, nothing red')

    def test_a_mock_gate_s_line_is_not_a_read(self):
        mock = '[mock gate] Gate minutes: pins 0.2, offline 0.1, release 0.3\n'
        runs = lane_gates.runs_of([launch('2026-12-18T07:30:00Z'), result('2026-12-18T07:31:00Z', mock)])
        self.assertIsNone(runs[0]['wall'])

    def kept(self, tmp, stamp, text, mtime):
        f = Path(tmp) / f'gate-{stamp}-123.log'
        f.write_text(text)
        os.utime(f, (mtime, mtime))
        start = datetime.strptime(stamp, '%Y%m%dT%H%M%S').astimezone().timestamp()
        return f, start

    def test_a_kept_log_fills_an_unread_run_and_carries_its_slot_wait(self):
        with tempfile.TemporaryDirectory() as tmp:
            text = 'Lane release: waited 95 s for slot 2 of 2\n' + FULL
            f, start = self.kept(tmp, '20261218T030047', text, 0)
            os_end = start + 20 * 60
            os.utime(f, (os_end, os_end))
            launched = datetime.fromtimestamp(start - 0.6, timezone.utc).isoformat()
            runs = lane_gates.runs_of([launch(launched), result(launched, 'Gate pid: 1')])
            merged = lane_gates.merge_kept(runs, lane_gates.kept_runs(Path(tmp)))
        self.assertEqual(len(merged), 1)
        self.assertEqual(merged[0]['wall'], 20.0)
        self.assertEqual(merged[0]['slot_s'], 95.0)
        self.assertEqual(merged[0]['steps']['release'], 8.5)

    def test_a_release_step_stopped_for_another_s_red_is_no_full_gate(self):
        """Reader d's D4 (pass 1256): it has its minutes since item 5788, and entered "a full gate's wall"."""
        minutes = 'Gate minutes: pins 0.1, offline 0.4, release 0.2{}; wall 0.6, with offline beside the rest; not reached: clock\n'
        with tempfile.TemporaryDirectory() as d:
            for at, text in (('20261126T060000-1', minutes.format('')),
                             ('20261126T070000-2', 'Step stopped: release\n' + minutes.format('')),
                             ('20261126T080000-3', 'Step stopped: release; what it had said is /a/release-tests.log\n' + minutes.format('')),
                             ('20261126T090000-4', 'Step stopped: debug\n' + minutes.format('')),
                             ('20261126T100000-5', 'Step not begun: release\n' + minutes.format('')),
                             ('20261126T110000-6', 'Step not begun: debug\n' + minutes.format(''))):
                (Path(d) / f'gate-{at}.log').write_text(text)
            runs = lane_gates.kept_runs(Path(d))
        self.assertEqual([r['full'] for r in runs], [True, False, False, True, False, True])
        self.assertEqual([r['steps']['release'] for r in runs], [0.2] * 6)
        # A lane that read the minutes' line alone has the kept log's word for it.
        read = [dict(r, full=True, kept=None, end='2026-11-26T12:00:00+00:00', wall=1.0) for r in runs]
        self.assertEqual([r['full'] for r in lane_gates.merge_kept(read, runs)], [True, False, False, True, False, True])

    def test_a_kept_log_no_launch_names_is_its_own_run(self):
        with tempfile.TemporaryDirectory() as tmp:
            f, start = self.kept(tmp, '20261218T030047', 'Lane release: slot 1 of 2, taken at once\n' + FULL, 0)
            os.utime(f, (start + 600, start + 600))
            merged = lane_gates.merge_kept([], lane_gates.kept_runs(Path(tmp)))
        self.assertEqual([(r['wall'], r['slot_s'], r['full']) for r in merged], [(10.0, 0.0, True)])
        self.assertTrue(merged[0]['start'].endswith('+00:00'))


if __name__ == '__main__':
    unittest.main()
