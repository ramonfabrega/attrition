#!/usr/bin/env python3
"""against_original.py [FILE] — a person's game read against the original.

    python3 tools/against_original.py                      # the newest game the app kept
    python3 tools/against_original.py 'Playback - ….rcx'   # that one
    python3 tools/against_original.py FILE --out ~/ron-golden/run2849
    python3 tools/against_original.py FILE --take ~/ron-golden/run2849   # score a take that stands
    python3 tools/against_original.py FILE --app-commit 481b08811        # the build the game was played on

The client keeps every game it plays (`docs/CLIENT_INPUT.md` §114) as the
file the original records, so the original can play it. This hands the file
to the original on the click-free lane, has it write its twelve state
checksums on every frame, plays the same orders through ours, and prints
where each line first parts: the frame, the game's clock as the bar shows
it (`draw_button_row_area`: fifteen frames a second), and both values.

**It reads two builds, and names each.** The tree's simulation is not the
app's: the take is scored by the tree's scorer and again by one built at the
app's commit, kept under `~/Library/Caches/attrition/scorer-<sha>/`. The
commit is `--app-commit`, else the stamp `tools/build_app.py` leaves in the
bundle (`Contents/Resources/commit.txt`); with neither, the first line says
the app's build is not known and the reading is the tree's alone.

It waits while a person is at the console (`tools/gamelog/away.sh`), asked
again when a capture lane is free and right before the launch, and
under the disk's floor it stops (`RON_FLOOR_GB`, 110). The file is copied to
`~/ron-golden/recordings` first, so the game may go on, or the file may go,
while the original plays. One take, never a retry: a take that fails says
so and leaves its log.

What it says, and how long it takes (`docs/CLIENT_INPUT.md` §114.6):
  - the original crashes on a damaged file: `NO VERDICT: the original crashed
    on the file before frame 0`, in half a minute; or it never starts:
    `never reached frame 0`, after two launches of five minutes;
  - the original stops before the file's close: the game's end by its rules
    is scored to that frame, and said; a crash, or two minutes on one frame
    (a package it cannot take), is `NO VERDICT` with the last frame it played;
  - a line parts: each parted line's first frame, clock and values, the take
    that would name the field, and the order nearest before the parting;
  - one side ends the game where the other plays on: said, in the terms of
    `rondata::diff::game_end` (closed on frame `l`, over in ours on `l + 1`).
Ten minutes of play (9,000 frames) take two to three minutes, away from the
wait for the console and for a slot on a busy host.

Exit 0: in every build read, no line parts and the two sides end the game
alike. 1: in one of them a line parts or the ends differ. 2: no verdict, with
the reason: on the take, or on one of the two builds (a reading made before it
is printed). An app's build too old to print its end is said, and moves no exit.
"""
import argparse
import collections
import gzip
import json
import os
import re
import shutil
import struct
import subprocess
import sys
import tempfile
import time
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from build_app import STAMP, commit_of  # noqa: E402

GOLDEN = Path(os.environ.get('RON_GOLDEN_DIR', os.path.expanduser('~/ron-golden')))
KEPT = Path(os.path.expanduser('~/Library/Application Support/Attrition/Recorded Games'))
APPS = (Path(os.path.expanduser('~/Applications/Attrition.app')), Path('/Applications/Attrition.app'))
SCORERS = Path(os.path.expanduser('~/Library/Caches/attrition'))
# Seconds a take waits for a free capture lane, and between two askings.
LANE_WAIT, LANE_POLL = 3600, 20
# The state take of a game that fights (DECISIONS 188 §4).
DEFS = ('RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY')
LINE = re.compile(r'^(\w+) (\d+)/(\d+)(?:, first differing state (\d+): ours (\S+), original (\S+))?$')
OVER = re.compile(r'^ours is over: (?:state (\d+)|on no state)$', re.M)
TAKE = re.compile(r'^one take for every parted line: .*$', re.M)
ORDER = re.compile(r'^frame \d+, slot -?\d+: .*$', re.M)

