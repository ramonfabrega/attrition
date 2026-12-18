"""`tools/lane_gates.py`: a lane's gates paired from its transcript (item 5343).

The fixture is one lane's shape: a gate launched, a red read before the
release step, a grep of the gate's test file whose all-zero `Gate minutes:`
fixtures are not a gate, a second launch and its full read.
"""
import sys
import unittest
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


if __name__ == '__main__':
    unittest.main()
