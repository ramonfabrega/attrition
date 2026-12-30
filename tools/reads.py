#!/usr/bin/env python3
"""What a test binary reads, listed; and a read outside the list is red (item 5770, DECISIONS 224 §5).

    python3 tools/reads.py run lib-sim target/release/deps/sim-… [libtest arguments]
    python3 tools/reads.py learn lib-sim <record.rows>     # rewrite the list from a whole run
    python3 tools/reads.py show lib-sim <record.rows>      # what the run read, a line a read

**The list** is `docs/audit/reads/<binary>.tsv`, a line a read: the role and
the path under that role's root (`tree`, `install`, `ron-data`, …: `roots`).
`*` stands for anything inside one path component and a closing `/**` for a
whole tree. A list is what a binary MAY read. **The record** a run leaves
(`<output>/reads/<binary>.tsv`, never committed) is what it did read, each
with its hash, and is what a kept verdict would be keyed on.

**How a read is seen.** `tools/reads/recorder.c` stands in front of the libc
calls of the binary and of every child that lets it in, so no test is
changed and none can go round it. `sandbox-exec` was tried first and holds
less: its refusal reaches a test as an error many read as "file missing,
skipping", it never refuses a file that is not there, and it says no path.
Nothing here refuses a read either: the tests run to their own verdicts and
the binary is red afterwards, naming the path and the test.

**What a record holds**, of the five ways a run can depend on the host:
  a file opened       yes, with its hash (over `BIG`, its size, time and inode)
  a file absent       yes, whichever call asked
  a directory listed  yes, with the hash of its names
  the environment     each variable the binary asks for by name, and every
                      variable of `ENV_PREFIXES` it was started with, whoever
                      asks; `environ` where it takes the whole of it
  a child's reads     yes for a child the recorder could enter. Apple's own
                      programs refuse it (`/bin/zsh`, `/usr/bin/git`): such a
                      child is `opaque`, and the test that starts one must be
                      in `always.tsv`
It does not hold the clock, the process table or the network. Files of the
sealed system volume are one row, the system's build.

**`always.tsv`** names the tests that run whatever is kept: `binary`, `test`,
`why`. A row whose test the binary no longer has is red.
"""
import argparse
import fnmatch
import functools
import hashlib
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
LISTS = ROOT / 'docs/audit/reads'
RECORDER = ROOT / 'tools/reads/recorder.c'
ENV_PREFIXES = ('RON_', 'ATTRITION_')
# A dump of the archive is gigabytes: over this a file's identity stands for
# its hash. A rewrite that kept size, time and inode would pass unseen.
BIG = 64 * 2**20
SEALED = ('/System/', '/usr/lib/', '/usr/share/', '/usr/libexec/', '/usr/bin/', '/usr/sbin/', '/bin/', '/sbin/',
          '/Library/Apple/', '/dev/')
KINDS = ('start', 'file', 'list', 'stat', 'absent', 'made', 'env', 'environ', 'child')
RED = 101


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
        for spelled in dict.fromkeys((str(root), os.path.realpath(root))):
            out.append((role, spelled.rstrip('/')))
    return out


def placed(path, where):
    """`(role, relative path)`; a root itself is `.`."""
    path = os.path.normpath(path)
    if path.startswith('//'):
        path = path[1:]
    for role, root in where:
        if path == root:
            return role, '.'
        if path.startswith(root + '/'):
            return role, path[len(root) + 1:]
    return 'host', path.lstrip('/') or '.'


def rows(record):
    """The recorder's rows. One it cannot parse is a broken record."""
    out = []
    with open(record) as stream:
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
    return os.path.basename(name.split('\x1f')[0])


