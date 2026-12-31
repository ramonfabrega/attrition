"""A brief is the frame, the queue's own words, and what is reserved
(parked 1137, the nineteenth pass).

Until this tool a brief was the previous brief: the commander read the last
commander's from the job's scratch directory, copied the lane's last one and
edited it. What a steering pass ruled reached a worker as a clause added to
the copy, nothing ever left one, and the item before's sentences rode along
— ten journals of twenty found one. The frame is a file in git that the
pass writes, the item is quoted from `docs/QUEUE.md` and never retold, and
the checklist is held to the frame: a row no section carries fails here.
"""
import io
import contextlib
import re
import sys
import unittest
import unittest.mock
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import brief  # noqa: E402

QUEUE = '''# The queue

## Where things stand

**Opener: the commander resumes.**

## The queue

In dependency order.

1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),
    at index 0, widened on run382. No mechanism is named.

1127. **East Indies' second word: frame 6151, ours 9 draws against 8**
    (1120), at index 0. No mechanism is named.

1131. **Chapter thirty-eight's word: frame 878, ours 7 draws against 5**
    (1113). No mechanism is named.

## How to maintain this file

- Rewrite it.
'''


def checklist():
    text = (ROOT / 'docs/audit/README.md').read_text()
    a = text.index('## The brief checklist\n')
    b = text.index('## How a second reading is run')
    return text[a:b]


def row_numbers(text):
    """The item numbers a checklist row is filed under: every number of a
    parenthesis that opens on one — but not an example's (`976's`), a
    parked successor's (`parked 1134`) or a date's."""
    out = set()
    for group in re.findall(r'\((\d{3,4}\b[^()]*)\)', text):
        out.update(re.findall(r"(?<!parked )\b(\d{3,4})\b(?!'s|-\d)", group))
    return out


class TheAlwaysSet(unittest.TestCase):
    def test_every_kind_s_lane_gate_runs_the_blind_pin(self):
        # Loop 2989 (2976's booking gate, red on its first commit): a
        # document lane cited nineteen functions no trace enters, and its
        # lane gate (`--tests nations::`) never ran
        # `the_blind_list_is_the_pinned_residue`, so the re-pin fell to the
        # booking gate's second commit. The pin is 0.4 s; every kind runs it.
        for kind in brief.ALWAYS_TESTS:
            if kind in brief.WHOLE:
                # Loop 4022: a structure lane gates whole, `blind::` among
                # every test; it names no filter.
                self.assertEqual(brief.filters(kind, []), [], kind)
                continue
            self.assertIn('blind::', brief.filters(kind, ['nations::'] if kind != 'sweep' else []), kind)
        self.assertEqual(set(brief.ALWAYS_TESTS), set(brief.KINDS))
        # A reading lane (DECISIONS 84) moves no word: its gate is the blind
        # pin alone, and it names no filter of its own.
        self.assertEqual(brief.filters('reading', []), ['blind::'])
        self.assertNotIn('first_parting', brief.filters('reading', []))

    def test_a_word_lane_s_gate_runs_the_audited_guard(self):
        # Loop 3880: a melee or pair word that closes whole is held to an
        # `audited!` row or an `OWED` line, and 3862's and 3873's lane gates
        # never ran the guard, so each took a second commit and a re-gate at
        # the booking gate. The guard alone, never the module: `diff::audit::`
        # also reads the long words' dumps.
        guard = 'audit::every_whole_scoreboard_word_is_audited'
        for kind in ('residue', 'chapter'):
            self.assertIn(guard, brief.filters(kind, ['airbase_melee::']), kind)
            self.assertNotIn('diff::audit::', brief.ALWAYS_TESTS[kind], kind)
        for kind in ('reading', 'coverage', 'sweep'):
            self.assertNotIn(guard, brief.filters(kind, []), kind)


class TheFrameHoldsTheChecklist(unittest.TestCase):
    def test_every_row_of_the_checklist_is_in_a_section_of_the_frame(self):
        live = re.sub(r'~~.*?~~', '', checklist(), flags=re.S)
        rows = row_numbers(live)
        self.assertGreater(len(rows), 60)
        frame = row_numbers(brief.FRAME.read_text())
        self.assertEqual(sorted(rows - frame - brief.NOT_A_BRIEF_S), [],
                         'rows of the checklist that no section of tools/brief/frame.md carries')

    def test_the_frame_carries_no_struck_row(self):
        struck = set()
        for gone in re.findall(r'~~(.*?)~~', checklist(), flags=re.S):
            struck |= row_numbers(gone)
        self.assertIn('726', struck)
        live = row_numbers(re.sub(r'~~.*?~~', '', checklist(), flags=re.S))
        frame = row_numbers(brief.FRAME.read_text())
        self.assertEqual(sorted((struck - live) & frame), [])

    def test_a_scratch_path_the_frame_shows_stops_on_an_unset_variable(self):
        # Item 5578: `rm $D/?.log` raised a permission prompt that held the
        # lane two minutes; `${D:?}` cannot reach the root, and raises none.
        shown = re.findall(r'\$\{?\w+[^/`\s]*/', brief.FRAME.read_text())
        self.assertTrue(shown)
        self.assertEqual([path for path in shown if not path.endswith(':?}/')], [])

    def test_the_frame_is_held_to_its_ceiling(self):
        # Parked 1226: the frame took a dozen rows a pass and shed none —
        # 10,125 characters to 12,959 in the twentieth pass, where a brief's
        # length had been measured as a cost. The ceiling is the size the
        # last pass left the frame at, and a pass that adds a row strikes
        # one; it may only fall. The twenty-seventh pass added a kind
        # (`sweep`) no word lane reads, so the measure is each kind's own
        # sections — the brief a worker reads — never the file.
        body = brief.sections(brief.FRAME.read_text())
        for kind, names in brief.KINDS.items():
            self.assertLessEqual(sum(len(body[n]) for n in names), brief.FRAME_CEILING, kind)
        # The reading kind (DECISIONS 84) is one new section on the shared
        # four, and the section stays a page.
        self.assertIn('reading', brief.KINDS)
        self.assertLessEqual(len(body['reading-item']), 1600)

    def test_every_kind_s_sections_are_in_the_frame(self):
        have = set(brief.sections(brief.FRAME.read_text()))
        for kind, names in brief.KINDS.items():
            self.assertEqual([n for n in names if n not in have], [], kind)


