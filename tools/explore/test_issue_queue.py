"""Check the @ command parser on the host and its wiring in the DLL."""
import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

TRACE = Path(__file__).resolve().parents[2] / 'tools' / 'trace'


class IssueQueue(unittest.TestCase):
    @unittest.skipUnless(shutil.which('cc'), 'needs a host C compiler')
    def test_the_queue_byte(self):
        with tempfile.TemporaryDirectory() as d:
            exe = Path(d, 'queue_test')
            built = subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-o', str(exe),
                                    str(TRACE / 'queue_test.c')], capture_output=True, text=True)
            self.assertEqual(built.returncode, 0, built.stderr)
            run = subprocess.run([str(exe)], capture_output=True, text=True)
            self.assertEqual(run.returncode, 0, run.stdout)
            self.assertEqual(run.stdout.strip(), 'ok')

    @unittest.skipUnless(shutil.which('cc'), 'needs a host C compiler')
    def test_command_spellings(self):
        # Keep the spellings in tracer.c, the file stamp.py hashes. Compile
        # just the text parser here, without the Windows runtime.
        src = (TRACE / 'tracer.c').read_text()
        start = src.index('static int issue_verb(')
        end = src.index('\n}', src.index('static i32 issue_command(')) + 2
        count = next(line for line in (TRACE / 'issue_guard.h').read_text().splitlines()
                     if line.startswith('#define ISSUE_VERBS '))
        harness = '''
#include <stdio.h>
typedef unsigned short u16;
typedef unsigned int u32;
typedef int i32;
''' + count + '\n' + src[start:end] + r'''
int main(void) {
    char line[80];
    while (fgets(line, sizeof line, stdin)) {
        u16 text[80];
        int i = 0;
        while (line[i] && line[i] != '\n') { text[i] = (u16)line[i]; i++; }
        text[i] = 0;
        const u16 *t = text;
        enum IssueModifier mod;
        i32 verb = issue_command(&t, &mod);
        printf("%d %u %d %td\n", verb, verb < 0 ? 0 : ISSUE_COMMANDS[verb].size, mod, t - text);
    }
}
'''
        # Pre-refactor verb order and byte counts, independently of the table.
        names = ('move patrol guard follow garrison eject form attack amove explore flee flight '
                 'strike build spell settransport repair buildmask queueup unqueue gatherpoint '
                 'launchpatrol launchpatrolall launchstrike alarm gather stance attackground '
                 'comeout unqueueunit').split()
        sizes = [22, 10, 13, 13, 13, 17, 13, 17, 22, 22, 22, 25, 25, 25, 21,
                 5, 17, 9, 9, 15, 17, 25, 25, 25, 1, 9, 5, 10, 11, 15]
        commands = {name: (i, 0) for i, name in enumerate(names)}
        for i in (0, 1, 6, 7, 13, 20):
            commands[names[i] + 'add'] = (i, 1)
        commands.update(repairins=(16, 2), launchpatrolctrl=(21, 3), launchpatrolalt=(21, 4),
                        launchstrikectrl=(23, 3), launchstrikealt=(23, 4), launchmove=(23, 5))
        cases = {name + ' 0': f'{i} {sizes[i]} {mod} {len(name) + 1}'
                 for name, (i, mod) in commands.items()}
        for name in commands:
            for suffix in ('', '\t0', 'x 0'):
                cases[name + suffix] = '-1 0 0 0'
        for invalid in ('', ' move 0', 'Move 0', 'repairadd 0', 'moveins 0', 'launchmovealt 0'):
            cases[invalid] = '-1 0 0 0'
        with tempfile.TemporaryDirectory() as d:
            exe = Path(d, 'commands')
            subprocess.run(['cc', '-Wall', '-Wextra', '-Werror', '-o', exe, '-x', 'c', '-'],
                           input=harness, text=True, check=True)
            result = subprocess.run([exe], input='\n'.join(cases) + '\n', text=True,
                                    stdout=subprocess.PIPE, check=True)
            for line, actual in zip(cases, result.stdout.splitlines(), strict=True):
                self.assertEqual(actual, cases[line], repr(line))

    def test_the_verb_is_wired(self):
        src = ' '.join((TRACE / 'tracer.c').read_text().split())
        self.assertIn('#include "queue.h"', src)
        self.assertIn('i32 verb = issue_command(&t, &modifier)', src)
        self.assertIn('u32 size = ISSUE_COMMANDS[verb].size', src)
        self.assertIn('i32 queued = issue_queue(modifier == ISSUE_ADD, modifier == ISSUE_INSERT)', src)
        self.assertIn('g_groupout, x, y, queued, 13);', src)
        self.assertIn('g_groupout, x, y, x, y, type, queued);', src)
        self.assertIn('g_groupout, x, y, 0, queued);', src)
        self.assertIn('g_groupout, x, y, queued);', src)
        self.assertIn('g_groupout, x, y, queued, 0, 0, move_kind', src)
        self.assertIn('g_groupout, x, y, type, modifier == ISSUE_ADD);', src)
        self.assertIn('order, verb == 22, modifier == ISSUE_CTRL, modifier == ISSUE_ALT);', src)
        self.assertNotIn('g_groupout, x, y, 2, 13);', src)


if __name__ == '__main__':
    unittest.main()
