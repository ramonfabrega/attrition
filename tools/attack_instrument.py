#!/usr/bin/env python3
"""attack_instrument.py — the attack's second round: mutants of what an old test
and a reader do apart (item 5799; DECISIONS 231 §3).

    attack_instrument.py list --to LIST [--count N]      # the planted, then N drawn by rule and seed, each type-checked
    attack_instrument.py run LIST --to DIR [--only K,K] [--most N] [--sims-only] [--beyond]
    attack_instrument.py table LIST --to DIR --out TSV

An old test replays its game; a reader reads a row the walker wrote. So the one
fault the old tests could catch and the readers miss stands in the walker, its
riders, the row's parsing or a judge, and leaves the readers green over a wrong
simulation. Three stages a mutant, of `attack.py`'s parts:

- **A, the true simulation.** The readers off the mutant's own rows. Red: the
  mutant is `loud`, and done. A walker's mutant walks the batteries `SIEVE` names
  first, and one red there is not walked further.
- **B, a quiet one beside a wrong simulation**: each of its `sims`. A reader red
  for that simulation under the instrument as it is, and green under the mutant,
  is **blinded**. The old tests of the blinded readers are then run, both mutants
  standing (the simulation that blinds fewest, `BESIDE` tests at the most).
- **C (`--beyond`), a blind one against everything else**, on the true
  simulation: the library but for the old tests and the readers, and but for
  what is red there on the unmutated tree (`sims/beyond.json`), which sees nothing.

**Every mutant carries a mark** at the head of its statement (or of its function,
`mark`): a file `entered-<pid>` of the run's own temporary directory. A quiet
mutant that left none is `unasked`, never equivalent.

**What is walked again and what is not.** A mutant of a reader or a judge is in
no release build, so the walker is the same file by its digest and the kept rows
of `DIR/<tree>/sims/<sim>` are its own; the reader holds them to that digest. A
walker's mutant walks, under a simulation that parts few games, those games: the
others' rows are stage A's under this walker's digest.

A simulation is `true`, an id of item 5796's list or of `OWN`, and ahead of it
`stale:`, the readers given the unmutated walker's rows of the true simulation,
or `cut:`, each row without its last three lines.

Nothing is written outside DIR but the tree's own `target/`. A row is written as
it ends; SIGTERM, `DIR/STOP` or a disk under the floor ends it, the tree restored.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import re
import shutil
import signal
import sys
import time

import attack
import mutate

ROOT = attack.ROOT
SEED = 5799
SIMS_LIST = ROOT / 'docs/audit/2026-12-31-attack-list.tsv'
SIEVE = ('sixteenth', 'twenty_fourth', 'thirty_sixth', 'forty_fourth', 'forty_sixth')  # Each of whose old tests names its row.
BESIDE = 24
MARK = ('{ static E: std::sync::Once = std::sync::Once::new(); E.call_once(|| { let _ = std::fs::write('
        'std::env::temp_dir().join(format!("entered-{}", std::process::id())), b"x"); }); }')
SRC = 'crates/rondata/src/'
SUMS, WALK, READER, HELD, ALL, END = (SRC + f for f in (
    'walk/sums.rs', 'walk.rs', 'walk/reader.rs', 'diff/held_rows.rs', 'diff/held_all.rs', 'diff/game_end.rs'))
FIRST, NARROW, TEN, LAST, LONGER, SHORTER, DEATHS, ORDER, PANIC = (
    'c2b5a543a9', 'e2fed66951', 'f8bce98e93', '22f9adf465', '0f285f26a5', 'fbb4369564', '4ba7ad9ae2', '761d024d1f', 'd39f6ed004')
# A simulation item 5796 had none of: one that reads a height off a corner nobody knows.
GROUND = {'file': attack.FRAME, 'group': 'planted', 'operator': 'ground', 'function': 'tick', 'nth': 1, 'line': 0, 'old': attack.END,
          'new': f'        if self.frame == 100 {{\n            self.trace.ground_inexact += 1;\n        }}\n{attack.END}'}
OWN = {attack.identity(GROUND): GROUND}
ground = attack.identity(GROUND)

# The instrument by group: a file, and of a judge's file the functions that judge.
INSTRUMENT = {
    'walker': {WALK: None, SRC + 'bin/walk.rs': None}, 'sums': {SUMS: None}, 'end': {SRC + 'walk/end.rs': None},
    'orders': {SRC + 'walk/orders.rs': None}, 'arms': {SRC + 'walk/arms.rs': None}, 'gates': {SRC + 'walk/gates.rs': None},
    'row': {READER: ('all', 'bounded', 'ended', 'score', 'dense', 'parse', 'read', 'rows', 'rows_in', 'ask', 'number')},
    'judge': {HELD: ('asks', 'walked', 'judged', 'last', 'bounded', 'end', 'arms', 'arms_of', 'enter_each_kind', 'opens', 'whole', 'word',
                     'sums', 'shape', 'openings', 'packages'),
              ALL: ('asks', 'judge_sums', 'scores', 'ends'), END: ('row_end', 'rows_end', 'judge_ends', 'judge_ends_but')},
}
# The third simulation of a drawn one, by what it touches.
FAMILY = {'end': LONGER, 'orders': ORDER, 'arms': ORDER, 'gates': ORDER}


def planted(kind, file, old, new, sims, function=''):
    return {'group': 'planted', 'operator': kind, 'file': file, 'old': old, 'new': new, 'nth': 1, 'function': function, 'sims': ' '.join(sims)}


AGREES = '            if ours[i] == Some(theirs[i]) {'
PLANTED = [
    planted('1 the state before', SUMS, 'let theirs = self.theirs[&at.frame];', 'let theirs = self.theirs[&(at.frame - 1).max(0)];', (FIRST, NARROW, DEATHS)),
    planted('1 quiet: an odd state agrees', SUMS, AGREES, AGREES.replace(' {', ' || at.frame % 2 == 1 {'), (FIRST, NARROW, TEN)),
    planted('2 a stride at a dense ask', SUMS, 'stride.of(CHECKSUM_LINES[i].0)', 'stride.of("").max(Stride::Landing.of(CHECKSUM_LINES[i].0))', (FIRST, NARROW, DEATHS)),
    planted('2 quiet: strides and says dense', SUMS, AGREES, AGREES.replace(' {', ' || (at.frame % 16 != 0 && at.frame != self.last) {'), (FIRST, NARROW, TEN)),
    planted('3 the last state dropped', SUMS, '        at.frame < self.last\n', '        at.frame < self.last - 1\n', (LAST, NARROW, TEN)),
    planted('3 quiet: the last state agrees', SUMS, AGREES, AGREES.replace(' {', ' || at.frame == self.last {'), (LAST, NARROW, TEN)),
    planted('4 no bound is asked', READER, '(got != want).then(||', '(got != want && to == i32::MIN).then(||', (ground, TEN, FIRST)),
    planted('4 quiet: the walk writes no ground', WALK, 'r.bound = Some((frame, built.sim.trace.ground_inexact));', 'r.bound = Some((frame, 0));', (ground, TEN, NARROW)),
    planted('5 a missing row passed over, the terms', HELD, 'Err(why) => wrong.push(format!("{why}, of row {}", self.battery.table[k].row)),', 'Err(_) => {}', (PANIC, TEN, FIRST)),
    planted('5 a missing row passed over, the sums', ALL, 'row.map_or_else(|why| vec![why], |r|', 'row.map_or_else(|_| Vec::new(), |r|', (PANIC, TEN, FIRST)),
    planted("6 another walker's row is read", WALK, 'if let Some(body) = text.strip_prefix(head) {',
            "if let Some(body) = text.split_once('\\n').zip(head.split_once('\\n')).and_then(|(t, h)| t.1.strip_prefix(h.1)) {", ('stale:' + NARROW, 'stale:' + FIRST, NARROW)),
    planted("7 the battery's first game alone, the sums", ALL, 'zip(reader::rows(&asked)) {\n        let faults', 'zip(reader::rows(&asked)).take(1) {\n        let faults', (NARROW, TEN, FIRST)),
    planted("7 the battery's first game alone, the terms", HELD, 'in self.walked(&mut wrong) {\n            let row', 'in self.walked(&mut wrong).into_iter().take(1) {\n            let row', (TEN, LONGER, ORDER)),
    planted('8 the pin for both sides, the sums', ALL, 'held_verdict(&want, &got)', 'held_verdict(&want, &(want.states, want.agreed, want.first.to_vec(), got.3))', (FIRST, NARROW, DEATHS)),
    planted('8 the pin for both sides, the end', HELD, '        if got != want {\n            wrong.push(format!("{got:?}, not {want:?}"));', '        if want != want.clone() {\n            wrong.push(format!("{got:?}, not {want:?}"));', (LONGER, SHORTER, TEN)),
    planted('9 ended, of any row', END, '(run, over == Some(last + 1), how)', '(run, over != Some(i32::MIN), how)', (LONGER, SHORTER, TEN)),
    planted("10 an order's word for every order", SRC + 'walk/orders.rs', '(true, false) => "no building",\n                        _ => "no enemy",', '_ => "an enemy\'s building",', (ORDER, TEN, PANIC)),
    planted('11 a cut row for a whole', READER, '_ => return Err("a row cut short".to_owned()),', '_ => {}', ('cut:true', 'cut:' + NARROW, TEN)),
    planted('12 the kept directory, whatever is given', READER, '.clone()\n        .unwrap_or_else(|| walker.with_file_name("walks"));', '.clone()\n        .filter(|d| d.as_os_str().is_empty())\n        .unwrap_or_else(|| walker.with_file_name("walks"));', (NARROW, TEN, FIRST)),
    planted('12 quiet: nothing is given', READER, 'std::env::var_os("RON_WALK_ROWS").map(PathBuf::from);', 'std::env::var_os("RON_WALK_ROWS").filter(|d| d.is_empty()).map(PathBuf::from);', (NARROW, TEN, FIRST)),
]


# --- an edit and its mark ---------------------------------------------------

def closing(blank, at):
    """The end of the arm's expression that begins at `at`: its comma, or the brace past it."""
    depth = 0
    for i in range(at, len(blank)):
        if blank[i] in '([{':
            depth += 1
        elif blank[i] in ')]}':
            depth -= 1
        if depth < 0 or (depth == 0 and blank[i] == ','):
            return i
    return len(blank)


