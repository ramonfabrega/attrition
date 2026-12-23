"""`tools/gamelog/dumpfile.py`: a dump opened by its path, whole or in
pieces (item 5097; parked 5034a).

(a) a dump in pieces reads as the whole one, by lines, as text and as
    bytes, with seeks across a piece's end, and `size` is every piece's;
(b) a dump in one file is opened by `open` itself;
(c) a raw `open` of a split dump's path reads the first piece only: the
    fault the opener closes, shown once;
(d) the lister: every raw open under `tools/gamelog/` is the count
    `READERS` names for its file, with what it opens. A dump's open goes
    through `dumpfile`; anything else names its reason here.
"""
import io
import re
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/gamelog'))
import dumpfile  # noqa: E402

WHOLE = b'BEGIN GAME\n BEGIN FRAME 1\n  value 1\n END FRAME 1\n'

# (file, raw opens, what they open). Every other dump reader under
# tools/gamelog calls `dumpfile.open_dump` or `dumpfile.size`.
READERS = {
    'filerun.py': (1, "the take's receipt.json, a JSON file; the dump itself is linked and never read"),
    'bindkey.py': (4, "the install's playerprofile.xml and the player's profile"),
    'checkini.py': (2, 'an INI, read and written'),
    'console.py': (3, "the install's strings and two decompiled functions"),
    'frame.py': (1, 'the slice it writes (the dump goes through dumpfile)'),
    'framediff.py': (1, "passes.py's JSON"),
    'lanes.py': (1, 'a lane log'),
    'lastframe.py': (1, 'the slice it writes (the dump goes through dumpfile)'),
    'mapstyle.py': (5, "the install's rules.xml and an INI"),
    'passes.py': (1, 'the JSON it writes (the dump goes through dumpfile)'),
    'profile.py': (2, 'an INI, read and written'),
    'rngcmp.py': (1, 'a trace log, which split.py never splits'),
    'setlog.py': (2, 'gamelog.ini, read and written'),
    'steps.py': (1, 'a names file (--names=)'),
    'window.py': (4, 'an INI and the tracer\'s cfg and cmd'),
}

OPEN = re.compile(r'(?<![\w.])open\(|read_text\(|read_bytes\(|mmap\.mmap\(|os\.path\.getsize\(')


def raw_opens():
    """`{file: [(line, text)]}`: every raw open under tools/gamelog, comments
    and the opener itself aside."""
    out = {}
    for path in sorted((ROOT / 'tools/gamelog').glob('*.py')):
        if path.name == 'dumpfile.py':
            continue
        for n, line in enumerate(path.read_text().splitlines(), 1):
            if line.lstrip().startswith('#'):
                continue
            for _ in OPEN.findall(line):
                out.setdefault(path.name, []).append((n, line.strip()))
    return out


class Pieces(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.path = Path(self.tmp.name) / 'gamelog-x.txt'
        cuts = [0, 7, 30, len(WHOLE)]
        for k in range(3):
            name = self.path if k == 0 else Path(f'{self.path}.{k}')
            name.write_bytes(WHOLE[cuts[k]:cuts[k + 1]])

    def tearDown(self):
        self.tmp.cleanup()

    def test_a_dump_in_pieces_reads_as_the_whole_one(self):
        with dumpfile.open_dump(self.path, encoding='utf-8', errors='replace') as fh:
            self.assertEqual(list(fh), WHOLE.decode().splitlines(keepends=True))
        with dumpfile.open_dump(self.path, 'rb') as fh:
            self.assertEqual(fh.read(), WHOLE)
            fh.seek(5)
            self.assertEqual(fh.read(10), WHOLE[5:15])
            fh.seek(-6, io.SEEK_END)
            self.assertEqual(fh.read(), WHOLE[-6:])
        self.assertEqual(dumpfile.size(self.path), len(WHOLE))

    def test_a_raw_open_reads_the_first_piece_only(self):
        with open(self.path, 'rb') as raw:
            self.assertEqual(raw.read(), WHOLE[:7])

    def test_a_dump_in_one_file_is_open_s(self):
        one = Path(self.tmp.name) / 'gamelog-one.txt'
        one.write_bytes(WHOLE)
        with dumpfile.open_dump(one, 'rb') as fh:
            self.assertEqual(fh.read(), WHOLE)
            self.assertIsInstance(fh, io.BufferedReader)
        self.assertEqual(dumpfile.size(one), len(WHOLE))

    def test_open_dump_refuses_to_write(self):
        with self.assertRaises(ValueError):
            dumpfile.open_dump(self.path, 'w')


class Lister(unittest.TestCase):
    def test_every_raw_open_names_its_reason(self):
        found = raw_opens()
        wrong = []
        for name, sites in found.items():
            listed = READERS.get(name)
            if listed is None or listed[0] != len(sites):
                wrong.append(f'{name}: {len(sites)} raw opens, listed '
                             f'{listed and listed[0]}:\n' +
                             '\n'.join(f'    {name}:{n}  {t}' for n, t in sites))
        wrong += [f'{name}: listed, and opens nothing now' for name in READERS if name not in found]
        self.assertFalse(wrong, 'a dump goes through dumpfile.open_dump / dumpfile.size; '
                         'anything else names its reason in READERS\n' + '\n'.join(wrong))


if __name__ == '__main__':
    unittest.main()