# One build's reading: what it is called, the twelve lines (`report`), whether
# its scorer prints the end, the first state it holds the game over on (None
# for none), and its next-take line.
Reading = collections.namedtuple('Reading', 'name rows says_end over take')


class NoVerdict(Exception):
    pass


def closing_frame(path):
    """The frame the file's closing package stands on: its last eighteen
    bytes, a package of no bytes (`recgame::minted_packages`)."""
    try:
        raw = path.read_bytes()
        data = gzip.decompress(raw) if raw[:2] == b'\x1f\x8b' else raw
    except (OSError, EOFError, zlib.error) as e:
        raise NoVerdict(f'{path} is not whole: {e}')
    if data[:2] != b'\x16\x42' or len(data) < 18:
        raise NoVerdict(f'{path} is no recorded game')
    frame, play, valid, _, size = struct.unpack('<iiiIH', data[-18:])
    if (play, valid, size) != (0, 0, 0) or frame < 1:
        raise NoVerdict(f'{path} has no closing package: not a file of the client\'s')
    return frame


def kept(folder):
    """The games the app kept, oldest first by the time each was written."""
    games = []
    for p in folder.glob('*.rcx'):
        try:
            games.append((p.stat().st_mtime, p))
        except OSError:
            pass
    return [(p, t) for t, p in sorted(games)]


def newest(folder=KEPT):
    """The last game the app kept."""
    games = kept(folder)
    if not games:
        raise NoVerdict(f'no kept game in {folder}')
    return games[-1][0]


def listed(folder, source):
    """Every kept game with its time and its closing frame, newest last, and
    which one is read. A file with no closing frame is listed with why."""
    games = kept(folder)
    if not games:
        return []
    out = [f'{len(games)} kept game{"s" * (len(games) != 1)} in {folder}, the newest last:']
    read = False
    for p, t in games:
        try:
            last = closing_frame(p)
            what = f'closes on frame {last} ({clock(last)})'
        except NoVerdict as e:
            what = 'not whole: ' + str(e).removeprefix(f'{p} ')
        this = p.resolve() == source.resolve()
        read |= this
        out.append(f'  {time.strftime("%Y-%m-%d %H:%M:%S", time.localtime(t))}  {p.name}: {what}'
                   + ('  <- this one is read' if this else ''))
    if not read:
        out.append(f'None of them is read: {source} is.')
    elif len(games) > 1:
        out.append('The others are read by naming them: python3 tools/against_original.py FILE')
    return out


def clock(frame):
    """The bar's clock at `frame`."""
    s = frame // 15
    return f'{s // 3600}:{s // 60 % 60:02}:{s % 60:02}'


def report(text):
    """The scorer's print, read: `[(line, agreed, states, parting)]`, where
    a parting is `(frame, ours, original)` or None. Twelve lines or no
    verdict."""
    rows = []
    for line in text.splitlines():
        m = LINE.match(line)
        if m:
            part = (int(m[4]), m[5], m[6]) if m[4] else None
            rows.append((m[1], int(m[2]), int(m[3]), part))
    if len(rows) != 12:
        raise NoVerdict(f'the scorer printed {len(rows)} of the twelve lines:\n{text}')
    return rows


def receipt(out):
    """The take's own record, the runner's `receipt.json`; empty when it
    wrote none."""
    for p in sorted(out.glob('map-*/receipt.json')):
        try:
            return json.loads(p.read_text())
        except ValueError:
            pass
    return {}


def played(out):
    """The last frame the original's trace holds, whatever became of the
    take; None before the first."""
    sys.path.insert(0, str(ROOT / 'tools/explore'))
    import unattended_capture
    frames = [unattended_capture.trace_frames_so_far(p) for p in out.glob('map-*/rontrace.log')]
    return max((f for f in frames if f is not None), default=None)


