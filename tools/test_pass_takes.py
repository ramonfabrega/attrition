"""The pass's takes: nothing is launched while a person is at the machine.

`tools/pass_takes.sh` reads `<pass dir>/takes.tsv` and takes each row's
ranges, one game at a time. Ramon's rule (DECISIONS 173, 174 §1) stood as
prose until the pass of 2026-12-05; here it is asked before every game, off
the console's idle seconds (`tools/gamelog/away.sh`). Every case runs dry:
no game is launched by this suite.
"""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

TOOLS = Path(__file__).resolve().parent
ROW = 'run9001\titem-row034.rcx\t4208\t3444\nrun9002\titem-row097.rcx\t4433\t4183\n'


def takes(rows, idle, extra=(), defs=None):
    with tempfile.TemporaryDirectory() as tmp:
        Path(tmp, 'takes.tsv').write_text(rows)
        if defs is not None:
            Path(tmp, 'tracer-defs').write_text(defs)
        env = dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE=str(idle), RON_GOLDEN='/golden')
        done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, *extra],
                              env=env, capture_output=True, text=True)
        return done.returncode, Path(tmp, 'takes.log').read_text()


class TheAwayReading(unittest.TestCase):
    def away(self, idle, *args):
        env = dict(os.environ, RON_HID_IDLE=str(idle))
        return subprocess.run(['zsh', str(TOOLS / 'gamelog' / 'away.sh'), *args],
                              env=env, capture_output=True, text=True)

    def test_a_console_touched_a_minute_ago_is_not_away(self):
        done = self.away(60)
        self.assertEqual(done.returncode, 1)
        self.assertEqual(done.stdout.strip(), '60')

    def test_a_console_idle_past_the_threshold_is_away(self):
        self.assertEqual(self.away(900).returncode, 0)
        self.assertEqual(self.away(900, '3600').returncode, 1)

    def test_no_reading_is_not_away(self):
        self.assertEqual(self.away('none').returncode, 2)


