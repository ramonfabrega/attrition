#!/usr/bin/env python3
"""walk_coverage.py — the sim's lines the whole games' walks execute (item 5009).

    python3 tools/walk_coverage.py <install> [--threads 4] [--out DIR] [--skip-build] [--skip-run]

The headline's 88 whole games are walked by eighteen rondata tests: the ten
batteries' `*_held_out_games_score_as_pinned` (eight rows each), the Mesa
game, the demand's game to its end (run1691), the four live windows the
client recorded, the minted game (run1578's 24,000 frames, beside run1577's
120 of the same file) and the 2017 sample against run1662's hook
(`docs/RECGAME.md` §23.1). This builds rondata's lib test binary under
`-C instrument-coverage` in a target directory of its own (never the
gate's), runs those eighteen and nothing else, merges the profiles with the
toolchain's own `llvm-profdata` (`llvm-tools`, `rust-toolchain.toml`) and
reads `llvm-cov`'s export over `crates/sim/src`. The sim is a dependency of
that binary, so its `#[cfg(test)]` code is not compiled into it: the lines
counted are the sim less its tests.

**The walks are the plain ones or the measure stops.** Each of the eighteen
asserts its game against the pin the plain walk holds; a red one, a
`skipping:` line (a game not walked) or a row count short of 80 exits 1
with the instrumented walks named as parting, and no report is written.

Writes `report.json` (the count, each file's, and each function with a line
no walk runs) and `report.txt` (the same, by file and function) under
`--out` (default `$TMPDIR/attrition-walk-coverage`), then runs the ignored
pin `diff::walk_coverage::tests::our_walk_s_coverage_is_as_pinned` on it.
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SIM = ROOT / 'crates/sim/src'

# The eighteen tests, by the tail of their path; each must name one test.
WALKS = [
    'held_out::tests::the_held_out_games_score_as_pinned',
    'held_out::tests::the_second_held_out_games_score_as_pinned',
    'held_out::tests::the_third_held_out_games_score_as_pinned',
    'held_out::tests::the_fourth_held_out_games_score_as_pinned',
    'held_out::tests::the_fifth_held_out_games_score_as_pinned',
    'held_out::tests::the_sixth_held_out_games_score_as_pinned',
    'held_out::tests::the_seventh_held_out_games_score_as_pinned',
    'held_out::tests::the_eighth_held_out_games_score_as_pinned',
    'held_out::tests::the_ninth_held_out_games_score_as_pinned',
    'held_out::tests::the_tenth_held_out_games_score_as_pinned',
    'mesa_game::tests::the_mesa_game_scores_as_pinned',
    'start_walk::recording::the_demand_s_game_to_its_end_on_run1691',
    'playback::tests::the_short_window_game_agrees_through_its_closing_state',
    'playback::tests::the_long_window_game_agrees_through_its_closing_state',
    'playback::combat::the_combat_window_a_matches_every_line_through_closing',
    'playback::combat::the_combat_window_b_matches_every_line_through_closing',
    'checksum_frames::our_lines_part_from_the_hook_s_on_their_first_frame',
    'sample::tests::the_sample_s_lines_against_the_hook',
]

# The battery rows the ten tests walk (`HELD OUT row` lines), and the
# headline's other games' own prints.
ROWS = 80
PRINTS = ['MESA run', 'DEMAND END states', 'CHECKSUM FRAMES rontrace-run1578.log',
          'SAMPLE LINES units']


def toolchain_bin():
    sysroot = subprocess.check_output(['rustc', '--print', 'sysroot'], cwd=ROOT, text=True).strip()
    host = re.search(r'host: (\S+)', subprocess.check_output(['rustc', '-vV'], cwd=ROOT, text=True))
    d = Path(sysroot) / 'lib/rustlib' / host.group(1) / 'bin'
    for t in ('llvm-profdata', 'llvm-cov'):
        if not (d / t).exists():
            sys.exit(f'walk_coverage: no {t} under {d}: `rustup component add llvm-tools`')
    return d


def build(target):
    env = dict(os.environ, CARGO_TARGET_DIR=str(target), RUSTFLAGS='-C instrument-coverage')
    out = subprocess.run(
        ['zsh', 'tools/check.sh', 'test', '--release', '-p', 'rondata', '--lib', '--no-run',
         '--message-format=json'],
        cwd=ROOT, env=env, stdout=subprocess.PIPE, text=True)
    exe = None
    for line in out.stdout.splitlines():
        try:
            m = json.loads(line)
        except ValueError:
            continue
        if m.get('reason') == 'compiler-message' and m['message'].get('level') == 'error':
            print(m['message'].get('rendered', ''), file=sys.stderr)
        if m.get('reason') == 'compiler-artifact' and m.get('executable') \
                and m['target']['name'] == 'rondata' and m['profile'].get('test'):
            exe = m['executable']
    if out.returncode != 0:
        sys.exit(f'walk_coverage: the instrumented build failed ({out.returncode})')
    if not exe:
        sys.exit('walk_coverage: no rondata lib test executable in cargo\'s messages')
    return Path(exe)


def names(exe):
    # The listing is an instrumented run too: its profile goes nowhere the
    # tree or the walks' directory would keep it.
    env = dict(os.environ, LLVM_PROFILE_FILE=os.devnull)
    listed = subprocess.check_output([str(exe), '--list', '--format', 'terse'], text=True, env=env)
    tests = [l[:-len(': test')] for l in listed.splitlines() if l.endswith(': test')]
    out = []
    for tail in WALKS:
        hit = [t for t in tests if t == tail or t.endswith('::' + tail)]
        if len(hit) != 1:
            sys.exit(f'walk_coverage: {tail} names {len(hit)} tests')
        out.append(hit[0])
    return out


def run(exe, install, threads, prof, log):
    if prof.exists():
        shutil.rmtree(prof)
    prof.mkdir(parents=True)
    env = dict(os.environ, RON_INSTALL=str(install),
               LLVM_PROFILE_FILE=str(prof / 'walk-%p-%m.profraw'))
    cmd = ['python3', 'tools/resource_budget.py', '--cpu', str(threads), '--memory-mib', '32768',
           '--timeout', '14400', '--', str(exe), '--exact', '--test-threads', str(threads),
           '--nocapture'] + names(exe)
    t = time.monotonic()
    with open(log, 'w') as f:
        code = subprocess.run(cmd, cwd=ROOT, env=env, stdout=f, stderr=subprocess.STDOUT).returncode
    text = log.read_text(errors='replace')
    print(f'walk_coverage: the eighteen walks exit {code} in {time.monotonic() - t:.0f} s ({log})')
    bad = []
    if code != 0:
        bad.append(f'exit {code}')
    skips = [l for l in text.splitlines() if 'skipping' in l]
    if skips:
        bad.append(f'{len(skips)} skipped: {skips[0].strip()}')
    rows = sum(1 for l in text.splitlines() if l.startswith('HELD OUT row '))
    if rows != ROWS:
        bad.append(f'{rows} battery rows walked, of {ROWS}')
    for p in PRINTS:
        if p not in text:
            bad.append(f'no `{p}` print')
    if 'test result: ok. 18 passed' not in text:
        bad.append('not 18 passed')
    if bad:
        sys.exit('walk_coverage: STOP, the instrumented walks part from the plain ones '
                 f'or a game was not walked: {"; ".join(bad)} ({log})')


def export(exe, prof, tools):
    raws = sorted(prof.glob('*.profraw'))
    if not raws:
        sys.exit('walk_coverage: no profiles written')
    data = prof / 'walk.profdata'
    subprocess.run([str(tools / 'llvm-profdata'), 'merge', '-sparse', '-o', str(data)]
                   + [str(r) for r in raws], check=True)
    common = [str(exe), f'-instr-profile={data}', str(SIM)]
    lcov = subprocess.check_output([str(tools / 'llvm-cov'), 'export', '-format=lcov']
                                   + common, text=True)
    js = json.loads(subprocess.check_output([str(tools / 'llvm-cov'), 'export', '-format=text',
                                             '-skip-expansions'] + common, text=True))
    return lcov, js


def lines_of(lcov):
    """`{file: {line: count}}` over the sim's sources, from lcov's `DA`."""
    out, cur = {}, None
    for l in lcov.splitlines():
        if l.startswith('SF:'):
            p = Path(l[3:]).resolve()
            cur = out.setdefault(str(p.relative_to(ROOT)), {}) if p.is_relative_to(SIM) else None
        elif l.startswith('DA:') and cur is not None:
            n, c = l[3:].split(',')[:2]
            cur[int(n)] = max(cur.get(int(n), 0), int(c))
    return out


FN = re.compile(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)')


def spans_of(js):
    """Each named function's `(file, first, last, name, entered)`: its own
    regions' lines in its own file, the name read off the source line its
    body opens on (closures fold into the function around them)."""
    src, out = {}, {}
    for f in js['data'][0]['functions']:
        regions = [r for r in f['regions'] if r[5] == 0]
        if not regions:
            continue
        p = Path(f['filenames'][0]).resolve()
        if not p.is_relative_to(SIM):
            continue
        rel = str(p.relative_to(ROOT))
        text = src.setdefault(rel, p.read_text().splitlines())
        first = min(r[0] for r in regions)
        last = max(r[2] for r in regions)
        # The signature is at or above the body's first region.
        name = None
        for k in range(first - 1, max(first - 12, 0) - 1, -1):
            m = FN.search(text[k])
            if m:
                name = m.group(1)
                # The signature runs to its body's brace.
                sig = []
                for x in text[k:k + 16]:
                    sig.append(x)
                    if '{' in x or x.rstrip().endswith(';'):
                        break
                sig = ' '.join(sig)
                break
        if name is None:
            continue
        # A method takes `self`; a free function is called by its path. An
        # associated function without `self` is called `Type::name`, which
        # both spellings count.
        method = re.search(r'\(\s*(?:&\s*(?:\'\w+\s+)?)?(?:mut\s+)?self\b', sig) is not None
        const = re.search(r'\bconst\s+fn\b', sig) is not None
        key = (rel, first, last)
        count = f['count']
        prev = out.get(key)
        out[key] = (rel, first, last, name, count + (prev[4] if prev else 0), method, const)
    return sorted(out.values())


def innermost(spans, rel, line):
    best = None
    for s in spans:
        if s[0] == rel and s[1] <= line <= s[2] and (best is None or s[2] - s[1] < best[2] - best[1]):
            best = s
    return best


SEAM = re.compile(r'\bSEAM\b|seam!')


IDENT = re.compile(r'[A-Za-z_][A-Za-z0-9_]*')
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
CONST_ITEM = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+[A-Z_][A-Z0-9_]*\s*:')
CFG_TEST = re.compile(r'#\[cfg\((?:all\()?test')
MOD = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z0-9_]+)\s*([;{])')


def fits(kind, method):
    """Whether a use of a name can be the function: a method by `.name(`
    or `::name`, a free function by `name(` or `::name`."""
    return kind == 'path' or kind == ('dot' if method else 'bare')


class References:
    """Every identifier's uses across `crates/*/{src,tests}`, each as
    `(crate, is_test)`, comment lines and `fn <name>` definitions left
    out. A file is test code under a `tests/` directory, as a `tests.rs`,
    as a module a `#[cfg(test)]` names (its file, or its braces), and so
    are its own submodules."""

    def __init__(self):
        self.uses = {}
        # The sim's own uses, by `(file, line)`, for the callers' pass.
        self.sites = {}
        # `const`/`static` items' first lines: a use there is compile time.
        self.const_lines = set()
        files = sorted(p for p in (ROOT / 'crates').rglob('*.rs') if '/target/' not in str(p))
        test_files = set()
        for f in files:
            rel = f.relative_to(ROOT)
            if 'tests' in rel.parts[2:] or f.name == 'tests.rs':
                test_files.add(f)
        texts = {f: f.read_text(errors='replace').splitlines() for f in files}
        # `#[cfg(test)] mod x;` names a file; its directory goes with it.
        for f, lines in texts.items():
            for k, l in enumerate(lines):
                m = MOD.match(l)
                above = lines[max(k - 3, 0):k]
                if m and m.group(2) == ';' and any(CFG_TEST.search(x) for x in above):
                    base = f.parent if f.stem in ('lib', 'main', 'mod') else f.parent / f.stem
                    path = [re.search(r'#\[path\s*=\s*"([^"]+)"', x) for x in above]
                    path = [f.parent / q.group(1) for q in path if q]
                    for cand in path + [base / f'{m.group(1)}.rs', base / m.group(1) / 'mod.rs']:
                        if cand.exists():
                            test_files.add(cand)
                    d = base / m.group(1)
                    if d.is_dir():
                        test_files.update(d.rglob('*.rs'))
        for f, lines in texts.items():
            crate = f.relative_to(ROOT).parts[1]
            in_test = f in test_files
            # A `#[cfg(test)]` item or statement (a module, a function, a
            # `let`, a block): the attribute's next line opens it, and it
            # runs to where its braces close, or to its `;`.
            depth, test_until, armed = 0, None, False
            for k, l in enumerate(lines):
                stripped = l.strip()
                opened = False
                if test_until is None and armed and stripped and not stripped.startswith('#['):
                    test_until, armed, opened = depth, False, True
                if test_until is None and CFG_TEST.search(stripped) and stripped.startswith('#['):
                    armed = True
                depth += l.count('{') - l.count('}')
                if stripped.startswith('//'):
                    continue
                test = in_test or test_until is not None
                if test_until is not None and depth <= test_until \
                        and (not opened or stripped.endswith(';') or '{' not in l):
                    test_until = None
                defs = set(re.findall(r'\bfn\s+([A-Za-z_][A-Za-z0-9_]*)', l))
                rel = str(f.relative_to(ROOT))
                if CONST_ITEM.match(l):
                    self.const_lines.add((rel, k + 1))
                # A name inside a string literal is no use of it.
                l = STRING.sub('""', l)
                for m in IDENT.finditer(l):
                    w = m.group(0)
                    if w in defs:
                        continue
                    # Only a call or a path names a function: `name(`,
                    # `name::<`, `::name`; a local or a field of the same
                    # name is neither.
                    before, after = l[:m.start()], l[m.end():].lstrip()
                    path = before.endswith('::')
                    if not (path or after.startswith('(') or after.startswith('::<')):
                        continue
                    kind = 'dot' if before.endswith('.') else 'path' if path else 'bare'
                    self.uses.setdefault(w, set()).add((crate, test, kind))
                    if crate == 'sim' and not test:
                        self.sites.setdefault(w, set()).add((rel, k + 1, kind))

    def of(self, name, method):
        """A method's uses are its `.name(` and `::name` spellings; a free
        function's are its `name(` and `::name`, never `.name(`."""
        return {(c, t) for c, t, kind in self.uses.get(name, ()) if fits(kind, method)}

    def sites_of(self, name, method):
        return {(r, n) for r, n, kind in self.sites.get(name, ()) if fits(kind, method)}


