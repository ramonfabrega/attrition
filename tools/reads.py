#!/usr/bin/env python3
"""What a test binary reads, listed; and a read outside the list is red (item 5770, DECISIONS 224 §5).

    python3 tools/reads.py run lib-sim target/release/deps/sim-… [libtest arguments]
    python3 tools/reads.py learn lib-sim <record.rows.gz>  # rewrite the list from a whole run
    python3 tools/reads.py show lib-sim <record.rows.gz>   # what the run read, a line a read

**The list** is `docs/audit/reads/<binary>.tsv`, a line a read: the role and
the path under that role's root (`tree`, `install`, `ron-data`, …: `roots`).
`*` stands for anything inside one path component and a closing `/**` for a
whole tree. A third word, `always`, keeps a row for the tests of
`always.tsv`: the guards read the whole repository, and no other test may read
it under their rows; `asked` holds a path any test may ask for and none may
open. A row `refused`, `<role>/<path>`, is a file meant to be refused. A list is what a binary MAY read. **The record** a run leaves
(`<output>/reads/<binary>.tsv.gz`, never committed) is what it did read, each
with its hash, and is what a kept verdict would be keyed on: with the binary's
own hash, the arguments of each process (`selection`) and the values the
recorder saw it given. The rows `verdict` are what the run came to: its exit,
the tests that ran, passed and were ignored, and each test's own word. A row
`unkept` says why nothing may be kept on it, and how many of them: `failed`
tests, tests of `always.tsv` that ran (`always`), children nobody saw into
(`opaque`), files that `moved`, were `refused`, or that the run read and then
`replaced`, reads outside the list
(`red`), verdicts not told by name (`unsaid`), and a verifier's variable. A process of
rondata's library has a record of its own besides (`apart`, `tools/kept.py`), and there `left`
counts what another process of the run left for it to read.

**How a read is seen.** `tools/reads/recorder.c` stands in front of the libc
calls of the binary and of every child that lets it in, so no test is
changed and none can go round it. `sandbox-exec` was tried first and holds
less: its refusal reaches a test as an error many read as "file missing,
skipping", it never refuses a file that is not there, and it says no path.
Nothing here refuses a read either: the tests run to their own verdicts and
the binary is red afterwards, naming the path and the test.

**What a record holds**, of the five ways a run can depend on the host:
  a file opened       yes, with its hash (over `BIG`, its `stamp`)
  a library loaded    yes, with its hash, by the binary or a child, linked
                      or `dlopen`ed; one looked for by a bare name and found
                      nowhere is not seen
  a link              where it leads, where a call was told of the link itself:
                      `realpath` and `readlink` of a program, and each link on
                      the way; one asked about through its name is marked `@`
  a file absent       yes, whichever call asked
  a file refused      red: a test takes it for "missing, skipping"
  a directory listed  yes, with the hash of its names; it and a file asked
                      about are held to what they were at the call
  the environment     every variable it was started with, whoever asks, and
                      each the binary or a child asks for by name: a gate
                      gives it what `ENVIRONMENT` and its list name and no
                      other (`environment`). `environ` where it takes the
                      whole, with the hash of the names. A script's question
                      of its own `os.environ` is not seen, a `width` no key
  a child's program   its hash, held to what it was as it started
  a child's reads     yes for a child the recorder could enter. Apple's own
                      programs refuse it (`/bin/zsh`, `/usr/bin/git`): such a
                      child is `opaque`: its own reads and its children's are
                      missing, the list says so by its name (`opaque`, `zsh`),
                      and the test that starts one must be in `always.tsv`
It does not hold the clock, the process table or the network. Files of the
sealed system volume are one row, the system's build, and what Apple's
frameworks cache for themselves is none.

**`always.tsv`** names the tests that run whatever is kept: `binary`, `test`,
`why`. A row whose test the binary no longer has is red.
"""
import argparse
from concurrent.futures import ProcessPoolExecutor, ThreadPoolExecutor
import fnmatch
import functools
import gzip
import hashlib
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from typing import NamedTuple
import urllib.parse

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / 'docs/audit/reads'
RECORDER = ROOT / 'tools/reads/recorder.c'
ENV_PREFIXES = ('RON_', 'ATTRITION_')
# Which run this is and where it writes: that it is set is an input, the value is not.
# What one process of a run leaves under `RON_WINDOW_ROWS` another reads (item 5780):
# both are in the run's one record, so what made the row is an input and the row is not.
PER_RUN = ('RON_FIXTURE_AUDIT_DIR', 'RON_WALK_SAID', 'RON_WINDOW_ROWS', 'ATTRITION_READS_TO', 'ATTRITION_GATE_RUN')
# What every test process is given of its gate's environment, name by name (DECISIONS 227
# §3), beside the variables its binary's list names: the host's own, the install, which a
# script asks for where no `getenv` is seen, the allocator's (`test_runtime`), and
# what Apple's shims for `cc` and `git` find their tools by. Without the last its
# frameworks read a file of the user's in its place. `PATH` and that one are the gate's own
# words (`test_runtime.child_environment`), and `RUST_TEST_THREADS` is.
ENVIRONMENT = ('PATH', 'HOME', 'TMPDIR', 'USER', 'RON_INSTALL', 'MallocLargeCache', 'SDKROOT', 'DEVELOPER_DIR',
               '__CF_USER_TEXT_ENCODING', 'RUST_TEST_THREADS')
# **What says who launched the gate and not which machine this is, given to no test** (item
# 5786), though a list names it, for a test or a child of it asks: a terminal's language and
# colours, a runner's marks, a proxy, and what turns Rust, Python, `uv`, LLVM or OpenSSL. A
# session's shell and a terminal differ in them, and neither's gate kept the other's records.
WITHHELD = ('TERM*', 'LANG', 'LC_*', 'CLICOLOR*', 'FORCE_COLOR', 'NO_COLOR', 'CI', 'PIP_*', 'BUILD_*', 'JPY_*', 'REQUEST_METHOD',
            '*_PROXY', '*_proxy', 'HTTP_TIMEOUT', 'SSL_*', 'RUST_*', '_RJEM_*', 'PYTHON*', '__PYVENV_*', 'VIRTUAL_ENV',
            'CONDA_*', 'UV_*', 'PYX_*', 'XDG_*', 'LLVM_*', 'OPENSSL_*', 'EXPAT_*', 'bar')
