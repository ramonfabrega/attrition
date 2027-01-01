#!/usr/bin/env python3
"""Run all Cargo release test targets, isolating each rondata library test.

Every selected nonignored test runs exactly once, including unknown tests.
Only the gate's explicit exact-name exclusions are applied.

**The group unit** (item 4216, DECISIONS 132 §11). The pool's unit was one
process a test, so the code's own caches never shared: 131 map-generation
tests each read 1,203 preambles again (1,591 CPU-seconds of a whole gate
where one process takes 112), and every test of a kept game stood the game
up from frame 0. A group (`GROUPS`, written by `tools/suite_groups.py` from
a gate's own fixture audit) is the tests of one game, or of one corpus
sweep, and its selected members run in ONE process: `--exact a b c` on
libtest's own threads, each named after its test, so the fixture audit and
the ground guard read the names they always did. A test's verdict is still
its own line. A group whose process ends early reports every test it did
not reach as **not run** and red, never as green; a group that exits zero
without one verdict a listed test is an infrastructure failure. A test no
group names, a group with one selected member and a test wider than one
slot run alone, exactly as before. `RON_SUITE_GROUPS=off` runs every test
alone.

**A game's group shares one kept walk** (`SHARE_WALKS`, stage 2): the runner
says `RON_SHARE_WALKS=on` to a group's process, and a widening there resumes
the state the last one left when it stands before its first block
(`rondata::diff::harness::prefix`). A lone test is told nothing.

**A group's memory is its own** (`group_memory`). A process that runs 28
tests holds what each left in the code's caches, and the 145 groups of the
first whole run peaked at a median 1.7 times, and up to 3.7 times, their
largest member alone; a ceiling of 1.5 times a member's row stopped
`game:run346` at 789 MiB and turned 28 tests red. So a group reserves 1.5
times the peak a grouped run measured for it (the groups file's
`memory_mib`, written by `tools/suite_groups.py --peaks`), or the unknown
test's 8 GiB when no run has; and its ceiling is always the unknown test's
32 GiB, because a stale number then costs admission and never a verdict.
**A group's marked tests are a process of their own** (`MARKED`, item 5782): those of
`docs/audit/reads/always.tsv` run whatever is kept, and a verdict is kept by the process.
A test that printed `ok` in a process that was then stopped stays red: a
stopped process prints no clock, and a row with no clock is not green.
A booking gate does not run a unit whose record replays (`tools/kept.py`, whose keeping is on); every other gate runs every unit. Test logs, discovery manifests and measurements survive
failures. Resource admission is shared with other cooperating worktrees.
"""
import argparse
import functools
import hashlib
from collections import Counter
from concurrent.futures import ThreadPoolExecutor, wait, FIRST_COMPLETED
import json
import math
import os
from pathlib import Path
import queue
import re
import shutil
import signal
import statistics
import subprocess
import sys
import threading
import time
from typing import NamedTuple

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
import gate_profile
import kept
import reads
import scoped_shadow
import walks
from resource_budget import DEFAULT, LEND_TO, LENT_NONE, MEMORY_MIB, QUANTUM_MIB, admission_off, room, owners
from test_runtime import (DEFAULT_LIBRARY_SLOTS, QUIET_LIBRARY_SLOTS, child_environment,
                          LENT_LIBRARY_SLOTS, WINDOW_TESTS, allocator_policy, execution_timeout)

