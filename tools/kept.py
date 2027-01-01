#!/usr/bin/env python3
"""A verdict kept by the process, while its last green record replays (item 5782, DECISIONS 227 §3).

    python3 tools/kept.py            # what stands in this tree's store

**A unit** is one process of rondata's library, or one half of a binary beside it (item
5787): its tests by name, in their order. A test added to it is another unit, and has no record. **Its record** (`tools/reads.py`) is
what that process was, was given and read. `target/reads/kept` holds the last green one of
each unit of a binary, and what the process left in its run's own directories, which the
run's other readers want: another build's records can replay nowhere, so its first green
unit empties that binary's store. The library's stands in the directory itself and each other
binary's in one of its own under it, with its own list in its head: they are set aside together. A record that says `unkept` for any reason is never put there.

**A verdict is kept at a booking gate alone** (`--booking`, which `release_gate.py` says), and only of
a unit that a gate with no test left out has too: another is filed nowhere, for no whole gate
would hold it to its record.

**A record is replayed against the host, row by row, and never held to another record**
(`Host.now`). A row that cannot be asked of the host is a unit not kept. A place with two
roots (`temp`) is asked at both, and both are to answer as the row does.

**The store's head is the tools and the lists** (`rules`): a mark, a row of the library's
list or a rule of the judge that moved is asked of every unit again, for a store under another
head is an empty one.

**A red unit has no record** (`Keeper.named`, `Keeper.came_to`): what stood for a test that came out red goes
as its line is seen, a fifth of a second after it at the most, whatever the gate then ends on, and at every kind of gate;
what stood for one that was cut with no verdict goes as its process ends. A red another gate
of the tree named since this one asked outlives what this one files (`Store.write`: a line has its moment), and one
that no disk has room for takes the binary's records with it (`Store.drop`), as names that nobody can read do (`Store.readable`).

**The keeping is on** (`KEEPING`, since the pass of 2026-12-31): a booking gate does not run a unit
whose record replays, and every other gate runs every unit and prints what it would have kept. The
word is this file's alone: no flag and no variable sets it.

**The standing check** (`Keeper.hold`): each unit whose record replayed and that was run is
held to it, its verdict test by test and its rows by the row. A row in one and not in the
other, where the key said that nothing had changed, is an input nobody records. At a whole
gate that is red (`DRIFT`) and every record is set aside, and so is a check that held none where
records of this binary stand. **While that directory stands nothing is kept or filed and a
whole gate is red**, by what was found in it: whoever mends the recorder removes it by hand.
A gate that is not whole says a disagreement, is not red, and drops that unit's record: there it runs
only where the unit ran, at a lane's gate or with the keeping off. A row the host itself has changed since is no such input, nor is what the run
then read of that place: its unit is said to be held in part, and by its verdicts and its every
other row (item 5791). What follows from such a row is not compared, and the record goes: a verdict that turned in a unit
that read the row anew, a read beneath a name that was not there, one of a file its new words name. A row that nothing explains
beside such a verdict is said in its line and turns no exit, for a red path reads files of its own (DECISIONS 231 §2). In a directory whose listing
moved a name is new where it was none of those that stood when the record was asked (`Keeper.new_in`). A binary beside the
library whose record was held to nothing is named, with why, but one whose every test is marked; the library's units are counted, the first of them named.

**How many of those kept were held**: a gate that keeps a unit leaves its name in the store's `since`, and its binary's digest; the next whole
gate says how many of them it held on that binary, which not, and which were kept on a binary that no whole gate ran since.

**A red is told from the keeper's own by a run** (`Keeper.told_by_a_run`, DECISIONS 230 §2). Where a unit's tests
are `FAILED` that its record says `ok`, and it asks for a variable a whole gate said otherwise than the
record's gate (a verifier, the stride), the unit runs once more as that gate said them, by the runner's own path, and
that run is held to the record whole. Green, and its every row the record's: the red is the whole gate's own, a read
its red path made with it, the record goes and no store is set aside. `FAILED` by its tests, or green by other reads: the keeper kept a red.
A run that could not be made, one that ended on an exit not its tests' (a kill, a timeout, a lost lease), and one whose verdict turned
with a row that had moved by then tell nothing (DECISIONS 231 §2): the gate is red for the test, the record goes, no store is
set aside, and the line says which it was. That run is filed nowhere. **A stop under it costs the check**: each record it was to hold has
gone already, so no later gate says that one was kept red, and the line of the stop names the units and their tests, to be run by hand.

**A whole gate says other variables than the gate that left the record**, which is a
landing's: its own is `unkept` by each verifier, so the one that stands is left standing
where the check held it. What it says otherwise is `WHOLE_SAYS`, a reason each, set aside
for the check alone and never for keeping. Its reads are else to be the same, one for one:
no verifier was seen to read a file its test does not (59 units, both ways).
"""
import contextlib
import fcntl
import functools
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import threading
import time
import zlib
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple

import reads

