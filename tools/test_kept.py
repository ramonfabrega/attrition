"""Tests of tools/kept.py: real processes under the recorder, through the library's own pool."""
import collections
import contextlib
import functools
import io
import json
import os
from pathlib import Path
import shutil
import signal
import subprocess
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gates  # noqa: E402
import isolated_tests as runner  # noqa: E402
import kept  # noqa: E402
import pool_replay  # noqa: E402
import reads  # noqa: E402
import release_gate  # noqa: E402

# A test binary in little. A test reads its own file of the install and is red where that
# begins with `n`; `lists` lists the directory, `asks` looks for a file that is not there
# and `turned` one that is red, or reads another file, by its directory's mode, which no
# row of a record holds (item 5781a; a file's own is in its stamp since 5785). Each leaves a row in the run's own directory. A file
# that begins with `e` and a number has the process end on it, once every verdict is said:
# an exit, or a signal where it is negative. Under `READS`, `guard` and `reader` each read the
# row `one` left in the run's own directory, as `coverage`'s reader does its widenings'. Under
# `LITTER`, `asks` leaves a file of one name in the temporary directory and is red where it
# stands; `drawn`, the name is another in each process, as Python's `tempfile` draws one. Under `SAME`, `lists` and `turned` each put the one row of a window they share in
# place whole (`coverage_rows::flush`), and `guard` is red where it is not one row. Under
# `SWEEPS` it reads an answer of the emulator's cache, as a sweep does, and asks after it once
# more under the verifier, or `asked` at every gate; `once`, it asks after a file of `uv`'s that its verifier does not.
# A file that begins with `r` names another of the install, which its test reads then; with `l`, a directory there, and with
# `t` a file of the temporary directory, which its test reads where it stands (`l`: the file `deep` in it).
# Under `WALKER`, `lists` and `turned` read a walk's rows: each asks after the walker by its name, reads it,
# and says its stride in a file of its own, but where its file of the install begins with `q`.
BINARY = r"""
#include <crt_externs.h>
#include <dirent.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>
static int ends;
static char other[64];
static int first(const char *path) {
    FILE *file = fopen(path, "r");
    int c = file ? fgetc(file) : 'y';
    if (c == 'e') fscanf(file, "%d", &ends);
    if (c == 'r' || c == 'l' || c == 't') fscanf(file, " %63s", other);
    if (file) fclose(file);
    return c;
}
int main(int argc, char **argv) {
    char path[4096];
    const char *install = getenv("RON_INSTALL"), *rows = getenv("RON_WINDOW_ROWS");
    int passed = 0, failed = 0;
    getenv("RON_WALK_STRIDE");
    // `turned` alone asks for no verifier (item 5791): its red is no verifier's.
    int bare = argc > 2 && !strcmp(argv[2], "turned");
    // The emulator run again on a hit, as a sweep's verifier does: its `uv` looks here.
    if (!bare && getenv("RON_VERIFY_EMU")) { snprintf(path, sizeof path, "%s/.cache/uv/emulated", getenv("HOME")); access(path, F_OK); }
    if (getenv("SWEEPS")) {
        snprintf(path, sizeof path, "%s/Library/Caches/attrition/emu-cache/one.rows.gz", getenv("HOME"));
        first(path);
        if (getenv("RON_VERIFY_EMU") || !strcmp(getenv("SWEEPS"), "asked")) access(path, F_OK);
        snprintf(path, sizeof path, "%s/.cache/uv/once", getenv("HOME"));
        if (!strcmp(getenv("SWEEPS"), "once") && !getenv("RON_VERIFY_EMU")) access(path, F_OK);
    }
    if (bare) ;
    else if (!getenv("RON_VERIFY_ORACLE")) getenv("RON_VERIFY_PREFIX_REUSE");
    else { getenv("RON_DISABLE_FAST_COMPARE_NOTES"); getenv("RON_VERIFY_COMPARE_NOTES"); }
    // A binary beside the library is asked for its tests, and told what it leaves out.
    char *all[] = {argv[0], "one", "two", "lists", "asks", "turned", "guard"}, *left[8];
    int out = 0, named = 0, listed = argc > 1 && !strcmp(argv[1], "--list");
    for (int i = 1; i < argc; i++) {
        if (!strcmp(argv[i], "--skip")) left[out++] = argv[++i];
        else named += strncmp(argv[i], "--", 2) != 0;
    }
    if (listed) for (int i = 1; i < 7 && argc == 3; i++) printf("%s: test\n", all[i]);
    if (listed) return 0;
    if (!named) { argv = all; argc = 7; }
    int asked = argc;
    for (int i = 1; i < asked; i++) {
        const char *name = argv[i];
        int skipped = !strncmp(name, "--", 2);
        for (int n = 0; n < out; n++) skipped |= !named && !strcmp(name, left[n]);
        if (skipped) continue;
        snprintf(path, sizeof path, "%s/%s", install, name);
        int said_of = first(path), red = said_of == 'n';
        struct stat of;
        if (said_of == 'r' || said_of == 'l' || said_of == 't') {
            snprintf(path, sizeof path, "%s/%s", said_of == 't' ? getenv("TMPDIR") : install, other);
            if (said_of == 'r' || !stat(path, &of)) { if (said_of == 'l') strcat(path, "/deep"); first(path); }
        }
        if (!strcmp(name, "turned") && !stat(install, &of)) {
            if (of.st_mode & S_IWOTH) red = 1;
            snprintf(path, sizeof path, "%s/other", install);
            if (of.st_mode & S_IWGRP) first(path);
            // What a dense walk alone shows (item 5794), and what is read to say it.
            if (!(of.st_mode & S_IXGRP) && getenv("RON_WALK_STRIDE") && !strcmp(getenv("RON_WALK_STRIDE"), "1")) { red = 1; first(path); }
        }
        // What the verifier's own run finds: red by the install's mode again, and at a whole gate alone.
        // By another bit of it, red at every gate: an input no row holds, in a process that asks for a verifier.
        if (!strcmp(name, "asks") && !stat(install, &of)) {
            if (!(of.st_mode & S_IXOTH) && getenv("RON_VERIFY_ORACLE")) red = 1;
            if (!(of.st_mode & S_IROTH)) red = 1;
        }
        if (!strcmp(name, "asks") && !*_NSGetEnviron()) return 9;  // As a test that starts a child does.
        if (!strcmp(name, "lists")) {  // And reads the file `late`, or the file `deep` of a directory of that name, where it is there.
            DIR *all = opendir(install);
            for (struct dirent *entry; (entry = readdir(all));)
                if (!strcmp(entry->d_name, "late")) {
                    snprintf(path, sizeof path, "%s/late", install);
                    if (!stat(path, &of) && S_ISDIR(of.st_mode)) strcat(path, "/deep");
                    first(path);
                }
            closedir(all);
        }
        if (!strcmp(name, "asks")) { snprintf(path, sizeof path, "%s/none", install); red |= !access(path, F_OK); }
        if (getenv("READS") && (!strcmp(name, "guard") || !strcmp(name, "reader"))) {
            snprintf(path, sizeof path, "%s/one.row", rows);
            first(path);
        }
        if (getenv("LITTER") && !strcmp(name, "asks")) {
            int drawn = snprintf(path, sizeof path, "%s/attrition-fixed", getenv("TMPDIR"));
            if (!strcmp(getenv("LITTER"), "drawn"))
                for (int pid = getpid(); pid; pid /= 10) path[--drawn] = 'a' + pid % 10;
            FILE *litter = fopen(path, "r");
            if (litter) red = 1;
            else litter = fopen(path, "w");
            fclose(litter);
        }
        if (getenv("SAME") && rows) {
            const char *whole = "window w\nwhole 1\n";
            char said[64] = "";
            snprintf(path, sizeof path, "%s/same.row", rows);
            if (!strcmp(name, "lists") || !strcmp(name, "turned")) {
                char half[4096];
                snprintf(half, sizeof half, "%s/half.%d", rows, getpid());
                FILE *file = fopen(half, "w");
                fputs(whole, file);
                if (said_of == 'm') fputs("and more\n", file);
                fclose(file);
                rename(half, path);
            }
            FILE *file = strcmp(name, "guard") ? NULL : fopen(path, "r");
            if (file) { fread(said, 1, sizeof said - 1, file); fclose(file); red |= strcmp(said, whole) != 0; }
        }
        const char *walker = getenv("WALKER");
        if (walker && (!strcmp(name, "lists") || !strcmp(name, "turned"))) {
            red |= stat(walker, &of) != 0 || first(walker) == 'n';
            snprintf(path, sizeof path, "%s/%d.said", getenv("RON_WALK_SAID"), getpid());
            FILE *said = said_of == 'q' ? NULL : fopen(path, "a");
            if (said) { fprintf(said, "WALK STRIDE %s\n", getenv("RON_WALK_STRIDE")); fclose(said); }
        }
        if (rows) snprintf(path, sizeof path, "%s/%s.row", rows, name);
        else snprintf(path, sizeof path, "%s/%d-%s.row", getenv("RON_FIXTURE_AUDIT_DIR"), getpid(), name);
        FILE *row = fopen(path, "a");
        fprintf(row, "%s\n", name);
        fclose(row);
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
MARKS = 'lib-rondata\tguard\ta guard\n'


def named_in(store):
    """The tests a store's `red` names, a line each."""
    return [line.rpartition('\t')[2] for line in store.reds.read_text().splitlines() if line] if store.reds.exists() else []


