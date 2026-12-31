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

**A kept row is checked** (DECISIONS 223 §4.1, 225 §2): a whole gate walks
every game into a directory of its own and holds each row to the one that
stood; a landing's walks eight kept ones again, drawn by the commit's hash. A
row that differs under one head says that the head misses an input, so no row
beside it is to be trusted: all that stood are set aside and the gate is red
(`DRIFT`). **And no row of a walk that ended red is kept**: those the step left
or walked again are set aside, or the next gate would be green on them.
"""
import hashlib
import itertools
import json
import os
from pathlib import Path
import re
import shutil
import time

import reads

ROOT = Path(__file__).resolve().parents[1]
WALK_SOURCE = ROOT / 'crates/rondata/src/walk.rs'
ASKS_TEST = 'diff::held_all::the_asks_are_written'
# What a gate asks of the walk: every game cold and dense, or the landing's
# stride over the rows that stand. `off`: whichever reader runs walks its own.
MODES = ('off', 'landing', 'cold')
INFRASTRUCTURE = 125
# A kept row is not what its walk says again: an exit no test gives.
DRIFT = 103
AGAIN = 8
DENSE = '1'
# The walk's own variables: a gate drops the shell's and says its own.
VARIABLES = ('RON_WALK_STRIDE', 'RON_WALK_ROWS', 'RON_WALK_ASKS', 'RON_WALK_DENSE', 'RON_WALK_SAID')
# What the walker is given of the gate's environment, by name.
ENVIRONMENT = ('PATH', 'HOME', 'TMPDIR', 'USER', 'LANG', 'RON_INSTALL', 'RON_FIXTURE_AUDIT_DIR', 'RON_NO_ADMISSION')
TIMEOUT = 5400
RESERVE_MIB, LIMIT_MIB = 4096, 16384

ASKED = re.compile(r'\bASKS (\d+) of (\d+)$', re.M)  # after libtest's `test … ... `
WALKED = re.compile(r'^(\S+) [\d.]+ s: ', re.M)  # `SAID` of one not kept.
UNASKED = re.compile(r'\bUNASKED (.*)$', re.M)
SAID = re.compile(r'^(\S+) (?:kept|[\d.]+ s: .*)$', re.M)
STRIDE = re.compile(r'^WALK STRIDE (.*)$', re.M)
PARTINGS = "the walk's partings are not asked"  # `Held::enters`, off sampled rows.
PUT_BACK = re.compile(r'[0-9a-f]{24}-\d+\.said\Z')  # By its unit's name, `kept.unit`.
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


def words(mode, rows=None, dense=()):
    """The walk's variables as a gate of `mode` sets them. `dense`: the runs whose
    pins the branch moves, or `all`; a game whose pin parts and one with none the
    asks' writer asks dense itself."""
    said = {'RON_WALK_STRIDE': stride_of(mode)}
    if dense and mode != 'cold':
        said['RON_WALK_DENSE'] = ','.join(dense)
    if rows is not None:
        said['RON_WALK_ROWS'] = str(rows)
    return said


def scrubbed(environ, mode, dense=()):
    """`environ` less the walk's variables the shell had, plus the gate's word;
    and those dropped, as `NAME=value`."""
    env = {k: v for k, v in environ.items() if k not in VARIABLES}
    dropped = [f'{k}={environ[k]}' for k in VARIABLES if k in environ]
    return {**env, **words(mode, dense=dense)}, dropped


def built(artifacts):
    """The walker of Cargo's own rows (`--message-format=json`)."""
    found = {row['executable'] for row in artifacts if row.get('reason') == 'compiler-artifact'
             and row.get('executable') and row['target']['name'] == 'walk' and row['target']['kind'] == ['bin']}
    if len(found) != 1:
        raise Red(INFRASTRUCTURE, f'the workspace built {len(found)} walkers, not one')
    return Path(found.pop())


