#!/usr/bin/env python3
"""Cooperative, host-wide admission and sampled memory enforcement (POSIX).

Locks are never unlinked: kernel ownership, inherited by the workload, survives
an abruptly killed supervisor. All cooperating worktrees use the same directory.
The fixed v2 policy is thirty-two CPU slots and 96 GiB reserved RSS on the 128 GiB,
16-core box: three heavy phases coexist, as the memcap regime before it allowed, and
the budget bites only on a fourth (DECISIONS 75). This is not an OS limit on unrelated
applications; sampling can overshoot between observations. `RON_NO_ADMISSION=1`, or
the marker file `~/Library/Caches/attrition/admission-off`, skips admission everywhere
at once while keeping the RSS ceilings and the timeout: the trial's kill switch.
`--drain` (`Lease.try_drain`) keeps each slot as it frees until the lease holds
them all, one drainer at a time: the booking gate's quiet clock, which holds the
whole budget so no other admitted test process runs beside it.
"""
import argparse
import contextlib
import fcntl
import json
import math
import os
from pathlib import Path
import resource
import signal
import subprocess
import sys
import time

# Twenty slots on sixteen cores (Ramon, the fortieth steer, 2026-10-17,
# DECISIONS 78): at 32 the fortieth tranche's five lanes were all admitted
# at once and every lane gate ran at half speed (18–32 minutes against
# 9.5) while the door waited 246 s over nineteen gates; at 20 a booking
# gate (8) runs beside three lane gates (4 each) and the fourth queues —
# above the core count because a build and a test suite idle a core on
# I/O, below two cores a slot because that is what dilated.
CPU = 20
MEMORY_MIB = 98304
QUANTUM_MIB = 256
# **A seat may be lent** (item 5779). The library's pool is eight seats by right
# and up to four more while the host leaves them idle. A lent seat is a lock of its
# own (`lent-N.lock`), never one of the twenty, so a job that asks is admitted as
# if it were not there. It is given only where nobody waits, no drain is under way,
# the seats held and lent stay at the host's twelve fast cores (seats 13 to 16 give it 8 %
# more work and slow every process there by 23 %: 5779a), and `LEND_FREE_MIB`
# stays free after its memory, which is reserved as any other's is: the largest
# lease a gate or `check.sh` asks for never waits on a lent one. A lent seat is not
# taken back: its process ends by itself, and is not followed by another.
LEND_TO = 12
LEND_FREE_MIB = 32768
# `supervise`'s exit when a job that asked for a lent seat alone was given none: it
# never waits, and nothing was run.
LENT_NONE = 75
# A changed budget is a new directory: a worktree on the old code keeps its own
# policy and never shares leases with this one (the second gate of the fortieth
# pass refused `resources-v2`'s 32 by design).
DEFAULT = Path.home() / 'Library/Caches/attrition/resources-v3'
# **A drain yields once it has waited this long** (item 5368). The thirteen
# drained clocks the kept booking gates hold before `gate-book-5358-5364`
# waited 26.6 to 145.8 s (median 91.8 s): the leases in flight there were the
# gates' own, a test or a build each. That gate's waited 1,274.9 s on one
# lease, a worker's debug `check.sh test -p client --bins` admitted nine
# minutes before the drain began and killed by its own 1,800 s timeout. While
# a drain waits it holds `whole-drain.lock`, which refuses every newcomer,
# so every lane on the host waited the same twenty-one minutes (item 5359's
# `game_end::` 1,298 s, item 5367's guard step 1,349 s). Past the patience,
# a drain names the leases still holding slots, lets go of everything, waits
# holding nothing until those leases end, and drains again; it yields at most
# `DRAIN_YIELDS` times, then drains as before, so it always completes. What
# the drained lease measures under is unchanged: the whole host, alone.
# **The patience is 300 s, above every lane gate's own lease** (item 5374).
# At 180 a drain yielded on the gates' own guard steps and release builds
# (the tranche's longest, 284 s), where holding would have ended within
# 104 s, and its second drain then waited on the lanes admitted meanwhile:
# replayed over the tranche's kept leases (`tools/drain_replay.py`, 08:43 to
# 11:43 on 2026-12-18, a drain begun every 10 s), the lanes' longest freeze
# was 373 s at 180 against 275 held, and the booking gate's 520 against 275.
# At 300 no gate lease yields (all but five of 9,572 kept are shorter: four
# lane clocks of 628 to 640 s, the 600 s wait item 5348 cut, and one build),
# and beside the worker's 1,800 s lease the lanes' freeze is 300 s at most.
DRAIN_PATIENCE = 300
DRAIN_YIELDS = 2
OFF_MARKER = Path.home() / 'Library/Caches/attrition/admission-off'
# **Every lease leaves a line once it ends** (item 5374). A drain waits on the
# longest lease in flight, and the gates keep only their own: the lease
# `gate-book-5358-5364`'s drain waited 1,274.9 s on, a worker's `check.sh`,
# was found through a transcript (item 5368), and the worker leases of the
# tranche after it had no lengths on record at all. `tools/drain_replay.py`
# reads this ledger to replay a drain against every lease the host ran.
LEDGER = 'ledger.jsonl'
LEDGER_ROTATE_BYTES = 32 << 20
# **A run inside a reservation is told its CPU slots** (the pass of
# 2026-12-21, T2): `supervise` sets this in its child's environment and
# `fanout` sets it for a pool's children, one worker's share. A fan-out that
# finds it reserves nothing again and is no wider than it says.
INSIDE = 'RON_BUDGET_CPU'
# A fan-out's memory reservation, per worker. Unmeasured: a `step4.py` run
# (unicorn on a packet, then one clang) was never sampled under the budget,
# so this is the admission's share of the 96 GiB, not a measured peak; the
# fan-out's CPU slots are what bind (lane 5468's load 346 was CPU).
FANOUT_MIB_EACH = 512


