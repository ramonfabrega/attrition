"""book.py: a booking swaps one item's paragraph and touches no other.

The case is the tranche of 2026-11-26's: a hand-rolled booking matched an
item's end by its stop sentence, the sentence was wrapped across two lines
in that paragraph and whole in the next, and the next item left with it.
"""
import contextlib
import difflib
import io
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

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

- A line.
"""

NEW = """4728. **Row 133's units from 3690** (a rules item). Item 4723 built the refusal. It stops when two
landings running move no column.
"""


class Book(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.queue = Path(self.dir.name) / 'QUEUE.md'
        self.queue.write_text(QUEUE)
        self.new = Path(self.dir.name) / 'new.md'
        self.new.write_text(NEW)

    def tearDown(self):
        self.dir.cleanup()

    def run_book(self, *argv):
        return book.main(['--queue', str(self.queue), *argv])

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

GUARD = book.ROOT / 'crates' / 'sim' / 'src' / 'docs_guard.rs'

CHECKSUM_RS = """pub const CHECKSUM_REPRODUCED: (usize, usize) = (15, 15);
pub const CHECKSUM_PACKET: (&str, i64, u64) = ("run1562", 91, 3201);
/// a comment that names CHECKSUM_STATE
pub const CHECKSUM_STATE: (usize, usize, u64, u64) = (9, 12, 425_499, 425_499);
"""

PACKETS_RS = """const CENSUS: (usize, usize, usize, usize, usize, usize, usize) = (194, 87, 7, 12, 1, 3, 84);
pub(crate) const PACKETS_SCORE: (usize, usize, usize) = (107, 1053, 1053);
pub(crate) const PACKETS_ON_DISK: usize = CENSUS.0;
"""

CHECKSUM_LINE = ('Checksum: instrument 15 of 15 lines (run1562 f91) · state 9 of 12 lines, 425,499 of 425,499 '
                 'bytes · packets 107 of {} · lines 1,053 of 1,053')

LANES = "**The lanes** (who is seated and what a freed seat takes): every seat free."


def git_has(rev):
    return subprocess.run(['git', 'cat-file', '-e', f'{rev}^{{commit}}'], cwd=book.ROOT,
                          capture_output=True).returncode == 0


class Bounds(unittest.TestCase):
    """The tree a booking is checked against is a directory of the Rust that
    holds the bounds and pins: the real guard, and a packet census of its own."""

    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        d = Path(self.dir.name)
        self.tree = d / 'tree'
        for rel, text in ((book.GUARD, GUARD.read_text()),
                          ('crates/rondata/src/checksum.rs', CHECKSUM_RS),
                          ('crates/rondata/src/diff/checksum_lines/packets.rs', PACKETS_RS)):
            (self.tree / rel).parent.mkdir(parents=True, exist_ok=True)
            (self.tree / rel).write_text(text)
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

    def test_the_gated_tip_passes_and_every_line_is_read(self):
        tree = book.Tree(rev='594ec5409')
        text = tree.read('docs/QUEUE.md')
        self.assertEqual(book.refusals(text, tree), [])
        self.assertEqual(sorted(book.checked_lines(text, tree)),
                         ['Checksum:', 'Lobby:', 'Renderer:', 'Start:', 'Structure:'])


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


if __name__ == '__main__':
    unittest.main()
