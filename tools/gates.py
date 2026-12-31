#!/usr/bin/env python3
"""gates.py — a steering pass's table of a tranche's booking gates, from their logs.

    python3 tools/gates.py                       # $CLAUDE_JOB_DIR/tmp/gate-*.log
    python3 tools/gates.py ~/.claude/jobs/<commander>/tmp --since gate-a5d76b6b.log
    python3 tools/gates.py gate-*.log --json
    python3 tools/gates.py --minutes gate-5718.log    # the gate's own `Gate minutes:` line, to quote

One row a log: whole or scoped (and whether the scope widened to every
timed test; `unknown` where the gate says neither, which is no proof of
anything), the minutes between the log's own `Gate start:` line and its
last write (its steps' sum on a log older than that line), the
`Gate steps:`, `Admission wait:` and `Host load:` receipts, the host's
process creations a second over the gate (`Host creations:`, the column
`cr/s`; the host outage of 2026-12-21), what
its keeper held and kept (`held/kept`: a whole gate's, of the units any gate since the whole one
before it kept, not run, how many it held to their records, by its own line; of a log older than
item 5794, all it held beside the most one gate kept; another's, those it kept), the release
and clock steps' minutes where the gate printed `Gate minutes:`, and the verdict —
green, red with the failed tests named (or bare, where the gate says its own
red and no test's), `stopped (exit N)` for a gate the
driver ended by a signal, `unfinished` for a wrapper or direct run without
its terminal status, or `no receipt` for a log without step receipts. The totals under the
table are what a pass's measurement table carries. A missing fixture is
shown beside the verdict even when the gate allowed it. Three passes wrote
this probe by hand (the fortieth, forty-first and forty-second); the
third use graduates it (CLAUDE.md, "Conventions").
"""
import argparse
import datetime
import json
import os
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import host_creations  # noqa: E402

NUM = r'([\d.]+|n/a)'
KEPT = re.compile(r'Kept: (\d+) of \d+ units were not run')
HELD_OF = re.compile(r'Kept: of (\d+) units kept since the last whole gate (\d+) were held to their records')
HELD = re.compile(r'Kept: (\d+) units held to their records, what a whole gate says otherwise set aside')
FIXTURE_AUDIT = re.compile(r'Fixture audit: (\d+) requests, (\d+) missing fixtures; (.+)')


def _num(s):
    return None if s in (None, 'n/a') else float(s)


def _receipts(lines):
    """Index receipt lines once. The offline tests also print receipts."""
    steps = []
    last = {}
    after_offline = 0
    prefixes = ('Gate steps: ', 'Gate minutes: ', 'Admission wait: ', 'Host load: ', 'Test summary: ',
                'exit ', 'Offline tests: ', 'Host creations: ')
    for i, line in enumerate(lines):
        if not line.startswith(prefixes):
            continue
        if line.startswith('Offline tests: '):
            # The supervisor prints this after all workers' captured output.
            after_offline = i + 1
            steps.clear()
            last.clear()
        elif line.startswith('Gate steps: '):
            if match := re.match(r'Gate steps: (\d+ of \d+) ran(.*)$', line):
                steps.append((i, match.groups()))
                # These follow their own steps line, even on early failure.
                last.pop('admission', None)
                last.pop('load', None)
        elif line.startswith('Gate minutes: '):
            last['minutes'] = (i, line.removeprefix('Gate minutes: '))
        elif line.startswith('Test summary: '):
            last['summary'] = i
        elif line.startswith('Host creations: '):
            # Above its own steps line, as `Gate minutes:` is: kept with its
            # index, and the gate's only when it is past the block's start.
            if (read := host_creations.parse(line)) is not None:
                last['creations'] = (i, read)
        elif match := re.match(r'Admission wait: ([\d.]+) s over (\d+) leases, longest ([\d.]+) s', line):
            last['admission'] = match.groups()
        elif match := re.match(rf'Host load: {NUM} at start, {NUM} at end, on (\d+) cores', line):
            last['load'] = match.groups()
        elif match := re.fullmatch(r'exit (\d+)', line):
            last['exit'] = match[1]
    return steps, last, after_offline


