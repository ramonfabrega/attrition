"""`tools/leaf_moves.py` — a parted record's moves, a side (the pass of 2026-12-23, second).

The prints are made ones, in `print_ranges --rec`'s own words.
"""
import contextlib
import io
from pathlib import Path
import stat
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import leaf_moves  # noqa: E402


def record(state, who, ours, theirs, record=16):
    """One units record: `ours` and `theirs` are (x, damage, idle)."""
    out = []
    for rng, make in (('flags', lambda v: '[("flags", 1)]'),
                      ('who..y_internal', lambda v: f'[("who", {who}), ("o", {record}), ("x", {v[0]})]'),
                      ('myhits..launch_frames', lambda v: f'[("damage", {v[1]}), ("idle", {v[2]})]')):
        for side, v in (('ours', ours), ('original', theirs)):
            out.append(f'{state} units record {record}, {rng}, {side}: {make(v)}')
    return out


# Nation 0's record moves on ours alone at 11; `idle` moves on both, and
# nation 3's record of the same number stands whole.
MADE = [*record(10, 0, (5, 0, 7), (5, 0, 7)), *record(10, 3, (9, 0, 0), (9, 0, 0)),
        *record(11, 0, (6, 0, 8), (5, 0, 8)), *record(11, 3, (9, 0, 0), (9, 0, 0)),
        '11 units range 1, record 16, who..y_internal: x ours 6, original 5',
        '  who 0, unit slot 4, type 59, at (6, 7)',
        '1 ranges differ on states 10..=11']
X = ('who..y_internal', 1, 'x')
IDLE = ('myhits..launch_frames', 1, 'idle')


class Parse(unittest.TestCase):
    def test_a_nations_records_of_one_number_are_read_apart(self):
        p = leaf_moves.parse(MADE)
        self.assertEqual([r.who for r in p.states[10]], [0, 3])
        self.assertEqual(p.states[11][0].sides['ours'][X], 6)
        self.assertEqual(p.states[11][0].sides['original'][X], 5)

    def test_a_value_that_is_no_literal_is_kept_as_its_text(self):
        p = leaf_moves.parse(['10 units record 1, odd, ours: [("odd", NaN)]',
                              '10 units record 1, odd, original: [("odd", 1)]'])
        sides = p.states[10][0].sides
        self.assertEqual(sides['ours'], {('odd', 1, 'odd'): '[("odd", NaN)]'})
        self.assertEqual(sides['original'], {('odd', 1, 'odd'): [('odd', 1)]})

    def test_ranges_of_one_name_are_told_by_their_place(self):
        node = '10 units record 1, path[k], {}: [("to_x", {})]'
        p = leaf_moves.parse(['10 units record 1, flags, ours: [("flags", 1)]']
                             + [node.format(s, x) for x in (4, 5) for s in ('ours', 'original')])
        self.assertEqual(p.states[10][0].sides['ours'],
                         {('flags', 1, 'flags'): 1, ('path[k]', 1, 'to_x'): 4, ('path[k]', 2, 'to_x'): 5})

    def test_a_pairing_of_two_lengths_is_out_of_step(self):
        p = leaf_moves.parse(['10 units record 1, path[k], ours: [("to_x", 4)]',
                              '10 units record 1, path[k], original: [2, 0, 0, 0]'])
        self.assertEqual(p.states[10][0].out_of_step, 'path[k]')
        self.assertIn('OUT OF STEP from path[k]', '\n'.join(leaf_moves.report(p)))


class Moves(unittest.TestCase):
    def split(self, lines):
        a, b = (rs[0] for _, rs in sorted(leaf_moves.parse(lines).states.items()))
        return leaf_moves.split_moves(a, b)

    def test_a_move_one_side_makes_is_not_a_move_both_make(self):
        ours, theirs, unlike, same = self.split(MADE)
        self.assertEqual(ours, [(X, (5, 6), None)])
        self.assertEqual((theirs, unlike), ([], []))
        self.assertEqual(same, [(IDLE, (7, 8), (7, 8))])

    def test_the_originals_own_move_and_two_unlike_ones(self):
        ours, theirs, unlike, same = self.split(
            record(10, 0, (5, 0, 7), (5, 0, 7)) + record(11, 0, (6, 0, 7), (4, 3, 7)))
        self.assertEqual((ours, same), ([], []))
        self.assertEqual(theirs, [(('myhits..launch_frames', 1, 'damage'), None, (0, 3))])
        self.assertEqual(unlike, [(X, (5, 6), (5, 4))])


class Report(unittest.TestCase):
    def test_the_order_is_differs_then_one_sided_then_the_count(self):
        out = leaf_moves.report(leaf_moves.parse(MADE))
        text = '\n'.join(out)
        at = [out.index(row) for row in (
            '    who..y_internal: x ours 6 | theirs 5',
            '    OURS ALONE who..y_internal: x 5 -> 6',
            '  10 -> 11 units 16 who 0: 1')]
        self.assertEqual(at, sorted(at))
        self.assertNotIn('idle', text, 'a move both make is counted, not listed')
        both = '\n'.join(leaf_moves.report(leaf_moves.parse(MADE), both=True))
        self.assertIn('myhits..launch_frames: idle 7 -> 8', both)

    def test_who_keeps_one_nations_record(self):
        out = '\n'.join(leaf_moves.report(leaf_moves.parse(MADE), who=3))
        self.assertNotIn('who 0', out)
        self.assertNotIn('ALONE', out)

    def test_an_absent_side_is_said_and_makes_no_moves(self):
        lines = record(10, 0, (5, 0, 7), (5, 0, 7)) + [
            l for l in record(11, 0, (6, 0, 7), (6, 0, 7)) if ', original:' not in l]
        out = '\n'.join(leaf_moves.report(leaf_moves.parse(lines)))
        self.assertIn('units 16 who 0: no value for original', out)
        self.assertIn('a side is absent', out)
        self.assertNotIn(' ALONE ', out)

    def test_a_record_ours_alone_holds_is_named(self):
        lines = record(10, 0, (5, 0, 7), (5, 0, 7)) + [
            '11 units range 40, record 16, flags: 1 bytes in ours alone',
            '11 units range 41, record 16, who..y_internal: 15 bytes in ours alone',
            '11 units range 90, record 17, flags: 1 bytes in ours alone']
        out = leaf_moves.report(leaf_moves.parse(lines))
        self.assertIn('  units 16 #1: in ours alone, 2 ranges in ours alone', out)
        self.assertNotIn('units 17', '\n'.join(out), 'a record not asked for')


