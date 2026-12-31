"""Build/allocator policy and runner plumbing, using authored/mocked children."""
import os
from pathlib import Path
import sys
import tempfile
import tomllib
import unittest
from unittest.mock import patch, MagicMock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import test_runtime as runtime
import isolated_tests as runner
import release_gate as gate
from explore.gate_fixtures import MockGateCase, write_check_log



class GoldenCaseRegistration(unittest.TestCase):
    def check_family(self, folder):
        import re
        parent = (folder / 'golden.rs').read_text()
        modules = re.findall(r'^mod (cases_\w+);$', parent, re.M)
        files = {p.stem for p in (folder / 'golden').glob('cases_*.rs')}
        self.assertEqual(len(modules), len(set(modules)))
        self.assertEqual(set(modules), files)
        wrappers = re.findall(
            r'#\[test\]\nfn (\w+)\(\) \{\n    (cases_\w+)::(\w+)\(\);\n\}', parent)
        self.assertEqual(len(wrappers), parent.count('#[test]'))
        actual = []
        for module in modules:
            source = (folder / 'golden' / f'{module}.rs').read_text()
            self.assertNotIn('#[test]', source)
            actual += [(name, module, name) for name in re.findall(
                r'^pub\(super\) fn (\w+)\(\)', source, re.M)]
        self.assertEqual(sorted(wrappers), sorted(actual))
        self.assertEqual(len(wrappers), len({name for name, _, _ in wrappers}))

    def test_golden_cases_have_one_original_name_and_one_body(self):
        self.check_family(Path(__file__).resolve().parents[2] / 'crates/rondata/src/diff')

    def test_missing_misdirected_duplicate_or_unmounted_cases_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'golden').mkdir()
            parent = folder / 'golden.rs'
            body = folder / 'golden/cases_setup.rs'
            registration = ('mod cases_setup;\n#[test]\nfn original() {\n'
                            '    cases_setup::original();\n}\n')
            definition = 'pub(super) fn original() {}\n'
            parent.write_text(registration)
            body.write_text(definition)
            self.check_family(folder)
            for bad in [registration.replace('::original()', '::other()'),
                        registration + registration,
                        registration.replace('mod cases_setup;\n', '')]:
                parent.write_text(bad)
                with self.assertRaises(AssertionError):
                    self.check_family(folder)
            parent.write_text(registration)
            body.write_text('')
            with self.assertRaises(AssertionError):
                self.check_family(folder)


class HarnessCaseRegistration(unittest.TestCase):
    def check_family(self, folder):
        import re
        parent = (folder / 'harness.rs').read_text().split('pub(crate) mod tests {', 1)[1]
        modules = re.findall(r'^    mod (cases_\w+);$', parent, re.M)
        files = {p.stem for p in (folder / 'harness/tests').glob('cases_*.rs')}
        self.assertEqual(len(modules), len(set(modules)))
        self.assertEqual(set(modules), files)
        wrappers = re.findall(
            r'    #\[test\]\n(?:    #\[ignore\]\n)?    fn (\w+)\(\) \{\n        (cases_\w+)::(\w+)\(\);\n    \}', parent)
        self.assertEqual(len(wrappers), parent.count('#[test]'))
        actual = []
        for module in modules:
            source = (folder / 'harness/tests' / f'{module}.rs').read_text()
            self.assertTrue(source.startswith('pub(super) use bodies::*;\n\nmod bodies {\n    use super::super::*;\n'))
            self.assertNotIn('#[test]', source)
            actual += [(name, module, name) for name in re.findall(
                r'^    pub\(in super::super\) fn (\w+)\(\)', source, re.M)]
        self.assertEqual(sorted(wrappers), sorted(actual))
        self.assertEqual(len(wrappers), len({name for name, _, _ in wrappers}))

    def test_harness_cases_have_one_original_name_and_one_body(self):
        self.check_family(Path(__file__).resolve().parents[2] / 'crates/rondata/src/diff')

    def test_nested_missing_misdirected_duplicate_or_unmounted_cases_fail(self):
        with tempfile.TemporaryDirectory() as tmp:
            folder = Path(tmp)
            (folder / 'harness/tests').mkdir(parents=True)
            parent = folder / 'harness.rs'
            body = folder / 'harness/tests/cases_00.rs'
            registration = ('pub(crate) mod tests {\n    mod cases_00;\n    #[test]\n'
                            '    #[ignore]\n    fn original() {\n'
                            '        cases_00::original();\n    }\n}\n')
            definition = ('pub(super) use bodies::*;\n\nmod bodies {\n    use super::super::*;\n'
                          '    pub(in super::super) fn original() {}\n}\n')
            parent.write_text(registration)
            body.write_text(definition)
            self.check_family(folder)
            for bad in [registration.replace('::original()', '::other()'),
                        registration + registration,
                        registration.replace('    mod cases_00;\n', '')]:
                parent.write_text(bad)
                with self.assertRaises(AssertionError):
                    self.check_family(folder)
            parent.write_text(registration)
            for bad in ['', definition + definition]:
                body.write_text(bad)
                with self.assertRaises(AssertionError):
                    self.check_family(folder)


