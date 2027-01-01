"""Steps of a gate that run beside its release step (item 5788, DECISIONS 228 §4).

`release_gate.py` hands `run_beside` its chains, each a list of steps that take
one after another a build directory the release step does not, and `front`, the
steps that share the release build's lock, on the calling thread.

What it holds to, each a case of `tools/explore/test_steps_beside.py`:

* the first red in time is the gate's: a chain's stops the front by its pid and
  the other chains; the front's own lets the chains end, since a red gate says
  all it can of the code, and stays the exit, from its step's own exit on: a chain
  red while the front still reads what that step left stops nobody (item 5793),
  or what still runs once that exit is forgiven (item 5795);
* a step of the front that has ended is never said stopped: green, it says so before
  what it left is read, and a chain red meanwhile stops the others and what comes next,
  as one does while the front waits for a chain it began behind that step (item 5801);
* a stopped step's line names the file that has what it said, where there is one, and each
  test red in it; one whose command was not started is said `not begun` (item 5801);
* a chain that ended with a step unrun, or whose output could not be written, is
  a red: no thread dies in silence under a green gate;
* a chain the front begins behind one of its own steps is held to all of this from there on;
* the log is never interleaved and always reads in one order: each chain's step
  whole at its end, then the front, held until the chains are done;
* no process outlives the call: a stopped step's descendants are listed ahead of
  the signal, so a supervisor whose parent died of it is ended too, and again until
  it has ended, so that a child it began meanwhile is; a step that was dead when the
  stop came is no other; a listing that fails is said. What is left is `stop`'s to say.
"""
import contextlib
import ctypes
import os
import re
import signal
import struct
import sys
import threading
import time

BETWEEN = 0.005  # from one listing of a stopped step's processes to the next; one costs 0.8 ms at 1,250 of them
PATIENCE = 30  # what a step has to end its own children (a supervisor polls every two seconds)


class Stopped(Exception):
    """This thread's step was stopped for another's red."""


class GateStopped(BaseException):
    """The gate itself was sent a signal."""

    def __init__(self, signum):
        super().__init__(signum)
        self.signum = signum


# `PyDLL` keeps the GIL: given up at each of a listing's 1,200 calls, one took 50 ms beside a busy thread (item 5795).
LIBPROC = ctypes.PyDLL('/usr/lib/libproc.dylib', use_errno=True)
# `PROC_PIDUNIQIDENTIFIERINFO`, in no SDK header: a uuid, the process's own id, its parent's, …
UNIQUE_IDS, UNIQUE_IDS_SIZE = 17, 56
LAUNCHD = 1  # Its id, and so the parent's of an orphan that has run another program since.


WITH_THE_DEAD = 1  # `proc_pidinfo`'s argument for this kind: one ended and not yet reaped answers too.


def _id_of(pid):
    """The kernel's own id of `pid`, a dead one's until it is reaped; `None` where it says none."""
    into = ctypes.create_string_buffer(UNIQUE_IDS_SIZE)
    if LIBPROC.proc_pidinfo(pid, UNIQUE_IDS, ctypes.c_uint64(WITH_THE_DEAD), into, UNIQUE_IDS_SIZE) != UNIQUE_IDS_SIZE:
        return None
    return struct.unpack_from('<16xQ', into)[0]


def _led_by(pid):
    """The leaders of `pid`'s session and of its group."""
    try:
        return {os.getsid(pid), os.getpgid(pid)}
    except OSError:  # It has ended.
        return set()


def _table():
    """`{id: (pid, its parent's id)}` of every process, by the kernel's own ids: never used
    again, and a process keeps its first parent's when that one has ended, where `ps`
    says 1, until it runs another program (item 5793). An `OSError` where nobody could be listed."""
    room = 2 * max(LIBPROC.proc_listallpids(None, 0), 0) + 1024
    pids = (ctypes.c_int * room)()
    count = LIBPROC.proc_listallpids(pids, ctypes.sizeof(pids))
    table, into = {}, ctypes.create_string_buffer(UNIQUE_IDS_SIZE)
    for pid in pids[:max(count, 0)]:
        if LIBPROC.proc_pidinfo(pid, UNIQUE_IDS, ctypes.c_uint64(0), into, UNIQUE_IDS_SIZE) == UNIQUE_IDS_SIZE:
            own, parent = struct.unpack_from('<16xQQ', into)
            table[own] = pid, parent
    if not any(pid == os.getpid() for pid, _ in table.values()):
        raise OSError(f'the kernel listed {count} processes and {len(table)} with their ids, this one not among them')
    return table