def column(room, said, whole):
    """The cell `held/kept` that `gates.py` reads off a gate's log which holds what the library's step `said`."""
    log = room / 'gate-read.log'
    scope = 'whole: every test and every held-out game' if whole else 'scoped to dab91773: 12 timed tests left to the next whole gate'
    log.write_text(f'Gate pid: 1\nBooking gate {scope}\n{said}Gate steps: 6 of 6 ran (offline, clippy, fmt, survey, release, guard)\n')
    row, = gates.rows([log])
    summary = release_gate.summarize_tests(log, release_completed=True)
    log.write_text(''.join(line for line in log.read_text().splitlines(True) if not line.startswith('Kept')))
    assert summary == release_gate.summarize_tests(log, release_completed=True), said  # No line of the keeper's is a test's to the gate's own reader.
    return gates.held_of_kept(row)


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
        for name in (*NAMES, 'other', 'reader'):
            (self.install / name).write_text(f'yes, {name}\n')
        lists = self.room / 'lists'
        lists.mkdir()
        (lists / 'lib-rondata.tsv').write_text('install\t**\nenv\t*\nenviron\t.\nhost\t**\ntemp\t**\nabove\t*\nhome\t**\n')
        (lists / 'always.tsv').write_text(MARKS)
        profile = self.room / 'profile.json'
        profile.write_text(json.dumps({'tree': 'fixture', 'tests': {}}))
        self.binary = self.room / 'rondata'
        self.binary.write_bytes((self.built / 'fake').read_bytes())
        self.binary.chmod(0o755)
        for what in (patch.object(kept, 'KEEPING', False),  # Each test says the word it is about, whatever the file's is.
                     patch.object(reads, 'LISTS', lists), patch.object(runner, 'PROFILE', profile),
                     patch.object(runner, 'ONE', runner.re.compile(r'^test result: ok\. 1 passed; 0 failed;', runner.re.M))):
            what.start()
            self.addCleanup(what.stop)
        self.store = kept.Store(self.room / 'kept')

    def gate(self, names=NAMES, whole=False, booking=True, skips=(), **says):
        """`(exit, what it printed, the tests that ran)` of one gate's library."""
        self.gates += 1
        self.report = self.room / f'gate-{self.gates}'
        out = self.report / 'isolated/rondata'
        out.parent.mkdir(parents=True)
        bare = {name: value for name, value in os.environ.items() if not name.startswith(reads.ENV_PREFIXES)}
        environ = {**bare, 'RON_INSTALL': str(self.install), 'RON_WALK_STRIDE': '16 on x', **(WHOLE if whole else {}), **says}
        said, keeper, stop = io.StringIO(), kept.Keeper(store=self.store, whole=whole, booking=booking), threading.Event()
        with patch.dict(os.environ, environ, clear=True), contextlib.redirect_stdout(said), \
                patch.object(runner, 'discover', side_effect=[list(names), []]):
            code = runner.isolated(self.binary, out, self.room / 'budget', 4, groups={'game:one': ['one', 'two', 'three']},
                                   peaks={}, keeper=keeper, skips=skips, stop=stop)
            if code in (0, reads.TESTS_FAILED):
                code = runner.keeping(keeper, code, stop)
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
        for says, why in (({'RON_WALK_STRIDE': '8 on x'}, '4 RON_WALK_STRIDE'),
                          ({'RON_NEW': '1'}, '3 RON_NEW, 1 the names of the variables')):
            _, said, _ = self.gate(**says)
            self.assertIn(f'would keep 0 of 5 units', said)
            self.assertIn(why, said)
            self.gate()  # The store as it was.
        with self.binary.open('ab') as sink:
            sink.write(b'another')
        _, said, _ = self.gate()
        self.assertIn('4 another binary', said)
        self.assertIn('(0 more of this binary stand)', said)
        self.assertEqual(len(self.store.read()), 4)

    def test_a_gate_from_another_shell_keeps_what_the_first_left(self):
        """The gate writes the tests' `PATH` (item 5781b): each driver's own was a row of every record."""
        self.gate()
        code, said, _ = self.gate(PATH='/nowhere:' + ':'.join(reversed(os.environ['PATH'].split(':'))))
        self.assertEqual(code, 0, said)
        self.assertIn('would keep 4 of 5 units', said)
        paths = {row[3] for one in self.store.read().values() for row in one.rows if row[:3] == ('env', 'env', 'PATH')}
        self.assertEqual(paths, {reads.hashed(runner.child_environment()['PATH'])})

    def test_two_shells_give_one_set_of_rows(self):
        """The trial's T3: a session's shell has no `LANG` and a terminal has one, and neither kept the other's."""
        mine = ('LANG', 'TERM', 'LC_CTYPE', 'LC_ALL', '__CF_USER_TEXT_ENCODING', 'RUST_BACKTRACE', 'RUST_MIN_STACK', 'CI',
                'NO_COLOR', 'https_proxy', 'PYTHONPATH', 'UV_CACHE_DIR', 'VIRTUAL_ENV', 'XDG_CACHE_HOME', 'LLVM_OBJDUMP')
        with patch.dict(os.environ):
            for name in mine:
                os.environ.pop(name, None)
            self.gate()
            before = self.store.read()
            code, said, _ = self.gate(**{**dict.fromkeys(mine, 'x'), 'LANG': 'en_US.UTF-8', 'TERM': 'xterm-256color', 'LC_CTYPE': 'C.UTF-8'})
        self.assertEqual(code, 0, said)
        self.assertIn('would keep 4 of 5 units', said)
        for name, one in self.store.read().items():
            env = [{row for row in of.rows if row[0] in ('env', 'environ')} for of in (before[name], one)]
            self.assertEqual(*env)
            if one.tests == ('asks',):
                self.assertIn('environ', {row[0] for row in env[0]})

    def test_a_verdict_is_kept_at_a_booking_gate_alone(self):
        """Reader a's A11: a lane's second gate printed its own word's tests `ok`, not run."""
        self.gate()
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate(booking=False)
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            self.assertIn('the keeping is on at a booking gate alone, and all ran', said)
            self.assertEqual(self.gate()[2], ['guard'])

    def test_a_unit_of_no_whole_gate_is_neither_kept_nor_filed(self):
        """Reader a's A6: a scoped gate leaves a test out of a group, and no whole gate holds what is left of it."""
        with patch.object(kept, 'KEEPING', True):
            for _ in range(2):
                code, said, ran = self.gate(skips=('two',))
                self.assertEqual(code, 0, said)
                self.assertIn('one', ran)
            self.assertEqual(ran, ['guard', 'one'])
            self.assertIn('1 a unit of no whole gate', said)
            self.assertEqual({one.tests for one in self.store.read().values()}, {('lists',), ('asks',), ('turned',)})
            self.assertEqual(self.gate(skips=('asks',))[2], ['guard', 'one', 'two'])
            self.assertEqual(self.gate()[2], ['guard'])  # What a scoped gate leaves out whole stands on.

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

    def test_a_red_unit_has_no_record(self):
        """What stood for it goes, though the row that turned it goes back (item 5786, reader a's A2)."""
        self.gate()
        (self.install / 'none').write_text('')
        self.assertEqual(self.gate()[0], reads.TESTS_FAILED)
        self.assertNotIn(kept.unit(('asks',)), self.store.read())
        self.assertIn(kept.unit(('one', 'two')), self.store.read())
        (self.install / 'none').unlink()
        self.assertIn('would keep 2 of 5 units', self.gate()[1])  # Nor the listing's, made with the file there.
        self.assertIn(kept.unit(('asks',)), self.store.read())

    def test_a_red_that_no_row_tells_is_asked_again_from_the_variables_of_the_green(self):
        """Reader a's D3b: green, red from another shell, and the first shell again with nothing mended."""
        self.gate()
        self.install.chmod(0o757)
        code, said, _ = self.gate(RON_NEW='1')
        self.assertEqual(code, reads.TESTS_FAILED, said)
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
        self.assertEqual(code, reads.TESTS_FAILED, said)
        self.assertIn('turned', ran)

    def test_a_red_under_the_verifiers_drops_the_record_too(self):
        """Reader a's D3a: such a gate files nothing, and the older green stood."""
        self.gate()
        self.install.chmod(0o757)
        code, said, _ = self.gate(**VERIFIERS)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
        self.assertEqual((code, 'turned' in ran), (reads.TESTS_FAILED, True), said)

    def test_a_red_seen_at_a_gate_that_ends_on_another_exit_drops_the_record(self):
        """An exit no test gives judges no reads and files no record: the red beside it was seen."""
        self.gate()
        self.install.chmod(0o757)
        (self.install / 'asks').write_text('e137\n')
        code, said, _ = self.gate()
        self.assertEqual(code, 137, said)
        (self.install / 'asks').write_text('yes, asks\n')
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
        self.assertEqual((code, 'turned' in ran), (reads.TESTS_FAILED, True), said)

    def test_a_disagreement_at_a_gate_that_is_not_whole_drops_that_unit_s(self):
        self.gate()
        self.install.chmod(0o775)
        code, said, _ = self.gate()
        self.assertEqual(code, 0, said)
        self.assertIn('Kept red: turned: read file install other sha256:', said)
        self.assertNotIn(kept.unit(('turned',)), self.store.read())
        self.assertEqual(len(self.store.read()), 3)

    def test_a_test_newly_marked_or_a_list_made_shorter_reaches_a_kept_unit(self):
        """Reader a's D4 and D5: the tools and the lists head the store, and others are an empty one."""
        self.gate()
        with patch.object(kept, 'KEEPING', True):
            (reads.LISTS / 'always.tsv').write_text(MARKS + 'lib-rondata\tturned\tnow marked\n')
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            self.assertIn('not: 5 the tools or the lists are others', said)
            self.assertEqual(self.gate()[2], ['guard', 'turned'])
            (reads.LISTS / 'lib-rondata.tsv').write_text('install\tguard\nenv\t*\nhost\t**\ntemp\t**\nabove\t*\nhome\t**\n')
            code, said, _ = self.gate()
            self.assertEqual(code, reads.RED, said)

    def test_a_rule_of_the_judge_reaches_a_kept_unit(self):
        """Reader a's D7, the tools' sources being the store's head."""
        self.assertEqual({path.name for path in kept.TOOLS}, {'kept.py', 'reads.py', 'isolated_tests.py', 'test_runtime.py'})
        tool = self.room / 'reads.py'
        tool.write_text('one rule\n')
        with patch.object(kept, 'TOOLS', (tool,)), patch.object(kept, 'KEEPING', True):
            self.gate()
            self.assertEqual(self.gate()[2], ['guard'])
            tool.write_text('two rules\n')
            code, said, ran = self.gate(whole=True)  # And no red: none of these could have been held to.
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            self.assertEqual(self.gate()[2], sorted(NAMES))

    def test_while_a_store_stands_set_aside_nothing_is_kept_and_a_whole_gate_is_red(self):
        """Reader a's F1: exit 105 went by itself at the same gate run again, with nothing mended."""
        self.gate()
        self.install.chmod(0o775)
        self.assertEqual(self.gate(whole=True)[0], kept.DRIFT)
        for _ in range(2):
            code, said, _ = self.gate(whole=True)
            self.assertEqual(code, kept.DRIFT, said)
            self.assertIn('turned: read file install other sha256:', said)  # The unit and its row.
            self.assertIn(str(self.room / 'kept-drift'), said)
        with patch.object(kept, 'KEEPING', True):
            for _ in range(2):
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (0, sorted(NAMES)), said)
                self.assertIn('a store stands set aside', said)
            self.assertEqual(self.store.read(), {})
            shutil.rmtree(self.room / 'kept-drift')  # By the hand that mended the recorder.
            self.gate()
            self.assertEqual(self.gate()[2], ['guard'])
        self.assertEqual(self.gate(whole=True)[0], 0)

    def test_a_reader_of_what_a_kept_unit_left_is_not_red(self):
        """Reader a's D1: `restore` told nobody, and the row was one that no process of the run made."""
        with patch.object(runner, 'LAST', ('guard',)):
            code, said, _ = self.gate(READS='1')
            self.assertEqual(code, 0, said)
            with patch.object(kept, 'KEEPING', True):
                code, said, ran = self.gate(READS='1')
                self.assertEqual((code, ran), (0, ['guard']), said)
                windows = self.room / f'gate-{self.gates + 1}/isolated/rondata/windows'
                make = Path.mkdir

                def stale(path, *args, **kwargs):  # A row nobody of the run left, there before it.
                    make(path, *args, **kwargs)
                    if path == windows:
                        (windows / 'one.row').write_text('of another run')
                (self.install / 'one').write_text('yes, and moved')
                with patch.object(Path, 'mkdir', stale), patch.object(kept.Keeper, 'restore', lambda *_: set()):
                    (self.install / 'two').write_text('yes, and moved')
                    code, said, _ = self.gate(('two', 'guard'), READS='1')
                self.assertEqual(code, reads.RED, said)
                self.assertIn('one.row, which no process of the run made', said)

    def test_a_gate_whose_every_unit_is_kept_is_green(self):
        """Reader a's D2: it was 125, no process having left a record."""
        (reads.LISTS / 'always.tsv').write_text('')
        self.gate()
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, []), said)
        self.assertIn('test result: ok. 6 passed; 0 failed;', said)
        self.assertIn('Kept: 5 of 5 units were not run', said)
        self.assertEqual(len(self.store.read()), 5)
        self.assertEqual(pool_replay.processes(self.report), ([], 0.0))

    def test_the_last_unit_is_not_both_kept_and_run(self):
        """Reader a's D6: its test unmarked, the reader the others wait for was run again, 125."""
        with patch.object(runner, 'LAST', ('reader',)), patch.object(kept, 'KEEPING', True):
            self.gate(('reader', 'guard'))
            code, said, ran = self.gate(('reader', 'guard'))
        self.assertEqual((code, ran), (0, ['guard']), said)

    def test_a_kept_unit_is_counted_as_kept_and_not_as_run(self):
        """Reader a's D4 and F2: the suite's and the pool's lines, the library's record and the replay."""
        self.gate()
        with patch.object(kept, 'KEEPING', True):
            _, said, _ = self.gate()
        self.assertRegex(said, r'Suite: 1 processes for 1 tests: 0 groups hold 0, 1 ran alone; \d+ test CPU-seconds; '
                               r'4 processes and their 5 tests kept, not run')
        summary = json.loads((self.report / 'isolated/rondata/summary.json').read_text())
        self.assertEqual((summary['processes'], summary['kept']), (1, 4))
        with kept.gzip.open(self.report / 'isolated/reads/lib-rondata.tsv.gz', 'rt') as record:
            self.assertIn('unkept\trun\tkept\t4\n', record.readlines())
        self.assertEqual([one['name'] for one in pool_replay.processes(self.report)[0]], ['guard'])

    def test_a_lent_seat_of_the_gate_that_left_the_record_is_none_of_this_one_s(self):
        self.gate()
        stood = self.store.read
        lent = {name: one._replace(ran=[{**row, 'lent': 1, 'cpu_slots': 12} for row in one.ran]) for name, one in stood().items()}
        with patch.object(kept, 'KEEPING', True), patch.object(self.store, 'read', lambda: lent):
            self.gate()
        pool = json.loads((self.report / 'isolated/rondata/summary.json').read_text())['pool']
        self.assertEqual((pool['lent_processes'], pool['wide']), (0, []))

    def test_what_a_unit_left_that_cannot_be_read_is_none(self):
        """Reader a's E2: cut short it was an `EOFError` at every gate, until a hand removed the store."""
        self.gate()
        whole = self.store.left.read_bytes()
        self.store.left.write_bytes(whole[:len(whole) // 2])
        with patch.object(kept, 'KEEPING', True), contextlib.redirect_stderr(io.StringIO()):
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            self.assertIn('4 nothing says what it left', said)
            self.assertEqual(self.gate()[2], ['guard'])  # That gate filed it anew.

    def test_what_a_unit_left_is_its_own_binary_s_and_has_a_line(self):
        """Reader a's E1: two gates over one store left one's records beside the other's leavings."""
        self.gate()
        records, left = self.store.records.read_bytes(), self.store.left.read_bytes()
        binary = self.binary.read_bytes()
        self.binary.write_bytes(binary + b'another')
        self.gate()
        self.binary.write_bytes(binary)
        self.store.records.write_bytes(records)
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            lines = kept.gzip.decompress(left).splitlines(keepends=True)
            self.store.records.write_bytes(records)
            self.store.left.write_bytes(kept.gzip.compress(b''.join(line for line in lines if kept.unit(('asks',)).encode() not in line)))
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, ['asks', 'guard']), said)

    def walked(self):
        """A walker of this tree, and `gate(...)`'s own answer with what the readers' count came to."""
        real, tree = reads.recorder(), self.room / 'tree'
        walker = tree / 'target/release/walk'
        walker.parent.mkdir(parents=True)
        walker.write_text('a walker\n')
        with (reads.LISTS / 'lib-rondata.tsv').open('a') as sink:
            sink.write('target\t**\n')
        for what in (patch.object(reads, 'ROOT', tree), patch.object(reads, 'recorder', lambda directory=None: real),
                     patch.object(kept, 'KEEPING', True)):
            what.start()
            self.addCleanup(what.stop)

        def gate():
            said_to = self.room / f'said-{self.gates}'
            said_to.mkdir()
            code, said, ran = self.gate(WALKER=str(walker), RON_WALK_SAID=str(said_to))
            self.assertEqual(code, 0, said)
            return ran, runner.walks.readers_said(said_to, '16 on x', 2), said
        return walker, gate

    @staticmethod
    def laid_anew(walker):
        """As Cargo lays it at every call: a copy with the same bytes, time and mode, and another inode."""
        copy, before = walker.with_name('copy'), walker.stat()
        shutil.copy2(walker, copy)
        os.replace(copy, walker)
        after = walker.stat()
        assert before.st_ino != after.st_ino and before.st_mtime_ns == after.st_mtime_ns

    def test_a_second_gate_s_walk_readers_are_kept(self):
        """Item 5792 (parked 5786a): 141 of the 181 units a second gate ran again did so for the walker's inode."""
        walker, gate = self.walked()
        ran, count, _ = gate()
        self.assertEqual((ran, count), (sorted(NAMES), (0, 'Walk: 2 test processes read rows, each at `16 on x`')))
        self.assertEqual({row[:3] for one in self.store.read().values() for row in one.rows if row[3].startswith('laid:')},
                         {('stat', 'target', 'release/walk')})
        for _ in range(2):  # And what a kept unit put back is no record of its own.
            self.laid_anew(walker)
            ran, count, said = gate()
            self.assertEqual((ran, count), (['guard'], (0, 'Walk: 2 test processes read rows, each at `16 on x`, 2 of them kept '
                                                           'and what each said put back')), said)

    def test_a_reader_is_not_kept_over_another_walker(self):
        """Its bytes, where its size, time and inode are as they were; its time, which a reader holds to its sources'; its mode."""
        walker, gate = self.walked()
        gate()

        def bytes_():
            was = walker.stat()
            with walker.open('r+') as sink:
                sink.write('b walker\n')
            os.utime(walker, ns=(was.st_atime_ns, was.st_mtime_ns))
            self.assertEqual((was.st_ino, was.st_size, was.st_mtime_ns), (walker.stat().st_ino, walker.stat().st_size, walker.stat().st_mtime_ns))

        # The bytes last: `digest_once` holds a `file` row's by less than its change time, and one process stands for every gate here.
        for moved in (lambda: os.utime(walker, (1, 1)), lambda: walker.chmod(0o755), bytes_):
            moved()
            self.assertEqual(gate()[0], ['guard', 'lists', 'turned'])
            self.assertEqual(gate()[0], ['guard'])

    def test_a_reader_that_asked_no_walk_is_missed_beside_those_put_back(self):
        """The count is of files: what was put back stands for its own unit and for no other."""
        walker, gate = self.walked()
        gate()
        (self.install / 'turned').write_text('quiet\n')
        for ran in (['guard', 'turned'], ['guard']):  # It ran and said nothing; then it is kept, and still says nothing.
            self.laid_anew(walker)
            got, (code, line), said = gate()
            self.assertEqual((got, code), (ran, runner.walks.INFRASTRUCTURE), said)
            self.assertIn('1 test processes read rows and 2 hold a test that does', line)

    def test_two_units_of_one_pid_leave_two_files(self):
        """`walks.readers_said` counts files, and a pid comes again (reader a's A9)."""
        self.gate()
        of = {number: self.keeper.asked[number].tests for number in self.keeper.asked}
        audit, windows = self.room / 'audit', self.room / 'rows'
        audit.mkdir(), windows.mkdir()
        keeper = kept.Keeper(store=self.store)
        keeper.environ, keeper.asked = {'RON_WALK_SAID': str(audit), 'RON_WINDOW_ROWS': str(windows)}, self.keeper.asked
        units = [kept.unit(tests) for tests in of.values()][:2]
        keeper.kept = {number: None for number in list(of)[:2]}
        keeper.left = {one: {'RON_WALK_SAID': {'77.said': 'WALK STRIDE 8\n'}, 'RON_WINDOW_ROWS': {f'{one}.row': 'x'}} for one in units}
        told = keeper.restore()
        self.assertEqual({path.name for path in audit.iterdir()}, {f'{one}-77.said' for one in units})
        self.assertEqual({path.name for path in windows.iterdir()}, {f'{one}.row' for one in units})
        self.assertEqual(told, {str(path) for room in (audit, windows) for path in room.iterdir()})

    def test_a_library_led_to_another_keg_while_the_first_stands_is_a_miss_and_no_drift(self):
        """Reader b's B1 (pass 1256): `two`, red by the library its link came to lead to, read `ok` unrun; and with
        two kegs of the same bytes a whole gate was 105 with nothing wrong."""
        kegs, link = self.room / 'Cellar', self.room / 'opt'
        for keg in 'ab':
            (kegs / keg).mkdir(parents=True)
            (kegs / keg / 'l.c').write_text(f'int red_by_library(void) {{ return {int(keg == "b")}; }}')
            subprocess.run(['/usr/bin/cc', '-dynamiclib', '-o', kegs / keg / 'libx.dylib', kegs / keg / 'l.c'], check=True)
        link.symlink_to('Cellar/a')
        opens = f'((int (*)(void))dlsym(dlopen("{link}/libx.dylib", RTLD_NOW), "red_by_library"))()'
        source = BINARY.replace("red = said_of == 'n';", f"red = said_of == 'n' || (!strcmp(name, \"two\") && {opens});")
        self.assertNotEqual(source, BINARY)
        (self.room / 'opens.c').write_text('#include <dlfcn.h>\n' + source)
        subprocess.run(['/usr/bin/cc', '-w', '-o', self.binary, self.room / 'opens.c'], check=True)
        temp = self.room / 'temp'
        temp.mkdir()  # The kegs stand on the host, and not under the temporary directory.
        with patch.object(kept, 'KEEPING', True):
            self.assertEqual(self.gate(TMPDIR=str(temp))[0], 0)
            self.assertEqual(self.gate(TMPDIR=str(temp))[2], ['guard'])
            link.unlink(), link.symlink_to('Cellar/b')
            code, said, ran = self.gate(TMPDIR=str(temp))
            self.assertEqual((code, ran), (reads.TESTS_FAILED, ['guard', 'one', 'two']), said)
            (kegs / 'b/libx.dylib').write_bytes((kegs / 'a/libx.dylib').read_bytes())
            self.assertEqual(self.gate(TMPDIR=str(temp))[0], 0)
            link.unlink(), link.symlink_to('Cellar/a')
            code, said, _ = self.gate(whole=True, TMPDIR=str(temp))
            self.assertEqual(code, 0, said)
            self.assertIn('Kept: 3 units held to their records', said)

    def test_a_file_of_a_fixed_name_left_in_the_temporary_directory_is_a_miss(self):
        """Reader a's A1 (pass 1256): no row held the name, and the test, red the second time, read `ok` unrun."""
        temp = self.room / 'temp'
        temp.mkdir()
        with patch.object(kept, 'KEEPING', True):
            self.assertEqual(self.gate(LITTER='1', TMPDIR=str(temp))[0], 0)
            self.assertTrue((temp / 'attrition-fixed').exists())
            code, said, ran = self.gate(LITTER='1', TMPDIR=str(temp))
            self.assertEqual((code, ran), (reads.TESTS_FAILED, ['asks', 'guard']), said)
            self.assertIn('absent temp attrition-fixed (1)', said)

    def test_a_name_drawn_in_the_temporary_directory_is_a_row_and_no_other_record(self):
        """The other half: such a name is another in each run, and a whole gate was to be 105 for it."""
        temp = self.room / 'temp'
        temp.mkdir()
        with patch.object(kept, 'KEEPING', True):
            self.gate(LITTER='drawn', TMPDIR=str(temp))
            drawn, = temp.iterdir()
            rows = {row for one in self.store.read().values() for row in one.rows}
            self.assertIn(('absent', 'temp', drawn.name, 'absent'), rows)
            drawn.unlink()
            self.assertEqual(self.gate(LITTER='drawn', TMPDIR=str(temp))[2], ['guard'])
            code, said, ran = self.gate(whole=True, LITTER='drawn', TMPDIR=str(temp))
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)
            self.assertIn('Kept: 4 units held to their records', said)

    def test_two_threads_that_ask_one_keeper_each_leave_their_variables(self):
        """Reader a's A7 (pass 1256): the library's thread and the lane's, and the one that read first wrote over the other's."""
        first, second = threading.Event(), threading.Event()

        class Slow(collections.UserDict):
            def keys(self):
                first.set()
                second.wait(0.5)
                return super().keys()
        keeper = kept.Keeper(store=self.store)
        asks = threading.Thread(target=keeper.ask, args=({}, Slow(LIBRARY='1')))
        asks.start()
        first.wait()
        keeper.ask({}, {'LANE': '1'})
        second.set()
        asks.join()
        self.assertEqual(keeper.environ, {'LIBRARY': '1', 'LANE': '1'})

    def test_two_units_that_left_one_window_s_row_put_it_back_once(self):
        """Reader a's A2 (pass 1256): each laid the row on the end of the other's, and every gate was red with nothing wrong."""
        with patch.object(kept, 'KEEPING', True), patch.object(runner, 'LAST', ('guard',)):
            code, said, _ = self.gate(READS='1', SAME='1')
            self.assertEqual((code, self.rows['same.row']), (0, 'window w\nwhole 1\n'), said)
            binary, = {row for one in self.store.read().values() for row in one.rows if row[0] == 'binary'}
            left = self.store.read_left(set(self.store.read()), binary)
            self.assertEqual(sum('same.row' in of['RON_WINDOW_ROWS'] for of in left.values()), 2)
            for _ in range(2):
                code, said, ran = self.gate(READS='1', SAME='1')
                self.assertEqual((code, ran, self.rows['same.row']), (0, ['guard'], 'window w\nwhole 1\n'), said)

    def test_a_unit_that_left_another_row_of_a_window_is_not_kept(self):
        """What each left is read as its gate files, so two gates say two rows. The later of the two units runs."""
        with patch.object(kept, 'KEEPING', True):
            self.gate(SAME='1')
            (self.install / 'turned').write_text('more\n')
            self.assertEqual(self.gate(SAME='1')[2], ['guard', 'turned'])
            _, said, ran = self.gate(SAME='1')
            self.assertEqual(ran, ['guard', 'turned'], said)
            self.assertIn('1 another row of one window', said)

    def test_a_red_another_gate_of_the_tree_named_outlives_the_one_that_files_last(self):
        """Reader a's A3 (pass 1256): the second gate's `red` was unlinked by the first, and its test read `ok` unrun."""
        filed = kept.Keeper.file
        for whose, both in (('carried over', False), ('its own', True)):
            self.setUp()
            with self.subTest(whose), patch.object(kept, 'KEEPING', True):
                self.gate()
                (self.install / ('turned' if both else 'one')).write_text('yes, and moved\n')  # What the first gate has to file.
                other = []

                def file(keeper):
                    """The first gate comes to file, and the other of the tree runs from end to end ahead of it."""
                    if not other:
                        other.append(None)
                        self.install.chmod(0o757)  # What no row holds.
                        other[0] = Library.gate(self, booking=False, **VERIFIERS)
                        self.install.chmod(0o755)
                    return filed(keeper)
                with patch.object(kept.Keeper, 'file', file):
                    code, said, _ = self.gate()
                self.assertEqual((code, other[0][0]), (0, reads.TESTS_FAILED), said)
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (0, ['guard', 'turned']), said)
                self.assertFalse(self.store.named_red())  # It ran green, and is named no more.
                self.assertEqual(self.gate()[2], ['guard'])

    def test_a_red_named_after_a_green_took_the_one_before_it_out_outlives_the_gate_that_files_last(self):
        """Reader a's A4 (pass 1258), three gates of one tree: how often a name stood said that the last of them knew of
        it, and the next gate read `ok`, not run."""
        filed = kept.Keeper.file
        for stood in (1, 2):
            self.setUp()
            with self.subTest(stood), patch.object(kept, 'KEEPING', True):
                self.gate()
                for _ in range(stood):
                    kept.Keeper(store=self.store).drop({'turned'})
                others = []

                def file(keeper):
                    """The first gate comes to file. Another files `turned` green ahead of it, and a lane then finds it red."""
                    if not others:
                        others.append(None)
                        self.store = kept.Store(self.store.home)
                        others.append(Library.gate(self))
                        self.assertFalse(self.store.named_red())
                        self.install.chmod(0o757)  # What no row holds.
                        self.store = kept.Store(self.store.home)
                        others.append(Library.gate(self, booking=False, **VERIFIERS))
                        self.install.chmod(0o755)
                    return filed(keeper)
                with patch.object(kept.Keeper, 'file', file):
                    code, said, _ = self.gate()
                self.assertEqual((code, others[1][0], others[2][0]), (0, 0, reads.TESTS_FAILED), said)
                self.install.chmod(0o757)
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (reads.TESTS_FAILED, ['guard', 'turned']), said)

    def test_a_red_named_as_another_gate_files_waits_for_it_and_says_so(self):
        """Reader a's A6 (pass 1258): no test held the store's lock, and a gate that waited on it said nothing."""
        self.gate()
        other, opened = kept.Store(self.store.home), kept.gzip.open
        stood, began, waits, named = other.read(), threading.Event(), threading.Event(), threading.Event()

        def compress(path, *args, **kwargs):
            """The other gate has read who is red, and goes on once the one that names a red waits, or has named it."""
            if args[:1] == ('wt',) and not began.is_set():
                began.set()
                waits.wait(30)  # A gate that says nothing would hold this case for ever; none that speaks is timed.
            return opened(path, *args, **kwargs)

        class Said(io.StringIO):
            def write(self, text):
                if 'waits for' in text:
                    waits.set()
                return super().write(text)

        def name():
            kept.Keeper(store=self.store).drop({'turned'})
            named.set()
            waits.set()
        with patch.object(kept, 'WAIT_SAID', 0, create=True), patch.object(kept.gzip, 'open', compress), contextlib.redirect_stdout(Said()) as said:
            files = threading.Thread(target=other.write, args=(stood, {}, set(stood)))
            files.start()
            began.wait()
            names = threading.Thread(target=name)
            names.start()
            waits.wait(30)
            early = named.is_set()
            files.join()
            names.join()
        self.assertFalse(early, 'the red was named while the other gate filed')
        self.assertNotIn(('turned',), [one.tests for one in self.store.read().values()])
        self.assertEqual(said.getvalue().count(f'Kept: this gate waits for {self.store.directory}, where another'), 1, said.getvalue())

    def test_a_red_that_nobody_can_read_is_put_aside_and_said(self):
        """Reader a's A5 (pass 1258): a traceback at every gate from then on, once every unit had run."""
        for what, spoil in (('no UTF-8', lambda red: red.write_bytes(b'\xff\xfe\n')), ('mode 000', lambda red: (red.write_text('x\n'), red.chmod(0))),
                            ('a directory', lambda red: red.mkdir())):
            self.setUp()
            with self.subTest(what), patch.object(kept, 'KEEPING', True):
                self.gate()
                spoil(self.store.reds)
                errors = io.StringIO()
                with contextlib.redirect_stderr(errors):
                    code, said, ran = self.gate()
                self.assertEqual((code, ran), (0, sorted(NAMES)), said)  # Any of them may have been named in it.
                self.assertIn('Kept: nobody can read which tests came out red', errors.getvalue())
                self.assertEqual(len(list(self.store.directory.glob('red.unread-*'))), 1)
                self.assertEqual(self.gate()[2], ['guard'])

    def test_a_gate_ended_as_it_puts_a_red_aside_leaves_no_record(self):
        """Reader c's C2 (pass 1260, `seqc.py order`): ended between the two, the next gate printed `test turned ... ok`, not run, over a red."""
        class Ended(BaseException):
            pass

        def ends(of, *args, real, **kwargs):
            if Path(of) in (self.store.reds, self.store.records):
                raise Ended
            return real(of, *args, **kwargs)
        for what, name in ((os, 'replace'), (Path, 'unlink')):
            self.setUp()
            with self.subTest(name), patch.object(kept, 'KEEPING', True), contextlib.redirect_stderr(io.StringIO()):
                self.gate()
                self.install.chmod(0o757)  # Red, by what no row holds.
                kept.Keeper(store=self.store).named('turned')
                with self.store.reds.open('ab') as sink:
                    sink.write(b'\xff\n')
                with patch.object(what, name, functools.partialmethod(ends, real=getattr(what, name)) if what is Path else
                                  functools.partial(ends, real=getattr(what, name))), self.assertRaises(Ended):
                    self.store.read()
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (reads.TESTS_FAILED, sorted(NAMES)), said)

    def test_a_look_by_hand_changes_nothing_and_says_what_it_could_not_read(self):
        """Reader c's C9 (pass 1260, `seqc.py look`): it emptied the store, and a second look said nothing of the file it had put aside."""
        def look():
            said = io.StringIO()
            with patch.object(kept, 'STORE', self.store.home), contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
                self.assertEqual(kept.main(), 0)
            return said.getvalue()

        def stands():
            return {path.name: path.read_bytes() for path in self.store.directory.iterdir() if path.is_file()}
        self.gate()
        self.assertRegex(look(), '(?m)^lib-rondata: 4 units, ')
        self.assertNotIn('nobody', look())
        self.store.reds.write_bytes(b'\xff\n')
        before = stands()
        for _ in range(2):
            self.assertIn(f'nobody can read which tests came out red in {self.store.reds}', look())
            self.assertEqual(stands(), before)
        with contextlib.redirect_stderr(io.StringIO()):
            self.gate()
        aside, = self.store.unread()
        for _ in range(2):
            self.assertIn(f'{aside} stands, which nobody could read', look())

    def test_a_red_that_nobody_can_read_once_a_gate_has_asked_files_nothing(self):
        """A5's other side: what was named in it since is not known, of what this gate carries or of what it ran."""
        filed = kept.Keeper.file
        for aside in (False, True):  # And where another gate has put it aside by then.
            self.setUp()
            with self.subTest(aside), patch.object(kept, 'KEEPING', True):
                self.gate()
                (self.install / 'one').write_text('yes, and moved\n')

                def file(keeper):
                    with self.store.reds.open('ab') as sink:
                        sink.write(b'\xff\n')
                    if aside:
                        kept.Store(self.store.home).read()
                    return filed(keeper)
                with patch.object(kept.Keeper, 'file', file), contextlib.redirect_stderr(io.StringIO()):
                    code, said, _ = self.gate()
                self.assertEqual((code, self.store.read()), (0, {}), said)
                self.assertEqual(self.gate()[2], sorted(NAMES))

    def test_a_red_beside_one_that_nobody_can_read_is_named(self):
        for spoil in (lambda red: red.mkdir(), lambda red: red.write_bytes(b'\xff\n')):
            self.setUp()
            with self.subTest(), patch.object(kept, 'KEEPING', True), contextlib.redirect_stderr(io.StringIO()):
                self.gate()
                spoil(self.store.reds)
                kept.Keeper(store=self.store).drop({'turned'})
                self.assertEqual(named_in(self.store), ['turned'])
                self.assertEqual(self.gate()[2], sorted(NAMES))

    def test_a_red_is_named_at_its_line_and_not_once_its_process_has_been_read(self):
        """Reader a's A7 (pass 1258): a gate killed between the two left the green record, and the next read `ok`, not run."""
        class Killed(BaseException):
            """The gate's own end: nothing of it runs after."""
        for red, mode in (('turned', 0o757), ('one', 0o755)):  # A process of its own, and one of a group.
            self.setUp()
            with self.subTest(red), patch.object(kept, 'KEEPING', True):
                self.gate()
                self.install.chmod(mode)
                was = (self.install / 'one').stat()
                if red == 'one':
                    (self.install / 'one').write_text('no\n')
                with patch.object(kept.Keeper, 'came_to', side_effect=Killed), self.assertRaises(Killed):
                    self.gate(whole=True)
                self.assertIn(red, named_in(self.store))
                (self.install / 'one').write_text('yes, one\n')
                os.utime(self.install / 'one', ns=(was.st_atime_ns, was.st_mtime_ns))
                code, said, ran = self.gate()
                self.assertEqual((code, red in ran), (reads.TESTS_FAILED if red == 'turned' else 0, True), said)

    def test_a_red_is_named_once_by_the_gate_that_saw_it(self):
        """At its line, as its process ends and at a whole gate's check: one line of the store, and one of the gate's log."""
        self.gate()
        self.install.chmod(0o757)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertEqual(named_in(kept.Store(self.store.aside)), ['turned'])
        self.assertEqual(said.count('test turned ... FAILED'), 1)

    def test_a_process_stopped_before_a_verdict_names_what_it_named_before(self):
        """No line, no name: a test killed with no verdict is named as its process ends (`came_to`), as it was."""
        log, named = self.room / 'log', []
        log.write_text('running 3 tests\ntest a ... ok\ntest b - should panic ... FAILED\ntest c ... ')
        reader = runner.Verdicts(log, red=named.append)
        reader.poll()
        self.assertEqual(named, ['b'])
        with log.open('a') as sink:
            sink.write('FAILED\n')
        reader.poll()
        self.assertEqual(named, ['b', 'c'])

    def test_a_process_s_log_is_read_as_it_runs(self):
        """The process would sleep on for a minute, and it is stopped as its red is named."""
        log, named = self.room / 'log', []
        with log.open('x') as sink:
            code = runner.monitored_command(['/bin/sh', '-c', 'echo "test a ... FAILED"; exec sleep 60'], sink, dict(os.environ), lambda: bool(named),
                                            poll=runner.Verdicts(log, red=named.append).poll)
        self.assertEqual((code, named), (-signal.SIGTERM, ['a']))

    def test_a_red_whose_unit_nobody_filed_since_stands_for_the_gates_that_asked_before_it(self):
        """Three gates of one tree: the second to file read the green record too, and is to know of the red."""
        self.gate()
        gates = [kept.Store(self.store.home) for _ in range(2)]
        stood = [gate.read() for gate in gates]
        self.assertIn(kept.unit(('turned',)), stood[0])
        kept.Keeper(store=self.store).drop({'turned'})
        for gate, records in zip(gates, stood):
            gate.write(records, {}, set(records))
            self.assertEqual(sorted(one.tests for one in self.store.read().values()), [('asks',), ('lists',), ('one', 'two')])

    def test_a_record_short_of_its_own_tests_is_none(self):
        """Reader a's A8 (pass 1258): a measurement short was 125 at every gate with `5 passed; 0 failed` and no line why,
        and a verdict short was kept, green, and 105 at the whole gate."""
        for what, short in (('a measurement', lambda one: one._replace(ran=one.ran[:1])),
                            ('a verdict', lambda one: one._replace(rows=[row for row in one.rows if row[:3] != ('verdict', 'test', 'two')]))):
            for whole in (False, True):
                self.setUp()
                with self.subTest(what, whole=whole), patch.object(kept, 'KEEPING', True):
                    self.gate()
                    records = {name: short(one) if len(one.tests) > 1 else one for name, one in self.store.read().items()}
                    self.store.write(records, {}, set(records))
                    code, said, ran = self.gate(whole=whole)
                    self.assertEqual((code, ran), (0, sorted(NAMES) if whole else ['guard', 'one', 'two']), said)
                    self.assertIn('not: 2 no green record', said)  # With the marked one's.
                    if not whole:
                        self.assertEqual(self.gate()[2], ['guard'])

    def test_a_red_that_cannot_be_written_leaves_no_record(self):
        """Reader a's A4 (pass 1256), a full disk: the gate ended in a traceback and the green record stood."""
        opened = Path.open

        def full(path, mode='r', *args, **kwargs):
            if path.name == 'red' and mode == 'a':
                raise OSError(28, 'No space left on device')
            return opened(path, mode, *args, **kwargs)
        with patch.object(kept, 'KEEPING', True):
            self.gate()
            self.install.chmod(0o757)
            (self.install / 'turned').write_text('yes, and moved\n')
            with patch.object(Path, 'open', full), self.assertRaises(OSError):
                self.gate()
            self.install.chmod(0o755)
            (self.install / 'turned').write_text('yes, turned\n')
            code, said, ran = self.gate()
            self.assertEqual((code, ran), (0, sorted(NAMES)), said)

    def test_a_name_cut_short_joins_no_other(self):
        self.gate()
        self.store.reds.write_text('on')
        kept.Keeper(store=self.store).drop({'turned'})
        self.assertNotIn(('turned',), [one.tests for one in self.store.read().values()])

    def test_a_group_that_ended_badly_after_its_last_ok_leaves_no_green_record(self):
        """Each of its tests said `ok`, and what came after is the process's own word (item 5785). An exit of 125 is red (below)."""
        for ends in (101, 137, -11):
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

    def test_a_group_that_ended_badly_after_its_last_ok_is_said(self):
        """Reader b's B2 (pass 1256): green, and no line of the gate said so."""
        for ends in (101, 137, -11):
            with self.subTest(ends):
                (self.install / 'two').write_text(f'e{ends}\n')
                code, said, _ = self.gate()
                self.assertEqual(code, 0, said)
                self.assertRegex(said, r'(?m)^ended badly: game:one \(exit -?\d+\) after its last verdict$')
        (self.install / 'two').write_text('yes, two\n')
        self.assertNotIn('ended badly', self.gate()[1])
        (self.install / 'two').write_text('no\n')  # Its exit is its test's, whose line says it.
        self.assertNotIn('ended badly', self.gate()[1])

    def test_a_group_whose_recorder_lost_a_read_is_red(self):
        """B2: 125 is `recorder.c`'s own `lost()`, and that process's list was judged as if it were whole."""
        (self.install / 'two').write_text('e125\n')
        code, said, _ = self.gate()
        self.assertEqual(code, 125, said)
        self.assertIn('ended badly: game:one (exit 125): nobody can judge it, and that is red; its log says whether its recorder lost a read or its budget failed\n', said)
        self.assertIn('test result: FAILED. 6 passed; 0 failed;', said)
        self.assertEqual(self.store.read(), {})
        self.assertIn('`ended badly:` line', release_gate.EXIT_MEANINGS[125])  # The line a lane is sent to is one that is there (A8).

    def test_a_read_lost_beside_a_red_test_is_said(self):
        """Reader b's B11 (pass 1258): exit 101, the one a lane forgives, and no line of the lost read."""
        (self.install / 'one').write_text('no\n')
        (self.install / 'two').write_text('e125\n')
        code, said, _ = self.gate()
        self.assertEqual(code, 125, said)
        self.assertIn('ended badly: game:one (exit 125): nobody can judge it, and that is red; its log says whether its recorder lost a read or its budget failed\n', said)

    def test_a_disk_that_fills_as_a_gate_files_leaves_no_half_of_a_store(self):
        """Reader a's A9 (pass 1258): two files of up to 24 MiB each, that nothing removed."""
        self.gate()
        before = self.store.read()
        with patch.object(kept.Store, 'lines_left', side_effect=OSError(28, 'No space left on device')), self.assertRaises(OSError):
            self.store.write(before, {}, set(before))
        self.assertEqual(sorted(path.name for path in self.store.directory.iterdir()), ['left.jsonl.gz', 'records.jsonl.gz'])
        self.assertEqual(self.store.read(), before)

    def test_a_group_that_ended_badly_takes_the_green_record_before_it_away(self):
        """Reader a's A5, reader b's B10 (pass 1256): every other test of it moved the unit's own input, which no record outlives."""
        for ends in (101, 137, -11):
            self.setUp()
            with self.subTest(ends), patch.object(kept, 'KEEPING', True):
                self.assertIn('Kept: 4 units left', self.gate()[1])
                (self.install / 'two').write_text(f'e{ends}\n')
                self.assertEqual(self.gate()[2], ['guard', 'one', 'two'])
                (self.install / 'two').write_text('yes, two\n')
                os.utime(self.install / 'two', ns=(0, 0))
                code, said, ran = self.gate()
                self.assertEqual((code, ran), (0, ['guard', 'one', 'two']), said)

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
        shutil.rmtree(self.room / 'kept-drift')
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)  # The test's own red, and no record to hold it to.

    def moving(self, what, does=None, at='hold'):
        """The host moves under a gate: `what` of the install is written anew, or `does` done, ahead of the check, or once the records were asked."""
        real = getattr(kept.Keeper, at)

        def moved(keeper, *args):
            out = real(keeper, *args) if at == 'ask' else None
            does() if does else (self.install / what).write_text('yes, at another moment\n')
            return out if at == 'ask' else real(keeper, *args)
        return patch.object(kept.Keeper, at, moved)

    def test_a_verdict_that_turned_is_said_though_a_row_moved_under_the_run(self):
        """Reader e's E1 (pass 1256, `rig_hold.py`): exit 101, `1 not compared … and none is another`, and the record had said `ok`."""
        self.install.chmod(0o775)  # `turned` reads `other`, which is the row that moves.
        self.gate()
        self.install.chmod(0o757)
        with self.moving('other'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: turned: its record says ok and it is FAILED', said)
        self.assertIn('1 in part, for the host moved under them: turned (file install other)', said)
        self.assertNotIn('none is another', said)
        self.assertTrue(self.store.aside.exists())

    def test_a_row_that_moved_under_the_run_is_no_miss_and_what_is_beside_it_is_held(self):
        self.gate()
        with self.moving('two', at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('Kept: 3 units held to their records, what a whole gate says otherwise set aside, and none is another; '
                      '1 in part, for the host moved under them: one (file install two)', said)
        self.assertEqual(len(self.store.read()), 4)
        # A file laid in a directory whose listing is a row, and read: the listing's, and no miss.
        with self.moving(None, lambda: (self.install / 'late').write_text('yes'), at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('lists (list install .)', said)

    def test_a_read_nobody_recorded_beneath_a_listing_that_moved_is_a_miss(self):
        """What stood there before the gate was no less an input for a neighbour laid since."""
        whole = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: value for key, value in whole(took).items() if key[2] != 'lists'}):
            self.gate()
        with self.moving(None, lambda: (self.install / 'late').write_text('yes'), at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: lists: read file install lists sha256:', said)

    def missing(self, name):
        """A record that holds no row of `name`, left by one gate."""
        whole = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: value for key, value in whole(took).items() if key[2] != name}):
            self.gate()

    def test_a_verdict_that_followed_a_recorded_row_that_moved_is_no_miss(self):
        """Reader b's B4 (pass 1258; H1, H1b): a recording filed under a whole gate turns the test that counts them, rightly, and it was 105."""
        for name, first in (('turned', 'turned'), ('two', 'one')):  # The second asks for a verifier, and its run once more would be red too.
            with self.subTest(name):
                (self.install / name).write_text('yes\n')
                self.gate()
                with self.moving(None, lambda: (self.install / name).write_text('no\n'), at='ask'):
                    code, said, _ = self.gate(whole=True)
                self.assertEqual(code, reads.TESTS_FAILED, said)
                self.assertIn(f'Kept: {name}: FAILED where its record says ok, and file install {name}, which it read, moved under the run: not told '
                              'apart, and its record goes', said)
                self.assertNotIn('Kept red', said)
                self.assertFalse(self.store.aside.exists())
                self.assertNotIn(first, {one.tests[0] for one in self.store.read().values()})
                self.assertFalse((self.report / 'isolated/rondata/again').exists())  # No run tells it (reader a's A9, pass 1260).

    def test_a_row_nothing_explains_beside_a_verdict_that_turned_is_said(self):
        """Reader a's A2 (pass 1260, `test_p1`): exit 101, the record gone, and no line of the gate named `other`."""
        self.install.chmod(0o775)  # `turned` reads `other`, which its record does not hold.
        self.missing('other')
        with self.moving(None, lambda: (self.install / 'turned').write_text('no\n'), at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        self.assertRegex(said, 'Kept: turned: FAILED where its record says ok, and file install turned, which it read, moved under the run: not told apart, and its '
                               'record goes; beside it, and no more told apart: read file install other sha256:[0-9a-f]+, which its record does not hold\n')
        self.assertNotIn('Kept red', said)
        self.assertFalse(self.store.aside.exists())
        self.assertEqual(column(self.room, said, True), '3/?')

    def test_what_is_said_beside_a_verdict_that_turned_is_bounded(self):
        rows = {('file', 'install', f'n{n:02}', 'x') for n in range(kept.SHOWN + 3)}
        said = kept.unexplained(kept.Differs(set(), set(), rows, [], {}, 0, [], False))
        self.assertEqual((said.count(', which its record does not hold'), said.endswith(' and 3 more')), (kept.SHOWN, True), said)

    def test_a_read_that_follows_from_a_row_that_moved_is_not_compared(self):
        """Reader b's B5 (H2): a name that was not there, laid under the run as a directory; and a file whose new words name another."""
        (self.install / 'turned').write_text('l later\n')

        def lay():
            (self.install / 'later').mkdir()
            (self.install / 'later/deep').write_text('yes\n')
        for does in lay, lambda: (self.install / 'turned').write_text('r other\n'):
            self.gate()
            with self.moving(None, does, at='ask'):
                code, said, _ = self.gate(whole=True)
            self.assertEqual(code, 0, said)
            self.assertNotIn('Kept red', said)
            self.assertNotIn(('turned',), {one.tests for one in self.store.read().values()})
            shutil.rmtree(self.install / 'later', ignore_errors=True)

    def test_a_directory_made_older_by_a_new_file_forgives_no_old_one_in_it(self):
        """Reader b's B6 (H3): the time of change of every directory above it did. One laid whole in the listed place is new, however old what is in it."""
        (self.install / 'sub').mkdir()
        (self.install / 'sub/old').write_text('yes')
        (self.install / 'lists').write_text('r sub/old\n')
        self.missing('sub/old')
        with self.moving(None, lambda: ((self.install / 'late').write_text('yes'), (self.install / 'sub/new').write_text('x')), at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: lists: read file install sub/old sha256:', said)
        shutil.rmtree(self.store.aside)
        shutil.rmtree(self.install / 'sub')
        aside = self.room / 'aside'
        aside.mkdir()
        (aside / 'old').write_text('yes')
        (self.install / 'lists').write_text('l sub\n')
        self.missing('sub')
        time.sleep(0.01)
        with self.moving(None, lambda: (os.rename(aside, self.install / 'sub'), (self.install / 'late').write_text('yes')), at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)

    def laid_beside(self, aside='aside'):
        """A directory made beside the listed place, whose file is older than any gate that asks after it."""
        made = self.room / aside
        made.mkdir()
        (made / 'deep').write_text('yes\n')
        return made

    def test_a_directory_moved_in_is_new_whatever_else_of_the_place_went_or_came(self):
        """Reader a's A3 (pass 1260; `test_renamed_listed`, `test_eleven_listed`, `test_gone_beside`): each 105 with nothing wrong. Five units
        list a place captures are laid in, and a take renamed under a gate is the way in."""
        def renamed():
            os.rename(self.install / 'run.part', self.install / 'late')

        def eleven():
            os.rename(self.room / 'aside', self.install / 'late')
            for n in range(11):
                (self.install / f'new{n:02}').write_text('x')

        def one_gone():
            os.rename(self.room / 'aside', self.install / 'late')
            (self.install / 'old').unlink()
        for does in renamed, eleven, one_gone:
            self.setUp()
            (self.install / 'old').write_text('x')
            os.rename(self.laid_beside(), self.install / 'run.part')
            self.gate()
            self.laid_beside()
            time.sleep(0.01)
            with self.subTest(does.__name__), self.moving(None, does, at='ask'):
                code, said, _ = self.gate(whole=True)
                self.assertEqual(code, 0, said)
                self.assertIn('lists (list install .)', said)
                self.assertFalse(self.store.aside.exists())

    def test_a_directory_that_stood_is_no_new_one_whatever_else_of_the_place_went_or_came(self):
        """A3's other side: no name that was there when its record was asked is new, and its file is read under no row of the record."""
        os.rename(self.laid_beside(), self.install / 'late')
        (self.install / 'old').write_text('x')
        self.missing('late/deep')
        time.sleep(0.01)

        def does():
            (self.install / 'old').unlink()
            (self.install / 'late/new').write_text('x')  # Its directory's time of change is a neighbour's.
            os.rename(self.install / 'late', self.install / 'away')
            os.rename(self.install / 'away', self.install / 'late')
            (self.install / 'new').write_text('x')
        with self.moving(None, does, at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: lists: read file install late/deep sha256:', said)

    def test_a_shared_temporary_file_laid_under_the_run_is_no_miss(self):
        """Reader a's A2 (pass 1258): `absent temp` was no row the check held, so nothing said that it moved."""
        shared = self.room / 'temp'
        shared.mkdir()
        (self.install / 'turned').write_text('t shared\n')
        self.gate(TMPDIR=str(shared))
        with self.moving(None, lambda: (shared / 'shared').write_text('yes\n'), at='ask'):
            code, said, _ = self.gate(whole=True, TMPDIR=str(shared))
        self.assertEqual(code, 0, said)
        self.assertIn('1 in part, for the host moved under them: turned (absent temp shared)', said)

    def test_units_held_in_part_are_held_to_what_did_not_move(self):
        """Reader b's B8 (H4): one input of every unit moved, each was held to all its other rows, and that was `none was held`: 105."""
        for name in NAMES:
            (self.install / name).write_text('r other\n')
        self.gate()
        with self.moving('other', at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('4 in part', said)

    def test_a_library_unit_held_to_nothing_is_counted_and_the_first_is_named(self):
        """Reader b's B7: the compressor moves a file's time of change ahead of a whole gate, and nothing named the unit it cost."""
        self.gate()
        self.assertNotIn('held to nothing', self.gate(whole=True)[1])
        (self.install / 'two').write_text('yes, before the gate\n')
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn("Kept: held to nothing: 1 of the library's units, the first one (a row the host answers otherwise: file install two)\n", said)

    def test_a_whole_gate_says_how_many_of_those_kept_since_the_last_it_held(self):
        """Reader b's B12: `held/kept` was 1065/1034 on the drain, and the client's 896 tests, kept at a gate before it, were held to nothing."""
        self.gate()
        self.assertNotIn('kept since', self.gate(whole=True)[1])
        with patch.object(kept, 'KEEPING', True):
            self.gate(skips=('lists',))
            self.gate(skips=('asks',))
        (self.install / 'two').write_text('yes, before the gate\n')
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('Kept: of 4 units kept since the last whole gate 3 were held to their records; not one\n', said)
        self.assertNotIn('kept since', self.gate(whole=True)[1])

    OF_THE_GATE = ("Kept: {}: FAILED where its record says ok, and green run once more with {} as its record's gate said {}: the whole gate's own "
                   'red, and no miss of the record; that goes, and no store is set aside\n')

    def test_a_red_of_the_gate_s_own_verifier_is_no_miss_and_sets_nothing_aside(self):
        """Reader e's E6 (pass 1256, `rig_verifier.py`): exit 105, every store set aside, and each whole gate after it 105 until a hand."""
        self.gate()
        self.install.chmod(0o754)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        self.assertIn(self.OF_THE_GATE.format('asks', 'RON_VERIFY_EMU, RON_VERIFY_ORACLE, RON_WALK_STRIDE', 'them'), said)
        self.assertIn("; 1 red by what this gate says otherwise", said)
        self.assertNotIn('Kept red', said)
        self.assertNotIn('none is another', said)
        self.assertFalse(self.store.aside.exists())
        self.assertEqual(sorted(one.tests for one in self.store.read().values()), [('lists',), ('one', 'two'), ('turned',)])
        self.assertIn('Kept: 4 units left a green record', self.gate()[1])  # As no landing's gate asks it.

    def test_a_red_no_verifier_made_is_the_keeper_s_own_in_a_process_that_asks_for_one(self):
        """The hole item 5794 shut (pass 1258's reader b, B1, B2 and B9; `rig.py` H5): `asks` is red by an input no row holds and no verifier
        has a part in, and a booking gate kept it `ok`. The whole gate that finds it said the line of a verifier's red, exit 101."""
        self.gate()
        self.install.chmod(0o751)
        with patch.object(kept, 'KEEPING', True):
            code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, ['guard']), said)
        self.assertIn('test asks ... ok', said)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: asks: its record says ok and it is FAILED, and FAILED run once more with RON_VERIFY_EMU, RON_VERIFY_ORACLE, '
                      "RON_WALK_STRIDE as its record's gate said them", said)
        self.assertNotIn("the whole gate's own red", said)
        self.assertTrue(self.store.aside.exists())

    def test_a_red_the_dense_walk_alone_makes_is_the_gate_s_own(self):
        """Reader c's C2 (`dense.py`'s five gates) and reader b's H6 (pass 1258): 105, every store set aside, and 105 at each whole gate after
        it with the parting mended. The reader says what parted, and reads a file more for it, which is no miss either; and the row
        it reads the second time is the dense one still, which a reader takes at a landing's stride by itself (`walk::reader`, `Row::parse`)."""
        walker, _ = self.walked()

        def gate(whole=False):
            self.laid_anew(walker)
            to = self.room / f'said-{self.gates}'
            to.mkdir()
            return self.gate(whole=whole, WALKER=str(walker), RON_WALK_SAID=str(to))
        self.install.chmod(0o745)
        self.assertEqual([gate()[0], gate()[2]], [0, ['guard']])
        code, said, _ = gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        self.assertIn(self.OF_THE_GATE.format('turned', 'RON_WALK_STRIDE', 'it'), said)
        self.assertNotIn('Kept red', said)
        self.assertFalse(self.store.aside.exists())
        self.install.chmod(0o755)
        code, said, _ = gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertEqual([gate()[2], gate()[2]], [['guard', 'turned'], ['guard']])

    def test_the_run_once_more_is_filed_nowhere_and_is_one_whatever_was_red_in_it(self):
        self.gate()
        self.install.chmod(0o754)
        (self.install / 'other').write_text('yes\n')
        code, said, ran = self.gate(whole=True)
        self.assertEqual((code, ran), (reads.TESTS_FAILED, sorted(NAMES)), said)
        again = self.report / 'isolated/rondata/again'
        self.assertEqual(self.rows['asks.row'], 'asks\n')  # What it leaves the run's readers is apart from theirs.
        self.assertEqual([sorted(reads.told_of(log).tests.items()) for log in again.glob('*/tests/*.log')], [[('asks', 'ok')]])
        self.assertNotIn(kept.unit(('asks',)), self.store.read())
        self.assertNotIn(('lib-rondata', 'asks'), {(self.keeper.asked[n].of, *self.keeper.asked[n].tests) for n in self.keeper.kept})
        with patch.object(kept, 'KEEPING', True):
            self.assertEqual(self.gate()[2], ['asks', 'guard'])  # No green record stood behind it.

    def not_told(self, why, whole_says='RON_VERIFY_EMU, RON_VERIFY_ORACLE, RON_WALK_STRIDE', **says):
        """A whole gate whose run once more tells nothing, for `why`: red for its test, no store set aside, the record gone."""
        code, said, _ = self.gate(whole=True, **says)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        self.assertRegex(said, f"(?m)^Kept: asks: FAILED where its record says ok, and the run once more with {whole_says} as its record's gate said them tells "
                               f'nothing: {why}: not told apart, and its record goes$')
        self.assertNotRegex(said, 'Kept red|green run once more|red by what this gate says otherwise|none is another')
        self.assertFalse(self.store.aside.exists())
        self.assertNotIn(('asks',), [one.tests for one in self.store.read().values()])
        self.assertEqual(column(self.room, said, True), '4/?')
        return said

    def before_the_run(self, does):
        """`does` ahead of each process run once more."""
        real = runner.turned_back
        return patch.object(runner, 'turned_back', lambda *args: (real(*args), does())[0])

    def test_a_run_once_more_that_ends_on_no_exit_of_its_tests_tells_nothing(self):
        """Reader a's A1 (pass 1260, `test_second_killed`): the budget, a timeout, a lost read or a lost lease under the second run was 105, every
        store set aside, and 105 at each whole gate after it, with the keeper without fault."""
        real = reads.recorded
        for ends in (137, 124, 125, 75):
            self.setUp()
            with self.subTest(ends):
                self.gate()
                self.install.chmod(0o754)
                with patch.object(reads, 'recorded', lambda command, raw, *args: ['/bin/sh', '-c', f'exit {ends}'] if '/again/' in str(raw)
                                  else real(command, raw, *args)):
                    self.not_told(f'it ended on {ends}')
                self.install.chmod(0o755)
                self.gate()
                self.assertEqual(self.gate(whole=True)[0], 0)

    def test_a_run_once_more_red_by_what_moved_since_tells_nothing(self):
        """A1's other two (`test_second_host_moves_red`, `test_second_litter`): a file of it written to a red one between the two runs, and one
        of a fixed name that the red run left in the temporary directory."""
        self.gate()
        self.install.chmod(0o754)
        with self.before_the_run(lambda: (self.install / 'asks').write_text('no\n')):
            self.not_told('asks: FAILED, and file install asks, which it read, had moved by then')
        self.setUp()
        temp = self.room / 'temp'
        temp.mkdir()
        self.gate(LITTER='1', TMPDIR=str(temp))
        (temp / 'attrition-fixed').unlink()  # As a green run's own cleanup does.
        self.install.chmod(0o754)
        self.not_told('asks: FAILED, and absent temp attrition-fixed, which it read, had moved by then', LITTER='1', TMPDIR=str(temp))

    def test_a_run_once_more_red_by_its_test_is_the_keeper_s_whatever_else_moved(self):
        """A1 is no door: `asks` red by an input no row holds, and a file that it does not read written between the two runs."""
        self.gate()
        self.install.chmod(0o751)
        with self.before_the_run(lambda: (self.install / 'turned').write_text('yes, later\n')):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: asks: its record says ok and it is FAILED, and FAILED run once more', said)
        self.assertTrue(self.store.aside.exists())

    def test_a_green_run_once_more_that_did_not_read_what_the_record_holds_is_the_keeper_s(self):
        """Reader a's A9 (pass 1260): `two.gone` taken out of the check turned no case."""
        self.gate()
        self.install.chmod(0o754)
        real = runner.held_again

        def less(*args):
            out = real(*args)
            return out._replace(rows=[row for row in out.rows if row[1:3] != ('install', 'asks')])
        with patch.object(runner, 'held_again', less):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: asks: its record says ok and it is FAILED, and ok by other reads run once more', said)

    def test_where_the_run_cannot_be_made_it_tells_nothing_and_says_why(self):
        self.gate()
        self.install.chmod(0o754)
        with self.moving(None, lambda: self.binary.unlink()):
            self.not_told('it could not be made, .+')

    def test_where_the_record_s_words_cannot_be_said_again_the_run_tells_nothing(self):
        self.gate()
        self.install.chmod(0o754)
        read = kept.Store.read
        with patch.object(kept.Store, 'read', lambda store, *args: {name: one._replace(said={**one.said, 'RON_WALK_STRIDE': 'another'}) for name, one in read(store, *args).items()}):
            self.not_told('its record does not say RON_WALK_STRIDE')
        self.gate()
        told = kept.Keeper.told_by_a_run
        with patch.object(kept.Keeper, 'told_by_a_run', lambda keeper, numbers: (keeper.again.clear(), told(keeper, numbers))[1]):
            self.not_told('nobody gave its run')

    def test_a_stop_under_the_run_sets_nothing_aside_and_names_what_it_was_to_hold(self):
        """Reader a's A6 (pass 1260, `test_stop_loses_the_keeper_s_own`): the record of a red a booking gate kept `ok` was gone, and no gate said so again."""
        self.install.chmod(0o775)
        self.missing('other')
        self.install.chmod(0o771)
        with patch.object(kept, 'KEEPING', True):
            self.assertIn('test asks ... ok', self.gate()[1])
        with patch.object(runner, 'run_one', side_effect=lambda *args, real=runner.run_one, **kwargs: real(*args, **kwargs) if 'turned' not in kwargs
                          else os.kill(os.getpid(), signal.SIGTERM) or time.sleep(0.2) or {}):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 130, said)
        self.assertIn('Kept: the check was stopped under a run made once more, and holds nothing; the records of these went with it, and no later gate says '
                      'of one that its red was kept: run their tests by hand with the verifiers unset\n', said)
        self.assertIn('Kept: not held: asks: asks FAILED where its record says ok\n', said)
        self.assertRegex(said, 'Kept: not held: turned: read file install other sha256:[0-9a-f]+, which its record does not hold\n')
        self.assertEqual(said.count('Kept: not held: '), 2, said)
        self.assertFalse(self.store.aside.exists())
        self.assertEqual(column(self.room, said, True), '-')

    def test_a_verifier_s_red_is_forgiven_where_the_verdict_is_all_that_differs(self):
        """E6 is no door: a read beside the verdict is a miss. (A red of a unit that asks for no verifier is one in the test above these.)"""
        whole = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: value for key, value in whole(took).items() if key[2] != 'asks'}):
            self.gate()
        self.install.chmod(0o754)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: asks: its record says ok and it is FAILED', said)
        self.assertIn('Kept red: asks: read file install asks sha256:', said)

    def test_a_read_that_turned_on_what_nobody_records_is_red_though_the_verdict_stands(self):
        self.gate()
        self.install.chmod(0o775)
        code, said, _ = self.gate()
        self.assertEqual(code, 0, said)  # Said at any gate, and red at a whole one.
        self.assertIn('turned: read file install other sha256:', said)
        self.gate()  # Its record went with that, and is filed anew.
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
        code, said, _ = self.gate(whole=True, RON_NEW='1')
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('records of this binary stand for 4 units and none was held to one', said)
        shutil.rmtree(self.room / 'kept-drift')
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

    def test_the_keeping_is_on_and_nothing_outside_the_file_says_it(self):
        source = Path(kept.__file__).read_text()
        self.assertIn('\nKEEPING = True\n', source)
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


