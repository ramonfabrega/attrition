#!/usr/bin/env python3
"""mutate.py — one mutation, scored by its command's exit, on a clean tree.

A mutation is "commit, mutate, run, restore from git, `touch`" (the brief's
build rows 784 and 907). Seventy-eight of them in one tranche were scratch
scripts, and one let its worker edit sources while it ran, so the verdict
was measured on a tree nobody could name (parked 1387, 1391 — the third
reach of the shape, the twenty-third pass).

    python3 tools/mutate.py --edit crates/sim/src/x.rs 'old text' 'new text' \\
        -- cargo test --release -p rondata run470_is_great_sahara
    python3 tools/mutate.py --patch mutation.diff -- cargo test …

What it refuses, each before anything is written:

  * a tree with a tracked modification (`git status --porcelain -uno`
    non-empty) — commit first, so the restore has something to restore to;
  * a tree another cargo is building (its build directory's `.cargo-lock`
    is held) — a source mutated under a compile is compiled into that
    build, which then reports the mutant's numbers as its own (item 4674);
  * a mutation that took nothing (`git diff --stat` empty after it);
  * a tree that changed under the command — anything tracked that differs
    from the restore, or the mutated files differing again after the
    restore. Then there is no verdict: exit 2 and the reason.

Otherwise the command's own exit code is this script's, the restored
files are `touch`ed so cargo rebuilds, and the last line is one of

    mutation: held — <command> exited N       (the walk caught it)
    mutation: failed nothing — <command> exited 0
    mutation: hung — killed after N s          (counted as caught; Loop 3276)
    mutation: hung — killed after N s; K survived: PID (ARGV), …   (Loop 3839)
    mutation: hung — killed after N s, past W s waiting for admission
    mutation: no verdict — killed after W s waiting for admission, never admitted
    mutation: no verdict — the command did not compile   (Loop 3300)

A mutant past `--timeout` (a batch's default: five times the un-mutated
run, at least a minute) is killed with every descendant and counted as
caught — a mutant of `find_ordered_collision` that never terminated held
one `cargo test` for 100 minutes (Loop 3276). Every descendant, not the
process group: `zsh tools/check.sh test` runs cargo under
`resource_budget.py`, which starts it in a session of its own, and a
`killpg` that reached only the wrapper left a test binary running 84
minutes while this script waited on the pipe it held (Loop 3839); a
descendant SIGKILL does not end is named on the verdict line. A run whose output says the
command did not compile (`error: could not compile`, `error[E…]`) is no
verdict and counted apart: `cargo test` exits 101 for a type error as it
does for a red walk, and a lane read one as a catch (Loop 3300). A signal
under the run (`TaskStop`, SIGTERM, SIGHUP, ^C) restores the tree first.

**The timeout is of the run, never of the queue** (item 5298, the pass of
2026-12-17). `zsh tools/check.sh test` runs cargo under
`resource_budget.py`, whose supervisor prints `waiting for shared
admission` when the host's slots are taken and `admitted after N s` when
it has one; the clock stands between the two. It counted the queue
before, and a mutant waiting behind another worktree's reservation was
killed there and "counted as held" with no red printed: four of eleven
breaks of one batch, one false green a break. A mutant still queued after
`ADMISSION_CEILING` seconds never ran, so nothing caught it: no verdict,
counted apart, the batch red.
"""
import argparse
import fcntl
import os
import re
import select
import signal
import subprocess
import sys
import time
from pathlib import Path


class Refused(Exception):
    pass


class Hung(Exception):
    """The command ran past the timeout; killed, the tree restored.
    `survivors` is `[(pid, argv)]` of the descendants SIGKILL did not end
    (Loop 3839): the message says `killed` only when it is empty."""

    def __init__(self, timeout, survivors=(), waited=0.0):
        self.timeout = timeout
        self.survivors = list(survivors)
        self.waited = waited
        message = f'killed after {timeout:g} s'
        if waited >= 0.05:
            message += f', past {waited:.1f} s waiting for admission'
        if self.survivors:
            message += f'; {len(self.survivors)} survived: ' + ', '.join(
                f'{pid} ({argv})' for pid, argv in self.survivors)
        super().__init__(message)