# What a whole gate says of itself: its own line, and its walk's, which stood
# alone in the logs of 2026-12-30.
SAYS_WHOLE = ('Booking gate whole: ', 'Walk: every held-out game, cold and dense')


def _scope(lines):
    """The gate's scope as its own head says it, and `unknown` where it says
    none: `whole` is a proof `archive_reap.py` deletes on, so it is read off a
    line and never off a line's absence (the pass of 2026-12-30). Every whole
    gate before item 5769 said none and reads `unknown`."""
    # Disk and builder output may precede the first PID. Never follow a
    # second PID into an offline test's own invocation.
    start = next((i for i, line in enumerate(lines) if line.startswith('Gate pid: ')), 0)
    # Every line up to the first step's own, `queueledger.py`'s: a count of them
    # read a scoped gate as whole once the gate said two lines more (item 5769).
    for i, line in enumerate(lines[start:]):
        if i and line.startswith(('Gate pid: ', 'queue ledger: ')):
            break
        # A tier-1 booking gate says its tier between the base and the colon
        # (`release_gate.py --tier 1`). Read without it, the line matched
        # nothing and the gate was a **whole** one to this table, and to
        # `archive_reap.py`, which deletes on a whole gate's proof (the pass
        # of 2026-12-16, found before any tier-1 gate ran).
        if m := re.match(r'Booking gate scoped to \S+(?: \(tier (\d+)\))?: (.*)', line):
            tier, rest = m.group(1), m.group(2)
            if tier and (closed := re.match(r'(\d+) closed held-out score tests left', rest)):
                return f'scoped, tier {tier}, {closed.group(1)} left'
            left = re.match(r'(\d+) timed tests left', rest)
            return ('scoped, widened' if rest.startswith('every timed test')
                    else f'scoped, {left.group(1)} left' if left else 'scoped')
        if line.startswith('Lane suite:'):
            return 'lane'
        if line.startswith(SAYS_WHOLE):
            return 'whole'
    return 'unknown'


# What a gate says of its own red where no test is named and no `gate exit`
# follows: a lane's verdict, and `release_gate.py`'s last line where it refused
# or stopped on a report (the pass of 2026-12-30: a lane red in its walk, or on a
# base that moved, read green off `7 of 7 ran`).
OWN_VERDICT = 'Lane verdict: red'
# A step red beside the release step, where every step may have begun (item 5788).
OWN_RED = 'Gate red: '
OWN_ERROR = 'release_gate.py: error:'


def _own_error(lines, receipts):
    """Whether the gate ended on its own error: past its receipts, or ahead of
    its first step's line. One between is a suite's print."""
    if receipts:
        return any(line.startswith(OWN_ERROR) for line in lines[receipts[-1][0]:])
    for line in lines:
        if line.startswith('queue ledger: '):
            return False
        if line.startswith(OWN_ERROR):
            return True
    return False


# `steps_beside.stop` and `Children.halt` on a step whose processes they could not list or could not end (item 5795).
STOPPING = re.compile(r'^Stopping process (\d+)(?:: .*| failed, .*)$', re.M)


def may_stand(text):
    """The pids to look for once a gate's stop has said it may have left somebody: the step's, and those it names."""
    pids = [int(pid) for m in STOPPING.finditer(text)
            for pid in (m[1], *re.findall(r'\d+', m[0].partition('not ended: ')[2]))]
    return sorted(set(pids))