def own_last_line(log):
    """The last line of a log that is the program's: `time -l`'s begin with
    blanks or its name, and the budget's with its own."""
    lines = [line for line in Path(log).read_text(errors='replace').splitlines()
             if line.strip() and not line[0].isspace() and not line.startswith(('resource budget', 'time: '))]
    return lines[-1] if lines else 'it said nothing'


def split(text, asked):
    """A row's `(digests, body)` where its head is `asked`'s, or `asked`'s but
    dense (`walk::answer`), else None: four lines that name its walker and files,
    then the ask as it was written."""
    lines = text.split('\n', 4)
    names = [line.split(' ')[0] for line in lines[:4]]
    if len(lines) < 5 or names != ['walker', 'install', 'recording-digest', 'take-digest']:
        return None
    for one in (asked, dense_of(asked)):
        if lines[4].startswith(one):
            return lines[:4], lines[4][len(one):]
    return None


def dense_of(asked):
    return re.sub(r'^stride .*$', f'stride {DENSE}', asked, count=1, flags=re.M)


def apart(text):
    """The lines of a row's sums that part: `{name: the first state of it}`."""
    cells = [line.split(' | ') for line in text.splitlines()]
    return {c[1]: int(c[5]) for c in cells if c[0] == 'line' and len(c) > 5}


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


def sampled(body, every, names):
    """A dense row's lines as a walk that compared the lines `names` on every
    `every`-th state, the first and the last, would have left them. Of a first
    parting on a state inside a dense run the values are in no row: `?`."""
    cells = [line.split(' | ') for line in body]
    states = next((int(c[1]) for c in cells if c[0] == 'states'), 0)
    due = [s for s in range(states) if s % every == 0 or s == states - 1]
    runs = {}
    for name in names:
        own = [(int(c[2]), int(c[3])) for c in cells if c[0] == 'apart' and c[1] == name]
        runs[name] = []  # The compared states it is apart on, those side by side together.
        for place, s in enumerate(due):
            if any(a <= s <= z for a, z in own):
                if runs[name] and runs[name][-1][-1] == place - 1:
                    runs[name][-1].append(place)
                else:
                    runs[name].append([place])
    out, said = [], set()
    for line, c in zip(body, cells):
        name = c[1] if len(c) > 1 else None
        if c[0] == 'line' and name in runs:
            off = sum(map(len, runs[name]))
            c = ['line', name, str(every), str(len(due)), str(len(due) - off)] + c[5:]
            if off:
                first = str(due[runs[name][0][0]])
                c = c[:5] + [first] + (c[6:8] if c[5] == first else ['?', '?'])
            else:
                c = c[:5]
            out.append(' | '.join(c))
        elif c[0] == 'apart' and name in runs:
            if name not in said:
                said.add(name)
                out += [f'apart | {name} | {due[run[0]]} | {due[run[-1]]}' for run in runs[name]]
        else:
            out.append(line)
    return out


def headed(text):
    """A row's `(head less its stride, stride, body)`, as lines."""
    lines = text.splitlines()
    at = next((i for i, line in enumerate(lines) if line.startswith(('[', 'red '))), len(lines))
    stride = next((line[7:] for line in lines[:at] if line.startswith('stride ')), None)
    return [line for line in lines[:at] if not line.startswith('stride ')], stride, lines[at:]


def differs(kept, again):
    """Where the row that stood is not what its walk says again: None where
    they are one, or where what stood was another walk's or red and so stood
    for nothing. Of two strides the dense one is read as the other's."""
    (head, stride, one), (other, second, two) = headed(kept), headed(again)
    if head != other or one[-1:] != ['whole']:
        return None
    if stride != second:
        if DENSE not in (stride, second):
            return f'strides `{stride}` and `{second}`'
        every, names = (second if stride == DENSE else stride).split(' on ')
        one, two = (sampled(body, int(every), names.split(', ')) if of == DENSE else body
                    for of, body in ((stride, one), (second, two)))
    for a, b in itertools.zip_longest(one, two, fillvalue='nothing'):
        x, y = a.split(' | '), b.split(' | ')
        if len(x) != len(y) or any(m != n and '?' not in (m, n) for m, n in zip(x, y)):
            return f'it stood as `{a}`, and walked again it is `{b}`'
    return None


