"""The pass's seam table lists every battery `held_seams` walks, or says which it does not.

The pass of 2026-12-07, second (DECISIONS 179 §7): the eighteenth's walk,
eight games on the Huge map, outran the runner's 1,800 s; seventeen files
were written and the table read "136 walks, 0 open", exit 0, over seven
open rows. The eighth had read the same way a tranche long (168 §11).
"""
import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import seam_table  # noqa: E402

SOURCE = '''
fn the_first_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&FIRST, "first") {
fn the_eighteenth_held_out_walks_list_the_seams_they_enter() {
    if let Some(w) = count_battery(&EIGHTEENTH, "eighteenth") {
'''
WALK = 'Parity held out\nrow 12 run2205: 24001 states, first parting state 12280 (units)\n  <   4039         41  launch::fallback\n'


class Missing(unittest.TestCase):
    def test_a_battery_whose_walk_wrote_no_file_is_named(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'seams-first.txt').write_text(WALK)
            self.assertEqual(seam_table.missing(tmp, SOURCE), ['eighteenth'])
            Path(tmp, 'seams-eighteenth.txt').write_text(WALK)
            self.assertEqual(seam_table.missing(tmp, SOURCE), [])

    def test_the_table_exits_1_and_names_it(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'seams-first.txt').write_text(WALK)
            with contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(seam_table.main(['seam_table.py', tmp], source=SOURCE), 1)
            self.assertIn('NOT WALKED: eighteenth', out.getvalue())
            Path(tmp, 'seams-eighteenth.txt').write_text(WALK)
            with contextlib.redirect_stdout(io.StringIO()) as out:
                self.assertEqual(seam_table.main(['seam_table.py', tmp], source=SOURCE), 0)
            self.assertNotIn('NOT WALKED', out.getvalue())

    def test_the_source_s_own_walks_are_read(self):
        walked = seam_table.walked(seam_table.SOURCE.read_text())
        self.assertIn('first', walked)
        self.assertIn('eighteenth', walked)
        self.assertGreaterEqual(len(walked), 18)

    def test_a_hyphenated_battery_is_a_walk_too(self):
        # The pass of 2026-12-23, second (builder P): the matcher took `\w+`
        # and read 21 of the 39 walks, so a missing file of the twenty-first
        # to the thirty-ninth would have gone unnamed.
        source = 'count_battery(&TWENTY_FIRST, "twenty-first")\ncount_battery(&FIRST, "first")\n'
        self.assertEqual(seam_table.walked(source), ['twenty-first', 'first'])
        self.assertIn('thirty-ninth', seam_table.walked(seam_table.SOURCE.read_text()))

    def test_the_orders_files_are_a_walk_too(self):
        # The pass of 2026-12-24: the two games with a person's orders are in
        # no battery, so a missing file of theirs has its own spelling.
        self.assertEqual(seam_table.walked('count_orders(&RULE_FILES, "orders")'), ['orders'])
        self.assertIn('orders', seam_table.walked(seam_table.SOURCE.read_text()))


if __name__ == '__main__':
    unittest.main()
