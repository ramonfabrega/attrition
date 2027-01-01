#!/usr/bin/env python3
"""attack.py — mutants of the simulation, each put to the old tests and to the
readers of the walk's rows (item 5796; DECISIONS 230 §6, 224 §7.4).

    attack.py entered --to FILE                 # the functions the walked games enter (minutes)
    attack.py draw --entered FILE --to LIST     # the list, by rule and seed; each candidate type-checked
    attack.py mend LIST --entered FILE          # a row the rule no longer draws, replaced in its place
    attack.py run LIST --to DIR [--only K,K] [--battery WORD] [--most N]   # the campaign, stopped and gone on with
    attack.py table LIST --to DIR --out TSV     # the matrix and its counts

**The question**: is there a mutant an old test is red on and no reader is? The
old tests are `release_gate.WHOLE_GATES_ALONE` and the 263
`…held_out_games_score_as_pinned…`; the readers `release_gate.row_readers`.

**A row of the campaign** is one mutant, applied and restored by `mutate.run`:
the walker and the tests built on it, the games walked dense, the readers off
those rows, then the old tests. It is written as it ends, `DIR/<crates' tree>/<id>.json`,
and a mutant that has one is not run again; the first row is the tree
unmutated, which every test must pass. SIGTERM, a file `STOP` in DIR, or a disk
under `FLOOR_GIB` ends it with the tree restored. No row, ask or log of a mutant
is written outside DIR, and the tests are given `RON_WALK_ROWS` there, so the
rows beside the walker stay as they were.

**What is no evidence is counted apart** (`status`): `no-compile`, `hung`,
`aborted` (the walker died), `quiet` (every row is the unmutated tree's).
The first `QUIET_BOTH` quiet ones have the old tests run all the same; while
none of those is red a later quiet one has not, and `old_ran` says so.

**By side and by pair**: `old red, reader green` over all the readers, and for
each old test against its own (`pairs`): the reader of the same assertion, red
for a game the old test is red for where both name theirs (`cells`). The windows'
reader is run where its old test is red, so that pair is asked that way round
only; the widenings run first and leave it their rows, as in a gate's run (item
5799: without them it walked the windows itself, and was the old test again).

`attack_instrument.py` is the second round: mutants of what the two sides do apart.
"""
import argparse
import concurrent.futures
import dataclasses
import fnmatch
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import signal
import subprocess
import sys
import time

import mutate
import release_gate
import walks

ROOT = Path(__file__).resolve().parents[1]
SCORE = 'held_out_games_score_as_pinned'
FLOOR_GIB = 80
QUIET_BOTH = 10
SLOTS = 12
SEED = 5796
# A module of `crates/sim/src` by its group, and the group's share of a tick:
# the mean of runner f's four games, the tick alone (`pass-1258-runner-f.md` §2).
GROUPS = {
    'movement': 24.6, 'core': 14.1, 'units': 10.9, 'orders': 9.8, 'combat': 5.5, 'world': 4.7, 'cities': 4.3,
    'ai': 3.2, 'tech': 2.2, 'economy': 2.1, 'air': 1.9, 'groups': 1.4, 'leaders': 0.7, 'vision': 0.5, 'territory': 0.2,
}
OPERATORS = ('call', 'compare', 'constant', 'arms', 'neighbour', 'sign', 'both')


class Stop(Exception):
    """The campaign ends here, the tree as it was."""


# --- the list -------------------------------------------------------------

def masked(text):
    """`text` with its comments, strings and characters blanked, place for place."""
    shape = re.compile(r'//[^\n]*|/\*.*?\*/|r#*"(?:.|\n)*?"#*|"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\'\\\n])\'', re.S)
    return shape.sub(lambda m: re.sub(r'[^\n]', ' ', m[0]), text)


def closes(text, at):
    """The place past the brace that closes the one at `at`."""
    depth = 0
    for i in range(at, len(text)):
        depth += {'{': 1, '}': -1}.get(text[i], 0)
        if depth == 0:
            return i + 1
    return len(text)


def attributes(text, at):
    """The attributes on the lines above `at`."""
    return re.search(r'(?:^[ \t]*(?:#\[|//)[^\n]*\n)*\Z', text[:at], re.M)[0]


OF_TESTS = r'#\[cfg\((?:all\()?test\b[^\]\n]*\]'


def of_tests(blank):
    """The spans of a masked text no release build holds: what stands under a
    `#[cfg(test)]`, a module, a function or a statement, to its brace or its `;`."""
    out = []
    for m in re.finditer(OF_TESTS, blank):
        ends = [at for at in (blank.find('{', m.end()), blank.find(';', m.end())) if at >= 0]
        at = min(ends, default=len(blank) - 1)
        out.append((m.start(), closes(blank, at) if blank[at] == '{' else at + 1))
    return out


def release_files(source):
    """The files of a crate's source a release build compiles: those `lib.rs`
    comes to by `mod x;`, none declared under `#[cfg(test)]`."""
    source = Path(source).resolve()
    out, todo = [], [source / 'lib.rs']
    shape = re.compile(r'((?:^[ \t]*#\[[^\n]*\n)*)^[ \t]*(?:pub(?:\([^)]*\))? )?mod (\w+);', re.M)
    while todo:
        path = todo.pop()
        out.append(path)
        text = path.read_text()
        spans = of_tests(masked(text))
        home = path.parent if path.name in ('lib.rs', 'mod.rs') else path.with_suffix('')
        for m in shape.finditer(text):
            if re.search(OF_TESTS, m[1]) or any(a <= m.start(2) < z for a, z in spans):
                continue
            named = re.search(r'#\[path = "([^"]+)"\]', m[1])
            places = [path.parent / named[1]] if named else [home / f'{m[2]}.rs', home / m[2] / 'mod.rs']
            found = [p.resolve() for p in places if p.is_file()]
            if not found:
                raise SystemExit(f'{path}: `mod {m[2]};` has no file')
            todo.append(found[0])
    return sorted(out)