ROOT = Path(__file__).resolve().parents[1]
STORE = ROOT / 'target/reads/kept'
BINARY = 'lib-rondata'
# **Whether a verdict is kept.** Turned on by the pass of 2026-12-31 (DECISIONS 229 §1), and this line's alone.
KEEPING = True
# What decides what is recorded, judged and kept, beside the library's list and the marks.
TOOLS = tuple(ROOT / 'tools' / name for name in ('kept.py', 'reads.py', 'isolated_tests.py', 'test_runtime.py'))
# The one variable whose files a reader asks for by name. Every other's are a process's own,
# named by its pid, and a pid comes again.
BY_NAME = 'RON_WINDOW_ROWS'
NOT_WHOLE = 'a unit of no whole gate'
OTHER_RULES, SET_ASIDE = 'the tools or the lists are others', 'a store stands set aside'
NO_LEAVINGS = 'nothing says what it left'
OTHER_ROW = 'another row of one window'
MOVED = 'a row the host answers otherwise'
# A unit's record replayed and its run did not do as it did: an exit no test gives.
DRIFT = 105
# What a whole gate says differently from a landing's, set aside where one checks and
# nowhere else.
WHOLE_SAYS = {
    'RON_VERIFY_ORACLE': 'the decoded dumps\' cache is checked against the dumps, which its key already reads',
    'RON_VERIFY_SETUP_OBSERVATIONS': 'the setup\'s cache is checked against a setup made again',
    'RON_VERIFY_EMU': 'the emulator\'s answers are checked against a run of it',
    'RON_VERIFY_PREFIX_REUSE': 'asked only where `RON_VERIFY_ORACLE` is not set, which stands for it',
    # gate-drain-1253: one unit of 881, a widening with checkpoints (`harness.rs`, `verified`).
    'RON_DISABLE_FAST_COMPARE_NOTES': 'asked where a walk notes the fields it compares, which a widening does only under `RON_VERIFY_ORACLE`',
    'RON_VERIFY_COMPARE_NOTES': 'the same: how those notes are kept, and whether both ways are',
    'RON_WALK_STRIDE': 'a landing\'s walk asks one state in so many and a whole gate\'s each of them',
    'RON_WALK_DENSE': 'the runs a landing walks at every state: a whole gate walks them all so, and names none',
}
# And what it reads differently, `(kind, role, a pattern of the path)`.
WHOLE_READS = {
    ('file', 'target', 'release/walks/*'): 'a row walked dense is another text: the walk\'s own check holds it (`walks.DRIFT`)',
}
# **What the emulator run again reads more than a hit on its cache does** (item 5787), by role: under
# `RON_VERIFY_EMU` each sweep starts `uv`, and Python under it, where its record has the cache's key and rows alone.
# For the check, of a unit that asks for that variable, and one way: a row its record holds and the run did not
# read is still another, and so is one more anywhere else, a script of `tools/emu` or a file of the install.
# Of the cache, a second asking after an answer the record names, and no more (`of_the_emulator`).
EMULATOR_RUN = {
    'env': ('*',), 'child': ('uv', 'python3', 'Python'), 'path': ('uv',), 'above': ('.', 'pyproject.toml'),
    'cache': ('emu-cache/*',),
    'home': ('.local', '.local/lib/**', '.local/share', '.local/share/lib/**', '.local/share/uv/**', '.config/uv/**', '.cache/uv/**', 'lib/**',
             'pyproject.toml', 'Library/Application Support/uv', 'Library/Caches/uv'),
    'host': ('opt/homebrew/bin', 'opt/homebrew/bin/uv', 'opt/homebrew/Cellar/**', 'private/etc/**', 'Users/lib/**', 'Library/Preferences/Logging/**'),
    'tree': ('.', '.venv/**', 'crates', 'crates/sim', 'python', 'pyproject.toml', 'tools', 'tools/pyproject.toml', 'tools/emu', 'tools/emu/.venv/**',
             'tools/emu/.python-version', 'tools/emu/.python-versions', 'tools/emu/__pycache__/**', 'tools/emu/pyproject.toml', 'tools/emu/uv.lock',
             'tools/emu/uv.toml'),
}
# The variable that names the recorder: another source says other values.
RECORDED_BY = 'DYLD_INSERT_LIBRARIES'
# What a unit whose record could never have been held to is not kept for.
OF_ANOTHER = (NOT_WHOLE, OTHER_RULES, SET_ASIDE, 'no green record', 'another binary', 'another system', 'another recorder')
SHOWN = 8
NAMES_IN = 2**20  # The largest file asked whether it names another.
WAIT_SAID = 10  # Seconds in wait of another gate's filing before a line says so.


class Asked(NamedTuple):
    """A unit as this gate would start it, `binary` being the row of its binary."""
    binary: tuple
    tests: tuple
    words: str
    env: dict
    whole: bool = True  # Whether a gate that leaves no test out has this unit too.
    of: str = BINARY  # The binary's list, by its name.

    def unit(self):
        return unit(self.tests, self.of)

    def name(self):
        """What a line calls it: the library's by its first test, another by its binary."""
        return self.tests[0] if self.of == BINARY else f'{self.of}, its {len(self.tests)} tests,'


class Kept(NamedTuple):
    tests: tuple
    rows: list
    ran: list
    said: dict = {}  # `WHOLE_SAYS` in the words of the gate that left it, where the rows hold a digest.


class Differs(NamedTuple):
    """A run of a unit against its record, what `moved` under the run and what follows from it left out of `gone` and `more`."""
    moved: set
    gone: set
    more: set
    verdicts: list  # The tests that came out otherwise,
    now: dict  # each by what it came to.
    emulated: int
    anew: list  # Of what moved, the rows the run read.
    loose: bool  # Whether a row was left out for what follows from one that moved: the record goes.


class Again(NamedTuple):
    """A unit run once more: its record's rows, or `why` there are none; `stopped`, the gate is."""
    rows: list = ()
    why: str = ''
    stopped: bool = False


def binary_row(binary, environ):
    path = os.path.realpath(binary)
    return ('binary', *reads.placed(path, reads.roots(environ)), reads.digest(path))


def rules(of=BINARY):
    """What heads the store of the binary `of`: one digest of the tools and of the two lists its units are judged by."""
    whole = hashlib.sha256()
    for path in (*TOOLS, reads.LISTS / f'{of}.tsv', reads.LISTS / 'always.tsv'):
        whole.update(hashlib.sha256(path.read_bytes() if path.is_file() else b'').digest())
    return whole.hexdigest()


def unit(tests, of=BINARY):
    return hashlib.sha256('\n'.join((*tests, *(() if of == BINARY else ('', of)))).encode()).hexdigest()[:24]


