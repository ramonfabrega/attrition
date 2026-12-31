"""No offline test's verdict rides on how fast the host is (the pass of
2026-12-20, its builder t1).

The release gate's offline step (`tools/offline_tests.py`) runs these
suites beside four lanes' builds, and a test that asserts on the wall
clock goes red there with nothing wrong in the code it guards: load 134
to 224 on 16 cores reddened booking gates on `test_mutate`'s queue and
wrapper tests and on `test_release_gate`'s held-lock test
(`load-past-100-gate-book-5445-5449.txt`, `gate-book-5405-red-mutate.log`,
`gate-book-5434.log`, under `~/Library/Caches/attrition/gates/`). Waiting
for a quiet host and running again was not enough: the re-run at load
15.8 was red again on `test_mutate`.

The lister reads every suite the offline step runs (`offline_tests.SUITES`,
found as the runner finds them: `tools/viewer`, `tools/explore`, `tools`) with `ast`, one outermost
function at a time (a method is `Class.method`; a function nested in it is
read as part of it), and finds four shapes:

* **an upper bound on the wall clock**: `assertLess(t, …)`,
  `assertLessEqual(t, …)`, `assertGreater(…, t)`, `assertGreaterEqual(…, t)`,
  `assertAlmostEqual` with `t` on either side, and `assertTrue(…)`,
  `assertFalse(…)` or a bare `assert` over a comparison `t < …`, `t <= …`,
  `… > t`, `… >= t` — where `t` reads the clock and the other side does
  not, or either side holds a number: two readings compared bare
  (`assertGreaterEqual(started, head_start)`) are an order of events and
  pass, while `assertLess(started, head_end - 0.3)` is a bound and is
  listed, as is a reading with seconds added (`deadline = time.monotonic()
  + 2.0`, a number or a name bound to one) wherever it is compared. An expression reads the
  clock when it calls `monotonic`, `perf_counter`, `time` or their `_ns`
  forms on a name or attribute spelled `time` (`time.monotonic()`,
  `mutate.time.monotonic()`), or a bare `monotonic()` / `perf_counter()`;
  or when it names a variable assigned (`=`, `+=`, `.append(…)`) from such
  an expression, to a fixpoint; or when it names a variable spelled as
  elapsed seconds (`ELAPSED`: `elapsed`, `took`, `seconds`, `duration`,
  `wall`, `walls`), which is how the held-lock test's seconds arrive, parsed
  out of a child's stdout. A lower bound (`assertGreater(t, 1.4)`) is not
  listed: load only lengthens a wall, so it cannot redden one.
* **a short wait on a process**: `subprocess.run`, `subprocess.check_output`,
  `subprocess.check_call` or `subprocess.call`, or any `.wait(…)` or
  `.communicate(…)`, with a keyword `timeout=` under `FEW_SECONDS`, spelled
  as a number or as a name bound to one in the function or the module
  (`HOLD, TIMEOUT = 6.0, 4.0` included) — but not inside `with
  self.assertRaises(subprocess.TimeoutExpired)`, whose verdict is that the
  wait is still running at its timeout, which load only makes likelier.
* **a short timeout handed to the code under test**: any other call with a
  keyword `timeout=` under `FEW_SECONDS` (`mutate.batch(…, timeout=4.0)`:
  the code reads its own clock, and the queue test's 4 s went on two
  interpreters' start at load 134) — unless the function runs it on a
  clock it drives: it holds `patch.object(…, 'clock', …)`, or calls
  `self.m(…)` for a method `m` of its class that does (`Mutate.drive`).
* **a wait of so many polls**: a `for … in range(…)` that sleeps and has a
  `break` (`for _ in range(50): … time.sleep(0.1)`), which is seconds spelled
  as a count (item 5795). A `while` on what the other side does is none.

What it cannot see, said plainly: a timeout handed positionally; whether a
listed timeout decides the verdict, or is only a bound on a hang (a long
child killed at it is the same spelling as a verdict read off it); a
patched clock the code under test does not read; a `run` imported bare
(`from subprocess import run`); `select` or `readline` with
a seconds argument; a clock read through a helper whose name is none of the
above; and any assertion made inside a child process's source text. It does
not know whether a listed wait decides the verdict; a site that does not is
mended by saying so in code, or pinned here with the reason.

Every site found is either gone or pinned in `LEGACY` by `file::function`
with its count, which may only shrink: a new site, or one more in a pinned
function, is red; a mended site still pinned is red until its pin goes.
"""
import ast
import sys
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'tools'))
import offline_tests  # noqa: E402