PROFILE = ROOT / 'docs/audit/2026-10-16-isolated-profile.json'
ONE = re.compile(r'^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; \d+ filtered out;', re.M)
RAN = re.compile(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; \d+ ignored; \d+ measured; (\d+) filtered out')
# The same of a binary beside the library, its counts and its seconds.
RESULT_OF = re.compile(r'^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; \d+ filtered out; finished in ([\d.]+)s')
VERDICT = re.compile(r'^test result: (?:ok|FAILED)\. \d+ passed; \d+ failed;', re.M)
GROUPS = ROOT / 'docs/audit/2026-11-13-suite-groups.json'
TEST_LINE = re.compile(r'^test (\S+) \.\.\. (ok|FAILED)$')
GROUP_RESULT = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; 0 measured; \d+ filtered out;')
GROUP_FLOOR_SECONDS = 1800
SECONDS = 'library-seconds.json'
# The share of that file's tests a run must have timed to write it anew (`keep_seconds`).
WHOLE_LIBRARY = 0.9
# Whether a group's tests share one kept walk (`harness::prefix`, stage 2 of
# item 4216): what the runner says to a group's process as
# `RON_SHARE_WALKS`. `RON_SUITE_SHARE_WALKS=on|off` overrides it for a run.
# On since the whole library ran green with it under
# `RON_VERIFY_PREFIX_REUSE` (every widening compared with a fresh walk) and
# the fixture audit stayed equal test for test; the whole booking gate's
# `RON_VERIFY_ORACLE` is its standing check.
SHARE_WALKS = 'on'
GROUP_SECONDS_FACTOR = 4
# **A test that reads what the run's other tests leave** (item 5780), started when
# none of them is left: `coverage`'s compared pin off the rows its windows' own
# widenings write under `RON_WINDOW_ROWS`, a directory each run makes new. It is
# in no group, and walks for itself what has no row.
LAST = WINDOW_TESTS[1:]
# **The two windows of `coverage`'s list that no widening replays** (DECISIONS 227),
# which that reader walks in every run. Each was an open word's window and is kept for
# the compared pin alone since the word closed, so no test of its module replays it: the
# second East Indies pair's last blocks (item 1441), and the Great Sahara's group
# record and attack order at Toughest (item 1528).
NO_WIDENING = ('east_indies_closing_window', 'great_sahara_toughest_15378_window')
WINDOWS_SAID = re.compile(r"Windows: \d+ of \d+ read off their widenings' rows, (\d+) walked in \d+ s, \d+ at once(?:: (.*))?")
# What ends the key of a group's marked tests (`always.tsv`), which run in a process
# of their own (item 5782, DECISIONS 227 §3): a verdict is kept by the process, and
# theirs never is.
MARKED = ':always'
# The client's binary, what it runs on once the library's pool has closed, and the seconds of that
# pool it may wait for: what the eight save it of its 96.5 on four (item 5789). A longer pool hides those.
CLIENT, CLIENT_ALONE, CLIENT_WAITS = 'bin-client', DEFAULT_LIBRARY_SLOTS, 40
# The exit of a run whose every widening ran and that walked another window, or
# read a row of one of the two.
NO_ROW = 104


def windows_red(said):
    """What is wrong with the reader's line in a run that left no widening out;
    None where the windows it walked are `NO_WIDENING`. It names the first eight."""
    found = WINDOWS_SAID.fullmatch(said)
    if found is None:
        return f"Windows red: the reader's line is not one that says what it walked: {said}"
    named = [name for name in (found[2] or '').split(', ') if name not in ('', '…')]
    more = [name for name in named if name not in NO_WIDENING]
    unnamed = int(found[1]) - len(named)
    if more or unnamed:
        return (f"Windows red: every widening ran, and these had no row and were walked: {', '.join(more)}"
                f"{' and ' if more and unnamed else ''}{f'{unnamed} more' if unnamed else ''}; the widening of each is "
                'red, gone, ignored or holds no pins')
    if rows := [name for name in NO_WIDENING if name not in named]:
        return f"Windows red: {', '.join(rows)} has a widening's row now, and `isolated_tests.NO_WIDENING` says it has none"
    return None


def lane_s_own(names):
    """The red tests no lane's gate forgives (`release_gate.COMMANDERS_LINES`)."""
    from release_gate import COMMANDERS_LINES
    return [name for name in names if name.rsplit('::', 1)[-1] not in COMMANDERS_LINES]


def load_groups(path=None, environ=None):
    """`{key: [test, ...]}` from the groups file; empty when the file is
    absent or `RON_SUITE_GROUPS=off`. A test two groups name is refused:
    it would run twice."""
    environ = os.environ if environ is None else environ
    mode = environ.get('RON_SUITE_GROUPS', 'on')
    if mode not in ('on', 'off'):
        raise ValueError('RON_SUITE_GROUPS must be on or off')
    path = GROUPS if path is None else Path(path)
    if mode == 'off' or not path.is_file():
        return {}
    groups = json.loads(path.read_text())['groups']
    seen = {}
    for key, tests in groups.items():
        for name in tests:
            if name in seen:
                raise ValueError(f'{name} is in two groups: {seen[name]} and {key}')
            seen[name] = key
    return groups


def share_walks(environ=None):
    """`on` or `off`: `RON_SUITE_SHARE_WALKS`, else `SHARE_WALKS`."""
    mode = (os.environ if environ is None else environ).get('RON_SUITE_SHARE_WALKS', SHARE_WALKS)
    if mode not in ('on', 'off'):
        raise ValueError('RON_SUITE_SHARE_WALKS must be on or off')
    return mode


def load_group_memory(path=None):
    """`{key: MiB}`: each group's measured peak, from the groups file's
    `memory_mib`; empty when the file or the key is absent."""
    path = GROUPS if path is None else Path(path)
    if not path.is_file():
        return {}
    return {key: int(mib) for key, mib in json.loads(path.read_text()).get('memory_mib', {}).items()}


def load_alone_memory(path=None):
    """`{test: MiB}`: the measured peak of each test that runs alone and has no
    profile row, from the groups file's `alone_mib`."""
    path = GROUPS if path is None else Path(path)
    if not path.is_file():
        return {}
    return {name: int(mib) for name, mib in json.loads(path.read_text()).get('alone_mib', {}).items()}


def group_memory(key, peaks):
    """`(reservation, limit)` in MiB for a group's process: 1.5 times its
    measured peak in whole quanta, or the unknown test's reservation when
    no grouped run has measured it; the ceiling is the unknown test's
    either way. Never a member's own row: a group holds what every test of
    it left in the process's caches. Its marked tests' process has its peak."""
    peak = peaks.get(key.removesuffix(MARKED))
    if peak is None:
        return UNKNOWN_MIB, UNKNOWN_LIMIT_MIB
    return (min(MEMORY_MIB, max(QUANTUM_MIB, math.ceil(peak * 1.5 / QUANTUM_MIB) * QUANTUM_MIB)),
            UNKNOWN_LIMIT_MIB)


def group_units(names, groups, profile, slots, marked=()):
    """The pool's units over the selected `names`, in their order:
    `(key, [(index, name), ...])`. A group's selected members are one unit
    when two or more are selected; a test no group names, a lone member and
    a test wider than one slot are each a unit of one, `key` None. Its `marked`
    members are another group beside it, keyed with `MARKED`."""
    owner = {name: key + MARKED * (name in marked) for key, tests in groups.items() for name in tests if name not in LAST}
    members = {}
    for index, name in enumerate(names):
        key = owner.get(name)
        if key is not None and width(name, profile, slots) == 1:
            members.setdefault(key, []).append((index, name))
    units, placed = [], set()
    for index, name in enumerate(names):
        key = owner.get(name)
        if key in members and len(members[key]) > 1 and (index, name) in members[key]:
            if key not in placed:
                placed.add(key)
                units.append((key, members[key]))
        else:
            units.append((None, [(index, name)]))
    return units


def weights(names, profile, timings=None):
    """Seconds a test is expected to take, for the pool's longest-first
    order: its profile row's `elapsed`, else the timings file's seconds
    (the profile is of 2026-10-16 and knows 876 tests). Omit unmeasured names."""
    if timings is None:
        try:
            from release_gate import TIMINGS
            from suite_timings import timed
            timings = timed(TIMINGS.read_text())
        except (ImportError, OSError):
            timings = {}
    return {name: seconds for name in names
            if (seconds := profile.get(name, {}).get('elapsed', timings.get(name))) is not None}


def whole_gate_seconds(directory):
    """What each test took in the last green run that left none out: `{name: seconds}`.
    It stands in the budget's directory beside the ledger and in no tree, so a gate
    refreshes it and changes no file. A host with none orders by `weights` alone."""
    try:
        seconds = json.loads((Path(directory) / SECONDS).read_text())['seconds']
    except (OSError, ValueError, KeyError, TypeError):
        return {}
    good = isinstance(seconds, dict) and all(type(took) in (int, float) for took in seconds.values())
    return seconds if good else {}


def keep_seconds(directory, rows, output):
    """Each row's seconds in that file, less what its process waited for admission: a
    group's wait stands in the row of its first test, as `resource_timing` does.

    **A run of fewer than `WHOLE_LIBRARY` of the tests the file names leaves it as it stands**, and
    says so. A run knows what it was told to skip and not what its list never held: on
    2026-12-31 a rig that ran the real binary over 140 names of its own left a file of 140 for 3,895,
    and every pool until the next whole gate was ordered by the profile. The names are counted and
    not compared, so a module renamed whole is no smaller library."""
    path = Path(directory) / SECONDS
    seconds = {row['name']: round(max(0.0, row['elapsed'] - ((row.get('resource_timing') or {}).get('wait_seconds') or 0)), 2)
               for row in rows if row.get('elapsed') is not None}
    if len(seconds) < WHOLE_LIBRARY * (standing := len(whole_gate_seconds(directory))):
        print(f'library seconds not kept: this run timed {len(seconds)} tests and {path} holds {standing}, so it was not of the whole '
              'library; that file stands as it was (if the library has shrunk so far, remove it)', file=sys.stderr, flush=True)
        return
    doc = dict(report=str(output), at=round(time.time(), 1), seconds=seconds)
    # Whole or not at all: two gates may end at once, and a third be reading.
    scratch = path.with_name(f'{SECONDS}.{os.getpid()}')
    try:
        scratch.write_text(json.dumps(doc) + '\n')
        scratch.replace(path)
    except OSError as error:
        print(f'library seconds not kept: {error}', file=sys.stderr, flush=True)


def group_timeout(tests, weight):
    """Seconds a group's process may run: the budget's default, or
    `GROUP_SECONDS_FACTOR` times its members' expected seconds when that
    is longer, and never under a member's own allowance."""
    own = [t for t in (execution_timeout(name) for name in tests) if t is not None]
    expected = GROUP_SECONDS_FACTOR * sum(weight.get(name, 0) for name in tests)
    if not own and expected <= GROUP_FLOOR_SECONDS:
        return None
    return math.ceil(max([GROUP_FLOOR_SECONDS, expected] + own))


class Verdicts:
    """A group's log, read as it grows: each `test <name> ... ok|FAILED`
    line with the moment it was first seen, the binary's `test result:`
    line, and `/usr/bin/time -l`'s clock and peak. Lines are read in
    bounded pieces, so a failing test's megabytes cost no memory. `red` is
    told each test's name as its `FAILED` is seen (item 5797)."""

    def __init__(self, log, clock=time.monotonic, red=None):
        self.log, self.clock, self.offset, self.tail, self.red = log, clock, 0, '', red
        self.seen, self.result, self.cpu, self.rss, self.instructions = {}, None, None, None, None

    def poll(self):
        try:
            with self.log.open(errors='replace') as stream:
                stream.seek(self.offset)
                while part := stream.readline(65536):
                    self.offset = stream.tell()
                    line = self.tail + part
                    if not line.endswith('\n'):
                        # An unfinished line: keep only what a verdict can be.
                        self.tail = line if len(line) < 4096 else ''
                        continue
                    self.tail = ''
                    self.line(line.rstrip('\n'))
        except FileNotFoundError:
            pass

    def line(self, line):
        if self.red and ' ... FAILED' in line and (found := reads.TOLD.match(line)):
            self.red(found[1])
        if found := TEST_LINE.match(line):
            self.seen.setdefault(found[1], (found[2], self.clock()))
        elif found := GROUP_RESULT.match(line):
            self.result = (found[1], int(found[2]), int(found[3]), int(found[4]))
        elif found := re.search(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys', line):
            self.cpu = (float(found[2]), float(found[3]))
        elif found := re.search(r'(\d+)\s+maximum resident set size', line):
            self.rss = int(found[1])
        elif found := re.search(r'(\d+)\s+instructions retired', line):
            self.instructions = int(found[1])


def group_rows(key, tests, verdicts, *, exit_code, began, stamp_held, common):
    """One row a test of a group, from what its process printed. A test is
    green on its own `... ok` line, or when the process exited zero and
    libtest's own result line counts every listed test passed (a line
    another writer broke is then no red). A test with neither was **not
    run** and is red, with the exit the process ended on — 125 when that
    was zero, since a group that exits clean a verdict short is not a
    pass. The group's CPU is shared out by each test's wall."""
    whole = exit_code == 0 and verdicts.result == ('ok', len(tests), 0, 0)
    measured = verdicts.cpu is not None and verdicts.rss is not None and stamp_held
    spans, last = {}, began
    for name, (_, at) in sorted(verdicts.seen.items(), key=lambda item: item[1][1]):
        spans[name] = max(0.0, at - last)
        last = at
    total = sum(spans.values())
    rows = []
    for position, name in enumerate(tests):
        verdict = 'ok' if whole else verdicts.seen.get(name, (None,))[0]
        share = (spans.get(name, 0.0) / total) if total else (1 / len(tests))
        passed = verdict == 'ok' and measured
        if passed:
            code = 0
        elif verdict == 'FAILED':
            code = 101
        else:
            code = exit_code if exit_code not in (0, 101) else 125
        rows.append(dict(common, name=name, success=passed, exit=code,
                         elapsed=spans.get(name), not_run=verdict is None,
                         user=verdicts.cpu[0] * share if verdicts.cpu else None,
                         system=verdicts.cpu[1] * share if verdicts.cpu else None,
                         rss_bytes=verdicts.rss, group=key, group_size=len(tests),
                         group_exit=exit_code, group_instructions=verdicts.instructions,
                         resource_timing=common.get('resource_timing') if position == 0 else None))
    return rows


def discover(binary, ignored=False):
    result = subprocess.run([str(binary), '--list', '--format=terse'] +
                            (['--ignored'] if ignored else []), check=True, capture_output=True, text=True)
    lines = result.stdout.splitlines()
    if any(not line.endswith(': test') for line in lines):
        raise ValueError('unexpected libtest discovery output')
    names = [line[:-6] for line in lines]
    if len(set(names)) != len(names):
        raise ValueError('duplicate discovered test')
    return names


def binary_stamp(binary):
    stat = Path(binary).stat()
    return (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns)


UNKNOWN_MIB = 8192
UNKNOWN_LIMIT_MIB = 32768


def reservation(name, profile, peaks=None):
    row = profile.get(name)
    # A test the profile does not know reserves 8 GiB and runs under a 32 GiB
    # ceiling — the old lane memcap, not the whole host: every test a tranche
    # adds is unknown until the profile is refreshed (DECISIONS 75). One that a
    # gate has measured alone (`load_alone_memory`) books that peak as a group
    # does its own, under the same ceiling: 489 such tests booked 8 GiB each on
    # 2026-12-30 and none passed 939 MiB (item 5779).
    if row is None and name in (peaks or {}):
        return group_memory(name, peaks)[0]
    return UNKNOWN_MIB if row is None else min(MEMORY_MIB, max(QUANTUM_MIB,
        math.ceil(row['rss_bytes'] / (QUANTUM_MIB * 2**20)) * QUANTUM_MIB))


def width(name, profile, slots):
    """The CPU slots a test reserves: its profile row's `cpu`, default one,
    never more than the pool (item 4072, Loop 4042). A test whose row says
    `cpu: k` runs k-wide inside its one process — the coverage pin's walk —
    and is told so by `RON_TEST_CPU`; the pool counts it as k of its slots,
    so the width is reserved rather than taken from tests the pool thinks
    are alone."""
    row = profile.get(name) or {}
    return max(1, min(slots, int(row.get('cpu', 1))))


def pool_tag(output):
    """The library pool's name in its leases' records: this process, this report."""
    return f'{os.getpid()}:{output}'[-300:]


def wrapper(directory, memory, cpu=1, limit=None, timeout=None, lend=0, pool=None, seats=0):
    return [sys.executable, str(ROOT / 'tools/resource_budget.py'), '--directory', str(directory),
            '--cpu', str(cpu), '--memory-mib', str(memory)] + (
            ['--lend', str(lend), '--pool-seats', str(seats)] if lend else []) + (
            ['--pool', pool] if pool else []) + (
            ['--limit-mib', str(limit)] if limit is not None else []) + (
            ['--timeout', str(timeout)] if timeout is not None else []) + ['--']


def read_result(log):
    """Bound memory even when a failing whole-record assertion prints huge rows."""
    passed = 0
    clock = rss = None
    with log.open() as stream:
        while part := stream.readline(65536):
            passed += len(ONE.findall(part))
            found = re.search(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys', part)
            if found:
                clock = (float(found[2]), float(found[3]))
            found = re.search(r'(\d+)\s+maximum resident set size', part)
            if found:
                rss = int(found[1])
    return passed, clock, rss


def stopped_at(log):
    """`(rss, limit)` in MiB when the resource budget stopped the test, else
    `(None, None)` — the budget's own stderr line, read back (Loop 3167)."""
    with log.open() as stream:
        for part in iter(lambda: stream.readline(65536), ''):
            found = re.search(r'resource budget: RSS (\d+) MiB / limit (\d+) MiB', part)
            if found:
                return int(found[1]), int(found[2])
    return None, None


def resource_timing(log):
    with log.open() as stream:
        for part in iter(lambda: stream.readline(65536), ''):
            if part.startswith('resource budget timing: '):
                return json.loads(part.removeprefix('resource budget timing: '))
    return None


def monitored_command(command, sink, env, cancelled, *, cwd=None, poll=None):
    """The command's exit. `poll` is asked five times a second while it runs, and once it has ended."""
    with subprocess.Popen(command, stdout=sink, stderr=subprocess.STDOUT, env=env, cwd=cwd) as child:
        while child.poll() is None:
            if cancelled():
                child.terminate()  # Supervisor terminates and reaps its process group.
            try:
                child.wait(timeout=0.2)
            except subprocess.TimeoutExpired:
                pass
            if poll:
                poll()
        if poll:
            poll()
        return child.returncode


def reads_of(output, number):
    """Where the recorder writes what one process of the pool reads."""
    directory = output / 'reads'
    directory.mkdir(exist_ok=True)
    return directory / f'{number:04d}.rows'


def lent_back(code, log):
    """Whether a process asked for a lent seat alone and was given none: nothing ran,
    and its log goes, since the unit is run again under the same number."""
    if code != LENT_NONE or (resource_timing(log) or {}).get('admitted') is not False:
        return False
    log.unlink()
    return True


def lone_environment(name, cpu):
    """What the runner says to a test's own process."""
    env = child_environment(test_name=name)
    env['RON_TEST_CPU'] = str(max(1, cpu))
    return env


def lone_limit(memory, known):
    return min(MEMORY_MIB, math.ceil(memory * 1.5 / QUANTUM_MIB) * QUANTUM_MIB) if known else UNKNOWN_LIMIT_MIB


def group_environment(key, tests):
    """What the runner says to a group's process."""
    bounded = next((name for name in tests if child_environment(test_name=name).get('MallocLargeCache') == '0'
                    and child_environment(test_name='').get('MallocLargeCache') != '0'), tests[0])
    env = child_environment(test_name=bounded)
    env['RON_TEST_CPU'] = '1'
    env['RON_SUITE_GROUP'] = key
    env['RON_SUITE_GROUP_TESTS'] = str(len(tests))
    env['RON_SHARE_WALKS'] = share_walks()
    return env


def turned_back(env, says, directory):
    """`env` for a process run once more (`kept.Keeper.told_by_a_run`): the variables of `says` as its record's gate
    said them, None for one it did not, and directories of its own for what it leaves the run's readers."""
    out = {name: value for name, value in {**env, **says}.items() if value is not None}
    for name in reads.PER_RUN:
        if out.get(name, '').startswith('/'):
            out[name] = str(directory / name)
            (directory / name).mkdir(parents=True, exist_ok=True)
    return out


def held_again(name, executable, raw, tests, env, code, said, stopped):
    """What a process run once more came to (`kept.Again`), its reads judged as a run's are and filed by nobody."""
    if stopped or code not in (0, reads.TESTS_FAILED):
        return kept.Again(why=f'it ended on {code}', stopped=stopped)
    apart = {raw.name: (code, said)}
    code, lines = reads.judged(name, executable, raw, raw.with_suffix('.tsv.gz'), tests, env, code, processes=1, said_by=said, apart=apart)
    return kept.Again(rows=list(apart[raw.name][0])) if code in (0, reads.TESTS_FAILED) else kept.Again(why='; '.join(lines[:2]))


def run_one(binary, name, number, output, directory, memory, cancelled, known=True, cpu=1, lend=0, seats=0, turned=None, red=None):
    """One test in its own process, whose variables `turned` turns where it is run once more. `lend` offers it lent seats beside its `cpu`, `seats`
    being what the pool holds, and what it was given is the row's; None where it had no seat by right and got none. `red` is `Verdicts`'."""
    log = output / 'tests' / f'{number:04d}.log'
    start = time.monotonic()
    stamp = binary_stamp(binary)
    env = (turned or dict)(lone_environment(name, cpu))
    limit = lone_limit(memory, known)
    if cpu + lend > DEFAULT_LIBRARY_SLOTS:
        # Extra simultaneous walkers share the original RSS ceiling. Reserve
        # all of it so a neighboring job cannot book their extra headroom.
        memory = limit
    command = wrapper(directory, memory, cpu=cpu, limit=limit, timeout=execution_timeout(name), lend=lend,
                      pool=pool_tag(output), seats=seats) + [
        '/usr/bin/time', '-l', *reads.recorded([binary, '--exact', name, '--test-threads=1'],
                                               reads_of(output, number), 'lib-rondata', env)]
    prior = env.get('RON_GATE_SHADOW_FROM') if name == scoped_shadow.AGES and turned is None else None
    if prior:
        # Forecasting has its own lease and timeout. Its exit cannot pass,
        # fail, or consume the execution allowance of the real test.
        try:
            with (output / 'ages-forecast.log').open('x') as sink:
                monitored_command(wrapper(directory, 256, timeout=180) + [
                    sys.executable, str(ROOT / 'tools/scoped_shadow.py'), 'forecast',
                    prior, str(output), str(binary), '--', *command], sink, env, cancelled)
        except OSError as error:
            print(f'ages forecast unavailable: {error}', file=sys.stderr)
    with log.open('x') as sink:
        code = monitored_command(command, sink, env, cancelled, **({'poll': Verdicts(log, red=red).poll} if red else {}))
    if not cpu and lent_back(code, log):
        return None
    if prior:
        try:
            scoped_shadow.check_stability(Path(prior), output, binary, env)
        except (OSError, ValueError, KeyError) as error:
            print(f'ages stability check unavailable: {error}', file=sys.stderr)
    passed, clock, rss = read_result(log)
    stopped, seen_limit = stopped_at(log)
    success = (code == 0 and passed == 1 and clock is not None and rss is not None
               and binary_stamp(binary) == stamp)
    timing = resource_timing(log)
    given = (timing or {}).get('lent', 0)
    return dict(name=name, success=success, exit=code, elapsed=time.monotonic()-start,
                user=clock[0] if clock else None, system=clock[1] if clock else None,
                rss_bytes=rss, reservation_mib=memory, stopped_mib=stopped, limit_mib=seen_limit or limit,
                log=str(log), allocator=allocator_policy(env), resource_timing=timing, cpu_slots=cpu + given, lent=given)


def run_group(binary, key, tests, number, output, directory, memory, cancelled, limit=UNKNOWN_LIMIT_MIB, timeout=None, cpu=1, seats=0,
              turned=None, red=None):
    """A group's selected tests in one process, `--test-threads=1`: libtest
    runs each on a thread named after it, one after another. Returns one
    row a test (`group_rows`). `memory` and `limit` are `group_memory`'s. With no
    `cpu` by right it asks for a lent seat, and None says it got none. `red` is `Verdicts`'."""
    log = output / 'tests' / f'{number:04d}.log'
    start = time.monotonic()
    stamp = binary_stamp(binary)
    env = (turned or dict)(group_environment(key, tests))
    verdicts = Verdicts(log, red=red)
    with log.open('x') as sink:
        command = wrapper(directory, memory, cpu=cpu, limit=limit, timeout=timeout, pool=pool_tag(output),
                          **({} if cpu else {'lend': 1, 'seats': seats})) + [
            '/usr/bin/time', '-l', *reads.recorded([binary, '--exact', *tests, '--test-threads=1'],
                                                   reads_of(output, number), 'lib-rondata', env)]
        with subprocess.Popen(command, stdout=sink, stderr=subprocess.STDOUT, env=env) as child:
            while child.poll() is None:
                if cancelled():
                    child.terminate()  # Supervisor terminates and reaps its process group.
                try:
                    child.wait(timeout=0.2)
                except subprocess.TimeoutExpired:
                    pass
                verdicts.poll()
    verdicts.poll()
    if not cpu and lent_back(child.returncode, log):
        return None
    stopped, seen_limit = stopped_at(log)
    common = dict(reservation_mib=memory, stopped_mib=stopped, limit_mib=seen_limit or limit, log=str(log),
                  allocator=allocator_policy(env), resource_timing=resource_timing(log), cpu_slots=1, lent=1 - cpu,
                  share_walks=env['RON_SHARE_WALKS'], timeout_seconds=timeout)
    return group_rows(key, tests, verdicts, exit_code=child.returncode, began=start,
                      stamp_held=binary_stamp(binary) == stamp, common=common)


def head_running(log):
    """Whether a test's log shows libtest's banner: the budget admitted it
    and its binary is running."""
    try:
        with log.open() as stream:
            return 'running ' in stream.read(65536)
    except FileNotFoundError:
        return False


class Held:
    """The seats the pool holds, by right and lent, over its run."""

    def __init__(self, clock=time.monotonic):
        self.clock, self.at = clock, clock()
        self.own = self.lent = 0
        self.seconds = {}

    def take(self, own=0, lent=0):
        now = self.clock()
        key = self.own + self.lent
        self.seconds[key] = self.seconds.get(key, 0.0) + now - self.at
        self.at, self.own, self.lent = now, self.own + own, self.lent + lent


class Past:
    """Whose the seats were while the host held more than twelve (item 5787): the gate's own
    leases are those of its `pools`, by tag, and every other is named by what it runs and
    the tree it runs in."""

    def __init__(self, pools, clock=time.monotonic):
        self.pools, self.clock, self.at = pools, clock, clock()
        self.total = self.own = 0.0
        self.others, self.now = {}, []

    def look(self, directory):
        """The seats held now; the seconds since the last look go to what that one saw."""
        now = self.clock()
        if len(self.now) > LEND_TO:
            self.total += now - self.at
            self.own += (now - self.at) * (sum(who is None for who in self.now) > LEND_TO)
            for who in {who for who in self.now if who is not None}:
                self.others[who] = self.others.get(who, 0.0) + now - self.at
        self.at, self.now = now, [None if (owner or {}).get('pool') in self.pools else self.named(owner or {})
                                  for owner in owners(directory)]
        return len(self.now)

    @staticmethod
    def named(owner):
        words = owner.get('command', '').split()
        script = next((word for word in words if word.endswith(('.py', '.sh'))), words[0] if words else 'a lease that says nothing')
        return f"{Path(script).name} in {Path(owner.get('cwd') or '?').name}"

    def said(self):
        out = f'{self.total:.0f} s past twelve'
        if not self.total:
            return out
        first = sorted(self.others.items(), key=lambda of: -of[1])
        return (f'{out}, {self.own:.0f} of them on its own seats alone'
                + ('; the others there: ' + ', '.join(f'{who} {t:.0f} s' for who, t in first[:4]) if first else ''))


def pool_left(units, slots):
    """The seconds a pool of `slots` seats still takes at the least, each of `units` `(seats, seconds)`: all it
    has to run over its seats, or its longest unit, which no other seat shortens (item 5795)."""
    return max([sum(seats * seconds for seats, seconds in units) / slots, *(seconds for _, seconds in units)])


class Beside:
    """The seats of the lane beside the library, which runs one binary at a time: held for
    the pool's lending from before the first of `widths` starts until the last lease has
    closed, the widest of those left (item 5783). Between two binaries it holds no lease,
    and a seat lent then runs on under the next one.

    `isolated` says of its pool, before the lane starts and where something of the library is kept,
    what it has `left`: its seconds, its tests and how many of those a whole gate has timed. `short`
    is one the client may wait for (item 5789). `closed` is set once its last lease has."""

    def __init__(self, widths=(), tag=None):
        self.widths, self.tag, self.done = list(widths), tag, 0
        self.left, self.closed = None, threading.Event()

    @property
    def short(self):
        return self.left is not None and self.left[0] <= CLIENT_WAITS

    def stays(self, kept):
        """Why the client was not put last beside a library of which something is kept, for the
        `Release lanes:` line; `kept`, its own record replays. Nothing where there was no library to wait for."""
        if self.left is None or self.short and not kept:
            return ''
        seconds, tests, timed = self.left
        return '; the client not put last: ' + ('its own record is kept' if kept else (
            f"the library's pool had {seconds:.1f} s left and it waits for {CLIENT_WAITS} at the most "
            f"({timed} of the pool's {tests} tests timed by a whole gate)"))

    def last(self, at):
        """The binary at `at` goes behind the others, and holds nothing until it is `given` its seats."""
        self.widths = self.widths[:at] + self.widths[at + 1:] + [0]

    def given(self, seats):
        self.widths = self.widths[:-1] + [seats]

    def past(self, number):
        """The lease of the binary at `number` has closed."""
        self.done = number + 1

    def end(self):
        self.done = len(self.widths)

    def claim(self):
        return self.tag, max(self.widths[self.done:], default=0)


def pool_line(summary):
    """The pool's one line of the gate's log (item 5779)."""
    pool, elapsed = summary['pool'], summary['elapsed']
    total = sum(pool['seconds_at'].values())
    mean = sum(int(seats) * seconds for seats, seconds in pool['seconds_at'].items()) / total if total else 0.0
    at = {int(seats): seconds for seats, seconds in pool['host_seconds_at'].items()}
    host = f"; the host held {max(at)} at the most, {pool['past_said']}" if at else ''
    wide = ''.join(f"; {row['name'].rsplit('::', 1)[-1]} ran {row['seats']} wide" for row in pool['wide'])
    return (f"Library pool: {summary['cpu'] / elapsed if elapsed else 0.0:.2f} cores busy on the mean over {elapsed:.0f} s, "
            f"{mean:.2f} seats held, {max(map(int, pool['seconds_at']), default=0)} at the most; {pool['slots']} by right, "
            + (f"up to {pool['lend']} lent: {pool['lent_processes']} processes lent a seat, {pool['refused']} asked and "
               f"were given none" if pool['lend'] else 'none lent') + host + wide)


def isolated(binary, output, directory, slots=DEFAULT_LIBRARY_SLOTS, skips=(), stop=None, started=None, groups=None, peaks=None,
             lend=0, beside=None, every_widening=False, keeper=None):
    """`stop` and `started` are the release step's lanes (Loop 4042): a
    signal here stops the lane beside the library too, and `started` is set
    once the head of the queue — the widest, longest test — is running, so
    the lane beside it is admitted after the library's head, never before.

    `slots` seats are the pool's by right. `lend` more are asked of the host while
    it leaves them idle (`resource_budget.LEND_TO`, item 5779): a lent seat takes the
    first one-seat unit waiting and never the head's turn, so the units by right
    start as they would without it, and it is asked for again at each unit, so the
    pool falls back to `slots` when another job comes. The test that books the whole
    pool and could run wider is offered them once, at its start. `beside` is the
    lane that waits on `started` (`Beside`): its seats count as held until it has ended,
    and it is told whether this pool is `short` and when it has `closed`.

    `every_widening` says the gate leaves no widening out, so a window walked for want
    of a row is red but for `NO_WIDENING` (`windows_red`).

    `keeper` (`tools/kept.py`) replays each unit's last green record before the first
    unit starts, and is given what each came to; those it keeps are not run."""
    output.mkdir(parents=True, exist_ok=False)
    (output / 'tests').mkdir()
    stamp = binary_stamp(binary)
    all_tests, ignored = discover(binary), discover(binary, True)
    never_run = set(ignored)
    if not all_tests or not set(ignored) <= set(all_tests):
        raise ValueError('invalid or empty test manifest')
    excluded = set(skips)
    skipped = [n for n in all_tests if n in excluded]
    ignored = [n for n in ignored if n not in excluded]
    names = [n for n in all_tests if n not in set(ignored) and n not in excluded]
    if not names and not skipped:
        raise ValueError('no nonignored tests discovered')
    profile_doc = json.loads(PROFILE.read_text())
    profile = profile_doc['tests']
    if peaks is None:
        peaks = load_group_memory() if groups is None else {}
    alone = load_alone_memory()
    groups = load_groups() if groups is None else groups
    weight = weights(names, profile)
    marked = reads.always().get('lib-rondata', {})
    units = group_units(names, groups, profile, slots, marked)
    # A pool-wide job behind one narrow group strands every other slot
    # until the group finishes. Clear exclusive jobs before packing the pool.
    # Give unmeasured tests a typical slot in the queue: one new 52 s test
    # dispatched at weight zero left seven workers idle at the finish.
    def unit_width(unit):
        key, members = unit
        return 1 if key is not None else width(members[0][1], profile, slots)

    def widest(unit):
        """What the profile says a test could run, whatever the pool is."""
        return 1 if unit[0] is not None else int((profile.get(unit[1][0][1]) or {}).get('cpu', 1))

    def booked(unit):
        return group_memory(unit[0], peaks)[0] if unit[0] is not None else reservation(unit[1][0][1], profile, alone)

    # The order alone is by the last whole gate's seconds (item 5783): the timings file is of
    # 2026-10-15, and eight tests of 11 to 37 s that stand in it at 0.01 were the pool's tail.
    # A group's allowance stays by `weights`.
    timed = whole_gate_seconds(directory)
    expected = weight | {name: seconds for name, seconds in timed.items() if name in set(names)}
    typical = statistics.median(expected.values()) if expected else 0
    def priority(unit):
        return unit_width(unit) == slots, sum(expected.get(n, typical) for _, n in unit[1])

    pending = sorted(units, key=priority, reverse=True)
    last = [unit for unit in pending if unit[1][0][1] in LAST]
    pending = [unit for unit in pending if unit not in last]
    windows = output / 'windows'
    windows.mkdir()
    os.environ['RON_WINDOW_ROWS'] = str(windows)  # The tests' processes take it from this one's.
    grouped = {key: [name for _, name in members] for key, members in units if key is not None}
    held_over, restored, beside = [], set(), beside or Beside()
    if keeper is not None:
        asked, which = {}, kept.binary_row(binary, child_environment())
        # The units a gate has that leaves no test out: a whole gate holds no other to its record.
        of_whole = {tuple(name for _, name in members) for _, members in
                    group_units([n for n in all_tests if n not in never_run], groups, profile, slots, marked)}
        for unit in units:
            (key, members), tests = unit, tuple(name for _, name in unit[1])
            env = group_environment(key, tests) if key is not None else lone_environment(tests[0], unit_width(unit))
            limit = group_memory(key, peaks)[1] if key is not None else lone_limit(booked(unit), tests[0] in profile)
            asked[members[0][0]] = kept.Asked(which, tests, ' '.join(('--exact', *tests)), kept.given(env, limit),
                                                tests in of_whole)
        held_over = keeper.ask(asked, child_environment())

        def once_more(unit, says):
            """The unit's process again, on the seats, the budget and the ceiling it had by right (`kept.Keeper.told_by_a_run`)."""
            (key, members), given = unit, {}
            number, tests = members[0][0], [name for _, name in members]
            to = output / 'again' / f'{number:04d}'
            (to / 'tests').mkdir(parents=True)

            def turned(env):
                given.update(turned_back(env, says, to))
                return given
            result = (run_one(binary, tests[0], number, to, directory, booked(unit), halted, tests[0] in profile, unit_width(unit), turned=turned)
                      if key is None else run_group(binary, key, tests, number, to, directory, booked(unit), halted,
                                                    group_memory(key, peaks)[1], group_timeout(tests, weight), turned=turned))
            result = result if isinstance(result, list) else [result]
            return held_again('lib-rondata', binary, reads_of(to, number), all_tests, given, 0 if halted() else ended(result), None if halted() else told_by(result, ()), halted())
        keeper.abreast = slots
        keeper.again.update({unit[1][0][0]: functools.partial(once_more, unit) for unit in units})
        restored = keeper.restore(held_over)
        pending, last = ([unit for unit in of if unit[1][0][0] not in held_over] for of in (pending, last))
        if held_over:
            to_run = [name for unit in pending + last for _, name in unit[1]]
            beside.left = (pool_left([(unit_width(unit), priority(unit)[1]) for unit in pending + last], slots),
                           len(to_run), sum(name in timed for name in to_run))
    (output / 'manifest.json').write_text(json.dumps(dict(binary=str(binary), binary_stamp=stamp, tests=names, ignored=ignored, skipped=skipped, requested_skips=list(skips),
        install=os.environ.get('RON_INSTALL'),
        replay_settings=gate_profile.replay_settings(os.environ), slots=slots, lend=lend,
        resource_directory=str(directory), groups=grouped), indent=2)+'\n')
    cancelled = False
    def cancel(_sig, _frame):
        nonlocal cancelled
        cancelled = True
        if stop is not None:
            stop.set()
    def halted():
        return cancelled or (stop is not None and stop.is_set())
    previous = {s: signal.signal(s, cancel) for s in (signal.SIGINT, signal.SIGTERM)}
    rows = [{**row, 'kept': True, 'resource_timing': None} for one in held_over for row in keeper.kept[one].ran]
    for row in rows:
        with (output / 'measurements.jsonl').open('a') as sink:
            sink.write(json.dumps(row)+'\n')
        print(f"test {row['name']} ... ok", flush=True)
    start = time.monotonic()
    head = None
    held, host = Held(), Held()
    refused, lost = 0, False
    past = Past((pool_tag(output), beside.tag))
    try:
        with ThreadPoolExecutor(max_workers=slots + lend) as pool:
            # Slots are counted by width (item 4072): the head of the queue
            # starts when its width fits, and waits otherwise — first in,
            # first out, so a wide test is never starved by narrow ones.
            active = {}

            def idle(unit):
                """The seats the host would lend this unit now."""
                # A wide unit at the head waits for seats by right that stand idle: they are its own.
                own = slots if pending and unit is not pending[0] and unit_width(pending[0]) > 1 else held.own
                return room(directory, booked(unit), [(pool_tag(output), own + held.lent), beside.claim()])

            def dispatch(at, cpu, offer):
                """Start the unit at `at` on `cpu` seats by right and `offer` lent ones."""
                unit = pending.pop(at)
                key, members = unit
                i, name = members[0]
                seats = held.own + cpu + held.lent
                says = {'red': keeper.named} if keeper is not None else {}
                if key is None:
                    future = pool.submit(run_one, binary, name, i, output, directory, booked(unit), halted,
                                         name in profile, cpu, **({'lend': offer, 'seats': seats} if offer else {}), **says)
                else:
                    tests = [member for _, member in members]
                    future = pool.submit(run_group, binary, key, tests, i, output, directory, booked(unit), halted,
                                         group_memory(key, peaks)[1], group_timeout(tests, weight),
                                         **({'cpu': 0, 'seats': seats} if offer else {}), **says)
                active[future] = (unit, cpu, offer)
                held.take(cpu, offer)
                return future, output / 'tests' / f'{i:04d}.log'

            while ((pending or last) and not halted()) or active:
                # A lent unit the host refused is in `pending` again before this is asked.
                if not pending and not active:
                    pending, last = last, []
                while pending and not halted() and held.own + unit_width(pending[0]) <= slots:
                    cpu = unit_width(pending[0])
                    offer = min(lend - held.lent, widest(pending[0]) - cpu) if cpu == slots else 0
                    offer = max(0, min(offer, idle(pending[0]) - cpu)) if offer > 0 else 0
                    ran = dispatch(0, cpu, offer)
                    head = head or ran
                while pending and not halted() and held.lent < lend:
                    at = next((i for i, unit in enumerate(pending) if unit_width(unit) == 1), None)
                    if at is None or not idle(pending[at]):
                        break
                    dispatch(at, 0, 1)
                if not admission_off():
                    host.take(past.look(directory) - host.own)
                waiting = started is not None and not started.is_set()
                done, _ = wait(active, return_when=FIRST_COMPLETED, timeout=0.1 if waiting else 0.5)
                if waiting and head is not None and (head[0].done() or head_running(head[1])):
                    started.set()
                for future in done:
                    unit, cpu, offer = active.pop(future)
                    held.take(-cpu, -offer)
                    result = future.result()
                    if result is None:
                        # The host had a seat when asked and none when it came to it.
                        refused += 1
                        pending.append(unit)
                        pending.sort(key=priority, reverse=True)
                        continue
                    result = result if isinstance(result, list) else [result]
                    if keeper is not None:
                        keeper.came_to(result, ended(result))
                    if ended(result) == 125 or ended(result) and all(row['success'] for row in result):
                        # Its tests' verdicts stand, a red one too (item 5794); 125 is the recorder's own `lost()`, whose list nobody can judge.
                        lost = lost or ended(result) == 125
                        print(f"ended badly: {result[0].get('group') or result[0]['name']} (exit {ended(result)})"
                              + (': nobody can judge it, and that is red; its log says whether its recorder lost a read or its budget failed'
                                 if ended(result) == 125 else ' after its last verdict'), flush=True)
                    for row in result:
                        rows.append(row)
                        with (output / 'measurements.jsonl').open('a') as sink:
                            sink.write(json.dumps(row)+'\n')
                        if row.get('not_run'):
                            print(f"not run: {row['name']}: the process of its group {row['group']} ended "
                                  f"(exit {row['group_exit']}) before it reported", flush=True)
                        print(f"test {row['name']} ... {'ok' if row['success'] else 'FAILED'}", flush=True)
        beside.closed.set()  # Not where this raised: the step stops the lane first.
    finally:
        if started is not None:
            started.set()
        for sig, handler in previous.items():
            signal.signal(sig, handler)
    cancelled = halted()
    complete = (len(rows) == len(names) and {r['name'] for r in rows} == set(names)
                and binary_stamp(binary) == stamp)
    passed = sum(r['success'] for r in rows)
    success = complete and passed == len(names) and not cancelled and not lost
    if success and not skipped:
        keep_seconds(directory, rows, output)
    ran_units = [unit for unit in units if unit[1][0][0] not in held_over]
    many, own = len(ran_units), [r for r in rows if not r.get('kept')]
    ran_groups = [members for key, members in ran_units if key is not None]
    in_groups = sum(map(len, ran_groups))
    summary = dict(complete=complete, success=success, passed=passed, failed=len(rows)-passed,
                   ignored=len(ignored), filtered=len(skipped), elapsed=time.monotonic()-start,
                   cpu=sum(r['user']+r['system'] for r in own if r['user'] is not None and r['system'] is not None),
                   groups=len(ran_groups), grouped_tests=in_groups, processes=many, kept=len(held_over),
                   not_run=sum(bool(r.get('not_run')) for r in rows),
                   pool=dict(slots=slots, lend=lend, refused=refused,
                             lent_processes=len({r['log'] for r in own if r.get('lent')}),
                             seconds_at={str(n): round(t, 2) for n, t in sorted(held.seconds.items())},
                             past_said=past.said(), past_own=round(past.own, 2),
                             host_seconds_at={str(n): round(t, 2) for n, t in sorted(host.seconds.items())},
                             wide=[dict(name=r['name'], seats=r['cpu_slots'], lent=r['lent'])
                                   for r in own if r.get('cpu_slots', 1) >= DEFAULT_LIBRARY_SLOTS]))
    (output / 'summary.json').write_text(json.dumps(summary, indent=2)+'\n')
    print(f"Suite: {many} processes for {len(own)} tests: {len(ran_groups)} groups hold {in_groups}, "
          f"{len(own) - in_groups} ran alone; {summary['cpu']:.0f} test CPU-seconds"
          + (f"; {len(held_over)} processes and their {len(rows) - len(own)} tests kept, not run" if held_over else '')
          + (f"; {summary['not_run']} not run" if summary['not_run'] else ''), flush=True)
    print(pool_line(summary), flush=True)
    print(f"test result: {'ok' if success else 'FAILED'}. {passed} passed; {len(rows)-passed} failed; "
          f"{len(ignored)} ignored; 0 measured; {len(skipped)} filtered out; finished in {summary['elapsed']:.2f}s", flush=True)
    bare = None
    if set(LAST) & set(names):
        said = windows / 'said'
        line = said.read_text().strip() if said.is_file() else 'Windows: their reader said nothing'
        bare = windows_red(line) if every_widening else None
        print('\n'.join([line, *([bare] if bare else [])]), flush=True)
    for row in rows:
        # Loop 3167: a test the budget stopped under a limit its own profile
        # row set is a stale row, not a 137 — say so, with the remedy.
        if not row['success'] and row['exit'] == 137 and row.get('stopped_mib') is not None and row['name'] in profile:
            known = round(profile[row['name']]['rss_bytes'] / 2**20)
            print(f"stale profile row: {row['name']} stopped at {row['stopped_mib']} MiB against its "
                  f"{row['limit_mib']} MiB limit, reserved {row['reservation_mib']} MiB from a {known} MiB row "
                  f"({PROFILE.name}, tree {profile_doc.get('tree', '?')}): raise its rss_bytes to the measured RSS "
                  f"or re-profile; alone it may pass", flush=True)
    if cancelled:
        return 130
    if not complete or lost:
        return 125
    for row in rows:
        if not row['success'] and row['exit'] != 101:
            return row['exit'] or 125
    if held_over and not ran_units:
        # No process read anything, and each of these was judged under this store's own head.
        print(f'Reads: lib-rondata: no process ran, and {len(held_over)} are kept', flush=True)
        return 0 if success else 101
    by_name = {row['name']: row for row in rows}
    ran = {f'{members[0][0]:04d}.rows': [by_name[name] for _, name in members]
           for _, members in ran_units}
    apart = {} if keeper is None else {name: (ended(own), told_by(own, ())) for name, own in ran.items()}
    code, said = reads.judged('lib-rondata', binary, sorted((output / 'reads').glob('*.rows')),
                              output.parent / 'reads/lib-rondata.tsv.gz', all_tests, child_environment(),
                              0 if success else 101, processes=len(ran), said_by=told_by(rows, ignored),
                              **({'apart': apart, 'restored': restored, 'kept': len(held_over)} if keeper is not None else {}))
    print('\n'.join(said), flush=True)
    if keeper is not None and code in (0, reads.TESTS_FAILED):
        for name, (lines, made) in apart.items():
            keeper.take(int(name.removesuffix('.rows')), lines, made, ran[name])
    # A red widening's window has no row either, and that red is its test's: this
    # exit is for the run whose tests, or a lane's forgiving, would pass.
    if bare and code in (0, reads.TESTS_FAILED) and not lane_s_own([r['name'] for r in rows if not r['success']]):
        return NO_ROW
    return code


def target_budget(target, test_threads, alone=False):
    """CPU slots, reservation MiB and optional separate RSS ceiling; `alone`, the
    client's once the library's pool has closed (item 5789).

    On `gate-book-5290.log` (2026-12-16, 4 active lanes), uncategorised side
    binaries (`clock`, `rondata` bin, `client` bin) fell through to `8 CPU /
    32,768 MiB` while peaking at 0–3,483 MiB (`clock` waited 58.8 s for a 0.3 s
    run), and `sweep_p_t` (8.2 s, 282 MiB) waited 411.9 s for 8 contiguous CPU
    slots beside `rondata`'s 8-slot pool. Keeping side binaries at <= 4 CPU
    slots and measured reservations (with high safety ceilings) keeps the side
    lane hidden behind the library without starving behind an 8-slot cliff.
    """
    if target['kind'] == ['test'] and target['name'] in ('camera_packet', 'camera_sweep'):
        # One libtest case per binary. Keep its original ceiling for a
        # cold emulator environment while admitting its measured footprint.
        return 1, 512, 32768
    if target['kind'] == ['test'] and target['name'] in ('clock', 'walk'):
        # `walk` is one test of 0.1 s; at the eight seats of a target nobody names it
        # put sixteen on the host (item 5783).
        return 1, 512, 4096
    if target['kind'] == ['test'] and target['name'] == 'app':
        # Two tests in crates/client/tests/app.rs; measured peak across 12
        # booking gates on 2026-12-22: 379–509 MiB, 3.8 s run (was falling
        # through to 8 CPU / 32,768 MiB and waiting 21.8 min across 30 runs).
        return min(test_threads, 2), 1024, 4096
    if target['kind'] == ['bin'] and target['name'] == 'rondata':
        return 1, 512, 4096
    if target['kind'] == ['lib'] and target['name'] == 'fixed':
        return 1, 512, 4096
    if target['kind'] == ['lib'] and target['name'] == 'render':
        return min(test_threads, 2), 512, 32768
    if target['kind'] == ['bin'] and target['name'] == 'client':
        # Under the recorder 96.5 s on four; 4.1 GiB at the peak on eight without it.
        return CLIENT_ALONE if alone else min(test_threads, 4), 6144, 16384
    if target['kind'] == ['test'] and target['name'] in ('sweep_a_f', 'sweep_g_o', 'sweep_p_t', 'sweep_u_z'):
        # Loop 3777: at 8 threads under verify `sweep_u_z` peaked at 3,859 MiB;
        # cap side-lane width at 4 so a booking gate (8 library + 4 side = 12)
        # coexists with active worker lanes without 8-slot starvation.
        return min(test_threads, 4), 6144, None
    if target['kind'] == ['lib'] and target['name'] == 'sim':
        # Loop 3363: at 4 threads the sim lib peaks under 4,096 MiB and stays
        # well inside the library's wall clock.
        return min(test_threads, 4), 4096, None
    # Eight seats beside the library's eight were sixteen on the host by right (item 5787).
    raise ValueError(f"the {target['kind'][0]} {target['name']} has no row in `isolated_tests.target_budget`: "
                     'give it the seats and the memory it was measured at')


def unbudgeted(crates=ROOT / 'crates'):
    """`[(kind, name), …]` of the workspace's test binaries `target_budget` has no row for,
    found where Cargo finds them; rondata's library is the pool itself."""
    import tomllib
    found = set()
    for manifest in crates.glob('*/Cargo.toml'):
        said, crate = tomllib.loads(manifest.read_text()), manifest.parent
        name = said['package']['name']
        found |= {('lib', said.get('lib', {}).get('name', name.replace('-', '_')))} if (crate / 'src/lib.rs').is_file() else set()
        found |= {('bin', name)} if (crate / 'src/main.rs').is_file() else set()
        for kind, under in ('bin', 'src/bin'), ('test', 'tests'):
            found |= {(kind, path.stem) for path in (crate / under).glob('*.rs')}
            found |= {(kind, path.parent.name) for path in (crate / under).glob('*/main.rs')}
            found |= {(kind, one['name']) for one in said.get(kind, ())}
            found -= {(kind, one['name']) for one in said.get(kind, ()) if one.get('test') is False}
    out = []
    for kind, name in sorted(found - {('lib', 'rondata')}):
        try:
            target_budget({'kind': [kind], 'name': name}, 4)
        except ValueError:
            out.append((kind, name))
    return out


def doctest_budget(test_threads):
    """CPU slots, reservation MiB and RSS ceiling for workspace `--doc`.

    Measured across 12 booking gates on 2026-12-22: 3 doctests total, 1.9 s
    run, 18–356 MiB peak RSS; reserving 8 CPU / 32,768 MiB waited 9.2 min
    across 35 runs (including the tranche's longest single wait, 188.3 s).
    """
    return min(test_threads, 2), 1024, 8192


def package_name(manifest_path, read=lambda path: Path(path).read_text()):
    """The `[package] name` of a Cargo manifest — what `--exclude` names."""
    import tomllib
    return tomllib.loads(read(manifest_path))['package']['name']


def kept_targets(rows, exclude=(), read=lambda path: Path(path).read_text()):
    """The test executables Cargo's `--no-run --message-format=json` rows
    name, less the packages in `exclude` (Loop 3653, the fifty-seventh
    pass: a lane that touches no sim path leaves the sim crate's binaries
    to the booking gate; the gate passes `--exclude-package sim`). Each
    kept row is `(executable, target)`; each left one is `(package,
    src_path)`."""
    kept, left, names = [], [], {}
    for row in rows:
        if not (row.get('reason') == 'compiler-artifact' and row.get('executable') and row['profile']['test']):
            continue
        manifest = row.get('manifest_path')
        if manifest not in names:
            names[manifest] = package_name(manifest, read=read) if manifest else None
        if names[manifest] in exclude:
            left.append((names[manifest], row['target']['src_path']))
        else:
            kept.append((row['executable'], row['target']))
    return kept, left


def told_by(rows, ignored):
    """The pool's rows as one binary's libtest would have said them (`reads.Told`)."""
    tests = {row['name']: 'ok' if row['success'] else 'FAILED' for row in rows}
    passed = sum(word == 'ok' for word in tests.values())
    return reads.Told({**tests, **{name: 'ignored' for name in ignored}}, passed, len(tests) - passed, len(ignored))


def ended(rows):
    """The exit of the process whose tests these rows are: a group's own, which is not
    its tests' where it ended badly after the last of them said `ok`."""
    return rows[0].get('group_exit', rows[0]['exit'])


def verdicts(log):
    """The libtest `test result:` lines a binary's log holds, read in bounded
    chunks: one binary, one verdict."""
    count = 0
    with log.open(errors='replace') as stream:
        while part := stream.readline(65536):
            count += len(VERDICT.findall(part))
    return count


def counted(log):
    """`(tests that ran, tests left out)` of one binary, by its log."""
    with log.open(errors='replace') as stream:
        found = [RAN.match(line[:300]) for line in stream]
    return (sum(int(one[1]) + int(one[2]) for one in found if one), sum(int(one[3]) for one in found if one))


def held(binaries):
    """The line that counts them, of `[(binary, tests ran, tests left out), …]`.
    A list is held by the tests that ran: the clock's one game is played in a
    step of its own, unrecorded, and its binary's other five read nothing."""
    whole = [name for name, ran, left in binaries if ran and not left]
    out = [f'{name} {left} of {ran + left}' for name, ran, left in binaries if left]
    none = [name for name, ran, left in binaries if not ran and not left]
    return f'Reads: {len(whole)} of {len(binaries)} binaries held to their lists by all their tests' + (
        f"; tests left out: {', '.join(out)}" if out else '') + (f"; with no test: {', '.join(none)}" if none else '')


class Half(NamedTuple):
    """One process of a binary beside the library (item 5787): its key, its tests and libtest's words for them."""
    key: str
    tests: tuple
    words: tuple


def halves(name, holds, skips=()):
    """The processes of the binary `name` that holds the tests `holds`: those that may be kept, and
    in one of their own those of `always.tsv`, which run whatever is. Another binary's names
    among `skips` are no part of what was asked of it (DECISIONS 227 §3). The first is told what it
    leaves out and the second what it runs, so a test nobody named is in the first."""
    out, marked = set(skips), reads.Marks(reads.always().get(name, {})).whole
    theirs = tuple(test for test in holds if test in marked and test not in out)
    rest = tuple(test for test in holds if test not in out and test not in theirs)
    left = [test for test in holds if test not in rest]
    words = ('--exact', *(word for test in left for word in ('--skip', test))) if left else ()
    return ([Half(name, rest, words)] if rest or not theirs else []) + (
        [Half(name + MARKED, theirs, ('--exact', *theirs))] if theirs else [])


def asked_of(executable, target, holds, skips, test_threads, env):
    """`{key: kept.Asked}` of a binary's processes, as this gate would start them."""
    name, (_, memory, limit) = reads.binary_name(target), target_budget(target, test_threads)
    of_whole = {half.tests for half in halves(name, holds)}
    which, said = kept.binary_row(executable, env), kept.given(env, limit or memory, name)
    return {half.key: kept.Asked(which, half.tests, ' '.join(half.words) or '.', said, half.tests in of_whole, name)
            for half in halves(name, holds, skips)}


def in_one(path, logs, words, left):
    """The block a binary's libtest would have said of all its tests, at `path`: a line each for
    those kept (`{test: ok or ignored}`), what its processes printed, and one result for
    them all. None where one of them came to no result."""
    counts, seconds, whole = [sum(word == 'ok' for word in words.values()), 0, sum(word == 'ignored' for word in words.values())], 0.0, True
    with path.open('x') as sink:
        sink.writelines(f'test {name} ... {word}\n' for name, word in words.items())
        for log in logs:
            found = None
            with log.open(errors='replace') as stream:
                while part := stream.readline(65536):
                    if ended_on := RESULT_OF.match(part):
                        found = ended_on
                    else:
                        sink.write(part)
            whole = whole and found is not None
            if found:
                counts = [a + int(b) for a, b in zip(counts, found.groups())]
                seconds += float(found[4])
        if whole:
            sink.write(f"\ntest result: {'FAILED' if counts[1] else 'ok'}. {counts[0]} passed; {counts[1]} failed; {counts[2]} ignored; "
                       f'0 measured; {left} filtered out; finished in {seconds:.2f}s\n')
    return path


def run_beside(executable, target, number, output, directory, test_threads, skips, env, stop, origin, lane, keeper=None, holds=None,
               alone=False):
    """One binary of the lane beside the library, its output to its own log
    (printed whole once the library's block is done, so the gate's reader
    keys every line to its binary). A binary that exits zero without one
    verdict is an infrastructure failure, never a pass, and so is one whose
    processes did not say between them each of its tests once (`halves`). Those
    whose record `keeper` replayed are not run, where a verdict is kept. `alone`, no pool stands beside it."""
    name = reads.binary_name(target)
    cpu, memory, limit = target_budget(target, test_threads, alone)
    stamp = binary_stamp(executable)
    holds = discover(executable) if holds is None else holds
    begun = time.monotonic()
    mine = halves(name, holds, skips)
    over = [half for half in mine if keeper is not None and half.key in keeper.kept]
    restored = keeper.restore([half.key for half in over]) if over else ()
    stem, ran, exits, notes, seen = output / 'beside' / f'{number:02d}-{target["name"]}', [], [], [], 0
    words = {}
    for half in over:
        words.update(kept.verdicts(keeper.kept[half.key].rows))  # Each of its tests' (`Keeper.is_whole`).

    def run_half(half, log, raw, env, red=None):
        with log.open('x') as sink:
            command = wrapper(directory, memory, cpu, limit=limit, pool=lane.tag) + ['/usr/bin/time', '-l'] + reads.recorded(
                [executable, f'--test-threads={cpu if alone else min(test_threads, cpu)}', *half.words], raw, name, env)
            return monitored_command(command, sink, env, stop.is_set, cwd=ROOT, **({'poll': Verdicts(log, red=red).poll} if red else {}))

    def once_more(half, says):
        """The half's process again, on the seats and the ceiling it had (`kept.Keeper.told_by_a_run`)."""
        to = output / 'again' / half.key.replace(' ', '-')
        to.mkdir(parents=True)
        log, raw, given = to / 'said.log', to / 'its.rows', turned_back(env, says, to)
        rc = run_half(half, log, raw, given)
        return held_again(name, executable, raw, holds, given, rc, reads.told_of(log), stop.is_set())
    for half in mine:
        if half in over:
            continue
        if ran and stop.is_set():
            exits.append(130)
            break
        apart = '-always' if half.key.endswith(MARKED) else ''
        log, raw = Path(f'{stem}{apart}.log'), output / 'beside' / f'{name}{apart}.rows'
        rc = run_half(half, log, raw, env, None if keeper is None else functools.partial(keeper.named, of=name))
        if binary_stamp(executable) != stamp:
            rc = 125
        said, many = reads.told_of(log), verdicts(log)
        seen += many
        if rc == 0 and many != 1:
            rc = 125
            notes.append(f'{target["src_path"]} exited 0 but printed {many} verdicts; one binary, one verdict (Loop 4042)')
        elif rc in (0, reads.TESTS_FAILED) and said and (sum(said[1:]) != len(half.tests) or not set(said.tests) <= set(half.tests)):
            rc = 125
            notes.append(f'{target["src_path"]} was asked for {len(half.tests)} tests and said {sum(said[1:])}, '
                         f'{len(set(said.tests) - set(half.tests))} of them others')
        if keeper is not None:
            green = {test for test, word in (said.tests if said else {}).items() if word != 'FAILED'}
            # A verdict whose line is broken is named by nobody, and the exit says that none was red.
            keeper.came_to([dict(name=test, success=test in green or rc == 0) for test in half.tests], rc, name)
            keeper.again[half.key] = functools.partial(once_more, half)
        ran.append((half, log, raw, rc, said))
        exits.append(rc)
    lane.past(number)
    code = next((rc for rc in exits if rc not in (0, reads.TESTS_FAILED)), max(exits, default=0))
    logs = [log for _, log, *_ in ran]
    told = [said for *_, said in ran]
    log = logs[0] if len(logs) == 1 and not over else in_one(Path(f'{stem}.said'), logs, words, len(holds) - sum(len(half.tests) for half in mine))
    if ran and code in (0, reads.TESTS_FAILED):
        apart = {raw.name: (rc, said) for _, _, raw, rc, said in ran}
        code, said = reads.judged(name, executable, [raw for _, _, raw, *_ in ran], output / 'reads' / f'{name}.tsv.gz', holds, env, code,
                                  processes=len(ran), said_by=told[0] if len(told) == 1 else reads.Told(
                                      {test: word for one in told for test, word in one.tests.items()}, *(sum(of) for of in zip(*(one[1:] for one in told)))),
                                  **({'apart': apart, 'restored': restored, 'kept': len(over)} if keeper is not None else {}))
        notes += said
        if keeper is not None and code in (0, reads.TESTS_FAILED):
            for half, one, raw, *_ in ran:
                clock = read_result(one)[1] or (None, None)
                keeper.take(half.key, *apart[raw.name], [dict(name=half.key, user=clock[0], system=clock[1])])
    elif not ran:
        notes.append(f'Reads: {name}: no process ran, and its {len(words)} tests are kept')
    many, left = counted(log)
    return dict(executable=executable, name=target['name'], src_path=target['src_path'], log=str(log), exit=code,
                verdicts=1 if len(mine) > 1 and seen == len(ran) or not ran else seen, ran=many, left=left, kept=len(words), seats=cpu,
                start=begun - origin, end=time.monotonic() - origin, note='\n'.join(notes) or None)


def walk_ahead(mode, artifacts, library, output, directory, slots, revision, dense=(), lend=0):
    """The walk step (`tools/walks.py`): its exit, and the stride the tests are
    to say. The tests' processes take the walk's variables from this one's."""
    said_to = output / 'walk-said'
    said_to.mkdir()
    os.environ.update(walks.words(mode, dense=dense), RON_WALK_SAID=str(said_to))
    if mode == 'off' or not library:
        print(f"Walk: none ahead of the tests ({'no reader of every game is among them' if library else 'no rondata library'}); "
              f"a reader that runs walks its own games, at `{os.environ['RON_WALK_STRIDE']}`", flush=True)
        return 0, None
    stopped = threading.Event()
    previous = {s: signal.signal(s, lambda *_: stopped.set()) for s in (signal.SIGINT, signal.SIGTERM)}

    def execute(command, log, env):
        with open(log, 'x') as sink:
            return monitored_command(command, sink, env, stopped.is_set, cwd=ROOT)
    # Rows stand beside the walker, where the reads' list has them and where
    # a reader on demand looks.
    try:
        walker = walks.built(artifacts)
        step = walks.Step(
            library=library[0][0], walker=walker, install=os.environ.get('RON_INSTALL') or ROOT / 'game',
            rows=walker.with_name('walks'), output=output / 'walk', revision=revision, slots=slots, dense=dense,
            env=child_environment(), stamp=binary_stamp, tests=discover(library[0][0]),
            execute=execute, lend=lend, directory=directory, tag=f'{pool_tag(output)}:walk'[-300:],
            wrap=lambda cpu, memory, limit, timeout, pool=None: wrapper(directory, memory, cpu, limit=limit, timeout=timeout, pool=pool))
        said = step.run(mode)
    except walks.Red as red:
        for line in red.lines:
            print(f'Walk red ({red.exit}): {line}', flush=True)
        print('Walk red: no test was run', flush=True)
        return (130 if stopped.is_set() else red.exit), None
    finally:
        for sig, handler in previous.items():
            signal.signal(sig, handler)
    os.environ.update(said)
    return 0, said['RON_WALK_STRIDE']


def reading_processes(manifest, skips, readers=None):
    """How many of the library's processes hold a test that reads a walk's rows:
    `release_gate.row_readers` less those skipped, a group's in one. A reader the
    binary does not hold is counted, and is then one that said nothing."""
    if readers is None:
        from release_gate import row_readers
        readers = row_readers()
    group = {name: key for key, tests in manifest['groups'].items() for name in tests}
    return len({(name in group, group.get(name, name)) for name in readers if name not in set(skips)})


def keeping(keeper, code, stop):
    """The run's exit with its units held to their records, and what a gate says of
    them; then their records in the stores. A whole gate's check that is red files none.
    A signal under it sets `stop`, which the runs it makes once more end on."""
    if not keeper.asked:
        return code
    began = time.monotonic()
    print(keeper.would(), flush=True)
    previous = {s: signal.signal(s, lambda *_: stop.set()) for s in (signal.SIGINT, signal.SIGTERM)}
    try:
        drift, said = keeper.hold()
    finally:
        for sig, handler in previous.items():
            signal.signal(sig, handler)
    print('\n'.join(said), flush=True)
    if drift or stop.is_set():
        return drift or 130
    print(f'{keeper.file()}, {time.monotonic() - began:.1f} s', flush=True)
    return code


def release(output, directory, slots, test_threads, skips=(), exclude_packages=(), walk='off', walk_dense=(), lend=0,
            every_widening=False, booking=False):
    selection = (['--exact'] + [arg for name in skips for arg in ('--skip', name)]) if skips else []
    output.mkdir(parents=True, exist_ok=False)
    env = child_environment()
    env['CARGO_BUILD_JOBS'] = '8'
    revision = subprocess.check_output(['git', 'rev-parse', 'HEAD'], cwd=ROOT, text=True).strip()
    (output / 'revision.txt').write_text(revision + '\n')
    # Measured peak on `gate-book-5290` / `gate-tier1-measure-1216b`: 3,329–4,472 MiB.
    # Reserve 8 GiB while keeping the 32 GiB ceiling so a booking build does not
    # starve behind 32 GiB reservations (282.6 s wait on `gate-book-5290`).
    build = subprocess.run(wrapper(directory, 8192, 8, limit=32768) +
                           ['cargo', 'test', '--workspace', '--release', '--no-run', '--message-format=json'],
                           cwd=ROOT, env=env, capture_output=True, text=True)
    (output / 'build.jsonl').write_text(build.stdout)
    (output / 'build.stderr').write_text(build.stderr)
    print(build.stderr, end='', flush=True)
    if build.returncode:
        return build.returncode
    rows = [json.loads(line) for line in build.stdout.splitlines()]
    targets, left = kept_targets(rows, exclude=tuple(exclude_packages))
    for package, src_path in left:
        print(f"     Leaving unittests {src_path} to the booking gate (package {package}, --exclude-package; Loop 3653)",
              flush=True)
    if not targets or len({p for p, _ in targets}) != len(targets):
        raise ValueError('empty or duplicate Cargo executable manifest')
    twice = [name for name, many in Counter(reads.binary_name(target) for _, target in targets).items() if many > 1]
    if twice:
        # A list, a record and a store go by it, so the one would be kept on the other's.
        raise ValueError(f'two test binaries are named {", ".join(twice)}: name one of them anew')
    (output / 'targets.json').write_text(json.dumps(targets, indent=2)+'\n')
    digests = {}
    for executable, _ in targets:
        with open(executable, 'rb') as stream:
            digests[executable] = hashlib.file_digest(stream, 'sha256').hexdigest()
    (output / 'binary-sha256.json').write_text(json.dumps(digests, indent=2)+'\n')
    stamps = {executable: binary_stamp(executable) for executable, _ in targets}
    # Two lanes (Loop 4042): the isolated rondata library on its own pool,
    # and beside it every other binary, one at a time at the gate's width
    # under the same per-binary reservations as before. On 0e28830d6's whole
    # gate they ran one after another, the 454 s of binaries Cargo lists
    # first and then the library's 1,250 s; beside it the step is the
    # library's. The lane beside starts once the library's head test is
    # running, so the eight-wide coverage walk is admitted first.
    library = [(e, t) for e, t in targets if t['name'] == 'rondata' and 'lib' in t['kind']]
    beside = [(e, t) for e, t in targets if (e, t) not in library]
    code, word = walk_ahead(walk, rows, library, output, directory, slots, revision, walk_dense, lend)
    if code:
        return code
    env.update({name: os.environ[name] for name in walks.VARIABLES if name in os.environ})
    (output / 'beside').mkdir()
    stop, started = threading.Event(), threading.Event()
    if not library:
        started.set()
    seats = Beside([target_budget(t, test_threads)[0] for _, t in beside], f'{pool_tag(output)}:beside'[-300:])
    finished = queue.Queue()
    keeper = kept.Keeper(whole=walk == 'cold', booking=booking)
    origin, waited, stays = time.monotonic(), [], []

    def lane():
        try:
            # Asked while the library's own are, each binary's tests once and all before one of them runs.
            holds = {executable: discover(executable) for executable, _ in beside}
            keeper.ask({key: one for executable, target in beside for key, one in asked_of(
                executable, target, holds[executable], skips, test_threads, env).items()}, env)
            started.wait()
            # With the library kept a client landing is that binary, 96.5 s on the four seats the pool leaves it: it
            # goes behind the others, which fill its wait for the pool's eight (item 5789).
            order = list(beside)
            waits = next((at for at, (_, target) in enumerate(order) if seats.short and reads.binary_name(target) == CLIENT
                          and CLIENT not in keeper.kept), None)
            if waits is not None:
                order.append(order.pop(waits))
                seats.last(waits)
            elif any(reads.binary_name(target) == CLIENT for _, target in order):
                stays.append(seats.stays(CLIENT in keeper.kept))
            for number, (executable, target) in enumerate(order):
                alone = waits is not None and number == len(order) - 1
                if alone:
                    asked = time.monotonic()
                    seats.closed.wait()
                    seats.given(CLIENT_ALONE)
                    waited.append(time.monotonic() - asked)
                if stop.is_set():
                    break
                if binary_stamp(executable) != stamps[executable]:
                    raise ValueError('test executable changed after Cargo discovery')
                finished.put(run_beside(executable, target, number, output, directory, test_threads,
                                        skips, env, stop, origin, seats, keeper, holds[executable], alone))
        except BaseException as error:  # Re-raised on the main thread.
            finished.put(error)
        finally:
            seats.end()
            finished.put(None)

    def halt(_sig, _frame):
        stop.set()
    previous = {s: signal.signal(s, halt) for s in (signal.SIGINT, signal.SIGTERM)}
    exits_by, rows, spans = {}, [], {}
    worker = threading.Thread(target=lane, name='release-lane-beside', daemon=True)
    worker.start()
    try:
        for executable, target in library:
            if binary_stamp(executable) != stamps[executable]:
                raise ValueError('test executable changed after Cargo discovery')
            print(f"     Running unittests {target['src_path']} ({executable})", flush=True)
            begun = time.monotonic() - origin
            try:
                rc = isolated(Path(executable), output / 'rondata', directory, slots, skips=skips,
                              stop=stop, started=started, lend=lend, every_widening=every_widening,
                              beside=seats, keeper=keeper)
            finally:
                started.set()
            if binary_stamp(executable) != stamps[executable]:
                rc = 125
            if word is not None and rc in (0, reads.TESTS_FAILED):
                due = reading_processes(json.loads((output / 'rondata/manifest.json').read_text()), skips)
                code, line = walks.readers_said(output / 'walk-said', word, due)
                print(line, flush=True)
                rc = code or rc
            if rc not in (0, reads.TESTS_FAILED):
                keeper.void(kept.BINARY)
            exits_by[executable] = rc
            spans['library'] = dict(start=begun, end=time.monotonic() - origin, exit=rc)
            if rc in (130, -signal.SIGINT, -signal.SIGTERM):
                stop.set()
        # The library's block is whole; each binary beside it prints its own
        # header and log in Cargo's order as it finishes.
        while True:
            try:
                row = finished.get(timeout=0.5)
            except queue.Empty:
                continue
            if row is None:
                worker.join()  # Its last word: alive below is a lane that nobody lets go, and so a stop (item 5795).
                break
            if isinstance(row, BaseException):
                raise row
            rows.append(row)
            print(f"     Running unittests {row['src_path']} ({row['executable']})", flush=True)
            with open(row['log'], errors='replace') as stream:
                shutil.copyfileobj(stream, sys.stdout, 65536)
            sys.stdout.flush()
            if row['note']:
                print(row['note'], flush=True)
            exits_by[row['executable']] = row['exit']
            if row['exit'] in (130, -signal.SIGINT, -signal.SIGTERM):
                stop.set()
    finally:
        if worker.is_alive():
            # A raise before the library ran must not leave the lane
            # waiting on a head that will never run.
            stop.set()
            started.set()
            seats.closed.set()
            worker.join()
        for sig, handler in previous.items():
            signal.signal(sig, handler)
    # Of every binary, once the last has ended: a whole gate's check may set the store aside, which is one.
    if keeper.kept:
        # Each says `ok` in a line as one that ran does; `gate_run.sh` leaves this beside its log.
        print(f'Kept list: {keeper.listed(output / "kept.tsv")}', flush=True)
    judged = [executable for executable, _ in library + beside if exits_by.get(executable) in (0, reads.TESTS_FAILED)]
    if judged and not stop.is_set() and (code := keeping(keeper, 0, stop)) and len(judged) == len(exits_by):
        exits_by[judged[0]] = code  # Never over an infrastructure failure's.
    spans['side'] = [{k: row[k] for k in ('kept', 'name', 'executable', 'start', 'end', 'exit', 'verdicts', 'seats')} for row in rows]
    (output / 'lanes.json').write_text(json.dumps(spans, indent=2) + '\n')
    side_seconds = sum(row['end'] - row['start'] for row in rows)
    library_seconds = spans['library']['end'] - spans['library']['start'] if 'library' in spans else 0.0
    last = max([row['end'] for row in rows] + [spans.get('library', {}).get('end', 0.0)])
    first = f", the first {rows[0]['start'] - spans['library']['start']:.1f} s after it" if rows and library else ''
    print(f"Release lanes: library {library_seconds:.1f} s; beside it {side_seconds:.1f} s over {len(rows)} "
          f"binaries{first}; both done at {last:.1f} s"
          + (f"; {sum(row['kept'] for row in rows)} tests of {sum(bool(row['kept']) for row in rows)} of them kept, not run"
             if any(row['kept'] for row in rows) else '')
          + (f"; the client last, {waited[0]:.1f} s in wait of the library's pool"
             + (f" and then {rows[-1]['seats']} wide" if rows and reads.binary_name(dict(targets)[rows[-1]['executable']]) == CLIENT
                else ', and not started') if waited else '')
          + ''.join(stays), flush=True)
    summaries = [json.loads((output / 'rondata/summary.json').read_text()) for _ in library
                 if (output / 'rondata/summary.json').is_file()]
    print(held([('lib-rondata', said['passed'] + said['failed'], said['filtered']) for said in summaries]
               + [(reads.binary_name(dict(targets)[row['executable']]), row['ran'], row['left']) for row in rows]), flush=True)
    print(reads.grown('origin/worktree-replan-pdb'), flush=True)
    try:
        gate_profile.report(output)
        if env.get('RON_GATE_SHADOW_FROM'):
            if (output / 'rondata' / scoped_shadow.FORECAST).is_file():
                trial = scoped_shadow.score(output.parent)
                print(f"Ages shadow: {trial['reason']}, predicted pass {trial['predicted_pass']}, "
                      f"actual pass {trial['actual_pass']}, inputs comparable {trial['comparable']}, "
                      f"forecast {trial['forecast_seconds']:.1f} s", flush=True)
            else:
                print('Ages shadow: no forecast recorded for this selection', flush=True)
    except (OSError, ValueError, KeyError) as error:
        # A partial diagnostic file must preserve cancellation and test exits.
        print(f'Release timing breakdown unavailable: {error}', file=sys.stderr, flush=True)
    if stop.is_set() or any(rc in (130, -signal.SIGINT, -signal.SIGTERM) for rc in exits_by.values()):
        return 130
    # No binary is lost in silence: every executable Cargo built has its exit.
    if set(exits_by) != set(stamps):
        missing = sorted(set(stamps) - set(exits_by))
        print(f"release lanes: {len(missing)} test executable(s) never ran: {missing}", flush=True)
        return 125
    exits = [exits_by[executable] for executable, _ in targets]
    # --no-run does not discover doctests. Keep Cargo responsible for them.
    doc_cpu, doc_mem, doc_limit = doctest_budget(test_threads)
    exits.append(subprocess.run(wrapper(directory, doc_mem, doc_cpu, limit=doc_limit) +
                 ['cargo', 'test', '--workspace', '--release', '--doc', '--no-fail-fast']
                 + [arg for package in exclude_packages for arg in ('--exclude', package)]
                 + ['--', f'--test-threads={min(test_threads, doc_cpu)}', *selection], cwd=ROOT, env=env).returncode)
    (output / 'exit-codes.json').write_text(json.dumps(exits)+'\n')
    # Only a test failure (101) can be forgiven by a lane. Preserve the
    # first infrastructure failure even if a test failed earlier.
    return next((rc for rc in exits if rc not in (0, 101)), 101 if 101 in exits else 0)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--release', action='store_true', required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--resource-directory', type=Path, default=DEFAULT)
    parser.add_argument('--slots', type=int, choices=(*range(1, DEFAULT_LIBRARY_SLOTS + 1), QUIET_LIBRARY_SLOTS),
                        default=DEFAULT_LIBRARY_SLOTS)
    parser.add_argument('--lend', type=int, choices=range(LENT_LIBRARY_SLOTS + 1), default=0,
                        help='seats more, asked of the host while it leaves them idle (item 5779)')
    parser.add_argument('--test-threads', type=int, default=4)
    parser.add_argument('--skip', action='append', default=[], help='exact libtest names excluded by the gate selection')
    parser.add_argument('--exclude-package', action='append', default=[],
                        help="a workspace package whose test binaries are left to the booking gate (Loop 3653)")
    parser.add_argument('--walk', choices=walks.MODES, default='off',
                        help="walk every held-out game ahead of the tests (tools/walks.py); off: each reader its own")
    parser.add_argument('--walk-dense', nargs='*', default=[], metavar='RUN',
                        help="the runs whose pins the branch moves, asked on every state; or `all`")
    parser.add_argument('--every-widening', action='store_true',
                        help="the gate leaves no widening's test out: red where the windows' reader walked one for want of a row")
    parser.add_argument('--booking', action='store_true',
                        help='a booking gate, where a verdict may be kept (tools/kept.py); a lane runs every process')
    args = parser.parse_args()
    return release(args.output.resolve(), args.resource_directory, args.slots, args.test_threads, args.skip,
                   exclude_packages=args.exclude_package, walk=args.walk, walk_dense=args.walk_dense, lend=args.lend,
                   every_widening=args.every_widening, booking=args.booking)


if __name__ == '__main__':
    sys.exit(main())
