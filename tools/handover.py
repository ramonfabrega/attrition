#!/usr/bin/env python3
"""handover.py — one driver row hands the integration tree to the other.

`docs/DECISIONS.md` entries 130 and 131 §8 (Ramon, 2026-11-13: spawn and
reap). Two rows drive this tree, `commander` and `steer`, one at a time.
Clearing the other row and typing a prompt into it failed twice: a row that
rested on its context woke cold on a notification, and ccc declines to type
a prompt onto a row that is already empty. So a handover spawns the other
row fresh, with its opener as the spawn's prompt, and the new row's first
act reaps the old one. No pane is typed into and no row rests.

  handover.py to <commander|steer> --opener-file <file>
      The handing row's last act. Refuses a dirty or unpushed tree and a
      background command still running under this row (the reap would kill
      it). Reaps every other driver row of this tree, spawns the new one,
      and prints its ref. The turn ends after it.
  handover.py reap <ref>
      The new row's first act: waits for <ref> to go idle, stops it and
      forgets it. Never `ccc rm`: that verb reaches the tree.
  handover.py to commander --opener-file <file> --ungated
      The same, from a row past its ceiling whose tip is committed and not
      gated: the pushed check is waived and the new row is told to gate
      that tip first. Refused under the ceiling.
  handover.py wake
      What a morning wake's prompt asks of whatever stands in the row: a
      handover to a fresh `commander` whose opener is the queue's own
      `**Opener:` paragraph. A session's cron fires into the row as it then
      stands — another model, a conversation — so the wake is a spawn.
      The row it fires into is usually `commander` itself, so the spawn
      says `--allow-duplicate` (`spawn_argv`) and the new row reaps the old.
  handover.py check [--scoped] [--tip <sha>] [--gates <dir>]
      `tools/gate_run.sh` runs it before a gate, and it prints the `Rows:`
      and `Driver:` lines the log carries. Exit 1 when two driver rows of
      this tree have a process; 3 when a scoped gate is asked for more than
      BACKSTOP + SEATS landings after the last pass; 4 when the calling
      row's next turn carries more than CEILING_K; 5 when `origin/main` is
      behind the pushed integration branch (the `Trunk:` line). With
      `--gates`, a `Pushed:` line says whether the tip on origin is one a
      green gate under that directory ran on; it refuses nothing, since
      the way out of an ungated tip is this gate.
  handover.py push <gate log> [--then <commander|steer> --opener-file <file>]
      The driver's push, and the only one: the commit the log's green
      verdict stands on goes to the integration branch and to `main` on
      origin, and both are read back. It refuses a log that does not end
      `gate exit 0` on a green receipt, a lane's log, and a commit off
      HEAD's line. HEAD may be past the gated commit; what is past it
      stays here until its own gate. Then the lanes' branches the trunk
      now holds are deleted on origin (`Pruned:`, `tools/prune_origin.py`).
      `--then` makes the handover, `to`'s own, in the same process once the
      push is read back: the push that ends a tranche or a pass is said with
      it, last, after the lanes' `rm`. Exit 6 says the push stands and a
      handover is owed: `to` refused, or a whole gate's push came without
      `--then` where one is due (`handover_owed`), and the command owed is
      printed.
  handover.py rm <ref> <gate log>
      The chain's last act (DECISIONS 201 §6): `ccc rm <ref>` for a lane's
      row, and only on the log of a booking gate that ended green on a
      commit holding the lane's branch. A gate still running, a red one and
      one that ran before the lane's merge keep the lane, whose owner a red
      gate's second commit is; a driver row is `reap`'s.

The driver's two lines (`docs/DECISIONS.md` entry 135). The tranche of
2026-11-14 and 15 booked fifty landings without a pass against a backstop
of twenty, and its driver went from 81 k to 536 k without naming its 400 k
line: both were prose. A landing is an item's journal added after the commit
that added the newest pass record (`PASS_RECORDS`); `tools/brief.py`
refuses a brief at BACKSTOP, the lanes out counted with the landings, and a scoped gate is refused once the count
passes what the seats could still hold. The depth is `tools/ctx.py`'s.
"""
import argparse
import datetime
import json
import os
import re
import shlex
import subprocess
import sys
import time

TOOL_DIRS = ('/opt/homebrew/bin', '{home}/.local/bin', '{home}/.bun/bin', '{home}/.cargo/bin')


def tool_path(path, home):
    """`path` with the directories that hold `ccc`, `lore` and cargo ahead
    of it, each once: a row's shell lacks them until a call exports them,
    and a wake is run by whatever shell the cron finds."""
    have = path.split(':') if path else []
    want = [d.format(home=home) for d in TOOL_DIRS]
    return ':'.join([d for d in want if d not in have] + have)


os.environ['PATH'] = tool_path(os.environ.get('PATH', ''), os.path.expanduser('~'))

DRIVERS = {
    'commander': ('claude-opus-5-6', 'high'),
    'steer': ('claude-fable-5-2', 'high'),
}
IDLE_WAIT_S = 180
STOP_WAIT_S = 90
REAP_RETRY_S = 30

