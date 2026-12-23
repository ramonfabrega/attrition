"""The queue ledger reads an item number of any width the queue has minted.

Parked 1006, the eighteenth pass: every pattern in `tools/queueledger.py`
was `\\d{1,3}`, so from item 1000 on `1002. ` booked nothing and `(1003)`
parked nothing. The counts stood still for a tranche (492 booked, 532
live) and an item could leave the queue in silence — the one failure the
ledger exists to catch. These fail on that tree.
"""
from pathlib import Path
import importlib.util
import re
import unittest
import subprocess
import tempfile
from unittest.mock import patch
import contextlib
import io

TOOLS = Path(__file__).resolve().parent.parent
SPEC = importlib.util.spec_from_file_location('queueledger', TOOLS / 'queueledger.py')
queueledger = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(queueledger)


class FourDigitItems(unittest.TestCase):
    def test_a_four_digit_item_is_booked(self):
        text = 'prose\n\n1061. **Great Lakes\' second word**\n    (1052).\n\n997. **older**\n'
        self.assertEqual(queueledger.booked(text), {1061, 997})

    def test_a_four_digit_park_is_live(self):
        self.assertEqual(queueledger.parens('(1006) **the ledger** and (1050/1051)'),
                         {1006, 1050, 1051})

    def test_a_call_s_argument_is_not_a_park(self):
        # Loop 3103: `(on - 1).min(7)` in docs/PARKED.md read as park 7 and the
        # ledger noted it live on every gate of the forty-first tranche.
        self.assertEqual(queueledger.parens('`ally_i.min(7)` and (1006); f(1050) x (1051)'), {1006, 1051})

    def test_a_wrapped_sentence_is_still_not_an_item(self):
        # The blank line is the discriminator, at any width.
        text = 'the word is\n4924. East Indies follows.\n'
        self.assertEqual(queueledger.booked(text), set())

    def test_a_five_digit_number_is_a_frame(self):
        # Frames run to 24,000; an item number of five digits is a century
        # of tranches away, and `(18140)` is a capture's length.
        self.assertEqual(queueledger.parens('(18140) and (24000)'), set())
        self.assertEqual(queueledger.booked('\n24000. **no**\n'), set())

    def test_the_references_read_four_digits(self):
        refs = queueledger.references('takes 1061; item 1050 and items 1019; 1048 closes')
        self.assertEqual(refs, {1061, 1050, 1019, 1048})

    def test_a_line_s_count_is_not_a_reference(self):
        # The pass of 2026-11-27, second: `items` is a checksum line too, and
        # a booking that wrote its count, "items 5850 -> 6187", read as item
        # 5850, "referred to and never booked", and turned a joint gate red at
        # its first step. A number an arrow follows is a count that moved.
        refs = queueledger.references('groups, cities and items 5850 -> 6187; items 412 → 9; item 1050 -> done')
        self.assertEqual(refs, set())
        self.assertEqual(queueledger.references('items 1019; item 1050, then'), {1019, 1050})

    def test_the_journal_names_four_digits(self):
        named = queueledger.named_in('## 2026-09-28 — item 1052: the army\nitems 1040, 1034 and 997\n')
        self.assertEqual(named, {1052, 1040, 1034, 997})

    def test_no_pattern_is_three_digits_wide(self):
        source = (TOOLS / 'queueledger.py').read_text()
        self.assertFalse('{1,3}' in source.split('"""', 2)[2], 'a pattern spells its own width')


class TheParkedFileIsGone(unittest.TestCase):
    # DECISIONS 125: docs/PARKED.md is archived, and a parked finding lives
    # in the journal file of the item that found it.
    def test_a_cited_park_is_read_only_after_the_word(self):
        text = ('held out (parked 4124a); kills (4118a to 4118c) and (parked 4058a, 4058b); '
                'parked 4141a to 4141c; run1561a and frame 4118a stand outside it; parked 1713 is an item')
        self.assertEqual(queueledger.cited_parks(text), {'4124a', '4058a', '4058b', '4141a', '4141c'})

    def test_a_park_resolves_in_the_index_or_its_item_s_journal(self):
        index = '# index\n\n- (4124a) the 80 leaves\n- (1224) fifteen seams\n'
        journals = {4200: '## Parked\n\n- **4200a. A thing found**: text\n', 4201: 'names 4200b in passing'}
        cited = {'4124a', '4200a', '4200b', '4201a'}
        # 4200b is written in 4201's journal, not in 4200's: the id names its item.
        self.assertEqual(queueledger.unresolved_parks(cited, index, journals), ['4200b', '4201a'])

    def test_the_archive_is_pinned_to_a_commit_that_holds_the_file(self):
        self.assertRegex(queueledger.ARCHIVE_REV, r'^[0-9a-f]{40}$')
        self.assertEqual(queueledger.QUEUES, ['docs/QUEUE.md'])
        held = queueledger.git('show', '%s:%s' % (queueledger.ARCHIVE_REV, queueledger.ARCHIVE_PATH))
        self.assertGreater(len(held), 1_000_000)
        rows = len(re.findall(r'^- \(', queueledger.ARCHIVE_INDEX.read_text(), re.M))
        self.assertLessEqual(rows, queueledger.ARCHIVE_ROWS)
        self.assertGreater(rows, 0)