def classify(e, refs):
    """`seam`: a `SEAM` note or `seam!` on the lines no walk runs (or in
    the body never entered). `const`: a `const fn` only `const` and `static`
    items use, which the compiler evaluates and no walk can run. For a function never entered, by its name's
    uses: `outside` (none in the sim's own code, some in another crate's:
    the survey, the client, the renderer), `sweep` (only in tests: an
    emulator sweep's port or a test's helper), `dead` (no use at all), else
    `reading`. An arm of a function a walk entered is `reading`. By name,
    so a common name reads as used and the tag leans to `reading`."""
    if e['seam']:
        return 'seam'
    if e['entered'] or not e['line']:
        return 'reading'
    if e.get('const') and refs.sites_of(e['name'], e['method']) and all(
            site in refs.const_lines for site in refs.sites_of(e['name'], e['method'])):
        return 'const'
    uses = refs.of(e['name'], e.get('method', True))
    if ('sim', False) in uses:
        return 'reading'
    if any(not t for _, t in uses):
        return 'outside'
    if uses:
        return 'sweep'
    return 'dead'


def callers(fns, spans, refs):
    """A function never entered whose every use in the sim's own code sits
    in a function tagged `sweep`, `outside` or `dead` takes that tag (an
    emulator sweep's port calls its own helpers): `outside` if any such
    caller is, else `sweep`, else `dead`. A use outside every mapped
    function, or in one a walk entered or tags `reading`, keeps `reading`.
    Iterated to a fixpoint."""
    by_key = {(e['file'], e['line'], e['name']): e for e in fns.values()}
    span_of = {}
    for sp in spans:
        span_of.setdefault(sp[0], []).append(sp)

    def caller(rel, line):
        sp = innermost(span_of.get(rel, []), rel, line)
        return by_key.get((rel, sp[1], sp[3])) if sp else None

    rank = {'dead': 0, 'sweep': 1, 'outside': 2}
    # A `const fn` whose callers are all compile time is compile time.
    changed = True
    while changed:
        changed = False
        for e in fns.values():
            if not e['missed'] or e['entered'] or e.get('class') != 'reading' or not e.get('const'):
                continue
            sites = refs.sites_of(e['name'], e['method'])
            outs = [s for s in sites if s not in refs.const_lines]
            if not sites:
                continue
            ok = True
            for rel, line in outs:
                c = caller(rel, line)
                if c is e:
                    continue
                if c is None or c['entered'] or c.get('class') != 'const':
                    ok = False
                    break
            if ok:
                e['class'] = 'const'
                changed = True
    changed = True
    while changed:
        changed = False
        for e in fns.values():
            if not e['missed'] or e['entered'] or e.get('class') != 'reading' or not e['line']:
                continue
            got = []
            for rel, line in refs.sites_of(e['name'], e.get('method', True)):
                c = caller(rel, line)
                if c is e:
                    continue
                if c is None or c['entered'] or c.get('class') not in rank:
                    got = None
                    break
                got.append(c['class'])
            if got:
                e['class'] = max(got, key=rank.get)
                changed = True