class NoVerdict(Exception):
    """The command did not compile, or never left the host budget's queue,
    so its exit scores nothing."""


class Ran(tuple):
    """`(code, output)` of a command that ended, and `waited`, the seconds
    it stood in the host budget's queue: the run's length is the wall's
    less that."""

    def __new__(cls, code, output, waited=0.0):
        self = super().__new__(cls, (code, output))
        self.waited = waited
        return self


class Queue:
    """What the command's output says of the host budget's queue: the
    supervisors waiting now and the seconds the clock has stood for them.
    The clock stands while any waits; a command is one cargo under one
    supervisor, and two that wait together are counted once."""

    def __init__(self):
        self.waiting = set()
        self.stood = 0.0
        self.since = None

    def line(self, text, now):
        queued, admitted = WAITING.search(text), ADMITTED.search(text)
        if queued:
            self.waiting.add(queued.group(1))
            if self.since is None:
                self.since = now
        elif admitted and admitted.group(1) in self.waiting:
            self.waiting.discard(admitted.group(1))
            if not self.waiting:
                self.stood += now - self.since
                self.since = None

    def read(self, now):
        """`(seconds stood in all, seconds of the wait still open)`."""
        open_wait = now - self.since if self.since is not None else 0.0
        return self.stood + open_wait, open_wait


COMPILE_FAILED = ('error: could not compile', 'error[E')

# The host budget's supervisor, queued and admitted (`resource_budget.py`).
WAITING = re.compile(r'resource budget: supervisor (\d+) waiting for shared admission')
ADMITTED = re.compile(r'resource budget: supervisor (\d+) admitted after')
# Seconds a command may stand in the budget's queue before it is given up:
# the drain's whole gate of 2026-12-17 held its longest lease 1,158.9 s
# (`gate-drain-1217.log`, `Admission wait:`), so an hour is three of those.
ADMISSION_CEILING = 3600.0

# The clock a run's timeout and its queue are read on: the host's, and a
# test's own where the test drives it (the pass of 2026-12-20: a 4 s
# timeout read on the host's clock was spent on two interpreters' start at
# load 134, and a booking gate went red with nothing wrong here). Every
# reading that scores a run goes through it; the drain after a kill is a
# real wait and keeps the host's.
clock = time.monotonic


def timeout_for(unmutated_seconds):
    """A batch's per-mutant timeout: five times the un-mutated run, at
    least a minute (Loop 3276)."""
    return max(60.0, 5.0 * unmutated_seconds)


def process_table():
    """`{pid: (ppid, argv)}` of the live processes; a zombie is dead."""
    rows = subprocess.run(['ps', '-axo', 'pid=,ppid=,stat=,command='],
                          capture_output=True, text=True).stdout
    table = {}
    for line in rows.splitlines():
        parts = line.split(None, 3)
        if len(parts) < 3 or parts[2].startswith('Z'):
            continue
        table[int(parts[0])] = (int(parts[1]), parts[3] if len(parts) > 3 else '')
    return table


def descendants(table, roots):
    """The pids under `roots` in `table`, deepest first (children before
    their parents), `roots` themselves last."""
    children = {}
    for pid, (parent, _) in table.items():
        children.setdefault(parent, []).append(pid)
    depth = {r: 0 for r in roots}
    pending = list(roots)
    while pending:
        pid = pending.pop()
        for child in children.get(pid, []):
            if child not in depth:
                depth[child] = depth[pid] + 1
                pending.append(child)
    return sorted(depth, key=lambda p: -depth[p])