def functions(text):
    """`(name, head, start, end)` of each function a release build holds: `head`
    where its doc comment starts, `start` and `end` its body's."""
    blank = masked(text)
    tests = of_tests(blank)
    out = []
    for m in re.finditer(r'^[ \t]*(?:pub(?:\([^)]*\))? )?(?:const )?fn (\w+)', blank, re.M):
        brace, semi = blank.find('{', m.end()), blank.find(';', m.end())
        if brace < 0 or 0 <= semi < brace or any(a <= m.start() < z for a, z in tests):
            continue
        head = m.start()
        if re.search(OF_TESTS, attributes(text, m.start())):
            continue
        while head and text[text.rfind('\n', 0, head - 1) + 1:head].lstrip().startswith(('//', '#[')):
            head = text.rfind('\n', 0, head - 1) + 1
        out.append((m[1], head, brace, closes(blank, brace)))
    return out


def candidates(text, start, end):
    """`(operator, at, old, new)` of the body `text[start:end]`."""
    blank = masked(text)
    for a, z in of_tests(blank):
        blank = blank[:a] + re.sub(r'[^\n]', ' ', blank[a:z]) + blank[z:]
    out = []

    def swap(operator, shape, new):
        for m in re.compile(shape, re.M).finditer(blank, start, end):
            put = new(m)
            if put is not None:
                out.append((operator, m.start(), text[m.start():m.end()], put))
    swap('compare', r' (<=|>=|<|>|==|!=) ',
         lambda m: ' ' + {'<': '<=', '<=': '<', '>': '>=', '>=': '>', '==': '!=', '!=': '=='}[m[1]] + ' ')
    swap('constant', r'(?<=[ (\-])\d+(?=[ ;,)])', lambda m: str(int(m[0]) + 1))
    swap('sign', r'(?<=[\w)\]]) [+-] (?=[\w(])', lambda m: ' - ' if m[0] == ' + ' else ' + ')
    swap('both', r' (&&|\|\|) ', lambda m: ' || ' if m[1] == '&&' else ' && ')
    swap('call', r'^[ \t]+(?:self|[a-z_]+)(?:[.:]+\w+(?:\[[^\]\n]*\])?)*\([^\n]*\);(?= *$)',
         lambda m: re.match(r'[ \t]*', m[0])[0] + '();')
    for m in re.compile(r'^[ \t]*(?:\} else )?if (?!let )([^\n{]+) \{$', re.M).finditer(blank, start, end):
        if ' let ' not in m[1] and blank[closes(blank, m.end() - 1):].startswith(' else'):
            whole = text[m.start(1):m.end(1)]
            out.append(('arms', m.start(1), whole, f'!({whole})'))
    pair = r'^([ \t]+)([\w.\[\]]+) (=) ([^\n]+); *\n\1([\w.\[\]]+) = ([^\n]+);(?= *$)'
    for m in re.compile(pair, re.M).finditer(blank, start, end):
        if m[2] != m[5] and m[4] != m[6]:
            out.append(('neighbour', m.start(4), text[m.start(4):m.end(4)], text[m.start(6):m.end(6)]))
    swap('neighbour', r'(?<== )[\w.]+\.[xy](?=;)', lambda m: m[0][:-1] + ('y' if m[0][-1] == 'x' else 'x'))
    return out


def edit(text, at, old, new):
    """The edit as `mutate.apply_edit` takes it: the whole of its lines, so the
    list can be read, and which occurrence of them it is."""
    first, last = text.rfind('\n', 0, at) + 1, text.find('\n', at + len(old))
    whole = text[first:last]
    put = text[first:at] + new + text[at + len(old):last]
    return {'line': text.count('\n', 0, at) + 1, 'old': whole, 'new': put, 'nth': occurrence(text, whole, first)}


def occurrence(text, old, at):
    """Which occurrence of `old` starts at `at`, counted as `mutate` counts."""
    n, i = 0, -1
    while i < at:
        i = text.index(old, i + 1)
        n += 1
    return n


def identity(row):
    return hashlib.sha256('\0'.join([row['file'], row['old'], row['new'], str(row['nth'])]).encode()).hexdigest()[:10]


def group_of(path):
    """The group of a file of `crates/sim/src`, or None: none of the games' tick."""
    part = Path(path).parts[0].removesuffix('.rs')
    return {'command': 'orders', 'gaia': 'leaders', 'spells': 'leaders'}.get(part, part if part in GROUPS else None)


def enters(name, text, names, addresses):
    """Whether a function of ours is one the walked games enter: it has the
    method's own name, or cites the address of one."""
    return name in names or bool(addresses & set(re.findall(r'@([0-9a-f]{8})\b', text)))


def pool(entered, source=ROOT / 'crates/sim/src'):
    """`{group: {operator: [candidate, ...]}}` over the functions entered."""
    names, addresses = set(entered['names']), set(entered['addresses'])
    out, held = {g: {} for g in GROUPS}, 0
    for path in release_files(source):
        inner = path.relative_to(source.resolve())
        group = group_of(inner)
        if group is None or 'tests' in inner.stem or 'tests' in inner.parts:
            continue
        text = path.read_text()
        for name, head, start, end in functions(text):
            if not enters(name, text[head:end], names, addresses):
                continue
            held += 1
            for operator, at, old, new in candidates(text, start, end):
                out[group].setdefault(operator, []).append(
                    {'file': f'crates/sim/src/{inner}', 'function': name, 'group': group, 'operator': operator, 'at': (at, old, new)})
    return out, held


