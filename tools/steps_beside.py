"""Steps of a gate that run beside its release step (item 5788, DECISIONS 228 §4).

`release_gate.py` hands `run_beside` its chains, each a list of steps that take
one after another a build directory the release step does not, and `front`, the
steps that share the release build's lock, on the calling thread.

What it holds to, each a case of `tools/explore/test_steps_beside.py`:

* the first red in time is the gate's: a chain's stops the front by its pid and
  the other chains; the front's own lets the chains end, since a red gate says
  all it can of the code, and stays the exit, from its step's own exit on: a chain
  red while the front still reads what that step left stops nobody (item 5793);
* a chain that ended with a step unrun, or whose output could not be written, is
  a red: no thread dies in silence under a green gate;
* a chain the front begins behind one of its own steps is held to all of this from there on;
* the log is never interleaved and always reads in one order: each chain's step
  whole at its end, then the front, held until the chains are done;
* no process outlives the call: a stopped step's descendants are listed ahead of
  the signal, so a supervisor whose parent died of it is ended too, and again until
  it has ended, so that a child it began meanwhile is; a listing that fails is said.
"""
import contextlib
import ctypes
import os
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


LIBPROC = ctypes.CDLL('/usr/lib/libproc.dylib', use_errno=True)
# `PROC_PIDUNIQIDENTIFIERINFO`, in no SDK header: a uuid, the process's own id, its parent's, …
UNIQUE_IDS, UNIQUE_IDS_SIZE = 17, 56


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
    One way out is left: a child whose fork, whose step's end and whose `exec` all
    fall between two listings says 1 for its parent, as anybody's orphan does."""
    known, left, failed, looks, told = set(), {}, [], 0, set()

    def look():
        nonlocal left, looks
        looks += 1
        try:
            table = _table()
        except OSError as error:
            failed.append(error)
            return
        if child.poll() is None:  # Not reaped, so the pid was its own when it was listed.
            known.update(own for own, (pid, _) in table.items() if pid == child.pid)
        while more := {own for own, (_, parent) in table.items() if parent in known} - known:
            known.update(more)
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
        self.live, self.halted = {}, set()

    def stopped(self):
        return threading.get_ident() in self.halted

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
        with self.lock:
            self.live[me] = child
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
        self.real, self.lock, self.parts = real, threading.RLock(), {}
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

    def give(self, thread, *, drop=False, last=''):
        """The thread's part, whole, and `last` under it; the thread writes through again."""
        with self.lock:
            data = b''.join(self.parts.pop(thread, []))
            if drop:
                data = b''
            if data and not data.endswith(b'\n'):
                data += b'\n'
            self._out(data + (f'{last}\n'.encode() if last else b''))
            self.real.flush()


def said_of(error):
    code = getattr(error, 'returncode', None)
    return f'exit {code}' if code is not None else f'{type(error).__name__}: {error}'


def run_beside(chains, step, front, *, name, where=lambda command: '', children=CHILDREN):
    """Run `step(command)` over each of `chains` beside `front()`. Raises the first
    red in time, its `.beside` the name of the step where a chain's it was.

    `front(at, begin, exited)` tells `at(name)` which step it is on, and may start a chain of its
    own beside what it does next, `begin(chain, ready)`: that returns once `ready()` holds
    or the chain has ended, whichever is first (item 5792). `exited()` says that the step it is
    on has exited red by itself, and is the first red unless one was said before it; the
    front then raises, or goes on where that exit is forgiven."""
    me, lock, reds, running, ended = threading.get_ident(), threading.Lock(), [], {}, []
    split, on, own = Split(sys.stdout), ['the front'], []

    def red(who, error):
        with lock:
            reds.append((who, error))
            return len(reds) == 1 and not own

    def at(who):
        with lock:
            on[0] = who
            own.clear()

    def exited():
        with lock:
            if not reds:
                own.append(on[0])

    def chain_of(chain):
        mine, who = threading.get_ident(), name(chain[0])
        try:
            for command in chain:
                who = name(command)
                with lock:
                    running[mine] = who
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
                            split.give(mine, drop=True,
                                       last=f'Step stopped: {who}; what it had said is {where(command)}')
                        return
                    first = red(who, error)
                    with lock:
                        ends = {t: w for t, w in running.items() if t != mine} if first else {}
                        if first and not front_done.is_set():
                            ends[me] = on[0]
                    with contextlib.suppress(Exception):  # The red is told; what it stops is still to stop.
                        split.give(mine, last=f'Step red: {who}, {said_of(error)}'
                                   + (f'; it had ended green, and what it said is {where(command)}' if ran else '')
                                   + (f"; stopped for it: {', '.join(ends.values())}" if ends else ''))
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
        thread = thread_of(chain)
        with lock:
            begun = not reds
            if begun:
                split.hold(me)
                chains.append(chain)
                threads.append(thread)
                thread.start()
                running[thread.ident] = name(chain[0])
        # A red already said is about to stop this thread, and nothing more begins.
        while not begun or thread.is_alive() and not ready():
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
            at(on[0])
            front_done.set()
        except (GateStopped, KeyboardInterrupt):
            raise
        except BaseException as error:  # noqa: B036 - raised again below.
            front_done.set()
            # Halted, its red is only the stop's.
            if own:
                with lock:
                    reds.insert(0, (on[0], error))
            if own or me not in children.halted and red(on[0], error):
                with lock:
                    still = list(running.values())
                if still:
                    with split.lock:
                        split._out(f'Step red: {on[0]}, {said_of(error)}; still running, and printed ahead of what '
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
        stopped = me in children.halted
        try:
            split.give(me, drop=stopped, last=f'Step stopped: {on[0]}' if stopped else '')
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