class ABriefIsComposed(unittest.TestCase):
    def compose(self, item, kind='residue', **kw):
        args = dict(queue=QUEUE, frame=brief.FRAME.read_text(), base='abc1234',
                    model='Opus 5.5', runs=['run423', 'run424'], sections=[], read=[], note='',
                    tests=['sahara_coverage::', 'floors::'])
        args.update(kw)
        return brief.compose(item, kind, **args)

    def test_a_sweep_or_chapter_brief_s_gate_takes_no_widen_and_a_residue_brief_s_does_not(self):
        # DECISIONS 83: the AI lane's gate widens to every timed test on a sim
        # path, because it moves pins; the other kinds leave the timed suite
        # to the booking gate, as item 1567 meant.
        queue = QUEUE.replace("1131. **Chapter thirty-eight's word", "1131. **The sweep's next batch")
        self.assertIn(' --no-widen`', self.compose(1131, 'sweep', queue=queue, tests=[]))
        self.assertIn(' --no-widen`', self.compose(1131, 'chapter'))
        self.assertNotIn('--no-widen', self.compose(1133))
        # A reading lane (DECISIONS 84) runs no capture and moves no pin
        # but the blind list: the fast suite and `blind::`, no widening.
        self.assertIn('--tests blind:: --no-widen`', self.compose(1131, 'reading', tests=[]))

    def test_the_queue_s_own_mark_decides_the_widening_before_the_kind_does(self):
        # DECISIONS 133 §2: item 4204 was marked whole, went out on a start
        # lane's filters with --no-widen, and its eight reds were found by
        # the booking gate; six residue lanes on scoped items skipped
        # nothing. The mark is the queue's, in the item's first parenthesis.
        head = '1133. **Great Sahara\'s word: frame 8, ours 6 draws against 7** (1066),'
        whole = QUEUE.replace(head, head.replace('(1066),', '(rules; **whole**; 1066),'))
        scoped = QUEUE.replace(head, head.replace('(1066),', '(rules; scoped; 1066),'))
        self.assertNotIn('--no-widen', self.compose(1133, 'chapter', queue=whole))
        self.assertIn(' --no-widen`', self.compose(1133, 'residue', queue=scoped))
        self.assertEqual(brief.queue_mark(brief.open_items_text(whole)[1133]), 'whole')
        self.assertEqual(brief.queue_mark(brief.open_items_text(scoped)[1133]), 'scoped')
        self.assertIsNone(brief.queue_mark(brief.open_items_text(QUEUE)[1133]))
        # The pass of 2026-11-16's 4291: the kind and the mark by a comma.
        comma = QUEUE.replace(head, head.replace('(1066),', '(a rules item, whole; 1066),'))
        self.assertEqual(brief.queue_mark(brief.open_items_text(comma)[1133]), 'whole')
        comma = QUEUE.replace(head, head.replace('(1066),', '(an `input` item, scoped; 1066),'))
        self.assertEqual(brief.queue_mark(brief.open_items_text(comma)[1133]), 'scoped')

    def test_a_note_s_lane_gate_without_tests_or_whole_is_refused(self):
        # Loop 3489: `--lane --item N` with no `--tests` is refused by the
        # gate (exit 2), so a note that briefs it hands the lane a gate that
        # cannot run, and the lane ran the booking gate instead.
        for bad in ('The gate: `python3 tools/release_gate.py ~/game --lane --item 3486`.',
                    'Gate with `python3 tools/release_gate.py ~/game --test-threads 4\n  --lane --item 3486`, backgrounded.',
                    'gate: python3 tools/release_gate.py ~/game --lane --item 3486'):
            with self.subTest(note=bad), self.assertRaises(ValueError) as caught:
                self.compose(1133, note=bad)
            self.assertIn('Loop 3489', str(caught.exception))
            self.assertIn('--whole', str(caught.exception))
        for good in ('The gate: `python3 tools/release_gate.py ~/game --lane --whole --item 3486`.',
                     'Gate with `python3 tools/release_gate.py ~/game --lane --item 3486\n  --tests poolshot::`.',
                     'No gate flag named here; a lane-gate is the frame\'s.'):
            with self.subTest(note=good):
                self.assertIn('## This item', self.compose(1133, note=good))

    def test_the_item_is_the_queue_s_own_words(self):
        text = self.compose(1133)
        self.assertIn("1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),\n"
                      "    at index 0, widened on run382. No mechanism is named.", text)
        self.assertNotIn('East Indies\' second word: frame 6151, ours 9 draws against 8** (1120),\n'
                         '    at index 0. No', text.split('## The other lanes')[0])

    def test_an_item_the_queue_does_not_book_is_refused(self):
        with self.assertRaisesRegex(ValueError, '1140'):
            self.compose(1140)

    def test_a_row_lane_s_brief_carries_the_readings_ledger(self):
        # DECISIONS 165 §3: item 4852 spent a first act on a listing the
        # ledger held ratified. The open rows are on the desk of a lane that
        # chases a word, and of no other kind.
        rows = lambda: ['2 open', "A-3 / the wonder's term: Type::get_cost; ours no site named"]  # noqa: E731
        text = self.compose(1133, ledger=rows)
        section = text.split("## The readings' ledger, read for you")[1].split('\n## ')[0]
        self.assertIn('2 open', section)
        self.assertIn('Type::get_cost', section)
        self.assertIn('tools/ledger.py <function or address>', section)
        self.assertIn("The readings' ledger", self.compose(1131, 'chapter', ledger=rows))
        self.assertNotIn("The readings' ledger", self.compose(1131, 'sweep', queue=QUEUE, tests=[], ledger=rows))
        self.assertNotIn("The readings' ledger", self.compose(1133))

    def test_a_ledger_row_another_item_holds_is_said_on_the_desk(self):
        # The pass of 2026-12-20, second: item 5431 was seated on the
        # ledger's rows and item 5436, a row's lane with the same rows on its
        # desk, built one of its sites (`is_corner`) and dropped the copy at
        # the driver's word. An item that names the ledger's section holds
        # those rows, and every other row lane's desk says so.
        rows = lambda: ['2 open', "A-13 / the walk: Groups::push_group; ours groups/group/pool.rs"]  # noqa: E731
        queue = QUEUE.replace('(1120), at index 0. No mechanism is named.',
                              "(1120), at index 0. The ledger's A-13 rows on groups are this item's.")
        section = self.compose(1133, queue=queue, ledger=rows).split("## The readings' ledger, read for you")[1]
        self.assertIn('**Item 1127 holds rows of this ledger**', section.split('\n## ')[0])
        self.assertIn('its to build', section.split('\n## ')[0])
        # The holder's own desk carries no warning against itself, and a queue that names none carries none.
        own = self.compose(1127, queue=queue, ledger=rows).split("## The readings' ledger, read for you")[1]
        self.assertNotIn('holds rows of this ledger', own.split('\n## ')[0])
        self.assertNotIn('holds rows of this ledger', self.compose(1133, ledger=rows))

    def test_the_other_lanes_are_named_by_their_words(self):
        lanes = self.compose(1133).split('## The other lanes')[1].split('\n## ')[0]
        self.assertIn('1127', lanes)
        self.assertIn('frame 6151', lanes)
        self.assertIn('1131', lanes)
        self.assertNotIn('1133', lanes)

    def test_a_brief_fences_nothing_and_grants_nothing(self):
        text = self.compose(1131, 'chapter')
        for word in ('## Fenced', 'I grant', 'in your grant', 'fenced to'):
            self.assertNotIn(word, text)
        self.assertIn('Code is not fenced', text)

    def test_what_is_reserved_is_said(self):
        text = self.compose(1131, 'chapter', sections=['docs/GOLDEN.md §48'])
        reserved = text.split('## Reserved for you')[1].split('\n## ')[0]
        self.assertIn('run423', reserved)
        self.assertIn('run424', reserved)
        self.assertIn('docs/GOLDEN.md §48', reserved)

    def test_a_finding_parks_in_the_lane_s_own_journal(self):
        # DECISIONS 125: the parked file is gone. Every lane appended to it
        # and it grew to 1.49 MB; the brief sends a finding that names no
        # score to the item's own journal, with or without a slot letter.
        for text in (self.compose(1131, 'chapter', park='C'), self.compose(1131, 'chapter')):
            reserved = text.split('## Reserved for you')[1].split('\n## ')[0]
            self.assertIn('`- **1131a. <title>**`', reserved)
            self.assertIn('## Parked', reserved)
            self.assertIn('There is no parked file', reserved)
            self.assertNotIn('docs/PARKED.md', text)
            self.assertNotIn('park slot', reserved)

    def test_the_seams_are_read_for_the_lane(self):
        # Parked 1743: `seams.py` ran in one of nine word lanes' journals and
        # `standing.py` in none, though the frame's rows name both. The
        # brief carries `seams.py --item N`'s own print, so the step is done
        # before the lane reads it.
        text = self.compose(1133, seams=lambda item: f'SEAM a.rs:1 the thing item {item} lacks\n' * 3)
        section = text.split('## Seams, read for you')[1].split('\n## ')[0]
        self.assertIn('SEAM a.rs:1 the thing item 1133 lacks', section)
        self.assertIn('seams.py --item 1133', section)
        self.assertNotIn('## Seams, read for you', self.compose(1133, seams=None))
        long = self.compose(1133, seams=lambda item: '\n'.join(f'line {i}' for i in range(300)))
        section = long.split('## Seams, read for you')[1].split('\n## ')[0]
        self.assertIn('line 0', section)
        self.assertNotIn('line 299', section)
        self.assertIn('more lines', section)

    def test_no_seams_is_refused_for_an_item_on_a_leaf(self):
        # The pass of 2026-12-23: item 5559, `--no-seams`, stood on a seam.
        head = "1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),"
        self.assertIn(head, QUEUE)
        for leaf in (head.replace('(1066),', "(1066). Its count is run2877's first\n    parting, 7,901,"),
                     head.replace('(1066),', "(1066). Its count is run2877's `leaders`, 5,682 → the next,"),
                     '1133. **Row 2015: a defeated leader\'s queue** (1066),'):
            queue = QUEUE.replace(head, leaf)
            with self.subTest(leaf=leaf), self.assertRaisesRegex(ValueError, 'stands on a leaf'):
                self.compose(1133, queue=queue, no_seams=True)
            self.assertIn('## Seams, read for you', self.compose(1133, queue=queue, seams=lambda item: 'x'))
        # An item with no leaf may leave it out, and a kind that carries none is not asked.
        self.compose(1133, no_seams=True)
        self.compose(1133, 'sweep', queue=QUEUE.replace(head, head + ' first parting'), no_seams=True, tests=[])

    def test_a_seams_print_that_is_a_usage_error_is_said_in_one_line(self):
        # Loop 3537: `seams.py --item 3529` exited 2 on `no name given` and
        # the brief carried argparse's usage text as if it were the print;
        # 3540's brief carried it again. A non-zero exit is one line that
        # says so and names what to run.
        usage = 'usage: seams.py [-h] [--item ITEM]\nseams.py: error: no name given: pass names, --item'
        line = brief.seams_print(2, usage, 3529)
        self.assertNotIn('usage:', line)
        self.assertIn('exited 2', line)
        self.assertIn('no name given', line)
        self.assertIn('seams.py', line)
        self.assertEqual(brief.seams_print(0, 'SEAM a.rs:1 x\n', 3529), 'SEAM a.rs:1 x')
        self.assertEqual(brief.seams_print(0, '', 3529), '(seams.py printed nothing)')

    def test_a_chapter_s_rows_are_a_chapter_s(self):
        self.assertIn('issuer chapter', self.compose(1131, 'chapter'))
        self.assertNotIn('issuer chapter', self.compose(1133))

    def test_the_landing_line_goes_to_the_driver_s_ref(self):
        # The pass of 2026-12-23: item 5547's line to `commander` was refused,
        # an offline row of the name standing on Remote Control.
        for kind, tests in (('residue', ['floors::']), ('structure', []), ('input', [])):
            for ref in ('c01e44', '[c01e44]'):
                landing = self.compose(1133, kind, tests=tests, driver_ref=ref).split('\n## Landing')[1]
                self.assertIn('`SendMessage` to `commander [c01e44]`: your origin tip', landing)
        bare = self.compose(1133).split('\n## Landing')[1]
        self.assertIn('`SendMessage` to `commander` (refused as ambiguous', bare)
        self.assertIn('"on this machine"', bare)
        with self.assertRaisesRegex(ValueError, 'ListAgents'):
            self.compose(1133, driver_ref='4c637937')  # ccc's, eight digits

    def test_no_placeholder_survives(self):
        for kind, item in (('residue', 1133), ('chapter', 1131), ('reading', 1131)):
            text = self.compose(item, kind)
            self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])
            self.assertIn('abc1234', text)
            self.assertIn('Opus 5.5', text)
            self.assertIn(f'item-{item}.md', text)

    def test_a_row_s_brief_names_every_open_battery_and_the_game_end_count(self):
        # The pass of 2026-12-10 (DECISIONS 181 §2): two rules met at a
        # merge and moved rows neither lane had scored (row 140 red at
        # gate-5148-5146, 108 minutes; rows 40 and 132 re-pinned by the
        # driver), and `GAME_END` turned three lane gates red after a whole
        # release step (items 5132, 5146, 5149). A row's lane gate names
        # every battery the scoreboard reads open, with no `--tests` from
        # the driver. Since DECISIONS 197 §2 (item 5363) not the game-end
        # count, which the lane gate keeps where the branch can move it
        # (`release_gate.game_end_moves`), and not `coverage::`.
        head = "1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),"
        row = head.replace("Great Sahara's word: frame 8, ours 6 draws against 7",
                           'Parity held out, eighteenth: row 132 from 5339, a transport turn')
        board = ('Parity held out, closed: first, second · 16 of 16 whole\n'
                 'Parity held out, eighteenth: 6 of 8 whole · 8 taken\n'
                 'Parity held out, seventeenth: 8 of 8 whole · 8 taken\n'
                 'Parity held out, nineteenth: 5 of 8 whole · 8 taken\n\n**Opener')
        queue = QUEUE.replace(head, row).replace('**Opener', board)
        self.assertEqual(brief.open_batteries(queue), ['eighteenth', 'nineteenth'])
        text = self.compose(1133, queue=queue, tests=[])
        self.assertIn('--tests held_eighteenth:: held_nineteenth:: a_battery_ diplomacy_take:: first_parting '
                      'battery_floors blind:: audit::every_whole_scoreboard_word_is_audited`', text)
        self.assertNotIn('game_end::', text)
        self.assertNotIn('coverage::', text)
        # What the driver names stands first and is not said twice.
        text = self.compose(1133, queue=queue, tests=['held_nineteenth::', 'launch::'])
        self.assertIn('--tests held_nineteenth:: launch:: held_eighteenth:: a_battery_ diplomacy_take:: first_parting', text)
        # A row that reads a new key names `coverage::` itself, and keeps it.
        text = self.compose(1133, queue=queue, tests=['coverage::'])
        self.assertIn('--tests coverage:: held_eighteenth:: held_nineteenth:: a_battery_', text)
        self.assertEqual(text.count(' coverage::'), 1)
        # An item that is no row's takes nothing from the scoreboard.
        self.assertNotIn('held_eighteenth::', self.compose(1133, queue=QUEUE.replace('**Opener', board)))
        with self.assertRaisesRegex(ValueError, '--tests'):
            self.compose(1133, queue=QUEUE.replace('**Opener', board), tests=[])

    def test_a_hyphenated_battery_s_row_is_a_row(self):
        # The tranche of 2026-12-11: the twenty-first's rows (items 5194 to
        # 5196) were refused, exit 2, "a word's brief names its lane gate's
        # filters": `\w+` stopped at the hyphen, so the item read as no row
        # and the open line as no battery. The filter is the module's name,
        # `held_twenty_first::`.
        head = "1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),"
        row = head.replace("Great Sahara's word: frame 8, ours 6 draws against 7",
                           'Parity held out, twenty-first: row 65 from 6583, units and groups')
        board = ('Parity held out, twentieth: 7 of 8 whole · 8 taken\n'
                 'Parity held out, twenty-first: 4 of 8 whole · 8 taken\n\n**Opener')
        queue = QUEUE.replace(head, row).replace('**Opener', board)
        self.assertEqual(brief.open_batteries(queue), ['twentieth', 'twenty-first'])
        text = self.compose(1133, queue=queue, tests=[])
        self.assertIn('--tests held_twentieth:: held_twenty_first:: a_battery_ diplomacy_take:: first_parting', text)

    def test_a_battery_with_no_module_is_named_where_its_readers_stand(self):
        # From the forty-seventh on a battery is rows of data (DECISIONS 223 §3): no `held_forty_seventh.rs`, so
        # `held_forty_seventh::` matched no test and every row lane's brief was refused while it was open.
        head = "1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),"
        row = head.replace("Great Sahara's word: frame 8, ours 6 draws against 7",
                           "Parity held out, {}: row 2088 from 6583, units and groups")

        def queue(ordinal):
            board = f'Parity held out, {ordinal}: 3 of 8 whole\nParity held out, twentieth: 7 of 8 whole\n\n**Opener'
            return QUEUE.replace(head, row.format(ordinal)).replace('**Opener', board)
        # One battery past the last: the live source lists it nowhere, so no filter is made of it, and it is said.
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            text = self.compose(1133, queue=queue('ninety-ninth'), tests=[])
        self.assertIn('--tests held_twentieth:: a_battery_', text)
        self.assertNotIn('held_ninety_ninth', text)
        self.assertNotIn('held_all::ninety_ninth', text)
        self.assertIn('ninety-ninth', err.getvalue())
        # The day it is declared: its one line in `held_all`'s list, which `every_battery_s_rows_are_read` asks for.
        source = (ROOT / 'crates/rondata/src/diff/held_all.rs').read_text()
        listed = source.replace('    forty_sixth: 46,\n', '    forty_sixth: 46,\n    ninety_ninth: 99,\n')
        self.assertNotEqual(listed, source)
        fns = {**brief.test_fns(), **brief.file_tests(listed, ['diff', 'held_all'])}
        with unittest.mock.patch.object(brief, 'test_fns', return_value=fns):
            text = self.compose(1133, queue=queue('ninety-ninth'), tests=[])
        self.assertIn('--tests held_all::ninety_ninth:: held_twentieth:: a_battery_', text)
        # A battery with a module of its own is named by it, as ever.
        self.assertIn('--tests held_forty_sixth:: held_twentieth::', self.compose(1133, queue=queue('forty-sixth'), tests=[]))

    def test_the_batteries_readers_are_named_as_the_binary_names_them(self):
        # `$(mod $name { #[test] fn … })*`: each entry of the macro is a module, and none of the tests is the file's.
        import release_gate
        readers = {n for n in release_gate.row_readers() if n.startswith('diff::held_all::') and n.count('::') == 3}
        fns = {n for n in brief.test_fns() if n.startswith('diff::held_all::')}
        self.assertEqual({n for n in fns if n.count('::') == 3}, readers)
        self.assertIn('diff::held_all::forty_sixth::the_rows_score_as_pinned', fns)
        self.assertIn('diff::held_all::every_battery_s_rows_are_read', fns)
        self.assertNotIn('diff::held_all::the_rows_score_as_pinned', fns)

    def test_a_row_s_item_names_the_spent_battery_s_test(self):
        # Items 5532 and 5539 headed `Row <N>: ...`, not `Parity held out,
        # ...: row`, so their briefs named no `a_battery_` filter and the
        # driver found the test red at 5539's merge.
        spent = 'a_battery_with_a_row_s_leaf_test_is_spent'
        self.assertIn(spent, {n.rsplit('::', 1)[-1] for n in brief.test_fns()})
        head = "**Great Sahara's word: frame 8, ours 6 draws against 7**"
        queue = QUEUE.replace(head, "**Row 2015: a defeated leader's queue is cleared from its end**")
        text = self.compose(1133, queue=queue, tests=['the_thirty_seventh_held_out', 'cities::'])
        self.assertRegex(text, rf'--tests the_thirty_seventh_held_out cities:: [^`]*{spent}[ `]')
        # Named already, by a prefix of it or whole, it is not said twice.
        text = self.compose(1133, queue=queue, tests=['cities::', 'a_battery_'])
        self.assertNotIn(spent, text)
        # It is no word's own filter, and an item that is no row's has none.
        with self.assertRaisesRegex(ValueError, '--tests'):
            self.compose(1133, queue=queue, tests=[])
        self.assertNotIn(spent, self.compose(1133))

    def test_a_title_s_rows_bring_the_leaf_s_three_tests(self):
        # Item 5745 (2026-12-29), `... until the next city: rows 2086 and 2087`: its gate named neither
        # test, since its title opens with the rule and not with its row, and was red on the second.
        head = "**Great Sahara's word: frame 8, ours 6 draws against 7**"
        queue = QUEUE.replace(head, '**A level lost takes the Spanish map bit until the next city: rows 2086 and 2087**')
        gate = re.search(r'--tests ([^`]*)`', self.compose(1133, queue=queue, tests=['ai::'])).group(1).split()
        for test in (brief.SPENT_TEST, brief.BEFORE_TEST, brief.PLACES_TEST):
            self.assertIn(test, {n.rsplit('::', 1)[-1] for n in brief.test_fns()})
            self.assertTrue(any(t in test for t in gate), f'{test} is in no filter of {gate}')
        # Untimed, the registry ran in every lane's gate. A re-timing of the suite must take none of the
        # three out of a row's (the pass of 2026-12-30, fifty-sixth, D5): a zero budget leaves a timed test.
        import release_gate
        names = [n for n in brief.test_fns() if n.endswith((brief.SPENT_TEST, brief.BEFORE_TEST, brief.PLACES_TEST))]
        self.assertEqual(len(names), 3)
        timed = ''.join(f'2.00\t{n}\n' for n in [*names, 'diff::x::tests::another'])
        for title in ('Row 2088: a stance by a `0x49` past frame 0', 'A stance past frame 0: rows 2088 and 2089',
                      'Parity held out, twentieth: row 110 from 6583'):
            text = self.compose(1133, queue=QUEUE.replace(head, f'**{title}**'), tests=['ai::'])
            gate = re.search(r'--tests ([^`]*)`', text).group(1).replace(' --no-widen', '').split()
            self.assertEqual(release_gate.lane_skips(timed, gate, release_gate.LANE_OWN_BUDGET_SECONDS, release_gate.LANE_KEPT),
                             ['diff::x::tests::another'], title)
        # A kind whose own filters hold no `first_parting` names the second itself, and once.
        text = self.compose(1133, kind='input', queue=queue, tests=['input::'])
        self.assertRegex(text, rf'--tests input:: [^`]*{brief.SPENT_TEST} {brief.BEFORE_TEST}[ `]')
        self.assertNotIn(brief.BEFORE_TEST, self.compose(1133, kind='input', queue=queue, tests=['first_parting']))
        self.assertNotIn(brief.BEFORE_TEST, self.compose(1133, kind='input', tests=['input::']))

    def test_coverage_is_always_among_a_word_s_filters(self):
        # Parked 1623: 1611's lane gate ran `sahara_coverage:: floors::
        # coverage_pair::` and its widening had put run718's window in the
        # coverage driver, whose two pins went red on the booking gate.
        text = self.compose(1133)
        self.assertIn('--tests sahara_coverage:: floors:: coverage::', text)
        self.assertNotIn('{tests}', text)
        with self.assertRaisesRegex(ValueError, '--tests'):
            self.compose(1133, tests=[])
        self.assertEqual(brief.filters('residue', ['coverage::', 'x::']),
                         ['coverage::', 'x::', 'first_parting', 'battery_floors', 'blind::',
                          'audit::every_whole_scoreboard_word_is_audited'])

    def test_every_lobby_s_first_parting_is_among_a_word_s_filters(self):
        # Parked 1910 and 2000 (the thirty-first pass): 1937's fix moved
        # Great Sahara and broke the coverage pair 4730 -> 4206, which took
        # a capture to read, and 1870's moved four coverage-pair widenings
        # no filter named; the lobbies' `first_parting` tests run together
        # in a dozen seconds, so a word's lane gate always runs them. A
        # sweep's does not: it moves no word.
        self.assertIn('first_parting', brief.filters('residue', ['x::']))
        self.assertIn('first_parting', brief.filters('chapter', ['golden::']))
        self.assertNotIn('first_parting', brief.filters('sweep', []))
        # And the held-out battery's floors (DECISIONS 77): a word lane's change can lower an unseen lobby.
        self.assertEqual(brief.filters('residue', ['first_parting', 'coverage::']),
                         ['first_parting', 'coverage::', 'battery_floors', 'blind::',
                          'audit::every_whole_scoreboard_word_is_audited'])
        self.assertIn('first_parting', self.compose(1133))

    def test_a_sweep_brief_has_its_section_and_no_booking(self):
        # Parked 1629: a fanned batch's brief says where its subagents'
        # worktrees are cut and what a stale shared target binary looks like.
        queue = QUEUE.replace('1131. **Chapter thirty-eight\'s word: frame 878, ours 7 draws against 5**\n'
                              '    (1113). No mechanism is named.',
                              '1131. **The sweep\'s third batch: ten never-backed simulation functions**\n'
                              '    (DECISIONS 63 (iv)). Packet-free first.')
        self.assertNotEqual(queue, QUEUE)
        text = self.compose(1131, 'sweep', queue=queue, tests=[])
        self.assertIn('## The sweep', text)
        self.assertIn('scaffold commit', text)
        self.assertIn('--tests sweep::', text)
        self.assertNotIn('The frame and the draw delta are the booking', text)
        self.assertNotIn('## Before any reading', text)
        self.assertIn('the sweep track', text)
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])

    def test_a_reading_brief_has_its_section_and_no_capture(self):
        # DECISIONS 84: a reading lane reads the decompile for the functions
        # its document cites and no trace enters, and writes claims that
        # each name their falsifying capture; it takes no capture, no packet
        # and no emulator run, so its brief carries none of those rows.
        text = self.compose(1131, 'reading', tests=[], runs=[])
        self.assertIn('## A reading item', text)
        self.assertIn('the reading track', text)
        section = text.split('## A reading item')[1].split('\n## ')[0]
        for word in ('NEVER', 'reading-only', 'falsif', '--tests blind:: --no-widen', 'loaders'):
            self.assertIn(word, section)
        for gone in ('## A capture or a packet', '## Before any reading', '## Reading the original',
                     '## Build', '## The sweep', '## Seams, read for you', 'waitrun.sh'):
            self.assertNotIn(gone, text)
        self.assertNotIn('## Seams, read for you',
                         self.compose(1131, 'reading', tests=[], runs=[], seams=lambda item: 'SEAM x'))
        self.assertIn('## Landing', text)
        self.assertLess(text.index('## A reading item'), text.index('## Landing'))
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])

    def test_a_sweep_brief_names_the_other_sweep_lane_s_worktree_for_claims(self):
        # Loop 2926 (the thirty-ninth pass): 2877 re-swept 2863's function
        # and 2910 re-swept 2900's two, a gate and a half each; the census
        # cannot see what a live lane is building, so the brief hands the
        # lane the other sweep lane's worktree for `--claimed`.
        queue = QUEUE.replace('1131. **Chapter thirty-eight\'s word: frame 878, ours 7 draws against 5**\n'
                              '    (1113). No mechanism is named.',
                              '1131. **The sweep\'s third batch: ten never-backed simulation functions**\n'
                              '    (DECISIONS 63 (iv)). Packet-free first.')
        queue = queue.replace('1133. **', '1133. **The sweep\'s fourth batch: ', 1)
        text = self.compose(1131, 'sweep', queue=queue, tests=[])
        self.assertIn('--claimed ' + brief.lane_worktree(1133), text)
        self.assertNotIn('att-1131', text)
        self.assertIn('--unbacked --claimed', text)
        residue = self.compose(1133, 'residue', queue=queue)
        self.assertNotIn('--claimed', residue)
        self.assertTrue(brief.lane_worktree(7).endswith('/att-7'))

    def test_a_filter_whose_only_matches_are_ignored_tests_is_refused(self):
        # Loop 3227: three briefs named `battery_measure`, an `#[ignore]`
        # test, and 3221's lane gate exited 2 on it.
        with self.assertRaises(ValueError) as e:
            brief.filters('residue', ['battery_measure'])
        self.assertIn('battery_measure', str(e.exception))
        self.assertIn('#[ignore]', str(e.exception))
        # A filter with a live match composes; one that matches no `fn` is
        # a module path (`coverage::`) and composes too.
        self.assertIn('battery_floors', brief.filters('residue', ['battery_floors']))
        self.assertIn('nations::', brief.filters('residue', ['nations::']))

    def test_a_filter_whose_only_matches_sit_behind_a_feature_is_refused(self):
        # The pass of 2026-11-25 (DECISIONS 157 §8): items 4608 and 4618 were
        # briefed with `held_seams`, a module `diff.rs` declares under
        # `feature = "seam-count"`, which no gate builds; each lane's first
        # gate exited 2 or ran nothing on it.
        self.assertFalse([n for n in brief.test_fns() if 'held_seams::' in n])
        with self.assertRaises(ValueError) as e:
            brief.filters('residue', ['held_seams'])
        self.assertIn('held_seams', str(e.exception))
        # Its ungated neighbour is still listed.
        self.assertTrue([n for n in brief.test_fns() if 'held_out::' in n])

    def test_a_filter_that_matches_no_test_is_refused(self):
        # Loop 3818: the sixty-fourth's commander named `map_resources` for
        # 3807 and 3811, a module with no tests, and 3811's first lane gate
        # exited 2 on it. A nonsense name is refused the same way.
        for t in ('map_resources', 'no_such_test_name_3818'):
            with self.assertRaises(ValueError) as e:
                brief.filters('residue', [t])
            self.assertIn(t, str(e.exception))
            self.assertIn('matches no test', str(e.exception))
        # A filter that matches a live test passes, by fn name or module path:
        # `map_lakes` names tests of `sim::map_lakes`, `golden::` a module.
        # A test a `macro_rules!` writes (`diff::audit`'s `audited!`) and one
        # a `#[path]` module holds are found too.
        for t in ('map_lakes', 'golden::', 'diff::harness::tests::', 'sweep::',
                  'audit::american_enlightenment_pair_corrections_change_nothing'):
            self.assertIn(t, brief.filters('residue', [t]))

    def test_a_sim_only_filter_is_noted_on_stderr_and_composes(self):
        # Loop 3823: `map_lakes` and `terrain_groups` are tests in
        # `crates/sim` alone, and on a lane that touches no sim path the
        # gate leaves that crate to the booking gate (Loop 3653) — 3819's
        # first lane gate exited 2 on them. A note, not a refusal: the
        # commander cannot know at booking whether the lane will touch sim.
        import contextlib
        import io
        err = io.StringIO()
        with contextlib.redirect_stderr(err):
            out = brief.filters('residue', ['mapgen', 'map_lakes', 'terrain_groups'])
        self.assertEqual(out[:3], ['mapgen', 'map_lakes', 'terrain_groups'])
        self.assertEqual(err.getvalue().splitlines(), [
            f'note: --tests {t} matches tests in crates/sim only; moot on a lane that touches no sim '
            'path (Loop 3823)' for t in ('map_lakes', 'terrain_groups')])
        self.assertEqual(brief.sim_only(['mapgen', 'coverage::', 'map_lakes'], brief.crate_tests()),
                         ['map_lakes'])

    def test_a_run_number_goes_through_runs_and_is_reserved_once(self):
        # Loop 3176 (the commander, at 3162's merge): two notes offered run
        # 923 "if needed" and a third brief reserved it with `--runs`; two
        # captures landed under one number. A note that names a run the
        # `--runs` list does not carry is refused, and a run another brief
        # on the box names is refused. Red first: both composed.
        with self.assertRaises(ValueError) as e:
            self.compose(1133, note='Take run 925 if the first capture is short.')
        self.assertIn('925', str(e.exception))
        self.compose(1133, note='Take run 423 if the first capture is short.')  # in --runs: fine
        others = {'brief1127.md': '## Reserved for you\n\n- **Run numbers**: run424.\n',
                  'brief1131.md': '- **Run numbers**: none; ask for one before a capture.\n'}
        with self.assertRaises(ValueError) as e:
            self.compose(1133, briefs=others)
        self.assertIn('run424', str(e.exception))
        self.assertIn('brief1127.md', str(e.exception))
        self.compose(1133, briefs={'brief1133.md': '- **Run numbers**: run423, run424.\n'})  # its own earlier brief
        self.compose(1133, briefs={'brief1127.md': '- **Run numbers**: run500.\n'})

    def test_a_reservation_ends_with_its_lane(self):
        # The tranche of 2026-12-17: item 5289's brief named run2490, the
        # item landed, and the file stayed in the driver's directory, so
        # item 5295's spawn was refused on a number no lane held. A brief
        # whose item has a journal on the tree reserves nothing; one whose
        # lane is out still does. Red first: `standing` returning every
        # brief refused the first compose.
        others = {'brief1127.md': '- **Run numbers**: run424.\n', 'brief-1131.md': '- **Run numbers**: run423.\n'}
        landed = brief.landed_items(['2026-12-16-item-1127.md', '2026-12-16-item-1131.md', '2026-12-16-neon-audio.md'])
        self.assertEqual(landed, {'1127', '1131'})
        self.assertEqual(brief.standing(others, landed), {})
        self.compose(1133, briefs=brief.standing(others, landed))
        out = brief.standing(others, brief.landed_items(['2026-12-16-item-1131.md']))
        self.assertEqual(sorted(out), ['brief1127.md'])
        with self.assertRaises(ValueError) as e:
            self.compose(1133, briefs=out)
        self.assertIn('run424 is reserved by brief1127.md', str(e.exception))
        # A journal of item 11 lands no brief of item 1127.
        self.assertEqual(sorted(brief.standing(others, {'11', '27'})), ['brief-1131.md', 'brief1127.md'])

    def test_a_filed_run_is_a_reference_and_never_a_reservation(self):
        # The pass of 2026-11-14, second. Items 4231 and 4234's notes named
        # run1578 and run1587, captures already filed, as what to read from;
        # the rule above sent them through `--runs`, and both briefs
        # "reserved" two filed runs beside the one free number. Each lane
        # then asked the driver for a number. A note may name a filed run,
        # and `--runs` refuses one. Red first: the note was refused and the
        # reservation composed.
        self.compose(1133, note='Read run 1578 and run 1587 first.', filed={'1578', '1587'})
        with self.assertRaises(ValueError) as e:
            self.compose(1133, note='Take run 925 if the first is short.', filed={'1578'})
        self.assertIn('925', str(e.exception))
        with self.assertRaises(ValueError) as e:
            self.compose(1133, filed={'423'})
        self.assertIn('run423 is a filed capture', str(e.exception))
        runs = '## run1578 — the hook\ntext\n## run92b — a twin\n### run7\n## run1587 — x\n'
        self.assertEqual(brief.filed_runs(runs), {'1578', '92', '1587'})

    def test_the_commander_s_own_note_is_last_before_the_landing(self):
        text = self.compose(1133, note='Read `1/2`\'s path on block 6 first.')
        self.assertLess(text.index("Read `1/2`'s path"), text.index('## Landing'))
        self.assertGreater(text.index("Read `1/2`'s path"), text.index('## Build'))

    def carried(self, headline, text):
        """The item's headline is in the brief, however the queue wrapped
        it: a line break inside a title is the queue's and no defect."""
        self.assertTrue(' '.join(headline.split()) in ' '.join(text.split()),
                        f'the brief does not carry the headline: {headline}')

    def test_the_live_queue_composes(self):
        queue = (ROOT / 'docs/QUEUE.md').read_text()
        for item, headline in brief.open_items(queue):
            kind = 'chapter' if 'Chapter' in headline else 'sweep' if 'sweep' in headline.lower() else 'residue'
            # An item that says it was not run seats with a reason alone (DECISIONS 212 §3).
            text = self.compose(item, kind, queue=queue, unrun='the live queue composes')
            self.carried(headline, text)

    def test_a_title_the_queue_wraps_composes(self):
        # Booking 1174 (parked 1188): item 1185's bold title ran past the
        # line and the commander wrapped it, as every other line of the
        # queue is wrapped; the live test compared the headline with its
        # whitespace joined against the item as written, the booking gate
        # was red at its first step, and the reflex had not run this file.
        queue = QUEUE.replace(
            "1127. **East Indies' second word: frame 6151, ours 9 draws against 8**\n"
            "    (1120)",
            "1127. **East Indies' second word: frame 6151, ours 9 draws\n"
            "    against 8** (1120)")
        self.assertNotEqual(queue, QUEUE)
        self.assertIn((1127, "East Indies' second word: frame 6151, ours 9 draws against 8"),
                      brief.open_items(queue))
        text = self.compose(1127, queue=queue)
        self.carried("East Indies' second word: frame 6151, ours 9 draws against 8", text)
        lanes = self.compose(1133, queue=queue).split('## The other lanes')[1].split('\n## ')[0]
        self.assertIn('frame 6151, ours 9 draws against 8', lanes)