def why(d, frame=None):
    """Why a take has no verdict, off its record: the start that never came,
    the frame it died on (the trace's last), or the runner's own words."""
    words = d.get('error') or d.get('cleanup_error') or 'it left no record'
    if 'stalled before frame 0' in words:
        return f'the original never reached frame 0: it refuses the file, or the display slept ({words})'
    if frame is not None:
        return f'the take failed with the original on frame {frame} ({clock(frame)}): {words}'
    if 'fault' in words or 'process failed' in words:
        return f'the original crashed on the file before frame 0 ({words})'
    return f'the take failed before frame 0: {words}'


def ended(d, last):
    """A line for a game the original ended before the file's close."""
    f = d.get('last_frame')
    if not d.get('ended_early') or not isinstance(f, int):
        return []
    return [f'The original ended the game on frame {f} ({clock(f)}); the file goes on to {last} ({clock(last)}). '
            'Every line is read to that frame.']


def ends(d, last, r):
    """The two sides' ends compared for one build: `(lines, differ)`. The
    original closes a game on its receipt's `last_frame` `l` and prints no
    state for the tick that ends it; ours is over on state `l + 1` and on
    none before (`crates/rondata/src/diff/game_end.rs:1`'s head, asserted by
    `every_game_the_original_closes_ends_on_its_tick_in_ours`:
    `e.over == Some(e.last + 1)`). So ours over on state `f` closed on
    `f - 1`."""
    theirs = d.get('last_frame') if d.get('ended_early') else None
    if not r.says_end:
        return [f'{r.name} prints no end: where it ends the game is not compared.'], False
    ours = None if r.over is None else r.over - 1
    if theirs is None:
        # Over on the state after the last one played: that tick is one the
        # original's take never ran, so nothing is known to differ.
        if ours is None or ours >= d.get('last_frame', last):
            return [], False
        return [f'The ends differ: {r.name} ends the game on frame {ours} ({clock(ours)}), and the original '
                f'plays on to frame {d.get("last_frame", last)}.'], True
    if ours == theirs:
        return [f'{r.name} ends the game on the same frame, {ours}.'], False
    if ours is None:
        return [f'The ends differ: the original ends the game on frame {theirs} ({clock(theirs)}), and {r.name} '
                'plays on past it.'], True
    return [f'The ends differ: {r.name} ends the game on frame {ours} ({clock(ours)}), and the original on '
            f'frame {theirs} ({clock(theirs)}).'], True


def parting(rows):
    """The first state any line parts on, or None."""
    return min((r[3][0] for r in rows if r[3]), default=None)


def disagreement(tree, app):
    """Where the two builds' readings differ, in one sentence. A line that
    parts from the original in one build on a state the other still agrees
    on, or parts with another value there, has the builds apart by then."""
    apart = [min(p[0] for p in (a[3], b[3]) if p) for a, b in zip(tree.rows, app.rows) if a[3] != b[3]]
    if not apart:
        return []
    told_apart = []
    for r in (tree, app):
        first = parting(r.rows)
        told_apart.append(f'{r.name} ' + ('is whole' if first is None else
                                          f'first parts on frame {first} ({clock(first)})'))
    f = min(apart)
    return [f'The two builds disagree: {", ".join(told_apart)}. By frame {f} ({clock(f)}) '
            'the game the person saw had left the game the tree replays.']


def told(rows):
    """The report's lines, the earliest parting first."""
    parted = sorted((r for r in rows if r[3]), key=lambda r: r[3][0])
    states = rows[0][2]
    if not parted:
        return [f'No line parts: all twelve agree on {states} of {states} frames ({clock(states - 1)} of play).']
    out = [f'{len(parted)} of 12 lines part, of {states} frames ({clock(states - 1)} of play):']
    for name, agreed, _, (frame, ours, theirs) in parted:
        out.append(f'  {name:9} first parts on frame {frame} ({clock(frame)}): ours {ours}, '
                   f'original {theirs}; {agreed} frames agree')
    out.append('  whole: ' + (', '.join(r[0] for r in rows if not r[3]) or 'none'))
    return out


def run(cmd, log, cwd=None, **env):
    """`cmd` to `log`; its exit."""
    with open(log, 'w') as f:
        return subprocess.run([str(c) for c in cmd], cwd=cwd or ROOT, stdout=f, stderr=subprocess.STDOUT,
                              env=dict(os.environ, **env)).returncode


