"""`tools/host_creations.py`: the host's process-creation counters and the
gate's `Host creations:` line (the host outage of 2026-12-21: a per-boot
32-bit counter neared 2^31 and launchd refused every new process, and no
receipt had shown a rate). Nothing here reads the live counter's value or
rate: gates run beside lanes, and a storm beside this suite is not a red.
"""
import subprocess
import sys
import unittest
from pathlib import Path
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import host_creations as hc  # noqa: E402


def reading(processes, versions, at):
    return hc.Reading(processes=processes, versions=versions, at=at)


class TheLine(unittest.TestCase):
    def test_the_line_counts_pid_versions_against_the_bound(self):
        start = reading(2_000_000, 1_973_191, 100.0)
        end = reading(2_612_345, 3_207_758, 1756.0)
        self.assertEqual(hc.line(start, end),
                         'Host creations: 1,234,567 over 1,656 s, 746/s (612,345 processes); '
                         'counter 3,207,758 of 2,147,483,648 (0.1 %)')

    def test_a_rate_past_a_thousand_carries_a_word_a_grep_finds(self):
        # The storm read 7,400 to 8,200 processes a second; idle is 17 to 60.
        text = hc.line(reading(0, 0, 0.0), reading(1_000_000, 1_230_000, 150.0))
        self.assertIn('8,200/s', text)
        self.assertIn('STORM', text)
        quiet = hc.line(reading(0, 0, 0.0), reading(30, 60, 1.0))
        self.assertNotIn('STORM', quiet)
        self.assertNotIn('STORM', hc.line(reading(0, 0, 0.0), reading(900, 1000, 1.0)))
        self.assertIn('STORM', hc.line(reading(0, 0, 0.0), reading(900, 1001, 1.0)))

    def test_a_counter_near_the_bound_says_a_restart_is_due(self):
        # 2,118.5 M at the 11:30 restart of 2026-12-21.
        text = hc.line(reading(0, 2_118_000_000, 0.0), reading(0, 2_118_500_000, 1000.0))
        self.assertIn('(98.7 %)', text)
        self.assertIn('RESTART', text)
        self.assertNotIn('RESTART', hc.line(reading(0, 1_000, 0.0), reading(0, 2_000, 1.0)))

    def test_an_unread_counter_is_n_a_and_says_which_end(self):
        r = reading(1, 1, 1.0)
        self.assertEqual(hc.line(None, r), 'Host creations: n/a (the counter could not be read at start)')
        self.assertEqual(hc.line(r, None), 'Host creations: n/a (the counter could not be read at end)')
        self.assertEqual(hc.line(None, None), 'Host creations: n/a (the counter could not be read at start and end)')

    def test_a_zero_second_window_is_not_a_division(self):
        self.assertIn('0/s', hc.line(reading(0, 0, 5.0), reading(0, 3, 5.0)))


class TheParse(unittest.TestCase):
    def test_the_line_reads_back(self):
        start, end = reading(0, 0, 0.0), reading(1_000_000, 1_230_000, 150.0)
        parsed = hc.parse(hc.line(start, end))
        self.assertEqual((parsed['spent'], parsed['seconds'], parsed['rate'], parsed['processes']),
                         (1_230_000, 150, 8_200, 1_000_000))
        self.assertEqual((parsed['counter'], parsed['bound'], parsed['share']), (1_230_000, 2 ** 31, 0.1))
        self.assertTrue(parsed['storm'])
        self.assertFalse(parsed['restart'])

    def test_n_a_is_an_empty_reading_and_another_line_is_none(self):
        self.assertEqual(hc.parse(hc.line(None, None)), {})
        self.assertIsNone(hc.parse('Host load: 1.0 at start, 2.0 at end, on 16 cores'))
        self.assertIsNone(hc.parse('Host creations: soon'))


class TheReader(unittest.TestCase):
    def test_a_refused_spawn_is_none_and_never_raises(self):
        with patch.object(hc.sys, 'platform', 'darwin'), \
                patch.object(hc.subprocess, 'Popen', side_effect=OSError(35, 'Resource temporarily unavailable')):
            self.assertIsNone(hc.read())

    def test_an_unreadable_child_is_none(self):
        with patch.object(hc.sys, 'platform', 'darwin'), patch.object(hc, 'read_pid', return_value=None):
            self.assertIsNone(hc.read())

    def test_off_macos_there_is_no_reading(self):
        with patch.object(hc.sys, 'platform', 'linux'), \
                patch.object(hc.subprocess, 'Popen', side_effect=AssertionError('spawned')):
            self.assertIsNone(hc.read())

    def test_the_reader_is_named_by_an_absolute_path(self):
        # A bare name's PATH search can cost a creation per directory it
        # misses (the note: 17.2 processes a spawn with 16 empty
        # directories ahead of `/usr/bin`).
        self.assertTrue(hc.READER.startswith('/'))
        seen = []

        class Child:
            pid = 1
            stdin = None

            def wait(self, timeout=None):
                return 0

        def spawn(argv, **kwargs):
            seen.append(argv)
            child = Child()
            child.stdin = open('/dev/null', 'wb')
            return child

        with patch.object(hc.sys, 'platform', 'darwin'), patch.object(hc.subprocess, 'Popen', side_effect=spawn), \
                patch.object(hc, 'read_pid', return_value=(7, 9)):
            got = hc.read()
        self.assertEqual((got.processes, got.versions), (7, 9))
        self.assertEqual(seen, [[hc.READER]])


if __name__ == '__main__':
    unittest.main()
