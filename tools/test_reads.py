"""Tests of tools/reads.py: each way a run reads the host, red when no list holds it."""
import gzip
import hashlib
import os
import re
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
import unittest.mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kept  # noqa: E402
import reads  # noqa: E402

# Entered by the recorder: neither Apple's own nor hardened.
PYTHON = os.path.realpath(sys.executable)


@unittest.skipUnless(sys.platform == 'darwin', 'the recorder is a dyld library')
class Recorded(unittest.TestCase):
    """The recorder in a real process, its rows judged against a list."""

    def setUp(self):
        room = tempfile.TemporaryDirectory()
        self.addCleanup(room.cleanup)
        self.room = Path(os.path.realpath(room.name))
        self.home = self.room / 'home'
        (self.home / 'ron-data').mkdir(parents=True)
        self.lists = self.room / 'lists'
        self.lists.mkdir()
        self.data = self.home / 'ron-data/told.txt'
        self.data.write_text('told\n')
        (self.lists / 'always.tsv').write_text('')

    def empty(self):
        (self.lists / 'lib-x.tsv').write_text('')
        return self.lists

    def run_script(self, script, listed='', marked='', tests=('one',), program=None, code=0, beside=(), asked='env\t*\n', **given):
        """`script`'s exit under the gate's judge, and what the judge said of
        `ron-data`, the variables and the children: Python's own reads of its
        library are the stand-in's and no test's. `beside` are the scripts of
        the run's other processes, each done before this one starts."""
        (self.lists / 'lib-x.tsv').write_text('above\t*\npath\t*\nhost\t**\nhome\t**\ntree\t**\ntemp\t**\n'
                                              'child\tPython\n' + asked + listed)
        (self.lists / 'always.tsv').write_text(marked)
        raw = self.room / 'x.rows'
        raw.unlink(missing_ok=True)
        # A gate runs this file with its own variables set, its verifiers' too.
        bare = {name: value for name, value in os.environ.items() if not name.startswith(reads.ENV_PREFIXES)}
        environ = {**bare, 'HOME': str(self.home), 'RON_INSTALL': str(self.room / 'install'), **given}
        others = []
        for number, other in enumerate(beside):
            others.append(self.room / f'beside-{number}.rows')
            others[-1].unlink(missing_ok=True)
            subprocess.run(reads.recorded([PYTHON, '-I', '-S', '-c', other], others[-1]), env=environ, check=True)
        ran = subprocess.run(reads.recorded(program or [PYTHON, '-I', '-S', '-c', script], raw, 'lib-x', environ, self.lists), env=environ,
                             capture_output=True, text=True)
        self.assertEqual(ran.returncode, code, ran.stderr)
        red, said = reads.settle('lib-x', [raw, *others], self.room / 'x.tsv.gz', tests, environ, lists=self.lists,
                                 code=ran.returncode, said_by=reads.told(ran.stdout.splitlines()))
        self.record = gzip.decompress((self.room / 'x.tsv.gz').read_bytes()).decode()
        self.environ = environ
        return red, '\n'.join(said)

    def test_an_undeclared_file_is_red_and_a_declared_one_is_not(self):
        script = f'open({str(self.data)!r}).read()'
        red, said = self.run_script(script)
        self.assertEqual(red, reads.RED)
        self.assertIn('reads ron-data\ttold.txt', said)
        red, said = self.run_script(script, listed='ron-data\ttold.txt\n')
        self.assertEqual(red, 0, said)
        self.assertRegex(self.record, r'(?m)^file\tron-data\ttold.txt\tsha256:[0-9a-f]{64}$')

    def test_a_file_that_is_not_there_is_red_however_it_is_asked(self):
        gone = str(self.home / 'ron-data/absent.txt')
        for script in (f'import os; os.path.exists({gone!r})',
                       f'try: open({gone!r})\nexcept OSError: pass'):
            red, said = self.run_script(script)
            self.assertEqual(red, reads.RED)
            self.assertIn('finds absent) ron-data\tabsent.txt', said)
        self.assertEqual(self.run_script(script, listed='ron-data\tabsent.txt\n')[0], 0)
        self.assertIn('absent\tron-data\tabsent.txt\tabsent\n', self.record)

    def test_a_directory_listed_is_red_and_its_names_are_in_the_record(self):
        script = f'import os; os.listdir({str(self.data.parent)!r})'
        red, said = self.run_script(script)
        self.assertEqual(red, reads.RED)
        self.assertIn('lists ron-data\t.', said)
        self.assertEqual(self.run_script(script, listed='ron-data\t.\n')[0], 0)
        before = self.record
        (self.data.parent / 'more').write_text('')
        self.run_script(script, listed='ron-data\t.\n')
        self.assertNotEqual(before, self.record)

    def test_a_child_s_read_is_red_through_a_child_of_its_own(self):
        inner = f'open({str(self.data)!r}).read()'
        middle = f'import subprocess,sys; subprocess.run([{PYTHON!r},"-I","-S","-c",{inner!r}],check=True)'
        script = f'import subprocess; subprocess.run([{PYTHON!r},"-I","-S","-c",{middle!r}],check=True)'
        listed = f'child\t{os.path.basename(PYTHON)}\n'
        red, said = self.run_script('import ctypes; ctypes.CDLL(None).pthread_setname_np(b"one"); ' + script,
                                    listed=listed)
        self.assertEqual(red, reads.RED)
        self.assertIn('`one` reads ron-data\ttold.txt', said)
        self.assertEqual(self.run_script(script, listed=listed + 'ron-data\ttold.txt\n')[0], 0)

    def test_a_child_that_cannot_be_seen_is_red_unless_its_test_runs_always(self):
        # The thread is named as libtest names a test's.
        script = ('import ctypes,subprocess; ctypes.CDLL(None).pthread_setname_np(b"one"); '
                  'subprocess.run(["/bin/cat","/etc/hosts"],check=True,stdout=subprocess.DEVNULL)')
        red, said = self.run_script(script, listed='opaque\tcat\n')
        self.assertEqual(red, reads.RED)
        self.assertIn('`one` starts `cat`, whose reads cannot be seen', said)
        marked = 'lib-x\tone\tstarts cat\n'
        self.assertEqual(self.run_script(script, listed='opaque\tcat\n', marked=marked)[0], 0)
        self.assertEqual(self.run_script(script, listed='child\tcat\n', marked=marked)[0], reads.RED)

    def test_an_apple_program_s_read_is_not_caught_and_the_child_is_named(self):
        """What the recorder cannot do, held: the file is read, by Apple's
        `python3` or by a child of Apple's shell that could itself have been
        entered, no row has it, and the program is `opaque` in its place."""
        read = f'open({str(self.data)!r}).read()'
        shell = f'{PYTHON} -I -S -c "$0"; exit $?'
        for program, command in (('python3', ['/usr/bin/python3', '-c', read]), ('sh', ['/bin/sh', '-c', shell, read])):
            with self.subTest(program):
                red, said = self.run_script(f'import subprocess; subprocess.run({command!r},check=True)')
                self.assertEqual(red, reads.RED)
                # The script itself is the run's argument.
                rows = [line for line in self.record.splitlines() if not line.startswith('selection\t')]
                self.assertNotIn('told.txt', '\n'.join(rows) + said)
                self.assertIn(f'starts `{program}`, whose reads cannot be seen', said)
                self.assertIn(f'opaque\topaque\t{program}\t-\n', self.record)

    def test_a_green_run_leaves_its_record_alone_and_a_red_one_its_rows_too(self):
        raw = self.room / 'x.rows'
        (self.lists / 'lib-x.tsv').write_text('tree\ta\n')
        environ = {**os.environ, 'HOME': str(self.home)}
        with unittest.mock.patch.object(reads, 'LISTS', self.lists), \
                unittest.mock.patch.object(reads, 'unseen', return_value=[]):
            for name, code in (('a', 0), ('b', reads.RED)):
                raw.write_text('start\t1\t0\t\t61\nabsent\t1\t-\t\t' + f'{reads.ROOT}/{name}'.encode().hex() + '\n')
                self.assertEqual(reads.judged('lib-x', PYTHON, raw, self.room / 'x.tsv.gz', [], environ, 0)[0], code)
                self.assertFalse(raw.exists())
                self.assertEqual((self.room / 'x.rows.gz').exists(), code == reads.RED)
        self.assertEqual(len(reads.rows(self.room / 'x.rows.gz')), 2)

    def test_a_recorder_that_did_not_load_is_an_infrastructure_exit(self):
        raw = self.room / 'none.rows'
        for left in (None, ''):
            if left is not None:
                raw.write_text(left)
            code, said = reads.judged('lib-x', PYTHON, raw, self.room / 'x.tsv.gz', ['one'], dict(os.environ), 0)
            self.assertEqual(code, 125, said)
            self.assertFalse((self.room / 'x.tsv.gz').exists())

    def built(self, name, source, *flags):
        """A C program or library of `source`, entered by the recorder as a test binary is."""
        text = self.room / f'{name}.c'
        text.write_text(source)
        subprocess.run(['/usr/bin/cc', *flags, '-o', str(self.room / name), str(text)], check=True)
        return self.room / name

    def test_a_library_dyld_loads_is_red_and_its_bytes_are_in_the_record(self):
        """D1: the emulator is one, and `dlopen` opens it inside dyld."""
        library = self.data.parent / 'libemu.dylib'
        for number, declared in ((1, ''), (1, 'ron-data\tlibemu.dylib\n'), (2, 'ron-data\tlibemu.dylib\n')):
            self.built('libemu.dylib', f'int emu(void) {{ return {number}; }}', '-dynamiclib').replace(library)
            before = getattr(self, 'record', '')
            red, said = self.run_script(f'import ctypes; ctypes.CDLL({str(library)!r})', listed=declared)
            self.assertEqual(red, 0 if declared else reads.RED, said)
            self.assertEqual('loads ron-data\tlibemu.dylib' in said, not declared, said)
            self.assertRegex(self.record, r'(?m)^library\tron-data\tlibemu.dylib\tsha256:[0-9a-f]{64}$')
        row = [line for line in self.record.splitlines() if 'libemu' in line]
        self.assertNotEqual(row, [line for line in before.splitlines() if 'libemu' in line])
        gone = str(self.data.parent / 'libgone.dylib')
        red, said = self.run_script(f'import ctypes\ntry: ctypes.CDLL({gone!r})\nexcept OSError: pass')
        self.assertIn('finds absent) ron-data\tlibgone.dylib', said)

    # Group 1: what kept a verdict from being kept at all.

    def test_a_read_that_was_refused_is_red_and_keys_nothing(self):
        """D2: a test takes a refusal for "missing, skipping"."""
        self.data.chmod(0)
        script = f'try: open({str(self.data)!r})\nexcept PermissionError: print("missing, skipping")'
        red, said = self.run_script(script, listed='ron-data\ttold.txt\n')
        self.assertEqual(red, reads.RED)
        self.assertIn('is refused (errno 13) ron-data/told.txt', said)
        red, said = self.run_script(script, listed='refused\tron-data/told.txt\n')
        self.assertEqual(red, 0, said)
        self.assertIn('refused\trefused\tron-data/told.txt\trefused\n', self.record)
        self.assertRegex(self.record, r'(?m)^unkept\trun\trefused\t1$')

    def test_a_refusal_for_want_of_descriptors_is_red(self):
        """D2: under load the file stands and may be read, and a test skips."""
        script = ('import resource\nresource.setrlimit(resource.RLIMIT_NOFILE, (3, 3))\n'
                  f'try: open({str(self.data)!r})\nexcept OSError: pass')
        red, said = self.run_script(script, listed='ron-data\ttold.txt\n')
        self.assertIn('is refused (errno 24) ron-data/told.txt', said)
        self.assertEqual(red, reads.RED)

    def test_a_file_the_run_made_and_may_not_open_is_red_too(self):
        own = str(self.data.parent / 'own')
        script = (f'import os\nopen({own!r},"w").close(); os.chmod({own!r},0)\n'
                  f'try: open({own!r})\nexcept PermissionError: pass')
        self.assertIn('is refused (errno 13) ron-data/own', self.run_script(script)[1])

    ASKS = ('#include <stdlib.h>\n#include <stdio.h>\n#include <string.h>\n'
            'int main(void) { const char *v = getenv("RON_SHARE_WALKS"); return !v || strcmp(v, "on"); }\n')

    def test_a_variable_s_value_is_the_one_the_process_was_given(self):
        """D3: the runner sets more after the environment it judges with."""
        asks = self.built('asks', self.ASKS)
        self.run_script('', program=['/usr/bin/env', 'RON_SHARE_WALKS=on', 'RON_TEST_CPU=8', *self.entered(asks)])
        for kind, name, value in (('env\tenv', 'RON_SHARE_WALKS', 'on'), ('width\trun', 'RON_TEST_CPU', '8')):
            told = hashlib.sha256(value.encode()).hexdigest()
            self.assertIn(f'{kind}\t{name}\tsha256:{told}\n', self.record)
        self.assertNotIn('RON_SHARE_WALKS\tunset', self.record)

    def test_a_row_another_process_of_the_run_left_is_no_input(self):
        """Item 5780: red on 1,533 of them at a whole gate, which reads what its own tests leave."""
        rows = self.home / 'ron-data/windows'
        rows.mkdir(parents=True)
        other = f'open({str(rows / "a.row")!r},"w").write("left by another")'
        script = (f'import os; os.getenv("RON_WINDOW_ROWS"); open({str(rows / "a.row")!r}).read(); '
                  f'os.path.exists({str(rows / "b.row")!r})')
        self.assertEqual(self.run_script(script, beside=[other])[0], reads.RED)
        red, said = self.run_script(script, beside=[other], RON_WINDOW_ROWS=str(rows))
        self.assertEqual(red, 0, said)
        self.assertNotIn('\tron-data\t', self.record)
        self.assertIn('env\tenv\tRON_WINDOW_ROWS\tset\n', self.record)
        apart, _ = self.run_script(script, beside=[other], RON_WINDOW_ROWS=str(rows / 'other'))
        self.assertEqual(apart, reads.RED)

    def entered(self, program):
        return reads.recorded([program], self.room / 'x.rows')

    def test_a_variable_the_run_set_for_itself_is_no_input_and_a_changed_one_is_broken(self):
        """D3: an answer that is not what the process was given."""
        for how, broken in (('setenv("RON_SHARE_WALKS", "on", 1);', False),
                            ('static char on[] = "RON_SHARE_WALKS=on"; char ***e = _NSGetEnviron();'
                             'for (char **at = *e; *at; at++) if (!strncmp(*at, "RON_SHARE_WALKS=", 16)) *at = on;', True)):
            own = self.built('own', '#include <crt_externs.h>\n' + self.ASKS.replace('{ const', '{ ' + how + ' const'))
            with self.subTest(how):
                if broken:
                    with self.assertRaisesRegex(reads.Broken, 'RON_SHARE_WALKS'):
                        self.run_script('', program=[own], RON_SHARE_WALKS='off')
                else:
                    self.run_script('', program=[own], RON_SHARE_WALKS='off')
                    self.assertIn(f'env\tenv\tRON_SHARE_WALKS\tsha256:{hashlib.sha256(b"off").hexdigest()}\n', self.record)
                    self.assertNotIn(hashlib.sha256(b'on').hexdigest(), self.record)

    def test_a_record_judged_in_another_environment_is_broken(self):
        """D3: the roots a path is placed under are the process's own."""
        asks = self.built('asks', self.ASKS)
        with self.assertRaisesRegex(reads.Broken, 'RON_INSTALL'):
            self.run_script('', program=['/usr/bin/env', 'RON_INSTALL=/elsewhere', *self.entered(asks)], code=1)

    def test_a_program_found_along_path_is_the_one_found_and_the_places_before_it(self):
        """D4: another `tool` put earlier on `PATH` is another run."""
        first, second = self.room / 'first', self.room / 'second'
        for number, at in ((0, second), (7, first)):
            at.mkdir()
            self.built('tool', f'int main(void) {{ return {number}; }}').replace(at / 'tool')
            if at is second:
                asks = self.built('spawns', '#include <spawn.h>\n#include <sys/wait.h>\nextern char **environ;\n'
                                  'int main(void) { pid_t p; int s; char *a[] = {"tool", 0};\n'
                                  'if (posix_spawnp(&p, "tool", 0, 0, a, environ)) return 9;\n'
                                  'waitpid(p, &s, 0); return WEXITSTATUS(s); }\n')
            path = f'{first}:{second}:/usr/bin:/bin'
            red, said = self.run_script('', program=[asks], code=number, listed='child\ttool\n', PATH=path)
            self.assertEqual(red, 0, said)
            self.assertRegex(self.record, rf'(?m)^stat\tpath\ttool\t{at}/tool stamp:\d+:[\d.]+:\d+:[\d.]+$')
            self.assertEqual(f'absent\tpath\ttool\t{first}/tool absent\n' in self.record, at is second)

    def test_a_file_looked_for_over_the_tree_is_a_row_a_directory(self):
        """D4: `uv` reads the first `pyproject.toml` over the tree there is."""
        above = [str(up / 'no-such-5778.toml') for up in list(reads.ROOT.parents)[:3]]
        self.run_script(f'import os; [os.path.exists(p) for p in {above!r}]')
        for path in above:
            self.assertIn(f'absent\tabove\tno-such-5778.toml\t{path} absent\n', self.record)

    # Group 2: a read by another way in.

    def test_an_exec_in_place_of_an_apple_program_is_opaque(self):
        """D5: the pid has the `start` of what it was."""
        read = str(self.data)
        spawn = ('import ctypes; ctypes.CDLL(None).pthread_setname_np(b"one")\n'
                 'import os,subprocess\n')
        inner = f'import os; os.execv("/bin/cat", ["cat", {read!r}])'
        for script in (f'os.execv("/bin/cat", ["cat", {read!r}])',
                       f'subprocess.run([{PYTHON!r},"-I","-S","-c",{inner!r}],check=True)',
                       f'os.posix_spawn("/bin/cat", ["cat", {read!r}], os.environ, setpgroup=0); os.wait()'):
            with self.subTest(script):
                red, said = self.run_script(spawn + script, listed=f'child\tcat\nchild\t{os.path.basename(PYTHON)}\n')
                self.assertEqual(red, reads.RED)
                self.assertIn('`one` starts `cat`, whose reads cannot be seen', said)

    SETEXEC = ('#include <spawn.h>\n#include <unistd.h>\nextern char **environ;\n'
               'int main(int c, char **v) { posix_spawnattr_t t; posix_spawnattr_init(&t);\n'
               'posix_spawnattr_setflags(&t, POSIX_SPAWN_SETEXEC);\n'
               'return c < 2 || posix_spawn(0, v[1], 0, &t, v + 1, environ); }\n')

    def test_a_spawn_that_replaces_its_caller_is_a_child(self):
        """D5: it never returns, so its row is written before it."""
        turns = self.built('turns', self.SETEXEC)
        red, said = self.run_script('', program=[turns, '/bin/cat', self.data])
        self.assertIn('starts `cat`, whose reads cannot be seen', said)
        read = f'open({str(self.data)!r}).read()'
        red, said = self.run_script('', program=[turns, PYTHON, '-I', '-S', '-c', read],
                                    listed=f'child\t{os.path.basename(PYTHON)}\n')
        self.assertNotIn('cannot be seen', said)
        self.assertIn('reads ron-data\ttold.txt', said)

    def test_an_exec_that_failed_is_no_child(self):
        missing = str(self.room / 'missing')
        red, said = self.run_script(f'import os\ntry: os.execv({missing!r}, ["missing"])\nexcept OSError: pass')
        self.assertEqual(red, 0, said)
        self.assertNotIn('opaque', self.record)

    def test_the_lock_uv_takes_in_the_temporary_directory_is_no_row_of_a_record(self):
        """Item 5787: it stands in one of that directory's two roots, so no record that held it replayed."""
        self.assertTrue(reads.sealed('temp', 'uv-6044f67b67b32eb3.lock'))
        for role, name in (('temp', 'uv-6044f67b67b32eb3.lock/x'), ('temp', 'uv-build.lock'), ('home', 'uv-6044f67b67b32eb3.lock')):
            self.assertFalse(reads.sealed(role, name), name)

    def test_a_path_by_the_data_volume_s_own_name_is_the_path(self):
        """D6: `/System/` is sealed and `/System/Volumes/Data` is the user's."""
        red, said = self.run_script(f'open("/System/Volumes/Data" + {str(self.data)!r}).read()')
        self.assertEqual(red, reads.RED)
        self.assertIn('reads ron-data\ttold.txt', said)

    def test_a_link_the_run_makes_is_what_it_leads_to(self):
        """D6: a file made by the run is its own work, a file it links to is not."""
        links = str(self.home / 'links')
        deep = self.data.parent / 'deep'
        deep.mkdir()
        (deep / 'in.txt').write_text('in')
        for script, reader in ((f'os.symlink({str(self.data)!r},{links!r}); open({links!r}).read()', 'told.txt'),
                               (f'os.symlink({str(deep)!r},{links!r}); open({links!r}+"/in.txt").read()', 'deep/in.txt'),
                               (f'os.symlink("ron-data/deep",{links!r}); open({links!r}+"/in.txt").read()', 'deep/in.txt'),
                               (f'os.symlink({str(deep)!r},{links!r}+"1"); os.rename({links!r}+"1",{links!r}); '
                                f'open({links!r}+"/in.txt").read()', 'deep/in.txt')):
            with self.subTest(script):
                red, said = self.run_script('import os; ' + script + f'; os.unlink({links!r})')
                self.assertEqual(red, reads.RED)
                self.assertIn(f'reads ron-data\t{reader}', said)
        own = f'os.mkdir({links!r}+"d"); os.symlink({links!r}+"d",{links!r}); open({links!r}+"/a","w").close(); open({links!r}+"/a").read()'
        self.assertEqual(self.run_script('import os; ' + own)[0], 0)
        red, said = self.run_script(f'import os; os.symlink({str(self.data)!r},{links!r}+"2")')
        self.assertIn('asks about ron-data\ttold.txt', said)

    def otherwise(self):
        """The record's rows of `ron-data` that the host answers otherwise now, each as a replay asks it."""
        rows = [tuple(line.split('\t')) for line in self.record.splitlines() if '\tron-data\t' in line]
        host = kept.Host(self.environ)
        return sorted(f'{row[0]} {row[2]}' for row in rows if host.now(row) != row[3])

    def test_where_a_link_leads_is_in_the_record_and_is_asked_again(self):
        """B2 of pass-1254: a link that came to lead elsewhere, each row of the old record holding."""
        data = self.data.parent
        real = 'import ctypes,os; of = ctypes.CDLL(None).realpath; of.restype = ctypes.c_char_p; '
        def lead(name, to):
            (data / name).unlink(missing_ok=True)
            (data / name).symlink_to(to)
        for told, script, before, after, row in (
                ('canonicalize', f'open(of({str(data / "ln")!r}.encode(), None)).read()',
                 lambda: lead('ln', 'told.txt'), lambda: lead('ln', 'other.txt'), 'stat ln'),
                ('through a directory', f'open(of({str(data / "dl/in.txt")!r}.encode(), None)).read()',
                 lambda: lead('dl', data / 'one'), lambda: lead('dl', data / 'two'), 'stat dl'),
                ('a chain', f'open(of({str(data / "far")!r}.encode(), None)).read()',
                 lambda: (lead('ln', 'told.txt'), lead('far', 'ln')), lambda: lead('ln', 'other.txt'), 'stat ln'),
                ('readlink', f'os.readlink({str(data / "ln")!r})',
                 lambda: lead('ln', 'a name\twith both'), lambda: lead('ln', 'a name'), 'stat ln'),
                ('beside a stat of the file', f'os.lstat({str(data / "ln")!r}); os.stat({str(data / "ln")!r})',
                 lambda: lead('ln', 'told.txt'), lambda: lead('ln', 'second.txt'), 'stat ln'),
                ('a directory moved, a link in its place', f'open(of({str(data / "was/in.txt")!r}.encode(), None)).read()',
                 lambda: None, lambda: ((data / 'was').rename(data / 'is'), lead('was', 'is')), 'stat was'),
                ('a file moved, a link in its place', f'open(of({str(data / "alone.txt")!r}.encode(), None)).read()',
                 lambda: None, lambda: ((data / 'alone.txt').rename(data / 'gone.txt'), lead('alone.txt', 'gone.txt')),
                 'stat alone.txt')):
            for name in ('one', 'two', 'was'):
                if not (data / name).is_dir():
                    (data / name).mkdir()
                    (data / name / 'in.txt').write_text('in')
            (data / 'other.txt').write_text('other')
            (data / 'alone.txt').write_text('alone')
            if not (data / 'second.txt').exists():
                os.link(self.data, data / 'second.txt')
            with self.subTest(told):
                before()
                self.run_script(real + script, listed='ron-data\t**\n')
                self.assertNotIn('unkept\trun\tmoved', self.record)
                self.assertEqual(self.otherwise(), [])
                after()
                self.assertIn(row, self.otherwise(), self.record)

    def test_a_link_a_spawn_or_dyld_follows_is_asked_again(self):
        """Reader b's B1 (pass 1256), its five probes: both follow a link and tell nobody, and the
        record held what stood behind it alone, which stands still when the link leads elsewhere."""
        data = self.data.parent

        def lead(name, to):
            (data / name).unlink(missing_ok=True)
            (data / name).symlink_to(to)
        for keg in 'ab':
            (data / keg).mkdir()
            self.built('prog', f'#include <stdio.h>\nint main(void) {{ puts("{keg}"); }}').replace(data / keg / 'prog')
            self.built('libx.dylib', f'const char *who(void) {{ return "{keg}"; }}', '-dynamiclib',
                       f'-Wl,-install_name,{data}/cur/libx.dylib').replace(data / keg / 'libx.dylib')
        self.built('uses', '#include <stdio.h>\nconst char *who(void);\nint main(void) { puts(who()); }',
                   str(data / 'a/libx.dylib')).replace(data / 'uses')
        starts = 'import subprocess; print(subprocess.run([{!r}], capture_output=True, text=True, check=True).stdout)'
        opens = 'import ctypes; who = ctypes.CDLL({!r}).who; who.restype = ctypes.c_char_p; print(who())'
        along = {'PATH': f'{data}/cur:/usr/bin:/bin'}
        for told, script, name, row, given in (
                ('a child by a link', starts.format(str(data / 'ln')), 'ln', 'stat ln', {}),
                ('a child through a linked directory', starts.format(str(data / 'cur/prog')), 'cur', 'stat cur/prog', {}),
                ('a child along PATH through one', starts.format('prog'), 'cur', 'stat prog', along),
                ('a library linked through one', starts.format(str(data / 'uses')), 'cur', 'stat cur/libx.dylib', {}),
                ('a library opened through one', opens.format(str(data / 'cur/libx.dylib')), 'cur', 'stat cur/libx.dylib', {})):
            with self.subTest(told):
                lead(name, 'a/prog' if name == 'ln' else 'a')
                self.run_script(script, listed='ron-data\t**\nchild\t*\n', **given)
                self.assertNotIn('unkept\trun\tmoved', self.record)
                rows = [tuple(line.split('\t')) for line in self.record.splitlines() if '\tron-data\t' in line or f' {data}/' in line or f'\t{data}/' in line]
                host = kept.Host(self.environ)
                self.assertEqual([line for line in rows if host.now(line) != line[3]], [])
                lead(name, 'b/prog' if name == 'ln' else 'b')
                host = kept.Host(self.environ)
                self.assertIn(row, [f'{line[0]} {line[2]}' for line in rows if host.now(line) != line[3]])

    def test_a_library_named_and_not_there_is_asked_again(self):
        """Reader a's K1, D2 and D3 (pass 1258): dyld finds nothing at a name and tells nobody, and
        the record held no row of it, so what came to stand there turned a verdict still kept. A link
        that leads nowhere is there and not there: it keys nothing, as where it is asked by `stat`."""
        data = self.data.parent
        self.built('libw.dylib', 'const char *who(void) { return "there"; }', '-dynamiclib',
                   f'-Wl,-install_name,{data}/w/libw.dylib')
        self.built('weak', '#include <stdio.h>\nextern const char *who(void) __attribute__((weak_import));\n'
                   'int main(void) { puts(who ? who() : "none"); }', f'-Wl,-weak_library,{self.room}/libw.dylib')
        (data / 'dang').symlink_to('nowhere')
        write = 'import ctypes, os, subprocess\nout = open(os.environ["OUT"], "w")\n'
        starts = write + f'out.write(subprocess.run([{str(self.room / "weak")!r}], capture_output=True, text=True, check=True).stdout)'
        opens = (write + f'os.chdir({str(data)!r})\ntry: who = ctypes.CDLL({{!r}}).who\nexcept OSError: out.write("none")\n'
                 'else: who.restype = ctypes.c_char_p; out.write(who().decode())')
        out = self.room / 'out'
        for told, script, name, row, keyed in (
                ('K1, a weak library by an absolute name', starts, 'w/libw.dylib', 'absent w/libw.dylib', True),
                ('D2, an open of a link whose target is made later', opens.format(str(data / 'dang')), 'nowhere', 'absent dang', False),
                ('D3, an open of a relative path', opens.format('rel/libw.dylib'), 'rel/libw.dylib', 'absent rel/libw.dylib', True)):
            with self.subTest(told):
                self.run_script(script, listed='ron-data\t**\nchild\t*\n', OUT=str(out))
                self.assertEqual(out.read_text().strip(), 'none')
                self.assertEqual('unkept\trun\tmoved' in self.record, not keyed, self.record)
                self.assertEqual(self.otherwise(), [] if keyed else [row])
                (data / name).parent.mkdir(exist_ok=True)
                shutil.copy(self.room / 'libw.dylib', data / name)
                self.assertIn(row, self.otherwise(), self.record)
                out.unlink()
                self.run_script(script, listed='ron-data\t**\nchild\t*\n', OUT=str(out))
                self.assertEqual(out.read_text().strip(), 'there')

    def test_a_stamp_holds_what_changed_the_file_and_left_its_time(self):
        """A10 of pass-1254 and 5781a: a file's mode, and a rewrite in place whose time was set back.
        A row valued by its hash says what it holds, and its change time says no more."""
        path = str(self.data)
        def rewritten():
            was = os.stat(path)
            self.data.write_text('TOLD\n')
            os.utime(path, ns=(was.st_atime_ns, was.st_mtime_ns))
        for told, script, big, act, moved in (
                ('its mode', f'import os; os.stat({path!r})', reads.BIG, lambda: self.data.chmod(0o600), ['stat told.txt']),
                ('rewritten', f'open({path!r}).read()', 3, rewritten, ['file told.txt']),
                ('its mode, hashed', f'open({path!r}).read()', reads.BIG, lambda: self.data.chmod(0o644), [])):
            with self.subTest(told), unittest.mock.patch.object(reads, 'BIG', big):
                self.run_script(script, listed='ron-data\t**\n')
                self.assertEqual(self.otherwise(), [])
                act()
                self.assertEqual(self.otherwise(), moved)

    def test_a_link_the_run_made_and_asked_about_is_its_own(self):
        link = str(self.home / 'links')
        script = (f'import os; os.symlink({str(self.data)!r},{link!r}); os.lstat({link!r}); os.readlink({link!r}); '
                  f'open({link!r}).read(); os.unlink({link!r})\n')
        self.run_script(script + self.GREEN, listed='ron-data\t**\n')
        self.assertEqual(self.unkept(), [])

    def test_a_link_moved_under_the_run_keys_nothing(self):
        link = self.data.parent / 'ln'
        link.symlink_to('told.txt')
        self.run_script(f'import os,subprocess; os.lstat({str(link)!r}); '
                        f'subprocess.run(["/bin/ln","-sfh","other",{str(link)!r}])', listed='ron-data\t**\nopaque\tln\n')
        self.assertIn('stat\tron-data\tln\tmoved\n', self.record)

    def test_a_program_replaced_after_it_ran_keys_nothing(self):
        """B4 of pass-1254: the record held the new one's digest, and nothing said it was not the one that ran."""
        program = {}
        for name in ('ran', 'later'):
            program[name] = str(self.data.parent / name)
            subprocess.run(['/usr/bin/cc', '-x', 'c', '-o', program[name], '-'], input=f'int main(void) {{ return !"{name}"; }}',
                           text=True, check=True)
        listed = 'ron-data\t**\nchild\tran\nopaque\tcp\n'
        ran = f'import subprocess; subprocess.run([{program["ran"]!r}],check=True); '
        self.run_script(ran, listed=listed)
        self.assertIn(f'program\tron-data\tran\t{reads.digest(program["ran"])}\n', self.record)
        self.run_script(ran + f'subprocess.run(["/bin/cp",{program["later"]!r},{program["ran"]!r}],check=True)', listed=listed)
        self.assertIn('program\tron-data\tran\tmoved\n', self.record)
        self.assertRegex(self.record, r'(?m)^unkept\trun\tmoved\t2$')  # And the name it was started by.

    def test_a_stat_or_a_listing_that_moved_keys_nothing(self):
        """D7: valued at the end, the record claims what no test saw."""
        path, late = str(self.data), str(self.data.parent / 'late')
        for script, row in ((f'os.stat({path!r}); open({path!r},"a").write("more")', 'stat\tron-data\ttold.txt'),
                            (f'os.listdir({str(self.data.parent)!r}); subprocess.run(["/usr/bin/touch",{late!r}])',
                             'list\tron-data\t.')):
            with self.subTest(row):
                self.run_script('import os,subprocess; ' + script, listed='ron-data\t**\nopaque\ttouch\n')
                self.assertIn(row + '\tmoved\n', self.record)
                self.assertRegex(self.record, r'(?m)^unkept\trun\tmoved\t1$')

    def test_a_file_only_asked_after_may_change(self):
        """D7's bound: `access` says that a file stands and nothing of it."""
        path = str(self.data)
        self.run_script(f'import os; os.access({path!r}, os.F_OK); open({path!r},"a").write("more")',
                        listed='ron-data\t**\n')
        self.assertIn('stat\tron-data\ttold.txt\tthere\n', self.record)

    # Group 3: the record as a whole.

    def test_the_record_names_the_binary_and_what_was_asked_of_it(self):
        """D8: a run that left tests out is another run, and so is another build."""
        asks = self.built('asks', self.ASKS)
        seen = []
        for number, words in ((1, ['--exact', 'a::b', '--test-threads=1']), (1, ['--skip', 'a::b']), (2, ['--skip', 'a::b'])):
            self.built('asks', self.ASKS + f'int build(void) {{ return {number}; }}\n')
            self.run_script('', program=[asks, *words], RON_SHARE_WALKS='on')
            told = reads.digest(asks)
            kept = [word for word in words if not word.startswith('--test-threads')]
            self.assertIn(f'selection\trun\t{" ".join(kept)}\t-\n', self.record)
            self.assertRegex(self.record, rf'(?m)^binary\ttemp\t.*/asks\t{told}$')
            seen.append(self.record)
        self.assertEqual(len(set(seen)), 3)

    def test_a_process_with_no_record_is_an_infrastructure_exit(self):
        """D9: two processes and one record is a process nobody heard."""
        raw = self.room / 'x.rows'
        (self.lists / 'lib-x.tsv').write_text('tree\ta\n')
        environ = {**os.environ, 'HOME': str(self.home)}
        with unittest.mock.patch.object(reads, 'LISTS', self.lists), \
                unittest.mock.patch.object(reads, 'unseen', return_value=[]):
            for processes, code in ((2, 125), (1, 0)):
                raw.write_text('start\t1\t0\t\t61\n')
                told, said = reads.judged('lib-x', PYTHON, [raw], self.room / 'x.tsv.gz', [], environ, 0, processes=processes)
                self.assertEqual(told, code, said)
        raw.write_text('start\t1\t0\t\t61\n')
        self.assertIn('1 of 2 processes left a record', reads.judged(
            'lib-x', PYTHON, [raw], self.room / 'x.tsv.gz', [], environ, 0, processes=2)[1][0])

    def test_a_verifier_s_run_says_that_nothing_may_be_kept_of_it(self):
        """D12: the next whole gate on the same inputs would skip the verification."""
        asks = self.built('asks', self.ASKS)
        for given, said in (({'RON_VERIFY_EMU': '1'}, True), ({}, False)):
            self.run_script('', program=[asks], RON_SHARE_WALKS='on', **given)
            self.assertEqual('unkept\trun\tRON_VERIFY_EMU\tset\n' in self.record, said)
        red, _ = self.run_script(f'open({str(self.data)!r}).read()')
        self.assertEqual(red, reads.RED)
        self.assertIn('unkept\trun\tred\t1\n', self.record)

    # Group 4: what forbids keeping is a row (item 5781, DECISIONS 227 §3).

    LIBTEST = 'print("running 2 tests\\ntest one ... {}\\ntest two ... ignored, slow\\n\\ntest result: {}. {} passed; {} failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s"); raise SystemExit({})'
    GREEN, FAILS = LIBTEST.format('ok', 'ok', 1, 0, 0), LIBTEST.format('FAILED', 'FAILED', 0, 1, 101)

    def unkept(self):
        return [line.split('\t')[2:] for line in self.record.splitlines() if line.startswith('unkept\t')]

    def test_a_child_that_cannot_be_seen_forbids_keeping(self):
        """C1: two children of a marked test, as `bin-client` has four."""
        script = ('import ctypes,subprocess; ctypes.CDLL(None).pthread_setname_np(b"one")\n'
                  'for name in ("cat", "cat", "ls"): subprocess.run(["/bin/" + name, "/etc/hosts"],stdout=subprocess.DEVNULL)\n')
        red, said = self.run_script(script + self.GREEN, listed='opaque\tcat\nopaque\tls\n', marked='lib-x\tone\tstarts them\n')
        self.assertEqual(red, 0, said)
        self.assertEqual(self.unkept(), [['always', '1'], ['opaque', '2']])

    def test_a_marked_test_that_ran_forbids_keeping_though_it_read_nothing(self):
        """C1: and one that was left out of the run does not."""
        for marked, rows in (('one', [['always', '1']]), ('two', []), ('three', [])):
            self.run_script(self.GREEN, marked=f'lib-x\t{marked}\ta guard\n', tests=('one', 'two', 'three'))
            self.assertEqual(self.unkept(), rows, marked)

    def test_a_red_run_forbids_keeping_and_every_run_says_its_verdict(self):
        """C1: a process that exits 101 left a record that said nothing of it."""
        self.run_script(self.FAILS, code=101)
        self.assertEqual(self.unkept(), [['failed', '1']])
        self.assertIn('verdict\trun\texit\t101\nverdict\trun\tignored\t1\nverdict\trun\tpassed\t0\nverdict\trun\tran\t1\n'
                      'verdict\ttest\tone\tFAILED\nverdict\ttest\ttwo\tignored\n', self.record)
        self.run_script(self.GREEN)
        self.assertEqual(self.unkept(), [])
        self.assertIn('verdict\trun\texit\t0\nverdict\trun\tignored\t1\nverdict\trun\tpassed\t1\nverdict\trun\tran\t1\n'
                      'verdict\ttest\tone\tok\nverdict\ttest\ttwo\tignored\n', self.record)

    def test_a_file_the_run_read_and_then_replaced_is_no_file_that_moved(self):
        """§3a: the walker opens each older row and renames its own over it."""
        path, other = str(self.data), self.data.parent / 'other.txt'
        other.write_text('told')
        walk = (f'import os; open({path!r}).read(); open({path!r}+".new","w").write("mine"); '
                f'os.rename({path!r}+".new",{path!r}); open({path!r}).read()\n')
        red, said = self.run_script(walk + self.GREEN, listed='ron-data\t**\n')
        self.assertEqual(self.unkept(), [['replaced', '1']])
        self.assertIn('file\tron-data\ttold.txt\treplaced\n', self.record)
        self.assertIn(' 0 moved under the run, 1 replaced by it,', said)
        # The others of the run read what it left.
        self.run_script(self.GREEN, beside=[walk, f'open({path!r}).read()'], listed='ron-data\t**\n')
        self.assertEqual(self.unkept(), [['replaced', '1']])
        # A file that did move is not lost among them.
        moves = f'open({str(other)!r}).read(); open({str(other)!r},"a").write("more")\n'
        red, said = self.run_script(walk + moves + self.GREEN, listed='ron-data\t**\n')
        self.assertEqual(self.unkept(), [['moved', '1'], ['replaced', '1']])
        self.assertIn('moved under the run: ron-data\tother.txt', said)

    def test_a_row_no_process_of_the_run_left_is_red(self):
        """§3c: the run's own directory was taken on trust."""
        rows = self.home / 'ron-data/windows'
        rows.mkdir(parents=True)
        (rows / 'a.row').write_text('stood before the run')
        a = str(rows / 'a.row')
        for script in (f'open({a!r}).read()', f'import os; os.stat({a!r})', f'import os; os.listdir({str(rows)!r})'):
            with self.subTest(script):
                red, said = self.run_script(script, RON_WINDOW_ROWS=str(rows))
                self.assertEqual(red, reads.RED)
                self.assertIn(f'{rows}/a.row, which no process of the run made', said)
                self.assertIn('unkept\trun\tred\t1\n', self.record)
                made = f'import os; os.unlink({a!r}); open({a!r},"w").write("left by another")'
                self.assertEqual(self.run_script(script, beside=[made], RON_WINDOW_ROWS=str(rows))[0], 0)
                (rows / 'a.row').write_text('stood before the run')
        # Nothing is read by a word added to the run's own evidence.
        self.assertEqual(self.run_script(f'open({a!r},"a").write("more")', RON_WINDOW_ROWS=str(rows))[0], 0)

    def test_a_hard_link_the_run_makes_is_a_read_of_what_it_leads_to(self):
        """C7: changed bytes gave one record and two outcomes."""
        path, link = str(self.data), str(self.home / 'hard')
        for script in (f'os.link({path!r},{link!r}); open({link!r}).read()',
                       f'os.link({path!r},{link!r}+"1"); os.rename({link!r}+"1",{link!r}); open({link!r}).read()',
                       f'os.link({path!r},{link!r}+"1"); os.link({link!r}+"1",{link!r}); os.unlink({link!r}+"1"); open({link!r}).read()'):
            with self.subTest(script):
                script = f'import os; {script}; os.unlink({link!r})'
                red, said = self.run_script(script)
                self.assertEqual(red, reads.RED)
                self.assertIn('reads ron-data\ttold.txt', said)
                self.assertEqual(self.run_script(script, listed='ron-data\ttold.txt\n')[0], 0)
                self.assertRegex(self.record, r'(?m)^file\tron-data\ttold.txt\tsha256:[0-9a-f]{64}$')
        # Its own work, put in its place by a link: what an atomic write does.
        own = (f'import os; open({link!r}+"1","w").write("x"); os.link({link!r}+"1",{link!r}); os.unlink({link!r}+"1"); '
               f'open({link!r}).read(); os.rename({link!r},{link!r}+"2"); open({link!r}+"2").read(); os.unlink({link!r}+"2")')
        red, said = self.run_script(own)
        self.assertEqual(red, 0, said)

    def test_the_host_s_temporary_directory_is_listed_by_no_test(self):
        """C4: its names are every process's on the host, and twelve tests of
        `capture::indexed` listed them under the list's own `temp **`."""
        name = 'import ctypes,os,tempfile; ctypes.CDLL(None).pthread_setname_np(b"one"); '
        temp = {'TMPDIR': str(self.room / 'temp')}
        (self.room / 'temp').mkdir()
        lists = name + 'os.listdir(os.environ["TMPDIR"])'
        red, said = self.run_script(lists, **temp)
        self.assertEqual(red, reads.RED)
        self.assertIn('`one` lists the host\'s temporary directory', said)
        self.assertEqual(self.run_script(lists, marked='lib-x\tone\ta guard\n', **temp)[0], 0)
        red, said = self.run_script(name + 'd = os.environ["TMPDIR"] + "/own"; os.mkdir(d); os.listdir(d); os.rmdir(d)', **temp)
        self.assertEqual(red, 0, said)
        self.assertIn('testenv::fixture_audit::audit_write_errors_are_not_successes', reads.always()['lib-rondata'])

    # Group 5: what a run is given is named and filed.

    TELLS = ('#include <crt_externs.h>\n#include <stdio.h>\n#include <unistd.h>\n#include <stdlib.h>\n'
             'int main(int c, char **v) { FILE *f = fopen(v[1], "w"); for (char **e = *_NSGetEnviron(); *e; e++) fprintf(f, "%s\\n", *e);\n'
             'fclose(f); return c > 2 ? execv(v[2], v + 2) : 0; }\n')

    def test_a_run_is_given_the_variables_its_list_names_and_each_is_filed(self):
        """C2, C3: a variable read off the whole environment, changed, gave one record and two answers."""
        tells, heard = self.built('tells', self.TELLS), self.room / 'heard'
        wide = {'RON_SHARE_WALKS': 'on', 'RON_WALK_STRIDE': '1', 'UV_CACHE_DIR': '/x', 'CLAUDE_STRAY': '1', 'TERM': 'xterm',
                'MallocLargeCache': '0'}
        records = []
        for value in ('0', '1'):
            red, said = self.run_script('', program=[tells, heard], listed='environ\t.\n',
                                        asked='env\tRON_SHARE_WALKS\nenv\tTERM*\n', **{**wide, 'MallocLargeCache': value})
            self.assertEqual(red, 0, said)
            names = {line.split('=')[0] for line in heard.read_text().splitlines()}
            self.assertLessEqual({'RON_SHARE_WALKS', 'HOME', 'PATH', 'RON_INSTALL', 'MallocLargeCache'}, names)
            self.assertLessEqual(names, {*reads.ENVIRONMENT, 'RON_SHARE_WALKS', 'ATTRITION_READS_TO', 'DYLD_INSERT_LIBRARIES'})
            for name in names - {'ATTRITION_READS_TO'}:
                self.assertRegex(self.record, rf'(?m)^env\tenv\t{name}\tsha256:[0-9a-f]{{64}}$')
            self.assertRegex(self.record, r'(?m)^environ\tenviron\t\.\tnames:[0-9a-f]{64}$')
            records.append(self.record)
        self.assertNotEqual(*records)
        # A variable more is another environment, though nobody asks for it by name.
        whole = [line for line in self.record.splitlines() if line.startswith('environ\t')]
        self.run_script('', program=[tells, heard], listed='environ\t.\n', asked='', **{**wide, 'SDKROOT': '/sdk'})
        self.assertNotIn(whole[0], self.record)

    def test_a_child_s_question_is_the_run_s_own(self):
        """C2: what `uv` asks for was in no row, so what it was not given was nobody's to say."""
        tells = self.built('tells', self.TELLS)
        asks = self.built('asks', self.ASKS)
        # The run starts it, by an exec or a spawn.
        by_spawn = [PYTHON, '-I', '-S', '-c', f'import subprocess; subprocess.run([{str(asks)!r}])']
        for program in ([tells, self.room / 'heard', asks], by_spawn):
            with self.subTest(program[0]):
                red, said = self.run_script('', program=program, listed='environ\t.\nchild\tasks\n', asked='env\tPYTHON*\nenv\tLC_ALL\nenv\t__PYVENV_LAUNCHER__\n',
                                            code=1 if program[0] == tells else 0, RON_SHARE_WALKS='on')
                self.assertEqual(red, reads.RED)
                self.assertIn('asks for env\tRON_SHARE_WALKS', said)
                self.assertIn('env\tenv\tRON_SHARE_WALKS\tunset\n', self.record)
                red, said = self.run_script('', program=program, listed='environ\t.\nchild\tasks\n',
                                            asked='env\tPYTHON*\nenv\tLC_ALL\nenv\t__PYVENV_LAUNCHER__\nenv\tRON_SHARE_WALKS\n', RON_SHARE_WALKS='on')
                self.assertEqual(red, 0, said)
                self.assertIn(f'env\tenv\tRON_SHARE_WALKS\tsha256:{hashlib.sha256(b"on").hexdigest()}\n', self.record)

    def test_a_width_is_filed_beside_the_key(self):
        """§3b: a seat lent is no other run; the cap and the threads are one test's verdict."""
        asks = self.built('asks', self.ASKS.replace('RON_SHARE_WALKS', 'RON_TEST_CPU'))
        keys = []
        for cpu, threads in (('8', '4'), ('12', '1')):
            self.run_script('', program=[asks, '--exact', 'a::b', f'--test-threads={threads}'], code=1, RON_TEST_CPU=cpu)
            lines = self.record.splitlines()
            self.assertIn(f'width\trun\tRON_TEST_CPU\t{reads.hashed(cpu)}', lines)
            self.assertIn(f'width\trun\t--test-threads\t{threads}', lines)
            keys.append([line for line in lines if not line.startswith('width\t')])
        self.assertEqual(*keys)
        self.run_script('', program=[asks], code=1, RON_TEST_MEMCAP_GIB='4')
        self.assertIn(f'env\tenv\tRON_TEST_MEMCAP_GIB\t{reads.hashed("4")}\n', self.record)
        self.assertFalse({'RON_TEST_MEMCAP_GIB', 'RUST_TEST_THREADS'} & set(reads.WIDTHS))
        self.assertTrue(all(why.strip() for why in reads.WIDTHS.values()))

    def test_a_run_whose_tests_are_not_all_named_forbids_keeping(self):
        """C1: another writer broke a verdict's line, or nobody told the tests."""
        self.run_script(self.GREEN.replace('test one ... ok', 'test one ... a word of its own ok'))
        self.assertEqual(self.unkept(), [['unsaid', '1']])
        self.run_script('pass')
        self.assertEqual(self.unkept(), [['unsaid', '1']])

    def test_a_list_that_grew_is_a_line(self):
        """D13: `learn` writes a list in place, and `tree **` is green everywhere."""
        def git(*words):
            subprocess.run(['git', '-c', 'user.name=x', '-c', 'user.email=x@x', '-C', str(self.lists), *words],
                           check=True, capture_output=True)
        git('init', '-b', 'main')
        (self.lists / 'lib-x.tsv').write_text('tree\ta\ntree\tb\n')
        git('add', '.')
        git('commit', '-m', 'x')
        self.assertEqual(reads.grown('main', self.lists), 'Lists: +0 -0 rows since main')
        (self.lists / 'lib-x.tsv').write_text('tree\t**\ntree\tb\nenv\tA\ntree\tc/**\talways\n')
        self.assertEqual(reads.grown('main', self.lists),
                         'Lists: +3 -1 rows since main; whole trees open to every test: lib-x tree **')
        self.assertIn('not read', reads.grown('no-such-ref', self.lists))

    def test_a_child_s_linked_library_is_red(self):
        """D1: a `program` row hashes the program and not what it links."""
        library = self.data.parent / 'liblinked.dylib'
        self.built('liblinked.dylib', 'int linked(void) { return 0; }', '-dynamiclib',
                   f'-Wl,-install_name,{library}').replace(library)
        linker = self.built('linker', 'int linked(void); int main(void) { return linked(); }', str(library))
        red, said = self.run_script(f'import subprocess; subprocess.run([{str(linker)!r}],check=True)',
                                    listed='child\tlinker\n')
        self.assertEqual(red, reads.RED)
        self.assertIn('loads ron-data\tliblinked.dylib', said)

    def test_a_read_on_a_thread_a_test_started_is_the_test_s(self):
        read = f'open({str(self.data)!r}).read()'
        script = ('import ctypes,threading\n'
                  'def helper():\n'
                  f'    ctypes.CDLL(None).pthread_setname_np(b"helper"); {read}\n'
                  'def test():\n'
                  '    ctypes.CDLL(None).pthread_setname_np(b"one")\n'
                  '    t = threading.Thread(target=helper); t.start(); t.join()\n'
                  't = threading.Thread(target=test); t.start(); t.join()\n')
        red, said = self.run_script(script)
        self.assertEqual(red, reads.RED)
        self.assertIn('`one` reads ron-data\ttold.txt', said)

    def test_a_variable_the_binary_asks_for_is_red_until_listed(self):
        source = self.room / 'asks.c'
        source.write_text('#include <stdlib.h>\n#include <crt_externs.h>\n'
                          'int main(void) { return getenv("RON_ASKED") != 0 || !*_NSGetEnviron(); }\n')
        asks = self.room / 'asks'
        subprocess.run(['/usr/bin/cc', '-o', str(asks), str(source)], check=True)
        raw = self.room / 'asks.rows'
        environ = {k: v for k, v in os.environ.items() if k != 'RON_ASKED'}
        self.assertEqual(subprocess.run(reads.recorded([asks], raw), env=environ).returncode, 0)
        for listed, code in (('environ\t.\n', reads.RED), ('env\tRON_ASKED\nenviron\t.\n', 0)):
            (self.lists / 'lib-x.tsv').write_text(listed)
            red, said = reads.settle('lib-x', raw, self.room / 'x.tsv.gz', [], environ, lists=self.lists)
            self.assertEqual((red, any('asks for env\tRON_ASKED' in line for line in said)), (code, bool(code)), said)
        self.assertTrue(any('takes the whole environment environ\t.' in line for line in reads.settle(
            'lib-x', raw, self.room / 'y.tsv.gz', [], environ, lists=self.empty())[1]))
        self.assertIn('env\tenv\tRON_ASKED\tunset\n', gzip.decompress((self.room / 'x.tsv.gz').read_bytes()).decode())

    def test_a_file_listed_as_a_directory_is_there_and_has_not_moved(self):
        script = f'import os\ntry: os.listdir({str(self.data)!r})\nexcept NotADirectoryError: pass'
        self.run_script(script, listed='ron-data\ttold.txt\n')
        self.assertIn('stat\tron-data\ttold.txt\tstamp:', self.record)
        self.assertNotIn('told.txt\tmoved', self.record)

    def test_a_file_the_run_found_absent_and_then_made_was_absent(self):
        new = str(self.data.parent / 'new.row')
        script = f'import os; os.path.exists({new!r}); open({new!r},"w").write("x"); open({new!r}).read()'
        self.run_script(script, listed='ron-data\tnew.row\n')
        self.assertIn('absent\tron-data\tnew.row\tabsent\n', self.record)
        self.assertNotIn('moved', self.record)

    def test_what_a_run_made_itself_is_no_input(self):
        made = str(self.home / 'ron-data/made')
        script = (f'import os; os.mkdir({made!r}); open({made!r}+"/a","w").write("x"); '
                  f'os.rename({made!r}+"/a",{made!r}+"/b"); open({made!r}+"/b").read(); os.listdir({made!r})')
        red, said = self.run_script(script)
        self.assertEqual(red, 0, said)

    def test_a_file_that_moved_under_the_run_keys_nothing(self):
        script = f'open({str(self.data)!r}).read(); open({str(self.data)!r},"a").write("more")'
        self.run_script(script, listed='ron-data\ttold.txt\n')
        self.assertIn('file\tron-data\ttold.txt\tmoved\n', self.record)


