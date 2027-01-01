#!/usr/bin/env python3
"""lane_gates.py — where a landing's lane-gate minutes go, from the lanes'
own transcripts (item 5343, the gate lane; DECISIONS 196 §2).

`tools/tranche.py` says how long a lane waited and on what class of
command; `tools/gates.py` reads the booking gates' logs. Neither says what a
lane's own gates spent: most lanes write their gate log to a job's tmp dir
or `/tmp`, and those are gone by the pass. The transcript keeps the one
thing needed: the launch (`release_gate.py … --lane`) and, on the read that
follows, the gate's own `Gate minutes:`, `Gate steps:`, `Admission wait:`
and `Lane verdict:` lines. This pairs them, run by run:

  wall      launch to the first read that carries the gate's minutes
  steps     the `Gate minutes:` line, step by step
  how       full (the release step ran) or stopped (a red before it, or beside it)
  beside    the mean number of other gates running over the run's wall:
            the other lanes' gates from the same transcripts, and every
            `gate-*.log` under the gates directory (birth to last write)

    python3 tools/lane_gates.py --base f6bbf114a     # the tranche's Book commits
    python3 tools/lane_gates.py 5330 5331            # items by number
    python3 tools/lane_gates.py --runs …             # one row a gate run

A read made with `grep -n` prints `3196:Gate minutes: …`; the lines are
matched past that prefix (item 5348: item 5346's final gate was read so and
went uncounted). Since item 5344 a lane gate keeps its own log under
`gates/item-N/gate-<stamp>-<pid>.log`; a kept log fills the run its launch
paired with when the transcript never read the minutes, and it alone
carries the release slot's `Lane release:` wait (the `slot_s` column).

Nothing here is inference beyond the pairing: every figure is a line the
gate printed. The last line is the landing's: minutes a landing by step,
the final gate against the gates before it, and a full gate's wall by how
many gates stood beside it.
"""

from __future__ import annotations

import argparse
import glob
import json
import os
import re
import sys
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import tranche  # noqa: E402

PROJECTS = [Path.home() / '.claude/projects', Path.home() / '.lore/archive/claude/projects']
WELL = '-Users-rf-studio-code-fun-attrition--claude-worktrees-att-{item}'
GATES = Path.home() / 'Library/Caches/attrition/gates'

# A line as the gate printed it, or as `grep -n` / `grep -n <file>` quotes it.
GREP = r'^(?:[^\s:]+:)?(?:\d+[:-])?'
GATE_MINUTES = re.compile(GREP + r'(Gate minutes: pins \d[^\n]*)', re.M)
GATE_STEPS = re.compile(GREP + r'(Gate steps: [^\n]*)', re.M)
ADMISSION = re.compile(GREP + r'Admission wait: (\d+(?:\.\d+)?) s over (\d+) leases[^\n]*', re.M)
VERDICT = re.compile(GREP + r'Lane verdict: ([^\n(:]*)', re.M)
# A release step another's red stopped has its minutes and ran no whole suite (items 5788, 5791); nor did one
# stopped before its command was started (item 5801).
STOPPED = re.compile(GREP + r'Step (?:stopped|not begun): release\b', re.M)
SLOT_WAITED = re.compile(GREP + r'Lane release: waited (\d+) s for slot', re.M)
SLOT_AT_ONCE = re.compile(GREP + r'Lane release: slot \d+ of \d+, taken at once', re.M)
KEPT = re.compile(r'gate-(\d{8}T\d{6})-\d+\.log$')
STEP = re.compile(r'([a-z][a-z ]*?) (\d+\.\d)')


def text_of(content) -> str:
    """A user record's text: its own text blocks and its tool results."""
    if isinstance(content, str):
        return content
    out = []
    for b in content if isinstance(content, list) else ():
        if isinstance(b, dict):
            if b.get('type') == 'text':
                out.append(b.get('text', ''))
            elif b.get('type') == 'tool_result':
                out.append(text_of(b.get('content')))
    return '\n'.join(out)


def is_launch(command: str) -> bool:
    """A lane gate started, not a read of one's log."""
    return ('tools/release_gate.py' in command and '--lane' in command
            and not command.lstrip().startswith(('grep', 'cat', 'tail', 'sed', 'head')))


def steps_of(line: str) -> dict[str, float]:
    """`Gate minutes: pins 0.0, offline 0.7, …; not reached: …` → minutes by step."""
    ran = line.split(':', 1)[1].split(';')[0]
    return {k.strip(): float(v) for k, v in STEP.findall(ran)}