def inputs(raw, where):
    """What the run took from outside itself, in the order it was first
    asked: `[(kind, role, path, value, thread, absolute), …]`. A file or a
    directory this run made, and all under it, is its own work from the row
    that made it on."""
    out, had, own = [], set(), set()

    def ours(path):
        while path not in ('/', ''):
            if path in own:
                return True
            path = os.path.dirname(path)
        return False

    started = {pid for kind, pid, *_ in raw if kind == 'start'}
    for kind, pid, value, thread, name in raw:
        if kind == 'start':
            continue
        if kind in ('env', 'environ'):
            key = (kind, 'env', name or '*')
            absolute = None
        elif kind == 'child':
            seen = int(value) or pid
            key = ('opaque' if seen not in started else 'child', 'child', program(name))
            absolute = None
            # Every test that starts an opaque child must be known, not the first.
            if key[0] == 'opaque':
                if (key, thread) not in had:
                    had.add((key, thread))
                    out.append((*key, value, thread, absolute))
                continue
        else:
            absolute = os.path.normpath(name)
            if kind == 'made':
                own.add(absolute)
                continue
            if ours(absolute):
                continue
            key = (kind, *placed(absolute, where))
        if key in had:
            continue
        had.add(key)
        out.append((*key, value, thread, absolute))
    return out


# --- the list ---------------------------------------------------------------

def load(path):
    """A list's `[(role, pattern), …]`."""
    out = []
    for number, line in enumerate(Path(path).read_text().splitlines(), 1):
        if not line or line.startswith('#'):
            continue
        cells = line.split('\t')
        if len(cells) != 2 or not all(cells):
            raise Broken(f'{path}:{number}: a row is a role, a tab and a path')
        out.append(tuple(cells))
    return out


@functools.lru_cache(maxsize=None)
def matcher(pattern):
    """`*` inside one component; a closing `/**` the directory and all under it."""
    tree = pattern == '**' or pattern.endswith('/**')
    head = pattern[:-3] if pattern.endswith('/**') else '' if tree else pattern
    text = '/'.join(fnmatch.translate(part).removeprefix('(?s:').removesuffix(r')\Z').removesuffix(r')\z')
                    .replace('.*', '[^/]*') for part in head.split('/'))
    return re.compile(f'(?s:{text}{"(?:/.*)?" if head and tree else ".*" if tree else ""})' + r'\Z')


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


def judge(binary, took, listed, marked):
    """`[complaint, …]`: every read the list does not hold, by the test that
    made it, and every opaque child of a test not marked to run always. A
    thread's name is a test's first 63 bytes, so a mark is met by prefix."""
    out = []
    names = tuple(marked.get(binary, {}))
    for kind, role, path, _, thread, _ in took:
        who = thread or 'a thread the test started'
        if kind == 'opaque':
            if not thread or not any(n == thread or (len(thread.encode()) >= 63 and n.startswith(thread))
                                     for n in names):
                out.append(f'{binary}: `{who}` starts `{path}`, whose reads cannot be seen: '
                           f'mark the test in docs/audit/reads/always.tsv')
        if role != 'host' or not ('/' + path).startswith(SEALED):
            if not listed.holds(kind, role, path):
                asked = {'absent': 'asks for (and finds absent)', 'list': 'lists', 'env': 'asks for',
                         'environ': 'takes the whole environment', 'stat': 'asks about',
                         'child': 'starts', 'opaque': 'starts'}.get(kind, 'reads')
                out.append(f'{binary}: undeclared read: `{who}` {asked} {role}\t{path}')
    return out


# --- the record -------------------------------------------------------------

def digest(path):
    with open(path, 'rb') as stream:
        return 'sha256:' + hashlib.file_digest(stream, 'sha256').hexdigest()


def stamp(stat):
    return f'{stat.st_size}:{stat.st_mtime_ns // 10**9}.{stat.st_mtime_ns % 10**9:09d}:{stat.st_ino}'


def valued(kind, value, absolute, environ):
    """What stands for this input in a key. `moved` is a file that is not now
    what it was when it was opened: a record that holds one keys nothing."""
    if kind == 'env':
        name = value
        return 'unset' if name not in environ else 'sha256:' + hashlib.sha256(os.fsencode(environ[name])).hexdigest()
    if kind == 'absent':
        return 'absent' if not os.path.lexists(absolute) else 'moved'
    try:
        now = os.stat(absolute)
        if kind == 'list':
            return 'names:' + hashlib.sha256('\n'.join(sorted(os.listdir(absolute))).encode()).hexdigest()
        if kind == 'file':
            if stamp(now) != value:
                return 'moved'
            return f'stamp:{stamp(now)}' if now.st_size > BIG or not os.path.isfile(absolute) else digest(absolute)
        return 'directory' if os.path.isdir(absolute) else f'stamp:{stamp(now)}'
    except OSError:
        return 'moved'


