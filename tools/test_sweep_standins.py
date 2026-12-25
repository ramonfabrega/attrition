"""`tools/sweep_standins.py` — a sweep's own writes and the names its views read under.

The sweeps are made ones, and the last class holds the lister to the Rust
guard's own list (`crates/sim/src/sweep_guard.rs`).
"""
import contextlib
import io
from pathlib import Path
import re
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import sweep_standins as st  # noqa: E402

HELPERS = '''fn rd(m: &[u8], off: usize) -> i32 {
    i32::from_le_bytes(m[off..off + 4].try_into().unwrap())
}
fn wr(m: &mut [u8], off: usize, v: i32) {
    m[off..off + 4].copy_from_slice(&v.to_le_bytes());
}
'''
# Item 5628's shape and item 5629's, in one made sweep.
MADE = '//! `Army::find_it@006f58b0` under the emulator.\n' + HELPERS + '''
struct V<'a> { m: &'a [u8], p: &'a [Vec<u8>], log: Vec<String> }
impl ArmyView for V<'_> {
    fn who(&self) -> i32 { rd(self.m, 0x94) }
    // record: ArmyData
    fn num_standard(&self, s: usize) -> i32 { rd(&self.p[s], 0x14) }
    fn unsaid(&self, s: usize) -> i32 { rd(&self.p[s], 0x18) }
    fn note(&mut self) { self.log[0] = "m".into(); }
}
fn t() {
    wr(m, 0x10, -1); // the port never does
    let k = Knobs { width: rd(&c[0], 0x18) };
    // port: Sim::do_it: +0x20 +0x24 -- why
    // it is so
    wr(m, 0x20, 1);
    p[2][0x24..0x28].copy_from_slice(&v);
    crate::go(rd(m, 0x30));
}
'''
TYPES = '''struct /rise.pdb/ArmyData  // size 0x98
  +0x0     short                                    valid
  +0x14    int                                      num_captains
  +0x18    int                                      num_standard
  +0x94    short                                    who

struct /rise.pdb/UnitData  // size 0x158
  +0x48    int                                      collide_frame

struct /rise.pdb/ObjectData  // size 0x50
  +0x20    int                                      myhits
'''


class Writes(unittest.TestCase):
    def runs(self, text):
        src = st.Source('made.rs', text)
        return [([w[3] for w in r], st.annotation(src, r)) for r in st.runs(src)]

    def test_a_bare_write_and_an_annotated_run(self):
        self.assertEqual(self.runs(MADE), [
            (['+0x10'], None),
            (['+0x20', '+0x24'], ('Sim::do_it', ['+0x20', '+0x24'], 'why it is so'))])

    def test_what_is_no_write_of_a_window(self):
        self.assertEqual(self.runs(HELPERS + 'self.log[k] = v; w.good[1] = 2; if m[4] == 5 {} f[1] = "*";'
                                   ' // wr(m, 0x10, 1);\n'), [])

    def test_offsets_are_spelled_one_way(self):
        self.assertEqual(self.runs('wr(&mut p[1], 8 * n as usize + 4, x); self.w32(node + 4, 0); m[40] |= 4;'),
                         [(['+8*n+4', '+node+4', '+0x28'], None)])


class Names(unittest.TestCase):
    def test_methods_and_fields_are_named_and_the_rest_counted(self):
        found, unnamed = st.names(st.Source('made.rs', MADE))
        self.assertEqual([(n, off, struct) for _, n, _, off, struct in found],
                         [('who', '+0x94', 'Army'), ('num_standard', '+0x14', 'ArmyData'),
                          ('unsaid', '+0x18', ''), ('width', '+0x18', '')])
        self.assertEqual(unnamed, 1)

    def test_a_record_is_read_through_its_base(self):
        t = st.Types(TYPES)
        self.assertEqual(t.name('Army', 0x18), 'num_standard')
        self.assertEqual(t.name('ArmyData', 0x15), 'num_captains+0x1')
        self.assertEqual(t.name('Unit', 0x20), 'myhits')
        self.assertEqual(t.name('Nothing', 0), '')

    def test_num_standard_over_num_captains_differs(self):
        self.assertFalse(st.alike('num_standard', 'num_captains'))
        self.assertTrue(st.alike('army_captains', 'num_captains'))


class Main(unittest.TestCase):
    def run_main(self, *args, types=TYPES):
        with tempfile.TemporaryDirectory() as d:
            made, ty = Path(d) / 'made.rs', Path(d) / 'types.txt'
            made.write_text(MADE)
            if types:
                ty.write_text(types)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                code = st.main([str(made), '--types', str(ty), *args])
            return code, out.getvalue()

    def test_the_swapped_name_is_the_one_that_differs(self):
        code, out = self.run_main('--differ')
        self.assertEqual(code, 0)
        self.assertEqual(out.count('made.rs:'), 1)
        self.assertIn('num_standard  self.p[s]  ArmyData.num_captains  differ', out)

    def test_without_the_export_it_says_so_and_lists(self):
        code, out = self.run_main(types='')
        self.assertEqual(code, 0)
        self.assertIn('no type records at', out)
        self.assertIn('+0x10  m  no `// port:` comment', out)


class TheTree(unittest.TestCase):
    """The lister and the Rust guard are two scanners of one shape."""

    def test_the_unannotated_runs_are_the_guards_unread(self):
        guard = (st.ROOT / 'crates/sim/src/sweep_guard.rs').read_text()
        listed = guard[guard.index('const UNREAD'):guard.index('const NOT_WINDOWS')]
        unread = {(f, o): int(n) for f, o, n in
                  re.findall(r'\(\s*"(\w+\.rs)",\s*"(\+[^"]*)",\s*(\d+),', listed)}
        bare, read = {}, 0
        for path in sorted(st.SWEEP.glob('*.rs')):
            if path.name == 'support.rs':
                continue
            src = st.Source(path.name, path.read_text())
            for run in st.runs(src):
                read += 1
                offs = ' '.join(dict.fromkeys(w[3] for w in run))
                note = st.annotation(src, run)
                if note is None:
                    bare[path.name, offs] = bare.get((path.name, offs), 0) + 1
                else:
                    self.assertEqual(' '.join(note[1]), offs, path.name)
        self.assertGreater(read, 165)
        self.assertEqual(bare, unread)

    def test_the_names_that_are_no_window_are_the_guards(self):
        guard = (st.ROOT / 'crates/sim/src/sweep_guard.rs').read_text()
        listed = guard[guard.index('const NOT_WINDOWS'):]
        listed = listed[listed.index('= &['):listed.index('];')]
        self.assertEqual(set(re.findall(r'"(\w+)"', listed)), st.NOT_WINDOWS)


if __name__ == '__main__':
    unittest.main()
