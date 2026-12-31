#!/usr/bin/env python3
"""A verdict kept by the process, while its last green record replays (item 5782, DECISIONS 227 §3).

    python3 tools/kept.py            # what stands in this tree's store

**A unit** is one process of rondata's library: its tests by name, in their order. A test
added to a group is another unit, and has no record. **Its record** (`tools/reads.py`) is
what that process was, was given and read. `target/reads/kept` holds the last green one of
each unit of one binary, and what the process left in its run's own directories, which the
run's other readers want: another binary's records can replay nowhere, so its first green
unit empties the store. A record that says `unkept` for any reason is never put there.

**A record is replayed against the host, row by row, and never held to another record**
(`Host.now`). A row that cannot be asked of the host is a unit not kept. A place with two
roots (`temp`) is asked at both, and both are to answer as the row does.

**The keeping is off** (`KEEPING`): every unit runs in every gate, and a gate prints what
it would have kept. The word is this file's alone: no flag and no variable sets it.

**The standing check** (`Keeper.hold`): each unit whose record replayed and that was run is
held to it, its verdict test by test and its rows by the row. A row in one and not in the
other, where the key said that nothing had changed, is an input nobody records. At a whole
gate that is red (`DRIFT`) and every record is set aside, and so is a check that held none where
records of this binary stand. A gate that is not whole says it and is not red: there it runs
only while the keeping is off. A row the host itself has changed since is no such input, and its
unit is counted as not compared.

**A whole gate says other variables than the gate that left the record**, which is a
landing's: its own is `unkept` by each verifier, so the one that stands is left standing
where the check held it. What it says otherwise is `WHOLE_SAYS`, a reason each, set aside
for the check alone and never for keeping. Its reads are else to be the same, one for one:
no verifier was seen to read a file its test does not (59 units, both ways).
"""
import functools
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import sys
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
from typing import NamedTuple

import reads

ROOT = Path(__file__).resolve().parents[1]
STORE = ROOT / 'target/reads/kept'
BINARY = 'lib-rondata'
# **Whether a verdict is kept.** A pass's to turn on (DECISIONS 227 §3), and this line's alone.
KEEPING = False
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
# The variable that names the recorder: another source says other values.
RECORDED_BY = 'DYLD_INSERT_LIBRARIES'
# What a unit whose record could never have been held to is not kept for.
OF_ANOTHER = ('no green record', 'another binary', 'another system', 'another recorder')
SHOWN = 8


class Asked(NamedTuple):
    """A unit as this gate would start it, `binary` being the row of its binary."""
    binary: tuple
    tests: tuple
    words: str
    env: dict


class Kept(NamedTuple):
    tests: tuple
    rows: list
    ran: list


def binary_row(binary, environ):
    path = os.path.realpath(binary)
    return ('binary', *reads.placed(path, reads.roots(environ)), reads.digest(path))


def unit(tests):
    return hashlib.sha256('\n'.join(tests).encode()).hexdigest()[:24]


