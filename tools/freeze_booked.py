#!/usr/bin/env python3
"""freeze_booked.py — a booking gate's own takes go cold at its exit.

    python3 tools/freeze_booked.py <base> <sha> <the gate's log>

`tools/gate_run.sh` runs it after a green scoped gate, before the log's
last line (DECISIONS 186 §2). The runs are the `## run…` headings the gated
range added to `docs/RUNS.md`: what the landings under this gate filed. Their
trace logs are frozen off this gate's own lister rows by
`tools/pass_freeze.sh … --only "<runs>" --min-age 2`, which takes none the
listing calls unread, so a log goes only when a test this gate ran was seen
to read it through its sums file.

Why here and not at the next pass: a Huge-map checksum take's log is 3 to 6
GiB raw, past what `afsctool` takes, and a battery files eight. On
2026-12-13 two batteries' and eight rows' logs, 74.2 GiB, stood raw from
their filing to the pass, the disk fell under its floor twice and two lanes
stopped on it. A warm log is also read whole by every score of its row
(`rondata::trace::Log::read`), where a cold one is read as its sums file.

Who may still want the raw log: a tool that reads draws or coverage off it
(`tools/trace/report.py`). It is one command away,
`python3 tools/trace/freeze.py --thaw <the take's rontrace.log>`.

It prints one `Freeze:` line, or nothing when the range filed no run, and
exits 0 whatever the freeze did: a gate's verdict is never the freeze's.
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HEADING = re.compile(r'^\+## (run\d+[a-z]?) ')
AUDIT = re.compile(r'^Fixture audit: .*; (\S+)$')


def added_runs(diff):
    """The run tokens whose heading `diff` (of `docs/RUNS.md`) adds, in order."""
    return [m.group(1) for line in diff.splitlines() if (m := HEADING.match(line))]


def gate_dir(log_text):
    """The gate's temp directory: where the last `Fixture audit:` file its log
    names stands, with the lister rows beside it; None with no such line."""
    found = [m.group(1) for line in log_text.splitlines() if (m := AUDIT.match(line))]
    return Path(found[-1]).parent if found else None


def freeze(out, gate, runs):
    """`(exit, last word)` of `pass_freeze.sh` on the gate's rows."""
    done = subprocess.run(['zsh', str(ROOT / 'tools/pass_freeze.sh'), str(out), str(gate),
                           '--only', ' '.join(runs), '--min-age', '2'], capture_output=True, text=True)
    acts = out / 'freeze-acts.log'
    words = [l for l in (acts.read_text().splitlines() if acts.is_file() else [])
             if 'logs frozen' in l or l.startswith('stopped at')]
    return done.returncode, words[-1] if words else (done.stderr.strip().splitlines() or ['no word'])[-1]


def line(runs, gate, out, run=freeze):
    """The log's `Freeze:` line, or None when the range filed no run."""
    if not runs:
        return None
    names = ' '.join(runs)
    if gate is None or not (gate / 'fixture-requests').is_dir():
        return f'Freeze: nothing frozen on {names}: no lister rows beside the gate\'s fixture audit'
    code, word = run(out, gate, runs)
    return f'Freeze: exit {code} on {names}: {word}'


def main(argv):
    if len(argv) != 3:
        print(__doc__.split('\n\n')[1], file=sys.stderr)
        return 2
    base, sha, log = argv
    try:
        diff = subprocess.run(['git', 'diff', base, sha, '--', 'docs/RUNS.md'], cwd=ROOT,
                              capture_output=True, text=True).stdout
        log = Path(log)
        got = line(added_runs(diff), gate_dir(log.read_text(errors='replace')),
                   log.parent / f'freeze-{log.stem}')
    except Exception as e:  # a gate's verdict is never the freeze's
        got = f'Freeze: step failed: {e}'
    if got:
        print(got)
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