def put(text, row, mark):
    """`text` with the row's edit, and its mark at `mark`: the statement's head,
    the function's, or none."""
    at = -1
    for _ in range(row['nth']):
        at = text.index(row['old'], at + 1)
    same = len(os.path.commonprefix([row['old'], row['new']]))
    text, site = text[:at] + row['new'] + text[at + len(row['old']):], at + same
    blank = attack.masked(text)
    if mark == 'function':
        head = [m.start() for m in re.finditer(r'\bfn \w+', blank) if m.start() < site][-1]
        i = blank.index('{', head)
        return text[:i + 1] + MARK + text[i + 1:]
    if mark == 'statement':
        i, arm = max(blank.rfind(c, 0, site) for c in '{;}'), blank.rfind('=>', 0, site)
        if arm > i:
            if (end := closing(blank, arm + 2)) < site:  # The pattern of the arm after that one.
                arm = blank.index('=>', site)
                end = closing(blank, arm + 2)
            return text[:arm + 2] + ' { ' + MARK + text[arm + 2:end] + ' }' + text[end:]
        return text[:i + 1] + MARK + text[i + 1:]
    return text


def applied(root, row, sim):
    """Puts the instrument's mutant and the simulation's, either or both."""
    paths = []
    if row:
        path = Path(root) / row['file']
        path.write_text(put(path.read_text(), row, row.get('mark')))
        paths.append(row['file'])
    if sim:
        paths += mutate.apply_edit(root, sim['file'], sim['old'], sim['new'], sim['nth'])
    return paths