def given(env, limit_mib):
    """The variables' rows a process of the library has, where the runner's are `env`
    and its budget's ceiling `limit_mib`: `{name: value}`, the widths among them."""
    env = {**env, **dict.fromkeys(reads.BETWEEN, '1'), 'RON_TEST_MEMCAP_GIB': str(-(-limit_mib // 1024))}
    of = {name: env[name] for name in names_given(frozenset(env), reads.LISTS)}
    of.update(ATTRITION_READS_TO='', **{RECORDED_BY: str(reads.recorder())})
    return {name: 'set' if name in reads.PER_RUN else reads.hashed(value) for name, value in of.items()}


@functools.lru_cache(maxsize=64)
def names_given(names, lists):
    return frozenset(reads.environment(BINARY, dict.fromkeys(names, ''), lists))


class Host:
    """What the host answers now to a record's row, each question asked once."""

    def __init__(self, environ):
        self.roots = {}
        for role, root in reads.roots(environ):
            self.roots.setdefault(role, []).append(root)
        self.answers = {}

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
                return 'names:' + hashlib.sha256('\n'.join(sorted(os.listdir(path))).encode()).hexdigest()
            stat = os.stat(path)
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


def looked_along_path(rows):
    return any(row[1] == 'path' for row in rows)


def not_as_it_was(was, host, asked, answers, whole):
    """Why what the process was is not what it would be now; None where it is. For
    the check of a `whole` gate `WHOLE_SAYS` is set aside, and `PATH` in a unit that
    looked for no program along it: that says who launched the gate."""
    if recorded(was).get(RECORDED_BY) != asked.env.get(RECORDED_BY):
        return 'another recorder'
    aside = set(WHOLE_SAYS) if whole else set()
    if whole and not looked_along_path(host):
        aside.add('PATH')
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


def compared(rows, whole, path_aside):
    """The rows two records of a unit are to share, in names no run changes: how it
    was wide, how it came out and what a `whole` gate says otherwise left out."""
    out = {}
    for row in rows:
        kind, role, name, value = row
        if kind in ('width', 'verdict', 'unkept') or whole and (
                kind == 'environ' or kind == 'env' and (name in WHOLE_SAYS or name == 'PATH' and path_aside)
                or any((kind, role) == of[:2] and reads.matcher(of[2]).match(name) for of in WHOLE_READS)):
            continue
        # A temporary name holds its process and its moment.
        out[(kind, role, re.sub(r'\d+', '#', name) if role == 'temp' else name, value)] = row
    return out


def verdicts(rows):
    return {name: value for kind, role, name, value in rows if (kind, role) == ('verdict', 'test')}


class Store:
    """The records of one binary: `records.jsonl.gz`, whose first line is their rows,
    each once, and then a line a unit, its rows by number; and `left.jsonl.gz`,
    what each left in its run's directories."""

    def __init__(self, directory=None):
        self.directory = STORE if directory is None else Path(directory)
        self.records, self.left = self.directory / 'records.jsonl.gz', self.directory / 'left.jsonl.gz'

    def read(self):
        """`{unit: Kept}`; empty where none stands. One that cannot be read keeps nothing."""
        out = {}
        try:
            with gzip.open(self.records, 'rt') as stream:
                rows = [tuple(row) for row in json.loads(stream.readline())]
                for text in stream:
                    one = json.loads(text)
                    at, numbers = 0, []
                    for step in one['rows']:
                        at += step
                        numbers.append(rows[at])
                    out[one['unit']] = Kept(tuple(one['tests']), numbers, one['ran'])
        except FileNotFoundError:
            return {}
        except (OSError, EOFError, ValueError, KeyError, IndexError, TypeError) as error:
            print(f'Kept: the store cannot be read, and is none: {error}', file=sys.stderr, flush=True)
            return {}
        return out

    def read_left(self, units):
        """`{unit: {variable: {path: text}}}` of `units`."""
        out = {}
        with gzip.open(self.left, 'rt') as stream:
            for text in stream:
                if text[9:33] in units:
                    one = json.loads(text)
                    out[one['unit']] = one['left']
        return out

    def write(self, records, left, carried):
        """`records` in place of what stood, and beside `left` the lines of the units
        `carried` over. Both files are whole before either is in place."""
        self.directory.mkdir(parents=True, exist_ok=True)
        numbers = {row: n for n, row in enumerate(sorted({row for one in records.values() for row in one.rows}))}
        half = {path: path.with_name(f'{path.name}.{os.getpid()}') for path in (self.records, self.left)}
        with gzip.open(half[self.records], 'wt', compresslevel=1) as stream:
            stream.write(json.dumps(list(numbers)) + '\n')
            for name, one in records.items():
                at, steps = 0, []
                for number in sorted(numbers[row] for row in one.rows):
                    steps.append(number - at)
                    at = number
                stream.write(json.dumps(dict(unit=name, tests=one.tests, ran=one.ran, rows=steps)) + '\n')
        with gzip.open(half[self.left], 'wt', compresslevel=1) as stream:
            if carried:
                with gzip.open(self.left, 'rt') as old:
                    stream.writelines(text for text in old if text[9:33] in carried)
            for name, of in left.items():
                stream.write('{"unit":"' + name + '","left":' + json.dumps(of) + '}\n')
        # The records last: a unit stands once what it left does.
        for path in (self.left, self.records):
            os.replace(half[path], path)

    def set_aside(self):
        """Out of the next gate's reach, and in the place of what was set aside before."""
        aside = self.directory.with_name(f'{self.directory.name}-drift')
        if aside.exists():
            shutil.rmtree(aside)
        os.replace(self.directory, aside)
        return aside

    def bytes(self):
        return sum(path.stat().st_size for path in (self.records, self.left) if path.is_file())


class Keeper:
    """One gate's. `ask` before its first unit runs, `take` what each came to, `hold`
    when they are done."""

    def __init__(self, *, store=None, whole=False):
        self.store = store if store is not None else Store()
        self.environ, self.whole = {}, whole
        self.asked, self.why, self.stood, self.kept = {}, {}, {}, {}
        self.fresh, self.cost, self.first, self.replayed = {}, {}, {}, []

    def checks(self):
        """Whether this gate's verifiers are on: it then keeps nothing."""
        return any(name.startswith('RON_VERIFY_') for name in self.environ)

    def ask(self, asked, environ):
        """`{number: Asked}` of every unit about to start under `environ`; replays each one's record.
        `kept` is then those that are not to run, and is empty while the keeping is off."""
        self.asked, self.environ = asked, environ
        self.stood = self.store.read()
        host = Host(self.environ)
        aside = self.whole or self.checks()
        waiting = {}
        for number, of in asked.items():
            one = self.stood.get(unit(of.tests))
            if one is None:
                self.why[number] = 'no green record'
                continue
            was, rows, _ = told_apart(one.rows)
            self.why[number] = not_as_it_was(was, rows, of, host, aside)
            if self.why[number] is None:
                waiting[number] = [row for row in rows if not (aside and self.set_aside_read(row))]
        host.ahead({row for rows in waiting.values() for row in rows})
        for number, rows in waiting.items():
            moved = next((row for row in rows if host.now(row) != row[3]), None)
            if moved is not None:
                self.why[number] = 'a row the host answers otherwise'
                self.first.setdefault(moved[:3], 0)
                self.first[moved[:3]] += 1
        self.replayed = [number for number, why in self.why.items() if why is None]
        if KEEPING and not aside:
            self.kept = {number: self.stood[unit(asked[number].tests)] for number in self.replayed}
        return self.kept

    @staticmethod
    def set_aside_read(row):
        return any(row[:2] == of[:2] and reads.matcher(of[2]).match(row[2]) for of in WHOLE_READS)

    def restore(self):
        """What the kept units left in their run's own directories, in this run's."""
        if not self.kept:
            return
        for of in self.store.read_left({unit(self.asked[number].tests) for number in self.kept}).values():
            for variable, files in of.items():
                for name, text in files.items():
                    path = Path(self.environ[variable]) / name
                    path.parent.mkdir(parents=True, exist_ok=True)
                    with path.open('ab') as sink:  # A pid's file, and a pid comes again.
                        sink.write(text.encode('latin-1'))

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

    def file(self):
        """The green units' records in the store, in place of those before them."""
        green = {number: rows for number, (rows, _) in self.fresh.items()
                 if not any(row[0] == 'unkept' for row in rows)}
        if not green:
            return 'Kept: no unit left a record to keep' + (', for the verifiers are on' if self.checks() else '')
        binary = {row for rows in green.values() for row in rows if row[0] == 'binary'}
        new = {unit(self.asked[number].tests): Kept(self.asked[number].tests, list(rows), self.cost[number])
               for number, rows in green.items()}
        carried = {name: one for name, one in self.stood.items() if name not in new and binary & set(one.rows)}
        self.store.write({**carried, **new}, {unit(self.asked[number].tests): self.left_by(self.fresh[number][1])
                                              for number in green}, set(carried))
        return (f'Kept: {len(new)} units left a green record ({len(carried)} more of this binary stand); '
                f'{self.store.bytes() / 2**20:.0f} MiB in {self.store.directory}')

    def seconds(self, numbers):
        return sum((row.get('user') or 0) + (row.get('system') or 0) for number in numbers for row in self.cost.get(number, ()))

    def would(self):
        """What this gate would have kept, or kept."""
        named = Counter(why for why in self.why.values() if why)
        first = [f"{' '.join(row)} ({many})" for row, many in sorted(self.first.items(), key=lambda of: -of[1])[:SHOWN]]
        return ((f'Kept: {len(self.kept)} of {len(self.asked)} units were not run' if self.kept else
                 f'Kept: {"would hold to their records" if self.whole or self.checks() else "would keep"} '
                 f'{len(self.replayed)} of {len(self.asked)} units, {self.seconds(self.replayed):.0f} of '
                 f'{self.seconds(self.asked):.0f} CPU-seconds; the keeping is {"on" if KEEPING else "off"}, and all ran')
                + (f"; not: {', '.join(f'{many} {why}' for why, many in named.most_common())}" if named else '')
                + (f"; the first such rows: {', '.join(first)}" if first else ''))

    def hold(self):
        """`(exit, lines)` of the standing check."""
        ran = [number for number in self.replayed if number in self.fresh]
        aside = self.whole or self.checks()
        again = Host(self.environ)
        held, moved, wrong = 0, [], []
        for number in ran:
            one, fresh = self.stood[unit(self.asked[number].tests)], self.fresh[number][0]
            path_aside = not looked_along_path(one.rows)
            old, new = compared(one.rows, aside, path_aside), compared(fresh, aside, path_aside)
            gone, more = old.keys() - new.keys(), new.keys() - old.keys()
            before, now = verdicts(one.rows), verdicts(fresh)
            name = self.asked[number].tests[0]
            if any(old[key][0] not in ('env', 'environ', 'selection') and again.now(old[key]) != key[3] for key in gone):
                moved.append(name)
                continue
            held += 1
            other = sorted(test for test in before.keys() | now.keys() if before.get(test) != now.get(test))
            wrong += [f'{test}: its record says {before.get(test, "nothing")} and it is {now.get(test, "not said")}' for test in other]
            wrong += [f'{name}: read {" ".join(key)}, which its record does not hold' for key in sorted(more)]
            wrong += [f'{name}: did not read {" ".join(key)}, which its record holds' for key in sorted(gone)]
        stand = [number for number, why in self.why.items() if why not in OF_ANOTHER]
        said = [f'Kept: {held} units held to their records' + (', what a whole gate says otherwise set aside' if aside else '')
                + (f'; {len(moved)} not compared, for the host moved under them: {", ".join(moved[:SHOWN])}' if moved else '')
                + (f'; {len(wrong)} do not agree' if wrong else ', and none is another' if held else '')]
        said += [f'Kept red: {line}' for line in wrong[:SHOWN * 2]]
        if len(wrong) > SHOWN * 2:
            said.append(f'Kept red: and {len(wrong) - SHOWN * 2} more')
        if self.whole and not wrong and stand and not held:
            said.append(f'Kept red: records of this binary stand for {len(stand)} units and none was held to one')
        if len(said) == 1 or not self.whole:
            return 0, said
        said.append(f'Kept red ({DRIFT}): a record misses an input, so none is read again: they are {self.store.set_aside()}')
        return DRIFT, said


def main():
    store = Store()
    print(f'{len(store.read())} units, {store.bytes() / 2**20:.0f} MiB in {store.directory}; the keeping is {"on" if KEEPING else "off"}')
    return 0


if __name__ == '__main__':
    sys.exit(main())