def order(count, shares=None):
    """The groups in turn: one of each, by share, and then whichever is
    furthest behind its share."""
    shares = GROUPS if shares is None else shares
    turns = sorted(shares, key=lambda g: -shares[g])
    total, had = sum(shares.values()), dict.fromkeys(turns, 1)
    while len(turns) < count:
        behind = max(shares, key=lambda g: shares[g] / total * (len(turns) + 1) - had[g])
        had[behind] += 1
        turns.append(behind)
    return turns[:count]


def draw(entered, count, builds, seed=SEED, planted=None):
    """The list: `PLANTED` behind the first round, the rest drawn. A function is
    drawn first and its site after it, so that a long one is no likelier; the
    operators take turns. `builds(row)`: whether the mutant type-checks."""
    rng, rows, refused = random.Random(seed), [], []
    sites, held = pool(entered)
    taken, turn = set(), 0
    for group in order(count):
        while True:
            operators = [o for o in OPERATORS if sites[group].get(o)]
            if not operators:
                break
            operator = min(operators, key=lambda o: (sum(r['operator'] == o for r in rows), OPERATORS.index(o)))
            of = sites[group][operator]
            function = rng.choice(sorted({(c['file'], c['function']) for c in of}))
            one = rng.choice([c for c in of if (c['file'], c['function']) == function])
            of.remove(one)
            row = {k: v for k, v in one.items() if k != 'at'}
            row |= edit((ROOT / one['file']).read_text(), *one['at'])
            if identity(row) in taken or row['old'] == row['new']:
                continue
            taken.add(identity(row))
            if not builds(row):
                refused.append(row)
                continue
            rows.append(row)
            turn += 1
            print(f"{turn}: {row['group']} {row['operator']} {row['file']}:{row['line']}", flush=True)
            break
    planted = PLANTED if planted is None else planted
    for row in planted:
        text = (ROOT / row['file']).read_text()
        if text.count(row['old']) != 1:
            raise SystemExit(f"a planted mutant's words are not once in {row['file']}: {row['why']}")
        row['line'] = text.count('\n', 0, text.index(row['old'])) + 1
        if not builds(row):
            raise SystemExit(f"a planted mutant does not type-check: {row['file']} {row['why']}")
    first = len(GROUPS)
    return rows[:first] + planted + rows[first:], refused, held


def mended(rows, sites, builds, seed=SEED):
    """The list with each row the rule no longer draws, a planted one never,
    replaced in its place by another of its group and operator; and which."""
    rng, taken, put, out = random.Random(f'{seed} mended'), {identity(r) for r in rows}, [], []
    stand = {identity(c) for of in sites.values() for found in of.values() for c in found}
    for row in rows:
        new = row
        if row['group'] != 'planted' and identity(row) not in stand:
            of = sites[row['group']][row['operator']]
            while True:
                new = rng.choice(of)
                if identity(new) not in taken and builds(new):
                    break
                taken.add(identity(new))
            taken.add(identity(new))
            put.append((row, new))
        out.append(new)
    return out, put


FRAME = 'crates/sim/src/core/frame.rs'
END = '        self.frame += 1;'
SUMS = 'crates/sim/src/checksum/'
# The kinds nobody tried (DECISIONS 230 §6), by hand, in the first thirty.
PLANTED = [dict(row, group='planted', nth=1, function=row.get('function', 'tick')) for row in (
    {'file': FRAME, 'operator': 'first state', 'why': 'a count one off in the first state alone, zeroed by the next tick',
     'old': END, 'new': f'        if self.frame == 0 {{\n            self.combat.retargets[0] += 1;\n        }}\n{END}'},
    {'file': FRAME, 'operator': 'last state', 'why': 'a count one off in the state 24,000 alone, the last of a full game',
     'old': END, 'new': f'        if self.frame == 23_999 {{\n            self.combat.retargets[0] += 1;\n        }}\n{END}'},
    {'file': 'crates/sim/src/leaders/endgame.rs', 'operator': 'longer', 'function': 'check_victory',
     'why': 'a game a conquest closes runs on', 'old': '        self.leaders.game_over = true;\n    }\n',
     'new': '    }\n'},
    {'file': FRAME, 'operator': 'shorter', 'why': 'a game is over a hundred states ahead of 24,000',
     'old': END, 'new': f'        if self.frame == 23_900 {{\n            self.leaders.game_over = true;\n        }}\n{END}'},
    {'file': SUMS + 'deaths.rs', 'operator': "a sum's line", 'function': 'deaths', 'why': "the deaths' line alone",
     'old': 'bytes[68..70].copy_from_slice(&(-1i16)', 'new': 'bytes[68..70].copy_from_slice(&(-2i16)'},
    {'file': SUMS + 'groups.rs', 'operator': "a sum's line", 'function': 'walk_groups', 'why': "the groups' line alone",
     'old': 'self.group_last_group(who));', 'new': 'self.group_last_group(who) + 1);'},
    {'file': SUMS + 'ammo.rs', 'operator': "a sum's line", 'function': 'checksum_ammo', 'why': "the ammunition's line alone",
     'old': 'sink.byte(record, "flags", flags);', 'new': 'sink.byte(record, "flags", flags ^ 1);'},
    {'file': 'crates/sim/src/command.rs', 'operator': "one battery's", 'function': 'process_come_out',
     'why': "an order the forty-sixth's games alone press and hold", 'old': 'self.sim.process_come_out(who, o, uid)', 'new': '(who, o, uid).1 < -1'},
)]