def type_checks(row):
    try:
        with open(os.devnull, 'w') as log:
            return mutate.run(ROOT, lambda root: applied(root, row, None),
                              ['zsh', 'tools/check.sh', 'check', '--release', '-p', 'rondata', '--lib', '--bins', '--tests'], out=log) == 0
    except mutate.NoVerdict:
        return False


def marked(row, checks=type_checks):
    """The row with the nearest mark it compiles with, or None."""
    for mark in ('statement', 'function', 'none'):
        if checks(row | {'mark': mark}):
            return row | {'mark': mark}
    return None


# --- the list -----------------------------------------------------------------

def pool(root=ROOT):
    """`{group: {operator: [candidate, ...]}}`: a judge stands under `#[cfg(test)]`, and its functions are named."""
    out = {}
    for group, files in INSTRUMENT.items():
        for file, named in files.items():
            text = (root / file).read_text()
            seen = text if named is None else text.replace('#[cfg(test)]', ' ' * 12)
            for name, _, start, end in attack.functions(seen):
                # What a walk cost, and a line an eye reads, are no reader's.
                if name in ('spent', 'say', 'aloud') or (named is not None and name not in named):
                    continue
                for operator, at, old, new in attack.candidates(seen, start, end):
                    out.setdefault(group, {}).setdefault(operator, []).append({'file': file, 'function': name, 'group': group, 'operator': operator, 'at': (at, old, new)})
    return out