class Judged(unittest.TestCase):
    """The judge on rows written here."""

    def listed(self, *lines):
        return reads.Listed([tuple(line.split('\t')) for line in lines])

    def rows(self, *lines):
        return [(*line.split('\t')[:2], '' if line.count('\t') == 1 else line.split('\t')[2]) for line in lines]

    def test_a_variable_no_list_holds_is_red(self):
        took = [('env', 'env', 'RON_NEW', '1', 'one', None)]
        self.assertIn('asks for env\tRON_NEW', reads.judge('b', took, self.rows(), {})[0])
        self.assertEqual(reads.judge('b', took, self.rows('env\tRON_NEW'), {}), [])

    def test_a_temporary_name_the_run_then_made_is_no_read_of_the_host(self):
        """Its row is for the next run (item 5790), and no list is to name what a run leaves."""
        for value, red in (('made', 0), ('-', 1)):
            took = [('absent', 'temp', 'attrition-1', value, 'one', '/tmp/attrition-1')]
            self.assertEqual(len(reads.judge('lib-x', took, [], {})), red)

    def test_a_directory_above_a_listed_file_may_be_asked_about_and_not_listed(self):
        listed = self.listed('tree\tdocs/a.md')
        self.assertTrue(listed.holds('stat', 'tree', 'docs'))
        self.assertFalse(listed.holds('list', 'tree', 'docs'))
        self.assertFalse(listed.holds('absent', 'tree', 'docs'))

    def test_a_pattern_s_star_stays_in_its_component(self):
        listed = self.listed('tree\tsrc/*.rs', 'install\tart/**')
        self.assertTrue(listed.holds('file', 'tree', 'src/a.rs'))
        self.assertFalse(listed.holds('file', 'tree', 'src/a/b.rs'))
        self.assertTrue(listed.holds('file', 'install', 'art/a/b.tga'))
        self.assertFalse(listed.holds('file', 'install', 'artful'))

    def test_a_long_test_name_is_met_by_what_a_thread_can_hold_of_it(self):
        name = 'm::' + 'a' * 80
        took = [('opaque', 'opaque', 'zsh', '9', name[:63], None)]
        self.assertEqual(reads.judge('b', took, self.rows('opaque\tzsh'), {'b': {name: 'why'}}), [])
        self.assertEqual(len(reads.judge('b', took, self.rows('opaque\tzsh'), {'b': {'m::b': 'why'}})), 1)

    def test_a_guard_s_row_holds_no_other_test_s_read(self):
        rows = self.rows('tree\tdocs/**\talways')
        for reader, said in (('guard', 0), ('other', 1), ('', 1)):
            took = [('file', 'tree', 'docs/a.md', '-', reader, None)]
            self.assertEqual(len(reads.judge('b', took, rows, {'b': {'guard': 'why'}})), said, reader)

    def test_a_row_for_who_asks_holds_no_read(self):
        """D11: the walk's readers stat every source, and a new guard opens them."""
        with tempfile.TemporaryDirectory() as room:
            (Path(room) / 'l').write_text('tree\tcrates/**\tasked\ntree\tcrates/**\talways\n')
            rows = reads.load(Path(room) / 'l')
        for kind, reader, said in (('stat', 'new', 0), ('list', 'new', 0), ('absent', 'new', 0), ('file', 'new', 1),
                                   ('file', 'guard', 0), ('stat', 'guard', 0)):
            took = [(kind, 'tree', 'crates/sim/src/a.rs', '-', reader, None)]
            self.assertEqual(len(reads.judge('b', took, rows, {'b': {'guard': 'why'}})), said, (kind, reader))
        marked = reads.load(reads.LISTS / 'lib-rondata.tsv')
        took = [('file', 'tree', 'crates/sim/src/lib.rs', '-', 'new::guard', None)]
        self.assertEqual(len(reads.judge('lib-rondata', took, marked, {})), 1)

    def test_a_red_binary_says_twenty_lines_and_a_count_however_many_tests_asked(self):
        with tempfile.TemporaryDirectory() as room:
            room = Path(room)
            (room / 'always.tsv').write_text('')
            (room / 'b.tsv').write_text('host\ta\n')
            told = ['start\t1\t0\t\t61']
            for test in range(3):
                told += [f'absent\t1\t-\t{f"t{test}".encode().hex()}\t{f"/nowhere/{n}".encode().hex()}' for n in range(50)]
            (room / 'r').write_text('\n'.join(told) + '\n')
            red, said = reads.settle('b', room / 'r', room / 'f.gz', [], dict(os.environ), lists=room)
        self.assertEqual((red, len(said)), (reads.RED, 22))
        self.assertIn('50 outside its list', said[0])
        self.assertIn('`t0` asks for (and finds absent) host\tnowhere/0 (and 2 more tests)', said[1])
        self.assertIn('and 30 more', said[-1])

    def test_a_marked_test_that_is_gone_is_named(self):
        marked = {'b': {'kept': 'w', 'renamed': 'w'}}
        self.assertEqual(reads.gone('b', ['kept', 'other'], marked), ['renamed'])

    def test_a_record_with_no_recorder_in_it_is_no_clean_run(self):
        with tempfile.TemporaryDirectory() as room:
            raw = Path(room) / 'r'
            raw.write_text('')
            with self.assertRaisesRegex(reads.Broken, 'never in the process'):
                reads.rows(raw)
            raw.write_text('start\t1\t0\t\t61\nfile\t1\n')
            with self.assertRaisesRegex(reads.Broken, 'not a row'):
                reads.rows(raw)

    def test_the_committed_lists_are_read_and_name_no_home(self):
        for path in reads.LISTS.glob('*.tsv'):
            with self.subTest(path.name):
                rows = reads.always(path) if path.name == 'always.tsv' else reads.load(path)
                self.assertIsNotNone(rows)
                self.assertNotIn('/Users/', path.read_text())