class ThePassTakes(unittest.TestCase):
    def test_each_row_is_taken_from_four_states_before_its_word(self):
        code, log = takes(ROW, 20000)
        self.assertEqual(code, 0, log)
        self.assertIn('/golden/run9001 --recording /golden/recordings/item-row034.rcx --end-frame 4208 --allow-early-end', log)
        self.assertIn('RNG_FROM=3440', log)
        self.assertIn('RNG_FROM=4179', log)
        # The record is split and compressed as it is filed (the pass of
        # 2026-12-13: two takes stood 26.7 GiB raw, the disk at 87 GB).
        self.assertIn('tools/trace/split.py --min-age 0 /golden/run9001/map-*/rontrace.ranges', log)
        self.assertIn('tools/archive_compress.py /golden/run9001\n', log)
        self.assertIn('tools/archive_compress.py /golden/run9002\n', log)
        self.assertEqual(log.count('RNG_MASK=0xfff'), 2)

    def test_defs_differ_is_handed_to_every_take_and_only_when_given(self):
        # The runner accepts it and changes nothing (the pass of 2026-12-25).
        self.assertNotIn('--defs-differ', takes(ROW, 20000)[1])
        code, log = takes(ROW, 20000, ('--defs-differ', 'a probe of the box'))
        self.assertEqual((code, log.count(' --defs-differ --timeout')), (0, 2), log)
        for bare in (('--defs-differ',), ('--defs-differ', '--wait', '5'), ('--defs-differ', ' ')):
            with tempfile.TemporaryDirectory() as tmp:
                Path(tmp, 'takes.tsv').write_text(ROW)
                done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, *bare], capture_output=True, text=True,
                                      env=dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE='20000'))
                self.assertEqual(done.returncode, 2, bare)
                self.assertIn('why', done.stderr)

    def test_the_pass_dir_s_defines_ride_every_take_and_none_rides_without_the_file(self):
        # The pass of 2026-12-16: a fighting battery's takes carry
        # RON_IGNORE_BROKEN_REPLAY (DECISIONS 188 §4).
        code, log = takes(ROW, 20000, defs='RON_IGNORE_BROKEN_REPLAY\n\n')
        self.assertEqual(code, 0, log)
        self.assertEqual(log.count('--tracer-def RON_IGNORE_BROKEN_REPLAY --timeout'), 2)
        code, log = takes(ROW, 20000)
        self.assertNotIn('RON_IGNORE_BROKEN_REPLAY', log)

    def test_nothing_is_launched_while_a_person_is_at_the_machine(self):
        code, log = takes(ROW, 120)
        self.assertEqual(code, 3, log)
        self.assertNotIn('--recording', log)
        self.assertIn('run9001 not launched: the console was touched 120 s ago', log)
        self.assertIn('run9002 not launched', log)

    def test_the_threshold_is_the_caller_s(self):
        code, log = takes(ROW, 1200, ('--away', '3600'))
        self.assertEqual(code, 3, log)
        self.assertNotIn('--recording', log)

    def test_a_wait_asks_again_and_still_launches_nothing_at_a_touched_console(self):
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'takes.tsv').write_text(ROW)
            env = dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE='30', RON_AWAY_POLL='1')
            done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, '--wait', '2'],
                                  env=env, capture_output=True, text=True)
            log = Path(tmp, 'takes.log').read_text()
        self.assertEqual(done.returncode, 3, log)
        self.assertNotIn('--recording', log)

    def test_a_wait_says_each_time_it_asks_how_long_ago_the_console_was_touched(self):
        # run2990 waited thirteen minutes on one touch, its log empty until it launched (2026-12-25).
        with tempfile.TemporaryDirectory() as tmp:
            Path(tmp, 'takes.tsv').write_text(ROW)
            env = dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE='30', RON_AWAY_POLL='1')
            subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), tmp, '--wait', '2'], env=env, capture_output=True)
            log = Path(tmp, 'takes.log').read_text()
        self.assertEqual(log.splitlines()[:3], ['waiting: touched 30 s ago'] * 2
                         + ['run9001 not launched: the console was touched 30 s ago, under 900 (DECISIONS 174 §1)'], log)
        self.assertNotIn('waiting', takes(ROW, 20000)[1])

    def test_a_row_that_parts_on_state_0_is_taken_from_state_0(self):
        # The thirty-second's rows 19 and 160 part on state 0 (the pass of
        # 2026-12-18): the script refused a word under four, and the pass
        # wrote 4 for a parting on 0 to get the record from 0.
        # **And from the frame before it** (the pass of 2026-12-24): state 0's
        # set stands on frame -1, and the fortieth's row 2034 parts on state 0
        # alone, so a record from frame 0 held no set to read (run2944).
        code, log = takes('run9001\titem.rcx\t254\t0\nrun9002\titem.rcx\t254\t3\n', 20000)
        self.assertEqual(code, 0, log)
        self.assertEqual(log.count('RNG_FROM=-1 '), 1, log)
        self.assertEqual(log.count('RNG_FROM=0 '), 1, log)

    def test_a_row_whose_end_is_under_the_capture_s_floor_is_refused_before_any_launch(self):
        # The pass of 2026-12-19: a row parting on state 0 asked an end of 8,
        # the capture refused it at its own bound (36) after the launch, and
        # the chain read `waitrun exit 2 ... no receipt`.
        code, log = takes('run9003\titem-v019.rcx\t8\t0\n' + ROW, 3600)
        self.assertEqual(code, 2, log)
        self.assertIn('run9003: an end frame of 8 is under the capture', log)
        self.assertNotIn('golden_capture.sh', log)

    def test_a_row_whose_end_is_not_past_its_word_is_refused(self):
        code, log = takes('run9001\titem.rcx\t3444\t3444\n', 20000)
        self.assertEqual(code, 2, log)
        self.assertNotIn('--recording', log)


