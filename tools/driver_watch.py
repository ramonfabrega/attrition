#!/usr/bin/env python3
"""driver_watch.py — a driver row that stopped on an API error, or on a wait that cannot end, is replaced by a fresh one.

`docs/DECISIONS.md` entry 178 §9 (Ramon, 2026-12-07). The pass of that day
ran unattended from 01:11, and at 02:20 and 02:21 two requests running were
answered `529 Overloaded`. The harness writes such an answer into the
transcript as the assistant's own message and ends the turn; nothing then
wakes the row. It stood eight hours with its work uncommitted until a
person looked.

A cron is not the mend: it fires its prompt into the row as it stands, and
a row that has stood for hours answers by reading its whole conversation
again, uncached (Ramon's word: never wake a stale context). So the wake is
a process with no model in it. It reads the row's transcript, and when the
last thing in it is an API error with nothing after it for `QUIET_S`, it
stops that row and spawns a fresh one of the same name, the way a handover
does. The fresh row reads the tree and what the old one left (`notes`),
and never the old conversation.

  driver_watch.py start [<ref>]
      Detach a watcher on the driver row <ref>, this row when none is
      given. `tools/handover.py to` starts one on the row it spawns. One
      watcher a row: a second `start` says who holds it.
  driver_watch.py run <ref>
      The loop, in the foreground: what `start` detaches.
  driver_watch.py check <ref>
      One poll, printed, and the oldest wait standing under the row with
      its age. Stops and spawns nothing.
  driver_watch.py notes <transcript>
      What a resuming row reads first: the old row's opener, what it last
      said, and its last tool calls.
  driver_watch.py status
      The watchers that have a process, and each one's log; an expired
      login's marker first, when one stands.

  driver_watch.py stop <ref>
      Stop the watcher on <ref>: what `tools/handover.py reap` does first.

On an API error it wakes only when all of these hold, and says which does not otherwise:
the row is a driver of this tree with a process; no driver row started
after it holds the tree; its turn is over (`job.tempo` is not `active`);
the last record of its conversation is the harness's `API Error` message;
that message and the file are `QUIET_S` old; and no command is running
under the row, since a stop would kill it and a command that ends
re-invokes the row by itself. A fresh row that stops the same way is
replaced after twice the quiet, `MAX_WAKES` times at most. `touch
~/Library/Caches/attrition/watch-off` holds every watcher still.

A wait that has stood is the second thing it wakes on. The pass of
2026-12-25 ended its turn cleanly on two builders, each in the background in
`until ! pgrep -f "tools/pass_acts.sh"`: each loop matched the other's
shell, so neither ended, and the row stood forty hours with its watcher
polling and nothing to say. So: when the turn is over, a shell the row
started is `STALL_S` old, and its whole descendant tree is shells and
`WAITERS`, the row is stopped and spawned fresh as above, under the same
`MAX_WAKES` and the same switch. It does not fire while another shell of the
row has work beneath it, which the stop would kill and whose end re-invokes
the row, nor within `QUIET_S` of the last write to the row's transcript or
a subagent's: a subagent's shells stand under the row, and its turns do not
show in `job.tempo`. A run launched detached is not beneath the shell that
waits on it, so a wait on one longer than `STALL_S` is taken for dead.

An expired login is told, not mended. On 2026-12-24 every row's turn ended
at 05:15 on `Login expired · Run /login …` and stood to 14:04: a fresh row
meets the same login, and only the user can renew it. So on that ending the
watcher stops and spawns nothing. It writes `~/Library/Caches/attrition/
login-expired` (the time and the row), posts one macOS notification, and,
when `~/Library/Caches/attrition/notify-cmd` exists, runs its one line as a
command with the message as the last argument. The marker is what makes it
once: it goes when a watched row is answered by the model again, or a
`/login` in it succeeds.

Its first firing was false (DECISIONS 179 §2). The pass's row stopped on
the 529 at 02:21 on 2026-12-07, a person cleared it at 10:22, and it
worked on to 12:11 and handed over. A `/clear` starts a new session file;
the roster names the new one while the row runs and the first one again
once the row is stopped. At 12:12:39, between the new driver's stop of the
row and its forget, this read the first file, found the 529 with nothing
after it for 6,630 s, and spawned a second `steer` beside the driver.
Three things hold it now, each alone enough for that sequence: the
conversation is the newest of the row's session files, no row is woken
while a later driver row holds the tree, and a reap stops the reaped row's
watcher before it stops the row.
"""
import glob
import json
import os
import re
import shlex
import signal
import subprocess
import sys
import time
from datetime import datetime

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import handover  # noqa: E402