class HistoricalBlobs(unittest.TestCase):
    def test_batch_preserves_show_bytes_order_and_repeated_requests(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            subprocess.run(['git', 'init', '-q', d], check=True)
            refs = []
            # Long body, blank body and multibyte text exercise exact byte lengths.
            for data in [b'\n1061. **first**\n', b'', ('é\r\n' * 20000).encode()]:
                result = subprocess.run(['git', 'hash-object', '-w', '--stdin'], cwd=root,
                                        input=data, check=True, capture_output=True)
                refs.append(result.stdout.decode().strip())
            refs = refs[::-1] + refs[:1]
            with patch.object(queueledger, 'ROOT', root):
                expected = [queueledger.git('show', ref) for ref in refs]
                self.assertEqual(list(queueledger.historical_blobs(refs)), expected)
                self.assertEqual(list(queueledger.historical_blobs([])), [])
                with self.assertRaises(RuntimeError):
                    list(queueledger.historical_blobs(['0' * 40]))
                with self.assertRaises(RuntimeError):
                    list(queueledger.historical_blobs(['HEAD\nHEAD']))

    def test_a_ledger_that_reads_no_queue_fails(self):
        # Loop 4041 (the seventy-sixth pass): the queue files were read only
        # when they existed, so a moved or renamed docs/QUEUE.md left `ever`
        # empty and the guard printed "0 numbers ever booked" and exited 0.
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root/'docs/journal').mkdir(parents=True)
            (root/'docs/audit').mkdir()
            subprocess.run(['git', 'init', '-q', d], check=True)
            journal = root/'docs/JOURNAL.md'; journal.write_text('')
            ledger = root/'docs/audit/queue-ledger.md'; ledger.write_text('')
            with patch.multiple(queueledger, ROOT=root, JOURNAL=journal, JOURNAL_DIR=root/'docs/journal', LEDGER=ledger,
                                ARCHIVE_REV=None, ARCHIVE_INDEX=root/'docs/audit/parked-archive.md'):
                output = io.StringIO()
                with contextlib.redirect_stdout(output):
                    code = queueledger.main()
                self.assertEqual(code, 1, output.getvalue())
                self.assertIn('docs/QUEUE.md', output.getvalue())
                self.assertIn('Loop 4041', output.getvalue())

    def test_silent_deletion_still_fails_against_both_readers(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root/'docs/journal').mkdir(parents=True)
            (root/'docs/audit').mkdir()
            subprocess.run(['git', 'init', '-q', d], check=True)
            queue = root/'docs/QUEUE.md'
            queue.write_text('\n1061. **must be accounted for**\n')
            subprocess.run(['git', 'add', '.'], cwd=root, check=True)
            subprocess.run(['git', '-c', 'user.name=Authored', '-c', 'user.email=authored@example.invalid',
                            'commit', '-qm', 'authored'], cwd=root, check=True)
            queue.write_text('')
            journal = root/'docs/JOURNAL.md'; journal.write_text('')
            ledger = root/'docs/audit/queue-ledger.md'; ledger.write_text('')
            with patch.multiple(queueledger, ROOT=root, JOURNAL=journal, JOURNAL_DIR=root/'docs/journal', LEDGER=ledger,
                                ARCHIVE_REV=None, ARCHIVE_INDEX=root/'docs/audit/parked-archive.md'):
                def result():
                    output = io.StringIO()
                    with contextlib.redirect_stdout(output): code = queueledger.main()
                    return code, output.getvalue()
                failed = result()
                self.assertEqual(failed[0], 1)
                self.assertIn('1061', failed[1])
                with patch.object(queueledger, 'historical_blobs', side_effect=lambda refs: (queueledger.git('show', ref) for ref in refs)):
                    self.assertEqual(result(), failed)
                journal.write_text('item 1061: accounted for\n')
                passed = result()
                self.assertEqual(passed[0], 0)
                with patch.object(queueledger, 'historical_blobs', side_effect=lambda refs: (queueledger.git('show', ref) for ref in refs)):
                    self.assertEqual(result(), passed)