def drawn(names, revision, count=AGAIN):
    """`count` of the kept rows, the commit's own eight."""
    return sorted(names, key=lambda name: hashlib.sha256(f'{revision}:{name}'.encode()).digest())[:count]


class Step:
    """One gate's walk. `execute(command, log, env)` runs a command and gives
    its exit; `wrap(cpu, memory, limit, timeout)` is the budget's front."""

    def __init__(self, *, library, walker, install, rows, output, revision, slots, env, execute, wrap,
                 dense=(), tests=(), judged=reads.judged, stamp=lambda path: None):
        self.library, self.walker, self.install = Path(library), Path(walker), str(install)
        self.rows, self.output, self.revision = Path(rows), Path(output), revision
        self.slots, self.env, self.execute, self.wrap = slots, env, execute, wrap
        self.judged, self.stamp, self.tests = judged, stamp, list(tests) or [ASKS_TEST]
        self.dense = tuple(dense)
        self.records, self.cpu, self.wall, self.walked = [], 0.0, 0.0, 0
        self.lines, self.said_walked = [], set()

    def say(self, line):
        self.lines.append(line)
        print(line, flush=True)

    def files(self, what, made=False):
        """Where this gate's asks stand, beside the rows, where the reads' list
        has them: gone, but for one `made`. The rows' heads repeat them."""
        path = self.rows.with_name(f'{self.rows.name}-{what}')
        if not made and path.exists():
            shutil.rmtree(path)
        return path

    def write_asks(self, mode):
        """`{name: its ask's text}`, each a file."""
        asks = self.files('asks')
        log, raw = self.output / 'asks.log', self.output / 'asks.rows'
        env = {**self.env, **words(mode, dense=self.dense), 'RON_WALK_ASKS': str(asks)}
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
        open_rows = []
        for name, asked in found.items():
            if f'\nstride {word}\n' in asked:
                if {'all', name.split('-')[-1]} & set(self.dense) and word != DENSE:
                    raise Red(INFRASTRUCTURE, f'{name} is asked `{word}`, and the branch moves its pin')
            elif asked == dense_of(asked):
                open_rows.append(name)
            else:
                raise Red(INFRASTRUCTURE, f'{name} is asked another stride than `{word}`')
        if open_rows:
            self.say(f"Walk: asked dense, a pin that moves, parts or is none: {len(open_rows)}: {', '.join(open_rows[:20])}")
        bare = [name for name, asked in found.items() if '\ntake none\n' in asked]
        if bare:
            self.say(f"Walk: asked with no take, so no sums are scored: {len(bare)}: {', '.join(bare)}")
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

    def walk(self, asks, into, *, keep=False, of='asks'):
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
             *(['--keep'] if keep else []), *(self.files(of, made=True) / f'{name}.ask' for name in asks)], raw)]
        before, began = self.stamp(self.walker), time.monotonic()
        code = self.execute(command, log, env)
        self.wall += time.monotonic() - began
        text = log.read_text(errors='replace')
        self.said_walked |= set(WALKED.findall(text))
        if times := TIMES.search(text):
            self.cpu += float(times[2]) + float(times[3])
        if code:
            killed = ', killed by a signal' if re.search(r'^time: signal|terminated abnormally', text, re.M) else ''
            raise Red(INFRASTRUCTURE, f'the walker exited {code}{killed}; its last line: {own_last_line(log)} ({log})')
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
        return kept

    def run(self, mode):
        """The variables the tests are to have."""
        self.output.mkdir(parents=True)
        asks = self.write_asks(mode)
        if not asks:
            self.say(f'Walk: this machine has no recording of the batteries\' {self.batteries} games: nothing walked')
            return words(mode, self.rows, self.dense)
        stood = self.standing(asks)
        try:
            if mode == 'cold':
                kept, checked = [], self.cold(asks)
            else:
                kept = self.walk(asks, self.rows, keep=True)
                checked = self.again({name: asks[name] for name in drawn(kept, self.revision)})
                self.parted(asks)
            self.walked = len(asks) - len(kept)
            self.receipt(mode, asks, kept, checked)
        except BaseException:
            self.set_aside(asks, stood)
            raise
        return words(mode, self.rows, self.dense)

    def standing(self, asks):
        """`{name: which file it is}` of the rows in place."""
        stats = {name: self.rows / f'{name}.row' for name in asks}
        stats = {name: path.stat() for name, path in stats.items() if path.is_file()}
        return {name: (stat.st_ino, stat.st_mtime_ns) for name, stat in stats.items()}

    def set_aside(self, asks, stood):
        """After a red: every row this step put in place, and every one it walked
        again, out of the next gate's reach. A row it kept unwalked stands."""
        names = [name for name, which in self.standing(asks).items()
                 if name in self.said_walked or stood.get(name) != which]
        if names:
            aside = self.beside('red')
            aside.mkdir(exist_ok=True)
            for name in names:
                os.replace(self.rows / f'{name}.row', aside / f'{name}.row')
            self.say(f'Walk: {len(names)} row(s) this walk left or walked again are set aside, for it ended red: {aside}')

    def cold(self, asks):
        """Every game walked into a directory of its own, held to the rows that
        stood, and then in their place; what to say of the comparison."""
        fresh = self.beside('cold')
        self.walk(asks, fresh)
        stood = self.hold(asks, fresh, 'walked cold')
        self.rows.mkdir(parents=True, exist_ok=True)
        for name in asks:
            os.replace(fresh / f'{name}.row', self.rows / f'{name}.row')
        shutil.rmtree(fresh)
        return f'{len(stood)} rows stood and are what the cold walk says' if stood else 'no row stood to compare'

    def again(self, asks):
        """The landing's kept rows drawn, walked again and held to what stands."""
        if not asks:
            return 'no row was kept, so none is walked again'
        fresh = self.beside('again')
        self.walk(asks, fresh)
        same = self.hold(asks, fresh, 'walked again')
        shutil.rmtree(fresh)
        others = [name for name in asks if name not in same]
        if not same:
            return f"no kept row walked again was compared, its head another: {', '.join(others)}"
        return (f"{len(same)} kept rows walked again and the same: {', '.join(same)}"
                + (f"; {len(others)} walked again and not compared, its head another: {', '.join(others)}" if others else ''))

    def parted(self, asks):
        """A sampled row that parts is walked again dense, for the state it parts
        on: the row its readers are then red on. None changes from red to green."""
        found = {}
        for name in asks:
            text = (self.rows / f'{name}.row').read_text()
            if headed(text)[1] != DENSE and apart(text):
                found[name] = apart(text)
        if not found:
            return
        into = self.files('dense')
        into.mkdir()
        dense = {name: dense_of(asks[name]) for name in found}
        for name, asked in dense.items():
            (into / f'{name}.ask').write_text(asked)
        self.walk(dense, self.rows, of='dense')
        for name, was in found.items():
            now = apart((self.rows / f'{name}.row').read_text())
            if not set(was) <= set(now):
                raise Red(INFRASTRUCTURE, f'{name} parts on {was} sampled and on {now} dense: two walks of one game')
            self.say(f"Walk: {name} parts, walked dense: " + ', '.join(f'{line} on {at}' for line, at in now.items()))

    def beside(self, what):
        """A directory beside the rows, which a rename can leave them from."""
        return self.rows.with_name(f'{self.rows.name}-{what}-{self.revision[:12]}-{os.getpid()}')

    def hold(self, asks, fresh, what):
        """Those of the rows that stood that were compared and are what `fresh`
        holds; red where one is not, both directories then kept and none left to
        be read. One of another head was not compared."""
        stood, wrong = [], []
        for name in asks:
            path = self.rows / f'{name}.row'
            if not path.is_file():
                continue
            kept, again = path.read_text(), (fresh / f'{name}.row').read_text()
            if why := differs(kept, again):
                wrong.append(f'{name}: {why}')
            elif headed(kept)[0] == headed(again)[0]:
                stood.append(name)
        if wrong:
            aside = self.beside('drift')
            os.replace(self.rows, aside)
            raise Red(DRIFT, f'{len(wrong)} kept row(s) are not what their walk says again: ' + '; '.join(wrong[:20]),
                      f'the head of a row misses an input, so none that stood is read again: they are {aside}, and '
                      f'those {what} are {fresh}')
        return stood

    def receipt(self, mode, asks, kept, checked):
        code, lines = self.judged('bin-walk', self.walker, self.records, self.output / 'bin-walk.tsv.gz', [], self.env, 0)
        self.reads(code, lines)
        red = [name for name in asks if (self.rows / f'{name}.row').read_text().splitlines()[-1].startswith('red ')]
        self.say(f"Walk: stride `{words(mode)['RON_WALK_STRIDE']}`, {len(asks)} of the batteries' {self.batteries} games "
                 f"asked: {self.walked} walked, {len(kept)} kept; {self.cpu:.0f} CPU-seconds, {self.wall:.0f} s; {checked}"
                 + (f"; {len(red)} came to nothing, which their readers say: {', '.join(red)}" if red else ''))
        (self.output / 'walk.json').write_text(json.dumps(dict(
            mode=mode, stride=words(mode)['RON_WALK_STRIDE'], asked=len(asks), of=self.batteries, walked=self.walked,
            kept=len(kept), checked=checked, cpu=round(self.cpu, 1), wall=round(self.wall, 1), red=red), indent=2) + '\n')