def kill_tree(pid, rounds=10):
    """SIGKILL `pid`'s whole tree, not only its process group (Loop 3839:
    `resource_budget.py` starts cargo in a session of its own, so `killpg`
    of the wrapper's group left the test binary running for 84 minutes).
    Every pid a walk meets is remembered and later walks start from all
    of them — a child whose parent dies is re-parented to launchd, and no
    walk from `pid` finds it again. The tree is frozen first (SIGSTOP,
    parents first, until a walk finds nobody new) so nothing forks under
    the kill; then SIGKILL, children before parents, until a walk finds
    nobody alive or `rounds` run out. Returns `[(pid, argv)]` of the
    survivors."""
    seen = {pid: ''}

    def walk():
        table = process_table()
        order = descendants(table, [p for p in seen if p in table])
        for p in order:
            seen[p] = table[p][1]
        return order

    def send(pids, sig):
        for p in pids:
            try:
                os.kill(p, sig)
            except (ProcessLookupError, PermissionError):
                pass

    for _ in range(rounds):
        known = set(seen)
        send(reversed(walk()), signal.SIGSTOP)
        if set(seen) == known:
            break
    for _ in range(rounds):
        order = walk()
        if not order:
            return []
        send(order, signal.SIGKILL)
        time.sleep(0.05)
    table = process_table()
    return [(p, table[p][1]) for p in seen if p in table]


def run_command(command, root, timeout=None, out=sys.stdout):
    """The command in its own process group, its output copied to `out`
    when it ends; `Ran(code, output)`, or `Hung` after `timeout` seconds
    of its run, every descendant killed first (Loop 3839) and the
    survivors named. The seconds it stands in the host budget's queue are
    not its run (`Queue`); past `ADMISSION_CEILING` of them in one wait it
    is killed as it would be hung, and `NoVerdict` says it never ran.

    The command has ended when its pipe has: a descendant that outlives
    it and holds the pipe is still the command running (Loop 3839). The
    pipe is read here, on this thread, so it can be closed here: a close
    under a second thread's blocked read waits on that read."""
    env = dict(os.environ, PYTHONDONTWRITEBYTECODE='1')
    proc = subprocess.Popen(command, cwd=root, env=env, stdout=subprocess.PIPE,
                            stderr=subprocess.STDOUT, start_new_session=True)
    fd = proc.stdout.fileno()
    queue = Queue()
    chunks = []
    tail = b''

    def pump(seconds):
        """Read what the pipe holds within `seconds`; False at its end."""
        nonlocal tail
        if not select.select([fd], [], [], seconds)[0]:
            return True
        chunk = os.read(fd, 1 << 16)
        if not chunk:
            return False
        chunks.append(chunk)
        *whole, tail = (tail + chunk).split(b'\n')
        now = clock()
        for line in whole:
            queue.line(line.decode('utf-8', 'replace'), now)
        return True

    def kill():
        survivors = kill_tree(proc.pid)
        try:
            os.killpg(proc.pid, signal.SIGKILL)
        except (ProcessLookupError, PermissionError):
            pass
        # A survivor still holding the pipe would hold this read for as
        # long as it runs (the 84 minutes were spent here).
        until = time.monotonic() + 5
        while time.monotonic() < until and pump(0.1):
            pass
        proc.stdout.close()
        proc.wait()
        return survivors

    began = clock()
    try:
        while pump(0.1):
            now = clock()
            stood, open_wait = queue.read(now)
            if open_wait > ADMISSION_CEILING:
                kill()
                raise NoVerdict(f'killed after {open_wait:.0f} s waiting for admission, never admitted; '
                                'a mutant that did not run was caught by nothing')
            if timeout is not None and now - began - stood > timeout:
                raise Hung(timeout, kill(), waited=stood)
    except BaseException as e:
        if not isinstance(e, (Hung, NoVerdict)):
            kill()
        raise
    proc.stdout.close()
    proc.wait()
    output = b''.join(chunks).decode('utf-8', 'replace')
    out.write(output)
    out.flush()
    return Ran(proc.returncode, output, queue.read(clock())[0])


def git(root, *args, check=True):
    p = subprocess.run(['git', *args], cwd=root, capture_output=True, text=True)
    if check and p.returncode != 0:
        raise Refused(f'git {" ".join(args)}: {p.stderr.strip() or p.stdout.strip()}')
    return p.stdout