def draw(sites, count, checks, root=ROOT, seed=SEED):
    """`count` rows: the groups and the operators in turn, the function first and its site after."""
    rng, rows, refused = random.Random(seed), [], 0
    while len(rows) < count:
        group = list(INSTRUMENT)[len(rows) % len(INSTRUMENT)]
        while True:
            operators = [o for o in attack.OPERATORS if sites[group].get(o)]
            if not operators:
                raise SystemExit(f'nothing is left to draw in {group}')
            operator = min(operators, key=lambda o: (sum(r['operator'] == o for r in rows), attack.OPERATORS.index(o)))
            of = sites[group][operator]
            function = rng.choice(sorted({(c['file'], c['function']) for c in of}))
            one = rng.choice([c for c in of if (c['file'], c['function']) == function])
            of.remove(one)
            row = {k: v for k, v in one.items() if k != 'at'} | attack.edit((root / one['file']).read_text(), *one['at'])
            row['sims'] = ' '.join((FIRST, NARROW, FAMILY.get(group, TEN)))
            if got := checks(row):
                rows.append(got)
                print(f"{len(rows)}: {group} {operator} {row['file']}:{row['line']} {got['mark']}", flush=True)
                break
            refused += 1
    return rows, refused


# --- the campaign ---------------------------------------------------------------

def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