def row(path):
    path = Path(path)
    text = path.read_text(errors='replace')
    lines = text.splitlines()
    st = path.stat()
    scope = _scope(lines)
    wrapped = text.startswith('Gate tree:')
    # The old runner already printed its terminal exit before it added
    # the tree header. A branch status cannot close a wrapper log.
    terminal = lines[-1] if lines else ''
    runner = re.fullmatch(r'gate exit (\d+)', terminal)
    ended = runner or (not wrapped and re.fullmatch(r'branch gate exit (\d+)', terminal))
    exit_code = ended[1] if ended else None
    stopped = exit_code in ('130', '137', '143')
    receipts, last, after_offline = _receipts(lines)
    block_start = receipts[-2][0] + 1 if len(receipts) > 1 else after_offline
    # Plain historical logs predate the worker summary and branch exit.
    # A nested PID can follow the unittest case name on the same line.
    # Labelled diagnostics still identify direct runs that need a closing line.
    direct = (not runner and scope != 'lane' and text.startswith('Gate pid: ')
              and (after_offline > 0 or '\nGate pid: ' in text or '[mock gate] Gate pid: ' in text))
    own_error = _own_error(lines, receipts)
    unfinished = not ended and not own_error and (wrapped or direct)
    # A worker can die before printing the offline summary. Even an exit
    # line cannot turn its mock release into a real one. Keep the outer
    # gate's early failure receipt when it stopped at the offline step.
    early_failure = bool(receipts) and ('offline); not reached:' in receipts[-1][1][1]
                                        or any(line.startswith('Step red: offline, ') for line in lines))
    unconfirmed = direct and (not receipts or not (after_offline or early_failure))
    if stopped or unfinished or unconfirmed:
        receipts, last = [], {}
    # When the gate began. The file's birth is not it: `gate_run.sh` opens
    # its log with `>`, which keeps the birth of a name written before, and
    # gate-4159r12b and -r12c (2026-11-16) read 443.1 and 481.9 minutes on
    # runs of 43.5 and 33.8. Since that pass the log's second line says
    # when it began (`Gate start: <epoch> …`); a log without one is as long
    # as its steps (`Gate minutes:`, the last), and one with neither — a
    # killed gate's — falls back on the birth.
    step_minutes, minutes_line = {}, None
    index, timing = last.get('minutes', (-1, ''))
    if index >= block_start:
        # Past the first `;` are the gate's wall, since its steps no longer
        # sum to it (item 5788), and the unstarted steps.
        minutes_line = lines[index]
        for part in timing.partition(';')[0].split(', '):
            name, _, value = part.rpartition(' ')
            if name and re.fullmatch(r'\d+(?:\.\d+)?', value):
                step_minutes[name] = float(value)
    begun = next((float(m.group(1)) for m in (re.match(r'Gate start: (\d+)', l) for l in lines[:3]) if m), None)
    recorded_start = begun
    if begun is None and step_minutes:
        said = re.search(r'; wall (\d+(?:\.\d+)?)', timing)
        begun = st.st_mtime - 60 * (float(said[1]) if said else sum(step_minutes.values()))
    if begun is None and not (direct and (stopped or unfinished or unconfirmed)):
        begun = getattr(st, 'st_birthtime', None)
    minutes = round((st.st_mtime - begun) / 60, 1) if begun and st.st_mtime >= begun else None
    tree = re.match(r'Gate tree: .* at ([0-9a-f]{40})$', lines[0]) if lines else None
    out = dict(name=path.name.removesuffix('.log'), path=str(path), sha=tree.group(1) if tree else None,
               begun=begun or st.st_mtime, recorded_start=recorded_start, exit=exit_code,
               fixture_requests=None, missing_fixtures=None, fixture_coverage=None, fixture_sha256=None,
               started=datetime.datetime.fromtimestamp(begun or st.st_mtime).strftime('%H:%M'),
               ended=datetime.datetime.fromtimestamp(st.st_mtime).strftime('%H:%M'), minutes=minutes,
               scope=scope, steps=None, minutes_line=minutes_line, release_min=step_minutes.get('release'),
               clock_min=step_minutes.get('clock'), admission_s=None, leases=None, longest_s=None,
               load_start=None, load_end=None, cores=None, creations_rate=None, creations_counter=None,
               creations_storm=False, kept=None, held=None, held_of=None, kept_since=None, verdict='no receipt', failed=[],
               may_stand=may_stand(text))
    # The gate runs the tools' own tests, whose fixtures print receipt
    # lines of their own; the gate's receipt is the LAST of each, and its
    # failed tests are the lines under the last `Test summary:`.
    if receipts:
        out['steps'], detail = receipts[-1][1]
        for line in lines[block_start:receipts[-1][0]]:
            for name, said in (('kept', KEPT), ('held', HELD)):
                if (name == 'held') == (scope == 'whole') and (m := said.match(line)):
                    out[name] = int(m[1])
            if m := HELD_OF.match(line):
                out['held_of'] = int(m[2]), int(m[1])
    if m := last.get('admission'):
        out['admission_s'], out['leases'], out['longest_s'] = float(m[0]), int(m[1]), float(m[2])
    if m := last.get('load'):
        out['load_start'], out['load_end'], out['cores'] = _num(m[0]), _num(m[1]), int(m[2])
    index, creations = last.get('creations', (-1, {}))
    if index >= block_start and creations:
        out['creations_rate'], out['creations_counter'] = creations['rate'], creations['counter']
        out['creations_storm'] = creations['storm']
    summary_index = last.get('summary', -1)
    summary = lines[summary_index] if summary_index >= block_start else ''
    tail = lines[summary_index + 1:] if summary else []
    for line in tail:
        m = re.match(r'\s+failed: (\S+)', line)
        if not m:
            break
        out['failed'].append(m.group(1))
    if receipts:
        ran, total = out['steps'].split(' of ')
        red = (ran != total or ran == '0' or 'not reached' in detail or out['failed'] or ' FAILED ' in summary
               or last.get('exit', '0') != '0' or out['exit'] not in (None, '0') or own_error
               or any(line.startswith((OWN_VERDICT, OWN_RED)) for line in lines[block_start:]))
        # Three names and a count: gate-4435.log's 282 widenings made one
        # row of 30 kB (the pass of 2026-11-20). `failed` keeps them all.
        named = ', '.join(out['failed'][:3])
        if len(out['failed']) > 3:
            named += f" and {len(out['failed']) - 3} more"
        out['verdict'] = ('red: ' + named if out['failed'] else 'red') if red else 'green'
    elif own_error:
        out['verdict'] = 'red'
    # `gate_run.sh`'s own last line outranks every receipt above it. A gate
    # the driver stopped (a signal: 130, 137, 143) never printed its
    # receipts, and the ones in its log are the fixtures' of the tools' own
    # tests: gate-4524 and gate-4525 (2026-11-21) read `9 of 9 … green` off
    # them, stopped at 20.8 and 4.1 minutes.
    # And a `gate_run.sh` log with no last line of its own is a gate still
    # running, or one whose runner died with it: its receipts are the
    # fixtures' too (gate-neon-pass4-1215 and gate-neon-settle-1215, the
    # pass of 2026-12-15, each read `9 of 9 … green`).
    if stopped or unfinished:
        out['verdict'] = f"stopped (exit {out['exit']})" if stopped else 'unfinished'
    elif receipts and re.search(r'\brelease\b', detail.partition(';')[0]):
        # Offline tests print their own audits and steps. Never borrow one
        # from before the preceding receipt if this run has no audit.
        block = lines[block_start:receipts[-1][0]]
        audits = [line for line in block if line.startswith('Fixture audit:')]
        stamps = [line for line in block if line.startswith('Fixture SHA-256:')]
        # Historical logs have no digest. A broken or ambiguous digest
        # cannot be treated as a historical log.
        if len(audits) == 1 and (audit := FIXTURE_AUDIT.fullmatch(audits[0])):
            out['fixture_requests'] = int(audit[1])
            out['missing_fixtures'] = int(audit[2])
            if stamps:
                if len(stamps) != 1 or not (stamp := re.fullmatch(r'Fixture SHA-256: ([0-9a-f]{64})', stamps[0])):
                    return out  # keep the counts visible but withhold the file
                out['fixture_sha256'] = stamp[1]
            out['fixture_coverage'] = audit[3]
    return out


