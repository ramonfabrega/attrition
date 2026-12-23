"""`tools/offline_tests.py` runs every `tools/explore/test_*.py`, or names
the one it does not with a reason (parked 1872, the thirtieth pass: the
sweep generator's, the run-wiring printer's and the births probe's suites
were landed by two passes and run by no gate).
"""
import contextlib
import importlib.util
import io
import json
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parents[2]
spec = importlib.util.spec_from_file_location('offline_tests', ROOT / 'tools/offline_tests.py')
offline = importlib.util.module_from_spec(spec)
spec.loader.exec_module(offline)


class EverySuiteIsRunOrNamed(unittest.TestCase):
    def test_each_suite_name_selects_one_file(self):
        # Other suites can change sys.path before this worker imports a name.
        tools = ROOT / 'tools'
        for name in offline.SUITES:
            paths = [d / f'{name}.py' for d in (tools, tools / 'explore', tools / 'viewer')]
            matches = [p for p in paths if p.is_file()]
            self.assertEqual(len(matches), 1, (name, matches))

    def test_every_explore_suite_is_run_or_named(self):
        here = {p.stem for p in (ROOT / 'tools/explore').glob('test_*.py')}
        run = set(offline.SUITES)
        named = set(offline.NOT_RUN)
        self.assertEqual(sorted(here - run - named), [], 'suites no gate runs and nothing names')
        self.assertEqual(sorted(run & named), [], 'a suite both run and excused')
        self.assertEqual(sorted(named - here), [], 'an excuse for a suite that is gone')
        self.assertIn('test_offline_tests', run)
        self.assertLess(offline.PROCESS_SUITES, run)
        self.assertEqual(len(run), len(offline.SUITES))

    def test_sharded_suites_partition_every_test_case_without_gaps_or_duplicates(self):
        self.assertTrue(set(offline.SHARDED_SUITES) <= offline.HEAVY_SUITES)
        self.assertTrue(all(n >= 2 for n in offline.SHARDED_SUITES.values()))
        sys.path.insert(0, str(ROOT / 'tools/explore'))
        loader = offline.SuiteLoader()
        for mod, count in offline.SHARDED_SUITES.items():
            whole = [c.id() for c in offline.iter_cases(loader.loadTestsFromName(mod))]
            parts = []
            for k in range(1, count + 1):
                shard_name = f'{mod}#{k}/{count}'
                cases = [c.id() for c in offline.iter_cases(loader.loadTestsFromName(shard_name))]
                self.assertGreater(len(cases), 0, shard_name)
                parts.append(cases)
            flat = [cid for p in parts for cid in p]
            self.assertEqual(len(flat), len(set(flat)), f'duplicate test across shards of {mod}')
            self.assertEqual(set(flat), set(whole), f'shards of {mod} diverge from whole module')

    def test_worker_batches_emit_every_shard_for_wide_runs_and_none_for_narrow_or_light(self):
        batches6 = offline.worker_batches(6)
        flat6 = [s for b in batches6 for s in b]
        self.assertEqual({offline.suite_name(s) for s in flat6}, set(offline.SUITES))
        for mod, count in offline.SHARDED_SUITES.items():
            shards = [s for s in flat6 if offline.suite_name(s) == mod]
            self.assertEqual(shards, [f'{mod}#{k}/{count}' for k in range(1, count + 1)])
        # Narrow (--jobs 2) and --light never shard.
        flat2 = [s for b in offline.worker_batches(2) for s in b]
        self.assertEqual(set(flat2), set(offline.SUITES))
        self.assertTrue(all('#' not in s for s in flat2))
        flat_light = [s for b in offline.worker_batches(6, light_only=True) for s in b]
        self.assertTrue(all('#' not in s for s in flat_light))

    def test_a_failure_in_either_worker_fails_the_command_and_keeps_both_logs(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary)
            driver = directory / 'driver.py'
            driver.write_text(
                f'import sys\nsys.path.insert(0, {str(ROOT / "tools")!r})\n'
                'import offline_tests as runner\n'
                'runner.SUITES = ("foreground", "background")\n'
                'runner.PROCESS_SUITES = {"background"}\n'
                'runner.__file__ = __file__\nraise SystemExit(runner.main())\n')
            for name in ('foreground', 'background'):
                (directory / f'{name}.py').write_text(
                    'import os, unittest\nclass Verdict(unittest.TestCase):\n'
                    '    def test_passes(self):\n'
                    '        self.assertNotEqual(os.environ["FAIL_WORKER"], __name__)\n')
            for failing in ('neither', 'background', 'foreground'):
                with self.subTest(failing=failing):
                    result = subprocess.run([sys.executable, str(driver), '--jobs', '2'],
                                            env=dict(os.environ, FAIL_WORKER=failing),
                                            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
                    self.assertEqual(result.returncode, int(failing != 'neither'), result.stdout)
                    for name in ('foreground', 'background'):
                        verdict = 'FAIL' if name == failing else 'ok'
                        self.assertIn(f'({name}.Verdict.test_passes) ... {verdict}', result.stdout)
                    if failing == 'neither':
                        self.assertIn('Offline tests: 2 ran', result.stdout)


class WorkerEvidence(unittest.TestCase):
    def run_batches(self, first, code=0):
        # Keep dispatch deterministic and exercise the real collection loop.
        def child(command, stdout, **kwargs):
            path = Path(command[command.index('--worker-summary') + 1])
            name = command[-1]
            print(f'log for {name}', file=stdout)
            if name == 'alpha':
                if first is not None:
                    path.write_text(first)
            else:
                path.write_text(json.dumps(dict(suites=['beta'], ran=4, skipped=1, success=True)))
            return subprocess.CompletedProcess(command, code if name == 'alpha' else 0)

        output = io.StringIO()
        with patch.object(offline, 'SUITES', ('alpha', 'beta')), \
                patch.object(offline, 'HEAVY_SUITES', {'alpha', 'beta'}), \
                patch.object(offline.subprocess, 'run', side_effect=child), \
                patch('concurrent.futures.ThreadPoolExecutor') as pool, \
                contextlib.redirect_stdout(output), contextlib.redirect_stderr(output):
            pool.return_value.__enter__.return_value.map.side_effect = map
            status = offline.run_workers(6)
        self.assertIn('log for alpha', output.getvalue())
        self.assertIn('log for beta', output.getvalue())
        return status, output.getvalue()

    def test_every_successful_worker_must_account_for_its_own_batch(self):
        good = dict(suites=['alpha'], ran=2, skipped=0, success=True)
        status, text = self.run_batches(json.dumps(good))
        self.assertEqual(status, 0, text)
        self.assertIn('Offline tests: 6 ran', text)
        self.assertIn('1 skipped', text)
        changes = [dict(ran=0), dict(ran=-1), dict(ran=True), dict(ran=1.5),
                   dict(skipped=-1), dict(skipped=False), dict(success=False),
                   dict(success=1), dict(suites=['beta']), dict(suites=['alpha', 'beta'])]
        for problem in [None, '', '{', '[]', '{}'] + [json.dumps({**good, **change}) for change in changes]:
            with self.subTest(problem=problem):
                status, text = self.run_batches(problem)
                self.assertEqual(status, 1, text)
                self.assertIn('worker summary', text)
                self.assertIn('alpha', text)
                self.assertNotIn('Offline tests:', text)

    def test_worker_exit_outranks_even_a_complete_summary(self):
        status, text = self.run_batches(json.dumps(dict(suites=['alpha'], ran=1, skipped=0, success=True)), 137)
        self.assertNotEqual(status, 0)
        self.assertIn('alpha exited 137', text)
        self.assertNotIn('Offline tests:', text)

    def test_premature_zero_exit_does_not_hide_behind_another_worker(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root/'driver.py').write_text(
                f'import sys\nsys.path.insert(0, {str(ROOT / "tools")!r})\n'
                'import offline_tests as runner\n'
                'runner.SUITES = ("premature", "valid")\n'
                'runner.HEAVY_SUITES = runner.PROCESS_SUITES = {"premature"}\n'
                'runner.__file__ = __file__\nraise SystemExit(runner.main())\n')
            (root/'valid.py').write_text(
                'import unittest\nclass Sample(unittest.TestCase):\n'
                '    def test_pass(self): pass\n'
                '    @unittest.skip("control")\n    def test_skip(self): pass\n')
            (root/'premature.py').write_text(
                'import os, unittest\nif os.environ.get("QUIT_WORKER"): raise SystemExit(0)\n'
                'class Sample(unittest.TestCase):\n    def test_run(self): pass\n')
            for jobs in (2, 6):
                for early in (False, True):
                    with self.subTest(jobs=jobs, early=early):
                        proc = subprocess.run([sys.executable, str(root/'driver.py'), '--jobs', str(jobs)],
                                              env=dict(os.environ, QUIT_WORKER='1' if early else ''),
                                              capture_output=True, text=True, timeout=15)
                        self.assertEqual(proc.returncode, int(early), proc)
                        self.assertIn('valid.Sample.test_pass', proc.stderr)
                        if early:
                            self.assertIn('worker summary for premature', proc.stderr)
                            self.assertNotIn('Offline tests:', proc.stdout)
                        else:
                            self.assertIn('Offline tests: 3 ran', proc.stdout)
                            self.assertIn('1 skipped', proc.stdout)

    def test_empty_suite_cannot_hide_in_a_batch_or_run_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root/'driver.py').write_text(
                f'import sys\nsys.path.insert(0, {str(ROOT / "tools")!r})\n'
                'import offline_tests as runner\n'
                'runner.SUITES = ("one_ok", "empty_suite", "other_ok")\n'
                'runner.HEAVY_SUITES = {"one_ok"}\n'
                'runner.PROCESS_SUITES = {"one_ok"}\n'
                'runner.__file__ = __file__\nraise SystemExit(runner.main())\n')
            passing = 'import unittest\nclass Example(unittest.TestCase):\n    def test_ok(self): pass\n'
            for name in ('one_ok', 'other_ok'):
                (root/f'{name}.py').write_text(passing)
            (root/'empty_suite.py').write_text('')
            for args in (['--jobs', '1'], ['--jobs', '2'], ['--jobs', '6'],
                         ['--worker-summary', str(root/'counts.json'), 'empty_suite']):
                with self.subTest(args=args):
                    proc = subprocess.run([sys.executable, str(root/'driver.py'), *args],
                                          capture_output=True, text=True, timeout=15)
                    self.assertEqual(proc.returncode, 1, proc)
                    self.assertIn('empty_suite', proc.stderr)
                    self.assertNotIn('Offline tests:', proc.stdout)


if __name__ == '__main__':
    unittest.main()
