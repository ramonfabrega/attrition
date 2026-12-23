"""`tools/ledger.py` — the readings' ledger read for a lane (the pass of
2026-11-29, second; DECISIONS 165 §3).

On an authored ledger and an authored index:

(a) a row is open while its status reads `RATIFIED` and it is not
    paperwork; `BUILT`, `SETTLED` and a reading whose reach is not settled
    are not open;
(b) a listing range resolves to the function whose extent holds it, so a
    row that names no function is found by one — the Versailles row named
    a range alone, and a grep for `get_cost` would have missed it;
(c) an address finds the row whose listing holds it, in every spelling a
    lane writes one, and one outside every extent finds nothing;
(d) the brief's lines are the open count and one line a row;
(e) the repository's own ledger: the count its "Counts" section states is
    the count the tool parses, so a pass that strikes a row and leaves the
    count, or the other way round, is red;
(f) `--write-count` writes that sentence from the rows, once, and refuses a
    section that holds no such sentence, or two.
"""
import io
import re
import sys
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import ledger  # noqa: E402

LEDGER = '''# an authored ledger

## A-1, a fight

- **A-1 / the mark ignores a latch** — RATIFIED. Read at: fight (0x00500100), decompile :2-:9. theirs marks late. Ours (`orders/attack.rs:680-685`) marks early. Rule: mark late. Capture: unknown

- **A-1 / the target half** — BUILT `c47924746` (4785). Read at: do_attack (0x00500400):249. built against a dump. Capture: run1799

## A-3, a price

- **A-3 / the wonder's term** — RATIFIED, inert on disk. Read at: listing 500210-500230; `a_constant` +0x4dc. a holder pays less. Ours: absent. Rule: the step. Capture: unknown

- **A-3 / a doc fix** — RATIFIED, paperwork. Read at: as the row above. one sentence. Capture: —

- **A-4 / FABLE: a timing** — the reading RATIFIED; its reach NOT SETTLED. Read at: process (0x00500300), decompile :284. a scan not run. Capture: unknown

- **A-2 / FABLE: walls** — SETTLED, nothing to build. Read at: listing 500310-500320. nothing. Capture: none
'''

# Three functions: `fight` on 0x500100, `Type::get_cost` on 0x500200, `process` on 0x500300.
INDEX = ([0x500100, 0x500200, 0x500300, 0x500400],
         ['fight', 'Type::get_cost', 'process', 'do_attack'])