POLL_S = 300
QUIET_S = 600
MAX_WAKES = 4
# How long a wait stands before it is taken for one that cannot end: three
# times the longest wait a rule allows, the hour of `tools/gamelog/waitrun.sh`.
STALL_S = 10800
# What a wait runs beneath its shell. `ugrep` is the `grep` of the harness's
# own shells.
WAITERS = handover.SHELLS + ('sleep', 'pgrep', 'tail', 'grep', 'ugrep', 'cat', 'wc', 'test', '[')
HEAD_CHARS = 200
DEAD_WAIT = 'a wait under it has stood'
# A row just spawned is not on ccc's roster at once: this many polls may
# miss it before a row never seen is taken for gone.
GRACE_POLLS = 3
STATE = os.path.expanduser('~/Library/Caches/attrition/watch')
SWITCH = os.path.expanduser('~/Library/Caches/attrition/watch-off')
# An expired login's marker, and the user's own way of being told: one line,
# a command the message is appended to. No file, no hook.
MARKER = os.path.expanduser('~/Library/Caches/attrition/login-expired')
HOOK = os.path.expanduser('~/Library/Caches/attrition/notify-cmd')
NOTIFY_S = 20
PROJECTS = os.path.expanduser('~/.claude/projects')
ERROR_PREFIX = 'API Error'
EXPIRED_PREFIX = 'Login expired'
RENEWED_PREFIX = '<local-command-stdout>Login successful'
STAMP = '%Y-%m-%d %H:%M:%S %z'
SYNTHETIC = '<synthetic>'
TAIL_BYTES = 4 << 20
# How much of a file's end is read for the row it belongs to.
ROW_BYTES = 1 << 20


def tail_records(path, limit=TAIL_BYTES):
    """The records in the last `limit` bytes of a transcript, oldest first.
    A first line cut by the seek is dropped; a line that is no JSON is
    skipped."""
    with open(path, 'rb') as f:
        f.seek(0, os.SEEK_END)
        size = f.tell()
        f.seek(max(0, size - limit))
        data = f.read().decode('utf-8', 'replace')
    lines = data.split('\n')
    if size > limit:
        lines = lines[1:]
    records = []
    for line in lines:
        if not line.strip():
            continue
        try:
            records.append(json.loads(line))
        except ValueError:
            continue
    return records


def text_of(record):
    content = (record.get('message') or {}).get('content')
    if isinstance(content, str):
        return content
    if isinstance(content, list):
        return '\n'.join(b.get('text', '') for b in content if isinstance(b, dict) and b.get('type') == 'text')
    return ''


def spoken(records):
    """The records of the conversation itself: a user's or the assistant's,
    on the main thread."""
    return [r for r in records if r.get('type') in ('user', 'assistant') and not r.get('isSidechain')]


def epoch(stamp):
    """Seconds since the epoch of a transcript's `2026-12-07T07:21:41.349Z`."""
    import calendar
    return calendar.timegm(time.strptime(stamp[:19], '%Y-%m-%dT%H:%M:%S'))


def stalled(records):
    """`(error, at)` when the last record of the conversation is the
    harness's API error, written as the assistant's message under the
    model `<synthetic>`; None otherwise. A user's record after it is a
    request on its way, and a limit's message is no API error: a fresh row
    would meet the same limit."""
    said = spoken(records)
    if not said:
        return None
    last = said[-1]
    message = last.get('message') or {}
    text = text_of(last).strip()
    if last.get('type') != 'assistant' or message.get('model') != SYNTHETIC or not text.startswith(ERROR_PREFIX):
        return None
    try:
        at = epoch(last.get('timestamp') or '')
    except ValueError:
        return None
    return text.split('\n')[0][:200], at


