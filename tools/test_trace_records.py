"""Offline checks for the readers of fixed-width rontrace.log records."""
import io
import json
import struct
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent / 'trace'))
import dumptime  # noqa: E402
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

    def test_frame_timing_uses_inclusive_write_and_exclusive_walk(self):
        def info(code, key, b, c, d=0, e=0):
            return struct.pack('<8I', 5, code, key, b, c, d, e, 0)

        log = self.log(info(29, 1, 0, 0, 1), info(25, 7, 100, 100),
                       info(26, 0x70e, 2, 30, 0, 5), info(27, 0x70e, 10, 0, 1),
                       info(27, 0x700, 20, 0), info(26, 0x700, 1, 50),
                       info(26, 0x70e, 3, 99)[:-1])
        with redirect_stdout(io.StringIO()) as out:
            self.assertEqual(dumptime.main([log, '--json']), 0)
        frame, = json.loads(out.getvalue())['frames']
        self.assertEqual(frame['calls'], {'begin_frame': 1, 'WriteFile': 2})
        self.assertEqual(frame['write_bytes'], (1 << 32) + 5)
        self.assertEqual(frame['split']['walk'], 20)
        self.assertEqual(frame['split']['write'], 30)
        self.assertEqual(frame['split']['rest'], 50)