# Loop 4022: the structure tranche's and the renderer's items, in the queue's
# own words as 3e4ea444a booked them, which the commander briefed by hand.
QUEUE_TRACKS = QUEUE.replace('## How to maintain this file', """4008. **The guards and the shape counter** (a `structure` item; STRUCTURE §5.1): `no_float.rs` scans `crates/sim/src` recursively
(it reads the flat directory only and already misses `do_attack/live.rs`); `docs_guard`'s seam table and test-file list read nested
paths; a guard pins that every `crates/sim/src/…` path `docs/` cites exists (2,909 citations in 657 files) and `tools/paths.py`
rewrites citations when a file moves; `tools/shape.py` prints the `Structure:` line's six counts and `rondata::diff` parses the line
against them. Red first on the tree as it stands. Lane A, first; gate whole.

4018. **The camera, proven against the original's function** (a `render` item; RENDERER §6 item 2, §3.3): a pure camera and
projection in a new `render` crate, written from reading `BaseCamera::update_transforms` and `Camera::update_transforms`, never
transcribed; checked against `MiscAccess::world_to_screen` under unicorn on synthesized camera states (a sweep, as `crates/sim`
runs its sweeps; `tools/emu/callfn.py`) and on a packet on disk (grep the archive first: run144's is cited in FORMATS). Score:
camera states in register, K of the sweep, every point within one pixel. Needs nothing from `sim`. Lane B, first.

## How to maintain this file""")