def readers_said(directory, word, due):
    """`(exit, line)`: every test process that read rows said the stride it
    read them at, it is the gate's word, and they are as many as the `due` that
    hold a reader: one that returned early, or whose asks came back empty, is a
    green test that says nothing. Each has a file of its own under
    `RON_WALK_SAID`: in its log the words would stand inside a verdict's line,
    which `isolated_tests.Verdicts` then does not read. One that was kept and not run has
    there the file it left when it ran, put back under its unit's name (`kept.Keeper.restore`),
    and is counted by it and by nothing else: a unit that said nothing then has none."""
    said, unasked = {}, 0
    for log in sorted(Path(directory).glob('*.said')):
        text = Path(log).read_text(errors='replace')
        unasked += text.count(PARTINGS)
        for stride in set(STRIDE.findall(text)):
            said.setdefault(stride, []).append(Path(log).name)
    others = {stride: names for stride, names in said.items() if stride != word}
    if others:
        return INFRASTRUCTURE, (f'Walk: the gate said `{word}` and ' + '; '.join(
            f'{len(names)} process(es) read rows at `{stride}` ({names[0]})' for stride, names in others.items()))
    if word not in said:
        return INFRASTRUCTURE, f'Walk: no test process said it read a row at `{word}`'
    if len(said[word]) != due:
        return INFRASTRUCTURE, (f'Walk: {len(said[word])} test processes read rows and {due} hold a test that does '
                                '(`release_gate.row_readers`, less those the gate leaves)')
    kept = sum(PUT_BACK.match(name) is not None for name in said[word])
    return 0, (f'Walk: {len(said[word])} test processes read rows, each at `{word}`'
               + (f', {kept} of them kept and what each said put back' if kept else '')
               + (f'; {unasked} readers did not ask the walk\'s partings, off sampled rows' if unasked else ''))