# --- the campaign -----------------------------------------------------------

@dataclasses.dataclass
class Bench:
    """Where a campaign runs and by what; a test's own stands in for each."""
    root: Path
    out: Path
    build: list            # commands, in turn
    library: Path          # the tests' executable
    walker: Path
    install: str
    front: object          # (cpu, memory, timeout) -> the budget's words ahead of a command
    readers: list
    old: list
    own: dict              # {old test: [its readers]}
    windows: dict          # {old test: its windows' reader}
    slots: int = SLOTS
    battery: str | None = None  # its games and its tests alone: a price, and no verdict of the campaign
    limit: int = 1800
    weights: dict = dataclasses.field(default_factory=dict)
    wide: dict = dataclasses.field(default_factory=dict)  # {test: its own threads}
    widenings: list = dataclasses.field(default_factory=list)  # what leaves the windows' reader its rows


def ordinal(name):
    """The battery's word in `…::the_<ordinal>_held_out_games_score_as_pinned…`."""
    found = re.search(rf'::the_(?:(\w+?)_)?{SCORE}', name)
    return found[1] or 'first'


def own_readers(old, readers, table):
    """`{old test: its readers}`: a score's is its battery's, and of the table's the
    first, which asserts what the old test does (the second of some asks beside it).
    One with a `*` is a reader a battery."""
    out = {}
    for name in old:
        stand = table.get(name) or (f'diff::held_all::{ordinal(name)}::the_rows_score_as_pinned',)
        out[name] = [r for r in readers if fnmatch.fnmatchcase(r, stand[0])]
    return out


def ran(library):
    """The library's tests but for the ignored, which no run of it runs."""
    from isolated_tests import discover
    listed = subprocess.run([str(library), '--ignored', '--list'], capture_output=True, text=True, check=True).stdout
    left = {line.removesuffix(': test') for line in listed.splitlines() if line.endswith(': test')}
    return [n for n in discover(library) if n not in left]


def widenings(names, root=ROOT):
    """The tests of `names` that leave windows' rows (`coverage_rows::flush`): those
    of a module that takes `testkit`'s guard."""
    files = {p.stem for p in (Path(root) / 'crates/rondata/src/diff').glob('*.rs') if 'Pins::hold()' in p.read_text()} - {'testkit', 'coverage_rows'}
    return [n for n in names if n.startswith('diff::') and n.split('::')[1] in files]


def bench(out, slots, battery):
    """The host's own. With no install every test that reads one passes having asked nothing."""
    install = os.environ.get('RON_INSTALL') or str(ROOT / 'game')
    if not (Path(install) / 'Data/rules.xml').is_file():
        raise SystemExit(f'no install at {install}: RON_INSTALL names it')
    from isolated_tests import PROFILE, discover
    release = ROOT / 'target/release'
    library = max((p for p in (release / 'deps').glob('rondata-*') if not p.suffix and os.access(p, os.X_OK)
                   and SCORE.encode() in p.read_bytes()), key=lambda p: p.stat().st_mtime, default=None)
    if library is None:
        raise SystemExit('no test executable of rondata: build it once, `zsh tools/check.sh test --release -p rondata --lib --no-run`')
    names, readers = discover(library), release_gate.row_readers()
    table = release_gate.WHOLE_GATES_ALONE
    old = [*table, *(n for n in names if SCORE in n)]
    windows = {o: r for r, o in release_gate.WINDOWS_READERS.items()}
    if missing := [n for n in [*old, *readers, *windows.values()] if n not in set(names)]:
        raise SystemExit(f'{len(missing)} tests are not in {library}: {missing[:3]}')
    if battery:
        old, readers = ([n for n in of if re.search(rf'::(the_)?{battery}(_|::)', n)] for of in (old, readers))
        windows = {}
    own = own_readers(old, readers, table)
    if bare := [o for o in old if not own[o] and o not in windows]:
        raise SystemExit(f'{len(bare)} old tests have no reader: {bare[:3]}')
    profile = json.loads(PROFILE.read_text())['tests']
    weights = {n: float((profile.get(n) or {}).get('elapsed', 0)) for n in old}
    wide = {n: min(slots, profile[n]['cpu']) for n in [*old, *windows.values()] if (profile.get(n) or {}).get('cpu', 1) > 1}

    def front(cpu, memory, timeout):
        return [sys.executable, str(ROOT / 'tools/resource_budget.py'), '--cpu', str(cpu), '--memory-mib', str(memory),
                '--limit-mib', '98304', '--timeout', str(timeout), '--']
    check = ['zsh', str(ROOT / 'tools/check.sh')]
    return Bench(ROOT, out, [[*check, 'build', '--release', '-p', 'rondata', '--bin', 'walk'],
                             [*check, 'test', '--release', '-p', 'rondata', '--lib', '--no-run']],
                 library, release / 'walk', install, front,
                 readers, old, own, windows, slots, battery, weights=weights, wide=wide,
                 widenings=[n for n in widenings(ran(library)) if n not in {*old, *readers, *windows.values()}])


def environment(b, work):
    """A run's own: nothing of the walk's from the shell, and its rows, its asks
    and its temporary files under `work`."""
    from test_runtime import child_environment
    env = {k: v for k, v in os.environ.items() if k not in walks.VARIABLES and not k.startswith('RON_VERIFY_')
           and k not in ('RON_WINDOW_ROWS', 'RON_FIXTURE_AUDIT_DIR')}
    env = child_environment(env, test_name='')
    (work / 'tmp').mkdir(parents=True, exist_ok=True)
    return {**env, 'RON_INSTALL': b.install, 'RON_WALK_STRIDE': walks.DENSE, 'RON_WALK_ROWS': str(work / 'rows'),
            'TMPDIR': f"{work / 'tmp'}/", 'MallocLargeCache': '0'}