class ARunTheQueueNamesIsFiled(unittest.TestCase):
    """The pass of 2026-12-17, second: three passes took their open rows'
    ranges and filed none (run2490 to run2492, run2502 to run2507), and
    `brief.py` refused the next tranche's first notes on them."""

    RUNS = '## run2494 — row 31\n\ntext\n\n## run1561a — a twin\n\n## run2504 — ranges\n'

    def test_a_named_run_with_no_section_is_unfiled(self):
        queue = '5303. **row 111** (run2498 the score\'s take, run2502 its ranges).\n'
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS + '## run2498 — row 111\n'), ([2502], []))

    def test_a_filed_run_and_a_twin_are_accounted_for(self):
        queue = 'run2494 the score\'s take; run2504\'s ranges; with a person\'s orders (run1561, run1561a)'
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS), ([], []))

    def test_a_run_said_to_come_is_not_owed_a_section(self):
        queue = ('a ranges take from 10,943 (run2508 reserved; groups). The next mint is 5309, '
                 'the next\nrun 2509. Elsewhere: run2508), row 111.')
        self.assertEqual(queueledger.named_runs(queue), {2508: True, 2509: True})
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS), ([], []))
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS, lambda n: False), ([], []))

    def test_a_range_said_reserved_says_it_of_each_run(self):
        for said in ('run2880 to 2883', 'run2880 to run2883', 'runs 2880 to 2883', 'run 2880\nto 2883'):
            with self.subTest(said=said):
                queue = f'5553. **the column** ({said} reserved).'
                self.assertEqual(queueledger.named_runs(queue), dict.fromkeys(range(2880, 2884), True))
                self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS), ([], []))
                self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS, lambda n: n == 2882), ([], [2882]))
        # A range named as made is still owed its first run's section.
        self.assertEqual(queueledger.unfiled_runs('run2880 to 2883 taken', self.RUNS), ([2880], []))

    def test_a_reserved_run_that_stands_on_disk_is_a_note(self):
        # A lane out on its item has made its take and files it at its
        # landing: the driver's reflex says so and does not fail on it.
        queue = 'a ranges take from 10,943 (run2508 reserved); the next run 2509.'
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS, lambda n: n == 2508), ([], [2508]))

    def test_a_run_said_to_be_a_live_item_s_is_to_come_and_owed_once_it_leaves(self):
        # The tranche of 2026-12-22's lanes line, each as it was written.
        # The first read as filed because item 5533's landing had filed it.
        queue = ("**The lanes** (notes in `seat-1223/`; run2873 is 5533's). And run2874 is 5539's.\n\n"
                 '5533. **a city** (a rules item).\n\n5539. **a bonus** (a rules item).\n')
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS), ([], []))
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS, lambda n: n == 2874), ([], [2874]))
        self.assertEqual(queueledger.unfiled_runs(queue.replace('5539. **', '5540. **'), self.RUNS), ([2874], []))
        # A take that is the item's is a take made.
        self.assertEqual(queueledger.unfiled_runs(queue.replace("5539's.", "5539's ranges."), self.RUNS),
                         ([2874], []))

    def test_a_take_named_as_made_is_owed_its_section(self):
        # The pass took run2508 and rewrote the item to name it as made.
        queue = '5306. **row 31** (run2494 the score\'s take; run2508 its ranges from 10,943).'
        self.assertEqual(queueledger.unfiled_runs(queue, self.RUNS, lambda n: True), ([2508], []))

    def test_a_word_that_is_not_a_run_names_none(self):
        self.assertEqual(queueledger.named_runs('the runner, a rerun 2508 times, run 24000 frames, runs 12'), {})

    def test_the_tree_s_queue_names_only_filed_runs(self):
        # The check on this tree's own files, through `main`: a queue that
        # names an unfiled run fails the reflex, not the next brief.
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = queueledger.main()
        self.assertNotIn('does not file them', out.getvalue())
        self.assertEqual(code, 0, out.getvalue())


if __name__ == '__main__':
    unittest.main()