@unittest.skipUnless(sys.platform == 'darwin', 'the recorder is a dyld library')
class Beside(unittest.TestCase):
    """The release step over two binaries beside the library (item 5787), each the one in little:
    `lib-sim`, which marks `guard`, and `test-sweep_a_f`, which marks none."""
    setUpClass = Library.__dict__['setUpClass']
    SWEEP = 'test-sweep_a_f'

    def setUp(self):
        room = tempfile.TemporaryDirectory()
        self.addCleanup(room.cleanup)
        self.room = Path(os.path.realpath(room.name))
        self.install, self.lists, self.gates = self.room / 'install', self.room / 'lists', 0
        self.install.mkdir()
        self.lists.mkdir()
        for name in (*NAMES, 'other'):
            (self.install / name).write_text(f'yes, {name}\n')
        for name in ('lib-sim', self.SWEEP):
            (self.lists / f'{name}.tsv').write_text('install\t**\nenv\t*\nenviron\t.\nhost\t**\ntemp\t**\nabove\t*\nhome\t**\n')
        (self.lists / 'always.tsv').write_text('lib-sim\tguard\ta guard\n')
        self.targets = []
        for name, kind in (('sim', 'lib'), ('sweep_a_f', 'test')):
            binary = self.room / f'{name}-0123'
            binary.write_bytes((self.built / 'fake').read_bytes())
            binary.chmod(0o755)
            self.targets.append((str(binary), dict(name=name, kind=[kind], src_path=f'crates/{name}.rs')))
        for what in (patch.object(kept, 'KEEPING', True), patch.object(reads, 'LISTS', self.lists),
                     patch.object(kept, 'STORE', self.room / 'kept')):
            what.start()
            self.addCleanup(what.stop)

    def gate(self, whole=False, booking=True, skips=(), **says):
        """`(exit, what it printed, {binary: the tests that ran})`; `rows`, what they left for the run's readers."""
        self.gates += 1
        report = self.room / f'gate-{self.gates}'
        rows, real, said = report / 'rows', subprocess.run, io.StringIO()
        rows.mkdir(parents=True)

        def run(command, *args, **kwargs):
            return subprocess.CompletedProcess(command, 0, '', '') if 'cargo' in command else real(command, *args, **kwargs)
        bare = {name: value for name, value in os.environ.items() if not name.startswith(reads.ENV_PREFIXES)}
        environ = {**bare, 'RON_INSTALL': str(self.install), 'RON_FIXTURE_AUDIT_DIR': str(rows), **(WHOLE if whole else {}), **says}
        with patch.dict(os.environ, environ, clear=True), contextlib.redirect_stdout(said), \
                patch.object(runner.subprocess, 'run', side_effect=run), \
                patch.object(runner, 'kept_targets', return_value=(self.targets, [])):
            code = runner.release(report / 'out', self.room / 'budget', 8, 4, skips=list(skips), booking=booking,
                                  walk='cold' if whole else 'off')
        self.rows = sorted(path.read_text().strip() for path in rows.glob('*.row'))
        ran = {}
        for log in (report / 'out/beside').glob('*.log'):
            ran.setdefault('sweep' if 'sweep' in log.name else 'sim', []).append(sorted(reads.told_of(log).tests))
        (self.room / 'log').write_text(said.getvalue())
        summary = release_gate.summarize_tests(self.room / 'log', release_completed=True)
        if code != 130:  # A pool that was stopped has said less than its heading.
            self.assertNotIn('inconsistencies', summary, said.getvalue())
        if code in (0, reads.TESTS_FAILED):
            # The gate's own reader takes what the step left, whatever order it ran the binaries in.
            self.assertIsNone(release_gate._isolated_exit_issue(report / 'out', summary), said.getvalue())
        self.results = [(row['name'], row['passed'], row['failed']) for row in summary['binaries']]
        return code, said.getvalue(), {name: sorted(sum(halves, [])) for name, halves in ran.items()}

    def test_a_binary_whose_record_replays_is_not_run_and_says_what_it_said(self):
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, {'sim': sorted(NAMES), 'sweep': sorted(NAMES)}), said)
        self.assertEqual(self.results, [('sim', 6, 0), ('sweep_a_f', 6, 0)])
        rows, told = self.rows, sorted(line for line in said.splitlines() if line.startswith('test ') and '...' in line)
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, {'sim': ['guard']}), said)
        self.assertEqual(self.results, [('sim', 6, 0), ('sweep_a_f', 6, 0)])
        self.assertEqual(sorted(line for line in said.splitlines() if line.startswith('test ') and '...' in line), told)
        self.assertEqual(self.rows, rows)  # What each left for the fixture audit is there.
        self.assertIn('Kept: 2 of 3 units were not run; not: 1 no green record', said)
        self.assertIn('Reads: test-sweep_a_f: no process ran, and its 6 tests are kept', said)
        self.assertIn('11 tests of 2 of them kept, not run', said)
        self.assertIn('Reads: 2 of 2 binaries held to their lists by all their tests', said)

    def test_the_tests_not_run_are_listed_by_name(self):
        """Reader e's E4 (pass 1256): each is a line `ok` as one that ran, and which they were stood in the report directory a day."""
        self.assertNotIn('Kept list:', self.gate()[1])
        _, said, ran = self.gate()
        path, = [line.partition(': ')[2] for line in said.splitlines() if line.startswith('Kept list: ')]
        listed = [line.split('\t') for line in Path(path).read_text().splitlines()]
        self.assertEqual(sorted(listed), sorted([['lib-sim', name] for name in NAMES if name != 'guard'] + [[self.SWEEP, name] for name in NAMES]))
        self.assertEqual(ran, {'sim': ['guard']})
        self.assertNotIn('Kept list:', self.gate(whole=True)[1])

    def test_the_word_and_a_booking_gate_alone_keep_one(self):
        self.gate()
        with patch.object(kept, 'KEEPING', False):
            _, said, ran = self.gate()
            self.assertEqual(ran, {'sim': sorted(NAMES), 'sweep': sorted(NAMES)})
            self.assertRegex(said, r'would keep 2 of 3 units, \d+ of \d+ CPU-seconds; the keeping is off, and all ran')
        self.assertEqual(self.gate(booking=False)[2], {'sim': sorted(NAMES), 'sweep': sorted(NAMES)})
        self.assertEqual(self.gate()[2], {'sim': ['guard']})

    def test_a_binary_built_anew_runs_and_the_others_are_kept(self):
        """A client landing: its own binary alone."""
        self.gate()
        with open(self.targets[0][0], 'ab') as sink:
            sink.write(b'another')
        _, said, ran = self.gate()
        self.assertEqual(ran, {'sim': sorted(NAMES)})
        self.assertIn('1 another binary', said)
        self.assertEqual(self.gate()[2], {'sim': ['guard']})

    def test_a_red_binary_has_no_record_though_what_turned_it_goes_back(self):
        self.gate()
        self.install.chmod(0o757)  # No row holds a directory's mode.
        (self.install / 'one').write_text('yes, another\n')
        code, said, _ = self.gate()
        self.assertEqual((code, self.results), (reads.TESTS_FAILED, [('sim', 5, 1), ('sweep_a_f', 5, 1)]), said)
        self.install.chmod(0o755)
        (self.install / 'one').write_text('yes, one\n')
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, {'sim': sorted(NAMES), 'sweep': sorted(NAMES)}), said)

    def test_a_mark_reaches_every_binary_and_a_list_its_own(self):
        self.gate()
        with (self.lists / 'lib-sim.tsv').open('a') as sink:
            sink.write('install\tnone\n')
        _, said, ran = self.gate()
        self.assertEqual(ran, {'sim': sorted(NAMES)}, said)
        with (self.lists / 'always.tsv').open('a') as sink:
            sink.write(f'{self.SWEEP}\ttwo\ta guard\n')
        self.assertEqual(self.gate()[2], {'sim': sorted(NAMES), 'sweep': sorted(NAMES)})
        self.assertEqual(self.gate()[2], {'sim': ['guard'], 'sweep': ['two']})

    def test_what_a_scoped_gate_leaves_of_a_binary_is_neither_kept_nor_filed(self):
        for _ in range(2):
            _, said, ran = self.gate(skips=('two', 'guard'))
            self.assertEqual({name: len(tests) for name, tests in ran.items()}, {'sim': 4, 'sweep': 4}, said)
            self.assertIn('2 a unit of no whole gate', said)
        self.gate()
        self.assertEqual(self.gate(skips=('guard',))[2], {'sweep': sorted(set(NAMES) - {'guard'})})  # The marked one is out, and the rest whole.

    def test_a_whole_gate_holds_each_to_its_record_and_one_that_is_another_sets_every_store_aside(self):
        self.gate()
        code, said, ran = self.gate(whole=True)
        self.assertEqual((code, ran), (0, {'sim': sorted(NAMES), 'sweep': sorted(NAMES)}), said)
        self.assertIn('Kept: 2 units held to their records, what a whole gate says otherwise set aside, and none is another', said)
        self.assertEqual(self.gate()[2], {'sim': ['guard']})
        self.install.chmod(0o775)  # `turned` reads another file by it.
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: test-sweep_a_f, its 6 tests,: read file install other sha256:', said)
        self.assertTrue((self.room / 'kept-drift' / self.SWEEP / 'records.jsonl.gz').is_file())
        self.install.chmod(0o755)
        self.assertEqual(self.gate()[2], {'sim': sorted(NAMES), 'sweep': sorted(NAMES)})
        self.assertFalse((self.room / 'kept').exists())
        self.assertEqual(self.gate(whole=True)[0], kept.DRIFT)

    def test_a_verifier_s_own_run_is_no_miss_and_a_read_beside_it_is(self):
        """The first run of the real sweeps under the verifiers: 2,403 rows more, all the emulator's `uv` and Python."""
        self.gate()
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertRegex(said, r"2 units held to their records, .* and none is another; 2 rows more are the emulator's own run")
        with patch.object(kept, 'EMULATOR_RUN', {}):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('read absent home .cache/uv/emulated absent, which its record does not hold', said)

    def sweeps(self, sweeps='1', whole=False, **says):
        """`gate` over a home of its own, with one answer in the emulator's cache."""
        answer = self.room / 'home/Library/Caches/attrition/emu-cache/one.rows.gz'
        answer.parent.mkdir(parents=True, exist_ok=True)
        answer.exists() or answer.write_text('yes')
        for name in ('lib-sim', self.SWEEP):
            if 'cache' not in (listed := (self.lists / f'{name}.tsv').read_text()):
                (self.lists / f'{name}.tsv').write_text(f'{listed}cache\t**\n')
        (self.room / 'temp').mkdir(exist_ok=True)  # Or the home stands under it, and is `temp`.
        return self.gate(whole=whole, SWEEPS=sweeps, HOME=str(self.room / 'home'), TMPDIR=str(self.room / 'temp'), **says)

    def test_the_emulator_s_cache_is_forgiven_where_the_record_names_the_answer_and_nowhere_else(self):
        """Reader c's C1 (pass 1256): a sweep's record that named none of its cached answers was `none is another`."""
        self.assertEqual(self.sweeps()[0], 0)
        code, said, _ = self.sweeps(whole=True)
        self.assertEqual(code, 0, said)
        self.assertRegex(said, r"none is another; 4 rows more are the emulator's own run")  # Two of each: `uv`'s and the second asking.
        apart = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: told for key, told in apart(took).items() if key[1] != 'cache'}):
            (self.install / 'one').write_text('yes, and moved\n')
            self.assertEqual(self.sweeps()[2], {'sim': sorted(NAMES), 'sweep': sorted(NAMES)})
        code, said, _ = self.sweeps(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('its 6 tests,: read file cache emu-cache/one.rows.gz sha256:', said)
        self.assertIn('its 6 tests,: read stat cache emu-cache/one.rows.gz there', said)

    def test_a_cached_answer_the_record_only_asked_after_is_not_forgiven_its_reading(self):
        apart = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: told for key, told in apart(took).items() if key[:2] != ('file', 'cache')}):
            self.assertEqual(self.sweeps('asked')[0], 0)
        code, said, _ = self.sweeps('asked', whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('its 6 tests,: read file cache emu-cache/one.rows.gz sha256:', said)

    def test_the_emulator_s_rows_are_forgiven_one_way(self):
        """Reader c's C6, mutant 11 (pass 1256): no test asked it of a row the record holds and the run did not read."""
        self.assertEqual(self.sweeps('once')[0], 0)
        code, said, _ = self.sweeps('once', whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('did not read absent home .cache/uv/once absent, which its record holds', said)

    def test_the_marked_half_s_exit_is_the_binary_s_where_both_halves_ran(self):
        """Reader c's C6, mutant 19 (pass 1256): the first half's alone was exit 0 beside `1 failed`."""
        (self.install / 'guard').write_text('no\n')
        self.targets.pop()
        code, said, ran = self.gate()
        self.assertEqual((code, self.results, ran), (reads.TESTS_FAILED, [('sim', 5, 1)], {'sim': sorted(NAMES)}), said)

    def test_a_binary_whose_record_says_nothing_of_a_test_is_not_kept(self):
        """Reader e's E5 (pass 1256): 5 passed for 6, exit 0, and the sixth neither run nor named. Since item 5797 no such record is kept by."""
        self.gate()
        store = kept.Store(self.room / 'kept', self.SWEEP)
        (name, one), = store.read().items()
        store.write({name: one._replace(rows=[row for row in one.rows if row[:3] != ('verdict', 'test', 'two')])}, {}, {name})
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, {'sim': ['guard'], 'sweep': sorted(NAMES)}), said)
        self.assertEqual(self.gate()[2], {'sim': ['guard']})

    def test_a_binary_s_red_is_named_at_its_line(self):
        """A7 beside the library, where one process is a binary of thousands of tests and minutes."""
        class Killed(BaseException):
            """The gate's own end."""
        self.gate()
        self.install.chmod(0o757)
        with patch.object(kept.Keeper, 'came_to', side_effect=Killed), self.assertRaises(Killed):
            self.gate(whole=True)
        self.assertIn('turned', named_in(kept.Store(self.room / 'kept', 'lib-sim')))
        code, said, ran = self.gate()
        self.assertEqual((code, ran['sim']), (reads.TESTS_FAILED, sorted(NAMES)), said)

    def test_the_line_of_a_wait_costs_the_gate_s_readers_nothing(self):
        """A6: it is said from a thread of its own, in whatever the run is printing (`gate` drives `release_gate`'s readers)."""
        self.gate()
        (self.install / 'one').write_text('yes, and moved\n')
        held = [os.open(self.room / 'kept/test-sweep_a_f', os.O_RDONLY)]
        kept.fcntl.flock(held[0], kept.fcntl.LOCK_EX)

        def let_go():
            with contextlib.suppress(IndexError):  # Whoever comes second has nothing to close.
                os.close(held.pop())

        def says(*args, **how):
            print(*args, **how)
            if 'waits for' in args[0]:
                let_go()
        bound = threading.Timer(30, let_go)  # A gate that says nothing would hold this case for ever; none that speaks is timed.
        bound.start()
        self.addCleanup(bound.cancel)
        with patch.object(kept, 'WAIT_SAID', 0), patch.object(kept, 'print', says, create=True):
            code, said, _ = self.gate()
        self.assertEqual((code, self.results), (0, [('sim', 6, 0), ('sweep_a_f', 6, 0)]), said)
        self.assertRegex(said, r"(?m)^Kept: this gate waits for \S+/test-sweep_a_f, where another names a red or files; ")
        self.assertEqual(self.gate()[2], {'sim': ['guard']})

    def test_two_binaries_of_one_kind_and_name_stop_the_gate(self):
        """Reader c's C2 (pass 1256): they share a unit, and the second's green record kept the first, red."""
        twin = self.room / 'twin-0123'
        twin.write_bytes((self.built / 'fake').read_bytes() + b'twin')
        twin.chmod(0o755)
        self.targets.insert(1, (str(twin), dict(name='sweep_a_f', kind=['test'], src_path='crates/twin.rs')))
        with self.assertRaisesRegex(ValueError, 'two test binaries are named test-sweep_a_f'):
            self.gate()

    def test_a_test_that_should_panic_is_told_by_its_name(self):
        """Reader c's C4 (pass 1256): the verdict was unsaid, and the binary ran at every gate for good."""
        source = self.room / 'panics.c'
        source.write_text(BINARY.replace('printf("test %s ... %s\\n", name, red', 'printf("test %s%s ... %s\\n", name, strcmp(name, "two") ? "" : " - should panic", red'))
        self.assertNotEqual(source.read_text(), BINARY)
        subprocess.run(['/usr/bin/cc', '-O1', '-w', '-o', self.targets[1][0], source], check=True)
        self.gate()
        code, said, ran = self.gate()
        self.assertEqual((code, ran), (0, {'sim': ['guard']}), said)

    def test_a_library_that_ended_on_another_exit_than_its_tests_files_nothing(self):
        """`Keeper.void` (reader a's A5): the walk's readers one short, once every unit of it had come out
        green, beside a binary whose records are filed."""
        library = self.room / 'rondata-0123'
        library.write_bytes((self.built / 'fake').read_bytes())
        library.chmod(0o755)
        self.targets[0] = (str(library), dict(name='rondata', kind=['lib'], src_path='crates/rondata.rs'))
        (self.lists / 'lib-rondata.tsv').write_text((self.lists / 'lib-sim.tsv').read_text())
        store = kept.Store(self.room / 'kept')
        for came_to, many in ((runner.walks.INFRASTRUCTURE, 0), (0, 6)):
            with patch.object(runner, 'walk_ahead', return_value=(0, 'every')), \
                    patch.object(runner.walks, 'readers_said', return_value=(came_to, 'Walk: as said')), \
                    patch.object(runner, 'discover', side_effect=lambda _, *ignored: [] if ignored else list(NAMES)):
                code, said, _ = self.gate()
            self.assertEqual((code, len(store.read()), len(kept.Store(store.home, self.SWEEP).read())), (came_to, many, 1), said)

    def client_landing(self, marked=('guard',), moved=('client',), whole_seconds=None, first=None, **says):
        """Item 5789: a gate that files, over the client's binary first of Cargo's order, `sim` and the library, whose
        `marked` tests run always; then one with the binaries `moved` built anew. The second's `(exit, what it printed,
        the binaries beside the library in the order they ran)`, and `leases`, `{binary: [(seats, libtest's word for them, since, end), …]}`."""
        if not hasattr(self, 'at'):
            self.at = {}
            for name, kind in (('client', 'bin'), ('sim', 'lib'), ('rondata', 'lib')):
                binary = self.at[name] = self.room / f'{name}-4567'
                binary.write_bytes((self.built / 'fake').read_bytes() + name.encode())
                binary.chmod(0o755)
                (self.lists / f'{kind}-{name}.tsv').write_text((self.lists / 'lib-sim.tsv').read_text())
            self.targets = [(str(self.at[name]), dict(name=name, kind=[kind], src_path=f'crates/{name}.rs'))
                            for name, kind in (('client', 'bin'), ('sim', 'lib'), ('rondata', 'lib'))]
            (self.lists / 'always.tsv').write_text(''.join(
                f'{of}\t{name}\ta guard\n' for of, names in (('bin-client', ('guard',)), ('lib-sim', ('guard',)), ('lib-rondata', marked))
                for name in names))
            self.landing()
            if first:
                first()
        for name in moved:
            anew = self.at[name].with_name('anew')  # Of another inode, as Cargo lays one: macOS kills a program written to where it ran.
            anew.write_bytes(self.at[name].read_bytes() + b'another')
            anew.chmod(0o755)
            anew.replace(self.at[name])
        return self.landing(whole_seconds, **says)

    def landing(self, whole_seconds=None, outlasts=False, then=None, **says):
        def late(_sig, _frame):
            raise TimeoutError('the release step hung on its lane')
        self.leases, begun, real = {name: [] for name in self.at}, set(), runner.monitored_command

        def monitored(command, *args, **kwargs):
            began, words = time.monotonic(), list(map(str, command))
            of = next(name for name in self.at if str(self.at[name]) in words)
            begun.add(of)
            if of == 'rondata':
                args[0].write('\nrunning its tests\n')  # Libtest's banner, on which the lane starts beside the pool.
                args[0].flush()
            code = real(command, *args, **kwargs)
            while of == 'rondata' and outlasts and 'client' not in begun and time.monotonic() < began + 5:
                time.sleep(0.05)  # The pool stands open for as long as the client is not seen to start under it.
            if of == 'rondata' and then:
                then()
            self.leases[of].append((int(words[words.index('--cpu') + 1]), [word for word in words if word.startswith('--test-threads=')],
                                    began, time.monotonic()))
            return code
        previous = signal.signal(signal.SIGALRM, late)
        signal.alarm(60)
        try:
            with patch.object(runner, 'whole_gate_seconds', return_value=whole_seconds or {}), \
                    patch.object(runner, 'monitored_command', monitored), patch.object(runner, 'load_groups', return_value={}):
                code, said, _ = self.gate(**says)
        finally:
            signal.alarm(0)
            signal.signal(signal.SIGALRM, previous)
        lanes = json.loads((self.room / f'gate-{self.gates}/out/lanes.json').read_text())
        return code, said, [row['name'] for row in lanes['side']]

    def test_a_kept_library_s_client_is_given_eight_and_stands_last(self):
        code, said, order = self.client_landing(outlasts=True)  # The lane comes to its client first, and waits.
        self.assertEqual((code, order), (0, ['sim', 'client']), said)
        self.assertEqual([(seats, threads) for seats, threads, *_ in self.leases['client']], [(8, ['--test-threads=8'])] * 2)
        self.assertRegex(said, r"; the client last, \d+\.\d s in wait of the library's pool and then 8 wide\n")
        self.assertGreaterEqual(min(since for *_, since, _ in self.leases['client']), max(end for *_, end in self.leases['rondata']))

    def test_where_nothing_of_the_library_is_kept_the_client_is_as_it_was(self):
        for moved in ('client', 'rondata'), ('rondata',):
            with self.subTest(moved=moved):
                code, said, order = self.client_landing(moved=moved)
                self.assertEqual((code, order), (0, ['client', 'sim']), said)
                self.assertEqual({seats for seats, *_ in self.leases['client']}, {4})
                self.assertNotIn('the client last', said)
                self.assertNotIn('the client not put last', said)

    def test_a_pool_with_more_left_than_the_eight_seats_save_is_not_waited_for(self):
        """One marked test of the library that takes ten minutes: beside it the client on four is over first."""
        code, said, order = self.client_landing(whole_seconds={'guard': 600.0})
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertEqual({seats for seats, *_ in self.leases['client']}, {4})
        self.assertRegex(said, r"Release lanes: .*; the client not put last: the library's pool had 600\.0 s left and it waits for 40 at the "
                               r"most \(1 of the pool's 1 tests timed by a whole gate\)\n")

    def test_the_pool_s_longest_unit_is_waited_for_and_not_its_share_of_the_seats(self):
        """Pass 1258's E4: a test of 300 s alone read as 37.5 of the pool's, and the client stood five minutes behind it."""
        code, said, order = self.client_landing(whole_seconds={'guard': 300.0})
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertIn("the library's pool had 300.0 s left and it waits for 40 at the most", said)

    def test_what_a_pool_has_left_is_the_longer_of_its_longest_unit_and_its_seats_time(self):
        """Pass 1258's E11: the width, the division and the limit stood on no test."""
        for units, seconds in (([(1, 300.0)], 300.0), ([(8, 60.0)], 60.0), ([(8, 30.0), (8, 30.0)], 60.0), ([(1, 30.0)] * 8, 30.0),
                               ([(1, 30.0)] * 16, 60.0), ([(8, 5.0), (1, 24.0), (1, 24.0)], 24.0), ([], 0.0)):
            with self.subTest(units=units):
                self.assertEqual(runner.pool_left(units, 8), seconds)
        for seconds, short in (40.0, True), (40.1, False):
            lane = runner.Beside()
            lane.left = (seconds, 1, 1)
            self.assertIs(lane.short, short)

    def test_the_pool_s_last_reader_and_a_test_of_no_seconds_are_of_what_it_has_left(self):
        """Pass 1258's E11, the sum's two others: 0 for either was a short pool."""
        with patch.object(runner, 'LAST', ('two',)):
            code, said, order = self.client_landing(marked=('two',), whole_seconds={'two': 60.0})
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertIn("the library's pool had 60.0 s left", said)
        with patch.object(runner, 'weights', return_value={}):
            code, said, order = self.client_landing(whole_seconds={'one': 50.0, 'lists': 50.0})  # Theirs is the median.
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertIn("the library's pool had 50.0 s left", said)

    def test_the_others_fill_the_client_s_wait_which_holds_no_seat(self):
        """Pass 1258's E11: `sim` waiting for the pool too, and the lane that told its seats to nobody, were green."""
        real, lanes, claims, sim = runner.run_beside, [], {}, threading.Event()

        def beside(executable, target, *args):
            lanes[:] = [one for one in args if isinstance(one, runner.Beside)]
            claims[target['name']] = lanes[0].claim()[1]
            try:
                return real(executable, target, *args)
            finally:
                if target['name'] == 'sim':
                    sim.set()

        def pool_stands():
            """The pool's one process ends once `sim` has, which so ran beside it."""
            claims['sim beside the pool'] = sim.wait(20)
            claims['waiting'] = lanes[0].claim()[1]
        self.client_landing()
        with patch.object(runner, 'run_beside', beside):
            code, said, order = self.client_landing(then=pool_stands)
        self.assertEqual((code, order), (0, ['sim', 'client']), said)
        self.assertEqual(claims, {'sim': 4, 'sim beside the pool': True, 'waiting': 0, 'client': 8})

    def test_a_pool_that_reads_as_long_for_want_of_a_whole_gate_s_seconds_says_so(self):
        """The drain of 2026-12-31: a rig had taken the seconds, one test stood at 272 s in the profile
        of October, and the gate's log said nothing of an order that did not fire."""
        with patch.object(runner, 'weights', side_effect=lambda names, *_: dict.fromkeys(names, 600.0)):
            code, said, order = self.client_landing(whole_seconds={'a test the pool does not run': 1.0})
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertIn("; the client not put last: the library's pool had 600.0 s left and it waits for 40 at the most "
                      "(0 of the pool's 1 tests timed by a whole gate)\n", said)

    def test_a_kept_client_s_marked_tests_wait_for_nothing(self):
        code, said, order = self.client_landing(moved=())
        self.assertEqual((code, order), (0, ['client', 'sim']), said)
        self.assertEqual([seats for seats, *_ in self.leases['client']], [4])
        self.assertIn('; the client not put last: its own record is kept\n', said)

    def test_a_pool_that_never_opens_holds_no_client(self):
        """Every unit of the library replays: no lease of the pool is there to close."""
        code, said, order = self.client_landing(marked=())
        self.assertEqual((code, order, self.leases['rondata']), (0, ['sim', 'client'], []), said)
        self.assertEqual({seats for seats, *_ in self.leases['client']}, {8})

    def test_a_pool_that_closed_before_the_lane_came_to_the_client_holds_it_no_longer(self):
        real, closed = runner.run_beside, []

        def beside(executable, target, *args):
            if target['name'] == 'sim':
                lane = next(one for one in args if isinstance(one, runner.Beside))
                closed.append(lane.closed.wait(20))
            return real(executable, target, *args)
        self.client_landing()
        with patch.object(runner, 'run_beside', beside):
            code, said, order = self.client_landing()
        self.assertEqual((code, order, closed), (0, ['sim', 'client'], [True]), said)

    def test_a_red_of_the_library_s_leaves_the_client_its_turn(self):
        code, said, order = self.client_landing(first=lambda: (self.install / 'guard').write_text('no\n'))
        self.assertEqual((code, order), (reads.TESTS_FAILED, ['sim', 'client']), said)

    def test_a_pool_that_was_stopped_leaves_no_client_waiting_and_none_starts(self):
        def broken(*_args, **_how):
            time.sleep(1)  # The lane has come to its client, which waits.
            raise OSError('no process can be started')

        self.client_landing()
        with patch.object(runner, 'run_one', broken), self.assertRaisesRegex(OSError, 'no process can be started'):
            self.client_landing()
        self.assertEqual(self.leases['client'], [])
        with patch.object(runner, 'run_one', side_effect=lambda _binary, name, *_args, **_how: (
                time.sleep(1), os.kill(os.getpid(), signal.SIGINT), time.sleep(0.2),
                dict(name=name, success=False, exit=130, user=0, system=0, log=''))[-1]):
            code, said, order = self.client_landing()
        self.assertEqual((code, self.leases['client']), (130, []), said)

    def test_a_lane_whose_thread_is_slow_to_end_is_not_a_stop(self):
        """Item 5795, once in 107 cases on a busy host: every test green, and exit 130. The lane had said its last
        word and its thread still stood, which the step took for a lane that nobody would let go."""
        class Slow(runner.queue.Queue):
            def put(self, item, *how, **named):
                super().put(item, *how, **named)
                if item is None:
                    time.sleep(1)  # The thread stands for as long, its word said.
        with patch.object(runner.queue, 'Queue', Slow):
            code, said, _ = self.gate()
        self.assertEqual(code, 0, said)

    def test_a_stop_and_an_error_while_the_client_waits_start_no_client_and_the_line_says_so(self):
        """Pass 1258's E10: it was `and then 4 wide`, the width of `sim`. The case above ends its pool before the lane
        has begun, since a process that prints no banner lets no lane start; here the client is seen to wait."""
        real, waits = runner.Beside.last, threading.Event()

        def last(lane, at):
            real(lane, at)
            wait = lane.closed.wait
            lane.closed.wait = lambda *how: (waits.set(), wait(*how))[1]

        def ends(how):
            self.assertTrue(waits.wait(20))
            how()

        def broken():
            raise OSError('no process can be started')
        self.client_landing()
        with patch.object(runner.Beside, 'last', last):
            code, said, order = self.client_landing(then=lambda: ends(lambda: os.kill(os.getpid(), signal.SIGINT)))
            self.assertEqual((code, order, self.leases['client']), (130, ['sim'], []), said)
            self.assertRegex(said, r"; the client last, \d+\.\d s in wait of the library's pool, and not started\n")
            waits.clear()
            with self.assertRaisesRegex(OSError, 'no process can be started'):
                self.client_landing(then=lambda: ends(broken))
        self.assertEqual(self.leases['client'], [])

    def test_the_width_is_no_key_of_a_record(self):
        """Recorded on four seats and kept where it would have eight, and the other way about."""
        self.client_landing(moved=())
        self.assertEqual([seats for seats, *_ in self.leases['client']], [4])
        code, said, _ = self.client_landing()
        self.assertEqual([seats for seats, *_ in self.leases['client']], [8, 8], said)
        for moved in (), ('rondata',):
            code, said, _ = self.client_landing(moved=moved)
            self.assertEqual((code, [seats for seats, *_ in self.leases['client']]), (0, [4]), said)  # The marked one alone.

    def test_a_record_whose_row_moved_is_no_miss_and_one_that_can_never_be_held_is(self):
        """Of one unit: the library's rule, that some of hundreds is held, would be red at each moved document."""
        self.gate()
        (self.install / 'one').write_text('yes, another\n')
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        code, said, _ = self.gate(whole=True, RON_NEW='1')
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: records of test-sweep_a_f stand for 1 units and none was held to one', said)

    def test_a_binary_whose_record_was_held_to_nothing_is_named(self):
        """Reader c's C3 (a) (pass 1256): three whole gates in a row held the sweep to nothing, and none said its name."""
        self.gate()
        code, said, _ = self.gate(whole=True)
        self.assertNotIn('held to nothing', said)
        with open(self.targets[0][0], 'ab') as sink:
            sink.write(b'another')
        for n in range(2):
            (self.install / 'one').write_text(f'yes, {n}\n')
            code, said, _ = self.gate(whole=True)
            self.assertEqual(code, 0, said)
            self.assertIn('Kept: held to nothing: lib-sim (another binary), test-sweep_a_f (a row the host answers otherwise: file install one)', said)

    def test_a_unit_kept_on_another_binary_than_the_one_held_was_not_held(self):
        """Reader e's E1 (pass 1260, `rig_since.py`): kept on X, filed anew on Y, and the whole gate said that X's keeping was held."""
        self.gate()
        self.assertIn('Kept: 2 of 3 units were not run', self.gate()[1])
        with open(self.targets[0][0], 'ab') as sink:
            sink.write(b'another')
        self.gate()
        self.gate()  # Kept on both by now.
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn('Kept: of 3 units kept since the last whole gate 2 were held to their records; kept on a binary no whole gate ran since: '
                      'lib-sim, its 5 tests,\n', said)
        self.assertEqual(column(self.room, said, True), '2/3')
        self.assertNotIn('kept since', self.gate(whole=True)[1])

    def test_a_unit_kept_by_the_tools_of_before_says_no_binary_and_was_not_held(self):
        self.gate()
        self.gate()
        since = kept.Store().since
        since.write_text(''.join('\t'.join(line.split('\t')[:3]) + '\n' for line in since.read_text().splitlines()))
        self.gate()
        (self.install / 'one').write_text('yes, and moved\n')
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertIn(f'Kept: of 4 units kept since the last whole gate 0 were held to their records; not lib-sim, its 5 tests,, {self.SWEEP}, its 6 tests,; '
                      f'kept on a binary nobody knows: lib-sim, its 5 tests,, {self.SWEEP}, its 6 tests,\n', said)
        self.assertEqual(column(self.room, said, True), '0/4')

    def test_a_binary_whose_every_test_is_marked_is_not_named_as_held_to_nothing(self):
        """Reader e's E2 (pass 1260): `test-app (no green record)` at every whole gate for ever, in the line that is to be read the day it names another."""
        (self.lists / 'always.tsv').write_text('lib-sim\tguard\ta guard\n' + ''.join(f'{self.SWEEP}\t{name}\ta guard\n' for name in NAMES))
        self.gate()
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, 0, said)
        self.assertNotIn('held to nothing', said)
        (self.install / 'one').write_text('yes, another\n')
        self.assertIn('Kept: held to nothing: lib-sim (a row the host answers otherwise: file install one)\n', self.gate(whole=True)[1])

    def test_a_red_beside_the_library_is_told_by_a_run_too(self):
        """Reader b's H7 (pass 1258): `turned` asks for no verifier and its neighbours in the one process do. A gate kept it `ok`; the whole
        gate after it was 101, and said a verifier's red."""
        self.gate()
        self.install.chmod(0o757)
        self.assertEqual(self.gate()[::2], (0, {'sim': ['guard']}))
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        for of in ('lib-sim, its 5 tests,', f'{self.SWEEP}, its 6 tests,'):
            self.assertIn(f'Kept red: {of}: turned: its record says ok and it is FAILED, and FAILED run once more with RON_VERIFY_EMU, RON_VERIFY_ORACLE', said)
        shutil.rmtree(self.room / 'kept-drift')
        self.install.chmod(0o755)
        self.gate()
        self.install.chmod(0o754)
        code, said, _ = self.gate(whole=True)
        self.assertEqual(code, reads.TESTS_FAILED, said)
        for of in ('lib-sim, its 5 tests,', f'{self.SWEEP}, its 6 tests,'):
            self.assertIn(f"Kept: {of}: asks: FAILED where its record says ok, and green run once more", said)
        self.assertFalse((self.room / 'kept-drift').exists())
        self.assertEqual(self.gate()[::2], (0, {'sim': sorted(NAMES), 'sweep': sorted(NAMES)}))

    def test_a_row_that_moved_under_the_run_waives_no_other_of_a_binary_s_one_record(self):
        """Reader c's C3 (b) (pass 1256): `two` written after the replay, and a record that names no `one` was exit 0."""
        whole = reads.told_apart
        with patch.object(reads, 'told_apart', lambda took: {key: told for key, told in whole(took).items() if key[2] != 'one'}):
            self.gate()
        with Library.moving(self, 'two', at='ask'):
            code, said, _ = self.gate(whole=True)
        self.assertEqual(code, kept.DRIFT, said)
        self.assertIn('Kept red: test-sweep_a_f, its 6 tests,: read file install one sha256:', said)
        self.assertNotIn('install two sha256', said)

    def test_a_binary_that_said_other_tests_than_it_was_asked_is_red(self):
        """The two halves are the whole by the names the loader gives, or the binary is no pass."""
        with patch.object(runner, 'discover', lambda binary: [*NAMES, 'nobody']):
            code, said, _ = self.gate()
        self.assertEqual(code, 125)
        self.assertIn('was asked for 6 tests and said 5', said)
        for skips in (), ('two',), ('guard',), NAMES:
            mine = runner.halves('lib-sim', NAMES, skips)
            self.assertEqual(sorted(test for half in mine for test in half.tests), sorted(set(NAMES) - set(skips)))


if __name__ == '__main__':
    unittest.main()
