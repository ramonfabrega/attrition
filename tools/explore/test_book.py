"""book.py: a booking swaps one item's paragraph and touches no other.

The case is the tranche of 2026-11-26's: a hand-rolled booking matched an
item's end by its stop sentence, the sentence was wrapped across two lines
in that paragraph and whole in the next, and the next item left with it.
"""
import contextlib
import difflib
import io
import os
import re
import shlex
import struct
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import book  # noqa: E402

QUEUE = """# The queue

Parity held out, sixth: first partings 7675 whole 3690 whole now
Other: 3690 stands here too

## The queue

4723. **Row 133's units from 3633** (a rules item). It builds the refusal. It stops when two landings
running move no column.

4726. **Row 83's groups from 3754** (a rules item). It builds the bell. It stops when two landings running move no column.

4671. **Row 53's leaders from 3716** (a rules item). The leaf is on disk.

## How to maintain this file

- A line: 32 of 32 live areas of the strip and the bar are drawn; 0 takes the mouse unseen and 0 act unseen.
"""
AREAS = '32 of 32 live areas of the strip and the bar are drawn; 0 takes the mouse unseen and 0 act unseen'
AREAS_TABLE = ('# x\n\n### 145.5 Coverage\n\n| # | area | ours | by |\n|---|---|---|---|\n'
               + ''.join(f'| {n} | area {n} | drawn | x |\n' for n in range(1, 33)))

NEW = """4728. **Row 133's units from 3690** (a rules item). Item 4723 built the refusal. It stops when two
landings running move no column.
"""


def no_archive(case, home, **env):
    """A HOME of the case's own: no export and no packets under it."""
    patch = mock.patch.dict(os.environ, {**env, 'HOME': str(home)})
    patch.start()
    case.addCleanup(patch.stop)
    os.environ.pop('RON_GOLDEN_DIR', None)