def renewed(record):
    """Whether a record shows the login working: the model's own answer, or
    the output of a `/login` that succeeded."""
    if record.get('type') == 'assistant':
        return (record.get('message') or {}).get('model') != SYNTHETIC
    return text_of(record).startswith(RENEWED_PREFIX)


def expired(records):
    """`(message, at)` when the harness's last answer in the conversation
    is that the login expired and nothing since shows it renewed; None
    otherwise. A user's record after it does not end it: on 2026-12-24 a
    task's notification was answered by the same message seven minutes on."""
    for record in reversed(spoken(records)):
        if renewed(record):
            return None
        if record.get('type') != 'assistant':
            continue
        text = text_of(record).strip()
        if not text.startswith(EXPIRED_PREFIX):
            return None
        try:
            return text.split('\n')[0][:200], epoch(record.get('timestamp') or '')
        except ValueError:
            return None
    return None


def renewed_at(records):
    """When the conversation last showed the login working, or None."""
    for record in reversed(spoken(records)):
        if renewed(record):
            try:
                return epoch(record.get('timestamp') or '')
            except ValueError:
                continue
    return None


def successors(row, rows):
    """The driver rows of `row`'s tree that have a process and were started
    after it, each described. A wake spawns a driver row, and a tree holds
    one: a row with a successor has handed over, whatever its conversation
    ends on. The row a fresh one is spawned over was started before it and
    is no successor, or the fresh row would go unwatched until its first
    act had reaped the old one. A row with no start time counts."""
    session = row.get('session') or {}
    mine = session.get('startedAt') or ''
    found = []
    for other in handover.driver_rows(rows, session.get('cwd') or ''):
        theirs = other.get('session') or {}
        if theirs.get('id') == session.get('id'):
            continue
        if not mine or not theirs.get('startedAt') or theirs['startedAt'] > mine:
            found.append(handover.describe(other))
    return found


def elapsed_s(etime):
    """Seconds of `ps`'s `[[dd-]hh:]mm:ss`; 0 for anything else, so a time
    that cannot be read is never an old one."""
    m = re.fullmatch(r'(?:(?:(\d+)-)?(\d+):)?(\d+):(\d+)', etime)
    days, hours, minutes, seconds = (int(g or 0) for g in m.groups()) if m else (0, 0, 0, 0)
    return ((days * 24 + hours) * 60 + minutes) * 60 + seconds


def words_of(command):
    """What a tool call ran, out of the shell line the harness wraps it in
    (`… && eval '<the command>' < /dev/null && pwd -P …`), on one line; the
    whole line when it is not so wrapped."""
    m = re.search(r"&& eval '(.*)' \\?< /dev/null", command, re.S)
    if m:
        command = m.group(1).replace("'\"'\"'", "'").replace("'\\''", "'")
    return ' '.join(command.replace('\\012', ' ').split())


def standing(pid, table, me):
    """`(waits, busy)` for the shells the row `pid` started, off `table`,
    `{pid: (ppid, seconds, command)}`: `waits` is `(seconds, pid, command)`
    for each whose whole descendant tree is waiters, the oldest first, and
    `busy` counts those with anything else beneath them. Which children are
    a tool call's is `handover.strays`'s to say."""
    children = {}
    for child, (parent, _, command) in table.items():
        children.setdefault(parent, []).append((child, command))

    def idle(parent):
        for child, command in children.get(parent, ()):
            name = os.path.basename((command.split() or ['?'])[0].strip('()')).lstrip('-')
            if name not in WAITERS or not idle(child):
                return False
        return True

    waits, busy = [], 0
    for shell, command in handover.strays(pid, {k: (v[0], v[2]) for k, v in table.items()}, me) if pid else ():
        if idle(shell):
            waits.append((table[shell][1], shell, words_of(command)[:HEAD_CHARS]))
        else:
            busy += 1
    return sorted(waits, key=lambda w: (-w[0], w[1])), busy