class Ledger(unittest.TestCase):
    def open_rows(self):
        return [r for r in ledger.rows(LEDGER, INDEX) if ledger.is_open(r)]

    def test_a_row_is_open_while_ratified_and_unbuilt(self):
        self.assertEqual(len(ledger.rows(LEDGER, INDEX)), 6)
        self.assertEqual([r['title'] for r in self.open_rows()],
                         ['the mark ignores a latch', "the wonder's term"])

    def test_a_listing_range_resolves_to_its_function(self):
        row = self.open_rows()[1]
        self.assertNotIn('get_cost', row['line'])
        self.assertEqual(row['functions'], ['Type::get_cost'])
        self.assertEqual(ledger.matching(self.open_rows(), 'get_cost'), [row])
        # With no index a range names no function, and the name finds nothing.
        bare = [r for r in ledger.rows(LEDGER) if ledger.is_open(r)]
        self.assertEqual(ledger.matching(bare, 'get_cost'), [])

    def test_an_address_finds_the_row_whose_extent_holds_it(self):
        rows = self.open_rows()
        for spelling in ('0x500220', '500220', 'Type::get_cost@00500220'):
            self.assertEqual([r['title'] for r in ledger.matching(rows, spelling)],
                             ["the wonder's term"], spelling)
        # A named function matches anywhere in its extent, by the index.
        self.assertEqual([r['title'] for r in ledger.matching(rows, '0x5001f0')],
                         ['the mark ignores a latch'])
        # Inside the function and outside the row's listing: not the row's.
        self.assertEqual(ledger.matching(rows, '0x500250'), [])
        # A built row's function is no open row's.
        self.assertEqual(ledger.matching(rows, 'do_attack'), [])

    def test_the_brief_s_lines_are_the_count_and_a_line_a_row(self):
        lines = ledger.desk(LEDGER, INDEX)
        self.assertEqual(lines[0], '2 open')
        self.assertEqual(lines[1], 'A-1 / the mark ignores a latch: fight; ours orders/attack.rs')
        self.assertEqual(lines[2], "A-3 / the wonder's term: Type::get_cost; ours no site named")

    def test_the_command_exits_one_on_a_term_no_open_row_names(self):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'ledger.md'
            f.write_text(LEDGER)
            index = Path(d) / 'INDEX.tsv'
            index.write_text(''.join(f'{a:08x}\t{n}\tfuncs/{n}.c\n' for a, n in zip(*INDEX)))
            out = io.StringIO()
            with redirect_stdout(out):
                code = ledger.main(['--ledger', str(f), '--index', str(index), '--count'])
            self.assertEqual((code, out.getvalue().strip()), (0, '2'))
            with redirect_stdout(io.StringIO()):
                self.assertEqual(ledger.main(['--ledger', str(f), '--index', str(index), 'get_cost']), 0)
                self.assertEqual(ledger.main(['--ledger', str(f), '--index', str(index), 'do_attack']), 1)

    def write_count(self, counts):
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            f = Path(d) / 'ledger.md'
            f.write_text(LEDGER + counts)
            with redirect_stdout(io.StringIO()), redirect_stderr(io.StringIO()):
                code = ledger.main(['--ledger', str(f), '--write-count'])
            return code, f.read_text().removeprefix(LEDGER)

    def test_the_count_s_sentence_is_written_from_the_rows_and_once(self):
        want = ("\n## Counts\n\n6 rows. Open: **2 open at the pass of 2026-12-22, second, less the rows struck since: "
                "A-1's one and A-3's one**. ~~9 open at the pass of 2026-12-21~~. Held to them.\n")
        for said in ("**5 open at the pass of 2026-12-22, second, less item 5550's one: A-16's one**",
                     "**5 open at the pass of 2026-12-22, second: A-16's five**",
                     '**2 open at the pass of 2026-12-22, second (A-1)**', '**7 open at the pass of 2026-12-22, second**'):
            before = f'\n## Counts\n\n6 rows. Open: {said}. ~~9 open at the pass of 2026-12-21~~. Held to them.\n'
            self.assertEqual(self.write_count(before), (0, want), said)
        self.assertEqual(self.write_count(want), (0, want))  # idempotent

    def test_a_count_with_no_sentence_or_two_is_refused_unwritten(self):
        one = '**5 open at the pass of today**'
        for counts in ('', '\n## Counts\n\nnone is open\n', f'\n## Counts\n\n{one}. {one}.\n', f'\n{one}\n'):
            self.assertEqual(self.write_count(counts), (2, counts), counts)

    def test_the_repository_s_sentence_can_be_written(self):
        text = ledger.LEDGER.read_text()
        new = ledger.with_count(text)
        self.assertEqual(ledger.with_count(new), new)
        self.assertEqual([r['line'] for r in ledger.rows(new)], [r['line'] for r in ledger.rows(text)])
        self.assertIsNotNone(re.search(r'\*\*(\d+) open at the pass', new[new.index('## Counts'):]))

    def test_the_repository_s_ledger_states_the_count_the_tool_parses(self):
        text = ledger.LEDGER.read_text()
        counts = text[text.index('## Counts'):]
        stated = re.search(r'\*\*(\d+) open at the pass', counts)
        self.assertIsNotNone(stated, 'the Counts section states "**<n> open at the pass"')
        parsed = sum(ledger.is_open(r) for r in ledger.rows(text))
        self.assertEqual(int(stated.group(1)), parsed)


if __name__ == '__main__':
    unittest.main()