class Book(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.queue = Path(self.dir.name) / 'QUEUE.md'
        self.queue.write_text(QUEUE)
        self.new = Path(self.dir.name) / 'new.md'
        self.new.write_text(NEW)
        # The fixture's queue is held to a tree of its own: against the real
        # one, a battery at its trigger would refuse every booking here.
        self.tree = Path(self.dir.name) / 'tree'
        write_tree(self.tree)
        no_archive(self, self.dir.name)

    def tearDown(self):
        self.dir.cleanup()

    def run_book(self, *argv):
        return book.main(['--queue', str(self.queue), '--tree', str(self.tree), *argv])

    def test_a_wrapped_stop_sentence_takes_no_second_item(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new)), 0)
        after = self.queue.read_text()
        self.assertEqual(book.numbers(after), [4728, 4726, 4671])
        self.assertIn("4726. **Row 83's groups from 3754**", after)
        self.assertEqual(book.items(after)[4726], book.items(QUEUE)[4726])
        self.assertNotIn('4723. **', after)

    def test_the_new_item_goes_where_it_is_told(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--after', '4726'), 0)
        self.assertEqual(book.numbers(self.queue.read_text()), [4726, 4728, 4671])
        self.queue.write_text(QUEUE)
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--before', '4671'), 0)
        self.assertEqual(book.numbers(self.queue.read_text()), [4726, 4728, 4671])

    def test_an_item_leaves_with_no_successor(self):
        self.assertEqual(self.run_book('4726'), 0)
        self.assertEqual(book.numbers(self.queue.read_text()), [4723, 4671])

    def test_a_line_s_words_are_replaced_once(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new),
                                       '--line', '7675 whole 3690 whole now', '7675 whole 3739 whole now'), 0)
        after = self.queue.read_text()
        self.assertIn('first partings 7675 whole 3739 whole now', after)
        self.assertIn('Other: 3690 stands here too', after)

    def test_words_that_stand_twice_are_refused_and_nothing_is_written(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--line', '3690', '3739'), 2)
        self.assertEqual(self.queue.read_text(), QUEUE)

    def test_words_that_do_not_stand_are_refused(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--line', 'no such words', 'x'), 2)
        self.assertEqual(self.queue.read_text(), QUEUE)

    def test_an_item_that_is_not_live_is_refused(self):
        self.assertEqual(self.run_book('4999', '--with', str(self.new)), 2)
        self.assertEqual(self.queue.read_text(), QUEUE)

    def test_a_number_already_live_is_refused(self):
        self.new.write_text(NEW.replace('4728.', '4671.'))
        self.assertEqual(self.run_book('4723', '--with', str(self.new)), 2)
        self.assertEqual(self.queue.read_text(), QUEUE)

    def test_a_successor_that_is_not_an_item_is_refused(self):
        self.new.write_text('Row 133 goes on.\n')
        self.assertEqual(self.run_book('4723', '--with', str(self.new)), 2)
        self.assertEqual(self.queue.read_text(), QUEUE)

    def test_a_dry_run_writes_nothing(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--dry-run'), 0)
        self.assertEqual(self.queue.read_text(), QUEUE)


# --- The three slips of the tranche of 2026-12-20 (the pass of 2026-12-28) ---
#
# Each was caught by a paperwork guard only after its booking commit, and
# each cost a red gate or a fix-forward commit: an item minted at ten lines
# (`ec15b46e0`), the `Checksum:` line's packets left at 193 when a lane's
# packet took the census to 194 (the same commit), and the lanes line grown
# past "The queue"'s byte ceiling by booking parentheticals (`ddc65a9b5`).
# `book.py` refuses each before it writes, reading every bound and pin from
# the Rust that holds it.

REAL_HOME = os.environ['HOME']
GUARD = book.ROOT / 'crates' / 'sim' / 'src' / 'docs_guard.rs'

CHECKSUM_RS = """pub const CHECKSUM_REPRODUCED: (usize, usize) = (15, 15);
pub const CHECKSUM_PACKET: (&str, i64, u64) = ("run1562", 91, 3201);
/// a comment that names CHECKSUM_STATE
pub const CHECKSUM_STATE: (usize, usize, u64, u64) = (9, 12, 425_499, 425_499);
"""

NOT_HELD_FIRST = 2000


def packets_rs():
    """A `packets.rs` whose tables fill the census below: the held in their
    macros, as the tree writes them, and the test's own body from the tree."""
    def macro(name, runs):
        return f'{name}! {{\n    // ("run9", 9) is a comment\n    a: b => [' + ', '.join(f'("run{r}", {r})' for r in runs) + '];\n}\n'
    src = (book.ROOT / book.PACKETS_RS).read_text()
    test = src[src.index(f'fn {book.PACKET_GUARD}('):].split('\n}\n', 1)[0] + '\n}\n'
    rows = ''.join(f'    ("run{r}", {r}, "why \\\n      not"),\n' for r in range(NOT_HELD_FIRST, NOT_HELD_FIRST + 84))
    return (PACKETS_HEAD + macro('held_packets', range(100, 187)) + macro('held_chapters', range(200, 207)).replace('"run206"', '"ch94p"')
            + macro('held_melees', range(300, 312)) + 'pub(super) const MINTED: (&str, i64) = ("run1562", 91);\n'
            + 'pub(super) const TAKES_HELD: &[(&str, i64, &str, i64)] = &[("run400", 1, "a", 2), ("run401", 1, "a", 2), '
            '("run402", 1, "a", 2)];\n' + f'pub(super) const NOT_HELD: &[(&str, i64, &str)] = &[\n{rows}];\n' + test)


PACKETS_HEAD = """const CENSUS: (usize, usize, usize, usize, usize, usize, usize) = (194, 87, 7, 12, 1, 3, 84);
pub(crate) const PACKETS_SCORE: (usize, usize, usize) = (107, 1053, 1053);
pub(crate) const PACKETS_ON_DISK: usize = CENSUS.0;
"""

CHECKSUM_LINE = ('Checksum: instrument 15 of 15 lines (run1562 f91) · state 9 of 12 lines, 425,499 of 425,499 '
                 'bytes · packets 107 of {} · lines 1,053 of 1,053')

LANES = "**The lanes** (who is seated and what a freed seat takes): every seat free."


def git_has(rev):
    return subprocess.run(['git', 'cat-file', '-e', f'{rev}^{{commit}}'], cwd=book.ROOT,
                          capture_output=True).returncode == 0


DECISIONS = """# Decisions

## Index

- 1 standing — The first
- 2 amended by 3 — The second
- 3 standing — The third

## 1. The first

## 2. The second

## 3. The third
"""


def ledger(windows):
    """A `tools/gamelog/captures.txt` of `(run, mapstyle, lo, hi)` stanzas."""
    return '\n'.join(f'run: {r}\nmapstyle: {m}\nframe_window: {lo} {hi}\n' for r, m, lo, hi in windows)


# Forty windows on a map no fixture item books, and run999's on Great Lakes.
CAPTURES = ledger([(100 + i, 3, 0, 10) for i in range(40)] + [(999, 14, 5000, 6000)])


# The runs' ledger: run1562 is the `Checksum:` line's packet, run999 the
# captures fixture's, which items name; the rest are the packets' tables'.
RUNS = ('# Runs\n\n## run999 — a fixture\n\n## run1562 — the packet\n\n## run1579 — a minted packet\n'
        + ''.join(f'\n## run{r} — a photograph\n' for r in range(NOT_HELD_FIRST, NOT_HELD_FIRST + 84)))


# Two batteries, the first closed; the second's rows are `whole` games whole
# and the rest parted, and the queue's `successor_owed` and seats are real.
def score(whole, states=6001):
    parted = '[1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12]'
    first = '&[]' if whole else '&[("units", (2990, Some(3067758760), 2623096745))]'
    return ('Some(FirstScore { last: None, found: Score { states: %d, agreed: %s, first: &[("units", (9, None, 1))], '
            'over: None }, moved: Some(Score { states: %d, agreed: %s, first: %s, over: None }) }),'
            % (states, parted, states, f'[{states}; 12]' if whole else parted, first))


def batteries(whole, taken=8):
    """A `held_out.rs`: the guards' own functions from the tree, over two
    batteries, the second with `whole` rows whole of `taken`."""
    src, out = (book.ROOT / book.HELD_OUT_RS).read_text(), []
    for name in ('successor_owed', 'successor_unseated', *book.BATTERY_GUARDS):
        out.append(src[src.index(f'    fn {name}('):].split('\n    }\n', 1)[0] + '\n    }\n')
    rows = [score(k < whole) for k in range(taken)] + ['None,'] * (8 - taken)
    return '\n'.join([
        'pub(crate) const SCORES: [Option<FirstScore>; 8] = [', *[score(True)] * 8, '];',
        'pub(crate) const SCORES_SECOND: [Option<FirstScore>; 8] = [', *rows, '];',
        'pub(crate) const FIRST: Battery = Battery { label: "a", scores: &SCORES, line: L };',
        'pub(crate) const SECOND: Battery = Battery { label: "b", scores: &SCORES_SECOND, line: L };',
        'pub(crate) const BATTERIES: &[&Battery] = &[', '    &FIRST,', '    &SECOND,', '];',
        'pub(crate) const SPENT: &[&Battery] = &[&FIRST];', 'pub(crate) const WHOLE_AS_FOUND: &[&Battery] = &[];',
        '    const SUCCESSOR_AT: usize = 4;', '    const PARITY_SEATS: usize = 2;',
        '    const ORDINALS: [&str; 3] = ["first", "second", "third"];', *out])


def write_tree(tree):
    """The files a booking is held to: the real guards (`docs_guard.rs`,
    `release_gate.py` and its test, `queueledger.py`), and a packet census,
    a decisions ledger, a captures ledger and a runs ledger of their own."""
    for rel, text in ((book.GUARD, GUARD.read_text()),
                      ('crates/rondata/src/checksum.rs', CHECKSUM_RS),
                      (book.PACKETS_RS, packets_rs()),
                      (book.CORPUS_RS, (book.ROOT / book.CORPUS_RS).read_text()),
                      (book.FRAMES_RS, 'pub(in crate::diff) const MINTED_PACKETS: &[(&str, &str, i64, &[PacketRow])] = '
                                       '&[("run1579", "rontrace-run1579.log", 1, &[])];\n'),
                      ('tools/release_gate.py', (book.ROOT / 'tools' / 'release_gate.py').read_text()),
                      ('tools/explore/test_release_gate.py', (book.ROOT / book.GATE_TEST).read_text()),
                      (book.LEDGER_PY, (book.ROOT / book.LEDGER_PY).read_text()),
                      ('docs/DECISIONS.md', DECISIONS),
                      ('docs/CLIENT_INPUT.md', AREAS_TABLE),
                      ('docs/TRACKS.md', f'{AREAS}\n'),
                      ('docs/RUNS.md', RUNS),
                      (book.BLIND_RS, (book.ROOT / book.BLIND_RS).read_text()),
                      (book.HELD_OUT_RS, batteries(0)),
                      ('tools/gamelog/captures.txt', CAPTURES)):
        (tree / rel).parent.mkdir(parents=True, exist_ok=True)
        (tree / rel).write_text(text)


class Bounds(unittest.TestCase):
    """The tree a booking is checked against is a directory of the Rust that
    holds the bounds and pins: the real guard, and a packet census of its own."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        d = Path(self.dir.name)
        self.tree = d / 'tree'
        write_tree(self.tree)
        # No export under this HOME: the names check says so and refuses nothing.
        no_archive(self, d)
        self.queue = d / 'QUEUE.md'
        self.base = QUEUE.replace('Other: 3690 stands here too\n',
                                  'Other: 3690 stands here too\n' + CHECKSUM_LINE.format(194) + '\n')
        self.base = self.base.replace('## The queue\n\n', f'## The queue\n\n{LANES}\n\n')
        self.queue.write_text(self.base)
        self.new = d / 'new.md'
        self.new.write_text(NEW)

    def tearDown(self):
        self.dir.cleanup()

    def run_book(self, *argv):
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = book.main(['--queue', str(self.queue), '--tree', str(self.tree), *argv])
        return code, err.getvalue()

    def test_the_fixture_books(self):
        self.assertEqual(self.run_book('4723', '--with', str(self.new))[0], 0)

    # (1) the item cap and the item count cap

    def test_an_item_over_the_line_cap_is_refused(self):
        self.new.write_text('4728. **Nine lines**\n' + ''.join(f'line {i}\n' for i in range(2, 10)))
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('item 4728 is 9 lines', err)
        self.assertIn('ITEM_LINES = 8', err)
        self.assertIn('docs_guard.rs:', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_an_item_at_the_line_cap_books(self):
        self.new.write_text('4728. **Eight lines**\n' + ''.join(f'line {i}\n' for i in range(2, 9)))
        self.assertEqual(self.run_book('4723', '--with', str(self.new))[0], 0)

    def test_a_queue_over_the_item_cap_is_refused_and_the_cap_is_the_guard_s(self):
        guard = self.tree / book.GUARD
        guard.write_text(guard.read_text().replace('const OPEN_ITEMS: usize = 18;', 'const OPEN_ITEMS: usize = 3;'))
        self.new.write_text(NEW + '\n4729. **A second successor** (a rules item).\n')
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('4 open items', err)
        self.assertIn('OPEN_ITEMS = 3', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_an_unreadable_bound_fails_loudly(self):
        guard = self.tree / book.GUARD
        guard.write_text(guard.read_text().replace('const ITEM_LINES: usize = 8;', ''))
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('ITEM_LINES', err)
        self.assertIn('cannot read', err)
        self.assertEqual(self.queue.read_text(), self.base)

    # (3) the lanes line under "The queue"'s byte ceiling

    def test_a_lanes_line_over_its_section_s_byte_ceiling_is_refused(self):
        grown = LANES + ' (a booking parenthetical)' * 100
        code, err = self.run_book('4723', '--with', str(self.new), '--line', LANES, grown)
        self.assertEqual(code, 2, err)
        self.assertIn('"The queue"', err)
        self.assertIn('QUEUE_SECTION_BYTES', err)
        self.assertIn('2,500', err)
        self.assertIn('**The lanes**', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_an_item_s_own_bytes_are_not_its_section_s(self):
        self.new.write_text('4728. **Long** ' + 'x' * 4000 + '\n')
        self.assertEqual(self.run_book('4723', '--with', str(self.new))[0], 0)

    # (3b) the section whole: the bound that bound gate-5670

    def test_a_section_over_its_whole_ceiling_is_refused_with_its_bytes(self):
        self.new.write_text('4728. **Long** ' + 'x' * 16000 + '\n')
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertRegex(err, r'"The queue" would hold 1[67],\d{3} bytes whole')
        self.assertIn('SECTION_CEILING = 16,000', err)
        self.assertIn('a_section_over_the_ceiling_may_not_grow', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_the_ceiling_is_the_guard_s_own(self):
        guard = self.tree / book.GUARD
        moved = guard.read_text().replace('const SECTION_CEILING: usize = 16_000;', 'const SECTION_CEILING: usize = 400;')
        guard.write_text(moved)
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('SECTION_CEILING = 400', err)
        # A pinned section is held to its row, and a rule that changed shape refuses.
        guard.write_text(moved.replace('const OVER: &[(&str, &str, usize)] = &[',
                                       'const OVER: &[(&str, &str, usize)] = &[("QUEUE.md", "The queue", 9_000),'))
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--dry-run')[0], 0)
        guard.write_text(moved.replace('if size > bound {', 'if size >= bound {'))
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('the guard changed', err)

    def test_the_bytes_are_counted_as_the_rust_counts_its_own_cases(self):
        # `struck_text_is_not_counted_against_a_section`'s five texts, read from the guard.
        body, _ = book.rust_fn(book.Tree(), book.GUARD, 'struck_text_is_not_counted_against_a_section')
        texts = {k: book.unescape(v) for k, v in re.findall(r'let (\w+) = "((?:\\.|[^"\\])*)";', body)}
        self.assertEqual(sorted(texts), ['live', 'multi', 'struck', 'unpaired'])
        size = {k: [n for _, n in book.sections_whole(v)] for k, v in texts.items()}
        self.assertEqual(size['live'], [0, len('## A\n\nthe claim stands here\n\n'), len('## B\n\nanother\n')])
        self.assertEqual(size['struck'][1], size['live'][1] + 4 + len(' **struck**') - len('the claim stands here'))
        self.assertEqual(size['struck'][2], size['live'][2])
        self.assertEqual(size['multi'][1:], [len('## A\n\n~~\n\n') + 2, len('## B\n\n~~~~\n')])
        self.assertEqual(size['unpaired'][1:], [len('## A\n\n~~never closed\nmore live text\n\n'),
                                                len('## B\n\n~~~~ live\n')])

    @unittest.skipUnless(git_has('f484b06dc'), 'the tranche of 2026-12-27 is not in this clone')
    def test_book_5670_s_queue_is_refused_at_16_007(self):
        out = book.section_refusals(show('f484b06dc'), book.Tree(rev='f484b06dc'))
        self.assertEqual(len(out), 1, out)
        self.assertIn('"The queue" would hold 16,007 bytes whole', out[0])

    # (2) a score line the tree's pins have moved

    def test_a_checksum_line_the_census_moved_is_refused(self):
        self.base = self.base.replace(CHECKSUM_LINE.format(194), CHECKSUM_LINE.format(193))
        self.queue.write_text(self.base)
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2, err)
        self.assertIn('`Checksum:`', err)
        self.assertIn('packets 107 of 193', err)
        self.assertIn('packets 107 of 194', err)
        self.assertIn('PACKETS_ON_DISK', err)
        self.assertIn('CENSUS (crates/rondata/src/diff/checksum_lines/packets.rs:1)', err)
        self.assertIn("--line 'Checksum:", err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_a_booking_that_moves_the_line_with_the_census_books(self):
        self.base = self.base.replace(CHECKSUM_LINE.format(194), CHECKSUM_LINE.format(193))
        self.queue.write_text(self.base)
        code, err = self.run_book('4723', '--with', str(self.new),
                                  '--line', 'packets 107 of 193', 'packets 107 of 194')
        self.assertEqual(code, 0, err)

    def test_check_mode_books_nothing_and_refuses_the_same(self):
        self.assertEqual(self.run_book('--check')[0], 0)
        self.queue.write_text(self.base.replace(CHECKSUM_LINE.format(194), CHECKSUM_LINE.format(195)))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('packets 107 of 195', err)


@unittest.skipUnless(git_has('594ec5409'), 'the history is not in this clone')
class GatedQueue(unittest.TestCase):
    """The renderings are the Rust guards': on a tip gated whole (`594ec5409`,
    the handoff of 2026-12-20, third) every checked line is its pins exactly
    and nothing is refused. A format the Rust changes and this does not
    shows here, at a fixed revision, rather than on a lane whose queue
    lines are the driver's to write."""

    EVERY_LINE = ['Blind:', 'Census:', 'Checksum:', 'Client fidelity:', 'Clock:', 'Endpoint', 'Held-out:', 'Hud:',
                  'Lobby:', 'Mapgen:', 'Play:', 'Renderer:', 'Rubric:', 'Scoreboard:', 'Start:', 'Structure:']

    def test_the_gated_tip_passes_and_every_line_is_read(self):
        tree = book.Tree(rev='594ec5409')
        text = tree.read('docs/QUEUE.md')
        self.assertEqual(book.refusals(text, tree), [])
        self.assertEqual(sorted(book.checked_lines(text, tree)), self.EVERY_LINE)

    def test_the_tranche_of_1221_s_gated_tip_passes_and_every_line_is_read(self):
        # The pass of 1230's lines (pass 1230): its tip was gated whole.
        if not git_has('96e087954'):
            self.skipTest('the tranche of 2026-12-21 is not in this clone')
        tree = book.Tree(rev='96e087954')
        text = tree.read('docs/QUEUE.md')
        self.assertEqual(book.refusals(text, tree), [])
        self.assertEqual(sorted(book.checked_lines(text, tree)), self.EVERY_LINE)


class Replay(unittest.TestCase):
    """Each slip of the tranche of 2026-12-20, replayed from git: the queue
    as it stood wrong, against its own tree, is refused; the fix is not."""

    def check(self, rev):
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = book.main(['--check', '--rev', rev])
        return code, err.getvalue()

    def setUp(self):
        if not (git_has('ec15b46e0') and git_has('ddc65a9b5')):
            self.skipTest('the tranche of 2026-12-20 is not in this clone')

    def test_slip_one_item_5449_minted_at_ten_lines(self):
        code, err = self.check('ec15b46e0^')
        self.assertEqual(code, 2, err)
        self.assertIn('item 5449 is 10 lines', err)
        self.assertNotIn('item 5449 is', self.check('ec15b46e0')[1])

    def test_slip_two_the_checksum_line_missed_run2822_s_packet(self):
        code, err = self.check('ec15b46e0^')
        self.assertEqual(code, 2, err)
        self.assertIn('packets 107 of 193', err)
        self.assertIn('packets 107 of 194', err)
        self.assertNotIn('`Checksum:`', self.check('ec15b46e0')[1])

    def test_slip_three_the_lanes_line_over_its_bytes(self):
        code, err = self.check('ddc65a9b5^')
        self.assertEqual(code, 2, err)
        self.assertIn('"The queue"', err)
        self.assertIn('**The lanes**', err)
        self.assertNotIn('"The queue"', self.check('ddc65a9b5')[1])


def show(rev, path='docs/QUEUE.md'):
    return subprocess.run(['git', 'show', f'{rev}:{path}'], cwd=book.ROOT, capture_output=True,
                          text=True, check=True).stdout


def booking_of(before, after):
    """The arguments a booking took, from the queue before and after it: the
    item that left, its successors, where they stand, and each changed
    non-item line (and each item changed in place) as an `--line` pair."""
    was, now = book.items(before), book.items(after)
    left = [n for n in book.numbers(before) if n not in now]
    new = [n for n in book.numbers(after) if n not in was]
    order = book.numbers(after)
    stand = order[order.index(new[0]) - 1] if new and order.index(new[0]) else None

    def rest(t):
        for _, a, b in reversed(book.spans(t)):
            t = t[:a] + t[b:]
        return t.split('\n')

    lines = []
    ops = difflib.SequenceMatcher(a=rest(before), b=rest(after), autojunk=False).get_opcodes()
    for tag, i1, i2, j1, j2 in ops:
        if tag != 'equal':
            assert tag == 'replace' and i2 - i1 == j2 - j1, (tag, i1, i2, j1, j2)
            lines += zip(rest(before)[i1:i2], rest(after)[j1:j2])
    lines += [(was[n].rstrip('\n'), now[n].rstrip('\n')) for n in book.numbers(before)
              if n in now and was[n] != now[n]]
    assert len(left) == 1, left
    return left[0], ''.join(now[n] for n in new), stand, lines


class ReplayBooking(unittest.TestCase):
    """The bookings that made the slips, replayed through `book()` from their
    commits: the arguments are recovered from the queue before and after,
    `book()` yields the committed queue byte for byte (so the pre-pass
    book.py booked it, exit 0), and the refusals now refuse it against the
    booking's own tree. 8b27a755d (5443's booking) minted 5449 at ten lines
    and left the `Checksum:` line at 193 over the merged census of 194;
    f8d91f8cc (5405's) took "The queue" to 2,501 bytes."""

    def setUp(self):
        if not (git_has('8b27a755d') and git_has('f8d91f8cc')):
            self.skipTest('the tranche of 2026-12-20 is not in this clone')

    def replay(self, rev):
        before, after = show(f'{rev}^'), show(rev)
        old, successors, stand, lines = booking_of(before, after)
        self.assertEqual(book.book(before, old, successors, stand, None, lines), after)
        return book.refusals(after, book.Tree(rev=rev))

    def test_5443_s_booking_is_refused_on_the_item_cap_and_the_census(self):
        said = '\n'.join(self.replay('8b27a755d'))
        self.assertIn('item 5449 is 10 lines', said)
        self.assertIn('ITEM_LINES = 8', said)
        self.assertIn('it says `packets 107 of 193` where the pins say `packets 107 of 194`', said)

    def test_5405_s_booking_is_refused_on_the_queue_s_bytes(self):
        said = self.replay('f8d91f8cc')
        self.assertEqual(len(said), 1, said)
        self.assertIn('"The queue" would hold 2,501 bytes', said[0])
        self.assertIn("ceiling of 2,500", said[0])
        self.assertIn('**The lanes**', said[0])


# --- The four slips of the tranche of 2026-12-21 (pass 1229) ---
#
# Each was caught by a guard only after its booking commit: book 5425 minted
# the thirty-fifth's open rows 1169 and 1059 with no merge pin (`62368cc8f`,
# a red gate at the offline step), entry 204 went into `docs/DECISIONS.md`
# with no index row (`07c2b9b63`, a second red gate), item 5458 said "the
# original's capture" outside backticks and the capture guard read a game
# capture on no map (`954f82b99`), and item 5464 named ours' `Unit::open` as
# if the export held it (`873445d6a`). `book.py` now runs each guard's own
# reading before it writes.

ROW_ITEM = ("5459. **Parity held out, thirty-fifth: row {row} from 18,410** (a rules item, scoped; the first\n"
            "parity seat). Its count is row {row}'s first parting.\n")


class TrancheOf1221(unittest.TestCase):
    """The four refusals on a fixture of the faulty text."""

    setUp, tearDown, run_book = Bounds.setUp, Bounds.tearDown, Bounds.run_book

    def book_with(self, successor):
        self.queue.write_text(self.base)
        self.new.write_text(successor)
        return self.run_book('4723', '--with', str(self.new))

    def test_the_fixture_books(self):
        code, err = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 0, err)
        self.assertIn('INDEX.tsv', err)  # the export is absent, and it says so
        self.assertIn('refuses nothing', err)

    # (1) an open row's score test is a merge pin

    def test_an_open_row_with_no_merge_pin_is_refused(self):
        code, err = self.book_with(ROW_ITEM.format(row=77))
        self.assertEqual(code, 2, err)
        self.assertIn("item 5459's open row 77", err)
        self.assertIn('`the_thirty_fifth_held_out_games_score_as_pinned_row_77`', err)
        self.assertIn('MERGE_PINS (tools/release_gate.py:', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_an_open_row_with_its_merge_pin_books(self):
        self.pin_row(1169)
        self.assertEqual(self.book_with(ROW_ITEM.format(row=1169))[0], 0)

    def pin_row(self, row):
        """`row`'s score test into the tree's own `MERGE_PINS`."""
        gate = self.tree / 'tools' / 'release_gate.py'
        text = gate.read_text()
        self.assertEqual(text.count('\nMERGE_PINS = (\n'), 1)
        gate.write_text(text.replace('\nMERGE_PINS = (\n', '\nMERGE_PINS = (\n    '
                                     f"'the_thirty_fifth_held_out_games_score_as_pinned_row_{row}',\n"))

    def test_a_merge_pin_whose_row_is_closed_is_refused(self):
        self.pin_row(1169)
        code, err = self.book_with(ROW_ITEM.format(row=1169).replace('row 1169', 'the rows whole'))
        self.assertEqual(code, 2, err)
        self.assertIn('`the_thirty_fifth_held_out_games_score_as_pinned_row_1169` stands in MERGE_PINS', err)
        self.assertIn('no queue item holds its row open', err)

    def test_a_longer_row_s_pin_neither_pins_the_open_row_nor_hides_behind_it(self):
        self.pin_row(1059)
        code, err = self.book_with(ROW_ITEM.format(row=10))
        self.assertEqual(code, 2, err)
        self.assertIn("item 5459's open row 10 ", err)
        self.assertIn('`the_thirty_fifth_held_out_games_score_as_pinned_row_1059` stands in MERGE_PINS', err)

    def test_the_pins_and_the_reading_are_the_tree_s(self):
        gate = self.tree / 'tools' / 'release_gate.py'
        code, err = self.book_with(ROW_ITEM.format(row=1169))
        self.assertEqual(code, 2, err)
        self.assertIn('row_1169`', err)
        gate.write_text(gate.read_text().replace('def open_row_pins(', 'def open_row_pins_gone('))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('cannot read open_row_pins', err)

    # (2) every DECISIONS entry has its index row

    def test_an_entry_with_no_index_row_is_refused(self):
        (self.tree / 'docs' / 'DECISIONS.md').write_text(DECISIONS + '\n## 4. The fourth\n')
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('entry 4 has no index row', err)
        self.assertIn('every_decision_has_an_index_row', err)

    def test_a_row_with_no_entry_or_a_status_the_guard_does_not_read_is_refused(self):
        d = self.tree / 'docs' / 'DECISIONS.md'
        d.write_text(DECISIONS.replace('- 3 standing — The third\n', '- 3 standing — The third\n- 5 standing — No\n'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('index row 5 names no entry', err)
        d.write_text(DECISIONS.replace('- 1 standing', '- 1 retired'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn("the status is 'retired'", err)
        self.assertIn('superseded by', err)  # the guard's own words, read from its source

    # (3) "capture" outside backticks books a game capture

    def test_capture_in_prose_on_no_map_is_refused(self):
        code, err = self.book_with("4728. **F38: the console line stays the original's capture** (an input item).\n")
        self.assertEqual(code, 2, err)
        self.assertIn('item 4728 books a capture and names no map', err)
        self.assertIn('a_capture_booked_on_a_map_cites_the_window_the_disk_holds', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_capture_in_backticks_or_a_chapter_books(self):
        self.assertEqual(self.book_with('4728. **F38: the console line takes `key_capture`** (an input item).\n')[0], 0)
        self.assertEqual(self.book_with("4728. **The next chapter's capture** on the golden lane.\n")[0], 0)

    def test_a_capture_on_a_map_cites_the_window_that_spans_its_frame(self):
        code, err = self.book_with('4728. **A Great Lakes capture at frame 5,500** (a rules item).\n')
        self.assertEqual(code, 2, err)
        self.assertIn('item 4728 books a capture at 5500 and does not cite run999 (5000..6000)', err)
        self.assertEqual(self.book_with('4728. **A Great Lakes capture at frame 5,500**, past run999.\n')[0], 0)
        self.assertEqual(self.book_with('4728. **A Great Lakes capture at frame 6,000** (a rules item).\n')[0], 0)

    def test_a_ledger_the_guard_would_read_nothing_from_refuses(self):
        (self.tree / 'tools' / 'gamelog' / 'captures.txt').write_text(
            ledger([(100 + i, 3, 0, 10) for i in range(39)]))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('39 windowed stanzas', err)

    # (4) a `Class::method` an item names is one the export holds

    def export(self, *names):
        index = Path(os.environ['HOME']) / 'ghidra-projects' / 'decomp' / 'INDEX.tsv'
        index.parent.mkdir(parents=True, exist_ok=True)
        index.write_text(''.join(f'{0x401000 + i:08x}\t{n}\tfuncs/x.c\n' for i, n in enumerate(names)))

    def test_a_name_the_export_does_not_hold_is_refused(self):
        self.export('Unit::swap_team', 'LinkList<Unit*>::add', 'Window::get_key_window')
        code, err = self.book_with('4728. **Row 1169** (a rules item). `Unit::swap_team` copies the bit, answered by '
                                   '`Unit::open` ahead of hits; `LinkList::add` and ours `Sim::open_past`.\n')
        self.assertEqual(code, 2, err)
        self.assertIn('item 4728 names `Unit::open`, which the export does not hold', err)
        self.assertNotIn('Unit::swap_team`, which', err)
        self.assertNotIn('LinkList::add`, which', err)
        self.assertNotIn('Sim::open_past', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_ours_named_as_ours_books(self):
        self.export('Unit::swap_team')
        code, err = self.book_with('4728. **Row 1169**: `Unit::swap_team`, answered by ours\' `open()`; '
                                   '`rondata::diff` and `sim::collide`.\n')
        self.assertEqual(code, 0, err)


class ReplayTranche1221(unittest.TestCase):
    """Each slip of the tranche of 2026-12-21, replayed from git: the tree
    as it stood wrong is refused, naming the slip; its mend is not."""

    check = Replay.check

    def setUp(self):
        if not all(git_has(r) for r in ('62368cc8f', '07c2b9b63', '954f82b99', '873445d6a')):
            self.skipTest('the tranche of 2026-12-21 is not in this clone')

    def test_slip_one_rows_1169_and_1059_minted_with_no_merge_pin(self):
        code, err = self.check('62368cc8f^')
        self.assertEqual(code, 2, err)
        self.assertIn("item 5459's open row 1169", err)
        self.assertIn('`the_thirty_fifth_held_out_games_score_as_pinned_row_1169`', err)
        self.assertIn("item 5460's open row 1059", err)
        self.assertNotIn('merge pin', self.check('62368cc8f')[1])

    def test_slip_two_entry_204_with_no_index_row(self):
        code, err = self.check('07c2b9b63^')
        self.assertEqual(code, 2, err)
        self.assertIn('entry 204 has no index row', err)
        self.assertNotIn('index row', self.check('07c2b9b63')[1])

    def test_slip_three_item_5458_s_capture_outside_backticks(self):
        code, err = self.check('954f82b99^')
        self.assertEqual(code, 2, err)
        self.assertIn('item 5458 books a capture and names no map', err)
        self.assertNotIn('books a capture', self.check('954f82b99')[1])

    def test_slip_four_item_5464_names_unit_open(self):
        if not book.export_index_path(book.Tree(rev='873445d6a')).exists():
            self.skipTest('the Ghidra export is not on this machine')
        code, err = self.check('873445d6a^')
        self.assertEqual(code, 2, err)
        self.assertIn('item 5464 names `Unit::open`, which the export does not hold', err)
        self.assertNotIn('which the export does not hold', self.check('873445d6a')[1])


# --- The two slips of the tranche of 2026-12-21 the pass 1229 rows let by (pass 1230) ---
#
# The thirty-sixth's runs were named on the lanes line as "run2841 to
# run2848 reserved", which says run2848 is to come and leaves run2841 a run
# the queue names as made with no `## run2841` in `docs/RUNS.md`:
# `queueledger.py` reddened the booking gate's pins step and `ae8ee6582`
# mended it. And book 5479 moved the `Census:` line's port 747 to 748 and
# left its layout at 711 over the merged tree's 710: a whole booking gate
# went red and `e893e8bb2` mended it. `book.py` now runs the ledger's own
# `unfiled_runs` and holds every scoreboard line a Rust guard renders from
# constants it can read from source.


class ReplayTranche1230(unittest.TestCase):
    """Each slip replayed from git: the queue as its parent booked it is
    refused naming the slip, its mend is not; and the commits that wrote
    them are refused at their own tree."""

    check = Replay.check

    def setUp(self):
        if not all(git_has(r) for r in ('ae8ee6582', 'e893e8bb2', '58b18e201', '8e67720f9')):
            self.skipTest('the tranche of 2026-12-21 is not in this clone')

    def test_slip_one_run2841_named_and_not_filed(self):
        for rev in ('ae8ee6582^', '58b18e201'):  # the parent, and the booking that wrote it
            code, err = self.check(rev)
            self.assertEqual(code, 2, err)
            self.assertIn('names run2841, and docs/RUNS.md', err)
            self.assertIn('files no `## run2841` section', err)
            self.assertIn("queueledger.py's unfiled_runs (tools/queueledger.py:", err)
            self.assertNotIn('run2848', err)  # said reserved
        code, err = self.check('ae8ee6582')
        self.assertEqual(code, 0, err)

    def test_slip_two_the_census_layout_left_at_711(self):
        for rev in ('e893e8bb2^', '8e67720f9'):
            code, err = self.check(rev)
            self.assertEqual(code, 2, err)
            self.assertIn('the `Census:` line', err)
            self.assertIn('it says `layout 711` where the pins say `layout 710`', err)
            self.assertIn('SIMULATION_PORT_BACKED (crates/rondata/src/census.rs:', err)
            self.assertIn("--line 'Census: simulation backed 1458 of 3611 · port 748 · layout 711' "
                          "'Census: simulation backed 1458 of 3611 · port 748 · layout 710'", err)
        code, err = self.check('e893e8bb2')
        self.assertEqual(code, 0, err)

    def test_5479_s_booking_is_refused_on_the_census(self):
        before, after = show('8e67720f9^'), show('8e67720f9')
        old, successors, stand, lines = booking_of(before, after)
        self.assertEqual(book.book(before, old, successors, stand, None, lines), after)
        said = book.refusals(after, book.Tree(rev='8e67720f9'))
        self.assertEqual(len(said), 1, said)
        self.assertIn('`layout 711` where the pins say `layout 710`', said[0])

    def test_5480_s_booking_left_counts_behind_the_fidelity_table(self):
        # Found by this pass's sweep of the tranche: both client merges stood
        # under 5480's booking, the table counted F41 and F09 provisional and
        # `COUNTS` did not, and 5482's booking (`fdf88e1dc`) re-pinned it.
        if not all(git_has(r) for r in ('effb9c7ae', 'fdf88e1dc')):
            self.skipTest('the tranche of 2026-12-21 is not in this clone')
        code, err = self.check('effb9c7ae')
        self.assertEqual(code, 2, err)
        self.assertIn('counts [6, 13, 7, 13, 3] by state where COUNTS', err)
        self.assertIn('is [6, 12, 8, 13, 3]', err)
        self.assertEqual(self.check('fdf88e1dc')[0], 0)


# Scoreboard lines younger than the gated tips read here, each with a test of
# its own.
LATER_LINES = ('Game end:',)


@unittest.skipUnless(git_has('96e087954'), 'the tranche of 2026-12-21 is not in this clone')
class EveryLineCanFail(unittest.TestCase):
    """Each scoreboard line of a gated tip, one number moved, is refused by
    its own row, and the `--line` the refusal prints puts it back: the
    comparison can fail, and the mend is the line the guard reads."""

    def setUp(self):
        self.tree = book.Tree(rev='96e087954')
        self.text = self.tree.read('docs/QUEUE.md')

    def test_a_moved_number_is_refused_and_the_printed_mend_restores_it(self):
        for prefix, _, _ in book.SCORE_LINES:
            if prefix in LATER_LINES:
                continue
            with self.subTest(prefix=prefix):
                n, said = book.score_line(self.text, prefix)
                m = re.search(r'\d+', said)
                moved = said[:m.start()] + str(int(m.group()) + 1) + said[m.end():]
                text = self.text.replace(said, moved)
                refused = [r for r in book.refusals(text, self.tree) if f'the `{prefix.strip()}` line' in r]
                self.assertEqual(len(refused), 1, (moved, refused))
                old, new = shlex.split(refused[0].split('Move it: ')[1])[1:]
                self.assertEqual(old, moved)
                self.assertEqual(book.refusals(text.replace(old, new), self.tree), [])

    def test_the_game_end_line_is_held_to_its_pin(self):
        # Item 5484's line: the tip is from before it and carries the pin.
        self.assertIsNone(book.score_line(self.text, 'Game end:'))
        want, _ = book.game_end_line(book.Pins(self.tree))
        whole, closed = book.Pins(self.tree)(book.GAME_END_RS, 'GAME_END')
        self.assertIn(f' {whole} of {closed} ', want)
        _, parity = book.score_line(self.text, 'Parity:')
        text = self.text.replace(parity, parity + '\n' + want)
        self.assertEqual(book.refusals(text, self.tree), [])
        self.assertIn('Game end:', book.checked_lines(text, self.tree))
        moved = want.replace(f' {whole} of ', f' {whole + 1} of ')
        refused = [r for r in book.refusals(text.replace(want, moved), self.tree) if 'the `Game end:` line' in r]
        self.assertEqual(len(refused), 1)
        old, new = shlex.split(refused[0].split('Move it: ')[1])[1:]
        self.assertEqual((old, new), (moved, want))

    def test_a_second_client_fidelity_line_is_refused(self):
        _, line = book.score_line(self.text, 'Client fidelity: ')
        text = self.text.replace(line, line + '\n' + line)
        self.assertTrue(any('carries the `Client fidelity:` line 2 times' in r
                            for r in book.refusals(text, self.tree)))

    def test_a_line_the_guard_parses_reads_as_it_reads(self):
        # The guards that parse rather than compare accept what they parse.
        text = self.text.replace('Mapgen: checksum 496 of 496', 'Mapgen: checksum 496 of 4,96')
        self.assertNotEqual(text, self.text)
        self.assertEqual(book.refusals(text, self.tree), [])
        _, line = book.score_line(self.text, 'Play: ')
        self.assertEqual(book.refusals(self.text.replace(line, 'Play: 28 of 29 rows, read differently'),
                                       self.tree), [])


class Runs(unittest.TestCase):
    """A run the queue names is filed, or said to come where it is named."""

    setUp, tearDown, run_book = Bounds.setUp, Bounds.tearDown, Bounds.run_book
    book_with = TrancheOf1221.book_with

    def test_a_run_named_and_not_filed_is_refused(self):
        code, err = self.book_with('4728. **Row 2000 on run2841** (a rules item).\n')
        self.assertEqual(code, 2, err)
        self.assertIn('names run2841, and docs/RUNS.md files no `## run2841` section', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_a_run_said_to_come_or_filed_books(self):
        for line in ('4728. **Row 2000 on run2841 reserved** (a rules item).\n',
                     '4728. **Row 2000 on the next run 2841** (a rules item).\n',
                     '4728. **Row 2000, run2841 to 2848 reserved** (a rules item).\n',
                     '4728. **Row 2000, runs 2841 to 2848 reserved** (a rules item).\n',
                     '4728. **Row 2000 past run999** (a rules item).\n'):
            code, err = self.book_with(line)
            self.assertEqual(code, 0, (line, err))

    def test_the_rule_is_the_tree_s_ledger(self):
        ledger = self.tree / book.LEDGER_PY
        ledger.write_text(ledger.read_text().replace('def unfiled_runs(', 'def unfiled_runs_gone('))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('cannot read named_runs and unfiled_runs', err)


class ThePackets(unittest.TestCase):
    """Gate-5594's red, ten minutes in: the booking headed run2939 and
    run2940 in `docs/RUNS.md` and no table named their packets."""

    tearDown, run_book = Bounds.tearDown, Bounds.run_book

    def setUp(self):
        Bounds.setUp(self)
        self.golden = Path(self.dir.name) / 'ron-golden'
        self.packet('ch94p')
        for r in (*range(100, 187), *range(200, 206), *range(300, 312), *range(400, 403), 1562, 1579,
                  *range(NOT_HELD_FIRST, NOT_HELD_FIRST + 84)):
            self.packet(f'run{r}')
        (self.golden / 'run999' / 'map-14').mkdir(parents=True)  # a take, and no packet

    def packet(self, run):
        (self.golden / run / 'map-14').mkdir(parents=True)
        (self.golden / run / 'map-14' / 'frame-snapshot.bin').write_text('')

    def head(self, run):
        with (self.tree / book.RUNS_MD).open('a') as f:
            f.write(f'\n## {run} — a photograph beside run2998\n')

    def test_a_census_the_disk_agrees_with_holds(self):
        code, err = self.run_book('--check')
        self.assertEqual(code, 0, err)
        self.assertNotIn('ron-golden', err)

    def test_a_headed_packet_no_table_names_is_refused_with_its_run_and_table(self):
        self.packet('run2999')
        self.head('run2999')
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        for part in ("run2999's packet", 'NOT_HELD', 'CENSUS', book.PACKET_GUARD, book.PACKETS_RS):
            self.assertIn(part, err)

    def test_another_tree_s_packet_is_not_this_one_s(self):
        self.packet('run2998')  # named after the dash of a heading, and headed by none
        self.packet('run2999')
        self.head('run2997')
        self.assertEqual(self.run_book('--check')[0], 0)
        self.packet('run1200')  # below RUNS_HEADED_FROM every packet counts
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn("run1200's packet", err)

    def test_a_named_packet_that_is_not_on_disk_is_refused(self):
        for run in ('run2001', 'run1579'):
            (self.golden / run / 'map-14' / 'frame-snapshot.bin').unlink()
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('run2001', err)
        self.assertIn('run1579', err)

    def test_a_table_the_census_does_not_count_or_that_names_a_run_twice_is_refused(self):
        rel = self.tree / book.PACKETS_RS
        text = rel.read_text()
        rel.write_text(text.replace('NOT_HELD: &[(&str, i64, &str)] = &[', 'NOT_HELD: &[(&str, i64, &str)] = &[("run100", 1, "x"),'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('names run100 twice', err)
        self.assertIn('(195, 87, 7, 12, 1, 3, 85)', err)

    def test_a_machine_without_the_archive_says_it_skipped(self):
        with mock.patch.dict(os.environ, {'RON_GOLDEN_DIR': str(self.golden / 'none')}):
            code, err = self.run_book('--check')
        self.assertEqual(code, 0, err)
        self.assertIn(f'no {self.golden / "none"}', err)
        self.assertIn('skip', err)

    @unittest.skipUnless(git_has('2e8f027b7') and git_has('7a811a041'), 'the history is not in this clone')
    @unittest.skipUnless((Path.home() / 'ron-golden' / 'run2939').is_dir(), 'run2939 is not on this machine')
    def test_the_booking_of_2939_and_2940_is_refused_and_its_mend_is_not(self):
        with mock.patch.dict(os.environ, {'HOME': REAL_HOME}):
            for rev, want in (('2e8f027b7', 2), ('7a811a041', 0)):
                with contextlib.redirect_stderr(io.StringIO()) as err, contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(book.main(['--check', '--rev', rev]), want, err.getvalue())
                for run in ('run2939', 'run2940'):
                    (self.assertIn if want else self.assertNotIn)(f"{run}'s packet", err.getvalue())


class Structs(unittest.TestCase):
    """The pins the new rows read: hex integers and struct literals, a field
    it cannot read refused only where it is read."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        (Path(self.dir.name) / 'x.rs').write_text(
            'const N: &[u32] = &[0x0045_2730, 0x10];\n'
            'const S: Row = Row { map: "A", off: 0, setup: crate::elsewhere::SETUP, list: &["a", "b"] };\n'
            'const R: [Row; 1] = [Row { map: "B", off: S.off + 2, setup: S }];\n')
        self.tree = book.Tree(root=self.dir.name)

    def test_hex_and_structs_read(self):
        self.assertEqual(self.tree.const('x.rs', 'N')[0], [0x452730, 16])
        s = self.tree.const('x.rs', 'S')[0]
        self.assertEqual((s['map'], s['off'], s['list']), ('A', 0, ['a', 'b']))
        self.assertEqual(self.tree.const('x.rs', 'R')[0][0]['off'], 2)

    def test_an_unread_field_refuses_where_it_is_read(self):
        s = self.tree.const('x.rs', 'S')[0]
        with self.assertRaises(book.Refused) as e:
            s['setup']
        self.assertIn('`Row.setup` cannot be read', str(e.exception))
        with self.assertRaises(book.Refused):
            s['nothing']


# --- The hidden exit (the pass of 2026-12-22) ---
#
# `f24d3bfdd` claims item 5521's booking and holds only the seats' words: the
# driver ran `book.py ... | tail`, the tool refused, the pipe hid its exit and
# the next command committed the hand edits (`571386e81` is the booking). The
# tool now makes the booking's commit itself, so no command depends on its
# exit.

class TheBookingIsItsCommit(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.d = Path(self.dir.name)
        self.repo = self.d / 'repo'
        write_tree(self.repo)
        self.queue = self.repo / 'docs' / 'QUEUE.md'
        self.queue.parent.mkdir(exist_ok=True)
        base = QUEUE.replace('Other: 3690 stands here too\n',
                             'Other: 3690 stands here too\n' + CHECKSUM_LINE.format(194) + '\n')
        self.queue.write_text(base.replace('## The queue\n\n', f'## The queue\n\n{LANES}\n\n'))
        self.new = self.d / 'new.md'
        self.new.write_text(NEW)
        self.env = {'HOME': str(self.d), 'GIT_CONFIG_NOSYSTEM': '1',
                    'GIT_AUTHOR_NAME': 't', 'GIT_AUTHOR_EMAIL': 't@t',
                    'GIT_COMMITTER_NAME': 't', 'GIT_COMMITTER_EMAIL': 't@t'}
        no_archive(self, self.d, **self.env)
        self.git('init', '-q', '-b', 'main')
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'base')
        self.base = self.git('rev-parse', 'HEAD')

    def git(self, *argv):
        return subprocess.run(['git', *argv], cwd=self.repo, check=True, capture_output=True, text=True).stdout.strip()

    def run_book(self, *argv):
        err, out = io.StringIO(), io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(out):
            code = book.main(['--tree', str(self.repo), *argv])
        return code, err.getvalue() + out.getvalue()

    def seat(self):
        """The driver's hand edit that `f24d3bfdd` committed alone."""
        self.queue.write_text(self.queue.read_text().replace('every seat free', 'two are out'))

    def test_a_booking_says_the_driver_s_context_and_when_the_clear_is_owed(self):
        """The drain's gate of 2026-12-28 was refused at 491 k: the clear had been owed since 400 k, some four
        bookings before, and no booking said the number."""
        import handover
        for ctx, said, owed in ((212_400, 'context 212 k', False), (399_999, 'context 399 k', False),
                                (400_000, 'context 400 k', True), (491_000, 'context 491 k', True), (None, '', False)):
            with self.subTest(ctx=ctx), mock.patch.object(handover, 'own_ctx', return_value=ctx):
                self.git('checkout', '-q', '--', '.')
                code, out = self.run_book('4723', '--with', str(self.new), '-m', 'Book 4723: x')
                self.assertEqual(code, 0, out)
                self.assertIn(said, out)
                self.assertEqual('the clear is owed now, before another lane is merged' in out, owed, out)
                self.assertEqual('context' in out, ctx is not None, out)
                self.git('reset', '-q', '--hard', 'HEAD~1')
        self.assertEqual(handover.CLEAR_AT_K, handover.CEILING_K - 50)

    def test_a_refused_booking_behind_a_pipe_leaves_no_commit(self):
        # The driver's own shape: the exit is the pipe's, 0, and the chain
        # goes on. The next step (docs/LOOP.md, "The chain", 4) commits
        # nothing, so HEAD stays where the refusal found it.
        self.seat()
        dirty = self.queue.read_text()
        cmd = ' '.join(shlex.quote(a) for a in (
            sys.executable, str(book.ROOT / 'tools' / 'book.py'), '4723', '--tree', str(self.repo), '--with',
            str(self.new), '--line', 'no such words', 'x', '--message', 'Book 4723: the refusal'))
        out = subprocess.run(['sh', '-c', f'{cmd} 2>&1 | tail -5'], capture_output=True, text=True)
        self.assertEqual(out.returncode, 0)
        self.assertIn('book.py refuses', out.stdout)
        self.assertIn('nothing committed', out.stdout)
        self.assertEqual(self.git('rev-parse', 'HEAD'), self.base)
        self.assertEqual(self.queue.read_text(), dirty)

    def test_a_booking_s_commit_holds_the_booking_and_the_seats_words(self):
        self.seat()
        code, said = self.run_book('4723', '--with', str(self.new), '-m', 'Book 4723: the refusal', '-m', 'A trailer.')
        self.assertEqual(code, 0, said)
        self.assertEqual(self.git('log', '-1', '--format=%B'), 'Book 4723: the refusal\n\nA trailer.')
        self.assertEqual(self.git('rev-parse', 'HEAD^'), self.base)
        held = self.git('show', 'HEAD:docs/QUEUE.md')
        self.assertEqual(book.numbers(held), [4728, 4726, 4671])
        self.assertIn('two are out', held)
        self.assertEqual(self.git('status', '--porcelain'), '')
        self.assertIn(self.git('rev-parse', '--short', 'HEAD'), said)

    def test_a_queue_git_tracks_is_never_written_without_its_commit(self):
        before = self.queue.read_text()
        code, said = self.run_book('4723', '--with', str(self.new))
        self.assertEqual(code, 2)
        self.assertIn('--message', said)
        self.assertEqual(self.queue.read_text(), before)
        self.assertEqual(self.run_book('4723', '--with', str(self.new), '--dry-run')[0], 0)

    def test_a_message_claims_exactly_the_items_that_leave(self):
        before = self.queue.read_text()
        for message in ('Book 4726: another', 'Book 4723 and 4726: two', 'The handoff', 'Queue: 4723'):
            code, said = self.run_book('4723', '--with', str(self.new), '-m', message)
            self.assertEqual(code, 2, message)
            self.assertIn('claims', said)
        self.assertEqual(self.queue.read_text(), before)
        self.assertEqual(self.git('rev-parse', 'HEAD'), self.base)

    def test_two_landings_are_one_commit(self):
        # `Book 5504, 5505 and 5507` was one commit: `gates.py --ungated`
        # counts `Book` commits, and the bound is two.
        code, said = self.run_book('4723', '4671', '--with', str(self.new), '-m', 'Book 4723 and 4671: two')
        self.assertEqual(code, 0, said)
        self.assertEqual(book.numbers(self.git('show', 'HEAD:docs/QUEUE.md')), [4728, 4726])
        self.assertEqual(self.git('rev-parse', 'HEAD^'), self.base)

    def test_a_close_s_move_left_out_of_the_commit_is_refused(self):
        # The move made in the tree and not named by `--also` satisfied the
        # lists' reading and would have stayed behind as a changed file.
        gate = self.repo / book.GATE_PY
        kept, closed = 'TIER1_KEPT_HELD_OUT_MODULES = (\n', 'TIER1_CLOSED_HELD_OUT_PREFIXES = (\n'
        rel = self.repo / book.HELD_OUT_RS
        rel.write_text(rel.read_text().replace('    &SECOND,\n', '    &SECOND,\n    &super::held_ninetieth::NINETIETH,\n')
                       .replace('[&str; 3] = ["first", "second", "third"]', '[&str; 3] = ["first", "second", "ninetieth"]'))
        rel.with_name('held_ninetieth.rs').write_text('\n'.join([
            'pub(crate) const SCORES: [Option<FirstScore>; 8] = [', *[score(True)] * 8, '];',
            'pub(crate) const NINETIETH: Battery = Battery { label: "n", scores: &SCORES, line: L };']))
        was = gate.read_text()
        gate.write_text(was.replace(kept, kept + "    'held_ninetieth',\n"))
        self.git('add', '-A')
        self.git('commit', '-qm', 'The last row is whole')
        head = self.git('rev-parse', 'HEAD')
        gate.write_text(was.replace(closed, closed + "    'diff::held_ninetieth::tests::',\n"))
        code, said = self.run_book('4723', '-m', 'Book 4723: x')
        self.assertEqual(code, 2, said)
        self.assertIn('--also tools/release_gate.py', said)
        self.assertEqual(self.git('rev-parse', 'HEAD'), head)
        code, said = self.run_book('4723', '-m', 'Book 4723: x', '--also', str(gate))
        self.assertEqual(code, 0, said)
        self.assertIn(book.GATE_PY, self.git('show', '--format=', '--name-only', 'HEAD').split())

    def test_another_file_joins_by_name_and_no_other_way(self):
        (self.repo / 'docs' / 'STUBS.md').write_text('new\n')
        (self.repo / 'tools' / 'gamelog' / 'captures.txt').write_text('edited\n' + CAPTURES)
        code, said = self.run_book('4723', '--with', str(self.new), '-m', 'Book 4723: x',
                                   '--also', str(self.repo / 'docs' / 'STUBS.md'))
        self.assertEqual(code, 0, said)
        self.assertEqual(self.git('show', '--format=', '--name-only', 'HEAD').split(),
                         ['docs/QUEUE.md', 'docs/STUBS.md'])
        self.assertIn('not in it: tools/gamelog/captures.txt', said)

    def test_a_commit_git_refuses_puts_the_queue_back(self):
        self.seat()
        dirty = self.queue.read_text()
        hook = self.repo / '.git' / 'hooks' / 'pre-commit'
        hook.parent.mkdir(exist_ok=True)
        hook.write_text('#!/bin/sh\necho no >&2\nexit 1\n')
        hook.chmod(0o755)
        code, said = self.run_book('4723', '--with', str(self.new), '-m', 'Book 4723: x')
        self.assertEqual(code, 2)
        self.assertIn('nothing committed', said)
        self.assertEqual(self.queue.read_text(), dirty)
        self.assertEqual(self.git('rev-parse', 'HEAD'), self.base)

    def test_the_loop_s_booking_step_commits_through_the_tool(self):
        loop = (book.ROOT / 'docs' / 'LOOP.md').read_text()
        step = loop[loop.index('3. **The booking commit'):loop.index('4. **The spawn that refills')]
        self.assertIn('--message', step)



class TheReadingsLedger(unittest.TestCase):
    """Gate-5525's red: the ledger's own test read the booking's ledger at
    the offline step. Since the pass of 2026-12-25 the ledger states no open
    count, and that test is red on one put back."""

    git, run_book = TheBookingIsItsCommit.git, TheBookingIsItsCommit.run_book

    def setUp(self):
        TheBookingIsItsCommit.setUp(self)
        self.ledger = self.repo / book.READINGS[0]
        self.ledger.parent.mkdir(parents=True)
        self.ledger.write_text('# L\n\n- **A-1 / a mark** \u2014 RATIFIED. Read at: fight (0x00500100). early.\n\n'
                               '## Counts\n\n1 row.\n')
        for rel in book.READINGS[1:]:
            (self.repo / rel).write_text((book.ROOT / rel).read_text())
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'Book 4700: the ledger')

    def strike(self, count=''):
        text = self.ledger.read_text().replace('RATIFIED', 'BUILT `abc` (4728)')
        self.ledger.write_text(text.replace('1 row.', f'1 row.{count}'))

    def test_a_count_put_back_is_refused_even_a_right_one_and_the_failing_line_quoted(self):
        self.strike(' **0 open at the pass of today**.')
        code, said = self.run_book('--check')
        self.assertEqual(code, 2, said)
        self.assertIn('FAIL: test_the_repository_s_ledger_states_no_open_count', said)
        self.assertIn('AssertionError: ', said)
        self.assertIn('python3 tools/ledger.py --write-count', said)
        self.assertNotIn('stale', said)

    def test_a_count_a_merge_brought_is_the_booking_s_too_and_ends_with_it(self):
        self.strike(' **1 open at the pass of today**.')
        self.git('commit', '-qam', 'Merge a lane')
        self.assertEqual(self.run_book('--check')[0], 2)
        self.assertEqual(self.run_book('--check', '--rev', 'HEAD')[0], 2)
        self.assertEqual(self.run_book('--check', '--rev', 'HEAD^')[0], 0)

    def test_a_strike_books_with_no_count_and_a_still_ledger_runs_nothing(self):
        self.strike()
        self.assertEqual(self.run_book('--check')[0], 0)
        self.git('checkout', '-q', '--', '.')
        (self.repo / book.READINGS[2]).write_text('raise SystemExit(1)\n')
        self.assertEqual(self.run_book('--check')[0], 0)

    def test_book_5525_as_it_was_committed_is_refused(self):
        if not git_has('2babc5ad8'):
            self.skipTest('the tranche of 2026-12-22 is not in this clone')
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = book.main(['--check', '--rev', '2babc5ad8'])
        self.assertEqual(code, 2, err.getvalue())
        self.assertIn('states_the_count_the_tool_parses', err.getvalue())



HELD_OUT_RS = """pub(crate) const SPENT: &[&Battery] = &[
    &FIRST,
    &super::held_thirty_seventh::THIRTY_SEVENTH, // closed
];
pub(crate) const WHOLE_AS_FOUND: &[&Battery] =
    &[&FIFTEENTH, &super::held_thirty_sixth::THIRTY_SIXTH];
"""


class AFoldSaysItsList(unittest.TestCase):
    """Gate-5539's red: the driver folded the thirty-eighth onto `Parity:`,
    and the pin of the handlers a scored game enters was nobody's to ask."""

    git, run_book = TheBookingIsItsCommit.git, TheBookingIsItsCommit.run_book
    LIST = ('SPENT', '`Parity:`', 'order-handlers.tsv', 'ENTERED', book.HANDLERS_TEST)

    def setUp(self):
        TheBookingIsItsCommit.setUp(self)
        self.ran, self.verdict = [], (0, 'test result: ok. 1 passed')
        fake = mock.patch.object(book, 'run_handlers', lambda root: self.ran.append(root) or self.verdict)
        fake.start()
        self.addCleanup(fake.stop)
        self.held = self.repo / book.HELD_OUT_RS
        self.lists = HELD_OUT_RS + re.sub(r'(?m)^pub\(crate\) const (SPENT|WHOLE_AS_FOUND):.*\n', '', batteries(0))
        self.held.write_text(self.lists)
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'Book 4700: the batteries')

    def add(self, after, name):
        self.held.write_text(self.held.read_text().replace(after, f'{after}\n    &super::held::{name},'))

    def test_a_battery_that_joins_spent_prints_the_list(self):
        self.add('// closed', 'THIRTY_EIGHTH')
        for _ in ('in the tree', 'by a merge'):
            code, said = self.run_book('--check')
            self.assertEqual(code, 0, said)
            self.assertIn('THIRTY_EIGHTH folds onto the headline', said)
            for part in self.LIST:
                self.assertIn(part, said)
            self.git('commit', '-qa', '--allow-empty', '-m', 'Merge a lane')
        self.assertEqual(len(self.ran), 2)
        # The test passes by skipping where the digest is not on the machine.
        self.verdict = (0, 'skipping: no ~/ron-golden/order-handlers.tsv\ntest result: ok. 1 passed')
        self.assertIn('skipping: no ~/ron-golden', self.run_book('--check')[1])
        self.ran.pop()
        # A commit is not the tree the test would run in.
        self.assertIn('folds onto', self.run_book('--check', '--rev', 'HEAD^')[1])
        self.git('commit', '-q', '--allow-empty', '-m', 'Book 4701: the fold')
        self.assertNotIn('folds onto', self.run_book('--check')[1])
        self.assertEqual(len(self.ran), 2)

    def test_a_red_pin_refuses_and_its_line_is_quoted(self):
        # The test's own words with the thirty-eighth off `SPENT`.
        self.verdict = (101, "test x ... FAILED\n\nthread 'x' (7) panicked at crates/rondata/src/diff/handlers.rs:293:5:\n"
                             'assertion `left == right` failed: the entered handlers moved: re-pin ENTERED\n  left: []\n')
        self.add('// closed', 'THIRTY_EIGHTH')
        code, said = self.run_book('--check')
        self.assertEqual(code, 2, said)
        self.assertIn('handlers.rs:293:5: assertion `left == right` failed: the entered handlers moved: re-pin', said)

    def test_a_booking_that_folds_prints_it_too_and_whole_as_found_is_a_fold(self):
        self.add('&FIFTEENTH,', 'THIRTY_NINTH')
        code, said = self.run_book('4723', '--with', str(self.new), '-m', 'Book 4723: the fold')
        self.assertEqual(code, 0, said)
        self.assertIn('THIRTY_NINTH folds onto the headline', said)
        self.assertEqual(self.ran, [])

    def test_a_battery_that_moves_list_or_another_edit_is_no_fold(self):
        self.held.write_text(self.lists.replace('&FIFTEENTH, ', '').replace('&FIRST,', '&FIRST, &FIFTEENTH,'))
        self.assertNotIn('folds onto', self.run_book('--check')[1])

    def test_a_list_it_cannot_read_refuses(self):
        self.held.write_text(self.lists.replace('const SPENT:', 'const GONE:'))
        code, said = self.run_book('--check')
        self.assertEqual(code, 2, said)
        self.assertIn('cannot read SPENT', said)

    def test_the_fold_of_5539_is_seen_and_the_tree_s_names_stand(self):
        for rel, name in ((book.HANDLERS_RS, f'fn {book.HANDLERS_TEST}('), (book.HANDLERS_RS, 'const ENTERED:')):
            self.assertIn(name, (book.ROOT / rel).read_text())
        if git_has('ef76e45bc'):
            self.assertEqual(book.folds(book.Tree(rev='ef76e45bc')), ['THIRTY_EIGHTH'])
            self.assertEqual(book.folds(book.Tree(rev='193ca2ab3')), [])


class TheBatterysSuccessor(unittest.TestCase):
    """gate-drain-1225's red: the thirty-ninth read 4 of 8, the driver booked
    no fortieth, and `--check` answered 0 on that queue."""

    setUp, tearDown, run_book = Bounds.setUp, Bounds.tearDown, Bounds.run_book
    THIRD = '5001. **Parity held out, third: the shape** (a rules item; {}).\n\n'

    def hold(self, whole, item=None, taken=8):
        (self.tree / book.HELD_OUT_RS).write_text(batteries(whole, taken))
        self.queue.write_text(self.base.replace('4723. **', self.THIRD.format(item) + '4723. **') if item else self.base)
        return self.run_book('--check')

    def test_a_battery_past_its_trigger_owes_the_next(self):
        self.assertEqual(self.hold(3)[0], 0)
        code, err = self.hold(4)
        self.assertEqual(code, 2, err)
        for part in ('a_battery_past_its_trigger_has_its_successor_in_the_queue', 'Parity held out, third', '4 rows'):
            self.assertIn(part, err)
        self.assertEqual(self.hold(4, 'unseated while the rows hold the seats')[0], 0)

    def test_a_mention_is_not_an_item(self):
        (self.tree / book.HELD_OUT_RS).write_text(batteries(4))
        self.queue.write_text(self.base.replace('Other:', 'Parity held out, third, is owed. Other:'))
        self.assertEqual(self.run_book('--check')[0], 2)

    def test_a_free_seat_takes_the_next(self):
        self.assertEqual(self.hold(6, 'unseated')[0], 0)
        code, err = self.hold(7, 'unseated')
        self.assertEqual(code, 2, err)
        for part in ('a_free_seat_takes_the_successor', '1 open row', '2 parity seats'):
            self.assertIn(part, err)
        self.assertEqual(self.hold(7, "the chain's seat")[0], 0)
        # A row not taken is no open row, and no row whole.
        self.assertEqual(self.hold(0, 'unseated', taken=1)[0], 2)

    def test_scores_it_cannot_read_refuse(self):
        rel = self.tree / book.HELD_OUT_RS
        rel.write_text(batteries(3).replace('states: 6001', 'states: SOME::PATH'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        self.assertIn('cannot be read', err)

    @unittest.skipUnless(git_has('74ec296f0') and git_has('2f37a6eb2'), 'the history is not in this clone')
    def test_the_drain_s_queue_is_refused_and_its_mend_is_not(self):
        for rev, want in (('74ec296f0', 1), ('2f37a6eb2', 0)):
            tree = book.Tree(rev=rev)
            said = book.battery_refusals(tree.read('docs/QUEUE.md'), tree)
            self.assertEqual(len(said), want, said)
        # The whole check on the drain's queue, the act the driver ran.
        with contextlib.redirect_stderr(io.StringIO()) as err:
            self.assertEqual(book.main(['--check', '--rev', '74ec296f0']), 2)
        self.assertIn('Parity held out, fortieth', err.getvalue())


class AClosedBatteryLeavesTheKeptList(unittest.TestCase):
    """The thirty-ninth closed at item 5603 and stood on the gate's kept list
    until item 5629's booking: eight Huge games in every tier-1 gate of a
    tranche, and `--check` answered 0 on each of its queues."""

    setUp, tearDown, run_book = Bounds.setUp, Bounds.tearDown, Bounds.run_book
    KEPT, CLOSED = 'TIER1_KEPT_HELD_OUT_MODULES = (\n', 'TIER1_CLOSED_HELD_OUT_PREFIXES = (\n'

    def hold(self, whole, lists, taken=8, argv=('--check',)):
        """One battery in a module of its own, `whole` of `taken` rows whole."""
        held = batteries(0).replace('    &SECOND,\n', '    &SECOND,\n    &super::held_ninetieth::NINETIETH,\n')
        held = held.replace('[&str; 3] = ["first", "second", "third"]', '[&str; 3] = ["first", "second", "ninetieth"]')
        rows = [score(k < whole) for k in range(taken)] + ['None,'] * (8 - taken)
        (self.tree / book.HELD_OUT_RS).write_text(held)
        (self.tree / book.HELD_OUT_RS).with_name('held_ninetieth.rs').write_text('\n'.join([
            'pub(crate) const SCORES: [Option<FirstScore>; 8] = [', *rows, '];',
            'pub(crate) const NINETIETH: Battery = Battery { label: "n", scores: &SCORES, line: L };']))
        gate = (book.ROOT / book.GATE_PY).read_text()
        for head, entry in ((self.KEPT, "    'held_ninetieth',  # open\n"),
                            (self.CLOSED, "    'diff::held_ninetieth::tests::',\n"),
                            ('TIER1_KEPT_CLOSED = (\n', "    'held_ninetieth',\n")):
            if head in lists:
                self.assertEqual(gate.count(head), 1)
                gate = gate.replace(head, head + entry)
        (self.tree / book.GATE_PY).write_text(gate)
        self.queue.write_text(self.base)
        return self.run_book(*argv)

    def test_a_closed_battery_still_kept_or_not_closed_is_refused(self):
        for lists in ((self.KEPT,), (), (self.KEPT, self.CLOSED)):
            code, said = self.hold(8, lists)
            self.assertEqual(code, 2, said)
            for part in ('NINETIETH', '8 of 8', 'TIER1_CLOSED_HELD_OUT_PREFIXES', 'diff::held_ninetieth::tests::',
                         'TIER1_KEPT_HELD_OUT_MODULES', book.GATE_PY):
                self.assertIn(part, said)

    def test_a_moved_an_open_or_an_untaken_battery_owes_nothing(self):
        for whole, taken, lists in ((8, 8, (self.CLOSED,)), (7, 8, (self.KEPT,)), (7, 7, (self.KEPT,)),
                                    (8, 8, (self.KEPT, 'TIER1_KEPT_CLOSED = (\n'))):
            code, said = self.hold(whole, lists, taken)
            self.assertEqual(code, 0, said)
            self.assertNotIn('NINETIETH', said)

    def test_a_booking_that_closes_it_is_refused(self):
        # The forty-fourth's close (2026-12-28): its last two leaves were two
        # lanes', neither held the move, and a booking only printed it.
        code, said = self.hold(8, (self.KEPT,), argv=('4723',))
        self.assertEqual(code, 2, said)
        self.assertEqual(self.queue.read_text(), self.base)
        gate = (self.tree / book.GATE_PY).read_text().split('\n')
        off = gate.index("    'held_ninetieth',  # open") + 1
        last = max(i for i, line in enumerate(gate, 1) if '# closed at item' in line)
        for part in ("'diff::held_ninetieth::tests::'", f'after {book.GATE_PY}:{last}', f'({book.GATE_PY}:{off})',
                     '--also tools/release_gate.py', 'nothing committed'):
            self.assertIn(part, said)
        # Moved, it books; and an open one's booking owes nothing.
        self.assertEqual(self.hold(8, (self.CLOSED,), argv=('4723',))[0], 0)
        self.assertEqual(self.hold(7, (self.KEPT,), argv=('4723',))[0], 0)

    def test_a_list_it_cannot_read_refuses(self):
        gate = self.tree / book.GATE_PY
        gate.write_text(gate.read_text().replace(self.KEPT, 'TIER1_GONE = (\n'))
        code, said = self.run_book('--check')
        self.assertEqual(code, 2, said)
        self.assertIn('cannot read TIER1_KEPT_HELD_OUT_MODULES', said)

    def test_the_twenty_eighth_is_kept_closed_by_name(self):
        self.assertEqual(book.kept_closed(book.Tree()), [])

    @unittest.skipUnless(git_has('9d5f6e183') and git_has('101ac20f4'), 'the history is not in this clone')
    def test_the_thirty_ninth_was_owed_from_5603_to_5629(self):
        said = book.kept_closed(book.Tree(rev='9d5f6e183'))
        self.assertEqual(len(said), 1, said)
        self.assertIn('THIRTY_NINTH', said[0])
        self.assertEqual(book.kept_closed(book.Tree(rev='101ac20f4')), [])


STUB = ('## {n}. Reserved for the next item on the {track} track\n\nA stub the pass lands so two rows\' sections never '
        'touch adjacent lines.\n\n')


class AnItemsOwnSection(unittest.TestCase):
    """The pass of 2026-12-24 minted item 5616 on `RECGAME §238`, which item
    5593 had landed on, and it stood so through two passes (`333539bdb`
    renamed it)."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        d = Path(self.dir.name)
        self.tree = d / 'tree'
        write_tree(self.tree)
        no_archive(self, d)
        (self.tree / 'docs/RECGAME.md').write_text(
            '# x\n\n## 7. The terms of a battery\n\nx\n\n' + STUB.format(n=8, track='parity')
            + '## 9. A bell rings (item 4001)\n\nx\n\n## 10. Two bells (items 4002 and 4728, the build)\n\nx\n\n'
            + STUB.format(n=11, track='parity') + STUB.format(n=12, track='parity').replace('A stub', 'Item 4003: a stub')
            + STUB.format(n=13, track='parity'))
        (self.tree / 'docs/CLIENT_INPUT.md').write_text((self.tree / 'docs/CLIENT_INPUT.md').read_text()
                                                        + '\n## 200. A cursor (item 4004)\n\nx\n')
        self.queue, self.new = d / 'QUEUE.md', d / 'new.md'
        self.base = QUEUE.replace('(a rules item). The leaf', '(a rules item, scoped; RECGAME §11; a parity seat). The leaf')
        self.assertNotEqual(self.base, QUEUE)
        self.queue.write_text(self.base)

    def mint(self, inside, argv=()):
        self.new.write_text(f'4728. **A leaf** ({inside}). It builds RECGAME §9.\n')
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = book.main(['--queue', str(self.queue), '--tree', str(self.tree), '4723', '--with', str(self.new), *argv])
        return code, err.getvalue()

    def test_a_section_another_item_holds_is_refused_and_the_free_stub_named(self):
        for n, why in ((9, 'item 4001'), (11, 'item 4671'), (12, 'item 4003'), (99, 'no section')):
            code, err = self.mint(f'a rules item, scoped; RECGAME §{n};\na parity seat')
            self.assertEqual(code, 2, (n, err))
            for word in ('item 4728', f'RECGAME §{n}', why, 'the next free stub is §8', '§13'):
                self.assertIn(word, err)
            self.assertEqual(self.queue.read_text(), self.base)
        # The handoff's own clause: a stub left behind in the assigned range is not the next.
        self.base = self.base.replace('Other: 3690 stands here too', 'Other: 3690 stands here too. Pools: AI §4–§9; '
                                      'RECGAME §7–§13, §7 to §12 assigned; GOLDEN §1–§2.')
        self.queue.write_text(self.base)
        self.assertIn('the next free stub is §13 (free: §13)', self.mint('a rules item; RECGAME §9')[1])

    def test_a_free_stub_its_own_section_and_a_section_amended_by_word_book(self):
        for inside in ('RECGAME §8', 'RECGAME §10', 'RECGAME §7', 'RECGAME §9, amended in place', 'RECGAME §9.4',
                       'CLIENT_INPUT §200', 'ARMY §6', 'a rules item'):
            code, err = self.mint(f'a rules item, scoped; {inside}; a parity seat', ('--dry-run',))
            self.assertEqual(code, 0, (inside, err))

    def test_check_holds_the_queue_as_it_stands(self):
        self.queue.write_text(self.base.replace('RECGAME §11', 'RECGAME §9'))
        err = io.StringIO()
        with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
            code = book.main(['--queue', str(self.queue), '--tree', str(self.tree), '--check'])
        self.assertEqual(code, 2, err.getvalue())
        self.assertIn('item 4671', err.getvalue())
        # A booking that does not touch the paragraph is not stopped by it.
        self.assertEqual(self.mint('a rules item')[0], 0)

    @unittest.skipUnless(git_has('ad6844fa0'), 'the pass of 2026-12-24 is not in this clone')
    def test_item_5616_as_it_was_minted_is_refused_and_its_mend_is_not(self):
        for rev, said in (('ad6844fa0', 1), ('90d66b930', 0)):
            out = book.own_section_refusals(show(rev), book.Tree(rev=rev))
            self.assertEqual(len(out), said, (rev, out))
        self.assertIn('RECGAME §238', book.own_section_refusals(show('ad6844fa0'), book.Tree(rev='ad6844fa0'))[0])


class TheLiveAreasSentence(unittest.TestCase):
    """Item 5676 (2026-12-27) drew an area: the table is the lane's, and
    the queue's and the tracks' sentence the booking's."""

    setUp, tearDown, run_book = Bounds.setUp, Bounds.tearDown, Bounds.run_book

    def test_a_table_the_two_sentences_do_not_say_is_refused_with_the_sentence(self):
        self.assertEqual(self.run_book('--check')[0], 0)
        doc = self.tree / 'docs/CLIENT_INPUT.md'
        doc.write_text(doc.read_text().replace('| 5 | area 5 | drawn |', '| 5 | area 5 | **not drawn**, acts |'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2, err)
        owed = '31 of 32 live areas of the strip and the bar are drawn; 0 takes the mouse unseen and 1 act unseen'
        self.assertIn(f'`{owed}`', err)
        self.assertIn('docs/TRACKS.md', err)
        self.assertIn('docs/QUEUE.md', err)
        (self.tree / 'docs/TRACKS.md').write_text(f'x **{owed}** y\n')
        code, err = self.run_book('--check')
        self.assertEqual(code, 2)
        self.assertNotIn('docs/TRACKS.md says', err)
        code, err = self.run_book('4723', '--line', AREAS, owed.replace('strip and', 'strip\nand'))
        self.assertEqual(code, 0, err)

    def test_a_table_it_cannot_read_refuses(self):
        doc = self.tree / 'docs/CLIENT_INPUT.md'
        doc.write_text(doc.read_text().replace('| 5 | area 5 | drawn |', '| 5 | area 5 | half drawn |'))
        code, err = self.run_book('--check')
        self.assertEqual(code, 2)
        self.assertIn('unknown state', err)

    def test_the_reading_is_the_rust_s_on_the_tree(self):
        self.assertEqual(book.area_refusals(show('HEAD'), book.Tree(rev='HEAD')), [])
        self.assertEqual(sum(book.area_states(book.Tree(rev='HEAD'))), 32)


class TheRowsAnItemSaysItStrikes(unittest.TestCase):
    """Item 5654 said "one row struck", its lane struck none, and the driver
    struck it at the booking by eye (2026-12-25)."""

    git, run_book = TheBookingIsItsCommit.git, TheBookingIsItsCommit.run_book
    ROW = '- **A-1 / mark {}** \u2014 {}. Read at: fight (0x00500100). early.\n'

    def setUp(self):
        TheBookingIsItsCommit.setUp(self)
        self.ledger = self.repo / book.READINGS[0]
        self.ledger.parent.mkdir(parents=True)
        for rel in book.READINGS[1:]:
            (self.repo / rel).write_text((book.ROOT / rel).read_text())
        self.write()
        self.says(4723, 'Its count is a row of the list, and one row\nstruck.')
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'Book 4700: the item')

    def write(self, *struck):
        self.ledger.write_text('# L\n\n' + ''.join(
            self.ROW.format(n, 'BUILT `abc` (4728)' if n in struck else 'RATIFIED') for n in range(4)) + '\n## Counts\n')

    def says(self, item, words):
        text = self.queue.read_text()
        was = book.items(text)[item]
        self.queue.write_text(text.replace(was, was.rstrip('\n') + ' ' + words + '\n\n'))

    def lands(self, item, *struck):
        """A lane's branch, merged as the driver merges it."""
        self.git('checkout', '-q', '-b', f'worktree-att-{item}')
        (self.repo / f'{item}.rs').write_text('built\n')
        if struck:
            self.write(*struck)
        self.git('add', '-A')
        self.git('commit', '-q', '-m', f'Item {item}: built')
        self.git('checkout', '-q', 'main')
        self.git('merge', '-q', '--no-ff', '-m', f'Merge worktree-att-{item} (1 commits)', f'worktree-att-{item}')

    def booked(self, *items, extra=()):
        return self.run_book(*map(str, items), '-m', f'Book {" and ".join(map(str, items))}: it', *extra)

    def test_a_lane_that_struck_none_is_refused_with_both_counts(self):
        self.lands(4723)
        head = self.git('rev-parse', 'HEAD')
        code, said = self.booked(4723)
        self.assertEqual(code, 2, said)
        for part in ('item 4723 says `one row struck`', '4 open', '--strikes-differ'):
            self.assertIn(part, said)
        self.assertEqual(self.git('rev-parse', 'HEAD'), head)
        code, said = self.booked(4723, extra=('--strikes-differ', ' '))
        self.assertEqual(code, 2, said)
        code, said = self.booked(4723, extra=('--strikes-differ', 'the row was struck at the drain'))
        self.assertEqual(code, 0, said)
        self.assertIn('the row was struck at the drain', said)

    def test_a_lane_that_struck_it_books(self):
        self.lands(4723, 0)
        self.assertEqual(self.booked(4723)[0], 0)

    def test_a_row_the_driver_strikes_after_the_merge_books(self):
        self.lands(4723)
        self.write(2)
        code, said = self.booked(4723, extra=('--also', str(self.ledger)))
        self.assertEqual(code, 0, said)

    def test_another_lane_s_strike_is_not_this_one_s(self):
        self.lands(4723)
        self.lands(4726, 1)
        code, said = self.booked(4723)
        self.assertEqual(code, 2, said)
        self.assertIn('struck 0', said)

    def test_two_items_booked_together_are_read_together(self):
        self.says(4726, 'Its count is the ledger, 2 rows struck.')
        self.git('commit', '-qam', 'The words')
        self.lands(4723, 0)
        self.lands(4726, 0, 1)
        code, said = self.booked(4723, 4726)
        self.assertEqual(code, 2, said)
        self.write(0, 1, 2)
        self.assertEqual(self.booked(4723, 4726)[0], 0)

    def test_an_item_that_strikes_nothing_or_names_no_number_asks_nothing(self):
        self.lands(4726)
        self.assertEqual(self.booked(4726)[0], 0)

    def test_one_ledger_row_struck_is_a_count_too(self):
        # Items 5668 to 5674 and 5706 to 5708 wrote it so, and none was asked.
        self.says(4726, 'Its count is one ledger row struck (A-1).')
        self.git('commit', '-qam', 'The words')
        self.lands(4726)
        code, said = self.booked(4726)
        self.assertEqual(code, 2, said)
        self.assertIn('item 4726 says `one ledger row struck`', said)

    def journal(self, item, words):
        path = self.repo / 'docs' / 'journal' / f'2026-12-28-item-{item}.md'
        path.parent.mkdir(exist_ok=True)
        path.write_text(f'# Item {item}\n\nBuilt.\n\n{words}\n')

    def test_a_row_the_journal_says_is_built_and_the_ledger_holds_open(self):
        self.journal(4726, "- **The ledger's row this strikes** (one, BUILT): A-1's mark,\n  open again.\n- Another.")
        self.lands(4726)
        code, said = self.run_book('--check')
        self.assertEqual(code, 0, said)
        self.assertIn('Item 4726', said)
        code, said = self.booked(4726)
        self.assertEqual(code, 2, said)
        for part in ('docs/journal/2026-12-28-item-4726.md', 'A-1 / mark 0', '--strikes-differ', "BUILT `<sha>` (item 4726"):
            self.assertIn(part, said)
        self.assertEqual(self.booked(4726, extra=('--strikes-differ', 'a pass struck it'))[0], 0)

    def test_a_title_the_journal_quotes_is_the_row_named(self):
        self.journal(4726, 'Ledger row: "A-1 / mark 2", BUILT `0123abc`.')
        self.lands(4726, 0)  # another of the family is down, and this one is not
        code, said = self.booked(4726)
        self.assertEqual(code, 2, said)
        self.assertIn('A-1 / mark 2', said)
        self.assertNotIn('mark 3', said)

    def test_a_row_struck_a_plan_and_none_struck_ask_nothing(self):
        for words, struck in (('Ledger row: "A-1 / mark 0", BUILT `0123abc`.', (0,)),
                              ("Ledger rows: A-1's mark narrowed. None struck, none BUILT.", ()),
                              ("Then the ledger's two rows are struck. A-1's is a build of its own.", ()),
                              ('The ledger: A-9 / a family with no open row, BUILT.', ())):
            with self.subTest(words):
                self.doCleanups()
                self.setUp()
                self.journal(4726, words)
                self.lands(4726, *struck)
                code, said = self.booked(4726)
                self.assertEqual(code, 0, said)
                self.assertNotIn('says is built', said)

    @unittest.skipUnless(git_has('58aa3b415'), 'the history is not in this clone')
    def test_item_5733_s_row_that_stays_ratified_is_no_strike(self):
        # The journal named A-26's row to say it is another's, beside two BUILT by 5714, and the booking
        # was passed with --strikes-differ (2026-12-29).
        self.assertEqual(book.built_refusals([5733], book.Tree(rev='58aa3b415')), [])

    def test_a_row_the_journal_says_stays_ratified_is_no_strike(self):
        for words in ('No row of the ledger is this item\'s: two are BUILT by 5714, and "mark 0", which stays RATIFIED.',
                      'The ledger: A-1 / mark 0 stays\nRATIFIED; the rest was BUILT by 5714.',
                      "The ledger's A-1 stays RATIFIED, and A-9's was BUILT by 5714."):
            with self.subTest(words):
                self.doCleanups()
                self.setUp()
                self.journal(4726, words)
                self.lands(4726)
                code, said = self.booked(4726)
                self.assertEqual(code, 0, said)

    def test_a_row_said_built_beside_one_that_stays_is_refused_still(self):
        for words in ('Of the ledger: "mark 2" is BUILT here, and "mark 0", which stays RATIFIED.',
                      'The ledger: "mark 0" stays RATIFIED. "mark 2" is BUILT.',
                      "No row of the ledger is another's: \"mark 2\" was RATIFIED and is BUILT."):
            with self.subTest(words):
                self.doCleanups()
                self.setUp()
                self.journal(4726, words)
                self.lands(4726)
                code, said = self.booked(4726)
                self.assertEqual(code, 2, said)
                self.assertIn('A-1 / mark 2', said)
                self.assertNotIn('mark 0', said.split('holds open')[1].split('. Item')[0])
                self.assertIn('`"<its title>" stays RATIFIED`', said)

    @unittest.skipUnless(git_has('e0dc0f0c6'), 'the history is not in this clone')
    def test_item_5693_s_row_is_named_until_the_driver_struck_it(self):
        self.assertEqual(book.built_refusals([5693], book.Tree(rev='e0dc0f0c6')), [])
        said = book.built_refusals([5693], book.Tree(rev='e0dc0f0c6^'))
        self.assertEqual(len(said), 1, said)
        self.assertIn('item-5693.md', said[0])
        self.assertIn('A-24 / ', said[0])

    @unittest.skipUnless(git_has('06f692dc0'), 'the history is not in this clone')
    def test_item_5654_s_merge_is_refused_and_the_driver_s_strike_books(self):
        for rev, want in (('06f692dc0', 1), ('a8f179fb4', 0)):
            text = book.Tree(rev='06f692dc0').read('docs/QUEUE.md')
            self.assertEqual(len(book.strike_refusals(text, [5654], book.Tree(rev=rev))), want)


class ALaneAtItsGate(unittest.TestCase):
    """Item 5716's booking moved `cities_tests.rs` under lane 5738's running gate, and the lane gated a second
    time, 48 minutes (2026-12-28). The process table is the test's own, never the host's."""

    git, run_book = TheBookingIsItsCommit.git, TheBookingIsItsCommit.run_book
    LANE = 4726
    GATE = ('/opt/homebrew/bin/python3.14 tools/release_gate.py /install --test-threads 4 --lane --item {} '
            '--tests cities:: row_207 --no-widen')

    def setUp(self):
        TheBookingIsItsCommit.setUp(self)
        for rel in ('crates/sim/src/shared.rs', 'crates/sim/src/cities/walls.rs', 'docs/CITIES.md'):
            (self.repo / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.repo / rel).write_text('one\ntwo\nthree\nfour\nfive\n')
        self.git('add', '-A')
        self.git('commit', '-q', '-m', 'Book 4700: the ground')
        self.gates = {7: (1, 3.0, 'zsh -c python3 tools/release_gate.py --lane --item 4726'),
                      8: (7, 23.4, self.GATE.format(self.LANE))}
        table = mock.patch.object(book, 'process_table', lambda: self.gates, create=True)
        table.start()
        self.addCleanup(table.stop)
        self.tree = self.repo / '.claude' / 'worktrees' / f'att-{self.LANE}'
        self.git('worktree', 'add', '-q', '-b', f'worktree-att-{self.LANE}', str(self.tree))

    def edit(self, tree, rel, line):
        path = tree / rel
        rows = path.read_text().split('\n') if path.exists() else []
        path.write_text('\n'.join([line, *rows[1:]]) if line.startswith('first') else '\n'.join([*rows, line]))
        for argv in (['add', '-A'], ['commit', '-q', '-m', f'{rel}: {line}']):
            subprocess.run(['git', *argv], cwd=tree, check=True, capture_output=True)

    def branch(self, *rels):
        self.git('checkout', '-q', '-b', 'worktree-att-4723')
        for rel in rels:
            self.edit(self.repo, rel, 'last')
        self.git('checkout', '-q', 'main')

    def lands(self, *rels):
        self.branch(*rels)
        self.git('merge', '-q', '--no-ff', '-m', 'Merge worktree-att-4723 (1 commits)', 'worktree-att-4723')

    def booked(self, *extra):
        return self.run_book('4723', '-m', 'Book 4723: it', *extra)

    def test_a_file_both_touch_refuses_with_its_name(self):
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.lands('crates/sim/src/shared.rs')
        head = self.git('rev-parse', 'HEAD')
        code, said = self.booked()
        self.assertEqual(code, 2, said)
        for part in ("item 4726's lane is at its gate", 'pid 8', '23 min', 'crates/sim/src/shared.rs', '--under-a-gate "<why>"'):
            self.assertIn(part, said)
        self.assertEqual(self.git('rev-parse', 'HEAD'), head)
        self.assertEqual(self.booked('--under-a-gate', ' ')[0], 2)
        code, said = self.booked('--under-a-gate', 'the lane stops its gate')
        self.assertEqual(code, 0, said)
        self.assertIn('the lane stops its gate', said)

    def test_it_is_asked_before_the_merge_too_and_books_nothing(self):
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.branch('crates/sim/src/shared.rs')
        was = self.queue.read_text()
        code, said = self.run_book('4723', '--before-merge')
        self.assertEqual(code, 2, said)
        self.assertIn('crates/sim/src/shared.rs', said)
        self.gates = {}
        code, said = self.run_book('4723', '--before-merge')
        self.assertEqual(code, 0, said)
        self.assertEqual(self.queue.read_text(), was)
        self.assertIn('4999', self.run_book('4999', '--before-merge')[1])  # no such branch: said, never green
        self.assertEqual(self.run_book('4999', '--before-merge')[0], 2)

    def test_a_document_alone_a_file_one_side_moved_and_no_gate_book(self):
        self.edit(self.tree, 'docs/CITIES.md', 'first')
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.lands('docs/CITIES.md', 'crates/sim/src/cities/walls.rs')
        code, said = self.booked()
        self.assertEqual(code, 0, said)

    def test_a_lane_past_its_gate_is_not_asked(self):
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.lands('crates/sim/src/shared.rs')
        self.gates.pop(8)
        self.assertEqual(self.booked()[0], 0)

    def test_a_file_the_gate_s_filters_read_is_said_and_refuses_nothing(self):
        # 10 of the 44 merges under a gate before 2026-12-29 changed one the lane had not touched, and each such
        # gate ended `land on this verdict`.
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.branch()
        self.git('checkout', '-q', 'worktree-att-4723')
        self.edit(self.repo, 'crates/sim/src/cities/walls.rs', '#[test]\nfn a_wall_stands() {}')
        self.git('checkout', '-q', 'main')
        self.git('merge', '-q', '--no-ff', '-m', 'Merge worktree-att-4723 (1 commits)', 'worktree-att-4723')
        code, said = self.booked()
        self.assertEqual(code, 0, said)
        self.assertIn("item 4726's gate reads crates/sim/src/cities/walls.rs", said)

    def test_a_merge_the_lane_took_already_is_not_under_its_gate(self):
        self.edit(self.tree, 'crates/sim/src/shared.rs', 'first')
        self.lands('crates/sim/src/shared.rs')
        subprocess.run(['git', 'merge', '-q', '-m', 'update', 'main'], cwd=self.tree, check=True, capture_output=True)
        code, said = self.booked()
        self.assertEqual(code, 0, said)


class TheBlindList(unittest.TestCase):
    """Gate-5661's red, eleven minutes in: item 5669, minted by the booking,
    cited a menu's handler no trace enters, and `blind::NEVER` did not list it."""

    tearDown, run_book = Bounds.tearDown, Bounds.run_book
    git_at = '016f67a8b'  # the mend

    def setUp(self):
        Bounds.setUp(self)
        self.logs = Path(self.dir.name) / 'logs'
        self.logs.mkdir()
        os.environ['RON_GAMELOG_DIR'] = str(self.logs)
        TrancheOf1221.export(self, 'Unit::seen', 'Unit::unseen', 'Unit::listed')
        self.seen, self.unseen, self.listed = 'Unit::seen@00401000', 'Unit::unseen@00401001', 'Unit::listed@00401002'
        self.blind(0x401002)
        self.trace('a.log', (2, 0), base=0x1000000)
        self.trace('b.log', (0, 0x1001000), base=0x1000000)
        self.doc = self.tree / 'docs' / 'UNITS.md'
        self.doc.write_text(f'`{self.listed}`\n')

    def blind(self, *never):
        src = (book.ROOT / book.BLIND_RS).read_text()
        for name, value in (('TRACES: &[&str]', '"a.log", // the first\n "b.log"'),
                            ('NEVER: &[u32]', ', '.join(f'{a:#x}' for a in never))):
            head = src.index(f'const {name} = &[')
            src = src[:head] + f'const {name} = &[{value}];' + src[src.index('\n];', head) + 3:]
        (self.tree / book.BLIND_RS).write_text(src)

    def trace(self, name, *records, base=0x400000):
        rows = [(0x544E4F52, 2, base, 0, 0, 3, 0, 0), *((*r, *[0] * (8 - len(r))) for r in records)]
        (self.logs / name).write_bytes(b''.join(struct.pack('<8I', *r) for r in rows) + b'cut')

    def mint(self, *cites):
        self.queue.write_text(self.base)
        self.new.write_text('4728. **Row 133** (a rules item). It reads ' + ' and '.join(f'`{c}`' for c in cites) + '.\n')
        return self.run_book('4723', '--with', str(self.new))

    def test_a_minted_citation_no_trace_enters_is_refused_before_the_booking(self):
        code, err = self.mint(self.seen, self.unseen)
        self.assertEqual(code, 2, err)
        self.assertIn('`Unit::unseen` at 00401001 is cited (QUEUE.md) and no trace in TRACES enters it', err)
        self.assertIn('NEVER', err)
        self.assertNotIn('Unit::seen`', err)
        self.assertEqual(self.queue.read_text(), self.base)

    def test_an_entered_a_listed_or_an_unknown_address_books(self):
        code, err = self.mint(self.seen, self.listed, 'Unit::seen@00499999')
        self.assertEqual(code, 0, err)

    def test_a_citation_that_leaves_with_its_item_or_a_row_now_entered_is_refused(self):
        self.doc.unlink()
        code, err = self.mint(self.seen)
        self.assertEqual(code, 2, err)
        self.assertIn('`Unit::listed` at 00401002 is no longer cited', err)
        self.blind(0x401000)
        code, err = self.mint(self.seen, self.listed)
        self.assertIn('`Unit::seen` at 00401000 is now entered', err)

    def test_a_trace_is_read_a_piece_at_a_time_and_never_whole(self):
        """The gate of 2026-12-27 stopped the offline suite at 1,234 MiB of a 1,024 MiB
        budget: `entered` read each trace whole, and one log is 1.9 GiB."""
        self.trace('a.log', (0, 0x401000), (7, 0x1), (0, 0x401004), (0, 0x401008), (9, 0x2), (0, 0x40100c), (0, 0x401010))
        path = self.logs / 'a.log'
        book.ENTERED.clear()
        whole, piece = Path.read_bytes, book.TRACE_PIECE
        Path.read_bytes = lambda self: (_ for _ in ()).throw(AssertionError(f'{self} was read whole'))
        book.TRACE_PIECE = 3 * 32
        try:
            got = book.entered(path, [(0x2000, 9), (0x3000, 5)])
        finally:
            Path.read_bytes, book.TRACE_PIECE = whole, piece
            book.ENTERED.clear()
        self.assertEqual(got, {0x401000, 0x401004, 0x401008, 0x40100c, 0x401010, 0x402000})

    def test_a_hooked_function_is_entered_by_its_record_and_a_territory_report_cites_nothing(self):
        index = Path(os.environ['HOME']) / 'ghidra-projects' / 'decomp' / 'INDEX.tsv'
        index.write_text(index.read_text() + '00591ef0\tGame::do_frame\tx.c\n')
        audit = self.tree / 'docs' / 'audit'
        audit.mkdir()
        (audit / '2026-10-01-territory-units.md').write_text(f'`{self.unseen}`\n')
        code, err = self.mint(self.seen, 'Game::do_frame@00591ef0')
        self.assertEqual(code, 0, err)

    def test_a_machine_without_a_trace_or_with_a_cold_one_says_it_skipped(self):
        (self.logs / 'b.log').unlink()
        code, err = self.mint(self.unseen)
        self.assertEqual(code, 0, err)
        self.assertIn('the blind list is not checked', err)

    def test_the_grammar_is_the_rust_s_own_case(self):
        body, _ = book.rust_fn(book.Tree(), book.BLIND_RS, 'a_citation_is_a_name_an_at_and_an_address')
        text = book.unescape(re.search(r'let text = "((?:\\.|[^"\\])*)"', body, re.S).group(1))
        want = [int(a.replace('_', ''), 16) for a in re.findall(r'0x([0-9a-f_]+)', body[body.index('vec!['):])]
        self.assertEqual(len(want), 4)
        self.assertEqual(book.cited(text), want)

    def test_a_guard_that_changed_its_rule_refuses(self):
        path = self.tree / book.BLIND_RS
        path.write_text(path.read_text().replace('rel.contains("-territory-")', 'rel.contains("-land-")'))
        code, err = self.mint(self.seen)
        self.assertEqual(code, 2, err)
        self.assertIn('citations', err)

    @unittest.skipUnless(git_has('016f67a8b'), 'the history is not in this clone')
    def test_item_5669_s_booking_is_refused_and_its_mend_is_not(self):
        os.environ['HOME'] = REAL_HOME
        del os.environ['RON_GAMELOG_DIR']
        for rev, moved in (('016f67a8b^', True), ('016f67a8b', False)):
            tree = book.Tree(rev=rev)
            said = book.blind_refusals(tree.read('docs/QUEUE.md'), tree)
            if tree.notes:
                self.skipTest(tree.notes[0])
            self.assertEqual(len(said), moved, said)
            self.assertEqual(any('`MainMenuBase::on_key_click` at 0059a670 is cited (QUEUE.md)' in s for s in said), moved)


if __name__ == '__main__':
    unittest.main()