# The record's rows the naming needs, in the export's own form; the middle
# is one array, so that the span is whole.
TYPES = '''struct /rise.pdb/Other  // size 0x4
  +0x0     int                                      who

struct /rise.pdb/LeaderData  // size 0x6ee4
  +0x4     int                                      leader_flags2
  +0x8     int                                      who
  +0xc     uchar[4946]                              middle
  +0x135e  ushort[64]                               reg_docks
  +0x13de  short[2][3]                              grid
  +0x13ea  PtrArray<Guy>                            guys
  +0x13ee  uchar                                    ally_mask
'''


class Named(unittest.TestCase):
    """A byte inside a span gets its field's name (row 2029's byte 4964)."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.path = Path(self.dir.name) / 'types.txt'
        self.path.write_text(TYPES)
        self.types = leaf_moves.Types(self.path)

    def tearDown(self):
        self.dir.cleanup()

    def test_row_2029s_byte_4964_is_reg_docks_7(self):
        line = ('11150 leaders range 1, record 0, who..ally_mask: '
                'bytes (ours|original) 4964: 0x00|0x01')
        out = leaf_moves.report(leaf_moves.parse([line], self.types), types=self.types)
        self.assertIn('  11150 leaders 0, who..ally_mask byte 4964 is reg_docks[7]: '
                      'ours 0x00 | theirs 0x01', out)

    def test_a_byte_past_a_fields_first_and_one_no_field_holds(self):
        name = lambda k: self.types.name('leaders', 'who..ally_mask', k)  # noqa: E731
        self.assertEqual(name(4965), 'reg_docks[7] byte 1')
        self.assertEqual(name(0x13de - 8 + 8), 'grid[1][1]', 'row major')
        self.assertIsNone(name(0x13ea - 8), 'a type of no known width is not guessed at')
        self.assertIsNone(self.types.name('deaths', 'who..ally_mask', 0), 'a span not listed')

    def test_a_whole_span_is_read_as_its_fields(self):
        size = 0x13ef - 8
        ours, theirs = [0] * size, [0] * size
        theirs[4964] = 1
        row = '10 leaders record 0, who..ally_mask, {}: {}'
        p = leaf_moves.parse([row.format('ours', ours), row.format('original', theirs)], self.types)
        sides = p.states[10][0].sides
        self.assertEqual(leaf_moves.apart(sides['ours'], sides['original']),
                         [('who..ally_mask', 1, 'reg_docks[7]')])
        short = leaf_moves.parse([row.format('ours', ours[:-1])], self.types)
        self.assertIn(('who..ally_mask', 1, 'byte 0'), short.states[10][0].sides['ours'],
                      'a range of another length is left to its bytes')


class Main(unittest.TestCase):
    def main(self, *argv):
        out, err = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(err):
            code = leaf_moves.main([str(a) for a in argv])
        return code, out.getvalue(), err.getvalue()

    def test_the_driven_form_refuses_an_unbuilt_printer_and_names_the_build(self):
        with tempfile.TemporaryDirectory() as d:
            code, _, err = self.main('--run', '--bin', f'{d}/none', 'i', 'g', 't', '11', 'units:16')
        self.assertEqual(code, 2)
        self.assertIn(leaf_moves.BUILD, err)

    def test_the_driven_form_runs_three_states_a_record(self):
        with tempfile.TemporaryDirectory() as d:
            fake = Path(d) / 'print_ranges'
            made = Path(d) / 'made'
            made.write_text('\n'.join([*MADE, '11 units original range 9: 1 bytes in the original alone, x']))
            fake.write_text(f'#!/bin/sh\necho "$@" >> {d}/calls\ncat {made}\nexit 1\n')
            fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
            code, out, _ = self.main('--run', '--bin', fake, 'i', 'g', 't', '11', 'units:16', 'units:2')
            calls = (Path(d) / 'calls').read_text().splitlines()
        self.assertEqual(code, 0)
        self.assertEqual(calls, ['i g t 9 11 --rec units:16', 'i g t 9 11 --rec units:2'])
        self.assertIn('units: 1 ranges in the original alone', out, 'said by both runs, counted once')

    def test_a_failed_printer_and_an_empty_print_are_refused(self):
        with tempfile.TemporaryDirectory() as d:
            fake = Path(d) / 'print_ranges'
            fake.write_text('#!/bin/sh\necho no such take >&2\nexit 2\n')
            fake.chmod(fake.stat().st_mode | stat.S_IXUSR)
            code, _, err = self.main('--run', '--bin', fake, 'i', 'g', 't', '11', 'units:16')
            self.assertEqual((code, 'no such take' in err), (2, True))
            empty = Path(d) / 'empty'
            empty.write_text('0 ranges differ on states 1..=3\n')
            self.assertEqual(self.main(empty)[0], 2)


if __name__ == '__main__':
    unittest.main()