# What stands between the gate and the binary and sets variables of its own (`resource_budget.run`).
# `LC_CTYPE` is Python's own act on starting where nobody says a language, and is withheld.
BETWEEN = ('RON_TEST_MEMCAP_GIB', 'RON_BUDGET_CPU', 'RON_TEST_CPU', 'LC_CTYPE')
# How wide a run was, filed beside its key and not in it: that a width changes no verdict
# is a claim, so each has its reason. The memory cap and `RUST_TEST_THREADS`
# are none: `the_gate_has_a_bounded_test_width` is judged by them.
WIDTHS = {
    'RON_TEST_CPU': 'the seats a test walks at once on, lent or not: its walks are joined in their own order',
    'RON_BUDGET_CPU': 'the seats of the reservation it stands in, which a test falls back on for the same width',
    'RON_SUITE_GROUP': 'the name of the process\'s group: `selection` holds the tests themselves',
    'RON_SUITE_GROUP_TESTS': 'how many the group holds: `selection` holds them',
    '--test-threads': 'how many of a binary\'s tests run at once, each in a thread of its own',
}
# A dump of the archive is gigabytes: over this a file's identity stands for
# its hash, its change time among it (`stamp`).
BIG = 64 * 2**20
# **What Cargo lays anew at every call though it built nothing**, under the tree's root: a copy of
# `deps/walk-<hash>` with its bytes, time and mode, and an inode and a change time of its own. One
# asked about is said by all but those two (`laid`), and a run is still held to both (`valued`).
LAID_ANEW = ('target/release/walk',)
SEALED = ('/System/', '/usr/lib/', '/usr/share/', '/usr/libexec/', '/usr/bin/', '/usr/sbin/', '/bin/', '/sbin/',
          '/Library/Apple/', '/dev/')
KINDS = ('start', 'program', 'given', 'argument', 'file', 'library', 'list', 'stat', 'absent', 'refused', 'made', 'renamed', 'link', 'env',
         'setenv', 'environ', 'child', 'failed', 'search')
# The variables a path is placed by: a run judged under others is misread.
PLACED_BY = ('HOME', 'PATH', 'TMPDIR', 'RON_INSTALL')
# A read outside the list: an exit no failed test gives, so the gate reads it
# as red and forgives nothing (`release_gate.lane_exit_verdict`).
RED = 102
TESTS_FAILED = 101


# libc calls that take a path or start a program and that `recorder.c` does
# not stand in front of: a binary that comes to import one is red until it does.
UNSEEN = ('stat64', 'lstat64', 'fstatat64', 'getattrlistat', 'open_dprotected_np', 'openat_dprotected_np', 'freopen',
          'scandir', 'fts_open', 'ftw', 'nftw', 'glob', 'getxattr', 'listxattr', 'statfs', 'statvfs', 'pathconf',
          'renamex_np', 'renameatx_np', 'clonefileat', 'execl', 'execle', 'execlp', 'execvP', 'system', 'popen',
          'syscall', 'environ', 'mkostemp', 'mkdirat', 'symlinkat', 'fgetxattr', 'fstatfs', 'getfsstat', 'searchfs',
          'shm_open', 'sysctl', 'getloadavg', 'connect', 'open$NOCANCEL', 'openat$NOCANCEL')


class Broken(ValueError):
    """The instrument failed: an infrastructure exit, never a test's."""


def roots(environ=None):
    """`[(role, root), …]`, the first that holds a path naming its role."""
    environ = os.environ if environ is None else environ
    home = Path(environ.get('HOME') or Path.home())
    install = environ.get('RON_INSTALL') or str(ROOT / 'game')
    temp = environ.get('TMPDIR') or tempfile.gettempdir()
    named = [('install', os.path.abspath(install)), ('target', ROOT / 'target'), ('tree', ROOT),
             ('ron-data', home / 'ron-data'), ('ron-golden', home / 'ron-golden'),
             ('export', home / 'ghidra-projects'), ('cache', home / 'Library/Caches/attrition'),
             ('temp', os.path.abspath(temp)), ('temp', '/tmp'), ('home', home), ('host', '/')]
    out = []
    for role, root in named:
        for name in dict.fromkeys((spelled(str(root)), os.path.realpath(root))):
            out.append((role, name.rstrip('/')))
    return out


def placed(path, where):
    """`(role, relative path)`; a root itself is `.`."""
    path = spelled(path)
    for role, root in where:
        if path == root:
            return role, '.'
        if path.startswith(root + '/'):
            return role, path[len(root) + 1:]
    return 'host', path.lstrip('/') or '.'


def rows(record):
    """The recorder's rows. One it cannot parse is a broken record."""
    out = []
    with (gzip.open if str(record).endswith('.gz') else open)(record, 'rt') as stream:
        for number, line in enumerate(stream, 1):
            cells = line.rstrip('\n').split('\t')
            try:
                kind, pid, value, thread, name = cells
                if kind not in KINDS or not line.endswith('\n'):
                    raise ValueError(kind)
                out.append((kind, int(pid), value, os.fsdecode(bytes.fromhex(thread)),
                            os.fsdecode(bytes.fromhex(name))))
            except ValueError as error:
                raise Broken(f'{record}:{number}: not a row of the recorder ({error})') from None
    if not any(row[0] == 'start' for row in out):
        raise Broken(f'{record}: no `start` row, so the recorder was never in the process')
    return out


def program(name):
    """A child's name, less the hash Cargo ends a test binary's with."""
    return re.sub(r'-[0-9a-f]{16}\Z', '', os.path.basename(name.split('\x1f')[0]))


# macOS's own links at the root: one directory, two spellings.
LINKED = ('/var', '/tmp', '/etc')
# The user's volume by its own name: `/System/` is sealed and this is not.
DATA = '/System/Volumes/Data'


@functools.lru_cache(maxsize=2**18)
def spelled(path):
    path = os.path.normpath(path)
    path = path[1:] if path.startswith('//') else path
    if path == DATA or path.startswith(DATA + '/'):
        path = path[len(DATA):] or '/'
    return '/private' + path if any(path == top or path.startswith(top + '/') for top in LINKED) else path


class Readers:
    """Which test a row is owed to: its thread in the binary itself, and in a
    child the thread that started it, through however many processes."""

    def __init__(self, raw):
        self.binary = next(pid for kind, pid, *_ in raw if kind == 'start')
        self.by = {}
        for kind, pid, value, thread, _ in raw:
            if kind == 'child' and int(value) > 0:
                self.by[int(value)] = (pid, thread)
        for kind, pid, value, thread, _ in raw:
            if pid != self.binary and kind in ('child', 'start') and (kind == 'start' or int(value) < 0):
                # A fork keeps the thread's name; a started process has its own.
                self.by.setdefault(pid, (abs(int(value)), thread if kind == 'child' else ''))

    def __call__(self, pid, thread):
        for _ in range(64):
            if pid == self.binary:
                return thread
            if pid not in self.by:
                return ''
            pid, thread = self.by[pid]
        return ''