class ARowsEarlierTakeIsAskedItsDefines(unittest.TestCase):
    """run2993 (2026-12-27) was taken with no `tracer-defs` beside its
    `takes.tsv`, where run2979 and run2987 of the same game file carried
    `RON_IGNORE_BROKEN_REPLAY`, and the runner's `DEFS DIFFER` line was read
    after the game. 23 of the 316 ranges takes on disk lack it so."""

    def chain(self, had, defs=None, extra=(), rows='run9003\tb.rcx\t4000\t100\nrun9001\ta.rcx\t4208\t3444\n'):
        with tempfile.TemporaryDirectory() as tmp:
            golden = Path(tmp, 'golden')
            (golden / 'recordings').mkdir(parents=True)
            (golden / 'run8000').mkdir()
            for name in 'ab':
                (golden / 'recordings' / f'{name}.rcx').write_text(f'the game {name}')
            (golden / 'run8000/receipt.json').write_text(json.dumps({
                'success': True, 'launched_at': '2026-12-26T10:00:00-0500', 'staged': {'tracer_defs': had},
                'recording': {'path': 'a.rcx', 'sha256': hashlib.sha256(b'the game a').hexdigest()}}))
            where = Path(tmp, 'pass')
            where.mkdir()
            (where / 'takes.tsv').write_text(rows)
            if defs:
                (where / 'tracer-defs').write_text(defs)
            done = subprocess.run(['zsh', str(TOOLS / 'pass_takes.sh'), str(where), *extra], capture_output=True, text=True,
                                  env=dict(os.environ, RON_PASS_TAKES_DRY='1', RON_HID_IDLE='20000', RON_GOLDEN=str(golden)))
            return done.returncode, (where / 'takes.log').read_text(), done.stderr

    HAD = ['RON_CHECKSUMS', 'RON_RANGES', 'RNG_MASK=0xfff', 'RNG_FROM=17', 'RON_IGNORE_BROKEN_REPLAY']

    def test_a_take_that_lacks_a_define_stops_before_the_first_launch(self):
        code, log, err = self.chain(self.HAD)
        self.assertEqual(code, 2, log)
        for said in (log, err):
            for word in ('run9001', 'a.rcx lacks RON_IGNORE_BROKEN_REPLAY, which run8000 carried', 'tracer-defs',
                         '--defs-differ "<why>"'):
                self.assertIn(word, said)
        self.assertNotIn('--recording', log)  # not even the first row's, whose file has no take

    def test_the_window_s_own_and_a_define_that_is_carried_stop_nothing(self):
        self.assertEqual(self.chain(self.HAD[:-1])[0], 0)
        code, log, _ = self.chain(self.HAD, defs='RON_IGNORE_BROKEN_REPLAY\n')
        self.assertEqual((code, log.count('--recording')), (0, 2), log)

    def test_a_reason_takes_it_and_stands_in_the_log(self):
        code, log, _ = self.chain(self.HAD, extra=('--defs-differ', 'the report box itself is the question'))
        self.assertEqual((code, log.count('--recording')), (0, 2), log)
        self.assertIn('a.rcx lacks RON_IGNORE_BROKEN_REPLAY, which run8000 carried', log)
        self.assertIn('the report box itself is the question', log)