def dirty(root):
    """Tracked paths that differ from HEAD, one per line."""
    return [l[3:] for l in git(root, 'status', '--porcelain', '-uno').splitlines() if l]


def building(root):
    """The build directories of this tree a cargo is compiling into, as
    their lock files' paths. Cargo holds an exclusive `flock` on
    `<target>/<profile>/.cargo-lock` while it compiles and lets it go
    before a test binary runs, so a held lock is a compile in flight and a
    test that is only running holds none."""
    target = Path(os.environ.get('CARGO_TARGET_DIR') or Path(root) / 'target')
    held = []
    for lock in sorted({*target.glob('*/.cargo-lock'), *target.glob('*/*/.cargo-lock')}):
        try:
            with open(lock) as f:
                fcntl.flock(f, fcntl.LOCK_SH | fcntl.LOCK_NB)
                fcntl.flock(f, fcntl.LOCK_UN)
        except BlockingIOError:
            held.append(str(lock))
        except OSError:
            continue
    return held


def apply_edit(root, path, old, new, nth=None):
    """Replace one occurrence of `old`: the only one, or the `nth` (from one,
    Loop 2784 — an ambiguous match cost a lane three refusals and a rerun)."""
    p = Path(root) / path
    text = p.read_text()
    n = text.count(old)
    if nth is None:
        if n != 1:
            raise Refused(f'{path}: the old text occurs {n} times, not once; --nth N takes the Nth')
        nth = 1
    elif not 1 <= nth <= n:
        raise Refused(f'{path}: --nth {nth} but the old text occurs {n} time(s)')
    at = -1
    for _ in range(nth):
        at = text.index(old, at + 1)
    p.write_text(text[:at] + new + text[at + len(old):])
    return [path]


def apply_patch(root, patch):
    patch = Path(patch).resolve()
    files = git(root, 'apply', '--numstat', str(patch)).split()
    paths = files[2::3]
    git(root, 'apply', str(patch))
    return paths


def restore(root, paths):
    git(root, 'checkout', '--', *paths)
    now = time.time()
    for p in paths:
        os.utime(Path(root) / p, (now, now))


def run(root, mutate, command, out=sys.stdout, timeout=None):
    """`mutate(root) -> [paths]`; returns the command's exit, or raises
    Refused, Hung (past `timeout`) or NoVerdict (it did not compile). The
    tree is restored on every path out, a signal's included."""
    before = dirty(root)
    if before:
        raise Refused('the tree is dirty; commit first: ' + ', '.join(before))
    held = building(root)
    if held:
        raise Refused('another cargo is compiling this tree (' + ', '.join(held) + ' is held); a source '
                      'mutated under it is compiled into that build. Wait for its build line, then mutate')
    paths = mutate(root)
    try:
        stat = git(root, 'diff', '--stat').strip()
        if not stat:
            raise Refused('the mutation took nothing: `git diff --stat` is empty')
        print(stat, file=out)
        print(f'mutation applied to {", ".join(paths)}; running: {" ".join(command)}', file=out, flush=True)
        applied = git(root, 'diff')
    except BaseException:
        # A signal between the edit and the run's own `finally` (the test's
        # SIGTERM lands in `git diff --stat`, item 3306) restores too.
        restore(root, paths)
        raise
    output = ''
    try:
        # No bytecode is written under the run: a `.pyc` records its
        # source's mtime to the second and its size, and a mutation of
        # the same length restored inside that second leaves one that
        # still matches — the next run of the restored source is the
        # mutant's (the twenty-fourth pass, on `tools/lanewait.py`).
        code, output = run_command(command, root, timeout=timeout, out=out)
    finally:
        # The whole diff, not the paths: an edit to the mutated file itself
        # under the run would vanish in the restore.
        changed = git(root, 'diff') != applied
        touched = sorted(set(dirty(root)) - set(paths))
        restore(root, paths)
        after = dirty(root)
    if changed or after:
        raise Refused('the tree changed under the run, so there is no verdict: '
                      + ', '.join(touched + after or paths))
    if code and any(mark in output for mark in COMPILE_FAILED):
        raise NoVerdict(f'the command did not compile ({command[0]} exited {code}); a mutant that '
                        'does not type-check scores nothing (Loop 3300)')
    verdict = f'held — {command[0]} exited {code}' if code else f'failed nothing — {command[0]} exited 0'
    print(f'mutation: {verdict}', file=out)
    return code


