#!/usr/bin/env python3
"""Tests for packet_leaves.py (item 4885): `python3 tools/test_packet_leaves.py`."""
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import packet_leaves as pl  # noqa: E402

TABLE = '''
const PINNED: &[Pinned] = &[
    (
        "runA",
        5,
        [(1, 1, 0), (2, 2, 1), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0),
         (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (9, 3, 4)],
    ),
    ("runB", 7, [(1, 1, 1), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0),
                 (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0), (0, 0, 0)]),
];
'''

Z = ', '.join(['(0, 0, 0)'] * 9)
LOG = '\n'.join([
    'PIN\t("runA", 5, [(1, 1, 0), (2, 2, 1), ' + Z + ', (9, 3, 4)]),',
    'FIRST\trunA\t5\tbuilds\t2000\tmyhits..launch_frames\t12\t000007d0\tffffffff\t1',
    'FIELDS\trunA\t5\tbuilds\tmyhits..launch_frames=1',
    'FIRST\trunA\t5\tworld\t-1\tstart_x.num\t0\t00000000\t00000003\t4',
    'FIELDS\trunA\t5\tworld\tcell=3 start_x.num=1',
    'PIN\t("runB", 7, [(1, 1, 1), (0, 0, 0), ' + Z + ', (0, 0, 0)]),',
    'FIRST\trunB\t7\tunits\t0\tmyhits..launch_frames\t12\t00000000\tffffffff\t1',
    'FIELDS\trunB\t7\tunits\tmyhits..launch_frames=1',
    'PIN\t("runC", 9, [(1, 1, 1), (0, 0, 0), ' + Z + ', (0, 0, 0)]),',
    'noise',
])


class PacketLeaves(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.table = Path(self.dir.name) / 'packets.rs'
        self.table.write_text(TABLE)

    def tearDown(self):
        self.dir.cleanup()

    def test_the_held_runs_are_the_table_s(self):
        self.assertEqual(pl.pinned_runs(self.table), {'runA', 'runB'})

    def test_open_lines_and_the_left_out(self):
        packets = pl.parse(LOG)
        rows, left = pl.open_lines(packets, pl.pinned_runs(self.table))
        self.assertEqual(left, ['runC'])
        self.assertEqual([(r[0], r[2]) for r in rows],
                         [('runA', 'builds'), ('runA', 'world'), ('runB', 'units')])
        self.assertEqual(rows[1][4]['theirs'], '00000003')
        self.assertEqual(rows[1][5], {'cell': 3, 'start_x.num': 1})

    def test_the_score_counts_held_packets_only(self):
        packets = pl.parse(LOG)
        # runA: units agrees, builds and world part; runB: units parts.
        self.assertEqual(pl.score(packets, pl.pinned_runs(self.table)), (2, 1, 4))

    def test_leaves_group_by_first_field_and_by_every_field(self):
        packets = pl.parse(LOG)
        rows, _ = pl.open_lines(packets, pl.pinned_runs(self.table))
        first = pl.by_leaf(rows)
        self.assertEqual(set(first), {('builds', 'myhits..launch_frames'),
                                      ('world', 'start_x.num'),
                                      ('units', 'myhits..launch_frames')})
        every = pl.by_leaf(rows, every_field=True)
        self.assertIn(('world', 'cell'), every)

    def test_main_runs(self):
        log = Path(self.dir.name) / 'p.log'
        log.write_text(LOG)
        self.assertEqual(pl.main([str(log), '--file', str(self.table)]), 0)
        self.assertEqual(pl.main([str(log), '--file', str(self.table), '--by-packet']), 0)


if __name__ == '__main__':
    unittest.main()