def rows(paths):
    table = [row(p) for p in paths]
    since = None  # The most units one gate kept, not run, since the last whole gate.
    for r in sorted(table, key=lambda r: r['begun']):
        if r['scope'] == 'whole':
            r['kept_since'], since = since, 0
            if r['held_of']:  # Of the same units, which the two counts of older logs are not.
                r['held'], r['kept_since'] = r['held_of']
        elif r['kept'] is not None:
            since = max(since or 0, r['kept'])
    return table


def held_of_kept(r):
    """The cell `held/kept` of a row; `?` where these logs hold no gate before a whole one."""
    if r['scope'] != 'whole':
        return '-' if r['kept'] is None else f"-/{r['kept']}"
    if r['held'] is None and r['kept_since'] is None:
        return '-'
    return f"{'-' if r['held'] is None else r['held']}/{'?' if r['kept_since'] is None else r['kept_since']}"


def totals(rows):
    waits = [r['admission_s'] for r in rows if r['admission_s'] is not None]
    longest = [r['longest_s'] for r in rows if r['longest_s'] is not None]
    minutes = [r['minutes'] for r in rows if r['minutes'] is not None]
    return dict(gates=len(rows), whole=sum(r['scope'] == 'whole' for r in rows),
                scoped=sum(r['scope'].startswith('scoped') for r in rows),
                widened=sum(r['scope'] == 'scoped, widened' for r in rows),
                lane=sum(r['scope'] == 'lane' for r in rows), unknown=sum(r['scope'] == 'unknown' for r in rows),
                red=sum(r['verdict'].startswith('red') for r in rows),
                no_receipt=sum(r['verdict'] == 'no receipt' for r in rows),
                stopped=sum(r['verdict'].startswith('stopped') for r in rows),
                unfinished=sum(r['verdict'] == 'unfinished' for r in rows),
                minutes=round(sum(minutes), 1), admission_s=round(sum(waits), 1),
                longest_s=max(longest) if longest else None,
                past_cores=sum(1 for r in rows if r['load_end'] is not None and r['cores'] and r['load_end'] > r['cores']),
                storms=sum(1 for r in rows if r.get('creations_storm')))