def read_batch(path, sep):
    """The breaks of a `--batch` file: one a line, `FILE<sep>OLD<sep>NEW[<sep>NTH]`,
    blank and `#` lines dropped (Loop 2965: a shell loop over `old|new`
    pairs split a Rust `||` in two and reported four breaks as passed; the
    separator is a tab by default, which no formatted source holds)."""
    out = []
    for n, line in enumerate(Path(path).read_text().splitlines(), 1):
        if not line.strip() or line.lstrip().startswith('#'):
            continue
        parts = line.split(sep)
        if len(parts) not in (3, 4):
            raise Refused(f'{path}:{n}: {len(parts)} field(s) split on {sep!r}; a break is FILE, OLD, NEW and an optional NTH')
        nth = int(parts[3]) if len(parts) == 4 and parts[3].strip() else None
        # A break whose OLD spans two lines cannot sit on one line of the
        # file, so `\\n` in OLD and NEW is a newline (Loop 3048: a two-line
        # break was refused line by line, and 3058 dropped one for it).
        out.append((parts[0], parts[1].replace('\\n', '\n'), parts[2].replace('\\n', '\n'), nth))
    if not out:
        raise Refused(f'{path}: no break on any line')
    return out


def batch(root, path, sep, command, out=sys.stdout, timeout=None):
    """Every break of the file in turn, each on the restored tree, with
    one verdict a line and a count at the end; 0 only when every break
    held (Loop 2965) — a hung mutant counts as held (Loop 3276), one that
    did not compile as no verdict (Loop 3300). `timeout` is seconds a
    mutant; None takes `timeout_for` the un-mutated run."""
    breaks = read_batch(path, sep)
    # The un-mutated command once, first (Loop 3037): a port that does not
    # compile exits 101 as a red walk does, and fifteen "held" breaks of
    # one batch were a type error. A tree the command does not pass has
    # no verdict to give.
    before = dirty(root)
    if before:
        raise Refused('the tree is dirty; commit first: ' + ', '.join(before))
    # The batch's files are touched first (Loop 3927): a mutant's edit
    # rebuilds its crate, and a baseline that ran warm in 2.0 s gave the
    # mutant a minute to hold a compile too. Touched, the un-mutated run
    # pays the rebuild every mutant pays, and `timeout_for` reads it.
    touched = sorted({file for file, _, _, _ in breaks})
    for file in touched:
        os.utime(os.path.join(root, file), None)
    print(f'batch: the un-mutated tree first, its {len(touched)} file(s) touched first (Loop 3927); '
          f'running: {" ".join(command)}', file=out, flush=True)
    began = clock()
    ran = run_command(command, root, timeout=timeout, out=out)
    code = ran[0]
    # The run's length, not the queue's: a baseline that waited behind a
    # gate would hand every mutant five times that wait.
    took = clock() - began - ran.waited
    if code:
        raise Refused(f'the command exits {code} on the un-mutated tree, so no break can be held by it; '
                      'make it pass first (Loop 3037)')
    if timeout is None:
        timeout = timeout_for(took)
    print(f'batch: the un-mutated run took {took:.1f} s'
          + (f' past {ran.waited:.1f} s waiting for admission' if ran.waited >= 0.05 else '')
          + f'; a mutant is killed after {timeout:g} s (Loop 3276)', file=out, flush=True)
    held = failed = refused = hung = survived = noverdict = 0
    for k, (file, old, new, nth) in enumerate(breaks, 1):
        try:
            code = run(root, lambda r: apply_edit(r, file, old, new, nth), command, out, timeout=timeout)
            verdict = 'held' if code else 'failed nothing'
            held += bool(code)
            failed += not code
        except Hung as e:
            verdict = f'hung — {e}; counted as held'
            held += 1
            hung += 1
            survived += bool(e.survivors)
        except NoVerdict as e:
            verdict = f'no verdict — {e}'
            noverdict += 1
        except Refused as e:
            verdict = f'refused — {e}'
            refused += 1
        print(f'batch {k}/{len(breaks)} {file} {old!r}: {verdict}', file=out, flush=True)
    hung_note = f' ({hung} hung' + (f', {survived} with survivors' if survived else '') + ')'
    print(f'batch: {len(breaks)} break(s) — {held} held' + (hung_note if hung else '')
          + f', {failed} failed nothing, {refused} refused' + (f', {noverdict} no verdict' if noverdict else ''),
          file=out)
    return 0 if held == len(breaks) else 1


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--root', default='.', help='the repository (default: the current directory)')
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument('--edit', nargs=3, metavar=('FILE', 'OLD', 'NEW'),
                   help='replace OLD (exactly once, or the --nth occurrence) with NEW in FILE')
    g.add_argument('--patch', help='a unified diff for `git apply`')
    g.add_argument('--batch', metavar='FILE',
                   help='one break a line, FILE<sep>OLD<sep>NEW[<sep>NTH], each run on the restored tree; '
                        'exit 0 only when every break held (Loop 2965)')
    ap.add_argument('--sep', default='\t', help="--batch: the field separator (default: a tab)")
    ap.add_argument('--nth', type=int, metavar='N', help='with --edit: which occurrence of OLD, from one (Loop 2784)')
    ap.add_argument('--timeout', type=float, metavar='SECONDS',
                    help='kill a mutant after this long and count it caught (Loop 3276); '
                         "a batch's default is five times the un-mutated run, at least 60 s")
    ap.add_argument('command', nargs='+', help='the test command, after `--`')
    a = ap.parse_args(argv)
    if len(a.command) == 1 and ' ' in a.command[0].strip():
        # `-- $T` under zsh hands the whole command as one word (parked
        # 1543): run as a program name it is a traceback, not a verdict.
        print(f'mutate.py refuses: the command arrived as one string ({a.command[0]!r}); '
              'pass it as words after `--`, or `${=T}` under zsh', file=sys.stderr)
        return 2
    root = str(Path(a.root).resolve())

    # A signal under the run (`TaskStop`, SIGTERM, SIGHUP, ^C) becomes an
    # exception, so `run`'s restore runs before the exit (Loop 3300: a
    # stopped `mutate.py` left the mutation in the tree).
    def interrupted(signum, _frame):
        raise KeyboardInterrupt(signal.Signals(signum).name)
    for sig in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(sig, interrupted)
    try:
        return _main(a, root)
    except KeyboardInterrupt as e:
        print(f'mutate.py: {e}; the mutation is restored and there is no verdict', file=sys.stderr)
        return 130


def _main(a, root):
    if a.batch:
        try:
            return batch(root, a.batch, a.sep, a.command, timeout=a.timeout)
        except Refused as e:
            print(f'mutate.py refuses: {e}', file=sys.stderr)
            return 2
    if a.edit:
        path, old, new = a.edit
        mutate = lambda r: apply_edit(r, path, old, new, a.nth)  # noqa: E731
    else:
        mutate = lambda r: apply_patch(r, a.patch)  # noqa: E731
    try:
        return run(root, mutate, a.command, timeout=a.timeout)
    except Hung as e:
        print(f'mutation: hung — {e}', file=sys.stderr)
        return 124
    except NoVerdict as e:
        print(f'mutation: no verdict — {e}', file=sys.stderr)
        return 2
    except Refused as e:
        print(f'mutate.py refuses: {e}', file=sys.stderr)
        return 2


if __name__ == '__main__':
    sys.exit(main())