CLOCKS = {'monotonic', 'monotonic_ns', 'perf_counter', 'perf_counter_ns', 'time', 'time_ns'}
BARE_CLOCKS = {'monotonic', 'monotonic_ns', 'perf_counter', 'perf_counter_ns'}
ELAPSED = {'elapsed', 'took', 'seconds', 'duration', 'wall', 'walls'}
SUBPROCESS_WAITS = {'run', 'check_output', 'check_call', 'call'}
PROCESS_WAITS = {'wait', 'communicate'}
FEW_SECONDS = 5.0
UPPER_FIRST = {'assertLess', 'assertLessEqual'}
UPPER_SECOND = {'assertGreater', 'assertGreaterEqual'}

# `file::function`: the sites as found, each with its reason, which may only
# leave. Each still reads a host's speed; the reason says why it stands.
LEGACY = {
    'test_isolated_tests.py::Admission._drain_beside': [
        "5 s for an in-process drain thread to take the free slots: the poll's hang bound; with none, a "
        "drain that never takes them hangs the suite"],
    'test_isolated_tests.py::Admission.test_inherited_locks_keep_orphan_reservation': [
        "2 s for the kernel to let a flock go after its last holder exits (Loop 2984, red once at load 21): "
        "nothing in the process says when it has, so the bound stands for the event"],
    'test_isolated_tests.py::Lanes.test_a_cancelled_library_stops_the_binary_beside_it': [
        "the runner's wall under 10 s beside a 30 s binary; the binary's missing `end` already says the "
        "runner did not wait it out, the wall adds a runner that waited part-way"],
    'test_isolated_tests.py::Lanes.test_the_lane_beside_waits_for_the_library_s_head_to_run': [
        "`started` 0.3 s before a 0.8 s head ends: two threads' scheduling; the order (started >= "
        "head_start) is listed as no bound, the margin is one"],
    'test_isolated_tests.py::Width.test_a_wide_test_fills_the_slots_that_stood_idle': [
        "a schedule of real sleeps under 0.6 s of wall: the packing is measured in seconds; a fake clock "
        "in the scheduler would make it an order"],
}

# `file::function`: what the lister finds whose verdict no host's speed can
# flip, each with why. A pin here the lister no longer finds is red, as a
# LEGACY one is.
LOAD_CANNOT_FLIP = {
    'test_release_gate.py::MergePins.test_each_pin_matches_a_live_rondata_test_and_the_list_costs_under_two_minutes':
        "`seconds` are TIMINGS' recorded test-seconds, a table on disk; nothing here is timed",
    'test_isolated_tests.py::Admission.test_timeout_failure_and_memory_kill':
        "a 5 s child under a 0.02 s timeout, the verdict that it timed out (124): load only makes it later",
}


def _spelled_time(node):
    return (isinstance(node, ast.Name) and node.id == 'time'
            or isinstance(node, ast.Attribute) and node.attr == 'time')


def reads_clock(node):
    """True when `node` calls the wall clock anywhere inside it."""
    for sub in ast.walk(node):
        if not isinstance(sub, ast.Call):
            continue
        f = sub.func
        if isinstance(f, ast.Attribute) and f.attr in CLOCKS and _spelled_time(f.value):
            return True
        if isinstance(f, ast.Name) and f.id in BARE_CLOCKS:
            return True
    return False


def _names(node):
    return {n.id for n in ast.walk(node) if isinstance(n, ast.Name)}


def _targets(node):
    """The names an assignment-shaped statement binds."""
    if isinstance(node, ast.Assign):
        out = set()
        for t in node.targets:
            out |= _names(t)
        return out, node.value
    if isinstance(node, (ast.AugAssign, ast.AnnAssign)) and node.value is not None:
        return _names(node.target), node.value
    if (isinstance(node, ast.Call) and isinstance(node.func, ast.Attribute)
            and node.func.attr == 'append' and isinstance(node.func.value, ast.Name) and node.args):
        return {node.func.value.id}, node.args[0]
    return set(), None


def tainted_names(function):
    """The names in `function` that hold a clock reading, to a fixpoint."""
    tainted = set(ELAPSED)
    while True:
        grown = set(tainted)
        for node in ast.walk(function):
            names, value = _targets(node)
            if names and value is not None and (reads_clock(value) or _names(value) & tainted):
                grown |= names
        if grown == tainted:
            return tainted
        tainted = grown


