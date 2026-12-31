"""Tests of tools/kept.py: real processes under the recorder, through the library's own pool."""
import contextlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import isolated_tests as runner  # noqa: E402
import kept  # noqa: E402
import reads  # noqa: E402

# A test binary in little. A test reads its own file of the install and is red where that
# begins with `n`; `lists` lists the directory, `asks` looks for a file that is not there
# and `turned` one that is red, or reads another file, by its directory's mode, which no
# row of a record holds (item 5781a; a file's own is in its stamp since 5785). Each leaves a row in the run's own directory. A file
# that begins with `e` and a number has the process end on it, once every verdict is said:
# an exit, or a signal where it is negative.
BINARY = r"""
#include <dirent.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static int ends;
static int first(const char *path) {
    FILE *file = fopen(path, "r");
    int c = file ? fgetc(file) : 'y';
    if (c == 'e') fscanf(file, "%d", &ends);
    if (file) fclose(file);
    return c;
}
int main(int argc, char **argv) {
    char path[4096];
    const char *install = getenv("RON_INSTALL"), *rows = getenv("RON_WINDOW_ROWS");
    int passed = 0, failed = 0;
    getenv("RON_WALK_STRIDE");
    if (!getenv("RON_VERIFY_ORACLE")) getenv("RON_VERIFY_PREFIX_REUSE");
    else { getenv("RON_DISABLE_FAST_COMPARE_NOTES"); getenv("RON_VERIFY_COMPARE_NOTES"); }
    for (int i = 1; i < argc; i++) {
        const char *name = argv[i];
        if (!strncmp(name, "--", 2)) continue;
        snprintf(path, sizeof path, "%s/%s", install, name);
        int red = first(path) == 'n';
        struct stat of;
        if (!strcmp(name, "turned") && !stat(install, &of)) {
            if (of.st_mode & S_IWOTH) red = 1;
            snprintf(path, sizeof path, "%s/other", install);
            if (of.st_mode & S_IWGRP) first(path);
        }
        if (!strcmp(name, "lists")) { DIR *all = opendir(install); while (readdir(all)); closedir(all); }
        if (!strcmp(name, "asks")) { snprintf(path, sizeof path, "%s/none", install); red |= !access(path, F_OK); }
        snprintf(path, sizeof path, "%s/%s.row", rows, name);
        FILE *left = fopen(path, "a");
        fprintf(left, "%s\n", name);
        fclose(left);
        printf("test %s ... %s\n", name, red ? "FAILED" : "ok");
        fflush(stdout);
        red ? failed++ : passed++;
    }
    printf("\ntest result: %s. %d passed; %d failed; 0 ignored; 0 measured; 9 filtered out; finished in 0.10s\n",
           failed ? "FAILED" : "ok", passed, failed);
    fflush(stdout);
    if (ends < 0) { signal(-ends, SIG_DFL); raise(-ends); }
    if (ends) return ends;
    return failed ? 101 : 0;
}
"""
VERIFIERS = {name: '1' for name in ('RON_VERIFY_ORACLE', 'RON_VERIFY_SETUP_OBSERVATIONS', 'RON_VERIFY_EMU')}
WHOLE = {**VERIFIERS, 'RON_WALK_STRIDE': '1'}
NAMES = ('one', 'two', 'lists', 'asks', 'turned', 'guard')