def away():
    """`tools/gamelog/away.sh`'s exit and what it said."""
    r = subprocess.run(['zsh', 'tools/gamelog/away.sh'], cwd=ROOT, capture_output=True, text=True)
    return r.returncode, (r.stderr or r.stdout).strip()


def wait_for_nobody():
    """Returns True when it had to wait. Three askings in a row with no
    reading are no verdict: nobody knows who is there."""
    waited, blind = False, 0
    while True:
        rc, said = away()
        if rc == 0:
            return waited
        waited = True
        if rc == 1:
            blind = 0
            print(f'a person is at the console; asking again in five minutes ({time.strftime("%T")})', flush=True)
            time.sleep(300)
            continue
        blind += 1
        if blind == 3:
            raise NoVerdict(f'whether a person is at the console cannot be read, asked three times: '
                            f'away.sh exited {rc}: {said}')
        time.sleep(10)


def lane_free():
    """Whether a lane of the capture pool would take a launch now, by the
    launcher's own lock (`winelaunch.sh`, `ron_lane_state`)."""
    sys.path.insert(0, str(ROOT / 'tools/explore'))
    import unattended_capture as uc
    for n in range(1, uc.lane_paths(uc.lane_env(1))['max'] + 1):
        env = uc.lane_env(n)
        if uc.admitted(uc.lane_paths(env)) and uc.lane('ron_lane_state', env).returncode == 0:
            return True
    return False


# The runner's words when another launch took the lane first (`pool_lane`).
LANE_HELD = 'every lane of the pool is held'


def launched(args, logs):
    """One launch, once a lane is free and nobody is at the console, in that
    order: the lane may take an hour, and the person may be back by then. The
    runner does not wait (`--lane-wait 0`): one that finds the lane taken
    after all is refused before it writes anything, and both are asked again.
    The runner's log and its waiter's exit."""
    launch, waited = logs / 'launch.log', 0
    while True:
        while not lane_free():
            if waited >= LANE_WAIT:
                raise NoVerdict(f'no capture lane came free in {LANE_WAIT // 60} minutes; the game is still kept')
            if waited % 300 == 0:
                print(f'every capture lane is held; waiting ({time.strftime("%T")})', flush=True)
            time.sleep(LANE_POLL)
            waited += LANE_POLL
        if wait_for_nobody():
            continue
        rc = run(args, launch, TMPDIR=tempfile.mkdtemp(prefix='ron-take-', dir='/tmp'))
        said = re.search(r'^log: (.*)$', launch.read_text(), re.M)
        if rc or not said:
            raise NoVerdict(f'the launch exited {rc}: {launch}')
        rc = run(['zsh', 'tools/gamelog/waitrun.sh', said[1]], logs / 'wait.log')
        if not rc or LANE_HELD not in (logs / 'wait.log').read_text():
            return said[1], rc
        waited += LANE_POLL
        if waited >= LANE_WAIT:
            raise NoVerdict(f'every capture lane was taken first, for {LANE_WAIT // 60} minutes')
        time.sleep(LANE_POLL)


def take(game, out, last, logs):
    """The original's play of `game`, every state line on every frame, under
    `out`."""
    free = shutil.disk_usage(Path.home()).free >> 30
    floor = int(os.environ.get('RON_FLOOR_GB', 110))
    if free < floor:
        raise NoVerdict(f'{free} GB free, under the floor of {floor}')
    print(f'the original plays {last} frames ({clock(last)}) into {out}', flush=True)
    args = ['zsh', 'tools/gamelog/viadriver.sh', 'tools/explore/golden_capture.sh', out, '--recording', game,
            '--end-frame', last, '--allow-early-end', '--cover', 'cover=1', '--log-window', 0, min(31, last),
            '--detail', 'end:MISC', '--timeout', 7200, '--stall-seconds', 300,
            '--hang-seconds', 120, '--lane-wait', 0]
    for d in DEFS:
        args += ['--tracer-def', d]
    log, rc = launched(args, logs)
    if rc:
        raise NoVerdict(f'{why(receipt(out), played(out))}\nthe runner\'s log: {log}')