# Twenty landings without a pass is a boundary (DECISIONS 126 §4); the
# seats are what can still be out when the count reaches it: four (three
# lanes and the chain's builder, DECISIONS 129 §1) until 2026-12-18, five
# with the gate lane (Ramon, DECISIONS 196 §2).
BACKSTOP = 20
SEATS = 5
# The driver clears when its next turn would carry more than 400 k
# (DECISIONS 131 §6). Its context grew 38 k an hour on 2026-11-15 and a
# builder ran 24 to 104 minutes, so fifty thousand above the line is one
# builder and its booking gate; past it no gate starts.
CLEAR_AT_K = 400
CEILING_K = 450
PASS_RECORDS = 'docs/audit/*-fable-pass-*.md'
JOURNALS = 'docs/journal'
ITEM_JOURNAL = re.compile(r'-item-(\d+)\.md$')
WAIVER = 'ATTRITION_BACKSTOP_WAIVED'
# `push`'s exit where the push stands and a handover is still owed.
OWED = 6


def run(argv, stdin=None):
    return subprocess.run(argv, input=stdin, capture_output=True, text=True)


def tree():
    return run(['git', 'rev-parse', '--show-toplevel']).stdout.strip()


def roster(fresh=False):
    """ccc's rows, every one. A row is `{job, session, worktree, archived}`.
    `ccc list` is answered by the running app's roster, a tick old; `fresh`
    polls once more first, for a read that follows a write of ours."""
    out = run(['ccc', 'list', '--json'] + (['--fresh'] if fresh else []))
    if out.returncode != 0:
        raise SystemExit(f'handover: `ccc list --json` exited {out.returncode}: {out.stderr.strip()}')
    rows = json.loads(out.stdout)
    return rows if isinstance(rows, list) else rows.get('rows', [])


def driver_rows(rows, cwd):
    """The rows that can wake in this tree: a driver's name, this tree's
    path, not folded away, and a process behind them."""
    held = []
    for row in rows:
        session = row.get('session') or {}
        if session.get('name') not in DRIVERS:
            continue
        if os.path.realpath(session.get('cwd') or '') != os.path.realpath(cwd):
            continue
        if row.get('archived') or session.get('state') == 'stopped':
            continue
        held.append(row)
    return held


def describe(row):
    session = row['session']
    return f"{session.get('name')} {session.get('id')} ({session.get('state')})"


def check_line(rows, cwd):
    """`(ok, line)`: at most one driver row may have a process."""
    held = driver_rows(rows, cwd)
    if len(held) <= 1:
        who = describe(held[0]) if held else 'none listed'
        return True, f'Rows: one driver row at most: {who}'
    names = ', '.join(describe(row) for row in held)
    return False, (f'Rows: {len(held)} driver rows hold this tree: {names} — '
                   'reap the one that handed over: python3 tools/handover.py reap <ref> '
                   '(docs/DECISIONS.md entry 130)')


def landings_since_pass(cwd=None, tip='HEAD'):
    """`(count, sha)`: the items whose journal `tip` holds and the commit
    that added the newest pass record does not, and that commit. `(None,
    None)` where no record was ever added. A record amended later is not a
    new pass. A landing writes one `docs/journal/<date>-item-<N>.md`, and
    the count reads the two trees, never the shape of the history between
    them: it was the first-parent merges until the tranche of 2026-12-10,
    where two lanes took the trunk into their branches and were merged as
    fast-forwards, the first parents ran down the lanes, and the count read
    17 where 23 had landed, three past the backstop (DECISIONS 182 §2)."""
    out = subprocess.run(['git', 'log', '--diff-filter=A', '--format=%H', '-1', tip,
                          '--', PASS_RECORDS], cwd=cwd, capture_output=True, text=True)
    sha = out.stdout.strip()
    if out.returncode != 0 or not sha:
        return None, None
    out = subprocess.run(['git', 'diff', '--diff-filter=A', '--name-only', sha, tip, '--', JOURNALS],
                         cwd=cwd, capture_output=True, text=True)
    if out.returncode != 0:
        return None, None
    items = {m.group(1) for name in out.stdout.splitlines() if (m := ITEM_JOURNAL.search(name))}
    return len(items), sha


def lanes_live(rows, item=None, tip='HEAD', cwd=None):
    """The `lane-<N>` rows whose item has no journal in `tip`: a lane out, or
    landed and not merged yet. ccc's rows and not the `att-<N>` worktrees: a
    lane spawned a minute ago has no commit, so its branch reads as merged,
    and one merged keeps its tree until the reap; and the journal is what
    `landings_since_pass` counts, so a lane is a landing or live, never both.
    `item`, the one a brief is for, is its own seat."""
    out = subprocess.run(['git', 'ls-tree', '--name-only', tip, f'{JOURNALS}/'], cwd=cwd, capture_output=True, text=True)
    landed = {m.group(1) for name in out.stdout.splitlines() if (m := ITEM_JOURNAL.search(name))} | {str(item)}
    names = [(row.get('session') or {}).get('name') or '' for row in rows if not row.get('archived')]
    return sorted({n for n in names if (m := re.match(r'lane-(\d+)', n)) and m.group(1) not in landed})


def brief_line(count, waiver=None, live=()):
    """`(ok, line)` for a lane's brief: none is composed at the backstop, the
    landings and the `live` lanes counted together (`docs/LOOP.md`, "The
    chain": item 5686 was seated at 17 landings with three lanes out)."""
    if count is None or count + len(live) < BACKSTOP or waiver:
        return True, ''
    out = f' and {len(live)} lane{"" if len(live) == 1 else "s"} out ({", ".join(live)})' if live else ''
    return False, (f'{count} landings since the last pass{out}, and the backstop is {BACKSTOP}: no lane is '
                   'refilled. Book what is out, gate whole, and hand over with the push: python3 tools/handover.py '
                   "push <the gate's log> --then steer --opener-file <file> (docs/LOOP.md, 'Supply calls the pass')")


INTEGRATION = 'worktree-replan-pdb'