def render(rows, totals):
    head = (f"{'gate':<16} {'start':>5} {'min':>5} {'scope':<17} {'steps':<7} {'rel':>5} {'clk':>5} {'adm s':>7} "
            f"{'long':>6} {'load':>11} {'cr/s':>7} {'held/kept':>9} verdict")
    out = [head]
    for r in rows:
        missing = r['missing_fixtures']
        gap = f" ({missing} missing fixture{'s' if missing != 1 else ''})" if missing else ''
        if stands := r.get('may_stand'):
            gap += f" (a stop may have left a process: {', '.join(map(str, stands))})"
        load = (f"{r['load_start']:.1f}→{r['load_end']:.1f}" if r['load_start'] is not None and r['load_end'] is not None
                else '-')
        creations = f"{r['creations_rate']:,}" if r.get('creations_rate') is not None else '-'
        out.append(f"{r['name']:<16} {r['started']:>5} {str(r['minutes'] if r['minutes'] is not None else '-'):>5} "
                   f"{r['scope']:<17} {str(r['steps'] or '-'):<7} {str(r['release_min'] if r['release_min'] is not None else '-'):>5} "
                   f"{str(r['clock_min'] if r['clock_min'] is not None else '-'):>5} "
                   f"{str(r['admission_s'] if r['admission_s'] is not None else '-'):>7} "
                   f"{str(r['longest_s'] if r['longest_s'] is not None else '-'):>6} {load:>11} "
                   f"{creations:>7} {held_of_kept(r):>9} {r['verdict']}{gap}")
    t = totals
    out.append(f"{t['gates']} gates: {t['whole']} whole, {t['scoped']} scoped ({t['widened']} widened), {t['red']} red"
               + (f", {t['stopped']} stopped" if t['stopped'] else '')
               + (f", {t['unfinished']} unfinished" if t['unfinished'] else '')
               + (f", {t['no_receipt']} without a receipt" if t['no_receipt'] else '')
               + (f", {t['lane']} lane" if t['lane'] else '')
               + (f", {t['unknown']} of no said scope" if t['unknown'] else '') + f"; {t['minutes']} minutes in all")
    out.append(f"admission {t['admission_s']} s summed, longest {t['longest_s']} s; {t['past_cores']} ended past the cores"
               + (f"; {t['storms']} past {host_creations.STORM_RATE:,} creations/s (STORM)" if t['storms'] else ''))
    return '\n'.join(out) + '\n'