def _numbers(body):
    """Names bound to a number by a plain assignment among `body`'s nodes."""
    bound = {}
    for node in body:
        if not isinstance(node, ast.Assign):
            continue
        for target in node.targets:
            pairs = []
            if isinstance(target, ast.Name):
                pairs = [(target, node.value)]
            elif isinstance(target, ast.Tuple) and isinstance(node.value, ast.Tuple):
                pairs = list(zip(target.elts, node.value.elts))
            for name, value in pairs:
                if (isinstance(name, ast.Name) and isinstance(value, ast.Constant)
                        and isinstance(value.value, (int, float)) and not isinstance(value.value, bool)):
                    bound[name.id] = value.value
    return bound


def _short(value, local, module):
    if isinstance(value, ast.Constant) and isinstance(value.value, (int, float)) \
            and not isinstance(value.value, bool):
        number = value.value
    elif isinstance(value, ast.Name):
        number = local.get(value.id, module.get(value.id))
    else:
        return False
    return number is not None and number < FEW_SECONDS


def function_sites(function, module_numbers, driven=False):
    """`[(line, kind)]` of the wall-clock sites in one outermost function;
    `driven` when it runs the code under test on a clock it drives."""
    tainted = tainted_names(function)
    local = _numbers(list(ast.walk(function)))

    def clocked(node):
        return reads_clock(node) or bool(_names(node) & tainted)

    # Names that hold seconds: a number, or a reading with seconds added
    # (`deadline = time.monotonic() + 2.0`), to a fixpoint.
    seconds = set(local) | set(module_numbers)

    def numeric(node):
        return any(isinstance(n, ast.Constant) and isinstance(n.value, (int, float))
                   and not isinstance(n.value, bool) for n in ast.walk(node)) \
            or bool(_names(node) & seconds)

    while True:
        grown = set(seconds)
        for node in ast.walk(function):
            names, value = _targets(node)
            if names and value is not None and clocked(value) and numeric(value):
                grown |= names
        if grown == seconds:
            break
        seconds = grown

    def bound(small, large):
        # Two clock readings compared bare are an order of events (this one
        # was read before that one); with a number on either side, or no
        # reading on the other side, they are a bound in seconds.
        return clocked(small) and (not clocked(large) or numeric(small) or numeric(large))

    def compare_upper(node):
        if not isinstance(node, ast.Compare):
            return False
        left = node.left
        for op, right in zip(node.ops, node.comparators):
            if isinstance(op, (ast.Lt, ast.LtE)) and bound(left, right):
                return True
            if isinstance(op, (ast.Gt, ast.GtE)) and bound(right, left):
                return True
            left = right
        return False

    expired = set()
    for node in ast.walk(function):
        if isinstance(node, ast.With) and any(
                isinstance(item.context_expr, ast.Call)
                and getattr(item.context_expr.func, 'attr', '') == 'assertRaises'
                and any('TimeoutExpired' in ast.dump(a) for a in item.context_expr.args)
                for item in node.items):
            expired |= {id(sub) for stmt in node.body for sub in ast.walk(stmt)}

    found = []
    for node in ast.walk(function):
        if isinstance(node, ast.Assert) and compare_upper(node.test):
            found.append((node.lineno, 'assert'))
        if isinstance(node, ast.For) and getattr(getattr(node.iter, 'func', None), 'id', '') == 'range':
            within = [sub for stmt in node.body for sub in ast.walk(stmt)]
            if any(isinstance(sub, ast.Break) for sub in within) and any(
                    isinstance(sub, ast.Call) and getattr(sub.func, 'attr', getattr(sub.func, 'id', '')) == 'sleep' for sub in within):
                found.append((node.lineno, 'a wait of so many polls'))
        if not isinstance(node, ast.Call):
            continue
        f = node.func
        name = f.attr if isinstance(f, ast.Attribute) else f.id if isinstance(f, ast.Name) else ''
        args = node.args
        if name in UPPER_FIRST and len(args) > 1 and bound(args[0], args[1]):
            found.append((node.lineno, name))
        elif name in UPPER_SECOND and len(args) > 1 and bound(args[1], args[0]):
            found.append((node.lineno, name))
        elif name == 'assertAlmostEqual' and any(clocked(a) for a in args[:2]):
            found.append((node.lineno, name))
        elif name in ('assertTrue', 'assertFalse') and args and compare_upper(args[0]):
            found.append((node.lineno, name))
        subprocess_call = (name in SUBPROCESS_WAITS and isinstance(f, ast.Attribute)
                           and isinstance(f.value, ast.Name) and f.value.id == 'subprocess')
        short = any(kw.arg == 'timeout' and _short(kw.value, local, module_numbers) for kw in node.keywords)
        if short and (subprocess_call or name in PROCESS_WAITS) and id(node) not in expired:
            found.append((node.lineno, f'{name}(timeout=…)'))
        elif short and not (subprocess_call or name in PROCESS_WAITS) and not driven:
            found.append((node.lineno, f'{name}(timeout=…) on the host clock'))
    return sorted(set(found))