def stood(waits, busy, still, quiet=QUIET_S):
    """`(act, why)` on the oldest of a row's waits, its turn being over; None
    when none stands. The words before the first colon name the state and
    hold no number: the loop logs a state once."""
    if not waits:
        return None
    age, pid, command = waits[0]
    if age < STALL_S:
        return 'wait', f'a wait stands under it: pid {pid} has stood {age} s, under {STALL_S} s: {command}'
    if busy:
        return 'wait', (f'a wait has stood too long under it and work runs beside it: pid {pid} has stood {age} s, and '
                        f'{busy} other command(s) at work would be killed by a stop: {command}')
    if still < quiet:
        return 'wait', (f'a wait has stood too long under it and it is not quiet: pid {pid} has stood {age} s, and the '
                        f'row or a subagent of it wrote {int(still)} s ago, under {quiet} s: {command}')
    return 'wake', f'{DEAD_WAIT} {age} s with nothing running beneath it: pid {pid} {command}'


def verdict(row, records, mtime, now, running, quiet=QUIET_S, successors=(), waits=(), busy=0, touched=0):
    """`(act, why)` for one poll: `gone` (the watch is over), `wake`,
    `expired` (the login, which no fresh row mends), or `wait` with the
    condition that does not hold. `waits` and `busy` are `standing`'s,
    `touched` the last write by the row or a subagent of it."""
    session = (row or {}).get('session') or {}
    if row is None or session.get('state') == 'stopped' or row.get('archived'):
        return 'gone', 'the row is off the roster or stopped'
    if session.get('name') not in handover.DRIVERS:
        return 'gone', f"{session.get('name')} is no driver row"
    if successors:
        return 'wait', f'a later driver row holds the tree, {successors[0]}: a wake would spawn a second'
    if (row.get('job') or {}).get('tempo') == 'active':
        return 'wait', 'its turn is running'
    if records is None:
        return 'wait', 'no transcript found for its session'
    out = expired(records)
    if out is not None:
        message, at = out
        return 'expired', f'{message} (since {time.strftime(STAMP, time.localtime(at))}); only the user can renew it'
    found = stalled(records)
    dead = stood(waits, busy, now - max(mtime, touched), quiet)
    if found is None:
        return dead or ('wait', 'its conversation does not end on an API error')
    if dead and dead[0] == 'wake':
        return dead
    error, at = found
    still = now - max(at, mtime)
    if still < quiet:
        return 'wait', f'{error}: {int(still)} s ago, under {quiet} s'
    if running:
        return 'wait', f'{error}: {len(running)} command(s) still run under it, and each re-invokes it when it ends'
    return 'wake', f'{error}: nothing after it for {int(still)} s'


def first_session_of(path):
    """The first session of the row a transcript belongs to. The harness
    writes it as `session_id` on every assistant record and keeps it across
    a `/clear`, which starts a new file under a new `sessionId`. The file's
    own name when no record in its last `ROW_BYTES` says."""
    for record in reversed(tail_records(path, limit=ROW_BYTES)):
        if record.get('session_id'):
            return record['session_id']
    return os.path.basename(path)[:-len('.jsonl')]


def transcript_of(session_id, projects=PROJECTS):
    """The row's conversation as it stands: the newest of its session
    files. `session_id` is the roster's, which names the row's current
    session while it runs and its first once it is stopped; the others are
    the files beside it, written since, whose records name the same first
    session."""
    found = glob.glob(os.path.join(projects, '*', f'{session_id}.jsonl')) if session_id else []
    if not found:
        return None
    named = found[0]
    first = first_session_of(named)
    well = os.path.dirname(named)
    family = {named} | set(glob.glob(os.path.join(well, f'{first}.jsonl')))
    since = min(os.path.getmtime(path) for path in family)
    for path in glob.glob(os.path.join(well, '*.jsonl')):
        if path not in family and os.path.getmtime(path) >= since and first_session_of(path) == first:
            family.add(path)
    return max(family, key=os.path.getmtime)


HARNESS_TEXT = ('<local-command', '<command-name>', '<task-notification>', '<system-reminder>')


