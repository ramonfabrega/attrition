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
    'start_walk::tests::the_demand_s_game_to_its_end_on_run1691',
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
    listed = subprocess.check_output([str(exe), '--list', '--format', 'terse'], text=True)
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
                break
        if name is None:
            continue
        key = (rel, first, last)
        count = f['count']
        prev = out.get(key)
        out[key] = (rel, first, last, name, count + (prev[4] if prev else 0))
    return sorted(out.values())


def innermost(spans, rel, line):
    best = None
    for s in spans:
        if s[0] == rel and s[1] <= line <= s[2] and (best is None or s[2] - s[1] < best[2] - best[1]):
            best = s
    return best


SEAM = re.compile(r'\bSEAM\b|seam!')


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
                                     'lines': 0, 'missed': [], 'seam': False})
            e['lines'] += 1
            if c == 0:
                e['missed'].append(n)
    for e in fns.values():
        if e['missed'] and e['line']:
            span = next(s for s in spans if (s[0], s[1], s[3]) == (e['file'], e['line'], e['name']))
            e['seam'] = any(SEAM.search(src[e['file']][k - 1]) for k in range(span[1], span[2] + 1))
    executed = sum(1 for l in files.values() for c in l.values() if c > 0)
    of = sum(len(l) for l in files.values())
    by_file = {rel: [sum(1 for c in l.values() if c > 0), len(l)] for rel, l in sorted(files.items())}
    missed = sorted((e for e in fns.values() if e['missed']), key=lambda e: (e['file'], e['line']))
    for e in missed:
        e['missed'] = len(e['missed'])
    never = [e for e in missed if not e['entered']]
    return {
        'executed': executed, 'of': of,
        'functions': len(fns), 'functions_entered': sum(1 for e in fns.values() if e['entered']),
        'never_entered': len(never), 'never_entered_lines': sum(e['lines'] for e in never),
        'by_file': by_file, 'missed': missed,
    }


def text_of(r):
    pct = 100 * r['executed'] / r['of']
    out = [f"WALK COVERAGE: {r['executed']} of {r['of']} lines ({pct:.1f} %) · functions entered "
           f"{r['functions_entered']} of {r['functions']} · never entered {r['never_entered']} "
           f"({r['never_entered_lines']} lines)", '']
    cur = None
    for e in r['missed']:
        if e['file'] != cur:
            cur = e['file']
            got, of = r['by_file'][cur]
            out.append(f'{cur}  {got} of {of}')
        tag = 'never' if not e['entered'] else 'part'
        seam = ' SEAM' if e['seam'] else ''
        out.append(f"  {e['line']:>6} {e['name']}  {tag} {e['missed']} of {e['lines']}{seam}")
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