def report(lcov, js):
    files = lines_of(lcov)
    spans = spans_of(js)
    src = {rel: (ROOT / rel).read_text().splitlines() for rel in files}
    fns = {}
    for rel, lines in files.items():
        by = [s for s in spans if s[0] == rel]
        for n, c in lines.items():
            s = innermost(by, rel, n)
            key = (rel, s[1], s[3]) if s else (rel, 0, '(outside a fn)')
            e = fns.setdefault(key, {'file': rel, 'line': key[1], 'name': key[2],
                                     'entered': (s[4] > 0) if s else False,
                                     'method': s[5] if s else True,
                                     'const': s[6] if s else False,
                                     'lines': 0, 'missed': [], 'seam': False})
            e['lines'] += 1
            if c == 0:
                e['missed'].append(n)
    for e in fns.values():
        if e['missed'] and e['line']:
            text = src[e['file']]
            if e['entered']:
                near = {k for n in e['missed'] for k in range(max(n - 3, 1), n + 1)}
            else:
                span = next(s for s in spans if (s[0], s[1], s[3]) == (e['file'], e['line'], e['name']))
                near = range(span[1], span[2] + 1)
            e['seam'] = any(SEAM.search(text[k - 1]) for k in near)
    refs = References()
    for e in fns.values():
        if e['missed']:
            e['class'] = classify(e, refs)
    callers(fns, spans, refs)
    executed = sum(1 for l in files.values() for c in l.values() if c > 0)
    of = sum(len(l) for l in files.values())
    by_file = {rel: [sum(1 for c in l.values() if c > 0), len(l)] for rel, l in sorted(files.items())}
    missed = sorted((e for e in fns.values() if e['missed']), key=lambda e: (e['file'], e['line']))
    for e in missed:
        e['missed'] = len(e['missed'])
    never = [e for e in missed if not e['entered']]
    classes = {}
    for e in missed:
        c = classes.setdefault(e['class'], [0, 0])
        c[0] += 1
        c[1] += e['missed']
    return {
        'classes': classes,
        'executed': executed, 'of': of,
        'functions': len(fns), 'functions_entered': sum(1 for e in fns.values() if e['entered']),
        'never_entered': len(never), 'never_entered_lines': sum(e['lines'] for e in never),
        'by_file': by_file, 'missed': missed,
    }


