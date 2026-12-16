"""`tools/recomp/snapshot.py` reads a packet whose footer never came (Loop 2461).

2423's run854 packet, taken by `golden_capture.sh`'s `RON_STATE_FRAME` on
the click-free lane, ends where its header's ranges end: the stream's
close is lost at `!quit`. Every reader refused a packet whose ranges were
whole, and the lane skipped the check by hand. A footer-less packet whose
ranges sum to what the header promised loads, and says so; one whose
ranges do not is still refused.
"""
import importlib.util
import io
import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('snapshot', ROOT / 'tools/recomp/snapshot.py')
snapshot = importlib.util.module_from_spec(spec)
spec.loader.exec_module(snapshot)


def stream(ranges, total=None, footer=True):
    h = [0] * 32
    h[0], h[1], h[2], h[3], h[4], h[5], h[6] = snapshot.MAGIC, 1, 1, 4859, 4859, 7, 9
    h[15], h[16], h[17], h[18], h[19] = 0, len(ranges), sum(len(b) for _, b in ranges) if total is None else total, 0, 0
    out = struct.pack('<32I', *h)
    for base, data in ranges:
        out += struct.pack('<3I', 0, base, len(data)) + data
    if footer:
        out += struct.pack('<7I', snapshot.FOOTER, 1, 0, h[16], h[17], 3, 0)
    return out


class FakeMachine:
    """`mem_map` refuses a page it already holds, as unicorn does."""

    def __init__(self, held=()):
        self.pages = {p: bytes(0x1000) for p in held}

    def mem_map(self, base, size):
        if any(p in self.pages for p in range(base, base + size, 0x1000)):
            raise RuntimeError('Invalid memory mapping (UC_ERR_MAP)')
        for p in range(base, base + size, 0x1000):
            self.pages[p] = bytes(0x1000)

    def mem_write(self, base, data):
        self.pages[base] = bytes(data)


class ATebInARangeTheMachineRefused(unittest.TestCase):
    """The pass of 2026-12-08 (parked 5127a): the chosen TEB's page is
    seated from the packet when its range could not be mapped."""

    def packet(self, d):
        teb = bytes(0x2c) + struct.pack('<I', 0x40351100) + bytes(0x1000 - 0x30)
        p = Path(d) / 'frame-snapshot.bin'
        p.write_bytes(stream([(0x400000, b'abcd' * 4), (0x7ffc0000, bytes(0x2000) + teb + bytes(0x1000))]))
        return snapshot.Snapshot(str(p))

    def test_a_page_the_machine_holds_is_written_and_a_free_one_mapped(self):
        with tempfile.TemporaryDirectory() as d, self.packet(d) as s:
            skipped = [(0x7ffc0000, 0x4000, 'Invalid memory mapping (UC_ERR_MAP)')]
            held = FakeMachine(held=[0x7ffc2000])
            self.assertEqual(snapshot.seat_page(held, s, 0x7ffc2000, skipped), 'written')
            self.assertEqual(struct.unpack_from('<I', held.pages[0x7ffc2000], 0x2c)[0], 0x40351100)
            free = FakeMachine()
            self.assertEqual(snapshot.seat_page(free, s, 0x7ffc2018, skipped), 'mapped')
            self.assertEqual(struct.unpack_from('<I', free.pages[0x7ffc2000], 0x2c)[0], 0x40351100)

    def test_a_page_loaded_with_its_range_is_left(self):
        with tempfile.TemporaryDirectory() as d, self.packet(d) as s:
            m = FakeMachine(held=[0x7ffc2000])
            self.assertIsNone(snapshot.seat_page(m, s, 0x7ffc2000, []))
            self.assertIsNone(snapshot.seat_page(m, s, 0x7ffc2000, [(0x7ffe0000, 0x1000, 'x')]))
            self.assertEqual(m.pages[0x7ffc2000], bytes(0x1000))


class AFooterlessPacket(unittest.TestCase):
    def test_the_reader_releases_rejected_and_interrupted_inputs(self):
        for data, error in [(b'', struct.error), (bytes(128), ValueError)]:
            with self.subTest(error=error):
                source = io.BytesIO(data)
                with patch.object(snapshot, 'open', return_value=source, create=True):
                    with self.assertRaises(error):
                        snapshot.Snapshot('bad')
                self.assertTrue(source.closed)
        source = io.BytesIO(stream([]))
        with patch.object(snapshot, 'open', return_value=source, create=True):
            with self.assertRaisesRegex(RuntimeError, 'interrupted'):
                with snapshot.Snapshot('good') as reader:
                    self.assertFalse(reader.f.closed)
                    raise RuntimeError('interrupted')
        self.assertTrue(source.closed)

    def test_whole_ranges_load_without_their_footer(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'frame-snapshot.bin'
            p.write_bytes(stream([(0x400000, b'abcd' * 4), (0x500000, b'\x01\x00\x00\x00')], footer=False))
            with snapshot.Snapshot(str(p)) as s:
                self.assertIsNone(s.footer)
                self.assertEqual(s.u32(0x500000), 1)
                self.assertEqual(s.read(0x400004, 4), b'abcd')
            p.write_bytes(stream([(0x400000, b'abcd' * 4)], footer=True))
            with snapshot.Snapshot(str(p)) as s:
                self.assertIsNotNone(s.footer)

    def test_short_ranges_are_still_refused(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / 'frame-snapshot.bin'
            p.write_bytes(stream([(0x400000, b'abcd' * 4)], total=32, footer=False))
            with self.assertRaises(ValueError):
                snapshot.Snapshot(str(p))


if __name__ == '__main__':
    unittest.main()