class ABriefPricesItsReading(unittest.TestCase):
    """The pass of 2026-12-23: two lanes came to a first build half again
    past their mark, and no brief said what it sent them to read."""

    def setUp(self):
        import tempfile
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root = Path(d.name)
        (self.root / 'docs/journal').mkdir(parents=True)
        (self.root / 'docs/QUEUE.md').write_text('h' * 400 + '\nScoreboard: ' + 'x' * 4000)
        (self.root / 'docs/METHOD.md').write_text('m' * 800)
        (self.root / 'docs/journal/2026-12-23-item-1.md').write_text('j' * 1200)
        (self.root / 'docs/RECGAME.md').write_text(
            '# R\n\n## 21. short\n\n' + 'a' * 100 + '\n\n## 214. a rule\n\n' + 'b' * 2000
            + '\n\n### 214.7 a part\n\n' + 'c' * 1000 + '\n\n## 215. next\n\n' + 'd' * 40000)

    def price(self, read=(), item='', note='', kind='residue', **kw):
        return brief.reading(kind, list(read), item, note, root=self.root, **kw)

    def test_each_file_and_section_is_priced_once(self):
        rows, left = self.price(['docs/journal/2026-12-23-item-1.md'], 'a rule (RECGAME §214; a parity seat)',
                                'read `docs/RECGAME.md` §214.7, §21 and §220, and `docs/journal/2026-12-23-item-1.md`')
        got = dict(rows)
        self.assertEqual(got['docs/QUEUE.md, its handoff'], 100)
        self.assertEqual(got['docs/METHOD.md'], 200)
        self.assertEqual(got['docs/journal/2026-12-23-item-1.md'], 300)
        self.assertIn(got['docs/RECGAME.md §214'], range(750, 780))  # its subsection with it, not §215
        self.assertIn(got['docs/RECGAME.md §21'], range(25, 35))
        self.assertEqual(len(rows), 5, rows)  # §214.7 is inside §214
        self.assertEqual(left, ['`docs/RECGAME.md §220`: no such section yet'])

    def test_a_document_named_with_no_section_is_said_and_a_read_one_is_counted(self):
        rows, left = self.price(note='`docs/RECGAME.md` holds the forms; `tools/guard.sh`, `crates/client/src/main.rs`', kind='input')
        self.assertEqual([r[0] for r in rows], ['docs/QUEUE.md, its handoff'])
        self.assertEqual(len(left), 1)
        self.assertIn('named with no section', left[0])
        rows, left = self.price(['docs/RECGAME.md'], kind='input')
        self.assertGreater(dict(rows)['docs/RECGAME.md'], 10_000)
        self.assertEqual(left, [])

    def test_past_the_ceiling_it_refuses_and_a_reason_is_printed(self):
        rows = [('docs/A.md §1', 30_000), ('docs/B.md', 10_001)]
        with self.assertRaisesRegex(ValueError, r'40,001 tokens.*docs/A.md §1 30,000.*--reading-over'):
            brief.reading_lines(rows, [])
        self.assertIn('and why**: the table is the item', '\n'.join(
            brief.reading_lines(rows, [], over='the table is the item')))
        self.assertIn('40,000 tokens in all', '\n'.join(brief.reading_lines([('docs/A.md', 40_000)], [])))

    def test_the_brief_carries_the_price_and_the_refusal(self):
        compose = ABriefIsComposed.compose
        text = compose(self, 1133, price=lambda item: ['PRICED ' + item.split('**')[0]])
        self.assertIn('PRICED 1133.', text.split('## Read first')[1].split('\n## ')[0])

        def refuse(_):
            raise ValueError('over')
        with self.assertRaisesRegex(ValueError, 'over'):
            compose(self, 1133, price=refuse)

    def test_the_tree_s_own_sections_are_found(self):
        rows, left = brief.reading('residue', [], '(RECGAME §214; `docs/CLIENT_INPUT.md` §120.2)', '')
        self.assertEqual((len(rows), left), (4, []))