def opener_of(records):
    """The first thing a person or a handing row said to it: the first
    user text that is not the harness's own (a `/clear`'s caveat, a task's
    notification)."""
    for r in spoken(records):
        text = text_of(r).strip()
        if r.get('type') == 'user' and text and not text.startswith(HARNESS_TEXT):
            return text
    return ''


def notes(path, texts=10, calls=14):
    """What a resuming row reads of the row it replaces."""
    records = tail_records(path, limit=64 << 20)
    said = spoken(records)
    out = [f'# {path}', '']
    out += ['## What it was opened with', '', opener_of(records)[:4000], '']
    words = [(r.get('timestamp', '')[:19], text_of(r).strip()) for r in said
             if r.get('type') == 'assistant' and text_of(r).strip()]
    out += [f'## What it last said ({min(texts, len(words))} of {len(words)} messages, times in UTC)', '']
    for stamp, text in words[-texts:]:
        out += [f'### {stamp}', '', text[:1500], '']
    used = []
    for r in said:
        content = (r.get('message') or {}).get('content')
        if r.get('type') != 'assistant' or not isinstance(content, list):
            continue
        for block in content:
            if isinstance(block, dict) and block.get('type') == 'tool_use':
                used.append((r.get('timestamp', '')[:19], block.get('name'), json.dumps(block.get('input'))[:400]))
    out += [f'## Its last tool calls ({min(calls, len(used))} of {len(used)})', '']
    out += [f'- {stamp} {name}: {given}' for stamp, name, given in used[-calls:]]
    return '\n'.join(out) + '\n'


def ended_on_error(error, at, now):
    """What stopped the row, and what was running under it, for the prompt."""
    stamp = time.strftime('%Y-%m-%d %H:%M:%S %z', time.localtime(at))
    return (f'ended its turn at {stamp} on `{error}` and nothing followed for {int((now - at) / 60)} minutes',
            'No command of its was running when it was stopped.')


def ended_on_wait(age, pid, command):
    return (f'ended its turn on a wait that never ended: the shell pid {pid} under it had stood {age} s with nothing '
            f'running beneath it, on `{command}`',
            'Nothing else was at work under it. That wait was its or a subagent\'s: read what it waited on '
            '(a log, a pid) before you do the step it held, and wait again only by `zsh tools/wait_on.sh`, never on a '
            'name. A subagent of its is gone with it, and its notes and its worktree stand.')


def resume_prompt(name, ref, transcript, ended, commands, opener):
    return (
        f'You are `{name}`, started fresh by `tools/driver_watch.py` to resume. The row `{ref}` {ended}, so the '
        f'watcher stopped it and spawned you (docs/DECISIONS.md entry 178 §9). Its conversation is not yours and is '
        f'not to be reloaded. Read what it left, in this order: `git status --short` and `git log -3 --oneline`, since its '
        f'work may stand uncommitted in the tree; `python3 tools/driver_watch.py notes {transcript}`, its opener, '
        f'what it last said and its last tool calls; and, for a pass, its directory under '
        f'`~/Library/Caches/attrition/`. {commands} Carry on from where '
        f'it stopped, run nothing again that a log shows done, and say in your first line that you are a resumed '
        f'row. What it was opened with:\n\n{opener.strip()[:6000]}\n')


