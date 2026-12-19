"""The pass's takes: nothing is launched while a person is at the machine.

`tools/pass_takes.sh` reads `<pass dir>/takes.tsv` and takes each row's
ranges, one game at a time. Ramon's rule (DECISIONS 173, 174 §1) stood as
prose until the pass of 2026-12-05; here it is asked before every game, off
the console's idle seconds (`tools/gamelog/away.sh`). Every case runs dry:
no game is launched by this suite.
"""
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

TOOLS = Path(__file__).resolve().parent
ROW = 'run9001\titem-row034.rcx\t4208\t3444\nrun9002\titem-row097.rcx\t4433\t4183\n'


def takes(rows, idle, extra=(), defs=None):
    with tempfile.TemporaryDirectory() as tmp:
        Path(tmp, 'takes.tsv').write_text(rows)
        if defs is not None:
            Path(tmp, 'tracer-defs').write_text(defs)
        env = dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE=str(idle), RON_GOLDEN='/golden')
        done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, *extra],
                              env=env, capture_output=True, text=True)
        return done.returncode, Path(tmp, 'takes.log').read_text()


class TheAwayReading(unittest.TestCase):
    def away(self, idle, *args):
        env = dict(os.environ, RON_HID_IDLE=str(idle))
        return subprocess.run(['zsh', str(TOOLS / 'gamelog' / 'away.sh'), *args],
                              env=env, capture_output=True, text=True)

    def test_a_console_touched_a_minute_ago_is_not_away(self):
        done = self.away(60)
        self.assertEqual(done.returncode, 1)
        self.assertEqual(done.stdout.strip(), '60')

    def test_a_console_idle_past_the_threshold_is_away(self):
        self.assertEqual(self.away(900).returncode, 0)
        self.assertEqual(self.away(900, '3600').returncode, 1)

    def test_no_reading_is_not_away(self):
        self.assertEqual(self.away('none').returncode, 2)


class ThePassTakes(unittest.TestCase):
    def test_each_row_is_taken_from_four_states_before_its_word(self):
        code, log = takes(ROW, 20000)
        self.assertEqual(code, 0, log)
        self.assertIn('/golden/run9001 --recording /golden/recordings/item-row034.rcx --end-frame 4208 --allow-early-end', log)
        self.assertIn('RNG_FROM=3440', log)
        self.assertIn('RNG_FROM=4179', log)
        # The record is split and compressed as it is filed (the pass of
        # 2026-12-13: two takes stood 26.7 GiB raw, the disk at 87 GB).
        self.assertIn('tools/trace/split.py --min-age 0 /golden/run9001/map-*/rontrace.ranges', log)
        self.assertEqual(log.count('RNG_MASK=0xfff'), 2)

    def test_the_pass_dir_s_defines_ride_every_take_and_none_rides_without_the_file(self):
        # The pass of 2026-12-16: a fighting battery's takes carry
        # RON_IGNORE_BROKEN_REPLAY (DECISIONS 188 §4).
        code, log = takes(ROW, 20000, defs='RON_IGNORE_BROKEN_REPLAY\n\n')
        self.assertEqual(code, 0, log)
        self.assertEqual(log.count('--tracer-def RON_IGNORE_BROKEN_REPLAY --timeout'), 2)
        code, log = takes(ROW, 20000)
        self.assertNotIn('RON_IGNORE_BROKEN_REPLAY', log)

    def test_nothing_is_launched_while_a_person_is_at_the_machine(self):
        code, log = takes(ROW, 120)
        self.assertEqual(code, 3, log)
        self.assertNotIn('--recording', log)
        self.assertIn('run9001 not launched: the console was touched 120 s ago', log)
        self.assertIn('run9002 not launched', log)

    def test_the_threshold_is_the_caller_s(self):
        code, log = takes(ROW, 1200, ('--away', '3600'))
        self.assertEqual(code, 3, log)
        self.assertNotIn('--recording', log)

    def test_a_wait_asks_again_and_still_launches_nothing_at_a_touched_console(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'takes.tsv').write_text(ROW)
            env = dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE='30', RON_AWAY_POLL='1')
            done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, '--wait', '2'],
                                  env=env, capture_output=True, text=True)
            log = Path(tmp, 'takes.log').read_text()
        self.assertEqual(done.returncode, 3, log)
        self.assertNotIn('--recording', log)

    def test_a_row_that_parts_on_state_0_is_taken_from_state_0(self):
        # The thirty-second's rows 19 and 160 part on state 0 (the pass of
        # 2026-12-18): the script refused a word under four, and the pass
        # wrote 4 for a parting on 0 to get the record from 0.
        code, log = takes('run9001\titem.rcx\t254\t0\nrun9002\titem.rcx\t254\t3\n', 20000)
        self.assertEqual(code, 0, log)
        self.assertEqual(log.count('RNG_FROM=0 '), 2, log)
        self.assertNotIn('RNG_FROM=-', log)

    def test_a_row_whose_end_is_under_the_capture_s_floor_is_refused_before_any_launch(self):
        # The pass of 2026-12-19: a row parting on state 0 asked an end of 8,
        # the capture refused it at its own bound (36) after the launch, and
        # the chain read `waitrun exit 2 ... no receipt`.
        code, log = takes('run9003\titem-v019.rcx\t8\t0\n' + ROW, 3600)
        self.assertEqual(code, 2, log)
        self.assertIn('run9003: an end frame of 8 is under the capture', log)
        self.assertNotIn('golden_capture.sh', log)

    def test_a_row_whose_end_is_not_past_its_word_is_refused(self):
        code, log = takes('run9001\titem.rcx\t3444\t3444\n', 20000)
        self.assertEqual(code, 2, log)
        self.assertNotIn('--recording', log)


if __name__ == '__main__':
    unittest.main()
