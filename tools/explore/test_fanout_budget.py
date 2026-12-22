"""The emulator's fan-outs join the host budget (the pass of 2026-12-21, T2).

Lane 5468 ran `tools/recomp/box_walk.py` for two seats side by side: a fixed
`ThreadPoolExecutor(8)` each, every worker a `step4.py` that compiled its
lift sixteen-wide with clang, all outside `tools/resource_budget.py`. The
host reached load 346 and the booking gate's guard step was killed at
1,800 s (`gate-book-5464-5465.log`). `resource_budget.fanout` is the one
door a pool's width comes through; the scan below keeps it the only one.
"""
import ast
import fcntl
import io
import os
from pathlib import Path
import sys
import tempfile
import threading
import time
import unittest
from unittest.mock import patch

TOOLS = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(TOOLS))
import resource_budget as budget  # noqa: E402


def held(directory):
    return len(budget.status(directory))


class Fanout(unittest.TestCase):
    def setUp(self):
        # The host's own kill switch must not decide these tests.
        self.off = patch.object(budget, 'OFF_MARKER', Path(tempfile.gettempdir()) / 'no-such-admission-off-t2')
        self.off.start()
        self.env = patch.dict(os.environ, {}, clear=False)
        self.env.start()
        os.environ.pop('RON_NO_ADMISSION', None)

    def tearDown(self):
        self.env.stop()
        self.off.stop()

    def test_a_free_budget_gives_the_width_asked_and_holds_it_for_the_pool_s_life(self):
        with tempfile.TemporaryDirectory() as d:
            environ, log = {}, io.StringIO()
            with budget.fanout(8, directory=d, environ=environ, log=log, label='box_walk') as width:
                self.assertEqual(width, 8)
                self.assertEqual(held(d), 8)
                # Each worker's child is one slot of the reservation: a
                # `step4.py` under it reserves nothing and compiles one-wide.
                self.assertEqual(environ[budget.INSIDE], '1')
            self.assertEqual(held(d), 0)
            self.assertNotIn(budget.INSIDE, environ)
            ledger = (Path(d) / budget.LEDGER).read_text().splitlines()
            self.assertEqual(len(ledger), 1)
            self.assertIn('"admission": "fanout"', ledger[0])
            self.assertIn('box_walk', ledger[0])

    def test_a_crowded_budget_narrows_the_pool_to_what_is_free(self):
        with tempfile.TemporaryDirectory() as d:
            gate = budget.Lease(d, budget.CPU - 3, 1024)
            self.assertTrue(gate.try_acquire())
            log = io.StringIO()
            try:
                with budget.fanout(8, directory=d, environ={}, log=log) as width:
                    self.assertEqual(width, 3)
                    self.assertEqual(held(d), budget.CPU)
            finally:
                gate.close()
            self.assertIn('narrowed to 3 of 8', log.getvalue())

    def test_a_full_budget_waits_as_the_budget_s_own_callers_do(self):
        with tempfile.TemporaryDirectory() as d:
            whole = budget.Lease(d, budget.CPU, 1024)
            self.assertTrue(whole.try_acquire())
            got, log = [], io.StringIO()

            def pool():
                with budget.fanout(4, directory=d, environ={}, log=log, poll=0.02) as width:
                    got.append(width)

            worker = threading.Thread(target=pool)
            worker.start()
            time.sleep(0.3)
            self.assertEqual(got, [], 'a full budget admitted a fan-out')
            whole.close()
            worker.join(10)
            self.assertEqual(got, [4])
            self.assertIn('waiting for shared admission', log.getvalue())
            self.assertIn('admitted after', log.getvalue())

    def test_a_release_mid_scan_admits_the_full_width_not_a_narrowed_one(self):
        # The test above, made deterministic: `gate-book-5473.log` went red on
        # it twice under host load, `[2] != [4]`. The whole-host lease ended
        # while `fanout` was mid-way down its widths, so the pool that had
        # waited on a full budget was admitted at whatever width the scan had
        # reached. Here the release lands on the first refusal itself.
        with tempfile.TemporaryDirectory() as d:
            whole = budget.Lease(d, budget.CPU, 1024)
            self.assertTrue(whole.try_acquire())
            original = budget.Lease.try_acquire
            refused_while_full = []

            def racing(lease):
                admitted = original(lease)
                if not admitted and whole.fds:
                    refused_while_full.append(lease.cpu)
                    whole.close()
                return admitted

            got = []

            def pool():
                with budget.fanout(4, directory=d, environ={}, log=io.StringIO(), poll=0.02) as width:
                    got.append(width)

            with patch.object(budget.Lease, 'try_acquire', racing):
                worker = threading.Thread(target=pool)
                worker.start()
                # A fan-out that scans nothing against a full budget is
                # released here instead.
                time.sleep(0.2)
                whole.close()
                worker.join(10)
            self.assertFalse(worker.is_alive())
            self.assertEqual(got, [4])
            self.assertEqual(refused_while_full, [], 'a full budget was scanned')

    def test_a_lease_closes_its_slots_under_the_admission_lock(self):
        # The pass of 2026-12-21, second, reader B's F9: `close` let its
        # slots go one at a time outside `admission.lock`, so the one read
        # `fanout` takes of the free slots could land half way through and
        # admit a waiting pool narrow. While a reader or an admission holds
        # the lock, not one slot goes.
        with tempfile.TemporaryDirectory() as d:
            lease = budget.Lease(d, 4, 1024)
            self.assertTrue(lease.try_acquire())
            with (Path(d) / 'admission.lock').open('r') as mutex:
                fcntl.flock(mutex, fcntl.LOCK_SH)
                closer = threading.Thread(target=lease.close)
                closer.start()
                time.sleep(0.2)
                during = len(budget._status(d))
            closer.join(10)
            self.assertFalse(closer.is_alive())
            self.assertEqual(during, 4, 'slots were let go under a reader of the budget')
            self.assertEqual(held(d), 0)
            lease.close()

    def test_a_lease_whose_directory_is_gone_still_closes(self):
        with tempfile.TemporaryDirectory() as d:
            lease = budget.Lease(d, 2, 1024)
            self.assertTrue(lease.try_acquire())
        fds = list(lease.fds)
        lease.close()
        for fd in fds:
            with self.assertRaises(OSError):
                os.fstat(fd)

    def test_two_seats_side_by_side_share_the_budget_rather_than_add(self):
        with tempfile.TemporaryDirectory() as d:
            with budget.fanout(8, directory=d, environ={}, log=io.StringIO()) as first, \
                    budget.fanout(16, directory=d, environ={}, log=io.StringIO()) as second:
                self.assertEqual(first, 8)
                self.assertEqual(second, budget.CPU - 8)
                self.assertLessEqual(first + second, budget.CPU)
                self.assertEqual(held(d), budget.CPU)

    def test_a_run_inside_a_reservation_reserves_nothing_again(self):
        with tempfile.TemporaryDirectory() as d:
            whole = budget.Lease(d, budget.CPU, 1024)
            self.assertTrue(whole.try_acquire())
            try:
                # A `step4.py` a budgeted `box_walk.py` launched: one slot.
                environ = {budget.INSIDE: '1'}
                with budget.fanout(16, directory=d, environ=environ, log=io.StringIO()) as width:
                    self.assertEqual(width, 1)
                    self.assertEqual(environ[budget.INSIDE], '1')
                self.assertEqual(environ, {budget.INSIDE: '1'})
                # A pool inside a supervised test of eight slots: at most eight.
                environ = {budget.INSIDE: '8'}
                with budget.fanout(16, directory=d, environ=environ, log=io.StringIO()) as width:
                    self.assertEqual(width, 8)
                    self.assertEqual(environ[budget.INSIDE], '1')
                environ = {budget.INSIDE: '8'}
                with budget.fanout(2, directory=d, environ=environ, log=io.StringIO()) as width:
                    self.assertEqual(width, 2)
                    self.assertEqual(environ[budget.INSIDE], '4')
                self.assertEqual(held(d), budget.CPU)
            finally:
                whole.close()
            self.assertFalse((Path(d) / budget.LEDGER).exists())

    def test_the_kill_switch_gives_the_old_width_under_a_full_budget(self):
        with tempfile.TemporaryDirectory() as d:
            whole = budget.Lease(d, budget.CPU, 1024)
            self.assertTrue(whole.try_acquire())
            try:
                marker = Path(d) / 'admission-off'
                marker.touch()
                with patch.object(budget, 'OFF_MARKER', marker):
                    environ = {}
                    with budget.fanout(16, directory=d, environ=environ, log=io.StringIO()) as width:
                        self.assertEqual(width, 16)
                        self.assertEqual(environ, {})
                    # The switch outranks an inherited marker too: the old width.
                    environ = {budget.INSIDE: '1'}
                    with budget.fanout(8, directory=d, environ=environ, log=io.StringIO()) as width:
                        self.assertEqual(width, 8)
                with patch.dict(os.environ, RON_NO_ADMISSION='1'):
                    with budget.fanout(8, directory=d, environ={}, log=io.StringIO()) as width:
                        self.assertEqual(width, 8)
            finally:
                whole.close()

    def test_a_supervised_child_is_told_its_reservation(self):
        with tempfile.TemporaryDirectory() as d, patch.object(budget, 'sample_rss', return_value=(1, 1)):
            out = Path(d) / 'seen'
            code = f"import os; open({str(out)!r}, 'w').write(os.environ.get({budget.INSIDE!r}, 'unset'))"
            self.assertEqual(budget.supervise([sys.executable, '-c', code], directory=d, cpu=3, memory_mib=128), 0)
            self.assertEqual(out.read_text(), '3')