class TheTrancheSLoopLinesRideTheBrief(unittest.TestCase):
    """The pass of 2026-12-08 (DECISIONS 180 §4): what a lane wrote under
    `## For the Loop` reaches the lanes briefed after it, not only the pass.
    Item 5130's tick stopped where item 5127 had written the way round."""

    JOURNALS = {
        '2026-12-08-item-5127.md': '# Item 5127\n\n## Parked\n\n- **5127a. The TEB**: parked.\n\n'
                                   '## For the Loop\n\n- The `fs:0x2c` poke lets `--entry 65dce0` run a whole\n'
                                   '  tick on a packet.\n- A second line.\n',
        '2026-12-08-item-5129.md': '# Item 5129\n\n## For the Loop\n\nA take to 24,000 is better sized as the\n'
                                   'first parting\'s line and the next two.\n\n## Parked\n\nnone.\n',
        '2026-12-08-item-5131.md': '# Item 5131\n\n## For the Loop\n\nnone.\n\n## Parked\n\nnone.\n',
        '2026-12-08-item-5123.md': '# Item 5123\n\n## For the Loop\n\n- none\n',
        '2026-12-08-item-5114.md': '# Item 5114\n\n## Parked\n\nNone.\n',
    }

    def test_bullets_and_paragraphs_are_lines_and_none_is_nothing(self):
        notes = brief.loop_notes(self.JOURNALS)
        self.assertEqual([n for n, _ in notes], [5129, 5127, 5127])
        self.assertEqual(notes[0][1], "A take to 24,000 is better sized as the first parting's line and the next two.")
        self.assertEqual(notes[1][1], 'The `fs:0x2c` poke lets `--entry 65dce0` run a whole tick on a packet.')
        self.assertEqual(notes[2][1], 'A second line.')
        self.assertNotIn('parked', ' '.join(t for _, t in notes))

    def test_a_brief_carries_the_lines_less_its_own_item_s(self):
        compose = ABriefIsComposed().compose
        text = compose(1131, loop=lambda: brief.loop_notes(self.JOURNALS) + [(1131, 'my own line')])
        self.assertIn('## For the Loop, this tranche', text)
        self.assertIn('- 5127: The `fs:0x2c` poke lets', text)
        self.assertNotIn('my own line', text)
        self.assertLess(text.index('## For the Loop, this tranche'), text.index('## Landing'))
        # No tranche line, no section; and no reader, no section.
        self.assertNotIn('For the Loop, this tranche', compose(1131, loop=lambda: []))
        self.assertNotIn('For the Loop, this tranche', compose(1131))

    def test_the_tranche_before_the_pass_rides_until_this_one_s_lines_crowd_it_out(self):
        # The pass of 2026-12-11 (DECISIONS 183 §7): the carry began at the
        # newest pass record, so the first lanes after a pass read none of
        # the lines the lanes before it had written on the same rows.
        import subprocess
        import tempfile
        with tempfile.TemporaryDirectory() as root:
            def git(*args):
                subprocess.run(['git', '-c', 'user.name=t', '-c', 'user.email=t@t', *args], cwd=root,
                               check=True, capture_output=True)

            def add(path, text):
                p = Path(root, path)
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(text)
                git('add', path)
                git('commit', '-m', path)
            git('init', '-q')
            add('docs/journal/2026-12-01-item-5001.md', '# 5001\n\n## For the Loop\n\n- two passes back.\n')
            add('docs/audit/2026-12-02-fable-pass-first.md', 'a pass')
            add('docs/journal/2026-12-03-item-5002.md', '# 5002\n\n## For the Loop\n\n- the tranche before.\n')
            self.assertEqual(sorted(brief.tranche_journals(root)),
                             ['2026-12-01-item-5001.md', '2026-12-03-item-5002.md'])
            add('docs/audit/2026-12-04-fable-pass-second.md', 'a pass')
            self.assertEqual(sorted(brief.tranche_journals(root)), ['2026-12-03-item-5002.md'])
            add('docs/journal/2026-12-05-item-5003.md', '# 5003\n\n## For the Loop\n\n- this tranche.\n')
            notes = brief.loop_notes(brief.tranche_journals(root))
            self.assertEqual(notes, [(5003, 'this tranche.'), (5002, 'the tranche before.')])

    def test_the_section_is_held_to_its_size_and_says_what_it_left(self):
        notes = [(5200 - k, 'x' * 400) for k in range(12)]
        lines = brief.loop_lines(notes)
        self.assertLessEqual(sum(len(l) for l in lines[:-1]), brief.LOOP_NOTES_CHARS)
        self.assertLess(len(lines), 12)
        self.assertRegex(lines[-1], r'^- … \d+ older line\(s\), in the journals of the items before \d+$')
        self.assertEqual(len(lines) - 1 + int(re.search(r'… (\d+)', lines[-1]).group(1)), 12)
        self.assertEqual(len(brief.loop_lines(notes[:3])), 3)

    def test_the_tree_s_own_journals_parse(self):
        # The live tree: whatever the tranche holds reads as (item, one line).
        for item, line in brief.loop_notes(brief.tranche_journals()):
            self.assertIsInstance(item, int)
            self.assertNotIn('\n', line)
            self.assertTrue(line.strip())


class AStructureOrRenderItemHasItsKind(unittest.TestCase):
    """Loop 4022 (the seventy-fourth pass, DECISIONS 114 §4): `KINDS` knew
    residue, chapter, sweep, reading and coverage only, so the commander
    briefed 4008's structure lane and 4018's render lane by hand from
    `docs/STRUCTURE.md` §1 and `docs/RENDERER.md` §6. Red first: both
    composed `no such kind of brief`."""

    def compose(self, item, kind, **kw):
        args = dict(queue=QUEUE_TRACKS, frame=brief.FRAME.read_text(), base='abc1234',
                    model='Opus 5.5', runs=[], sections=[], read=[], note='', tests=[])
        args.update(kw)
        return brief.compose(item, kind, **args)

    def test_a_structure_brief_carries_the_rule_the_counter_and_a_whole_gate(self):
        text = self.compose(4008, 'structure', sections=['docs/STRUCTURE.md §5.1'])
        self.assertIn('the structure track', text)
        self.assertIn('4008. **The guards and the shape counter**', text)
        section = text.split('## A structure item')[1].split('\n## ')[0]
        for word in ('No behaviour change', 'every floor unchanged', 'python3 tools/shape.py',
                     '`Structure:`', 'random stream', 'docs/STRUCTURE.md'):
            self.assertIn(word, section)
        landing = text.split('## Landing')[1]
        self.assertIn('--lane --item 4008 --whole`', landing)
        self.assertNotIn('--tests', landing)
        for gone in ('## Before any reading', '## A capture or a packet', '## Build', '## The sweep',
                     '## Seams, read for you'):
            self.assertNotIn(gone, text)
        self.assertLess(text.index('## A structure item'), text.index('## Landing'))
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])
        # Gated whole: a filter named for it is refused, never silently dropped.
        with self.assertRaisesRegex(ValueError, '--whole'):
            self.compose(4008, 'structure', tests=['coverage::'])
        self.assertEqual(brief.filters('structure', []), [])

    def test_a_brief_names_the_method_for_the_kinds_that_use_it_and_the_driver(self):
        # The seventy-sixth pass (DECISIONS 116): `CLAUDE.md` keeps the long
        # middle's method in a sentence a rule and `docs/METHOD.md` the
        # clauses, so the kinds that chase a word are told to read it and a
        # structure or render lane is not. And the row a lane reports to is
        # `commander`, the driver since DECISIONS 126; `steer` is the pass.
        for kind in sorted(brief.KINDS):
            text = self.compose(4008, kind) if kind in brief.NO_WORD else \
                self.compose(4008, kind, tests=['coverage::'])
            named = '`docs/METHOD.md`' in text.split('## Read first')[1].split('\n## ')[0]
            self.assertEqual(named, kind in brief.METHOD_KINDS, kind)
            self.assertNotIn('`steer`', text, kind)
            self.assertIn('I am `commander`, the driver', text, kind)
        self.assertEqual(brief.METHOD_KINDS, {'residue', 'chapter', 'coverage', 'reading', 'sweep'})

    def test_a_render_brief_carries_the_counter_the_rungs_the_pins_and_a_scoped_gate(self):
        text = self.compose(4018, 'render', sections=['docs/RENDERER.md §3.4'])
        self.assertIn('the render track', text)
        self.assertIn('4018. **The camera, proven against the original', text)
        section = text.split('## A render item')[1].split('\n## ')[0]
        for word in ('K of M', 'docs/RENDERER.md', '§5.4', 'decode', 'in register', 'packet',
                     'camera_oracle.py', 'gpiece', 'value diff', 'item-4026.md',
                     'crates/rondata/src/free/tests.rs', 'RENDER_K', 'RENDER_M', 'FRAMES_IN_REGISTER',
                     'M_PIECES_DECODING', 'M_BUILDING_TYPES_DECODING', 'crates/rondata/src/artdata.rs',
                     '`PIECES_DECODING`', 'RON_INSTALL', '`uv`', 'skipping:', '--whole'):
            self.assertIn(word, section)
        landing = text.split('## Landing')[1]
        self.assertIn('--lane --item 4018 --tests free:: artdata::', landing)
        self.assertIn('coverage:: census::', landing)
        self.assertIn('--no-widen`', landing)
        for gone in ('## Before any reading', '## Build', '## The sweep', '## Seams, read for you'):
            self.assertNotIn(gone, text)
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])
        self.assertNotIn('first_parting', brief.filters('render', []))

    def test_every_kind_s_always_filter_matches_a_live_test(self):
        # The pass's render ruling named `render::`, which no test name
        # carries — cargo prints the render crate's tests crate-less
        # (`camera::tests::…`) — and the gate's `unmatched_filters` names
        # such a filter. A kind's own filters are held to `filters`'s rule.
        fns = brief.test_fns()
        for kind, always in brief.ALWAYS_TESTS.items():
            for t in always:
                self.assertTrue(any(t in n and not ign for n, ign in fns.items()), (kind, t))

    def test_the_new_kinds_are_kinds_and_each_section_is_a_page(self):
        body = brief.sections(brief.FRAME.read_text())
        for kind in ('structure', 'render'):
            self.assertIn(kind, brief.KINDS)
            self.assertIn(kind, body)
            self.assertLessEqual(len(body[kind]), 2400, kind)


# The steering pass of 2026-11-12: item 4034 in the queue's own words, and
# 4149's booking as eb7ca871e wrote it, an input item briefed as a render lane.
QUEUE_START_INPUT = QUEUE.replace('## How to maintain this file', """4034. **The start block, every lobby on disk** (filler behind the milestone; START.md): the nations' civ-specific buildings, the Large Town
list, the Americans' farms, the Lakota and Korean citizen arms, the Spanish scouts (ORDERS §9.3) — each lobby a row of the
counter, cheapest first, the value diff per lobby; `Start: N of N` closes the track's first number; rules N (parked 4033a).

4149. **The original plays a file minted by clicks at the opening camera** (the milestone's step 4, the person's half; a render lane's, its
capture the next run; `docs/CLIENT_INPUT.md` §2, §4; `docs/RECGAME.md` §9; parked 4145a): at the camera the client opens with one pixel covers 39 to 46
points and two script targets part by a few, so the script cannot be clicked there. Score: `INPUT_PLAYED`.

## How to maintain this file""")