def resolved(commit):
    """The full SHA `commit` names here, or None. A stamp of a tree that was
    not clean names the commit it stood on."""
    r = subprocess.run(['git', 'rev-parse', '--verify', '--quiet', f'{commit.removesuffix("-dirty")}^{{commit}}'],
                       cwd=ROOT, capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def app_build(flag, apps):
    """The commit the app was built from and where that was read, or
    `(None, why not)`."""
    if flag:
        if not resolved(flag):
            raise NoVerdict(f'--app-commit {flag} names no commit of this repository')
        return flag, '--app-commit'
    for app in apps:
        try:
            stamp = (app / STAMP).read_text().strip()
        except OSError:
            continue
        if stamp and not stamp.startswith('-') and resolved(stamp):
            return stamp, str(app / STAMP)
        return None, f'{app / STAMP} reads {stamp!r}, no commit of this repository'
    return None, 'no app carries a commit stamp, and no --app-commit was given'


def short(commit):
    return commit[:9] + '-dirty' * commit.endswith('-dirty')


def scorer_at(commit, logs):
    """A tree of `commit` with its scorer built in it, outside this one:
    made once, reused while the binary stands."""
    sha = resolved(commit)
    tree = SCORERS / f'scorer-{sha[:9]}'
    if not (tree / 'target/release/examples/score_recording').is_file():
        print(f'building the scorer at {sha[:9]} in {tree}: some minutes, once', flush=True)
        log = logs / 'app-build.log'
        if not tree.is_dir():
            part, tar = tree.with_name(f'{tree.name}.part'), logs / 'app.tar'
            shutil.rmtree(part, ignore_errors=True)
            part.mkdir(parents=True)
            if run(['git', 'archive', '-o', tar, sha], log) or run(['tar', '-xf', tar, '-C', part], log):
                raise NoVerdict(f'commit {sha[:9]} does not unpack: {log}')
            tar.unlink(missing_ok=True)
            part.rename(tree)
        if run(['zsh', 'tools/check.sh', 'build', '--release', '-p', 'rondata', '--example', 'score_recording'],
               log, cwd=tree, CARGO_TARGET_DIR=str(tree / 'target')):
            raise NoVerdict(f'the scorer at {sha[:9]} does not build: {log}')
    return tree


def score(name, tree, install, game, out, logs, tag):
    """`out`'s take scored by the scorer that stands built in `tree`."""
    maps = [p for p in out.glob('map-*') if p.is_dir()]
    if len(maps) != 1:
        raise NoVerdict(f'{out} holds {len(maps)} takes')
    log = logs / f'{tag}score.log'
    rc = run(['zsh', 'tools/check.sh', 'probe', 'score_recording', install, game, maps[0]], log, cwd=tree)
    text = log.read_text()
    if rc not in (0, 1):
        raise NoVerdict(f'{name}: the scorer exited {rc}:\n{text}')
    rows = report(text)
    if any(r[3] for r in rows) != (rc == 1):
        raise NoVerdict(f'{name}: the scorer exited {rc} on these lines:\n{text}')
    over, next_take = OVER.search(text), TAKE.search(text)
    return Reading(name, rows, bool(over), int(over[1]) if over and over[1] else None, next_take and next_take[0])


def orders(game, state, logs):
    """The order nearest before `state`, off the file's own packages by the
    tree's decoder (`rondata::input::nearest_before`)."""
    log = logs / 'orders.log'
    rc = run(['zsh', 'tools/check.sh', 'probe', 'score_recording', '--orders-before', state, game], log)
    found = ORDER.findall(log.read_text())
    if rc:
        return [f'The order nearest before frame {state} was not read: {log}']
    if not found:
        return [f'No order stands before frame {state}.']
    return [f'The order nearest before frame {state} (an order of frame {state - 1} shows first there):',
            *(f'  {o}' for o in found)]


def reading(r, d, last, game, logs):
    """One build's reading: its lines, and whether it is anything but whole
    with the ends alike."""
    lines, differ = ends(d, last, r)
    lines = [line[0].upper() + line[1:] for line in lines]
    out = told(r.rows) + lines
    first = parting(r.rows)
    if first is not None:
        out += [r.take or f'{r.name} prints no next take.'] + orders(game, first, logs)
    return out, differ or first is not None


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('file', nargs='?', type=Path)
    ap.add_argument('--out', type=Path, help='the take\'s directory; default ~/ron-golden/play-<time>')
    ap.add_argument('--take', type=Path, help='score a take that stands, and launch nothing')
    ap.add_argument('--app-commit', metavar='SHA', help='the commit the app the game was played on was built '
                                                        'from; default the stamp in the installed bundle')
    ap.add_argument('--install', type=Path, default=os.environ.get('RON_INSTALL'))
    a = ap.parse_args(argv)
    try:
        commit, where = app_build(a.app_commit, APPS)
        if commit:
            print(f'The app\'s build is {short(commit)} ({where}).', flush=True)
        else:
            print(f'The app\'s build is not known ({where}): this reading is the tree\'s simulation alone.',
                  flush=True)
        common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], cwd=ROOT,
                                capture_output=True, text=True).stdout.strip()
        install = a.install or Path(common).parent / 'game'
        source = a.file or newest(KEPT)
        for line in listed(KEPT, source):
            print(line, flush=True)
        last = closing_frame(source)
        print(f'{source}: closes on frame {last} ({clock(last)})', flush=True)
        if a.take:
            out, game = a.take.resolve(), source.resolve()
            if not out.is_dir():
                raise NoVerdict(f'no take at {out}')
        else:
            out = (a.out or GOLDEN / time.strftime('play-%Y%m%d-%H%M%S')).resolve()
            game = GOLDEN / 'recordings' / f'{out.name}.rcx'
            if out.exists() or game.exists():
                raise NoVerdict(f'{out if out.exists() else game} stands already')
            shutil.copyfile(source, game)
            last = closing_frame(game)
        logs = Path(tempfile.mkdtemp(prefix='against-original-'))
        print(f'logs: {logs}', flush=True)
        if not a.take:
            take(game, out, last, logs)
        if run(['zsh', 'tools/check.sh', 'build', '--release', '-p', 'rondata', '--example', 'score_recording'],
               logs / 'build.log'):
            raise NoVerdict(f'the scorer does not build: {logs / "build.log"}')
        d = receipt(out)
        print('\n'.join(ended(d, last)), end='\n' if ended(d, last) else '')
        here = commit_of(ROOT)
        tree = score(f'the tree ({short(here)})', ROOT, install, game, out, logs, '')
        lines, parted = reading(tree, d, last, game, logs)
        print('\n'.join(['', f'== The tree\'s simulation, {short(here)} ==', *lines]), flush=True)
        dirty = '-dirty' in f'{commit}{here}'
        if commit and not dirty and resolved(commit) == here:
            print('The app\'s build is this same commit: one reading serves both.')
        elif commit:
            app = score(f'the app\'s build ({short(commit)})', scorer_at(commit, logs), install, game, out, logs, 'app-')
            lines, off = reading(app, d, last, game, logs)
            parted |= off
            if commit.endswith('-dirty'):
                lines.append(f'The app was built from a tree with changes of its own over {commit[:9]}: those are '
                             'not in this reading.')
            print('\n'.join(['', f'== The app\'s build, {short(commit)} ==', *lines, '',
                             *(disagreement(tree, app) or [
                                 'The two builds agree: ' + ('every line is whole in both.' if parting(tree.rows) is None
                                                             else 'each line parts on the same frame, with the same '
                                                             'value, in both.')])]))
        else:
            print('This is the tree\'s simulation alone: the app\'s build is not known, and may read otherwise.')
    except NoVerdict as e:
        sys.stdout.flush()
        print(f'NO VERDICT: {e}', file=sys.stderr)
        return 2
    return int(parted)


if __name__ == '__main__':
    sys.exit(main())
