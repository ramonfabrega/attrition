#!/usr/bin/env python3
"""adler_solve.py — a game's line solved against its take's hook (items 4899, 4886).

    python3 tools/adler_solve.py GAME.rcx TAKE_DIRECTORY|rontrace.log units 9896 --install ~/code/fun/attrition/game
    python3 tools/adler_solve.py units 20268        # the sample against run1662
    python3 tools/adler_solve.py units,guys 20268   # and the joint solve, units the outer
    python3 tools/adler_solve.py goods 20252 --cap 10 --install ~/code/fun/attrition/game
    python3 tools/adler_solve.py groups 6921 --rcx FILE.rcx --take runN/map-*/rontrace.log   # item 4904's spelling

A recording and a take's directory are its first two arguments, as
`score_recording` and `print_ranges` take them (DECISIONS 167 §6): the start
is built as the playback builds it, and the sums are the take's
`rontrace.log`, or its `rontrace.log.sums` once the freeze has taken the
log (`take_log`). With neither, the game is the 2017 sample against run1662.
`--rcx` and `--take` are the same two (item 4904 freed the tool beside item
4886, one line at a time; its flags are kept).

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

**Only a line that starts `SOLVE` is printed.** A probe added to the walk
prints `SOLVE …` or nothing reaches you (item 5122 spent two runs on it),
and the walk's `RON_DEBUG_*` prints are read by running the tool's own
`check.sh` line with its `RON_ADLER_SOLVE*` variables and the debug variable
set, stderr whole (item 5124). The walk prints units, ammo, armies and
leaders that way (`RON_DEBUG_UNIT`, `RON_DEBUG_AMMO`; items 5109, 5117).

Its tests are the module's (`zsh tools/check.sh test --release -p rondata
adler_solve`).
"""
import argparse
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
LINES = ['units', 'builds', 'walls', 'ammo', 'deaths', 'groups', 'guys', 'leaders', 'cities',
         'items', 'goods', 'world']
TEST = 'diff::sample::tests::the_sample_s_line_solved_on_a_frame'


def take_log(take):
    """The path the walk reads a take's sums from. A take the freeze has
    taken holds `rontrace.log.sums` and `rontrace.log.zst` and no
    `rontrace.log`, which the walk looks up by name in a directory: item 5156
    was refused run2209, the take its row's score reads. The sums file is
    named outright there, and the walk reads it."""
    take = Path(take).expanduser().resolve()
    sums = take / 'rontrace.log.sums'
    if take.is_dir() and not (take / 'rontrace.log').exists() and sums.exists():
        return sums
    return take


def command(line, state, game=None, take=None):
    """The check.sh line and its environment additions: a game and its take
    together, or neither (the sample)."""
    for one in line.split(','):
        if one not in LINES:
            raise SystemExit(f'{one}: not one of the twelve state lines {LINES}')
    if (game is None) != (take is None):
        raise SystemExit('a recording and its take go together')
    env = {'RON_ADLER_SOLVE': f'{line}:{state}'}
    if game is not None:
        for what, path in (('recording', game), ('take', take)):
            if not Path(path).expanduser().exists():
                raise SystemExit(f'{path}: no such {what}')
        env['RON_ADLER_SOLVE_GAME'] = str(Path(game).expanduser().resolve())
        env['RON_ADLER_SOLVE_TAKE'] = str(take_log(take))
    return (['zsh', str(ROOT / 'tools/check.sh'), 'test', '--release', '-p', 'rondata', TEST,
             '--', '--exact', '--nocapture', '--test-threads', '1'], env)


MODULUS = 65521  # Adler-32's


def caution(out):
    """A line to print under a solve whose one-byte fits prove little (item 4953).

    The sums pin a one-byte change by `Δa` (the byte's change) and `Δb` (its
    place, mod 65,521). A line shorter than the modulus has every place in
    reach, so some byte of the right value is nearly always there to be
    named: row 46's lone fit on 11980 named a slot no seat held, and the
    parting was a draw. The fit is a candidate to weigh by its record and
    field, never a finding by itself."""
    size = fits = None
    for l in out:
        m = re.match(r'SOLVE sums: .*; bytes (\d+)', l)
        if m:
            size = int(m.group(1))
        m = re.match(r'SOLVE one byte: (\d+) fits', l)
        if m:
            fits = int(m.group(1))
    if size is None or not fits or size >= MODULUS:
        return None
    return (f'SOLVE note: the line is {size} bytes, under {MODULUS}, so a one-byte fit is nearly free '
            '(item 4953): weigh it by its record and field against the order on that frame, and by '
            "the frame's seed against the trace's stepped seeds, before it is called the leaf")