def given(env, limit_mib, binary=BINARY):
    """The variables' rows a process of `binary` has, where the runner's are `env`
    and its budget's ceiling `limit_mib`: `{name: value}`, the widths among them."""
    # The seats a test walks at once on are said to the library's processes alone (`supervise`'s `lend`).
    between = [name for name in reads.BETWEEN if binary == BINARY or name != 'RON_TEST_CPU']
    env = {**env, **dict.fromkeys(between, '1'), 'RON_TEST_MEMCAP_GIB': str(-(-limit_mib // 1024))}
    of = {name: env[name] for name in names_given(frozenset(env), reads.LISTS, binary)}
    of.update(ATTRITION_READS_TO='', **{RECORDED_BY: str(reads.recorder())})
    return {name: 'set' if name in reads.PER_RUN else reads.hashed(value) for name, value in of.items()}


@functools.lru_cache(maxsize=64)
def names_given(names, lists, binary=BINARY):
    return frozenset(reads.environment(binary, dict.fromkeys(names, ''), lists))


class Host:
    """What the host answers now to a record's row, each question asked once."""

    def __init__(self, environ):
        self.roots = {}
        for role, root in reads.roots(environ):
            self.roots.setdefault(role, []).append(root)
        self.answers = {}
        self.listings = {}  # `{digest: names}` of each directory it listed: what a record says of one is the digest alone.

    def places(self, role, name):
        return [root if name == '.' else f'{root}/{name}' for root in self.roots.get(role, ())]

    def now(self, row):
        """The row's value as it would be now; None where nothing can be asked."""
        if row not in self.answers:
            self.answers[row] = self.ask(row)
        return self.answers[row]

    def ask(self, row):
        kind, role, name, value = row
        if (kind, role, value) == ('child', 'child', '-'):
            return value  # Its program, its libraries and its reads are rows of their own.
        if kind == 'system':
            return reads.system_build() if name == 'build' else None
        if kind not in ('file', 'library', 'program', 'list', 'stat', 'absent'):
            return None
        front = ''
        if role in ('path', 'above'):
            place, _, value = value.rpartition(' ')
            places, front = [place], place + ' '
        else:
            places = self.places(role, name)
        said = {self.at(kind, value, place) for place in places if place.startswith('/')}
        return front + said.pop() if len(said) == 1 and None not in said else None

    def at(self, kind, value, path):
        """The answer of one place, in the words of the row's own value (`reads.valued`)."""
        shape = value.removesuffix('@').split(':')[0]
        try:
            if kind == 'absent' or shape == 'there':
                there = reads.by_name('there', path) if os.path.lexists(path) else 'absent'
                return there if shape in ('absent', 'there') else None
            if shape == 'link':
                return reads.leads(path) if os.path.islink(path) else 'no link'
            if shape == 'directory':
                return reads.by_name('directory', path) if os.path.isdir(path) else 'no directory'
            if shape == 'names':
                names = os.listdir(path)
                said = 'names:' + hashlib.sha256('\n'.join(sorted(names)).encode()).hexdigest()
                self.listings[said] = frozenset(names)
                return said
            stat = os.stat(path)
            if shape == 'laid':
                return reads.by_name(reads.laid(path, stat), path) if os.path.isfile(path) else 'gone'
            stamp = reads.held(kind, reads.stamp(stat))
            if shape == 'stamp':
                return reads.by_name(f'stamp:{stamp}', path) if kind == 'stat' else f'stamp:{stamp}'
            if shape == 'sha256':
                whole = os.path.isfile(path) and (kind == 'program' or stat.st_size <= reads.BIG)
                return reads.digest_once(path, stamp) if whole else f'stamp:{stamp}'
        except OSError:
            return 'gone'
        return None

    def ahead(self, rows):
        """Ask them, eight at a time."""
        rows = [row for row in rows if row not in self.answers]
        with ThreadPoolExecutor(max_workers=8) as pool:
            self.answers.update(zip(rows, pool.map(self.ask, rows)))


def told_apart(rows):
    """A record's rows as `(what it was, what it asked of the host, how it came out)`:
    the binary, its words, its variables; then every input; then the verdict's."""
    was, host, out = [], [], []
    for row in rows:
        (out if row[0] in ('width', 'verdict', 'unkept') else
         was if row[0] in ('env', 'environ', 'selection', 'binary', 'system') else host).append(row)
    return was, host, out


def not_as_it_was(was, asked, answers, whole):
    """Why what the process was is not what it would be now; None where it is. For
    the check of a `whole` gate `WHOLE_SAYS` is set aside."""
    if recorded(was).get(RECORDED_BY) != asked.env.get(RECORDED_BY):
        return 'another recorder'
    aside = set(WHOLE_SAYS) if whole else set()
    seen = set()
    for row in sorted(was, key=lambda row: ('binary', 'system', 'selection').index(row[0]) if row[0] in (
            'binary', 'system', 'selection') else 3):
        kind, _, name, value = row
        if kind == 'binary' and row != asked.binary or kind == 'system' and answers.now(row) != value:
            return f'another {kind}'
        if kind in ('binary', 'system'):
            continue
        if kind == 'selection':
            if name != asked.words:
                return 'other words of its own'
        elif kind == 'environ':
            there = {name for name, value in recorded(was).items() if value != 'unset'} & aside
            names = set(asked.env) - aside | there
            if value != 'names:' + hashlib.sha256('\n'.join(sorted(names)).encode()).hexdigest():
                return 'the names of the variables'
        else:
            seen.add(name)
            if name not in aside and asked.env.get(name, 'unset') != value:
                return name
    more = set(asked.env) - seen - aside - set(reads.WIDTHS)
    return min(more) if more else None


def recorded(was):
    return {name: value for kind, _, name, value in was if kind == 'env'}


def compared(rows, whole):
    """The rows two records of a unit are to share, in names no run changes: how it
    was wide, how it came out and what a `whole` gate says otherwise left out."""
    out = {}
    for row in rows:
        kind, role, name, value = row
        if kind in ('width', 'verdict', 'unkept') or whole and (
                kind == 'environ' or kind == 'env' and name in WHOLE_SAYS
                or any((kind, role) == of[:2] and reads.matcher(of[2]).match(name) for of in WHOLE_READS)):
            continue
        # A temporary name holds its process and its moment.
        out[(kind, role, re.sub(r'\d+', '#', name) if role == 'temp' else name, value)] = row
    return out


def verdicts(rows):
    return {name: value for kind, role, name, value in rows if (kind, role) == ('verdict', 'test')}


def of_the_emulator(key, answers):
    """Whether a row more is the emulator's own run's (`EMULATOR_RUN`). Its cache is what a sweep is
    judged on: there one is no more than a second asking after one of the `answers` its record names."""
    return (key[1] != 'cache' or key[0] in reads.ASKS and key[2] in answers) and any(reads.matcher(pattern).match(key[2]) for pattern in EMULATOR_RUN.get(key[1], ()))


def unexplained(one):
    """What a run read unlike its record and nothing that moved explains, for the end of a line that turns no exit; empty where none."""
    rows = ([f'read {" ".join(key)}, which its record does not hold' for key in sorted(one.more)]
            + [f'did not read {" ".join(key)}, which its record holds' for key in sorted(one.gone)])
    return ', '.join(rows[:SHOWN]) + (f' and {len(rows) - SHOWN} more' if len(rows) > SHOWN else '')


class Store:
    """The records of one binary under one head (`rules`): `records.jsonl.gz`, whose first
    line is the head and their rows, each once, and then a line a unit, its rows by number;
    `left.jsonl.gz`, headed by the binary, what each left in its run's directories; and
    `red`, the tests that came out red since, a line each with its moment, each of which has no record."""

    def __init__(self, directory=None, of=BINARY):
        self.home, self.name = STORE if directory is None else Path(directory), of
        self.directory = self.home if of == BINARY else self.home / of
        self.records, self.left = self.directory / 'records.jsonl.gz', self.directory / 'left.jsonl.gz'
        self.reds = self.directory / 'red'
        self.aside = self.home.with_name(f'{self.home.name}-drift')
        self.since = self.home / 'since'
        self.other_rules, self.stood_red, self.stood_unread = False, {}, []

    @contextlib.contextmanager
    def alone(self):
        """No other gate of this tree names a red or files here while this one does. The wait has
        no end, for two that write lose a red, and says itself after `WAIT_SAID` seconds."""
        self.directory.mkdir(parents=True, exist_ok=True)
        held = os.open(self.directory, os.O_RDONLY)
        # A line of its own whatever line another thread is in.
        said = threading.Timer(WAIT_SAID, lambda: print(
            f'\nKept: this gate waits for {self.directory}, where another names a red or files; a filing is seconds, '
            f'and a stopped process holds it for ever (`lsof {self.directory}`)\n', end='', flush=True))
        said.daemon = True
        try:
            try:
                fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                said.start()
                fcntl.flock(held, fcntl.LOCK_EX)
            finally:
                said.cancel()
            yield
        finally:
            os.close(held)

    def named_red(self):
        """`{line: test}` of those named red. A line begins with its moment, so two of one name are two, and one
        named again after a green took it out is none that stood before (item 5797)."""
        return {line: line.rpartition('\t')[2] for line in self.reds.read_text().split('\n') if line} if self.reds.exists() else {}

    def unread(self):
        """The files of reds nobody could read, which stand until a hand removes them."""
        return sorted(path.name for path in self.directory.glob('red.unread-*'))

    def readable(self):
        """`named_red` under the lock. Where nobody can read who is named there, any test may be: the file is put
        aside, no record stands, and a new one is begun."""
        try:
            return self.named_red()
        except (OSError, ValueError) as error:
            aside = self.reds.with_name(f'red.unread-{time.time_ns()}')
            self.records.unlink(missing_ok=True)  # First: a gate that ends between the two leaves no record of one named there.
            os.replace(self.reds, aside)
            print(f'Kept: nobody can read which tests came out red, so no record stands; put aside as {aside}: {error}', file=sys.stderr, flush=True)
            return self.named_red()

    def read(self, look=False):
        """`{unit: Kept}`; empty where none stands. One that cannot be read keeps nothing,
        and one under another head is none (`other_rules`). A `look` changes nothing of what stands."""
        out, self.other_rules = {}, False
        try:
            try:
                red = self.named_red()
            except (OSError, ValueError) as error:
                if look:
                    print(f'Kept: nobody can read which tests came out red in {self.reds}, so no record counts, and the next gate puts both away: {error}')
                    return {}
                with self.alone():
                    red = self.readable()
            self.stood_red, self.stood_unread, named = red, self.unread(), set(red.values())
            with gzip.open(self.records, 'rt') as stream:
                head = json.loads(stream.readline())
                if not isinstance(head, dict) or head['rules'] != rules(self.name):
                    self.other_rules = True
                    return {}
                rows = [tuple(row) for row in head['rows']]
                for text in stream:
                    one = json.loads(text)
                    if not named.isdisjoint(one['tests']):
                        continue
                    at, numbers = 0, []
                    for step in one['rows']:
                        at += step
                        numbers.append(rows[at])
                    out[one['unit']] = Kept(tuple(one['tests']), numbers, one['ran'], one['said'])
        except FileNotFoundError:
            return {}
        except (OSError, EOFError, ValueError, KeyError, IndexError, TypeError, zlib.error) as error:
            print(f'Kept: the store cannot be read, and is none: {error}', file=sys.stderr, flush=True)
            return {}
        return out

    def lines_left(self, units, binary):
        """`[(unit, its line)]` of `units` in what `binary`'s units left; none where the file
        is another's, and those before the fault where it cannot be read to its end."""
        out = []
        try:
            with gzip.open(self.left, 'rt') as stream:
                if json.loads(stream.readline()) != {'binary': list(binary)}:
                    return []
                out.extend((text[9:33], text) for text in stream if text[9:33] in units and text.endswith('\n'))
        except (OSError, EOFError, ValueError, zlib.error) as error:
            print(f'Kept: what the units left cannot be read to its end: {error}', file=sys.stderr, flush=True)
        return out

    def read_left(self, units, binary):
        """`{unit: {variable: {path: text}}}` of `units`, the one its line says or none."""
        return {name: json.loads(text)['left'] for name, text in self.lines_left(units, binary)}

    def drop(self, tests):
        """No record that holds one of `tests` stands from here on: said in a line each, at
        once, since the gate that saw a red may end in any way after it. A name is a line of its
        own whatever stands before it, and where none can be written no record is left at all."""
        try:
            with self.alone():
                self.readable()
                with self.reds.open('a') as sink:
                    sink.write(''.join(f'\n{time.time_ns()}.{os.getpid()}\t{name}\n' for name in tests))
        except OSError:
            self.records.unlink(missing_ok=True)
            raise

    def write(self, records, left, carried):
        """`records` in place of what stood, and beside `left` the lines of the units
        `carried` over. Both files are whole before either is in place. Another gate of this
        tree may have named a red since `read`: no unit that holds it is filed, and it stands. Where
        nobody can read what was named since, no unit is."""
        with self.alone():
            red = self.readable()
            if self.unread() != self.stood_unread:
                return set()
            named, since = set(red.values()), {name for line, name in red.items() if line not in self.stood_red}
            binary, = {row for one in records.values() for row in one.rows if row[0] == 'binary'}
            records = {name: one for name, one in records.items() if (named if name in carried else since).isdisjoint(one.tests)}
            green = {test for one in records.values() for test in one.tests}
            red = [line for line, name in red.items() if name not in green]
            numbers = {row: n for n, row in enumerate(sorted({row for one in records.values() for row in one.rows}))}
            half = {path: path.with_name(f'{path.name}.{os.getpid()}') for path in (self.left, self.records, *([self.reds] if red else []))}
            try:
                with gzip.open(half[self.records], 'wt', compresslevel=1) as stream:
                    stream.write(json.dumps(dict(rules=rules(self.name), rows=list(numbers))) + '\n')
                    for name, one in records.items():
                        at, steps = 0, []
                        for number in sorted(numbers[row] for row in one.rows):
                            steps.append(number - at)
                            at = number
                        stream.write(json.dumps(dict(unit=name, tests=one.tests, ran=one.ran, said=one.said, rows=steps)) + '\n')
                with gzip.open(half[self.left], 'wt', compresslevel=1) as stream:
                    stream.write(json.dumps(dict(binary=binary)) + '\n')
                    stream.writelines(text for _, text in (self.lines_left(carried & records.keys(), binary) if carried else ()))
                    for name in left.keys() & records.keys():
                        stream.write('{"unit":"' + name + '","left":' + json.dumps(left[name]) + '}\n')
                if red:
                    half[self.reds].write_text(''.join(f'{line}\n' for line in red))
                # The records after what each left: a unit stands once that does. The reds last, which no record holds.
                for path, whole in half.items():
                    os.replace(whole, path)
            finally:  # Where the disk filled, the halves that never came into place.
                for whole in half.values():
                    whole.unlink(missing_ok=True)
            if not red:
                self.reds.unlink(missing_ok=True)
        return records.keys()

    def set_aside(self, found):
        """Out of every gate's reach, with what was `found`, until a hand removes it."""
        self.home.mkdir(parents=True, exist_ok=True)
        (self.home / 'found').write_text('\n'.join(found) + '\n')
        os.replace(self.home, self.aside)
        return self.aside

    def stands_aside(self):
        """What was found in the store that stands set aside; None where none does."""
        if not self.aside.exists():
            return None
        found = self.aside / 'found'
        return found.read_text().splitlines() if found.is_file() else ['Kept red: what was found in it was not written down']

    def bytes(self):
        return sum(path.stat().st_size for path in (self.records, self.left) if path.is_file())


class Keeper:
    """One gate's. `ask` before the first unit of a binary runs, and of the binaries beside the
    library all at once; `take` what each came to, and `hold` and `file` when every binary is
    done. A verdict is kept at a `booking` gate alone. A unit's number is the library's own or,
    of a binary beside it, its name."""

    def __init__(self, *, store=None, whole=False, booking=False):
        self.store = store if store is not None else Store()
        self.stores = {BINARY: self.store}
        self.environ, self.whole, self.booking = {}, whole, booking
        self.asked, self.why, self.stood, self.kept = {}, {}, {}, {}
        self.fresh, self.cost, self.first, self.replayed = {}, {}, {}, []
        self.moved, self.since = {}, None  # The first row that kept each from replaying; when the first record was asked,
        self.listings = {}  # and the names of each directory then, by the digest that a record which replays has of them.
        self.left, self.red, self.drift = {}, set(), None
        self.again, self.abreast = {}, 4  # `{number: a unit's run once more}`, which the runner gives, and how many at once.
        self.laid, self.asking = {}, threading.Lock()  # The library's thread asks beside the lane's,
        self.naming = threading.Lock()  # and each process's names its reds.

    def checks(self):
        """Whether this gate's verifiers are on: it then keeps nothing."""
        return any(name.startswith('RON_VERIFY_') for name in self.environ)

    def store_of(self, of):
        return self.stores.setdefault(of, Store(self.store.home, of))

    def ask(self, asked, environ):
        """`{number: Asked}` of units about to start under `environ`; replays each one's record.
        The answer is those that are not to run (`kept`, with the other binaries'), and is
        empty at a gate that is no booking gate, under the verifiers, and with the keeping off."""
        self.asked.update(asked)
        with self.asking:
            self.environ = {**self.environ, **environ}
            self.since = self.since or time.time_ns()
        if self.drift is None:
            self.drift = self.store.stands_aside()
        for of in {one.of for one in asked.values()}:
            self.stood[of] = self.store_of(of).read() if self.drift is None else {}
        host = Host(environ)
        aside = self.whole or self.checks()
        why, waiting = {}, {}
        for number, of in asked.items():
            if not of.whole:
                why[number] = NOT_WHOLE
                continue
            one = self.stood[of.of].get(of.unit())
            if one is None or not self.is_whole(number, of, one):
                why[number] = (SET_ASIDE if self.drift is not None else
                               OTHER_RULES if self.store_of(of.of).other_rules else 'no green record')
                continue
            was, rows, _ = told_apart(one.rows)
            why[number] = not_as_it_was(was, of, host, aside)
            if why[number] is None:
                waiting[number] = [row for row in rows if not (aside and self.set_aside_read(row))]
        host.ahead({row for rows in waiting.values() for row in rows})
        with self.asking:
            self.listings.update(host.listings)
        for number, rows in waiting.items():
            moved = next((row for row in rows if host.now(row) != row[3]), None)
            if moved is not None:
                why[number] = MOVED
                self.moved[number] = moved[:3]
                self.first.setdefault(moved[:3], 0)
                self.first[moved[:3]] += 1
        replayed = [number for number, said in why.items() if said is None]
        if not aside:
            for of in {asked[number].of for number in replayed}:
                names = {number: asked[number].unit() for number in replayed if asked[number].of == of}
                left = self.store_of(of).read_left(set(names.values()), asked[next(iter(names))].binary)
                self.left.update(left)
                why.update({number: NO_LEAVINGS if name not in left else OTHER_ROW for number, name in names.items()
                            if name not in left or not self.lays(left[name].get(BY_NAME, {}))})
            replayed = [number for number in replayed if why[number] is None]
        self.why.update(why)
        self.replayed += replayed
        now = {number: self.stood[asked[number].of][asked[number].unit()] for number in replayed
               } if KEEPING and self.booking and not aside else {}
        self.kept.update(now)
        return now

    @staticmethod
    def is_whole(number, of, one):
        """Whether a record has a verdict of each of its unit's tests and of no other, and the measurements its
        process left: a row a test of the library's, and one of a binary beside it. One that is short is none (item 5797)."""
        return (verdicts(one.rows).keys() == set(of.tests)
                and sorted(row.get('name', '') for row in one.ran) == sorted(of.tests if of.of == BINARY else [number]))

    def lays(self, rows):
        """Whether a unit's rows by name are what the units kept before it left there, where they left one."""
        with self.asking:
            if any(self.laid.get(path, text) != text for path, text in rows.items()):
                return False
            self.laid.update(rows)
            return True

    @staticmethod
    def set_aside_read(row):
        return any(row[:2] == of[:2] and reads.matcher(of[2]).match(row[2]) for of in WHOLE_READS)

    def restore(self, numbers=None):
        """What the kept units `numbers` left in their run's own directories, in this run's: the
        paths, which are the run's own as if the units had made them. Two that left the row of one
        window left the same (`lays`), and it is laid once."""
        told = set()
        for name in [self.asked[number].unit() for number in (self.kept if numbers is None else numbers)]:
            for variable, files in self.left[name].items():
                for under, text in files.items():
                    path = Path(self.environ[variable]) / under
                    path = path if variable == BY_NAME else path.with_name(f'{name}-{path.name}')
                    path.parent.mkdir(parents=True, exist_ok=True)
                    try:
                        with path.open('xb') as sink:
                            sink.write(text.encode('latin-1'))
                    except FileExistsError:
                        if path.read_bytes() != text.encode('latin-1'):
                            raise ValueError(f'{path}: what a kept unit left is not what stands there') from None
                    told.add(reads.spelled(str(path)))
        return told

    def came_to(self, rows, code, of=BINARY):
        """A process of the binary `of` that ended, a row a test and its own exit: the tests of it that
        are not green have no record from here on, and none of it has where it ended badly after them."""
        self.drop({row['name'] for row in rows if not row['success']} or ({row['name'] for row in rows} if code else set()), of)

    def named(self, test, of=BINARY):
        """A test whose `FAILED` stands in its process's log, as it is seen: what else the process has to
        run, and whatever ends this gate before it is done, leaves no green record of it."""
        self.drop({test}, of)

    def drop(self, tests, of=BINARY):
        """Named in the store once by this gate, whoever of it says a test again."""
        with self.naming:
            new = {name for name in tests if (of, name) not in self.red}
            self.red |= {(of, name) for name in new}
        if new:
            self.store_of(of).drop(sorted(new))

    def is_red(self, tests, of):
        return any((of, name) in self.red for name in tests)

    def left_by(self, made):
        """`{variable: {path under it: text}}` of the files a process made there."""
        out = {}
        for variable in reads.PER_RUN:
            root = reads.spelled(self.environ[variable]) if self.environ.get(variable, '').startswith('/') else None
            for path in made if root else ():
                if path.startswith(root + '/') and os.path.isfile(path):
                    out.setdefault(variable, {})[path[len(root) + 1:]] = Path(path).read_bytes().decode('latin-1')
        return out

    def take(self, number, rows, made, ran):
        """A unit that ran: its record, the paths it made and its measurements."""
        self.fresh[number] = (rows, made)
        self.cost[number] = [dict(row) for row in ran]

    def void(self, of):
        """A binary that ended on an exit that is not its tests': no unit of it is held or filed."""
        self.fresh = {number: one for number, one in self.fresh.items() if self.asked[number].of != of}

    def file(self):
        """The green units' records in the store of each binary, in place of those before them."""
        if self.drift is not None:
            return f'Kept: no record is filed while {self.store.aside} stands'
        green = {}
        for number, (rows, _) in self.fresh.items():
            asked = self.asked[number]
            if asked.whole and not any(row[0] == 'unkept' for row in rows) and not self.is_red(asked.tests, asked.of):
                green.setdefault(asked.of, {})[number] = rows
        if not green:
            return 'Kept: no unit left a record to keep' + (', for the verifiers are on' if self.checks() else '')
        new, more = 0, 0
        for of, units in green.items():
            binary = {self.asked[number].binary for number in units}
            fresh = {self.asked[number].unit(): Kept(self.asked[number].tests, list(rows), self.cost[number],
                                                     {name: self.environ[name] for name in WHOLE_SAYS if name in self.environ})
                     for number, rows in units.items()}
            carried = {name: one for name, one in self.stood[of].items() if name not in fresh and binary & set(one.rows)
                       and not self.is_red(one.tests, of)}
            filed = self.store_of(of).write({**carried, **fresh}, {self.asked[number].unit(): self.left_by(self.fresh[number][1])
                                                                   for number in units}, set(carried))
            new, more = new + len(filed & fresh.keys()), more + len(filed & carried.keys())
        return (f'Kept: {new} units left a green record ({more} more of {"this binary" if len(green) == 1 else "their binaries"} stand); '
                f'{sum(store.bytes() for store in self.stores.values()) / 2**20:.0f} MiB in {self.store.home}')

    def seconds(self, numbers):
        return sum((row.get('user') or 0) + (row.get('system') or 0) for number in numbers for row in self.cost.get(number, ()))

    def would(self):
        """What this gate would have kept, or kept."""
        named = Counter(why for why in self.why.values() if why)
        first = [f"{' '.join(row)} ({many})" for row, many in sorted(self.first.items(), key=lambda of: -of[1])[:SHOWN]]
        return ((f'Kept: {len(self.kept)} of {len(self.asked)} units were not run' if self.kept else
                 f'Kept: {"would hold to their records" if self.whole or self.checks() else "would keep"} '
                 f'{len(self.replayed)} of {len(self.asked)} units, {self.seconds(self.replayed):.0f} of '
                 f'{self.seconds(self.asked):.0f} CPU-seconds; the keeping is {"off" if not KEEPING else "on" if self.booking else "on at a booking gate alone"}, and all ran')
                + (f"; not: {', '.join(f'{many} {why}' for why, many in named.most_common())}" if named else '')
                + (f"; the first such rows: {', '.join(first)}" if first else ''))

    def listed(self, path):
        """The tests that were not run, a line each: its binary and its name."""
        path.write_text(''.join(f'{self.asked[number].of}\t{test}\n' for number in self.kept for test in self.asked[number].tests))
        return path

    def follows(self, row, moved, anew, host):
        """Whether a row more follows from what `moved` under the run and was read `anew`: it is beneath a name that was not
        there when the record was made, or a file that was written since names it."""
        _, role, name, _ = row
        if any(key[0] == 'absent' and key[1] == role and name.startswith(key[2] + '/') for key in moved):
            return True
        word = re.compile(rb'(?<![\w.-])' + re.escape(os.fsencode(os.path.basename(name))) + rb'(?![\w-])')
        for key in anew:
            for place in host.places(*key[1:3]) if key[0] == 'file' else ():
                with contextlib.suppress(OSError):
                    if os.path.isfile(place) and os.path.getsize(place) <= NAMES_IN and word.search(Path(place).read_bytes()):
                        return True
        return False

    def is_of(self, row, moved, host):
        """Whether a row more is of what `moved` under the run: the same place, whatever the
        row says of it, or one in a directory whose listing did, laid there since the records were asked."""
        kind, role, name, _ = row
        if any((role, name) == key[1:3] for key in moved):
            return True
        for _, _, place, listed in (key for key in moved if key[0] == 'list' and key[1] == role):
            if place != '.' and not name.startswith(place + '/'):
                continue
            under = name if place == '.' else name[len(place) + 1:]
            for root in host.places(role, place):
                if self.laid_since(f'{root}/{under}') or self.new_in(listed, under.split('/')[0]):
                    return True
        return False

    def laid_since(self, path):
        """By its own time of change: a directory's is a neighbour's too (reader b's B6, pass 1258)."""
        try:
            return os.lstat(path).st_ctime_ns >= self.since
        except OSError:
            return False

    def new_in(self, listed, name):
        """Whether `name` was none of the `listed`, which are those that stood as the record was asked: whatever else of that place came or went
        since (reader a's A3, pass 1260). Of a listing nobody took then, no name is new."""
        return name not in self.listings.get(listed, {name})

    def held_to_nothing(self):
        """The line of a whole gate that names the binaries beside the library of which no unit ran against its record,
        and the library's units of which each did not: how many, and the first."""
        whys, ours, always = {}, [], reads.always()
        for number, why in self.why.items():
            why = why and why + (f': {" ".join(self.moved[number])}' if number in self.moved else '')
            if self.asked[number].of != BINARY:
                whys.setdefault(self.asked[number].of, []).append(why)
            elif why not in (None, 'no green record'):
                ours.append(f'{self.asked[number].name()} ({why})')
        # A marked half has no record ever, and its binary's other half says why; of one that has no other nobody is to read it.
        whys = {of: said for of, said in whys.items()
                if any(test not in always.get(of, {}) for asked in self.asked.values() if asked.of == of for test in asked.tests)}
        named = [f"{len(ours)} of the library's units, the first {ours[0]}"] if ours else []
        named += [f'{of} ({next((why for why in said if why != "no green record"), said[0])})' for of, said in sorted(whys.items()) if None not in said]
        return [f'Kept: held to nothing: {", ".join(named)}'] if self.whole and named else []

    def kept_since(self, held):
        """What was kept, not run, since the last whole gate: one leaves the names of its own, each with the digest of the binary its record
        is of, and a whole gate says how many of those stood on that binary among the units it `held`, and begins anew. A unit kept on two
        binaries is two."""
        if not self.whole:
            if self.kept:
                self.store.home.mkdir(parents=True, exist_ok=True)
                with self.store.since.open('a') as sink:
                    sink.writelines('\t'.join((asked.of, asked.unit(), asked.name(), asked.binary[3])) + '\n'
                                    for asked in map(self.asked.get, self.kept))
            return []
        try:
            kept = {tuple(line.split('\t')) for line in self.store.since.read_text().splitlines()}
        except FileNotFoundError:
            return []
        self.store.since.unlink()
        on = {(asked.of, asked.binary[3]) for asked in self.asked.values()}
        units = {(asked.of, asked.unit(), asked.binary[3]) for asked in map(self.asked.get, held)}
        left = {'not': [], 'kept on a binary no whole gate ran since:': [], 'kept on a binary nobody knows:': []}
        for one in kept:
            # A line of the tools before item 5800 ends with the name.
            of, unit, name, binary = one if len(one) == 4 else (None, None, one[-1], None)
            if (of, unit, binary) not in units:
                left['kept on a binary nobody knows:' if binary is None else 'not' if (of, binary) in on else
                     'kept on a binary no whole gate ran since:'].append(name)
        return [f'Kept: of {len(kept)} units kept since the last whole gate {len(kept) - sum(map(len, left.values()))} were held to their records'
                + ''.join(f'; {which} {", ".join(sorted(names)[:SHOWN])}' + (f' and {len(names) - SHOWN} more' if len(names) > SHOWN else '')
                          for which, names in left.items() if names)]

    def differs(self, one, fresh, aside, host, emulated=False):
        """How the run whose rows are `fresh` is not the record `one`."""
        old, new = compared(one.rows, aside), compared(fresh, aside)
        gone, more, own = old.keys() - new.keys(), new.keys() - old.keys(), set()
        if emulated and 'RON_VERIFY_EMU' in recorded(one.rows):
            answers = {name for _, role, name, _ in one.rows if role == 'cache'}
            own = {key for key in more if of_the_emulator(key, answers)}
        # What moved under the run is no miss, nor what the run then read of it; all else is held.
        moved = {key for key in gone if old[key][0] not in ('env', 'environ', 'selection') and host.now(old[key]) != key[3]}
        places = {key[1:3] for key in more}
        anew = sorted(key for key in moved if key[1:3] in places)
        # A temporary name that was not there is one Python draws by letters, or it moved.
        gone, more = ({key for key in of if key[:2] != ('absent', 'temp')} for of in (gone - moved, more - own))
        more = {key for key in more if not self.is_of(new[key], moved, host)}
        after = {key for key in more if self.follows(new[key], moved, anew, host)}
        before, now = verdicts(one.rows), verdicts(fresh)
        # A row its record holds and a run over other words did not ask after is no input it misses.
        return Differs(moved, set() if anew else gone, more - after,
                       sorted(test for test in before.keys() | now.keys() if before.get(test) != now.get(test)), now, len(own), anew,
                       bool(after or anew and gone))

    def otherwise(self, number):
        """The variables unit `number` asks for that this gate said otherwise than its record's."""
        asked = self.asked[number]
        return sorted(name for name, value in recorded(self.stood[asked.of][asked.unit()].rows).items()
                      if name in WHOLE_SAYS and asked.env.get(name, 'unset') != value)

    def told_by_a_run(self, numbers):
        """`{number: Again}`, each unit run once more as its record's gate said `WHOLE_SAYS`."""
        def run(number):
            asked = self.asked[number]
            one = self.stood[asked.of][asked.unit()]
            says = {name: one.said.get(name) for name in WHOLE_SAYS}
            other = [name for name in self.otherwise(number)
                     if recorded(one.rows)[name] != ('unset' if says[name] is None else reads.hashed(says[name]))]
            if other or number not in self.again:
                return Again(why=f'its record does not say {", ".join(other)}' if other else 'nobody gave its run')
            try:
                return self.again[number](says)
            except (OSError, ValueError, RuntimeError) as error:
                return Again(why=f'it could not be made, {type(error).__name__}: {error}')
        with ThreadPoolExecutor(max_workers=self.abreast) as pool:
            return dict(zip(numbers, pool.map(run, numbers)))

    def hold(self):
        """`(exit, lines)` of the standing check."""
        if self.drift is not None:
            said = [f'Kept: no unit was held to a record, for {self.store.aside} stands, and no verdict is kept until a hand '
                    'that has mended what was found removes it:', *self.drift]
            return (DRIFT if self.whole else 0), said
        ran = [number for number in self.replayed if number in self.fresh]
        aside = self.whole or self.checks()
        host = Host(self.environ)
        held, part, wrong, forgiven, followed, verifying = Counter(), [], [], [], [], 0
        found, records = {}, {number: self.stood[self.asked[number].of][self.asked[number].unit()] for number in ran}
        for number in ran:
            one = found[number] = self.differs(records[number], self.fresh[number][0], aside, host, aside and bool(self.environ.get('RON_VERIFY_EMU')))
            if one.gone or one.more or one.verdicts or one.loose:
                self.drop(self.asked[number].tests, self.asked[number].of)
        red = [number for number, one in found.items() if one.verdicts and not one.anew and all(one.now.get(test) == 'FAILED' for test in one.verdicts)
               and self.whole and self.otherwise(number)]
        again = self.told_by_a_run(red)
        if any(one.stopped for one in again.values()):
            # Each of them, whatever their number: no later gate has a record to ask it of.
            return 0, ['Kept: the check was stopped under a run made once more, and holds nothing; the records of these went with it, and no later '
                       'gate says of one that its red was kept: run their tests by hand with the verifiers unset',
                       *(f'Kept: not held: {self.asked[number].name()}: ' + '; '.join(filter(None, (
                           ', '.join(f'{test} {one.now.get(test, "not said")} where its record says {verdicts(records[number].rows).get(test, "nothing")}'
                                     for test in one.verdicts), unexplained(one))))
                         for number, one in found.items() if one.gone or one.more or one.verdicts)]
        for number, one in found.items():
            asked = self.asked[number]
            name, verifying = asked.name(), verifying + one.emulated
            if one.moved:
                part.append(f'{name} ({" ".join(min(one.moved)[:3])})')
            else:
                held[asked.of] += 1
            by, which = '' if asked.of == BINARY else f'{name}: ', ''
            before = verdicts(records[number].rows)
            beside = unexplained(one) and f'; beside it, and no more told apart: {unexplained(one)}'
            if one.verdicts and one.anew:
                followed += [f'Kept: {by}{test}: {one.now.get(test, "not said")} where its record says {before.get(test, "nothing")}, and {" ".join(one.anew[0][:3])}, '
                             'which it read, moved under the run: not told apart, and its record goes' for test in one.verdicts[:SHOWN]]
                followed[-1] += beside
                continue
            if number in again:
                on, two = ', '.join(self.otherwise(number)), None if again[number].why else self.differs(records[number], again[number].rows, aside, host)
                them = 'them' if ',' in on else 'it'
                if two and not (two.gone or two.more or two.verdicts):
                    forgiven.append(f'Kept: {by}{", ".join(one.verdicts[:SHOWN])}: FAILED where its record says ok, and green run once more with {on} as its '
                                    f"record's gate said {them}: the whole gate's own red, and no miss of the record; that goes, and no store is set aside")
                    continue
                nothing = again[number].why if two is None else two.verdicts and two.anew and (
                    ', '.join(f'{test}: {two.now.get(test, "not said")}' for test in two.verdicts[:SHOWN])
                    + f', and {" ".join(two.anew[0][:3])}, which it read, had moved by then')
                if nothing:
                    # Only a run that ended as its tests do, with what it read as it was, says that the keeper kept a red (DECISIONS 231 §2).
                    followed.append(f'Kept: {by}{", ".join(one.verdicts[:SHOWN])}: FAILED where its record says ok, and the run once more with {on} as its '
                                    f"record's gate said {them} tells nothing: {nothing}: not told apart, and its record goes{beside}")
                    continue
                which = f", and {'FAILED' if two.verdicts else 'ok by other reads'} run once more with {on} as its record's gate said {them}"
            wrong += [f'{by}{test}: its record says {before.get(test, "nothing")} and it is {one.now.get(test, "not said")}{which}' for test in one.verdicts]
            wrong += [f'{name}: read {" ".join(key)}, which its record does not hold' for key in sorted(one.more)]
            wrong += [f'{name}: did not read {" ".join(key)}, which its record holds' for key in sorted(one.gone)]
        # Of the binaries that came to their verdict: one that was stopped held none for that.
        # A whole binary's one record may have a row that moved, and says nothing of a miss; for
        # hundreds of the library's to have is one.
        stand = Counter(self.asked[number].of for number, why in self.why.items() if why not in OF_ANOTHER
                        and (self.asked[number].of == BINARY or why not in (MOVED, None))
                        and self.asked[number].of in {self.asked[ran].of for ran in self.fresh})
        touched = held + Counter(self.asked[number].of for number, one in found.items() if one.moved)
        said = [f'Kept: {held.total()} units held to their records' + (', what a whole gate says otherwise set aside' if aside else '')
                + (f'; {len(wrong)} do not agree' if wrong else f'; {len(forgiven)} red by what this gate says otherwise' if forgiven else
                   ', and none is another' if (held or part) and not followed else '')
                + (f'; {len(part)} in part, for the host moved under them: {", ".join(part[:SHOWN])}' if part else '')
                + (f"; {verifying} rows more are the emulator's own run" if verifying else ''), *forgiven, *followed, *self.held_to_nothing(), *self.kept_since(ran)]
        red = [f'Kept red: {line}' for line in wrong[:SHOWN * 2]]
        if len(wrong) > SHOWN * 2:
            red.append(f'Kept red: and {len(wrong) - SHOWN * 2} more')
        red += [f'Kept red: records of {"this binary" if of == BINARY else of} stand for {many} units and none was held to one'
                for of, many in stand.items() if self.whole and not wrong and not touched[of]]
        said += red
        if not red or not self.whole:
            return 0, said
        said.append(f'Kept red ({DRIFT}): a record misses an input, so none is read again and every whole gate is red until '
                    f'a hand that has mended it removes {self.store.set_aside(red)}')
        return DRIFT, said


def main():
    home = Store()
    for store in (home, *(Store(of=path.name) for path in sorted(home.home.glob('*-*')) if path.is_dir())):
        print(f'{store.name}: {len(store.read(look=True))} units, {store.bytes() / 2**20:.0f} MiB in {store.directory}'
              f'{f", of which none counts: {OTHER_RULES}" if store.other_rules else ""}')
        for name in store.unread():
            print(f'{store.directory / name} stands, which nobody could read: the tests it names came out red, and it is a hand\'s to remove')
    print(f'The keeping is {"on" if KEEPING else "off"}')
    store = home
    if (found := store.stands_aside()) is not None:
        print('\n'.join([f'{store.aside} stands: nothing is kept and a whole gate is red until a hand removes it', *found]))
    return 0


if __name__ == '__main__':
    sys.exit(main())