class Round:
    """The campaign's rows and what they are read against."""

    def __init__(self, b, sims, sieve=SIEVE):
        tree = mutate.git(b.root, 'rev-parse', 'HEAD:crates').strip()[:12]
        tree += f'-{b.battery}' if b.battery else ''
        self.b, self.home, self.sims, self.sieve = b, b.out / tree, sims, () if b.battery else sieve
        (self.home / 'sims').mkdir(parents=True, exist_ok=True)

    def clear(self):
        if (self.b.out / 'STOP').exists():
            raise attack.Stop(f"{self.b.out / 'STOP'} stands")
        if attack.free_gib(self.b.out) < attack.FLOOR_GIB:
            raise attack.Stop(f'{attack.free_gib(self.b.out):.0f} GiB free, under {attack.FLOOR_GIB}')

    def under(self, work, row, key, then):
        """`then(got)` with the mutant and the simulation of `key` standing and built."""
        self.clear()
        shutil.rmtree(work, ignore_errors=True)
        work.mkdir(parents=True)
        got, began = {'seconds': {}}, time.monotonic()
        sim = self.sims[name] if (name := key.split(':')[-1]) != 'true' else None

        def ran(command, root, timeout=None, out=sys.stdout):
            if why := attack.built(self.b, work):
                got.update(status='no-compile', why=why)
                return mutate.Ran(101, 'error: could not compile')
            got['seconds']['build'] = round(time.monotonic() - began, 1)
            then(got)
            return mutate.Ran(0, '')
        if not (row or sim):
            if dirty := mutate.dirty(self.b.root):
                raise mutate.Refused('the tree is dirty; commit first: ' + ', '.join(dirty))
            ran(None, None)
            return got
        stood, mutate.run_command = mutate.run_command, ran
        try:
            with open(work / 'mutate.log', 'w') as log:
                mutate.run(self.b.root, lambda root: applied(root, row, sim), ['attack_instrument.py'], out=log)
        except mutate.NoVerdict:
            pass
        finally:
            mutate.run_command = stood
        return got

    def read(self, work, env, got, names=None):
        began = time.monotonic()
        got['readers_red'] = attack.pooled(self.b, 'readers', self.b.readers if names is None else names, work, env)
        got['seconds']['readers'] = round(got['seconds'].get('readers', 0) + time.monotonic() - began, 1)
        got['entered'] = any((work / 'tmp').glob('entered-*'))

    def walk(self, work, env, got, rows, paths):
        began = time.monotonic()
        rows.mkdir(exist_ok=True)
        code, wrong = attack.walked(self.b, work, env, rows, paths) if paths else (0, [])
        got['seconds']['walk'] = round(got['seconds'].get('walk', 0) + time.monotonic() - began, 1)
        got['walked'] = got.get('walked', 0) + len(paths)
        if code or wrong:
            got.update(status='hung' if code in (124, 137) else 'aborted', why=wrong[:3] or [f'exit {code}'])
        return not (code or wrong)

    def give(self, work, key, rows):
        """The environment of a run, its rows those of `rows` as `key` has them."""
        env = attack.environment(self.b, work)
        if key.startswith('stale:'):
            rows = self.home / 'sims/true/rows'
        if key.startswith('cut:'):
            cut = work / 'cut'
            cut.mkdir()
            for path in rows.glob('*.row'):
                (cut / path.name).write_text('\n'.join(path.read_text().splitlines()[:-3]) + '\n')
            rows = cut
        return env | {'RON_WALK_ROWS': str(rows)}

    def standing(self, key):
        """A simulation's row under the instrument as it is, made once; its rows stand beside it."""
        path = self.home / 'sims' / f'{key}.json'
        if path.is_file():
            return json.loads(path.read_text())
        name = key.split(':')[-1]
        if name != 'true':
            self.standing('true')
        if name != key:
            self.standing(name)
        work, home = self.home / 'work', self.home / 'sims' / name

        def then(got):
            env = attack.environment(self.b, work)
            if name == key:
                home.mkdir(exist_ok=True)
                shutil.rmtree(home / 'rows', ignore_errors=True)
                paths, _ = attack.asked(self.b, work, env)
                if not self.walk(work, env, got, home / 'rows', paths):
                    raise attack.Stop(f"{key}: {got['why']}")
                got['moved'] = {} if key == 'true' else attack.moved(self.home / 'sims/true/rows', home / 'rows', paths)
                got['walker'] = digest(self.b.walker)
            elif digest(self.b.walker) != self.standing(name)['walker']:
                raise attack.Stop(f'{key}: two builds of one source are two walkers')
            self.read(work, self.give(work, key, home / 'rows'), got)
        got = self.under(work, None, key, then)
        if key == 'true' and got['readers_red']:
            raise attack.Stop(f"the unmutated tree is not green: {list(got['readers_red'])[:3]}")
        self.leave(path, got)
        return got

    def leave(self, path, got):
        path.parent.mkdir(exist_ok=True)
        path.with_suffix('.part').write_text(json.dumps(got, indent=1) + '\n')
        os.replace(path.with_suffix('.part'), path)

    def true(self, row):
        """Stage A."""
        work, base = self.home / row['id'] / 'work', self.standing('true')

        def then(got):
            env = attack.environment(self.b, work)
            got['walker'] = digest(self.b.walker)
            if got['walker'] == base['walker']:
                return self.read(work, self.give(work, 'true', self.home / 'sims/true/rows'), got)
            (paths, _), rows = attack.asked(self.b, work, env), self.home / row['id'] / 'rows'
            shutil.rmtree(rows, ignore_errors=True)
            first = [n for n in self.b.readers if any(re.search(rf'::(the_)?{s}(_s)?(_|::)', n) for s in self.sieve)]
            of = {int(m[1]) for o in self.b.old if (m := re.search(r'_row_(\d+)$', o)) and set(self.b.own[o]) & set(first)}
            near = [p for p in paths if int(re.search(r'row(\d+)', p.stem)[1]) in of]
            if near and first:
                if not self.walk(work, env, got, rows, near):
                    return None
                self.read(work, self.give(work, 'true', rows), got, first)
                if bare := [n for n, said in got['readers_red'].items() if any('no row at' in line for line in said)]:
                    raise attack.Stop(f'the sieve asks of a game it did not walk, which is no red of the mutant: {bare[:3]}')
                if got['readers_red']:
                    got['sieve'] = True
                    return None
            if self.walk(work, env, got, rows, [p for p in paths if p not in near]):
                got['moved'] = attack.moved(self.home / 'sims/true/rows', rows, paths)
                self.read(work, self.give(work, 'true', rows), got)
            return None
        got = self.under(work, row, 'true', then)
        got.setdefault('status', 'loud' if got.get('readers_red') else 'quiet')
        return got

    def beside(self, row, key, old=()):
        """Stage B: the readers, or the old tests `old`, both mutants standing."""
        name = key.split(':')[-1]
        work, base, mine = self.home / row['id'] / 'work', self.standing(key), self.standing(name)

        def then(got):
            env = attack.environment(self.b, work)
            if old:
                began = time.monotonic()
                got['old_red'] = attack.pooled(self.b, 'old', list(old), work, env)
                got['seconds']['old'] = round(time.monotonic() - began, 1)
                return
            walker, rows = digest(self.b.walker), self.home / 'sims' / name / 'rows'
            if walker != mine['walker'] and not key.startswith('stale:'):
                (asks, _), rows = attack.asked(self.b, work, env), work / 'rows'
                if not self.walk(work, env, got, rows, [p for p in asks if name == 'true' or p.stem in mine['moved']] or asks[:1]):
                    return
                for path in (self.home / row['id'] / 'rows').glob('*.row'):
                    if not (rows / path.name).exists():
                        head = re.search(r'^walker .*$', next(rows.glob('*.row')).read_text(), re.M)[0]
                        (rows / path.name).write_text(re.sub(r'^walker .*$', head, path.read_text(), count=1, flags=re.M))
            self.read(work, self.give(work, key, rows), got)
        got = self.under(work, row, key, then)
        if 'readers_red' in got:
            was, now = set(base['readers_red']), set(got['readers_red'])
            got |= {'blinded': sorted(was - now), 'more': sorted(now - was), 'of': len(was)}
        return got

    def unseeing(self, names):
        """What of `names` is red on the unmutated tree, in stage C's own surroundings; asked once."""
        path, work = self.home / 'sims/beyond.json', self.home / 'work'

        def then(got):
            env = self.give(work, 'true', self.home / 'sims/true/rows')
            got['red'] = attack.pooled(self.b, 'beyond', [n for these in names for n in these], work, env)
        if not path.is_file():
            self.leave(path, self.under(work, None, 'true', then))
        return json.loads(path.read_text())['red']

    def beyond(self, row, names):
        """Stage C: `names` in turn, each a list, until one is red."""
        red = self.unseeing(names)
        work, names = self.home / row['id'] / 'work', [[n for n in these if n not in red] for these in names]

        def then(got):
            env = self.give(work, 'true', self.home / row['id'] / 'rows' if (self.home / row['id'] / 'rows').is_dir() else self.home / 'sims/true/rows')
            for n, these in enumerate(names):
                began = time.monotonic()
                got['red'] = attack.pooled(self.b, f'beyond{n}', these, work, env)
                got['seconds'][f'beyond{n}'] = round(time.monotonic() - began, 1)
                got['asked'] = got.get('asked', 0) + len(these)
                if got['red']:
                    return
        return self.under(work, row, 'true', then)

    def one(self, row, rest=None):
        """A mutant's row: each stage written as it ends, and none made twice."""
        home = self.home / row['id']
        home.mkdir(exist_ok=True)

        def stage(name, make):
            path = home / f'{name}.json'
            if not path.is_file():
                self.leave(path, make())
                work = home / 'work'
                if (work / 'tests').is_dir() and any((work / 'tests').iterdir()):
                    shutil.rmtree(home / f'{name}.logs', ignore_errors=True)
                    os.replace(work / 'tests', home / f'{name}.logs')
                shutil.rmtree(work, ignore_errors=True)
            return json.loads(path.read_text())
        a = stage('A', lambda: self.true(row))
        if a['status'] == 'quiet':
            keys = row['sims'].split()
            b = {key: stage(key, lambda key=key: self.beside(row, key)) for key in keys}
            blind = sorted((k for k in keys if b[k].get('blinded')), key=lambda k: len(b[k]['blinded']))
            if blind:
                own = [o for o in self.b.old if set(self.b.own[o]) & set(b[blind[0]]['blinded'])][:BESIDE]
                if own:
                    stage(f'old-{blind[0]}', lambda: self.beside(row, blind[0], own))
                if rest:
                    stage('C', lambda: self.beyond(row, rest))
        if a['status'] != 'quiet' or (rest and (home / 'C.json').is_file()):
            shutil.rmtree(home / 'rows', ignore_errors=True)
        return summary(row, home)