class AStartOrInputItemHasItsKind(unittest.TestCase):
    """The steering pass of 2026-11-12: `KINDS` had no `start` and no `input`,
    so item 4034 (the start block on every lobby) could not be handed to a
    lane, and the client's input items (the orders track) were briefed as
    render lanes (4149). Red first: both composed `no such kind of brief`."""

    def compose(self, item, kind, **kw):
        args = dict(queue=QUEUE_START_INPUT, frame=brief.FRAME.read_text(), base='abc1234',
                    model='Opus 5.5', runs=[], sections=[], read=[], note='', tests=[])
        args.update(kw)
        return brief.compose(item, kind, **args)

    def test_a_start_brief_carries_the_counter_the_oracle_and_a_scoped_gate(self):
        text = self.compose(4034, 'start', sections=['docs/START.md §5'])
        self.assertIn('the start track', text)
        self.assertIn('4034. **The start block, every lobby on disk**', text)
        section = text.split('## A start item')[1].split('\n## ')[0]
        for word in ('`Start: <built> of <N> lobbies`', 'docs/START.md', '§5', 'START_BUILT', 'START_LOBBIES',
                     'GAMEINFO', 'rondata::diff::start', 'delta in the comment', '`Start:` line is mine',
                     '[Start Game]', 'build_sim', 'RON_START_DIFF=1', '=all', 'tools/start_lobbies.py',
                     'No capture is booked', '§3', '`bucket`', '`ages`', '`techs`', 'quiet',
                     'dump-backed', 'census', 'first parting', 'value diff', '§1',
                     'check_all_level=14', 'grep the archive', 'scoped', 'never `--lane --whole`',
                     'booking gate'):
            self.assertIn(word, section)
        # The pass of 2026-11-13 (second), DECISIONS 132: a start lane gated
        # whole and sat 18–21 minutes on the whole-lane lock before a
        # 20-minute run; its gate is its own filters now, `--no-widen` as
        # every kind but a residue's. Red first: the landing read `--whole`.
        landing = text.split('## Landing')[1]
        filters = ' '.join(brief.ALWAYS_TESTS['start'])
        self.assertIn(f'--lane --item 4034 --tests {filters} --no-widen`', landing)
        self.assertNotIn('--whole', landing)
        for want in ('diff::start', 'lobby::', 'minted::', 'checksum_lines::packets::', 'blind::'):
            self.assertIn(want, brief.ALWAYS_TESTS['start'])
        for gone in ('## Before any reading', '## A capture or a packet', '## Build', '## The sweep',
                     '## Seams, read for you', '`docs/METHOD.md`'):
            self.assertNotIn(gone, text)
        self.assertLess(text.index('## A start item'), text.index('## Landing'))
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])
        # A filter the commander names joins the kind's own, first.
        landing = self.compose(4034, 'start', tests=['coverage::']).split('## Landing')[1]
        self.assertIn(f'--tests coverage:: {filters} --no-widen`', landing)
        self.assertEqual(brief.filters('start', []), list(brief.ALWAYS_TESTS['start']))
        self.assertNotIn('free::', brief.filters('start', []))

    def test_an_input_brief_carries_the_method_in_order_and_a_scoped_gate(self):
        text = self.compose(4149, 'input', sections=['docs/CLIENT_INPUT.md §6'])
        self.assertIn('the orders track', text)
        self.assertIn('4149. **The original plays a file minted by clicks', text)
        section = text.split('## An input item')[1].split('\n## ')[0]
        for word in ('docs/CLIENT_INPUT.md', 'field for field', 'world_to_screen', 'rondata::script',
                     '`script()`', '`clicked()`', 'INPUT_CLICKED', 'red once', 'recgame::minted_packages',
                     'round-tripped', 'docs/RECGAME.md', '§9.3', 'click-free', 'per-frame', '§5',
                     'value diff', 'Ours, not the original', 'never called a reading', 'No float', '§1',
                     '`INPUT_*`', '`*_WALKED`', '`Recording:` line is mine', '--whole', '`command`'):
            self.assertIn(word, section)
        # The method's six steps, in its order.
        steps = [section.index(w) for w in ('stage 0', 'rondata::script', 'INPUT_CLICKED',
                                            'recgame::minted_packages', '§9.3', 'effect')]
        self.assertEqual(steps, sorted(steps))
        landing = text.split('## Landing')[1]
        self.assertIn('--lane --item 4149 --tests input:: minted:: recgame:: coverage:: blind:: --no-widen`',
                      landing)
        self.assertLess(text.index('## An input item'), text.index('## A capture or a packet'))
        self.assertLess(text.index('## A capture or a packet'), text.index('## Landing'))
        for gone in ('## Before any reading', '## Build', '## The sweep', '## Seams, read for you',
                     '`docs/METHOD.md`'):
            self.assertNotIn(gone, text)
        self.assertEqual(re.findall(r'\{[a-z]+\}', text), [])
        self.assertNotIn('first_parting', brief.filters('input', []))

    def test_an_item_the_queue_does_not_book_is_refused_for_either_kind(self):
        for kind in ('start', 'input'):
            with self.assertRaisesRegex(ValueError, 'books no item 9999'):
                self.compose(9999, kind)

    def test_the_two_kinds_are_kinds_and_each_section_is_a_page(self):
        body = brief.sections(brief.FRAME.read_text())
        for kind in ('start', 'input'):
            self.assertIn(kind, brief.KINDS)
            self.assertIn(kind, body)
            self.assertLessEqual(len(body[kind]), 2400, kind)
            self.assertIn(kind, brief.NO_WORD)
            self.assertNotIn(kind, brief.METHOD_KINDS)
        # DECISIONS 132: a structure move alone gates whole.
        self.assertEqual(brief.WHOLE, ('structure',))
        self.assertNotIn('start', brief.WHOLE)
        self.assertNotIn('input', brief.WHOLE)
        # And no section tells a render, start or input lane that touches
        # `crates/sim` to gate whole: it keeps its scoped gate.
        for kind in ('render', 'start', 'input'):
            self.assertNotIn('gates `--lane --whole`', body[kind], kind)
            self.assertIn('never `--lane --whole`', body[kind], kind)
            self.assertIn('booking gate', body[kind], kind)
        self.assertEqual(brief.TRACKS['start'], 'the start track')
        self.assertEqual(brief.TRACKS['input'], 'the orders track')


class AKindCarriesTheSectionsThatSpeakToIt(unittest.TestCase):
    """The docs-compaction pass of 2026-11-14 (R13): `booked` (a residue
    item's booking: the frame, the draw delta, the unit by `TypeIndex`) and
    a word's landing (the value diff and its widening, `runwiring.py`, the
    RUNS row) rode in every kind's brief, and a render lane read a third of
    its last section for another kind of item. Red first: the render brief
    carried both."""

    def test_a_render_start_input_or_structure_brief_carries_no_word_s_landing_and_no_booking(self):
        frame = brief.FRAME.read_text()
        for kind in ('structure', 'render', 'start', 'input'):
            text = brief.compose(4008, kind, queue=QUEUE_TRACKS, frame=frame, base='abc1234',
                                 model='Opus 5.5', runs=[], sections=[], read=[], note='', tests=[])
            for gone in ("## A word's landing", 'runwiring.py', 'TypeIndex', 'say if you moved a word'):
                self.assertNotIn(gone, text, kind)
            self.assertIn('## Landing', text, kind)
            self.assertIn('Lane verdict:', text, kind)

    def test_a_word_s_brief_carries_both_and_the_note_comes_before_them(self):
        text = brief.compose(1133, 'residue', queue=QUEUE, frame=brief.FRAME.read_text(), base='abc1234',
                             model='Opus 5.5', runs=[], sections=[], read=[], note='The note.',
                             tests=['floors::'])
        for want in ("## A word's landing", 'runwiring.py', 'TypeIndex', 'say if you moved a word'):
            self.assertIn(want, text)
        self.assertLess(text.index('The note.'), text.index("## A word's landing"))
        self.assertLess(text.index("## A word's landing"), text.index('## Landing'))
        for kind, names in brief.KINDS.items():
            self.assertEqual('booked' in names, kind in ('residue', 'chapter', 'reading'), kind)
            self.assertEqual('landing-word' in names, kind in ('residue', 'chapter', 'sweep', 'coverage'),
                             kind)


class TheFrameNamesRowsTheWayCccDoes(unittest.TestCase):
    def test_every_ccc_verb_the_frame_spells_names_a_row_by_lane(self):
        # Loop 4023 (4021's journal): the frame's landing row spelt `ccc
        # update att-<n>`, the worktree's name; the roster keys rows by
        # `--name lane-<N>`, and `ccc update att-4021` answered "no session
        # in the roster". Red first on that row.
        frame = brief.FRAME.read_text()
        calls = re.findall(r'`ccc ([a-z]+)((?: --?[a-z-]+)*) ([^`\s]+)', frame)
        self.assertTrue(calls, 'the frame spells no ccc verb with a row')
        bad = [f'ccc {verb} {row}' for verb, _, row in calls if not row.startswith('lane-')]
        self.assertEqual(bad, [])
        # And the brief spells the lane's own row.
        text = brief.compose(1133, 'residue', queue=QUEUE, frame=frame, base='abc1234', model='Opus 5.5',
                             runs=[], sections=[], read=[], note='', tests=['floors::'])
        self.assertIn('`ccc update lane-1133`', text)
        self.assertNotIn('ccc update att-', text)


CLOSE_QUEUE = QUEUE.replace("1133. **Great Sahara's word: frame 8, ours 6 draws against 7** (1066),\n", """1133. **A Disband in a queue is counted: rows 2062
and 2063** (a rules item, scoped),
""").replace("1127. **East Indies' second word: frame 6151, ours 9 draws against 8**\n",
             "1127. **A computer turns on the person who leads: rows 2056 and 2057**\n")


class ARowsBriefSaysWhatItsBatterysCloseOwes(unittest.TestCase):
    """Lane 5673 (2026-12-27) landed the forty-second's last row, seated at
    13:14 while rows 2049 and 2054 were open in two lanes beside it, and its
    second gate was red on `release_gate.py`'s two lists, which its brief did
    not name."""

    def close(self, item, open_rows, queue=CLOSE_QUEUE):
        rows = {'held_forty_second': {r: True for r in range(2048, 2056)},
                'held_forty_third': {r: r not in open_rows for r in range(2056, 2064)}}
        self.asked = []

        def owed(whole):
            self.asked.append(set(whole))
            return [f'FORTY_THIRD reads 8 of 8 with {sorted(whole)}']
        return '\n'.join(brief.close_lines(item, brief.open_items_text(queue), rows, owed))

    def test_the_last_open_rows_name_the_close_as_the_lane_s_own(self):
        said = self.close(1133, {2062, 2063})
        self.assertIn('the last open of `held_forty_third`', said)
        self.assertIn('FORTY_THIRD reads 8 of 8 with [2062, 2063]', said)
        self.assertIn('before your first gate', said)

    def test_rows_open_in_another_lane_make_it_the_last_to_land_s(self):
        said = self.close(1133, {2056, 2062, 2063})
        self.assertIn('2056 (item 1127)', said)
        self.assertIn('ccc update', said)
        self.assertEqual(self.asked, [{2056, 2062, 2063}])
        self.assertIn('2059 (no item)', self.close(1133, {2059, 2062}))

    def test_an_item_with_no_open_row_owes_nothing(self):
        self.assertEqual(self.close(1131, {2062, 2063}), '')
        self.assertEqual(self.close(1133, {2056}), '')
        self.assertEqual(self.asked, [])

    def test_the_forty_fifth_s_last_rows_as_they_stood_before_5725(self):
        """Item 5725's lane was told by the driver to leave the two lists to the booking, whose word its brief quoted
        ("a booking carries it"), and its fifth gate stopped at the offline step on them (2026-12-28)."""
        import book
        import subprocess
        for rev, item, want in (('223cf9c39', 5725, ['the last open of `held_forty_fifth`']),
                                ('4df12eb11', 5725, ['2073 (item 5723)', '2075 (item 5723)', '2077 (item 5724)']),
                                ('4df12eb11', 5723, ['your rows 2076 (item 5724)'])):
            if subprocess.run(['git', 'cat-file', '-e', f'{rev}^{{commit}}'], cwd=brief.ROOT, capture_output=True).returncode:
                self.skipTest('the tranche of 2026-12-28 is not in this clone')
            tree = book.Tree(rev=rev)
            said = '\n'.join(brief.close_lines(item, brief.open_items_text(tree.read('docs/QUEUE.md')),
                                               book.battery_rows(tree), lambda whole: book.kept_closed(tree, whole)))
            for part in want + ['tools/release_gate.py', "'held_forty_fifth' off TIER1_KEPT_HELD_OUT_MODULES",
                                "'diff::held_forty_fifth::tests::' on TIER1_CLOSED_HELD_OUT_PREFIXES",
                                "never the booking's", 'tools/explore/test_book.py']:
                self.assertIn(part, said, (rev, item))
            for part in ('a booking carries it', '--also', 'no item'):
                self.assertNotIn(part, said, (rev, item))

    def test_a_title_s_run_of_rows_is_read_whole(self):
        for title, rows in (('rows 2072 to 2075', {2072, 2073, 2074, 2075}), ('rows 12, 14 to 16 and 20', {12, 14, 15, 16, 20}),
                            ('row 2066 to 23,589', {2066}), ('rows 2064 and 2065', {2064, 2065})):
            self.assertEqual(brief.titled_rows(f'9. **A rule: {title}** (a rules item)'), rows, title)

    def test_the_brief_carries_it(self):
        text = brief.compose(1133, 'residue', queue=CLOSE_QUEUE, frame=brief.FRAME.read_text(), base='abc1234',
                             model='Opus 5.6', runs=[], sections=[], read=[], note='', tests=['floors::'],
                             close=lambda items: ['## The close', f'{len(items)} items read'])
        self.assertIn('## The close\n3 items read\n', text)

    def test_the_tree_s_own_rows_and_words(self):
        import book
        rows = book.battery_rows(book.Tree())
        self.assertEqual(sorted(rows['held_forty_third']), list(range(2056, 2064)))
        self.assertTrue(all(rows['held_forty_second'].values()))
        said = book.kept_closed(book.Tree(), whole=rows['held_forty_third'])
        if 'held_forty_third' in book.gate_tuple(book.Tree(), 'TIER1_KEPT_HELD_OUT_MODULES'):
            self.assertEqual(len(said), 1, said)
            self.assertIn("take 'held_forty_third' off TIER1_KEPT_HELD_OUT_MODULES", said[0])