class WhoLaunchedIt(unittest.TestCase):
    """What a test is given of its caller's shell (item 5786): this project's own variables, the machine's, and no other's."""

    def test_every_variable_a_list_names_is_given_or_withheld_by_name(self):
        ours = re.compile(r'(RON|ATTRITION|CORPUS_FLOOR)_|(RONDATA_VERBOSE|PROBE_DIR|STORES_TRACE|WORLD_FIRST)\Z')
        undecided = {(path.stem, pattern) for path in reads.LISTS.glob('*.tsv') if path.stem != 'always'
                     for role, pattern, *_ in reads.load(path) if role == 'env' and not ours.match(pattern)
                     and pattern not in reads.ENVIRONMENT and not reads.withheld(pattern.replace('*', 'X'))}
        self.assertEqual(undecided, set())
        self.assertNotIn('LANG', reads.ENVIRONMENT)
        self.assertFalse(any(map(reads.withheld, ('RON_INSTALL', 'ATTRITION_READS_TO', 'HOME', 'WORLD_FIRST'))))



@unittest.skipUnless(sys.platform == 'darwin', 'the recorder is a dyld library')
class Learnt(unittest.TestCase):
    def test_a_temporary_name_the_run_made_is_no_line_of_a_list(self):
        """Reader a's A1 (pass 1258, `learn.py`): the name holds a process, and the list is committed. `judge` passes it over."""
        with tempfile.TemporaryDirectory() as room:
            room = Path(os.path.realpath(room))
            (room / 'x.c').write_text('#include <stdio.h>\n#include <stdlib.h>\n#include <unistd.h>\nint main(void) { char p[4096];'
                                      'snprintf(p, sizeof p, "%s/drawn-%d", getenv("TMPDIR"), getpid()); FILE *f = fopen(p, "r");'
                                      'if (!f) f = fopen(p, "w"); fclose(f); unlink(p);'
                                      'snprintf(p, sizeof p, "%s/shared", getenv("TMPDIR")); access(p, F_OK); puts("test a ... ok"); }\n')
            subprocess.run(['/usr/bin/cc', '-o', room / 'x', room / 'x.c'], check=True)
            (room / 'tmp').mkdir()
            (room / 'lists').mkdir()
            (room / 'lists/always.tsv').write_text('')
            env = {**{name: value for name, value in os.environ.items() if not name.startswith(reads.ENV_PREFIXES)}, 'TMPDIR': str(room / 'tmp')}
            subprocess.run(reads.recorded([room / 'x'], room / 'r.rows', 'lib-x', env, room / 'lists'), env=env, check=True, stdout=subprocess.DEVNULL)
            learnt = reads.learn('lib-x', [room / 'r.rows'], env, room / 'lists')
        self.assertEqual([row[1] for row in learnt if row[0] == 'temp'], ['shared'])  # A name another laid is an input still.


if __name__ == '__main__':
    unittest.main()