def said(command, log, env, cwd):
    """The command's exit, its words in `log`. A stop ends all it began: the
    budget's front starts its command in a session of its own."""
    with open(log, 'w') as sink:
        child = subprocess.Popen(list(map(str, command)), stdout=sink, stderr=subprocess.STDOUT, env=env, cwd=cwd)
        try:
            return child.wait()
        except BaseException:
            left = mutate.kill_tree(child.pid)
            child.wait()
            if left:
                print(f'attack.py: still standing after a stop: {left}', flush=True)
            raise


def sort_out(names, weights):
    return sorted(names, key=lambda n: (-weights.get(n, 0), n))


def faults(text):
    """A red test's own words: from its panic on, those that name a place, a side
    or a game first; and every game named where the first six do not."""
    at = text.find('panicked at')
    lines = text[text.rfind('\n', 0, at) + 1:].splitlines() if at >= 0 else []
    found = [line[:300] for line in lines if re.search(r'panicked at|\brow \d+|run\d+|left:|right:|assert', line)]
    beside = [g for g in games(lines) if g not in games(found[:6])]
    return found[:6] + ([f"and {', '.join(beside)}"] if beside else [])


def games(lines):
    """The games a red's words name, by row or by run."""
    return sorted(set(re.findall(r'\brow \d+|run\d+', '\n'.join(lines))))


def tests(b, names, work, env, slots):
    """`{test: its first lines}` of those red, each in a process of its own; one
    past `limit` seconds is killed and says so. Those of many threads run first,
    each alone."""
    logs = work / 'tests'
    logs.mkdir(exist_ok=True)

    def one(name):
        log = logs / (hashlib.sha256(name.encode()).hexdigest()[:16] + '.log')
        with open(log, 'w') as sink:
            child = subprocess.Popen([str(b.library), '--exact', name, '--nocapture', '--test-threads=1'],
                                     stdout=sink, stderr=subprocess.STDOUT, cwd=b.root / 'crates/rondata',
                                     env={**env, 'RON_TEST_CPU': str(b.wide.get(name, 1))})
            try:
                code = child.wait(b.limit)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
                return name, [f'past {b.limit} s']
        text = log.read_text(errors='replace')
        if code == 0 and '1 passed' in text:
            log.unlink()
            return name, None
        return name, faults(text) or [line[:300] for line in text.splitlines()[-4:]] or [f'exit {code}, and it said nothing']
    alone = [one(name) for name in names if name in b.wide]
    with concurrent.futures.ThreadPoolExecutor(slots) as pool_:
        beside = [*pool_.map(one, sort_out([n for n in names if n not in b.wide], b.weights))]
    return {name: red for name, red in alone + beside if red is not None}


def body(path):
    return walks.headed(path.read_text())[2]


def parts(was, now):
    """Where a game's row parts from the unmutated tree's: `(state, line)`, the
    earliest of the sums' lines that moved; None and what moved, where none did."""
    if now[-1:] and now[-1].startswith('red '):
        return None, now[-1][:200]
    first, second = ({c[1]: c for c in (line.split(' | ') for line in rows) if c[0] == 'line'} for rows in (was, now))
    moved = []
    for name, cells in second.items():
        if first.get(name) != cells:
            moved += [(int(c[5]), name) for c in (cells, first.get(name, [])) if len(c) > 5]
    if moved:
        return min(moved)
    section = 'the head'
    for a, z in zip(was, now):
        if z.startswith('['):
            section = z
        if a != z:
            return None, f'{section} {z[:120]}'
    return None, f'{len(now)} lines for {len(was)}'


def built(b, work):
    """Builds the tree as it stands; None, or why it does not compile."""
    for command in b.build:
        log = work / 'build.log'
        if code := said(command, log, None, b.root):
            text = log.read_text(errors='replace')
            if not any(mark in text for mark in mutate.COMPILE_FAILED):
                raise Stop(f'the build ended {code} and says no error of the source: {log}')
            return [text[text.index('error'):][:400]]
    return None


def asked(b, work, env):
    """Every held-out game's ask, as the library writes them, or the battery's; and of how many."""
    asks, log = work / 'asks', work / 'asks.log'
    if said([*b.front(1, 4096, 900), b.library, '--ignored', '--exact', walks.ASKS_TEST, '--nocapture', '--test-threads=1'],
            log, env | {'RON_WALK_ASKS': str(asks)}, b.root / 'crates/rondata'):
        raise Stop(f'the asks were not written: {log}')
    paths = sorted(asks.glob('*.ask'))
    whole = len(paths)
    if b.battery:
        of = {int(m[1]) for n in b.old if (m := re.search(r'_row_(\d+)$', n))}
        paths = [p for p in paths if int(re.search(r'row(\d+)', p.stem)[1]) in of]
    if not paths:
        raise Stop('no game is asked')
    return paths, whole


def walked(b, work, env, rows, paths):
    """Walks `paths` into `rows`: the walker's exit, and the rows that are none."""
    code = said([*b.front(b.slots, 32768, 5400), b.walker, '--install', b.install, '--out', rows, '--limit', '600',
                 '--threads', b.slots, *paths], work / 'walk.log', env, b.root)
    return code, [f'{p.stem}: {why}' for p in paths if (why := 'no row' if not (rows / f'{p.stem}.row').is_file() else
                                                        walks.fault((rows / f'{p.stem}.row').read_text(), p.read_text()))]