def opaque(raw):
    """`{row number: entered}` for each `child` row that is a program: whether
    the recorder came to stand in it. A spawned pid says `start` before or
    after its parent's row; an exec's comes after it, in the pid that made it;
    and an exec that came back, or that another call made for it, is none."""
    of, out = {}, {}
    for number, (kind, pid, value, _, name) in enumerate(raw):
        if kind == 'child':
            spawn = int(value) > 0
            of.setdefault(int(value) if spawn else pid, []).append(('spawn' if spawn else 'exec', number, program(name)))
        elif kind in ('start', 'failed'):
            of.setdefault(pid, []).append((kind, number, program(name)))
    for happened in of.values():
        spawns, starts, live = [], [], []
        for what, number, name in happened:
            if what == 'spawn':
                spawns.append((number, name))
            elif what == 'exec':
                live.append(number)
            elif what == 'failed':
                if live:
                    live.pop()
            elif live:
                out[live[-1]] = True
                live = []
            else:
                starts.append(name)
        if live:
            out[live[-1]] = False
        # A pid used again: which of its programs said nothing is told by name.
        for number, name in spawns:
            out[number] = len(starts) >= len(spawns) or name in starts
    return out


def itself(raw):
    """What the run was, of its own rows: `[(kind, role, name, value), …]`, the
    binary, its arguments and the variables it was given."""
    binary, executable = next((pid, name) for kind, pid, _, _, name in raw if kind == 'start')
    out, given, words = set(), {}, []
    for kind, pid, value, _, name in raw:
        if pid != binary:
            continue
        if kind == 'given':
            given[name] = value
            out.add(('env', 'env', name, 'set' if name in PER_RUN else value))
            if name.startswith('RON_VERIFY_'):
                # The run is a cache's check: the next one is to check it again.
                out.add(('unkept', 'run', name, 'set'))
        elif kind == 'argument' and name.startswith('--test-threads='):
            out.add(('width', 'run', *name.split('=', 1)))
        elif kind == 'argument':
            words.append(name if name.isprintable() else repr(name))
    out |= {('selection', 'run', ' '.join(words) or '.', '-'), ('binary', 'run', os.path.realpath(executable), '-')}
    return out, given


def listed_now(directory):
    try:
        return os.listdir(directory)
    except OSError:
        return []


def inputs(raw, where, environ=None, run=None):
    """What the run took from outside itself, in the order it was first
    asked: `[(kind, role, path, value, reader, absolute), …]`, a line for each
    test that asked. A file or a directory this run made, and all under it, is
    its own work from the row that made it on. A program looked for along
    `PATH` is `path` and its name, wherever each session's `PATH` has it, and
    one looked for in every directory over the tree is `above` and its name.

    `run` is given what the run's other processes are to be held to: `made`, every
    path this one made, and `taken`, `(path, reader)` of each it read under the
    run's own directories (`PER_RUN`) that it did not make."""
    run = {} if run is None else run
    environ = os.environ if environ is None else environ
    along = {spelled(entry) for entry in environ.get('PATH', '').split(':') if entry.startswith('/')}
    programs = {program(name) for kind, _, _, _, name in raw if kind in ('child', 'search')}
    out, had, own = [], set(), set()
    reader = Readers(raw)
    above = {str(up) for up in ROOT.parents}
    made = {spelled(name.split('\x1f')[0]) for kind, _, value, _, name in raw
            if kind in ('made', 'renamed') or kind == 'link' and value == 'hard'}
    stamped, taken = {}, run.setdefault('taken', set())
    run['made'] = made
    _, given = itself(raw)
    for name in PLACED_BY if given else ():
        told = 'unset' if name not in environ else hashed(environ[name])
        if given.get(name, 'unset') != told:
            raise Broken(f'{name} is not judged as the process was given it')
    links, entered, its_own, image = {}, opaque(raw), set(), 0
    # Where this run writes its own evidence, whichever process made it.
    evidence = {spelled(environ[name]) for name in PER_RUN if environ.get(name)}
    own.update(evidence)

    @functools.lru_cache(maxsize=2**18)
    def under(path, _rows):
        while path not in ('/', ''):
            if path in own:
                return True
            path = os.path.dirname(path)
        return False

    def ours(path):
        return under(path, len(own))

    def make(path):
        """This run's work from here on. A read of what stood there is of a file
        the run then replaced, and not of one that moved under it."""
        path = through(path)
        own.add(path)
        for at in stamped.pop(path, ()):
            out[at] = (*out[at][:3], 'replaced', *out[at][4:])

    def through(path):
        """`path` with every link this run made in it followed."""
        for _ in range(32 if links else 0):
            for link, to in links.items():
                if path == link or path.startswith(link + '/'):
                    path = spelled(to + path[len(link):])
                    break
            else:
                break
        return path

    for number, (kind, pid, value, thread, name) in enumerate(raw):
        absolute = None
        if kind in ('given', 'argument', 'failed', 'search'):
            continue
        if kind == 'setenv':
            its_own.add((pid, name))
            continue
        if kind == 'start':
            image += pid == reader.binary
            continue
        if kind == 'program':
            if pid == reader.binary and image == 1:
                continue
            absolute = os.path.realpath(name)
            key = ('program', *placed(absolute, where))
        elif kind in ('env', 'environ'):
            its_child = pid != reader.binary or image != 1
            if its_child and kind == 'environ':
                continue  # Of what it was given, which is filed.
            key = (kind, kind, name or '.')
            if kind == 'environ':
                value = 'names:' + hashlib.sha256('\n'.join(sorted(given)).encode()).hexdigest() if given else '-'
            elif its_child:
                # What its parent set for it is the run's own; what the run was given is not.
                value = given.get(name, 'unset')
                value = 'set' if name in PER_RUN and value != 'unset' else value
            else:
                if (name.startswith(ENV_PREFIXES) or name in PLACED_BY) and (pid, name) not in its_own and (
                        given and value != given.get(name, 'unset')):
                    raise Broken(f'{name} is not what the process was given, and it did not set it')
                if (pid, name) in its_own:
                    value = given.get(name, 'unset')
                value = 'set' if name in PER_RUN and value != 'unset' else value
        elif kind == 'child':
            if number not in entered:
                continue
            seen = 'child' if entered[number] else 'opaque'
            key = (seen, seen, program(name))
        else:
            if kind == 'link':
                name, to = map(spelled, name.split('\x1f'))
                links.pop(name, None)
                if value != 'hard':
                    links[name] = to
                elif ours(through(to)):
                    make(name)
                else:
                    # A second name of a file that is not this run's work.
                    links[name] = through(to)
                continue
            if kind == 'renamed':
                name, source = map(spelled, name.split('\x1f'))
                links.pop(name, None)
                if source in links:
                    links[name] = links.pop(source)
                else:
                    make(name)
                continue
            absolute = spelled(name)
            if kind == 'made':
                links.pop(absolute, None)
                make(absolute)
                continue
            if value.startswith('link:'):
                # Told of the link itself, and not of what stands behind it.
                absolute = os.path.join(through(os.path.dirname(absolute)), os.path.basename(absolute))
                if absolute in links:
                    continue  # The run's own.
                value = 'directory' if os.path.normpath(name) in LINKED else value
            else:
                absolute = through(absolute)
            if kind == 'refused':
                role, path = placed(absolute, where)
                if sealed(role, path):
                    continue
                key = (kind, kind, f'{role}/{path}')
            elif ours(absolute):
                # Appended to or asked for, nothing of what stood there was read.
                if evidence and value != 'there' and kind != 'absent' and absolute not in evidence and any(
                        absolute.startswith(root + '/') for root in evidence):
                    taken.add((absolute, reader(pid, thread)))
                elif kind == 'list' and absolute in evidence:
                    taken.update((f'{absolute}/{name}', reader(pid, thread)) for name in listed_now(absolute))
                continue
            elif kind in ('stat', 'absent') and os.path.basename(absolute) in programs and (
                    os.path.dirname(absolute) in along):
                key = (kind, 'path', os.path.basename(absolute))
            elif absolute in above:
                key = (kind, 'above', '.')
            elif os.path.dirname(absolute) in above - {str(Path.home())} and kind in ('absent', 'file'):
                key = (kind, 'above', os.path.basename(absolute))
            else:
                key = (kind, *placed(absolute, where))
            if kind == 'absent' and absolute in made:
                value = 'made'  # A name of the temporary directory too: one the run leaves there is another answer the next time.
        who = reader(pid, thread)
        # One line a test, and one more for each other answer it was given.
        if (key, who, value, absolute) in had:
            continue
        had.add((key, who, value, absolute))
        if absolute and ':' in value:
            stamped.setdefault(absolute, []).append(len(out))
        out.append((*key, value, who, absolute))
    return out