class Host:
    """What the loop asks of the machine, one method each, so a test can
    stand in for it."""

    def now(self):
        return time.time()

    def sleep(self, seconds):
        time.sleep(seconds)

    def held(self):
        return os.path.exists(SWITCH)

    def row(self, ref):
        self.rows = handover.roster()
        return next((r for r in self.rows if (r.get('session') or {}).get('id') == ref), None)

    def successors(self, row):
        """Read off the roster `row` was found on."""
        return successors(row, self.rows)

    def transcript(self, row):
        return transcript_of(((row or {}).get('session') or {}).get('sessionId'))

    def read(self, path):
        return tail_records(path), os.path.getmtime(path)

    def opener(self, path):
        return opener_of(tail_records(path, limit=64 << 20))

    def running(self, row):
        pid = ((row or {}).get('session') or {}).get('pid')
        return handover.strays(pid, handover.process_table(), os.getpid()) if pid else []

    def processes(self):
        """`{pid: (ppid, seconds, command)}` of every process."""
        table = {}
        for line in handover.run(['ps', '-axo', 'pid=,ppid=,etime=,command=']).stdout.splitlines():
            parts = line.split(None, 3)
            if len(parts) == 4:
                table[int(parts[0])] = (int(parts[1]), elapsed_s(parts[2]), parts[3])
        return table

    def touched(self, path):
        """The last write to a transcript or to one of its subagents'."""
        newest = 0
        for file in [path] + glob.glob(os.path.join(path[:-len('.jsonl')], 'subagents', '*.jsonl')):
            try:
                newest = max(newest, os.path.getmtime(file))
            except OSError:
                continue
        return newest

    def reap(self, ref):
        return handover.reap(ref)

    def spawn(self, name, cwd, prompt):
        out = handover.run(handover.spawn_argv(name, cwd), stdin=prompt)
        if out.returncode != 0:
            raise RuntimeError(f'ccc spawn exited {out.returncode}: {(out.stderr or out.stdout).strip()[:400]}')
        return json.loads(out.stdout).get('ref')

    def follow(self, ref):
        """The watch moves to the row it spawned: `holder` answers for it."""
        os.makedirs(STATE, exist_ok=True)
        with open(pid_file(ref), 'w') as f:
            f.write(str(os.getpid()))

    def leave(self, ref):
        """The row it moved on from is no longer its: a reap of that ref
        stops the watcher its pid file names."""
        try:
            with open(pid_file(ref)) as f:
                mine = f.read().strip() == str(os.getpid())
            if mine:
                os.remove(pid_file(ref))
        except OSError:
            pass

    def marker(self):
        """`(at, ref)` of the expired login that stands, or None."""
        try:
            with open(MARKER) as f:
                day, clock, zone, ref = f.read().split()
            return int(datetime.strptime(f'{day} {clock} {zone}', STAMP).timestamp()), ref
        except (OSError, ValueError):
            return None

    def mark(self, at, ref):
        os.makedirs(os.path.dirname(MARKER), exist_ok=True)
        with open(MARKER, 'w') as f:
            f.write(f'{time.strftime(STAMP, time.localtime(at))} {ref}\n')

    def unmark(self):
        try:
            os.remove(MARKER)
        except FileNotFoundError:
            pass

    def notify(self, message):
        """The local notification, then the user's hook when there is one.
        Neither goes through a shell, and neither's failure is raised."""
        self._tell('the notification', ['osascript', '-e', 'on run argv', '-e',
                                        'display notification (item 1 of argv) with title "attrition"',
                                        '-e', 'end run', message])
        try:
            with open(HOOK) as f:
                words = [os.path.expanduser(word) for word in shlex.split(f.readline())]
        except FileNotFoundError:
            return
        except (OSError, ValueError) as e:
            self.log(f'the notify hook {HOOK} cannot be read: {e}')
            return
        if words:
            self._tell('the notify hook', words + [message])

    def _tell(self, what, argv):
        # Output to nowhere: a pipe a grandchild holds would outlast the timeout.
        try:
            code = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL,
                                  stderr=subprocess.DEVNULL, timeout=NOTIFY_S).returncode
            if code != 0:
                self.log(f'{what} exited {code}')
        except (OSError, ValueError, subprocess.SubprocessError) as e:
            self.log(f'{what} failed: {type(e).__name__}: {str(e)[:200]}')

    def log(self, line):
        print(f"{time.strftime('%Y-%m-%d %H:%M:%S %z')} {line}", flush=True)