def stale(out):
    """A line to print under a solve whose every line agrees (item 5155).

    A booked word is the tree's it was scored on. A lane is spawned off the
    booking commit, before its gate, and a merge that lands two rules can
    move the row past its word: both sums then read equal on the booked
    state and there is nothing to solve. The row is scored first."""
    sums = [l for l in out if l.startswith('SOLVE sums:')]
    if not sums or not all(re.search(r'; da 0 db 0\s*$', l) for l in sums):
        return None
    return ('SOLVE note: ours and theirs agree on this state, so the booked word is stale on this tree '
            '(a merge moved the row; item 5155): score the row before reading further, `zsh tools/check.sh '
            'probe score_recording INSTALL GAME.rcx TAKE`')


def unsolvable(state):
    """Why `state` has no solve, or None. Our state pairs with the hook's
    frame one less, and no take holds frame −1: three of the eighteenth's
    rows parted on state 0 and the solver printed nothing, exit 1 (parked
    5103a). A state-0 parting is read off a ranges take from the start."""
    if state < 1:
        return (f'state {state} pairs with the hook\'s frame −1, which no take holds: read a state-0 parting '
                'off a ranges take from the start instead (`RNG_FROM` at its default, then `print_ranges … 0 0`; '
                'item 5101)')
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('args', nargs='+', metavar='[GAME.rcx TAKE] LINE STATE',
                    help='a recording and its take (a directory or its rontrace.log), then one '
                    'of ' + ' '.join(LINES) + ' (comma-separated for two) and our state '
                    "(sim.frame; the hook's frame is one less)")
    ap.add_argument('--cap', type=int, default=40, help='fits printed per kind')
    ap.add_argument('--record', type=int, help="print each line's short ranges of records with this o")
    ap.add_argument('--install', type=Path, help='exported as RON_INSTALL (needed in a worktree)')
    ap.add_argument('--rcx', help='a recording to solve instead of the sample (GAME.rcx)')
    ap.add_argument('--take', help="its take: a directory or its RON_CHECKSUMS rontrace.log (TAKE)")
    a = ap.parse_args()
    if len(a.args) not in (2, 4):
        ap.error('want LINE STATE, or GAME.rcx TAKE LINE STATE')
    *given, line, state = a.args
    if a.rcx or a.take:
        if given:
            ap.error('a recording and its take as arguments or as --rcx and --take, not both')
        given = [a.rcx, a.take]
    try:
        state = int(state)
    except ValueError:
        ap.error(f'{state}: the state is a number')
    if unsolvable(state):
        ap.error(unsolvable(state))
    cmd, extra = command(line, state, *given)
    env = dict(os.environ, **extra, RON_ADLER_SOLVE_CAP=str(a.cap))
    if a.record is not None:
        env['RON_ADLER_SOLVE_RECORD'] = str(a.record)
    if a.install:
        env['RON_INSTALL'] = str(a.install.expanduser())
    p = subprocess.run(cmd, cwd=ROOT, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                       text=True)
    out = [l for l in p.stdout.splitlines() if l.startswith(('SOLVE', 'skipping', 'test result'))]
    if not any(l.startswith('SOLVE') for l in out):
        # No solve printed: the panic says why (a missing take, a frame the hook lacks).
        lines = p.stdout.splitlines()
        out = [l for i, l in enumerate(lines)
               if 'panicked' in l or (i and 'panicked' in lines[i - 1])] + out
    for note in (caution(out), stale(out)):
        if note:
            out.append(note)
    print('\n'.join(out) if out else p.stdout[-4000:])
    if p.returncode or not any(l.startswith('SOLVE') for l in out):
        sys.exit(p.returncode or 1)


if __name__ == '__main__':
    main()