# --- the list ---------------------------------------------------------------

def load(path):
    """A list's `[(role, pattern, whose), …]`: `''` every test's, `always` the
    tests' of `always.tsv`, `asked` every test's that asks and does not open."""
    out = []
    for number, line in enumerate(Path(path).read_text().splitlines(), 1):
        if not line or line.startswith('#'):
            continue
        cells = line.split('\t')
        if len(cells) not in (2, 3) or not all(cells) or cells[2:] not in ([], ['always'], ['asked']):
            raise Broken(f'{path}:{number}: a row is a role, a tab and a path, `always` where it is '
                         f'for the tests of always.tsv alone, `asked` where nothing of it is opened')
        out.append((cells[0], cells[1], (cells[2:] or [''])[0]))
    return out


@functools.lru_cache(maxsize=None)
def matcher(pattern):
    """`*` inside one component; a closing `/**` the directory and all under it."""
    tree = pattern == '**' or pattern.endswith('/**')
    head = pattern[:-3] if pattern.endswith('/**') else '' if tree else pattern
    text = '/'.join(fnmatch.translate(part).removeprefix('(?s:').removesuffix(r')\Z').removesuffix(r')\z')
                    .replace('.*', '[^/]*') for part in head.split('/'))
    return re.compile(f'(?s:{text}{"(?:/.*)?" if head and tree else ".*" if tree else ""})' + r'\Z')


# A call that opens nothing: the walk's readers stat every source.
ASKS = ('stat', 'absent', 'list')


class Listed:
    def __init__(self, listed):
        self.exact = {row for row in listed if '*' not in row[1]}
        self.globs = {}
        for role, pattern in listed:
            if '*' in pattern:
                self.globs.setdefault(role, []).append(pattern)
        # Reading a file sees that its directories stand.
        self.above = {(role, '.') for role, _ in listed}
        for role, pattern in listed:
            parts = pattern.split('/')
            for n in range(1, len(parts)):
                if '*' in parts[n - 1]:
                    break
                self.above.add((role, '/'.join(parts[:n])))
        self.used = set()

    def holds(self, kind, role, path):
        if (role, path) in self.exact:
            self.used.add((role, path))
            return True
        for pattern in self.globs.get(role, ()):
            if matcher(pattern).match(path):
                self.used.add((role, pattern))
                return True
        return kind == 'stat' and (role, path) in self.above


def always(path=None):
    """`{binary: {test: why}}` of `always.tsv`."""
    path = LISTS / 'always.tsv' if path is None else Path(path)
    out = {}
    for number, line in enumerate(path.read_text().splitlines(), 1):
        if not line or line.startswith('#'):
            continue
        cells = line.split('\t')
        if len(cells) != 3 or not all(cells):
            raise Broken(f'{path}:{number}: a row is a binary, a test and why')
        out.setdefault(cells[0], {})[cells[1]] = cells[2]
    return out


def gone(binary, tests, marked):
    """The rows of `always.tsv` whose test this binary does not have."""
    return sorted(set(marked.get(binary, {})) - set(tests))


class Marks:
    """Whether a reader is a test that runs always. A thread's name holds a
    test's first 63 bytes, so a longer one is met by what it holds."""

    def __init__(self, tests):
        self.whole = set(tests)
        self.cut = {os.fsdecode(os.fsencode(name)[:63]) for name in tests if len(os.fsencode(name)) > 63}

    def __contains__(self, reader):
        return reader in self.whole or reader in self.cut


# What Apple's frameworks keep for themselves, a compiled shader or a font
# table: rebuilt at will, and rewritten under a run that draws.
APPLE_CACHE = re.compile(r'private/var/folders/[^/]+/[^/]+/C(/com\.apple\..*)?\Z')


# What `uv` locks while it looks a Python up: always empty, made anew where it is not, and
# in one of the temporary directory's two roots, so a row of it would never replay (item 5787).
UV_LOCK = re.compile(r'uv-[0-9a-f]{16}\.lock\Z')


def sealed(role, path):
    return role == 'temp' and bool(UV_LOCK.match(path)) or role == 'host' and (('/' + path).startswith(SEALED) or bool(APPLE_CACHE.match(path)))


