"""`tools/against_original.py` (item 5502, `docs/CLIENT_INPUT.md` §114.5).

(a) the closing frame is read off the file's last package, gzipped or not,
    and a cut file, another file and one with no closing package have none;
(b) the scorer's print is read whole: twelve lines or no verdict, each
    parting with its frame and both values, the earliest told first;
(c) no line parted says so; the clock is the bar's, fifteen frames a second;
(d) the newest kept game is the one read when none is named;
(e) a take with no verdict says why off its own record, and a game the
    original ended before the file's close is said.
"""
import gzip
import os
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import against_original as ao  # noqa: E402

NAMES = 'world leaders cities builds units guys groups goods items ammo deaths terrain'.split()


def printed(parted):
    out = ['requested capture window: states 0..=900, requested endpoint 900']
    for n in NAMES:
        if n in parted:
            f, agreed = parted[n]
            out.append(f'{n} {agreed}/901, first differing state {f}: ours 12, original 34')
            out.append('  units:3 +0x10: ours 1, original 2')
        else:
            out.append(f'{n} 901/901')
    return '\n'.join(out)


class AgainstOriginal(unittest.TestCase):
    def setUp(self):
        self.dir = Path(self.enterContext(tempfile.TemporaryDirectory()))

    def file(self, data, name='g.rcx'):
        p = self.dir / name
        p.write_bytes(data)
        return p

    def test_the_closing_frame(self):
        body = b'\x16\x42' + b'header' * 9 + struct.pack('<iiiIH', 24000, 0, 0, 368, 0)
        self.assertEqual(ao.closing_frame(self.file(body)), 24000)
        self.assertEqual(ao.closing_frame(self.file(gzip.compress(body))), 24000)
        for bad in (gzip.compress(body)[:-20], b'PK' + body, body + b'\1', body[:-18]):
            with self.assertRaises(ao.NoVerdict):
                ao.closing_frame(self.file(bad))

    def test_the_partings_are_told_earliest_first(self):
        rows = ao.report(printed({'units': (600, 610), 'ammo': (45, 45)}))
        self.assertEqual([r[3] for r in rows if r[3]], [(600, '12', '34'), (45, '12', '34')])
        told = ao.told(rows)
        self.assertIn('2 of 12 lines part', told[0])
        self.assertIn('ammo', told[1])
        self.assertIn('frame 45 (0:00:03)', told[1])
        self.assertIn('frame 600 (0:00:40)', told[2])
        self.assertNotIn('units', told[3])

    def test_whole_and_no_verdict(self):
        self.assertEqual(ao.told(ao.report(printed({}))),
                         ['No line parts: all twelve agree on 901 of 901 frames (0:01:00 of play).'])
        with self.assertRaises(ao.NoVerdict):
            ao.report(printed({}).replace('goods 901/901\n', ''))
        self.assertEqual(ao.clock(15 * 3725), '1:02:05')

    def test_a_take_with_no_verdict_says_why(self):
        self.assertIn('never reached frame 0', ao.why({'success': False, 'error': 'RuntimeError: stalled before '
                                                       'frame 0 twice, 300 s each'}))
        self.assertIn('on frame 600 (0:00:40): ValueError: process failed: 5',
                      ao.why({'success': False, 'error': 'ValueError: process failed: 5'}, 600))
        self.assertIn('no record', ao.why({}))
        self.assertIn('crashed on the file before frame 0',
                      ao.why({'error': 'ValueError: extra lifecycle or fault records'}))
        (self.dir / 'map-14').mkdir()
        self.assertEqual(ao.receipt(self.dir), {})
        (self.dir / 'map-14/receipt.json').write_text('{"last_frame": 7}')
        self.assertEqual(ao.receipt(self.dir), {'last_frame': 7})
        self.assertIsNone(ao.played(self.dir))
        head = struct.pack('<8I', *range(8))
        (self.dir / 'map-14/rontrace.log').write_bytes(
            head + b''.join(struct.pack('<8I', 2, f, 0, 0, 0, 0, 0, f) for f in range(5)))
        self.assertEqual(ao.played(self.dir), 4)

    def test_a_game_the_original_ended_sooner_is_said(self):
        self.assertEqual(ao.ended({'ended_early': False, 'last_frame': 900}, 900), [])
        self.assertIn('ended the game on frame 900 (0:01:00); the file goes on to 24000 (0:26:40)',
                      ao.ended({'ended_early': True, 'last_frame': 900}, 24000)[0])

    def test_the_newest_kept_game(self):
        with self.assertRaises(ao.NoVerdict):
            ao.newest(self.dir)
        for t, name in ((200, 'a.rcx'), (100, 'b.rcx')):
            os.utime(self.file(b'', name), (t, t))
        self.assertEqual(ao.newest(self.dir).name, 'a.rcx')


if __name__ == '__main__':
    unittest.main()