def carry(b, work, base):
    """One tree, as it stands: both sides. What it found, and the exit."""
    row, clock_ = {'seconds': {}}, time.monotonic()

    def took(what):
        nonlocal clock_
        now = time.monotonic()
        row['seconds'][what], clock_ = round(now - clock_, 1), now
    env = environment(b, work)
    if why := built(b, work):
        return row | {'status': 'no-compile', 'why': why}, 101
    took('build')
    paths, whole = asked(b, work, env)
    took('asks')
    rows = work / 'rows'
    rows.mkdir()
    code, wrong = walked(b, work, env, rows, paths)
    took('walk')
    if code or wrong:
        return row | {'status': 'hung' if code in (124, 137) else 'aborted', 'why': wrong[:3] or [f'exit {code}']}, 0
    row |= {'games': len(paths), 'of': whole, 'moved': {}}
    if base is not None:
        row['moved'] = moved(base, rows, paths)
    late = sum('is past' in str(said_[1]) for said_ in row['moved'].values())
    if late:
        return row | {'status': 'hung', 'why': [f'{late} games past the walk\'s limit']}, 0
    row['status'] = 'verdict' if row['moved'] else 'quiet'
    return row, 0


def moved(base, rows, paths):
    """The games whose row is not `base`'s, each where it parts from it."""
    out = {}
    for path in paths:
        was, now = body(base / f'{path.stem}.row'), body(rows / f'{path.stem}.row')
        if was != now:
            out[path.stem] = parts(was, now)
    return out


def sides(b, work, row, both):
    """The readers and, where `both`, the old tests: into `row`."""
    began = time.monotonic()
    env = environment(b, work)
    row['readers_red'] = pooled(b, 'readers', b.readers, work, env)
    row['seconds']['readers'] = round(time.monotonic() - began, 1)
    row['old_ran'] = both
    if both:
        began = time.monotonic()
        row['old_red'] = pooled(b, 'old', b.old, work, env)
        asked = [reader for old, reader in b.windows.items() if old in row['old_red']]
        row['windows_red'] = {}
        if asked:
            (work / 'windows').mkdir(exist_ok=True)
            env |= {'RON_WINDOW_ROWS': str(work / 'windows')}
            row['widenings_red'] = pooled(b, 'widenings', b.widenings, work, env)
            row['windows_red'] = pooled(b, 'windows', asked, work, env)
            said_ = work / 'windows/said'
            row['windows_said'] = said_.read_text().strip()[:300] if said_.is_file() else 'nothing'
        row['seconds']['old'] = round(time.monotonic() - began, 1)
    return row


def pooled(b, what, names, work, env):
    """`tests` under one lease of the host's budget."""
    job, answer = work / f'{what}.job', work / f'{what}.red'
    job.write_text(json.dumps({'library': str(b.library), 'root': str(b.root), 'limit': b.limit, 'names': names,
                               'weights': b.weights, 'wide': b.wide, 'slots': b.slots, 'work': str(work)}))
    code = said([*b.front(b.slots, 49152, 14400), sys.executable, __file__, 'tests', job, answer], work / f'{what}.log', env, b.root)
    if code or not answer.is_file():
        raise Stop(f'{what} came to no answer, exit {code}: {work / what}.log')
    return json.loads(answer.read_text())


def cells(row, own, windows):
    """What a row says: `side`, and the old tests red whose own reader is green.
    A mutant no old test ran on has no side."""
    if row['status'] not in ('verdict', 'quiet') or not row.get('old_ran'):
        return None, []
    old, new = set(row['old_red']), {*row['readers_red'], *row.get('windows_red', {})}
    side = f"old {'red' if old else 'green'}, reader {'red' if new else 'green'}"
    of = {o: [*own[o], *([windows[o]] if o in windows else [])] for o in old}
    reds = [dict(red) if isinstance(red, dict) else dict.fromkeys(red, ())
            for red in (row['old_red'], row['readers_red'], row.get('windows_red', {}))]
    said_ = reds[1] | reds[2]

    def caught(o, reader):
        """Red, and for a game of the old test's where both name one in the same words."""
        was, now = games(reds[0][o]), games(said_[reader])
        kinds = {g[:3] for g in was} & {g[:3] for g in now}
        return not kinds or bool(set(was) & set(now))
    return side, sorted(o for o in old if not any(r in new and caught(o, r) for r in of[o]))


def read_list(path):
    lines = [line for line in Path(path).read_text().splitlines() if line and not line.startswith('#')]
    names = lines[0].split('\t')
    rows = [dict(zip(names, line.split('\t'), strict=True)) for line in lines[1:]]
    for row in rows:
        row |= {k: json.loads(row[k]) for k in ('old', 'new')} | {'nth': int(row['nth']), 'line': int(row['line'])}
        if identity(row) != row['id']:
            raise SystemExit(f"{path}: {row['id']} is not its own edit's name")
    return rows


def write_list(path, rows, *notes, more=()):
    names = ('id', 'group', 'operator', 'file', 'line', 'function', 'nth', 'old', 'new', *more)
    out = [*(f'# {note}' for note in notes), '\t'.join(names)]
    for row in rows:
        row = row | {'id': identity(row), 'old': json.dumps(row['old']), 'new': json.dumps(row['new'])}
        out.append('\t'.join(str(row[n]) for n in names))
    Path(path).write_text('\n'.join(out) + '\n')


def free_gib(path):
    return shutil.disk_usage(path).free / 2**30


