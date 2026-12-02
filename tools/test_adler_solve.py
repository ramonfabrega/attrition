"""`tools/adler_solve.py`'s caution under a solve (the pass of 2026-12-01, third; item 4953).

(a) a line under 65,521 bytes with a one-byte fit takes the note, and the note names its size;
(b) a line of 65,521 bytes or more takes none: there `Δb` places the byte;
(c) a solve with no one-byte fit takes none;
(d) a print with no sums line takes none.
"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import adler_solve as solve  # noqa: E402

SUMS = 'SOLVE sums: ours 1301137991 theirs 1789839942 part; bytes {} (before Some(58043)); da 65520 db 7457'


class Caution(unittest.TestCase):
    def test_a_short_line_s_one_byte_fit_is_cautioned(self):
        note = solve.caution([SUMS.format(58155), 'SOLVE one byte: 1 fits'])
        self.assertIsNotNone(note)
        self.assertIn('58155 bytes', note)
        self.assertTrue(note.startswith('SOLVE note:'))

    def test_a_line_past_the_modulus_is_not(self):
        self.assertIsNone(solve.caution([SUMS.format(65521), 'SOLVE one byte: 1 fits']))
        self.assertIsNone(solve.caution([SUMS.format(294769), 'SOLVE one byte: 3 fits']))

    def test_no_fit_no_note(self):
        self.assertIsNone(solve.caution([SUMS.format(58155), 'SOLVE one byte: 0 fits']))

    def test_no_sums_no_note(self):
        self.assertIsNone(solve.caution(['SOLVE one byte: 1 fits']))
        self.assertIsNone(solve.caution([]))


if __name__ == '__main__':
    unittest.main()