def _signal(pid, signum):
    with contextlib.suppress(ProcessLookupError, PermissionError):
        os.kill(pid, signum)


def stop(child, patience=PATIENCE):
    """End `child` by its pid, and what it leaves. A supervisor of the budget ends
    its own group at a TERM; `isolated_tests.py` dies of one while it builds, and
    its supervisor, which leads a session of its own, would build on.

    Whoever is under it is listed again for as long as it is waited for, and once it
    has ended: what it began after the first listing is ended too (pass 1256's D5).
    The step's id is of its start (`Children.of`), since one already dead is in no listing.
    An orphan nobody listed under its parent is known by the session or the group it is
    in, where one known leads that: a supervisor's child leads one, and its descendants
    are of it but for those that began their own.

    Three ways out are left, each an orphan's: its parent came and went between two
    listings, or before the first; or its fork, its step's end and its `exec` all fell
    between two. Each is out only where no known process leads its session or group: it
    began one of its own, its leader had ended before the first listing, or the step has
    no supervisor and is in the gate's own session, which is asked for nobody."""
    own_id = getattr(child, 'kernel_id', None) or (_id_of(child.pid) if child.returncode is None else None)
    known, left, failed, looks, told, led = {own_id} - {None}, {}, [], 0, set(), {}

    def look():
        nonlocal left, looks
        looks += 1
        try:
            table = _table()
        except OSError as error:
            failed.append(error)
            return
        # A pid that is another's by now leads nothing of the step's.
        whose = {pid: own for own, (pid, _) in table.items()}
        for pid in [pid for pid, own in led.items() if whose.get(pid, own) != own]:
            del led[pid]
        orphans = {own: _led_by(pid) for own, (pid, parent) in table.items() if parent == LAUNCHD or parent not in table}
        more = set(known)
        while more:
            known.update(more)
            led.update((table[own][0], own) for own in more & table.keys() if table[own][0] in _led_by(table[own][0]))
            more = ({own for own, (_, parent) in table.items() if parent in known}
                    | {own for own, leaders in orphans.items() if leaders & led.keys()}) - known
        left = {own: table[own][0] for own in known if own in table and table[own][0] != child.pid}

    def wait(ended, each=lambda: None):
        until = time.monotonic() + patience
        while not ended() and time.monotonic() < until:
            each()
            time.sleep(BETWEEN)
            look()

    def ask():
        for own in left.keys() - told:
            told.add(own)
            _signal(left[own], signal.SIGTERM)

    def kill():
        for pid in left.values():
            _signal(pid, signal.SIGKILL)

    def ended():
        return child.poll() is not None
    look()
    if not ended():
        _signal(child.pid, signal.SIGTERM)
        wait(ended)
    if not ended():
        child.kill()
        wait(ended)
    look()
    wait(lambda: not left, ask)
    wait(lambda: not left, kill)
    said = []
    if failed:
        said.append(f'{len(failed)} of {looks} listings of what it began failed, the last with {failed[-1]}: '
                    'one it began may outlive the gate')
    if left:
        said.append(f"not ended: {', '.join(map(str, sorted(left.values())))}")
    if said:
        with contextlib.suppress(OSError, ValueError):  # What is stopped after this one is still to stop.
            print(f"Stopping process {child.pid}: {'; '.join(said)}", file=sys.stderr, flush=True)