def judge(binary, took, listed, marked):
    """`[complaint, …]`: every read the list does not hold, by the test that
    made it, and every opaque child of a test not marked to run always.
    `listed` is the list's rows (`load`)."""
    marks = Marks(marked.get(binary, {}))
    everyone, asks, theirs = (Listed([row[:2] for row in listed if row[2] == whose]) for whose in ('', 'asked', 'always'))
    asked = {'absent': 'asks for (and finds absent)', 'list': 'lists', 'env': 'asks for', 'program': 'runs',
             'library': 'loads', 'environ': 'takes the whole environment', 'stat': 'asks about', 'child': 'starts', 'opaque': 'starts'}
    out = []
    for kind, role, path, value, reader, _ in took:
        who = reader or 'a thread no test names'
        always_runs = reader in marks
        if kind == 'opaque' and not always_runs:
            out.append(f'{binary}: `{who}` starts `{path}`, whose reads cannot be seen: '
                       f'mark the test in docs/audit/reads/always.tsv')
        if (kind, role, path) == ('list', 'temp', '.') and not always_runs:
            # Every process's names on the host: no list may hold that.
            out.append(f"{binary}: `{who}` lists the host's temporary directory: give it a directory of its own")
        its_own = (kind, role, value) == ('absent', 'temp', 'made')  # A row, for its next run, and of the host no read.
        if not its_own and not sealed(role, path) and not (kind == 'env' and path in ENVIRONMENT) and not (
                everyone.holds(kind, role, path) or kind in ASKS and asks.holds(kind, role, path)
                or always_runs and theirs.holds(kind, role, path)):
            how = f'is refused (errno {value})' if kind == 'refused' else asked.get(kind, 'reads')
            out.append(f'{binary}: undeclared read: `{who}` {how} {path}' if kind == 'refused' else
                       f'{binary}: undeclared read: `{who}` {asked.get(kind, "reads")} {role}\t{path}')
    return out


# --- the record -------------------------------------------------------------

def digest(path):
    with open(path, 'rb') as stream:
        return 'sha256:' + hashlib.file_digest(stream, 'sha256').hexdigest()


@functools.lru_cache(maxsize=None)
def digest_once(path, _stamp):
    """A file's digest, one time for one stamp (`held`): what the replay ahead of
    a run hashed (`tools/kept.py`) is not hashed again to judge it."""
    return digest(path)


def stamp(stat):
    """What stands for a file that is not hashed: its size, time and inode, and the inode's
    change time, which a mode, a link or a rewrite moves though its own time is set back."""
    modified, changed = (f'{ns // 10**9}.{ns % 10**9:09d}' for ns in (stat.st_mtime_ns, stat.st_ctime_ns))
    return f'{stat.st_size}:{modified}:{stat.st_ino}:{changed}'


def held(kind, value):
    """As much of a stamp as a row of `kind` is held to: all of it where the stamp is the
    row's value, and no change time where a hash is, or the names of a directory."""
    hashes = kind in ('list', 'program') or kind in ('file', 'library') and int(value.split(':')[0]) <= BIG
    return value.rpartition(':')[0] if hashes else value


def hashed(text):
    return 'sha256:' + hashlib.sha256(os.fsencode(text)).hexdigest()


def leads(path):
    """A link's row: `link:` and where it leads, quoted into one word."""
    return f'link:{urllib.parse.quote(os.readlink(path), errors="surrogateescape")}'


def by_name(value, path):
    """What a `stat` said of `path`, ended as `ls -F` ends a name that is itself a link:
    a run moved with a link left in its place is the same files by another name."""
    return f'{value}@' if os.path.islink(path) else value


def laid_anew(path):
    return any(path == f'{root}/{name}' for root in (spelled(str(ROOT)), os.path.realpath(ROOT)) for name in LAID_ANEW)


def laid(path, stat):
    """What a `stat` said of a file laid anew (`LAID_ANEW`): its bytes by their hash, taken of
    the file that stands under this stamp, its size, its time, which the walk's readers hold
    to its sources', and its mode."""
    size, modified, _ = stamp(stat).split(':', 2)
    return f'laid:{digest_once(path, stamp(stat)).removeprefix("sha256:")}:{size}:{modified}:{stat.st_mode & 0o7777:o}'


def valued(kind, value, absolute):
    """What stands for this input in a key, held to what the call saw. `moved`
    is a file that is not now what it was then, or that two calls saw
    differently (`-`), `replaced` one the run read and then put its own in the
    place of, and `refused` one the host would not show: a record that holds
    any of them keys nothing."""
    if value == 'replaced':
        return value
    if kind in ('env', 'refused'):
        return 'refused' if kind == 'refused' else value
    if kind == 'program':
        return digest_once(absolute, value) if stamp_now(absolute, kind) == value else 'moved'
    if kind == 'absent':
        return 'absent' if value == 'made' or not os.path.lexists(absolute) else 'moved'
    try:
        if value == 'there':
            return by_name('there', absolute) if os.path.lexists(absolute) else 'moved'
        if value.startswith('link:'):
            return leads(absolute) if hashed(os.readlink(absolute)) == value[len('link:'):] else 'moved'
        now = os.stat(absolute)
        if value == 'directory':
            return by_name('directory', absolute) if os.path.isdir(absolute) else 'moved'
        if held(kind, stamp(now)) != value:
            return 'moved'
        if kind == 'list':
            return 'names:' + hashlib.sha256('\n'.join(sorted(os.listdir(absolute))).encode()).hexdigest()
        if kind == 'stat':
            return by_name(laid(absolute, now) if laid_anew(absolute) else f'stamp:{value}', absolute)
        if now.st_size > BIG or not os.path.isfile(absolute):
            return f'stamp:{value}'
        return digest_once(absolute, value)
    except OSError:
        return 'moved'


def stamp_now(path, kind):
    try:
        return held(kind, stamp(os.stat(path)))
    except OSError:
        return None


@functools.lru_cache(maxsize=None)
def system_build():
    return subprocess.run(['/usr/bin/sw_vers', '-buildVersion'], capture_output=True, text=True, check=True).stdout.strip()


class Told(NamedTuple):
    """What libtest said of a run: `{test: ok, FAILED or ignored}`, and its own counts."""
    tests: dict
    passed: int
    failed: int
    ignored: int