def admission_off():
    """The kill switch: one marker file for every worktree, or the env for one process."""
    return os.environ.get('RON_NO_ADMISSION') == '1' or OFF_MARKER.exists()


def ensure_nofile(needed=4096):
    """Raise the soft open-file limit when a lease needs more descriptors than
    macOS's non-interactive default (256); a whole-host `--drain` lease holds
    404 slot locks simultaneously."""
    try:
        soft, hard = resource.getrlimit(resource.RLIMIT_NOFILE)
    except (OSError, ValueError):
        return
    if soft >= needed:
        return
    target = needed if hard == resource.RLIM_INFINITY else min(hard, needed)
    if target > soft:
        try:
            resource.setrlimit(resource.RLIMIT_NOFILE, (target, hard))
        except (OSError, ValueError):
            pass


def check_policy(directory):
    policy = dict(schema=1, cpu_slots=CPU, memory_mib=MEMORY_MIB, quantum_mib=QUANTUM_MIB)
    path = directory / 'policy.json'
    with (directory / 'admission.lock').open('a') as mutex:
        fcntl.flock(mutex, fcntl.LOCK_EX)
        if path.exists():
            with path.open() as stream:
                actual = json.loads(stream.read(4096))
            if actual != policy:
                raise ValueError(f'incompatible shared resource policy: {path}')
        else:
            temporary = directory / f'.policy-{os.getpid()}-{time.monotonic_ns()}'
            with temporary.open('x') as stream:
                json.dump(policy, stream)
                stream.flush()
            try:
                os.link(temporary, path)
            finally:
                temporary.unlink()