class Children:
    """Each thread's live child, so that a step is stopped by its pid, and the
    threads whose steps were stopped, whose next child never starts."""

    def __init__(self):
        self.lock = threading.Lock()
        self.live, self.halted, self.begun = {}, set(), set()

    def stopped(self):
        return threading.get_ident() in self.halted

    def next_step(self):
        """This thread is at a step none of whose commands has been started."""
        with self.lock:
            self.begun.discard(threading.get_ident())

    def check(self):
        if self.stopped():
            raise Stopped

    def sleep(self, length):
        """A sleep another's red ends."""
        until = time.monotonic() + length
        while (left := until - time.monotonic()) > 0:
            self.check()
            time.sleep(min(left, 0.1))
        self.check()

    @contextlib.contextmanager
    def of(self, child):
        """`child` is this thread's until the block ends."""
        me = threading.get_ident()
        child.kernel_id = _id_of(child.pid)
        with self.lock:
            self.live[me] = child
            self.begun.add(me)
            late = me in self.halted
        try:
            if late:  # Halted between the check and the start.
                stop(child)
            yield child
        except BaseException:
            stop(child)
            raise
        finally:
            with self.lock:
                self.live.pop(me, None)

    def halt(self, threads):
        """Stop each of the `threads`' children, whatever the stop of one before it raised. That is said
        once all are stopped and not raised: the red or the signal they are stopped for is the gate's
        exit. What is no `Exception`, a Ctrl-C, goes on then."""
        with self.lock:
            self.halted.update(threads)
            children = [self.live[t] for t in threads if t in self.live]
        failed = []
        for child in children:
            try:
                stop(child)
            except BaseException as error:  # noqa: B036 - said, or raised again, below.
                failed.append((child.pid, error))
        for pid, error in failed:
            with contextlib.suppress(OSError, ValueError):
                print(f'Stopping process {pid} failed, {type(error).__name__}: {error}: it or one it began may outlive the gate',
                      file=sys.stderr, flush=True)
        for _, error in failed:
            if not isinstance(error, Exception):
                raise error

    def forget(self, thread):
        with self.lock:
            self.halted.discard(thread)
            self.begun.discard(thread)


CHILDREN = Children()


class _Bytes:
    def __init__(self, split):
        self.split = split

    def write(self, data):
        self.split.put(bytes(data))
        return len(data)

    def flush(self):
        self.split.flush()


class Split:
    """Stands in for `sys.stdout`: what a thread that holds a part writes, text or
    bytes, is kept in it until it is given out whole."""

    def __init__(self, real):
        self.real, self.lock, self.parts, self.behind = real, threading.RLock(), {}, {}
        self.encoding, self.errors = getattr(real, 'encoding', None) or 'utf-8', 'backslashreplace'
        self.buffer = _Bytes(self)

    def write(self, text):
        self.put(text.encode(self.encoding, self.errors))
        return len(text)

    def flush(self):
        with self.lock:
            self.real.flush()

    def isatty(self):
        return False

    def put(self, data):
        with self.lock:
            part = self.parts.get(threading.get_ident())
            if part is None:
                self._out(data)
            else:
                part.append(data)

    def _out(self, data):
        if hasattr(self.real, 'buffer'):
            self.real.flush()
            self.real.buffer.write(data)
            self.real.buffer.flush()
        else:
            self.real.write(data.decode(self.encoding, 'replace'))

    def hold(self, thread):
        with self.lock:
            self.parts.setdefault(thread, [])

    def step_ended(self, thread):
        """What the thread's part has by now is of steps that have ended: a stop of the next leaves it."""
        with self.lock:
            self.behind[thread] = len(self.parts.get(thread, []))

    def give(self, thread, *, stopped=None, last=''):
        """The thread's part, whole, and `last` under it, or `stopped` of its step's own in that one's place,
        `(what is kept of it, the line)`; the thread writes through again."""
        with self.lock:
            part, behind = self.parts.pop(thread, []), self.behind.pop(thread, 0)
            data = b''.join(part)
            if stopped is not None:
                kept, last = stopped(b''.join(part[behind:]))
                data = b''.join(part[:behind]) + kept
            if data and not data.endswith(b'\n'):
                data += b'\n'
            self._out(data + (f'{last}\n'.encode() if last else b''))
            self.real.flush()


RED_TEST = re.compile(rb'^test (\S+)(?: - should panic)? \.\.\. FAILED\s*$', re.M)


