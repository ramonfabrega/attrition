"""Offline checks for the readers of fixed-width rontrace.log records."""
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'trace'))
import ranges  # noqa: E402


class TraceRecords(unittest.TestCase):
    def log(self, *records):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        path = Path(tmp.name) / 'rontrace.log'
        path.write_bytes(bytes(32) + b''.join(records))
        return path

    def test_checksum_parts(self):
        def part(number, first):
            return struct.pack('<7Ii', 13, 0x700 | number, *range(first, first + 5), -1)

        start, middle, end = part(0, 0), part(1, 5), part(3, 15)
        log = self.log(start, middle, bytes(32), part(2, 10), end,
                       start, middle, end,  # incomplete set
                       start, middle, part(2, 20), end[:-1])
        self.assertEqual(ranges.hook_sets(log), {(-1, 7): list(range(1, 17))})