class EachTakeIsCompressedAsItIsFiled(unittest.TestCase):
    """The tranche of 2026-12-23 left twenty-three takes raw: 18 GiB came
    back at the pass's compress, the disk at 73 GB against a floor of 100.
    The script runs whole here, over stand-ins for the tools it calls."""

    def chain(self, wait=0, compress=0):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ('tools/gamelog', 'tools/trace', 'golden', 'pass'):
                (root / name).mkdir(parents=True)
            shutil.copy(TOOLS / 'pass_takes.sh', root / 'tools/pass_takes.sh')
            (root / 'tools/explore').mkdir()
            (root / 'tools/explore/unattended_capture.py').write_text('def defs_differ_line(*_):\n    return None\n')
            (root / 'golden/recordings').mkdir()
            for name in ('item-row034.rcx', 'item-row097.rcx'):
                (root / 'golden/recordings' / name).write_text('')
            said = f'print -r -- "${{0:t}} $*" >> {root}/calls\n'
            for name, body in (('away.sh', 'print 9999'), ('viadriver.sh', said + 'print "log: /x.log"'),
                               ('waitrun.sh', f'exit {wait}')):
                (root / 'tools/gamelog' / name).write_text(body + '\n')
            for name, code in (('takes_agree.py', 0), ('trace/split.py', 0), ('archive_compress.py', compress)):
                (root / 'tools' / name).write_text(
                    f'import sys\nopen({str(root / "calls")!r}, "a").write(" ".join(["{name}", *sys.argv[1:]]) + "\\n")\n'
                    # The compressor's stand-in reads its stdin, which must not be the takes' rows.
                    + ('sys.stdin.read()\n' if name.startswith('archive') else '') +
                    f'print("{name} said this")\nsys.exit({code})\n')
            (root / 'pass/takes.tsv').write_text(ROW)
            for run in ('run9001', 'run9002'):
                (root / 'golden' / run / 'map-14').mkdir(parents=True)
                (root / 'golden' / run / 'map-14/rontrace.ranges').write_text('')
            env = {k: v for k, v in os.environ.items() if k != 'RON_PASS_TAKES_DRY'}
            done = subprocess.run(['zsh', str(root / 'tools/pass_takes.sh'), str(root / 'pass')],
                                  env=dict(env, RON_GOLDEN=str(root / 'golden')), capture_output=True, text=True)
            calls = [line.replace(str(root / 'golden'), 'G').split()[:2] + [line.split()[-1].split('/golden/')[-1]]
                     for line in (root / 'calls').read_text().splitlines()]
            logs = {f.name: f.read_text() for f in (root / 'pass').glob('compress-*')}
            return done.returncode, calls, (root / 'pass/takes.log').read_text(), logs

    def test_one_run_s_tree_a_call_after_its_split_and_before_the_next_launch(self):
        code, calls, log, logs = self.chain()
        self.assertEqual(code, 0, log)
        self.assertEqual([c[0] for c in calls], ['viadriver.sh', 'takes_agree.py', 'trace/split.py', 'archive_compress.py'] * 2)
        self.assertEqual([c[1:] for c in calls if c[0] == 'archive_compress.py'],
                         [['G/run9001', 'run9001'], ['G/run9002', 'run9002']])
        self.assertIn('run9001 compress exit 0', log)
        self.assertEqual(logs, {f'compress-run900{n}.log': 'archive_compress.py said this\n' for n in (1, 2)})

    def test_a_compressor_that_fails_is_printed_and_stops_nothing(self):
        code, calls, log, _ = self.chain(compress=1)
        self.assertEqual(code, 0, log)
        self.assertIn('run9001 compress exit 1', log)
        self.assertEqual(sum(c[0] == 'viadriver.sh' for c in calls), 2)

    def test_a_take_that_failed_is_not_compressed(self):
        code, calls, log, logs = self.chain(wait=1)
        self.assertEqual(code, 1, log)
        self.assertEqual([c[0] for c in calls], ['viadriver.sh'])
        self.assertEqual(logs, {})



