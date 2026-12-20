"""`tools/recomp/flags.py`: `step4.py`'s flags as one pure function (parked
1869, the thirtieth pass): `--poke ADDR=HEXBYTES` writes bytes into the
packet before the entry, `--hook ADDR` prints the registers each time an
address is reached. Two scratch edits answered 1845 and 1738 wrote the hook
by hand (`s4h.py`); the flags graduate them.
"""
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools/recomp'))
import flags  # noqa: E402


class Flags(unittest.TestCase):
    def test_the_old_flags_parse_as_before(self):
        f, rest = flags.parse(['exe', 'snap.bin', '--entry', '00591ef0', '--this', 'c061ec',
                               '--watch', '00c06188+4', '--find', '0x1234', '--args', '1,0x10'])
        self.assertEqual(rest, ['exe', 'snap.bin'])
        self.assertEqual(f.entry, 0x591ef0)
        self.assertEqual(f.this, 0xc061ec)
        self.assertEqual(f.watch, [(0xc06188, 4)])
        self.assertEqual(f.find, {0x1234})
        self.assertEqual(f.args, [1, 16])

    def test_a_watch_of_a_field_is_va_plus_off_colon_len_and_a_long_bare_count_is_refused(self):
        # Loop 3280 (3269's line, the forty-fourth pass): `--watch VA+N`
        # is N bytes from VA, and the first watch of `unit+0x58` covered
        # `+0..+0x57` and missed the field, which cost a run. A field is
        # `VA+OFF:LEN`; a bare `+N` past 0x20 reads as an offset and is
        # refused with both spellings.
        f, _ = flags.parse(['e', 's', '--watch', '159977a4+58:4', '--dump', '0xc06188+0x10:8'])
        self.assertEqual(f.watch, [(0x159977a4 + 0x58, 4)])
        self.assertEqual(f.dump, [(0xc06188 + 0x10, 8)])
        with self.assertRaises(SystemExit) as refused:
            flags.parse(['e', 's', '--watch', '159977a4+58'])
        self.assertIn('VA+OFF:LEN', str(refused.exception))

    def test_a_poke_is_an_address_and_bytes(self):
        f, _ = flags.parse(['e', 's', '--poke', '00c06200=2c010000', '--poke', '0x10=ff'])
        self.assertEqual(f.poke, [(0xc06200, bytes.fromhex('2c010000')), (0x10, b'\xff')])

    def test_a_hook_is_an_address_with_a_cap(self):
        f, _ = flags.parse(['e', 's', '--hook', '005b4a10', '--hook', '5b4a20:3'])
        self.assertEqual(f.hook, [(0x5b4a10, 20), (0x5b4a20, 3)])

    def test_then_chains_entries_in_order(self):
        # Item 4836: `Game::do_frame`'s two halves on one machine, so a
        # round lands on the units the frame has already moved.
        f, rest = flags.parse(['e', 's', '--entry', '65dce0', '--then', '65db70', '--then', '0x1'])
        self.assertEqual((f.entry, f.then, rest), (0x65dce0, [0x65db70, 0x1], ['e', 's']))
        self.assertEqual(flags.parse(['e', 's'])[0].then, [])
        self.assertEqual(f.then_args, [None, None])
        g, _ = flags.parse(['e', 's', '--then', '7cd8f0@500,400,1', '--then', '7cd8f0'])
        self.assertEqual((g.then, g.then_args), ([0x7cd8f0, 0x7cd8f0], [[500, 400, 1], None]))

    def test_a_hook_line_names_the_registers(self):
        line = flags.hook_line(0x5b4a10, 'Unit::think_carry', 0x12, 7,
                               {'eax': 1, 'ecx': 0x10, 'edx': 2, 'ebx': 3, 'esi': 4, 'edi': 5, 'esp': 0x7d0ffff0},
                               [0x11, 0x22])
        self.assertIn('hook 005b4a10 Unit::think_carry+0x12 #7', line)
        self.assertIn('ecx=00000010', line)
        self.assertIn('[esp+4]=00000011', line)


class ACountAsksTheStopLine(unittest.TestCase):
    """The pass of 2026-12-20, second (reader B's F1, F2, F9): `step4.py`
    prints its dump after a fault too, so a tool that counts a run on the
    size or the answer it read back counts a dead run, and `airstrike_keys.py`
    read twenty runs that faulted in the thread-notify stub as a truce (item
    5435). A run is an answer when its stop line reads `the frame returned`.
    Every `bad += 1` in `tools/recomp` sits under a test that names the stop
    line, but for the sites pinned below as they stood, which may only leave."""

    # file: the conditions that count a run without the stop line, as found.
    LEGACY = {
        'advance_keys.py': ['if size is None:'],
        'attack_ground_keys.py': ['if not answer:', 'if size is None:'],
        'minimap_right.py': ['if size is None:', 'if size is None:'],
        'panels.py': ['if after is None:', 'if not accepted or at is None:'],
        'right_drag.py': ['if not ok:', 'if size is None:', 'if size is None:', 'if size is None:'],
    }
    # `difftest.py` compares two machines' registers; it counts no run by a read-back.
    EXEMPT = {'difftest.py'}

    @staticmethod
    def blind(text):
        lines = text.splitlines()
        return [lines[i - 1].strip() for i, line in enumerate(lines)
                if line.strip() == 'bad += 1' and i
                and 'RETURNED' not in lines[i - 1] and 'the frame returned' not in lines[i - 1]]

    def test_the_reader_finds_a_blind_count_and_passes_a_sighted_one(self):
        self.assertEqual(self.blind("if size is None:\n    bad += 1\nif size is None or stop != RETURNED:\n"
                                    "    bad += 1\nif stop != 'stopped: the frame returned':\n    bad += 1\n"),
                         ['if size is None:'])

    def test_every_count_asks_the_stop_line_but_the_pinned_sites(self):
        found = {}
        for path in sorted((ROOT / 'tools/recomp').glob('*.py')):
            if path.name not in self.EXEMPT and (sites := self.blind(path.read_text())):
                found[path.name] = sites
        new = {name: sites for name, sites in found.items() if sorted(sites) != sorted(self.LEGACY.get(name, []))
               and not set(sites) <= set(self.LEGACY.get(name, []))}
        self.assertEqual(new, {}, 'a count that does not ask the stop line: test `stop != RETURNED` beside it')
        grown = {name: sites for name, sites in found.items() if len(sites) > len(self.LEGACY.get(name, []))}
        self.assertEqual(grown, {}, 'more blind counts than pinned')
        gone = {name: sites for name, sites in self.LEGACY.items() if len(found.get(name, [])) < len(sites)}
        self.assertEqual(gone, {}, 'a pinned site was mended: take it out of LEGACY')


if __name__ == '__main__':
    unittest.main()