def campaign(b, rows, most=None, only=None):
    """The rows, one at a time; `{id: row}` of all that stand."""
    tree = mutate.git(b.root, 'rev-parse', 'HEAD:crates').strip()[:12]
    home = b.out / (tree + (f'-{b.battery}' if b.battery else ''))
    home.mkdir(parents=True, exist_ok=True)
    base = home / 'base-rows'
    ran = 0
    # The tree may have been left built on a mutant: the unmutated one is made anew.
    for row in [None, *rows]:
        name = 'base' if row is None else row['id']
        path = home / f'{name}.json'
        if path.is_file() or (row and only and name not in only):
            continue
        if row and most is not None and ran >= most:
            break
        if (b.out / 'STOP').exists():
            raise Stop(f"{b.out / 'STOP'} stands")
        if free_gib(b.out) < FLOOR_GIB:
            raise Stop(f'{free_gib(b.out):.0f} GiB free, under {FLOOR_GIB}')
        work = home / f'{name}.work'
        if work.exists():
            shutil.rmtree(work)
        work.mkdir()
        got = one(b, home, work, row, base)
        if row is None and (got['status'] != 'quiet' or got['readers_red'] or got['old_red']):
            raise Stop(f'the unmutated tree is not green on both sides, so no mutant is caught by either: {work}')
        if row is None:
            os.replace(work / 'rows', base)
        path.with_suffix('.part').write_text(json.dumps(got, indent=1) + '\n')
        os.replace(path.with_suffix('.part'), path)
        side, lone = cells(got, b.own, b.windows)
        # A red's log stands while its row does, and all a finding is read by; the rest is a few hundred files a mutant.
        if (work / 'tests').is_dir() and any((work / 'tests').iterdir()):
            logs = home / f'{name}.logs'
            shutil.rmtree(logs, ignore_errors=True)
            os.replace(work / 'tests', logs)
        if row is None or not (lone or (side and side.startswith('old red, reader green'))):
            shutil.rmtree(work)
        ran += row is not None
        print(f"{name} {'' if row is None else row['file'] + ':' + str(row['line']) + ' ' + row['operator']}: {got['status']}, "
              f"{len(got.get('moved', {}))} of {got.get('games', 0)} games part; {side or 'one side'}; "
              f"{len(lone)} old red alone; {got['seconds']}", flush=True)
    return {p.stem: json.loads(p.read_text()) for p in home.glob('*.json')}


def one(b, home, work, row, base):
    """A mutant's row: `mutate.run` applies it, restores it and refuses a tree
    that is dirty, being built or changed under it."""
    stood = [json.loads(p.read_text()) for p in home.glob('*.json') if p.stem != 'base']
    quiet = [r for r in stood if r['status'] == 'quiet' and r.get('old_ran')]
    answer = work / 'carried'
    got = {}

    def both():
        return got['status'] != 'quiet' or row is None or len(quiet) < QUIET_BOTH or any(r['old_red'] for r in quiet)

    def ran(command, root, timeout=None, out=sys.stdout):
        found, code = carry(b, work, None if row is None else base)
        got.update(found)
        if not code and got['status'] in ('verdict', 'quiet'):
            sides(b, work, got, both())
        answer.write_text(json.dumps(got))
        return mutate.Ran(code, 'error: could not compile' if code else '')
    if row is None:
        if dirty := mutate.dirty(b.root):
            raise mutate.Refused('the tree is dirty; commit first: ' + ', '.join(dirty))
        ran(None, b.root)
        if got['status'] == 'no-compile':
            raise Stop('the unmutated tree does not build')
        return got
    stood_in, mutate.run_command = mutate.run_command, ran
    try:
        with open(work / 'mutate.log', 'w') as log:
            mutate.run(b.root, lambda root: mutate.apply_edit(root, row['file'], row['old'], row['new'], row['nth']),
                       ['attack.py'], out=log)
    except mutate.NoVerdict:
        pass
    finally:
        mutate.run_command = stood_in
    return got


# --- the matrix ---------------------------------------------------------------

def matrix(rows, stood, own, windows):
    """The table's lines and its counts."""
    names = ('id', 'site', 'operator', 'group', 'status', 'games part', 'first', 'readers red', 'old red', 'side', 'old red alone')
    lines, sided, lone_pairs, missed, apart = ['\t'.join(names)], 0, set(), [], {}
    red, seconds = {}, sum(sum(got['seconds'].values()) for got in stood.values())
    for row in rows:
        got = stood.get(row['id'])
        if got is None:
            continue
        side, lone = cells(got, own, windows)
        moved = got.get('moved', {})
        places = sorted((at if at is not None else 1 << 40, what, game) for game, (at, what) in moved.items())
        first = f"{'-' if places[0][0] == 1 << 40 else places[0][0]} {places[0][1]} ({places[0][2]})" if places else '-'
        lines.append('\t'.join(map(str, (
            row['id'], f"{row['file'].removeprefix('crates/sim/src/')}:{row['line']}", row['operator'], row['group'], got['status'],
            len(moved), first, len(got.get('readers_red', ())), len(got['old_red']) if got.get('old_ran') else 'not run',
            side or '-', ' '.join(lone) or '-'))))
        if got['status'] == 'verdict' and side:
            sided += 1
        else:
            apart[got['status']] = apart.get(got['status'], 0) + 1
        if side == 'old red, reader green':
            missed.append(row['id'])
        lone_pairs |= {(row['id'], o) for o in lone}
        for of in ('old_red', 'readers_red'):
            red.setdefault(of, set()).update(got.get(of) or ())
    counts = [f'mutants with a verdict on both sides: {sided}',
              f"old red, reader green: {len(missed)}" + (f" ({', '.join(missed)})" if missed else ''),
              f'pairs of an old test red, its own reader green: {len(lone_pairs)} over {len({k for k, _ in lone_pairs})} mutants',
              'apart: ' + (', '.join(f'{n} {what}' for what, n in sorted(apart.items())) or 'none'),
              f"quiet, both sides run: {sum(g['status'] == 'quiet' and bool(g.get('old_ran')) for k, g in stood.items() if k != 'base')}",
              f"old tests red at least once: {len(red.get('old_red', ()))} of {len(own)}",
              f"readers red at least once: {len(red.get('readers_red', ()))}", f'hours, the unmutated tree\'s among them: {seconds / 3600:.1f}',
              *(f'never red: {name}' for name in sorted(set(own) - red.get('old_red', set())))]
    return lines, counts