# The fan-outs under these directories launch emulators (or their lift's
# compiler) in parallel; each must take its width from `resource_budget.fanout`.
SCANNED = ('tools/recomp', 'tools/emu')
POOLS = {'ThreadPoolExecutor', 'ProcessPoolExecutor', 'Pool', 'Thread', 'Popen'}
# Honest exceptions, by file and reason. None stands today: `hooks.py`'s and
# every wrapper's `subprocess.run` is one child at a time.
EXCEPTIONS = {}


def _name(node):
    if isinstance(node, ast.Name):
        return node.id
    if isinstance(node, ast.Attribute):
        return node.attr
    return None


def unbudgeted_pools(root):
    """Every pool or parallel launch in `SCANNED` whose width is not a name
    bound by an enclosing `with resource_budget.fanout(...) as <name>`, as
    `path:line name`."""
    found = []
    for top in SCANNED:
        for path in sorted((root / top).rglob('*.py')):
            rel = path.relative_to(root).as_posix()
            if rel in EXCEPTIONS:
                continue
            tree = ast.parse(path.read_text(), filename=rel)
            parents = {}
            for node in ast.walk(tree):
                for child in ast.iter_child_nodes(node):
                    parents[child] = node
            for node in ast.walk(tree):
                if not isinstance(node, ast.Call) or _name(node.func) not in POOLS:
                    continue
                kind = _name(node.func)
                if kind == 'Popen' or kind == 'Thread':
                    found.append(f'{rel}:{node.lineno} {kind} (a parallel launch the scan cannot size)')
                    continue
                width = node.args[0] if node.args else next(
                    (k.value for k in node.keywords if k.arg in ('max_workers', 'processes')), None)
                bound = set()
                up = parents.get(node)
                while up is not None:
                    if isinstance(up, (ast.With, ast.AsyncWith)):
                        for item in up.items:
                            call = item.context_expr
                            if (isinstance(call, ast.Call) and _name(call.func) == 'fanout'
                                    and isinstance(item.optional_vars, ast.Name)):
                                bound.add(item.optional_vars.id)
                    up = parents.get(up)
                if not (isinstance(width, ast.Name) and width.id in bound):
                    found.append(f'{rel}:{node.lineno} {kind} (width not from resource_budget.fanout)')
    return sorted(found)