def text_of(r):
    pct = 100 * r['executed'] / r['of']
    out = [f"WALK COVERAGE: {r['executed']} of {r['of']} lines ({pct:.1f} %) · functions entered "
           f"{r['functions_entered']} of {r['functions']} · never entered {r['never_entered']} "
           f"({r['never_entered_lines']} lines)",
           'by class (functions, lines no walk runs): ' + ' · '.join(
               f'{k} {v[0]}, {v[1]}' for k, v in sorted(r['classes'].items())), '']
    cur = None
    for e in r['missed']:
        if e['file'] != cur:
            cur = e['file']
            got, of = r['by_file'][cur]
            out.append(f'{cur}  {got} of {of}')
        tag = 'never' if not e['entered'] else 'part'
        out.append(f"  {e['line']:>6} {e['name']}  {tag} {e['missed']} of {e['lines']}  {e['class']}")
    return '\n'.join(out) + '\n'


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('install', type=Path)
    ap.add_argument('--threads', type=int, default=4)
    ap.add_argument('--out', type=Path,
                    default=Path(os.environ.get('TMPDIR', tempfile.gettempdir())) / 'attrition-walk-coverage')
    ap.add_argument('--skip-build', action='store_true', help='reuse the built binary (out/exe)')
    ap.add_argument('--skip-run', action='store_true', help='reuse the profiles under out/prof')
    ap.add_argument('--no-pin', action='store_true', help='write the report, run no pin')
    a = ap.parse_args()
    a.out.mkdir(parents=True, exist_ok=True)
    tools = toolchain_bin()
    exe_note = a.out / 'exe'
    if a.skip_build:
        exe = Path(exe_note.read_text().strip())
    else:
        free = shutil.disk_usage(a.out).free // 2**30
        print(f'walk_coverage: {free} GiB free under {a.out}')
        exe = build(a.out / 'target')
        exe_note.write_text(f'{exe}\n')
    prof = a.out / 'prof'
    if not a.skip_run:
        run(exe, a.install.resolve(), a.threads, prof, a.out / 'walks.log')
    lcov, js = export(exe, prof, tools)
    r = report(lcov, js)
    (a.out / 'report.json').write_text(json.dumps(r, indent=1) + '\n')
    t = text_of(r)
    (a.out / 'report.txt').write_text(t)
    print(t.splitlines()[0])
    print(f"walk_coverage: {a.out / 'report.txt'}")
    if a.no_pin:
        return 0
    env = dict(os.environ, RON_WALK_COVERAGE=str(a.out / 'report.json'))
    return subprocess.run(
        ['zsh', 'tools/check.sh', 'test', '--release', '-p', 'rondata', '--lib', '--',
         '--ignored', '--exact', 'diff::walk_coverage::tests::our_walk_s_coverage_is_as_pinned',
         '--nocapture'], cwd=ROOT, env=env).returncode


if __name__ == '__main__':
    sys.exit(main())