def trunk_behind(cwd=None, integration=INTEGRATION):
    """`(commits origin/main is behind origin/<branch>, branch)` for the
    calling tree, off the remote-tracking refs with no fetch: the driver's
    own pushes are what move them. `None` when the tree is not on the
    integration branch (Codex gates its own) or a ref cannot be read."""
    def git(*a):
        return subprocess.run(['git', *a], cwd=cwd, capture_output=True, text=True)
    branch = git('rev-parse', '--abbrev-ref', 'HEAD').stdout.strip()
    if branch != integration:
        return None, branch
    n = git('rev-list', '--count', f'origin/main..origin/{branch}')
    return (int(n.stdout.strip()) if n.returncode == 0 and n.stdout.strip().isdigit() else None), branch


def trunk_line(behind, branch):
    """`(ok, line)` for a gate: `origin/main` is the pushed tip, or the gate
    is refused until it is (`docs/LOOP.md`, "origin/main is the trunk";
    DECISIONS 151 §3). The root checkout and Codex read `origin/main`, and
    a harness-made worktree may branch from it. On 2026-11-22 it stood 137
    commits behind through seven green gates: the fast-forward was the
    second half of a prose line. No builder of that span is shown to have
    started stale; the line is held so that none can. Asked at the gate's
    start, where the last green gate's tip is what origin holds."""
    if behind is None:
        return True, f'Trunk: origin/main against origin/{branch} could not be read, or this is not the integration tree'
    if behind == 0:
        return True, f'Trunk: origin/main is origin/{branch}'
    return False, (f'Trunk: origin/main is {behind} commits behind origin/{branch} — '
                   f'`git push origin {branch}:main` (a fast-forward of the last gated tip), then gate')


