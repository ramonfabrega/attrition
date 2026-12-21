#!/usr/bin/env python3
"""runs_section.py — a `docs/RUNS.md` section for each take named, from its receipt.

    python3 tools/runs_section.py --spec <tsv> --who "<date, who>" --take "<how it was launched>"
                                  [--takes-log <pass dir>/takes.log] [--write]

A run the queue names is a filed run (DECISIONS 191 §1), and whoever takes
a run files it. The facts of a section are the receipt's: the file and its
hash, the defines, the lane, the clock, the last frame, the seats, what
stands in place. Item 5288 wrote a script for its battery's eight in its
gate's cache, item 5300 copied it with its own prose inside, and the passes
typed theirs by hand; the pass of 2026-12-17, third, had four to file and
kept the shape here (DECISIONS 192 §4). **Every run is one call**: item
5300's lane looped the copy over its eight from the shell, the harness
refused the loop, and the lane read `blocked` to a person for nothing.

The spec is one take a line, tab-separated: the run (`run2517`), the
heading's words after the dash, a lead sentence or `-`, and what the take
holds. The words are the filer's; everything else is read.

`--takes-log` folds in what `takes_agree.py --of` printed for the run in a
pass's or a lane's log (`run2517 against run2498: …`). Without `--write`
the sections are printed and nothing is changed. With it they are appended
to `docs/RUNS.md`, all or none: a run that already has its section, or has
no receipt, stops the call with exit 2 before anything is written.
"""
import argparse
import glob
import hashlib
import json
import os
import re
import sys
from datetime import datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for block in iter(lambda: f.read(1 << 20), b''):
            h.update(block)
    return h.hexdigest()


def home(path):
    """A path as the ledger writes it, under `~`."""
    p, h = str(path), os.path.expanduser('~')
    return '~' + p[len(h):] if p.startswith(h + '/') else p


def receipt(golden, run):
    path = Path(golden) / run / 'receipt.json'
    if not path.is_file():
        raise ValueError(f'{run}: no receipt at {path}')
    d = json.loads(path.read_text())
    return d[-1] if isinstance(d, list) else d


def clock(stamp):
    t = datetime.strptime(stamp, '%Y-%m-%dT%H:%M:%S%z')
    off = t.strftime('%z')
    return t.strftime('%H:%M:%S'), ('−' if off[0] == '-' else '+') + off[1:3] + ':' + off[3:]


def agreements(log, run):
    """`takes_agree.py --of`'s lines for the run, as a log holds them."""
    if not log:
        return []
    out = []
    for line in Path(log).read_text().splitlines():
        m = re.match(rf'{run} against (run\d+): (.*)', line)
        if m:
            out.append(f'against {m.group(1)}, {m.group(2)}')
    return out


