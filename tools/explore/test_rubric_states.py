"""`tools/rubric_states.py` over a dump kept in pieces (item 5034).

The archive's compressor takes no file of 2^31 bytes or more, so a dump past
it is stored as `<name>`, `<name>.1`, … (`tools/trace/split.py`), the first
under the dump's own name. The scan reads the pieces as the dump: every cut
size here, from one that falls inside a record's lines to one past the
file, gives the whole file's result. Hand-written lines, CRLF as the
original writes them.
"""
import os
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import rubric_states  # noqa: E402


def unit(o, who, x, y, uid, damage_frame=0, inside_up=-1):
    return (f"  BEGIN UNITDATA\r\n   BEGIN OBJECT\r\n    BEGIN SUBOBJECT\r\n     flags 1\r\n"
            f"     o {o}\r\n     who {who}\r\n     x_internal {x}\r\n     y_internal {y}\r\n"
            f"     z_internal 0\r\n     damage 0\r\n     inside_down -1\r\n     up -1\r\n     down -1\r\n"
            f"     down_who -1\r\n     uid {uid}\r\n     damage_frame {damage_frame}\r\n"
            f"     damage_o 3\r\n     damage_who 0\r\n     inside_up {inside_up}\r\n").encode()


def guy(t, who, o):
    return (f"  BEGIN GUY\r\n   type {t}\r\n   x 1\r\n   y 2\r\n   z 3\r\n   angle 0\r\n"
            f"   who {who}\r\n   o {o}\r\n").encode()


def dump():
    out = b"BEGIN GAME\r\n BEGIN CONSTANTS\r\n  tuning 5\r\n"
    for frame in range(1, 9):
        out += f" BEGIN FRAME {frame}\r\n".encode()
        out += unit(5, 1, 100 + frame * (frame < 5), 200, 77, damage_frame=frame if frame == 6 else 0)
        out += guy(69, 1, 5)
        if frame < 7:  # the second unit vanishes after frame 6
            out += unit(6, 1, 300, 300, 78, inside_up=2001 if frame == 3 else -1)
            out += guy(50, 1, 6)
        out += b"  BEGIN AMMO\r\n   cur_time 4\r\n   who 1\r\n   o 5\r\n"
        if frame == 4:
            out += b" BEGIN FULL DUMP\r\n  ignored 1\r\n"
    return out + b"GameInfo closing\r\n"


class APieceDump(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.text = dump()

    def tearDown(self):
        self.dir.cleanup()

    def write(self, name, size):
        path = os.path.join(self.dir.name, name)
        for k in range(0, len(self.text), size):
            with open(path if k == 0 else f"{path}.{k // size}", 'wb') as f:
                f.write(self.text[k:k + size])
        return path

    def test_every_cut_reads_as_the_whole_dump(self):
        whole = rubric_states.scan_dump(self.write('whole.txt', len(self.text)))[1]
        self.assertEqual(whole['snapshots'], 10, 'eight frames, a full dump and the close')
        self.assertEqual((whole['moved'], whole['vanished'], whole['board_build'], whole['unit_records']), ([69], [50], [50], 14))
        for size in (61, 97, 400, 1009, 2048, len(self.text) // 2 + 1):
            with self.subTest(size=size):
                path = self.write(f'cut-{size}.txt', size)
                self.assertGreater(len(rubric_states.pieces(path)), 1)
                self.assertEqual(rubric_states.scan_dump(path)[1], whole)

    def test_the_cache_key_counts_every_piece(self):
        path = self.write('keyed.txt', 400)
        size = sum(os.path.getsize(p) for p in rubric_states.pieces(path))
        self.assertEqual(size, len(self.text))
        self.assertIn(f"|{size}|", rubric_states.cache_key(path))


if __name__ == '__main__':
    unittest.main()