def runs_of(records) -> list[dict]:
    """Each lane gate a transcript launched, paired with the first read after
    it that carries a real `Gate minutes:` line (a grep of the test file's
    all-zero fixtures is not one)."""
    runs: list[dict] = []
    for r in records:
        content = (r.get('message') or {}).get('content')
        stamp = r.get('timestamp')
        if r.get('type') == 'assistant' and isinstance(content, list):
            for b in content:
                if isinstance(b, dict) and b.get('type') == 'tool_use' and \
                        is_launch((b.get('input') or {}).get('command', '')):
                    runs.append({'start': stamp, 'end': None, 'steps': {}, 'gate_steps': '',
                                 'admission_s': None, 'verdict': None, 'slot_s': None})
        elif r.get('type') == 'user' and runs and runs[-1]['end'] is None:
            text = text_of(content)
            lines = [m for m in GATE_MINUTES.findall(text) if 'pins 0.0, offline 0.0' not in m]
            if not lines:
                continue
            run = runs[-1]
            run['end'] = stamp
            read_summary(run, text, lines[-1])
    for run in runs:
        finish(run)
    return runs


def read_summary(run: dict, text: str, minutes: str) -> None:
    """The gate's own summary lines, from a transcript read or a kept log."""
    run['steps'] = steps_of(minutes)
    s = GATE_STEPS.findall(text)
    run['gate_steps'] = s[-1] if s else ''
    run['cut'] = bool(STOPPED.search(text))
    a = ADMISSION.findall(text)
    run['admission_s'] = float(a[-1][0]) if a else None
    v = VERDICT.findall(text)
    run['verdict'] = v[-1].strip() if v else None
    w = SLOT_WAITED.findall(text)
    run['slot_s'] = float(w[-1]) if w else (0.0 if SLOT_AT_ONCE.search(text) else run.get('slot_s'))


def finish(run: dict) -> None:
    run['full'] = 'release' in run['steps'] and not run.get('cut')
    run['wall'] = (round((ts(run['end']) - ts(run['start'])) / 60, 1)
                   if run['start'] and run['end'] else None)


def kept_runs(directory: Path) -> list[dict]:
    """Each kept lane-gate log under `directory` (`gates/item-N/`, item 5344):
    start from its stamp (local time), end at its last write."""
    out = []
    for f in sorted(directory.glob('gate-*.log')):
        m = KEPT.search(f.name)
        if not m:
            continue
        start = datetime.strptime(m.group(1), '%Y%m%dT%H%M%S').astimezone().astimezone(timezone.utc)
        end = datetime.fromtimestamp(f.stat().st_mtime, timezone.utc)
        run = {'start': start.isoformat(), 'end': None, 'steps': {}, 'gate_steps': '',
               'admission_s': None, 'verdict': None, 'slot_s': None, 'kept': str(f)}
        text = f.read_text(errors='replace')
        lines = [m for m in GATE_MINUTES.findall(text) if 'pins 0.0, offline 0.0' not in m]
        if lines:
            run['end'] = end.isoformat()
            read_summary(run, text, lines[-1])
        finish(run)
        out.append(run)
    return out


def merge_kept(runs: list[dict], kept: list[dict], within: float = 120.0, slack: float = 5.0) -> list[dict]:
    """Each kept log joins the transcript run launched within `within` s
    before it (its stamp is cut to the second, so up to `slack` s after it
    too): an unread run takes the kept log's figures, a read one its slot
    wait. A kept log no launch names is a run of its own."""
    out = list(runs)
    for k in kept:
        t = ts(k['start'])
        near = [r for r in runs if r['start'] and -slack <= t - ts(r['start']) <= within]
        if not near:
            out.append(k)
            continue
        r = near[-1]
        r['kept'] = k['kept']
        r['full'] = r['full'] and k['full']  # What a lane read of its log may be the last lines alone.
        if r['wall'] is None and k['wall'] is not None:
            for key in ('end', 'steps', 'gate_steps', 'admission_s', 'verdict', 'full', 'wall'):
                r[key] = k[key]
        if k['slot_s'] is not None:
            r['slot_s'] = k['slot_s']
    out.sort(key=lambda r: ts(r['start']) if r['start'] else 0.0)
    return out


def ts(stamp: str) -> float:
    return datetime.fromisoformat(stamp.replace('Z', '+00:00')).timestamp()


def transcripts(item) -> list[Path]:
    seen, out = set(), []
    for root in PROJECTS:
        for f in sorted(glob.glob(str(root / WELL.format(item=item) / '*.jsonl')), key=os.path.getmtime):
            if Path(f).name not in seen:
                seen.add(Path(f).name)
                out.append(Path(f))
    return out


def read_records(path: Path):
    with open(path, errors='replace') as fh:
        for line in fh:
            try:
                yield json.loads(line)
            except ValueError:
                continue