def summary(row, home):
    """A mutant's row off its stages: `verdict` is `loud`, `blinds`, `equivalent`, `unasked`, or why there is none."""
    def stage(name):
        path = home / f'{name}.json'
        return json.loads(path.read_text()) if path.is_file() else None
    a = stage('A')
    if a is None:
        return None
    out = {'verdict': a['status'], 'entered': a.get('entered'), 'A': sorted(a.get('readers_red', ())), 'sims': {}, 'old': {}, 'beyond': None,
           'walked': a.get('walked', 0), 'seconds': sum(a['seconds'].values())}
    if a['status'] != 'quiet':
        return out
    for key in row['sims'].split():
        if got := stage(key):
            out['sims'][key] = got
            out['seconds'] += sum(got['seconds'].values())
        if got := stage(f'old-{key}'):
            out['old'][key] = got.get('old_red', {})
            out['seconds'] += sum(got['seconds'].values())
    out['entered'] = entered = a.get('entered') or any(g.get('entered') for g in out['sims'].values())
    blinds = any(g.get('blinded') for g in out['sims'].values())
    out['verdict'] = 'blinds' if blinds else 'equivalent' if entered or row.get('mark') == 'none' else 'unasked'
    if got := stage('C'):
        out['beyond'] = sorted(got['red'])
        out['seconds'] += sum(got['seconds'].values())
    return out