def poll(host, ref, quiet=QUIET_S):
    """One poll of the row `ref`: `(act, why, facts)`."""
    row = host.row(ref)
    path = host.transcript(row) if row is not None else None
    records, mtime = host.read(path) if path else (None, 0)
    running = host.running(row) if row is not None else []
    after = host.successors(row) if row is not None else []
    pid = ((row or {}).get('session') or {}).get('pid')
    waits, busy = standing(pid, host.processes(), os.getpid()) if pid else ([], 0)
    touched = host.touched(path) if path and waits else 0
    act, why = verdict(row, records, mtime, host.now(), running, quiet, after, waits, busy, touched)
    return act, why, {'row': row, 'transcript': path, 'records': records, 'waits': waits,
                      'dead': act == 'wake' and why.startswith(DEAD_WAIT)}


def mind_login(host, ref, act, facts, told):
    """Tell the user of an expired login once, and lift the marker when the
    login has worked since. Returns the occurrence that stands, `(at, ref)`
    or None, which the loop hands back as `told`: with it a marker that
    could not be written still does not repeat the notice."""
    records = facts.get('records')
    if records is None:
        return told
    standing = host.marker() or told
    worked = renewed_at(records)
    if standing and worked is not None and worked > standing[0]:
        host.unmark()
        host.log(f'{ref}: the login works again; the marker of {standing[1]} is lifted')
        standing = None
    if act != 'expired' or standing:
        return standing
    at = expired(records)[1]
    row = facts['row']['session']
    try:
        host.mark(at, ref)
    except OSError as e:
        host.log(f'{ref}: the marker {MARKER} was not written: {e}')
    host.log(f'{ref}: the user is told once that the login expired')
    host.notify(f"Login expired: {row['name']} {ref} stopped at {time.strftime('%H:%M', time.localtime(at))}. "
                'Run /login; every row waits on it.')
    return at, ref


def watch(host, ref, poll_s=POLL_S, quiet=QUIET_S, max_wakes=MAX_WAKES):
    """The loop. 0: the row is gone, the watch over. 1: `max_wakes` fresh
    rows each stopped, on an API error or a wait, and no more is spawned."""
    wakes = 0
    said = told = None
    seen, misses = False, 0
    while True:
        if host.held():
            act, why, facts = 'wait', f'{SWITCH} holds every watcher', {}
        else:
            try:
                act, why, facts = poll(host, ref, quiet * (2 ** wakes))
            except (SystemExit, OSError, ValueError, RuntimeError) as e:
                act, why, facts = 'wait', f'the poll failed: {e}', {}
        if facts.get('row') is not None:
            seen = True
        elif act == 'gone' and not seen and misses < GRACE_POLLS:
            misses += 1
            act, why = 'wait', 'not on the roster yet'
        if (act, why.split(':')[0]) != said:
            host.log(f'{ref}: {act}: {why}')
            said = (act, why.split(':')[0])
        try:
            told = mind_login(host, ref, act, facts, told)
        except OSError as e:
            host.log(f'{ref}: the login marker: {e}')
        if act == 'gone':
            return 0
        if act == 'wake':
            if wakes >= max_wakes:
                host.log(f'{ref}: {wakes} fresh rows each stopped on an API error or a wait; no more is spawned')
                return 1
            session = facts['row']['session']
            name, cwd = session['name'], session['cwd']
            ended, commands = (ended_on_wait(*facts['waits'][0]) if facts['dead'] else
                               ended_on_error(*stalled(facts['records']), host.now()))
            prompt = resume_prompt(name, ref, facts['transcript'], ended, commands, host.opener(facts['transcript']))
            try:
                code = host.reap(ref)
                if code != 0:
                    raise RuntimeError(f'the reap of {ref} exited {code}')
                new = host.spawn(name, cwd, prompt)
            except (SystemExit, OSError, ValueError, RuntimeError) as e:
                host.log(f'{ref}: the wake failed and the watch ends: {e}')
                return 1
            wakes += 1
            host.log(f'{ref}: stopped, and `{name}` spawned fresh as {new} (wake {wakes} of {max_wakes})')
            if not new:
                return 1
            host.leave(ref)
            ref, said, seen, misses = new, None, False, 0
            host.follow(ref)
        host.sleep(poll_s)


def pid_file(ref):
    return os.path.join(STATE, f'{ref}.pid')


