#!/usr/bin/env python3
"""against_original.py [FILE] — a person's game read against the original.

    python3 tools/against_original.py                      # the newest game the app kept
    python3 tools/against_original.py 'Playback - ….rcx'   # that one
    python3 tools/against_original.py FILE --out ~/ron-golden/run2849
    python3 tools/against_original.py FILE --take ~/ron-golden/run2849   # score a take that stands

The client keeps every game it plays (`docs/CLIENT_INPUT.md` §114) as the
file the original records, so the original can play it. This hands the file
to the original on the click-free lane, has it write its twelve state
checksums on every frame, plays the same orders through ours, and prints
where each line first parts: the frame, the game's clock as the bar shows
it (`draw_button_row_area`: fifteen frames a second), and both values.

It waits while a person is at the console (`tools/gamelog/away.sh`), and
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
  - a line parts: each parted line's first frame, clock and values.
Ten minutes of play (9,000 frames) take two to three minutes, away from the
wait for the console and for a slot on a busy host.

Exit 0: no line parts. 1: a line parts. 2: no verdict, with the reason.
"""
import argparse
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
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GOLDEN = Path(os.environ.get('RON_GOLDEN_DIR', os.path.expanduser('~/ron-golden')))
KEPT = Path(os.path.expanduser('~/Library/Application Support/Attrition/Recorded Games'))
# The state take of a game that fights (DECISIONS 188 §4).
DEFS = ('RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY')
LINE = re.compile(r'^(\w+) (\d+)/(\d+)(?:, first differing state (\d+): ours (\S+), original (\S+))?$')


class NoVerdict(Exception):
    pass


def closing_frame(path):
    """The frame the file's closing package stands on: its last eighteen
    bytes, a package of no bytes (`recgame::minted_packages`)."""
    raw = path.read_bytes()
    try:
        data = gzip.decompress(raw) if raw[:2] == b'\x1f\x8b' else raw
    except (OSError, EOFError) as e:
        raise NoVerdict(f'{path} is not whole: {e}')
    if data[:2] != b'\x16\x42' or len(data) < 18:
        raise NoVerdict(f'{path} is no recorded game')
    frame, play, valid, _, size = struct.unpack('<iiiIH', data[-18:])
    if (play, valid, size) != (0, 0, 0) or frame < 1:
        raise NoVerdict(f'{path} has no closing package: not a file of the client\'s')
    return frame


def newest(folder=KEPT):
    """The last game the app kept, by the time it was written."""
    games = sorted(folder.glob('*.rcx'), key=lambda p: p.stat().st_mtime)
    if not games:
        raise NoVerdict(f'no kept game in {folder}')
    return games[-1]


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


def run(cmd, log, **env):
    """`cmd` to `log`; its exit."""
    with open(log, 'w') as f:
        return subprocess.run([str(c) for c in cmd], cwd=ROOT, stdout=f, stderr=subprocess.STDOUT,
                              env=dict(os.environ, **env)).returncode


def wait_for_nobody():
    while subprocess.run(['zsh', 'tools/gamelog/away.sh'], cwd=ROOT, stdout=subprocess.DEVNULL).returncode:
        print(f'a person is at the console; asking again in five minutes ({time.strftime("%T")})', flush=True)
        time.sleep(300)


def take(game, out, last, logs):
    """The original's play of `game`, every state line on every frame, under
    `out`."""
    free = shutil.disk_usage(Path.home()).free >> 30
    floor = int(os.environ.get('RON_FLOOR_GB', 110))
    if free < floor:
        raise NoVerdict(f'{free} GB free, under the floor of {floor}')
    wait_for_nobody()
    print(f'the original plays {last} frames ({clock(last)}) into {out}', flush=True)
    launch = logs / 'launch.log'
    args = ['zsh', 'tools/gamelog/viadriver.sh', 'tools/explore/golden_capture.sh', out, '--recording', game,
            '--end-frame', last, '--allow-early-end', '--cover', 'cover=1', '--log-window', 0, min(31, last),
            '--detail', 'end:MISC', '--timeout', 7200, '--stall-seconds', 300,
            '--hang-seconds', 120]
    for d in DEFS:
        args += ['--tracer-def', d]
    rc = run(args, launch, TMPDIR=tempfile.mkdtemp(prefix='ron-take-', dir='/tmp'), RON_LANE_WAIT='3600')
    said = re.search(r'^log: (.*)$', launch.read_text(), re.M)
    if rc or not said:
        raise NoVerdict(f'the launch exited {rc}: {launch}')
    rc = run(['zsh', 'tools/gamelog/waitrun.sh', said[1]], logs / 'wait.log')
    if rc:
        raise NoVerdict(f'{why(receipt(out), played(out))}\nthe runner\'s log: {said[1]}')


def score(install, game, out, logs):
    maps = [p for p in out.glob('map-*') if p.is_dir()]
    if len(maps) != 1:
        raise NoVerdict(f'{out} holds {len(maps)} takes')
    if run(['zsh', 'tools/check.sh', 'build', '--release', '-p', 'rondata', '--example', 'score_recording'],
           logs / 'build.log'):
        raise NoVerdict(f'the scorer does not build: {logs / "build.log"}')
    rc = run(['zsh', 'tools/check.sh', 'probe', 'score_recording', install, game, maps[0]], logs / 'score.log')
    text = (logs / 'score.log').read_text()
    if rc not in (0, 1):
        raise NoVerdict(f'the scorer exited {rc}:\n{text}')
    rows = report(text)
    if any(r[3] for r in rows) != (rc == 1):
        raise NoVerdict(f'the scorer exited {rc} on these lines:\n{text}')
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('file', nargs='?', type=Path)
    ap.add_argument('--out', type=Path, help='the take\'s directory; default ~/ron-golden/play-<time>')
    ap.add_argument('--take', type=Path, help='score a take that stands, and launch nothing')
    ap.add_argument('--install', type=Path, default=os.environ.get('RON_INSTALL'))
    a = ap.parse_args(argv)
    try:
        common = subprocess.run(['git', 'rev-parse', '--path-format=absolute', '--git-common-dir'], cwd=ROOT,
                                capture_output=True, text=True).stdout.strip()
        install = a.install or Path(common).parent / 'game'
        source = a.file or newest()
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
        rows = score(install, game, out, logs)
    except NoVerdict as e:
        print(f'NO VERDICT: {e}', file=sys.stderr)
        return 2
    print('\n'.join(ended(receipt(out), last) + told(rows)))
    return int(any(r[3] for r in rows))


if __name__ == '__main__':
    sys.exit(main())