class EveryFanoutJoinsTheBudget(unittest.TestCase):
    def test_no_pool_under_the_emulator_s_tools_sizes_itself(self):
        self.assertEqual(unbudgeted_pools(TOOLS.parent), [])

    def test_the_scan_can_fail(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / 'tools/recomp').mkdir(parents=True)
            (root / 'tools/emu').mkdir(parents=True)
            (root / 'tools/recomp/wide.py').write_text(
                'from concurrent.futures import ThreadPoolExecutor\n'
                'with ThreadPoolExecutor(8) as ex:\n    pass\n')
            (root / 'tools/recomp/sized.py').write_text(
                'import resource_budget\nfrom concurrent.futures import ThreadPoolExecutor\n'
                'with resource_budget.fanout(8) as width, ThreadPoolExecutor(width) as ex:\n    pass\n')
            (root / 'tools/emu/other.py').write_text(
                'import resource_budget, concurrent.futures, os\n'
                'with resource_budget.fanout(8) as width:\n'
                '    with concurrent.futures.ThreadPoolExecutor(max_workers=os.cpu_count()) as ex:\n        pass\n')
            self.assertEqual(unbudgeted_pools(root), [
                'tools/emu/other.py:3 ThreadPoolExecutor (width not from resource_budget.fanout)',
                'tools/recomp/wide.py:2 ThreadPoolExecutor (width not from resource_budget.fanout)'])


if __name__ == '__main__':
    unittest.main()