class RuntimePolicy(MockGateCase):
    def test_release_build_reuses_compilation_without_relaxing_checks(self):
        manifest = Path(__file__).resolve().parents[2] / 'Cargo.toml'
        profile = tomllib.loads(manifest.read_text())['profile']['release']
        self.assertIs(profile.get('incremental'), True)
        self.assertEqual(profile.get('codegen-units'), 256)
        self.assertIs(profile.get('overflow-checks'), True)
        self.assertEqual(profile.get('opt-level', 3), 3)
        self.assertEqual(profile.get('panic', 'unwind'), 'unwind')

    def test_two_gates_from_two_shells_give_the_tests_one_path(self):
        """A harness shell's `PATH` grows by its export line at every call (item 5781b, DECISIONS 228 §3)."""
        given = [runtime.child_environment({'HOME': '/home', 'PATH': path})['PATH']
                 for path in ('/usr/bin:/bin', '/opt/homebrew/bin:/nowhere:/usr/bin:/nowhere:/bin', '')]
        given.append(runtime.child_environment({'HOME': '/home'})['PATH'])
        given.append(runtime.child_environment({'HOME': '/home', 'PATH': given[0]}, dispatcher=True)['PATH'])
        self.assertEqual(len(set(given)), 1)
        entries = given[0].split(':')
        self.assertEqual(entries[0], '/home/.cargo/bin')
        self.assertEqual(entries[-1], '/opt/homebrew/opt/llvm/bin')  # Last: its keg shadows nothing.
        self.assertEqual(len(entries), len(set(entries)))
        self.assertNotIn('.cargo', runtime.child_environment({})['PATH'])

    def test_darwin_default_is_child_local_and_preserves_overrides(self):
        original = {'RON_INSTALL': '/authored'}
        env = runtime.child_environment(original, platform='darwin')
        self.assertEqual(env['MallocLargeCache'], '0')
        self.assertEqual(original, {'RON_INSTALL': '/authored'})
        for value in ('0', '1'):
            self.assertEqual(runtime.child_environment({'MallocLargeCache': value}, platform='darwin')['MallocLargeCache'], value)

    def test_portability_optout_and_invalid_mode(self):
        for platform in ('linux', 'win32'):
            self.assertNotIn('MallocLargeCache', runtime.child_environment({}, platform=platform))
        self.assertNotIn('MallocLargeCache', runtime.child_environment({'RON_TEST_ALLOCATOR': 'system'}, platform='darwin'))
        self.assertEqual(runtime.child_environment({'RON_TEST_ALLOCATOR': 'system', 'MallocLargeCache': '1'}, platform='darwin')['MallocLargeCache'], '1')
        with self.assertRaises(ValueError):
            runtime.child_environment({'RON_TEST_ALLOCATOR': 'typo'}, platform='darwin')

    def test_auto_is_workload_scoped_and_dispatchers_preserve_choice(self):
        for name in ('diff::third_pair::authored', 'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned'):
            self.assertEqual(runtime.child_environment({}, platform='darwin', test_name=name)['MallocLargeCache'], '0')
        for name in ('authored', 'diff::coverage::every_key_the_dump_prints_is_read_or_pinned'):
            self.assertNotIn('MallocLargeCache', runtime.child_environment({}, platform='darwin', test_name=name))
            self.assertEqual(runtime.child_environment({'RON_TEST_ALLOCATOR': 'bounded'}, platform='darwin', test_name=name)['MallocLargeCache'], '0')
            self.assertEqual(runtime.child_environment({'MallocLargeCache': '1'}, platform='darwin', test_name=name)['MallocLargeCache'], '1')
        dispatch = runtime.child_environment({}, platform='darwin', dispatcher=True)
        self.assertNotIn('MallocLargeCache', dispatch)
        self.assertNotIn('MallocLargeCache', runtime.child_environment(dispatch, platform='darwin', test_name='authored'))
        self.assertEqual(runtime.child_environment(dispatch, platform='darwin', test_name='diff::third_pair::authored')['MallocLargeCache'], '0')

    def test_isolated_child_receives_and_reports_effective_policy(self):
        runner.reads.recorder()  # built ahead of the patch: a fresh tree has none, and `cc` would meet the mock (item 5784)
        with tempfile.TemporaryDirectory() as d, patch.dict(os.environ, {}, clear=True), patch.object(runtime.sys, 'platform', 'darwin'):
            root = Path(d)
            (root / 'tests').mkdir()
            child = MagicMock()
            child.poll.return_value = 0
            child.returncode = 0
            child.__enter__.return_value = child
            with patch.object(runner.subprocess, 'Popen', return_value=child) as spawn, patch.object(runner, 'binary_stamp', return_value=(1,)), patch.object(runner, 'read_result', return_value=(1, (1.0, 0.0), 123)):
                result = runner.run_one(root / 'binary', 'diff::third_pair::authored', 0, root, root / 'resources', 128, lambda: False)
            self.assertTrue(result['success'])
            self.assertEqual(spawn.call_args.kwargs['env']['MallocLargeCache'], '0')
            self.assertEqual(result['allocator']['MallocLargeCache'], '0')
            self.assertNotIn('MallocLargeCache', os.environ)

    def test_gate_children_and_manifest_share_policy(self):
        import json
        with tempfile.TemporaryDirectory() as d, patch.dict(os.environ, {}, clear=True), patch.object(runtime.sys, 'platform', 'darwin'):
            root = Path(d)
            (root / 'Data').mkdir()
            (root / 'Data/rules.xml').write_text('authored')
            calls = []
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                calls.append(command)
                self.assertEqual(kwargs['env']['MallocLargeCache'], '0')
                if '--release' in command:
                    (Path(kwargs['env']['RON_FIXTURE_AUDIT_DIR']) / '123.tsv').write_text('1\t66697874757265\t74657374\n')
                    Path(kwargs['log']).write_text('     Running unittests src/lib.rs (target/release/deps/rondata-authored)\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n')
            report = gate.gate(root, report_dir=root / 'report', isolated=False, run=run)
            # pins and the six (Loop 4070), and the booking gate's merge pins and
            # clock around its release step (the pass of 2026-11-15)
            self.assertEqual(len(calls), 10)
            self.assertEqual(json.loads((report / 'gate-policy.json').read_text())['test_allocator']['MallocLargeCache'], '0')
            self.assertNotIn('MallocLargeCache', os.environ)

    def test_the_coverage_walk_alone_runs_under_an_hour_s_cap(self):
        # Loop 3681: the walk was killed at the budget's 1800 s default in a whole gate.
        name = 'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned'
        self.assertEqual(runtime.execution_timeout(name), 3600)
        self.assertIsNone(runtime.execution_timeout('diff::third_pair::anything'))
        capped = runner.wrapper('/tmp/budget', 2048, timeout=runtime.execution_timeout(name))
        self.assertEqual(capped[capped.index('--timeout') + 1], '3600')
        self.assertNotIn('--timeout', runner.wrapper('/tmp/budget', 2048))

    def test_isolated_gate_does_not_force_policy_on_unrelated_tests(self):
        import json
        with tempfile.TemporaryDirectory() as d, patch.dict(os.environ, {}, clear=True), patch.object(runtime.sys, 'platform', 'darwin'):
            root = Path(d)
            (root / 'Data').mkdir()
            (root / 'Data/rules.xml').write_text('authored')
            def run(command, **kwargs):
                write_check_log(gate, command, kwargs)
                self.assertNotIn('MallocLargeCache', kwargs['env'])
                if '--release' in command:
                    (Path(kwargs['env']['RON_FIXTURE_AUDIT_DIR']) / '123.tsv').write_text('1\t66697874757265\t74657374\n')
                    Path(kwargs['log']).write_text('     Running unittests src/lib.rs (target/release/deps/rondata-authored)\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s\n')
            report = gate.gate(root, report_dir=root / 'report', isolated=True, run=run)
            policy = json.loads((report / 'gate-policy.json').read_text())['test_allocator']
            self.assertEqual(policy['requested'], 'auto')
            self.assertIsNone(policy['MallocLargeCache'])