class TheBatteryTakes(unittest.TestCase):
    """`battery_takes.sh` over stand-ins for every tool it calls, a HOME of
    its own under it. A battery's rows may be minted by two items (5607's
    2032 and 2033 beside 5594's other six), so a pair may carry its stem."""

    HELD = 'diff::held_orders::tests::a_held_file_s_unit_levels_are_its_lobby_s'

    def chain(self, *pairs, files=(), check='print "RULES $(print -r -- "$RON_HELD_FILES" | wc -l | tr -d " ") files in 1 lobbies, 0 part"'):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name in ('tools/gamelog', 'out', 'ron-golden/recordings'):
                (root / name).mkdir(parents=True)
            shutil.copy(TOOLS / 'battery_takes.sh', root / 'tools/battery_takes.sh')
            for name, body in (('away.sh', 'print 9999'), ('waitrun.sh', 'exit 0'),
                               ('viadriver.sh', f'rmdir "$TMPDIR"; print -r -- "$*" >> {root}/calls; print "log: /x.log"')):
                (root / 'tools/gamelog' / name).write_text(body + '\n')
            (root / 'tools/check.sh').write_text(
                f'print -r -- "check.sh $*" >> {root}/calls; print -r -- "$RON_HELD_FILES" > {root}/held\n{check}\n')
            for name in ('gamelog/filerun.py', 'archive_compress.py'):
                (root / 'tools' / name).write_text(
                    f'import sys\nopen({str(root / "calls")!r}, "a").write(" ".join({[name]!r} + sys.argv[1:]) + "\\n")\n')
            (root / 'out/tracer-defs').write_text('RON_CHECKSUMS\n')
            for name in files:
                (root / 'ron-golden/recordings' / name).write_text('')
            done = subprocess.run(['zsh', str(root / 'tools/battery_takes.sh'), str(root / 'out'), 'item5594', 'heldout40', *pairs],
                                  env=dict(os.environ, HOME=str(root), RON_INSTALL='/none', RON_FLOOR_GB='0'),
                                  capture_output=True, text=True)
            calls = (root / 'calls').read_text().splitlines() if (root / 'calls').exists() else []
            self.held = (root / 'held').read_text().split() if (root / 'held').exists() else []
            return done.returncode, done.stdout + done.stderr, calls

    def test_a_pair_s_own_stem_names_its_game_file_and_no_other_s(self):
        files = ('item5594-row2031-24000.rcx', 'item5607-row2032-24000.rcx', 'item5594-row2034-24000.rcx')
        code, said, calls = self.chain('2941:2031', '2942:2032:item5607', '2943:2034', files=files)
        self.assertEqual(code, 0, said)
        launched = [Path(c.split('--recording ')[1].split()[0]).name for c in calls if '--recording' in c]
        self.assertEqual(launched, list(files))
        # The run is filed under the call's tag stem whichever item minted it.
        self.assertEqual([c for c in calls if c.startswith('gamelog/filerun.py')],
                         [f'gamelog/filerun.py run{r} heldout40-row{row}-24000'
                          for r, row in ((2941, 2031), (2942, 2032), (2943, 2034))])

    def test_a_pair_it_cannot_read_stops_the_chain_before_the_first_launch(self):
        for pair in ('2942', '2942:', '2942:2032:', ':2032', '2942:2032:item5607:x'):
            code, said, calls = self.chain('2941:2031', pair, files=('item5594-row2031-24000.rcx',))
            self.assertEqual((code, calls), (2, []), (pair, said))
            self.assertIn(f'`{pair}`', said)

    def test_the_files_are_held_to_their_lobbies_before_the_first_launch(self):
        # The forty-fifth's eight files carried another lobby's unit levels, and twelve games were played on them
        # before a runner said so (item 5722).
        files = ('item5709-row2072-24000.rcx', 'item5722-row2073-24000.rcx')
        pairs = ('3026:2072', '3027:2073:item5722')
        said_wrong = 'item5709-row2072-24000.rcx: rules.types.units: 274 military_level words, 0 other bytes'
        files = tuple(f.replace('item5709', 'item5594') for f in files)
        code, said, calls = self.chain(*pairs, files=files)
        self.assertEqual(code, 0, said)
        self.assertIn(self.HELD, calls[0])
        self.assertIn('--recording', calls[1])
        self.assertEqual([Path(f).name for f in self.held], list(files))
        for check, why in ((f'print "RULES 2 files in 1 lobbies, 1 part"; print "{said_wrong}"; exit 101', said_wrong),
                           ('exit 0', 'read 0 of 2'),  # green and nothing read: no install, or the test renamed
                           ('print "RULES 1 files in 1 lobbies, 0 part"', 'read 1 of 2')):
            code, said, calls = self.chain(*pairs, files=files, check=check)
            self.assertEqual((code, len(calls)), (10, 1), (check, said))
            self.assertIn(why, said)

    def test_a_file_that_is_not_there_stops_the_chain_before_the_first_launch(self):
        code, said, calls = self.chain('2941:2031', '2942:2032', files=('item5594-row2031-24000.rcx',))
        self.assertEqual((code, calls), (6, []), said)
        self.assertIn('item5594-row2032-24000.rcx', said)

    def test_the_check_it_names_stands_and_reads_the_files_it_is_handed(self):
        text = (TOOLS.parent / 'crates/rondata/src/diff/held_orders.rs').read_text()
        body = text.split(f'fn {self.HELD.rsplit("::", 1)[1]}(')[1].split('\n    }\n')[0]
        for word in ('"RON_HELD_FILES"', '"RULES {} files in {} lobbies, {} part"'):
            self.assertIn(word, body)


if __name__ == '__main__':
    unittest.main()