def system_build():
    return subprocess.run(['/usr/bin/sw_vers', '-buildVersion'], capture_output=True, text=True, check=True).stdout.strip()


def write_record(path, took, environ):
    """The run's own record: kind, role, path, value."""
    lines = {('system', 'host', 'build', system_build())}
    for name in environ:
        if name.startswith(ENV_PREFIXES):
            lines.add(('env', 'env', name, valued('env', name, None, environ)))
    for kind, role, name, value, _, absolute in took:
        if role == 'host' and ('/' + name).startswith(SEALED):
            continue
        if role == 'child' or kind == 'environ':
            lines.add((kind, role, name, '-'))
        else:
            lines.add((kind, role, name, valued(kind, name if kind == 'env' else value, absolute, environ)))
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(''.join('\t'.join(line) + '\n' for line in sorted(lines)))
    return len(lines), sum(1 for line in lines if line[3] == 'moved')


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


def recorded(command, raw):
    """`command` with the recorder in it and its rows going to `raw`. It is
    `env`'s to load, as the last word before the binary: the programs a gate
    wraps a binary in are Apple's and drop the variable."""
    return ['/usr/bin/env', f'ATTRITION_READS_TO={raw}', f'DYLD_INSERT_LIBRARIES={recorder()}', *map(str, command)]


def binary_name(target):
    """`lib-sim`, `bin-client`, `test-sweep_a_f`: Cargo's own kind and name."""
    kind = target['kind'][0]
    return f"{'lib' if kind in ('lib', 'rlib') else kind}-{target['name']}"


def settle(binary, raw, filed, tests, environ, lists=None):
    """`(exit, [line, …])`: judge a finished run's rows and file its record."""
    lists = LISTS if lists is None else Path(lists)
    marked = always(lists / 'always.tsv')
    complaints = [f'{binary}: `{name}` is marked to run always and is not in the binary'
                  for name in gone(binary, tests, marked)]
    declared = lists / f'{binary}.tsv'
    took = inputs(rows(raw), roots(environ))
    count, moved = write_record(Path(filed), took, environ)
    if not declared.is_file():
        complaints.append(f'{binary}: no list of what it reads (docs/audit/reads/{binary}.tsv); '
                          f'`python3 tools/reads.py learn {binary} {raw}` writes one from this run')
    else:
        complaints += judge(binary, took, Listed(load(declared)), marked)
    said = [f'Reads: {binary}: {count} inputs, {moved} moved under the run, {len(complaints)} outside its list']
    return (RED if complaints else 0), said + complaints


def learn(binary, records, environ, lists=None):
    """The list as this run would have it: a pattern kept where it still held
    something, and a line for every read no pattern holds."""
    path = (LISTS if lists is None else Path(lists)) / f'{binary}.tsv'
    old = load(path) if path.is_file() else []
    heads = [line for line in path.read_text().splitlines() if line.startswith('#')] if path.is_file() else []
    listed, fresh = Listed([row for row in old if '*' in row[1]]), set()
    for record in records:
        for kind, role, name, *_ in inputs(rows(record), roots(environ)):
            if not (role == 'host' and ('/' + name).startswith(SEALED)) and not listed.holds(kind, role, name):
                fresh.add((role, name))
    lines = sorted(fresh | listed.used)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(''.join(line + '\n' for line in heads + ['\t'.join(row) for row in lines]))
    return lines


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
            for kind, role, name, _, thread, _ in inputs(rows(record), roots(environ)):
                print(kind, role, name, thread, sep='\t')
        return 0
    executable, *arguments = args.rest
    out = ROOT / 'target/reads'
    raw, filed = out / f'{args.binary}.rows', out / f'{args.binary}.tsv'
    out.mkdir(parents=True, exist_ok=True)
    raw.unlink(missing_ok=True)
    ran = subprocess.run(recorded([executable, *arguments], raw), cwd=ROOT).returncode
    listing = subprocess.run([executable, '--list', '--format=terse'], capture_output=True, text=True, check=True)
    tests = [line.removesuffix(': test') for line in listing.stdout.splitlines()]
    red, said = settle(args.binary, raw, filed, tests, environ)
    print('\n'.join(said))
    return ran or red


if __name__ == '__main__':
    sys.exit(main())