def patches_a_clock(node):
    """True when `node` holds `patch.object(…, 'clock', …)`."""
    return any(isinstance(sub, ast.Call) and getattr(sub.func, 'attr', '') == 'object'
               and len(sub.args) > 1 and isinstance(sub.args[1], ast.Constant) and sub.args[1].value == 'clock'
               for sub in ast.walk(node))


def drives_a_clock(function, drivers):
    """True when `function` patches a clock itself, or calls `self.m(…)` for
    a method `m` of its class that does."""
    return patches_a_clock(function) or any(
        isinstance(sub, ast.Call) and isinstance(sub.func, ast.Attribute)
        and isinstance(sub.func.value, ast.Name) and sub.func.value.id == 'self' and sub.func.attr in drivers
        for sub in ast.walk(function))


def sites(source, filename):
    """`{'file::function': [(line, kind)]}` for one test file's source."""
    tree = ast.parse(source, filename)
    module_numbers = _numbers(tree.body)
    out = {}

    def visit(body, prefix):
        drivers = {node.name for node in body
                   if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)) and patches_a_clock(node)}
        for node in body:
            if isinstance(node, ast.ClassDef):
                visit(node.body, f'{prefix}{node.name}.')
            elif isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                found = function_sites(node, module_numbers, drives_a_clock(node, drivers))
                if found:
                    out[f'{filename}::{prefix}{node.name}'] = found
    visit(tree.body, '')
    return out


def suite_files():
    """The files of the suites the offline step runs."""
    files = []
    for name in offline_tests.SUITES:
        # The runner's own path order: viewer, explore, then its directory.
        for directory in ('tools/viewer', 'tools/explore', 'tools'):
            path = ROOT / directory / f'{name}.py'
            if path.exists():
                files.append(path)
                break
        else:
            raise AssertionError(f'offline suite {name} has no file under tools/viewer, tools/explore or tools')
    return files


def found_everywhere():
    found = {}
    for path in suite_files():
        found.update(sites(path.read_text(), path.name))
    return found


