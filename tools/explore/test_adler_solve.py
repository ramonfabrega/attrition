"""`tools/adler_solve.py`'s own arguments (the pass of 2026-12-10).

The walk it runs is `rondata`'s; what is held here is the path it hands the
walk. Item 5156: a take the freeze has taken holds `rontrace.log.sums` and
`rontrace.log.zst` and no `rontrace.log`, the walk looks the log up by name,
and the tool refused the take a score reads every gate.
"""
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import adler_solve  # noqa: E402


class TheTake(unittest.TestCase):
    def take(self, d, *names):
        take = Path(d).resolve() / 'run1/map-18'
        take.mkdir(parents=True)
        for name in names:
            (take / name).write_text('')
        game = Path(d).resolve() / 'game.rcx'
        game.write_text('')
        return game, take

    def test_a_frozen_take_is_read_from_its_sums(self):
        with tempfile.TemporaryDirectory() as d:
            game, take = self.take(d, 'rontrace.log.sums', 'rontrace.log.zst')
            _, env = adler_solve.command('units', 5, game, take)
            self.assertEqual(env['RON_ADLER_SOLVE_TAKE'], str(take / 'rontrace.log.sums'))

    def test_a_live_take_s_directory_is_passed_as_it_is(self):
        with tempfile.TemporaryDirectory() as d:
            game, take = self.take(d, 'rontrace.log', 'rontrace.log.sums')
            _, env = adler_solve.command('units', 5, game, take)
            self.assertEqual(env['RON_ADLER_SOLVE_TAKE'], str(take))
            # And a file named outright is the caller's choice.
            _, env = adler_solve.command('units', 5, game, take / 'rontrace.log.sums')
            self.assertEqual(env['RON_ADLER_SOLVE_TAKE'], str(take / 'rontrace.log.sums'))


class AStaleWord(unittest.TestCase):
    # Item 5155: a merge after the booking lane's gate moved row 40, the
    # solve on the booked state read the two sums equal, and the lane read
    # on for thirteen minutes before it scored the row.
    def test_a_line_that_agrees_on_the_booked_state_is_called_stale(self):
        out = ['SOLVE units on state 7286 (take frame 7285)',
               'SOLVE sums: ours 123 theirs 123 agree; bytes 90000 (before Some(90000)); da 0 db 0']
        note = adler_solve.stale(out)
        self.assertIn('score the row', note)
        self.assertIn('check.sh probe score_recording', note)

    def test_a_line_that_parts_is_not(self):
        out = ['SOLVE sums: ours 123 theirs 456 differ; bytes 90000 (before Some(90000)); da 3 db 65000']
        self.assertIsNone(adler_solve.stale(out))
        self.assertIsNone(adler_solve.stale(['test result: ok']))


if __name__ == '__main__':
    unittest.main()