def gated_tip(log):
    """`(sha, name, why)`: the commit a gate log's green verdict stands on,
    by `tools/gates.py`'s own reading of a log (the one `--scope last` is
    read with), or `None` and why not: a log `gate_run.sh` did not open, a
    lane's, a red one, one still being written."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import gates
    try:
        row = gates.row(log)
    except OSError as e:
        return None, os.path.basename(str(log)), f'{log}: {e.strerror}'
    name = row['name']
    if not row['sha']:
        return None, name, f'{name} names no commit on its first line: it is not a log `tools/gate_run.sh` opened'
    if row['scope'] == 'lane':
        return None, name, f"{name} is a lane's gate, which ran no corpus"
    if row['scope'] == 'unknown':
        return None, name, f'{name} says no scope of its own, so nothing says what it ran'
    if row['exit'] != '0' or row['verdict'] != 'green':
        return None, name, (f"{name} does not end `gate exit 0` on a green receipt "
                            f"(its last line's exit: {row['exit']}; its receipt: {row['verdict']})")
    return row['sha'], name, ''


def push_gated(log, cwd=None, integration=INTEGRATION, remote='origin'):
    """`(exit, lines)`: **the commit a green gate ran on, pushed to the
    integration branch and to `main`, and nothing else** (the pass of
    2026-12-06, second). The push was two bare `git push` lines after a
    prose rule to read the log first, and on 2026-12-06 a booking went to
    both refs a minute before its gate opened: `origin/main` stood red on
    the census line from 05:27 to the mend at 05:34, where a
    harness-made worktree branches. The commit pushed is the log's, never
    HEAD: a merge made while the gate ran stays local until its own."""
    def git(*a):
        return subprocess.run(['git', *a], cwd=cwd, capture_output=True, text=True)
    branch = git('rev-parse', '--abbrev-ref', 'HEAD').stdout.strip()
    if branch != integration:
        return 2, [f"handover: push is the integration tree's ({integration}); this tree is on {branch or 'no branch'}"]
    sha, name, why = gated_tip(log)
    if sha is None:
        return 1, [f'handover: nothing pushed: {why}']
    if git('merge-base', '--is-ancestor', sha, 'HEAD').returncode != 0:
        return 1, [f"handover: nothing pushed: {sha[:9]}, the commit {name} gated, is not on HEAD's line"]
    for ref in (branch, 'main'):
        out = git('push', '-q', remote, f'{sha}:refs/heads/{ref}')
        if out.returncode != 0:
            return 1, [f'handover: `git push {remote} {sha[:9]}:{ref}` exited {out.returncode}: '
                       f'{(out.stderr or out.stdout).strip()[:400]}']
    tips = [git('rev-parse', f'{remote}/{ref}').stdout.strip() for ref in (branch, 'main')]
    if tips != [sha, sha]:
        return 1, [f'handover: pushed {sha[:9]} and read back {remote}/{branch} {tips[0][:9]}, {remote}/main {tips[1][:9]}']
    lines = [f'Pushed: {sha[:9]}, the commit {name} gated green, is {remote}/{branch} and {remote}/main']
    ahead = git('rev-list', '--count', f'{sha}..HEAD').stdout.strip()
    if ahead not in ('', '0'):
        lines.append(f'Pushed: HEAD is {ahead} commit(s) past it; they stay here until a gate of their own')
    return 0, lines


def pruned_line(cwd=None):
    """The `Pruned:` line of a push: the lanes' branches `origin/main` now
    holds, deleted on origin (`tools/prune_origin.py --lanes`; DECISIONS 187
    §3, Ramon's word of 2026-12-14). A lane pushes its branch so a landing
    survives a reaped tree, the merge is local, and the reap takes the local
    branch alone: 535 stood on origin, and a driver deleting by hand took
    one whose commits the trunk did not hold yet. Here the test is the
    tool's: an ancestor of `origin/main` as just pushed, no worktree on it,
    the delete leased on the tip read. It never changes the push's exit."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import prune_origin
    try:
        code, gone, kept = prune_origin.prune(cwd, yes=True, only=prune_origin.LANES)
    except (subprocess.CalledProcessError, OSError) as e:
        return f'Pruned: the lanes\' branches on origin could not be read ({e}); nothing deleted'
    unmerged = sorted(n for n, why in kept if why == 'not merged into origin/main')
    live = sum(1 for _, why in kept if why == 'checked out in a worktree')
    tail = (f"; {live} stand under a worktree" if live else '') + \
           (f"; not merged and left for a person: {', '.join(unmerged)}" if unmerged else '')
    if code:
        return f"Pruned: the delete of {len(gone)} merged lane branch(es) exited {code}; nothing deleted{tail}"
    return f"Pruned: {len(gone)} merged lane branch(es) deleted on origin{tail}"


def lanes_out(rows, sha, cwd=None):
    """The lane rows whose work `sha` does not hold: one at work, or one
    whose branch is not in it. A lane merged and not yet reaped is in."""
    out = []
    for row in rows:
        session = row.get('session') or {}
        if not (session.get('name') or '').startswith('lane-') or row.get('archived'):
            continue
        branch = (row.get('worktree') or {}).get('branch') or ''
        merged = branch and subprocess.run(['git', 'merge-base', '--is-ancestor', f'refs/heads/{branch}', sha],
                                           cwd=cwd, capture_output=True).returncode == 0
        if not merged or (row.get('job') or {}).get('tempo') == 'active':
            out.append(session['name'])
    return out


def opener_row(text):
    """The row the queue's opener is written to, `(`steer`)` or
    `(`commander`)` at its head, or None."""
    try:
        m = re.match(r'\*\*Opener: [^(]*\(`([a-z]+)`', queue_opener(text))
    except ValueError:
        return None
    return m.group(1) if m and m.group(1) in DRIVERS else None


def handover_owed(log, cwd=None, waiver=None):
    """`(row, why)`: the row a push of `log`'s commit owes a handover to, or
    `(None, '')`. On 2026-12-21 the driver pushed its drain, wrote that it
    was handing over and ended its turn without `to`: the loop stood a
    hundred minutes. Only a **whole** gate can owe one, by two readings of
    the commit it gated: the landings are at the backstop, which owes the
    pass; or the queue's opener is the other row's, and from the
    `commander`, no lane is out. A pass before its record is written owes
    nothing by the first, and under the backstop's waiver no pass is owed."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import gates
    if gates.row(log)['scope'] != 'whole':
        return None, ''
    sha = gated_tip(log)[0]
    count, _ = landings_since_pass(cwd, tip=sha)
    out = subprocess.run(['git', 'show', f'{sha}:docs/QUEUE.md'], cwd=cwd, capture_output=True, text=True)
    named = opener_row(out.stdout) if out.returncode == 0 else None
    full = count is not None and count >= BACKSTOP
    if not full and named is None:
        return None, ''
    try:
        rows = roster()
    except (SystemExit, OSError, ValueError):
        rows = []
    me = next((r['session'].get('name') for r in rows if (r.get('session') or {}).get('id') == own_ref()), None)
    if full and me != 'steer' and not waiver:
        return 'steer', f'{count} landings since the last pass (backstop {BACKSTOP})'
    if me not in DRIVERS or named in (None, me) or (named == 'steer' and (waiver or lanes_out(rows, sha, cwd))):
        return None, ''
    return named, f"the queue's opener is `{named}`'s, and this row is `{me}`"


def then_command(log, name, opener_file=None):
    """The one command that makes a handover owed: the push again, which
    moves nothing, and the spawn behind it."""
    return (f'python3 tools/handover.py push {shlex.quote(str(log))} --then {name} --opener-file '
            + (shlex.quote(str(opener_file)) if opener_file else '<file>'))


def push(log, then=None, opener_file=None):
    """The `push` verb: the push, its prune, and the handover it owes."""
    code, lines = push_gated(log)
    if code:
        print('\n'.join(lines + ([f'handover: no handover to {then}: the push above did not go through']
                                 if then else [])))
        return code
    print('\n'.join(lines + [pruned_line()]), flush=True)
    if then:
        try:
            return hand_to(then, opener_file)
        except SystemExit as e:
            print(e)
            print(f'handover: the push above stands, and the handover to {then} did not complete. '
                  f'Mend what it names, then:\n  {then_command(log, then, opener_file)}')
            return OWED
    name, why = handover_owed(log, waiver=os.environ.get(WAIVER))
    if name is None:
        return 0
    print(f'handover: the push above stands, and this row owes a handover to {name}: {why}. '
          f"Write {name}'s opener to a file and run, as this turn's last act:\n  {then_command(log, name)}")
    return OWED


def pushed_line(tip, greens, branch):
    """The `Pushed:` line of a gate log: whether the tip on origin is a
    commit a green gate ran on. It refuses nothing: a tip pushed ahead of
    its gate is mended by gating it, and this is the line that says a
    gate opened on one."""
    if not tip or greens is None:
        return f'Pushed: origin/{branch} against the green gates could not be read'
    if tip in greens:
        return f'Pushed: origin/{branch} {tip[:9]} is a gated tip'
    return (f'Pushed: origin/{branch} {tip[:9]} is on origin and no green gate here ran on it: '
            'a tip goes out by `python3 tools/handover.py push <its gate log>`, after its gate')


def green_commits(directory):
    """The commits the green booking and whole gates under `directory` ran
    on (`gates.last_green`), or `None` where it holds no log."""
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import gates
    from pathlib import Path
    logs = sorted(Path(directory).glob('gate-*.log')) if directory and os.path.isdir(directory) else []
    return set(gates.last_green(gates.rows(logs))) if logs else None


ASTRA_WAIVER = 'ATTRITION_ASTRA_WAIVED'


def astra_ahead(cwd=None, tip='HEAD'):
    """`[(branch, commits ahead of tip)]` for every `codex/*` branch, local
    or on origin, that `tip` does not hold. Codex's worktree shares this
    repository, so its local branch is read with no fetch."""
    refs = subprocess.run(['git', 'for-each-ref', '--format=%(refname:short)', 'refs/heads/codex',
                           'refs/remotes/origin/codex'], cwd=cwd, capture_output=True, text=True).stdout.split()
    out, seen = [], set()
    for ref in refs:
        name = ref.removeprefix('origin/')
        n = subprocess.run(['git', 'rev-list', '--count', f'{tip}..{ref}'], cwd=cwd, capture_output=True, text=True)
        ahead = int(n.stdout.strip() or 0) if n.returncode == 0 else 0
        if ahead and name not in seen:
            seen.add(name)
            out.append((name, ahead))
    return out


def astra_line(ahead, waiver=None):
    """`(ok, line)` for a lane's brief: none is composed while a Codex
    branch is ahead of the tree (DECISIONS 60, 140 §6, 142 §2). On
    2026-11-18 the driver woke with one 23 commits ahead of its own HEAD,
    spawned four lanes and reused three of its item numbers."""
    if not ahead or waiver:
        return True, ''
    said = ', '.join(f'{name} {n} ahead' for name, n in ahead)
    return False, (f'a Codex branch is ahead of this tree ({said}): settle it before a lane is briefed. '
                   'Fast-forward where HEAD is its ancestor (git merge --ff-only <branch>), merge otherwise, '
                   f'gate whole, then brief; its item numbers are taken. {ASTRA_WAIVER}=<why> waives a branch '
                   'that is not to be merged')


# The day's line (DECISIONS 134 §1, 135 §5; docs/LOOP.md, "The driver"):
# fourteen points of the week a day, cumulative. The reading before each
# spawn was prose, and on 2026-12-22 the driver seated a lane with the week
# at 43 against a line of 42 and stopped it a minute later.
DAY_POINTS = 14


def week_reading(run=subprocess.run, now=None):
    """`{pct, ts, days}` of the weekly window open now, by `lore limits`:
    the percent used, when it was read, and the days begun since the reset
    (the window's own, or one on demand inside it). `{why}` when it cannot
    be read: lore's database locked, no such window, a boundary passed."""
    now = now or datetime.datetime.now(datetime.timezone.utc)

    def instant(text):
        return datetime.datetime.fromisoformat(text.replace('Z', '+00:00'))
    try:
        out = run(['lore', 'limits', '--kind', 'seven_day', '--json'], capture_output=True, text=True, timeout=60)
        if out.returncode != 0:
            return {'why': f'`lore limits` exited {out.returncode}: {(out.stderr or out.stdout).strip()[:300]}'}
        week = next((w for w in json.loads(out.stdout)['windows'] if w['kind'] == 'seven_day'), None)
        if week is None:
            return {'why': '`lore limits` lists no open seven_day window'}
        since = instant((week.get('reset') or {}).get('at') or week['from'])
        if not since <= now < instant(week['resetsAt']):
            return {'why': f"`lore limits`' week ends {week['resetsAt']}, and it is {now.isoformat()}"}
        return {'pct': float(week['pct']), 'ts': week['ts'], 'days': (now - since).days + 1}
    except (OSError, subprocess.TimeoutExpired, ValueError, KeyError, TypeError, AttributeError) as e:
        return {'why': f'`lore limits`: {type(e).__name__}: {e}'}


def week_line(reading, waiver=None):
    """`(ok, line)` for a lane's brief: none is composed with the week at or
    past the day's line, or unread."""
    if 'why' in reading:
        ok, line = False, f"the week could not be read ({reading['why']})"
    else:
        line_at = DAY_POINTS * reading['days']
        ok = reading['pct'] < line_at
        line = (f"the week reads {reading['pct']:g} % (at {reading['ts']}), against the day's line of {line_at} "
                f"({DAY_POINTS} a day, day {reading['days']})")
    if ok:
        return True, line
    if waiver:
        return True, f'{line}; overridden: {waiver}'
    return False, (f"{line}: no lane is seated (docs/LOOP.md, 'The driver', the day's budget). "
                   '`--past-line <why>` overrides it, for the pass')


def landings_line(count, scoped, waiver=None):
    """`(ok, line)` for a gate: a scoped one is refused once the count is
    past the backstop and the seats; the drain's whole gate never is."""
    if count is None:
        return True, 'landings since the last pass not read (no pass record in this history)'
    said = f'{count} landings since the last pass (backstop {BACKSTOP})'
    if count < BACKSTOP:
        return True, said
    if waiver:
        return True, f'{said}, waived: {waiver}'
    if scoped and count > BACKSTOP + SEATS:
        return False, (f'{said}: past the backstop and the {SEATS} seats it could find out. No scoped '
                       'gate: gate whole (no --scope) and hand over with the push: python3 tools/handover.py push '
                       "<the gate's log> --then steer --opener-file <file>")
    return True, f'{said}: backstop reached — refill nothing, book what is out, gate whole, hand to steer'


def depth_line(ctx):
    """`(ok, line)` for the row that asks for a gate, on the context its
    next turn carries (`tools/ctx.py`)."""
    if ctx is None:
        return True, 'context not read'
    k = ctx // 1000
    if k > CEILING_K:
        return False, (f'context {k} k, past the {CEILING_K} k ceiling. No gate from this row: commit, '
                       'write the handoff, and python3 tools/handover.py to commander --opener-file '
                       '<file> --ungated; the fresh row gates this tip')
    if k >= CLEAR_AT_K:
        return True, (f'context {k} k, past the {CLEAR_AT_K} k line: cut no builder, bank on this gate '
                      f'and clear ({CEILING_K} k refuses the gate)')
    return True, f'context {k} k'


def booking_line(ctx):
    """What a booking says of the row that books, or None where its context
    is not read: the driver asks `tools/ctx.py` at no step of its own, and
    the drain's gate of 2026-12-28 was refused at 491 k."""
    if ctx is None:
        return None
    k = ctx // 1000
    if k < CLEAR_AT_K:
        return f'context {k} k (the clear is owed at {CLEAR_AT_K} k)'
    return (f'context {k} k, past the {CLEAR_AT_K} k line: the clear is owed now, before another lane is merged '
            f'({CEILING_K} k refuses the gate): write the handoff, and python3 tools/handover.py to commander '
            '--opener-file <file>')


def own_ctx():
    """This row's context, or None: `tools/ctx.py`'s reading of `lore
    agents` for `CLAUDE_CODE_SESSION_ID`."""
    session = os.environ.get('CLAUDE_CODE_SESSION_ID')
    if not session:
        return None
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import ctx
    env = dict(os.environ)
    home = os.path.expanduser('~')
    env['PATH'] = f"{home}/.local/bin:{home}/.bun/bin:/opt/homebrew/bin:" + env.get('PATH', '')
    try:
        out = subprocess.run(['lore', 'agents', '--json'], capture_output=True, text=True, env=env, timeout=60)
        return ctx.ctx_of(ctx.rows_of(json.loads(out.stdout)), session)
    except (OSError, ValueError, subprocess.TimeoutExpired):
        return None


def queue_opener(text):
    """The queue's `**Opener:` paragraph, to its blank line: one, or a
    ValueError that says how many."""
    paragraphs = [p.strip() for p in text.split('\n\n') if p.lstrip().startswith('**Opener:')]
    if len(paragraphs) != 1:
        raise ValueError(f'the queue holds {len(paragraphs)} `**Opener:` paragraphs; a wake needs one')
    return paragraphs[0]


def ungated_opener(sha, opener):
    return (f'The tip `{sha}` is committed and neither gated nor pushed: the row that handed over was '
            f'past its {CEILING_K} k ceiling. Gate it first (`zsh tools/gate_run.sh {sha} <log> --scope '
            '<the last gated tip>`), and push and fast-forward main on its `gate exit 0`. '
            f'Then:\n\n{opener}')


def own_ref():
    job = os.environ.get('CLAUDE_JOB_DIR', '').rstrip('/')
    return os.path.basename(job) if job else None


SHELLS = ('zsh', 'bash', 'sh')
HARNESS_WATCHER = ['fsmonitor--daemon', 'run']


def strays(pid, table, me):
    """The tool commands still running under the row `pid`: what a reap of
    the row would kill. `table` is `{pid: (ppid, command)}`. A tool call's
    command runs under a shell the row started, so a stray is a shell that
    is the row's direct child and not this script's own ancestor. The
    row's other children are the harness's own — its MCP servers, its
    `caffeinate` — and die with it by design. One of those is a shell too:
    the git file watcher Claude Code 2.1.354 starts beside a row, which
    lives as long as the row and refused every handover from fd6f00ab on
    2026-12-21. It is known by the words its command ends on, which no tool
    call's does."""
    lineage = set()
    walk = me
    while walk in table and walk not in lineage:
        lineage.add(walk)
        walk = table[walk][0]
    found = []
    for child, (parent, command) in table.items():
        if parent != pid or child in lineage:
            continue
        words = command.split()
        if words[-2:] == HARNESS_WATCHER:
            continue
        if words and os.path.basename(words[0]).lstrip('-') in SHELLS:
            found.append((child, command))
    return sorted(found)


def process_table():
    out = run(['ps', '-Ao', 'pid=,ppid=,command=']).stdout
    table = {}
    for line in out.splitlines():
        parts = line.split(None, 2)
        if len(parts) == 3:
            table[int(parts[0])] = (int(parts[1]), parts[2])
    return table


def said(out):
    text = (out.stdout or out.stderr).strip()
    try:
        return json.loads(text).get('said', text)[:300]
    except (ValueError, AttributeError):
        return text[:300]


def lane_gated(row, log, cwd=None):
    """`(ok, line)`: whether a lane's row may be removed on this gate log.
    The tranche of 2026-12-19 reaped three lanes' trees before their booking
    gates had exited (items 5400, 5407, 5422) and two of those gates went
    red: nothing was lost, and the fix a red gate asks of a lane's owner was
    the driver's to make both times. The chain's order was prose
    (`docs/LOOP.md`, "The chain", step 7)."""
    def git(*a):
        return subprocess.run(['git', *a], cwd=cwd, capture_output=True, text=True)
    session = row.get('session') or {}
    ref, name = session.get('id'), session.get('name')
    if name in DRIVERS:
        return False, f'handover: {ref} not reaped: {name} is a driver row: python3 tools/handover.py reap {ref}'
    sha, gate, why = gated_tip(log)
    if sha is None:
        return False, f'handover: {ref} not reaped: {why}'
    branch = (row.get('worktree') or {}).get('branch') or ''
    tip = git('rev-parse', '--verify', '-q', f'refs/heads/{branch}').stdout.strip() if branch else ''
    if not tip:
        return False, f"handover: {ref} not reaped: {name} names no branch this repository holds ({branch or 'none'})"
    if git('merge-base', '--is-ancestor', tip, sha).returncode != 0:
        return False, (f"handover: {ref} not reaped: {sha[:9]}, the commit {gate} gated, does not hold "
                       f"{branch} at {tip[:9]}: its merge has not been gated")
    return True, f'Reaped: {name} {ref}, {branch} at {tip[:9]}, in {sha[:9]}, the commit {gate} gated green'


def lane_rm(ref, log):
    row = next((r for r in roster() if (r.get('session') or {}).get('id') == ref), None)
    if row is None:
        print(f'handover: {ref} is not on the roster; nothing to reap')
        return 0
    ok, line = lane_gated(row, log)
    if not ok:
        print(line)
        return 1
    out = run(['ccc', 'rm', ref])
    if out.returncode != 0:
        print(f'handover: ccc rm {ref}: exit {out.returncode} {said(out)}')
        return 1
    print(line)
    return 0


def reap(ref, clock=time):
    """Stop the row and drop it from the roster, keeping the tree. The
    watcher on it is stopped first, and whether or not the row is still
    listed: between this stop and this forget the roster shows a row with
    no turn running, and the watcher of f36321f8 took that for a row stalled
    on its 529 of ten hours before and spawned a second `steer`
    (2026-12-07, DECISIONS 179 §2). A row still there after a stop that
    answered 0 is stopped and forgotten once more, `REAP_RETRY_S` later and
    never a third time: the daemon had 4d1447b1 back on a new pid within
    seconds, and a second run by hand removed it (2026-12-22)."""
    def listed(fresh=False):
        return next((r for r in roster(fresh=fresh) if (r.get('session') or {}).get('id') == ref), None)

    def stands(row):
        return row is not None and (row.get('session') or {}).get('state') != 'stopped'

    def stop_and_forget():
        """`(the stop's exit, the row a fresh roster still lists)`."""
        stop = run(['ccc', 'stop', ref, '--json'])
        print(f'handover: ccc stop {ref}: exit {stop.returncode} {said(stop)}')
        # A stop is answered before the process is gone, and `forget` refuses a
        # row that still has one: wait for the roster to say stopped.
        deadline = clock.time() + STOP_WAIT_S
        while clock.time() < deadline and stands(listed()):
            clock.sleep(3)
        out = run(['ccc', 'forget', ref, '--json'])
        print(f'handover: ccc forget {ref}: exit {out.returncode} {said(out)}')
        # A stale roster still lists the row `forget` just removed, and the
        # archive that follows then fails on a row that is gone (the reap of
        # e9aff36b, 2026-11-13: "forget kept the row; ccc archive: exit 1").
        return stop.returncode, listed(fresh=True)

    out = run(watch_argv(ref, 'stop'))
    print(f'handover: {(out.stdout or out.stderr).strip()[:300]}')
    deadline = clock.time() + IDLE_WAIT_S
    while True:
        row = listed()
        if row is None:
            print(f'handover: {ref} is not on the roster; nothing to reap')
            return 0
        if (row.get('job') or {}).get('tempo') != 'active' or clock.time() > deadline:
            break
        clock.sleep(5)
    code, row = stop_and_forget()
    if code == 0 and stands(row):
        print(f'handover: {ref} is back after a stop that answered 0; once more in {REAP_RETRY_S} s')
        clock.sleep(REAP_RETRY_S)
        code, row = stop_and_forget()
    if stands(row):
        print(f'handover: {ref} still has a process after stop and forget', file=sys.stderr)
        return 1
    if row is not None:
        out = run(['ccc', 'archive', ref])
        print(f'handover: forget kept the row; ccc archive {ref}: exit {out.returncode}')
    return 0


def spawn_argv(name, cwd, own_name=None):
    """The spawn of the row `name` in `cwd`, its prompt on stdin. A row
    that hands over to its own name — a wake fired into `commander`, or
    `to commander --ungated` from `commander` — says `--allow-duplicate`:
    ccc refuses a `--name` a live job in that folder already answers to,
    and the caller is that job until the new row reaps it by its ref (the
    wake of 2026-11-16 exited 1 on it). Never `--replace`, which stops the
    caller under its own spawn. Every other driver row is reaped before the
    spawn, so the caller is the only one the flag can mean."""
    model, effort = DRIVERS[name]
    return (['ccc', 'spawn', '--name', name, '--cwd', cwd, '--model', model, '--effort', effort]
            + (['--allow-duplicate'] if own_name == name else []) + ['--json', '-'])


def watch_argv(ref, verb='start'):
    """The watcher on a spawned driver row (`tools/driver_watch.py`;
    DECISIONS 178 §9): a row whose turn ends on an API error is stopped and
    spawned fresh, where the pass of 2026-12-07 stood eight hours on two
    `529 Overloaded` answers. Detached by its own `start`, so it outlives
    the row that hands over; `stop` is the reap's."""
    return [sys.executable, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'driver_watch.py'),
            verb, ref]


def hand_to(name, opener_file, ungated=False, opener=None):
    cwd = tree()
    me = own_ref()
    if me is None:
        raise SystemExit('handover: CLAUDE_JOB_DIR is not set; `to` is a row\'s own act')
    if opener is None:
        # Read first: past the reaps below, a missing file would leave no
        # other row standing and none spawned.
        try:
            with open(opener_file) as f:
                opener = f.read().strip()
        except OSError as e:
            raise SystemExit(f'handover: the opener cannot be read: {opener_file}: {e.strerror}')
        if not opener:
            raise SystemExit(f'handover: the opener is empty: {opener_file}')
    dirty = run(['git', 'status', '--porcelain']).stdout.strip()
    if dirty:
        raise SystemExit(f'handover: the tree is dirty; bank first:\n{dirty}')
    branch = run(['git', 'rev-parse', '--abbrev-ref', 'HEAD']).stdout.strip()
    run(['git', 'fetch', '-q', 'origin', branch])
    head = run(['git', 'rev-parse', 'HEAD']).stdout.strip()
    pushed = run(['git', 'rev-parse', f'origin/{branch}']).stdout.strip()
    if ungated:
        ok, line = depth_line(own_ctx())
        if ok:
            raise SystemExit(f'handover: --ungated is for a row past its {CEILING_K} k ceiling; this one reads: {line}')
    elif head != pushed:
        raise SystemExit(f'handover: HEAD {head[:9]} is not origin/{branch} {pushed[:9]}; push the gated tip first')
    rows = roster()
    mine = next((r for r in rows if (r.get('session') or {}).get('id') == me), None)
    if mine is None:
        raise SystemExit(f'handover: this row ({me}) is not on ccc\'s roster')
    left = strays(mine['session'].get('pid'), process_table(), os.getpid())
    if left:
        lines = '\n'.join(f'  {pid} {command[:160]}' for pid, command in left)
        raise SystemExit('handover: a command is still running under this row, and the reap would kill it:\n' + lines)
    for row in driver_rows(rows, cwd):
        ref = row['session']['id']
        if ref != me and reap(ref) != 0:
            raise SystemExit(f'handover: could not reap {describe(row)}')
    model = DRIVERS[name][0]
    if ungated and head != pushed:
        opener = ungated_opener(head[:9], opener)
    prompt = (f'Your first act, before anything else: `python3 tools/handover.py reap {me}` '
              f'(the row that handed over to you; docs/DECISIONS.md entries 130 and 131 §8). '
              f'Then:\n\n{opener}\n')
    out = run(spawn_argv(name, cwd, own_name=mine['session'].get('name')), stdin=prompt)
    if out.returncode != 0:
        raise SystemExit(f'handover: ccc spawn exited {out.returncode}: {(out.stderr or out.stdout).strip()[:600]}')
    answer = json.loads(out.stdout)
    if answer.get('worktree'):
        raise SystemExit(f'handover: the spawn cut a worktree, which a driver row never has: {out.stdout[:400]}')
    print(f"handover: spawned {name} on {model}: {json.dumps(answer)[:400]}")
    # A handover never fails on its watcher: the row is spawned already.
    watched = run(watch_argv(answer['ref'])) if answer.get('ref') else None
    print(f"handover: {(watched.stdout or watched.stderr).strip()[:300] if watched else 'no ref in the answer; no watcher'}")
    print('handover: this row is reaped by the new one; end the turn now, asking nothing')
    return 0


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    sub = parser.add_subparsers(dest='verb', required=True)
    to = sub.add_parser('to')
    to.add_argument('name', choices=sorted(DRIVERS))
    to.add_argument('--opener-file', required=True)
    to.add_argument('--ungated', action='store_true')
    sub.add_parser('reap').add_argument('ref')
    sub.add_parser('wake')
    check = sub.add_parser('check')
    check.add_argument('--scoped', action='store_true')
    check.add_argument('--tip', default='HEAD')
    check.add_argument('--gates')
    pushes = sub.add_parser('push')
    pushes.add_argument('log')
    pushes.add_argument('--then', choices=sorted(DRIVERS))
    pushes.add_argument('--opener-file')
    rm = sub.add_parser('rm')
    rm.add_argument('ref')
    rm.add_argument('log')
    args = parser.parse_args(argv)
    if args.verb == 'rm':
        return lane_rm(args.ref, args.log)
    if args.verb == 'push':
        if bool(args.then) != bool(args.opener_file):
            parser.error('push: --then and --opener-file go together; nothing pushed')
        return push(args.log, args.then, args.opener_file)
    if args.verb == 'check':
        ok, line = check_line(roster(), tree())
        print(line)
        count, _ = landings_since_pass(tip=args.tip)
        landed, landings = landings_line(count, args.scoped, os.environ.get(WAIVER))
        shallow, depth = depth_line(own_ctx())
        print(f'Driver: {landings} · {depth}')
        behind, branch = trunk_behind()
        trunk, trunk_says = trunk_line(behind, branch)
        print(trunk_says)
        if args.gates and behind is not None:
            tip = run(['git', 'rev-parse', f'origin/{branch}']).stdout.strip()
            print(pushed_line(tip, green_commits(args.gates), branch))
        return 1 if not ok else 3 if not landed else 4 if not shallow else 5 if not trunk else 0
    if args.verb == 'reap':
        return reap(args.ref)
    if args.verb == 'wake':
        try:
            opener = queue_opener(open(os.path.join(tree(), 'docs/QUEUE.md')).read())
        except ValueError as e:
            raise SystemExit(f'handover: {e}')
        return hand_to('commander', None, opener=opener)
    return hand_to(args.name, args.opener_file, ungated=args.ungated)


if __name__ == '__main__':
    sys.exit(main())