def holder(ref):
    """The pid of the watcher on `ref` when it has a process, else None."""
    try:
        pid = int(open(pid_file(ref)).read().strip())
        os.kill(pid, 0)
    except (OSError, ValueError):
        return None
    command = handover.run(['ps', '-o', 'command=', '-p', str(pid)]).stdout
    return pid if 'driver_watch.py' in command else None


def lineage(table, me):
    """`me` and its ancestors in `table`, `{pid: (ppid, command)}`."""
    seen, walk = set(), me
    while walk in table and walk not in seen:
        seen.add(walk)
        walk = table[walk][0]
    return seen


def stop(ref, held=holder, table=None, me=None, kill=os.kill):
    """Stop the watcher on `ref` and say what was done. A reap of the row
    calls it (`handover.reap`): the watcher of a reaped row otherwise
    polls on, and f36321f8's woke its row a minute after the reap. A
    watcher that reaps its own row to spawn it fresh is this call's
    ancestor, and is left."""
    pid = held(ref)
    if pid is None:
        return f'driver_watch: no watcher on {ref}'
    table = handover.process_table() if table is None else table
    if pid in lineage(table, os.getpid() if me is None else me):
        return f'driver_watch: the watcher on {ref}, pid {pid}, is the one reaping it; left'
    kill(pid, signal.SIGTERM)
    try:
        os.remove(pid_file(ref))
    except OSError:
        pass
    return f'driver_watch: stopped the watcher on {ref}, pid {pid}'


def start(ref):
    """Detach `run <ref>`: its own session, no terminal, its output in
    `STATE/<ref>.log`. The row that calls this can end, be stopped or be
    forgotten without it."""
    os.makedirs(STATE, exist_ok=True)
    pid = holder(ref)
    if pid is not None:
        print(f'driver_watch: {ref} is watched already, pid {pid}, log {STATE}/{ref}.log')
        return 0
    log = open(os.path.join(STATE, f'{ref}.log'), 'a')
    child = subprocess.Popen([sys.executable, os.path.abspath(__file__), 'run', ref], stdin=subprocess.DEVNULL,
                             stdout=log, stderr=log, start_new_session=True, cwd=handover.tree() or None)
    print(f'driver_watch: watching {ref}, pid {child.pid}, log {log.name}')
    return 0


def main(argv=None):
    argv = sys.argv[1:] if argv is None else argv
    verb = argv[0] if argv else ''
    if verb == 'notes' and len(argv) == 2:
        sys.stdout.write(notes(argv[1]))
        return 0
    if verb == 'status' and len(argv) == 1:
        standing = Host().marker()
        if standing:
            at, ref = standing
            print(f'login expired: since {time.strftime(STAMP, time.localtime(at))}, seen on {ref}; run /login '
                  f'({MARKER})')
        for path in sorted(glob.glob(os.path.join(STATE, '*.pid'))):
            ref = os.path.basename(path)[:-4]
            pid = holder(ref)
            if pid is not None:
                print(f'{ref}: pid {pid}, log {STATE}/{ref}.log')
        return 0
    ref = argv[1] if len(argv) == 2 else handover.own_ref() if len(argv) == 1 else None
    if verb not in ('start', 'run', 'check', 'stop') or not ref or (verb == 'stop' and len(argv) != 2):
        print(__doc__.split('\n\n')[0] + '\n\nusage: driver_watch.py start [<ref>] | run <ref> | check <ref> | '
              'stop <ref> | notes <transcript> | status', file=sys.stderr)
        return 2
    if verb == 'start':
        return start(ref)
    if verb == 'stop':
        print(stop(ref))
        return 0
    if verb == 'check':
        act, why, facts = poll(Host(), ref)
        print(f"{ref}: {act}: {why} (transcript {facts.get('transcript')})")
        for age, pid, command in facts['waits'][:1]:
            print(f'{ref}: oldest wait under it: pid {pid}, {age} s: {command}')
        if not facts['waits']:
            print(f'{ref}: no wait stands under it')
        return 0
    host = Host()
    host.follow(ref)
    return watch(host, ref)


if __name__ == '__main__':
    sys.exit(main())