class CheckTimeout(unittest.TestCase):
    """Item 3974: `tools/check.sh test` scales the budget's execution timeout
    to the count of timed tests its Cargo arguments select, 1800 s the floor;
    the whole rondata lib was killed at 1800 s (`third_pair::run661`)."""

    TIMED = ['diff::golden::a', 'diff::golden::b', 'diff::third_pair::run661',
             'diff::third_pair::run662', 'survey::z']

    def timeout(self, *args, names=None):
        return runtime.check_timeout(['cargo', 'test', '--jobs', '8', *args],
                                     self.TIMED if names is None else names)

    def test_the_floor_holds_for_a_small_selection(self):
        self.assertEqual(self.timeout('--release', '-p', 'rondata', 'run661'), 1800)
        self.assertEqual(self.timeout('--release', '-p', 'rondata', '--', '--exact', 'survey::z'), 1800)
        self.assertEqual(self.timeout('--release', '-p', 'rondata', 'no_such_test'), 1800)

    def test_the_count_is_libtest_s_selection(self):
        names = [f'diff::golden::t{i}' for i in range(2000)] + [f'diff::harness::t{i}' for i in range(1000)]
        per = runtime.CHECK_SECONDS_PER_TEST
        self.assertEqual(self.timeout('--release', '-p', 'rondata', '--lib', names=names), 3000 * per)
        self.assertEqual(self.timeout('--release', '-p', 'rondata', 'golden', names=names), max(1800, 2000 * per))
        # A filter after `--` selects too; a `--skip` takes away; any filter matching admits.
        self.assertEqual(self.timeout('--release', '--package=rondata', '--', 'diff::', '--skip', 'harness',
                                      names=names), max(1800, 2000 * per))
        self.assertEqual(self.timeout('--release', '-p', 'rondata', '--', 'golden', 'harness', '--test-threads', '2',
                                      names=names), 3000 * per)
        # The workspace selects rondata; another package alone does not.
        self.assertEqual(self.timeout('--release', names=names), 3000 * per)
        self.assertEqual(self.timeout('--release', '-p', 'sim', names=names), 1800)
        self.assertEqual(self.timeout('--release', '--workspace', '--exclude', 'rondata', names=names), 1800)
        # Option values are not filters.
        self.assertEqual(self.timeout('--release', '-p', 'rondata', '--features', 'golden', names=names), 3000 * per)
        # Not a test run: the floor.
        self.assertEqual(runtime.check_timeout(['cargo', 'build', '--release'], names), 1800)

    def test_a_few_long_tests_are_allowed_their_timed_seconds(self):
        # The pass of 2026-12-11: three batteries' score tests in one call
        # were five timed tests, 10 s by the count, and were killed at the
        # 1,800 s floor with four rows unrun; the pass's own drift step went
        # the same way the day before. The file's seconds say what they run.
        names = {f'diff::held_twentieth::tests::rows_{i}': 600.0 for i in range(5)}
        names['diff::golden::quick'] = 0.5
        allowed = self.timeout('--release', '-p', 'rondata', 'held_twentieth', names=names)
        self.assertEqual(allowed, runtime.CHECK_BUILD_SECONDS + int(runtime.CHECK_TIMED_FACTOR * 3000))
        self.assertGreater(allowed, 3000)
        # A selection the seconds do not lift keeps the floor, and names
        # given without seconds are counted as before.
        self.assertEqual(self.timeout('--release', '-p', 'rondata', 'quick', names=names), 1800)
        self.assertEqual(self.timeout('--release', '-p', 'rondata', 'held_twentieth', names=list(names)), 1800)

    def test_the_whole_lib_on_the_live_timings_outruns_the_old_1800(self):
        # Today's computation (`resource_budget.py`'s fixed default) is 1800
        # for every selection; the whole lib's count asks for more.
        names = list(runtime.timed_names())
        self.assertGreater(len(names), 1000)
        whole = self.timeout('--release', '-p', 'rondata', '--lib', names=names)
        self.assertEqual(whole, len(names) * runtime.CHECK_SECONDS_PER_TEST)
        self.assertGreater(whole, 1800)

    def test_check_sh_test_asks_the_budget_to_scale_and_nothing_else_does(self):
        root = Path(__file__).resolve().parents[2]
        check = (root / 'tools/check.sh').read_text()
        self.assertIn('--test-count-timeout', check)
        # The gate and the isolated runner keep the budget's fixed default.
        for other in ('tools/release_gate.py', 'tools/isolated_tests.py', 'tools/guard.sh'):
            self.assertNotIn('--test-count-timeout', (root / other).read_text())

    def test_check_sh_passes_the_flag_for_test_alone(self):
        # A copy of check.sh beside a stand-in budget that prints its argv:
        # nothing is built or admitted.
        import shutil
        import subprocess
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / 'tools').mkdir()
            shutil.copy(root / 'tools/check.sh', Path(d) / 'tools/check.sh')
            (Path(d) / 'tools/resource_budget.py').write_text('import sys\nprint(sys.argv[1:])\n')
            def argv(*args):
                done = subprocess.run(['zsh', str(Path(d) / 'tools/check.sh'), *args],
                                      capture_output=True, text=True, check=True)
                return eval(done.stdout)
            self.assertEqual(argv('test', '-p', 'rondata', 'x'),
                             ['--cpu', '8', '--memory-mib', '32768', '--exit-line', 'check', '--test-count-timeout', '--',
                              'cargo', 'test', '--jobs', '8', '-p', 'rondata', 'x'])
            self.assertEqual(argv('build', '--release'),
                             ['--cpu', '8', '--memory-mib', '32768', '--exit-line', 'check', '--',
                              'cargo', 'build', '--jobs', '8', '--release'])

    def test_check_sh_s_last_line_is_the_run_s_own_exit(self):
        # Item 5587: a lane backgrounded `check.sh test …; echo exit $?` and
        # the harness read the `echo`'s 0. The run's log says its own exit.
        import os
        import subprocess
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as d:
            cargo = Path(d) / 'cargo'
            env = dict(os.environ, PATH=f'{d}:{os.environ["PATH"]}', RON_NO_ADMISSION='1')
            for body, code in (('echo "test x ... FAILED"; exit 101', 101), ('echo ok', 0), ('kill -9 $$', None)):
                cargo.write_text(f'#!/bin/sh\n{body}\n')
                cargo.chmod(0o755)
                with self.subTest(body=body), (Path(d) / 'log').open('w') as log:
                    done = subprocess.run(['zsh', 'tools/check.sh', 'test', '-p', 'fixed'], cwd=root, env=env,
                                          stdout=log, stderr=subprocess.STDOUT)
                    last = (Path(d) / 'log').read_text().splitlines()[-1]
                    self.assertEqual(last, f'check exit {done.returncode}')
                    if code is None:
                        self.assertNotEqual(done.returncode, 0)
                    else:
                        self.assertEqual(done.returncode, code)
        # The probe's output is read by programs, and carries no such line.
        self.assertNotIn('--exit-line', (root / 'tools/check.sh').read_text().split('export CARGO_BUILD_JOBS')[0])

    def test_check_sh_probe_runs_a_built_example_on_one_slot(self):
        # The pass of 2026-12-10 (DECISIONS 181 §3): `check.sh` reserves
        # eight slots of twenty for whatever it runs, and a built probe
        # waited behind four lane gates — 2,536 s for a 46 s `print_ranges`
        # (item 5148), 1,134 s (5147), 1,094 s (5139). Item 5147 ran the
        # binary under one slot and 4 GiB in minutes, its peak 1.8 GiB.
        import os
        import shutil
        import subprocess
        import time
        root = Path(__file__).resolve().parents[2]
        with tempfile.TemporaryDirectory() as d:
            d = Path(d)
            (d / 'tools').mkdir()
            shutil.copy(root / 'tools/check.sh', d / 'tools/check.sh')
            (d / 'tools/resource_budget.py').write_text('import sys\nprint(sys.argv[1:])\n')
            def run(*args, **env):
                return subprocess.run(['zsh', str(d / 'tools/check.sh'), *args], capture_output=True,
                                      text=True, env=dict(os.environ, **env))
            # No binary: refused, with the build that makes one.
            none = run('probe', 'print_ranges', 'a', 'b')
            self.assertEqual(none.returncode, 2)
            self.assertIn('check.sh build --release -p rondata --examples', none.stderr)
            binary = d / 'target/release/examples/print_ranges'
            binary.parent.mkdir(parents=True)
            binary.write_text('#!/bin/sh\n')
            binary.chmod(0o755)
            done = run('probe', 'print_ranges', 'a', 'b')
            self.assertEqual(eval(done.stdout), ['--cpu', '1', '--memory-mib', '4096', '--',
                                                 'target/release/examples/print_ranges', 'a', 'b'])
            self.assertEqual(eval(run('probe', 'print_ranges', RON_PROBE_MIB='8192').stdout)[:4],
                             ['--cpu', '1', '--memory-mib', '8192'])
            # A source newer than the binary: the probe would answer for
            # another tree, and it is refused.
            source = d / 'crates/sim/src/lib.rs'
            source.parent.mkdir(parents=True)
            source.write_text('')
            later = time.time() + 60
            os.utime(source, (later, later))
            stale = run('probe', 'print_ranges')
            self.assertEqual(stale.returncode, 2)
            self.assertIn('older than crates/sim/src/lib.rs', stale.stderr)
            # Cargo's dep-info beside the binary names what it was built
            # from, and a source it does not name is not the binary's: a
            # test-only file newer than the example refused every probe, and
            # the rebuild the refusal asked for had nothing to relink (items
            # 5222 and 5232; the pass of 2026-12-13).
            used = d / 'crates/sim/src/used.rs'
            used.write_text('')
            os.utime(used, (1, 1))
            spaced = d / 'crates/with space/src/x.rs'
            spaced.parent.mkdir(parents=True)
            spaced.write_text('')
            os.utime(spaced, (1, 1))
            deps = d / 'target/release/examples/print_ranges.d'
            deps.write_text(f'{binary}: {used} ' + str(spaced).replace(' ', '\\ ') + '\n')
            fresh = run('probe', 'print_ranges', 'a')
            self.assertEqual(fresh.returncode, 0, fresh.stderr)
            self.assertEqual(eval(fresh.stdout)[-2:], ['target/release/examples/print_ranges', 'a'])
            os.utime(spaced, (later, later))
            stale = run('probe', 'print_ranges')
            self.assertEqual(stale.returncode, 2)
            self.assertIn('older than crates/with space/src/x.rs', stale.stderr)
            os.utime(spaced, (1, 1))
            os.utime(used, (later, later))
            stale = run('probe', 'print_ranges')
            self.assertEqual(stale.returncode, 2)
            self.assertIn('older than crates/sim/src/used.rs', stale.stderr)

    def test_the_budget_takes_the_scaled_timeout_and_an_explicit_one_wins(self):
        import resource_budget as budget
        seen = {}
        def supervise(command, **kwargs):
            seen.update(kwargs)
            return 0
        command = ['cargo', 'test', '--release', '-p', 'rondata', '--lib']
        with patch.object(budget, 'supervise', supervise), \
                patch.object(runtime, 'timed_names', lambda: [f't{i}' for i in range(5000)]), \
                patch.object(sys, 'argv', ['resource_budget.py', '--test-count-timeout', '--', *command]):
            self.assertEqual(budget.main(), 0)
        self.assertEqual(seen['timeout'], 5000 * runtime.CHECK_SECONDS_PER_TEST)
        with patch.object(budget, 'supervise', supervise), \
                patch.object(runtime, 'timed_names', lambda: [f't{i}' for i in range(5000)]), \
                patch.object(sys, 'argv', ['resource_budget.py', '--test-count-timeout', '--timeout', '60', '--', *command]):
            self.assertEqual(budget.main(), 0)
        self.assertEqual(seen['timeout'], 60)
        with patch.object(budget, 'supervise', supervise), \
                patch.object(sys, 'argv', ['resource_budget.py', '--', *command]):
            self.assertEqual(budget.main(), 0)
        self.assertEqual(seen['timeout'], 1800)
