"""The walk ahead of a gate's release tests (item 5769; DECISIONS 225 §5).

One walker (`crates/rondata/src/bin/walk.rs`) leaves a row for every held-out
game, and the tests then read rows and walk nothing (`RON_WALK_ROWS`).
`tools/isolated_tests.py` runs this between the workspace's build and its
first test. A walk that does not come to a row for every ask is `Red` with an
exit no test gives, and no test is run:

- the asks are written by the tests' own binary and counted against the
  batteries' games it says this machine has;
- the walker is the one that build left (another package's build leaves other
  bytes at the same path), under the recorder and the host's budget;
- its exit is read, and every row is held to its ask: there, of the files its
  walker says, with a body, whole or red. A red row is a game's, and its
  readers say so.
"""
import json
import os
from pathlib import Path
import re
import time

import reads

ROOT = Path(__file__).resolve().parents[1]
WALK_SOURCE = ROOT / 'crates/rondata/src/walk.rs'
ASKS_TEST = 'diff::held_all::the_asks_are_written'
# What a gate asks of the walk: every game cold and dense, or the landing's
# stride over the rows that stand. `off`: whichever reader runs walks its own.
MODES = ('off', 'landing', 'cold')
INFRASTRUCTURE = 125
DENSE = '1'
# The walk's own variables: a gate drops the shell's and says its own.
VARIABLES = ('RON_WALK_STRIDE', 'RON_WALK_ROWS', 'RON_WALK_ASKS')
# What the walker is given of the gate's environment, by name.
ENVIRONMENT = ('PATH', 'HOME', 'TMPDIR', 'USER', 'LANG', 'RON_INSTALL', 'RON_FIXTURE_AUDIT_DIR', 'RON_NO_ADMISSION')
TIMEOUT = 5400
RESERVE_MIB, LIMIT_MIB = 4096, 16384

ASKED = re.compile(r'\bASKS (\d+) of (\d+)$', re.M)  # after libtest's `test … ... `
UNASKED = re.compile(r'\bUNASKED (.*)$', re.M)
SAID = re.compile(r'^(\S+) (?:kept|[\d.]+ s: .*)$', re.M)
STRIDE = re.compile(r'^WALK STRIDE (.*)$', re.M)
TIMES = re.compile(r'([\d.]+) real\s+([\d.]+) user\s+([\d.]+) sys')


class Red(Exception):
    """The walk's own failure: its exit, and what to print."""

    def __init__(self, exit, *lines):
        super().__init__('; '.join(lines))
        self.exit, self.lines = exit, lines


def landing_stride(source=None):
    """`walk::LANDING` as an ask writes it, off the crate's own line."""
    text = Path(source or WALK_SOURCE).read_text()
    found = re.search(r'^pub const LANDING: \(i32, \[&str; \d+\]\) =\s*\((\d+), \[([^\]]*)\]\);', text, re.M)
    if not found:
        raise Red(INFRASTRUCTURE, f'{source or WALK_SOURCE} says no `LANDING` this can read')
    return f"{found[1]} on {', '.join(re.findall(r'\"(\w+)\"', found[2]))}"


def stride_of(mode):
    return DENSE if mode == 'cold' else landing_stride()


def words(mode, rows=None):
    """The walk's variables as a gate of `mode` sets them."""
    said = {'RON_WALK_STRIDE': stride_of(mode)}
    if rows is not None:
        said['RON_WALK_ROWS'] = str(rows)
    return said


def scrubbed(environ, mode):
    """`environ` less the walk's variables the shell had, plus the gate's word;
    and those dropped, as `NAME=value`."""
    env = {k: v for k, v in environ.items() if k not in VARIABLES}
    dropped = [f'{k}={environ[k]}' for k in VARIABLES if k in environ]
    return {**env, **words(mode)}, dropped


def built(artifacts):
    """The walker of Cargo's own rows (`--message-format=json`)."""
    found = {row['executable'] for row in artifacts if row.get('reason') == 'compiler-artifact'
             and row.get('executable') and row['target']['name'] == 'walk' and row['target']['kind'] == ['bin']}
    if len(found) != 1:
        raise Red(INFRASTRUCTURE, f'the workspace built {len(found)} walkers, not one')
    return Path(found.pop())