TOLD = re.compile(r'test (\S+)(?: - should panic)? \.\.\. (ok|FAILED|ignored)(?:, .*)?$')
RESULT = re.compile(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;')


def told(lines):
    """`Told` of a libtest binary's lines, None where it came to no result."""
    tests, counts = {}, None
    for line in lines:
        if found := TOLD.match(line.rstrip('\n')):
            tests[found[1]] = found[2]
        elif found := RESULT.match(line):
            counts = tuple(map(int, found.groups()))
    return counts and Told(tests, *counts)


def told_of(log):
    """`told` of a log, in bounded pieces: a failing test may print megabytes."""
    def lines():
        with open(log, errors='replace') as stream:
            while part := stream.readline(65536):
                yield part
    return told(lines())


def verdict(code, said, always_ran):
    """The run's verdict as rows of its record, and as many `unkept` ones as it
    forbids keeping by: it failed, a test that runs always ran in it, or a
    test's verdict is not told by its name."""
    if said is None:
        rows_, unsaid = {('verdict', 'run', 'exit', str(code))}, 1
    else:
        counts = dict(exit=code, ran=said.passed + said.failed, passed=said.passed, ignored=said.ignored)
        rows_ = {('verdict', 'run', name, str(many)) for name, many in counts.items()}
        rows_ |= {('verdict', 'test', name, word) for name, word in said.tests.items()}
        unsaid = abs(sum(said[1:]) - len(said.tests))
    failed = max(int(code != 0), said.failed if said else 0)
    return rows_ | {('unkept', 'run', why, str(many)) for why, many in (
        ('failed', failed), ('always', always_ran), ('unsaid', unsaid)) if many}


def told_apart(took):
    """`{(kind, role, name, absolute, link): what the calls saw}` of what a record asks of
    the host; the rows that ask nothing of it are `itself`'s and `unasked`'s. What was
    told of a `link` itself is a question of its own, beside what stands behind it."""
    asked = {}
    for kind, role, name, value, _, absolute in took:
        if not sealed(role, name) and role not in ('child', 'opaque') and kind not in ('env', 'environ'):
            asked.setdefault((kind, role, name, absolute, link := value.startswith('link:')), set()).add(
                held(kind, value) if ':' in value and not link else value)
    told = {}
    for key, values in asked.items():
        # What says most: a call that says only that a file stands says no
        # other than a stat does; two stats that differ are a file that moved.
        most = [value for value in values if ':' in value] or [value for value in values if value != 'there'] or ['there']
        told[key] = most[0] if len(most) == 1 or key[0] in ('refused', 'absent') else '-'
        if 'replaced' in values and all(value == stamp_now(key[3], key[0]) for value in values if ':' in value):
            told[key] = 'replaced'  # And what the run left there is all its others read.
        elif 'replaced' in values:
            told[key] = '-'
    return told


def answered(told):
    """`{(kind, what the calls saw, absolute): value}`, each asked of the host once."""
    asked = list({(kind, value, absolute) for one in told for (kind, _, _, absolute, _), value in one.items()})
    with ThreadPoolExecutor(max_workers=8) as pool:
        return dict(zip(asked, pool.map(lambda of: valued(*of), asked)))


@functools.lru_cache(maxsize=None)
def line(kind, role, name, absolute, value):
    """A row of the record. One name for many places: the place is the value."""
    return kind, role, name, f'{absolute} {value}' if role in ('path', 'above') else value


class Lines(NamedTuple):
    """A record: its rows, the names that moved under the run, how many it replaced."""
    rows: set
    moved: list
    replaced: int


def lines_of(took, told, values, was, where, outside=0, more=()):
    """The record of a run, or of one process of it: kind, role, path, value. `told`
    is `told_apart(took)` and `values` its answers, `was` what the run was and came to
    (`itself`, `verdict`), `outside` how many of its reads no list holds and `more`
    what else forbids keeping it, `(why, how many)`. A row `unkept` says
    why no verdict may be kept on it: a keeper reads those first, whatever else it
    holds a record to."""
    lines = {('system', 'host', 'build', system_build())}
    for kind, role, name, value in was:
        lines.add((kind, *placed(name, where), digest_once(name, stamp_now(name, 'program')) if os.path.isfile(name) else 'moved')
                  if kind == 'binary' else (kind, role, name, value))
    for kind, role, name, value, *_ in took:
        if role in ('child', 'opaque') or kind in ('env', 'environ'):
            lines.add((kind, role, name, '-' if role in ('child', 'opaque') else value))
    lines = {('width', 'run', name, value) if kind == 'env' and name in WIDTHS else (kind, role, name, value)
             for kind, role, name, value in lines}
    counts, moved = dict.fromkeys(('moved', 'replaced', 'refused'), 0), []
    for (kind, role, name, absolute, _), saw in told.items():
        value = values[kind, saw, absolute]
        lines.add(line(kind, role, name, absolute, value))
        if value in counts:
            counts[value] += 1
            if value == 'moved':
                moved.append(f'{role}\t{name}')
    unseen_children = sum(kind == 'opaque' for kind, *_ in lines)
    lines |= {('unkept', 'run', why, str(many)) for why, many in (
        *counts.items(), ('opaque', unseen_children), ('red', outside), *more) if many}
    return Lines(lines, sorted(moved), counts['replaced'])


def write_record(path, lines):
    path.parent.mkdir(parents=True, exist_ok=True)
    with gzip.open(path, 'wt', compresslevel=1) as stream:
        stream.writelines('\t'.join(row) + '\n' for row in sorted(lines))


# --- the run ----------------------------------------------------------------

def recorder(directory=None):
    """The recorder, built once a source: `target/reads/recorder-<hash>.dylib`."""
    directory = ROOT / 'target/reads' if directory is None else Path(directory)
    built = directory / f'recorder-{hashlib.sha256(RECORDER.read_bytes()).hexdigest()[:16]}.dylib'
    if not built.is_file():
        directory.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory(dir=directory) as room:
            half = Path(room) / built.name
            subprocess.run(['/usr/bin/cc', '-O2', '-Wall', '-Wextra', '-Werror', '-dynamiclib', '-o', str(half),
                            str(RECORDER)], check=True)
            os.replace(half, built)
    return built


def withheld(name):
    return any(fnmatch.fnmatchcase(name, pattern) for pattern in WITHHELD)


def environment(binary, environ, lists=None):
    """What of `environ` a test binary is given: `ENVIRONMENT`, and what its list names."""
    declared = (LISTS if lists is None else Path(lists)) / f'{binary}.tsv'
    asks = Listed([('env', pattern) for role, pattern, _ in (load(declared) if declared.is_file() else ()) if role == 'env'])
    return {name: value for name, value in environ.items()
            if name in ENVIRONMENT or not withheld(name) and asks.holds('env', 'env', name)}


def recorded(command, raw, binary=None, environ=None, lists=None):
    """`command` with the recorder in it and its rows going to `raw`. It is
    `env`'s to load, as the last word before the binary: the programs a gate
    wraps a binary in are Apple's and drop the variable. With a `binary`, `env`
    takes out every variable of `environ`, the runner's, that is not to be given it."""
    kept = environment(binary, dict.fromkeys((*(environ or {}), *BETWEEN), ''), lists) if binary else {}
    drops = sorted({*(environ or {}), *BETWEEN} - set(kept)) if binary else []
    return ['/usr/bin/env', *(word for name in drops for word in ('-u', name)), f'ATTRITION_READS_TO={raw}', f'DYLD_INSERT_LIBRARIES={recorder()}', *map(str, command)]


def unseen(executable):
    """The `UNSEEN` calls `executable` imports."""
    said = subprocess.run(['/usr/bin/nm', '-u', str(executable)], capture_output=True, text=True, check=True).stdout
    imports = {line.strip().removeprefix('_') for line in said.splitlines()}
    imports |= {name.split('$')[0] for name in imports}
    return sorted(imports & set(UNSEEN))


def binary_name(target):
    """`lib-sim`, `bin-client`, `test-sweep_a_f`: Cargo's own kind and name."""
    kind = target['kind'][0]
    return f"{'lib' if kind in ('lib', 'rlib') else kind}-{target['name']}"


class One(NamedTuple):
    """One process, judged: what the run's record needs of it, no line twice."""
    complaints: list
    took: set
    was: set
    readers: set
    made: set
    taken: set


def settle_one(binary, record, environ, listed, marked):
    raw = rows(record)
    run = {}
    took = inputs(raw, roots(environ), environ, run)
    complaints = [] if listed is None else judge(binary, took, listed, marked)
    return One(complaints, {(kind, role, path, value, None, absolute) for kind, role, path, value, _, absolute in took},
               itself(raw)[0], {row[4] for row in took}, run['made'], run['taken'])


def each(act, *columns):
    """`map`, in processes where there are many records to read."""
    if len(columns[0]) < 16:
        return list(map(act, *columns))
    with ProcessPoolExecutor(max_workers=8) as pool:
        return list(pool.map(act, *columns, chunksize=4))


def pack(record):
    """A red run's rows, kept for `learn` at a twentieth of their size."""
    with open(record, 'rb') as rows_, gzip.open(f'{record}.gz', 'wb', compresslevel=1) as packed:
        while part := rows_.read(2**20):
            packed.write(part)
    os.unlink(record)


# What a red binary prints, of its complaints and of the files that moved.
SHOWN = 20


def gathered(complaints):
    """A complaint a line the list lacks, by the first test that made it and
    how many did: a whole gate's sweeps asked 340,000 times for 200 lines."""
    tests, first = {}, {}
    for said in complaints:
        what = re.sub(r'`[^`]*` ', '', said, count=1)
        first.setdefault(what, said)
        tests.setdefault(what, set()).add(said)
    return [first[what] + (f' (and {len(of) - 1} more tests)' if len(of) > 1 else '') for what, of in tests.items()]


def settle(binary, raw, filed, tests, environ, lists=None, processes=None, code=0, said_by=None, apart=None,
           restored=(), kept=0):
    """`(exit, [line, …])`: judge a finished run's rows and file its record.
    `raw` is the run's one record, or the list of them, and `processes` how
    many the runner started: each leaves one. `code` is the exit the run came
    to and `said_by` what its tests did (`Told`): the record holds both.

    `apart`, `{record's name: (its exit, Told)}` of the run's processes, is given in place
    of each such pair that process's own record (item 5782): `(rows, the paths it made)`.
    One that ended badly after its last test said `ok` is `unkept failed`. What it read
    that another of them left is `unkept left` there, an input of its own.

    `kept` is how many of the run's processes were not started, their verdicts kept, and
    `restored` the paths put back for them: the run's own, as if they had made them
    (item 5786). The run's record then says `unkept kept`, for their inputs are not in it."""
    lists = LISTS if lists is None else Path(lists)
    marked = always(lists / 'always.tsv')
    complaints = [f'{binary}: `{name}` is marked to run always and is not in the binary'
                  for name in gone(binary, tests, marked)]
    declared = lists / f'{binary}.tsv'
    raw = [raw] if isinstance(raw, (str, Path)) else list(raw)
    if not raw:
        raise Broken('no process of it left a record')
    if processes is not None and len(raw) != processes:
        raise Broken(f'{len(raw)} of {processes} processes left a record')
    listed = load(declared) if declared.is_file() else None
    many = len(raw)
    results = each(settle_one, [binary] * many, raw, [environ] * many, [listed] * many, [marked] * many)
    took = sorted(set().union(*(one.took for one in results)), key=repr)
    made = set(restored).union(*(one.made for one in results))
    # Trusted to be the run's own, so held to be: a row that stood there before
    # it is an input its record names nowhere (DECISIONS 227 §3).
    stood = {f'{binary}: `{reader or "a thread no test names"}` reads {path}, which no process of the run made'
             for one in results for path, reader in one.taken if not {path, *map(str, Path(path).parents)} & made}
    complaints += gathered(sorted(stood))
    outside = len(complaints) + (listed is None) + sum(len(one.complaints) for one in results)
    marks = Marks(marked.get(binary, {}))
    ran = {name for name, word in (said_by.tests if said_by else {}).items() if word != 'ignored' and name in marks.whole}
    # A test whose verdict's line is broken is known by what it read.
    ran_unsaid = {reader for one in results for reader in one.readers if reader in marks} - {
        os.fsdecode(os.fsencode(name)[:63]) for name in ran} - ran
    was = set().union(*(one.was for one in results)) | verdict(code, said_by, len(ran) + len(ran_unsaid))
    where = roots(environ)
    own = [told_apart(one.took) for one in results] if apart is not None else []
    told_ = told_apart(took)
    values = answered([told_, *own])
    lines, moved, replaced = lines_of(took, told_, values, was, where, outside, [('kept', kept)])
    write_record(Path(filed), lines)
    for record, one, asked in zip(raw, results, own):
        ended, did = apart[Path(record).name]
        always_ran = sum(name in marks.whole for name, word in did.tests.items() if word != 'ignored') if did else 0
        left = {path for path, _ in one.taken if not {path, *map(str, Path(path).parents)} & one.made}
        apart[Path(record).name] = lines_of(
            one.took, asked, values, one.was | verdict(ended, did, always_ran), where,
            len(one.complaints) + (listed is None), [('left', len(left))]).rows, one.made
    if listed is None:
        complaints.append(f'{binary}: no list of what it reads (docs/audit/reads/{binary}.tsv); '
                          f'`python3 tools/reads.py learn {binary} {Path(raw[0]).parent}/*.rows.gz` writes one from this run')
    else:
        complaints += gathered(said for one in results for said in one.complaints)
    said = [f'Reads: {binary}: {len(lines)} inputs, {len(moved)} moved under the run, '
            f'{f"{replaced} replaced by it, " if replaced else ""}{len(complaints)} outside its list']
    said += [f'{binary}: moved under the run: {name}' for name in moved[:SHOWN]]
    said += complaints[:SHOWN]
    if len(complaints) > SHOWN:
        said.append(f'{binary}: and {len(complaints) - SHOWN} more; `python3 tools/reads.py learn {binary} <its .rows.gz>` '
                    f'writes them all')
    return (RED if complaints else 0), said


def judged(binary, executable, raw, filed, tests, environ, code, processes=None, said_by=None, apart=None, restored=(), kept=0):
    """A finished run's exit with its reads judged, and the lines to print. A
    run that was stopped or never ran its tests keeps its own exit; a record
    that cannot be read is an infrastructure failure. A caller that says no
    test's verdict (`said_by`) leaves a record nothing is kept on."""
    if code not in (0, TESTS_FAILED):
        return code, []
    try:
        red, said = settle(binary, raw, filed, tests, environ, processes=processes, code=code, said_by=said_by, apart=apart,
                           restored=restored, kept=kept)
        if calls := unseen(executable):
            red = RED
            said.append(f'{binary}: calls {", ".join(calls)}, which tools/reads/recorder.c does not stand in front of')
    except (Broken, OSError, RuntimeError, subprocess.CalledProcessError) as error:
        return 125, [f'Reads: {binary}: {error}']
    raw = [raw] if isinstance(raw, (str, Path)) else raw
    if red:
        each(pack, raw)
    else:
        for record in raw:
            os.unlink(record)
    return red or code, said


def seen_by(record, environ, marks):
    """What a list may come to say of a record: no refusal, and no temporary name the run made, which `judge` passes over too."""
    return {(kind, role, name, reader in marks) for kind, role, name, value, reader, _ in inputs(rows(record), roots(environ), environ)
            if kind != 'refused' and (kind, role, value) != ('absent', 'temp', 'made')}


def learn(binary, records, environ, lists=None):
    """The list as this run would have it: a pattern kept where it still held
    something, and a line for every read no pattern holds, for the tests that
    run always alone where no other asked. A refusal is never learnt: its row
    is written by hand, for a file that is meant to be refused."""
    lists = LISTS if lists is None else Path(lists)
    path = lists / f'{binary}.tsv'
    old = load(path) if path.is_file() else []
    heads = [line for line in path.read_text().splitlines() if line.startswith('#')] if path.is_file() else []
    marks = Marks(always(lists / 'always.tsv').get(binary, {}))
    everyone, asks, theirs = (Listed([row[:2] for row in old if row[2] == whose and '*' in row[1]])
                              for whose in ('', 'asked', 'always'))
    fresh, marked_fresh = set(), set()
    many = len(records)
    for asked in each(seen_by, records, [environ] * many, [marks] * many):
        for kind, role, name, by_marked in asked:
            if sealed(role, name) or everyone.holds(kind, role, name) or (
                    kind in ASKS and asks.holds(kind, role, name)):
                continue
            if not by_marked:
                fresh.add((role, name))
            elif not theirs.holds(kind, role, name):
                marked_fresh.add((role, name))
    lines = [(*row, '') for row in fresh | everyone.used] + [(*row, 'asked') for row in asks.used] + [(*row, 'always') for row in (marked_fresh - fresh) | theirs.used]
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(''.join(line + '\n' for line in heads + ['\t'.join(filter(None, row)) for row in sorted(lines)]))
    return lines


def grown(base, lists=None):
    """One line for a person: how the lists differ from `base`'s, and each
    whole tree that came to be open to every test."""
    lists = LISTS if lists is None else Path(lists)
    ran = subprocess.run(['git', '-C', str(lists), 'diff', '-U0', '--no-color', '--no-ext-diff', base, '--', '.'],
                         capture_output=True, text=True)
    if ran.returncode:
        return f'Lists: their growth is not read: {ran.stderr.strip().splitlines()[0]}'
    more = less = 0
    name, trees = '', []
    for line in ran.stdout.splitlines():
        if line.startswith(('+++ ', '--- ')):
            name = Path(line[4:]).stem if line != '+++ /dev/null' and line[0] == '+' else name
        elif line[:1] in ('+', '-') and line[1:2] not in ('', '#'):
            more, less = more + (line[0] == '+'), less + (line[0] == '-')
            cells = line[1:].split('\t')
            if line[0] == '+' and len(cells) == 2 and cells[1].endswith('**'):
                trees.append(f'{name} {" ".join(cells)}')
    return f'Lists: +{more} -{less} rows since {base}' + (
        f"; whole trees open to every test: {', '.join(trees)}" if trees else '')


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('act', choices=('run', 'learn', 'show'))
    parser.add_argument('binary', help='lib-sim, bin-client, test-sweep_a_f, …')
    parser.add_argument('rest', nargs=argparse.REMAINDER)
    args = parser.parse_args(argv)
    environ = dict(os.environ)
    if args.act == 'learn':
        print(f'{len(learn(args.binary, args.rest, environ))} lines')
        return 0
    if args.act == 'show':
        for record in args.rest:
            for kind, role, name, _, thread, _ in inputs(rows(record), roots(environ), environ):
                print(kind, role, name, thread, sep='\t')
        return 0
    executable, *arguments = args.rest
    out = ROOT / 'target/reads'
    raw, filed = out / f'{args.binary}.rows', out / f'{args.binary}.tsv.gz'
    out.mkdir(parents=True, exist_ok=True)
    raw.unlink(missing_ok=True)
    log = out / f'{args.binary}.log'
    with log.open('w') as sink:
        ran = subprocess.run(recorded([executable, *arguments], raw, args.binary, environ), cwd=ROOT, stdout=sink, stderr=subprocess.STDOUT).returncode
    with log.open(errors='replace') as stream:
        shutil.copyfileobj(stream, sys.stdout)
    listing = subprocess.run([executable, '--list', '--format=terse'], capture_output=True, text=True, check=True)
    tests = [line.removesuffix(': test') for line in listing.stdout.splitlines()]
    code, said = judged(args.binary, executable, raw, filed, tests, environ, ran, said_by=told_of(log))
    print('\n'.join(said))
    return code


if __name__ == '__main__':
    sys.exit(main())
