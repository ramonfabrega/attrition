#!/usr/bin/env python3
"""adler_solve.py — the sample's line solved against run1662's hook (item 4899).

    python3 tools/adler_solve.py units 20268
    python3 tools/adler_solve.py units,guys 20268   # and the joint solve, units the outer
    python3 tools/adler_solve.py goods 20252 --cap 10 --install ~/code/fun/attrition/game
    python3 tools/adler_solve.py groups 6921 --rcx FILE.rcx --take runN/map-*/rontrace.log

`--rcx` and `--take` solve any recording against its `RON_CHECKSUMS` take
instead of the sample against run1662 (item 4904: an orders' file's sums
take names its leaf before a ranges take is booked), one line at a time.

The hook prints each line's Adler-32 alone; ours' bytes are known, and the
sum is linear in them, so theirs' `(Δa, Δb)` against ours names a one-byte
or adjacent two-byte change, and a record ours added, moved or lost is
checked by rebuilding the sum without it (`crates/rondata/src/diff/adler_solve.rs`,
the probe of items 4889, 4893 and 4896 graduated on its third reach).

Two lines, comma-separated, add the joint solve: the second a run of each
record's ranges inside the first (the guys line inside the units line), both
parted with the same `Δa`, names the record whose run carries the change.

`<state>` is our state, `sim.frame`, which pairs with the hook's frame
`<state> − 1` (`checksum_frames`' pairing) — the frame `SAMPLE_LINES`
names as a line's first parting. The walk runs through `tools/check.sh`,
under the host budget, and prints the test's `SOLVE` lines.

Its tests are the module's (`zsh tools/check.sh test --release -p rondata
adler_solve`).
"""
import argparse
import os
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINES = ['units', 'builds', 'walls', 'ammo', 'deaths', 'groups', 'guys', 'leaders', 'cities',
         'items', 'goods', 'world']
TEST = 'diff::sample::tests::the_sample_s_line_solved_on_a_frame'
TEST_ANY = 'diff::adler_solve::tests::a_recording_s_line_solved_on_a_frame'


def command(line, state, rcx=None, take=None):
    """The check.sh line and its environment additions."""
    for one in line.split(','):
        if one not in LINES:
            raise SystemExit(f'{one}: not one of the twelve state lines {LINES}')
    extra = {'RON_ADLER_SOLVE': f'{line}:{state}'}
    test = TEST
    if rcx or take:
        if not (rcx and take) or ',' in line:
            raise SystemExit('--rcx and --take go together, with one line')
        test = TEST_ANY
        extra['RON_ADLER_SOLVE_RCX'] = str(Path(rcx).expanduser())
        extra['RON_ADLER_SOLVE_TAKE'] = str(Path(take).expanduser())
    return (['zsh', str(ROOT / 'tools/check.sh'), 'test', '--release', '-p', 'rondata', test,
             '--', '--exact', '--nocapture', '--test-threads', '1'], extra)


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('line', help='one of ' + ' '.join(LINES))
    ap.add_argument('state', type=int, help="our state (sim.frame); the hook's frame is one less")
    ap.add_argument('--cap', type=int, default=40, help='fits printed per kind')
    ap.add_argument('--record', type=int, help="print each line's short ranges of records with this o")
    ap.add_argument('--install', type=Path, help='exported as RON_INSTALL (needed in a worktree)')
    ap.add_argument('--rcx', help='a recording to solve instead of the sample')
    ap.add_argument('--take', help="its RON_CHECKSUMS take's rontrace.log")
    a = ap.parse_args()
    cmd, extra = command(a.line, a.state, a.rcx, a.take)
    env = dict(os.environ, **extra, RON_ADLER_SOLVE_CAP=str(a.cap))
    if a.record is not None:
        env['RON_ADLER_SOLVE_RECORD'] = str(a.record)
    if a.install:
        env['RON_INSTALL'] = str(a.install.expanduser())
    p = subprocess.run(cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       text=True)
    out = [l for l in p.stdout.splitlines() if l.startswith(('SOLVE', 'skipping', 'test result'))]
    print('\n'.join(out) if out else p.stdout[-4000:])
    if p.returncode or not any(l.startswith('SOLVE') for l in out):
        sys.exit(p.returncode or 1)


if __name__ == '__main__':
    main()