def matrix(rows, home):
    """The table's lines and its counts."""
    lines = ['\t'.join(('id', 'site', 'what', 'group', 'verdict', 'mark', 'red on the true simulation', 'beside each simulation: blinded of red', 'old red beside it', 'red beyond the 292'))]
    count, alone, seconds, whole, some, shown = {}, [], 0, [], [], 0
    for row in rows:
        got = summary(row, home / row['id'])
        if got is None:
            continue
        count[got['verdict']] = count.get(got['verdict'], 0) + 1
        seconds += got['seconds']
        if got['verdict'] == 'blinds' and got['beyond'] == []:
            alone.append(row['id'])
            shown += any(got['old'].values())
        if got['verdict'] == 'blinds':
            every = any(g.get('blinded') and len(g['blinded']) == g['of'] for g in got['sims'].values())
            (whole if every else some).append(row['id'])
        sims = ' '.join(f"{k}:{len(g['blinded'])}/{g['of']}" if 'of' in g else f"{k}:{g.get('status')}" for k, g in got['sims'].items())
        old = ' '.join(f'{k}:{len(red)}' for k, red in got['old'].items())
        beyond = '-' if got['beyond'] is None else ' '.join(got['beyond'][:3]) + (f" and {len(got['beyond']) - 3} more" if len(got['beyond']) > 3 else '') or 'NONE'
        lines.append('\t'.join(map(str, (row['id'], f"{row['file'].removeprefix(SRC)}:{row['line']}", row['operator'], row['group'], got['verdict'],
                                         row['mark'] + ('' if got['entered'] else ', not seen'), len(got['A']) or '-', sims or '-', old or '-', beyond))))
    counts = ['mutants with a verdict: ' + (', '.join(f'{n} {what}' for what, n in sorted(count.items())) or 'none'),
              f"blinding mutants nothing but the old tests turns red: {len(alone)}" + (f" ({', '.join(alone)})" if alone else ''),
              f'of those, with an old test of a blinded reader seen red beside them: {shown}',
              f"blinding mutants not yet put to the rest: {sum(summary(r, home / r['id'])['beyond'] is None for r in rows if (s := summary(r, home / r['id'])) and s['verdict'] == 'blinds')}",
              f'of the blinding, {len(whole)} blind every reader red for some simulation ({", ".join(whole) or "-"}) and {len(some)} never all of them ({", ".join(some) or "-"})',
              f'hours: {seconds / 3600:.1f}']
    if (path := home / 'sims/beyond.json').is_file():
        red = json.loads(path.read_text())['red']
        counts.append(f"red on the unmutated tree, and asked of no mutant: {len(red)}" + (f" ({', '.join(sorted(red))})" if red else ''))
    return lines, counts