class Lease:
    """`cpu` seats by right and `memory_mib`, all or none; and up to `lend` lent
    seats, as many as the host leaves idle at that moment (`lent` says how many).
    A lease of no seat by right is refused where none is lent."""

    def __init__(self, directory, cpu, memory_mib, lend=0):
        if not 0 <= cpu <= CPU or not 0 <= lend <= CPU or not cpu + lend or not 1 <= memory_mib <= MEMORY_MIB:
            raise ValueError('reservation exceeds fixed host budget')
        self.directory = Path(directory)
        self.directory.mkdir(parents=True, exist_ok=True, mode=0o700)
        check_policy(self.directory)
        self.cpu = cpu
        self.lend, self.lent = lend, 0
        self.memory = math.ceil(memory_mib / QUANTUM_MIB)
        ensure_nofile(max(4096, self.cpu + self.memory + 64))
        self.fds = []
        self.identity = f'{os.getpid()}-{time.monotonic_ns()}'
        # A draining lease's slots by index, and its hold on `drain.lock`.
        self.drained = {'cpu': {}, 'memory': {}}
        self.drain_fd = None
        self.whole_drain = None
        # What the lease runs and where, for a drain that names what it waits
        # on (item 5368); `supervise` sets them, a bare `Lease` leaves them.
        self.command = None
        self.cwd = None
        # The pool it runs for, and the seats that pool holds by its own count,
        # this lease's by right among them (`_room`).
        self.pool, self.pool_seats = None, 0

    def describe(self, child=None):
        with (self.directory / 'admission.lock').open('a') as mutex:
            fcntl.flock(mutex, fcntl.LOCK_EX)
            self._describe(child)

    def _describe(self, child=None):
        record = dict(lease=self.identity, supervisor_pid=os.getpid(), child_pid=child,
                      cpu=self.cpu, memory_mib=self.memory * QUANTUM_MIB, since=round(time.time(), 1))
        if self.lent:
            record['lent'] = self.lent
        if self.pool:
            record['pool'] = self.pool
        if self.command is not None:
            # `_status` reads 4,096 bytes of a slot: the record stays short.
            record.update(command=' '.join(self.command)[:300], cwd=(self.cwd or '')[-200:])
        data = json.dumps(record).encode()
        cpu_fds = list(self.drained['cpu'].values()) if self.drain_fd is not None else (
            self.fds[:self.cpu] + self.fds[self.cpu + self.memory:])
        for fd in cpu_fds:
            os.ftruncate(fd, 0)
            if os.pwrite(fd, data, 0) != len(data):
                raise OSError('incomplete lease metadata write')

    def try_acquire(self):
        if self.fds:
            raise RuntimeError('lease already acquired')
        with (self.directory / 'admission.lock').open('a') as mutex:
            fcntl.flock(mutex, fcntl.LOCK_EX)
            # A booking clock can be between drain polls just as an old job
            # releases its slots. Leave those slots for that clock.
            with (self.directory / 'whole-drain.lock').open('a') as priority:
                try:
                    fcntl.flock(priority, fcntl.LOCK_SH | fcntl.LOCK_NB)
                except BlockingIOError:
                    return False
            for kind, needed, total in [('cpu', self.cpu, CPU),
                                        ('memory', self.memory, MEMORY_MIB // QUANTUM_MIB)]:
                taken = _take(self.directory, kind, needed, total)
                self.fds += taken
                if len(taken) != needed:
                    self._close()
                    return False
            if self.lend:
                # Its own locks say whose they are before the seats are counted.
                self._describe()
                self.lent = min(self.lend, _room(
                    self.directory, pools=[(self.pool, self.pool_seats)] if self.pool else ()))
                self.fds += _take(self.directory, 'lent', self.lent, LEND_TO)
                if not self.cpu and not self.lent:
                    self._close()
                    return False
            self._describe()
        return True

    def try_drain(self):
        """The whole-host lease's admission (the pass of 2026-11-15: the
        booking gate measures the client's clock alone). `try_acquire` is
        all-or-nothing, so a lease of every slot would wait for an instant
        when no lane held one, and lanes' tests overlap. A draining lease
        takes every free slot it still lacks and keeps it, so no newcomer is
        admitted while it waits and the leases already running end into it.
        One drains at a time (`drain.lock`, held to `close`): two would each
        hold part and wait on the other. True once it holds all."""
        if self.drain_fd is None:
            fd = os.open(self.directory / 'drain.lock', os.O_RDWR | os.O_CREAT, 0o600)
            try:
                fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError:
                os.close(fd)
                return False
            self.drain_fd = fd
        with (self.directory / 'admission.lock').open('a') as mutex:
            fcntl.flock(mutex, fcntl.LOCK_EX)
            if self.cpu == CPU and self.memory == MEMORY_MIB // QUANTUM_MIB and self.whole_drain is None:
                self.whole_drain = (self.directory / 'whole-drain.lock').open('a')
                fcntl.flock(self.whole_drain, fcntl.LOCK_EX)
            for kind, needed, total in [('cpu', self.cpu, CPU),
                                        ('memory', self.memory, MEMORY_MIB // QUANTUM_MIB)]:
                held = self.drained[kind]
                for i in range(total):
                    if len(held) == needed:
                        break
                    if i in held:
                        continue
                    fd = os.open(self.directory / f'{kind}-{i}.lock', os.O_RDWR | os.O_CREAT, 0o600)
                    try:
                        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                    except BlockingIOError:
                        os.close(fd)
                        continue
                    held[i] = fd
            self.fds = list(self.drained['cpu'].values()) + list(self.drained['memory'].values())
            self._describe()
            return len(self.drained['cpu']) == self.cpu and len(self.drained['memory']) == self.memory

    def holders(self, directory=None):
        """The other leases holding a CPU slot now, by identity, each with
        the record its slot carries (`status`, `lent`). Every lease holds a CPU
        slot or a lent one, so a lease holding memory is among them. A slot whose
        record cannot be read yet (the window before `_describe`) is left out:
        it is a lease admitted a moment ago, not one the drain has waited on."""
        found = {}
        for row in status(directory or self.directory) + lent(directory or self.directory):
            owner = row['owner']
            if isinstance(owner, dict) and owner.get('lease') and owner['lease'] != self.identity:
                found.setdefault(owner['lease'], owner)
        return found

    def close(self):
        """Every slot let go in one step under `admission.lock`, as they were
        taken: a reader of the free slots (`status`, `fanout`'s one read a
        poll) sees all of the lease or none of it (item 5489). A lease that
        holds nothing takes no lock, and one whose directory is gone still
        closes. `_close` is for a caller that holds the lock already."""
        if not self.fds and self.drain_fd is None and self.whole_drain is None:
            return
        try:
            mutex = (self.directory / 'admission.lock').open('a')
        except OSError:
            self._close()
            return
        with mutex:
            try:
                fcntl.flock(mutex, fcntl.LOCK_EX)
            finally:
                self._close()

    def _close(self):
        # Do not LOCK_UN: an inheriting child may still be using the reservation.
        for fd in self.fds:
            os.close(fd)
        self.fds = []
        self.lent = 0
        self.drained = {'cpu': {}, 'memory': {}}
        if self.whole_drain is not None:
            self.whole_drain.close()
            self.whole_drain = None
        if self.drain_fd is not None:
            os.close(self.drain_fd)
            self.drain_fd = None


def status(directory=DEFAULT):
    """Report only kernel-held slots; stale file contents never imply ownership."""
    try:
        mutex = (Path(directory) / 'admission.lock').open('r')
    except FileNotFoundError:
        return []
    with mutex:
        fcntl.flock(mutex, fcntl.LOCK_SH)
        return _status(directory)


def lent(directory=DEFAULT):
    """The lent seats held now, as `status` reports the others."""
    try:
        mutex = (Path(directory) / 'admission.lock').open('r')
    except FileNotFoundError:
        return []
    with mutex:
        fcntl.flock(mutex, fcntl.LOCK_SH)
        return _status(directory, 'lent', LEND_TO)


def _take(directory, kind, needed, total):
    """Up to `needed` free locks of a kind, held. The caller holds `admission.lock`."""
    fds = []
    for index in range(total):
        if len(fds) == needed:
            break
        fd = os.open(Path(directory) / f'{kind}-{index}.lock', os.O_RDWR | os.O_CREAT, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            os.close(fd)
            continue
        fds.append(fd)
    return fds


def _quiet(path):
    """Whether nobody holds this lock: a waiter (`waiting.lock`), a drain."""
    with path.open('a') as probe:
        try:
            fcntl.flock(probe, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return False
    return True


def owners(directory=DEFAULT):
    """What each seat held on the host now, by right or lent, says of its lease (`Lease._describe`;
    None where it says nothing yet), off one look at the locks."""
    try:
        mutex = (Path(directory) / 'admission.lock').open('r')
    except FileNotFoundError:
        return []
    with mutex:
        fcntl.flock(mutex, fcntl.LOCK_SH)
        return [row['owner'] for row in _status(directory) + _status(directory, 'lent', LEND_TO)]


def _room(directory, memory_mib=0, pools=()):
    """How many seats may be lent now, to a lease that has its memory already or to
    one of `memory_mib` more. `pools` is `(tag, seats)` of the asking pool and of the
    lane beside it, each counted as the larger of what it says and the locks its tag
    holds: a lease started and not yet admitted is in no lock, and a killed supervisor's
    child holds one its pool has taken off its count. The caller holds `admission.lock`."""
    directory = Path(directory)
    if not all(_quiet(directory / name) for name in ('waiting.lock', 'drain.lock')):
        return 0
    held = _status(directory) + _status(directory, 'lent', LEND_TO)
    of = [(row['owner'] or {}).get('pool') for row in held]
    seats = LEND_TO - sum(max(own, of.count(tag)) for tag, own in pools) - sum(tag not in dict(pools) for tag in of)
    if seats <= 0:
        return 0
    free = (MEMORY_MIB // QUANTUM_MIB - len(_status(directory, 'memory', MEMORY_MIB // QUANTUM_MIB))) * QUANTUM_MIB
    return seats if free - memory_mib >= LEND_FREE_MIB else 0


def room(directory=DEFAULT, memory_mib=0, pools=()):
    """The seats the host would lend a lease of `memory_mib` now: a peek, which the
    lease itself settles. None where admission is off, since nobody can be asked."""
    if admission_off():
        return 0
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True, mode=0o700)
    ensure_nofile()
    with (directory / 'admission.lock').open('a') as mutex:
        fcntl.flock(mutex, fcntl.LOCK_EX)
        return _room(directory, memory_mib, pools)


@contextlib.contextmanager
def waits(directory):
    """Held while a job waits for admission, so that no seat is lent meanwhile."""
    Path(directory).mkdir(parents=True, exist_ok=True, mode=0o700)
    with (Path(directory) / 'waiting.lock').open('a') as waiting:
        fcntl.flock(waiting, fcntl.LOCK_SH)
        yield


def _status(directory, kind='cpu', total=CPU):
    held = []
    for index in range(total):
        try:
            fd = os.open(Path(directory) / f'{kind}-{index}.lock', os.O_RDONLY)
        except FileNotFoundError:
            continue
        try:
            try:
                # Shared: a holder's exclusive lock refuses it, a concurrent
                # status probe does not — an exclusive probe read as a holder.
                fcntl.flock(fd, fcntl.LOCK_SH | fcntl.LOCK_NB)
            except BlockingIOError:
                try:
                    owner = json.loads(os.pread(fd, 4096, 0))
                except (ValueError, UnicodeError):
                    owner = None
                held.append(dict(slot=index, owner=owner))
        finally:
            os.close(fd)
    return held


def rss_for_roots(table, roots):
    """Count each process once, including orphaned members of owned groups."""
    selected = set(roots) | {pid for pid, (_, group, _) in table.items() if group in roots}
    children = {}
    for pid, (parent, _, _) in table.items():
        children.setdefault(parent, []).append(pid)
    pending = list(selected)
    while pending:
        for child in children.get(pending.pop(), []):
            if child not in selected:
                selected.add(child)
                pending.append(child)
    return sum(table[p][2] for p in selected if p in table)


def sample_rss(root, directory):
    rows = subprocess.check_output(['ps', '-axo', 'pid=,ppid=,pgid=,rss='], text=True)
    table = {}
    for line in rows.splitlines():
        pid, parent, group, rss = map(int, line.split())
        table[pid] = (parent, group, rss)
    if os.getpid() not in table:
        raise RuntimeError('RSS sampler cannot see its own process')
    roots = {root}
    for slot in status(directory) + lent(directory):
        owner = slot['owner']
        # A lease is locked before its owner record lands (Loop 2788, the
        # thirty-eighth pass): a sampler that meets that window, or an
        # orphaned lease, skips the slot for this sample and reads it on
        # the next — one unknown slot is not a reason to end a run at 125.
        if (not isinstance(owner, dict) or type(owner.get('supervisor_pid')) is not int
                or owner['supervisor_pid'] <= 0
                or (owner.get('child_pid') is not None
                    and (type(owner['child_pid']) is not int or owner['child_pid'] <= 0))):
            continue
        if owner.get('child_pid'):
            roots.add(owner['child_pid'])
    return rss_for_roots(table, {root}), rss_for_roots(table, roots)


PGREP = '/usr/bin/pgrep'


def stop_group(child):
    """Kill what is left of the child's own process group, and reap the child.

    macOS may deny killpg even for a session created by this process. Select
    only our child's new process group, then signal its individual members,
    as the established memcap does. Never signal by executable name.

    **When the group cannot be enumerated** (the host outage of 2026-12-21:
    `pgrep` answered "sysmond service not found" to every caller once the
    kernel's creation counter neared 2^31), this says so on one line and
    never raises. It raised before, and `main` turned that into 125 over a
    child that had already exited by itself: item 5480's lane gate
    (`gate-20261221T110301-53152`) had its client binary's 101 and its
    doctests' 0 both read as 125, so the release step's exit was not the
    tests' and the gate printed no `Lane verdict:`. A failed enumeration is
    the instrument failing, not the workload, so:

    * a child that **had exited** keeps its own exit: the line says so;
    * a child **still alive** — the supervisor is ending it for a reason it
      has already printed (a timeout, a memory ceiling, a cancel), and that
      exit is the run's — is killed by its pid, which needs no enumeration.

    Either way `killpg` is tried once as the fallback for descendants (it
    may be denied, as the comment above says, and then the line says that
    they may outlive the run): a raise could not reach them either, and it
    would hide the reason the run ended behind a 125.
    """
    exited = child.poll() is not None
    try:
        found = subprocess.run([PGREP, '-g', str(child.pid)], capture_output=True, text=True)
        why = None if found.returncode in (0, 1) else (
            f'pgrep exit {found.returncode}: {(found.stderr or "").strip() or "no message"}')
    except (OSError, subprocess.SubprocessError) as error:
        found, why = None, f'pgrep did not run: {error}'
    if why is None:
        for pid in (int(pid) for pid in found.stdout.split()):
            try:
                os.kill(pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            except PermissionError:
                print(f'resource budget: process {pid} of group {child.pid} could not be signalled '
                      '(EPERM); it may outlive this run', file=sys.stderr)
        child.wait()
        return
    if not exited:
        child.kill()
    try:
        os.killpg(child.pid, signal.SIGKILL)
        fallback = 'killpg sent to the group'
    except ProcessLookupError:
        fallback = 'the group has no members left'
    except PermissionError:
        fallback = 'killpg denied, so a descendant may outlive this run'
    child.wait()
    print(f'resource budget: cannot enumerate process group {child.pid} ({why}); '
          + (f'the child had exited by itself and its own exit stands ({child.returncode})' if exited
             else 'the child was still running and was killed by its pid; the supervisor\'s exit stands')
          + f'; {fallback}', file=sys.stderr)


def append_ledger(directory, record):
    """One line a lease, appended under `admission.lock` once it ends; past
    `LEDGER_ROTATE_BYTES` the file moves to `ledger.1.jsonl` and starts again.
    A ledger that cannot be written never changes a run's exit."""
    path = Path(directory) / LEDGER
    data = (json.dumps(record) + '\n').encode()
    try:
        with (Path(directory) / 'admission.lock').open('a') as mutex:
            fcntl.flock(mutex, fcntl.LOCK_EX)
            try:
                if path.stat().st_size > LEDGER_ROTATE_BYTES:
                    os.replace(path, path.with_suffix('.1.jsonl'))
            except FileNotFoundError:
                pass
            fd = os.open(path, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o600)
            try:
                os.write(fd, data)
            finally:
                os.close(fd)
    except OSError:
        pass


def describe_holder(owner, now=None):
    """One lease a drain waits on, as its log line names it."""
    now = time.time() if now is None else now
    since = owner.get('since')
    age = f', {now - since:.0f} s in' if isinstance(since, (int, float)) else ''
    where = f' in {owner["cwd"]}' if owner.get('cwd') else ''
    what = owner.get('command') or 'a lease with no command on record'
    lent = f' and {owner["lent"]} lent' if owner.get('lent') else ''
    return (f'supervisor {owner.get("supervisor_pid")} ({owner.get("cpu")} CPU{lent}, '
            f'{owner.get("memory_mib")} MiB{age}): {what}{where}')


def yield_drain(lease, directory, cancelled, patience, count, poll=1.0):
    """A drain past its patience (`DRAIN_PATIENCE`, item 5368): name the
    leases still holding slots, let go of every slot and both drain locks,
    and wait, holding nothing, until none of those leases holds a slot; the
    caller then drains again. Leases admitted meanwhile are not waited on
    here: the next drain takes them as they end, as every drain does. False
    if cancelled while waiting."""
    waited_on = lease.holders(directory)
    lease.close()
    print(f'resource budget: supervisor {os.getpid()} drained for {patience} s and still lacks '
          f'{len(waited_on)} lease(s); yielding every slot until they end (yield {count}, item 5368)',
          file=sys.stderr)
    for owner in waited_on.values():
        print(f'resource budget:   waiting on {describe_holder(owner)}', file=sys.stderr)
    began = time.monotonic()
    while set(lease.holders(directory)) & set(waited_on):
        if cancelled():
            return False
        time.sleep(poll)
    print(f'resource budget: supervisor {os.getpid()} the lease(s) it yielded to ended after '
          f'{time.monotonic() - began:.1f} s; draining again', file=sys.stderr)
    return True


def supervise(command, *, directory=DEFAULT, cpu=1, memory_mib=MEMORY_MIB, limit_mib=None, timeout=1800,
              drain=False, drain_patience=DRAIN_PATIENCE, drain_yields=DRAIN_YIELDS, lend=0, pool=None,
              pool_seats=0):
    """Run `command` under a lease. With `lend`, up to that many lent seats beside the
    `cpu` by right, settled once at admission, and the child told the width it got
    (`RON_TEST_CPU`); with no seat by right it is lent one now or exits `LENT_NONE`."""
    if not math.isfinite(timeout) or timeout <= 0:
        raise ValueError('execution timeout must be positive and finite')
    limit_mib = memory_mib if limit_mib is None else limit_mib
    if not memory_mib <= limit_mib <= MEMORY_MIB:
        raise ValueError('RSS limit must cover the reservation and fit the host budget')
    lease = Lease(directory, cpu, memory_mib, lend)
    given = 0
    asking = contextlib.ExitStack()
    child = None
    cancelled = False
    peak = combined_peak = 0
    requested = time.monotonic()
    admitted = None
    admitted_wall = None
    off = False
    def cancel(_sig, _frame):
        nonlocal cancelled
        cancelled = True
    previous = {s: signal.signal(s, cancel) for s in (signal.SIGINT, signal.SIGTERM)}
    try:
        probe = subprocess.check_output(['ps', '-o', 'rss=', '-p', str(os.getpid())], text=True)
        if int(probe.strip()) <= 0:
            raise RuntimeError('RSS sampler unavailable')
        off = admission_off()
        if off:
            print('resource budget: admission off (RON_NO_ADMISSION or the admission-off marker); '
                  'RSS ceilings and the timeout still apply', file=sys.stderr)
        try:
            cwd = os.getcwd()
        except OSError:
            # A working directory deleted under the caller (item 5374, the
            # reader of item 5368): the record names none and the run goes on,
            # as it did before a lease named its directory.
            cwd = None
        lease.command, lease.cwd, lease.pool, lease.pool_seats = list(command), cwd, pool, pool_seats
        got = off or (not cpu and lease.try_acquire())
        if not cpu and (off or not got):
            return LENT_NONE
        waiting = False
        draining_since = time.monotonic()
        yields = 0
        while not (got or (lease.try_drain() if drain else lease.try_acquire())):
            if not waiting:
                print(f'resource budget: supervisor {os.getpid()} waiting for shared admission'
                      + (' (draining: each slot it takes it keeps)' if drain else ''), file=sys.stderr)
                waiting = True
                asking.enter_context(waits(directory))
            if cancelled:
                return 130
            if drain and yields < drain_yields and time.monotonic() - draining_since > drain_patience:
                yields += 1
                if not yield_drain(lease, directory, lambda: cancelled, drain_patience, yields):
                    return 130
                draining_since = time.monotonic()
                continue
            time.sleep(0.2)
        asking.close()
        if cancelled:
            return 130
        given = lease.lent
        admitted = time.monotonic()
        admitted_wall = time.time()
        if waiting:
            # `tools/mutate.py` stops its timeout's clock between the two
            # lines (item 5298): a queue is not a hang.
            print(f'resource budget: supervisor {os.getpid()} admitted after {admitted - requested:.1f} s',
                  file=sys.stderr)
        env = dict(os.environ, RON_TEST_MEMCAP_GIB=str(math.ceil(limit_mib / 1024)), **{INSIDE: str(cpu + given)})
        if lend:
            env['RON_TEST_CPU'] = str(cpu + given)
        child = subprocess.Popen(['/usr/bin/nice', '-n', '10', *command],
                                 start_new_session=True, pass_fds=lease.fds, env=env)
        lease.describe(child.pid)
        start = time.monotonic()
        try:
            child.wait(timeout=0.02)
        except subprocess.TimeoutExpired:
            pass
        while child.poll() is None:
            if cancelled:
                return 130
            rss, combined = sample_rss(child.pid, directory)
            peak = max(peak, rss)
            combined_peak = max(combined_peak, combined)
            if rss > limit_mib * 1024 or combined > MEMORY_MIB * 1024:
                print(f'resource budget: RSS {rss // 1024} MiB / limit {limit_mib} MiB; '
                      f'combined {combined // 1024} MiB / host limit {MEMORY_MIB} MiB — stopping owned workload', file=sys.stderr)
                return 137
            if time.monotonic() - start > timeout:
                print(f'resource budget: execution timeout {timeout}s', file=sys.stderr)
                # Before the `finally` kills it: what was running, and whether
                # it was only waiting for this budget (lane 5574's pre-gate).
                import hang_report
                hang_report.report(child.pid, directory)
                return 124
            try:
                child.wait(timeout=min(2.0, max(0.01, timeout - (time.monotonic() - start))))
            except subprocess.TimeoutExpired:
                pass
        return child.returncode if child.returncode >= 0 else 128 - child.returncode
    finally:
        try:
            if child is not None:
                # Also remove descendants that outlived their direct parent.
                try:
                    stop_group(child)
                except (OSError, RuntimeError, subprocess.SubprocessError):
                    child.kill()
                    child.wait()
                    raise
        finally:
            asking.close()
            lease.close()
            for sig, handler in previous.items():
                signal.signal(sig, handler)
            finished = time.monotonic()
            timing = dict(wait_seconds=(admitted if admitted is not None else finished) - requested,
                          run_seconds=finished - admitted if admitted is not None else 0,
                          admitted=admitted is not None, cpu_slots=cpu, lent=given, reservation_mib=memory_mib,
                          admission='off' if off else ('drain' if drain else 'on'))
            print('resource budget timing: ' + json.dumps(timing), file=sys.stderr)
            if admitted is not None or cpu:  # a lent seat refused is no lease and no wait
                append_ledger(directory, dict(
                    lease=lease.identity, supervisor_pid=os.getpid(),
                    since=round(admitted_wall, 1) if admitted_wall is not None else None,
                    end=round(time.time(), 1), wait_seconds=round(timing['wait_seconds'], 1),
                    run_seconds=round(timing['run_seconds'], 1), admitted=timing['admitted'],
                    cpu=cpu, lent=given, memory_mib=memory_mib, admission=timing['admission'], timeout=timeout,
                    exit=child.returncode if child is not None else None,
                    command=' '.join(command)[:300], cwd=(lease.cwd or '')[-200:]))
            print(f'resource budget: sampled peak {peak // 1024} MiB; combined peak {combined_peak // 1024} MiB', file=sys.stderr)


def inside_slots(environ=None):
    """The CPU slots an enclosing reservation leaves this process (`INSIDE`),
    or None outside one."""
    value = (os.environ if environ is None else environ).get(INSIDE)
    try:
        slots = int(value)
    except (TypeError, ValueError):
        return None
    return slots if slots >= 1 else None


@contextlib.contextmanager
def _children_told(environ, share):
    """`INSIDE` set to `share` for the pool's lifetime, so every child a
    worker launches (`subprocess.run` inherits `os.environ`) reserves nothing
    again; then put back as it stood."""
    before = environ.get(INSIDE)
    environ[INSIDE] = str(share)
    try:
        yield
    finally:
        if before is None:
            environ.pop(INSIDE, None)
        else:
            environ[INSIDE] = before


@contextlib.contextmanager
def fanout(wanted, *, label=None, memory_mib_each=FANOUT_MIB_EACH, directory=None, poll=1.0,
           environ=None, log=None):
    """A parallel pool's width, from the host budget (the pass of 2026-12-21,
    T2): `with fanout(8) as width, ThreadPoolExecutor(width) as pool:`.

    Lane 5468's two `box_walk.py` seats ran a fixed eight `step4.py` each,
    every one compiling its lift sixteen-wide, outside the budget: load 346,
    and the booking gate's guard step killed at its 1,800 s. Here the pool
    reserves its CPU slots for its lifetime and is no wider than the
    reservation. A crowded budget narrows it to the slots free now; a full
    one (or a drain under way) waits, as `supervise` does. Each poll reads
    the free slots once and scans down from there: the scan's acquires are
    not one atomic step, and a full budget released mid-scan once admitted a
    waiting pool at the width the scan had reached (`[2] != [4]`, twice, in
    `gate-book-5473.log`); a holder arriving after the read still narrows it
    downward. Inside a
    reservation already (`INSIDE`, which `supervise` sets and this sets for the
    pool's children, one slot a worker) it reserves nothing and is no wider
    than what it was left. The kill switch (`admission_off`) gives `wanted`,
    the width the pool had before it joined. Admission alone: the RSS
    ceilings and the timeout are `supervise`'s, and a fan-out has neither."""
    environ = os.environ if environ is None else environ
    log = sys.stderr if log is None else log
    wanted = max(1, int(wanted))
    if admission_off():
        yield wanted
        return
    inside = inside_slots(environ)
    if inside is not None:
        width = min(wanted, inside)
        with _children_told(environ, max(1, inside // width)):
            yield width
        return
    directory = Path(DEFAULT if directory is None else directory)
    label = label or ' '.join(sys.argv)[:300]
    try:
        cwd = os.getcwd()
    except OSError:
        cwd = None
    requested = time.monotonic()
    waiting = False
    asking = contextlib.ExitStack()
    lease = None
    while lease is None:
        # The free slots, read once under the shared mutex `status` takes
        # (not nested inside an `admission.lock` of our own: flock is per
        # open file description, so a second open in this process would
        # deadlock). The scan starts there, and none at all on a full budget.
        free = CPU - len(status(directory))
        for width in range(min(wanted, free), 0, -1):
            candidate = Lease(directory, width, min(MEMORY_MIB, width * memory_mib_each))
            candidate.command, candidate.cwd = [f'fanout {wanted}: {label}'], cwd
            if candidate.try_acquire():
                lease = candidate
                break
        if lease is None:
            if not waiting:
                print(f'resource budget: fan-out {os.getpid()} waiting for shared admission ({label})',
                      file=log, flush=True)
                waiting = True
                asking.enter_context(waits(directory))
            time.sleep(poll)
    asking.close()
    admitted = time.monotonic()
    admitted_wall = time.time()
    if waiting:
        print(f'resource budget: fan-out {os.getpid()} admitted after {admitted - requested:.1f} s',
              file=log, flush=True)
    if lease.cpu < wanted:
        print(f'resource budget: fan-out {os.getpid()} narrowed to {lease.cpu} of {wanted} '
              f'(the budget had {lease.cpu} CPU slot(s) free; {label})', file=log, flush=True)
    try:
        with _children_told(environ, 1):
            yield lease.cpu
    finally:
        lease.close()
        append_ledger(directory, dict(
            lease=lease.identity, supervisor_pid=os.getpid(), since=round(admitted_wall, 1),
            end=round(time.time(), 1), wait_seconds=round(admitted - requested, 1),
            run_seconds=round(time.monotonic() - admitted, 1), admitted=True, cpu=lease.cpu,
            memory_mib=lease.memory * QUANTUM_MIB, admission='fanout', timeout=None, exit=None,
            command=f'fanout {wanted}: {label}'[:300], cwd=(cwd or '')[-200:]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--directory', type=Path, default=DEFAULT)
    parser.add_argument('--status', action='store_true', help='show kernel-held CPU slots and reported owners')
    parser.add_argument('--cpu', type=int, default=1)
    parser.add_argument('--lend', type=int, default=0, metavar='N',
                        help='up to N lent seats beside --cpu, as the host leaves them idle; with --cpu 0 one is '
                             f'lent now or the exit is {LENT_NONE}')
    parser.add_argument('--pool', metavar='TAG', help='the pool this runs for, which counts its own seats (`room`)')
    parser.add_argument('--pool-seats', type=int, default=0, metavar='N',
                        help='with --lend: the seats that pool holds, --cpu among them')
    parser.add_argument('--memory-mib', type=int, default=MEMORY_MIB)
    parser.add_argument('--limit-mib', type=int, help='hard sampled RSS ceiling; defaults to reservation')
    parser.add_argument('--timeout', type=float,
                        help='execution seconds; default 1800, or with --test-count-timeout the scaled count')
    parser.add_argument('--test-count-timeout', action='store_true',
                        help='scale the timeout to the timed tests a `cargo test` command selects (check.sh, item 3974)')
    parser.add_argument('--drain', action='store_true',
                        help='keep each slot as it frees until the lease holds them all (Lease.try_drain): the '
                             "booking gate's quiet clock, a lease of the whole host")
    parser.add_argument('--exit-line', metavar='NAME',
                        help='end with the line `NAME exit <code>` on stderr, the code this exits with (check.sh)')
    parser.add_argument('command', nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if args.status:
        print(json.dumps(status(args.directory) + [dict(slot, lent=True) for slot in lent(args.directory)], indent=2))
        return 0
    command = args.command[1:] if args.command[:1] == ['--'] else args.command
    if args.timeout is None:
        args.timeout = 1800
        if args.test_count_timeout and command:
            import test_runtime
            names = test_runtime.timed_names()
            args.timeout = test_runtime.check_timeout(command, names)
            count = len(test_runtime.selected(command[2:], names)) if command[:2] == ['cargo', 'test'] else 0
            print(f'resource budget: execution timeout {args.timeout}s ({count} timed tests selected x '
                  f'{test_runtime.CHECK_SECONDS_PER_TEST} s or their timed seconds x '
                  f'{test_runtime.CHECK_TIMED_FACTOR}, floor {test_runtime.CHECK_FLOOR_SECONDS} s)',
                  file=sys.stderr)
    if not command or args.timeout <= 0:
        parser.error('a command and positive timeout are required')
    try:
        code = supervise(command, directory=args.directory, cpu=args.cpu,
                         memory_mib=args.memory_mib, limit_mib=args.limit_mib, timeout=args.timeout,
                         drain=args.drain, lend=args.lend, pool=args.pool,
                         pool_seats=args.pool_seats)
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as exc:
        print(f'resource budget: {exc}', file=sys.stderr)
        code = 125
    if args.exit_line:
        # What the shell reads of `code`: its low byte.
        print(f'{args.exit_line} exit {code & 0xff}', file=sys.stderr, flush=True)
    return code


if __name__ == '__main__':
    sys.exit(main())