def own_last_line(log):
    """The last line of a log that is the program's: `time -l`'s begin with
    blanks and the budget's with its name."""
    lines = [line for line in Path(log).read_text(errors='replace').splitlines()
             if line.strip() and not line[0].isspace() and not line.startswith('resource budget')]
    return lines[-1] if lines else 'it said nothing'


def split(text, asked):
    """A row's `(digests, body)` where its head is `asked`'s, else None: four
    lines that name its walker and files, then the ask as it was written."""
    lines = text.split('\n', 4)
    names = [line.split(' ')[0] for line in lines[:4]]
    if len(lines) < 5 or names != ['walker', 'install', 'recording-digest', 'take-digest']:
        return None
    return (lines[:4], lines[4][len(asked):]) if lines[4].startswith(asked) else None


def fault(text, asked):
    """Why `text` is no row of `asked`, or None. A red row is one."""
    parts = split(text, asked)
    if parts is None:
        return 'its row is of another ask or walk'
    body = parts[1].splitlines()
    if body and body[-1].startswith('red '):
        return None
    if '[end]' not in body:
        return 'its row has no body'
    return None if body[-1] == 'whole' else 'its row is cut short'


class Step:
    """One gate's walk. `execute(command, log, env)` runs a command and gives
    its exit; `wrap(cpu, memory, limit, timeout)` is the budget's front."""

    def __init__(self, *, library, walker, install, rows, output, revision, slots, env, execute, wrap,
                 tests=(), judged=reads.judged, stamp=lambda path: None):
        self.library, self.walker, self.install = Path(library), Path(walker), str(install)
        self.rows, self.output, self.revision = Path(rows), Path(output), revision
        self.slots, self.env, self.execute, self.wrap = slots, env, execute, wrap
        self.judged, self.stamp, self.tests = judged, stamp, list(tests) or [ASKS_TEST]
        self.records, self.cpu, self.wall, self.walked = [], 0.0, 0.0, 0
        self.lines = []

    def say(self, line):
        self.lines.append(line)
        print(line, flush=True)

    def write_asks(self, mode):
        """`{name: its ask's text}`, each a file under `asks/`."""
        asks = self.output / 'asks'
        log, raw = self.output / 'asks.log', self.output / 'asks.rows'
        env = {**self.env, **words(mode), 'RON_WALK_ASKS': str(asks)}
        code = self.execute(self.wrap(1, 1024, 8192, 600) + reads.recorded(
            [self.library, '--ignored', '--exact', ASKS_TEST, '--nocapture', '--test-threads=1'], raw), log, env)
        if code:
            raise Red(INFRASTRUCTURE, f'the asks were not written, exit {code}: {own_last_line(log)} ({log})')
        text = log.read_text(errors='replace')
        found = {path.stem: path.read_text() for path in sorted(asks.glob('*.ask'))}
        said, unasked = ASKED.search(text), UNASKED.findall(text)
        if not said or int(said[1]) != len(found) or int(said[1]) + len(unasked) != int(said[2]):
            raise Red(INFRASTRUCTURE, f"{len(found)} asks stand and {len(unasked)} games have none, where their writer "
                      f"says {said[0] if said else 'no count'} ({log})")
        word = words(mode)['RON_WALK_STRIDE']
        for name, asked in found.items():
            if f'\nstride {word}\n' not in asked:
                raise Red(INFRASTRUCTURE, f'{name} is asked another stride than `{word}`')
        self.batteries = int(said[2])
        for one in unasked:
            self.say(f'Walk: not asked: {one}')
        code, lines = self.judged('lib-rondata', self.library, raw, self.output / 'lib-rondata-asks.tsv.gz',
                                  self.tests, env, 0)
        self.reads(code, lines)
        return found

    def reads(self, code, lines):
        for line in lines:
            self.say(line)
        if code:
            raise Red(code, 'the walk read what its list does not hold, or left no record of it')

    def walk(self, asks, into, *, keep=False):
        """A row in `into` for each of `asks`; the names it kept."""
        if not asks:
            return []
        number = len(self.records)
        log, raw = self.output / f'walk-{number}.log', self.output / f'walk-{number}.rows'
        env = {k: self.env[k] for k in ENVIRONMENT if k in self.env}
        env['MallocLargeCache'] = '0'
        into.mkdir(parents=True, exist_ok=True)
        cpu = min(self.slots, len(asks))
        command = self.wrap(cpu, RESERVE_MIB, LIMIT_MIB, TIMEOUT) + ['/usr/bin/time', '-l', *reads.recorded(
            [self.walker, '--install', self.install, '--out', into, '--threads', str(cpu),
             *(['--keep'] if keep else []), *(self.output / 'asks' / f'{name}.ask' for name in asks)], raw)]
        before, began = self.stamp(self.walker), time.monotonic()
        code = self.execute(command, log, env)
        self.wall += time.monotonic() - began
        text = log.read_text(errors='replace')
        if times := TIMES.search(text):
            self.cpu += float(times[2]) + float(times[3])
        if code:
            raise Red(INFRASTRUCTURE, f'the walker exited {code}; its last line: {own_last_line(log)} ({log})')
        if self.stamp(self.walker) != before:
            raise Red(INFRASTRUCTURE, f'{self.walker} changed under its walk')
        said = SAID.findall(text)
        wrong, fronts = [], set()
        for name, asked in asks.items():
            path = into / f'{name}.row'
            why = (f'the walker says {said.count(name)} words of it' if said.count(name) != 1 else
                   'it has no row' if not path.is_file() else fault(path.read_text(), asked))
            if why:
                wrong.append(f'{name}: {why}')
            else:
                fronts.add(tuple(split(path.read_text(), asked)[0][:2]))
        if wrong:
            more = f', and {len(wrong) - 20} more' if len(wrong) > 20 else ''
            raise Red(INFRASTRUCTURE, f"{len(wrong)} of {len(asks)} games asked have no row of this walk ({log}): "
                      + '; '.join(wrong[:20]) + more)
        if len(fronts) != 1:
            raise Red(INFRASTRUCTURE, f'the rows are of {len(fronts)} walkers or installs, not one: {sorted(fronts)}')
        self.records.append(raw)
        kept = [line.split(' ')[0] for line in text.splitlines() if line.endswith(' kept') and line.split(' ')[0] in asks]
        self.walked += len(asks) - len(kept)
        return kept

    def run(self, mode):
        """The variables the tests are to have."""
        self.output.mkdir(parents=True)
        asks = self.write_asks(mode)
        if not asks:
            self.say(f'Walk: this machine has no recording of the batteries\' {self.batteries} games: nothing walked')
            return words(mode, self.rows)
        kept = self.walk(asks, self.rows, keep=True)
        self.receipt(mode, asks, kept)
        return words(mode, self.rows)

    def receipt(self, mode, asks, kept):
        code, lines = self.judged('bin-walk', self.walker, self.records, self.output / 'bin-walk.tsv.gz', [], self.env, 0)
        self.reads(code, lines)
        red = [name for name in asks if (self.rows / f'{name}.row').read_text().splitlines()[-1].startswith('red ')]
        self.say(f"Walk: stride `{words(mode)['RON_WALK_STRIDE']}`, {len(asks)} of the batteries' {self.batteries} games "
                 f"asked: {self.walked} walked, {len(kept)} kept; {self.cpu:.0f} CPU-seconds, {self.wall:.0f} s"
                 + (f"; {len(red)} came to nothing, which their readers say: {', '.join(red)}" if red else ''))
        (self.output / 'walk.json').write_text(json.dumps(dict(
            mode=mode, stride=words(mode)['RON_WALK_STRIDE'], asked=len(asks), of=self.batteries, walked=self.walked,
            kept=len(kept), cpu=round(self.cpu, 1), wall=round(self.wall, 1), red=red), indent=2) + '\n')


def readers_said(logs, word):
    """`(exit, line)`: every test process that read rows said the stride it
    read them at, and it is the gate's word."""
    said = {}
    for log in logs:
        for stride in set(STRIDE.findall(Path(log).read_text(errors='replace'))):
            said.setdefault(stride, []).append(Path(log).name)
    others = {stride: names for stride, names in said.items() if stride != word}
    if others:
        return INFRASTRUCTURE, (f'Walk: the gate said `{word}` and ' + '; '.join(
            f'{len(names)} process(es) read rows at `{stride}` ({names[0]})' for stride, names in others.items()))
    if word not in said:
        return INFRASTRUCTURE, f'Walk: no test process said it read a row at `{word}`'
    return 0, f'Walk: {len(said[word])} test processes read rows, each at `{word}`'