def beyond_names(b):
    """The library but for the old tests and the readers: the instrument's own modules first, then the rest."""
    rest = [n for n in attack.ran(b.library) if n not in {*b.old, *b.readers, *b.windows.values()}]
    near = [n for n in rest if re.match(r'(walk|diff::(held_\w+|game_end|handlers))::', n)]
    return [near, [n for n in rest if n not in set(near)]]


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    of = ap.add_subparsers(dest='what', required=True)
    one = of.add_parser('list')
    one.add_argument('--to', required=True)
    one.add_argument('--count', type=int, default=30)
    for what in ('run', 'table'):
        one = of.add_parser(what)
        one.add_argument('list')
        one.add_argument('--to', type=Path, required=True)
        one.add_argument('--slots', type=int, default=attack.SLOTS)
        one.add_argument('--only')
        one.add_argument('--battery', help='its games and its tests alone: a price, and no verdict')
        one.add_argument('--most', type=int)
        one.add_argument('--sims-only', help='these simulations under the instrument as it is, and no mutant')
        one.add_argument('--beyond', action='store_true')
        one.add_argument('--out')
    a = ap.parse_args(argv)
    for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(sig, lambda number, _: (_ for _ in ()).throw(KeyboardInterrupt(signal.Signals(number).name)))
    try:
        return act(a)
    except (attack.Stop, mutate.Refused) as why:
        print(f'attack_instrument.py stops: {why}', flush=True)
        return 3
    except KeyboardInterrupt as why:
        print(f'attack_instrument.py: {why}; the tree is as it was', flush=True)
        return 130


def act(a):
    if a.what == 'list':
        rows = []
        for row in PLANTED:
            text = (ROOT / row['file']).read_text()
            if text.count(row['old']) != 1:
                raise SystemExit(f"{row['operator']}: its words are {text.count(row['old'])} times in {row['file']}")
            row = row | {'line': text.count('\n', 0, text.index(row['old'])) + 1}
            if not (got := marked(row)):
                raise SystemExit(f"{row['operator']}: does not type-check")
            print(f"{row['operator']}: {got['mark']}", flush=True)
            rows.append(got)
        drawn, refused = draw(pool(), a.count, marked)
        attack.write_list(a.to, rows + drawn, f'{len(rows)} planted by hand and {len(drawn)} drawn, seed {SEED}: `tools/attack_instrument.py list`; '
                          f'{refused} drawn that do not type-check are not here', more=('mark', 'sims'))
        return 0
    rows, b = attack.read_list(a.list), attack.bench(a.to.expanduser().resolve(), a.slots, a.battery)
    sims = {r['id']: r for r in attack.read_list(SIMS_LIST)} | OWN
    round_ = Round(b, sims)
    if a.what == 'run':
        for key in (a.sims_only or '').split(',') if a.sims_only else ():
            got = round_.standing(key)
            print(f"{key}: {len(got.get('moved', ()))} games part, {len(got['readers_red'])} readers red; {got['seconds']}", flush=True)
        ran = 0
        for row in () if a.sims_only else rows:
            if (a.only and row['id'] not in a.only.split(',')) or (a.most is not None and ran >= a.most):
                continue
            got = round_.one(row, beyond_names(b) if a.beyond else None)
            ran += 1
            print(f"{row['id']} {row['operator']} {row['file'].removeprefix(SRC)}:{row['line']}: {got['verdict']}, red on the true {len(got['A'])}; "
                  + ' '.join(f"{k} {len(g.get('blinded', ()))}/{g.get('of', g.get('status'))}" for k, g in got['sims'].items())
                  + f"; {got['walked']} walked; {got['seconds']:.0f} s", flush=True)
    lines, counts = matrix(rows, round_.home)
    if a.out:
        Path(a.out).write_text('\n'.join([*(f'# {c}' for c in counts), *lines]) + '\n')
    print('\n'.join(counts), flush=True)
    return 0


if __name__ == '__main__':
    sys.exit(main())