def booking_intervals(directory: Path, start: float, end: float) -> list[tuple[str, float, float]]:
    """Every `gate-*.log` written inside [start, end]: birth to last write."""
    out = []
    for f in directory.glob('gate-*.log'):
        st = f.stat()
        born = getattr(st, 'st_birthtime', st.st_mtime)
        if born <= end and st.st_mtime >= start:
            out.append((f.name, born, st.st_mtime))
    return out


def beside(run: dict, others: list[tuple[str, float, float]], samples: int = 100) -> float:
    """The mean number of `others` intervals open over the run's wall."""
    s, e = ts(run['start']), ts(run['end'])
    if e <= s:
        return 0.0
    total = 0
    for i in range(samples):
        t = s + (e - s) * (i + 0.5) / samples
        total += sum(1 for name, a, b in others if a <= t < b and name != run.get('id'))
    return round(total / samples, 2)


def landing_line(rows: list[dict], landings: int) -> str:
    """The handoff's figure: lane-gate minutes a landing, by step, final
    against earlier, and a full gate's wall by what stood beside it."""
    done = [r for r in rows if r['wall'] is not None]
    if not done or not landings:
        return 'lane gates: none read'
    total = sum(r['wall'] for r in done)
    by_step: dict[str, float] = {}
    for r in done:
        for k, v in r['steps'].items():
            by_step[k] = by_step.get(k, 0.0) + v
    last = {}
    for r in done:
        last[r['item']] = r
    final = sum(r['wall'] for r in last.values())
    full = [r for r in done if r['full']]
    quiet = [r['wall'] for r in full if r.get('beside', 0) < 1.5]
    loud = [r['wall'] for r in full if r.get('beside', 0) >= 2.0]
    mean = (lambda xs: f'{sum(xs) / len(xs):.1f} over {len(xs)}' if xs else 'none')
    steps = ', '.join(f'{k} {v / landings:.1f}' for k, v in sorted(by_step.items(), key=lambda kv: -kv[1]))
    return (f'lane gates: {len(done)} runs over {landings} landings, {total / landings:.1f} minutes a landing '
            f'(the final gate {final / landings:.1f}, the gates before it {(total - final) / landings:.1f}); '
            f'by step {steps}; a full gate {mean(quiet)} beside under 1.5 others, {mean(loud)} beside 2 or more')


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split('\n\n')[0])
    ap.add_argument('items', nargs='*', type=int)
    ap.add_argument('--base', help="a commit: the items are its `Book N` commits since (tools/tranche.py)")
    ap.add_argument('--runs', action='store_true', help='one row a gate run')
    ap.add_argument('--json', action='store_true')
    ap.add_argument('--gates', type=Path, default=GATES)
    args = ap.parse_args(argv)
    items = list(args.items)
    if args.base:
        items += tranche.booked_items(tranche.subjects_since(args.base))
    if not items:
        ap.error('name items or --base')
    rows = []
    for item in items:
        runs = []
        for path in transcripts(item):
            runs += runs_of(read_records(path))
        runs = merge_kept(runs, kept_runs(args.gates / f'item-{item}'))
        for n, run in enumerate(runs, 1):
            run.update(item=item, n=n, id=f'lane-{item}-{n}')
            rows.append(run)
    done = [r for r in rows if r['wall'] is not None]
    if done:
        lo = min(ts(r['start']) for r in done)
        hi = max(ts(r['end']) for r in done)
        others = [(r['id'], ts(r['start']), ts(r['end'])) for r in done]
        others += booking_intervals(args.gates, lo, hi)
        for r in done:
            r['beside'] = beside(r, others)
    if args.json:
        print(json.dumps(rows, indent=1))
        return 0
    if args.runs:
        print(f"{'item':>5} {'n':>2} {'start':>19} {'wall':>5} {'beside':>6} {'how':7} {'release':>7} "
              f"{'guard':>5} {'admit_s':>7} {'slot_s':>6}  verdict")
        for r in rows:
            print(f"{r['item']:>5} {r['n']:>2} {(r['start'] or '')[:19]:>19} {r['wall'] if r['wall'] is not None else '-':>5} "
                  f"{r.get('beside', '-'):>6} {'full' if r['full'] else 'stopped':7} "
                  f"{r['steps'].get('release', '-'):>7} {r['steps'].get('guard', '-'):>5} "
                  f"{r['admission_s'] if r['admission_s'] is not None else '-':>7} "
                  f"{r['slot_s'] if r.get('slot_s') is not None else '-':>6}  {r['verdict'] or ''}")
    print(landing_line(rows, len(set(items))))
    return 0


if __name__ == '__main__':
    sys.exit(main())