def last_green(rows):
    """The commits the green booking and whole gates ran on, newest gate
    first: a scoped gate's base (`gate_run.sh … --scope last`). A gate is
    one here when `gate_run.sh` named its commit on the log's first line,
    its receipts read green and its last line is `gate exit 0`; a lane's
    gate ran no corpus and is never one, nor is a log that says no scope.

    The pass of 2026-12-01 (DECISIONS 168 §5): the clause said "the tip
    the last whole gate ran on", written when every third landing gated
    whole. With the whole gate at the drain alone, that base is the pass's
    for a whole tranche, every booking after the first rules landing read
    the tranche's merges together, and seventeen of seventeen widened,
    five client landings among them: 479.9 gate minutes against 294.9 for
    the seventeen before, which scoped to the booking before."""
    return [r['sha'] for r in sorted(rows, key=lambda r: -r['begun'])
            if r['sha'] and r['exit'] == '0' and r['verdict'] == 'green' and r['scope'] not in ('lane', 'unknown')]


# **How many bookings stand past the last green gate** (the pass of
# 2026-12-20, second). After `gate-book-5432` four booking gates in a row
# were red and eleven more bookings went on top; from 07:01 no gate ran
# until the drain's, and thirteen of the tranche's twenty landings stood on
# that whole gate alone. Nothing reached `main` ungated (`handover.py push`
# refuses a red log), and nothing in the chain said how deep the tree stood
# over its last proof. A lawful chain holds one booking turn past a green
# gate: a done line that arrives under a gate is merged at its exit, and a
# red is mended before the next merge. Two is the bound, for the batch a
# turn may book; `--ungated` exits 1 at it, and the chain asks before a merge.
#
# **The bound is of bookings no gate has read or is reading** (the pass of
# 2026-12-28). A landing may be merged and booked under a running gate
# (DECISIONS 217 §6), and the two bookings that gate was reading filled the
# bound: five landings stood unmerged behind one gate of 16 to 58 minutes.
# So the count starts at a running gate's commit, **where the last finished
# gate ended green**; after one that ended red, was stopped or died without a
# verdict the count stays at the last green one until a gate ends green,
# whether or not one is running: else each red-then-gate turn let two more
# bookings on.
UNGATED_BOUND = 2


def is_running(log, *, run=subprocess.run):
    """Whether `gate_run.sh` still writes `log`: the pid it keeps in
    `<log>.pid` is a live shell on that script. A killed gate leaves its
    record behind, and a gate queued on the gate tree's lock has a record
    whose process is `lockf`: its log, if one stands, is an older gate's."""
    try:
        pid = int(Path(f'{log}.pid').read_text())
    except (OSError, ValueError):
        return False
    command = run(['/bin/ps', '-o', 'command=', '-p', str(pid)], capture_output=True, text=True).stdout
    return 'gate_run.sh' in command and 'lockf' not in command.split(' ', 1)[0]


def newest_gate(rows):
    """The newest booking or whole gate that took a commit, or None."""
    return max((r for r in rows if r['sha'] and r['scope'] != 'lane'), key=lambda r: r['begun'], default=None)


def ungated(shas, *, run=subprocess.run, head='HEAD'):
    """The newest green gate's commit that is an ancestor of `head`, and the
    booking commits (first-parent subjects that open `Book `) standing past
    it, newest first. `(None, [])` when no green gate ran on `head`'s line."""
    for sha in shas:
        if run(['git', 'merge-base', '--is-ancestor', sha, head], capture_output=True, text=True).returncode == 0:
            out = run(['git', 'log', '--first-parent', '--format=%h %s', f'{sha}..{head}'],
                      capture_output=True, text=True).stdout
            return sha, [line for line in out.splitlines() if line.split(' ', 1)[-1].startswith('Book ')]
    return None, []