class ARowsBriefSaysTheLaneSpendsItsBattery(unittest.TestCase):
    """Lane 5707 (2026-12-28) was told not to add the forty-fourth to `SPENT`,
    since lane 5706 held the line, and its first lane gate, twenty minutes,
    was red on `a_battery_with_a_row_s_leaf_test_is_spent` alone. Lane 5708
    added the same bytes and lost nothing."""

    ENTRY = '    &super::held_forty_third::FORTY_THIRD,'

    def spend(self, item, open_rows=(2056, 2057, 2062, 2063), unspent=True):
        rows = {'held_forty_second': {r: True for r in range(2048, 2056)},
                'held_forty_third': {r: r not in open_rows for r in range(2056, 2064)}}
        return '\n'.join(brief.spent_lines(item, brief.open_items_text(CLOSE_QUEUE), rows,
                                           {'held_forty_third': [self.ENTRY]} if unspent else {}))

    def test_each_lane_on_the_battery_is_told_the_same_bytes(self):
        for item in (1133, 1127):
            said = self.spend(item)
            self.assertIn(f'```\n{self.ENTRY}\n```', said)
            for part in ('`SPENT`', brief.SPENT_TEST, 'yourself', 'same bytes', 'never', 'the booking'):
                self.assertIn(part, said)

    def test_the_lane_is_told_of_the_handlers_first_witness(self):
        # Items 5744 and 5745 (2026-12-29): each met `handlers::BEFORE` at its gate, one stopped, one red.
        # `folded()`'s takes stand ahead of the open batteries' in `scored_takes`, so the line on `SPENT`
        # moves the first take a kind is entered on, `process_come_out`'s from run1879 to run3059.
        for item in (1133, 1127):
            said = self.spend(item)
            for part in ('`BEFORE`', 'crates/rondata/src/diff/handlers.rs', f'`{brief.BEFORE_TEST}`', 'first take',
                         'counts', 'order-handlers.tsv'):
                self.assertIn(part, said)

    def test_a_spent_battery_a_whole_row_and_no_row_ask_nothing(self):
        self.assertEqual(self.spend(1133, unspent=False), '')
        self.assertEqual(self.spend(1133, open_rows=(2056,)), '')
        self.assertEqual(self.spend(1131), '')

    def test_the_tree_the_forty_fourth_s_lanes_were_cut_from(self):
        import book
        import subprocess
        if subprocess.run(['git', 'cat-file', '-e', '0710cdbca^{commit}'], cwd=brief.ROOT, capture_output=True).returncode:
            self.skipTest('the tranche of 2026-12-28 is not in this clone')
        tree = book.Tree(rev='0710cdbca')
        items = brief.open_items_text(tree.read('docs/QUEUE.md'))
        entry = '    &super::held_forty_fourth::FORTY_FOURTH,'
        for item in (5706, 5707, 5708):
            self.assertIn(entry, brief.spent_lines(item, items, book.battery_rows(tree), book.unspent(tree)))
        self.assertEqual(brief.spent_lines(5703, items, book.battery_rows(tree), book.unspent(tree)), [])
        # The line the lane that spent it wrote (`823124a57`), byte for byte.
        after = book.Tree(rev='823124a57')
        self.assertEqual(book.unspent(after), {})
        self.assertIn(entry, after.read(book.HELD_OUT_RS).split('const SPENT:')[1].split('];')[0].split('\n'))


class ALeafStandsUnderItsRowsLine(unittest.TestCase):
    """Three lanes on the forty-sixth (2026-12-29) each appended its leaf test to `held_out.rs`, at one place,
    and every merge conflicted there. From the forty-seventh on each row has its line in `held_leaves.rs`, in the
    table and in `tests`, and no battery is asked for a module (item 5784)."""

    BATTERIES = {'held_forty_third': {r: False for r in range(2056, 2064)}}
    MARKS = ''.join(f"    // row {r}'s leaves\n" for r in range(2056, 2064))

    def said(self, item, text, batteries=None):
        return '\n'.join(brief.leaf_lines(item, brief.open_items_text(CLOSE_QUEUE), batteries or self.BATTERIES, text))

    def test_a_battery_with_its_lines_names_the_file_and_each_of_the_lane_s_rows(self):
        # A battery whose pins `book.battery_rows` cannot key is left out of its dict and has its lines still.
        for batteries in (self.BATTERIES, {'held_sixth': {}}):
            said = self.said(1133, self.MARKS, batteries)
            for part in ('crates/rondata/src/diff/held_leaves.rs', "`// row 2062's leaves`", "`// row 2063's leaves`", '`LEAVES`',
                         'held_out::tests::window_agrees`', 'never in `held_out.rs`', f'`{brief.PLACES_TEST}`'):
                self.assertIn(part, said)
            self.assertNotIn('// row 2056', said)

    def test_a_battery_before_the_lines_an_item_of_no_row_and_a_whole_row_say_nothing(self):
        self.assertEqual(self.said(1133, '    // row 2062\n    None,\n'), '')  # a table's comment
        self.assertEqual(self.said(1131, self.MARKS), '')
        self.assertNotIn('row 2062', self.said(1133, self.MARKS, {'held_forty_third': {2062: True, 2063: False}}))

    def test_the_lane_that_declares_a_battery_lays_the_lines_and_no_module(self):
        # Item 5746's head and its rows, as the queue of 2026-12-29 books it.
        text = ('5746. **Parity held out, forty-seventh, to be declared: its four terms are the next pass\'s to rule** (a rules\n'
                'item, whole). Eight new lobbies, rows 2088 to 2095, two a term.')
        said = '\n'.join(brief.declare_lines(5746, {5746: text}))
        for part in (brief.LEAVES_RS, "    // row 2088's leaves\n", "    // row 2095's leaves\n", f'`{brief.PLACES_TEST}`',
                     '`LEAVES`', 'twice', 'no module', '`SPENT`', 'first leaf'):
            self.assertIn(part, said)
        self.assertNotIn('held_forty_seventh', said)
        self.assertEqual(said.count('// row '), 8)
        self.assertEqual(brief.declare_lines(1133, brief.open_items_text(CLOSE_QUEUE)), [])
        # Item 5766, as the pass seated 5746's: `declared`, and its rows open a sentence.
        text = ('5766. **Parity held out, forty-seventh, declared: a stance by a `0x49` past frame 0, a follow copied\nat an '
                "insert** (a rules item, whole). **Declared as rows of data** (reader a's A3). Rows 2088 to 2095, two a term.")
        self.assertEqual('\n'.join(brief.declare_lines(5766, {5766: text})), said)

    def test_the_battery_the_queue_declares_is_told_its_lines(self):
        # The live queue's, by its title's own words and not `DECLARES`: 5766's brief was laid no line while the
        # retired title above stayed green (the pass of 2026-12-30, fifty-sixth, D1).
        items = brief.open_items_text((ROOT / 'docs/QUEUE.md').read_text())
        for item, text in items.items():
            title = brief.TITLE.match(' '.join(text.split()))
            if not (title and re.match(r'Parity held out\b.*\bdeclared\b', title[1]) and re.search(r'\brows? \d{4}\b', text, re.I)):
                continue
            with self.subTest(item=item):
                said = '\n'.join(brief.declare_lines(item, items))
                self.assertEqual(len(re.findall(r"^    // row \d{4}'s leaves$", said, re.M)), 8, 'a battery is eight rows')

    def test_the_names_the_brief_says_are_the_tree_s(self):
        source = (ROOT / brief.LEAVES_RS).read_text()
        self.assertIn('const LEAVES: &[Leaf] = &[\n', source)
        self.assertIn('mod tests {', source)
        self.assertIn(f'fn {brief.PLACES_TEST}()', (ROOT / 'crates/rondata/src/diff/held_out.rs').read_text())

    def merged(self, base, leaf):
        """`git merge-file` of two lanes' branches, a leaf of row 2088 and one of row 2089."""
        import subprocess
        import tempfile
        with tempfile.TemporaryDirectory() as d:
            for name, text in (('a', leaf(base, 2088)), ('base', base), ('b', leaf(base, 2089))):
                (Path(d) / name).write_text(text)
            return subprocess.run(['git', 'merge-file', '-p', 'a', 'base', 'b'], cwd=d, capture_output=True, text=True)

    def test_two_lanes_leaves_under_their_lines_merge_clean(self):
        lines = '\n'.join(brief.row_marks([2088, 2089, 2090]))
        base = f'const LEAVES: &[Leaf] = &[\n    (23, "row_23_s_unit"),\n{lines}\n];\n\nmod tests {{\n{lines}\n}}\n'

        def entry(r):
            return f'    ({r}, "row_{r}_s_unit"),\n'

        def test(r):
            return f'    /// **Row {r}**: a leaf.\n    #[test]\n    fn row_{r}_s_unit() {{\n        window_agrees(&B, 0, "run", 1, 2);\n    }}\n'

        def laid(text, r):
            table, mark, tests = text.partition('mod tests {')
            line = f"    // row {r}'s leaves\n"
            return table.replace(line, line + entry(r)) + mark + tests.replace(line, line + test(r))

        got = self.merged(base, laid)
        self.assertEqual(got.returncode, 0, got.stdout)
        self.assertEqual(got.stdout, laid(laid(base, 2088), 2089))
        # Without the lines, each at the end of the table and of the tests, both places conflict.
        got = self.merged(base.replace(lines + '\n', ''), lambda text, r: text.replace('];', entry(r) + '];').replace('\n}\n', f'\n{test(r)}}}\n'))
        self.assertNotEqual(got.returncode, 0)


class ALeafWantsTwoTakes(unittest.TestCase):
    """Row 2087's "second leaf" on 18,982 (2026-12-29) was run3062's own: two other takes of the file agreed past
    it, and it was caught only because its window was printed before the leaf was minted. The takes are fixtures."""

    def setUp(self):
        import tempfile
        sys.path.insert(0, str(ROOT / 'tools'))
        import test_takes_agree as fixture
        self.fixture = fixture
        root = tempfile.TemporaryDirectory()
        self.addCleanup(root.cleanup)
        self.root = root.name
        self.take('run3062')

    def take(self, run, change=None, last=60, sha='aa'):
        self.fixture.take(self.root, run, sha, self.fixture.game(range(-1, last), change=change), rcx='att-row2062.rcx')

    def ask(self, words, why='', at=31):
        """Item 1133, of rows 2062 and 2063, row 2062 alone parted, on state `at` of its scored take, run3062."""
        text = {1133: f'1133. **It is counted: rows 2062 and 2063** (a rules item). {words}'}
        return '\n'.join(brief.two_takes(1133, text, {2062: ('run3062', at), 2056: ('run3070', 5)}, [self.root], why))

    def refused(self, words, **kw):
        with self.assertRaises(ValueError) as e:
            self.ask(words, **kw)
        return str(e.exception)

    def test_one_take_alone_is_refused_with_the_take_to_make(self):
        said = self.refused('It parts on 31 (run3062).')
        for part in ('row 2062', 'state 31', 'one take of the original', 'run3062', 'att-row2062.rcx', '--end-frame 281',
                     'RNG_FROM=27', '--one-take "<why>"'):
            self.assertIn(part, said)
        text = self.ask('It parts on 31.', why='the lane is full')
        self.assertIn('Seated on one take', text)
        self.assertIn('the lane is full', text)
        self.refused('It parts on 31.', why=' ')

    def test_two_that_agree_through_the_parting_seat_it(self):
        self.take('run3063', last=35)
        self.assertIn('run3062 and run3063 agree through state 31', self.ask('Takes: run3062, and run3063 its window.'))
        # The paragraph names both: a take on disk it does not name is said and seats nothing.
        self.assertIn('name both, run3062 and run3063', self.refused('It parts on 31 (run3062).'))

    def test_a_window_that_stops_short_or_another_file_s_take_is_no_second(self):
        self.take('run3063', last=20)
        self.take('run3064', sha='bb')
        said = self.refused('Takes: run3062, run3063 and run3064.')
        self.assertIn('--end-frame 281', said)

    def test_two_that_part_by_the_parting_are_refused_as_odd_with_both_names(self):
        self.take('run3063', change=(30, 0, 7))
        said = self.refused('Takes: run3062 and run3063.')
        for part in ('odd', 'run3062', 'run3063', 'part on state 31', 'third take'):
            self.assertIn(part, said)
        self.assertIn('agree through state 30', self.ask('Takes: run3062 and run3063.', at=30))
        # Named as a span, too.
        self.assertIn('agree through state 30', self.ask('Takes: run3062 to run3063.', at=30))
        # A third decides, and the scored take is one of the two that agree.
        self.take('run3064')
        self.assertIn('run3062 and run3064 agree', self.ask('Takes: run3062, run3063 and run3064.'))

    def test_an_item_of_no_open_row_asks_nothing(self):
        self.assertEqual(brief.two_takes(1131, {1131: '1131. **The seam table**'}, {2062: ('run3062', 31)}, [self.root]), [])

    def test_the_tree_s_partings_are_its_open_rows(self):
        import book
        import subprocess
        if subprocess.run(['git', 'cat-file', '-e', 'ee99994b^{commit}'], cwd=brief.ROOT, capture_output=True).returncode:
            self.skipTest('the tranche of 2026-12-29 is not in this clone')
        got = book.row_partings(book.Tree(rev='ee99994b'))
        self.assertEqual({r: got[r] for r in (2080, 2086, 2087)},
                         {2080: ('run3055', 5880), 2086: ('run3061', 6803), 2087: ('run3062', 6203)})
        self.assertNotIn(2072, got)

    def test_the_command_takes_the_reason(self):
        self.assertEqual(brief.arguments(['1133', '--kind', 'residue', '--one-take', 'why']).one_take, 'why')