def section(run, title, lead, holds, *, golden, who, take, takes_log=None):
    d = receipt(golden, run)
    # A take of a fresh game plays no file (item 5422's packet): its
    # section names none rather than stopping.
    rec = d.get('recording')
    if rec:
        rcx = rec['path']
        size = f', {os.path.getsize(rcx):,} bytes' if os.path.isfile(rcx) else ''
        played = f'The file: `{home(rcx)}`{size}, SHA-256 `{rec["sha256"]}`. '
    else:
        played = 'A fresh game, no file played. '
    defines = ', '.join(f'`{x}`' for x in d['staged']['tracer_defs'])
    launched, zone = clock(d['launched_at'])
    exited, _ = clock(d['exited_at'])
    secs = d['launch_to_exit_seconds']
    end = (f"closed by the original on {d['last_frame']:,}" if d.get('ended_early')
           else f"last frame {d['last_frame']:,}, `ended_early` false")
    tribes = ', '.join(str(p['tribe']) for p in d.get('players', []))
    relaunched = 'none' if not d.get('relaunches') else json.dumps(d['relaunches'])
    mapdir = Path(golden) / run / f"map-{d['map_style']}"
    place = []
    log = mapdir / d.get('gamelog', 'gamelog_p.txt')
    if log.is_file():
        place.append(f'`{log.name}`, {os.path.getsize(log):,} bytes, SHA-256 `{sha(log)}`')
    pieces = sorted(glob.glob(str(mapdir / 'rontrace.ranges*')))
    if pieces:
        total = sum(os.path.getsize(p) for p in pieces)
        place.append(f'`rontrace.ranges`, {total:,} bytes in {len(pieces)} piece(s)')
    packet = mapdir / 'frame-snapshot.bin'
    if packet.is_file():
        place.append(f'`{packet.name}`, {os.path.getsize(packet):,} bytes, SHA-256 `{sha(packet)}`')
    trace = mapdir / 'rontrace.log'
    if trace.is_file():
        place.append(f'`rontrace.log`, {os.path.getsize(trace):,} bytes')
    agree = agreements(takes_log, run)
    lines = [
        f'## {run} — {title} ({who})',
        '',
        (f'{lead} ' if lead and lead != '-' else '')
        + f'{played}The take: {take}, '
        + f"`--end-frame {d['end_frame']}`, the defines {defines}, at the runner's "
        + f"{d['staged'].get('pace', 'real')} pace.",
        f"- **The run**: lane {d['lane']}, launched {launched} {zone}, exited {exited} "
        f"({secs:,.0f} s launch to exit, {d['frames'] / secs:.1f} frames a second), exit {d['exit_code']}, "
        f"`success` {str(d['success']).lower()}, relaunched: {relaunched}, page faults "
        f"{d['page_faults']['count']}. {d['frames']:,} frames, {end}. Map {d['map_style']}."
        + (f" The seats' tribes: {tribes} (`who` 0 the human)." if tribes else ''),
    ]
    if agree:
        lines.append('- **Against its file\'s other takes** (`takes_agree.py --of`): ' + '; '.join(agree) + '.')
    if place:
        lines.append(f'- In place, `{home(mapdir)}/`: ' + '; '.join(place) + '.')
    lines += ['', f'**What it holds**: {holds}', '']
    return '\n'.join(lines)


def read_spec(path):
    rows = []
    for n, line in enumerate(Path(path).read_text().splitlines(), 1):
        if not line.strip() or line.startswith('#'):
            continue
        cells = line.split('\t')
        if len(cells) != 4 or not re.fullmatch(r'run\d+[a-z]?', cells[0]):
            raise ValueError(f'{path}:{n}: a take is its run, its title, its lead or `-`, and what it holds, '
                             f'tab-separated ({len(cells)} cells)')
        rows.append(cells)
    if not rows:
        raise ValueError(f'{path}: no take')
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument('--spec', required=True, help='run, title, lead or -, what it holds; tab-separated, one a line')
    ap.add_argument('--who', required=True, help='the heading\'s parenthesis: the date and who took it')
    ap.add_argument('--take', required=True, help='how the takes were launched, one clause')
    ap.add_argument('--takes-log', help='a log holding `takes_agree.py --of`\'s lines')
    ap.add_argument('--golden', default=os.path.expanduser(os.environ.get('RON_GOLDEN', '~/ron-golden')))
    ap.add_argument('--runs-md', default=str(ROOT / 'docs' / 'RUNS.md'))
    ap.add_argument('--write', action='store_true', help='append the sections to the ledger')
    args = ap.parse_args(argv)
    try:
        rows = read_spec(args.spec)
        ledger = Path(args.runs_md).read_text() if args.write else ''
        out = []
        for run, title, lead, holds in rows:
            if args.write and re.search(rf'^## {run}\b', ledger, re.M):
                raise ValueError(f'{run}: {args.runs_md} already holds its section')
            out.append(section(run, title, lead, holds, golden=args.golden, who=args.who, take=args.take,
                               takes_log=args.takes_log))
    except (ValueError, KeyError, OSError) as e:
        print(f'runs_section: {e!r}' if isinstance(e, KeyError) else f'runs_section: {e}', file=sys.stderr)
        return 2
    text = '\n'.join(out)
    if args.write:
        with open(args.runs_md, 'a') as f:
            f.write(('' if ledger.endswith('\n\n') else '\n' if ledger.endswith('\n') else '\n\n') + text)
        print(f'runs_section: {len(out)} section(s) appended to {args.runs_md}: ' + ', '.join(r[0] for r in rows))
    else:
        print(text)
    return 0


if __name__ == '__main__':
    sys.exit(main())