def ungated_line(base, standing, *, finished=None, live=None, credited=False):
    """The line `--ungated` prints, and its exit. `finished` is the row of
    the newest gate that ended and `live` the running one's; `credited` says
    `base` is the commit the running one is reading."""
    if base is None:
        return 'no green gate beside these logs ran on an ancestor of HEAD: gate whole before another merge', 1
    if credited:
        line = (f'{len(standing)} booking(s) stand past {base[:9]}, the commit a running gate is reading '
                f"({Path(live['path']).name})")
    else:
        line = f"{len(standing)} booking(s) stand past the last green gate's commit {base[:9]}"
    red = finished is not None and finished['verdict'] != 'green'
    if red:
        verdict, log = finished['verdict'], Path(finished['path']).name
        ended = 'ended with no verdict' if verdict in ('unfinished', 'no receipt') else f'was {verdict}'
        if live:
            line += (f" (a gate is running on {live['sha'][:9]} ({Path(live['path']).name}), but the last finished gate "
                     f'({log}) {ended}: counted from the last green)')
        else:
            line += f' (the newest gate, {log}, {ended})'
    if standing:
        line += ': ' + '; '.join(s[:60] for s in standing)
    if len(standing) >= UNGATED_BOUND:
        owed = 'no merge until a gate ends green' if red and live else 'gate before another merge'
        return line + f' — {owed} (the bound is {UNGATED_BOUND}; DECISIONS 202 §5)', 1
    return line, 0


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('paths', nargs='*', help='gate logs, or a directory of gate-*.log')
    ap.add_argument('--since', help='keep only logs written after this one (a name or a path)')
    ap.add_argument('--json', action='store_true')
    ap.add_argument('--minutes', action='store_true',
                    help="print each log's own `Gate minutes:` line and nothing else, never a `[mock gate]` one of the "
                         "tools' tests; exit 1 where a log has none")
    ap.add_argument('--last-green', action='store_true',
                    help='print the commits the green booking and whole gates ran on, newest gate first')
    ap.add_argument('--ungated', action='store_true',
                    help='print the bookings no gate has read or is reading: those past a running gate\'s commit '
                         'where the last finished gate was green, '
                         'else past the last green one\'s; exit 1 at the bound')
    args = ap.parse_args(argv)
    paths = args.paths or [os.path.join(os.environ.get('CLAUDE_JOB_DIR', '.'), 'tmp')]
    logs = []
    for p in paths:
        p = Path(p)
        logs += sorted(p.glob('gate-*.log')) if p.is_dir() else [p]
    if args.since:
        since = Path(args.since)
        if not since.is_file():
            since = next((l for l in logs if l.name == since.name), None)
        if since is None or not since.is_file():
            print(f'gates.py: --since {args.since} is not a log here', file=sys.stderr)
            return 2
        logs = [l for l in logs if l.stat().st_mtime > since.stat().st_mtime]
    logs.sort(key=lambda l: l.stat().st_mtime)
    table = rows(logs)
    if args.minutes:
        for r in table:
            if r['minutes_line']:
                print((f"{r['name']}: " if len(table) > 1 else '') + r['minutes_line'])
            else:
                print(f"gates.py: {r['name']}: no `Gate minutes:` line of its own ({r['verdict']})", file=sys.stderr)
        return 0 if table and all(r['minutes_line'] for r in table) else 1
    if args.last_green:
        shas = last_green(table)
        sys.stdout.write(''.join(s + '\n' for s in shas))
        return 0 if shas else 1
    if args.ungated:
        live = newest_gate(table)
        if live and not (live['verdict'] == 'unfinished' and is_running(live['path'])):
            live = None
        finished = newest_gate([r for r in table if r is not live])
        base, standing = ungated(last_green(table))
        credited = False
        if live and base is not None and finished['verdict'] == 'green':
            read, past = ungated([live['sha']])
            # Off HEAD's line, or behind the green one, it reads nothing here.
            if read is not None and len(past) <= len(standing):
                base, standing, credited = read, past, True
        line, code = ungated_line(base, standing, finished=finished, live=live, credited=credited)
        print(line)
        return code
    total = totals(table)
    if args.json:
        print(json.dumps(dict(rows=table, totals=total), indent=2))
    else:
        sys.stdout.write(render(table, total))
    return 0


if __name__ == '__main__':
    sys.exit(main())