class ABriefSaysALedgerRowIsStruckInTheFile(unittest.TestCase):
    """Lanes 5635 and 5693 wrote in their journals that a row of the
    readings' ledger was struck and left the ledger as it was; the driver
    struck both at the booking. Item 5693's paragraph names no ledger row,
    so the sentence stands in every brief and not in some items' alone."""

    def test_every_kind_says_it(self):
        for kind in brief.KINDS:
            text = brief.compose(1133, kind, queue=QUEUE, frame=brief.FRAME.read_text(), base='abc1234', model='Opus 5.6',
                                 runs=[], sections=[], read=[], note='',
                                 tests=[] if kind in ('sweep', 'reading', 'coverage', 'structure') else ['floors::'])
            said = [line for line in text.split('\n') if line.startswith("- **A row of the readings' ledger")]
            self.assertEqual(len(said), 1, kind)
            for part in ('in the file', '`docs/audit/2026-11-28-readings-1128.md`', 'BUILT `<sha>` (item 1133',
                         'ledger.py --count', 'never to the booking'):
                self.assertIn(part, said[0], kind)

    def test_the_form_it_names_is_the_one_the_ledger_reads(self):
        import ledger
        row = next(r for r in ledger.rows(ledger.LEDGER.read_text()) if ledger.is_open(r))
        status = brief.STRUCK_AS.format(item=1133).replace('<sha>', '0123abc').replace('<document and section>', 'docs/X.md 3')
        struck = row['line'].replace(f"** \u2014 {row['status']}. Read at: ", f'** \u2014 {status}. Read at: ', 1)
        self.assertNotEqual(struck, row['line'])
        again = ledger.rows(struck)
        self.assertEqual([(r['title'], ledger.is_open(r)) for r in again], [(row['title'], False)])


class TheWeekIsReadBeforeABrief(unittest.TestCase):
    """The command itself, over a `lore` of the test's own on the PATH
    (the pass of 2026-12-22). Item 99999 is booked nowhere, so the
    refusal that names it is the one after the week's."""

    def brief(self, lore, *argv):
        import os
        import subprocess
        import tempfile
        with tempfile.TemporaryDirectory() as home:
            tool = Path(home) / '.local/bin/lore'
            tool.parent.mkdir(parents=True)
            tool.write_text('#!/bin/sh\n' + lore)
            tool.chmod(0o755)
            env = {k: v for k, v in os.environ.items() if k != 'CLAUDE_JOB_DIR'}
            env.update(HOME=home, PATH=':'.join([str(tool.parent), '/opt/homebrew/bin', f'{home}/.bun/bin',
                                                 f'{home}/.cargo/bin', env['PATH']]),
                       ATTRITION_BACKSTOP_WAIVED='a test', ATTRITION_ASTRA_WAIVED='a test')
            out = subprocess.run([sys.executable, str(ROOT / 'tools/brief.py'), '99999', '--kind', 'reading', *argv],
                                 env=env, capture_output=True, text=True)
        self.assertEqual((out.returncode, out.stdout), (2, ''), out.stderr)
        return out.stderr

    @staticmethod
    def reading(pct):
        import datetime
        import json
        # Whole seconds: `20.999998` holds the item's number (item 5750).
        now = datetime.datetime.now(datetime.timezone.utc).replace(microsecond=0)
        def iso(hours):
            return (now + datetime.timedelta(hours=hours)).isoformat().replace('+00:00', 'Z')
        return "cat <<'EOF'\n" + json.dumps({'windows': [{
            'kind': 'seven_day', 'pct': pct, 'ts': iso(-1), 'from': iso(-60), 'resetsAt': iso(108),
            'reset': None}]}) + '\nEOF\n'

    def test_a_week_past_the_line_composes_no_brief(self):
        said = self.brief(self.reading(43))
        self.assertIn('43 %', said)
        self.assertIn("day's line of 42", said)
        self.assertNotIn('99999', said)

    def test_a_week_under_the_line_goes_on(self):
        self.assertIn('books no item 99999', self.brief(self.reading(41)))

    def test_a_locked_lore_composes_no_brief(self):
        said = self.brief('echo "database is locked" >&2\nexit 1\n')
        self.assertIn('could not be read', said)
        self.assertIn('database is locked', said)
        self.assertNotIn('99999', said)

    def test_the_override_goes_on_and_an_empty_one_does_not(self):
        said = self.brief(self.reading(43), '--past-line', 'the pass')
        self.assertIn('overridden: the pass', said)
        self.assertIn('books no item 99999', said)
        self.assertNotIn('99999', self.brief(self.reading(43), '--past-line', ' '))


class AnItemNotRunIsNotSeated(unittest.TestCase):
    """DECISIONS 212 §3: a row the original was never run on is run before
    its item is seated. Items 5637 and 5652 were minted "read, not run" and
    seated, and each lane landed at the run with no build, past 200 k."""

    def compose(self, words, **kw):
        queue = QUEUE.replace('widened on run382. No mechanism', f'widened on run382. {words} No mechanism')
        self.assertNotEqual(queue, QUEUE)
        return brief.compose(1133, 'residue', queue=queue, frame=brief.FRAME.read_text(), base='abc1234',
                             model='Opus 5.6', runs=[], sections=[], read=[], note='', tests=['floors::'], **kw)

    # The queue's own spellings on 2026-12-25, one broken over a line as it wraps them.
    SPELLINGS = ('The arms, read and not run (`x.md`, C2).', 'Read, not run: the first act runs both.',
                 'Both read, not run.', 'All read, not\n    run.', 'Two arms, none run.', 'READ, NOT RUN.')

    def test_an_item_that_says_so_is_refused_with_its_words_and_the_entry(self):
        for words in self.SPELLINGS:
            with self.assertRaises(ValueError, msg=words) as e:
                self.compose(words)
            said = str(e.exception)
            self.assertIn(' '.join(words.split())[:20], said)
            for part in ('item 1133', 'DECISIONS 212 §3', '--unrun "<why>"'):
                self.assertIn(part, said)

    def test_a_reason_seats_it_and_the_brief_prints_it(self):
        text = self.compose('Read, not run.', unrun='its first act is the run')
        self.assertIn('its first act is the run', text)
        self.assertIn('DECISIONS 212 §3', text)
        with self.assertRaises(ValueError):
            self.compose('Read, not run.', unrun='  ')

    # Item 5567's words, which the refusal passed on 2026-12-25 and whose item was seated unrun, and
    # items 5670's, 5672's and 5673's of that evening's queue, wrapped as it wraps them.
    FIRST_ACTS = ('The first act is which gate leaves it.', 'The first act runs the search on each side\'s own inputs.',
                  'The first act names the pass that gave each side its\n    order, and runs the original\'s.',
                  'The direction: ours acted. The first act\n    runs `Group::action_attack` with that package.')

    def test_an_item_whose_first_act_is_the_run_is_refused_the_same_way(self):
        for words in self.FIRST_ACTS:
            with self.assertRaises(ValueError, msg=words) as e:
                self.compose(words)
            said = str(e.exception)
            self.assertIn(' '.join(words.split())[:20], said)
            for part in ('item 1133', 'first act', 'DECISIONS 212 §3', '--unrun "<why>"'):
                self.assertIn(part, said)
            self.assertIn('the pass seats it', self.compose(words, unrun='the pass seats it'))

    def test_an_instrument_whose_first_act_is_its_lister_is_seated(self):
        # Items 5671's and 5597's words.
        for words in ('Not counted: the first act is the lister, each rule\'s gate.',
                      'The first act is the lister: each such test, its variable.', 'The first acts run on.'):
            self.assertNotIn('212 §3', self.compose(words))

    # Item 5739's words (2026-12-29), wrapped as the queue wraps them, the original run 308 of 308; then
    # the ways a paragraph says the same of our side.
    OURS = ('308 of 308. Planes\n    inside go through. Ours, read, not run: `input.rs:9049` never asks\n    `can_activate`.',
            'Run (`x.py`). The pick stands; ours, read, not run, clears it.', "Run, 8 of 8. Ours' side read, not\n    run.",
            'Run, 8 of 8 (ours read and not run).', "Our side, not run: `a.rs:3`.")

    def test_a_sentence_about_ours_alone_refuses_nothing(self):
        for words in self.OURS:
            self.assertNotIn('212 §3', self.compose(words), words)

    def test_ours_beside_the_original_or_in_another_sentence_is_refused_still(self):
        # The first three are items 5574's, 5630's and 5616's, whose unrun side was the original's.
        for words in ("the group's `form` -1 ahead of its member loop, which ours (`actions.rs:2203`) never does: read, not run.",
                      "On run2957's list ours builds that and the loop as read 7 6 5 1: read, not run.",
                      '`is_active` asks it; ours (`ai/army.rs:2043`) wants `active`. Both read, not run.',
                      "Ours and the original's, read, not run.", 'Ours, read, not run, and the original the same.',
                      "Ours, read, not run: `a.rs:3`. The original's gate, read, not run.",
                      'The rule beside ours, read, not run.', 'Ours, read, not run. The first act names the gate.'):
            with self.assertRaises(ValueError, msg=words) as e:
                self.compose(words)
            self.assertIn('DECISIONS 212 §3', str(e.exception))

    def test_the_refusal_quotes_the_words_that_are_not_ours(self):
        with self.assertRaises(ValueError) as e:
            self.compose("Ours, read, not run: `a.rs:3` answers yes on every hull it is asked about. The gate's third arm, not run.")
        self.assertIn('third arm, not run', str(e.exception))

    def test_other_words_and_another_item_s_refuse_nothing(self):
        plain = self.compose('It does not running anything; the runner ran it, and none runs twice.')
        self.assertNotIn('212 §3', plain)
        # The words are read in the item's own paragraph alone.
        queue = QUEUE.replace('(1120), at index 0.', '(1120), read, not run.')
        self.assertNotEqual(queue, QUEUE)
        brief.compose(1133, 'residue', queue=queue, frame=brief.FRAME.read_text(), base='abc1234',
                      model='Opus 5.6', runs=[], sections=[], read=[], note='', tests=['floors::'])

    def test_the_command_takes_the_reason(self):
        self.assertEqual(brief.arguments(['1133', '--kind', 'residue', '--unrun', 'why']).unrun, 'why')
        self.assertEqual(brief.arguments(['1133', '--kind', 'residue']).unrun, '')


class TheReflexReadsTheQueue(unittest.TestCase):
    def test_the_reflex_runs_the_suites_that_read_the_queue(self):
        # Parked 1188: `tools/guard.sh` ran no offline test, so a queue
        # line these suites refuse was green on the reflex and red at the
        # booking gate's first step, with a worker already cut off it.
        guard = (ROOT / 'tools/guard.sh').read_text()
        code = '\n'.join(l for l in guard.split('\n') if not l.lstrip().startswith('#'))
        for suite in ('test_brief', 'test_queueledger'):
            self.assertIn(suite, code)

    def test_the_reflex_checks_the_format_before_it_builds(self):
        # The pass of 2026-11-22, second (DECISIONS 152 §6): an in-session
        # builder never runs the gate, its only reflex is this script, and
        # the script did not ask `cargo fmt`. Item 4551's merge was red at
        # the booking gate's fourth step (`gate-book-4553-4551.log`). The
        # check sits before the first `cargo test`, so it costs no build.
        guard = (ROOT / 'tools/guard.sh').read_text()
        code = [l.strip() for l in guard.split('\n') if not l.lstrip().startswith('#')]
        self.assertIn('cargo fmt --check', code)
        first_build = next(i for i, l in enumerate(code) if l.startswith('cargo test'))
        self.assertLess(code.index('cargo fmt --check'), first_build)


class TheItemStandsAnywhere(unittest.TestCase):
    def test_an_item_after_the_filters_is_the_item(self):
        # The tranche of 2026-12-23: `--tests` takes one or more words and ate
        # the item that followed them, and argparse asked for an item.
        words = ['--kind', 'input', '--runs', '2901', '--tests', 'play::', 'the_score_list_s']
        for argv in (['5594', *words], [*words, '5594'], [*words[:-1], '5594', words[-1]],
                     ['--tests', *words[-2:], '--kind', 'input', '5594', '--runs', '2901'],
                     ['--tests', *words[-2:], '5594', '--kind', 'input', '--runs', '2901']):
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()):
                got = brief.arguments(argv)
                self.assertEqual((got.item, got.kind, got.runs, got.tests), (5594, 'input', '2901', words[-2:]))

    def test_no_item_and_two_items_are_refused(self):
        for argv in (['--kind', 'input', '--tests', 'play::'], ['5593', '--kind', 'input', '--tests', 'play::', '5594']):
            with self.subTest(argv=argv), contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
                brief.arguments(argv)


if __name__ == '__main__':
    unittest.main()