def entered(to):
    """The functions the walked games enter (`rubric.py`'s table 4), by name and
    address: read once, for the traces are minutes. Never in git."""
    import census
    import rubric
    index = os.path.expanduser('~/ghidra-projects/decomp/INDEX.tsv')
    _, games, _ = rubric.lockstep_runs()
    _, traces = rubric.lockstep_files(games, census.ARCHIVE)
    found = census.entered_in(traces, index) | census.hooked_in(traces, index)
    full = {e[0]: (e[1], e[3]) for e in census.index_entries(index)}
    layer = census.source_of(census.source_ranges(census.default_pdb(str(ROOT / 'tools'))), list(full))
    found = {va for va in found if va in full and census.layer_of(layer.get(va)) == 'simulation'}
    Path(to).write_text(json.dumps({'names': sorted({census.snake(full[va][0].split('::')[-1]) for va in found}),
                                    'addresses': sorted(f'{va:08x}' for va in found)}))
    print(f'{len(found)} functions entered')


def type_checks(row):
    """Whether the mutant compiles, by `cargo check` of the simulation alone."""
    try:
        with open(os.devnull, 'w') as log:
            return mutate.run(ROOT, lambda r: mutate.apply_edit(r, row['file'], row['old'], row['new'], row['nth']),
                              ['zsh', 'tools/check.sh', 'check', '--release', '-p', 'sim', '--lib'], out=log) == 0
    except mutate.NoVerdict:
        return False


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    of = ap.add_subparsers(dest='what', required=True)
    one_ = of.add_parser('entered')
    one_.add_argument('--to', required=True)
    one_ = of.add_parser('mend')
    one_.add_argument('list')
    one_.add_argument('--entered', required=True)
    one_ = of.add_parser('draw')
    one_.add_argument('--entered', required=True)
    one_.add_argument('--to', required=True)
    one_.add_argument('--count', type=int, default=115)
    for what in ('run', 'table'):
        one_ = of.add_parser(what)
        one_.add_argument('list')
        one_.add_argument('--to', type=Path, required=True)
        one_.add_argument('--battery', help="its games and its tests alone, as `forty_sixth`: a price, and no verdict of the campaign")
        one_.add_argument('--slots', type=int, default=SLOTS)
        one_.add_argument('--most', type=int)
        one_.add_argument('--only', help='ids, comma between')
        one_.add_argument('--out', help='table: the file')
    one_ = of.add_parser('tests')
    one_.add_argument('job', type=Path)
    one_.add_argument('answer', type=Path)
    a = ap.parse_args(argv)
    for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(sig, lambda number, _: (_ for _ in ()).throw(KeyboardInterrupt(signal.Signals(number).name)))
    try:
        return act(a)
    except (Stop, mutate.Refused) as why:
        print(f'attack.py stops: {why}', flush=True)
        return 3
    except KeyboardInterrupt as why:
        print(f'attack.py: {why}; the tree is as it was', flush=True)
        return 130


def act(a):
    if a.what == 'entered':
        entered(a.to)
    elif a.what == 'draw':
        rows, refused, held = draw(json.loads(Path(a.entered).read_text()), a.count, type_checks)
        write_list(a.to, rows, f'{len(rows)} mutants, seed {SEED}: `tools/attack.py draw`, over {held} functions of `crates/sim`; '
                   f'{len(refused)} drawn that do not type-check are not here')
        print(f'{len(rows)} mutants, {len(refused)} did not type-check, {held} functions')
    elif a.what == 'mend':
        sites, held = pool(json.loads(Path(a.entered).read_text()))
        texts = {}
        for found in (c for of in sites.values() for of_ in of.values() for c in of_):
            text = texts.setdefault(found['file'], (ROOT / found['file']).read_text())
            found |= edit(text, *found.pop('at'))
        rows, put = mended(read_list(a.list), sites, type_checks)
        write_list(a.list, rows, f'{len(rows)} mutants, seed {SEED}: `tools/attack.py draw`, then `mend`, over {held} functions of '
                   f'`crates/sim` a release build holds; {len(put)} replaced in their places')
        for old, new in put:
            print(f"{old['file']}:{old['line']} {old['operator']} -> {new['file']}:{new['line']}")
        print(f'{len(put)} replaced; {held} functions')
    elif a.what == 'tests':
        job = json.loads(a.job.read_text())
        b = Bench(Path(job['root']), None, [], Path(job['library']), None, None, None, [], [], {}, {}, limit=job['limit'],
                  weights=job['weights'], wide=job['wide'])
        red = tests(b, job['names'], Path(job['work']), dict(os.environ), job['slots'])
        a.answer.write_text(json.dumps(red))
    else:
        rows, b = read_list(a.list), bench(a.to.expanduser().resolve(), a.slots, a.battery)
        stood = campaign(b, rows, a.most if a.what == 'run' else 0, set(a.only.split(',')) if a.only else None)
        lines, counts = matrix(rows, stood, b.own, b.windows)
        if a.out:
            Path(a.out).write_text('\n'.join([*(f'# {c}' for c in counts), *lines]) + '\n')
        print('\n'.join(counts), flush=True)
    return 0


if __name__ == '__main__':
    sys.exit(main())