def stopped_line(who, path, data, begun):
    """Nothing of `data`, what the step had said, and `Step stopped: …`: where that is, and the tests red in it
    already; or, its command not started, all of it, which no file has, and `Step not begun: …`.
    `lane_gates.STOPPED` reads both."""
    if not begun:
        return data, f'Step not begun: {who}'
    red = [name.decode('utf-8', 'replace') for name in dict.fromkeys(RED_TEST.findall(data))]
    return b'', (f'Step stopped: {who}' + (f'; what it had said is {path}' if path and os.path.exists(path) else '')
            + (f"; red in it already: {', '.join(red)}" if red else ''))


def said_of(error):
    code = getattr(error, 'returncode', None)
    return f'exit {code}' if code is not None else f'{type(error).__name__}: {error}'


def run_beside(chains, step, front, *, name, where=lambda command: '', children=CHILDREN):
    """Run `step(command)` over each of `chains` beside `front()`. Raises the first
    red in time, its `.beside` the name of the step where a chain's it was.

    `front(at, begin, exited)` tells `at(command)` which step it is on, and may start a chain of its
    own beside what it does next, `begin(chain, ready)`: that returns once `ready()` holds
    or the chain has ended, whichever is first (item 5792). `exited(red)` says that the step it is
    on has exited by itself, before what it left is read. A red one is the first red unless one was
    said before it; the front then raises, or goes on where that exit is forgiven."""
    me, lock, reds, running, ended = threading.get_ident(), threading.Lock(), [], {}, []
    # `own`: whether the front's step has exited by itself, `RED` or `GREEN`, and is not left yet.
    RED, GREEN = 'red', 'green'
    split, on, own = Split(sys.stdout), [('the front', '')], []
    between = [True]  # The front is at no step: the one it is named by has ended, and the next is not come to.

    def red(who, error):
        with lock:
            reds.append((who, error))
            return len(reds) == 1 and own != [RED]

    def stopped_for_it(ends):
        named = [who if thread in children.begun else f'{who} (not begun)' for thread, who in ends.items() if who]
        return f"; stopped for it: {', '.join(named)}" if named else ''

    def leave(goes_on):
        """The front's step is behind it, and its exit was no red or is forgiven. One said of a chain while
        what the step left was read is then the first: it stops what still runs, and the front where it `goes_on`."""
        with lock:
            # Any red said by now stops a front that goes on, be it one that halted nobody: a write that failed (item 5801).
            forgiven, late, behind = own == [RED], bool(reds and (own or goes_on)), on[0][0]
            own.clear()
            ends = dict(running) if late and forgiven else {}
            between[0] = goes_on
        if not late:
            return
        if forgiven:
            with contextlib.suppress(Exception), split.lock:
                split._out(f'{behind.capitalize()} forgiven, and the first red is {reds[0][0]}'.encode()
                           + stopped_for_it(ends).encode() + b'\n')
        children.halt([*ends, *([me] if goes_on else [])])
        if goes_on:
            children.check()

    def at(command):
        leave(True)
        children.next_step()
        split.step_ended(me)
        with lock:
            if not reds:  # One said since stops the front still between the two.
                on[0], between[0] = (name(command), where(command)), False
        if between[0]:
            leave(True)

    def exited(red):
        with lock:
            if not reds:
                own.append(RED if red else GREEN)

    def chain_of(chain):
        mine, who = threading.get_ident(), name(chain[0])
        try:
            for command in chain:
                who = name(command)
                with lock:
                    running[mine] = who
                children.next_step()
                split.hold(mine)
                ran = False
                try:
                    children.check()
                    step(command)
                    ran = True
                    split.give(mine)
                    ended.append(command)
                except BaseException as error:  # noqa: B036 - raised again on the gate's thread.
                    if mine in children.halted:
                        with contextlib.suppress(Exception):  # The gate is red already.
                            split.give(mine, stopped=lambda data: stopped_line(who, where(command), data, mine in children.begun))
                        return
                    first = red(who, error)
                    with lock:
                        ends = {t: w for t, w in running.items() if t != mine} if first else {}
                        if first and not front_done.is_set() and not own:
                            ends[me] = None if between[0] else on[0][0]
                    with contextlib.suppress(Exception):  # The red is told; what it stops is still to stop.
                        split.give(mine, last=f'Step red: {who}, {said_of(error)}'
                                   + (f'; it had ended green, and what it said is {where(command)}' if ran else '')
                                   + stopped_for_it(ends))
                    children.halt(list(ends))
                    return
        finally:
            failed = None
            with lock:
                running.pop(mine, None)
                # Under the lock, so that a chain the front begins now holds the front's output again.
                if not running and started.is_set() and not reds:
                    try:
                        split.give(me)
                    except Exception as error:
                        failed = error
            if failed is not None:
                red(who, failed)

    front_done, started = threading.Event(), threading.Event()
    chains = list(chains)

    def thread_of(chain):
        return threading.Thread(target=chain_of, args=(chain,), name=f'beside-{name(chain[0])}', daemon=True)

    def begin(chain, ready):
        leave(True)
        thread = thread_of(chain)
        with lock:
            begun = not reds
            if begun:
                split.hold(me)
                chains.append(chain)
                threads.append(thread)
                thread.start()
                running[thread.ident] = name(chain[0])
        if not begun:
            leave(True)  # A red said since: nothing more begins.
        while thread.is_alive() and not ready():
            children.sleep(0.05)
    threads = [thread_of(chain) for chain in chains if chain]
    print('Beside: ' + '; '.join(', then '.join(map(name, chain)) for chain in chains if chain)
          + ' run beside the steps below; each is printed whole at its end, and what follows them is held until '
            'they are done', flush=True)
    real, sys.stdout = sys.stdout, split
    split.hold(me)
    failure = None
    try:
        with lock:
            for thread in threads:
                thread.start()
                running[thread.ident] = 'a step to come'
            started.set()
        try:
            front(at, begin, exited)
            front_done.set()
            leave(False)
        except (GateStopped, KeyboardInterrupt):
            raise
        except BaseException as error:  # noqa: B036 - raised again below.
            front_done.set()
            # Halted, its red is only the stop's.
            if own == [RED]:
                with lock:
                    reds.insert(0, (on[0][0], error))
            if own == [RED] or me not in children.halted and red(on[0][0], error):
                with lock:
                    still = list(running.values())
                if still:
                    with split.lock:
                        split._out(f'Step red: {on[0][0]}, {said_of(error)}; still running, and printed ahead of what '
                                   f'it said: {", ".join(still)}\n'.encode())
            failure = error
        for thread in threads:
            thread.join()
    except BaseException:
        # The gate is stopped, and its children end with it.
        children.halt([t.ident for t in threads])
        for thread in threads:
            thread.join()
        raise
    finally:
        stopped = me in children.halted and not between[0]
        try:
            split.give(me, stopped=(lambda data: stopped_line(*on[0], data, me in children.begun)) if stopped else None)
        finally:
            sys.stdout = real
            for ident in [me] + [t.ident for t in threads]:
                children.forget(ident)
    unrun = [name(c) for chain in chains for c in chain if not any(c is e for e in ended)]
    if unrun and not reds:
        reds.append((unrun[0], RuntimeError(f"{', '.join(unrun)} never ended, and no step beside was red")))
    if reds:
        who, error = reds[0]
        if error is not failure:
            error.beside = who
        print(f'Gate red: {who}, {said_of(error)}'
              + (f"; also red: {', '.join(w for w, _ in reds[1:])}" if len(reds) > 1 else ''), flush=True)
        raise error


SIGNALS = (signal.SIGTERM, signal.SIGINT, signal.SIGHUP)


@contextlib.contextmanager
def ends_with_its_children():
    """A signal to the gate is raised where it stands, `GateStopped`, so that each
    child is stopped on the way out; a second cuts none of that short. A signal the
    caller had ignored stays ignored, and off the main thread nothing is asked."""
    if threading.current_thread() is not threading.main_thread():
        yield
        return
    previous = {s: signal.getsignal(s) for s in SIGNALS}
    ours = [s for s, was in previous.items() if was is not signal.SIG_IGN]

    def raised(signum, _frame):
        for s in ours:
            signal.signal(s, lambda *_: None)
        raise GateStopped(signum)
    try:
        for s in ours:
            signal.signal(s, raised)
        yield
    finally:
        for s in ours:
            signal.signal(s, previous[s])