class TheListerSees(unittest.TestCase):
    """What the lister finds and what it passes, on sources written here."""

    def keys(self, source):
        return {key.split('::')[1]: [kind for _, kind in found]
                for key, found in sites(source, 'x.py').items()}

    def test_each_spelling_of_an_upper_bound_on_the_clock(self):
        source = (
            'import time\n'
            'class T:\n'
            '    def test_less(self):\n'
            '        began = time.monotonic()\n'
            '        took = time.monotonic() - began\n'
            '        self.assertLess(took, 12)\n'
            '    def test_inline(self):\n'
            '        began = mutate.time.monotonic()\n'
            '        self.assertLess(mutate.time.monotonic() - began, 15)\n'
            '    def test_greater_reversed(self):\n'
            '        t0 = time.perf_counter()\n'
            '        dt = time.perf_counter() - t0\n'
            '        self.assertGreater(2.0, dt)\n'
            '    def test_true_compare(self):\n'
            '        t0 = time.time()\n'
            '        self.assertTrue(time.time() - t0 < 3)\n'
            '    def test_bare_assert(self):\n'
            '        t0 = monotonic()\n'
            '        x = monotonic() - t0\n'
            '        y = x * 2\n'
            '        assert y <= 1\n'
            '    def test_parsed_seconds(self):\n'
            '        seconds = float(out.split()[1])\n'
            '        self.assertLess(seconds, 5)\n'
            '    def test_appended(self):\n'
            '        walls = []\n'
            '        def run():\n'
            '            began = time.monotonic()\n'
            '            walls.append(time.monotonic() - began)\n'
            '        self.assertGreaterEqual(4.0, walls[0])\n'
            '    def test_margin(self):\n'
            '        a = time.monotonic()\n'
            '        b = time.monotonic()\n'
            '        self.assertLess(a, b - 0.3)\n'
            '    def test_deadline(self):\n'
            '        deadline = time.monotonic() + 2.0\n'
            '        self.assertLess(time.monotonic(), deadline)\n'
            '    def test_waits(self):\n'
            '        HOLD, TIMEOUT = 6.0, 2.0\n'
            '        subprocess.run(cmd, timeout=3)\n'
            '        mutate.run(cmd, timeout=3)\n'
            '        p.wait(timeout=TIMEOUT)\n'
            '        p.communicate(timeout=SHORT)\n'
            '    def test_polls(self):\n'
            '        for _ in range(50):\n'
            '            if not alive(pid):\n'
            '                break\n'
            '            time.sleep(0.1)\n'
            'SHORT = 1.5\n')
        self.assertEqual(self.keys(source), {
            'T.test_less': ['assertLess'],
            'T.test_inline': ['assertLess'],
            'T.test_greater_reversed': ['assertGreater'],
            'T.test_true_compare': ['assertTrue'],
            'T.test_bare_assert': ['assert'],
            'T.test_parsed_seconds': ['assertLess'],
            'T.test_appended': ['assertGreaterEqual'],
            'T.test_margin': ['assertLess'],
            'T.test_deadline': ['assertLess'],
            'T.test_waits': ['run(timeout=…)', 'run(timeout=…) on the host clock', 'wait(timeout=…)',
                             'communicate(timeout=…)'],
            'T.test_polls': ['a wait of so many polls'],
        })

    def test_what_it_passes(self):
        source = (
            'import time\n'
            'class T:\n'
            '    def test_lower_bound(self):\n'
            '        began = time.monotonic()\n'
            '        self.assertGreater(time.monotonic() - began, 1.4)\n'
            '    def test_not_a_clock(self):\n'
            '        count = len(rows)\n'
            '        self.assertLess(count, 5)\n'
            '    def test_long_wait(self):\n'
            '        subprocess.run(cmd, timeout=60)\n'
            '        p.wait(timeout=LONG)\n'
            '    def test_still_waiting(self):\n'
            '        with self.assertRaises(subprocess.TimeoutExpired):\n'
            '            subprocess.run(cmd, timeout=4)\n'
            '    def test_order_of_readings(self):\n'
            '        a = time.monotonic()\n'
            '        b = time.monotonic()\n'
            '        self.assertLessEqual(a, b)\n'
            '    def drive(self):\n'
            '        patch.object(mutate, \'clock\', Clock())\n'
            '    def test_driven(self):\n'
            '        self.drive()\n'
            '        mutate.batch(cmd, timeout=1.0)\n'
            '    def test_patched_here(self):\n'
            '        with patch.object(mutate, \'clock\', Clock()):\n'
            '            mutate.run(cmd, timeout=2.0)\n'
            '    def test_fake_clock(self):\n'
            '        clock = Clock()\n'
            '        self.assertLess(clock.now, 5)\n'
            'def test_polls_with_no_way_out(self):\n'
            '    for _ in range(20):\n'
            '        time.sleep(0.001)\n'
            'def test_a_loop_with_a_break_and_no_sleep(self):\n'
            '    for _ in range(20):\n'
            '        if done(): break\n'
            'LONG = 30\n')
        self.assertEqual(self.keys(source), {})


class NoTestReadsTheWallClock(unittest.TestCase):
    def test_every_site_is_mended_or_pinned_and_the_pins_only_shrink(self):
        found = {key: len(rows) for key, rows in found_everywhere().items()}
        stale = sorted(key for key in LOAD_CANNOT_FLIP if key not in found)
        self.assertEqual(stale, [], 'LOAD_CANNOT_FLIP names a site the lister no longer finds: take it out')
        found = {key: n for key, n in found.items() if key not in LOAD_CANNOT_FLIP}
        new = {key: (n, self_n) for key, n in found.items()
               if n > (self_n := len(LEGACY.get(key, ())))}
        self.assertEqual(new, {}, 'a test that reads the wall clock: give the code a clock the test drives, '
                                  'or prove the order of events, rather than a number of seconds '
                                  '(found, pinned)')
        mended = {key: (found.get(key, 0), len(reasons)) for key, reasons in LEGACY.items()
                  if found.get(key, 0) < len(reasons)}
        self.assertEqual(mended, {}, 'a pinned site is mended: take its pin out of LEGACY (found, pinned)')

    def test_the_lister_reads_every_suite_the_offline_step_runs(self):
        files = suite_files()
        self.assertEqual(len(files), len(offline_tests.SUITES))
        self.assertIn(Path(__file__).resolve(), [f.resolve() for f in files])


if __name__ == '__main__':
    unittest.main()