@unittest.skipUnless(sys.platform == 'darwin', 'the recorder is a dyld library')
class Library(unittest.TestCase):
    """The pool over the binary: `one` and `two` a group, `guard` marked, the rest alone."""

    @classmethod
    def setUpClass(cls):
        built = tempfile.TemporaryDirectory()
        cls.addClassCleanup(built.cleanup)
        cls.built = Path(os.path.realpath(built.name))
        (cls.built / 'fake.c').write_text(BINARY)
        subprocess.run(['/usr/bin/cc', '-O1', '-o', cls.built / 'fake', cls.built / 'fake.c'], check=True)

    def setUp(self):
        room = tempfile.TemporaryDirectory()
        self.addCleanup(room.cleanup)
        self.room = Path(os.path.realpath(room.name))
        self.install, self.gates = self.room / 'install', 0
        self.install.mkdir()
        for name in (*NAMES, 'other'):
            (self.install / name).write_text(f'yes, {name}\n')
        lists = self.room / 'lists'
        lists.mkdir()
        (lists / 'lib-rondata.tsv').write_text('install\t**\nenv\t*\nhost\t**\ntemp\t**\nabove\t*\n')
        (lists / 'always.tsv').write_text('lib-rondata\tguard\ta guard\n')
        profile = self.room / 'profile.json'
        profile.write_text(json.dumps({'tree': 'fixture', 'tests': {}}))
        self.binary = self.room / 'rondata'
        self.binary.write_bytes((self.built / 'fake').read_bytes())
        self.binary.chmod(0o755)
        for what in (patch.object(reads, 'LISTS', lists), patch.object(runner, 'PROFILE', profile),
                     patch.object(runner, 'ONE', runner.re.compile(r'^test result: ok\. 1 passed; 0 failed;', runner.re.M))):
            what.start()
            self.addCleanup(what.stop)
        self.store = kept.Store(self.room / 'kept')

    def gate(self, names=NAMES, whole=False, **says):
        """`(exit, what it printed, the tests that ran)` of one gate's library."""
        self.gates += 1
        out = self.room / f'gate-{self.gates}/rondata'
        bare = {name: value for name, value in os.environ.items() if not name.startswith(reads.ENV_PREFIXES)}
        environ = {**bare, 'RON_INSTALL': str(self.install), 'RON_WALK_STRIDE': '16 on x', **(WHOLE if whole else {}), **says}
        said, keeper = io.StringIO(), kept.Keeper(store=self.store, whole=whole)
        with patch.dict(os.environ, environ, clear=True), contextlib.redirect_stdout(said), \
                patch.object(runner, 'discover', side_effect=[list(names), []]):
            code = runner.isolated(self.binary, out, self.room / 'budget', 4, groups={'game:one': ['one', 'two', 'three']},
                                   peaks={}, keeper=keeper)
            if code in (0, reads.TESTS_FAILED):
                code = runner.keeping(keeper, code)
        self.keeper = keeper
        self.rows = {path.name: path.read_text() for path in (out / 'windows').glob('*.row')}
        ran = sorted(name for log in (out / 'tests').glob('*.log') for name in reads.told_of(log).tests)
        return code, said.getvalue(), ran

    def test_a_unit_whose_record_replays_would_be_kept_and_runs(self):
        """Red before the keeper: the gate printed no such line."""
        code, said, _ = self.gate()
        self.assertEqual(code, 0, said)
        self.assertRegex(said, r'would keep 0 of 5 units, 0 of \d+ CPU-seconds; the keeping is off, and all ran; not: 5 no green record')
        self.assertIn('Kept: 4 units left a green record (0 more of this binary stand)', said)
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, sorted(NAMES)), said)
        self.assertIn('would keep 4 of 5 units', said)
        self.assertIn('not: 1 no green record', said)
        self.assertIn('Kept: 4 units held to their records, and none is another', said)

    def test_a_unit_is_kept_by_no_other_binary_words_or_variables(self):
        self.gate()
        code, said, _ = self.gate((*NAMES, 'three'))
        self.assertIn('would keep 3 of 5 units', said)  # A test added to a group is another unit.
        self.assertIn('Kept: 4 units left a green record (1 more of this binary stand)', said)
        for says, why in (({'RON_WALK_STRIDE': '8 on x'}, 'RON_WALK_STRIDE'), ({'RON_NEW': '1'}, 'RON_NEW'),
                          ({'PATH': os.environ['PATH'] + ':/nowhere'}, 'PATH')):
            _, said, _ = self.gate(**says)
            self.assertIn(f'would keep 0 of 5 units', said)
            self.assertIn(f'4 {why}', said)
            self.gate()  # The store as it was.
        with self.binary.open('ab') as sink:
            sink.write(b'another')
        _, said, _ = self.gate()
        self.assertIn('4 another binary', said)
        self.assertIn('(0 more of this binary stand)', said)
        self.assertEqual(len(self.store.read()), 4)

    def test_a_row_the_host_answers_otherwise_is_a_unit_not_kept(self):
        self.gate()
        (self.install / 'two').write_text('yes, another\n')
        _, said, _ = self.gate()
        self.assertIn('would keep 3 of 5 units', said)
        self.assertIn('the first such rows: file install two (1)', said)
        (self.install / 'none').write_text('')
        code, said, _ = self.gate()
        self.assertEqual(code, reads.TESTS_FAILED)
        self.assertIn('would keep 2 of 5 units', said)
        self.assertRegex(said, r'absent install none \(1\)')
        self.assertRegex(said, r'list install \. \(1\)')

    def test_a_red_unit_s_last_green_record_is_the_one_that_stands(self):
        self.gate()
        before = self.store.read()[kept.unit(('asks',))]
        (self.install / 'none').write_text('')
        self.gate()
        self.assertEqual(self.store.read()[kept.unit(('asks',))].rows, before.rows)
        (self.install / 'none').unlink()
        self.assertIn('would keep 3 of 5 units', self.gate()[1])  # The listing's, made with the file there, is not.

    def test_a_group_that_ended_badly_after_its_last_ok_leaves_no_green_record(self):
        """Each of its tests said `ok`, and what came after is the process's own word (item 5785)."""
        for ends in (101, 125, 137, -11):
            with self.subTest(ends):
                (self.install / 'two').write_text(f'e{ends}\n')
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (0, sorted(NAMES)), said)  # What the gate says of its tests stands.
                rows, = [rows for rows, _ in self.keeper.fresh.values() if ('verdict', 'test', 'two', 'ok') in rows]
                self.assertIn(('unkept', 'run', 'failed', '1'), rows)
                came_to, = [value for kind, _, name, value in rows if (kind, name) == ('verdict', 'exit')]
                self.assertNotEqual(came_to, '0')
                self.assertIn('Kept: 3 units left a green record', said)
                self.assertNotIn(kept.unit(('one', 'two')), self.store.read())

    def test_a_row_that_cannot_be_asked_is_a_unit_not_kept(self):
        host = kept.Host({'HOME': str(self.room), 'RON_INSTALL': str(self.install), 'TMPDIR': str(self.room / 'temp')})
        good = reads.digest(self.install / 'one')
        self.assertEqual(host.now(('file', 'install', 'one', good)), good)
        self.assertEqual(host.now(('absent', 'temp', 'nobody-s', 'absent')), 'absent')
        for row in (('file', 'install', 'one', '-'), ('stat', 'install', 'one', 'moved'), ('link', 'install', 'one', 'x'),
                    ('file', 'nowhere', 'one', good), ('refused', 'refused', 'install/one', 'refused')):
            self.assertIsNone(host.now(row), row)
        # A place with two roots answers as the row does at both, or not at all.
        (self.room / 'temp').mkdir()
        (self.room / 'temp/here').write_text('x')
        self.assertIsNone(host.now(('stat', 'temp', 'here', 'there')))

    def test_a_whole_gate_holds_every_record_and_leaves_them_standing(self):
        """Its verifiers and its walk's stride are set aside there, and there alone."""
        self.gate()
        before = self.store.read()
        code, said, ran = self.gate(whole=True, PATH=os.environ['PATH'] + ':/nowhere')
        self.assertEqual((code, ran), (0, sorted(NAMES)), said)
        self.assertIn('Kept: 4 units held to their records, what a whole gate says otherwise set aside, and none is another', said)
        self.assertIn('Kept: no unit left a record to keep, for the verifiers are on', said)
        self.assertEqual(self.store.read(), before)
        self.assertIn('would keep 4 of 5 units', self.gate()[1])

    def test_a_verdict_that_turned_on_what_nobody_records_is_red(self):
        """The standing check, on an input the recorder truly leaves out: a directory's mode."""
        self.gate()
        self.install.chmod(0o757)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('turned: its record says ok and it is FAILED', said)
        self.assertEqual(self.store.read(), {})
        self.assertTrue((self.room / 'kept-drift/records.jsonl.gz').is_file())
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)  # The test's own red, and no record to hold it to.

    def test_a_read_that_turned_on_what_nobody_records_is_red_though_the_verdict_stands(self):
        self.gate()
        self.install.chmod(0o775)
        code, said, _ = self.gate()
        self.assertEqual(code, 0, said)  # Said at any gate, and red at a whole one.
        self.assertIn('turned: read file install other sha256:', said)
        self.install.chmod(0o755)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('turned: did not read file install other sha256:', said)

    def test_a_record_with_an_input_left_out_on_purpose_is_red(self):
        whole = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: value for key, value in whole(took).items() if key[2] != 'one'}):
            self.gate()
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('one: read file install one sha256:', said)

    def test_a_whole_gate_that_holds_none_where_records_stand_is_red(self):
        self.gate()
        code, said, _ = self.gate(whole=True, LANG='another')
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('records of this binary stand for 4 units and none was held to one', said)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('Kept: 0 units held', said)

    def test_a_record_of_another_recorder_is_a_miss_and_no_red(self):
        """A changed `recorder.c` says other values (item 5785): none of the old is held to, or missed."""
        self.gate()
        source = self.room / 'recorder.c'
        source.write_bytes(reads.RECORDER.read_bytes() + b'// another\n')
        with patch.object(reads, 'RECORDER', source):
            self.addCleanup(lambda built=reads.recorder(): built.unlink())
            code, said, _ = self.gate(whole=True)
            self.assertEqual(code, 0, said)
            self.assertIn('would hold to their records 0 of 5 units', said)
            self.assertIn('4 another recorder', said)
            self.assertEqual(len(self.store.read()), 4)
            self.gate()
            self.assertIn('would keep 4 of 5 units', self.gate()[1])

    def test_a_link_s_old_words_are_a_miss(self):
        """A record of before item 5785 says `link`, and `directory` of a link to one."""
        (self.install / 'ln').symlink_to('one')
        (self.install / 'dl').symlink_to('.')
        host = kept.Host({'HOME': str(self.room), 'RON_INSTALL': str(self.install), 'TMPDIR': str(self.room / 'temp')})
        for name, old, now in (('ln', 'link', 'link:one'), ('dl', 'directory', 'directory@'), ('dl', 'there', 'there@')):
            self.assertEqual(host.now(('stat', 'install', name, old)), now)
            self.assertEqual(host.now(('stat', 'install', name, now)), now)

    def test_the_keeping_when_a_pass_turns_it_on(self):
        self.gate()
        rows = self.rows
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, ['guard']), said)
            self.assertEqual(self.rows, rows)  # What a unit left for the run's readers is there.
            self.assertIn('test result: ok. 6 passed; 0 failed;', said)
            self.assertIn('Kept: 4 of 5 units were not run', said)
            self.assertEqual(len(self.store.read()), 4)
            self.assertEqual(self.gate()[2], ['guard'])
            (self.install / 'one').write_text('n')
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (reads.TESTS_FAILED, ['guard', 'one', 'two']), said)
            self.assertEqual(self.gate(whole=True)[2], sorted(NAMES))

    def test_the_keeping_is_off_and_nothing_outside_the_file_says_it(self):
        self.assertIs(kept.KEEPING, False)
        source = Path(kept.__file__).read_text()
        self.assertEqual(source.count('\nKEEPING = '), 1)
        self.assertNotIn('environ.get(\'RON_KEEP', source)

    def test_a_store_that_cannot_be_read_keeps_nothing(self):
        self.gate()
        whole = self.store.records.read_bytes()
        self.store.records.write_bytes(whole[:len(whole) // 2])
        with contextlib.redirect_stderr(io.StringIO()):
            code, said, _ = self.gate()
        self.assertEqual(code, 0, said)
        self.assertIn('would keep 0 of 5 units', said)


if __name__ == '__main__':
    unittest.main()
